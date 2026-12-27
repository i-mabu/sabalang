# 📌 性能測定
"""起動とコマンド処理を同じ条件で測る。

使い方:
    python scripts/benchmark.py
"""

import os
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = """
bot "bench" { intents guilds }
command ping { description "d" reply "pong" }
command echo {
  description "d"
  option text: string { description "t" required }
  reply text
}
command embed {
  description "d"
  reply { embed { title "t" description "d" color "#5865F2" } }
}
command roll { description "d" reply "{random_int(1, 6)}" }
"""


# 📌 子プロセスで起動を測る
def measure_subprocess(code: str, runs: int = 10) -> tuple[float, float]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")
    times: list[float] = []
    rss: list[float] = []
    for _ in range(runs):
        output = subprocess.check_output(
            [sys.executable, "-c", code], cwd=ROOT, env=env, text=True)
        elapsed, memory = output.split()
        times.append(float(elapsed))
        rss.append(float(memory))
    return statistics.median(times), statistics.median(rss)


# 📌 コマンド処理を測る
def measure_commands() -> None:
    sys.path.insert(0, str(ROOT / "src"))
    from sabalang import FakeDiscord

    cases = [
        ("ping", {}),
        ("echo", {"text": "hi"}),
        ("embed", {}),
        ("roll", {}),
    ]
    for name, options in cases:
        values: list[float] = []
        for _ in range(10):
            fake = FakeDiscord.from_source(SOURCE, "bench.saba")
            started = time.perf_counter()
            for _ in range(300):
                fake.run_command(name, options)
            values.append((time.perf_counter() - started) / 300 * 1000)
        print(f"/{name}: {statistics.median(values):.4f} ms")

    # 💡 同じ偽Discordへ積み上げた場合も測る（履歴走査の確認用）
    fake = FakeDiscord.from_source(SOURCE, "bench.saba")
    started = time.perf_counter()
    for _ in range(3000):
        fake.run_command("ping")
    elapsed = (time.perf_counter() - started) / 3000 * 1000
    print(f"/ping（3000件積み上げ）: {elapsed:.4f} ms")


# 📌 入口
def main() -> int:
    startup_code = f"""
import resource
import time
started = time.perf_counter()
from sabalang import FakeDiscord
FakeDiscord.from_source({SOURCE!r}, "bench.saba")
print((time.perf_counter() - started) * 1000,
      resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024)
"""
    startup, rss = measure_subprocess(startup_code)
    print(f"起動（読み込み＋構築）: {startup:.1f} ms")
    print(f"アイドル時RSS: {rss:.1f} MB")

    import_code = """
import resource
import time
started = time.perf_counter()
import sabalang
print((time.perf_counter() - started) * 1000,
      resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024)
"""
    imported, _ = measure_subprocess(import_code)
    print(f"import sabalang: {imported:.1f} ms")

    cli_code = """
import resource
import time
started = time.perf_counter()
from sabalang.cli import main
try:
    main(["--version"])
except SystemExit:
    pass
print((time.perf_counter() - started) * 1000,
      resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024)
"""
    # 💡 --version の表示と測定値が混ざるため最後の行だけ使う
    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")
    cli_values: list[float] = []
    for _ in range(10):
        output = subprocess.check_output(
            [sys.executable, "-c", cli_code], cwd=ROOT, env=env, text=True)
        cli_values.append(float(output.strip().splitlines()[-1].split()[0]))
    print(f"saba --version: {statistics.median(cli_values):.1f} ms")

    measure_commands()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
