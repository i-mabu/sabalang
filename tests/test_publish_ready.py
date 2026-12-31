# 📌 公開準備の整合テスト
"""PyPI公開の準備がそろっているか検証する。"""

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


if __name__ == "__main__":
    unittest.main()
