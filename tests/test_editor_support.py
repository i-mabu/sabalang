# 📌 エディタ支援の回帰テスト
import io
import os
import json
import subprocess
import sys
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "src"))

from sabalang.formatter import format_source  # noqa: E402
from sabalang.lsp import LanguageServer, completion_items  # noqa: E402
from sabalang.lsp import diagnostics_for, document_symbols  # noqa: E402
from sabalang.lsp import hover_for  # noqa: E402
from sabalang.reference import reference_entries  # noqa: E402
from sabalang.reference import search_reference  # noqa: E402


class ReferenceTest(unittest.TestCase):
    # 💡 名前から説明と例が引けること
    def test_search_finds_declaration_and_builtin(self) -> None:
        reply = search_reference("reply")
        self.assertTrue(reply)
        self.assertEqual(reply[0].name, "reply")
        builtin = search_reference("trim", "組み込み")
        self.assertEqual([entry.name for entry in builtin], ["trim"])
        self.assertGreater(len(reference_entries()), 400)

    # 💡 CLIでも引けること
    def test_cli_reference(self) -> None:
        result = subprocess.run(
            [sys.executable, "-m", "sabalang.cli", "reference", "reply"],
            cwd=ROOT, capture_output=True, text=True,
            encoding="utf-8", errors="replace",
            env={**os.environ, "PYTHONPATH": str(ROOT / "src")})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("reply（文）", result.stdout)


class FormatterTest(unittest.TestCase):
    # 💡 インデント・行末空白・空行・末尾改行が整うこと
    def test_format_source(self) -> None:
        source = (
            'bot "x" {  \r\n'
            "intents guilds\r\n"
            "}\r\n\r\n\r\n"
            "command ping {\n"
            'description "x"\n'
            'reply "pong {member.mention}" # { は数えない\n'
            "}\n")
        formatted = format_source(source)
        self.assertIn("\n  intents guilds\n", formatted)
        self.assertIn('\n  reply "pong {member.mention}"', formatted)
        self.assertNotIn("\r", formatted)
        self.assertNotIn("\n\n\n", formatted)
        self.assertTrue(formatted.endswith("}\n"))

    # 💡 サンプルが整形後も検査を通ること
    def test_examples_still_check_after_format(self) -> None:
        for sample in sorted((ROOT / "examples").glob("*.saba")):
            formatted = format_source(
                sample.read_text(encoding="utf-8"))
            self.assertEqual(
                diagnostics_for(formatted, str(sample)), [],
                sample.name)


class LanguageServerTest(unittest.TestCase):
    # 💡 診断・補完・ホバー・シンボルが返ること
    def test_language_features(self) -> None:
        good = (
            'bot "x" {\n  intents guilds\n}\n\n'
            'command ping {\n  description "x"\n  reply "pong"\n}\n')
        self.assertEqual(diagnostics_for(good, "bot.saba"), [])
        bad = diagnostics_for('command ping {\n  reply "x"\n}\n',
                              "bot.saba")
        self.assertTrue(bad)
        self.assertEqual(bad[0]["severity"], 1)
        labels = [item["label"] for item in completion_items("rep")]
        self.assertIn("reply", labels)
        hover = hover_for("reply")
        self.assertIsNotNone(hover)
        self.assertIn("返信", hover["contents"]["value"])
        symbols = document_symbols(good)
        self.assertEqual(
            [symbol["name"] for symbol in symbols],
            ["bot x", "command ping"])

    # 💡 JSON-RPCの往復が通ること
    def test_json_rpc_round_trip(self) -> None:
        def frame(payload: dict) -> bytes:
            body = json.dumps(payload).encode("utf-8")
            return (f"Content-Length: {len(body)}\r\n\r\n"
                    .encode("ascii") + body)

        requests = b"".join([
            frame({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                   "params": {}}),
            frame({"jsonrpc": "2.0", "method": "initialized",
                   "params": {}}),
            frame({"jsonrpc": "2.0",
                   "method": "textDocument/didOpen",
                   "params": {"textDocument": {
                       "uri": "file:///tmp/bot.saba",
                       "languageId": "sabalang",
                       "version": 1,
                       "text": 'bot "x" {\n  intents guilds\n}\n',
                   }}}),
            frame({"jsonrpc": "2.0", "id": 2,
                   "method": "textDocument/completion",
                   "params": {
                       "textDocument": {"uri": "file:///tmp/bot.saba"},
                       "position": {"line": 0, "character": 1},
                   }}),
            frame({"jsonrpc": "2.0", "id": 3, "method": "shutdown",
                   "params": None}),
            frame({"jsonrpc": "2.0", "method": "exit",
                   "params": None}),
        ])
        writer = io.BytesIO()
        server = LanguageServer(io.BytesIO(requests), writer)
        self.assertEqual(server.run(), 0)
        output = writer.getvalue().decode("utf-8")
        self.assertIn("sabalang-lsp", output)
        self.assertIn("publishDiagnostics", output)
        self.assertIn("bot", output)


class VsCodeExtensionTest(unittest.TestCase):
    # 💡 拡張の素性と参照先がそろっていること
    def test_extension_manifest(self) -> None:
        extension = ROOT / "editors" / "vscode"
        package = json.loads(
            (extension / "package.json").read_text(encoding="utf-8"))
        self.assertEqual(package["name"], "sabalang")
        self.assertIn(
            ".saba",
            package["contributes"]["languages"][0]["extensions"])
        for relative in (
            package["main"],
            package["icon"],
            "language-configuration.json",
            "syntaxes/sabalang.tmLanguage.json",
            "snippets/sabalang.json",
            "README.md",
            "CHANGELOG.md",
            "LICENSE",
        ):
            self.assertTrue((extension / relative).is_file(), relative)

    # 💡 VSIXが作れて中身がそろっていること
    def test_build_vsix(self) -> None:
        sys.path.insert(0, str(ROOT / "scripts"))
        import package_vscode
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            target = package_vscode.build_vsix(Path(tmp))
            names = zipfile.ZipFile(target).namelist()
        for needed in (
            "[Content_Types].xml",
            "extension.vsixmanifest",
            "extension/package.json",
            "extension/src/extension.js",
            "extension/syntaxes/sabalang.tmLanguage.json",
            "extension/snippets/sabalang.json",
            "extension/images/icon.png",
        ):
            self.assertIn(needed, names)


if __name__ == "__main__":
    unittest.main()
