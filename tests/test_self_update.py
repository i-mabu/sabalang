# 📌 Python版 self-update の単体テスト
"""更新確認・URL検証・導入形態別コマンド案内を検証する。"""

from __future__ import annotations

import io
import json
import os
import threading
import unittest
from contextlib import redirect_stderr, redirect_stdout
from http.server import BaseHTTPRequestHandler, HTTPServer
from unittest import mock

from sabalang import __version__
from sabalang.cli import main as cli_main
from sabalang.self_update import (
    compare_versions,
    detect_upgrade_command,
    parse_version,
    resolve_api_url,
    run_self_update,
)


# 💡 テスト用モックGitHub Releases APIサーバー
class _MockReleaseHandler(BaseHTTPRequestHandler):
    tag_name = "v99.1.0"
    html_url = "https://example.invalid/releases/v99.1.0"

    def do_GET(self) -> None:  # noqa: N802
        if self.path not in ("/releases/latest", "/releases/tags/v99.1.0"):
            self.send_response(404)
            self.end_headers()
            return
        body = json.dumps({
            "tag_name": self.tag_name,
            "html_url": self.html_url,
        }).encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format: str, *args: object) -> None:
        return


class SelfUpdateTest(unittest.TestCase):
    # 💡 SemVer 比較と不正形式の拒否
    def test_version_compare_and_validation(self) -> None:
        self.assertEqual(compare_versions("0.1.0", "v0.1.0"), 0)
        self.assertEqual(compare_versions("0.1.0", "v0.2.0"), -1)
        self.assertEqual(compare_versions("1.0.0", "v0.9.9"), 1)
        self.assertEqual(compare_versions("1.0.0-alpha.1", "1.0.0"), -1)
        self.assertEqual(
            compare_versions("1.0.0-alpha.1", "1.0.0-alpha.2"), -1
        )
        with self.assertRaises(ValueError):
            parse_version("invalid-tag")

    # 💡 HTTPS 強制と loopback テスト許可
    def test_resolve_api_url_security(self) -> None:
        with mock.patch.dict(os.environ, {
            "SABA_UPDATE_API_URL": "http://example.com/releases",
            "SABA_UPDATE_ALLOW_HTTP": "",
        }, clear=False):
            with self.assertRaises(ValueError):
                resolve_api_url()
        with mock.patch.dict(os.environ, {
            "SABA_UPDATE_API_URL": "http://127.0.0.1:9999/releases",
            "SABA_UPDATE_ALLOW_HTTP": "1",
        }, clear=False):
            self.assertEqual(
                resolve_api_url("0.2.0"),
                "http://127.0.0.1:9999/releases/tags/v0.2.0",
            )

    # 💡 導入形態に応じた更新コマンド案内
    def test_detect_upgrade_command(self) -> None:
        self.assertEqual(
            detect_upgrade_command("/home/u/.local/share/pipx/venvs/s/bin/py"),
            "pipx upgrade sabalang",
        )
        self.assertEqual(
            detect_upgrade_command("/home/u/.local/share/uv/tools/s/bin/py"),
            "uv tool upgrade sabalang",
        )
        self.assertIn(
            "pip install --upgrade",
            detect_upgrade_command("/usr/bin/python3"),
        )

    # 💡 モックAPIで更新あり・最新・CLI経由の呼び出しを確認
    def test_check_and_cli_with_mock_server(self) -> None:
        server = HTTPServer(("127.0.0.1", 0), _MockReleaseHandler)
        port = server.server_address[1]
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            env = {
                "SABA_UPDATE_API_URL": f"http://127.0.0.1:{port}/releases",
                "SABA_UPDATE_ALLOW_HTTP": "1",
            }
            _MockReleaseHandler.tag_name = "v99.1.0"
            out = io.StringIO()
            with mock.patch.dict(os.environ, env, clear=False):
                with redirect_stdout(out):
                    code = run_self_update(check_only=True)
            self.assertEqual(code, 0)
            self.assertIn("新しい版（v99.1.0）", out.getvalue())

            # 💡 最新状態の確認
            _MockReleaseHandler.tag_name = f"v{__version__}"
            out = io.StringIO()
            with mock.patch.dict(os.environ, env, clear=False):
                with redirect_stdout(out):
                    code = cli_main(["self-update", "--check"])
            self.assertEqual(code, 0)
            self.assertIn("最新です", out.getvalue())

            # 💡 --check 無しでもPython版は自動上書きしない
            _MockReleaseHandler.tag_name = "v99.1.0"
            out = io.StringIO()
            err = io.StringIO()
            with mock.patch.dict(os.environ, env, clear=False):
                with redirect_stdout(out), redirect_stderr(err):
                    code = cli_main(["self-update", "--runtime", "rust"])
            self.assertEqual(code, 0)
            self.assertIn("自動上書きは行いません", out.getvalue())
            self.assertIn("install.sh", out.getvalue())
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=2)


if __name__ == "__main__":
    unittest.main()
