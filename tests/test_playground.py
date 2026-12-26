# 📌 プレイグラウンドの静的整合テスト
"""公式サイトのプレイグラウンドが安全側の前提を守ることを検証する。

Discordへ接続せず、入力を外部送信せず、秘密値を表示しないこと、
埋め込みサンプルが本体の検査を通ることを確かめる。
"""

import json
import re
import shutil
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
sys.path.insert(0, str(ROOT / "src"))

from sabalang import parse_source  # noqa: E402
from sabalang.checker import (  # noqa: E402
    CONTEXTS,
    EVENT_INTENTS,
    KNOWN_INTENTS,
    check_program,
)

# 💡 nodeで純粋関数を呼び、結果をJSONで受け取る小さな台本
NODE_HARNESS = r"""
const pg = require(process.argv[1]);
const out = {};
out.samples = Object.fromEntries(
  Object.entries(pg.SAMPLES).map(([key, sample]) => [key, {
    code: sample.code,
    checkOk: pg.checkSource(sample.code).ok,
    dryRun: pg.formatDryRun(pg.dryRun(sample.code, {
      command: sample.command, message: sample.message})),
  }]));
out.intentTypo = pg.formatCheck(pg.checkSource(
  'bot "b" { intents guild }\n' +
  'command ping { description "x" reply "pong" }'));
out.eventTypo = pg.formatCheck(pg.checkSource(
  'bot "b" { intents guilds }\non mesage { log "x" }'));
out.missingIntent = pg.formatCheck(pg.checkSource(
  'bot "b" { intents guilds }\n' +
  'on message { reply "hi" }'));
out.missingDescription = pg.formatCheck(pg.checkSource(
  'bot "b" { intents guilds }\ncommand ping { reply "pong" }'));
out.unsupported = pg.formatDryRun(pg.dryRun(
  'bot "b" { intents guilds }\n' +
  'schedule morning { daily at "07:00" }\n' +
  'command ping { description "x" reply "pong" }',
  {command: 'ping'}));
out.unknownCommand = pg.formatDryRun(pg.dryRun(
  pg.SAMPLES.ping.code, {command: 'pign'}));
// 🔐 トークンらしき文字列は組み立てて作り、実物は置かない
const fakeToken = 'A'.repeat(24) + '.' + 'B'.repeat(6) + '.' +
  'C'.repeat(27);
const blocked = pg.dryRun(
  'bot "b" { intents guilds }\n# ' + fakeToken + '\n' +
  'command ping { description "x" reply "pong" }',
  {command: 'ping'});
out.tokenBlocked = !blocked.ok && blocked.tokenLike;
out.tokenEchoed = pg.formatDryRun(blocked).includes(fakeToken);
console.log(JSON.stringify(out));
"""


def run_node_harness() -> dict | None:
    # 💡 nodeがない環境では静的確認だけにし、黙ってskipしない
    node = shutil.which("node")
    if node is None:
        return None
    result = subprocess.run(
        [node, "-e", NODE_HARNESS, str(SITE / "playground.js")],
        capture_output=True, text=True, encoding="utf-8", errors="replace")
    if result.returncode != 0:
        raise AssertionError(f"node実行に失敗しました: {result.stderr}")
    return json.loads(result.stdout)


def extract_js_string_list(source: str, name: str) -> list[str]:
    # 💡 `var 名前 = [ 'a', 'b' ];` の形から文字列だけを取り出す
    match = re.search(
        rf"var {name} = \[(.*?)\];", source, re.DOTALL)
    assert match is not None, f"{name} が見つかりません"
    return re.findall(r"'([^']+)'", match.group(1))


class PlaygroundFilesTest(unittest.TestCase):
    # 💡 ページ・スクリプト・導線がそろっていること
    def test_files_and_links_exist(self) -> None:
        html = (SITE / "playground.html").read_text(encoding="utf-8")
        self.assertTrue((SITE / "playground.js").is_file())
        for element_id in ("pg-sample", "pg-code", "pg-command",
                           "pg-message", "pg-check", "pg-run",
                           "pg-output"):
            self.assertIn(f'id="{element_id}"', html)
        self.assertIn('src="playground.js"', html)
        self.assertIn('href="style.css"', html)
        index = (SITE / "index.html").read_text(encoding="utf-8")
        # 💡 navとheroの両方から辿れること
        self.assertGreaterEqual(index.count('href="playground.html"'), 2)
        style = (SITE / "style.css").read_text(encoding="utf-8")
        self.assertIn(".pg-controls", style)
        self.assertIn("#pg-code", style)

    # 🔐 外部送信の手段を持たず、外部スクリプトも読まないこと
    def test_no_external_send_or_script(self) -> None:
        script = (SITE / "playground.js").read_text(encoding="utf-8")
        html = (SITE / "playground.html").read_text(encoding="utf-8")
        for forbidden in ("fetch(", "XMLHttpRequest", "WebSocket",
                          "sendBeacon", "EventSource"):
            self.assertNotIn(forbidden, script)
            self.assertNotIn(forbidden, html)
        self.assertIsNone(re.search(r'<script[^>]+src="https?://', html))
        # 💡 出力へ入力をHTMLとして差し込まないこと
        self.assertIn("outputEl.textContent", script)
        self.assertNotIn("innerHTML", script)

    # 💡 intent・イベントの一覧が本体とずれていないこと
    def test_known_names_match_checker(self) -> None:
        script = (SITE / "playground.js").read_text(encoding="utf-8")
        self.assertEqual(
            set(extract_js_string_list(script, "KNOWN_INTENTS")),
            KNOWN_INTENTS)
        expected_events = set(CONTEXTS) - {"command", "prefix_command"}
        self.assertEqual(
            set(extract_js_string_list(script, "KNOWN_EVENTS")),
            expected_events)
        match = re.search(
            r"var EVENT_INTENTS = \{(.*?)\};", script, re.DOTALL)
        self.assertIsNotNone(match)
        pairs = dict(re.findall(
            r"(\w+):\s*'([^']+)'", match.group(1)))  # type: ignore[union-attr]
        self.assertEqual(pairs, EVENT_INTENTS)


class PlaygroundSamplesTest(unittest.TestCase):
    # 💡 埋め込みサンプルが本体の saba check 相当を通ること
    def test_samples_pass_real_checker(self) -> None:
        harness = run_node_harness()
        if harness is not None:
            samples = {key: value["code"]
                       for key, value in harness["samples"].items()}
        else:
            script = (SITE / "playground.js").read_text(encoding="utf-8")
            codes = re.findall(r"code: `(.*?)`", script, re.DOTALL)
            samples = dict(zip(("ping", "greeting", "points"), codes))
        self.assertEqual(set(samples), {"ping", "greeting", "points"})
        for key, code in samples.items():
            with self.subTest(sample=key):
                check_program(parse_source(code, f"{key}.saba"))


class PlaygroundLogicTest(unittest.TestCase):
    # 🧪 nodeで純粋関数の振る舞いを確かめる
    def test_pure_functions_with_node(self) -> None:
        harness = run_node_harness()
        if harness is None:
            # 💡 nodeがない環境ではファイルの存在だけ確かめる
            self.assertTrue((SITE / "playground.js").is_file())
            return
        for key, sample in harness["samples"].items():
            with self.subTest(sample=key):
                self.assertTrue(sample["checkOk"])
                self.assertIn("Discordへ接続しません", sample["dryRun"])
        self.assertIn("[command:reply] pong（42ms、稼働 0 秒）",
                      harness["samples"]["ping"]["dryRun"])
        self.assertIn("[message:reply] おはようございます、"
                      "<@100000000000000001> さん",
                      harness["samples"]["greeting"]["dryRun"])
        self.assertIn("ポイントは 1", harness["samples"]["points"]["dryRun"])
        # 💡 打ち間違いには日本語エラーと「もしかして」候補が付くこと
        self.assertIn("知らない intent guild です。"
                      "もしかして guilds ですか。",
                      harness["intentTypo"])
        self.assertIn("もしかして message ですか", harness["eventTypo"])
        self.assertIn("intents に guild_messages が必要です",
                      harness["missingIntent"])
        self.assertIn("description が必要です",
                      harness["missingDescription"])
        # 💡 対応範囲外は正直に未対応と出すこと
        self.assertIn("schedule はプレイグラウンド未対応です。"
                      "本体では saba check で確認してください。",
                      harness["unsupported"])
        self.assertIn("もしかして ping ですか",
                      harness["unknownCommand"])
        # 🔐 トークンらしき文字列では実行せず、値も出さないこと
        self.assertTrue(harness["tokenBlocked"])
        self.assertFalse(harness["tokenEchoed"])


if __name__ == "__main__":
    unittest.main()
