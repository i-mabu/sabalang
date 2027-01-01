# 📌 音声接続と再生キュー（サーバーごと）
"""discord.py の音声接続を管理する共通部品。

本体実行系（discord_adapter）と音声サイドカー（voice_sidecar）の
両方から使います。DAVE（Discordの音声暗号化）の処理は
discord.py と davey が担い、受信時の復号補助は呼び出し側が
install_dave_shim として渡します。各言語の実行系は音声を
自前で実装せず、この部品を使うサイドカーへ委譲します。
"""

import asyncio
import inspect
import logging
import secrets
import shutil
from collections import deque
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from .errors import SabaError
from .stt import Recording, SpeechToText, Transcript
from .voice_spec import VIDEO_UNSUPPORTED_ERROR, VOICE_QUEUE_LIMIT


class VoiceManager:
    """VC参加・退出と、再生・読み上げのキューを管理する。"""

    def __init__(self, *, client: Any, discord_module: Any,
                 tts_engine: Any, audio_base: Path,
                 report_error: Any, channel_view: Any,
                 unwrap: Any, install_dave_shim: Any,
                 connect_error: Any) -> None:
        self._client = client
        self._discord = discord_module
        self._tts_engine = tts_engine
        self._audio_base = audio_base
        self._report_error = report_error
        self._channel_view = channel_view
        self._unwrap = unwrap
        self._install_dave_shim = install_dave_shim
        self._connect_error = connect_error
        self.states: dict[int, dict[str, Any]] = {}
        self._locks: dict[int, asyncio.Lock] = {}
        self._recording_locks: dict[int, asyncio.Lock] = {}
        self.on_track_end: Any = None
        self.on_recording_end: Any = None
        self.loop: Any = None

    def _state(self, guild_id: int) -> dict[str, Any]:
        state = self.states.get(guild_id)
        if state is None:
            state = {"queue": deque(), "current": None,
                     "listening": False, "recording": None,
                     "transcribing": False, "recv_client": False}
            self.states[guild_id] = state
        return state

    def _lock(self, guild_id: int) -> asyncio.Lock:
        # 💡 参加・退出・再生開始の競合をギルド単位で直列化する
        lock = self._locks.get(guild_id)
        if lock is None:
            lock = self._locks[guild_id] = asyncio.Lock()
        return lock

    def _recording_lock(self, guild_id: int) -> asyncio.Lock:
        # 💡 録音開始・停止・退出時の破棄を直列化する
        lock = self._recording_locks.get(guild_id)
        if lock is None:
            lock = self._recording_locks[guild_id] = asyncio.Lock()
        return lock

    def _voice_client(self, guild_id: int) -> Any:
        for voice_client in self._client.voice_clients:
            guild = getattr(voice_client, "guild", None)
            if guild is not None and int(guild.id) == guild_id:
                return voice_client
        return None

    @staticmethod
    def _guild_id(guild: Any) -> int:
        return int(getattr(guild, "id", 0) or 0)

    def voice_status(self, guild: Any) -> dict[str, Any]:
        guild_id = self._guild_id(guild)
        if not guild_id:
            return {"connected": False, "playing": False,
                    "paused": False, "channel": None,
                    "queue_count": 0, "current": "",
                    "recording": False, "transcribing": False,
                    "listening": False, "streaming": False,
                    "stream": ""}
        state = self._state(guild_id)
        voice_client = self._voice_client(guild_id)
        connected = bool(
            voice_client is not None
            and voice_client.is_connected())
        current = state["current"]
        return {
            "connected": connected,
            "playing": bool(connected and voice_client.is_playing()),
            "paused": bool(connected and voice_client.is_paused()),
            "channel": self._channel_view(voice_client.channel)
            if connected else None,
            "queue_count": len(state["queue"]),
            "current": current["title"] if current else "",
            "recording": state.get("recording") is not None,
            "transcribing": bool(state.get("transcribing")),
            "listening": bool(state.get("listening") and connected),
            "streaming": False,
            "stream": "",
        }

    async def join_voice(self, channel: Any, guild: Any,
                         options: dict[str, Any]) -> None:
        async with self._lock(self._guild_id(guild)):
            await self._join_voice(channel, guild, options)

    async def _join_voice(self, channel: Any, guild: Any,
                          options: dict[str, Any]) -> None:
        # 💡 再生スレッドから戻るため、ループを保持しておく
        self.loop = asyncio.get_running_loop()
        raw_channel = self._unwrap(channel)
        guild_id = self._guild_id(guild)
        state = self._state(guild_id)
        listen = bool(options.get("listen", False))
        voice_client = self._voice_client(guild_id)
        try:
            # 💡 既定は音声を受け取らない。listen のときだけ受ける。
            # 💡 受信対応の有無は、既存接続を切る前に確かめる
            connect_kwargs: dict[str, Any] = {
                "self_deaf": not listen, "reconnect": True}
            if listen:
                # 💡 受信対応クライアントが無いまま参加すると
                # 💡 聞こえない状態になるため、参加前に止める
                try:
                    from discord.ext import voice_recv
                except ImportError:
                    voice_recv = None  # type: ignore[assignment]
                client_cls = getattr(
                    voice_recv, "VoiceRecvClient", None)
                if client_cls is None:
                    raise SabaError(
                        "音声受信に必要な "
                        "discord-ext-voice-recv が入っていません。"
                        "pip install 'sabalang[voice-recv]' で"
                        "入れてください。")
                self._install_dave_shim(voice_recv)
                connect_kwargs["cls"] = client_cls
            if voice_client is not None and voice_client.is_connected():
                if bool(state.get("listening")) == listen:
                    if int(voice_client.channel.id) != int(
                            raw_channel.id):
                        await voice_client.move_to(raw_channel)
                    return
                # 💡 同じVCで受信有無だけ変える場合は、受信対応
                # 💡 クライアントなら入り直さずself_deafだけ切り替える
                # 💡 （再生キューを破棄しないため）
                if (int(voice_client.channel.id)
                        == int(raw_channel.id)
                        and (state.get("recv_client") or not listen)):
                    if state.get("recording") is not None:
                        raise SabaError(
                            "録音中は音声の受け取り有無を変更"
                            "できません。stop_recording してから"
                            "参加し直してください。")
                    await guild.change_voice_state(
                        channel=raw_channel, self_deaf=not listen)
                    state["listening"] = listen
                    return
                # 💡 受信有無の切替は入り直しになる（読み上げ参加から
                # 💡 録音参加へ移る流れ）。録音中だけは止めない。
                # 💡 再生中・待機中の分は入り直しで破棄する
                if state.get("recording") is not None:
                    raise SabaError(
                        "録音中は音声の受け取り有無を変更できません。"
                        "stop_recording してから参加し直して"
                        "ください。")
                current = state["current"]
                state["current"] = None
                for queued in state["queue"]:
                    self._cleanup(queued)
                state["queue"].clear()
                if not voice_client.is_playing():
                    self._cleanup(current)
                state["listening"] = False
                state["recv_client"] = False
                await voice_client.disconnect(force=False)
            await raw_channel.connect(**connect_kwargs)
            state["listening"] = listen
            state["recv_client"] = listen
        except SabaError:
            raise
        except Exception as exc:
            raise self._connect_error(exc) from exc

    async def leave_voice(self, guild: Any,
                          options: dict[str, Any]) -> None:
        guild_id = self._guild_id(guild)
        async with self._lock(guild_id):
            async with self._recording_lock(guild_id):
                await self._leave_voice(guild, options)

    async def _leave_voice(self, guild: Any,
                           options: dict[str, Any]) -> None:
        guild_id = self._guild_id(guild)
        state = self._state(guild_id)
        current = state["current"]
        state["current"] = None
        # 💡 待機中の読み上げ一時ファイルも残さない
        for queued in state["queue"]:
            self._cleanup(queued)
        state["queue"].clear()
        state["listening"] = False
        state["recv_client"] = False
        state["transcribing"] = False
        voice_client = self._voice_client(guild_id)
        # 💡 録音中の退出は破棄扱い。タイマーとsinkを止め、
        # 💡 録音ファイルを残さず、recording_endも出さない
        recording = state.get("recording")
        state["recording"] = None
        if recording is not None:
            timer = recording.get("timer")
            if timer is not None and not timer.done():
                timer.cancel()
            await self._stop_sink(voice_client)
            Path(recording["path"]).unlink(missing_ok=True)
        if voice_client is not None:
            if not voice_client.is_playing():
                self._cleanup(current)
            await voice_client.disconnect(force=False)

    def _resolve_audio(self, source: str) -> Path:
        path = (self._audio_base / source).resolve()
        if not path.is_relative_to(self._audio_base):
            raise SabaError(
                "play のパスはBotフォルダ内の相対パスに"
                "してください。")
        if not path.is_file():
            raise SabaError(
                f"音声ファイル {source} が見つかりません。"
                "Botフォルダからの相対パスを確認してください。")
        return path

    def _require_ffmpeg(self) -> None:
        if shutil.which("ffmpeg") is None:
            raise SabaError(
                "音声再生に必要な ffmpeg が見つかりません。"
                "ffmpeg を入れてから再起動してください。"
                "saba doctor でも確認できます。")

    async def play(self, guild: Any, source: str,
                   options: dict[str, Any]) -> None:
        self._require_ffmpeg()
        path = self._resolve_audio(source)
        await self._enqueue(guild, {
            "kind": "play", "title": source, "path": path,
            "volume": float(options.get("volume", 1)),
            "loop": bool(options.get("loop", False)),
            "cleanup": False})

    async def speak(self, guild: Any, text: str,
                    options: dict[str, Any]) -> None:
        self._require_ffmpeg()
        # 💡 未接続・キュー満杯では合成を走らせない
        guild_id = self._guild_id(guild)
        state = self._state(guild_id)
        voice_client = self._voice_client(guild_id)
        if (voice_client is None
                or not voice_client.is_connected()):
            raise SabaError(
                "まだVCに参加していません。"
                "先に join_voice で参加してください。")
        if len(state["queue"]) >= VOICE_QUEUE_LIMIT:
            raise SabaError(
                f"再生キューがいっぱいです"
                f"（{VOICE_QUEUE_LIMIT}件まで）。")
        # 💡 合成は時間のかかる処理なので別スレッドで行う
        path = await asyncio.to_thread(
            self._tts_engine.synthesize, text,
            options.get("speaker"),
            float(options.get("rate", 1)))
        try:
            await self._enqueue(guild, {
                "kind": "speak", "title": text, "path": path,
                "volume": float(options.get("volume", 1)),
                "loop": False, "cleanup": True})
        except Exception:
            path.unlink(missing_ok=True)
            raise

    async def _enqueue(self, guild: Any,
                       track: dict[str, Any]) -> None:
        self.loop = asyncio.get_running_loop()
        guild_id = self._guild_id(guild)
        async with self._lock(guild_id):
            await self._enqueue_locked(guild_id, track)

    async def _enqueue_locked(self, guild_id: int,
                              track: dict[str, Any]) -> None:
        state = self._state(guild_id)
        voice_client = self._voice_client(guild_id)
        if (voice_client is None
                or not voice_client.is_connected()):
            raise SabaError(
                "まだVCに参加していません。"
                "先に join_voice で参加してください。")
        if len(state["queue"]) >= VOICE_QUEUE_LIMIT:
            raise SabaError(
                f"再生キューがいっぱいです"
                f"（{VOICE_QUEUE_LIMIT}件まで）。")
        if state["current"] is None:
            self._start(guild_id, track)
        else:
            state["queue"].append(track)

    def _start(self, guild_id: int, track: dict[str, Any]) -> None:
        voice_client = self._voice_client(guild_id)
        if voice_client is None or not voice_client.is_connected():
            raise SabaError(
                "まだVCに参加していません。"
                "先に join_voice で参加してください。")
        state = self._state(guild_id)
        state["current"] = track
        try:
            source = self._discord.PCMVolumeTransformer(
                self._discord.FFmpegPCMAudio(str(track["path"])),
                volume=track["volume"])

            loop = self.loop

            def after(error: Exception | None) -> None:
                # 💡 再生スレッドからイベントループへ戻す
                if loop is not None:
                    asyncio.run_coroutine_threadsafe(
                        self._track_finished(guild_id, track, error),
                        loop)

            voice_client.play(source, after=after)
        except Exception:
            # 💡 開始失敗でcurrentが残ってキューが詰まらないようにする
            if state["current"] is track:
                state["current"] = None
            raise

    async def _track_finished(self, guild_id: int,
                              track: dict[str, Any],
                              error: Exception | None) -> None:
        state = self._state(guild_id)
        if state["current"] is not track:
            # 💡 stop / leave で止めた分は終了イベントを出さない
            self._cleanup(track)
            return
        state["current"] = None
        if error is not None:
            await self._report_error(
                "音声再生",
                SabaError("音声の再生中にエラーが発生しました。"
                          "ffmpeg と音声ファイルを確認してください。"))
        if track.get("loop"):
            state["queue"].appendleft(track)
        elif track.get("cleanup"):
            self._cleanup(track)
        # 💡 次の開始に失敗しても、残りのキューを詰まらせない
        while state["queue"] and state["current"] is None:
            next_track = state["queue"].popleft()
            try:
                self._start(guild_id, next_track)
            except Exception as exc:
                await self._report_error(
                    "音声再生",
                    exc if isinstance(exc, SabaError) else SabaError(
                        "音声の再生を開始できませんでした。"
                        "ffmpeg と音声ファイルを確認してください。"))
                self._cleanup(next_track)
        if self.on_track_end is not None:
            guild = self._client.get_guild(guild_id)
            if guild is not None:
                await self.on_track_end(guild, track)

    @staticmethod
    def _cleanup(track: dict[str, Any] | None) -> None:
        if track and track.get("cleanup"):
            Path(track["path"]).unlink(missing_ok=True)

    # 💡 discord.pyには映像送信の入口がないため明示エラーにする
    async def start_video(self, guild: Any, source: str,
                          options: dict[str, Any]) -> None:
        raise SabaError(VIDEO_UNSUPPORTED_ERROR)

    async def stop_video(self, guild: Any,
                         options: dict[str, Any]) -> None:
        raise SabaError(VIDEO_UNSUPPORTED_ERROR)

    async def start_recording(self, guild: Any,
                              options: dict[str, Any]) -> None:
        """告知済みの録音を開始する。

        discord.py 本体には音声受信 sink が無いため、受信に
        対応したクライアント（start_recording を持つもの）が
        入っている場合だけ開始し、無ければ日本語で案内する。
        偽Discordでは常に対象の流れを検証できる。
        """
        guild_id = self._guild_id(guild)
        async with self._recording_lock(guild_id):
            await self._start_recording(guild, options)

    async def _start_recording(self, guild: Any,
                               options: dict[str, Any]) -> None:
        guild_id = self._guild_id(guild)
        state = self._state(guild_id)
        voice_client = self._voice_client(guild_id)
        if voice_client is None or not voice_client.is_connected():
            raise SabaError(
                "まだVCに参加していません。先に join_voice "
                "listen で参加してください。")
        if not state.get("listening"):
            raise SabaError(
                "音声を受け取る参加になっていません。"
                "join_voice listen で参加してください。")
        if state.get("recording") is not None:
            raise SabaError("すでに録音中です。")
        start = getattr(voice_client, "start_recording", None)
        listen = getattr(voice_client, "listen", None)
        sinks = getattr(self._discord, "sinks", None)
        wave_sink = getattr(sinks, "WaveSink", None)
        if wave_sink is None:
            # 💡 discord-ext-voice-recv の WaveSink を探す
            try:
                from discord.ext import voice_recv
            except ImportError:
                voice_recv = None  # type: ignore[assignment]
            wave_sink = getattr(voice_recv, "WaveSink", None)
            if wave_sink is not None and callable(listen):
                start = listen
        if not callable(start) or wave_sink is None:
            raise SabaError(
                "この実行環境では音声受信に対応していません。"
                "pip install 'sabalang[voice-recv]' で"
                "受信対応クライアントを入れてください。"
                "構文と告知の流れは saba test / dry-run の"
                "偽Discordで確認できます。")
        recordings = self._audio_base / "recordings"
        try:
            recordings.mkdir(parents=True, exist_ok=True)
        except OSError as exc:
            raise SabaError(
                "録音の保存先 recordings を作れませんでした。"
                "Botフォルダの書き込み権限を確認してください"
                f"（{exc.strerror or exc}）。") from exc
        # 💡 同じ秒の再開でも前の録音を上書きしない
        stamp = datetime.now(timezone.utc).strftime(
            "%Y%m%d%H%M%S%f")
        path = recordings / (
            f"recording-{guild_id}-{stamp}-"
            f"{secrets.token_hex(4)}.wav")
        sink = wave_sink(str(path))
        started = {**options, "path": path,
                   "channel": self._channel_view(voice_client.channel),
                   "guild": guild, "timer": None}
        state["recording"] = started
        try:
            try:
                outcome = start(sink, self._recording_finished)
            except TypeError:
                # 💡 voice-recv の listen は sink のみ受け取る
                outcome = start(sink)
            if inspect.isawaitable(outcome):
                await outcome
        except Exception:
            state["recording"] = None
            path.unlink(missing_ok=True)
            raise
        max_seconds = int(options.get("max_seconds", 60))
        started["timer"] = asyncio.create_task(
            self._recording_timeout(guild, max_seconds))

    async def _recording_timeout(self, guild: Any,
                                 max_seconds: int) -> None:
        await asyncio.sleep(max_seconds)
        state = self._state(self._guild_id(guild))
        if state.get("recording") is not None:
            try:
                await self.stop_recording(guild, {})
            except SabaError as exc:
                await self._report_error("録音", exc)

    def _recording_finished(self, *args: Any) -> None:
        # 💡 sink 側の完了通知。停止処理は stop_recording が行う
        return None

    @staticmethod
    async def _stop_sink(voice_client: Any) -> None:
        stop = getattr(voice_client, "stop_recording", None)
        if not callable(stop):
            stop = getattr(
                voice_client, "stop_listening", None)
        if callable(stop):
            outcome = stop()
            if inspect.isawaitable(outcome):
                await outcome

    async def stop_recording(self, guild: Any,
                             options: dict[str, Any]) -> Recording:
        guild_id = self._guild_id(guild)
        async with self._recording_lock(guild_id):
            recording, transcript, error = (
                await self._stop_recording(guild, options))
        # 💡 コールバック実行中は録音ロックを保持しない
        # 💡 （ハンドラ側の再入で止まらないため）
        if self.on_recording_end is not None:
            await self.on_recording_end(
                self._unwrap(guild), recording, transcript)
        if error is not None:
            raise error
        return recording

    async def _stop_recording(
            self, guild: Any, options: dict[str, Any]
    ) -> tuple[Recording, Transcript | None, SabaError | None]:
        guild_id = self._guild_id(guild)
        state = self._state(guild_id)
        started = state.get("recording")
        if started is None:
            raise SabaError("録音中ではありません。")
        state["recording"] = None
        timer = started.get("timer")
        # 💡 自動停止タイマー自身が止める場合は自分を取消さない
        if (timer is not None and not timer.done()
                and timer is not asyncio.current_task()):
            timer.cancel()
        voice_client = self._voice_client(guild_id)
        error: SabaError | None = None
        try:
            await self._stop_sink(voice_client)
        except Exception as exc:
            logging.getLogger("sabalang.voice").debug(
                "録音の停止に失敗しました: %s", type(exc).__name__)
            error = SabaError(
                "録音の停止処理でエラーが発生しました。"
                "録音ファイルを確認してください。")
        # 💡 録音後は受信参加のままにせず、通常参加へ戻す
        if (voice_client is not None
                and voice_client.is_connected()):
            try:
                await guild.change_voice_state(
                    channel=voice_client.channel, self_deaf=True)
                state["listening"] = False
            except Exception as exc:
                # 💡 戻せなくても録音結果の処理は続ける
                logging.getLogger("sabalang.voice").debug(
                    "受信参加を戻せませんでした: %s",
                    type(exc).__name__)
        path: Path = started["path"]
        # 💡 sink の書き出し完了を少し待つ
        for _ in range(20):
            if path.is_file() and path.stat().st_size > 0:
                break
            await asyncio.sleep(0.1)
        transcribe = bool(options.get("transcribe")
                          or started.get("transcribe"))
        keep = bool(options.get("keep_recording")
                    or started.get("keep_recording"))
        relative = str(path.relative_to(self._audio_base))
        recording = Recording(
            path=relative,
            size=path.stat().st_size if path.is_file() else 0,
            channel=started.get("channel"), guild=guild,
            transcribed=transcribe, deleted=not keep)
        transcript: Transcript | None = None
        if transcribe:
            if not path.is_file():
                error = error or SabaError(
                    "録音ファイルが見つかりませんでした。")
            else:
                state["transcribing"] = True
                try:
                    transcript = await asyncio.to_thread(
                        SpeechToText.from_env().transcribe, path,
                        str(started.get("language", "") or ""))
                    transcript.channel = recording.channel
                    transcript.guild = guild
                    transcript.recording = recording
                except SabaError as exc:
                    error = error or exc
                finally:
                    state["transcribing"] = False
        if not keep:
            path.unlink(missing_ok=True)
        return recording, transcript, error

    async def pause_playback(self, guild: Any,
                             options: dict[str, Any]) -> None:
        voice_client = self._voice_client(self._guild_id(guild))
        if voice_client is not None and voice_client.is_playing():
            voice_client.pause()

    async def resume_playback(self, guild: Any,
                              options: dict[str, Any]) -> None:
        voice_client = self._voice_client(self._guild_id(guild))
        if voice_client is not None and voice_client.is_paused():
            voice_client.resume()

    async def stop_playback(self, guild: Any,
                            options: dict[str, Any]) -> None:
        guild_id = self._guild_id(guild)
        state = self._state(guild_id)
        current = state["current"]
        state["current"] = None
        # 💡 待機中の読み上げ一時ファイルも残さない
        for queued in state["queue"]:
            self._cleanup(queued)
        state["queue"].clear()
        voice_client = self._voice_client(guild_id)
        if voice_client is not None and (
                voice_client.is_playing()
                or voice_client.is_paused()):
            voice_client.stop()
        else:
            self._cleanup(current)

