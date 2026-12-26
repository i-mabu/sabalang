# 📌 開発用コマンド
"""OSを問わず同じ手順で開発・検証を始めるための入口。

使い方:
    python scripts/dev.py setup     仮想環境を作って導入する
    python scripts/dev.py test      全テストを回す
    python scripts/dev.py examples  サンプルを検査する
    python scripts/dev.py check     依存・テスト・サンプル・拡張を確認する
    python scripts/dev.py vscode    VS Code拡張のテストとVSIX作成
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


# 📌 仮想環境のpythonの場所
def venv_python() -> Path:
    if os.name == "nt":
        return ROOT / ".venv" / "Scripts" / "python.exe"
    return ROOT / ".venv" / "bin" / "python"


# 📌 コマンドを実行する
def run(command: list[str], cwd: Path = ROOT) -> int:
    print("+", " ".join(command), flush=True)
    return subprocess.call(command, cwd=cwd)


# 📌 セットアップ
def setup() -> int:
    python = venv_python()
    if not python.exists():
        code = run([sys.executable, "-m", "venv", ".venv"])
        if code:
            return code
    return run([
        str(python), "-m", "pip", "install", "-e",
        ".[discord,image]", "-c", "requirements.lock.txt",
    ])


# 📌 テスト
def test() -> int:
    python = venv_python()
    executable = str(python) if python.exists() else sys.executable
    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")
    print("+ unittest discover", flush=True)
    return subprocess.call(
        [executable, "-m", "unittest", "discover", "-s", "tests"],
        cwd=ROOT, env=env)


# 📌 サンプル検査
def examples() -> int:
    python = venv_python()
    executable = str(python) if python.exists() else sys.executable
    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")
    for sample in sorted((ROOT / "examples").glob("*.saba")):
        code = subprocess.call(
            [executable, "-m", "sabalang.cli", "check", str(sample)],
            cwd=ROOT, env=env)
        if code:
            return code
    return subprocess.call(
        [executable, "-m", "sabalang.cli", "test", "examples"],
        cwd=ROOT, env=env)


# 📌 VS Code拡張
def vscode() -> int:
    code = run(["node", "--check", "src/extension.js"],
               cwd=ROOT / "editors" / "vscode")
    if code:
        return code
    code = run(["node", "test/extension.test.js"],
               cwd=ROOT / "editors" / "vscode")
    if code:
        return code
    return run([sys.executable, "scripts/package_vscode.py"])


# 📌 全部確認する
def check() -> int:
    python = venv_python()
    executable = str(python) if python.exists() else sys.executable
    for step in (
        lambda: run([executable, "scripts/check_dependencies.py"]),
        test,
        examples,
        vscode,
    ):
        code = step()
        if code:
            return code
    print("全部成功しました。")
    return 0


# 📌 入口
def main() -> int:
    parser = argparse.ArgumentParser(
        description="SabaLangの開発用コマンド")
    parser.add_argument(
        "command",
        choices=("setup", "test", "examples", "vscode", "check"))
    args = parser.parse_args()
    return {
        "setup": setup,
        "test": test,
        "examples": examples,
        "vscode": vscode,
        "check": check,
    }[args.command]()


if __name__ == "__main__":
    raise SystemExit(main())
