# 📌 中間表現と各実行系のテスト
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from sabalang.errors import SabaError
from sabalang.ir import compile_program
from sabalang.ir_vm import IrVm
from sabalang.loader import load_program

ROOT = Path(__file__).resolve().parent.parent
CTX = {"bot": {"ping": 12, "uptime": 34},
       "member": {"mention": "@テスト"},
       "author": {"mention": "@テスト"}}


def _ir(name):
    return compile_program(load_program(str(ROOT / "examples" / name)))


class IrTest(unittest.TestCase):
    def test_ir_format_and_version(self):
        ir = _ir("ping.saba")
        self.assertEqual(ir["format"], "sabalang-ir")
        self.assertEqual(ir["version"], 5)
        self.assertEqual([c["name"] for c in ir["commands"]],
                         ["ping", "echo"])

    def test_ir_bot_owner_fields(self):
        # 💡 bot_owner_only判定用にIDと環境変数名だけを運ぶ
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "owner.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n'
                '  owner_env "SABA_OWNER_ID"\n}\n'
                'command own {\n  description "d"\n'
                '  bot_owner_only\n  reply "ok"\n}\n',
                encoding="utf-8")
            ir = compile_program(load_program(str(src)))
        self.assertEqual(ir["bot"]["owner_env"], "SABA_OWNER_ID")
        self.assertEqual(ir["bot"]["owner_ids"], [])
        self.assertTrue(ir["commands"][0]["bot_owner_only"])

    def test_ir_command_group_restriction_fields(self):
        # 💡 登録表示制御用にグループ制限をIRへ運ぶ
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "group.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n}\n'
                'command_group admin {\n'
                '  description "管理"\n'
                '  permission manage_guild\n'
                '  bot_permission ban_members\n'
                '  bot_owner_only\n'
                '  contexts guild\n'
                '  installs guild\n'
                '  guilds "300000000000000001"\n'
                '  only_in_channels "200000000000000001"\n'
                '  only_in_channel_env "ADMIN_CHANNEL_IDS"\n'
                '  command clear {\n'
                '    description "消す"\n'
                '    reply "ok"\n  }\n}\n',
                encoding="utf-8")
            ir = compile_program(load_program(str(src)))
        group = ir["command_groups"][0]
        self.assertEqual(group["permissions"], ["manage_guild"])
        self.assertEqual(group["bot_permissions"], ["ban_members"])
        self.assertTrue(group["bot_owner_only"])
        self.assertEqual(group["contexts"], ["guild"])
        self.assertEqual(group["installs"], ["guild"])
        self.assertEqual(group["guild_ids"],
                         ["300000000000000001"])
        self.assertEqual(group["channel_ids"],
                         ["200000000000000001"])
        self.assertEqual(group["channel_env"],
                         "ADMIN_CHANNEL_IDS")

    def test_python_vm_runs_ping_and_echo(self):
        vm = IrVm(_ir("ping.saba"))
        vm.run_handler("ready", CTX)
        vm.run_command("ping", {}, CTX)
        vm.run_command("echo", {"text": "やあ", "quiet": True}, CTX)
        self.assertEqual(vm.actions[0]["text"], "ログインしました")
        self.assertIn("pong（12ms", vm.actions[1]["text"])
        self.assertEqual(vm.actions[2], {
            "kind": "reply", "text": "やあ", "ephemeral": True})

    def test_python_vm_message_handler(self):
        vm = IrVm(_ir("greeting.saba"))
        ctx = dict(CTX)
        ctx["message"] = {"content": "おはよう",
                          "author": {"bot": False}}
        vm.run_handler("message", ctx)
        self.assertIn("おはようございます", vm.actions[0]["text"])

    def test_ir_rejects_unknown_version(self):
        ir = _ir("ping.saba")
        ir["version"] = 99
        with self.assertRaises(SabaError):
            IrVm(ir)

    def test_ir_layout_compiles_and_evaluates(self):
        # 💡 Components V2 layoutはIRへ保持して評価できる
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "x.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n}\n'
                'command pick {\n'
                '  description "選ぶ"\n'
                '  reply {\n'
                '    layout {\n'
                '      text "見出し"\n'
                '    }\n'
                '  }\n'
                '}\n',
                encoding="utf-8")
            ir = compile_program(load_program(str(src)))
            vm = IrVm(ir)
            vm.run_command("pick", {}, CTX)
            layout = vm.actions[-1]["layout"]
            self.assertEqual(layout["items"][0]["kind"], "text")
            self.assertEqual(
                layout["items"][0]["content"], "見出し")

    def test_ir_v4_select_poll_and_reference(self):
        ir = _ir("ir-bot.saba")
        self.assertEqual(ir["version"], 5)
        vm = IrVm(ir)
        vm.run_command("pick", {}, CTX)
        action = vm.actions[-1]
        self.assertEqual(action["selects"][0]["id"], "fruit")
        self.assertEqual(
            [o["value"] for o in action["selects"][0]["options"]],
            ["red", "blue"])
        vm.run_command("vote", {}, CTX)
        self.assertEqual(vm.actions[-1]["poll"]["question"],
                         "どちらがよいですか")
        self.assertEqual(
            len(vm.actions[-1]["poll"]["answers"]), 2)

    def test_ir_v4_trailing_reference_kept(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "x.saba"
            src.write_text(
                'bot "x" {\n'
                '  intents guilds, guild_messages, message_content\n'
                '}\n'
                'on message {\n'
                '  reply "返信です" reply_to message\n'
                '}\n', encoding="utf-8")
            ir = compile_program(load_program(str(src)))
            payload = ir["handlers"][0]["body"][0]["payload"]
            self.assertIsNotNone(payload["reference"])


    def test_ir_pure_builtins_and_assign_index(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "x.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n}\n'
                'command calc {\n'
                '  description "計算"\n'
                '  let data = {"upper": 1}\n'
                '  data["upper"] = upper(trim(" abc "))\n'
                '  let items = [3, 1, 2]\n'
                '  append(items, 4)\n'
                '  reply "{data.upper} {join(sort_list(items))} '
                '{round_number(2.5)} {percent(0.125)} {sum(items)} '
                '{duration_text(600)}"\n'
                '}\n', encoding="utf-8")
            ir = compile_program(load_program(str(src)))
            vm = IrVm(ir)
            vm.run_command("calc", {}, CTX)
            self.assertEqual(
                vm.actions[-1]["text"],
                "ABC 1、2、3、4 3 12.5% 10 10分")

    def test_ir_pages_payload(self):
        ir = _ir("panel.saba")
        vm = IrVm(ir)
        vm.run_command("guide", {}, CTX)
        self.assertTrue(
            any(a.get("pages") for a in vm.actions))

    def test_node_vm_matches_python(self):
        # 💡 nodeがない環境ではファイルの存在だけ確かめる
        vm_path = ROOT / "runtimes/node/saba-vm.mjs"
        self.assertTrue(vm_path.exists())
        if shutil.which("node") is None:
            return
        with tempfile.TemporaryDirectory() as tmp:
            ir_path = Path(tmp) / "ping.ir.json"
            ir_path.write_text(
                json.dumps(_ir("ping.saba"), ensure_ascii=False),
                encoding="utf-8")
            # 💡 空白を含むパスでも入口判定が働くことを確かめる
            # 💡 （Windowsのドライブ文字・区切り文字でも同じ要因）
            spaced = Path(tmp) / "node vm"
            spaced.mkdir()
            spaced_vm = spaced / "saba-vm.mjs"
            spaced_vm.write_bytes(vm_path.read_bytes())
            out = subprocess.run(
                ["node", str(spaced_vm), str(ir_path), "--dry-run"],
                capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(
                out.returncode, 0,
                f"stdout={out.stdout!r} stderr={out.stderr!r}")
            try:
                actions = json.loads(out.stdout)
            except json.JSONDecodeError:
                self.fail(
                    f"stdout={out.stdout!r} stderr={out.stderr!r}")
            self.assertEqual(actions[0]["text"], "ログインしました")
            self.assertIn("pong", actions[1]["text"])

    def test_node_vm_random_and_time_match_python(self):
        # 💡 dry-runの乱数と現在時刻は固定し、実行環境や
        # 💡 実行時刻でNode.jsとPythonの出力がぶれないこと
        vm_path = ROOT / "runtimes/node/saba-vm.mjs"
        if shutil.which("node") is None:
            return
        source = (
            'bot "x" {\n'
            '  intents guilds\n'
            '  timezone "UTC"\n'
            '}\n'
            'command demo {\n'
            '  description "乱数と時刻"\n'
            '  let current = now()\n'
            '  reply "{random_int(1, 6)} {choice([\\"a\\", \\"b\\"])} '
            '{chance(0.5)} {join(shuffle([1, 2, 3]), \\"-\\")} '
            '{today()} {current_time()} {current.hour} '
            '{timestamp()} {is_today(today())}"\n'
            '}\n')
        with tempfile.TemporaryDirectory() as tmp:
            src_path = Path(tmp) / "random-and-time.saba"
            src_path.write_text(source, encoding="utf-8")
            ir = compile_program(load_program(str(src_path)))
            ir_path = Path(tmp) / "random-and-time.ir.json"
            ir_path.write_text(
                json.dumps(ir, ensure_ascii=False),
                encoding="utf-8")
            out = subprocess.run(
                ["node", str(vm_path), str(ir_path), "--dry-run"],
                capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(
                out.returncode, 0,
                f"stdout={out.stdout!r} stderr={out.stderr!r}")
            self.assertEqual(
                json.loads(out.stdout),
                IrVm(ir).run_dry_run())

    def test_safety_mention_neutralized_and_step_limit(self):
        ir = _ir("ping.saba")
        vm = IrVm(ir)
        vm.run_command("echo", {"text": "@everyone やあ"}, CTX)
        self.assertNotIn("@everyone", vm.actions[0]["text"])
        loop = {"format": "sabalang-ir", "version": 3,
                "bot": {"name": "x", "intents": []},
                "handlers": [{"event": "ready", "line": 1, "body": [
                    {"op": "while", "line": 2,
                     "condition": {"kind": "literal", "value": True,
                                   "line": 2},
                     "body": [{"op": "log", "line": 3, "value": {
                         "kind": "literal", "value": "x",
                         "line": 3}}]}]}],
                "commands": [], "functions": []}
        with self.assertRaises(SabaError):
            IrVm(loop).run_handler("ready", CTX)

    def test_ir_bot_store_schedule_modal_group(self):
        # 💡 store・schedule・modal・command_groupがIRで動くこと
        ir = _ir("ir-bot.saba")
        self.assertEqual(len(ir["stores"]), 2)
        self.assertEqual(len(ir["schedules"]), 2)
        self.assertEqual(len(ir["modals"]), 1)
        self.assertEqual(ir["command_groups"][0]["name"], "point")
        ctx = dict(CTX)
        ctx["guild"] = {"id": "g1"}
        ctx["member"] = {"id": "m1", "mention": "@テスト"}
        ctx["message"] = {"content": "おはよう",
                          "author": {"bot": False}}
        vm = IrVm(ir)
        vm.run_handler("ready", ctx)
        vm.run_handler("message", ctx)
        vm.run_command("point show", {}, ctx)
        vm.run_command("feedback", {}, ctx)
        vm.run_modal("feedback", {"message": "よかった"}, ctx)
        vm.run_schedule("morning", ctx)
        vm.run_command("point reset", {}, ctx)
        vm.run_command("point show", {}, ctx)
        texts = [a.get("text", "") for a in vm.actions]
        self.assertIn("ポイント: 1", texts)
        self.assertIn("ポイント: 0", texts)
        self.assertEqual(vm.actions[3]["kind"], "show_modal")
        self.assertIn("ありがとうございます: よかった", texts)

    def test_ir_store_persists_to_host_file(self):
        # 💡 保存先はホスト指定時のみで、再起動相当でも残ること
        ir = _ir("ir-bot.saba")
        ctx = dict(CTX)
        ctx["guild"] = {"id": "g1"}
        ctx["member"] = {"id": "m1", "mention": "@テスト"}
        ctx["message"] = {"content": "おはよう",
                          "author": {"bot": False}}
        with tempfile.TemporaryDirectory() as tmp:
            path = str(Path(tmp) / "store.json")
            IrVm(ir, store_path=path).run_handler("message", ctx)
            vm = IrVm(ir, store_path=path)
            vm.run_command("point show", {}, ctx)
            self.assertEqual(vm.actions[0]["text"], "ポイント: 1")

    def test_ir_errors_suggest_close_names(self):
        vm = IrVm(_ir("ir-bot.saba"))
        with self.assertRaises(SabaError) as exc:
            vm.run_command("point sho", {}, CTX)
        self.assertIn("もしかして point show ですか",
                      str(exc.exception))
        with self.assertRaises(SabaError) as exc:
            vm.run_schedule("mornin", CTX)
        self.assertIn("もしかして morning ですか",
                      str(exc.exception))


    def test_ir_context_prefix_reminder_history_payload(self):
        ir = _ir("ir-bot.saba")
        self.assertEqual(len(ir["context_menus"]), 2)
        self.assertEqual(len(ir["prefix_commands"]), 1)
        self.assertEqual(len(ir["reminders"]), 1)
        self.assertEqual(len(ir["histories"]), 1)
        ctx = dict(CTX)
        ctx["guild"] = {"id": "g1"}
        ctx["member"] = {"id": "m1", "mention": "@テスト"}
        ctx["author"] = {"id": "m1", "mention": "@テスト"}
        ctx["channel"] = {"id": "c1"}
        ctx["target"] = {
            "id": "t1", "name": "テスト",
            "display_name": "テスト", "content": "引用元"}
        vm = IrVm(ir)
        vm.run_command("panel", {}, ctx)
        panel = vm.actions[-1]
        self.assertEqual(panel["embeds"][0]["title"], "操作パネル")
        self.assertEqual(panel["buttons"][0]["id"], "ir_yes")
        vm.run_context_menu("プロフィール", ctx, "context_user")
        vm.run_context_menu("引用する", ctx, "context_message")
        vm.run_prefix_command("e", {"text": "やあ"}, ctx)
        vm.run_command("remind_demo", {}, ctx)
        vm.run_reminder("water", ["水分補給の時間です"], ctx)
        texts = [a.get("text", "") for a in vm.actions]
        self.assertIn("テスト（テスト）さんです", texts)
        self.assertIn("引用: 引用元", texts)
        self.assertIn("echo: やあ", texts)
        self.assertIn("予約しました。未実行は 1 件です", texts)
        self.assertIn("@テスト 水分補給の時間です", texts)

    def test_node_vm_ir_bot_matches_python(self):
        vm_path = ROOT / "runtimes/node/saba-vm.mjs"
        if shutil.which("node") is None:
            return
        with tempfile.TemporaryDirectory() as tmp:
            ir_path = Path(tmp) / "ir-bot.ir.json"
            ir_path.write_text(
                json.dumps(_ir("ir-bot.saba"),
                           ensure_ascii=False),
                encoding="utf-8")
            out = subprocess.run(
                ["node", str(vm_path), str(ir_path), "--dry-run"],
                capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(
                out.returncode, 0,
                f"stdout={out.stdout!r} stderr={out.stderr!r}")
            actions = json.loads(out.stdout)
            texts = [a.get("text", "") for a in actions]
            self.assertIn("ポイント: 1", texts)
            self.assertTrue(any(
                a["kind"] == "show_modal" for a in actions))
            self.assertIn("echo: テスト", texts)
            self.assertTrue(any(
                a.get("embeds") for a in actions))
            self.assertTrue(any(
                a.get("buttons") for a in actions))

    def test_go_runtime_reads_same_ir(self):
        main_go = (ROOT / "runtimes/go/main.go").read_text(
            encoding="utf-8")
        self.assertIn("sabalang-ir", main_go)
        self.assertIn("Version", main_go)
        self.assertIn("--dry-run", main_go)
        self.assertIn("show_modal", main_go)
        # 💡 Goツールチェーンがある環境では実実行も確かめる
        if shutil.which("go") is None:
            return
        with tempfile.TemporaryDirectory() as tmp:
            ir_path = Path(tmp) / "ir-bot.ir.json"
            ir_path.write_text(
                json.dumps(_ir("ir-bot.saba"),
                           ensure_ascii=False),
                encoding="utf-8")
            out = subprocess.run(
                ["go", "run", ".", str(ir_path), "--dry-run"],
                cwd=ROOT / "runtimes/go",
                capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(
                out.returncode, 0,
                f"stdout={out.stdout!r} stderr={out.stderr!r}")
            actions = json.loads(out.stdout)
            texts = [a.get("text", "") for a in actions]
            self.assertIn("ポイント: 1", texts)
            self.assertIn("echo: テスト", texts)


    def test_other_language_runtimes_are_present(self):
        # 💡 他言語ランタイムと対応範囲表がそろっていること
        expected = [
            "runtimes/typescript/src/vm.ts",
            "runtimes/typescript/package-lock.json",
            "runtimes/csharp/Program.cs",
            "runtimes/java/SabaVm.java",
            "runtimes/rust/main.rs",
        ]
        for name in expected:
            self.assertTrue((ROOT / name).exists(), name)
        ir_doc = (ROOT / "IR.md").read_text(encoding="utf-8")
        for language in ("Python", "Node.js", "TypeScript", "Go",
                         "C#", "Java", "Rust"):
            self.assertIn(language, ir_doc)
        ci = (ROOT / ".github/workflows/ci.yml").read_text(
            encoding="utf-8")
        for job in ("typescript-runtime", "csharp-runtime",
                    "java-runtime", "rust-runtime", "go-runtime"):
            self.assertIn(job, ci)


if __name__ == "__main__":
    unittest.main()
