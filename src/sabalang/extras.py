# 📌 第20段階の共通処理
"""辞書置換・数値整形・外部コマンド・読み上げ分割の共通処理。

外部コマンドは bot 宣言の external_commands で明示opt-inした
ものだけを、シェルを使わずに実行する。入出力と時間には上限が
あり、環境変数は最小限だけ渡す（トークン等は渡さない）。
"""

import math
import os
import shlex
import subprocess
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError

# 📌 上限
MAX_REPLACE_ENTRIES = 1000
MAX_EXTERNAL_ARGS = 32
MAX_EXTERNAL_ARG_LENGTH = 4000


def split_command(command: str) -> list[str]:
    """外部コマンド文字列を引数へ分ける。

    WindowsではPOSIX形式の分割がパスの区切り（\）を消してしまう
    ため、非POSIX形式で分けて前後の引用符だけ外す。
    """
    if os.name != "nt":
        return shlex.split(command)
    parts = shlex.split(command, posix=False)
    cleaned = []
    for part in parts:
        if len(part) >= 2 and part[0] == part[-1] and part[0] in "\"'":
            part = part[1:-1]
        cleaned.append(part)
    return cleaned


# 📌 辞書置換（最長一致・二重置換防止）
def replace_dict(text: str, mapping: dict[str, Any]) -> str:
    """辞書で置換する。最長一致で、置換結果は再置換しない。

    例: {"あい": "X", "あ": "Y"} で「あい」は X になる。
    {"a": "b", "b": "c"} で「a」は b のまま（c にならない）。
    """
    entries = [(key, str(value)) for key, value in mapping.items()
               if key]
    if len(entries) > MAX_REPLACE_ENTRIES:
        raise SabaError(
            f"replace_dict の辞書は{MAX_REPLACE_ENTRIES}件までです。")
    if not entries or not text:
        return text
    # 💡 長いキーから試す（最長一致）。同じ長さは宣言順
    entries.sort(key=lambda item: -len(item[0]))
    by_first: dict[str, list[tuple[str, str]]] = {}
    for key, value in entries:
        by_first.setdefault(key[0], []).append((key, value))
    result: list[str] = []
    index = 0
    while index < len(text):
        matched = False
        for key, value in by_first.get(text[index], []):
            if text.startswith(key, index):
                result.append(value)
                index += len(key)
                matched = True
                break
        if not matched:
            result.append(text[index])
            index += 1
    replaced = "".join(result)
    if len(replaced) > 100000:
        raise SabaError("replace_dict の結果が長すぎます。")
    return replaced


# 📌 数値整形
def round_number(value: float, digits: int = 0) -> float | int:
    """四捨五入する（銀行丸めではなく通常の四捨五入）。"""
    factor = 10 ** digits
    rounded = math.floor(abs(value) * factor + 0.5) / factor
    if value < 0:
        rounded = -rounded
    return int(rounded) if digits <= 0 else rounded


def format_percent(value: float, digits: int = 1) -> str:
    """割合（0〜1）をパーセント表示にする。"""
    percent = round_number(value * 100, digits)
    if digits <= 0:
        return f"{int(percent)}%"
    return f"{percent:.{digits}f}%"


# 📌 読み上げの分割
def split_speech(text: str, limit: int) -> list[str]:
    """文章を上限以内へ分ける。句読点・空白の位置を優先する。"""
    if len(text) <= limit:
        return [text] if text else []
    chunks: list[str] = []
    rest = text
    while len(rest) > limit:
        window = rest[:limit]
        cut = -1
        for mark in ("。", "！", "？", "!", "?", "、", " ", "\n"):
            found = window.rfind(mark)
            if found > cut:
                cut = found
        if cut < limit // 3:
            cut = limit - 1
        chunks.append(rest[:cut + 1].strip())
        rest = rest[cut + 1:].strip()
    if rest:
        chunks.append(rest)
    return [chunk for chunk in chunks if chunk]


# 📌 外部コマンド連携
def external_decl(program: ast.Program,
                  name: str) -> ast.ExternalCommandDecl | None:
    """許可リストから外部コマンド宣言を探す。"""
    bot = program.bot
    if bot is None:
        return None
    return next((entry for entry in bot.external_commands
                 if entry.name == name), None)


def validate_external_args(args: list[Any]) -> list[str]:
    """外部コマンドの引数を検査して文字列リストにする。"""
    if len(args) > MAX_EXTERNAL_ARGS:
        raise SabaError(
            f"run_external の引数は{MAX_EXTERNAL_ARGS}件までです。")
    result: list[str] = []
    for arg in args:
        if isinstance(arg, bool) or arg is None or isinstance(
                arg, (dict, list)):
            raise SabaError(
                "run_external の引数は文字列か数値のリストに"
                "してください。")
        text = str(arg)
        if len(text) > MAX_EXTERNAL_ARG_LENGTH or "\x00" in text:
            raise SabaError(
                "run_external の引数が長すぎるか、使えない文字が"
                "入っています。")
        result.append(text)
    return result


def run_external_command(
        decl: ast.ExternalCommandDecl, args: list[str],
        input_text: str = "", timeout_seconds: float | None = None,
        cwd: str | Path | None = None) -> dict[str, Any]:
    """許可済み外部コマンドをシェルなしで実行する。

    戻り値は {exit_code, stdout, stderr, truncated}。
    終了コードが0でなくても例外にはせず、コード側で判定できる。
    """
    input_bytes = input_text.encode("utf-8")
    if len(input_bytes) > decl.max_input_bytes:
        raise SabaError(
            f"run_external の入力は{decl.max_input_bytes}バイト"
            "以内にしてください。")
    timeout = decl.timeout_seconds
    if timeout_seconds is not None:
        timeout = min(float(timeout_seconds), decl.timeout_seconds)
    if timeout <= 0:
        raise SabaError("run_external の timeout が正しくありません。")
    # 💡 環境変数は最小限だけ渡す（トークン・鍵は渡さない）
    env = {}
    for key in ("PATH", "LANG", "LC_ALL", "TZ", "SYSTEMROOT",
                "WINDIR", "TEMP", "TMP"):
        if key in os.environ:
            env[key] = os.environ[key]
    try:
        completed = subprocess.run(
            [decl.command, *args], shell=False, input=input_bytes,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            timeout=timeout, cwd=str(cwd) if cwd else None,
            env=env, check=False)
    except FileNotFoundError as exc:
        raise SabaError(
            f"外部コマンド {decl.name} の実行ファイルが"
            "見つかりません。bot 宣言の command の場所を"
            "確認してください。") from exc
    except subprocess.TimeoutExpired as exc:
        raise SabaError(
            f"外部コマンド {decl.name} が時間内に"
            "終わりませんでした。") from exc
    except OSError as exc:
        raise SabaError(
            f"外部コマンド {decl.name} を実行できませんでした。"
            ) from exc
    limit = decl.max_output_bytes
    stdout = completed.stdout or b""
    stderr = completed.stderr or b""
    truncated = len(stdout) > limit or len(stderr) > limit
    return {
        "exit_code": int(completed.returncode),
        "stdout": stdout[:limit].decode("utf-8", errors="replace"),
        "stderr": stderr[:limit].decode("utf-8", errors="replace"),
        "truncated": truncated,
    }
