# 🧪 依存固定とロック一致検査のテスト
"""依存宣言の固定とロック一致が崩れたら気づけるようにする。"""

from __future__ import annotations

import importlib.util
import io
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

    # 💡 Python 3.13以降だけ入る推移的依存もロックで固定すること
    def test_lock_pins_python313_audioop(self) -> None:
        text = (ROOT / "requirements.lock.txt").read_text("utf-8")
        lock = check_dependencies.parse_lock(text)
        self.assertEqual(lock.get("audioop-lts"), "0.3.0")
        self.assertIn(
            "audioop-lts==0.3.0; python_version >= '3.13'", text)

    # 💡 Windowsの文字コードでも日本語の案内が落ちないこと
    def test_output_reconfigured_to_utf8(self) -> None:
        buffer = io.BytesIO()
        stream = io.TextIOWrapper(buffer, encoding="cp1252")
        check_dependencies.configure_output([stream])
        stream.write("依存関係は一致しています: 17件")
        stream.flush()
        self.assertEqual(
            buffer.getvalue().decode("utf-8"),
            "依存関係は一致しています: 17件")

    # 💡 素の環境では同梱道具類を対象にしないよう検査自体を止めること
    def test_installed_check_requires_virtualenv(self) -> None:
        lock = {f"pkg{i}": "1.0" for i in range(12)}
        with self.assertRaises(SystemExit):
            check_dependencies.check_installed(
                lock, installed=dict(lock), virtualenv=False)
        self.assertTrue(check_dependencies.in_virtualenv(
            prefix="/x/.venv", base_prefix="/x"))
        self.assertFalse(check_dependencies.in_virtualenv(
            prefix="/x", base_prefix="/x"))

    # 💡 仮想環境内でもロック外の依存と未導入の空回りは弾くこと
    def test_installed_check_scoped_to_virtualenv(self) -> None:
        lock = {f"pkg{i}": "1.0" for i in range(12)}
        # 💡 ロックどおりなら通る（pip等の土台は対象外）
        check_dependencies.check_installed(
            lock, installed={**lock, "pip": "1.0"}, virtualenv=True)
        with self.assertRaises(SystemExit):
            check_dependencies.check_installed(
                lock, installed={**lock, "extra-pkg": "1.0"},
                virtualenv=True)
        with self.assertRaises(SystemExit):
            check_dependencies.check_installed(
                lock, installed={"pip": "1.0"}, virtualenv=True)
        with self.assertRaises(SystemExit):
            check_dependencies.check_installed(
                lock, installed={**lock, "pkg0": "2.0"}, virtualenv=True)

    # 💡 固定でない行や件数不足は空回りとして弾くこと
    def test_lock_rejects_unpinned_and_short(self) -> None:
        with self.assertRaises(SystemExit):
            check_dependencies.parse_lock("aiohttp>=3\n")
        with self.assertRaises(SystemExit):
            check_dependencies.parse_lock("aiohttp==3.14.5\n")


class VulnerableApiUnusedTest(unittest.TestCase):
    # 💡 修正版を使えない依存の脆弱APIを新たに使い始めたら止める
    # 💡 Pillow 13.0.0のCVE-2026-137940はImageMathの整数除算、
    # 💡 PyNaCl 1.5.0のCVE-2025-69277はed25519点検証が対象。
    # 💡 どちらも現在は未使用のため、固定を続ける前提が崩れたら
    # 💡 このテストで気づけるようにする（2026-12-31確認）
    def test_vulnerable_apis_not_used(self) -> None:
        sources = list((ROOT / "src").rglob("*.py"))
        sources += list((ROOT / "scripts").glob("*.py"))
        self.assertGreater(len(sources), 10)
        for path in sources:
            text = path.read_text("utf-8")
            for needle in ("ImageMath", "ed25519", "crypto_core"):
                self.assertNotIn(
                    needle, text,
                    f"{path.relative_to(ROOT)} が {needle} を使っています")


if __name__ == "__main__":
    unittest.main()
