# 📌 数値の正準表記（全実行系共通）
"""SabaLangの数値（単一の数値型）の文字列化とJSON書き出し。

正準表記はJavaScriptの ``String(number)`` /
``JSON.stringify(number)`` と同じ形にそろえる。

- 整数値の小数は小数点を付けない（``1.0`` は ``1``）
- ``-0.0`` は ``0``
- 指数表記は絶対値が ``1e21`` 以上、または ``0`` でなく
  ``1e-6`` 未満のときだけ使い、指数に先行ゼロを付けない
  （``1e+21`` / ``1.5e-7``）。それ以外は固定表記
  （``0.00001`` / ``100000000000000000000``）
- 数字列は最短往復形（Pythonの ``repr`` と同じ数字列）

Python版が整数（``int``）として保持している値は、そのまま
整数として書く（大きな整数の精度を落とさない）。Go/Rust/JS
実行系は数値を倍精度浮動小数点で保持するため、2^53を超える
整数の値そのものは実行系で一致しない場合がある。

IR（``saba compile`` の出力）は対象外で、従来どおりPythonの
``json.dumps`` 表記（``1.0`` 等）を保ち、生成IRのバイト一致を
壊さない。音声サイドカー・LSP・JSONログ等の内部プロトコルも
従来表記のままにする。
"""

import json
import math
from typing import Any


# 💡 倍精度浮動小数点の正準表記（JSのString(number)と同じ）
def canonical_float_text(value: float) -> str:
    if math.isnan(value):
        return "NaN"
    if math.isinf(value):
        return "Infinity" if value > 0 else "-Infinity"
    if value == 0:
        # 💡 -0.0も0にそろえる（JSと同じ）
        return "0"
    sign = "-" if value < 0 else ""
    # 💡 reprの最短数字列と10進指数を取り出す
    text = repr(abs(value))
    if "e" in text:
        mantissa, exp_text = text.split("e")
        exponent = int(exp_text)
        digits = mantissa.replace(".", "")
    else:
        int_part, _, frac_part = text.partition(".")
        if int_part != "0":
            exponent = len(int_part) - 1
            digits = int_part + frac_part
        else:
            zeros = len(frac_part) - len(frac_part.lstrip("0"))
            exponent = -zeros - 1
            digits = frac_part[zeros:]
    digits = digits.strip("0") or "0"
    # 💡 小数点の位置（値 = 0.<digits> × 10^point）
    point = exponent + 1
    count = len(digits)
    if count <= point <= 21:
        return sign + digits + "0" * (point - count)
    if 0 < point <= 21:
        return sign + digits[:point] + "." + digits[point:]
    if -6 < point <= 0:
        return sign + "0." + "0" * (-point) + digits
    mantissa = digits[0]
    if count > 1:
        mantissa += "." + digits[1:]
    exp_sign = "+" if exponent >= 0 else "-"
    return f"{sign}{mantissa}e{exp_sign}{abs(exponent)}"


# 💡 数値（int / float）の正準表記。真偽値は数値として扱わない
def canonical_number_text(value: int | float) -> str:
    if isinstance(value, bool):
        raise TypeError("真偽値は数値ではありません")
    if isinstance(value, int):
        return str(value)
    return canonical_float_text(float(value))


# 📌 正準表記のJSON書き出し
def canonical_json_dumps(
        value: Any, *, indent: int | None = None,
        separators: tuple[str, str] | None = None) -> str:
    """``json.dumps(ensure_ascii=False)`` と同じ形で書き出す。

    区切り・字下げは ``json.dumps`` の既定にそろえ、数値だけ
    正準表記にする。有限でない数値はJSと同じく ``null``。
    JSONにできない値は ``TypeError``（``json.dumps`` と同じ）。
    """
    if separators is None:
        separators = (",", ": ") if indent is not None else (", ", ": ")
    item_sep, key_sep = separators
    parts: list[str] = []
    _write_json(value, parts, indent, 0, item_sep, key_sep)
    return "".join(parts)


# 💡 値をJSONとして書き足す
def _write_json(value: Any, parts: list[str], indent: int | None,
                depth: int, item_sep: str, key_sep: str) -> None:
    if value is None:
        parts.append("null")
    elif value is True:
        parts.append("true")
    elif value is False:
        parts.append("false")
    elif isinstance(value, (int, float)):
        if isinstance(value, float) and not math.isfinite(value):
            parts.append("null")
        else:
            parts.append(canonical_number_text(value))
    elif isinstance(value, str):
        parts.append(json.dumps(value, ensure_ascii=False))
    elif isinstance(value, (list, tuple)):
        if not value:
            parts.append("[]")
            return
        parts.append("[")
        for index, item in enumerate(value):
            if index:
                parts.append(item_sep)
            if indent is not None:
                parts.append("\n" + " " * (indent * (depth + 1)))
            _write_json(item, parts, indent, depth + 1,
                        item_sep, key_sep)
        if indent is not None:
            parts.append("\n" + " " * (indent * depth))
        parts.append("]")
    elif isinstance(value, dict):
        if not value:
            parts.append("{}")
            return
        parts.append("{")
        for index, (key, item) in enumerate(value.items()):
            if index:
                parts.append(item_sep)
            if indent is not None:
                parts.append("\n" + " " * (indent * (depth + 1)))
            parts.append(json.dumps(_json_key(key),
                                    ensure_ascii=False))
            parts.append(key_sep)
            _write_json(item, parts, indent, depth + 1,
                        item_sep, key_sep)
        if indent is not None:
            parts.append("\n" + " " * (indent * depth))
        parts.append("}")
    else:
        raise TypeError(
            f"Object of type {type(value).__name__} "
            "is not JSON serializable")


# 💡 辞書キーをJSONのキー文字列へ（json.dumpsと同じ寄せ方）
def _json_key(key: Any) -> str:
    if isinstance(key, str):
        return key
    if key is True:
        return "true"
    if key is False:
        return "false"
    if key is None:
        return "null"
    if isinstance(key, (int, float)):
        return canonical_number_text(key)
    raise TypeError(
        f"keys must be str, int, float, bool or None, "
        f"not {type(key).__name__}")
