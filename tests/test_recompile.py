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
from sabalang.recompile import (  # noqa: E402
    TARGETS,
    normalize_target,
    recompile,
)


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

    def test_external_commands_recompile_to_go(self):
        # 💡 外部コマンド宣言とrun_externalはIR対応済みで、
        # 💡 Go再コンパイルでも黙って落とさず保持する
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "bot.saba"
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
            out = Path(tmp) / "out"
            recompile(program, "bot.saba", "go", str(out))
            ir_text = (out / "program.go").read_text(
                encoding="utf-8")
            self.assertIn("external_commands", ir_text)
            self.assertIn("frame", ir_text)
            self.assertTrue((out / "external.go").is_file())
            self.assertTrue((out / "layout.go").is_file())
            self.assertTrue((out / "media.go").is_file())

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
