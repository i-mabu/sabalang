# 📌 make_quote_image（名言画像生成）のテスト
"""寸法・異常系・偽Discord経由の実行を検証する。"""

import unittest

from sabalang import SabaError
from sabalang.checker import check_program
from sabalang.media import (
    decode_png,
    make_image_bytes,
    quote_image_bytes,
)
from sabalang.parser import parse_source

BASE = '''
bot "testbot" {
  intents guilds, guild_messages, message_content
}
'''


def has_pillow() -> bool:
    try:
        import PIL  # noqa: F401
    except ImportError:
        return False
    return True


# 🧪 名言画像の生成
class QuoteImageBytesTest(unittest.TestCase):
    def setUp(self) -> None:
        self.avatar = make_image_bytes(256, 256, text="saba")

    @unittest.skipUnless(has_pillow(), "Pillow が必要")
    def test_generates_1200x675(self) -> None:
        output, width, height = quote_image_bytes(
            self.avatar, "avatar.png", "quote.png",
            {"text": "ガチムチキムチムッチムチ",
             "author": "ゲッチ", "username": "gecchi"})
        self.assertEqual((width, height), (1200, 675))
        decoded_w, decoded_h, _ = decode_png(output)
        self.assertEqual((decoded_w, decoded_h), (1200, 675))

    @unittest.skipUnless(has_pillow(), "Pillow が必要")
    def test_long_and_emoji_text(self) -> None:
        for text in ("あ" * 300, "やったー！🎉 最高✨"):
            output, width, height = quote_image_bytes(
                self.avatar, "avatar.png", "quote.png",
                {"text": text, "author": "のあ",
                 "username": "noa"})
            self.assertEqual((width, height), (1200, 675))
            decode_png(output)

    def test_invalid_options_are_japanese_errors(self) -> None:
        for options in ({}, {"text": ""}, {"text": "あ" * 301}):
            with self.assertRaises(SabaError) as caught:
                quote_image_bytes(self.avatar, "avatar.png",
                                  "quote.png", options)
            self.assertIn("make_quote_image",
                          caught.exception.format())


# 🧪 検査で受け付けること
class QuoteImageCheckerTest(unittest.TestCase):
    def test_checker_accepts(self) -> None:
        source = BASE + '''
command quote {
  description "名言"
  permission attach_files
  guild_only
  let card = make_quote_image(author.avatar_url,
    "generated/quote.png",
    {text: "名言", author: author.display_name,
     username: author.name, overwrite: true})
  reply "作りました" attach card
}
'''
        check_program(parse_source(source))


if __name__ == "__main__":
    unittest.main()
