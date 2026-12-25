# 📌 依存宣言とロックの一致検査（ずれ・空回りをCIで止める）
"""pyproject.toml の直接依存固定と requirements.lock.txt の一致を検査する。

使い方:
    python scripts/check_dependencies.py              # 宣言とロックの一致
    .venv の python scripts/check_dependencies.py --installed
        # 実体（導入済み）とも一致。仮想環境で実行すること
        # （素の環境ではランナー同梱の道具類まで対象になるため）
"""

from __future__ import annotations

import argparse
import importlib.metadata
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOCK = ROOT / "requirements.lock.txt"
# 💡 PyPIに無く固定できない例外はここへ明記し、増えたら気づけるようにする
UNPINNED_ALLOWED = {"discord-ext-voice-recv"}
# 💡 ロックが空・極端に少ない場合は空回りとして失敗させる
MIN_LOCK_ENTRIES = 10
# 💡 導入済み検査で対象外にする土台パッケージ
INSTALLED_IGNORED = {"pip", "setuptools", "wheel", "sabalang"}


def configure_output(streams=None) -> None:
    """Windowsコンソールでも日本語の案内を出せるようUTF-8へそろえる。"""
    for stream in streams or (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if reconfigure is not None:
            reconfigure(encoding="utf-8", errors="replace")


def normalize(name: str) -> str:
    """パッケージ名を比較用にそろえる。"""
    return re.sub(r"[-_.]+", "-", name).lower()


def parse_lock(text: str) -> dict[str, str]:
    """ロックの各行が == 固定であることを確かめて辞書にする。"""
    entries: dict[str, str] = {}
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        match = re.fullmatch(
            r"([A-Za-z0-9_.-]+)==([^\s;]+)(?:\s*;.*)?", line)
        if not match:
            raise SystemExit(f"ロックに固定でない行があります: {line}")
        entries[normalize(match.group(1))] = match.group(2)
    if len(entries) < MIN_LOCK_ENTRIES:
        raise SystemExit(
            f"ロックの件数が少なすぎます: {len(entries)}件"
            f"（最低{MIN_LOCK_ENTRIES}件）")
    return entries


def parse_declared() -> dict[str, str]:
    """pyproject.toml の直接依存が固定されていることを確かめる。"""
    data = tomllib.loads((ROOT / "pyproject.toml").read_text("utf-8"))
    specs: list[str] = list(data["build-system"]["requires"])
    specs += list(data["project"].get("dependencies", []))
    for extra_specs in data["project"].get(
            "optional-dependencies", {}).values():
        specs += list(extra_specs)
    declared: dict[str, str] = {}
    for spec in specs:
        match = re.fullmatch(
            r"([A-Za-z0-9_.-]+)==([^\s;]+)(?:\s*;.*)?", spec.strip())
        if not match:
            name = re.split(r"[<>=!~ ;\[]", spec.strip())[0]
            if normalize(name) in UNPINNED_ALLOWED:
                continue
            raise SystemExit(f"直接依存が固定されていません: {spec}")
        name = normalize(match.group(1))
        version = match.group(2)
        if name in declared and declared[name] != version:
            raise SystemExit(
                f"直接依存の固定が食い違っています: {name} "
                f"{declared[name]} != {version}")
        declared[name] = version
    return declared


def in_virtualenv(prefix: str | None = None,
                  base_prefix: str | None = None) -> bool:
    """仮想環境の中で実行されているか確かめる。"""
    return (prefix or sys.prefix) != (base_prefix or sys.base_prefix)


def check_installed(lock: dict[str, str],
                    installed: dict[str, str] | None = None,
                    virtualenv: bool | None = None) -> None:
    """導入済みパッケージがロックどおりか確かめる。

    対象はプロジェクトが導入した依存だけに絞るため、仮想環境での
    実行を必須にする。素の環境ではOSやCIランナーに最初から入って
    いる道具類（pipx等）まで「ロックに無い」として引っかかる。
    """
    if virtualenv is None:
        virtualenv = in_virtualenv()
    if not virtualenv:
        raise SystemExit(
            "導入実体の検査は仮想環境で実行してください"
            "（素の環境では同梱の道具類まで対象になります）")
    if installed is None:
        installed = {
            normalize(dist.metadata["Name"]): dist.version
            for dist in importlib.metadata.distributions()
            if dist.metadata["Name"]
        }
    # 💡 何も入っていない環境で空回りしないよう、実体の件数も見る
    present = [name for name in lock if name in installed]
    if len(present) < MIN_LOCK_ENTRIES:
        raise SystemExit(
            f"ロックの依存が導入されていません: {len(present)}件"
            f"（最低{MIN_LOCK_ENTRIES}件）")
    for name, version in lock.items():
        # 💡 環境条件で入らないもの（tzdata等）は未導入を許す
        if name in installed and installed[name] != version:
            raise SystemExit(
                f"導入済みがロックと違います: {name} "
                f"{installed[name]} != {version}")
    extra = sorted(
        name for name in installed
        if name not in lock and name not in INSTALLED_IGNORED)
    if extra:
        raise SystemExit(
            "ロックに無いパッケージが入っています: " + ", ".join(extra))


def main() -> int:
    # 💡 成功・失敗どちらの日本語メッセージも落ちないよう先にそろえる
    configure_output()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--installed", action="store_true",
        help="導入済みパッケージとも一致を検査する")
    args = parser.parse_args()
    lock = parse_lock(LOCK.read_text("utf-8"))
    declared = parse_declared()
    for name, version in declared.items():
        # 💡 ビルド依存（setuptools）はロック対象外
        if name == "setuptools":
            continue
        if lock.get(name) != version:
            raise SystemExit(
                f"宣言とロックがずれています: {name} "
                f"宣言{version} / ロック{lock.get(name)}")
    if args.installed:
        check_installed(lock)
    print(f"dependencies ok: lock {len(lock)}件, "
          f"declared {len(declared)}件")
    return 0


if __name__ == "__main__":
    sys.exit(main())
