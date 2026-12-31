# 🧪 数値の正準表記（実行系間一致）の回帰テスト
import json
import sqlite3
import tempfile
import unittest
from pathlib import Path

from sabalang.ir_vm import IrVm, to_text as ir_to_text
from sabalang.numfmt import canonical_json_dumps, canonical_number_text
from sabalang.runtime import to_text as runtime_to_text
from sabalang.store import SqliteStore

# 💡 JSのString(number) / JSON.stringify(number)と同じ期待値
VECTORS = [
    (1.0, "1"),
    (-0.0, "0"),
    (0.5, "0.5"),
    (0.0001, "0.0001"),
    (0.00001, "0.00001"),
    (0.000001, "0.000001"),
    (1e-7, "1e-7"),
    (1.5e-7, "1.5e-7"),
    (-1.5e-7, "-1.5e-7"),
    (123456789.123, "123456789.123"),
    (1e15, "1000000000000000"),
    (1e16, "10000000000000000"),
    (1e20, "100000000000000000000"),
    (1e21, "1e+21"),
    (1.23e21, "1.23e+21"),
    (5e-324, "5e-324"),
    (0.1 + 0.2, "0.30000000000000004"),
]


class CanonicalNumberTest(unittest.TestCase):
    # 🧪 正準表記のベクタ（Go/Rustのテストと同じ値）
    def test_vectors(self):
        for value, expected in VECTORS:
            with self.subTest(value=value):
                self.assertEqual(
                    canonical_number_text(value), expected)
                self.assertEqual(ir_to_text(value), expected)
                self.assertEqual(runtime_to_text(value), expected)

    # 🧪 整数は精度を落とさず、有限でない値は文字列化だけ残す
    def test_int_and_nonfinite(self):
        self.assertEqual(
            canonical_number_text(12345678901234567890),
            "12345678901234567890")
        self.assertEqual(canonical_number_text(float("nan")), "NaN")
        self.assertEqual(
            canonical_number_text(float("inf")), "Infinity")
        self.assertEqual(
            canonical_number_text(float("-inf")), "-Infinity")

    # 🧪 JSON書き出しは数値だけ正準表記で区切りは従来どおり
    def test_json_dumps(self):
        self.assertEqual(
            canonical_json_dumps(
                {"rate": 1.0, "items": [2.0, 1e-7, float("nan")]}),
            '{"rate": 1, "items": [2, 1e-7, null]}')
        self.assertEqual(
            canonical_json_dumps([180.0], separators=(",", ":")),
            "[180]")
        self.assertEqual(
            canonical_json_dumps({"a": 1.0}, indent=2),
            '{\n  "a": 1\n}')
        with self.assertRaises(TypeError):
            canonical_json_dumps(object())

    # 🧪 store保存値（SQLiteのvalue列）も正準表記になる
    def test_store_sqlite_value_text(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = str(Path(tmp) / "store.db")
            store = SqliteStore(path)
            try:
                store.set("member", "m1", "ratio", 1.0)
                store.set("member", "m1", "profile",
                          {"score": 2.0, "tiny": 1e-7})
            finally:
                store.close()
            conn = sqlite3.connect(path)
            try:
                rows = dict(conn.execute(
                    "SELECT field, value FROM sabalang_store"))
            finally:
                conn.close()
            self.assertEqual(rows["ratio"], "1")
            self.assertEqual(
                rows["profile"], '{"score": 2, "tiny": 1e-7}')

    # 🧪 IR VMのstoreファイル保存も正準表記になる
    def test_ir_vm_store_file(self):
        ir = {
            "format": "sabalang-ir", "version": 5,
            "bot": {"name": "t"}, "handlers": [], "commands": [],
            "command_groups": [], "stores": [{
                "scope": "member",
                "fields": [{
                    "name": "ratio", "type": "number",
                    "has_default": True, "default": 1.0,
                    "shared": False}],
            }],
            "schedules": [], "modals": [], "context_menus": [],
            "prefix_commands": [], "reminders": [],
            "histories": [], "functions": [],
        }
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "store.json"
            vm = IrVm(json.loads(json.dumps(ir)), str(path))
            vm._store_for("member", {})
            vm._save_store()
            text = path.read_text(encoding="utf-8")
            self.assertIn('"ratio": 1', text)
            self.assertNotIn("1.0", text)


if __name__ == "__main__":
    unittest.main()
