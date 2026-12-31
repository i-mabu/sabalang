# 📌 IR v5ホスト境界のテスト
import json
import sqlite3
import tempfile
import unittest
from pathlib import Path

from sabalang.errors import SabaError
from sabalang.ir import compile_program
from sabalang.ir_vm import IrVm
from sabalang.loader import load_program

ROOT = Path(__file__).resolve().parent.parent


def _ir(name="ir-v5-bot.saba"):
    return compile_program(load_program(str(ROOT / "examples" / name)))


class IrV5Test(unittest.TestCase):
    def test_safety_declarations_are_kept(self):
        ir = _ir()
        self.assertEqual(ir["version"], 5)
        self.assertTrue(ir["bot"]["guild_leave"])
        self.assertEqual(ir["bot"]["env_allow"],
                         ["SABA_ALLOWED_GUILD_IDS",
                          "SABA_API_BASE_URL"])
        self.assertEqual(ir["bot"]["env_override"],
                         ["SABA_ALLOWED_GUILD_IDS"])
        self.assertEqual(ir["bot"]["http_allow_hosts"],
                         ["api.example.com"])

    def test_dry_run_host_effects_are_deterministic(self):
        actions = IrVm(_ir()).run_dry_run()
        kinds = [a["kind"] for a in actions]
        self.assertIn("host_call", kinds)
        self.assertIn("action", kinds)
        leave = [a for a in actions
                 if a["kind"] == "action"
                 and a["name"] == "leave_guild"]
        self.assertEqual(len(leave), 1)
        self.assertEqual(actions, IrVm(_ir()).run_dry_run())

    def test_env_allow_and_secret_names_fail_closed(self):
        ir = _ir()
        ir["commands"][0]["body"] = [{
            "op": "expr", "line": 1,
            "value": {"kind": "call", "name": "env", "line": 1,
                      "args": [{"kind": "literal",
                                "value": "DISCORD_TOKEN",
                                "line": 1}]}}]
        with self.assertRaises(SabaError):
            IrVm(ir).run_command("host", {}, {"guild": {"id": "1"}})

    def test_http_allow_host_is_checked_in_dry_run(self):
        ir = _ir()
        vm = IrVm(ir)
        vm._dry_run = True
        with self.assertRaises(SabaError):
            vm._host_builtin(
                "http_get", ["https://evil.example.net/x"], {}, 1)

    def test_sqlite_store_round_trip(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = str(Path(tmp) / "store.db")
            shared = str(Path(tmp) / "shared.db")
            vm = IrVm(_ir(), store_path=store,
                      shared_store_path=shared)
            vm.run_dry_run()
            conn = sqlite3.connect(store)
            rows = conn.execute(
                "SELECT scope, field, value FROM sabalang_store"
            ).fetchall()
            conn.close()
            self.assertTrue(rows)
            self.assertTrue(Path(shared).exists())

    def test_index_and_catch_match_native_semantics(self):
        # 💡 添字は欠けたキー・範囲外・None対象で日本語エラーになり、
        # 💡 catch変数は {message, line, filename} で受ける
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "index.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n}\n'
                'command demo {\n  description "添字"\n'
                '  try {\n'
                '    let items = [10, 20]\n'
                '    reply "{items[-1]}"\n'
                '    reply "{items[5]}"\n'
                '  } catch error {\n'
                '    reply "捕まえた: {error.message}"\n'
                '  }\n'
                '  try {\n'
                '    throw "だめでした"\n'
                '  } catch error {\n'
                '    reply "throw: {error.message}"\n'
                '  }\n'
                '}\n',
                encoding="utf-8")
            ir = compile_program(load_program(str(src)))
            actions = IrVm(ir).run_dry_run()
            texts = [a.get("text") for a in actions
                     if a["kind"] == "reply"]
            self.assertEqual(texts, [
                "20",
                "捕まえた: 添字 5 は範囲外です（2件）。",
                "throw: だめでした",
            ])

    def test_voice_action_compiles_to_action_op(self):
        # 💡 音声操作は action として保持し、実接続は
        # 💡 音声サイドカーへ委譲する（VOICE_SIDECAR.md）
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "voice.saba"
            src.write_text(
                'bot "x" {\n  intents guilds, guild_voice_states\n}\n'
                'command join {\n  description "入る"\n'
                '  guild_only\n'
                '  option channel: voice_channel {\n'
                '    description "接続先"\n    required\n  }\n'
                '  join_voice channel\n}\n',
                encoding="utf-8")
            ir = compile_program(load_program(str(src)))
            stmt = ir["commands"][0]["body"][0]
            self.assertEqual(stmt["op"], "action")
            self.assertEqual(stmt["name"], "join_voice")
            actions = IrVm(ir).run_dry_run()
            self.assertEqual(actions[0]["name"], "join_voice")
            self.assertEqual(actions[0]["channel_id"],
                             "dry-run-voice-channel")

    def test_dry_run_typed_dummy_values(self):
        # 💡 型付きdummy options・selected_*・モーダル値が
        # 💡 Rust単体版のdry-runと同じ値になること
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "typed.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n}\n'
                'command demo {\n  description "型付き"\n'
                '  option amount: number {\n'
                '    description "量"\n    required\n  }\n'
                '  option fruit: string {\n'
                '    description "果物"\n    required\n'
                '    choices {\n      choice "Apple" "apple"\n    }\n  }\n'
                '  option target: member {\n'
                '    description "対象"\n    required\n  }\n'
                '  option file: attachment {\n'
                '    description "添付"\n    required\n  }\n'
                '  reply "{amount} {fruit} {target.mention} '
                '{file.filename} {join(target.role_names, \\\",\\\")}"\n'
                '}\n'
                'on select picker {\n'
                '  reply "{selected} {selected_count} '
                '{join(selected_items, \\\",\\\")} '
                '{join(selected_ids, \\\",\\\")}"\n'
                '}\n'
                'modal form {\n  title "申請"\n'
                '  field category {\n    label "分類"\n'
                '    type select\n    required\n'
                '    option "bug" "不具合"\n  }\n'
                '  field assignee {\n    label "担当"\n'
                '    type user_select\n    required\n  }\n'
                '}\n'
                'on modal form {\n'
                '  reply "{category} {join(category_values, \\\",\\\")} '
                '{assignee.mention}"\n'
                '}\n',
                encoding="utf-8")
            ir = compile_program(load_program(str(src)))
            actions = IrVm(ir).run_dry_run()
            texts = [a.get("text") for a in actions
                     if a["kind"] == "reply"]
            self.assertEqual(texts, [
                "1 apple @テスト test.png ",
                "テスト 1 テスト テスト",
                "bug bug @テスト",
            ])


if __name__ == "__main__":
    unittest.main()
