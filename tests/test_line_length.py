# 📌 行長の回帰テスト
""".editorconfig の max_line_length = 79 を守る。"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class LineLengthTest(unittest.TestCase):
    # 💡 checker / parser は79文字を超える行を持たないこと
    def test_checker_and_parser_within_79_columns(self) -> None:
        for name in ("checker.py", "parser.py"):
            path = ROOT / "src" / "sabalang" / name
            over = [
                number
                for number, line in enumerate(
                    path.read_text(encoding="utf-8").splitlines(), 1)
                if len(line) > 79
            ]
            self.assertEqual(over, [], f"{name}: {over}")


if __name__ == "__main__":
    unittest.main()
