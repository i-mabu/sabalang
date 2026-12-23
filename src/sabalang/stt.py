# 📌 文字起こし連携
"""録音・音声ファイルの文字起こし。エンジンは環境変数で差し替える。

- SABA_STT_COMMAND: 外部コマンド。{input} {language} を置き換えて
  シェルを使わずに実行し、標準出力の文章を受け取る。
  {input} は必須。
- SABA_STT_URL: Whisper互換HTTPエンジンの場所
  （例: http://127.0.0.1:9000）。/v1/audio/transcriptions へ
  multipart で送る。モデルは SABA_STT_MODEL（既定 whisper-1）。

どちらも未設定なら、文字起こしは日本語エラーで案内する。
設定値はログやエラーへ出さない。
"""

import json
import os
import shlex
import subprocess
import urllib.error
import urllib.parse
import urllib.request
import uuid
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Mapping

from .errors import SabaError

# 💡 応答と入力の上限。暴走したエンジンから守る
_MAX_TEXT_BYTES = 1024 * 1024
_MAX_AUDIO_BYTES = 25_000_000
_TIMEOUT_SECONDS = 120


@dataclass
class Transcript:
    """文字起こしの結果。"""

    text: str = ""
    language: str = ""
    duration_seconds: float = 0.0
    member: Any = None
    channel: Any = None
    guild: Any = None
    recording: Any = None

    def __str__(self) -> str:
        return self.text


@dataclass
class Recording:
    """録音の結果。path は Botフォルダからの相対パス。"""

    path: str = ""
    filename: str = ""
    size: int = 0
    duration_seconds: float = 0.0
    channel: Any = None
    guild: Any = None
    member_count: int = 0
    transcribed: bool = False
    deleted: bool = False

    def __post_init__(self) -> None:
        if not self.filename and self.path:
            self.filename = self.path.replace(
                "\\", "/").rsplit("/", 1)[-1]

    def __str__(self) -> str:
        return self.filename or self.path


class SpeechToText:
    """環境変数で選んだ文字起こしエンジン。"""

    def __init__(self, url: str = "", command: str = "",
                 model: str = "whisper-1") -> None:
        self.url = url.strip().rstrip("/")
        self.command = command.strip()
        self.model = model.strip() or "whisper-1"

    @classmethod
    def from_env(cls, env: Mapping[str, str] | None = None
                 ) -> "SpeechToText":
        environ = os.environ if env is None else env
        return cls(url=environ.get("SABA_STT_URL", ""),
                   command=environ.get("SABA_STT_COMMAND", ""),
                   model=environ.get("SABA_STT_MODEL", "whisper-1"))

    @property
    def configured(self) -> bool:
        return bool(self.command or self.url)

    @property
    def kind(self) -> str:
        if self.command:
            return "command"
        if self.url:
            return "whisper"
        return ""

    def transcribe(self, path: Path, language: str = "") -> Transcript:
        """音声ファイルを文字起こしする。"""
        if not path.is_file():
            raise SabaError(
                "文字起こしする音声ファイルが見つかりません。")
        if path.stat().st_size > _MAX_AUDIO_BYTES:
            raise SabaError(
                "文字起こしする音声ファイルが大きすぎます"
                f"（{_MAX_AUDIO_BYTES}バイトまで）。")
        if self.command:
            text = self._transcribe_command(path, language)
        elif self.url:
            text = self._transcribe_http(path, language)
        else:
            raise SabaError(
                "文字起こしエンジンが設定されていません。"
                "Whisper互換エンジンなら環境変数 SABA_STT_URL"
                "（例: http://127.0.0.1:9000）、外部コマンドなら"
                "SABA_STT_COMMAND を設定してください。")
        return Transcript(text=text.strip()[:8000], language=language)

    # 📌 外部コマンド
    def _transcribe_command(self, path: Path, language: str) -> str:
        try:
            argv = shlex.split(self.command)
        except ValueError as exc:
            raise SabaError(
                "SABA_STT_COMMAND の書き方が正しくありません。"
                "引用符の対応を確認してください。") from exc
        if not argv or not any("{input}" in part for part in argv):
            raise SabaError(
                "SABA_STT_COMMAND には入力の {input} が必要です"
                "（例: my-stt --input {input} --language {language}）。")
        replacements = {"{input}": str(path), "{language}": language}
        # 💡 シェルを使わず、パスは1つの引数として渡す
        command = []
        for part in argv:
            for placeholder, value in replacements.items():
                part = part.replace(placeholder, value)
            command.append(part)
        try:
            completed = subprocess.run(
                command, shell=False, timeout=_TIMEOUT_SECONDS,
                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                check=False)
        except FileNotFoundError as exc:
            raise SabaError(
                "SABA_STT_COMMAND のコマンドが見つかりません。"
                "パスを確認してください。") from exc
        except subprocess.TimeoutExpired as exc:
            raise SabaError(
                "文字起こしコマンドが時間内に終わりませんでした。"
                ) from exc
        if completed.returncode != 0:
            raise SabaError(
                "文字起こしコマンドが失敗しました。"
                f"終了コード: {completed.returncode}")
        if len(completed.stdout) > _MAX_TEXT_BYTES:
            raise SabaError("文字起こしの結果が大きすぎます。")
        return completed.stdout.decode("utf-8", errors="replace")

    # 📌 Whisper互換HTTP
    def _transcribe_http(self, path: Path, language: str) -> str:
        parsed = urllib.parse.urlparse(self.url)
        if parsed.scheme not in {"http", "https"} or not parsed.hostname:
            raise SabaError(
                "SABA_STT_URL は http:// か https:// で始まる"
                "エンジンの場所にしてください。")
        if parsed.username or parsed.password:
            raise SabaError(
                "SABA_STT_URL へ認証情報を埋め込まないでください。")
        boundary = "sabalang-" + uuid.uuid4().hex
        body = bytearray()

        def field(name: str, value: str) -> None:
            body.extend(f"--{boundary}\r\n".encode())
            body.extend(
                f'Content-Disposition: form-data; name="{name}"'
                "\r\n\r\n".encode())
            body.extend(value.encode("utf-8"))
            body.extend(b"\r\n")

        field("model", self.model)
        if language:
            field("language", language)
        body.extend(f"--{boundary}\r\n".encode())
        body.extend(
            ('Content-Disposition: form-data; name="file"; '
             f'filename="{path.name}"\r\n').encode())
        body.extend(b"Content-Type: application/octet-stream\r\n\r\n")
        body.extend(path.read_bytes())
        body.extend(f"\r\n--{boundary}--\r\n".encode())
        endpoint = self.url
        if not endpoint.endswith("/v1/audio/transcriptions"):
            endpoint += "/v1/audio/transcriptions"
        request = urllib.request.Request(
            endpoint, data=bytes(body), method="POST",
            headers={
                "Content-Type":
                    f"multipart/form-data; boundary={boundary}",
                "Accept": "application/json",
            })
        try:
            with urllib.request.urlopen(
                    request, timeout=_TIMEOUT_SECONDS) as response:
                raw = response.read(_MAX_TEXT_BYTES + 1)
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            raise SabaError(
                "文字起こしエンジンへ接続できませんでした。"
                "エンジンが起動しているか、SABA_STT_URL が"
                "正しいか確認してください。") from exc
        if len(raw) > _MAX_TEXT_BYTES:
            raise SabaError("文字起こしの結果が大きすぎます。")
        try:
            payload = json.loads(raw.decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError):
            return raw.decode("utf-8", errors="replace")
        if isinstance(payload, dict):
            return str(payload.get("text", "") or "")
        return ""
