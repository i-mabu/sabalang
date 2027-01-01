# 📌 メディアファイル
"""添付ファイルと画像処理の安全な受け口。

ファイルは Botフォルダ内の相対パスだけを扱い、サイズと
拡張子を制限する。画像の生成と PNG の加工は標準ライブラリ
だけで行い、Pillow がある場合だけ他形式にも対応する。
"""

import hashlib
import logging
import mimetypes
import struct
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .errors import SabaError
from .paths import (  # noqa: F401  # 💡 既存の読み込み先を保つ
    AUDIO_FILE_EXTENSIONS,
    BLOCKED_EXTENSIONS,
    extension_of,
    validate_relative_path,
)

# 📌 上限と拡張子
MAX_ATTACHMENT_SIZE = 25_000_000
DEFAULT_DOWNLOAD_SIZE = 10_000_000
MAX_IMAGE_PIXELS = 16_000_000
IMAGE_EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"}
VIDEO_EXTENSIONS = {".mp4", ".webm", ".mov", ".m4v"}
SEND_EXTENSIONS = (
    IMAGE_EXTENSIONS | VIDEO_EXTENSIONS | AUDIO_FILE_EXTENSIONS
    | {".pdf", ".txt", ".md", ".csv", ".json", ".zip", ".log"})


@dataclass(slots=True)
class LocalFile:
    """Botフォルダ内のファイルを指す値。"""

    path: str
    filename: str = ""
    size: int = 0
    content_type: str = ""
    spoiler: bool = False
    description: str = ""
    width: int = 0
    height: int = 0
    # 💡 偽Discordでだけ使う仮想の中身。実接続では保持しない
    data: bytes | None = None

    def __post_init__(self) -> None:
        if not self.filename:
            self.filename = self.path.replace("\\", "/").rsplit("/", 1)[-1]
        if self.spoiler and not self.filename.startswith("SPOILER_"):
            self.filename = "SPOILER_" + self.filename
        if not self.content_type:
            self.content_type = guess_content_type(self.filename)
        if self.data is not None and not self.size:
            self.size = len(self.data)

    @property
    def extension(self) -> str:
        return extension_of(self.filename)

    @property
    def is_image(self) -> bool:
        return self.extension in IMAGE_EXTENSIONS

    @property
    def is_video(self) -> bool:
        return self.extension in VIDEO_EXTENSIONS

    @property
    def is_audio(self) -> bool:
        return self.extension in AUDIO_FILE_EXTENSIONS

    @property
    def is_gif(self) -> bool:
        return self.extension == ".gif"

    def __str__(self) -> str:
        return self.filename


def _image_pixels(image: Any) -> list[Any]:
    # 💡 Pillow 14でgetdataが消えるため新APIを優先し、旧版へ倒す
    flattened = getattr(image, "get_flattened_data", None)
    if flattened is not None:
        return list(flattened())
    return list(image.getdata())


def guess_content_type(filename: str) -> str:
    guessed, _encoding = mimetypes.guess_type(filename)
    return guessed or "application/octet-stream"


def resolve_under_base(base: Path, relative: str, what: str) -> Path:
    """相対パスを基点フォルダの中へ解決する。外へは出さない。"""
    path = (base / relative).resolve()
    if not path.is_relative_to(base.resolve()):
        raise SabaError(
            f"{what} のパスはBotフォルダ内の相対パスにしてください。")
    return path


def check_size(size: int, maximum: int, what: str,
               line: int | None = None) -> None:
    if size > maximum:
        raise SabaError(
            f"{what} が大きすぎます（{maximum}バイトまで）。", line)


def parse_color(text: str, what: str = "color") -> tuple[int, int, int]:
    cleaned = str(text or "").strip()
    if len(cleaned) != 7 or not cleaned.startswith("#"):
        raise SabaError(f"{what} は #RRGGBB の形で書いてください。")
    try:
        value = int(cleaned[1:], 16)
    except ValueError:
        raise SabaError(
            f"{what} は #RRGGBB の形で書いてください。") from None
    return (value >> 16) & 255, (value >> 8) & 255, value & 255


# 📌 PNG の読み書き（標準ライブラリのみ）
def encode_png(width: int, height: int,
               pixels: list[tuple[int, int, int, int]]) -> bytes:
    """RGBA の画素列を PNG へ符号化する。"""
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            raw.extend(pixels[y * width + x])

    def chunk(kind: bytes, data: bytes) -> bytes:
        body = kind + data
        return (struct.pack(">I", len(data)) + body
                + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF))

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(bytes(raw), 6))
            + chunk(b"IEND", b""))


def decode_png(data: bytes) -> tuple[int, int,
                                     list[tuple[int, int, int, int]]]:
    """8ビット・非インタレースの PNG を RGBA へ復号する。"""
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        raise SabaError("PNG ファイルではありません。")
    pos = 8
    width = height = 0
    bit_depth = color_type = 0
    palette: list[tuple[int, int, int]] = []
    transparency: bytes = b""
    compressed = bytearray()
    while pos + 8 <= len(data):
        length = struct.unpack(">I", data[pos:pos + 4])[0]
        kind = data[pos + 4:pos + 8]
        body = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            (width, height, bit_depth, color_type, _comp, _filt,
             interlace) = struct.unpack(">IIBBBBB", body[:13])
            if interlace:
                raise SabaError(
                    "インタレースPNGは加工できません。"
                    "Pillow を入れるか、別の画像を使ってください。")
            if bit_depth not in {8, 16}:
                raise SabaError(
                    "このPNGは加工できません（ビット深度）。"
                    "Pillow を入れるか、別の画像を使ってください。")
        elif kind == b"PLTE":
            palette = [(body[i], body[i + 1], body[i + 2])
                       for i in range(0, len(body) - 2, 3)]
        elif kind == b"tRNS":
            transparency = bytes(body)
        elif kind == b"IDAT":
            compressed.extend(body)
        elif kind == b"IEND":
            break
    if not width or not height or width * height > MAX_IMAGE_PIXELS:
        raise SabaError("画像の大きさが上限を超えています。")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color_type)
    if channels is None:
        raise SabaError("このPNGは加工できません（色形式）。")
    step = 2 if bit_depth == 16 else 1
    stride = width * channels * step
    # 💡 展開爆弾対策: 期待サイズ+1で打ち切って読む
    expected = height * (1 + stride)
    try:
        inflater = zlib.decompressobj()
        raw = inflater.decompress(bytes(compressed), expected + 1)
    except zlib.error:
        raise SabaError("PNG ファイルが壊れています。") from None
    if len(raw) > expected:
        raise SabaError("画像の大きさが上限を超えています。")
    rows: list[bytearray] = []
    offset = 0
    previous = bytearray(stride)
    bytes_per_pixel = channels * step
    for _y in range(height):
        if offset + 1 + stride > len(raw):
            raise SabaError("PNG ファイルが壊れています。")
        filter_kind = raw[offset]
        line = bytearray(raw[offset + 1:offset + 1 + stride])
        offset += 1 + stride
        for i in range(stride):
            left = line[i - bytes_per_pixel] if i >= bytes_per_pixel else 0
            up = previous[i]
            up_left = (previous[i - bytes_per_pixel]
                       if i >= bytes_per_pixel else 0)
            if filter_kind == 1:
                line[i] = (line[i] + left) & 255
            elif filter_kind == 2:
                line[i] = (line[i] + up) & 255
            elif filter_kind == 3:
                line[i] = (line[i] + (left + up) // 2) & 255
            elif filter_kind == 4:
                guess = left + up - up_left
                distances = (abs(guess - left), abs(guess - up),
                             abs(guess - up_left))
                predictor = (left, up, up_left)[
                    distances.index(min(distances))]
                line[i] = (line[i] + predictor) & 255
            elif filter_kind != 0:
                raise SabaError("PNG ファイルが壊れています。")
        rows.append(line)
        previous = line
    pixels: list[tuple[int, int, int, int]] = []
    for line in rows:
        for x in range(width):
            base = x * channels * step
            values = [line[base + c * step] for c in range(channels)]
            if color_type == 0:
                gray = values[0]
                pixels.append((gray, gray, gray, 255))
            elif color_type == 2:
                pixels.append((values[0], values[1], values[2], 255))
            elif color_type == 3:
                index = values[0]
                red, green, blue = (palette[index]
                                    if index < len(palette)
                                    else (0, 0, 0))
                alpha = (transparency[index]
                         if index < len(transparency) else 255)
                pixels.append((red, green, blue, alpha))
            elif color_type == 4:
                gray = values[0]
                pixels.append((gray, gray, gray, values[1]))
            else:
                pixels.append((values[0], values[1], values[2],
                               values[3]))
    return width, height, pixels


def png_size(data: bytes) -> tuple[int, int]:
    if len(data) < 24 or not data.startswith(b"\x89PNG\r\n\x1a\n"):
        return 0, 0
    width, height = struct.unpack(">II", data[16:24])
    return int(width), int(height)


def make_image_bytes(width: int, height: int, color: str = "#5865F2",
                     accent: str = "", text: str = "") -> bytes:
    """カード風の PNG を生成する。文字は模様の種にも使う。"""
    if not 16 <= width <= 4000 or not 16 <= height <= 4000:
        raise SabaError("画像の幅と高さは16〜4000にしてください。")
    if width * height > MAX_IMAGE_PIXELS:
        raise SabaError("画像の大きさが上限を超えています。")
    try:
        from PIL import Image, ImageDraw  # type: ignore[import-not-found]
    except ImportError:
        Image = None  # type: ignore[assignment]
    base = parse_color(color)
    accent_rgb = parse_color(accent) if accent else (
        255 - base[0] // 2, 255 - base[1] // 2, 255 - base[2] // 2)
    if Image is not None:
        image = Image.new("RGB", (width, height), base)
        draw = ImageDraw.Draw(image)
        band = max(8, height // 8)
        draw.rectangle([0, height - band, width, height], fill=accent_rgb)
        draw.rectangle([0, 0, width, max(4, height // 40)],
                       fill=accent_rgb)
        if text:
            draw.text((width // 16, height // 3), text[:100],
                      fill=(255, 255, 255))
        import io
        buffer = io.BytesIO()
        image.save(buffer, format="PNG")
        return buffer.getvalue()
    # 💡 Pillow が無い場合はグラデーションと帯、文字由来の模様にする
    seed = hashlib.sha256(text.encode("utf-8")).digest()
    pixels: list[tuple[int, int, int, int]] = []
    band = max(8, height // 8)
    for y in range(height):
        for x in range(width):
            ratio = (x + y) / max(1, width + height)
            red = int(base[0] * (1 - ratio) + accent_rgb[0] * ratio)
            green = int(base[1] * (1 - ratio) + accent_rgb[1] * ratio)
            blue = int(base[2] * (1 - ratio) + accent_rgb[2] * ratio)
            if y >= height - band or y < max(4, height // 40):
                red, green, blue = accent_rgb
            cell = seed[(x // 32 + y // 32) % len(seed)]
            if text and cell % 5 == 0 and band < y < height - band:
                red = min(255, red + 40)
                green = min(255, green + 40)
                blue = min(255, blue + 40)
            pixels.append((red, green, blue, 255))
    return encode_png(width, height, pixels)


def _transform_pixels(
        width: int, height: int,
        pixels: list[tuple[int, int, int, int]],
        options: dict[str, Any],
) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    crop_x = int(options.get("crop_x", 0) or 0)
    crop_y = int(options.get("crop_y", 0) or 0)
    crop_w = int(options.get("crop_width", 0) or 0)
    crop_h = int(options.get("crop_height", 0) or 0)
    if crop_w or crop_h:
        crop_w = crop_w or width - crop_x
        crop_h = crop_h or height - crop_y
        if (crop_x < 0 or crop_y < 0 or crop_w <= 0 or crop_h <= 0
                or crop_x + crop_w > width
                or crop_y + crop_h > height):
            raise SabaError("切り抜き範囲が画像の外です。")
        pixels = [pixels[(crop_y + y) * width + crop_x + x]
                  for y in range(crop_h) for x in range(crop_w)]
        width, height = crop_w, crop_h
    if options.get("grayscale"):
        gray_pixels = []
        for red, green, blue, alpha in pixels:
            gray = int(0.299 * red + 0.587 * green + 0.114 * blue)
            gray_pixels.append((gray, gray, gray, alpha))
        pixels = gray_pixels
    flip = str(options.get("flip", "") or "")
    if flip == "horizontal":
        pixels = [pixels[y * width + (width - 1 - x)]
                  for y in range(height) for x in range(width)]
    elif flip == "vertical":
        pixels = [pixels[(height - 1 - y) * width + x]
                  for y in range(height) for x in range(width)]
    elif flip:
        raise SabaError("flip は horizontal か vertical です。")
    rotate = int(options.get("rotate", 0) or 0) % 360
    if rotate not in {0, 90, 180, 270}:
        raise SabaError("rotate は0、90、180、270のどれかです。")
    for _ in range(rotate // 90):
        pixels = [pixels[(height - 1 - x) * width + y]
                  for y in range(width) for x in range(height)]
        width, height = height, width
    target_w = int(options.get("width", 0) or 0)
    target_h = int(options.get("height", 0) or 0)
    if target_w or target_h:
        if not target_w:
            target_w = max(1, round(width * target_h / height))
        if not target_h:
            target_h = max(1, round(height * target_w / width))
        if not 1 <= target_w <= 4000 or not 1 <= target_h <= 4000:
            raise SabaError("画像の幅と高さは1〜4000にしてください。")
        if target_w * target_h > MAX_IMAGE_PIXELS:
            raise SabaError("画像の大きさが上限を超えています。")
        pixels = [
            pixels[min(height - 1, y * height // target_h) * width
                   + min(width - 1, x * width // target_w)]
            for y in range(target_h) for x in range(target_w)]
        width, height = target_w, target_h
    return width, height, pixels


def process_image_bytes(data: bytes, source_name: str,
                        output_name: str,
                        options: dict[str, Any]) -> tuple[bytes, int, int]:
    """画像を加工する。PNG 同士は標準ライブラリで処理する。"""
    source_ext = extension_of(source_name)
    output_ext = extension_of(output_name)
    if source_ext not in IMAGE_EXTENSIONS:
        raise SabaError("加工できるのは画像ファイルです。")
    if output_ext not in IMAGE_EXTENSIONS:
        raise SabaError("出力先は画像ファイルにしてください。")
    try:
        from PIL import Image, ImageOps  # type: ignore[import-not-found]
    except ImportError:
        Image = None  # type: ignore[assignment]
    if Image is not None:
        import io
        Image.MAX_IMAGE_PIXELS = MAX_IMAGE_PIXELS
        try:
            with Image.open(io.BytesIO(data)) as opened:
                # 💡 展開前にヘッダの寸法で弾く（展開爆弾対策）
                if opened.width * opened.height > MAX_IMAGE_PIXELS:
                    raise SabaError(
                        "画像の大きさが上限を超えています。")
                image = opened.convert("RGBA")
        except SabaError:
            raise
        except Exception as exc:
            # 💡 Pillowの例外型は多岐にわたるため、原因を残して包む
            logging.getLogger("sabalang.media").debug(
                "画像を読めませんでした: %s", type(exc).__name__)
            raise SabaError(
                "画像ファイルが読めませんでした。") from exc
        width, height, pixels = _transform_pixels(
            image.width, image.height, _image_pixels(image), options)
        result = Image.new("RGBA", (width, height))
        result.putdata(pixels)
        if options.get("grayscale"):
            result = ImageOps.grayscale(result).convert("RGBA")
        buffer = io.BytesIO()
        format_name = {".jpg": "JPEG", ".jpeg": "JPEG",
                       ".png": "PNG", ".gif": "GIF",
                       ".webp": "WEBP", ".bmp": "BMP"}[output_ext]
        save_image = (result.convert("RGB")
                      if format_name in {"JPEG", "BMP"} else result)
        save_image.save(buffer, format=format_name)
        return buffer.getvalue(), width, height
    if source_ext != ".png" or output_ext != ".png":
        raise SabaError(
            "PNG以外の画像加工には Pillow が必要です。"
            "pip install Pillow で入れてください。")
    width, height, pixels = decode_png(data)
    width, height, pixels = _transform_pixels(
        width, height, pixels, options)
    return encode_png(width, height, pixels), width, height


def overlay_image_bytes(base_data: bytes, base_name: str,
                        overlay_data: bytes, overlay_name: str,
                        output_name: str,
                        options: dict[str, Any]) -> tuple[bytes, int, int]:
    """土台画像へ重ね画像を合成する（額縁合成用）。"""
    if extension_of(output_name) not in IMAGE_EXTENSIONS:
        raise SabaError("出力先は画像ファイルにしてください。")
    try:
        from PIL import Image  # type: ignore[import-not-found]
    except ImportError:
        Image = None  # type: ignore[assignment]
    pos_x = int(options.get("x", 0) or 0)
    pos_y = int(options.get("y", 0) or 0)
    if Image is not None:
        import io
        Image.MAX_IMAGE_PIXELS = MAX_IMAGE_PIXELS
        try:
            with Image.open(io.BytesIO(base_data)) as opened_base, \
                    Image.open(io.BytesIO(overlay_data)) as opened_over:
                if (opened_base.width * opened_base.height
                        > MAX_IMAGE_PIXELS
                        or opened_over.width * opened_over.height
                        > MAX_IMAGE_PIXELS):
                    raise SabaError(
                        "画像の大きさが上限を超えています。")
                base = opened_base.convert("RGBA")
                over = opened_over.convert("RGBA")
        except SabaError:
            raise
        except Exception as exc:
            # 💡 Pillowの例外型は多岐にわたるため、原因を残して包む
            logging.getLogger("sabalang.media").debug(
                "画像を読めませんでした: %s", type(exc).__name__)
            raise SabaError(
                "画像ファイルが読めませんでした。") from exc
        target_w = int(options.get("width", 0) or 0)
        target_h = int(options.get("height", 0) or 0)
        if target_w or target_h:
            target_w = target_w or base.width
            target_h = target_h or base.height
            if target_w * target_h > MAX_IMAGE_PIXELS:
                raise SabaError("画像の大きさが上限を超えています。")
            over = over.resize((target_w, target_h))
        base.alpha_composite(over, (pos_x, pos_y))
        buffer = io.BytesIO()
        format_name = {".jpg": "JPEG", ".jpeg": "JPEG",
                       ".png": "PNG", ".gif": "GIF",
                       ".webp": "WEBP", ".bmp": "BMP"}[
                           extension_of(output_name)]
        save_image = (base.convert("RGB")
                      if format_name in {"JPEG", "BMP"} else base)
        save_image.save(buffer, format=format_name)
        return buffer.getvalue(), base.width, base.height
    if (extension_of(base_name) != ".png"
            or extension_of(overlay_name) != ".png"
            or extension_of(output_name) != ".png"):
        raise SabaError(
            "PNG以外の合成には Pillow が必要です。"
            "pip install Pillow で入れてください。")
    width, height, pixels = decode_png(base_data)
    over_w, over_h, over_pixels = decode_png(overlay_data)
    target_w = int(options.get("width", 0) or 0)
    target_h = int(options.get("height", 0) or 0)
    if target_w or target_h:
        over_w, over_h, over_pixels = _transform_pixels(
            over_w, over_h, over_pixels,
            {"width": target_w or width, "height": target_h or height})
    result = list(pixels)
    for y in range(over_h):
        for x in range(over_w):
            dest_x, dest_y = pos_x + x, pos_y + y
            if not (0 <= dest_x < width and 0 <= dest_y < height):
                continue
            red, green, blue, alpha = over_pixels[y * over_w + x]
            if alpha == 0:
                continue
            index = dest_y * width + dest_x
            base_r, base_g, base_b, base_a = result[index]
            ratio = alpha / 255
            result[index] = (
                int(red * ratio + base_r * (1 - ratio)),
                int(green * ratio + base_g * (1 - ratio)),
                int(blue * ratio + base_b * (1 - ratio)),
                max(base_a, alpha))
    return encode_png(width, height, result), width, height


# 📌 額縁生成（素材ファイル不要）
# 💡 スタイル名は英語・日本語のどちらでも書けます
FRAME_STYLES = {
    "gold": "gold", "金": "gold",
    "wood": "wood", "木": "wood",
    "black": "black", "黒": "black",
    "white": "white", "白": "white",
    "silver": "silver", "銀": "silver",
}
# 💡 (暗い色, 基本色, 明るい色, 内側の縁取り, プレート地, プレート文字)
_FRAME_PALETTES = {
    "gold": ((122, 82, 8), (184, 134, 30), (246, 211, 101),
             (255, 242, 176), (146, 104, 24), (255, 246, 214)),
    "wood": ((62, 36, 18), (107, 63, 34), (156, 102, 58),
             (214, 176, 128), (84, 52, 28), (246, 230, 205)),
    "black": ((8, 8, 10), (28, 28, 33), (74, 74, 84),
              (150, 150, 160), (38, 38, 44), (235, 235, 240)),
    "white": ((176, 168, 152), (232, 227, 216), (255, 253, 248),
              (198, 188, 168), (240, 236, 226), (84, 76, 62)),
    "silver": ((110, 118, 128), (176, 184, 194), (238, 242, 246),
               (255, 255, 255), (150, 158, 168), (32, 38, 46)),
}
_FONT_CANDIDATES = (
    "/usr/share/fonts/opentype/noto/NotoSerifCJK-Bold.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
)


def _mix(color_a: tuple[int, int, int], color_b: tuple[int, int, int],
         ratio: float) -> tuple[int, int, int]:
    ratio = max(0.0, min(1.0, ratio))
    return tuple(int(a + (b - a) * ratio)  # type: ignore[return-value]
                 for a, b in zip(color_a, color_b))


def _frame_text(value: Any, what: str) -> str:
    if value is None:
        return ""
    text = " ".join(str(value).split())
    if len(text) > 100:
        raise SabaError(f"frame_image の {what} は100文字までに"
                        "してください。")
    return text


def frame_image_bytes(data: bytes, source_name: str, output_name: str,
                      options: dict[str, Any]) -> tuple[bytes, int, int]:
    """素材なしで額縁を生成して画像へ付ける。

    options: style（gold/wood/black/white/silver、金/木/黒/白/銀）、
    shadow（既定 true、壁と影付き）、title / author（下辺の
    プレートへ刻む、任意）、width（中身の幅、省略時は元の幅）、
    frame_width（額縁の太さ、省略時は自動）。
    """
    import math

    source_ext = extension_of(source_name)
    output_ext = extension_of(output_name)
    if source_ext not in IMAGE_EXTENSIONS:
        raise SabaError("額縁を付けられるのは画像ファイルです。")
    if output_ext not in IMAGE_EXTENSIONS:
        raise SabaError("出力先は画像ファイルにしてください。")
    style_key = str(options.get("style") or "gold").strip().lower()
    style = FRAME_STYLES.get(style_key)
    if style is None:
        raise SabaError(
            "frame_image の style は gold（金）、wood（木）、"
            "black（黒）、white（白）、silver（銀）のどれかです。")
    shadow = options.get("shadow", True)
    if not isinstance(shadow, bool):
        raise SabaError("frame_image の shadow は true か false です。")
    title = _frame_text(options.get("title"), "title")
    author = _frame_text(options.get("author"), "author")
    try:
        from PIL import Image, ImageDraw, ImageFont
    except ImportError:
        Image = None  # type: ignore[assignment]
    if (title or author) and Image is None:
        raise SabaError(
            "プレートの文字入れには Pillow が必要です。"
            "pip install Pillow で入れてください。")
    if output_ext != ".png" and Image is None:
        raise SabaError(
            "PNG以外の出力には Pillow が必要です。"
            "pip install Pillow で入れてください。")

    # 💡 中身を読み込み、指定幅へ滑らかに縮小する
    target_w = int(options.get("width", 0) or 0)
    if target_w and not 16 <= target_w <= 4000:
        raise SabaError("frame_image の width は16〜4000に"
                        "してください。")
    if Image is not None:
        import io
        try:
            Image.MAX_IMAGE_PIXELS = MAX_IMAGE_PIXELS
            with Image.open(io.BytesIO(data)) as opened:
                if opened.width * opened.height > MAX_IMAGE_PIXELS:
                    raise SabaError(
                        "画像の大きさが上限を超えています。")
                # 💡 EXIFの向きを反映してから使う（スマホ写真対策）
                from PIL import ImageOps
                picture = ImageOps.exif_transpose(opened).convert("RGBA")
        except SabaError:
            raise
        except Exception as exc:
            # 💡 Pillowの例外型は多岐にわたるため、原因を残して包む
            logging.getLogger("sabalang.media").debug(
                "画像を読めませんでした: %s", type(exc).__name__)
            raise SabaError(
                "画像ファイルが読めませんでした。") from exc
        if picture.width * picture.height > MAX_IMAGE_PIXELS:
            raise SabaError("画像の大きさが上限を超えています。")
        if target_w and target_w != picture.width:
            target_h = max(1, round(picture.height * target_w
                                    / picture.width))
            picture = picture.resize((target_w, target_h),
                                     Image.LANCZOS)
        inner_w, inner_h = picture.size
        inner = _image_pixels(picture)
        inner_has_alpha = picture.getchannel("A").getextrema()[0] < 255
    else:
        if source_ext != ".png":
            raise SabaError(
                "PNG以外の画像加工には Pillow が必要です。"
                "pip install Pillow で入れてください。")
        inner_w, inner_h, inner = decode_png(data)
        inner_has_alpha = any(pixel[3] < 255 for pixel in inner)
        if target_w and target_w != inner_w:
            inner_w, inner_h, inner = _transform_pixels(
                inner_w, inner_h, inner, {"width": target_w})

    # 💡 寸法を決める（額縁・マット・プレート・影の余白）
    frame_w = int(options.get("frame_width", 0) or 0)
    if frame_w and not 8 <= frame_w <= 240:
        raise SabaError("frame_image の frame_width は8〜240に"
                        "してください。")
    if not frame_w:
        frame_w = max(20, min(76, round(inner_w * 0.062)))
    mat = max(10, round(frame_w * 0.55))
    scale = max(0.5, inner_w / 800)
    plate_lines = [line for line in (title, author) if line]
    bottom_w = frame_w
    if plate_lines:
        bottom_w = max(frame_w, round((64 if len(plate_lines) > 1
                                       else 52) * scale))
    pad = round(frame_w * 0.95) if shadow else 0
    total_w = pad * 2 + frame_w * 2 + mat * 2 + inner_w
    total_h = (pad * 2 + frame_w + bottom_w + mat * 2 + inner_h)
    if total_w * total_h > MAX_IMAGE_PIXELS:
        raise SabaError("画像の大きさが上限を超えています。")
    dark, base, light, trim, plate_bg, plate_fg = _FRAME_PALETTES[style]
    canvas: list[tuple[int, int, int, int]] = [
        (0, 0, 0, 0)] * (total_w * total_h)

    def fill_rect(x0: int, y0: int, x1: int, y1: int,
                  color: tuple[int, int, int], alpha: int = 255) -> None:
        # 💡 行スライスで一括塗りする（画素ごとのループを避ける）
        x0, y0 = max(0, x0), max(0, y0)
        x1, y1 = min(total_w - 1, x1), min(total_h - 1, y1)
        if x1 < x0 or y1 < y0:
            return
        row = [(color[0], color[1], color[2], alpha)] * (x1 - x0 + 1)
        for y in range(y0, y1 + 1):
            canvas[y * total_w + x0:y * total_w + x1 + 1] = row

    def blend_rect(x0: int, y0: int, x1: int, y1: int,
                   color: tuple[int, int, int], ratio: float) -> None:
        x0, y0 = max(0, x0), max(0, y0)
        x1, y1 = min(total_w - 1, x1), min(total_h - 1, y1)
        if x1 < x0 or y1 < y0 or ratio <= 0:
            return
        keep = 1 - ratio
        cr, cg, cb = color[0] * ratio, color[1] * ratio, color[2] * ratio
        for y in range(y0, y1 + 1):
            base_i = y * total_w + x0
            canvas[base_i:base_i + x1 - x0 + 1] = [
                (int(r * keep + cr), int(g * keep + cg),
                 int(b * keep + cb), a)
                for r, g, b, a in canvas[base_i:base_i + x1 - x0 + 1]]

    # 💡 壁（影のときだけ）と、ぼかした影
    fx, fy = pad, pad
    fw, fh = total_w - pad * 2, total_h - pad * 2
    if shadow:
        for y in range(total_h):
            wall = _mix((238, 235, 229), (214, 210, 201),
                        y / max(1, total_h - 1))
            fill_rect(0, y, total_w - 1, y, wall)
        blur = max(6, round(frame_w * 0.45))
        off_x, off_y = round(pad * 0.32), round(pad * 0.42)
        sx0, sy0 = fx + off_x, fy + off_y
        sx1, sy1 = sx0 + fw - 1, sy0 + fh - 1
        for y in range(max(0, sy0 - blur), min(total_h, sy1 + blur + 1)):
            dy = max(sy0 - y, y - sy1, 0)
            if dy >= blur:
                continue
            base_i = y * total_w
            if fy <= y < fy + fh:
                spans = ((max(0, sx0 - blur), fx - 1),
                         (fx + fw, min(total_w - 1, sx1 + blur)))
            else:
                spans = ((max(0, sx0 - blur),
                          min(total_w - 1, sx1 + blur)),)
            for span_x0, span_x1 in spans:
              for x in range(span_x0, span_x1 + 1):
                dx = max(sx0 - x, x - sx1, 0)
                dist = math.hypot(dx, dy)
                if dist < blur:
                    ratio = (1 - dist / blur) ** 2 * 0.42
                    r, g, b, _a = canvas[base_i + x]
                    canvas[base_i + x] = (int(r * (1 - ratio)),
                                          int(g * (1 - ratio)),
                                          int(b * (1 - ratio)), 255)

    # 💡 額縁本体：同心の矩形で断面の盛り上がりを表す
    fill_rect(fx, fy, fx + fw - 1, fy + fh - 1, base)
    steps = max(frame_w, bottom_w)
    for i in range(steps):
        depth = min(i / frame_w, 1.0)
        profile = math.sin(depth * math.pi * 0.82)
        color = _mix(dark, base, 0.25 + profile * 0.75)
        if style == "wood":
            grain = math.sin(i * 0.9 + math.sin(i * 0.23) * 2.4)
            color = _mix(color, dark if grain > 0 else light,
                         abs(grain) * 0.18)
        if i < max(2, round(frame_w * 0.05)):
            color = _mix(color, dark, 0.55)
        x0, y0 = fx + i, fy + i
        x1, y1 = fx + fw - 1 - i, fy + fh - 1 - i
        if i < frame_w:
            fill_rect(x0, y0, x1, y0, color)          # 上辺
            fill_rect(x0, y0, x0, y1, color)          # 左辺
            fill_rect(x1, y0, x1, y1, color)          # 右辺
        if i < bottom_w:
            fill_rect(x0, y1, x1, y1, color)          # 下辺
    # 💡 上辺・左辺に光、下辺・右辺に影を落とす
    for i in range(frame_w):
        fade = math.sin(min(1.0, i / frame_w) * math.pi)
        blend_rect(fx + i, fy + i, fx + fw - 1 - i, fy + i,
                   light, 0.16 * fade)
        blend_rect(fx + i, fy + i, fx + i, fy + fh - 1 - i,
                   light, 0.10 * fade)
        blend_rect(fx + fw - 1 - i, fy + i, fx + fw - 1 - i,
                   fy + fh - 1 - i, dark, 0.08 * fade)
    for i in range(bottom_w):
        fade = math.sin(min(1.0, i / bottom_w) * math.pi)
        blend_rect(fx + i, fy + fh - 1 - i, fx + fw - 1 - i,
                   fy + fh - 1 - i, dark, 0.14 * fade)
    # 💡 内側の縁取り線
    trim_w = max(2, round(frame_w * 0.07))
    for i in range(trim_w):
        x0 = fx + frame_w - trim_w + i
        y0 = fy + frame_w - trim_w + i
        x1 = fx + fw - frame_w + trim_w - 1 - i
        y1 = fy + fh - bottom_w + trim_w - 1 - i
        fill_rect(x0, y0, x1, y0, trim)
        fill_rect(x0, y1, x1, y1, trim)
        fill_rect(x0, y0, x0, y1, trim)
        fill_rect(x1, y0, x1, y1, trim)
    # 💡 四隅の飾り（ひし形）
    corner = max(5, round(frame_w * 0.20))
    corner_color = _mix(base, light, 0.65)
    for cx, cy in ((fx + frame_w // 2, fy + frame_w // 2),
                   (fx + fw - frame_w // 2 - 1, fy + frame_w // 2),
                   (fx + frame_w // 2, fy + fh - bottom_w // 2 - 1),
                   (fx + fw - frame_w // 2 - 1,
                    fy + fh - bottom_w // 2 - 1)):
        for dy in range(-corner, corner + 1):
            span = corner - abs(dy)
            fill_rect(cx - span, cy + dy, cx + span, cy + dy,
                      corner_color)

    # 💡 マット（台紙）と中身
    mx, my = fx + frame_w, fy + frame_w
    mw, mh = fw - frame_w * 2, fh - frame_w - bottom_w
    for y in range(my, my + mh):
        fill_rect(mx, y, mx + mw - 1, y,
                  _mix((250, 248, 242), (238, 234, 224),
                       (y - my) / max(1, mh - 1)))
    ix, iy = mx + mat, my + mat
    has_alpha = inner_has_alpha
    for y in range(inner_h):
        row = inner[y * inner_w:(y + 1) * inner_w]
        if has_alpha:
            row = [(
                int(r * a / 255 + 246 * (1 - a / 255)),
                int(g * a / 255 + 243 * (1 - a / 255)),
                int(b * a / 255 + 235 * (1 - a / 255)), 255)
                for r, g, b, a in row]
        # 💡 不透明なら行をそのまま使う
        canvas[(iy + y) * total_w + ix:
               (iy + y) * total_w + ix + inner_w] = row
    # 💡 中身の内影（上・左）
    for i in range(6):
        blend_rect(ix, iy + i, ix + inner_w - 1, iy + i,
                   (0, 0, 0), (6 - i) * 0.045)
        blend_rect(ix + i, iy, ix + i, iy + inner_h - 1,
                   (0, 0, 0), (6 - i) * 0.035)

    if Image is None:
        return encode_png(total_w, total_h, canvas), total_w, total_h

    import io
    result = Image.new("RGBA", (total_w, total_h))
    result.putdata(canvas)
    # 💡 プレート（タイトル・作者）を下辺中央へ刻む
    if plate_lines:
        draw = ImageDraw.Draw(result)
        font_path = next((path for path in _FONT_CANDIDATES
                          if Path(path).exists()), "")
        plate_h = min(bottom_w - round(10 * scale),
                      round((58 if len(plate_lines) > 1 else 42)
                            * scale))
        plate_h = max(plate_h, 24)
        sizes = [round(24 * scale), round(18 * scale)]

        def load_font(size: int) -> Any:
            if font_path:
                return ImageFont.truetype(font_path, max(10, size))
            return ImageFont.load_default()

        def fit_text(text: str, size: int, max_w: int) -> Any:
            while size > 10:
                font = load_font(size)
                if draw.textlength(text, font=font) <= max_w:
                    return font, text
                size -= 2
            font = load_font(10)
            while text and draw.textlength(text + "…",
                                           font=font) > max_w:
                text = text[:-1]
            return font, text + "…" if text else ""

        max_text_w = round(fw * 0.62)
        fitted = [fit_text(line, sizes[min(i, 1)], max_text_w)
                  for i, line in enumerate(plate_lines)]
        text_w = max(draw.textlength(text, font=font)
                     for font, text in fitted)
        plate_w = int(min(fw - frame_w, text_w + 44 * scale))
        plate_x = fx + (fw - plate_w) // 2
        plate_y = fy + fh - bottom_w + (bottom_w - plate_h) // 2
        radius = max(4, round(6 * scale))
        draw.rounded_rectangle(
            [plate_x, plate_y, plate_x + plate_w, plate_y + plate_h],
            radius=radius, fill=plate_bg + (255,),
            outline=_mix(plate_bg, (0, 0, 0), 0.35) + (255,),
            width=max(1, round(2 * scale)))
        draw.rounded_rectangle(
            [plate_x + 3, plate_y + 3, plate_x + plate_w - 3,
             plate_y + plate_h - 3],
            radius=max(3, radius - 2),
            outline=_mix(plate_bg, (255, 255, 255), 0.35) + (255,),
            width=1)
        heights = [round(font.size * 1.18) for font, _text in fitted]
        cursor = plate_y + (plate_h - sum(heights)) / 2
        for (font, text), line_h in zip(fitted, heights):
            draw.text((plate_x + plate_w / 2, cursor + line_h / 2),
                      text, font=font, fill=plate_fg + (255,),
                      anchor="mm")
            cursor += line_h
    buffer = io.BytesIO()
    format_name = {".jpg": "JPEG", ".jpeg": "JPEG", ".png": "PNG",
                   ".gif": "GIF", ".webp": "WEBP",
                   ".bmp": "BMP"}[output_ext]
    save_image = (result.convert("RGB")
                  if format_name in {"JPEG", "BMP"} else result)
    save_image.save(buffer, format=format_name)
    return buffer.getvalue(), total_w, total_h


# 📌 名言画像生成（Make it a Quote 風）
QUOTE_IMAGE_WIDTH = 1200
QUOTE_IMAGE_HEIGHT = 675


def _quote_wrap(draw: Any, text: str, font: Any,
                max_width: int, measure: Any = None,
                size: int = 16) -> list[str]:
    # 💡 日本語は文字単位、英単語はなるべく割らない折り返し
    lines: list[str] = []
    for paragraph in text.split("\n"):
        line = ""
        for ch in paragraph:
            trial = line + ch
            trial_w = (measure(trial, font, size) if measure
                       else draw.textlength(trial, font=font))
            if line and trial_w > max_width:
                lines.append(line)
                line = "" if ch == " " else ch
            else:
                line = trial
        lines.append(line)
    return lines


def quote_image_bytes(data: bytes, source_name: str, output_name: str,
                      options: dict[str, Any]) -> tuple[bytes, int, int]:
    """アバターと発言から名言画像（1200x675）を生成する。

    options: text（本文、必須、300文字まで）、author（表示名）、
    username（@なしのユーザー名）。左に大きなアバターを
    グレースケールで置き黒へフェードさせ、右に大きな引用文と
    名前を描く。日本語フォントは Noto Sans CJK 等の
    システムフォントを使う。
    """
    if extension_of(source_name) not in IMAGE_EXTENSIONS:
        raise SabaError("名言画像のアバターは画像ファイルです。")
    if extension_of(output_name) not in IMAGE_EXTENSIONS:
        raise SabaError("出力先は画像ファイルにしてください。")
    text = str(options.get("text") or "").strip()
    if not text:
        raise SabaError("make_quote_image には text が必要です。")
    if len(text) > 300:
        raise SabaError(
            "make_quote_image の text は300文字までにしてください。")
    author = " ".join(str(options.get("author") or "").split())[:100]
    username = " ".join(
        str(options.get("username") or "").split())[:100]
    try:
        from PIL import Image, ImageDraw, ImageFont, ImageOps
    except ImportError:
        raise SabaError(
            "名言画像の生成には Pillow が必要です。"
            "pip install Pillow で入れてください。") from None
    import io
    Image.MAX_IMAGE_PIXELS = MAX_IMAGE_PIXELS
    try:
        with Image.open(io.BytesIO(data)) as opened:
            if opened.width * opened.height > MAX_IMAGE_PIXELS:
                raise SabaError("画像の大きさが上限を超えています。")
            avatar = ImageOps.exif_transpose(opened).convert("RGB")
    except SabaError:
        raise
    except Exception as exc:
        logging.getLogger("sabalang.media").debug(
            "画像を読めませんでした: %s", type(exc).__name__)
        raise SabaError("画像ファイルが読めませんでした。") from exc
    width, height = QUOTE_IMAGE_WIDTH, QUOTE_IMAGE_HEIGHT
    canvas = Image.new("RGB", (width, height), (0, 0, 0))
    # 💡 左のアバター: 正方形へ切り抜き、白黒化して右端を黒へ溶かす
    side = min(avatar.width, avatar.height)
    avatar = avatar.crop(((avatar.width - side) // 2,
                          (avatar.height - side) // 2,
                          (avatar.width + side) // 2,
                          (avatar.height + side) // 2))
    avatar = avatar.resize((height, height), Image.LANCZOS)
    avatar = ImageOps.grayscale(avatar).convert("RGB")
    fade_start = int(height * 0.45)
    pixels = avatar.load()
    for x in range(fade_start, height):
        ratio = (x - fade_start) / max(1, height - fade_start)
        keep = (1 - ratio) ** 1.5
        for y in range(height):
            red, green, blue = pixels[x, y]
            pixels[x, y] = (int(red * keep), int(green * keep),
                            int(blue * keep))
    canvas.paste(avatar, (0, 0))
    draw = ImageDraw.Draw(canvas)
    quote_fonts = (
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ) + _FONT_CANDIDATES
    font_path = next((path for path in quote_fonts
                      if Path(path).exists()), "")
    emoji_path = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"

    def load_font(size: int) -> Any:
        if font_path:
            return ImageFont.truetype(font_path, size)
        return ImageFont.load_default()

    def is_emoji(ch: str) -> bool:
        code = ord(ch)
        return (code >= 0x1F000 or 0x2600 <= code <= 0x27BF
                or code in {0x203C, 0x2049, 0x3030, 0x303D})

    def text_width(text: str, font: Any, size: int) -> float:
        width = 0.0
        run = ""
        for ch in text:
            if is_emoji(ch):
                if run:
                    width += draw.textlength(run, font=font)
                    run = ""
                width += size
            elif ord(ch) in {0xFE0F, 0x200D}:
                continue
            else:
                run += ch
        if run:
            width += draw.textlength(run, font=font)
        return width

    def draw_line(x: int, y: int, text: str, font: Any,
                  size: int, fill: tuple[int, int, int]) -> None:
        cursor = float(x)
        run = ""
        for ch in text:
            if is_emoji(ch):
                if run:
                    draw.text((cursor, y), run, font=font, fill=fill)
                    cursor += draw.textlength(run, font=font)
                    run = ""
                if Path(emoji_path).exists():
                    # 💡 カラー絵文字は109px固定のため別描画して縮小
                    emoji_font = ImageFont.truetype(emoji_path, 109)
                    glyph = Image.new("RGBA", (160, 160), (0, 0, 0, 0))
                    ImageDraw.Draw(glyph).text(
                        (8, 8), ch, font=emoji_font,
                        embedded_color=True)
                    glyph = glyph.resize((size, size), Image.LANCZOS)
                    canvas.paste(glyph, (int(cursor), y + 2), glyph)
                cursor += size
            elif ord(ch) in {0xFE0F, 0x200D}:
                continue
            else:
                run += ch
        if run:
            draw.text((cursor, y), run, font=font, fill=fill)

    text_x = int(width * 0.52)
    text_w = width - text_x - 56
    # 💡 引用符を薄く大きく置く
    draw.text((text_x - 8, 36), "\u201c", font=load_font(110),
              fill=(90, 90, 90))
    # 💡 本文は収まる最大の文字サイズを選ぶ
    chosen: tuple[Any, list[str], int] | None = None
    for size in range(62, 25, -2):
        font = load_font(size)
        lines = _quote_wrap(draw, text, font, text_w, text_width, size)
        line_h = round(size * 1.32)
        if len(lines) * line_h <= 360:
            chosen = (font, lines, line_h)
            break
    if chosen is None:
        font = load_font(26)
        lines = _quote_wrap(draw, text, font, text_w, text_width, size)[:10]
        chosen = (font, lines, round(26 * 1.32))
    font, lines, line_h = chosen
    block_h = len(lines) * line_h
    cursor = max(120, (height - 150 - block_h) // 2)
    for line in lines:
        draw_line(text_x, cursor, line, font,
                  round(line_h / 1.32), (255, 255, 255))
        cursor += line_h
    # 💡 名前とユーザー名は下部へ
    name_y = height - 132
    if author:
        draw.text((text_x, name_y), author, font=load_font(38),
                  fill=(255, 255, 255))
    if username:
        draw.text((text_x, name_y + 52), "@" + username,
                  font=load_font(28), fill=(160, 160, 160))
    buffer = io.BytesIO()
    format_name = {".jpg": "JPEG", ".jpeg": "JPEG", ".png": "PNG",
                   ".gif": "GIF", ".webp": "WEBP",
                   ".bmp": "BMP"}[extension_of(output_name)]
    canvas.save(buffer, format=format_name)
    return buffer.getvalue(), width, height


def image_info(data: bytes, filename: str) -> dict[str, Any]:
    width, height = png_size(data)
    if not width:
        try:
            from PIL import Image  # type: ignore[import-not-found]
            import io
            with Image.open(io.BytesIO(data)) as image:
                width, height = image.size
        except (ImportError, OSError, ValueError, SyntaxError):
            width, height = 0, 0
    return {
        "filename": filename,
        "extension": extension_of(filename).lstrip("."),
        "format": extension_of(filename).lstrip("."),
        "size": len(data),
        "width": width,
        "height": height,
        "content_type": guess_content_type(filename),
    }
