# 📌 Homebrew Formula / Scoop manifest 生成スクリプト
"""SHA256SUMS と版番号からパッケージマネージャ用定義を生成する。"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEMPLATE_DIR = ROOT / "packaging"

# 💡 テンプレート出力先と対応するプレースホルダー
ASSETS_MAP: dict[str, str] = {
    "SHA256_DARWIN_ARM64": "saba-darwin-arm64",
    "SHA256_LINUX_AMD64": "saba-linux-amd64",
    "SHA256_LINUX_ARM64": "saba-linux-arm64",
    "SHA256_WINDOWS_AMD64": "saba-windows-amd64.exe",
    "SHA256_RUST_DARWIN_ARM64": "saba-rust-darwin-arm64",
    "SHA256_RUST_LINUX_AMD64": "saba-rust-linux-amd64",
    "SHA256_RUST_LINUX_ARM64": "saba-rust-linux-arm64",
    "SHA256_RUST_WINDOWS_AMD64": "saba-rust-windows-amd64.exe",
}

TEMPLATES: tuple[tuple[str, str], ...] = (
    ("homebrew/saba.rb.template", "saba.rb"),
    ("homebrew/saba-rust.rb.template", "saba-rust.rb"),
    ("scoop/saba.json.template", "saba.json"),
    ("scoop/saba-rust.json.template", "saba-rust.json"),
)

VERSION_RE = re.compile(r"^\d+\.\d+\.\d+(?:[.-][0-9A-Za-z.]+)?$")
HEX64_RE = re.compile(r"^[0-9a-f]{64}$")


# 💡 SHA256SUMS を {ファイル名: sha256小文字} へ変換する
def parse_checksums(text: str) -> dict[str, str]:
    sums: dict[str, str] = {}
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) < 2:
            continue
        digest = parts[0].lower()
        name = parts[1].lstrip("*").strip()
        if not HEX64_RE.fullmatch(digest):
            raise ValueError(f"不正なSHA-256形式です: {raw_line}")
        if "/" in name or "\\" in name or name in ("", ".", ".."):
            raise ValueError(f"不正なアセット名です: {name}")
        sums[name] = digest
    return sums


# 💡 版番号の v 接頭辞を外して検証する
def normalize_version(version: str) -> str:
    cleaned = version.strip()
    if cleaned.startswith("v"):
        cleaned = cleaned[1:]
    if not VERSION_RE.fullmatch(cleaned):
        raise ValueError(
            f"版番号の形式が不正です: {version}（例: v0.1.0）"
        )
    return cleaned


# 💡 テンプレートを展開して出力先ディレクトリへ書く
def generate_manifests(
    version: str,
    checksums_path: Path,
    out_dir: Path,
    template_dir: Path = TEMPLATE_DIR,
) -> list[Path]:
    clean_version = normalize_version(version)
    sums = parse_checksums(checksums_path.read_text(encoding="utf-8"))

    replacements: dict[str, str] = {"{{VERSION}}": clean_version}
    missing: list[str] = []
    for placeholder, asset_name in ASSETS_MAP.items():
        digest = sums.get(asset_name)
        if digest is None:
            missing.append(asset_name)
            continue
        replacements[f"{{{{{placeholder}}}}}"] = digest
    if missing:
        raise ValueError(
            "SHA256SUMS に必要なバイナリがありません: "
            + ", ".join(missing)
        )

    out_dir.mkdir(parents=True, exist_ok=True)
    written: list[Path] = []
    for rel_src, out_name in TEMPLATES:
        src_path = template_dir / rel_src
        text = src_path.read_text(encoding="utf-8")
        for key, value in replacements.items():
            text = text.replace(key, value)
        if "{{" in text or "}}" in text:
            raise ValueError(
                f"未置換のプレースホルダーが残っています: {rel_src}"
            )
        if out_name.endswith(".json"):
            # 💡 出力JSONが構文的に正しいことを検証する
            json.loads(text)
        dest_path = out_dir / out_name
        dest_path.write_text(text, encoding="utf-8")
        written.append(dest_path)
    return written


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="SHA256SUMS から Homebrew / Scoop 定義を生成します。"
    )
    parser.add_argument(
        "--version",
        required=True,
        help="リリース版番号（例: v0.1.0 または 0.1.0）",
    )
    parser.add_argument(
        "--checksums",
        required=True,
        type=Path,
        help="SHA256SUMS ファイルのパス",
    )
    parser.add_argument(
        "--out",
        required=True,
        type=Path,
        help="生成ファイルの出力ディレクトリ",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if callable(reconfigure):
            reconfigure(encoding="utf-8", errors="replace")
    args = build_parser().parse_args(argv)
    try:
        written = generate_manifests(
            args.version, args.checksums, args.out
        )
    except (OSError, ValueError) as exc:
        print(f"エラー: {exc}", file=sys.stderr)
        return 1
    for path in written:
        print(f"生成しました: {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
