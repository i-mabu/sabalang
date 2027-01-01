# 📌 公開準備の整合テスト
"""PyPI公開の準備がそろっているか検証する。"""

import json
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class PublishReadyTest(unittest.TestCase):
    # 💡 公開ワークフローと手順書がそろい、秘密値が書かれていないこと
    def test_workflows_and_guide(self) -> None:
        pypi = (ROOT / ".github/workflows/publish-pypi.yml").read_text(
            encoding="utf-8")
        self.assertIn("id-token: write", pypi)
        self.assertIn("environment: pypi", pypi)
        self.assertIn("pypa/gh-action-pypi-publish", pypi)
        release = (ROOT / ".github/workflows/release.yml").read_text(
            encoding="utf-8")
        self.assertIn("import os, re, tomllib", release)
        self.assertIn("tomllib.load(", release)
        guide = (ROOT / "PUBLISHING.md").read_text(encoding="utf-8")
        for word in ("Trusted Publisher", "publish-pypi.yml",
                     "i-mabu.sabalang", "VSCE_PAT"):
            self.assertIn(word, guide)

    # 💡 パッケージのメタデータが公開できる形であること
    def test_metadata(self) -> None:
        project = tomllib.loads(
            (ROOT / "pyproject.toml").read_text(encoding="utf-8"))["project"]
        self.assertEqual(project["name"], "sabalang")
        self.assertEqual(project["license"], {"text": "MIT"})

    # 💡 版数は __init__.py の __version__ だけが正本で、
    # pyproject.toml は dynamic version でそれを読むこと。
    # 公開名 __all__ も _LAZY から生成され二重管理でないこと
    def test_version_and_public_names_single_source(self) -> None:
        import sabalang

        data = tomllib.loads(
            (ROOT / "pyproject.toml").read_text(encoding="utf-8"))
        self.assertNotIn("version", data["project"])
        self.assertEqual(data["project"]["dynamic"], ["version"])
        self.assertEqual(
            data["tool"]["setuptools"]["dynamic"]["version"],
            {"attr": "sabalang.__version__"})
        self.assertEqual(
            sabalang.__all__, [*sabalang._LAZY, "__version__"])
        self.assertEqual(
            len(sabalang.__all__), len(set(sabalang.__all__)))
        # 💡 Python側の他所へ版数を書き写していないこと
        for path in (ROOT / "src" / "sabalang").glob("*.py"):
            if path.name == "__init__.py":
                continue
            self.assertNotIn(
                sabalang.__version__,
                path.read_text(encoding="utf-8"), path.name)
        # 💡 実行系のUser-Agentと配布版定義をPythonの正本へそろえる
        for path in (ROOT / "runtimes").rglob("*"):
            if path.suffix not in {".go", ".rs", ".ts", ".mjs",
                                   ".java", ".cs"}:
                continue
            source = path.read_text(encoding="utf-8")
            if "SabaLang/" in source:
                self.assertIn(
                    f"SabaLang/{sabalang.__version__}", source,
                    path.relative_to(ROOT).as_posix())
        go_cli = (ROOT / "runtimes/go/compiler_cli.go").read_text(
            encoding="utf-8")
        rust_cli = (ROOT / "runtimes/rust/standalone/src/cli.rs").read_text(
            encoding="utf-8")
        self.assertIn(f'var sabaVersion = "{sabalang.__version__}"', go_cli)
        self.assertIn(
            f'const SABA_VERSION: &str = "{sabalang.__version__}"',
            rust_cli)
        cargo = tomllib.loads(
            (ROOT / "runtimes/rust/standalone/Cargo.toml").read_text(
                encoding="utf-8"))
        self.assertEqual(cargo["package"]["version"], sabalang.__version__)
        cargo_lock = tomllib.loads(
            (ROOT / "runtimes/rust/standalone/Cargo.lock").read_text(
                encoding="utf-8"))
        package_versions = [
            item["version"] for item in cargo_lock["package"]
            if item["name"] == "saba-rust"]
        self.assertEqual(package_versions, [sabalang.__version__])
        discord_cargo = tomllib.loads(
            (ROOT / "runtimes/rust/discord/Cargo.toml").read_text(
                encoding="utf-8"))
        self.assertEqual(
            discord_cargo["package"]["version"], sabalang.__version__)
        discord_lock = tomllib.loads(
            (ROOT / "runtimes/rust/discord/Cargo.lock").read_text(
                encoding="utf-8"))
        discord_versions = [
            item["version"] for item in discord_lock["package"]
            if item["name"] == "saba-vm-rust-discord"]
        self.assertEqual(discord_versions, [sabalang.__version__])
        typescript_package = json.loads(
            (ROOT / "runtimes/typescript/package.json").read_text(
                encoding="utf-8"))
        typescript_lock = json.loads(
            (ROOT / "runtimes/typescript/package-lock.json").read_text(
                encoding="utf-8"))
        self.assertEqual(typescript_package["version"], sabalang.__version__)
        self.assertEqual(
            typescript_lock["packages"][""]["version"],
            sabalang.__version__)


if __name__ == "__main__":
    unittest.main()
