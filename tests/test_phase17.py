# 📌 第17段階（localhost HTTP・文字起こし実接続）のテスト
"""allow_local の明示opt-inと Whisper互換HTTPの検証。

実whisper・実Discordには触れず、127.0.0.1 に立てた
テスト用HTTPサーバー（モック）だけで確認する。
"""

import json
import tempfile
import threading
import unittest
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

from sabalang import FakeDiscord, SabaError, parse_source
from sabalang.checker import check_program
from sabalang.http_client import (
    parse_allow_local,
    perform_request,
    prepare_request,
)
from sabalang.ops import run_doctor, run_tests
from sabalang.stt import SpeechToText

ROOT = Path(__file__).resolve().parent.parent

LOCAL_BASE = '''\
bot "testbot" {
  intents guilds, guild_voice_states
  http {
    allow_local "127.0.0.1:11434"
    timeout 5
  }
}
'''


def check_error(source: str, base: str = LOCAL_BASE) -> str:
    try:
        check_program(parse_source(base + source))
    except SabaError as exc:
        return exc.format()
    raise AssertionError("検査エラーになりませんでした")


@contextmanager
def mock_server(handler):
    """127.0.0.1 の空きポートにモックサーバーを立てる。"""
    seen: dict = {}

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):  # noqa: N802 - 標準ライブラリの形
            handler(self, seen)

        def do_POST(self):  # noqa: N802 - 標準ライブラリの形
            length = int(self.headers.get("Content-Length") or 0)
            seen["body"] = self.rfile.read(length) if length else b""
            seen["headers"] = dict(self.headers)
            seen["path"] = self.path
            handler(self, seen)

        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield server.server_port, seen
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)


def reply_json(handler, status: int, payload: dict) -> None:
    body = json.dumps(payload).encode("utf-8")
    handler.send_response(status)
    handler.send_header("Content-Type", "application/json")
    handler.send_header("Content-Length", str(len(body)))
    handler.end_headers()
    handler.wfile.write(body)


# 📌 allow_local の指定形式
class AllowLocalFormatTest(unittest.TestCase):
    def test_valid_entries(self) -> None:
        self.assertEqual(
            parse_allow_local("127.0.0.1:11434"),
            ("127.0.0.1", 11434))
        self.assertEqual(
            parse_allow_local("localhost:8080"), ("localhost", 8080))
        self.assertEqual(
            parse_allow_local("[::1]:9000"), ("::1", 9000))
        self.assertEqual(
            parse_allow_local("127.0.0.2:80"), ("127.0.0.2", 80))

    def test_invalid_entries(self) -> None:
        for entry in (
                "*:11434", "*.localhost:11434", "127.0.0.1",
                "127.0.0.1:0", "127.0.0.1:65536", "127.0.0.1:abc",
                "192.168.1.10:11434", "10.0.0.5:80",
                "169.254.169.254:80", "example.com:443",
                "0.0.0.0:11434", "[::]:9000", ""):
            self.assertIsNone(parse_allow_local(entry), entry)

    def test_checker_rejects_bad_declaration(self) -> None:
        base = LOCAL_BASE.replace(
            '"127.0.0.1:11434"', '"192.168.1.10:11434"')
        message = check_error('''
command demo {
  description "demo"
  reply "hi"
}
''', base=base)
        self.assertIn("allow_local", message)
        self.assertIn("プライベートLAN", message)


# 📌 localhost HTTP の許可・拒否
class LocalHttpGuardTest(unittest.TestCase):
    def test_without_opt_in_rejected(self) -> None:
        for url in ("http://127.0.0.1:11434/api",
                    "http://localhost:11434/api",
                    "https://127.0.0.1:11434/api"):
            with self.assertRaises(SabaError, msg=url) as caught:
                prepare_request("GET", url, {}, [], True)
            self.assertIn("allow_local", caught.exception.format())

    def test_opt_in_exact_port_only(self) -> None:
        prepared = prepare_request(
            "POST", "http://127.0.0.1:11434/api/chat",
            {"json": {"text": "hi"}}, [], False,
            allow_local=["127.0.0.1:11434"])
        self.assertTrue(prepared["local"])
        self.assertEqual(prepared["port"], 11434)
        # 💡 許可外ポート・別ホスト表記は同じマシンでも拒否
        for url in ("http://127.0.0.1:9999/api",
                    "http://localhost:11434/api",
                    "http://127.0.0.2:11434/api"):
            with self.assertRaises(SabaError, msg=url):
                prepare_request(
                    "GET", url, {}, [], False,
                    allow_local=["127.0.0.1:11434"])

    def test_metadata_and_lan_stay_rejected(self) -> None:
        # 💡 allow_http と allow_local への記載を試みても開かない
        for url in ("http://169.254.169.254/latest/meta-data/",
                    "http://192.168.1.10:11434/api",
                    "http://10.0.0.5/api"):
            with self.assertRaises(SabaError, msg=url):
                prepare_request(
                    "GET", url, {}, ["example.com"], True,
                    allow_local=["169.254.169.254:80",
                                 "192.168.1.10:11434"])

    def test_checker_literal_url(self) -> None:
        check_program(parse_source(LOCAL_BASE + '''
command ai {
  description "ai"
  let response = http_post("http://127.0.0.1:11434/api/chat", {text: "hi"})
  reply response.status
}
'''))
        message = check_error('''
command ai {
  description "ai"
  reply http_get("http://127.0.0.1:9999/api").status
}
''')
        self.assertIn("allow_local", message)

    def test_fake_stub_local(self) -> None:
        fake = FakeDiscord.from_source(LOCAL_BASE + '''
command ai {
  description "ai"
  let response = http_post("http://127.0.0.1:11434/api/chat", {text: "hi"})
  reply "{response.status} {response.json.message.content}"
}
''')
        fake.add_http_response(
            "http://127.0.0.1:11434/api/chat", method="POST",
            json_data={"message": {"content": "こんにちは"}})
        self.assertEqual(
            fake.run_command("ai").replies, ["200 こんにちは"])
        self.assertEqual(
            fake.http_requests[0]["url"],
            "http://127.0.0.1:11434/api/chat")


# 📌 localhost HTTP の実通信（モックサーバー）
class LocalHttpServerTest(unittest.TestCase):
    def test_real_local_request(self) -> None:
        def handler(req, seen):
            seen["host"] = req.headers.get("Host")
            reply_json(req, 200, {"message": {"content": "ok"}})

        with mock_server(handler) as (port, seen):
            result = perform_request(
                "POST", f"http://127.0.0.1:{port}/api/chat",
                {"json": {"text": "hi"}}, [], False,
                allow_local=[f"127.0.0.1:{port}"])
        self.assertEqual(result["status"], 200)
        self.assertEqual(result["json"]["message"]["content"], "ok")
        self.assertEqual(seen["host"], f"127.0.0.1:{port}")
        self.assertIn(b'"text": "hi"', seen["body"])

    def test_localhost_name_request(self) -> None:
        def handler(req, seen):
            reply_json(req, 200, {"ok": True})

        with mock_server(handler) as (port, _seen):
            result = perform_request(
                "GET", f"http://localhost:{port}/health", {}, [],
                False, allow_local=[f"localhost:{port}"])
        self.assertTrue(result["ok"])

    def test_redirect_to_unallowed_port_rejected(self) -> None:
        def handler(req, seen):
            req.send_response(302)
            req.send_header(
                "Location", "http://127.0.0.1:9/admin")
            req.send_header("Content-Length", "0")
            req.end_headers()

        with mock_server(handler) as (port, _seen):
            with self.assertRaises(SabaError) as caught:
                perform_request(
                    "GET", f"http://127.0.0.1:{port}/go",
                    {"follow_redirects": True}, [], False,
                    allow_local=[f"127.0.0.1:{port}"])
        self.assertIn("allow_local", caught.exception.format())

    def test_redirect_within_allowed_local(self) -> None:
        def handler(req, seen):
            if req.path == "/go":
                req.send_response(302)
                req.send_header("Location", "/ok")
                req.send_header("Content-Length", "0")
                req.end_headers()
            else:
                reply_json(req, 200, {"ok": True})

        with mock_server(handler) as (port, _seen):
            result = perform_request(
                "GET", f"http://127.0.0.1:{port}/go",
                {"follow_redirects": True}, [], False,
                allow_local=[f"127.0.0.1:{port}"])
        self.assertEqual(result["status"], 200)


# 📌 文字起こし実接続（モックサーバー）
class SpeechToTextHttpTest(unittest.TestCase):
    def _audio(self, tmp: str) -> Path:
        path = Path(tmp) / "voice.wav"
        path.write_bytes(b"RIFF-fake-audio")
        return path

    def test_openai_compatible(self) -> None:
        def handler(req, seen):
            reply_json(req, 200, {
                "text": "こんにちは世界", "language": "ja",
                "duration": 1.5})

        with tempfile.TemporaryDirectory() as tmp, \
                mock_server(handler) as (port, seen):
            engine = SpeechToText(
                url=f"http://127.0.0.1:{port}",
                model="whisper-1", api_key="test-key-value")
            transcript = engine.transcribe(
                self._audio(tmp), "ja", prompt="会議です")
        self.assertEqual(transcript.text, "こんにちは世界")
        self.assertEqual(transcript.language, "ja")
        self.assertEqual(transcript.duration_seconds, 1.5)
        self.assertEqual(seen["path"], "/v1/audio/transcriptions")
        self.assertEqual(
            seen["headers"].get("Authorization"),
            "Bearer test-key-value")
        body = seen["body"]
        self.assertIn(b'name="model"', body)
        self.assertIn(b"whisper-1", body)
        self.assertIn(b'name="language"', body)
        self.assertIn("会議です".encode("utf-8"), body)
        self.assertIn(b'filename="voice.wav"', body)
        self.assertIn(b"RIFF-fake-audio", body)

    def test_whisper_cpp_format(self) -> None:
        def handler(req, seen):
            reply_json(req, 200, {"segments": [
                {"text": "前半"}, {"text": "後半"}]})

        with tempfile.TemporaryDirectory() as tmp, \
                mock_server(handler) as (port, seen):
            engine = SpeechToText(
                url=f"http://127.0.0.1:{port}", format="whisper")
            transcript = engine.transcribe(self._audio(tmp), "ja")
        self.assertEqual(transcript.text, "前半後半")
        self.assertEqual(seen["path"], "/inference")
        self.assertNotIn(b'name="model"', seen["body"])

    def test_endpoint_suffix_auto_detect(self) -> None:
        def handler(req, seen):
            reply_json(req, 200, {"text": "ok"})

        with tempfile.TemporaryDirectory() as tmp, \
                mock_server(handler) as (port, seen):
            engine = SpeechToText(
                url=f"http://127.0.0.1:{port}/inference")
            self.assertEqual(
                engine.transcribe(self._audio(tmp)).text, "ok")
        self.assertEqual(seen["path"], "/inference")

    def test_engine_error_status(self) -> None:
        def handler(req, seen):
            reply_json(req, 500, {"error": "boom"})

        with tempfile.TemporaryDirectory() as tmp, \
                mock_server(handler) as (port, _seen):
            engine = SpeechToText(
                url=f"http://127.0.0.1:{port}",
                api_key="test-key-value")
            with self.assertRaises(SabaError) as caught:
                engine.transcribe(self._audio(tmp))
        message = caught.exception.format()
        self.assertIn("status 500", message)
        self.assertNotIn("test-key-value", message)
        self.assertNotIn("boom", message)

    def test_redirect_not_followed(self) -> None:
        def handler(req, seen):
            req.send_response(302)
            req.send_header(
                "Location", "http://169.254.169.254/latest/")
            req.send_header("Content-Length", "0")
            req.end_headers()

        with tempfile.TemporaryDirectory() as tmp, \
                mock_server(handler) as (port, _seen):
            engine = SpeechToText(url=f"http://127.0.0.1:{port}")
            with self.assertRaises(SabaError) as caught:
                engine.transcribe(self._audio(tmp))
        self.assertIn("リダイレクト", caught.exception.format())

    def test_dangerous_urls_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = self._audio(tmp)
            for url in ("http://169.254.169.254",
                        "http://metadata.google.internal",
                        "http://user:pass@127.0.0.1:9000",
                        "ftp://127.0.0.1:9000"):
                with self.assertRaises(SabaError, msg=url):
                    SpeechToText(url=url).transcribe(path)

    def test_bad_config_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = self._audio(tmp)
            with self.assertRaises(SabaError) as caught:
                SpeechToText(
                    url="http://127.0.0.1:9000",
                    format="bogus").transcribe(path)
            self.assertIn("SABA_STT_FORMAT", caught.exception.format())
            with self.assertRaises(SabaError) as caught:
                SpeechToText(
                    url="http://127.0.0.1:9000",
                    timeout=-1).transcribe(path)
            self.assertIn("SABA_STT_TIMEOUT", caught.exception.format())
            with self.assertRaises(SabaError):
                SpeechToText(
                    url="http://127.0.0.1:9000").transcribe(
                        path, language="ja\r\nx")

    def test_from_env(self) -> None:
        engine = SpeechToText.from_env({
            "SABA_STT_URL": "http://127.0.0.1:9000",
            "SABA_STT_FORMAT": "whisper",
            "SABA_STT_TIMEOUT": "30",
            "SABA_STT_API_KEY": "test-key-value",
        })
        self.assertTrue(engine.configured)
        self.assertEqual(engine.format, "whisper")
        self.assertEqual(engine.timeout, 30.0)
        bad = SpeechToText.from_env({"SABA_STT_TIMEOUT": "abc"})
        self.assertEqual(bad.timeout, -1.0)


# 📌 サンプルと doctor
class ExampleTest(unittest.TestCase):
    def test_local_ai_example(self) -> None:
        report = run_tests(str(ROOT / "examples" / "local-ai.saba"))
        self.assertEqual(report.failed, 0, report.cases)

    def test_transcribe_prompt_option(self) -> None:
        check_program(parse_source(LOCAL_BASE + '''
command demo {
  description "demo"
  permission connect
  guild_only
  let transcript = transcribe_file("recordings/a.wav", {language: "ja", prompt: "会議"})
  reply transcript.text
}
'''))
        message = check_error('''
command demo {
  description "demo"
  permission connect
  guild_only
  let transcript = transcribe_file("recordings/a.wav", {bogus: "x"})
  reply transcript.text
}
''')
        self.assertIn("bogus", message)

    def test_doctor_stt_format(self) -> None:
        checks = run_doctor(
            str(ROOT / "examples" / "local-ai.saba"),
            env={"SABA_STT_URL": "http://127.0.0.1:9000",
                 "SABA_STT_FORMAT": "bogus"})
        by_name = {check.name: check for check in checks}
        self.assertEqual(by_name["文字起こしエンジン"].status, "error")
        self.assertNotIn(
            "9000", by_name["文字起こしエンジン"].message)
        checks = run_doctor(
            str(ROOT / "examples" / "local-ai.saba"),
            env={"SABA_STT_URL": "http://127.0.0.1:9000",
                 "SABA_STT_FORMAT": "whisper"})
        by_name = {check.name: check for check in checks}
        self.assertEqual(by_name["文字起こしエンジン"].status, "ok")


if __name__ == "__main__":
    unittest.main()
