# 📌 frame_image（素材なし額縁生成）のテスト
"""スタイル・影・プレート・異常系と、偽Discord経由の実行を検証する。"""

import sys
import unittest
from unittest import mock

from sabalang import FakeDiscord, FakeGuild, FakeMember, SabaError
from sabalang.checker import check_program
from sabalang.commands import PERMISSION_NAMES
from sabalang.media import decode_png, frame_image_bytes, make_image_bytes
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


class FrameImageBytesTest(unittest.TestCase):
    def setUp(self) -> None:
        self.source = make_image_bytes(320, 200, text="saba")

    def test_all_styles_and_japanese_names(self) -> None:
        for style in ("gold", "wood", "black", "white", "silver",
                      "金", "木", "黒", "白", "銀"):
            output, width, height = frame_image_bytes(
                self.source, "in.png", "out.png",
                {"width": 320, "style": style, "shadow": True})
            self.assertGreater(width, 320, style)
            self.assertGreater(height, 200, style)
            decoded_w, decoded_h, _ = decode_png(output)
            self.assertEqual((decoded_w, decoded_h), (width, height))

    def test_shadow_adds_wall_padding(self) -> None:
        _o, shadow_w, shadow_h = frame_image_bytes(
            self.source, "in.png", "out.png",
            {"width": 320, "shadow": True})
        _o, plain_w, plain_h = frame_image_bytes(
            self.source, "in.png", "out.png",
            {"width": 320, "shadow": False})
        self.assertGreater(shadow_w, plain_w)
        self.assertGreater(shadow_h, plain_h)

    @unittest.skipUnless(has_pillow(), "Pillow が必要")
    def test_title_author_plate_expands_bottom(self) -> None:
        _o, _w, plain_h = frame_image_bytes(
            self.source, "in.png", "out.png",
            {"width": 320, "shadow": False})
        output, _w, plate_h = frame_image_bytes(
            self.source, "in.png", "out.png",
            {"width": 320, "shadow": False, "title": "夕凪の丘",
             "author": "作者"})
        self.assertGreater(plate_h, plain_h)
        decode_png(output)

    def test_invalid_options_are_japanese_errors(self) -> None:
        for options in ({"style": "rainbow"}, {"shadow": "yes"},
                        {"width": 8}, {"frame_width": 999},
                        {"title": "あ" * 101}):
            with self.assertRaises(SabaError) as caught:
                frame_image_bytes(self.source, "in.png", "out.png",
                                  options)
            self.assertIn("frame_image", caught.exception.format())

    def test_broken_image_is_japanese_error(self) -> None:
        with self.assertRaises(SabaError):
            frame_image_bytes(b"not an image", "in.png", "out.png", {})

    def test_png_without_pillow(self) -> None:
        # 💡 Pillowが無くてもPNG同士なら額縁を生成できる
        with mock.patch.dict(sys.modules, {"PIL": None}):
            output, width, height = frame_image_bytes(
                self.source, "in.png", "out.png",
                {"width": 320, "style": "wood", "shadow": True})
        self.assertGreater(width, 320)
        decode_png(output)
        with mock.patch.dict(sys.modules, {"PIL": None}):
            with self.assertRaises(SabaError) as caught:
                frame_image_bytes(
                    self.source, "in.png", "out.png",
                    {"title": "題名"})
            self.assertIn("Pillow", caught.exception.format())


class FrameImageLanguageTest(unittest.TestCase):
    def test_fake_discord_command(self) -> None:
        fake = FakeDiscord.from_source(BASE + '''
command demo {
  description "額縁"
  permission attach_files
  guild_only
  let card = make_image("generated/card.png", {width: 320, height: 200, overwrite: true})
  let framed = frame_image(card, "generated/framed.png", {width: 320, style: "silver", shadow: false, overwrite: true})
  let info = image_info(framed)
  reply "{info.width}x{info.height}" attach framed
}
''')
        result = fake.run_command(
            "demo",
            member=FakeMember(permissions=set(PERMISSION_NAMES)),
            guild=FakeGuild())
        width, height = (int(part) for part in
                         result.replies[0].split("x"))
        self.assertGreater(width, 320)
        self.assertGreater(height, 200)
        self.assertIsNotNone(fake.file_bytes("generated/framed.png"))

    def test_checker_rejects_bad_style_and_option(self) -> None:
        for body in ('{style: "rainbow"}', '{unknown: true}'):
            source = BASE + f'''
command demo {{
  description "額縁"
  permission attach_files
  guild_only
  let card = make_image("generated/card.png", {{overwrite: true}})
  let framed = frame_image(card, "generated/framed.png", {body})
  reply "hi" attach framed
}}
'''
            with self.assertRaises(SabaError):
                check_program(parse_source(source))


if __name__ == "__main__":
    unittest.main()
