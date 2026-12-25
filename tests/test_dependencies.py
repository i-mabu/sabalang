# 🧪 依存固定とロック一致検査のテスト
"""依存宣言の固定とロック一致が崩れたら気づけるようにする。"""

from __future__ import annotations

import importlib.util
import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location(
    "check_dependencies", ROOT / "scripts" / "check_dependencies.py")
assert SPEC is not None and SPEC.loader is not None
check_dependencies = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check_dependencies)


class DependencyLockTest(unittest.TestCase):
    # 💡 宣言とロックのずれを検出できること
    def test_declared_matches_lock(self) -> None:
        lock = check_dependencies.parse_lock(
            (ROOT / "requirements.lock.txt").read_text("utf-8"))
        declared = check_dependencies.parse_declared()
        self.assertGreaterEqual(len(lock), 10)
        for name, version in declared.items():
            if name == "setuptools":
                continue
            self.assertEqual(lock.get(name), version, name)

    # 💡 固定でない行や件数不足は空回りとして弾くこと
    def test_lock_rejects_unpinned_and_short(self) -> None:
        with self.assertRaises(SystemExit):
            check_dependencies.parse_lock("aiohttp>=3\n")
        with self.assertRaises(SystemExit):
            check_dependencies.parse_lock("aiohttp==3.14.5\n")


if __name__ == "__main__":
    unittest.main()
