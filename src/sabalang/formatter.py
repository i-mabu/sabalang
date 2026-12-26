# 📌 フォーマッタ
"""`.saba` ソースの保守的な整形。

意味を変えない範囲だけを整える。行の並び替えや式の書き換えは
しない。文字列とコメントの中身には触れない。
"""


# 📌 行内の括弧の増減を数える
def _brace_delta(line: str) -> int:
    """文字列とコメントの外にある波括弧だけを数える。"""
    return _delta(line, "{", "}")


# 📌 丸括弧と角括弧の増減を数える
def _paren_delta(line: str) -> int:
    """継続行の判定に使う。"""
    return _delta(line, "(", ")") + _delta(line, "[", "]")


# 📌 括弧の増減の共通処理
def _delta(line: str, opening: str, closing: str) -> int:
    delta = 0
    in_string = False
    escaped = False
    for char in line:
        if in_string:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                in_string = False
            continue
        if char == '"':
            in_string = True
        elif char == "#":
            break
        elif char == opening:
            delta += 1
        elif char == closing:
            delta -= 1
    return delta


# 📌 整形本体
def format_source(source: str, indent_size: int = 2) -> str:
    """インデント・行末空白・空行・末尾改行を整える。

    - 改行は LF へそろえる
    - 行末の空白を取り除く
    - 波括弧の深さに合わせてインデントし直す
    - 空行は最大1行までにする
    - ファイル末尾は改行1つで終える
    """
    if indent_size < 1:
        raise ValueError("indent_size は1以上にしてください。")
    text = source.replace("\r\n", "\n").replace("\r", "\n")
    result: list[str] = []
    depth = 0
    paren_depth = 0
    blank_run = 0
    for raw_line in text.split("\n"):
        line = raw_line.strip()
        if not line:
            blank_run += 1
            if result and blank_run == 1:
                result.append("")
            continue
        blank_run = 0
        # 💡 閉じ括弧で始まる行は1段浅くする
        line_depth = depth - 1 if line.startswith("}") else depth
        # 💡 丸括弧の途中で折れた継続行は1段深くする
        if paren_depth > 0 and not line.startswith((")", "]")):
            line_depth += 1
        result.append(" " * (indent_size * max(line_depth, 0)) + line)
        depth = max(depth + _brace_delta(line), 0)
        paren_depth = max(paren_depth + _paren_delta(line), 0)
    while result and result[-1] == "":
        result.pop()
    return "\n".join(result) + "\n" if result else ""
