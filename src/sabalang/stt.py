# 📌 文字起こし連携
"""録音・音声ファイルの文字起こし。エンジンは環境変数で差し替える。

明示opt-in: 環境変数を設定した場合だけ外部エンジンへつなぐ。
未設定なら日本語エラーで案内し、どこへも送らない。

- SABA_STT_URL: Whisper互換HTTPエンジンの場所
  （例: http://127.0.0.1:9000）。既定はOpenAI互換の
  /v1/audio/transcriptions へ multipart で送る。
  SABA_STT_FORMAT=whisper なら whisper.cpp サーバーの
  /inference へ送る。URL自体がどちらの末尾でも自動判定する。
  モデルは SABA_STT_MODEL（既定 whisper-1、OpenAI互換のみ）、
  認証が要るエンジンは SABA_STT_API_KEY（Bearer、表示しない）、
  タイムアウトは SABA_STT_TIMEOUT 秒（既定120、1〜600）。
- SABA_STT_COMMAND: 外部コマンド。{input} {language} を置き換えて
  シェルを使わずに実行し、標準出力の文章を受け取る。
  {input} は必須。両方設定時はコマンドを優先する。

安全側の既定値:
- リダイレクトは追わない。URLへの認証情報埋め込みは受け付けない
- クラウドメタデータ・リンクローカル宛先へは送らない
  （同一マシン・LANのエンジンは運用者の明示設定として許可）
- 音声サイズ・応答サイズ・タイムアウトに上限がある
- 設定値・APIキーはログやエラーへ出さない
"""

import ipaddress
import json
import os
import re
import socket
import time
import urllib.parse
import uuid
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Mapping

from . import __version__
from .errors import SabaError
from .extras import split_command

# 💡 応答と入力の上限。暴走したエンジンから守る
_MAX_TEXT_BYTES = 1024 * 1024
_MAX_AUDIO_BYTES = 25_000_000
_TIMEOUT_SECONDS = 120.0
_MAX_TIMEOUT_SECONDS = 600.0
_LANGUAGE_RE = re.compile(r"^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?$")
# 💡 メタデータ宛先は運用者が書いても送らない
_METADATA_HOSTS = {"metadata.google.internal", "metadata"}
_METADATA_IPS = {"169.254.169.254", "fd00:ec2::254", "100.100.100.200"}
_AUDIO_TYPES = {
    ".wav": "audio/wav", ".mp3": "audio/mpeg", ".ogg": "audio/ogg",
    ".opus": "audio/opus", ".m4a": "audio/mp4", ".flac": "audio/flac",
    ".webm": "audio/webm",
}


@dataclass(slots=True)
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


@dataclass(slots=True)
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
                 model: str = "whisper-1", api_key: str = "",
                 format: str = "", timeout: float = _TIMEOUT_SECONDS,
                 ) -> None:
        self.url = url.strip().rstrip("/")
        self.command = command.strip()
        self.model = model.strip() or "whisper-1"
        # 💡 キーは保持だけして表示・記録しない
        self._api_key = api_key.strip()
        self.format = format.strip().lower()
        self.timeout = timeout

    @classmethod
    def from_env(cls, env: Mapping[str, str] | None = None
                 ) -> "SpeechToText":
        environ = os.environ if env is None else env
        raw_timeout = str(
            environ.get("SABA_STT_TIMEOUT", "") or "").strip()
        try:
            timeout = float(raw_timeout) if raw_timeout else (
                _TIMEOUT_SECONDS)
        except ValueError:
            # 💡 不正値は transcribe 側で日本語エラーにする
            timeout = -1.0
        return cls(
            url=environ.get("SABA_STT_URL", ""),
            command=environ.get("SABA_STT_COMMAND", ""),
            model=environ.get("SABA_STT_MODEL", "whisper-1"),
            api_key=environ.get("SABA_STT_API_KEY", ""),
            format=environ.get("SABA_STT_FORMAT", ""),
            timeout=timeout)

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

    def transcribe(self, path: Path, language: str = "",
                   prompt: str = "") -> Transcript:
        """音声ファイルを文字起こしする。"""
        if not path.is_file():
            raise SabaError(
                "文字起こしする音声ファイルが見つかりません。")
        size = path.stat().st_size
        if size == 0:
            raise SabaError("文字起こしする音声ファイルが空です。")
        if size > _MAX_AUDIO_BYTES:
            raise SabaError(
                "文字起こしする音声ファイルが大きすぎます"
                f"（{_MAX_AUDIO_BYTES}バイトまで）。")
        language = str(language or "").strip()
        if language and not _LANGUAGE_RE.match(language):
            raise SabaError(
                "文字起こしの language は \"ja\" のような"
                "言語コードにしてください。")
        prompt = str(prompt or "")
        if len(prompt) > 2000:
            raise SabaError(
                "文字起こしの prompt は2000文字までにしてください。")
        if not 1 <= float(self.timeout) <= _MAX_TIMEOUT_SECONDS:
            raise SabaError(
                "SABA_STT_TIMEOUT は1〜600秒の数値にしてください。")
        if self.command:
            text = self._transcribe_command(path, language)
            return Transcript(
                text=text.strip()[:8000], language=language)
        if self.url:
            text, found_language, duration = self._transcribe_http(
                path, language, prompt)
            return Transcript(
                text=text.strip()[:8000],
                language=found_language or language,
                duration_seconds=duration)
        raise SabaError(
            "文字起こしエンジンが設定されていません。"
            "Whisper互換エンジンなら環境変数 SABA_STT_URL"
            "（例: http://127.0.0.1:9000）、外部コマンドなら"
            "SABA_STT_COMMAND を設定してください。")

    # 📌 外部コマンド
    def _transcribe_command(self, path: Path, language: str) -> str:
        import subprocess

        try:
            argv = split_command(self.command)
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
                command, shell=False, timeout=float(self.timeout),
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
    def _endpoint(self) -> tuple[str, str]:
        """(送信先URL, 形式) を返す。形式は openai / whisper。"""
        if self.format not in {"", "openai", "whisper"}:
            raise SabaError(
                "SABA_STT_FORMAT は openai か whisper に"
                "してください（未指定は openai 互換）。")
        if self.url.endswith("/v1/audio/transcriptions"):
            return self.url, "openai"
        if self.url.endswith("/inference"):
            return self.url, "whisper"
        if self.format == "whisper":
            return self.url + "/inference", "whisper"
        return self.url + "/v1/audio/transcriptions", "openai"

    def _transcribe_http(
            self, path: Path, language: str,
            prompt: str) -> tuple[str, str, float]:
        endpoint, style = self._endpoint()
        parsed = urllib.parse.urlsplit(endpoint)
        scheme = parsed.scheme.lower()
        host = (parsed.hostname or "").lower().rstrip(".")
        if scheme not in {"http", "https"} or not host:
            raise SabaError(
                "SABA_STT_URL は http:// か https:// で始まる"
                "エンジンの場所にしてください。")
        if parsed.username or parsed.password:
            raise SabaError(
                "SABA_STT_URL へ認証情報を埋め込まないでください。"
                "認証は SABA_STT_API_KEY で渡してください。")
        if parsed.fragment:
            raise SabaError(
                "SABA_STT_URL に # 以降は書けません。")
        if host in _METADATA_HOSTS:
            raise SabaError(
                "SABA_STT_URL の送信先が許可されていません。")
        try:
            port = parsed.port or (443 if scheme == "https" else 80)
        except ValueError:
            raise SabaError(
                "SABA_STT_URL のポートが正しくありません。") from None
        if len(self.model) > 200 or any(
                ord(ch) < 0x20 for ch in self.model):
            raise SabaError(
                "SABA_STT_MODEL の書き方が正しくありません。")
        if self._api_key and any(
                ord(ch) < 0x20 for ch in self._api_key):
            raise SabaError(
                "SABA_STT_API_KEY の書き方が正しくありません。")
        body, content_type = self._multipart(
            path, language, prompt, style)
        target = parsed.path or "/"
        if parsed.query:
            target = f"{target}?{parsed.query}"
        status, raw = self._send(
            scheme, host, port, target, body, content_type)
        if status in {301, 302, 303, 307, 308}:
            raise SabaError(
                "文字起こしエンジンがリダイレクトを返しました。"
                "SABA_STT_URL を転送先ではなくエンジン自体の"
                "場所にしてください。")
        if not 200 <= status < 300:
            raise SabaError(
                "文字起こしエンジンがエラーを返しました"
                f"（status {status}）。エンジンの状態と "
                "SABA_STT_URL / SABA_STT_MODEL / "
                "SABA_STT_FORMAT を確認してください。")
        return self._parse_response(raw)

    def _multipart(self, path: Path, language: str, prompt: str,
                   style: str) -> tuple[bytes, str]:
        boundary = "sabalang-" + uuid.uuid4().hex
        body = bytearray()

        def field(name: str, value: str) -> None:
            body.extend(f"--{boundary}\r\n".encode())
            body.extend(
                f'Content-Disposition: form-data; name="{name}"'
                "\r\n\r\n".encode())
            body.extend(value.encode("utf-8"))
            body.extend(b"\r\n")

        if style == "openai":
            field("model", self.model)
        if language:
            field("language", language)
        if prompt:
            field("prompt", prompt)
        field("response_format", "json")
        # 💡 ファイル名はパスと引用符・改行を落として送る
        filename = re.sub(
            r'["\r\n\\]', "_",
            path.name.replace("/", "_")) or "audio.wav"
        audio_type = _AUDIO_TYPES.get(
            path.suffix.lower(), "application/octet-stream")
        body.extend(f"--{boundary}\r\n".encode())
        body.extend(
            ('Content-Disposition: form-data; name="file"; '
             f'filename="{filename}"\r\n').encode("utf-8"))
        body.extend(f"Content-Type: {audio_type}\r\n\r\n".encode())
        body.extend(path.read_bytes())
        body.extend(f"\r\n--{boundary}--\r\n".encode())
        return bytes(body), (
            f"multipart/form-data; boundary={boundary}")

    def _resolve(self, host: str, port: int
                 ) -> list[tuple[int, str]]:
        """送信先を解決する。メタデータ・リンクローカルは止める。"""
        try:
            literal = ipaddress.ip_address(host)
        except ValueError:
            literal = None
        if literal is not None:
            candidates = [(
                socket.AF_INET6 if literal.version == 6
                else socket.AF_INET, literal.compressed)]
        else:
            try:
                infos = socket.getaddrinfo(
                    host, port, type=socket.SOCK_STREAM)
            except (OSError, UnicodeError) as exc:
                raise SabaError(
                    "文字起こしエンジンの場所を解決できません"
                    "でした。SABA_STT_URL を確認してください。"
                ) from exc
            candidates = []
            for info in infos or []:
                entry = (info[0], str(info[4][0]))
                if entry not in candidates:
                    candidates.append(entry)
        if not candidates:
            raise SabaError(
                "文字起こしエンジンの場所を解決できませんでした。"
                "SABA_STT_URL を確認してください。")
        for _family, text in candidates:
            try:
                address = ipaddress.ip_address(text)
            except ValueError:
                address = None
            if (address is None or address.is_link_local
                    or address.is_unspecified
                    or address.is_multicast
                    or text in _METADATA_IPS):
                raise SabaError(
                    "SABA_STT_URL の送信先が許可されていません。")
        return candidates

    def _send(self, scheme: str, host: str, port: int, target: str,
              body: bytes, content_type: str) -> tuple[int, bytes]:
        """解決済みIPへ直接つないで送る。リダイレクトは追わない。"""
        # 💡 重い標準部品は実通信のときだけ読み込む
        import http.client
        import ssl

        deadline = time.monotonic() + float(self.timeout)
        last_error: Exception | None = None
        for family, address in self._resolve(host, port):
            sock: Any = None
            try:
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise SabaError(
                        "文字起こしがタイムアウトしました。"
                        "SABA_STT_TIMEOUT を上げるか、短い音声で"
                        "試してください。")
                raw_sock = socket.socket(family, socket.SOCK_STREAM)
                sock = raw_sock
                raw_sock.settimeout(remaining)
                raw_sock.connect((address, port))
                if scheme == "https":
                    context = ssl.create_default_context()
                    sock = context.wrap_socket(
                        raw_sock, server_hostname=host)
                else:
                    sock = raw_sock
                sock.settimeout(
                    max(deadline - time.monotonic(), 0.1))
                connection = http.client.HTTPConnection(
                    host, port,
                    timeout=max(deadline - time.monotonic(), 0.1))
                connection.sock = sock
                host_header = host
                if ":" in host_header:
                    host_header = f"[{host_header}]"
                if port != (443 if scheme == "https" else 80):
                    host_header = f"{host_header}:{port}"
                headers = {
                    "Host": host_header,
                    "Connection": "close",
                    "Content-Type": content_type,
                    "Content-Length": str(len(body)),
                    "Accept": "application/json",
                    "User-Agent": f"SabaLang/{__version__}",
                }
                if self._api_key:
                    headers["Authorization"] = (
                        f"Bearer {self._api_key}")
                connection.request(
                    "POST", target, body=body, headers=headers)
                response = connection.getresponse()
                status = int(response.status)
                chunks: list[bytes] = []
                total = 0
                while True:
                    chunk = response.read(
                        min(65536, _MAX_TEXT_BYTES + 1 - total))
                    if not chunk:
                        break
                    chunks.append(chunk)
                    total += len(chunk)
                    if total > _MAX_TEXT_BYTES:
                        raise SabaError(
                            "文字起こしの結果が大きすぎます。")
                    if time.monotonic() > deadline:
                        raise SabaError(
                            "文字起こしがタイムアウトしました。"
                            "SABA_STT_TIMEOUT を上げるか、短い"
                            "音声で試してください。")
                connection.close()
                return status, b"".join(chunks)
            except SabaError:
                raise
            except (OSError, ssl.SSLError,
                    http.client.HTTPException) as exc:
                last_error = exc
                if sock is not None:
                    try:
                        sock.close()
                    except OSError:
                        pass
                continue
        raise SabaError(
            "文字起こしエンジンへ接続できませんでした。"
            "エンジンが起動しているか、SABA_STT_URL が"
            "正しいか確認してください。") from last_error

    @staticmethod
    def _parse_response(raw: bytes) -> tuple[str, str, float]:
        """応答から (文章, 言語, 秒数) を取り出す。"""
        try:
            payload = json.loads(raw.decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError):
            return raw.decode("utf-8", errors="replace"), "", 0.0
        if not isinstance(payload, dict):
            return "", "", 0.0
        text = str(payload.get("text", "") or "")
        if not text.strip():
            segments = payload.get("segments")
            if isinstance(segments, list):
                text = "".join(
                    str(segment.get("text", "") or "")
                    for segment in segments
                    if isinstance(segment, dict))
        language = str(payload.get("language", "") or "")
        try:
            duration = float(payload.get("duration", 0) or 0)
        except (TypeError, ValueError):
            duration = 0.0
        return text, language, max(duration, 0.0)
