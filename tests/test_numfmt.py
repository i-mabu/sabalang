# 🧪 数値の正準表記（実行系間一致）の回帰テスト
import io
import json
import logging
import sqlite3
import tempfile
import unittest
from pathlib import Path

from sabalang.ir_vm import IrVm, to_text as ir_to_text
from sabalang.logbook import _JsonFormatter
from sabalang.lsp import LanguageServer
from sabalang.numfmt import (
    MAX_SAFE_INTEGER, canonical_json_dumps, canonical_json_loads,
    canonical_number_text, normalize_number, normalize_value)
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

    # 🧪 安全な整数を超えたら倍精度へ丸める（全実行系共通）
    def test_normalize_big_int(self):
        self.assertEqual(
            normalize_number(MAX_SAFE_INTEGER), MAX_SAFE_INTEGER)
        self.assertIsInstance(
            normalize_number(MAX_SAFE_INTEGER), int)
        rounded = normalize_number(MAX_SAFE_INTEGER + 2)
        self.assertEqual(rounded, 9007199254740992.0)
        self.assertEqual(
            canonical_number_text(rounded), "9007199254740992")
        self.assertEqual(
            ir_to_text(MAX_SAFE_INTEGER + 2), "9007199254740992")
        self.assertEqual(
            runtime_to_text(12345678901234567890),
            "12345678901234567000")
        self.assertEqual(normalize_number(10 ** 400), float("inf"))
        self.assertEqual(
            normalize_number(-(10 ** 400)), float("-inf"))
        self.assertIs(normalize_number(True), True)
        self.assertEqual(
            normalize_value({"a": [MAX_SAFE_INTEGER + 2]}),
            {"a": [9007199254740992.0]})

    # 🧪 JSON読込でも大きな整数は実行値として丸める
    def test_canonical_json_loads(self):
        value = canonical_json_loads(
            '{"a": 9007199254740993, "b": [1.0, 1e-7]}')
        self.assertEqual(value["a"], 9007199254740992.0)
        self.assertEqual(value["b"], [1.0, 1e-7])
        huge = canonical_json_loads("1" + "0" * 400)
        self.assertEqual(huge, float("inf"))

    # 🧪 JSONログとLSP送信も数値は正準表記になる
    def test_internal_protocol_text(self):
        record = logging.LogRecord(
            "sabalang", logging.INFO, "x", 1, "hi", (), None)
        record.saba_extra = {"rate": 1.0, "tiny": 1e-7}
        text = _JsonFormatter().format(record)
        self.assertIn('"rate": 1', text)
        self.assertIn('"tiny": 1e-7', text)
        writer = io.BytesIO()
        server = LanguageServer(io.BytesIO(), writer)
        server._send({"id": MAX_SAFE_INTEGER + 2,
                      "result": {"rate": 1.0, "tiny": 1e-7}})
        body = writer.getvalue().split(b"\r\n\r\n", 1)[1]
        self.assertEqual(
            body.decode("utf-8"),
            '{"id": 9007199254740993, "result": '
            '{"rate": 1, "tiny": 1e-7}}')


if __name__ == "__main__":
    unittest.main()
