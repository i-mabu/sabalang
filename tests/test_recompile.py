# 📌 再コンパイルのテスト
"""主要言語への再コンパイル生成を固定する。"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "src"))

from sabalang.errors import SabaError  # noqa: E402
from sabalang.loader import load_program  # noqa: E402
from sabalang.recompile import TARGETS, normalize_target, recompile  # noqa: E402


def _program(name="ir-bot.saba"):
    return load_program(str(ROOT / "examples" / name))


class RecompileTest(unittest.TestCase):
    def test_all_targets_generate(self):
        # 💡 7言語すべてで生成でき、宣言の見出しが入る
        with tempfile.TemporaryDirectory() as tmp:
            for target in TARGETS:
                out = Path(tmp) / target
                written = recompile(_program(), "ir-bot.saba",
                                    target, str(out))
                self.assertIn("README.md", written)
                readme = (out / "README.md").read_text(
                    encoding="utf-8")
                self.assertIn("DISCORD_TOKEN", readme)
                self.assertIn("command /point show", readme)
                self.assertIn("安全機構", readme)

    def test_aliases_and_unknown_target(self):
        self.assertEqual(normalize_target("ts"), "typescript")
        self.assertEqual(normalize_target("C#"), "csharp")
        with self.assertRaises(SabaError) as ctx:
            normalize_target("ruby")
        self.assertIn("対応していません", str(ctx.exception))
        self.assertIn("--to", str(ctx.exception))

    def test_nonempty_out_dir_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "out"
            out.mkdir()
            (out / "keep.txt").write_text("x", encoding="utf-8")
            with self.assertRaises(SabaError) as ctx:
                recompile(_program(), "ir-bot.saba", "node",
                          str(out))
            self.assertIn("--force", str(ctx.exception))
            # 💡 元のファイルは消えていない
            self.assertTrue((out / "keep.txt").is_file())

    def test_unsupported_syntax_stops_with_japanese_error(self):
        # 💡 IR未対応の構文は黙って落とさず日本語エラーで止める
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "bot.saba"
            # 💡 音声操作はIR対応済みのため、未対応の外部コマンドで確かめる
            source.write_text(
                'bot "x" {\n  intents guilds\n'
                '  external_commands {\n'
                '    allow "frame" command "/bin/echo" timeout 5\n'
                '  }\n}\n'
                'command c {\n  description "c"\n'
                '  let result = run_external("frame", ["hi"])\n'
                '  reply "{result.exit_code}"\n}\n',
                encoding="utf-8")
            program = load_program(str(source))
            with self.assertRaises(SabaError) as ctx:
                recompile(program, "bot.saba", "go",
                          str(Path(tmp) / "out"))
            message = str(ctx.exception)
            self.assertIn("対応していません", message)
            self.assertIn("IR.md", message)

    def test_python_and_node_dry_run_match(self):
        # 💡 生成物のdry-runが元の意味論と一致する
        node = shutil.which("node")
        self.assertIsNotNone(node, "node が必要です")
        with tempfile.TemporaryDirectory() as tmp:
            base = subprocess.run(
                [node, str(ROOT / "runtimes/node/saba-vm.mjs"),
                 self._ir_json(tmp), "--dry-run"],
                capture_output=True, text=True,
                encoding="utf-8", check=True)
            for target, command in (
                    ("python", [sys.executable, "bot.py"]),
                    ("node", [node, "bot.mjs"])):
                out = Path(tmp) / target
                recompile(_program(), "ir-bot.saba", target,
                          str(out))
                env = dict(os.environ)
                env["PYTHONPATH"] = str(ROOT / "src")
                result = subprocess.run(
                    command + ["--dry-run"], cwd=out, env=env,
                    capture_output=True, text=True,
                encoding="utf-8", check=True)
                self.assertEqual(
                    json.loads(base.stdout),
                    json.loads(result.stdout), target)
                self.assertEqual(base.stdout, result.stdout,
                                 target)

    def _ir_json(self, tmp):
        from sabalang.ir import compile_program
        path = Path(tmp) / "ir.json"
        path.write_text(json.dumps(compile_program(_program())),
                        encoding="utf-8")
        return str(path)


if __name__ == "__main__":
    unittest.main()
