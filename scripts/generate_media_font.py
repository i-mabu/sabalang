#!/usr/bin/env python3
# 📌 Rust実行系メディア文字描画用の埋め込みビットマップフォント生成
# 💡 Noto Sans CJK JP（SIL Open Font License 1.1）から16x16・
# 💡 4階調（2bit）のグリフを抽出し、zlib圧縮して
# 💡 runtimes/rust/discord/src/host_font.bin へ書く
# 💡 収録範囲はASCII・Latin-1・半角カナ・JIS X 0208第一水準まで
# 💡 （記号・かな・第一水準漢字）と一部の約物。範囲外の文字は
# 💡 実行系が豆腐（□）で描く
# 💡 使い方: python3 scripts/generate_media_font.py [フォントTTCパス]
# 💡 Pillowが必要。生成物だけをリポジトリへ入れるため、通常の
# 💡 ビルド・実行ではこのスクリプトもフォント実体も要らない

import struct
import sys
import zlib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

# 💡 既定のフォント置き場所（Debian/Ubuntuのfonts-noto-cjk）
DEFAULT_FONT = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"
# 💡 TTC内の面番号（0=JP、5=Mono JP）
FACE_FULL = 0
FACE_MONO = 5
# 💡 セルの大きさ（全角16x16、半角8x16）
CELL = 16


def charset() -> dict[int, bool]:
    """収録する文字と全角かどうかの一覧を作る。"""
    chars: dict[int, bool] = {}
    # 💡 ASCIIとLatin-1補遺は半角
    for code in range(0x20, 0x7F):
        chars[code] = False
    for code in range(0xA1, 0x100):
        if code != 0xAD:  # 💡 ソフトハイフンは除く
            chars[code] = False
    # 💡 半角カナは半角
    for code in range(0xFF61, 0xFFA0):
        chars[code] = False
    # 💡 JIS X 0208の区1〜47（記号・かな・第一水準漢字）は全角
    for ku in range(1, 48):
        for ten in range(1, 95):
            raw = bytes([ku + 0xA0, ten + 0xA0])
            try:
                text = raw.decode("euc_jp")
            except UnicodeDecodeError:
                continue
            if len(text) == 1:
                chars[ord(text)] = True
    # 💡 よく使う約物・記号を足す（全角扱い）
    for code in (
        0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026,
        0x2190, 0x2191, 0x2192, 0x2193, 0x2605, 0x2606, 0x2665,
        0x266A, 0x3000, 0xFFFD,
    ):
        chars[code] = True
    return chars


def render(font: ImageFont.FreeTypeFont, char: str, width: int) -> bytes:
    """1文字を2bit階調のビットマップへ描く。"""
    image = Image.new("L", (width, CELL), 0)
    draw = ImageDraw.Draw(image)
    # 💡 上昇量がセルより大きいため少し上へ寄せて収める
    draw.text((0, -4), char, font=font, fill=255, anchor="la")
    packed = bytearray()
    for y in range(CELL):
        for x in range(0, width, 4):
            byte = 0
            for shift in range(4):
                gray = image.getpixel((x + shift, y))
                level = min(3, (gray * 4) // 256)
                byte |= level << (6 - shift * 2)
            packed.append(byte)
    return bytes(packed)


def main() -> None:
    font_path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_FONT
    full = ImageFont.truetype(font_path, CELL, index=FACE_FULL)
    mono = ImageFont.truetype(font_path, CELL, index=FACE_MONO)
    chars = charset()
    # 💡 未収録グリフ（.notdef）と同一の字形は落とす（豆腐で代替）
    notdef = render(full, "\U0010FFFF", CELL)
    entries = []
    for code in sorted(chars):
        wide = chars[code]
        bitmap = render(
            full if wide else mono, chr(code), CELL if wide else 8
        )
        if wide and bitmap == notdef and code != 0xFFFD:
            continue
        entries.append((code, wide, bitmap))
    out = bytearray()
    out += struct.pack("<I", len(entries))
    for code, wide, _ in entries:
        out += struct.pack("<IB", code, 2 if wide else 1)
    for _, _, bitmap in entries:
        out += bitmap
    packed = zlib.compress(bytes(out), 9)
    dest = (
        Path(__file__).resolve().parent.parent
        / "runtimes/rust/discord/src/host_font.bin"
    )
    dest.write_bytes(packed)
    print(
        f"{len(entries)} glyphs, raw {len(out)} bytes, "
        f"packed {len(packed)} bytes -> {dest}"
    )


if __name__ == "__main__":
    main()
