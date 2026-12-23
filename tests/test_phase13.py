# 📌 第13段階（保存・定時実行、運用、言語機能）のテスト
"""リマインダー、シャーディング、ロギング、ホットリロード、
import、文字列・辞書・日時・例外・HTTP・while の検証。"""

import io
import json
import os
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

from sabalang import FakeDiscord, SabaError, parse_source
from sabalang.checker import check_program
from sabalang.http_client import perform_request, prepare_request
from sabalang.loader import ProgramReloader, load_program
from sabalang.logbook import configure_logging, log_message, redact
from sabalang.ops import run_doctor, run_tests
from sabalang.store import MemoryStore, SqliteStore

ROOT = Path(__file__).resolve().parent.parent

BASE = '''
bot "testbot" {
  intents guilds
  timezone "Asia/Tokyo"
  http {
    allow "api.example.com", "*.example.org"
    timeout 5
    max_bytes 65536
  }
}
'''


def make(source: str, base: str = BASE, **kwargs) -> FakeDiscord:
    return FakeDiscord.from_source(base + source, **kwargs)


def check_error(source: str, base: str = BASE) -> str:
    try:
        check_program(parse_source(base + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


def run_reply(source: str, command: str = "demo",
              options: dict | None = None, **kwargs):
    fake = make(source, **kwargs)
    return fake, fake.run_command(command, options or {})


# 📌 文字列操作
class StringTest(unittest.TestCase):
    def test_string_builtins(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let text = trim("  Hello World  ")
  let parts = split(lower(text), " ")
  let joined = join(parts, "-")
  let counted = count_text(text, "l")
  reply "{joined} {upper(text)} {counted}"
}
''')
        self.assertEqual(
            result.replies, ["hello-world HELLO WORLD 3"])

    def test_string_methods(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let text = "  abc def  "
  if text.trim().starts_with("abc") {
    reply text.trim().replace("def", "ghi").upper()
  }
}
''')
        self.assertEqual(result.replies, ["ABC GHI"])

    def test_string_more(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let a = substring("abcdef", 1, 4)
  let b = pad_left("7", 3, "0")
  let c = repeat_text("ab", 3)
  let d = format_number(1234567, 2)
  let e = parse_number("1,234")
  let f = truncate_text("abcdef", 4)
  reply "{a} {b} {c} {d} {e} {f}"
}
''')
        self.assertEqual(
            result.replies, ["bcd 007 ababab 1,234,567.00 1234 abc…"])

    def test_string_repeat_operator_and_matches(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  if matches("report-2026.txt", "report-*.txt") {
    reply "ab" * 2
  }
}
''')
        self.assertEqual(result.replies, ["abab"])


# 📌 辞書とリスト
class DictTest(unittest.TestCase):
    def test_dict_assign_and_iterate(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let data = {a: 1}
  data["b"] = 2
  data.c = 3
  data.a += 10
  let total = 0
  for key, value in data {
    total += value
  }
  let key_text = join(keys(data), ",")
  reply "{total} {data.count} {key_text}"
}
''')
        self.assertEqual(result.replies, ["16 3 a,b,c"])

    def test_dict_builtins(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let data = dict_merge({a: 1}, {b: 2})
  dict_set(data, "c", 3)
  let removed = dict_remove(data, "a")
  let b_value = dict_get(data, "b")
  let has_c = dict_has(data, "c")
  reply "{removed} {b_value} {has_c} {sum(values(data))}"
}
''')
        self.assertEqual(result.replies, ["1 2 true 5"])

    def test_dict_merge_operator_and_entries(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let data = {a: 1} + {b: 2}
  let rebuilt = dict_from_entries(entries(data))
  reply "{rebuilt.a} {rebuilt.b} {data.entries().count}"
}
''')
        self.assertEqual(result.replies, ["1 2 2"])

    def test_list_assign_and_helpers(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let items = [3, 1, 2, 2]
  items[0] = 9
  let sorted_items = sort_list(unique_list(items))
  let sorted_text = join(sorted_items, ",")
  let range_text = join(range(1, 4), ",")
  reply "{sorted_text} {range_text} {enumerate(items).count}"
}
''')
        self.assertEqual(result.replies, ["1,2,9 1,2,3 4"])

    def test_dict_param_type(self) -> None:
        _fake, result = run_reply('''
fn total_of(data: dict) {
  return sum(values(data))
}
command demo {
  description "demo"
  reply total_of({a: 2, b: 3})
}
''')
        self.assertEqual(result.replies, ["5"])


# 📌 while と例外処理
class WhileTryTest(unittest.TestCase):
    def test_while_break_continue(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let i = 0
  let total = 0
  while i < 10 {
    i += 1
    if i == 3 {
      continue
    }
    if i == 6 {
      break
    }
    total += i
  }
  reply total
}
''')
        self.assertEqual(result.replies, ["12"])

    def test_while_limit(self) -> None:
        fake = make('''
command demo {
  description "demo"
  while true {
    let x = 1
  }
}
''')
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo")
        self.assertIn("while は10000回まで", caught.exception.format())

    def test_try_catch_finally(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  try {
    throw "だめでした"
  } catch error {
    reply "捕まえた: {error.message}"
  } finally {
    log "後片付け"
  }
}
''')
        self.assertEqual(result.replies, ["捕まえた: だめでした"])
        self.assertEqual(result.logs, ["後片付け"])

    def test_try_catches_runtime_error(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  try {
    let value = parse_number("abc")
    reply value
  } catch error {
    reply "数値ではありません"
  }
}
''')
        self.assertEqual(result.replies, ["数値ではありません"])

    def test_try_without_catch_rethrows(self) -> None:
        fake = make('''
command demo {
  description "demo"
  try {
    throw "そのまま"
  } finally {
    log "finally"
  }
}
''')
        with self.assertRaises(SabaError):
            fake.run_command("demo")

    def test_stop_not_caught(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  try {
    stop
  } catch error {
    reply "捕まえた"
  }
  reply "後"
}
''')
        self.assertEqual(result.replies, [])


# 📌 日付・時刻
class DatetimeTest(unittest.TestCase):
    def setUp(self) -> None:
        self.clock = datetime(
            2026, 12, 23, 0, 30, tzinfo=timezone.utc)

    def test_now_today_timezone(self) -> None:
        fake = make('''
command demo {
  description "demo"
  let current = now()
  reply "{today()} {current_time()} {current.weekday_name} {current.hour}"
}
''', clock=self.clock)
        self.assertEqual(
            fake.run_command("demo").replies,
            ["2026-12-23 09:30:00 wednesday 9"])

    def test_format_and_add(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let base = "2026-12-23T09:00:00+09:00"
  let formatted = format_datetime(base, "%Y/%m/%d")
  let next_day = add_days(base, 1)
  let span = days_between(base, add_days(base, 3))
  reply "{formatted} {next_day} {span}"
}
''')
        self.assertEqual(
            result.replies,
            ["2026/12/23 2026-12-24T09:00:00+09:00 3"])

    def test_duration_and_weekday(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  let weekday_number = weekday("2026-12-23")
  reply "{duration_text(90061)} {weekday_number} {is_today(today())}"
}
''', clock=self.clock)
        self.assertEqual(result.replies, ["1日1時間1分1秒 3 true"])

    def test_bad_timezone_checked(self) -> None:
        message = check_error('''
command demo {
  description "demo"
  reply today("Nowhere/Special")
}
''')
        self.assertIn("知らない timezone", message)


# 📌 リマインダー
class ReminderTest(unittest.TestCase):
    SOURCE = '''
reminder water(text: string) {
  send channel "{member.mention} {text}"
}
command demo {
  description "demo"
  remind water("水分補給") in 10 minutes
  reply "予約 {reminder_count()}"
}
command cancel_demo {
  description "cancel"
  let items = list_reminders()
  reply cancel_reminder(items[0].id)
}
'''

    def test_schedule_and_fire(self) -> None:
        fake = make(self.SOURCE)
        result = fake.run_command("demo")
        self.assertEqual(result.replies, ["予約 1"])
        self.assertEqual(len(fake.list_reminders()), 1)
        fired = fake.advance_time(601)
        self.assertEqual(len(fired.sends), 1)
        self.assertIn("水分補給", fired.sends[0])
        self.assertEqual(fake.list_reminders(), [])

    def test_cancel(self) -> None:
        fake = make(self.SOURCE)
        fake.run_command("demo")
        self.assertEqual(
            fake.run_command("cancel_demo").replies, ["true"])
        self.assertEqual(fake.advance_time(601).sends, [])

    def test_schedule_builtin_and_at(self) -> None:
        fake = make('''
reminder ping {
  send channel "時間です"
}
command demo {
  description "demo"
  let saved = schedule_reminder("ping", 60)
  remind ping at "2026-12-24T00:00:00+09:00"
  reply "{saved.id} {reminder_count()}"
}
''', clock=datetime(2026, 12, 23, tzinfo=timezone.utc))
        self.assertEqual(
            fake.run_command("demo").replies, ["1 2"])
        self.assertEqual(len(fake.advance_time(61).sends), 1)

    def test_persistence_across_restart(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            store_path = Path(tmp) / "bot.store.db"
            clock = datetime(2026, 12, 23, tzinfo=timezone.utc)
            fake = make(self.SOURCE, store_path=store_path,
                        clock=clock)
            fake.run_command("demo")
            fake.close()
            # 💡 再起動後（期限切れ）でも ready で1回だけ実行する
            later = datetime(
                2026, 12, 23, 1, tzinfo=timezone.utc)
            fake2 = make(self.SOURCE, store_path=store_path,
                         clock=later)
            result = fake2.dispatch_ready()
            self.assertEqual(len(result.sends), 1)
            self.assertIn("水分補給", result.sends[0])
            self.assertEqual(fake2.dispatch_ready().sends, [])
            fake2.close()

    def test_restart_skip(self) -> None:
        base = BASE.replace(
            'timezone "Asia/Tokyo"',
            'timezone "Asia/Tokyo"\n  reminder_restart skip')
        with tempfile.TemporaryDirectory() as tmp:
            store_path = Path(tmp) / "bot.store.db"
            clock = datetime(2026, 12, 23, tzinfo=timezone.utc)
            fake = make(self.SOURCE, base=base,
                        store_path=store_path, clock=clock)
            fake.run_command("demo")
            fake.close()
            later = datetime(
                2026, 12, 23, 1, tzinfo=timezone.utc)
            fake2 = make(self.SOURCE, base=base,
                         store_path=store_path, clock=later)
            self.assertEqual(fake2.dispatch_ready().sends, [])
            self.assertEqual(fake2.list_reminders(), [])
            fake2.close()

    def test_reminder_validation(self) -> None:
        self.assertIn("宣言されていません", check_error('''
command demo {
  description "demo"
  remind missing in 10 minutes
}
'''))
        self.assertIn("1秒〜365日", check_error('''
reminder ping {
  send channel "x"
}
command demo {
  description "demo"
  remind ping in 400 days
}
'''))

    def test_store_claim_is_once(self) -> None:
        for store in (MemoryStore(),):
            store.schedule_reminder(
                "ping", 100.0, "1", "2", "3", {})
            self.assertEqual(
                len(store.claim_due_reminders(101.0)), 1)
            self.assertEqual(store.claim_due_reminders(101.0), [])
        with tempfile.TemporaryDirectory() as tmp:
            store = SqliteStore(Path(tmp) / "store.db")
            store.schedule_reminder(
                "ping", 100.0, "1", "2", "3", {"text": "x"})
            claimed = store.claim_due_reminders(101.0)
            self.assertEqual(claimed[0]["payload"], {"text": "x"})
            self.assertEqual(store.claim_due_reminders(101.0), [])
            store.close()


# 📌 外部HTTP通信
class HttpTest(unittest.TestCase):
    SOURCE = '''
command demo {
  description "demo"
  let response = http_get("https://api.example.com/status")
  reply "{response.status} {response.json.message}"
}
'''

    def test_fake_stub(self) -> None:
        fake = make(self.SOURCE)
        fake.add_http_response(
            "https://api.example.com/status",
            json_data={"message": "ok"})
        self.assertEqual(
            fake.run_command("demo").replies, ["200 ok"])
        self.assertEqual(
            fake.http_requests[0]["method"], "GET")

    def test_http_post_json(self) -> None:
        fake = make('''
command demo {
  description "demo"
  let response = http_post("https://api.example.com/echo", {text: "hi"})
  reply response.status
}
''')
        fake.add_http_response(
            "https://api.example.com/echo", status=201,
            method="POST", json_data={"saved": True})
        self.assertEqual(fake.run_command("demo").replies, ["201"])
        self.assertIn('"text": "hi"', fake.http_requests[0]["body"])

    def test_allowlist_checked(self) -> None:
        message = check_error('''
command demo {
  description "demo"
  reply http_get("https://evil.example.net/").status
}
''')
        self.assertIn("許可されていません", message)

    def test_http_requires_declaration(self) -> None:
        base = 'bot "t" {\n  intents guilds\n}\n'
        message = check_error('''
command demo {
  description "demo"
  reply http_get("https://api.example.com/").status
}
''', base=base)
        self.assertIn("許可先が必要です", message)

    def test_ssrf_guards(self) -> None:
        for url in (
                "https://127.0.0.1/admin",
                "https://localhost/admin",
                "https://api.example.com@evil.example.net/",
                "https://api.example.com:8443/",
                "http://api.example.com/"):
            with self.assertRaises(SabaError, msg=url):
                prepare_request(
                    "GET", url, {}, ["api.example.com"], False)

    def test_private_dns_rejected(self) -> None:
        def resolver(host, port, type=None):
            return [(2, 1, 6, "", ("10.0.0.5", port))]

        with self.assertRaises(SabaError) as caught:
            perform_request(
                "GET", "https://api.example.com/", {},
                ["api.example.com"], False, resolver=resolver)
        self.assertIn("SSRF", caught.exception.format())

    def test_response_size_limit(self) -> None:
        fake = make('''
command demo {
  description "demo"
  reply http_get("https://api.example.com/big", {max_bytes: 1024}).status
}
''')
        fake.add_http_response(
            "https://api.example.com/big", text="x" * 2000)
        with self.assertRaises(SabaError) as caught:
            fake.run_command("demo")
        self.assertIn("上限", caught.exception.format())

    def test_bearer_env_not_recorded(self) -> None:
        fake = make('''
command demo {
  description "demo"
  let response = http_get("https://api.example.com/me", {bearer_env: "SABA_TEST_API_TOKEN"})
  reply response.status
}
''')
        fake.add_http_response(
            "https://api.example.com/me", json_data={})
        with mock.patch.dict(
                os.environ, {"SABA_TEST_API_TOKEN": "secret-value"}):
            self.assertEqual(fake.run_command("demo").replies, ["200"])
        recorded = json.dumps(fake.http_requests)
        self.assertNotIn("secret-value", recorded)
        self.assertIn("***", recorded)


# 📌 import・extension・ホットリロード
class ImportTest(unittest.TestCase):
    def _project(self, tmp: str) -> Path:
        root = Path(tmp)
        (root / "parts").mkdir()
        (root / "parts" / "extra.saba").write_text('''
extension extra {
  command extra_demo {
    description "extra"
    reply "extra ok"
  }
}
''', encoding="utf-8")
        entry = root / "bot.saba"
        entry.write_text('''
import "parts/extra.saba"
bot "testbot" {
  intents guilds
}
command demo {
  description "demo"
  reply "main ok"
}
''', encoding="utf-8")
        return entry

    def test_import_and_extension(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            entry = self._project(tmp)
            program = load_program(entry)
            check_program(program)
            self.assertEqual(program.extensions, ["extra"])
            self.assertEqual(len(program.source_files), 2)
            fake = FakeDiscord.from_file(entry)
            self.assertEqual(
                fake.run_command("extra_demo").replies, ["extra ok"])

    def test_import_escape_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "outside.saba").write_text(
                'command x {\n  description "x"\n  reply "x"\n}\n',
                encoding="utf-8")
            project = root / "project"
            project.mkdir()
            entry = project / "bot.saba"
            entry.write_text('''
import "../outside.saba"
bot "testbot" {
  intents guilds
}
command demo {
  description "demo"
  reply "ok"
}
''', encoding="utf-8")
            with self.assertRaises(SabaError) as caught:
                load_program(entry)
            self.assertIn("フォルダ配下", caught.exception.format())

    def test_import_cycle_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.saba").write_text(
                'import "b.saba"\n', encoding="utf-8")
            (root / "b.saba").write_text(
                'import "a.saba"\n', encoding="utf-8")
            entry = root / "bot.saba"
            entry.write_text('''
import "a.saba"
bot "testbot" {
  intents guilds
}
command demo {
  description "demo"
  reply "ok"
}
''', encoding="utf-8")
            with self.assertRaises(SabaError) as caught:
                load_program(entry)
            self.assertIn("循環", caught.exception.format())

    def test_hot_reload_fake(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            entry = self._project(tmp)
            fake = FakeDiscord.from_file(entry)
            self.assertFalse(fake.reload())
            text = entry.read_text(encoding="utf-8")
            entry.write_text(
                text.replace('"main ok"', '"main changed"'),
                encoding="utf-8")
            self.assertTrue(fake.reload())
            self.assertEqual(
                fake.run_command("demo").replies, ["main changed"])
            # 💡 壊れた版は採用せず前の版で動き続ける
            entry.write_text("bot \"broken\" {\n", encoding="utf-8")
            with self.assertRaises(SabaError):
                fake.reload()
            self.assertEqual(
                fake.run_command("demo").replies, ["main changed"])

    def test_reloader_rejects_intent_change(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            entry = self._project(tmp)
            reloader = ProgramReloader(entry)
            text = entry.read_text(encoding="utf-8")
            entry.write_text(
                text.replace("intents guilds",
                             "intents guilds, guild_messages"),
                encoding="utf-8")
            with self.assertRaises(SabaError) as caught:
                reloader.check_changed()
            self.assertIn("再起動", caught.exception.format())


# 📌 シャーディングとロギング
class OpsTest(unittest.TestCase):
    def test_sharding_declaration(self) -> None:
        base = '''
bot "testbot" {
  intents guilds
  sharding manual count 4 ids 0, 1
  logging {
    level warn
    format json
  }
}
'''
        fake = make('''
command demo {
  description "demo"
  reply "{bot.shard_count} {bot.timezone}"
}
''', base=base)
        self.assertEqual(fake.run_command("demo").replies, ["4 Asia/Tokyo"])
        self.assertEqual(fake.bot_info.shard_ids, [0, 1])

    def test_sharding_validation(self) -> None:
        base = '''
bot "testbot" {
  intents guilds
  sharding manual count 2 ids 0, 5
}
'''
        message = check_error('''
command demo {
  description "demo"
  reply "ok"
}
''', base=base)
        self.assertIn("count 未満", message)

    def test_log_levels_recorded(self) -> None:
        _fake, result = run_reply('''
command demo {
  description "demo"
  log "通常"
  log warn "注意"
  log error "失敗"
  reply "ok"
}
''')
        levels = [a.details.get("level") for a in result.actions
                  if a.kind == "log"]
        self.assertEqual(levels, ["info", "warn", "error"])

    def test_logging_format_and_redact(self) -> None:
        stream = io.StringIO()
        configure_logging("info", "json", env={}, stream=stream)
        log_message("warn", "token=secret-value です")
        payload = json.loads(stream.getvalue().strip())
        self.assertEqual(payload["level"], "warn")
        self.assertNotIn("secret-value", payload["message"])
        self.assertIn("***", redact("Authorization: Bearer abc"))

    def test_doctor_reports_new_settings(self) -> None:
        checks = run_doctor(
            str(ROOT / "examples" / "operations.saba"), env={})
        names = {check.name for check in checks}
        self.assertIn("外部HTTP", names)
        self.assertIn("リマインダー", names)
        self.assertIn("import", names)

    def test_example_operations(self) -> None:
        report = run_tests(str(ROOT / "examples" / "operations.saba"))
        self.assertEqual(report.failed, 0, [
            (case.name, case.detail) for case in report.cases
            if not case.ok])


if __name__ == "__main__":
    unittest.main()
