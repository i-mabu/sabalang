# 📌 各実行系の性能測定
"""同じIRを各実行系のdry-runで測る（起動〜終了の中央値と最大RSS）。

使い方:
    python scripts/benchmark_runtimes.py [--runs 50]

実行系の場所は環境変数で上書きできる:
    SABA_BENCH_GO / SABA_BENCH_RUST / SABA_BENCH_JAVA /
    SABA_BENCH_DOTNET / SABA_BENCH_NODE
見つからない実行系は「未測定」と出す（推測で埋めない）。
"""

import argparse
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = """
bot "bench" { intents guilds }
on ready { log "ready" }
command ping { description "d" reply "pong" }
command echo {
  description "d"
  option text: string { description "t" required }
  reply text
}
"""


# 📌 1方式を測る（中央値msと子プロセス最大RSS MB）
def measure(command: list[str], runs: int) -> tuple[float, float]:
    times: list[float] = []
    rss_values: list[float] = []
    for _ in range(runs):
        started = time.perf_counter()
        pid = os.fork()
        if pid == 0:
            devnull = os.open(os.devnull, os.O_WRONLY)
            os.dup2(devnull, 1)
            os.dup2(devnull, 2)
            os.execvp(command[0], command)
        _, status, usage = os.wait4(pid, 0)
        times.append((time.perf_counter() - started) * 1000)
        rss_values.append(usage.ru_maxrss / 1024)
        if status != 0:
            raise subprocess.CalledProcessError(status, command)
    return statistics.median(times), statistics.median(rss_values)


# 📌 入口
def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=50)
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "src"))
    from sabalang.ir import compile_program
    from sabalang.loader import load_program
    import json

    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "bench.saba"
        src.write_text(SOURCE, encoding="utf-8")
        ir_path = Path(tmp) / "bench.ir.json"
        ir_path.write_text(json.dumps(
            compile_program(load_program(str(src)))),
            encoding="utf-8")
        candidates: dict[str, list[str] | None] = {
            "Go": [os.environ["SABA_BENCH_GO"],
                   str(ir_path), "--dry-run"]
            if os.environ.get("SABA_BENCH_GO") else None,
            "Rust": [os.environ["SABA_BENCH_RUST"],
                     str(ir_path), "--dry-run"]
            if os.environ.get("SABA_BENCH_RUST") else None,
            "Node": [shutil.which("node") or "node",
                     str(ROOT / "runtimes/node/saba-vm.mjs"),
                     str(ir_path), "--dry-run"],
            "Java": [os.environ["SABA_BENCH_JAVA"],
                     "-cp", os.environ.get(
                         "SABA_BENCH_JAVA_CP", "/tmp/saba-java"),
                     "SabaVm", str(ir_path), "--dry-run"]
            if os.environ.get("SABA_BENCH_JAVA") else None,
            "C#": [os.environ["SABA_BENCH_DOTNET"],
                   os.environ.get(
                       "SABA_BENCH_CSHARP_DLL",
                       str(ROOT / "runtimes/csharp/bin/Release"
                           "/net8.0/saba-vm.dll")),
                   str(ir_path), "--dry-run"]
            if os.environ.get("SABA_BENCH_DOTNET") else None,
        }
        print(f"dry-run起動〜終了（{args.runs}回中央値）")
        for name, command in candidates.items():
            if command is None:
                print(f"{name}: 未測定（実行系の場所が未指定）")
                continue
            try:
                median, rss = measure(command, args.runs)
            except (OSError, subprocess.CalledProcessError) as exc:
                print(f"{name}: 測定失敗（{exc}）")
                continue
            print(f"{name}: {median:.2f} ms / "
                  f"子プロセス最大RSS {rss:.1f} MB")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
