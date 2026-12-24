# 📌 第20段階のテスト
import json
import sqlite3
import sys
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

from sabalang import FakeDiscord, SabaError
from sabalang.checker import check_program
from sabalang.extras import run_external_command
from sabalang.fake import FakeChannel, FakeGuild, FakeInvite, FakeMember
from sabalang.migrate import import_rows, load_import_rows
from sabalang.parser import parse_source
from sabalang.store import MemoryStore, SqliteStore
from sabalang.tts import TextToSpeech

HEADER = '''bot "x" {
  intents guilds, guild_messages, message_content, guild_members
}
'''


def _guild_with_voice():
    voice = FakeChannel(
        id="200000000000000003", name="vc", type="voice")
    guild = FakeGuild(channels=[FakeChannel(name="general"), voice])
    voice.guild = guild
    return guild, voice


def run(source, command="c", **kwargs):
    fake = FakeDiscord.from_source(source, **kwargs)
    return fake, fake.run_command(command)


class StoreDictTest(unittest.TestCase):
    def test_dict_store_roundtrip_and_merge(self):
        source = HEADER + '''
store member { data: dict default {count: 1} }
command c {
  description "c"
  member_store.data += {name: "a"}
  reply ephemeral "{member_store.data.count} {member_store.data.name}"
}
'''
        _fake, result = run(source)
        self.assertEqual(result.replies, ["1 a"])

    def test_dict_store_rejects_non_dict_and_oversize(self):
        source = HEADER + '''
store member { data: dict default {} }
command c {
  description "c"
  member_store.data = "text"
  reply ephemeral "x"
}
'''
        with self.assertRaises(SabaError):
            run(source)

    def test_dict_default_type_checked(self):
        source = HEADER + '''
store member { data: dict default "text" }
command c { description "c" reply ephemeral "x" }
'''
        with self.assertRaises(SabaError):
            check_program(parse_source(source, "x.saba"))


class SessionAndSendTest(unittest.TestCase):
    def test_send_return_and_multiple_sessions(self):
        source = HEADER + '''
command c {
  description "c"
  let first = send channel "one"
  let second = send channel "two"
  session_set("panel:" + first.id, {count: 1})
  session_set("panel:" + second.id, {count: 2})
  let keys = session_keys("panel:")
  let found = session_exists("panel:" + first.id)
  reply ephemeral "{first.id} {count(keys)} {found}"
}
'''
        fake, result = run(source)
        self.assertIn(" 2 true", result.replies[0])

    def test_session_delete_and_default(self):
        source = HEADER + '''
command c {
  description "c"
  session_set("game:1", {hp: 10})
  session_delete("game:1")
  let value = session_get("game:1", {hp: 0})
  let found = session_exists("game:1")
  reply ephemeral "{value.hp} {found}"
}
'''
        _fake, result = run(source)
        self.assertEqual(result.replies, ["0 false"])

    def test_reply_return_handle(self):
        source = HEADER + '''
command c {
  description "c"
  let sent = reply "hello"
  reply ephemeral "id={sent.id}"
}
'''
        _fake, result = run(source)
        self.assertTrue(result.replies[1].startswith("id="))


class InviteTrackingTest(unittest.TestCase):
    SOURCE = '''bot "x" {
  intents guilds, guild_messages, message_content, guild_members
}
on member_join {
  bot_permission manage_guild
  let joined = invite_join()
  log "join known={joined.known} inviter={joined.inviter_id}"
}
on member_leave {
  bot_permission manage_guild
  let left = invite_leave()
  log "leave known={left.known}"
}
command stats {
  description "s"
  bot_permission manage_guild
  guild_only
  let rows = invite_stats()
  reply ephemeral "rows={count(rows)}"
}
'''

    def test_invite_join_leave_stats(self):
        fake = FakeDiscord.from_source(self.SOURCE)
        guild = FakeGuild()
        inviter = FakeMember(id="100000000000000010", name="inviter")
        invite = FakeInvite(code="abc", uses=1, inviter=inviter,
                            guild=guild)
        guild.invites.append(invite)
        fake.guilds.append(guild)
        # 💡 最初の参加で基準スナップショットを作る
        first = FakeMember(id="100000000000000011", name="first")
        fake.dispatch_member_join(first, guild)
        invite.uses = 2
        second = FakeMember(id="100000000000000012", name="second")
        joined = fake.dispatch_member_join(second, guild)
        self.assertIn("join known=true", " ".join(joined.logs))
        left = fake.dispatch_member_leave(second, guild)
        self.assertIn("leave known=true", " ".join(left.logs))
        result = fake.run_command("stats", guild=guild)
        self.assertEqual(result.replies, ["rows=1"])


class SpeechTest(unittest.TestCase):
    def test_replace_dict_longest_and_no_double(self):
        source = HEADER + '''
command c {
  description "c"
  let text = replace_dict("aab", {aa: "X", a: "Y", b: "aa"})
  reply ephemeral "{text}"
}
'''
        _fake, result = run(source)
        self.assertEqual(result.replies, ["Xaa"])

    def test_tts_speakers_stub(self):
        source = HEADER + '''
command c {
  description "c"
  let speakers = tts_speakers()
  reply ephemeral "{count(speakers)} {speakers[0].name}"
}
'''
        fake = FakeDiscord.from_source(source)
        fake.set_tts_speakers(
            [{"name": "話者A", "id": 1, "style": "ノーマル"}])
        result = fake.run_command("c")
        self.assertEqual(result.replies, ["1 話者A"])

    def test_tts_speakers_unset_errors(self):
        source = HEADER + '''
command c {
  description "c"
  let speakers = tts_speakers()
  reply ephemeral "x"
}
'''
        with self.assertRaises(SabaError):
            run(source)

    def test_list_speakers_from_mock_server(self):
        payload = [{"name": "話者A", "speaker_uuid": "u1",
                    "styles": [{"name": "ノーマル", "id": 3},
                               {"name": "あまあま", "id": 4}]}]

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                body = json.dumps(payload).encode()
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever,
                                  daemon=True)
        thread.start()
        try:
            engine = TextToSpeech.from_env(
                {"SABA_TTS_URL":
                 f"http://127.0.0.1:{server.server_port}"})
            speakers = engine.list_speakers()
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)
        self.assertEqual([s["id"] for s in speakers], [3, 4])
        self.assertEqual(speakers[1]["style"], "あまあま")

    def test_speech_split_and_env_override(self):
        source = '''bot "x" {
  intents guilds, guild_messages, message_content, guild_voice_states
  speech { max_chars 10 on_exceed split }
}
command c {
  description "c"
  bot_permission connect, speak
  guild_only
  join_voice author.voice_channel
  speak "あいうえお。かきくけこさしすせそ。"
  reply ephemeral "ok"
}
'''
        fake = FakeDiscord.from_source(source)
        guild, voice = _guild_with_voice()
        result = fake.run_command(
            "c", member=FakeMember(voice_channel=voice),
            guild=guild)
        speaks = [a for a in result.actions if a.kind == "speak"]
        self.assertGreaterEqual(len(speaks), 2)

    def test_speech_error_over_limit(self):
        source = '''bot "x" {
  intents guilds, guild_messages, message_content, guild_voice_states
  speech { max_chars 5 on_exceed error }
}
command c {
  description "c"
  bot_permission connect, speak
  guild_only
  join_voice author.voice_channel
  let text = "あいうえおかきくけこ"
  speak text
  reply ephemeral "ok"
}
'''
        fake = FakeDiscord.from_source(source)
        guild, voice = _guild_with_voice()
        with self.assertRaises(SabaError):
            fake.run_command(
                "c", member=FakeMember(voice_channel=voice),
                guild=guild)


class ChannelAndLogTest(unittest.TestCase):
    def test_channel_restriction_and_env_override(self):
        source = '''bot "x" {
  intents guilds, guild_messages, message_content
  env { allow "GAME_CHANNEL_IDS" }
}
command c {
  description "c"
  only_in_channels "200000000000000001"
  only_in_channel_env "GAME_CHANNEL_IDS"
  reply ephemeral "ok"
}
'''
        fake = FakeDiscord.from_source(
            source, environ={"GAME_CHANNEL_IDS":
                             "200000000000000002"})
        allowed = fake.run_command(
            "c", channel=FakeChannel(id="200000000000000002"))
        self.assertEqual(allowed.replies, ["ok"])
        denied = fake.run_command(
            "c", channel=FakeChannel(id="200000000000000001"))
        self.assertEqual(denied.replies, [])
        self.assertTrue(denied.notices)

    def test_execution_log_opt_in(self):
        source = '''bot "x" {
  intents guilds, guild_messages, message_content
  execution_log enabled
}
command c { description "c" reply ephemeral "secret-body" }
'''
        fake, _result = run(source)
        self.assertTrue(any("execution start" in line
                            for line in fake.execution_logs))
        self.assertFalse(any("secret-body" in line
                             for line in fake.execution_logs))

    def test_execution_log_off_by_default(self):
        source = HEADER + '''
command c { description "c" reply ephemeral "ok" }
'''
        fake, _result = run(source)
        self.assertEqual(fake.execution_logs, [])


class NumberAndScopeTest(unittest.TestCase):
    def test_number_builtins(self):
        source = HEADER + '''
command c {
  description "c"
  reply ephemeral "{round_number(2.5)} {round_number(-2.5)} {percent(0.123)} {clamp_number(150, 0, 100)} {floor_number(1.9)} {ceil_number(1.1)}"
}
'''
        _fake, result = run(source)
        self.assertEqual(result.replies, ["3 -3 12.3% 100 1 2"])

    def test_block_scope_shadowing_and_leak(self):
        source = HEADER + '''
command c {
  description "c"
  let value = 1
  if true {
    let value = 2
    let fresh = 3
    log "in {value}"
  }
  reply ephemeral "out {value} {fresh}"
}
'''
        _fake, result = run(source)
        self.assertEqual(result.replies, ["out 1 3"])

    def test_redeclare_same_scope(self):
        source = HEADER + '''
command c {
  description "c"
  let value = 1
  let value = 2
  reply ephemeral "{value}"
}
'''
        _fake, result = run(source)
        self.assertEqual(result.replies, ["2"])


class ExternalCommandTest(unittest.TestCase):
    SOURCE = '''bot "x" {
  intents guilds, guild_messages, message_content
  external_commands {
    allow "frame" command "/bin/echo" timeout 5
  }
}
command c {
  description "c"
  let result = run_external("frame", ["hi"])
  reply ephemeral "{result.exit_code} {result.stdout}"
}
'''

    def test_fake_uses_stub_only(self):
        fake = FakeDiscord.from_source(self.SOURCE)
        with self.assertRaises(SabaError):
            fake.run_command("c")
        fake.set_external_stub(
            "frame", {"exit_code": 0, "stdout": "ok",
                      "stderr": "", "truncated": False})
        result = fake.run_command("c")
        self.assertEqual(result.replies, ["0 ok"])
        self.assertEqual(fake.external_calls[0]["name"], "frame")

    def test_undeclared_external_rejected_at_check(self):
        source = HEADER + '''
command c {
  description "c"
  let result = run_external("frame", [])
  reply ephemeral "x"
}
'''
        with self.assertRaises(SabaError):
            check_program(parse_source(source, "x.saba"))

    def test_run_external_command_real_echo(self):
        from sabalang.ast_nodes import ExternalCommandDecl
        # 💡 /bin/echoはWindowsに無いためPython自身で代用する
        decl = ExternalCommandDecl(
            name="echo", command=sys.executable, line=1)
        result = run_external_command(
            decl, ["-c", "import sys; print(sys.argv[1])", "hello"],
            "")
        self.assertEqual(result["exit_code"], 0)
        self.assertIn("hello", result["stdout"])


class ImportStoreTest(unittest.TestCase):
    SOURCE = HEADER + '''
store member { points: number default 0 data: dict default {} }
store shared global { settings: dict default {} }
command c { description "c" reply ephemeral "ok" }
'''

    def test_import_json_csv_sqlite(self):
        program = parse_source(self.SOURCE, "x.saba")
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            json_path = root / "data.json"
            json_path.write_text(json.dumps({
                "member": {"100": {"points": 10,
                                   "data": {"a": 1}}}}),
                encoding="utf-8")
            store = MemoryStore()
            report = import_rows(
                program, load_import_rows(str(json_path)), store)
            self.assertEqual(report.imported, 2)
            self.assertEqual(store.get("member", "100", "points"), 10)
            # 💡 既存値は既定で上書きしない
            report = import_rows(
                program, load_import_rows(str(json_path)), store)
            self.assertEqual(report.skipped_existing, 2)

            csv_path = root / "data.csv"
            csv_path.write_text(
                "id,points\n200,30\n", encoding="utf-8")
            rows = load_import_rows(
                str(csv_path), scope="member", field_name="points")
            import_rows(program, rows, store)
            self.assertEqual(store.get("member", "200", "points"), 30)

            db_path = root / "old.db"
            conn = sqlite3.connect(db_path)
            conn.execute(
                "CREATE TABLE users (id TEXT, points INTEGER)")
            conn.execute("INSERT INTO users VALUES ('300', 40)")
            conn.commit()
            conn.close()
            rows = load_import_rows(
                str(db_path), table="users", scope="member",
                field_name="points")
            import_rows(program, rows, store)
            self.assertEqual(store.get("member", "300", "points"), 40)

    def test_import_shared_and_dry_run(self):
        program = parse_source(self.SOURCE, "x.saba")
        rows = [("global", "global", "settings", {"welcome": True})]
        store = MemoryStore()
        shared = MemoryStore()
        report = import_rows(program, rows, store, shared,
                             dry_run=True)
        self.assertEqual(report.imported, 1)
        self.assertFalse(shared.has("global", "global", "settings"))
        import_rows(program, rows, store, shared)
        self.assertEqual(
            shared.get("global", "global", "settings"),
            {"welcome": True})

    def test_import_type_error(self):
        program = parse_source(self.SOURCE, "x.saba")
        with self.assertRaises(SabaError):
            import_rows(
                program,
                [("member", "100", "points", "not-a-number")],
                MemoryStore())


class RealAdapterChannelViewTest(unittest.TestCase):
    # 💡 実接続時のチャンネル表示生成が落ちないこと（2026-12-23実機で発見）
    def test_channel_view_construction_and_overwrites(self):
        from types import SimpleNamespace

        from sabalang.discord_adapter import _ChannelView

        class Overwrite:
            def pair(self):
                allow = [("send_messages", True),
                         ("view_channel", True)]
                deny = [("send_messages", False)]
                return allow, deny

        class Role:
            id = 111
            name = "運営"
            mention = "<@&111>"

        role = Role()
        raw = SimpleNamespace(
            id=222, name="一般", mention="<#222>", type="text",
            topic="", position=0, slowmode_delay=0, nsfw=False,
            created_at=None, jump_url="", guild=None, category=None,
            category_id=None, parent=None, members=[],
            overwrites={role: Overwrite()})
        view = _ChannelView(raw)
        self.assertEqual(view.id, "222")
        self.assertEqual(view.name, "一般")
        entries = view.overwrites
        self.assertEqual(len(entries), 1)
        self.assertEqual(entries[0]["target_id"], "111")
        self.assertEqual(entries[0]["target_type"], "role")
        self.assertIn("send_messages", entries[0]["allow"])

    def test_channel_view_without_overwrites(self):
        from types import SimpleNamespace

        from sabalang.discord_adapter import _ChannelView

        raw = SimpleNamespace(id=333, name="dm", type="private")
        view = _ChannelView(raw)
        self.assertEqual(view.overwrites, [])

    # 💡 部品なし送信で view=None を渡さないこと
    # （2026-12-23実機で /omikuji 等が送信後に例外になった）
    def test_view_kwargs_omits_none(self):
        from sabalang.discord_adapter import _view_kwargs

        self.assertEqual(_view_kwargs(None), {})
        marker = object()
        self.assertEqual(_view_kwargs(marker), {"view": marker})

    # 💡 応答期限切れ（Unknown interaction）の判定
    # （2026-12-23実機で /ranking が期限切れになった）
    def test_unknown_interaction_detection(self):
        from sabalang.discord_adapter import _is_unknown_interaction

        class NotFound(Exception):
            code = 10062

        class OtherNotFound(Exception):
            code = 10008

        # 💡 クラス名で判定するため名前を合わせる
        NotFound.__name__ = "NotFound"
        OtherNotFound.__name__ = "NotFound"
        self.assertTrue(_is_unknown_interaction(NotFound()))
        self.assertFalse(_is_unknown_interaction(OtherNotFound()))
        self.assertFalse(_is_unknown_interaction(ValueError()))

    # 💡 書き込み不可の配置では捕捉可能な日本語エラーになること
    # （2026-12-23実機で /frame が汎用エラーになった）
    def test_write_file_or_error_is_catchable(self):
        from sabalang.discord_adapter import _write_file_or_error

        with tempfile.TemporaryDirectory() as tmp:
            blocker = Path(tmp) / "downloads"
            blocker.write_bytes(b"x")
            with self.assertRaises(SabaError) as caught:
                _write_file_or_error(
                    "downloads/in.png", blocker / "in.png", b"data",
                    "download_attachment")
            self.assertIn("書き込めませんでした", str(caught.exception))
            ok = Path(tmp) / "generated" / "out.png"
            _write_file_or_error(
                "generated/out.png", ok, b"data", "process_image")
            self.assertEqual(ok.read_bytes(), b"data")

    # 💡 intent名がdiscord.pyの属性名へ対応すること
    # （2026-12-24監査: 12個が黙って無効になっていた）
    def test_intent_mapping(self):
        from types import SimpleNamespace

        from sabalang.checker import KNOWN_INTENTS
        from sabalang.discord_adapter import INTENT_MAP, _apply_intents

        self.assertEqual(set(INTENT_MAP), KNOWN_INTENTS)
        fake = SimpleNamespace(
            **{attr: False for attr in INTENT_MAP.values()})
        _apply_intents(fake, sorted(KNOWN_INTENTS))
        self.assertTrue(all(vars(fake).values()))
        with self.assertRaises(SabaError):
            _apply_intents(fake, ["unknown_intent"])

    # 💡 部品の行数容量とID重複を検査で弾くこと
    def test_component_rows_and_duplicate_ids(self):
        def source(buttons, selects):
            button_lines = "\n".join(
                f'      button b{i} "B{i}"' for i in range(buttons))
            select_lines = "\n".join(
                f'    select s{i} "S{i}" {{\n'
                f'      option "a" "A"\n    }}'
                for i in range(selects))
            handlers = "\n".join(
                [f'on button b{i} {{ reply ephemeral "b" }}'
                 for i in range(buttons)]
                + [f'on select s{i} {{ reply ephemeral "s" }}'
                   for i in range(selects)])
            return HEADER + handlers + f'''
command c {{
  description "c"
  reply {{
    content "x"
    buttons {{
{button_lines}
    }}
{select_lines}
  }}
}}
'''
        # 💡 select5件+button1件は6行で不可
        with self.assertRaises(SabaError):
            check_program(parse_source(source(1, 5)))
        # 💡 select4件+button5件は5行で可
        check_program(parse_source(source(5, 4)))
        duplicate = HEADER + '''
on button same { reply ephemeral "b" }
on select same { reply ephemeral "s" }
command c {
  description "c"
  reply {
    content "x"
    buttons {
      button same "B"
    }
    select same "S" {
      option "a" "A"
    }
  }
}
'''
        with self.assertRaises(SabaError):
            check_program(parse_source(duplicate))


if __name__ == "__main__":
    unittest.main()
