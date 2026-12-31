# 📌 dry-runアクション列の実行系間一致確認
"""examples全件でPython/Go/Rustのdry-runアクション列を比較する。

使い方:
    python scripts/dry_run_parity.py --go <saba-go> --rust <saba-rust>
    python scripts/dry_run_parity.py --go <saba-go> --rust <saba-rust> \
        path/to/bot.saba ...

Go/RustバイナリはIRファイルと --dry-run を受けてアクション列の
JSONを標準出力へ出すもの（runtimes/go・runtimes/rust/main.rs）。
数値は 1 と 1.0 を同一視し、それ以外は厳密に比較する。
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


# 💡 数値表記の差（1と1.0）だけを吸収して正規化する
def normalize(value):
    if isinstance(value, bool):
        return value
    if isinstance(value, (int, float)):
        return float(value)
    if isinstance(value, dict):
        return {key: normalize(item) for key, item in value.items()}
    if isinstance(value, list):
        return [normalize(item) for item in value]
    return value


# 💡 最初に食い違う場所を短く示す
def first_diff(left, right, path="$"):
    if isinstance(left, dict) and isinstance(right, dict):
        for key in sorted(set(left) | set(right)):
            if key not in left:
                return f"{path}.{key}: 無い vs {right[key]!r:.160}"
            if key not in right:
                return f"{path}.{key}: {left[key]!r:.160} vs 無い"
            diff = first_diff(left[key], right[key], f"{path}.{key}")
            if diff:
                return diff
        return None
    if isinstance(left, list) and isinstance(right, list):
        if len(left) != len(right):
            return f"{path}: {len(left)}件 vs {len(right)}件"
        for index, (a, b) in enumerate(zip(left, right)):
            diff = first_diff(a, b, f"{path}[{index}]")
            if diff:
                return diff
        return None
    if normalize(left) != normalize(right):
        return f"{path}: {left!r:.240} vs {right!r:.240}"
    return None


# 💡 外部実行系のdry-runアクション列を読む
def run_binary(binary, ir_path):
    proc = subprocess.run(
        [binary, str(ir_path), "--dry-run"],
        capture_output=True, text=True, timeout=180)
    if proc.returncode != 0:
        return None, (f"exit={proc.returncode} "
                      f"{proc.stderr.strip()[:400]}")
    try:
        return json.loads(proc.stdout), ""
    except json.JSONDecodeError as exc:
        return None, f"JSONでない出力: {exc}"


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
                python_error = ""
            except Exception as exc:  # noqa: BLE001
                python_actions = None
                python_error = f"{type(exc).__name__}: {exc}"
            go_actions, go_error = run_binary(args.go, ir_path)
            rust_actions, rust_error = run_binary(args.rust, ir_path)
            problems = []
            if python_error:
                problems.append(f"python: {python_error}")
            if go_error:
                problems.append(f"go: {go_error}")
            if rust_error:
                problems.append(f"rust: {rust_error}")
            for name, actions in (("python", python_actions),
                                  ("go", go_actions)):
                if actions is None or rust_actions is None:
                    continue
                if normalize(actions) != normalize(rust_actions):
                    problems.append(
                        f"{name}!=rust "
                        + str(first_diff(actions, rust_actions)))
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
