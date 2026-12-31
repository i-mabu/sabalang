# 📌 導入案内の回帰テスト
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class GettingStartedTest(unittest.TestCase):
    # 💡 初めての人が読む順番と最短手順がREADMEから辿れること
    def test_readmes_link_getting_started(self) -> None:
        readme_ja = (ROOT / "README.md").read_text(encoding="utf-8")
        readme_en = (ROOT / "README.en.md").read_text(encoding="utf-8")
        self.assertIn("GETTING_STARTED.md", readme_ja)
        self.assertIn("TROUBLESHOOTING.md", readme_ja)
        self.assertIn("GETTING_STARTED.en.md", readme_en)
        self.assertIn("v0.38.0", readme_ja)
        self.assertIn("v0.38.0", readme_en)

    # 💡 導入・Discord準備・Windowsのトークン渡しが欠けないこと
    def test_getting_started_covers_first_bot(self) -> None:
        for name in ("GETTING_STARTED.md", "GETTING_STARTED.en.md"):
            text = (ROOT / name).read_text(encoding="utf-8")
            for needle in (
                "Python 3.11",
                "pipx install",
                "uv tool install",
                "externally-managed-environment",
                "saba new mybot",
                "saba check bot.saba",
                "saba test .",
                "saba doctor bot.saba",
                "applications.commands",
                "Privileged Gateway Intents",
                "Reset Token",
                "Read-Host",
                "set /p DISCORD_TOKEN",
                "DISCORD_TOKEN",
                "saba sync bot.saba",
            ):
                self.assertIn(needle, text, f"{name}: {needle}")

    # 💡 よくあるつまずきの対処がそろっていること
    def test_troubleshooting_covers_common_failures(self) -> None:
        text = (ROOT / "TROUBLESHOOTING.md").read_text(
            encoding="utf-8")
        for needle in (
            "特権intent",
            "トークン不正",
            "スラッシュコマンドが表示されない",
            "権限不足",
            "見つからない",
            "discord.py未導入",
            "saba doctor bot.saba",
        ):
            self.assertIn(needle, text)

    # 💡 サンプル索引に難易度・intent・権限・読む順番があること
    def test_examples_index_has_guidance(self) -> None:
        text = (ROOT / "examples" / "README.md").read_text(
            encoding="utf-8")
        for needle in (
            "読む順番",
            "難易度",
            "必要なintent",
            "主な権限",
            "トークン",
            "入門",
            "発展",
        ):
            self.assertIn(needle, text)
        for sample in sorted((ROOT / "examples").glob("*.saba")):
            self.assertIn(sample.name, text)

    # 💡 外部提供の入口（安全・相談・更新手順）が欠けないこと
    def test_external_entry_points_exist(self) -> None:
        for name in ("SECURITY.md", "SECURITY.en.md", "SUPPORT.md",
                     "SUPPORT.en.md", "TROUBLESHOOTING.md",
                     "TROUBLESHOOTING.en.md"):
            self.assertTrue((ROOT / name).is_file(), name)
        security = (ROOT / "SECURITY.md").read_text(encoding="utf-8")
        self.assertIn("Report a vulnerability", security)
        self.assertIn("DISCORD_TOKEN", security)
        support = (ROOT / "SUPPORT.md").read_text(encoding="utf-8")
        self.assertIn("saba doctor bot.saba", support)
        for name in ("GETTING_STARTED.md", "GETTING_STARTED.en.md"):
            text = (ROOT / name).read_text(encoding="utf-8")
            for needle in ("SHA256SUMS", "pipx uninstall sabalang"):
                self.assertIn(needle, text, f"{name}: {needle}")
        readme_en = (ROOT / "README.en.md").read_text(encoding="utf-8")
        self.assertIn("SECURITY.en.md", readme_en)
        self.assertIn("SUPPORT.en.md", readme_en)
        # 💡 ライセンス節の後ろへ説明がはみ出していないこと
        self.assertTrue(
            readme_en.rstrip().endswith("MIT License ([LICENSE](LICENSE))."))

    # 💡 パッケージメタデータから公式サイト等へ辿れること
    def test_package_metadata_has_urls(self) -> None:
        with (ROOT / "pyproject.toml").open("rb") as stream:
            project = tomllib.load(stream)["project"]
        self.assertEqual(
            project["urls"]["Homepage"], "https://sabalang.vercel.app")
        self.assertIn("Issues", project["urls"])
        self.assertIn(
            "Programming Language :: Python :: 3.14",
            project["classifiers"])
        manifest = (ROOT / "MANIFEST.in").read_text(encoding="utf-8")
        for name in ("SECURITY.md", "SECURITY.en.md", "SUPPORT.md",
                     "SUPPORT.en.md", "TROUBLESHOOTING.md",
                     "TROUBLESHOOTING.en.md"):
            self.assertIn(name, manifest)


if __name__ == "__main__":
    unittest.main()
