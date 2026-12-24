# 📌 第5段階のテスト
import io
import json
import os
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

from sabalang import (
    ErrorNotifier,
    SabaError,
    check_program,
    create_project,
    parse_source,
    run_doctor,
    run_tests,
)
from sabalang.cli import main
from sabalang.ops import (
    TEMPLATE_NAMES,
    disconnect_guidance,
    format_error_notice,
    reconnect_guidance,
)

ROOT = Path(__file__).resolve().parent.parent


class NewProjectTest(unittest.TestCase):
    def test_create_all_templates_pass_check_and_test(self):
        with tempfile.TemporaryDirectory() as tmp:
            for template in TEMPLATE_NAMES:
                created = create_project(
                    f"bot-{template}", template, parent=tmp)
                names = {p.relative_to(
                    Path(tmp) / f"bot-{template}").as_posix()
                    for p in created}
                self.assertIn("bot.saba", names)
                self.assertIn("Dockerfile", names)
                self.assertIn("docker-compose.yml", names)
                self.assertIn("deploy/sabalang.service", names)
                self.assertIn(".env.example", names)
                bot = Path(tmp) / f"bot-{template}" / "bot.saba"
                check_program(parse_source(
                    bot.read_text(encoding="utf-8"), str(bot)))
                report = run_tests(str(Path(tmp) / f"bot-{template}"))
                self.assertEqual(report.failed, 0, report.cases)

    def test_generated_files_have_no_token_value(self):
        with tempfile.TemporaryDirectory() as tmp:
            create_project("mybot", parent=tmp)
            env_example = (Path(tmp) / "mybot" / ".env.example").read_text(
                encoding="utf-8")
            self.assertIn("DISCORD_TOKEN=\n", env_example)
            gitignore = (Path(tmp) / "mybot" / ".gitignore").read_text(
                encoding="utf-8")
            self.assertIn(".env", gitignore)
            service = (Path(tmp) / "mybot" / "deploy"
                       / "sabalang.service").read_text(encoding="utf-8")
            self.assertIn("Restart=on-failure", service)
            compose = (Path(tmp) / "mybot"
                       / "docker-compose.yml").read_text(encoding="utf-8")
            self.assertIn("restart: unless-stopped", compose)

    def test_invalid_name_and_template(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(SabaError):
                create_project("My Bot", parent=tmp)
            with self.assertRaises(SabaError):
                create_project("mybot", "unknown", parent=tmp)

    def test_existing_non_empty_needs_force(self):
        with tempfile.TemporaryDirectory() as tmp:
            create_project("mybot", parent=tmp)
            with self.assertRaises(SabaError):
                create_project("mybot", parent=tmp)
            created = create_project("mybot", parent=tmp, force=True)
            self.assertTrue(created)

    def test_cli_new(self):
        with tempfile.TemporaryDirectory() as tmp:
            cwd = os.getcwd()
            os.chdir(tmp)
            try:
                out = io.StringIO()
                with redirect_stdout(out):
                    code = main(["new", "clibot", "--template", "greeting"])
            finally:
                os.chdir(cwd)
            self.assertEqual(code, 0)
            self.assertIn("clibot を作りました", out.getvalue())
            self.assertTrue((Path(tmp) / "clibot" / "bot.saba").is_file())


class SabaTestCommandTest(unittest.TestCase):
    def test_examples_all_pass(self):
        report = run_tests(str(ROOT / "examples"))
        self.assertEqual(report.failed, 0, report.cases)
        self.assertGreaterEqual(report.passed, 30)

    def test_expectation_sidecar(self):
        with tempfile.TemporaryDirectory() as tmp:
            bot = Path(tmp) / "bot.saba"
            bot.write_text(
                'bot "b" {\n  intents guilds\n}\n'
                'command ping {\n  description "p"\n  reply "pong"\n}\n',
                encoding="utf-8")
            (Path(tmp) / "bot.test.json").write_text(json.dumps(
                {"expect": {"command:ping": ["pong"]}}), encoding="utf-8")
            self.assertEqual(run_tests(str(bot)).failed, 0)
            (Path(tmp) / "bot.test.json").write_text(json.dumps(
                {"expect": {"command:ping": ["missing"]}}),
                encoding="utf-8")
            report = run_tests(str(bot))
            self.assertEqual(report.failed, 1)
            self.assertIn("期待した文字列", report.cases[-1].detail)

    def test_broken_file_is_failure_not_crash(self):
        with tempfile.TemporaryDirectory() as tmp:
            bot = Path(tmp) / "bot.saba"
            bot.write_text('bot "b" {\n  intents guilds\n}\n'
                           'command ping {\n  reply "pong"\n}\n',
                           encoding="utf-8")
            report = run_tests(str(bot))
            self.assertEqual(report.failed, 1)
            self.assertTrue(report.cases[0].name.endswith(":check"))

    def test_missing_path(self):
        with self.assertRaises(SabaError):
            run_tests("/nonexistent/sabalang-test")

    def test_cli_test_exit_code(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = main(["test", str(ROOT / "examples" / "ping.saba")])
        self.assertEqual(code, 0)
        self.assertIn("0 件失敗", out.getvalue())


class DoctorTest(unittest.TestCase):
    def test_doctor_ok_and_warnings(self):
        checks = run_doctor(str(ROOT / "examples" / "points.saba"), env={})
        by_name = {c.name: c for c in checks}
        self.assertEqual(by_name["Botファイル"].status, "ok")
        self.assertEqual(by_name["DISCORD_TOKEN"].status, "warn")
        self.assertEqual(by_name["特権intent"].status, "warn")
        self.assertEqual(by_name["store保存先"].status, "ok")
        self.assertFalse(any(c.status == "error" for c in checks))

    def test_doctor_never_prints_token(self):
        secret = "dummy-token-value-for-test"
        checks = run_doctor(
            str(ROOT / "examples" / "ping.saba"),
            env={"DISCORD_TOKEN": secret,
                 "SABA_ERROR_CHANNEL_ID": "123456789"})
        joined = "\n".join(c.message for c in checks)
        self.assertNotIn(secret, joined)
        by_name = {c.name: c for c in checks}
        self.assertEqual(by_name["DISCORD_TOKEN"].status, "ok")
        self.assertEqual(by_name["エラー通知"].status, "ok")

    def test_doctor_errors(self):
        checks = run_doctor("/nonexistent/bot.saba",
                            env={"SABA_ERROR_CHANNEL_ID": "abc"})
        by_name = {c.name: c for c in checks}
        self.assertEqual(by_name["Botファイル"].status, "error")
        self.assertEqual(by_name["エラー通知"].status, "error")

    def test_cli_doctor_exit_code(self):
        out = io.StringIO()
        with patch.dict(os.environ, {}, clear=True):
            with redirect_stdout(out):
                code = main(["doctor",
                             str(ROOT / "examples" / "ping.saba")])
        self.assertEqual(code, 0)
        self.assertIn("エラー 0 件", out.getvalue())
        out = io.StringIO()
        with redirect_stdout(out):
            code = main(["doctor", "/nonexistent/bot.saba"])
        self.assertEqual(code, 1)


class ErrorNoticeTest(unittest.TestCase):
    def test_notifier_dedupes_within_interval(self):
        notifier = ErrorNotifier("123456789", interval_seconds=60)
        self.assertTrue(notifier.enabled)
        self.assertTrue(notifier.should_notify("a", now=100.0))
        self.assertFalse(notifier.should_notify("a", now=130.0))
        self.assertTrue(notifier.should_notify("b", now=130.0))
        self.assertTrue(notifier.should_notify("a", now=161.0))

    def test_notifier_disabled_without_numeric_channel(self):
        for value in ("", "abc", "12a"):
            notifier = ErrorNotifier(value)
            self.assertFalse(notifier.enabled)
            self.assertFalse(notifier.should_notify("a", now=0.0))

    def test_notifier_from_env(self):
        notifier = ErrorNotifier.from_env(
            {"SABA_ERROR_CHANNEL_ID": " 42 "})
        self.assertTrue(notifier.enabled)

    def test_format_error_notice_truncates(self):
        text = format_error_notice("command ping", "x" * 3000)
        self.assertLessEqual(len(text), 1900)
        self.assertIn("command ping", text)

    def test_guidance_texts(self):
        self.assertIn("自動で", disconnect_guidance())
        self.assertIn("再接続", disconnect_guidance())
        self.assertIn("2回目", reconnect_guidance(2))
        self.assertIn("取りこぼし", reconnect_guidance(2))

    def test_cli_run_without_token_guidance(self):
        err = io.StringIO()
        with patch.dict(os.environ, {}, clear=True):
            with redirect_stderr(err):
                code = main(["run", str(ROOT / "examples" / "ping.saba")])
        self.assertEqual(code, 1)
        self.assertIn("DISCORD_TOKEN", err.getvalue())


if __name__ == "__main__":
    unittest.main()
