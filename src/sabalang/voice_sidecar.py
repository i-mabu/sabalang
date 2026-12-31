# 📌 音声サイドカー
"""各言語の実行系から音声操作を委譲される共通サーバー。

方式: localhost限定・bearerトークン必須のHTTP JSON。
実接続は discord.py（VoiceManager）だけが担い、DAVE
（Discordの音声暗号化）も discord.py と davey 側で処理します。
読み上げは VOICEVOX互換エンジン（tts.py）、文字起こしは
whisper互換エンジン（stt.py）を再利用します。

正規形・エラー文・イベント取得の仕様は VOICE_SIDECAR.md が正本です。
トークン（DISCORD_TOKEN と SABA_VOICE_SIDECAR_TOKEN）は
環境変数からだけ読み、ログ・応答・エラーへ出しません。
"""

import asyncio
import hmac
import inspect
import json
import os
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
from collections import deque
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, Mapping

from .errors import SabaError
from .media import AUDIO_FILE_EXTENSIONS, validate_relative_path
from .numfmt import canonical_json_dumps
from .stt import SpeechToText
from .tts import TextToSpeech
from .voice_spec import (
    channel_summary,
    initial_voice_status,
    recording_record,
    transcript_record,
    validate_sidecar_request,
)

# 📌 既定の接続先（localhost限定）
DEFAULT_HOST = "127.0.0.1"
DEFAULT_PORT = 8791
LOOPBACK_HOSTS = {"127.0.0.1", "::1", "localhost"}
MAX_BODY_BYTES = 65536
MAX_EVENTS = 100
# 💡 文字起こし待ちを含む上限。無限には待たない
EXECUTE_TIMEOUT_SECONDS = 660.0


# 💡 状態の競合は409、未設定・未接続は503へ寄せる
def _error_status(message: str) -> int:
    if "このサーバーでは音声サイドカーを使えません" in message:
        return 403
    if any(text in message for text in (
            "まだVCに参加していません", "すでに録音中です",
            "録音中ではありません", "録音中は音声の受け取り",
            "再生キューがいっぱいです",
            "音声を受け取る参加になっていません")):
        return 409
    if any(text in message for text in (
            "設定されていません", "接続できていません",
            "入っていません", "有効化されていません")):
        return 503
    return 400


# 📌 サイドカーの共通処理（HTTPから分離してテスト可能にする）
class VoiceSidecarService:
    """要求検証・イベント保持・バックエンド委譲を行う。"""

    def __init__(self, backend: Any, token: str, *,
                 recording_enabled: bool = False,
                 allowed_guild_ids: Any = None) -> None:
        if not token:
            raise SabaError(
                "環境変数 SABA_VOICE_SIDECAR_TOKEN が"
                "設定されていません。音声サイドカーは"
                "トークンなしでは起動しません。")
        self.backend = backend
        self._token = token
        self.recording_enabled = recording_enabled
        self.allowed_guild_ids = allowed_guild_ids
        self._events: deque[dict[str, Any]] = deque(
            maxlen=MAX_EVENTS)
        self._next_seq = 1
        self._condition = threading.Condition()
        sink = getattr(backend, "set_event_sink", None)
        if callable(sink):
            sink(self.publish_event)

    # 💡 bearerトークンの照合（定数時間比較）
    def authorized(self, header: str | None) -> bool:
        if not header or not header.startswith("Bearer "):
            return False
        return hmac.compare_digest(
            header[len("Bearer "):], self._token)

    # 💡 再生終了・録音終了などのイベントを連番付きで保持する
    def publish_event(self, event: dict[str, Any]) -> None:
        with self._condition:
            record = {"seq": self._next_seq, **event}
            self._next_seq += 1
            self._events.append(record)
            self._condition.notify_all()

    # 💡 イベント取得。wait_seconds の間だけ新着を待つ（長ポーリング）
    def events(self, since: int = 0,
               wait_seconds: float = 0) -> dict[str, Any]:
        wait_seconds = max(0.0, min(float(wait_seconds), 25.0))
        deadline = time.monotonic() + wait_seconds
        with self._condition:
            while True:
                rows = [dict(e) for e in self._events
                        if e["seq"] > since]
                if rows or time.monotonic() >= deadline:
                    oldest = (self._events[0]["seq"]
                              if self._events else self._next_seq)
                    return {
                        "ok": True,
                        "events": rows,
                        "next_seq": (rows[-1]["seq"] if rows
                                     else since),
                        # 💡 保持上限で落ちた分がある場合は知らせる
                        "gap": bool(since and oldest > since + 1),
                    }
                self._condition.wait(
                    timeout=max(0.0, deadline - time.monotonic()))

    def health(self) -> dict[str, Any]:
        ready = bool(getattr(self.backend, "ready", True))
        return {"ok": True, "name": "health",
                "status": "ready" if ready else "starting"}

    # 📌 要求1件の実行
    def handle(self, payload: Any) -> tuple[int, dict[str, Any]]:
        try:
            request = validate_sidecar_request(
                payload,
                recording_enabled=self.recording_enabled,
                allowed_guild_ids=self.allowed_guild_ids)
            result = self.backend.execute(request)
            if inspect.isawaitable(result):
                loop = getattr(self.backend, "loop", None)
                if loop is not None and loop.is_running():
                    future = asyncio.run_coroutine_threadsafe(
                        result, loop)
                    result = future.result(
                        timeout=EXECUTE_TIMEOUT_SECONDS)
                else:
                    result = asyncio.run(result)
            if not isinstance(result, dict):
                raise SabaError(
                    "音声サイドカーの内部応答が正しくありません。")
            return 200, {"ok": True, **result}
        except SabaError as exc:
            return _error_status(exc.message), {
                "ok": False, "error": exc.message}
        except TimeoutError:
            return 503, {
                "ok": False,
                "error": "音声サイドカーの処理が時間内に"
                         "終わりませんでした。"}
        except Exception as exc:  # 💡 詳細はログだけへ出す
            print("音声サイドカーでエラーが発生しました: "
                  f"{type(exc).__name__}: {str(exc)[:200]}",
                  file=sys.stderr)
            return 500, {
                "ok": False,
                "error": "音声サイドカーでエラーが発生しました。"
                         "サイドカーのログを確認してください。"}


# 📌 HTTPサーバー（localhost限定）
def make_server(host: str, port: int,
                service: VoiceSidecarService) -> ThreadingHTTPServer:
    if host not in LOOPBACK_HOSTS:
        raise SabaError(
            "音声サイドカーはlocalhost限定です。"
            "--host は 127.0.0.1、::1、localhost の"
            "どれかにしてください。")
    bind_host = "127.0.0.1" if host == "localhost" else host

    class Handler(BaseHTTPRequestHandler):
        # 💡 アクセスログへトークンや本文を出さない
        def log_message(self, format: str, *args: Any) -> None:
            return

        def _send(self, status: int,
                  payload: dict[str, Any]) -> None:
            # 💡 数値は正準表記（1.0は1、指数はJSと同じ形）
            body = canonical_json_dumps(payload).encode("utf-8")
            self.send_response(status)
            self.send_header(
                "Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def _authorized(self) -> bool:
            if service.authorized(self.headers.get("Authorization")):
                return True
            self._send(401, {
                "ok": False,
                "error": "音声サイドカーの認証に失敗しました。"})
            return False

        def do_GET(self) -> None:  # noqa: N802
            parsed = urllib.parse.urlparse(self.path)
            if parsed.path not in {"/v1/voice/health",
                                   "/v1/voice/events"}:
                self._send(404, {
                    "ok": False,
                    "error": "音声サイドカーにその経路は"
                             "ありません。"})
                return
            if not self._authorized():
                return
            if parsed.path == "/v1/voice/health":
                self._send(200, service.health())
                return
            query = urllib.parse.parse_qs(parsed.query)
            try:
                since = int(query.get("since", ["0"])[0])
                wait = float(query.get("wait_seconds", ["0"])[0])
            except ValueError:
                self._send(400, {
                    "ok": False,
                    "error": "since と wait_seconds は数値に"
                             "してください。"})
                return
            self._send(200, service.events(since, wait))

        def do_POST(self) -> None:  # noqa: N802
            parsed = urllib.parse.urlparse(self.path)
            if parsed.path != "/v1/voice":
                self._send(404, {
                    "ok": False,
                    "error": "音声サイドカーにその経路は"
                             "ありません。"})
                return
            if not self._authorized():
                return
            length = self.headers.get("Content-Length")
            try:
                size = int(length or 0)
            except ValueError:
                size = -1
            if size < 0:
                self._send(400, {
                    "ok": False,
                    "error": "音声サイドカーへの要求が"
                             "正しくありません。"})
                return
            if size > MAX_BODY_BYTES:
                self._send(413, {
                    "ok": False,
                    "error": "音声サイドカーへの要求が"
                             "大きすぎます。"})
                return
            raw = self.rfile.read(size) if size else b""
            try:
                payload = json.loads(raw.decode("utf-8"))
            except (UnicodeDecodeError, json.JSONDecodeError):
                self._send(400, {
                    "ok": False,
                    "error": "音声サイドカーへの要求はJSONに"
                             "してください。"})
                return
            status, response = service.handle(payload)
            self._send(status, response)

        def _method_not_allowed(self) -> None:
            self._send(405, {
                "ok": False,
                "error": "音声サイドカーではそのメソッドを"
                         "使えません。"})

        do_PUT = _method_not_allowed  # noqa: N815
        do_PATCH = _method_not_allowed  # noqa: N815
        do_DELETE = _method_not_allowed  # noqa: N815

    server_class = ThreadingHTTPServer
    if bind_host == "::1":
        import socket

        class ServerV6(ThreadingHTTPServer):
            address_family = socket.AF_INET6

        server_class = ServerV6  # type: ignore[assignment]
    return server_class((bind_host, port), Handler)


# 📌 実Discord接続バックエンド
class DiscordVoiceBackend:
    """discord.py の VoiceManager へ委譲する実接続側。

    サイドカーはBotとしてDiscordへ接続し、音声だけを担当します。
    実行系本体も同じBotで接続している場合、音声参加は
    サイドカーだけが行い、実行系は join しないでください。
    DAVEの暗号化・復号は discord.py と davey が処理します。
    """

    def __init__(self, token: str, *,
                 audio_base: Path | None = None,
                 environ: Mapping[str, str] | None = None) -> None:
        if not token:
            raise SabaError(
                "環境変数 DISCORD_TOKEN が設定されていません。"
                "音声サイドカーはBotトークンなしでは"
                "起動しません。")
        self._token = token
        self._environ = dict(os.environ if environ is None
                             else environ)
        base = audio_base or Path(
            self._environ.get("SABA_AUDIO_DIR", "") or ".")
        self.audio_base = base.expanduser().resolve()
        self.client: Any = None
        self.manager: Any = None
        self.loop: Any = None
        self._ready = threading.Event()
        self._thread: threading.Thread | None = None
        self._event_sink: Any = None

    @property
    def ready(self) -> bool:
        return self._ready.is_set()

    def set_event_sink(self, sink: Any) -> None:
        self._event_sink = sink

    def _publish(self, event: dict[str, Any]) -> None:
        if self._event_sink is not None:
            self._event_sink(event)

    # 💡 Discord接続を専用スレッドのイベントループで動かす
    def start(self) -> None:
        try:
            import discord
        except ImportError as exc:
            raise SabaError(
                "discord.py が入っていません。"
                "pip install 'sabalang[voice-recv]' で"
                "入れてください。") from exc
        from .discord_adapter import (
            _ChannelView,
            _install_dave_decrypt_shim,
            _unwrap,
            _voice_connect_error,
        )
        from .voice_manager import VoiceManager

        intents = discord.Intents.none()
        intents.guilds = True
        intents.voice_states = True
        client = discord.Client(intents=intents)
        self.client = client

        async def report_error(label: str,
                               exc: BaseException) -> None:
            print(f"音声サイドカー: {label}: "
                  f"{type(exc).__name__}: {str(exc)[:200]}",
                  file=sys.stderr)

        manager = VoiceManager(
            client=client, discord_module=discord,
            tts_engine=TextToSpeech.from_env(self._environ),
            audio_base=self.audio_base,
            report_error=report_error, channel_view=_ChannelView,
            unwrap=_unwrap,
            install_dave_shim=_install_dave_decrypt_shim,
            connect_error=_voice_connect_error)
        self.manager = manager

        async def on_track_end(guild: Any,
                               track: dict[str, Any]) -> None:
            self._publish({
                "event": "playback_end",
                "guild_id": str(guild.id),
                "track": {"title": str(track.get("title", "")),
                          "kind": str(track.get("kind", ""))},
            })

        async def on_recording_end(guild: Any, recording: Any,
                                   transcript: Any) -> None:
            record = self._recording_record(recording, guild)
            self._publish({
                "event": "recording_end",
                "guild_id": str(guild.id),
                "channel_id": (record["channel"] or {}).get("id"),
                "recording": record,
            })
            if transcript is not None:
                self._publish({
                    "event": "transcription",
                    "guild_id": str(guild.id),
                    "channel_id": (record["channel"] or {}).get(
                        "id"),
                    "transcript": transcript_record(
                        str(transcript.text),
                        language=str(transcript.language or ""),
                        duration_seconds=float(
                            transcript.duration_seconds or 0),
                        channel=recording.channel,
                        guild_id=str(guild.id),
                        guild_name=str(getattr(guild, "name", "")),
                        recording=record),
                })

        manager.on_track_end = on_track_end
        manager.on_recording_end = on_recording_end

        @client.event
        async def on_ready() -> None:
            self.loop = asyncio.get_running_loop()
            self._ready.set()

        def run() -> None:
            try:
                asyncio.run(client.start(self._token))
            except Exception as exc:  # 💡 起動失敗はログへ残す
                print("音声サイドカーのDiscord接続に失敗しました: "
                      f"{type(exc).__name__}",
                      file=sys.stderr)
            finally:
                self._ready.clear()

        self._thread = threading.Thread(
            target=run, name="saba-voice-sidecar", daemon=True)
        self._thread.start()

    def stop(self) -> None:
        if self.client is not None and self.loop is not None \
                and self.loop.is_running():
            future = asyncio.run_coroutine_threadsafe(
                self.client.close(), self.loop)
            try:
                future.result(timeout=10)
            except Exception as exc:
                print("音声サイドカーの終了待ちに失敗しました"
                      f"（{type(exc).__name__}）。", file=sys.stderr)
        self._ready.clear()

    # 💡 サーバーの解決と参加確認
    async def _guild(self, guild_id: str) -> Any:
        guild = self.client.get_guild(int(guild_id))
        if guild is None:
            try:
                guild = await self.client.fetch_guild(int(guild_id))
            except Exception as exc:
                print("音声サイドカー: サーバーを取得できません"
                      f"でした（{type(exc).__name__}）。",
                      file=sys.stderr)
                guild = None
        if guild is None:
            raise SabaError(
                "サーバーが見つかりません。Botがそのサーバーに"
                "参加しているか確認してください。")
        return guild

    # 💡 チャンネルの解決と所属・種類の確認
    async def _channel(self, guild: Any, channel_id: str,
                       *, voice: bool) -> Any:
        channel = self.client.get_channel(int(channel_id))
        if channel is None:
            try:
                channel = await self.client.fetch_channel(
                    int(channel_id))
            except Exception as exc:
                print("音声サイドカー: チャンネルを取得できません"
                      f"でした（{type(exc).__name__}）。",
                      file=sys.stderr)
                channel = None
        if channel is None:
            raise SabaError(
                "ボイスチャンネルが見つかりません。Botがその"
                "サーバーに参加しているか確認してください。"
                if voice else
                "録音の告知先チャンネルが見つかりません。")
        owner = getattr(channel, "guild", None)
        if owner is None or int(owner.id) != int(guild.id):
            raise SabaError(
                "指定されたチャンネルはこのサーバーの"
                "ボイスチャンネルではありません。"
                if voice else
                "録音の告知先チャンネルが見つかりません。")
        channel_type = str(getattr(channel, "type", ""))
        if voice and channel_type not in {"voice", "stage_voice"}:
            raise SabaError(
                "指定されたチャンネルはこのサーバーの"
                "ボイスチャンネルではありません。")
        if not voice and channel_type in {
                "voice", "stage_voice", "category", "forum",
                "media"}:
            raise SabaError(
                "録音の告知先チャンネルが見つかりません。")
        return channel

    def _status(self, guild: Any) -> dict[str, Any]:
        raw = self.manager.voice_status(guild)
        status = initial_voice_status()
        for key in status:
            if key in raw:
                status[key] = raw[key]
        status["channel"] = channel_summary(raw.get("channel"))
        return status

    def _recording_record(self, recording: Any,
                          guild: Any) -> dict[str, Any]:
        return recording_record(
            str(recording.path), size=int(recording.size or 0),
            duration_seconds=float(
                recording.duration_seconds or 0),
            channel=recording.channel,
            guild_id=str(guild.id),
            guild_name=str(getattr(guild, "name", "")),
            member_count=int(recording.member_count or 0),
            transcribed=bool(recording.transcribed),
            deleted=bool(recording.deleted))

    # 📌 検証済み要求の実行
    async def execute(self, request: dict[str, Any]
                      ) -> dict[str, Any]:
        if not self.ready:
            raise SabaError(
                "音声サイドカーがDiscordへ接続できていません。"
                "少し待ってから再試行してください。")
        name = request["name"]
        options = request["options"]
        if name == "tts_speakers":
            speakers = await asyncio.to_thread(
                TextToSpeech.from_env(self._environ).list_speakers)
            return {"name": name, "speakers": speakers}
        guild = await self._guild(request["guild_id"])
        if name == "voice_status":
            return {"name": name, "guild_id": request["guild_id"],
                    "status": self._status(guild)}
        if name == "transcribe_file":
            path_text, file_options = request["args"]
            relative = validate_relative_path(
                path_text, "transcribe_file",
                AUDIO_FILE_EXTENSIONS)
            path = (self.audio_base / relative).resolve()
            if not path.is_relative_to(self.audio_base):
                raise SabaError(
                    "transcribe_file のパスはBotフォルダ内の"
                    "相対パスにしてください。")
            if not path.is_file():
                raise SabaError(
                    f"ファイル {relative} が見つかりません。")
            transcript = await asyncio.to_thread(
                SpeechToText.from_env(self._environ).transcribe,
                path, file_options["language"],
                file_options["prompt"])
            return {"name": name,
                    "guild_id": request["guild_id"],
                    "transcript": transcript_record(
                        str(transcript.text),
                        language=str(transcript.language or ""),
                        duration_seconds=float(
                            transcript.duration_seconds or 0),
                        guild_id=request["guild_id"],
                        guild_name=str(getattr(guild, "name", "")))}
        if name == "delete_recording":
            relative = validate_relative_path(
                request["args"][0], "delete_recording",
                AUDIO_FILE_EXTENSIONS)
            if not relative.startswith("recordings/"):
                raise SabaError(
                    "delete_recording できるのは recordings/ "
                    "配下の録音だけです。")
            path = (self.audio_base / relative).resolve()
            if not path.is_relative_to(self.audio_base):
                raise SabaError(
                    "delete_recording のパスはBotフォルダ内の"
                    "相対パスにしてください。")
            existed = path.is_file()
            try:
                path.unlink(missing_ok=True)
            except OSError:
                raise SabaError(
                    "録音ファイルを削除できませんでした。") from None
            return {"name": name,
                    "guild_id": request["guild_id"],
                    "deleted": existed}
        # 💡 音声操作は VoiceManager へそのまま委譲する
        recording = None
        if name == "join_voice":
            channel = await self._channel(
                guild, request["channel_id"], voice=True)
            await self.manager.join_voice(channel, guild, options)
        elif name == "leave_voice":
            await self.manager.leave_voice(guild, options)
        elif name == "play":
            await self.manager.play(
                guild, request["args"][0], options)
        elif name == "speak":
            await self.manager.speak(
                guild, request["args"][0], options)
        elif name == "pause_playback":
            await self.manager.pause_playback(guild, options)
        elif name == "resume_playback":
            await self.manager.resume_playback(guild, options)
        elif name == "stop_playback":
            await self.manager.stop_playback(guild, options)
        elif name == "start_video":
            await self.manager.start_video(
                guild, request["args"][0], options)
        elif name == "stop_video":
            await self.manager.stop_video(guild, options)
        elif name == "start_recording":
            # 💡 告知送信は実行系側。ここでは告知先の実在だけ確かめる
            await self._channel(
                guild, options["notice_channel_id"], voice=False)
            await self.manager.start_recording(guild, options)
        elif name == "stop_recording":
            recording = await self.manager.stop_recording(
                guild, options)
        result: dict[str, Any] = {
            "name": name,
            "guild_id": request["guild_id"],
            "channel_id": request["channel_id"],
            "status": self._status(guild),
        }
        if recording is not None:
            result["recording"] = self._recording_record(
                recording, guild)
        return result


# 📌 実行系側のクライアント（Python参照実装）
class VoiceSidecarClient:
    """localhostの音声サイドカーへ正規アクションを送る。"""

    def __init__(self, base_url: str | None = None,
                 token: str | None = None, *,
                 environ: Mapping[str, str] | None = None,
                 timeout: float = 30.0) -> None:
        env = os.environ if environ is None else environ
        self.base_url = (base_url or env.get(
            "SABA_VOICE_SIDECAR_URL",
            f"http://{DEFAULT_HOST}:{DEFAULT_PORT}")).rstrip("/")
        self._token = token if token is not None else env.get(
            "SABA_VOICE_SIDECAR_TOKEN", "")
        self.timeout = timeout
        parsed = urllib.parse.urlparse(self.base_url)
        if parsed.scheme != "http" \
                or parsed.hostname not in LOOPBACK_HOSTS \
                or parsed.username or parsed.password \
                or parsed.path not in {"", "/"}:
            raise SabaError(
                "音声サイドカーの接続先は "
                "http://127.0.0.1:8791 のようなlocalhostの"
                "URLにしてください。")
        if not self._token:
            raise SabaError(
                "環境変数 SABA_VOICE_SIDECAR_TOKEN が"
                "設定されていません。")

    def _request(self, method: str, path: str,
                 payload: Any = None,
                 timeout: float | None = None) -> dict[str, Any]:
        data = None
        headers = {"Authorization": f"Bearer {self._token}",
                   "Accept": "application/json"}
        if payload is not None:
            data = canonical_json_dumps(payload).encode("utf-8")
            headers["Content-Type"] = "application/json"
        request = urllib.request.Request(
            self.base_url + path, data=data, headers=headers,
            method=method)

        class NoRedirect(urllib.request.HTTPRedirectHandler):
            # 💡 リダイレクト先へトークンを送らない
            def redirect_request(self, *args: Any,
                                 **kwargs: Any) -> None:
                return None

        opener = urllib.request.build_opener(NoRedirect)
        try:
            with opener.open(
                    request,
                    timeout=timeout or self.timeout) as response:
                body = response.read(MAX_BODY_BYTES * 16)
        except urllib.error.HTTPError as exc:
            body = exc.read(MAX_BODY_BYTES)
            try:
                message = json.loads(
                    body.decode("utf-8"))["error"]
            except (ValueError, KeyError, TypeError):
                message = ("音声サイドカーでエラーが発生しました"
                           f"（HTTP {exc.code}）。")
            raise SabaError(str(message)) from None
        except (urllib.error.URLError, TimeoutError,
                OSError) as exc:
            raise SabaError(
                "音声サイドカーへ接続できませんでした。"
                "saba voice-sidecar が起動しているか、"
                "SABA_VOICE_SIDECAR_URL が正しいか"
                "確認してください。") from exc
        result = json.loads(body.decode("utf-8"))
        if not isinstance(result, dict) or not result.get("ok"):
            raise SabaError(
                str(result.get("error")
                    if isinstance(result, dict) else
                    "音声サイドカーの応答が正しくありません。"))
        return result

    def execute(self, request: dict[str, Any]) -> dict[str, Any]:
        # 💡 文字起こしは最長録音でも終わるまで待つ
        long_running = request.get("name") in {
            "transcribe_file", "stop_recording"}
        return self._request(
            "POST", "/v1/voice", request,
            timeout=max(self.timeout,
                        660.0 if long_running else 120.0))

    # 💡 正規アクション（kind付き）をそのまま送る
    def action(self, action: dict[str, Any]) -> dict[str, Any]:
        request = {key: action.get(key) for key in (
            "name", "guild_id", "channel_id", "args", "options")}
        return self.execute(request)

    def health(self) -> dict[str, Any]:
        return self._request("GET", "/v1/voice/health")

    def events(self, since: int = 0,
               wait_seconds: float = 0) -> dict[str, Any]:
        query = urllib.parse.urlencode(
            {"since": since, "wait_seconds": wait_seconds})
        return self._request(
            "GET", f"/v1/voice/events?{query}",
            timeout=max(self.timeout, wait_seconds + 5))


# 📌 環境変数からサイドカーを起動する
def run_sidecar_from_env(
        environ: Mapping[str, str] | None = None, *,
        host: str | None = None,
        port: int | None = None) -> int:
    env = dict(os.environ if environ is None else environ)
    token = env.get("SABA_VOICE_SIDECAR_TOKEN", "")
    if not token:
        raise SabaError(
            "環境変数 SABA_VOICE_SIDECAR_TOKEN が"
            "設定されていません。音声サイドカーは"
            "トークンなしでは起動しません。")
    bind_host = host or env.get(
        "SABA_VOICE_SIDECAR_HOST", DEFAULT_HOST)
    if port is None:
        raw_port = env.get("SABA_VOICE_SIDECAR_PORT", "").strip()
        try:
            port = int(raw_port) if raw_port else DEFAULT_PORT
        except ValueError:
            raise SabaError(
                "SABA_VOICE_SIDECAR_PORT は整数に"
                "してください。") from None
    if not 1 <= port <= 65535:
        raise SabaError(
            "SABA_VOICE_SIDECAR_PORT は1〜65535に"
            "してください。")
    allowed = [part.strip() for part in env.get(
        "SABA_VOICE_SIDECAR_ALLOWED_GUILD_IDS", "").split(",")
        if part.strip()]
    backend = DiscordVoiceBackend(
        env.get("DISCORD_TOKEN", ""), environ=env)
    service = VoiceSidecarService(
        backend, token,
        recording_enabled=env.get(
            "SABA_VOICE_RECORDING_ENABLED", "").strip()
        in {"1", "true", "yes"},
        allowed_guild_ids=allowed or None)
    server = make_server(bind_host, port, service)
    backend.start()
    print(f"音声サイドカーを http://{bind_host}:{port} で"
          "待ち受けます（localhost限定）。")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.shutdown()
        server.server_close()
        backend.stop()
    return 0
