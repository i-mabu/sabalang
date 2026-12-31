# 📌 第16段階（Bot間DB共有・共有store）のテスト
"""shared store の検証（#8）。実Discordへは接続しない。"""

import io
import os
import sqlite3
import stat
import tempfile
import threading
import time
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
from sabalang.ops import run_doctor
from sabalang.store import StoreScopeView

ROOT = Path(__file__).resolve().parent.parent

BOT_A = """
bot "bota" {
  intents guilds, guild_messages, message_content
}
store member {
  points: number default 0 shared
  memo: string default ""
}
store shared guild {
  total: number default 0
}
command earn {
  description "獲得"
  member_store.points += 3
  guild_store.total += 3
  reply ephemeral "{member_store.points}/{guild_store.total}"
}
command show {
  description "確認"
  reply ephemeral "{member_store.points}/{guild_store.total}/{member_store.memo}"
}
command memo {
  description "メモ"
  member_store.memo = "aだけ"
  reply ephemeral "書きました"
}
command spend {
  description "消費"
  member_store.points -= 1
  reply ephemeral "{member_store.points}"
}
command ranking {
  description "順位"
  guild_only
  let rows = top_members("points", 5)
  let total = store_sum("member", "points")
  reply ephemeral "{count(rows)}件 合計{total}"
}
"""

BOT_B = """
bot "botb" {
  intents guilds, guild_messages, message_content
}
store shared member {
  points: number default 0
  wins: number default 0
}
store guild {
  total: number default 0 shared
}
command show {
  description "確認"
  reply ephemeral "{member_store.points}/{guild_store.total}/{member_store.wins}"
}
command win {
  description "勝利"
  member_store.wins += 1
  member_store.points += 10
  reply ephemeral "{member_store.points}"
}
command reset_points {
  description "初期化"
  reset member_store.points
  reply ephemeral "{member_store.points}"
}
"""


def make_pair(**kwargs):
    guild = FakeGuild(id="100000000000000010")
    member = FakeMember(id="100000000000000011", name="member")
    fake_a = FakeDiscord.from_source(BOT_A, **kwargs)
    fake_b = FakeDiscord.from_source(BOT_B, **kwargs)
    return fake_a, fake_b, guild, member


class SharedSyntaxTest(unittest.TestCase):
    def test_declaration_and_field_forms(self):
        program = parse_source(BOT_A)
        check_program(program)
        member_decl, guild_decl = program.stores
        self.assertFalse(member_decl.shared)
        self.assertTrue(member_decl.fields[0].shared)
        self.assertFalse(member_decl.fields[1].shared)
        self.assertTrue(guild_decl.shared)
        # 💡 shared は default の前でも後でも書ける
        other = parse_source(
            'bot "x" { intents guilds }\n'
            "store member shared {\n"
            "  points: number shared default 0\n"
            "}\n")
        self.assertTrue(other.stores[0].shared)
        self.assertTrue(other.stores[0].fields[0].shared)

    def test_field_named_shared_still_works(self):
        # 💡 既存の項目名 shared を壊さない
        fake = FakeDiscord.from_source(
            'bot "x" { intents guilds, guild_messages, '
            "message_content }\n"
            "store member {\n  shared: number default 1\n}\n"
            'command show { description "x" '
            'reply ephemeral "{member_store.shared}" }\n')
        guild = FakeGuild()
        member = FakeMember(id="1")
        self.assertEqual(
            fake.run_command("show", member=member,
                             guild=guild).replies, ["1"])

    def test_bad_scope_error_mentions_shared_form(self):
        with self.assertRaises(SabaError) as caught:
            parse_source(
                'bot "x" { intents guilds }\n'
                "store shared channel {\n"
                "  points: number default 0\n}\n")
        self.assertIn("store shared member", caught.exception.format())


class SharedMemoryTest(unittest.TestCase):
    def test_two_bots_share_only_shared_fields(self):
        shared = MemoryStore()
        fake_a, fake_b, guild, member = make_pair(shared_store=shared)
        self.assertEqual(
            fake_a.run_command("earn", member=member,
                               guild=guild).replies, ["3/3"])
        # 💡 points と total は共有され、wins は片方だけの共有項目
        self.assertEqual(
            fake_b.run_command("show", member=member,
                               guild=guild).replies, ["3/3/0"])
        self.assertEqual(
            fake_b.run_command("win", member=member,
                               guild=guild).replies, ["13"])
        self.assertEqual(
            fake_a.run_command("spend", member=member,
                               guild=guild).replies, ["12"])
        # 💡 memo はBot専用のまま（他Botへ漏れない）
        fake_a.run_command("memo", member=member, guild=guild)
        self.assertEqual(
            fake_a.run_command("show", member=member,
                               guild=guild).replies, ["12/3/aだけ"])
        # 💡 reset も共有側へ効く
        fake_b.run_command("reset_points", member=member, guild=guild)
        self.assertEqual(
            fake_a.run_command("show", member=member,
                               guild=guild).replies, ["0/3/aだけ"])
        fake_a.close()
        fake_b.close()
        # 💡 注入した共有側は close で閉じない
        self.assertEqual(
            shared.get("guild", guild.id, "total"), 3)

    def test_aggregate_reads_shared_backend(self):
        shared = MemoryStore()
        fake_a, fake_b, guild, member = make_pair(shared_store=shared)
        fake_b.run_command("win", member=member, guild=guild)
        other = FakeMember(id="100000000000000012", name="other")
        fake_a.run_command("earn", member=other, guild=guild)
        self.assertEqual(
            fake_a.run_command("ranking", member=member,
                               guild=guild).replies, ["2件 合計13"])

    def test_without_injection_each_fake_is_isolated(self):
        # 💡 dry-run / テストの既定はメモリ内。注入しなければ
        # 💡 Bot同士では共有されない
        fake_a, fake_b, guild, member = make_pair()
        fake_a.run_command("earn", member=member, guild=guild)
        self.assertEqual(
            fake_b.run_command("show", member=member,
                               guild=guild).replies, ["0/0/0"])

    def test_missing_shared_backend_is_japanese_error(self):
        program = parse_source(BOT_A)
        view = StoreScopeView(MemoryStore(), program.stores[0], "g:m")
        with self.assertRaises(SabaError) as caught:
            view.get_field("points", 3, "bot.saba")
        text = caught.exception.format()
        self.assertIn("bot.saba:3", text)
        self.assertIn("SABA_SHARED_STORE_PATH", text)
        # 💡 共有でない項目は共有側なしでも読める
        self.assertEqual(view.get_field("memo"), "")


class SharedSchemaTest(unittest.TestCase):
    def test_type_mismatch_rejected_at_startup(self):
        shared = MemoryStore()
        FakeDiscord.from_source(BOT_A, shared_store=shared)
        bad = BOT_B.replace("points: number default 0",
                            'points: string default ""')
        with self.assertRaises(SabaError) as caught:
            FakeDiscord.from_source(bad, shared_store=shared)
        text = caught.exception.format()
        self.assertIn("共有store member.points", text)
        self.assertIn("登録済み: number default 0", text)
        self.assertIn("行目", text)

    def test_default_mismatch_rejected_at_startup(self):
        shared = MemoryStore()
        FakeDiscord.from_source(BOT_A, shared_store=shared)
        bad = BOT_B.replace("points: number default 0",
                            "points: number default 5")
        with self.assertRaises(SabaError) as caught:
            FakeDiscord.from_source(bad, shared_store=shared)
        self.assertIn("型と default をそろえて",
                      caught.exception.format())

    def test_extra_fields_and_same_definition_are_ok(self):
        shared = MemoryStore()
        make_pair(shared_store=shared)
        # 💡 同じ定義の再登録（再起動）も通る
        make_pair(shared_store=shared)


class SharedSqliteTest(unittest.TestCase):
    def test_two_connections_share_file_and_persist(self):
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            private_a = str(Path(tmp) / "a.db")
            guild = FakeGuild(id="100000000000000010")
            member = FakeMember(id="100000000000000011")
            fake_a = FakeDiscord.from_source(
                BOT_A, store_path=private_a,
                shared_store_path=shared_path)
            fake_b = FakeDiscord.from_source(
                BOT_B, shared_store_path=shared_path)
            fake_a.run_command("earn", member=member, guild=guild)
            self.assertEqual(
                fake_b.run_command("show", member=member,
                                   guild=guild).replies, ["3/3/0"])
            fake_a.close()
            fake_b.close()
            # 💡 再起動後も残る
            fake_c = FakeDiscord.from_source(
                BOT_B, shared_store_path=shared_path)
            self.assertEqual(
                fake_c.run_command("show", member=member,
                                   guild=guild).replies, ["3/3/0"])
            fake_c.close()
            # 💡 共有項目はBot専用ファイルへ入らない
            conn = sqlite3.connect(private_a)
            fields = [row[0] for row in conn.execute(
                "SELECT field FROM sabalang_store")]
            conn.close()
            self.assertNotIn("points", fields)
            self.assertNotIn("total", fields)
            if os.name == "posix":
                mode = stat.S_IMODE(Path(shared_path).stat().st_mode)
                self.assertEqual(mode, 0o600)
            conn = sqlite3.connect(shared_path)
            journal = conn.execute("PRAGMA journal_mode").fetchone()[0]
            conn.close()
            self.assertEqual(journal.lower(), "wal")

    def test_schema_mismatch_across_connections(self):
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            first = SqliteStore(shared_path)
            first.register_shared_schema(parse_source(BOT_A).stores)
            first.close()
            bad = BOT_B.replace("total: number default 0 shared",
                                "total: number default 1 shared")
            with self.assertRaises(SabaError):
                FakeDiscord.from_source(
                    bad, shared_store_path=shared_path)

    def test_concurrent_adds_do_not_lose_updates(self):
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            guild = FakeGuild(id="100000000000000010")
            member = FakeMember(id="100000000000000011")
            fakes = [
                FakeDiscord.from_source(
                    BOT_A, shared_store_path=shared_path)
                for _ in range(4)]
            errors: list[BaseException] = []

            def work(fake: FakeDiscord) -> None:
                try:
                    for _ in range(25):
                        fake.run_command(
                            "earn", member=member, guild=guild)
                except BaseException as exc:  # 💡 失敗を集めて判定
                    errors.append(exc)

            threads = [threading.Thread(target=work, args=(fake,))
                       for fake in fakes]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join()
            self.assertEqual(errors, [])
            # 💡 4Bot × 25回 × 3ポイント。競合で消えていない
            self.assertEqual(
                fakes[0].run_command("show", member=member,
                                     guild=guild).replies,
                ["300/300/"])
            for fake in fakes:
                fake.close()

    def test_add_waits_for_other_writer(self):
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            store = SqliteStore(shared_path)
            decl = parse_source(BOT_A).stores[0]
            field_decl = decl.fields[0]
            # 💡 他プロセス相当の書き込みロックを先に取る
            blocker = sqlite3.connect(
                shared_path, timeout=5.0, check_same_thread=False)
            blocker.execute("BEGIN IMMEDIATE")
            blocker.execute(
                "INSERT INTO sabalang_store "
                "(scope, scope_id, field, value) VALUES (?, ?, ?, ?)",
                ("member", "g:m", "points", "7"))

            def release() -> None:
                time.sleep(0.3)
                blocker.execute("COMMIT")
                blocker.close()

            thread = threading.Thread(target=release)
            thread.start()
            # 💡 busy_timeout と再試行で待ってから加算できる
            self.assertEqual(
                store.add("member", "g:m", field_decl, 5), 12)
            thread.join()
            store.close()

    def test_string_append_is_atomic_and_validated(self):
        shared = MemoryStore()
        source = (
            'bot "x" { intents guilds, guild_messages, '
            "message_content }\n"
            "store global {\n"
            '  log_text: string default "" shared\n}\n'
            'command add { description "x" '
            'global_store.log_text += "あ" '
            'reply ephemeral "{global_store.log_text}" }\n')
        fake_a = FakeDiscord.from_source(source, shared_store=shared)
        fake_b = FakeDiscord.from_source(source, shared_store=shared)
        fake_a.run_command("add")
        self.assertEqual(fake_b.run_command("add").replies, ["ああ"])


class SharedStartupTest(unittest.TestCase):
    def test_run_bot_requires_shared_path(self):
        program = parse_source(BOT_A)
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.dict(os.environ, {}, clear=True):
                with self.assertRaises(SabaError) as caught:
                    run_bot(program, "dummy-token",
                            store_path=str(Path(tmp) / "a.db"))
        self.assertIn("SABA_SHARED_STORE_PATH",
                      caught.exception.format())

    def test_run_bot_accepts_env_shared_path(self):
        program = parse_source(BOT_A)
        with tempfile.TemporaryDirectory() as tmp:
            env = {"SABA_SHARED_STORE_PATH": str(
                Path(tmp) / "shared.db")}
            # 💡 実Discordへは接続しない。ログイン失敗を差し替えて、
            # 💡 共有storeの指定が通った先で止まることだけを見る
            try:
                import discord
            except ImportError:
                discord = None
            patches = [mock.patch.dict(os.environ, env, clear=True)]
            if discord is not None:
                patches.append(mock.patch.object(
                    discord.Client, "run",
                    side_effect=discord.LoginFailure("dummy")))
            for patcher in patches:
                patcher.start()
            try:
                with self.assertRaises(SabaError) as caught:
                    run_bot(program, "dummy-token",
                            store_path=str(Path(tmp) / "a.db"))
            finally:
                for patcher in reversed(patches):
                    patcher.stop()
            # 💡 共有storeの指定は通り、次の段階（discord.py の
            # 💡 有無かログイン）で止まる
            self.assertNotIn("共有store（shared",
                             caught.exception.format())

    def test_doctor_reports_shared_store(self):
        with tempfile.TemporaryDirectory() as tmp:
            bot_path = Path(tmp) / "bot.saba"
            bot_path.write_text(BOT_A, encoding="utf-8")
            checks = run_doctor(str(bot_path), env={})
            shared = [c for c in checks if c.name == "共有store"]
            self.assertEqual(len(shared), 1)
            self.assertEqual(shared[0].status, "error")
            self.assertIn("member.points", shared[0].message)
            checks = run_doctor(str(bot_path), env={
                "SABA_SHARED_STORE_PATH": str(
                    Path(tmp) / "shared.db")})
            shared = [c for c in checks if c.name == "共有store"]
            self.assertEqual(shared[0].status, "ok")

    def test_cli_dry_run_shared_store_persists(self):
        example = ROOT / "examples" / "shared-points.saba"
        with tempfile.TemporaryDirectory() as tmp:
            shared_path = str(Path(tmp) / "shared.db")
            for expected in ("合計 10", "合計 20"):
                out = io.StringIO()
                with redirect_stdout(out):
                    code = main([
                        "run", "--dry-run", str(example),
                        "--shared-store", shared_path,
                        "--command", "earn"])
                self.assertEqual(code, 0)
                self.assertIn(expected, out.getvalue())
                self.assertIn("shared store:", out.getvalue())

    def test_example_checks_and_tests(self):
        example = ROOT / "examples" / "shared-points.saba"
        program = parse_source(
            example.read_text(encoding="utf-8"), str(example))
        check_program(program)
        fake = FakeDiscord(program)
        self.assertEqual(
            fake.run_command("earn").replies,
            ["10ポイント獲得しました（合計 10）"])


if __name__ == "__main__":
    unittest.main()
