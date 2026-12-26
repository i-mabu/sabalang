# 📌 公開準備の整合テスト
"""PyPIとマーケットプレイス公開の準備がそろっているか検証する。"""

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
        vscode = (ROOT / ".github/workflows/publish-vscode.yml").read_text(
            encoding="utf-8")
        self.assertIn("secrets.VSCE_PAT", vscode)
        self.assertIn("workflow_dispatch", vscode)
        guide = (ROOT / "PUBLISHING.md").read_text(encoding="utf-8")
        for word in ("Trusted Publisher", "publish-pypi.yml",
                     "i-mabu.sabalang", "VSCE_PAT"):
            self.assertIn(word, guide)

    # 💡 パッケージと拡張のメタデータが公開できる形であること
    def test_metadata(self) -> None:
        project = tomllib.loads(
            (ROOT / "pyproject.toml").read_text(encoding="utf-8"))["project"]
        self.assertEqual(project["name"], "sabalang")
        self.assertEqual(project["license"], {"text": "MIT"})
        package = json.loads(
            (ROOT / "editors/vscode/package.json").read_text(
                encoding="utf-8"))
        self.assertEqual(package["publisher"], "i-mabu")
        self.assertIn("galleryBanner", package)
        self.assertTrue((ROOT / "editors/vscode/.vscodeignore").is_file())
        self.assertTrue((ROOT / "editors/vscode/images/icon.png").is_file())


if __name__ == "__main__":
    unittest.main()
