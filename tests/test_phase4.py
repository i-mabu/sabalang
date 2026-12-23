# 📌 第4段階のテスト
import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from datetime import datetime, timezone
from pathlib import Path

from sabalang import FakeDiscord, SabaError, check_program, parse_source
from sabalang.cli import main
from sabalang.fake import FakeChannel, FakeGuild, FakeMember

ROOT = Path(__file__).resolve().parent.parent

HEADER = (
    'bot "pointsbot" {\n'
    "  intents guilds, guild_messages, message_content\n"
    "}\n"
)

STORES = """
store member {
  points: number default 0
  rank: string default "見習い"
}
store guild {
  greetings: number default 0
}
store global {
  runs: number default 0
  enabled: boolean default true
}
"""


def load(body: str, **kwargs) -> FakeDiscord:
    return FakeDiscord.from_source(HEADER + STORES + body, "test.saba",
                                   **kwargs)


def check(body: str, stores: str = STORES):
    return check_program(parse_source(HEADER + stores + body, "test.saba"))


class StoreTest(unittest.TestCase):
    def test_member_and_guild_scopes_are_separate(self):
        fake = load("""
on message {
  guild_store.greetings += 1
  member_store.points += 1
  reply "{member.name}:{member_store.points}/{guild_store.greetings}"
}
""")
        guild = FakeGuild()
        alice = FakeMember(id="1", name="alice")
        bob = FakeMember(id="2", name="bob")
        self.assertEqual(
            fake.dispatch_message("hi", author=alice, guild=guild).replies,
            ["alice:1/1"])
        self.assertEqual(
            fake.dispatch_message("hi", author=bob, guild=guild).replies,
            ["bob:1/2"])
        self.assertEqual(
            fake.dispatch_message("hi", author=alice, guild=guild).replies,
            ["alice:2/3"])

    def test_guild_scope_is_per_guild_and_global_is_shared(self):
        fake = load("""
command count {
  description "count"
  guild_store.greetings += 1
  global_store.runs += 1
  reply "{guild_store.greetings}/{global_store.runs}"
}
""")
        one = FakeGuild(id="10", name="one")
        two = FakeGuild(id="20", name="two")
        self.assertEqual(fake.run_command("count", guild=one).replies,
                         ["1/1"])
        self.assertEqual(fake.run_command("count", guild=two).replies,
                         ["1/2"])
        self.assertEqual(fake.run_command("count", guild=one).replies,
                         ["2/3"])

    def test_member_scope_is_per_guild(self):
        fake = load("""
command count {
  description "count"
  member_store.points += 1
  reply "{member_store.points}"
}
""")
        member = FakeMember(id="1")
        one = FakeGuild(id="10")
        two = FakeGuild(id="20")
        self.assertEqual(
            fake.run_command("count", member=member, guild=one).replies,
            ["1"])
        self.assertEqual(
            fake.run_command("count", member=member, guild=two).replies,
            ["1"])

    def test_defaults_and_assignment_and_reset(self):
        fake = load("""
command show {
  description "show"
  reply "{member_store.points}:{member_store.rank}:{global_store.enabled}"
}
command set_rank {
  description "set"
  member_store.rank = "達人"
  member_store.points = 42
  reply "ok"
}
command clear {
  description "clear"
  reset member_store.points
  reset member_store.rank
  reply "ok"
}
""")
        member = FakeMember(id="1")
        self.assertEqual(
            fake.run_command("show", member=member).replies,
            ["0:見習い:true"])
        fake.run_command("set_rank", member=member)
        self.assertEqual(
            fake.run_command("show", member=member).replies,
            ["42:達人:true"])
        result = fake.run_command("clear", member=member)
        self.assertEqual([a.kind for a in result.store_writes],
                         ["store_reset", "store_reset"])
        self.assertEqual(
            fake.run_command("show", member=member).replies,
            ["0:見習い:true"])

    def test_member_store_for_targets_other_member(self):
        fake = load("""
command give {
  description "give"
  guild_only
  option member: member {
    description "m"
    required
  }
  let target = member_store_for(member)
  target.points += 5
  reply "{member.name}:{target.points}/mine:{member_store.points}"
}
""")
        alice = FakeMember(id="1", name="alice")
        bob = FakeMember(id="2", name="bob")
        result = fake.run_command(
            "give", {"member": bob}, member=alice, guild=FakeGuild())
        self.assertEqual(result.replies, ["bob:5/mine:0"])
        self.assertEqual(result.store_writes[0].details["value"], 5)

    def test_string_augmented_assignment(self):
        fake = load("""
command rename {
  description "rename"
  member_store.rank += "・改"
  reply "{member_store.rank}"
}
""")
        self.assertEqual(fake.run_command("rename").replies, ["見習い・改"])

    def test_sqlite_persistence_across_instances(self):
        body = """
command count {
  description "count"
  member_store.points += 1
  reply "{member_store.points}"
}
"""
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "store.db"
            first = load(body, store_path=path)
            self.assertEqual(first.run_command("count").replies, ["1"])
            first.close()
            second = load(body, store_path=path)
            self.assertEqual(second.run_command("count").replies, ["2"])
            second.close()
            self.assertTrue(path.is_file())

    def test_guild_store_in_dm_is_error(self):
        fake = load("""
command count {
  description "count"
  reply "{guild_store.greetings}"
}
""")
        with self.assertRaises(SabaError) as ctx:
            fake.run_command("count", dm=True)
        self.assertIn("サーバー内だけ", str(ctx.exception))

    def test_member_store_in_dm_works(self):
        fake = load("""
command count {
  description "count"
  member_store.points += 1
  reply "{member_store.points}"
}
""")
        self.assertEqual(fake.run_command("count", dm=True).replies, ["1"])
        self.assertEqual(fake.run_command("count", dm=True).replies, ["2"])

    def test_store_write_actions_are_recorded(self):
        fake = load("""
command count {
  description "count"
  global_store.runs += 1
  reply "ok"
}
""")
        result = fake.run_command("count")
        self.assertEqual(len(result.store_writes), 1)
        write = result.store_writes[0]
        self.assertEqual(write.text, "global_store.runs")
        self.assertEqual(write.details["scope"], "global")
        self.assertEqual(write.details["value"], 1)


class StoreCheckTest(unittest.TestCase):
    def test_unknown_field_is_error(self):
        with self.assertRaises(SabaError) as ctx:
            check("""
command x {
  description "x"
  reply "{member_store.unknown}"
}
""")
        self.assertIn("項目 unknown がありません", str(ctx.exception))

    def test_type_mismatch_is_error(self):
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  member_store.points = "たくさん"
  reply "ok"
}
""")

    def test_missing_declaration_is_error(self):
        with self.assertRaises(SabaError) as ctx:
            check("""
command x {
  description "x"
  reply "{member_store.points}"
}
""", stores="")
        self.assertIn("store member の宣言が必要", str(ctx.exception))

    def test_store_not_available_in_ready(self):
        with self.assertRaises(SabaError) as ctx:
            check("""
on ready {
  log "{member_store.points}"
}
command x {
  description "x"
  reply "ok"
}
""")
        self.assertIn("この場所では member_store を使えません",
                      str(ctx.exception))

    def test_global_store_available_in_ready(self):
        result = check("""
on ready {
  global_store.runs += 1
  log "{global_store.runs}"
}
""")
        self.assertEqual(result.warnings, [])

    def test_duplicate_store_and_field(self):
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  reply "ok"
}
""", stores=STORES + """
store member {
  other: number default 0
}
""")
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  reply "ok"
}
""", stores="""
store member {
  points: number default 0
  points: number default 1
}
""")

    def test_default_is_required_and_typed(self):
        with self.assertRaises(SabaError) as ctx:
            check("""
command x {
  description "x"
  reply "ok"
}
""", stores="""
store member {
  points: number
}
""")
        self.assertIn("default が必要", str(ctx.exception))
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  reply "ok"
}
""", stores="""
store member {
  points: number default "zero"
}
""")

    def test_unknown_store_type_and_scope(self):
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  reply "ok"
}
""", stores="""
store member {
  points: list default 0
}
""")
        with self.assertRaises(SabaError):
            parse_source(HEADER + """
store channel {
  points: number default 0
}
command x {
  description "x"
  reply "ok"
}
""")

    def test_assign_to_store_itself_is_error(self):
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  member_store = 1
  reply "ok"
}
""")

    def test_reset_non_store_is_error(self):
        with self.assertRaises(SabaError):
            check("""
command x {
  description "x"
  reset member.name
  reply "ok"
}
""")


class ScheduleTest(unittest.TestCase):
    def test_daily_schedule_with_timezone(self):
        fake = load("""
schedule morning {
  daily at "07:00" timezone "Asia/Tokyo"
  let channel = guild.channel("general")
  if channel exists {
    send channel "朝です"
  }
}
""", clock=datetime(2026, 1, 1, 21, 0, tzinfo=timezone.utc))
        guild = FakeGuild(channels=[FakeChannel(name="general")])
        fake.dispatch_guild_join(guild)
        self.assertEqual(
            fake.next_schedule_time("morning"),
            datetime(2026, 1, 1, 22, 0, tzinfo=timezone.utc))
        result = fake.advance_time(3600)
        self.assertEqual(result.sends, ["朝です"])
        # 💡 次回は翌日
        self.assertEqual(
            fake.next_schedule_time("morning"),
            datetime(2026, 1, 2, 22, 0, tzinfo=timezone.utc))

    def test_interval_schedule_global(self):
        fake = load("""
schedule heartbeat {
  every 30 minutes
  global
  global_store.runs += 1
  log "runs {global_store.runs}"
}
""", clock=datetime(2026, 1, 1, tzinfo=timezone.utc))
        result = fake.advance_time(3600)
        self.assertEqual(result.logs, ["runs 1", "runs 2"])

    def test_interval_schedule_per_guild(self):
        fake = load("""
schedule tick {
  every 10 minutes
  guild_store.greetings += 1
  log "{guild.name}:{guild_store.greetings}"
}
""", clock=datetime(2026, 1, 1, tzinfo=timezone.utc))
        fake.dispatch_guild_join(FakeGuild(id="10", name="one"))
        fake.dispatch_guild_join(FakeGuild(id="20", name="two"))
        result = fake.advance_time(600)
        self.assertEqual(result.logs, ["one:1", "two:1"])

    def test_dispatch_schedule_manually(self):
        fake = load("""
schedule heartbeat {
  every 30 minutes
  global
  global_store.runs += 1
  log "runs {global_store.runs}"
}
""", clock=datetime(2026, 1, 1, tzinfo=timezone.utc))
        self.assertEqual(fake.dispatch_schedule("heartbeat").logs,
                         ["runs 1"])
        # 💡 手動実行は次回時刻を変えない
        self.assertEqual(
            fake.next_schedule_time("heartbeat"),
            datetime(2026, 1, 1, 0, 30, tzinfo=timezone.utc))
        with self.assertRaises(SabaError):
            fake.dispatch_schedule("unknown")

    def test_set_clock_does_not_replay_missed(self):
        fake = load("""
schedule heartbeat {
  every 30 minutes
  global
  log "tick"
}
""", clock=datetime(2026, 1, 1, tzinfo=timezone.utc))
        fake.set_clock(datetime(2026, 1, 2, tzinfo=timezone.utc))
        self.assertEqual(fake.advance_time(60).logs, [])
        self.assertEqual(fake.advance_time(1800).logs, ["tick"])

    def test_schedule_only_program_is_allowed(self):
        fake = load("""
schedule heartbeat {
  every 1 hours
  global
  log "tick"
}
""", clock=datetime(2026, 1, 1, tzinfo=timezone.utc))
        self.assertEqual(fake.advance_time(3600).logs, ["tick"])

    def test_schedule_check_errors(self):
        for body in (
            'schedule x { daily at "25:00" log "x" }',
            'schedule x { daily at "7:00" log "x" }',
            'schedule x { daily at "07:00" timezone "Nowhere/Place" '
            'log "x" }',
            'schedule x { every 30 seconds log "x" }',
            'schedule x { every 8 days log "x" }',
            'schedule x { log "x" }',
            'schedule x { daily at "07:00" every 1 hours log "x" }',
        ):
            with self.subTest(body=body):
                with self.assertRaises(SabaError):
                    check(body + """
command y {
  description "y"
  reply "ok"
}
""")

    def test_schedule_reply_is_error(self):
        with self.assertRaises(SabaError) as ctx:
            check("""
schedule x {
  every 1 hours
  reply "x"
}
""")
        self.assertIn("schedule の中では reply を使えません",
                      str(ctx.exception))

    def test_global_schedule_has_no_guild(self):
        with self.assertRaises(SabaError):
            check("""
schedule x {
  every 1 hours
  global
  log "{guild.name}"
}
""")

    def test_duplicate_schedule_name(self):
        with self.assertRaises(SabaError):
            check("""
schedule x {
  every 1 hours
  global
  log "a"
}
schedule x {
  every 2 hours
  global
  log "b"
}
""")


class SampleAndCliTest(unittest.TestCase):
    def test_points_sample(self):
        fake = FakeDiscord.from_file(ROOT / "examples" / "points.saba")
        result = fake.dispatch_message("おはよう")
        self.assertEqual(len(result.replies), 1)
        self.assertIn("ポイントは 1", result.replies[0])
        self.assertEqual(fake.run_command("points").replies,
                         ["ポイント: 1（称号: 見習い）"])
        self.assertEqual(
            fake.dispatch_schedule("heartbeat").logs,
            ["稼働確認 1 回目"])

    def test_cli_dry_run_schedule_and_store(self):
        with tempfile.TemporaryDirectory() as tmp:
            store_path = str(Path(tmp) / "cli.db")
            out = io.StringIO()
            with redirect_stdout(out):
                code = main([
                    "run", "--dry-run",
                    str(ROOT / "examples" / "points.saba"),
                    "--message", "おはよう",
                    "--schedule", "morning",
                    "--store", store_path,
                ])
            self.assertEqual(code, 0)
            text = out.getvalue()
            self.assertIn("store member", text)
            self.assertIn("schedule morning", text)
            self.assertIn("[schedule:send]", text)
            self.assertTrue(Path(store_path).is_file())

    def test_cli_check_counts(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = main(["check", str(ROOT / "examples" / "points.saba")])
        self.assertEqual(code, 0)
        self.assertIn("store 3 件", out.getvalue())
        self.assertIn("schedule 2 件", out.getvalue())


if __name__ == "__main__":
    unittest.main()
