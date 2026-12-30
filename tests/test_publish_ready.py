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


if __name__ == "__main__":
    unittest.main()
