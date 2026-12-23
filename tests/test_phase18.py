# 📌 第18段階（ギルド退出・共有履歴・環境変数上書き）のテスト
"""leave_guild / history shared / env override の検証（#9）。

実Discordへは接続しない。退出は偽Discordの状態と記録で確認する。
"""

import io
import os
import sqlite3
import tempfile
import threading
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

from sabalang import (
    FakeDiscord,
    FakeGuild,
    FakeMember,
    MemoryStore,
    SabaError,
    SqliteStore,
    parse_source,
)
from sabalang.checker import check_program
from sabalang.cli import main
from sabalang.discord_adapter import run_bot
from sabalang.loader import ProgramReloader
from sabalang.ops import run_doctor, run_tests
from sabalang.store import has_shared_store, needs_private_store

ROOT = Path(__file__).resolve().parent.parent
OWNER_ID = "100000000000000001"
GUILD_A = "300000000000000001"
GUILD_B = "300000000000000002"

BASE = """
bot "accessbot" {
  intents guilds
  guild_leave enabled
  owner_env "SABA_OWNER_ID"
  env {
    allow "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID"
    override "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID"
  }
}
history shared access_logs {
  limit 100
}
history private_logs {
  limit 100
}
on guild_join {
  if env_list("ALLOWED_GUILD_IDS") contains guild.id {
    append_record("access_logs", none, {event: "join_allowed"})
    log "許可サーバーです"
  } else {
    append_record("access_logs", none, {event: "join_denied"})
    log "退出します"
    leave_guild guild reason "許可サーバーではありません"
    log "ここには来ません"
  }
}
command allowed {
  description "許可件数"
  let allowed_count = count(env_list("ALLOWED_GUILD_IDS"))
  reply ephemeral "許可 {allowed_count} 件"
}
command allow_current {
  description "許可追加"
  bot_owner_only
  guild_only
  let updated = env_list_add("ALLOWED_GUILD_IDS", guild.id)
  reply ephemeral "許可 {count(updated)} 件"
}
command deny_current {
  description "許可削除"
  bot_owner_only
  guild_only
  let updated = env_list_remove("ALLOWED_GUILD_IDS", guild.id)
  reply ephemeral "許可 {count(updated)} 件"
}
command reset_allowed {
  description "上書き初期化"
  bot_owner_only
  let updated = env_list_reset("ALLOWED_GUILD_IDS")
  reply ephemeral "許可 {count(updated)} 件"
}
command record {
  description "記録"
  guild_only
  append_record("access_logs", author, {note: "shared"})
  append_record("private_logs", author, {note: "private"})
  let shared_count = count_records("access_logs")
  let private_count = count_records("private_logs")
  reply ephemeral "共有 {shared_count} / 専用 {private_count}"
}
command notify {
  description "通知先"
  let value = env("NOTIFY_CHANNEL_ID", "未設定")
  reply ephemeral "通知先 {value}"
}
command set_notify {
  description "通知先変更"
  bot_owner_only
  option value: string {
    description "新しい通知先"
    required
  }
  let updated = env_set("NOTIFY_CHANNEL_ID", value)
  reply ephemeral "通知先 {updated}"
}
command clear_notify {
  description "通知先初期化"
  bot_owner_only
  let updated = env_clear("NOTIFY_CHANNEL_ID")
  reply ephemeral "通知先 {updated}"
}
command leave_current {
  description "退出"
  bot_owner_only
  guild_only
  reply ephemeral "退出します"
  leave_guild guild reason "Botオーナーの指示です"
  reply ephemeral "ここには来ません"
}
"""

ENVIRON = {
    "ALLOWED_GUILD_IDS": GUILD_A,
    "NOTIFY_CHANNEL_ID": "111",
    "SABA_OWNER_ID": OWNER_ID,
}


def make_pair(shared=None, environ=None):
    shared = MemoryStore() if shared is None else shared
    env = dict(ENVIRON if environ is None else environ)
    fake_a = FakeDiscord.from_source(
        BASE, shared_store=shared, environ=env)
    fake_b = FakeDiscord.from_source(
        BASE.replace("accessbot", "accessbot2"),
        shared_store=shared, environ=env)
    return fake_a, fake_b, shared


def check_error(source: str) -> str:
    try:
        check_program(parse_source(source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


# 📌 ギルド退出の安全設計
class GuildLeaveCheckTest(unittest.TestCase):
    def test_without_opt_in_is_error_with_line(self):
        source = BASE.replace("  guild_leave enabled\n", "")
        message = check_error(source)
        self.assertIn("guild_leave enabled", message)
        self.assertIn("行目", message)

    def test_disabled_is_error(self):
        message = check_error(
            BASE.replace("guild_leave enabled",
                         "guild_leave disabled"))
        self.assertIn("guild_leave enabled", message)

    def test_reason_is_required_and_nonempty(self):
        message = check_error(BASE.replace(
            'leave_guild guild reason "許可サーバーではありません"',
            "leave_guild guild"))
        self.assertIn("reason が必要です", message)
        message = check_error(BASE.replace(
            'reason "許可サーバーではありません"', 'reason "  "'))
        self.assertIn("1〜512文字", message)
        message = check_error(BASE.replace(
            'leave_guild guild reason "許可サーバーではありません"',
            'leave_guild guild reason "x" delay 1'))
        self.assertIn("delay は書けません", message)

    def test_function_and_reminder_are_forbidden(self):
        message = check_error("""
bot "x" {
  intents guilds
  guild_leave enabled
}
fn leave_it() {
  leave_guild guild reason "理由"
}
command demo {
  description "demo"
  guild_only
  leave_it()
  reply "x"
}
""")
        self.assertIn("関数や reminder の中には書けません", message)
        message = check_error("""
bot "x" {
  intents guilds
  guild_leave enabled
}
reminder later {
  guild_only
  leave_guild guild reason "理由"
}
command demo {
  description "demo"
  reply "x"
}
""")
        self.assertIn("関数や reminder の中には書けません", message)

    def test_guild_leave_event_and_dm_command_are_forbidden(self):
        message = check_error("""
bot "x" {
  intents guilds
  guild_leave enabled
}
on guild_leave {
  leave_guild guild reason "理由"
}
""")
        self.assertIn("on guild_leave の中では", message)
        message = check_error("""
bot "x" {
  intents guilds
  guild_leave enabled
}
command demo {
  description "demo"
  leave_guild guild reason "理由"
}
""")
        self.assertIn("guild_only を宣言してください", message)

    def test_duplicate_and_bad_mode_are_parse_errors(self):
        with self.assertRaises(SabaError) as caught:
            parse_source(
                'bot "x" { intents guilds guild_leave enabled '
                "guild_leave disabled }\n"
                'command demo { description "x" reply "x" }\n')
        self.assertIn("1つだけ", caught.exception.format())
        with self.assertRaises(SabaError) as caught:
            parse_source(
                'bot "x" { intents guilds guild_leave yes }\n'
                'command demo { description "x" reply "x" }\n')
        self.assertIn("enabled か disabled",
                      caught.exception.format())


class GuildLeaveRunTest(unittest.TestCase):
    def test_allowed_guild_stays_and_denied_guild_leaves(self):
        fake, _other, _shared = make_pair()
        allowed = FakeGuild(id=GUILD_A)
        result = fake.dispatch_guild_join(allowed)
        self.assertEqual(result.logs, ["許可サーバーです"])
        self.assertFalse(allowed.left)
        denied = FakeGuild(id=GUILD_B)
        result = fake.dispatch_guild_join(denied)
        # 💡 退出で実行が終わり、後ろのログは出ない
        self.assertEqual(result.logs, ["退出します"])
        self.assertTrue(result.stopped)
        self.assertTrue(denied.left)
        self.assertEqual(
            denied.leave_reason, "許可サーバーではありません")
        self.assertEqual(
            [a.kind for a in result.guild_leaves], ["leave_guild"])
        self.assertEqual(
            [a.kind for a in result.moderations], ["leave_guild"])
        self.assertEqual(
            result.guild_leaves[0].details["guild_id"], GUILD_B)

    def test_owner_command_replies_before_leaving(self):
        fake, _other, _shared = make_pair()
        guild = FakeGuild(id=GUILD_A)
        owner = FakeMember(id=OWNER_ID)
        result = fake.run_command(
            "leave_current", member=owner, guild=guild)
        self.assertEqual(result.replies, ["退出します"])
        self.assertTrue(guild.left)
        # 💡 オーナー以外は退出できない
        guild2 = FakeGuild(id=GUILD_B)
        result = fake.run_command(
            "leave_current",
            member=FakeMember(id="100000000000000002"),
            guild=guild2)
        self.assertIn("Botのオーナーだけ", result.notices[0])
        self.assertFalse(guild2.left)

    def test_other_guild_target_is_rejected_at_runtime(self):
        source = """
bot "x" {
  intents guilds
  guild_leave enabled
}
command demo {
  description "demo"
  guild_only
  leave_guild author.guild reason "理由"
}
"""
        fake = FakeDiscord.from_source(source)
        guild = FakeGuild(id=GUILD_A)
        other = FakeGuild(id=GUILD_B)
        member = FakeMember(id=OWNER_ID, guild=other)
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo", member=member, guild=guild)
        self.assertIn("いま処理しているサーバーだけ",
                      caught.exception.format())
        self.assertFalse(guild.left)
        self.assertFalse(other.left)

    def test_runtime_rechecks_opt_in(self):
        fake, _other, _shared = make_pair()
        # 💡 検査後に宣言を落としても退出しない
        fake.program.bot.guild_leave = False
        guild = FakeGuild(id=GUILD_B)
        with self.assertRaises(SabaError) as caught:
            fake.dispatch_guild_join(guild)
        self.assertIn("guild_leave enabled",
                      caught.exception.format())
        self.assertFalse(guild.left)

    def test_rejoin_resets_left_state(self):
        fake, _other, _shared = make_pair()
        guild = FakeGuild(id=GUILD_B)
        fake.dispatch_guild_join(guild)
        self.assertTrue(guild.left)
        fake.run_command(
            "allow_current", member=FakeMember(id=OWNER_ID),
            guild=guild)
        result = fake.dispatch_guild_join(guild)
        self.assertEqual(result.logs, ["許可サーバーです"])
        self.assertFalse(guild.left)

    def test_doctor_and_dry_run_mention_guild_leave(self):
        with tempfile.TemporaryDirectory() as tmp:
            bot_path = Path(tmp) / "bot.saba"
            bot_path.write_text(BASE, encoding="utf-8")
            checks = run_doctor(str(bot_path), env={})
            leave = [c for c in checks if c.name == "guild_leave"]
            self.assertEqual(len(leave), 1)
            self.assertEqual(leave[0].status, "warn")
        example = ROOT / "examples" / "guild-access.saba"
        out = io.StringIO()
        with redirect_stdout(out):
            code = main([
                "run", "--dry-run", str(example),
                "--command", "allowed"])
        self.assertEqual(code, 0)
        self.assertIn("guild_leave: enabled", out.getvalue())
        self.assertIn("history access_logs: limit 1000 shared",
                      out.getvalue())
        self.assertIn("env override: ALLOWED_GUILD_IDS",
                      out.getvalue())

    def test_hot_reload_toggle_requires_restart(self):
        source = (
            'bot "x" { intents guilds guild_leave enabled }\n'
            'command demo { description "x" reply "x" }\n')
        with tempfile.TemporaryDirectory() as tmp:
            bot_path = Path(tmp) / "bot.saba"
            bot_path.write_text(source, encoding="utf-8")
            reloader = ProgramReloader(str(bot_path))
            bot_path.write_text(
                source.replace("guild_leave enabled",
                               "guild_leave disabled"),
                encoding="utf-8")
            with self.assertRaises(SabaError) as caught:
                reloader.check_changed()
            self.assertIn("guild_leave の変更は",
                          caught.exception.format())


# 📌 共有履歴
class SharedHistoryTest(unittest.TestCase):
    def test_syntax_forms(self):
        for decl in (
                "history shared logs { limit 10 }",
                "history logs shared { limit 10 }",
                "history logs { shared limit 10 }"):
            program = parse_source(
                'bot "x" { intents guilds }\n' + decl + "\n"
                'command demo { description "x" reply "x" }\n')
            self.assertTrue(program.histories[0].shared, decl)
        program = parse_source(
            'bot "x" { intents guilds }\n'
            "history logs { limit 10 }\n"
            'command demo { description "x" reply "x" }\n')
        self.assertFalse(program.histories[0].shared)

    def test_two_bots_share_only_shared_history(self):
        fake_a, fake_b, _shared = make_pair()
        guild = FakeGuild(id=GUILD_A)
        member = FakeMember(id=OWNER_ID)
        self.assertEqual(
            fake_a.run_command(
                "record", member=member, guild=guild).replies,
            ["共有 1 / 専用 1"])
        # 💡 共有履歴は他Botからも見え、専用履歴は漏れない
        self.assertEqual(
            fake_b.run_command(
                "record", member=member, guild=guild).replies,
            ["共有 2 / 専用 1"])
        other_guild = FakeGuild(id=GUILD_B)
        self.assertEqual(
            fake_b.run_command(
                "record", member=member,
                guild=other_guild).replies,
            ["共有 1 / 専用 1"])

    def test_limit_mismatch_is_rejected(self):
        shared = MemoryStore()
        make_pair(shared=shared)
        bad = BASE.replace("limit 100\n}\nhistory private_logs",
                           "limit 200\n}\nhistory private_logs")
        with self.assertRaises(SabaError) as caught:
            FakeDiscord.from_source(
                bad, shared_store=shared, environ=dict(ENVIRON))
        text = caught.exception.format()
        self.assertIn("共有履歴 access_logs", text)
        self.assertIn("limit をそろえて", text)
        self.assertIn("行目", text)

    def test_sqlite_share_persist_and_prune(self):
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            source = BASE.replace("limit 100", "limit 3", 1)
            guild = FakeGuild(id=GUILD_A)
            member = FakeMember(id=OWNER_ID)
            fake_a = FakeDiscord.from_source(
                source, shared_store_path=shared_path,
                environ=dict(ENVIRON))
            fake_b = FakeDiscord.from_source(
                source, shared_store_path=shared_path,
                environ=dict(ENVIRON))
            for _ in range(3):
                fake_a.run_command(
                    "record", member=member, guild=guild)
            result = fake_b.run_command(
                "record", member=member, guild=guild)
            # 💡 共有側の上限3件で間引かれる
            self.assertEqual(result.replies, ["共有 3 / 専用 1"])
            fake_a.close()
            fake_b.close()
            fake_c = FakeDiscord.from_source(
                source, shared_store_path=shared_path,
                environ=dict(ENVIRON))
            self.assertEqual(
                fake_c.run_command(
                    "record", member=member, guild=guild).replies,
                ["共有 3 / 専用 1"])
            fake_c.close()
            conn = sqlite3.connect(shared_path)
            names = [row[0] for row in conn.execute(
                "SELECT DISTINCT name FROM sabalang_history")]
            conn.close()
            self.assertEqual(names, ["access_logs"])

    def test_shared_only_program_needs_no_private_store(self):
        program = parse_source("""
bot "x" { intents guilds }
history shared logs { limit 10 }
command demo {
  description "demo"
  guild_only
  append_record("logs", author, {note: "x"})
  reply "x"
}
""")
        self.assertTrue(has_shared_store(program))
        self.assertFalse(needs_private_store(program))
        # 💡 共有先未指定の実接続は起動エラー（接続しない）
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.dict(os.environ, {}, clear=True):
                with self.assertRaises(SabaError) as caught:
                    run_bot(
                        program, "dummy-token",
                        store_path=str(Path(tmp) / "a.db"))
        self.assertIn("SABA_SHARED_STORE_PATH",
                      caught.exception.format())
        self.assertIn("共有履歴", caught.exception.format())


# 📌 環境変数の上書き
class EnvOverrideCheckTest(unittest.TestCase):
    def test_override_requires_allow(self):
        message = check_error("""
bot "x" {
  intents guilds
  env {
    override "ALLOWED_GUILD_IDS"
  }
}
command demo {
  description "demo"
  let values = env_list("ALLOWED_GUILD_IDS")
  reply "{count(values)}"
}
""")
        self.assertIn("env allow にも書いてください", message)

    def test_secret_name_cannot_be_overridden(self):
        message = check_error("""
bot "x" {
  intents guilds
  env {
    allow "MY_API_KEY"
    override "MY_API_KEY"
  }
}
command demo {
  description "demo"
  reply "x"
}
""")
        self.assertIn("秘密情報らしい名前", message)

    def test_mutation_requires_override_declaration(self):
        message = check_error("""
bot "x" {
  intents guilds
  env {
    allow "ALLOWED_GUILD_IDS"
  }
}
command demo {
  description "demo"
  guild_only
  let updated = env_list_add("ALLOWED_GUILD_IDS", guild.id)
  reply "{count(updated)}"
}
""")
        self.assertIn("上書きが許可されていません", message)
        self.assertIn("読み取り専用", message)

    def test_owner_env_cannot_be_overridden(self):
        message = check_error("""
bot "x" {
  intents guilds
  owner_env "SABA_OWNER_ID"
  env {
    allow "SABA_OWNER_ID"
    override "SABA_OWNER_ID"
  }
}
command demo {
  description "demo"
  reply "x"
}
""")
        self.assertIn("owner_env の環境変数は", message)

    def test_non_literal_name_and_fn_collision(self):
        message = check_error(BASE.replace(
            'env_list_add("ALLOWED_GUILD_IDS", guild.id)',
            'env_list_add(guild.id, guild.id)'))
        self.assertIn("固定文字列", message)
        message = check_error(BASE + """
fn env_set(value: string) {
  return value
}
""")
        self.assertIn("組み込みと重なっています", message)


class EnvOverrideRunTest(unittest.TestCase):
    def test_add_remove_tombstone_and_reset_across_bots(self):
        fake_a, fake_b, _shared = make_pair()
        owner = FakeMember(id=OWNER_ID)
        guild_a = FakeGuild(id=GUILD_A)
        guild_b = FakeGuild(id=GUILD_B)
        # 💡 初期リストは環境変数の1件
        self.assertEqual(
            fake_b.run_command("allowed").replies, ["許可 1 件"])
        # 💡 追加は他Botへ即座に効く
        fake_a.run_command(
            "allow_current", member=owner, guild=guild_b)
        self.assertEqual(
            fake_b.run_command("allowed").replies, ["許可 2 件"])
        # 💡 初期リストの項目も削除印で無効化できる
        fake_a.run_command(
            "deny_current", member=owner, guild=guild_a)
        self.assertEqual(
            fake_b.run_command("allowed").replies, ["許可 1 件"])
        result = fake_b.dispatch_guild_join(guild_a)
        self.assertEqual(result.logs, ["退出します"])
        self.assertTrue(guild_a.left)
        # 💡 再追加で削除印が消える
        fake_a.run_command(
            "allow_current", member=owner, guild=guild_a)
        self.assertEqual(
            fake_b.run_command("allowed").replies, ["許可 2 件"])
        # 💡 reset で環境変数の初期リストへ戻る
        fake_a.run_command("reset_allowed", member=owner)
        self.assertEqual(
            fake_b.run_command("allowed").replies, ["許可 1 件"])
        # 💡 環境変数そのものは書き換わっていない
        self.assertEqual(
            fake_a.environ["ALLOWED_GUILD_IDS"], GUILD_A)

    def test_env_set_clear_and_empty_disable(self):
        fake_a, fake_b, _shared = make_pair()
        owner = FakeMember(id=OWNER_ID)
        self.assertEqual(
            fake_b.run_command("notify").replies, ["通知先 111"])
        result = fake_a.run_command(
            "set_notify", {"value": "999"}, member=owner)
        self.assertEqual(result.replies, ["通知先 999"])
        self.assertEqual(
            fake_b.run_command("notify").replies, ["通知先 999"])
        # 💡 空文字列への差し替えで初期値を無効化できる
        fake_a.run_command(
            "set_notify", {"value": ""}, member=owner)
        self.assertEqual(
            fake_b.run_command("notify").replies, ["通知先 "])
        # 💡 clear で環境変数の初期値へ戻る
        fake_a.run_command("clear_notify", member=owner)
        self.assertEqual(
            fake_b.run_command("notify").replies, ["通知先 111"])
        # 💡 記録には名前と操作だけが入り、値は入らない
        for action in result.env_overrides:
            self.assertEqual(
                action.details["name"], "NOTIFY_CHANNEL_ID")
            self.assertNotIn("999", str(action.details))
            self.assertNotIn("999", action.text)

    def test_without_override_env_is_read_only(self):
        source = """
bot "x" {
  intents guilds
  env {
    allow "ALLOWED_GUILD_IDS"
  }
}
command demo {
  description "demo"
  let values = env_list("ALLOWED_GUILD_IDS")
  reply ephemeral "{count(values)} 件"
}
"""
        fake = FakeDiscord.from_source(
            source, environ={"ALLOWED_GUILD_IDS": GUILD_A})
        self.assertEqual(fake.run_command("demo").replies, ["1 件"])
        self.assertIsNone(fake.shared_store)

    def test_item_validation(self):
        source = BASE.replace(
            'env_list_add("ALLOWED_GUILD_IDS", guild.id)',
            'env_list_add("ALLOWED_GUILD_IDS", "a b")')
        fake = FakeDiscord.from_source(
            source, shared_store=MemoryStore(),
            environ=dict(ENVIRON))
        with self.assertRaises(SabaError) as caught:
            fake.run_command(
                "allow_current", member=FakeMember(id=OWNER_ID),
                guild=FakeGuild(id=GUILD_A))
        self.assertIn("空白・カンマを含まない",
                      caught.exception.format())

    def test_sqlite_persist_and_concurrent_adds(self):
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            store = SqliteStore(shared_path)
            errors: list[BaseException] = []

            def work(index: int) -> None:
                try:
                    for number in range(25):
                        item = f"guild-{index}-{number}"
                        store.mutate_env_override(
                            "ALLOWED_GUILD_IDS",
                            lambda state, item=item: {
                                **state,
                                "add": [*state["add"], item],
                            })
                except BaseException as exc:  # 💡 失敗を集めて判定
                    errors.append(exc)

            threads = [
                threading.Thread(target=work, args=(index,))
                for index in range(4)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join()
            self.assertEqual(errors, [])
            state = store.get_env_override("ALLOWED_GUILD_IDS")
            self.assertEqual(len(state["add"]), 100)
            store.close()
            # 💡 再起動後も上書きが残る
            reopened = SqliteStore(shared_path)
            self.assertEqual(
                len(reopened.get_env_override(
                    "ALLOWED_GUILD_IDS")["add"]), 100)
            reopened.close()

    def test_run_bot_requires_shared_path_for_override(self):
        program = parse_source("""
bot "x" {
  intents guilds
  env {
    allow "ALLOWED_GUILD_IDS"
    override "ALLOWED_GUILD_IDS"
  }
}
command demo {
  description "demo"
  let values = env_list("ALLOWED_GUILD_IDS")
  reply "{count(values)}"
}
""")
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.dict(os.environ, {}, clear=True):
                with self.assertRaises(SabaError) as caught:
                    run_bot(
                        program, "dummy-token",
                        store_path=str(Path(tmp) / "a.db"))
        self.assertIn("env override", caught.exception.format())

    def test_doctor_lists_shared_targets_without_values(self):
        with tempfile.TemporaryDirectory() as tmp:
            bot_path = Path(tmp) / "bot.saba"
            bot_path.write_text(BASE, encoding="utf-8")
            checks = run_doctor(
                str(bot_path),
                env={"ALLOWED_GUILD_IDS": GUILD_A})
            shared = [c for c in checks if c.name == "共有store"]
            self.assertEqual(len(shared), 1)
            self.assertEqual(shared[0].status, "error")
            self.assertIn("history access_logs",
                          shared[0].message)
            self.assertIn("env override ALLOWED_GUILD_IDS",
                          shared[0].message)
            self.assertNotIn(GUILD_A, shared[0].message)


# 📌 サンプル
class ExampleTest(unittest.TestCase):
    def test_example_checks_and_tests(self):
        example = ROOT / "examples" / "guild-access.saba"
        program = parse_source(
            example.read_text(encoding="utf-8"), str(example))
        check_program(program)
        report = run_tests(str(example))
        self.assertEqual(
            report.failed, 0,
            [case.message for case in report.cases if not case.ok])
        fake = FakeDiscord.from_source(
            example.read_text(encoding="utf-8"),
            environ=dict(ENVIRON))
        guild = FakeGuild(id=GUILD_B)
        result = fake.dispatch_guild_join(guild)
        self.assertTrue(guild.left)
        self.assertEqual(len(result.guild_leaves), 1)


if __name__ == "__main__":
    unittest.main()
