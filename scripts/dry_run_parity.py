# 📌 dry-runアクション列の実行系間一致確認
"""examples全件でPython/Go/Rustのdry-runアクション列を比較する。

使い方:
    python scripts/dry_run_parity.py --go <saba-go> --rust <saba-rust>
    python scripts/dry_run_parity.py --go <saba-go> --rust <saba-rust> \
        path/to/bot.saba ...

Go/RustバイナリはIRファイルと --dry-run を受けてアクション列の
JSONを標準出力へ出すもの（runtimes/go・runtimes/rust/main.rs）。
数値表記も含めて厳密に比較する（正準表記では 1.0 は 1、
指数表記はJSと同じ形になる）。数値は原文トークンのまま
比べるため 1 と 1.0 は不一致になる。辞書のキー順だけは
比べない（Go実行系はIRのoptions等をmapで持ちキー順が
変わるため）。
"""

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "src"))

from sabalang.checker import check_program  # noqa: E402
from sabalang.ir import compile_program  # noqa: E402
from sabalang.ir_vm import IrVm  # noqa: E402
from sabalang.loader import load_program  # noqa: E402
from sabalang.numfmt import canonical_json_dumps  # noqa: E402


# 💡 数値トークンを原文のまま保持する入れ物
class RawNumber(str):
    pass


# 💡 比較用に整える（数値は原文トークン、辞書はキー順を無視）
def normalize(value):
    if isinstance(value, RawNumber):
        return ("number", str(value))
    if isinstance(value, dict):
        return ("dict", tuple(sorted(
            (key, normalize(item)) for key, item in value.items())))
    if isinstance(value, list):
        return ("list", tuple(normalize(item) for item in value))
    return value


# 💡 JSONを数値トークン保持で読む
def loads_raw(text):
    return json.loads(text, parse_int=RawNumber,
                      parse_float=RawNumber)


# 💡 最初に食い違う場所を短く示す（生テキストの差分位置）
def first_text_diff(left, right):
    for index, (a, b) in enumerate(zip(left, right)):
        if a != b:
            start = max(0, index - 60)
            return (f"@{index} {left[start:index + 60]!r} vs "
                    f"{right[start:index + 60]!r}")
    return f"長さ {len(left)} vs {len(right)}"


# 💡 外部実行系のdry-runアクション列を生テキストで読む
def run_binary(binary, ir_path):
    proc = subprocess.run(
        [binary, str(ir_path), "--dry-run"],
        capture_output=True, text=True, timeout=180)
    if proc.returncode != 0:
        return None, (f"exit={proc.returncode} "
                      f"{proc.stderr.strip()[:400]}")
    text = proc.stdout.strip()
    try:
        loads_raw(text)
    except json.JSONDecodeError as exc:
        return None, f"JSONでない出力: {exc}"
    return text, ""


# 📌 本体
def main():
    parser = argparse.ArgumentParser(
        description="dry-runアクション列の実行系間一致確認")
    parser.add_argument("--go", required=True,
                        help="Go実行系バイナリのパス")
    parser.add_argument("--rust", required=True,
                        help="Rust実行系バイナリのパス")
    parser.add_argument("files", nargs="*",
                        help=".sabaファイル（省略時はexamples全件）")
    args = parser.parse_args()
    files = ([Path(name) for name in args.files]
             or sorted((ROOT / "examples").glob("*.saba")))
    matched = 0
    with tempfile.TemporaryDirectory() as tmp:
        for saba_path in files:
            label = saba_path.name
            try:
                program = load_program(saba_path)
                check_program(program)
                ir = compile_program(program)
            except Exception as exc:  # noqa: BLE001
                print(f"NG {label}: コンパイル失敗 {exc}")
                continue
            ir_path = Path(tmp) / (saba_path.stem + ".ir.json")
            ir_path.write_text(
                json.dumps(ir, ensure_ascii=False), encoding="utf-8")
            try:
                python_actions = IrVm(
                    json.loads(json.dumps(ir))).run_dry_run()
                python_text = canonical_json_dumps(
                    python_actions, separators=(",", ":"))
                python_error = ""
            except Exception as exc:  # noqa: BLE001
                python_actions = None
                python_text = None
                python_error = f"{type(exc).__name__}: {exc}"
            go_text, go_error = run_binary(args.go, ir_path)
            rust_text, rust_error = run_binary(args.rust, ir_path)
            problems = []
            if python_error:
                problems.append(f"python: {python_error}")
            if go_error:
                problems.append(f"go: {go_error}")
            if rust_error:
                problems.append(f"rust: {rust_error}")
            for name, text in (("python", python_text),
                               ("go", go_text)):
                if text is None or rust_text is None:
                    continue
                if normalize(loads_raw(text)) != normalize(
                        loads_raw(rust_text)):
                    problems.append(
                        f"{name}!=rust "
                        + first_text_diff(text, rust_text))
            if problems:
                print(f"NG {label}")
                for problem in problems:
                    print(f"   {problem}")
            else:
                matched += 1
                print(f"OK {label} actions={len(python_actions)}")
    print(f"RESULT {matched}/{len(files)}")
    return 0 if matched == len(files) else 1


if __name__ == "__main__":
    sys.exit(main())
