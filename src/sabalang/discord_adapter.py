# 📌 実Discord接続
"""discord.py を使う実接続。任意依存として分離する。"""

import asyncio
import inspect
import os
import shutil
import sys
from collections import deque
from datetime import datetime, timedelta, timezone
from pathlib import Path
from types import SimpleNamespace
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .ops import (
    ErrorNotifier,
    disconnect_guidance,
    format_error_notice,
    reconnect_guidance,
)
from .runtime import VOICE_QUEUE_LIMIT, Runtime
from .scheduling import next_run
from .tts import TextToSpeech
from .store import MemoryStore, SqliteStore


# 📌 値の包み直し
class _MemberView:
    """discord.Member / User を SabaLang のプロパティ形へそろえる。"""

    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.name = str(getattr(raw, "name", ""))
        self.display_name = str(getattr(raw, "display_name", self.name))
        self.mention = str(getattr(raw, "mention", f"<@{self.id}>"))
        self.bot = bool(getattr(raw, "bot", False))
        self.roles = [_RoleView(role) for role in getattr(raw, "roles", [])]
        top = getattr(raw, "top_role", None)
        self.top_role = _RoleView(top) if top is not None else None
        joined = getattr(raw, "joined_at", None)
        self.joined_at = joined.isoformat() if joined is not None else ""
        voice = getattr(raw, "voice", None)
        voice_channel = getattr(voice, "channel", None)
        self.voice_channel = (
            _ChannelView(voice_channel) if voice_channel is not None
            else None)


class _RoleView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", ""))
        self.mention = str(getattr(raw, "mention", f"<@&{self.id}>"))
        color = getattr(raw, "color", None)
        self.color = f"#{int(color):06X}" if color is not None else "#000000"
        self.position = int(getattr(raw, "position", 0) or 0)
        self.managed = bool(getattr(raw, "managed", False))
        guild = getattr(raw, "guild", None)
        self.guild = _GuildView(guild) if guild is not None else None


class _ChannelView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", "DM"))
        self.mention = str(getattr(raw, "mention", f"<#{self.id}>"))
        self.type = str(getattr(raw, "type", "text"))
        self.topic = str(getattr(raw, "topic", "") or "")
        self.voice = self.type in {"voice", "stage_voice"}
        guild = getattr(raw, "guild", None)
        self.guild = _GuildView(guild) if guild is not None else None


class _GuildView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "")) if raw is not None else ""
        self.name = str(getattr(raw, "name", "")) if raw is not None else ""
        self.member_count = (
            int(getattr(raw, "member_count", 0) or 0) if raw is not None else 0
        )
        owner = getattr(raw, "owner", None) if raw is not None else None
        self.owner = _MemberView(owner) if owner is not None else None
        self.role_count = len(getattr(raw, "roles", []) or []) if raw else 0
        self.channel_count = (
            len(getattr(raw, "channels", []) or []) if raw else 0)


class _MessageView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.content = str(getattr(raw, "content", ""))
        self.author = _MemberView(raw.author)
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))
        self.pinned = bool(getattr(raw, "pinned", False))
        self.jump_url = str(getattr(raw, "jump_url", ""))


class _InteractionView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.member = _MemberView(raw.user)
        self.author = self.member
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))


class _ReactionView:
    def __init__(self, raw: Any, member: Any = None) -> None:
        self.raw = raw
        self.emoji = str(getattr(raw, "emoji", ""))
        self.count = int(getattr(raw, "count", 0) or 0)
        message = getattr(raw, "message", None)
        self.message = _MessageView(message) if message is not None else None
        self.member = _MemberView(member) if member is not None else None
        self.channel = self.message.channel if self.message else None
        self.guild = self.message.guild if self.message else None


class _VoiceStateView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        channel = getattr(raw, "channel", None)
        self.channel = _ChannelView(channel) if channel is not None else None
        self.self_mute = bool(getattr(raw, "self_mute", False))
        self.self_deaf = bool(getattr(raw, "self_deaf", False))
        self.mute = bool(getattr(raw, "mute", False))
        self.deaf = bool(getattr(raw, "deaf", False))
        self.streaming = bool(getattr(raw, "self_stream", False))
        self.video = bool(getattr(raw, "self_video", False))


class _ComponentView:
    def __init__(self, component_id: str) -> None:
        self.id = component_id


class _BotInfo:
    def __init__(self, name: str) -> None:
        self.name = name


def _unwrap(value: Any) -> Any:
    return getattr(value, "raw", value)


def run_bot(program: ast.Program, token: str,
            store_path: str | None = None) -> None:
    """実Discordへ接続して Bot を動かす。"""
    try:
        import discord
        from discord import app_commands
    except ImportError as exc:
        raise SabaError(
            "discord.py が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。"
        ) from exc

    assert program.bot is not None
    bot_decl = program.bot

    # 💡 store は SQLite へ永続化する。場所は環境変数でも変えられる
    if program.stores:
        resolved_store_path = (
            store_path or os.environ.get("SABA_STORE_PATH")
            or "sabalang-store.db")
        store_backend: Any = SqliteStore(resolved_store_path)
    else:
        store_backend = MemoryStore()

    intents = discord.Intents.none()
    for name in bot_decl.intents:
        if hasattr(intents, name):
            setattr(intents, name, True)

    class SabaClient(discord.Client):
        def __init__(self) -> None:
            super().__init__(intents=intents)
            self.tree = app_commands.CommandTree(self)

        async def setup_hook(self) -> None:
            await self.tree.sync()

    client = SabaClient()
    bot_info = _BotInfo(bot_decl.name)
    # 💡 エラー通知先は環境変数だけ。同じ通知は60秒に1回まで
    notifier = ErrorNotifier.from_env()
    _ready_count = 0

    async def notify_text(key: str, text: str) -> None:
        if not notifier.should_notify(key):
            return
        channel = client.get_channel(int(notifier.channel_id))
        if channel is None:
            try:
                channel = await client.fetch_channel(
                    int(notifier.channel_id))
            except Exception:
                print("エラー通知先チャンネルへ送れませんでした。"
                      "SABA_ERROR_CHANNEL_ID と、Botの閲覧・送信"
                      "権限を確認してください。", file=sys.stderr)
                return
        try:
            await channel.send(
                text[:1900],
                allowed_mentions=discord.AllowedMentions.none())
        except Exception:
            print("エラー通知先チャンネルへ送れませんでした。"
                  "Botの送信権限を確認してください。", file=sys.stderr)

    async def report_error(label: str, exc: BaseException) -> None:
        text = (exc.format() if isinstance(exc, SabaError)
                else f"{type(exc).__name__}: {exc}")
        print(f"エラー（{label}）: {text}", file=sys.stderr)
        await notify_text(f"{label}:{text}",
                          format_error_notice(label, text))

    # 📌 画面部品の変換
    def build_embed(data: dict[str, Any]) -> Any:
        embed = discord.Embed(
            title=data.get("title") or None,
            description=data.get("description") or None,
            color=data.get("color"),
            url=data.get("url") or None,
        )
        if data.get("footer"):
            embed.set_footer(text=data["footer"])
        if data.get("author"):
            embed.set_author(name=data["author"])
        if data.get("thumbnail"):
            embed.set_thumbnail(url=data["thumbnail"])
        if data.get("image"):
            embed.set_image(url=data["image"])
        for field_data in data.get("fields", []):
            embed.add_field(name=field_data["name"],
                            value=field_data["value"],
                            inline=field_data.get("inline", False))
        return embed

    def payload_kwargs(payload: dict[str, Any]) -> dict[str, Any]:
        kwargs: dict[str, Any] = {
            "allowed_mentions": discord.AllowedMentions.none()}
        if payload.get("content"):
            kwargs["content"] = payload["content"]
        embeds = [build_embed(e) for e in payload.get("embeds", [])]
        if embeds:
            kwargs["embeds"] = embeds
        return kwargs

    async def dispatch_component(event: str, target_id: str,
                                 interaction: Any,
                                 extra: dict[str, Any] | None = None,
                                 view: Any = None) -> None:
        handler = next((h for h in program.handlers
                        if h.event == event and h.target_id == target_id), None)
        if handler is None:
            if not interaction.response.is_done():
                await interaction.response.send_message(
                    "この部品は期限切れか、もう使えません。",
                    ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
            return
        view_info = _InteractionView(interaction)
        raw_message = getattr(interaction, "message", None)
        context: dict[str, Any] = {
            "interaction": view_info, "member": view_info.member,
            "author": view_info.member, "channel": view_info.channel,
            "guild": view_info.guild, "bot": bot_info,
            "message": _MessageView(raw_message) if raw_message else None,
            "component": _ComponentView(target_id),
        }
        context.update(extra or {})
        runtime = Runtime(
            program, InteractionAdapter(interaction, view), context, event,
            store=store_backend)
        try:
            await runtime.run_body(handler.body)
        except Exception as exc:  # 💡 利用者には詳細を出さない
            await report_error(f"on {event} {target_id}", exc)
            adapter = InteractionAdapter(interaction, view)
            await adapter.reply(
                {"content": "エラーが発生しました。", "embeds": [],
                 "components": []}, ephemeral=True)

    class SabaView(discord.ui.View):
        def __init__(self, payload: dict[str, Any],
                     owner_id: int | None = None) -> None:
            components = payload.get("components", [])
            persistent = any(c.get("persistent") for c in components)
            timeout = None if persistent else (
                payload.get("timeout") if payload.get("timeout") is not None
                else 180.0)
            super().__init__(timeout=timeout)
            self.payload = payload
            self.owner_id = owner_id
            self.owner_only = bool(payload.get("owner_only"))
            self.message: Any = None
            self.page_index = int(payload.get("page_index", 0))
            for component in components:
                self.add_item(self._make_item(component))

        async def interaction_check(self, interaction: Any) -> bool:
            if (self.owner_only and self.owner_id is not None
                    and interaction.user.id != self.owner_id):
                await interaction.response.send_message(
                    "この操作は実行した人だけが使えます。",
                    ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
                return False
            return True

        async def on_timeout(self) -> None:
            for item in self.children:
                item.disabled = True
            if self.message is not None:
                try:
                    await self.message.edit(view=self)
                except Exception:
                    pass

        def _make_item(self, component: dict[str, Any]) -> Any:
            if component["kind"] == "select":
                return self._make_select(component)
            return self._make_button(component)

        def _make_button(self, component: dict[str, Any]) -> Any:
            style_map = {
                "primary": discord.ButtonStyle.primary,
                "secondary": discord.ButtonStyle.secondary,
                "success": discord.ButtonStyle.success,
                "danger": discord.ButtonStyle.danger,
                "link": discord.ButtonStyle.link,
            }
            button = discord.ui.Button(
                label=component.get("label") or None,
                style=style_map.get(component.get("style"),
                                    discord.ButtonStyle.primary),
                url=component.get("url"),
                emoji=component.get("emoji"),
                disabled=bool(component.get("disabled")),
                custom_id=None if component.get("style") == "link"
                else f"sabalang:{component['id']}",
            )
            if component.get("style") != "link":
                async def callback(interaction: Any,
                                   cid: str = component["id"]) -> None:
                    if cid in {"page_prev", "page_next", "page_info"}:
                        await self._turn_page(interaction, cid)
                    else:
                        await dispatch_component(
                            "button", cid, interaction, view=self)
                button.callback = callback
            return button

        def _make_select(self, component: dict[str, Any]) -> Any:
            options = [
                discord.SelectOption(
                    label=option["label"], value=option["value"],
                    description=option.get("description"),
                    emoji=option.get("emoji"))
                for option in component.get("options", [])]
            select = discord.ui.Select(
                placeholder=component.get("placeholder"),
                options=options,
                min_values=int(component.get("min_values", 1)),
                max_values=int(component.get("max_values", 1)),
                disabled=bool(component.get("disabled")),
                custom_id=f"sabalang:{component['id']}",
            )

            async def callback(interaction: Any,
                               cid: str = component["id"],
                               item: Any = select) -> None:
                values = list(item.values)
                await dispatch_component(
                    "select", cid, interaction,
                    {"selected": values[0] if values else "",
                     "selected_count": len(values)}, view=self)

            select.callback = callback
            return select

        async def _turn_page(self, interaction: Any, cid: str) -> None:
            pages = self.payload.get("pages") or []
            if not pages:
                await interaction.response.send_message(
                    "ページがありません。", ephemeral=True)
                return
            if cid == "page_prev":
                self.page_index = max(0, self.page_index - 1)
            elif cid == "page_next":
                self.page_index = min(len(pages) - 1, self.page_index + 1)
            page = pages[self.page_index]
            new_payload = dict(self.payload)
            new_payload["content"] = page["content"]
            new_payload["embeds"] = page["embeds"]
            new_payload["page_index"] = self.page_index
            new_payload["components"] = Runtime._page_components(
                self.page_index, len(pages))
            new_view = SabaView(new_payload, self.owner_id)
            new_view.message = interaction.message
            kwargs = payload_kwargs(new_payload)
            kwargs.setdefault("content", None)
            if not new_payload.get("embeds"):
                kwargs["embeds"] = []
            await interaction.response.edit_message(view=new_view, **kwargs)

    def make_view(payload: dict[str, Any],
                  owner_id: int | None = None) -> Any:
        if not payload.get("components"):
            return None
        return SabaView(payload, owner_id)

    def build_modal(data: dict[str, Any]) -> Any:
        class SabaModal(discord.ui.Modal):
            def __init__(self) -> None:
                super().__init__(title=data["title"],
                                 custom_id=f"sabalang:{data['id']}",
                                 timeout=900)
                self.inputs: dict[str, Any] = {}
                for field_data in data["fields"]:
                    text_input = discord.ui.TextInput(
                        label=field_data["label"],
                        style=discord.TextStyle.paragraph
                        if field_data["style"] == "paragraph"
                        else discord.TextStyle.short,
                        required=field_data["required"],
                        placeholder=field_data.get("placeholder") or None,
                        default=field_data.get("default") or None,
                        min_length=field_data.get("min_length"),
                        max_length=field_data.get("max_length"),
                        custom_id=field_data["name"],
                    )
                    self.inputs[field_data["name"]] = text_input
                    self.add_item(text_input)

            async def on_submit(self, interaction: Any) -> None:
                values = {name: str(item.value)
                          for name, item in self.inputs.items()}
                await dispatch_component(
                    "modal", data["id"], interaction, values)

        return SabaModal()


    # 📌 音声接続と再生キュー（サーバーごと）
    tts_engine = TextToSpeech.from_env()
    _audio_base_text = os.environ.get("SABA_AUDIO_DIR", "").strip()
    if _audio_base_text:
        audio_base = Path(_audio_base_text).expanduser().resolve()
    elif program.filename:
        audio_base = Path(program.filename).resolve().parent
    else:
        audio_base = Path.cwd().resolve()

    class VoiceManager:
        """VC参加・退出と、再生・読み上げのキューを管理する。"""

        def __init__(self) -> None:
            self.states: dict[int, dict[str, Any]] = {}
            self.on_track_end: Any = None
            self.loop: Any = None

        def _state(self, guild_id: int) -> dict[str, Any]:
            state = self.states.get(guild_id)
            if state is None:
                state = {"queue": deque(), "current": None}
                self.states[guild_id] = state
            return state

        def _voice_client(self, guild_id: int) -> Any:
            for voice_client in client.voice_clients:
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
                        "queue_count": 0, "current": ""}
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
                "channel": _ChannelView(voice_client.channel)
                if connected else None,
                "queue_count": len(state["queue"]),
                "current": current["title"] if current else "",
            }

        async def join_voice(self, channel: Any, guild: Any,
                             options: dict[str, Any]) -> None:
            # 💡 再生スレッドから戻るため、ループを保持しておく
            self.loop = asyncio.get_running_loop()
            raw_channel = _unwrap(channel)
            guild_id = self._guild_id(guild)
            voice_client = self._voice_client(guild_id)
            try:
                if voice_client is not None and voice_client.is_connected():
                    if int(voice_client.channel.id) != int(raw_channel.id):
                        await voice_client.move_to(raw_channel)
                    return
                # 💡 音声を受け取らない安全側既定値
                await raw_channel.connect(self_deaf=True, reconnect=True)
            except RuntimeError as exc:
                raise SabaError(
                    "音声接続に必要な PyNaCl が入っていません。"
                    "pip install 'sabalang[discord]' で入れてください。"
                    ) from exc
            except Exception as exc:
                raise SabaError(
                    "ボイスチャンネルへ参加できませんでした。"
                    "Botの接続権限と、チャンネルの定員を確認して"
                    "ください。") from exc

        async def leave_voice(self, guild: Any,
                              options: dict[str, Any]) -> None:
            guild_id = self._guild_id(guild)
            state = self._state(guild_id)
            current = state["current"]
            state["current"] = None
            state["queue"].clear()
            voice_client = self._voice_client(guild_id)
            if voice_client is not None:
                if not voice_client.is_playing():
                    self._cleanup(current)
                await voice_client.disconnect(force=False)

        def _resolve_audio(self, source: str) -> Path:
            path = (audio_base / source).resolve()
            if not path.is_relative_to(audio_base):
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
            # 💡 合成は時間のかかる処理なので別スレッドで行う
            path = await asyncio.to_thread(
                tts_engine.synthesize, text,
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
            state = self._state(guild_id)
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
            source = discord.PCMVolumeTransformer(
                discord.FFmpegPCMAudio(str(track["path"])),
                volume=track["volume"])

            loop = self.loop

            def after(error: Exception | None) -> None:
                # 💡 再生スレッドからイベントループへ戻す
                if loop is not None:
                    asyncio.run_coroutine_threadsafe(
                        self._track_finished(guild_id, track, error),
                        loop)

            voice_client.play(source, after=after)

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
                await report_error(
                    "音声再生",
                    SabaError("音声の再生中にエラーが発生しました。"
                              "ffmpeg と音声ファイルを確認してください。"))
            if track.get("loop"):
                state["queue"].appendleft(track)
            elif track.get("cleanup"):
                self._cleanup(track)
            if state["queue"]:
                next_track = state["queue"].popleft()
                try:
                    self._start(guild_id, next_track)
                except SabaError as exc:
                    await report_error("音声再生", exc)
                    self._cleanup(next_track)
            if self.on_track_end is not None:
                guild = client.get_guild(guild_id)
                if guild is not None:
                    await self.on_track_end(guild, track)

        @staticmethod
        def _cleanup(track: dict[str, Any] | None) -> None:
            if track and track.get("cleanup"):
                Path(track["path"]).unlink(missing_ok=True)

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
            state["queue"].clear()
            voice_client = self._voice_client(guild_id)
            if voice_client is not None and (
                    voice_client.is_playing()
                    or voice_client.is_paused()):
                voice_client.stop()
            else:
                self._cleanup(current)

    voice_manager = VoiceManager()

    # 📌 サーバー管理操作（実Discord）
    class ModerationMixin:
        def _guild_raw(self) -> Any:
            return None

        @staticmethod
        def _reason(options: dict[str, Any]) -> str | None:
            return str(options.get("reason") or "") or None

        async def kick(self, member: Any, options: dict[str, Any]) -> None:
            await _unwrap(member).kick(reason=self._reason(options))

        async def ban(self, member: Any, options: dict[str, Any]) -> None:
            guild = self._guild_raw()
            await guild.ban(
                _unwrap(member), reason=self._reason(options),
                delete_message_days=int(options.get("delete_days", 0)))

        async def unban(self, user: Any, options: dict[str, Any]) -> None:
            await self._guild_raw().unban(
                _unwrap(user), reason=self._reason(options))

        async def timeout(self, member: Any,
                          options: dict[str, Any]) -> None:
            await _unwrap(member).timeout(
                timedelta(minutes=float(options["duration_minutes"])),
                reason=self._reason(options))

        async def remove_timeout(self, member: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(member).timeout(
                None, reason=self._reason(options))

        async def add_role(self, member: Any, role: Any,
                           options: dict[str, Any]) -> None:
            await _unwrap(member).add_roles(
                _unwrap(role), reason=self._reason(options))

        async def remove_role(self, member: Any, role: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(member).remove_roles(
                _unwrap(role), reason=self._reason(options))

        async def delete_role(self, role: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(role).delete(reason=self._reason(options))

        async def delete_channel(self, channel: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(channel).delete(reason=self._reason(options))

        async def rename_channel(self, channel: Any, name: str,
                                 options: dict[str, Any]) -> None:
            await _unwrap(channel).edit(
                name=name, reason=self._reason(options))

        async def set_topic(self, channel: Any, topic: str,
                            options: dict[str, Any]) -> None:
            await _unwrap(channel).edit(
                topic=topic, reason=self._reason(options))

        async def pin(self, message: Any, options: dict[str, Any]) -> None:
            await _unwrap(message).pin(reason=self._reason(options))

        async def unpin(self, message: Any,
                        options: dict[str, Any]) -> None:
            await _unwrap(message).unpin(reason=self._reason(options))

        async def delete_message(self, message: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(message).delete()

        async def add_reaction(self, message: Any, emoji: str,
                               options: dict[str, Any]) -> None:
            await _unwrap(message).add_reaction(emoji)

        async def remove_reaction(self, message: Any, emoji: str,
                                  options: dict[str, Any]) -> None:
            await _unwrap(message).remove_reaction(emoji, client.user)

        async def clear_reactions(self, message: Any,
                                  options: dict[str, Any]) -> None:
            await _unwrap(message).clear_reactions()

        async def send_dm(self, member: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = make_view(payload)
            sent = await _unwrap(member).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def create_role(self, guild: Any, name: str,
                              color: str) -> Any:
            kwargs: dict[str, Any] = {"name": name}
            if color:
                kwargs["color"] = discord.Color(int(color.lstrip("#"), 16))
            created = await _unwrap(guild).create_role(**kwargs)
            return _RoleView(created)

        async def create_channel(self, guild: Any, name: str,
                                 channel_type: str) -> Any:
            raw_guild = _unwrap(guild)
            if channel_type == "voice":
                created = await raw_guild.create_voice_channel(name)
            elif channel_type == "category":
                created = await raw_guild.create_category(name)
            else:
                created = await raw_guild.create_text_channel(name)
            return _ChannelView(created)

        # 📌 音声操作（共有マネージャへ委ねる）
        def voice_status(self, guild: Any) -> dict[str, Any]:
            return voice_manager.voice_status(guild)

        async def join_voice(self, channel: Any, guild: Any,
                             options: dict[str, Any]) -> None:
            await voice_manager.join_voice(channel, guild, options)

        async def leave_voice(self, guild: Any,
                              options: dict[str, Any]) -> None:
            await voice_manager.leave_voice(guild, options)

        async def play(self, guild: Any, source: str,
                       options: dict[str, Any]) -> None:
            await voice_manager.play(guild, source, options)

        async def speak(self, guild: Any, text: str,
                        options: dict[str, Any]) -> None:
            await voice_manager.speak(guild, text, options)

        async def pause_playback(self, guild: Any,
                                 options: dict[str, Any]) -> None:
            await voice_manager.pause_playback(guild, options)

        async def resume_playback(self, guild: Any,
                                  options: dict[str, Any]) -> None:
            await voice_manager.resume_playback(guild, options)

        async def stop_playback(self, guild: Any,
                                options: dict[str, Any]) -> None:
            await voice_manager.stop_playback(guild, options)

        def find_channel(self, guild: Any, name: str) -> Any:
            found = discord.utils.get(
                _unwrap(guild).channels, name=name)
            return _ChannelView(found) if found is not None else None

        def find_role(self, guild: Any, name: str) -> Any:
            found = discord.utils.get(_unwrap(guild).roles, name=name)
            return _RoleView(found) if found is not None else None

        def find_member(self, guild: Any, member_id: str) -> Any:
            try:
                found = _unwrap(guild).get_member(int(member_id))
            except (TypeError, ValueError):
                return None
            return _MemberView(found) if found is not None else None

    # 📌 送信アダプタ
    class MessageAdapter(ModerationMixin):
        def __init__(self, message: Any) -> None:
            self.message = message

        def _guild_raw(self) -> Any:
            return getattr(self.message, "guild", None)

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.message.author.id)
            sent = await self.message.reply(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.message.author.id)
            sent = await _unwrap(channel).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def show_modal(self, modal: dict[str, Any]) -> None:
            print("モーダルはコマンドかボタンから開いてください。")

        def log(self, text: str) -> None:
            print(text)

    class InteractionAdapter(ModerationMixin):
        def __init__(self, interaction: Any, view: Any = None) -> None:
            self.interaction = interaction
            self.view = view

        def _guild_raw(self) -> Any:
            return getattr(self.interaction, "guild", None)

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.interaction.user.id)
            if self.interaction.response.is_done():
                sent = await self.interaction.followup.send(
                    ephemeral=ephemeral, view=view,
                    wait=True, **payload_kwargs(payload))
            else:
                await self.interaction.response.send_message(
                    ephemeral=ephemeral, view=view,
                    **payload_kwargs(payload))
                sent = await self.interaction.original_response()
            if view is not None:
                view.message = sent

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.interaction.user.id)
            sent = await _unwrap(channel).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        async def update(self, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.interaction.user.id)
            kwargs = payload_kwargs(payload)
            kwargs.setdefault("content", None)
            if not payload.get("embeds"):
                kwargs["embeds"] = []
            if self.interaction.response.is_done():
                message = getattr(self.interaction, "message", None)
                if message is not None:
                    await message.edit(view=view, **kwargs)
            else:
                await self.interaction.response.edit_message(
                    view=view, **kwargs)
            if view is not None:
                view.message = getattr(self.interaction, "message", None)

        async def show_modal(self, modal: dict[str, Any]) -> None:
            await self.interaction.response.send_modal(build_modal(modal))

        async def disable_components(self) -> None:
            if self.view is None:
                return
            for item in self.view.children:
                item.disabled = True
            message = getattr(self.interaction, "message", None)
            if message is not None:
                await message.edit(view=self.view)

        def log(self, text: str) -> None:
            print(text)

    class LogAdapter(ModerationMixin):
        def __init__(self, guild: Any = None,
                     message: Any = None) -> None:
            self.guild = guild
            self.message = message

        def _guild_raw(self) -> Any:
            if self.guild is not None:
                return _unwrap(self.guild)
            if self.message is not None:
                return getattr(self.message, "guild", None)
            return None

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if self.message is not None:
                if isinstance(payload, str):
                    payload = {"content": payload, "embeds": [],
                               "components": []}
                view = make_view(payload)
                sent = await self.message.reply(
                    view=view, **payload_kwargs(payload))
                if view is not None:
                    view.message = sent
                return
            print(payload.get("content", "") if isinstance(payload, dict)
                  else payload)

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload)
            sent = await _unwrap(channel).send(
                view=view, **payload_kwargs(payload))
            if view is not None:
                view.message = sent

        def log(self, text: str) -> None:
            print(text)

    # 📌 イベント
    _persistent_registered = False

    async def register_persistent() -> None:
        nonlocal _persistent_registered
        if _persistent_registered:
            return
        _persistent_registered = True
        bodies = [h.body for h in program.handlers]
        bodies.extend(c.body for c in program.commands)
        stack: list[Any] = [stmt for body in bodies for stmt in body]
        components: list[dict[str, Any]] = []
        seen: set[str] = set()
        # 💡 永続部品は固定ラベルだけなので、文脈なしで組み立てられる
        helper = Runtime(program, LogAdapter(), {}, "ready")
        while stack:
            node = stack.pop()
            payload_decl = getattr(node, "payload", None)
            if payload_decl is not None:
                for button in payload_decl.buttons:
                    if button.persistent and button.id not in seen:
                        seen.add(button.id)
                        components.append(await helper._button(button))
                for select in payload_decl.selects:
                    if select.persistent and select.id not in seen:
                        seen.add(select.id)
                        components.append(await helper._select(select))
            for attr in ("then_body", "else_body"):
                stack.extend(getattr(node, attr, []) or [])
        if components:
            client.add_view(SabaView({
                "content": "", "embeds": [], "components": components,
                "timeout": None, "owner_only": False, "pages": []}))

    # 📌 定時実行
    _schedules_started = False

    async def run_schedule_once(decl: ast.ScheduleDecl) -> None:
        if decl.per_guild:
            guilds = list(client.guilds)
            if not guilds:
                print(f"schedule {decl.name}: 参加中のサーバーが"
                      "ありません。")
                return
            for guild in guilds:
                if not _bot_has_permissions(guild, decl.permissions):
                    print(f"schedule {decl.name}: Botに必要な権限が"
                          "ありません。")
                    continue
                runtime = Runtime(
                    program, LogAdapter(guild=guild),
                    {"guild": _GuildView(guild), "bot": bot_info},
                    "schedule", store=store_backend)
                try:
                    await runtime.run_body(decl.body)
                except SabaError as exc:
                    await report_error(f"schedule {decl.name}", exc)
        else:
            runtime = Runtime(
                program, LogAdapter(), {"bot": bot_info},
                "schedule_global", store=store_backend)
            try:
                await runtime.run_body(decl.body)
            except SabaError as exc:
                await report_error(f"schedule {decl.name}", exc)

    async def schedule_loop(decl: ast.ScheduleDecl) -> None:
        # 💡 取りこぼした分は再実行せず、次回から数える
        while True:
            now = datetime.now(timezone.utc)
            delay = (next_run(now, decl) - now).total_seconds()
            await asyncio.sleep(max(delay, 0.0))
            try:
                await run_schedule_once(decl)
            except Exception as exc:  # 💡 落ちても次回は続ける
                await report_error(f"schedule {decl.name}", exc)

    def start_schedules() -> None:
        nonlocal _schedules_started
        if _schedules_started:
            return
        _schedules_started = True
        for decl in program.schedules:
            asyncio.create_task(schedule_loop(decl))

    async def _dispatch_playback_end(guild: Any,
                                     track: dict[str, Any]) -> None:
        await dispatch_event(
            "playback_end",
            {"guild": _GuildView(guild),
             "track": SimpleNamespace(title=track["title"],
                                      kind=track["kind"])},
            LogAdapter(guild=guild), guild)

    voice_manager.on_track_end = _dispatch_playback_end

    @client.event
    async def on_ready() -> None:
        nonlocal _ready_count
        _ready_count += 1
        if _ready_count > 1:
            guidance = reconnect_guidance(_ready_count - 1)
            print(guidance, file=sys.stderr)
            await notify_text(f"reconnect:{_ready_count}",
                              f"ℹ️ {guidance}")
        await register_persistent()
        start_schedules()
        for handler in program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                program, LogAdapter(), {"bot": bot_info}, "ready",
                store=store_backend)
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                await report_error(f"on ready", exc)

    @client.event
    async def on_disconnect() -> None:
        print(disconnect_guidance(), file=sys.stderr)

    @client.event
    async def on_resumed() -> None:
        print("Discordとの接続が再開しました。", file=sys.stderr)

    @client.event
    async def on_message(message: Any) -> None:
        # 💡 Bot自身のメッセージは既定で処理しない
        if client.user is not None and message.author.id == client.user.id:
            return
        view = _MessageView(message)
        context = {
            "message": view,
            "author": view.author,
            "member": view.author,
            "channel": view.channel,
            "guild": view.guild,
            "bot": bot_info,
        }
        for handler in program.handlers:
            if handler.event != "message":
                continue
            runtime = Runtime(program, MessageAdapter(message), context,
                              "message", store=store_backend)
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                await report_error(f"on message", exc)

    # 📌 追加イベント
    def _bot_has_permissions(guild: Any, permissions: list[str]) -> bool:
        if not permissions or guild is None:
            return True
        me = getattr(guild, "me", None)
        perms = getattr(me, "guild_permissions", None)
        if perms is None:
            return True
        if getattr(perms, "administrator", False):
            return True
        return all(bool(getattr(perms, name, False))
                   for name in permissions)

    async def dispatch_event(event: str, context: dict[str, Any],
                             adapter: Any, guild: Any = None) -> None:
        context.setdefault("bot", bot_info)
        for handler in program.handlers:
            if handler.event != event:
                continue
            if not _bot_has_permissions(guild, handler.permissions):
                print(
                    f"on {event}: Botに必要な権限がありません。"
                    "Botの権限とロール順位を確認してください。")
                continue
            runtime = Runtime(program, adapter, context, event,
                              store=store_backend)
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                await report_error(f"on {event}", exc)

    @client.event
    async def on_member_join(member: Any) -> None:
        view = _MemberView(member)
        guild_view = _GuildView(member.guild)
        await dispatch_event(
            "member_join",
            {"member": view, "guild": guild_view},
            LogAdapter(guild=member.guild), member.guild)

    @client.event
    async def on_member_remove(member: Any) -> None:
        view = _MemberView(member)
        guild_view = _GuildView(member.guild)
        await dispatch_event(
            "member_leave",
            {"member": view, "guild": guild_view},
            LogAdapter(guild=member.guild), member.guild)

    @client.event
    async def on_member_update(before: Any, after: Any) -> None:
        await dispatch_event(
            "member_update",
            {"member": _MemberView(after), "before": _MemberView(before),
             "after": _MemberView(after),
             "guild": _GuildView(after.guild)},
            LogAdapter(guild=after.guild), after.guild)

    @client.event
    async def on_message_edit(before: Any, after: Any) -> None:
        if client.user is not None and after.author.id == client.user.id:
            return
        view = _MessageView(after)
        await dispatch_event(
            "message_edit",
            {"message": view, "before": _MessageView(before),
             "after": view, "author": view.author, "member": view.author,
             "channel": view.channel, "guild": view.guild},
            MessageAdapter(after), getattr(after, "guild", None))

    @client.event
    async def on_message_delete(message: Any) -> None:
        view = _MessageView(message)
        await dispatch_event(
            "message_delete",
            {"message": view, "author": view.author, "member": view.author,
             "channel": view.channel, "guild": view.guild},
            LogAdapter(guild=getattr(message, "guild", None),
                       message=message),
            getattr(message, "guild", None))

    @client.event
    async def on_reaction_add(reaction: Any, user: Any) -> None:
        if client.user is not None and user.id == client.user.id:
            return
        view = _ReactionView(reaction, user)
        await dispatch_event(
            "reaction_add",
            {"reaction": view, "message": view.message,
             "member": view.member, "author": view.member,
             "channel": view.channel, "guild": view.guild},
            LogAdapter(guild=getattr(reaction.message, "guild", None),
                       message=reaction.message),
            getattr(reaction.message, "guild", None))

    @client.event
    async def on_reaction_remove(reaction: Any, user: Any) -> None:
        view = _ReactionView(reaction, user)
        await dispatch_event(
            "reaction_remove",
            {"reaction": view, "message": view.message,
             "member": view.member, "author": view.member,
             "channel": view.channel, "guild": view.guild},
            LogAdapter(guild=getattr(reaction.message, "guild", None),
                       message=reaction.message),
            getattr(reaction.message, "guild", None))

    @client.event
    async def on_voice_state_update(member: Any, before: Any,
                                    after: Any) -> None:
        after_view = _VoiceStateView(after)
        await dispatch_event(
            "voice_state",
            {"member": _MemberView(member),
             "before": _VoiceStateView(before), "after": after_view,
             "channel": after_view.channel,
             "guild": _GuildView(member.guild)},
            LogAdapter(guild=member.guild), member.guild)

    @client.event
    async def on_guild_channel_create(channel: Any) -> None:
        await dispatch_event(
            "channel_create",
            {"channel": _ChannelView(channel),
             "guild": _GuildView(channel.guild)},
            LogAdapter(guild=channel.guild), channel.guild)

    @client.event
    async def on_guild_channel_delete(channel: Any) -> None:
        await dispatch_event(
            "channel_delete",
            {"channel": _ChannelView(channel),
             "guild": _GuildView(channel.guild)},
            LogAdapter(guild=channel.guild), channel.guild)

    @client.event
    async def on_guild_channel_update(before: Any, after: Any) -> None:
        await dispatch_event(
            "channel_update",
            {"channel": _ChannelView(after),
             "before": _ChannelView(before),
             "after": _ChannelView(after),
             "guild": _GuildView(after.guild)},
            LogAdapter(guild=after.guild), after.guild)

    @client.event
    async def on_guild_role_create(role: Any) -> None:
        await dispatch_event(
            "role_create",
            {"role": _RoleView(role), "guild": _GuildView(role.guild)},
            LogAdapter(guild=role.guild), role.guild)

    @client.event
    async def on_guild_role_delete(role: Any) -> None:
        await dispatch_event(
            "role_delete",
            {"role": _RoleView(role), "guild": _GuildView(role.guild)},
            LogAdapter(guild=role.guild), role.guild)

    @client.event
    async def on_guild_role_update(before: Any, after: Any) -> None:
        await dispatch_event(
            "role_update",
            {"role": _RoleView(after), "before": _RoleView(before),
             "after": _RoleView(after), "guild": _GuildView(after.guild)},
            LogAdapter(guild=after.guild), after.guild)

    @client.event
    async def on_guild_join(guild: Any) -> None:
        await dispatch_event(
            "guild_join", {"guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_guild_remove(guild: Any) -> None:
        await dispatch_event(
            "guild_leave", {"guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    # 📌 スラッシュコマンド登録
    type_map = {
        "string": str,
        "number": float,
        "boolean": bool,
        "member": discord.Member,
        "channel": discord.TextChannel,
        "voice_channel": discord.VoiceChannel,
        "role": discord.Role,
        "user": discord.User,
    }

    def make_callback(command: ast.Command) -> Any:
        async def callback(interaction: Any, **kwargs: Any) -> None:
            view = _InteractionView(interaction)
            context: dict[str, Any] = {
                "interaction": view,
                "member": view.member,
                "author": view.member,
                "channel": view.channel,
                "guild": view.guild,
                "bot": bot_info,
            }
            for option in command.options:
                value = kwargs.get(option.name)
                if value is None and option.has_default:
                    value = option.default
                if option.type_name == "member" and value is not None:
                    value = _MemberView(value)
                elif option.type_name in {
                        "channel", "voice_channel"} and value is not None:
                    value = _ChannelView(value)
                elif option.type_name == "role" and value is not None:
                    value = _RoleView(value)
                elif option.type_name == "user" and value is not None:
                    value = _MemberView(value)
                context[option.name] = value
            if command.guild_only and interaction.guild is None:
                adapter = InteractionAdapter(interaction)
                await adapter.reply(
                    {"content": "このコマンドはサーバー内だけで使えます。",
                     "embeds": [], "components": []}, ephemeral=True)
                return
            if not _bot_has_permissions(
                    interaction.guild, command.permissions):
                adapter = InteractionAdapter(interaction)
                await adapter.reply(
                    {"content": "Botに必要な権限がありません。"
                                "Botの権限とロール順位を確認してください。",
                     "embeds": [], "components": []}, ephemeral=True)
                return
            runtime = Runtime(
                program, InteractionAdapter(interaction), context, "command",
                store=store_backend)
            try:
                await runtime.run_body(command.body)
            except Exception as exc:  # 💡 利用者には詳細を出さない
                await report_error(f"command {command.name}", exc)
                adapter = InteractionAdapter(interaction)
                await adapter.reply({"content": "エラーが発生しました。", "embeds": [], "components": []}, ephemeral=True)

        # 💡 discord.py が読む署名と型注釈を組み立てる
        params = [
            inspect.Parameter(
                "interaction",
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=discord.Interaction,
            )
        ]
        annotations: dict[str, Any] = {"interaction": discord.Interaction}
        for option in command.options:
            annotation = type_map[option.type_name]
            if not option.required:
                annotation = annotation | None  # type: ignore[operator]
            default = (
                inspect.Parameter.empty if option.required else None
            )
            params.append(
                inspect.Parameter(
                    option.name,
                    inspect.Parameter.POSITIONAL_OR_KEYWORD,
                    default=default,
                    annotation=annotation,
                )
            )
            annotations[option.name] = annotation
        callback.__signature__ = inspect.Signature(params)  # type: ignore[attr-defined]
        callback.__annotations__ = annotations
        return callback

    for command in program.commands:
        app_command = app_commands.Command(
            name=command.name,
            description=command.description[:100],
            callback=make_callback(command),
        )
        for option in command.options:
            if option.name in app_command._params:  # noqa: SLF001
                param = app_command._params[option.name]  # noqa: SLF001
                param.description = option.description[:100]
                if option.type_name == "number":
                    if option.minimum is not None:
                        param.min_value = float(option.minimum)
                    if option.maximum is not None:
                        param.max_value = float(option.maximum)
        if command.permissions:
            app_command.default_permissions = discord.Permissions(
                **{name: True for name in command.permissions})
        if command.guild_only:
            app_command.guild_only = True
        client.tree.add_command(app_command)

    try:
        client.run(token)
    except discord.LoginFailure as exc:
        raise SabaError(
            "Discordへログインできませんでした。DISCORD_TOKEN が"
            "正しいか、開発者ポータルでトークンを再発行して"
            "いないか確認してください。トークンの値は表示しません。"
        ) from exc
    except discord.PrivilegedIntentsRequired as exc:
        raise SabaError(
            "特権intentが開発者ポータルで有効になっていません。"
            "message_content / guild_members など、bot宣言で"
            "使っているintentをポータル側でも有効化してください。"
            "saba doctor でも確認できます。"
        ) from exc
    finally:
        store_backend.close()
