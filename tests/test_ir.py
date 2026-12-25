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
        self.assertEqual(ir["version"], 1)
        self.assertEqual([c["name"] for c in ir["commands"]],
                         ["ping", "echo"])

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

    def test_ir_unsupported_is_japanese_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "x.saba"
            src.write_text(
                'bot "x" {\n  intents guilds\n}\n'
                'store guild {\n  points: integer\n}\n',
                encoding="utf-8")
            with self.assertRaises(SabaError) as exc:
                compile_program(load_program(str(src)))
            self.assertIn("中間表現", str(exc.exception))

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
            # （Windowsのドライブ文字・区切り文字でも同じ要因）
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

    def test_safety_mention_neutralized_and_step_limit(self):
        ir = _ir("ping.saba")
        vm = IrVm(ir)
        vm.run_command("echo", {"text": "@everyone やあ"}, CTX)
        self.assertNotIn("@everyone", vm.actions[0]["text"])
        loop = {"format": "sabalang-ir", "version": 1,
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

    def test_go_runtime_reads_same_ir(self):
        main_go = (ROOT / "runtimes/go/main.go").read_text(
            encoding="utf-8")
        self.assertIn("sabalang-ir", main_go)
        self.assertIn("Version", main_go)


if __name__ == "__main__":
    unittest.main()
