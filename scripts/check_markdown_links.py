# 📌 Markdownの相対リンク切れ検査（日本語正本化の参照漏れを止める）
"""リポジトリ内のMarkdown相対リンクが実在するファイルを指すか検査する。

外部URL・アンカーのみ・メールは対象外。コードブロック内の
リンク記法は例示として扱い、検査しない。
"""

from __future__ import annotations

import pathlib
import re
import sys
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent
# 💡 検査対象外の生成物・依存ディレクトリ
SKIP_DIRS = {".git", ".venv", "node_modules", "dist", "build", "target"}
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
FENCE_RE = re.compile(r"^```.*?^```", re.M | re.S)


# 💡 対象Markdownを列挙する
def markdown_files() -> list[pathlib.Path]:
    files = []
    for path in ROOT.rglob("*.md"):
        if any(part in SKIP_DIRS for part in path.relative_to(ROOT).parts):
            continue
        files.append(path)
    return sorted(files)


# 💡 相対リンク先が実在するか確かめる
def broken_links(path: pathlib.Path) -> list[str]:
    text = FENCE_RE.sub("", path.read_text(encoding="utf-8"))
    broken = []
    for target in LINK_RE.findall(text):
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        target_path = urllib.parse.unquote(target.split("#", 1)[0])
        if not target_path:
            continue
        if not (path.parent / target_path).exists():
            broken.append(target)
    return broken


# 📌 検査の入口（切れがあれば件数と場所を出して失敗させる）
def main() -> int:
    files = markdown_files()
    failures = []
    for path in files:
        for target in broken_links(path):
            failures.append(f"{path.relative_to(ROOT)}: {target}")
    if failures:
        print(f"markdown links broken: {len(failures)}件")
        for failure in failures:
            print(f"  {failure}")
        return 1
    print(f"markdown links ok: {len(files)} files, broken 0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
