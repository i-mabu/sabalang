# 🧪 性能改良の回帰テスト
"""遅延読み込みと履歴索引が壊れていないことを確認する。"""

import os
import subprocess
import sys
import unittest
from pathlib import Path

from sabalang import FakeChannel, FakeDiscord, FakeMessage
from sabalang.cli import TARGETS, TEMPLATE_NAMES
from sabalang.ops import TEMPLATE_NAMES as OPS_TEMPLATE_NAMES
from sabalang.recompile import TARGETS as RECOMPILE_TARGETS
from sabalang.runtime import sanitize_mentions, to_text

ROOT = Path(__file__).resolve().parents[1]
SOURCE = """
bot "bench" { intents guilds }
command ping { description "d" reply "pong" }
"""


# 📌 遅延読み込み
class LazyImportTest(unittest.TestCase):
    def run_code(self, code: str) -> str:
        env = dict(os.environ)
        env["PYTHONPATH"] = str(ROOT / "src")
        return subprocess.check_output(
            [sys.executable, "-c", code], cwd=ROOT, env=env, text=True)

    def test_import_sabalang_is_light(self):
        output = self.run_code(
            "import sys\n"
            "import sabalang\n"
            "print(sabalang.__version__)\n"
            "print('sabalang.checker' in sys.modules)\n"
            "print('sabalang.fake' in sys.modules)\n"
            "print('sabalang.runtime' in sys.modules)\n")
        lines = output.strip().splitlines()
        self.assertEqual(lines[1:], ["False", "False", "False"])

    def test_lazy_names_still_work(self):
        output = self.run_code(
            "from sabalang import FakeDiscord, SabaError, parse_source\n"
            "print(FakeDiscord.__name__, SabaError.__name__)\n"
            "print(parse_source('bot \"b\" { intents guilds }').bot.name)\n")
        self.assertIn("FakeDiscord SabaError", output)
        self.assertIn("b", output)

    def test_unknown_name_raises(self):
        with self.assertRaises(subprocess.CalledProcessError):
            self.run_code("import sabalang\nprint(sabalang.no_such_name)\n")

    def test_cli_constants_match(self):
        # 💡 CLI側の候補表示用定数が実物とずれないこと
        self.assertEqual(TEMPLATE_NAMES, OPS_TEMPLATE_NAMES)
        self.assertEqual(TARGETS, RECOMPILE_TARGETS)


# 📌 偽Discordの使い回しと索引
class FakePerformanceTest(unittest.TestCase):
    def test_many_commands_stay_correct(self):
        fake = FakeDiscord.from_source(SOURCE, "bench.saba")
        try:
            for _ in range(300):
                result = fake.run_command("ping")
                self.assertEqual(result.replies, ["pong"])
        finally:
            fake.close()

    def test_register_message_dedupes(self):
        fake = FakeDiscord.from_source(SOURCE, "bench.saba")
        try:
            channel = FakeChannel()
            message = FakeMessage(content="x", channel=channel)
            fake.adapter.register_message(message)
            fake.adapter.register_message(message)
            history = fake.adapter.histories[str(channel.id)]
            self.assertEqual(
                [known.id for known in history].count(message.id), 1)
            self.assertEqual(
                [known.id for known in channel.messages].count(
                    message.id), 1)
        finally:
            fake.close()

    def test_close_then_reuse(self):
        fake = FakeDiscord.from_source(SOURCE, "bench.saba")
        self.assertEqual(fake.run_command("ping").replies, ["pong"])
        fake.close()
        # 💡 閉じた後も新しいループで動く
        self.assertEqual(fake.run_command("ping").replies, ["pong"])
        fake.close()


# 📌 文字列まわりの高速経路
class TextFastPathTest(unittest.TestCase):
    def test_sanitize_mentions(self):
        self.assertEqual(sanitize_mentions("こんにちは"), "こんにちは")
        self.assertEqual(
            sanitize_mentions("@everyone こんにちは"),
            "@\u200beveryone こんにちは")
        self.assertEqual(
            sanitize_mentions("@everyone", {"everyone"}), "@everyone")

    def test_to_text(self):
        self.assertEqual(to_text("そのまま"), "そのまま")
        self.assertEqual(to_text(True), "true")
        self.assertEqual(to_text(None), "")
        self.assertEqual(to_text(3.0), "3")


if __name__ == "__main__":
    unittest.main()


# 📌 軽量ノードと高速経路の回帰
class FastPathRegressionTest(unittest.TestCase):
    def test_ast_nodes_are_slotted_and_tagged(self):
        from sabalang import parse_source

        program = parse_source(SOURCE, "bench.saba")
        command = program.commands[0]
        self.assertFalse(hasattr(command, "__dict__"))
        self.assertEqual(command.filename, "bench.saba")
        self.assertEqual(command.body[0].filename, "bench.saba")
        self.assertEqual(command.body[0].value.filename, "bench.saba")

    def test_restricted_command_still_blocked(self):
        source = """
bot "bench" { intents guilds }
command secret {
  description "d"
  only_in_channels "111111111111111111"
  reply "pong"
}
"""
        fake = FakeDiscord.from_source(source, "bench.saba")
        try:
            result = fake.run_command(
                "secret", channel=FakeChannel(id="222"))
            self.assertNotIn("pong", result.replies)
            ok = fake.run_command(
                "secret", channel=FakeChannel(id="111111111111111111"))
            self.assertEqual(ok.replies, ["pong"])
        finally:
            fake.close()

    def test_literal_mention_still_sanitized(self):
        source = """
bot "bench" { intents guilds }
command ping { description "d" reply "@everyone pong" }
"""
        fake = FakeDiscord.from_source(source, "bench.saba")
        try:
            self.assertEqual(
                fake.run_command("ping").replies,
                ["@\u200beveryone pong"])
        finally:
            fake.close()
