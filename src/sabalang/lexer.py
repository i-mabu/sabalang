# 📌 字句解析
"""SabaLang の字句解析。"""

from dataclasses import dataclass

from .errors import SabaError


@dataclass(slots=True)
class Token:
    kind: str
    value: object
    line: int


# 📌 記号一覧
_TWO_CHAR = {"==", "!=", "<=", ">=", "+=", "-="}
_ONE_CHAR = set("{}()[]:, .=<>+-*/%;".replace(" ", ""))


def tokenize(source: str, filename: str | None = None) -> list[Token]:
    """ソースをトークン列へ変換する。"""
    tokens: list[Token] = []
    i = 0
    line = 1
    n = len(source)

    def error(message: str, at_line: int | None = None) -> SabaError:
        return SabaError(
            message, line if at_line is None else at_line, filename)

    while i < n:
        ch = source[i]

        # 💡 改行は文の区切りとして残す
        if ch == "\n":
            tokens.append(Token("NEWLINE", "\n", line))
            line += 1
            i += 1
            continue
        if ch in " \t\r":
            i += 1
            continue
        if ch == "#":
            while i < n and source[i] != "\n":
                i += 1
            continue

        # 💡 文字列。補間 { ... } は構文解析側で処理するため生のまま保持する
        if ch == '"':
            start_line = line
            i += 1
            buf: list[str] = []
            closed = False
            while i < n:
                c = source[i]
                if c == "\n":
                    raise error("文字列が閉じていません。", start_line)
                if c == '"':
                    closed = True
                    i += 1
                    break
                if c == "\\" and i + 1 < n:
                    nxt = source[i + 1]
                    escapes = {
                        "n": "\n",
                        "t": "\t",
                        '"': '"',
                        "\\": "\\",
                        "{": "\x00{",
                        "}": "\x00}",
                    }
                    if nxt not in escapes:
                        raise error(f"使えないエスケープ \\{nxt} です。", start_line)
                    buf.append(escapes[nxt])
                    i += 2
                    continue
                buf.append(c)
                i += 1
            if not closed:
                raise error("文字列が閉じていません。", start_line)
            tokens.append(Token("STRING", "".join(buf), start_line))
            continue

        # 💡 数値
        if ch.isdigit():
            start = i
            seen_dot = False
            while i < n and (source[i].isdigit() or source[i] == "."):
                if source[i] == ".":
                    if seen_dot:
                        break
                    # 💡 プロパティ参照と混ざらないよう、後ろが数字のときだけ小数点にする
                    if i + 1 >= n or not source[i + 1].isdigit():
                        break
                    seen_dot = True
                i += 1
            text = source[start:i]
            value: int | float = float(text) if seen_dot else int(text)
            tokens.append(Token("NUMBER", value, line))
            continue

        # 💡 名前（日本語の変数名も許可する）
        if ch.isalpha() or ch == "_":
            start = i
            while i < n and (source[i].isalnum() or source[i] == "_"):
                i += 1
            tokens.append(Token("IDENT", source[start:i], line))
            continue

        two = source[i : i + 2]
        if two in _TWO_CHAR:
            tokens.append(Token("SYMBOL", two, line))
            i += 2
            continue
        if ch in _ONE_CHAR:
            tokens.append(Token("SYMBOL", ch, line))
            i += 1
            continue

        raise error(f"使えない文字 {ch!r} です。")

    tokens.append(Token("EOF", None, line))
    return tokens
