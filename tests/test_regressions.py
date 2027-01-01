# 📌 CI・互換性監査の回帰テスト
"""BOM、期待値の検証、旧版DB、生成テンプレートの抜け穴を検証する。"""

import json
import os
import subprocess
import sys
import sqlite3
import tempfile
import unittest
import warnings
from pathlib import Path

from sabalang.loader import load_program
from sabalang.ir_vm import IrVm
from sabalang.media import make_image_bytes, process_image_bytes
from sabalang.ops import create_project, run_tests
from sabalang.store import SqliteStore

PING = '''bot "pingbot" {
  intents guilds
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
'''


class BomSourceTest(unittest.TestCase):
    # 💡 Windowsのエディタが付けるBOMでも読めること
    def test_bom_saba_loads(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "bot.saba"
            path.write_bytes(b"\xef\xbb\xbf" + PING.encode("utf-8"))
            program = load_program(path)
            self.assertEqual(
                [c.name for c in program.slash_commands()], ["ping"])


class ExpectationValidationTest(unittest.TestCase):
    def _run_with_sidecar(self, sidecar: str):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        (root / "bot.saba").write_text(PING, encoding="utf-8")
        (root / "bot.test.json").write_text(sidecar, encoding="utf-8")
        return run_tests(str(root))

    # 💡 キー名のタイプミスは黙って無視せず失敗になること
    def test_unknown_expectation_key_fails(self) -> None:
        report = self._run_with_sidecar(json.dumps(
            {"expect": {"command:pign": ["pong"]}}))
        self.assertEqual(report.failed, 1)
        self.assertIn("expect:command:pign", report.cases[-1].name)

    def test_known_expectation_key_passes(self) -> None:
        report = self._run_with_sidecar(json.dumps(
            {"expect": {"command:ping": ["pong"]}}))
        self.assertEqual(report.failed, 0, report.cases)

    # 💡 形が違う期待値ファイルは検査失敗として出ること
    def test_malformed_sidecar_fails(self) -> None:
        for sidecar in ('["expect"]',
                        '{"expects": {"command:ping": ["pong"]}}',
                        '{"expect": {"command:ping": [1]}}'):
            with self.subTest(sidecar=sidecar):
                report = self._run_with_sidecar(sidecar)
                self.assertGreater(report.failed, 0)


class OldStoreSchemaTest(unittest.TestCase):
    # 💡 列の少ない旧版DBを開いても不足列が足され、値が残ること
    def test_old_schema_db_opens_and_keeps_values(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = str(Path(tmp) / "old.db")
            conn = sqlite3.connect(path)
            conn.execute(
                "CREATE TABLE sabalang_store ("
                "scope TEXT NOT NULL, scope_id TEXT NOT NULL, "
                "field TEXT NOT NULL, value TEXT NOT NULL, "
                "PRIMARY KEY (scope, scope_id, field))")
            conn.execute(
                "CREATE TABLE sabalang_reminders ("
                "id INTEGER PRIMARY KEY AUTOINCREMENT, "
                "name TEXT NOT NULL, due_at REAL NOT NULL)")
            conn.execute(
                "INSERT INTO sabalang_store VALUES "
                "('member', 'g:m', 'points', '7')")
            conn.commit()
            conn.close()
            store = SqliteStore(path)
            try:
                self.assertEqual(store.get("member", "g:m", "points"), 7)
                store.set("member", "g:m", "points", 9)
                self.assertEqual(store.get("member", "g:m", "points"), 9)
            finally:
                store.close()


class ProjectTemplateTest(unittest.TestCase):
    # 💡 生成物の除外とDockerfileの版固定が入っていること
    def test_generated_project_gitignore_and_dockerfile(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            create_project("sample-bot", "minimal", parent=tmp)
            root = Path(tmp) / "sample-bot"
            gitignore = (root / ".gitignore").read_text(
                encoding="utf-8")
            for line in (".env.*", "!.env.example", "*.store.db-wal",
                         "*.store.db-shm", "recordings/"):
                self.assertIn(line, gitignore)
            dockerfile = (root / "Dockerfile").read_text(
                encoding="utf-8")
            self.assertIn("sabalang.git@v", dockerfile)


class PillowCompatTest(unittest.TestCase):
    # 💡 Pillowの廃止予定API（getdata）を使っていないこと
    def test_process_image_without_deprecation(self) -> None:
        source = make_image_bytes(64, 48, text="saba")
        with warnings.catch_warnings():
            warnings.simplefilter("error", DeprecationWarning)
            output, width, height = process_image_bytes(
                source, "in.png", "out.png", {"width": 32})
        self.assertEqual((width, height), (32, 24))
        self.assertTrue(output.startswith(b"\x89PNG"))


class CliEncodingTest(unittest.TestCase):
    # 💡 Windowsコンソール相当の文字コードでも日本語出力で落ちないこと
    def test_cli_check_with_cp1252_stdio(self) -> None:
        root = Path(__file__).resolve().parent.parent
        env = dict(os.environ, PYTHONIOENCODING="cp1252")
        result = subprocess.run(
            [sys.executable, "-m", "sabalang.cli", "check",
             str(root / "examples" / "ping.saba")],
            capture_output=True, env=env, timeout=60, check=False)
        self.assertEqual(
            result.returncode, 0,
            result.stderr.decode("utf-8", errors="replace"))


class PropertySizePrecedenceTest(unittest.TestCase):
    # 💡 実フィールド size/length/count を優先し、無い場合だけ要素数を返すこと
    def test_real_fields_win_over_collection_size(self) -> None:
        vm = IrVm({
            "format": "sabalang-ir",
            "version": 5,
            "bot": {"name": "t", "intents": ["guilds"]},
            "handlers": [],
            "commands": [],
        })
        attachment = {f"k{i}": i for i in range(18)}
        attachment["size"] = 123456
        scope = {
            "att": attachment,
            "with_null": {"size": None, "a": 1},
            "with_length": {"length": 42, "a": 1},
            "with_count": {"count": 0, "a": 1},
            "plain": {"a": 1, "b": 2, "c": 3},
            "items": [10, 20, 30, 40],
            "text": "あ𐮷い",
        }

        def prop(target: str, name: str) -> dict[str, object]:
            return {
                "kind": "property",
                "target": {"kind": "var", "name": target},
                "name": name,
            }

        self.assertEqual(vm._expr(prop("att", "size"), scope), 123456)
        self.assertIsNone(vm._expr(prop("with_null", "size"), scope))
        self.assertEqual(vm._expr(prop("with_length", "length"), scope), 42)
        self.assertEqual(vm._expr(prop("with_count", "count"), scope), 0)
        for field in ("size", "length", "count"):
            self.assertEqual(vm._expr(prop("plain", field), scope), 3)
            self.assertEqual(vm._expr(prop("items", field), scope), 4)
            self.assertEqual(vm._expr(prop("text", field), scope), 3)


if __name__ == "__main__":
    unittest.main()
