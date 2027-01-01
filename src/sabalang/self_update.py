# 📌 更新確認（Python版 saba self-update）
"""最新リリースの確認と、導入形態に応じた更新コマンドを案内する。"""

from __future__ import annotations

import json
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass

from . import __version__

DEFAULT_API_BASE = "https://api.github.com/repos/sabalang/sabalang/releases"
MAX_API_BYTES = 2 * 1024 * 1024
ALLOWED_HOSTS = frozenset({"api.github.com"})
LOOPBACK_HOSTS = frozenset({"127.0.0.1", "localhost", "::1"})

VERSION_RE = re.compile(
    r"^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$"
)


# 💡 SemVer 比較キー
@dataclass(frozen=True)
class ParsedVersion:
    major: int
    minor: int
    patch: int
    prerelease: tuple[str, ...]

    def as_text(self) -> str:
        base = f"{self.major}.{self.minor}.{self.patch}"
        if self.prerelease:
            return f"{base}-{'.'.join(self.prerelease)}"
        return base


# 💡 版番号文字列を検証して解析する
def parse_version(text: str) -> ParsedVersion:
    match = VERSION_RE.fullmatch(text.strip())
    if not match:
        raise ValueError(
            f"版番号の形式が不正です: {text}（例: v0.1.0）"
        )
    pre_raw = match.group(4)
    pre = tuple(pre_raw.split(".")) if pre_raw else ()
    return ParsedVersion(
        major=int(match.group(1)),
        minor=int(match.group(2)),
        patch=int(match.group(3)),
        prerelease=pre,
    )


# 💡 SemVer の大小を比較する（left < right なら -1）
def compare_versions(left: str, right: str) -> int:
    a = parse_version(left)
    b = parse_version(right)
    for x, y in ((a.major, b.major), (a.minor, b.minor), (a.patch, b.patch)):
        if x != y:
            return -1 if x < y else 1
    if not a.prerelease and not b.prerelease:
        return 0
    if not a.prerelease:
        return 1
    if not b.prerelease:
        return -1
    for part_a, part_b in zip(a.prerelease, b.prerelease):
        if part_a == part_b:
            continue
        num_a = part_a.isdigit()
        num_b = part_b.isdigit()
        if num_a and num_b:
            return -1 if int(part_a) < int(part_b) else 1
        if num_a != num_b:
            return -1 if num_a else 1
        return -1 if part_a < part_b else 1
    if len(a.prerelease) == len(b.prerelease):
        return 0
    return -1 if len(a.prerelease) < len(b.prerelease) else 1


# 💡 API ベース URL を検証して組み立てる
def resolve_api_url(target_version: str | None = None) -> str:
    base = os.environ.get("SABA_UPDATE_API_URL", DEFAULT_API_BASE).strip()
    base = base.rstrip("/")
    parsed = urllib.parse.urlparse(base)
    host = (parsed.hostname or "").lower()
    allow_http = os.environ.get("SABA_UPDATE_ALLOW_HTTP") == "1"
    if parsed.scheme == "https":
        pass
    elif parsed.scheme == "http" and allow_http and host in LOOPBACK_HOSTS:
        pass
    else:
        raise ValueError("SABA_UPDATE_API_URL には HTTPS URL を指定してください。")

    if target_version:
        cleaned = parse_version(target_version).as_text()
        return f"{base}/tags/v{cleaned}"
    return f"{base}/latest"


# 💡 GitHub Releases API から対象リリースのタグを取得する
def fetch_release_tag(
    target_version: str | None = None,
    timeout: float = 15.0,
) -> tuple[str, str]:
    url = resolve_api_url(target_version)
    request = urllib.request.Request(
        url,
        headers={
            "Accept": "application/vnd.github+json",
            "User-Agent": f"sabalang/{__version__} self-update",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            raw = response.read(MAX_API_BYTES + 1)
    except urllib.error.HTTPError as exc:
        if exc.code in (403, 429):
            raise RuntimeError(
                "GitHub API の回数制限に達しました。"
                "少し時間を置いてから再実行してください。"
            ) from exc
        if exc.code == 404:
            raise RuntimeError(
                "指定したリリースが見つかりませんでした。"
            ) from exc
        raise RuntimeError(
            f"リリース情報の取得に失敗しました（HTTP {exc.code}）。"
        ) from exc
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        raise RuntimeError(
            f"リリース情報へ接続できませんでした: {exc}"
        ) from exc

    if len(raw) > MAX_API_BYTES:
        raise RuntimeError("リリース情報のサイズが大きすぎます。")
    try:
        payload = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise RuntimeError("リリース情報のJSONを解釈できませんでした。") from exc
    if not isinstance(payload, dict):
        raise RuntimeError("リリース情報の形式が不正です。")
    tag = payload.get("tag_name")
    if not isinstance(tag, str) or not tag.strip():
        raise RuntimeError("リリース情報に tag_name がありません。")
    parse_version(tag)
    html_url = payload.get("html_url")
    release_url = html_url if isinstance(html_url, str) else ""
    return tag.strip(), release_url


# 💡 実行パスから適切な更新コマンドを判定する
def detect_upgrade_command(executable: str | None = None) -> str:
    exe = (executable or sys.executable).replace("\\", "/").lower()
    if "/pipx/" in exe:
        return "pipx upgrade sabalang"
    if "/uv/tools/" in exe or "/uv/" in exe:
        return "uv tool upgrade sabalang"
    return 'python -m pip install --upgrade "sabalang[discord]"'


# 📌 self-update CLI の本体
def run_self_update(
    check_only: bool = False,
    target_version: str | None = None,
    runtime: str | None = None,
) -> int:
    if runtime is not None and runtime not in ("go", "rust"):
        print(
            "エラー: --runtime は go または rust を指定してください。",
            file=sys.stderr,
        )
        return 2
    if runtime is not None:
        print(
            "注記: Python版では実行系を切り替えません。"
            "単体バイナリの導入・切替には install.sh / install.ps1 を"
            "使ってください。"
        )
    try:
        tag, release_url = fetch_release_tag(target_version)
        order = compare_versions(__version__, tag)
    except (ValueError, RuntimeError) as exc:
        print(f"エラー: {exc}", file=sys.stderr)
        return 1

    clean_tag = f"v{parse_version(tag).as_text()}"
    print(f"現在の版: v{__version__}")
    print(f"対象の版: {clean_tag}")
    if release_url:
        print(f"リリース: {release_url}")

    if order == 0:
        print("最新です。更新の必要はありません。")
        return 0
    if order > 0:
        print(
            "現在の版はリリース版より新しい状態です。"
            "更新の必要はありません。"
        )
        return 0

    command = detect_upgrade_command()
    if check_only:
        print(f"新しい版（{clean_tag}）があります。")
    else:
        print(
            "Python版では安全のため自動上書きは行いません。"
            f"新しい版（{clean_tag}）へ更新するには次を実行してください:"
        )
    print(f"  {command}")
    print(
        "単体バイナリ版は saba self-update（Go/Rust版）で"
        " SHA-256 検証付き更新ができます。"
    )
    return 0
