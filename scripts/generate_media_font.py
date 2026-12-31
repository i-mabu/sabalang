#!/usr/bin/env python3
# 📌 Rust実行系メディア文字描画用の埋め込みビットマップフォント生成
# 💡 Noto Sans CJK JP（SIL Open Font License 1.1）から16x16・
# 💡 4階調（2bit）のグリフと、Noto Color Emoji（同ライセンス）
# 💡 から16x16・RGBA4444のカラーグリフを抽出し、zlib圧縮して
# 💡 runtimes/rust/discord/src/host_font.bin へ書く
# 💡 収録範囲はASCII・Latin-1・半角カナ・JIS X 0208第一・
# 💡 第二水準（記号・かな・漢字）と一部の約物、単体で描ける
# 💡 絵文字に加え、絵文字フォントのGSUB合字表にある複合
# 💡 絵文字（ZWJ連結・国旗・肌色・キーキャップ・タグ国旗等）
# 💡 のシーケンスも末尾のSEQ1区画へ収める。範囲外の文字は
# 💡 実行系が豆腐（□）で描く
# 💡 使い方: python3 scripts/generate_media_font.py
# 💡   [CJKフォントTTCパス] [絵文字フォントTTFパス]
# 💡 Pillowが必要。生成物だけをリポジトリへ入れるため、通常の
# 💡 ビルド・実行ではこのスクリプトもフォント実体も要らない

import struct
import sys
import zlib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

# 💡 既定のフォント置き場所（Debian/Ubuntuのfonts-noto-cjk）
DEFAULT_FONT = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"
# 💡 既定の絵文字フォント置き場所（Debian/Ubuntuのfonts-noto-color-emoji）
DEFAULT_EMOJI_FONT = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"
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
    # 💡 JIS X 0208の区1〜84（記号・かな・第一・第二水準漢字）は全角
    for ku in range(1, 85):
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


def emoji_codes(font_path: str) -> list[int]:
    """絵文字フォントが単体で描けるコードポイント一覧を作る。"""
    try:
        from fontTools.ttLib import TTFont

        cmap = TTFont(font_path).getBestCmap()
        codes = list(cmap)
    except Exception:
        # 💡 fontToolsが無い場合は候補範囲を全部試す
        codes = list(range(0x203C, 0x32A0)) + list(
            range(0x1F000, 0x1FB00)
        )
    selected = []
    for code in codes:
        if not (
            0x203C <= code <= 0x3299 or 0x1F000 <= code <= 0x1FAFF
        ):
            continue
        # 💡 肌色修飾子・地域表示子・結合キーは単体では描かない
        if (
            0x1F3FB <= code <= 0x1F3FF
            or 0x1F1E6 <= code <= 0x1F1FF
            or code == 0x20E3
        ):
            continue
        selected.append(code)
    return sorted(selected)


def render_emoji(font: ImageFont.FreeTypeFont, char: str) -> bytes:
    """絵文字1文字を16x16・RGBA4444のビットマップへ描く。"""
    image = Image.new("RGBA", (136, 128), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.text((0, 0), char, font=font, embedded_color=True)
    small = image.crop((4, 0, 132, 128)).resize(
        (CELL, CELL), Image.LANCZOS
    )
    packed = bytearray()
    for y in range(CELL):
        for x in range(CELL):
            red, green, blue, alpha = small.getpixel((x, y))
            packed.append((red & 0xF0) | (green >> 4))
            packed.append((blue & 0xF0) | (alpha >> 4))
    return bytes(packed)


def emoji_sequences(font_path: str) -> list[tuple[int, ...]]:
    """絵文字フォントのGSUB合字表から複合絵文字の一覧を作る。"""
    try:
        from fontTools.ttLib import TTFont

        font = TTFont(font_path)
    except Exception:
        return []
    cmap = font.getBestCmap()
    reverse: dict[str, list[int]] = {}
    for code, name in cmap.items():
        reverse.setdefault(name, []).append(code)
    sequences: set[tuple[int, ...]] = set()
    gsub = font["GSUB"].table
    for lookup in gsub.LookupList.Lookup:
        for subtable in lookup.SubTable:
            ligatures = getattr(subtable, "ligatures", None)
            if not ligatures:
                continue
            for first, entries in ligatures.items():
                for entry in entries:
                    names = [first] + list(entry.Component)
                    if all(name in reverse for name in names):
                        sequences.add(
                            tuple(
                                min(reverse[name]) for name in names
                            )
                        )
    return sorted(sequences)


def main() -> None:
    font_path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_FONT
    emoji_path = (
        sys.argv[2] if len(sys.argv) > 2 else DEFAULT_EMOJI_FONT
    )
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
        entries.append((code, 2 if wide else 1, bitmap))
    # 💡 絵文字はカラーグリフ（種別3）として足す
    # 💡 既にモノクロ収録済みの文字はそちらを優先する
    try:
        emoji = ImageFont.truetype(emoji_path, 109)
    except OSError:
        emoji = None
        print(f"emoji font not found: {emoji_path} (skipped)")
    if emoji is not None:
        known = {code for code, _, _ in entries}
        emoji_notdef = render_emoji(emoji, "\U0010FFFF")
        for code in emoji_codes(emoji_path):
            if code in known:
                continue
            bitmap = render_emoji(emoji, chr(code))
            if bitmap == emoji_notdef:
                continue
            if not any(bitmap):
                continue
            entries.append((code, 3, bitmap))
        entries.sort(key=lambda entry: entry[0])
    out = bytearray()
    out += struct.pack("<I", len(entries))
    for code, kind, _ in entries:
        out += struct.pack("<IB", code, kind)
    for _, _, bitmap in entries:
        out += bitmap
    # 💡 複合絵文字シーケンス（SEQ1区画: 件数、各件は長さ・
    # 💡 コードポイント列・16x16 RGBA4444ビットマップ）
    sequences = []
    if emoji is not None:
        emoji_notdef = render_emoji(emoji, "\U0010FFFF")
        for sequence in emoji_sequences(emoji_path):
            text = "".join(chr(code) for code in sequence)
            bitmap = render_emoji(emoji, text)
            if bitmap == emoji_notdef or not any(bitmap):
                continue
            sequences.append((sequence, bitmap))
    out += b"SEQ1"
    out += struct.pack("<I", len(sequences))
    for sequence, bitmap in sequences:
        out += struct.pack("<B", len(sequence))
        for code in sequence:
            out += struct.pack("<I", code)
        out += bitmap
    print(f"{len(sequences)} emoji sequences")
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
