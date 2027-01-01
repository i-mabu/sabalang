# 📌 Botフォルダ内相対パスの検証テスト
"""Windowsで実行形式へ丸められるパス表記の拒否を確かめる。"""

import unittest

from sabalang.errors import SabaError
from sabalang.paths import extension_of, validate_relative_path


# 🧪 拡張子判定と相対パス検証
class PathsTest(unittest.TestCase):
    # 💡 通常の相対パスはそのまま通る
    def test_accepts_plain_relative_path(self) -> None:
        self.assertEqual(
            validate_relative_path("assets/cat.png", "send_file"),
            "assets/cat.png")

    # 🔐 末尾ドット付き実行形式はWindowsで実行形式になる
    def test_rejects_trailing_dot_executable(self) -> None:
        with self.assertRaises(SabaError):
            validate_relative_path("a.exe.", "send_file")
        with self.assertRaises(SabaError):
            validate_relative_path("d/a.exe..", "send_file")

    # 🔐 代替データストリーム表記は実ファイル名で判定する
    def test_rejects_alternate_data_stream(self) -> None:
        with self.assertRaises(SabaError):
            validate_relative_path("d/a.exe::$DATA", "send_file")
        with self.assertRaises(SabaError):
            validate_relative_path("assets/cat.png:evil", "send_file")

    # 🔐 要素末尾のドット・空白はWindowsで丸められるため拒否する
    def test_rejects_trailing_dot_or_space_component(self) -> None:
        with self.assertRaises(SabaError):
            validate_relative_path("assets./cat.png", "send_file")
        with self.assertRaises(SabaError):
            validate_relative_path("assets /cat.png", "send_file")

    # 💡 拡張子判定も末尾ドットとストリーム表記を丸める
    def test_extension_of_windows_forms(self) -> None:
        self.assertEqual(extension_of("a.exe."), ".exe")
        self.assertEqual(extension_of("d/a.exe::$DATA"), ".exe")
        self.assertEqual(extension_of("assets/cat.PNG"), ".png")
        self.assertEqual(extension_of("README"), "")


if __name__ == "__main__":
    unittest.main()
