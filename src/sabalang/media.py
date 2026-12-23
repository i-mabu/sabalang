# 📌 メディアファイル
"""添付ファイルと画像処理の安全な受け口。

ファイルは Botフォルダ内の相対パスだけを扱い、サイズと
拡張子を制限する。画像の生成と PNG の加工は標準ライブラリ
だけで行い、Pillow がある場合だけ他形式にも対応する。
"""

import hashlib
import mimetypes
import struct
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .errors import SabaError

# 📌 上限と拡張子
MAX_ATTACHMENT_SIZE = 25_000_000
DEFAULT_DOWNLOAD_SIZE = 10_000_000
MAX_IMAGE_PIXELS = 16_000_000
IMAGE_EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"}
VIDEO_EXTENSIONS = {".mp4", ".webm", ".mov", ".m4v"}
AUDIO_FILE_EXTENSIONS = {
    ".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac", ".webm"}
SEND_EXTENSIONS = (
    IMAGE_EXTENSIONS | VIDEO_EXTENSIONS | AUDIO_FILE_EXTENSIONS
    | {".pdf", ".txt", ".md", ".csv", ".json", ".zip", ".log"})
# 💡 実行形式は受け取り・送信のどちらでも扱わない
BLOCKED_EXTENSIONS = {
    ".exe", ".dll", ".bat", ".cmd", ".sh", ".ps1", ".msi", ".com",
    ".scr", ".jar", ".app", ".dmg", ".vbs", ".js", ".html", ".htm"}


@dataclass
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


def extension_of(filename: str) -> str:
    name = str(filename or "").replace("\\", "/").rsplit("/", 1)[-1]
    if "." not in name:
        return ""
    return "." + name.rsplit(".", 1)[-1].lower()


def guess_content_type(filename: str) -> str:
    guessed, _encoding = mimetypes.guess_type(filename)
    return guessed or "application/octet-stream"


def validate_relative_path(text: str, what: str,
                           extensions: set[str] | None = None,
                           line: int | None = None) -> str:
    """Botフォルダ内の相対パスだけを受け付ける。"""
    cleaned = str(text or "").strip().replace("\\", "/")
    if "://" in cleaned or cleaned.startswith(("http:", "https:")):
        raise SabaError(
            f"{what} ではURLを使えません。Botフォルダへ置いた"
            "ファイルの相対パスを指定してください。", line)
    parts = [part for part in cleaned.split("/") if part not in {"", "."}]
    if (not parts or cleaned.startswith(("/", "~"))
            or ".." in parts or ":" in parts[0]):
        raise SabaError(
            f"{what} のパスはBotフォルダ内の相対パスにしてください"
            "（例: assets/cat.png）。", line)
    normalized = "/".join(parts)
    suffix = extension_of(normalized)
    if suffix in BLOCKED_EXTENSIONS:
        raise SabaError(
            f"{what} では実行形式のファイル（{suffix}）を"
            "扱えません。", line)
    if extensions is not None and suffix not in extensions:
        raise SabaError(
            f"{what} に使えるのは "
            + "、".join(sorted(extensions)) + " ファイルです。", line)
    return normalized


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
    try:
        raw = zlib.decompress(bytes(compressed))
    except zlib.error:
        raise SabaError("PNG ファイルが壊れています。") from None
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
        try:
            image = Image.open(io.BytesIO(data)).convert("RGBA")
        except Exception:
            raise SabaError("画像ファイルが読めませんでした。") from None
        if image.width * image.height > MAX_IMAGE_PIXELS:
            raise SabaError("画像の大きさが上限を超えています。")
        width, height, pixels = _transform_pixels(
            image.width, image.height, list(image.getdata()), options)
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
        try:
            base = Image.open(io.BytesIO(base_data)).convert("RGBA")
            over = Image.open(io.BytesIO(overlay_data)).convert("RGBA")
        except Exception:
            raise SabaError("画像ファイルが読めませんでした。") from None
        target_w = int(options.get("width", 0) or 0)
        target_h = int(options.get("height", 0) or 0)
        if target_w or target_h:
            target_w = target_w or base.width
            target_h = target_h or base.height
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


def image_info(data: bytes, filename: str) -> dict[str, Any]:
    width, height = png_size(data)
    if not width:
        try:
            from PIL import Image  # type: ignore[import-not-found]
            import io
            with Image.open(io.BytesIO(data)) as image:
                width, height = image.size
        except Exception:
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
