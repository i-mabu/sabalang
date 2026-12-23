# 📌 偽Discord環境
"""実Discordへ接続せず、イベントを流して検証するための環境。"""

import asyncio
import random
from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .checker import check_program
from .commands import (
    CooldownTracker,
    context_notice,
    cooldown_notice,
    normalize_autocomplete,
    registered_names,
    split_prefix_args,
    sync_plan,
    usage_text,
)
from .errors import SabaError
from .parser import parse_source
from .runtime import Action, ExecutionResult, Runtime, sanitize_mentions
from .scheduling import advance_due, next_run
from .store import MemoryStore, SqliteStore


# 📌 偽オブジェクト
@dataclass
class FakeRole:
    id: str = "600000000000000001"
    name: str = "member"
    color: str = "#99AAB5"
    position: int = 1
    managed: bool = False
    guild: Any = None
    deleted: bool = False

    @property
    def mention(self) -> str:
        return f"<@&{self.id}>"


@dataclass
class FakeMember:
    id: str = "100000000000000001"
    name: str = "tester"
    display_name: str = "テスター"
    bot: bool = False
    roles: list[FakeRole] = field(default_factory=list)
    permissions: set[str] = field(default_factory=set)
    joined_at: str = "2026-01-01T00:00:00+00:00"
    kicked: bool = False
    banned: bool = False
    timeout_minutes: float | None = None
    voice_channel: Any = None

    @property
    def mention(self) -> str:
        return f"<@{self.id}>"

    @property
    def top_role(self) -> FakeRole | None:
        if not self.roles:
            return None
        return max(self.roles, key=lambda role: role.position)


# 💡 user オプション用。メンバーとほぼ同じ形にする
@dataclass
class FakeUser(FakeMember):
    pass


@dataclass
class FakeAttachment:
    # 💡 attachment オプション用。受け取りの土台だけを持つ
    id: str = "700000000000000001"
    filename: str = "file.png"
    size: int = 1024
    content_type: str = "image/png"
    url: str = "https://cdn.discordapp.com/attachments/example/file.png"
    width: int = 0
    height: int = 0
    description: str = ""

    def __str__(self) -> str:
        return self.filename


@dataclass
class FakeMentionable:
    # 💡 mentionable オプション用。メンバーかロールのどちらか
    id: str = "100000000000000001"
    name: str = "tester"
    mention: str = "<@100000000000000001>"
    kind: str = "member"  # 💡 member / user / role
    target: Any = None

    @classmethod
    def from_member(cls, member: "FakeMember",
                    kind: str = "member") -> "FakeMentionable":
        return cls(id=member.id, name=member.name,
                   mention=member.mention, kind=kind, target=member)

    @classmethod
    def from_role(cls, role: "FakeRole") -> "FakeMentionable":
        return cls(id=role.id, name=role.name, mention=role.mention,
                   kind="role", target=role)

    def __str__(self) -> str:
        return self.mention


@dataclass
class FakeChannel:
    id: str = "200000000000000001"
    name: str = "general"
    type: str = "text"
    topic: str = ""
    guild: Any = None
    deleted: bool = False

    @property
    def mention(self) -> str:
        return f"<#{self.id}>"

    @property
    def voice(self) -> bool:
        return self.type in {"voice", "stage_voice"}


@dataclass
class FakeTrack:
    title: str = ""
    kind: str = ""  # 💡 play / speak


@dataclass
class FakeGuild:
    id: str = "300000000000000001"
    name: str = "テストサーバー"
    member_count: int = 10
    channels: list[FakeChannel] = field(
        default_factory=lambda: [FakeChannel()])
    roles: list[FakeRole] = field(
        default_factory=lambda: [FakeRole()])
    members: list[FakeMember] = field(default_factory=list)
    owner: FakeMember = field(default_factory=lambda: FakeMember(
        id="100000000000000099", name="owner", display_name="オーナー"))

    @property
    def role_count(self) -> int:
        return len([r for r in self.roles if not r.deleted])

    @property
    def channel_count(self) -> int:
        return len([c for c in self.channels if not c.deleted])


@dataclass
class FakeMessage:
    content: str = ""
    author: FakeMember = field(default_factory=FakeMember)
    channel: FakeChannel = field(default_factory=FakeChannel)
    guild: FakeGuild = field(default_factory=FakeGuild)
    id: str = "400000000000000001"
    is_self: bool = False
    pinned: bool = False
    deleted: bool = False
    reactions: list[str] = field(default_factory=list)
    attachments: list[FakeAttachment] = field(default_factory=list)

    @property
    def jump_url(self) -> str:
        return (f"https://discord.com/channels/{self.guild.id}/"
                f"{self.channel.id}/{self.id}")


@dataclass
class FakeReaction:
    emoji: str = "👍"
    count: int = 1
    message: FakeMessage = field(default_factory=FakeMessage)
    member: FakeMember = field(default_factory=FakeMember)
    channel: FakeChannel = field(default_factory=FakeChannel)
    guild: FakeGuild = field(default_factory=FakeGuild)


@dataclass
class FakeVoiceState:
    channel: FakeChannel | None = None
    self_mute: bool = False
    self_deaf: bool = False
    mute: bool = False
    deaf: bool = False
    streaming: bool = False
    video: bool = False


@dataclass
class FakeInteraction:
    member: FakeMember = field(default_factory=FakeMember)
    channel: FakeChannel = field(default_factory=FakeChannel)
    guild: FakeGuild = field(default_factory=FakeGuild)
    id: str = "500000000000000001"

    @property
    def author(self) -> FakeMember:
        return self.member


@dataclass
class FakeComponent:
    id: str = ""


# 💡 プレフィックス引数の変換失敗を表す印
_PREFIX_INVALID = object()


@dataclass
class FakeBotInfo:
    name: str = ""


class _RecordingAdapter:
    """送信内容を記録するだけのアダプタ。"""

    def __init__(self) -> None:
        self.actions: list[Action] = []
        # 💡 サーバーごとの音声状態
        self.voice_states: dict[str, dict[str, Any]] = {}

    def reply(self, payload: Any, ephemeral: bool = False) -> None:
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [], "components": []}
        self.actions.append(Action(
            kind="reply", text=payload.get("content", ""),
            ephemeral=ephemeral, embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload))

    def send(self, channel: Any, payload: Any) -> None:
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [], "components": []}
        self.actions.append(Action(
            kind="send", text=payload.get("content", ""), channel=channel,
            embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload))

    def update(self, payload: Any) -> None:
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [], "components": []}
        self.actions.append(Action(
            kind="update", text=payload.get("content", ""),
            embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload))

    def show_modal(self, modal: dict[str, Any]) -> None:
        self.actions.append(Action(kind="modal", modal=modal))

    def disable_components(self) -> None:
        self.actions.append(Action(kind="disable"))

    def log(self, text: str) -> None:
        self.actions.append(Action(kind="log", text=text))

    # 📌 サーバー管理操作（偽の状態へ反映する）
    def _record(self, kind: str, target: Any, options: dict[str, Any],
                text: str = "") -> None:
        self.actions.append(Action(
            kind=kind, text=text, target=target,
            reason=str(options.get("reason", "")), details=dict(options)))

    def kick(self, member: Any, options: dict[str, Any]) -> None:
        member.kicked = True
        self._record("kick", member, options)

    def ban(self, member: Any, options: dict[str, Any]) -> None:
        member.banned = True
        self._record("ban", member, options)

    def unban(self, user: Any, options: dict[str, Any]) -> None:
        user.banned = False
        self._record("unban", user, options)

    def timeout(self, member: Any, options: dict[str, Any]) -> None:
        member.timeout_minutes = float(options["duration_minutes"])
        self._record("timeout", member, options)

    def remove_timeout(self, member: Any, options: dict[str, Any]) -> None:
        member.timeout_minutes = None
        self._record("remove_timeout", member, options)

    def add_role(self, member: Any, role: Any,
                 options: dict[str, Any]) -> None:
        if role not in member.roles:
            member.roles.append(role)
        self._record("add_role", member, options, text=role.name)

    def remove_role(self, member: Any, role: Any,
                    options: dict[str, Any]) -> None:
        if role in member.roles:
            member.roles.remove(role)
        self._record("remove_role", member, options, text=role.name)

    def delete_role(self, role: Any, options: dict[str, Any]) -> None:
        role.deleted = True
        self._record("delete_role", role, options)

    def delete_channel(self, channel: Any, options: dict[str, Any]) -> None:
        channel.deleted = True
        self._record("delete_channel", channel, options)

    def rename_channel(self, channel: Any, name: str,
                       options: dict[str, Any]) -> None:
        channel.name = name
        self._record("rename_channel", channel, options, text=name)

    def set_topic(self, channel: Any, topic: str,
                  options: dict[str, Any]) -> None:
        channel.topic = topic
        self._record("set_topic", channel, options, text=topic)

    def pin(self, message: Any, options: dict[str, Any]) -> None:
        message.pinned = True
        self._record("pin", message, options)

    def unpin(self, message: Any, options: dict[str, Any]) -> None:
        message.pinned = False
        self._record("unpin", message, options)

    def delete_message(self, message: Any, options: dict[str, Any]) -> None:
        message.deleted = True
        self._record("delete_message", message, options)

    def add_reaction(self, message: Any, emoji: str,
                     options: dict[str, Any]) -> None:
        if emoji not in message.reactions:
            message.reactions.append(emoji)
        self._record("add_reaction", message, options, text=emoji)

    def remove_reaction(self, message: Any, emoji: str,
                        options: dict[str, Any]) -> None:
        if emoji in message.reactions:
            message.reactions.remove(emoji)
        self._record("remove_reaction", message, options, text=emoji)

    def clear_reactions(self, message: Any, options: dict[str, Any]) -> None:
        message.reactions.clear()
        self._record("clear_reactions", message, options)

    def send_dm(self, member: Any, payload: Any) -> None:
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [], "components": []}
        self.actions.append(Action(
            kind="send_dm", text=payload.get("content", ""),
            channel=member, target=member,
            embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload))

    # 📌 音声操作（偽の状態へ反映する）
    def _voice_state(self, guild: Any) -> dict[str, Any]:
        guild_id = str(getattr(guild, "id", "") or "")
        state = self.voice_states.get(guild_id)
        if state is None:
            state = {"guild": guild, "channel": None, "current": None,
                     "queue": [], "paused": False}
            self.voice_states[guild_id] = state
        state["guild"] = guild
        return state

    def voice_status(self, guild: Any) -> dict[str, Any]:
        if guild is None or not str(getattr(guild, "id", "") or ""):
            return {"connected": False, "playing": False,
                    "paused": False, "channel": None,
                    "queue_count": 0, "current": ""}
        state = self._voice_state(guild)
        current = state["current"]
        return {
            "connected": state["channel"] is not None,
            "playing": current is not None and not state["paused"],
            "paused": bool(state["paused"] and current is not None),
            "channel": state["channel"],
            "queue_count": len(state["queue"]),
            "current": current["title"] if current else "",
        }

    def join_voice(self, channel: Any, guild: Any,
                   options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["channel"] = channel
        self._record("join_voice", channel, options,
                     text=getattr(channel, "name", ""))

    def leave_voice(self, guild: Any, options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["channel"] = None
        state["current"] = None
        state["queue"] = []
        state["paused"] = False
        self._record("leave_voice", guild, options)

    def _enqueue(self, guild: Any, track: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        if state["current"] is None:
            state["current"] = track
            state["paused"] = False
        else:
            state["queue"].append(track)

    def play(self, guild: Any, source: str,
             options: dict[str, Any]) -> None:
        self._enqueue(guild, {
            "kind": "play", "title": source, "source": source,
            "options": dict(options)})
        self._record("play", guild, options, text=source)

    def speak(self, guild: Any, text: str,
              options: dict[str, Any]) -> None:
        # 💡 偽環境では読み上げエンジンなしで記録だけする
        self._enqueue(guild, {
            "kind": "speak", "title": text, "source": text,
            "options": dict(options)})
        self._record("speak", guild, options, text=text)

    def pause_playback(self, guild: Any,
                       options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        if state["current"] is not None:
            state["paused"] = True
        self._record("pause_playback", guild, options)

    def resume_playback(self, guild: Any,
                        options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["paused"] = False
        self._record("resume_playback", guild, options)

    def stop_playback(self, guild: Any,
                      options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["current"] = None
        state["queue"] = []
        state["paused"] = False
        self._record("stop_playback", guild, options)

    def finish_playback(self, guild: Any = None
                        ) -> tuple[dict[str, Any], Any] | None:
        """再生中の1件を終えたことにする。終わった曲とサーバーを返す。"""
        if guild is not None:
            state = self._voice_state(guild)
        else:
            state = next(
                (st for st in self.voice_states.values()
                 if st["current"] is not None), None)
            if state is None:
                return None
        finished = state["current"]
        if finished is None:
            return None
        state["current"] = None
        state["paused"] = False
        if finished.get("options", {}).get("loop"):
            state["queue"].insert(0, finished)
        if state["queue"]:
            state["current"] = state["queue"].pop(0)
        return finished, state["guild"]

    def create_role(self, guild: Any, name: str, color: str) -> FakeRole:
        role = FakeRole(
            id=str(600000000000000000 + len(guild.roles) + 1),
            name=name, color=color or "#99AAB5",
            position=len(guild.roles) + 1, guild=guild)
        guild.roles.append(role)
        self._record("create_role", role, {}, text=name)
        return role

    def create_channel(self, guild: Any, name: str,
                       channel_type: str) -> FakeChannel:
        channel = FakeChannel(
            id=str(200000000000000000 + len(guild.channels) + 1),
            name=name, type=channel_type or "text", guild=guild)
        guild.channels.append(channel)
        self._record("create_channel", channel, {}, text=name)
        return channel


class FakeDiscord:
    """テスト用API。

    >>> fake = FakeDiscord.from_source(source)
    >>> result = fake.dispatch_message("おはよう")
    >>> result.replies
    """

    def __init__(self, program: ast.Program, store: Any = None,
                 store_path: str | Path | None = None,
                 clock: datetime | None = None,
                 seed: int | None = None) -> None:
        self.warnings = check_program(program).warnings
        self.program = program
        self.adapter = _RecordingAdapter()
        # 💡 種を指定すると乱数の結果を再現できる
        self.adapter.rng = random.Random(seed)
        bot_name = program.bot.name if program.bot else ""
        self.bot_info = FakeBotInfo(name=bot_name)
        self.sessions: dict[str, dict[str, Any]] = {}
        self.now = 0.0
        self.cooldowns = CooldownTracker()
        # 💡 偽Botの権限。既定は全部あり、テストで絞れる
        self.bot_permissions: set[str] | None = None
        # 💡 store は既定でメモリ内。store_path で永続化を再現できる
        if store is not None:
            self.store = store
        elif store_path is not None:
            self.store = SqliteStore(store_path)
        else:
            self.store = MemoryStore()
        # 💡 定時実行用の偽の時計
        self.clock = (clock or datetime.now(timezone.utc)).astimezone(
            timezone.utc)
        self.guilds: list[FakeGuild] = []
        self._default_guild: FakeGuild | None = None
        self._next_due: dict[str, datetime] = {
            decl.name: next_run(self.clock, decl)
            for decl in program.schedules}

    def close(self) -> None:
        self.store.close()

    def _register_guild(self, guild: FakeGuild | None) -> None:
        if guild is not None and guild.id and all(
                known.id != guild.id for known in self.guilds):
            self.guilds.append(guild)

    # 📌 読み込み
    @classmethod
    def from_source(
        cls, source: str, filename: str | None = None, **kwargs: Any
    ) -> "FakeDiscord":
        return cls(parse_source(source, filename), **kwargs)

    @classmethod
    def from_file(cls, path: str | Path, **kwargs: Any) -> "FakeDiscord":
        path = Path(path)
        return cls.from_source(
            path.read_text(encoding="utf-8"), str(path), **kwargs)

    # 📌 イベント投入
    def dispatch_ready(self) -> ExecutionResult:
        return asyncio.run(self._dispatch_ready())

    async def _dispatch_ready(self) -> ExecutionResult:
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                self.program, self.adapter, {"bot": self.bot_info}, "ready",
                store=self.store)
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        self._register_sessions(merged, None)
        return merged

    # 📌 権限ゲート
    def _permission_notice(self, permissions: list[str],
                           actor: FakeMember | None = None,
                           check_actor: bool = False
                           ) -> ExecutionResult | None:
        if check_actor and actor is not None and permissions:
            if "administrator" not in actor.permissions and not set(
                    permissions) <= actor.permissions:
                return ExecutionResult(actions=[Action(
                    kind="notice",
                    text="このコマンドを使う権限がありません。")])
        if self.bot_permissions is not None and permissions:
            if "administrator" not in self.bot_permissions and not set(
                    permissions) <= self.bot_permissions:
                return ExecutionResult(actions=[Action(
                    kind="notice",
                    text="Botに必要な権限がありません。"
                    "Botの権限とロール順位を確認してください。")])
        return None

    # 📌 追加イベントの投入
    def dispatch_event(self, event: str, context: dict[str, Any] | None = None,
                       *, member: FakeMember | None = None,
                       guild: FakeGuild | None = None) -> ExecutionResult:
        return asyncio.run(self._dispatch_event(
            event, context or {}, member=member, guild=guild))

    async def _dispatch_event(self, event: str, context: dict[str, Any],
                              *, member: FakeMember | None = None,
                              guild: FakeGuild | None = None
                              ) -> ExecutionResult:
        guild = guild or context.get("guild") or FakeGuild()
        self._register_guild(guild)
        member = member or context.get("member") or FakeMember()
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != event:
                continue
            notice = self._permission_notice(handler.permissions)
            if notice is not None:
                merged.actions.extend(notice.actions)
                continue
            full: dict[str, Any] = {
                "member": member, "author": member, "guild": guild,
                "bot": self.bot_info,
            }
            full.update(context)
            full.setdefault("guild", guild)
            runtime = Runtime(self.program, self.adapter, full, event,
                              store=self.store)
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        self._register_sessions(merged, member)
        return merged

    def dispatch_member_join(self, member: FakeMember | None = None,
                             guild: FakeGuild | None = None
                             ) -> ExecutionResult:
        member = member or FakeMember()
        guild = guild or FakeGuild()
        if member not in guild.members:
            guild.members.append(member)
        return self.dispatch_event(
            "member_join", {"member": member, "guild": guild},
            member=member, guild=guild)

    def dispatch_member_leave(self, member: FakeMember | None = None,
                              guild: FakeGuild | None = None
                              ) -> ExecutionResult:
        member = member or FakeMember()
        guild = guild or FakeGuild()
        if member in guild.members:
            guild.members.remove(member)
        return self.dispatch_event(
            "member_leave", {"member": member, "guild": guild},
            member=member, guild=guild)

    def dispatch_member_update(self, before: FakeMember,
                               after: FakeMember,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        guild = guild or FakeGuild()
        return self.dispatch_event(
            "member_update",
            {"member": after, "before": before, "after": after,
             "guild": guild}, member=after, guild=guild)

    def dispatch_message_edit(self, before: str, after: str, *,
                              author: FakeMember | None = None,
                              channel: FakeChannel | None = None,
                              guild: FakeGuild | None = None
                              ) -> ExecutionResult:
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        before_msg = FakeMessage(content=before, author=author,
                                 channel=channel, guild=guild)
        after_msg = FakeMessage(content=after, author=author,
                                channel=channel, guild=guild)
        return self.dispatch_event(
            "message_edit",
            {"message": after_msg, "before": before_msg,
             "after": after_msg, "author": author, "member": author,
             "channel": channel, "guild": guild},
            member=author, guild=guild)

    def dispatch_message_delete(self, content: str = "", *,
                                author: FakeMember | None = None,
                                channel: FakeChannel | None = None,
                                guild: FakeGuild | None = None
                                ) -> ExecutionResult:
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        self._register_guild(guild)
        message = FakeMessage(content=content, author=author,
                              channel=channel, guild=guild, deleted=True)
        return self.dispatch_event(
            "message_delete",
            {"message": message, "author": author, "member": author,
             "channel": channel, "guild": guild},
            member=author, guild=guild)

    def dispatch_reaction_add(self, emoji: str = "👍", *,
                              member: FakeMember | None = None,
                              message: FakeMessage | None = None,
                              guild: FakeGuild | None = None
                              ) -> ExecutionResult:
        return self._dispatch_reaction("reaction_add", emoji, member,
                                       message, guild)

    def dispatch_reaction_remove(self, emoji: str = "👍", *,
                                 member: FakeMember | None = None,
                                 message: FakeMessage | None = None,
                                 guild: FakeGuild | None = None
                                 ) -> ExecutionResult:
        return self._dispatch_reaction("reaction_remove", emoji, member,
                                       message, guild)

    def _dispatch_reaction(self, event: str, emoji: str,
                           member: FakeMember | None,
                           message: FakeMessage | None,
                           guild: FakeGuild | None) -> ExecutionResult:
        member = member or FakeMember()
        guild = guild or FakeGuild()
        message = message or FakeMessage(
            content="対象", author=member, guild=guild)
        if event == "reaction_add" and emoji not in message.reactions:
            message.reactions.append(emoji)
        if event == "reaction_remove" and emoji in message.reactions:
            message.reactions.remove(emoji)
        reaction = FakeReaction(
            emoji=emoji, message=message, member=member,
            channel=message.channel, guild=guild)
        return self.dispatch_event(
            event,
            {"reaction": reaction, "message": message, "member": member,
             "author": member, "channel": message.channel, "guild": guild},
            member=member, guild=guild)

    def dispatch_voice_state(
            self, member: FakeMember | None = None, *,
            before_channel: FakeChannel | None = None,
            after_channel: FakeChannel | None = None,
            guild: FakeGuild | None = None,
            self_mute: bool = False, self_deaf: bool = False,
            streaming: bool = False) -> ExecutionResult:
        member = member or FakeMember()
        guild = guild or FakeGuild()
        member.voice_channel = after_channel
        before = FakeVoiceState(channel=before_channel)
        after = FakeVoiceState(
            channel=after_channel, self_mute=self_mute,
            self_deaf=self_deaf, streaming=streaming)
        return self.dispatch_event(
            "voice_state",
            {"member": member, "before": before, "after": after,
             "channel": after_channel, "guild": guild},
            member=member, guild=guild)

    def voice_status(self, guild: FakeGuild | None = None
                     ) -> dict[str, Any]:
        """偽の音声状態を返す。guild 省略時は接続中のサーバーを探す。"""
        if guild is not None:
            return self.adapter.voice_status(guild)
        for state in self.adapter.voice_states.values():
            if state["channel"] is not None:
                return self.adapter.voice_status(state["guild"])
        return self.adapter.voice_status(None)

    def finish_playback(self, guild: FakeGuild | None = None
                        ) -> ExecutionResult:
        """再生中の1件を終えたことにし、on playback_end を流す。"""
        finished = self.adapter.finish_playback(guild)
        if finished is None:
            return ExecutionResult()
        track, target_guild = finished
        return self.dispatch_event(
            "playback_end",
            {"guild": target_guild,
             "track": FakeTrack(title=track["title"],
                                kind=track["kind"])},
            guild=target_guild)

    def dispatch_channel_create(self, channel: FakeChannel | None = None,
                                guild: FakeGuild | None = None
                                ) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = channel or FakeChannel(name="new-channel", guild=guild)
        if channel not in guild.channels:
            guild.channels.append(channel)
        return self.dispatch_event(
            "channel_create", {"channel": channel, "guild": guild},
            guild=guild)

    def dispatch_channel_delete(self, channel: FakeChannel | None = None,
                                guild: FakeGuild | None = None
                                ) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = channel or FakeChannel(name="old-channel", guild=guild)
        channel.deleted = True
        return self.dispatch_event(
            "channel_delete", {"channel": channel, "guild": guild},
            guild=guild)

    def dispatch_role_create(self, role: FakeRole | None = None,
                             guild: FakeGuild | None = None
                             ) -> ExecutionResult:
        guild = guild or FakeGuild()
        role = role or FakeRole(name="new-role", guild=guild)
        if role not in guild.roles:
            guild.roles.append(role)
        return self.dispatch_event(
            "role_create", {"role": role, "guild": guild}, guild=guild)

    def dispatch_role_delete(self, role: FakeRole | None = None,
                             guild: FakeGuild | None = None
                             ) -> ExecutionResult:
        guild = guild or FakeGuild()
        role = role or FakeRole(name="old-role", guild=guild)
        role.deleted = True
        return self.dispatch_event(
            "role_delete", {"role": role, "guild": guild}, guild=guild)

    def dispatch_guild_join(self, guild: FakeGuild | None = None
                            ) -> ExecutionResult:
        guild = guild or FakeGuild()
        return self.dispatch_event(
            "guild_join", {"guild": guild}, guild=guild)

    def dispatch_guild_leave(self, guild: FakeGuild | None = None
                             ) -> ExecutionResult:
        guild = guild or FakeGuild()
        return self.dispatch_event(
            "guild_leave", {"guild": guild}, guild=guild)

    def dispatch_message(
        self,
        content: str,
        *,
        author: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        is_self: bool = False,
        dm: bool = False,
        attachments: list[FakeAttachment] | None = None,
    ) -> ExecutionResult:
        return asyncio.run(
            self._dispatch_message(
                content,
                author=author,
                channel=channel,
                guild=guild,
                is_self=is_self,
                dm=dm,
                attachments=attachments,
            )
        )

    async def _dispatch_message(
        self,
        content: str,
        *,
        author: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        is_self: bool = False,
        dm: bool = False,
        attachments: list[FakeAttachment] | None = None,
    ) -> ExecutionResult:
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        if dm:
            guild = FakeGuild(id="", name="", channels=[], roles=[],
                              members=[])
        else:
            self._register_guild(guild)
        message = FakeMessage(
            content=content,
            author=author,
            channel=channel,
            guild=guild,
            is_self=is_self,
            attachments=list(attachments or []),
        )
        # 💡 Bot自身のメッセージは既定で処理しない
        if is_self:
            return ExecutionResult(stopped=True)
        # 💡 プレフィックスコマンドが一致したら、そちらだけを実行する
        prefix_result = await self._dispatch_prefix(
            message, author, channel, guild, dm=dm)
        if prefix_result is not None:
            return prefix_result
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != "message":
                continue
            context = {
                "message": message,
                "author": author,
                "member": author,
                "channel": channel,
                "guild": guild,
                "bot": self.bot_info,
            }
            runtime = Runtime(self.program, self.adapter, context, "message",
                              store=self.store)
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        self._register_sessions(merged, author)
        return merged

    # 📌 プレフィックスコマンド
    async def _dispatch_prefix(
            self, message: FakeMessage, author: FakeMember,
            channel: FakeChannel, guild: FakeGuild, *,
            dm: bool) -> ExecutionResult | None:
        bot = self.program.bot
        matched: tuple[ast.Command, str, str] | None = None
        for command in self.program.prefix_commands:
            prefix = command.prefix or (bot.prefix if bot else None)
            if not prefix or not message.content.startswith(prefix):
                continue
            rest = message.content[len(prefix):]
            head, _, tail = rest.partition(" ")
            head = head.strip()
            names = [command.name, *command.aliases]
            if head.lower() in {name.lower() for name in names}:
                if matched is None or len(prefix) > len(matched[1]):
                    matched = (command, prefix, tail.strip())
        if matched is None:
            return None
        command, prefix, arg_text = matched
        usage = usage_text(command, prefix)

        def reply_notice(text: str) -> ExecutionResult:
            return ExecutionResult(actions=[Action(
                kind="reply", text=f"{text}\n使い方: {usage}")])

        tokens = split_prefix_args(arg_text) if arg_text else []
        if tokens is None:
            return reply_notice("引数の引用符が閉じていません。")
        values: dict[str, Any] = {}
        attachments = list(message.attachments)
        index = 0
        for position, option in enumerate(command.options):
            last = position == len(command.options) - 1
            if option.type_name == "attachment":
                if attachments:
                    values[option.name] = attachments.pop(0)
                elif option.required:
                    return reply_notice(
                        f"オプション {option.name} にはファイルの"
                        "添付が必要です。")
                continue
            if index >= len(tokens):
                if option.required:
                    return reply_notice(
                        f"オプション {option.name} が必要です。")
                continue
            if option.type_name == "string" and last:
                # 💡 最後の文字列オプションは残り全部を受け取る
                raw = " ".join(tokens[index:])
                values[option.name] = raw
                index = len(tokens)
                continue
            token = tokens[index]
            index += 1
            converted = self._convert_prefix_value(
                option, token, guild)
            if converted is _PREFIX_INVALID:
                return reply_notice(
                    f"オプション {option.name} の値が正しく"
                    "ありません。")
            values[option.name] = converted
        if index < len(tokens):
            return reply_notice("引数が多すぎます。")
        # 💡 値の制限に反したら、エラーではなく使い方を返す
        for option in command.options:
            if option.name in values:
                try:
                    self._validate_option_value(
                        command, option, values[option.name])
                except SabaError as exc:
                    return reply_notice(exc.message)
        context_name = "bot_dm" if dm else "guild"
        result = await self._execute_command(
            command, values, member=author, channel=channel,
            guild=guild, context=context_name, install="guild",
            extra={"message": message}, context_kind="prefix_command")
        # 💡 プレフィックスでは案内も通常の返信として見せる
        for action in result.actions:
            if action.kind == "notice":
                action.kind = "reply"
                if "使い方:" not in action.text:
                    action.text = f"{action.text}\n使い方: {usage}"
        return result

    def _convert_prefix_value(self, option: ast.Option, token: str,
                              guild: FakeGuild) -> Any:
        kind = option.type_name
        if kind == "string":
            return token
        if kind == "number":
            try:
                value = float(token)
            except ValueError:
                return _PREFIX_INVALID
            return int(value) if value.is_integer() else value
        if kind == "boolean":
            lowered = token.lower()
            if lowered in {"true", "yes", "on", "1", "はい"}:
                return True
            if lowered in {"false", "no", "off", "0", "いいえ"}:
                return False
            return _PREFIX_INVALID
        if kind in {"member", "user", "mentionable", "role", "channel",
                    "voice_channel"}:
            return self._resolve_prefix_target(kind, token, guild)
        return _PREFIX_INVALID

    def _resolve_prefix_target(self, kind: str, token: str,
                               guild: FakeGuild) -> Any:
        import re as _re

        member_match = _re.fullmatch(r"<@!?([0-9]+)>", token)
        role_match = _re.fullmatch(r"<@&([0-9]+)>", token)
        channel_match = _re.fullmatch(r"<#([0-9]+)>", token)

        def find_member() -> FakeMember | None:
            if member_match:
                found = next((m for m in guild.members
                              if m.id == member_match.group(1)), None)
                return found or FakeMember(id=member_match.group(1))
            return next((m for m in guild.members
                         if token in {m.name, m.display_name}), None)

        def find_role() -> FakeRole | None:
            if role_match:
                found = next((r for r in guild.roles
                              if r.id == role_match.group(1)), None)
                return found or FakeRole(id=role_match.group(1))
            return next((r for r in guild.roles if r.name == token), None)

        if kind in {"member", "user"}:
            return find_member() or _PREFIX_INVALID
        if kind == "role":
            return find_role() or _PREFIX_INVALID
        if kind in {"channel", "voice_channel"}:
            if channel_match:
                found = next((c for c in guild.channels
                              if c.id == channel_match.group(1)), None)
                channel = found or FakeChannel(
                    id=channel_match.group(1),
                    type="voice" if kind == "voice_channel" else "text")
            else:
                channel = next(
                    (c for c in guild.channels if c.name == token), None)
                if channel is None:
                    return _PREFIX_INVALID
            if kind == "voice_channel" and not channel.voice:
                return _PREFIX_INVALID
            return channel
        # 💡 mentionable はメンバー優先、次にロール
        if role_match:
            role = find_role()
            return (FakeMentionable.from_role(role) if role
                    else _PREFIX_INVALID)
        member = find_member()
        if member is not None:
            return FakeMentionable.from_member(member)
        role = find_role()
        if role is not None:
            return FakeMentionable.from_role(role)
        return _PREFIX_INVALID

    # 📌 スラッシュコマンド実行
    def find_command(self, name: str) -> ast.Command | None:
        """名前（"config set" 形式）でスラッシュコマンドを探す。"""
        normalized = " ".join(name.replace("/", " ").split())
        return next((c for c in self.program.slash_commands()
                     if c.qualified_name == normalized), None)

    def run_command(
        self,
        name: str,
        options: dict[str, Any] | None = None,
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        dm: bool = False,
        context: str | None = None,
        install: str = "guild",
    ) -> ExecutionResult:
        return asyncio.run(
            self._run_command(
                name, options, member=member, channel=channel,
                guild=guild, dm=dm, context=context, install=install,
            )
        )

    async def _run_command(
        self,
        name: str,
        options: dict[str, Any] | None = None,
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        dm: bool = False,
        context: str | None = None,
        install: str = "guild",
    ) -> ExecutionResult:
        command = self.find_command(name)
        if command is None:
            raise SabaError(
                f"コマンド {name} がありません。", None,
                self.program.filename)
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        context_name = context or ("bot_dm" if dm else "guild")
        if context_name != "guild":
            guild = FakeGuild(id="", name="", channels=[], roles=[],
                              members=[])
        else:
            self._register_guild(guild)
        return await self._execute_command(
            command, dict(options or {}), member=member,
            channel=channel, guild=guild, context=context_name,
            install=install)

    # 📌 コンテキストメニュー実行
    def run_context_menu(
        self,
        kind: str,
        name: str,
        target: Any = None,
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        dm: bool = False,
        context: str | None = None,
        install: str = "guild",
    ) -> ExecutionResult:
        return asyncio.run(self._run_context_menu(
            kind, name, target, member=member, channel=channel,
            guild=guild, dm=dm, context=context, install=install))

    async def _run_context_menu(
        self,
        kind: str,
        name: str,
        target: Any = None,
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        dm: bool = False,
        context: str | None = None,
        install: str = "guild",
    ) -> ExecutionResult:
        wanted = kind if kind.startswith("context_") else f"context_{kind}"
        command = next(
            (c for c in self.program.context_menus
             if c.kind == wanted and c.name == name), None)
        if command is None:
            raise SabaError(
                f"コンテキストメニュー {name} がありません。", None,
                self.program.filename)
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        context_name = context or ("bot_dm" if dm else "guild")
        if context_name != "guild":
            guild = FakeGuild(id="", name="", channels=[], roles=[],
                              members=[])
        else:
            self._register_guild(guild)
        if target is None:
            target = (FakeMember(name="target")
                      if wanted == "context_user"
                      else FakeMessage(content="対象メッセージ",
                                       channel=channel, guild=guild))
        extra: dict[str, Any] = {"target": target}
        if wanted == "context_message":
            extra["message"] = target
        return await self._execute_command(
            command, {}, member=member, channel=channel, guild=guild,
            context=context_name, install=install, extra=extra)

    # 📌 オートコンプリート
    def autocomplete(
        self,
        command_name: str,
        option_name: str,
        current: str = "",
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
    ) -> list[dict[str, Any]]:
        return asyncio.run(self._autocomplete(
            command_name, option_name, current, member=member,
            channel=channel, guild=guild))

    async def _autocomplete(
        self,
        command_name: str,
        option_name: str,
        current: str = "",
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
    ) -> list[dict[str, Any]]:
        command = self.find_command(command_name)
        if command is None:
            raise SabaError(
                f"コマンド {command_name} がありません。", None,
                self.program.filename)
        option = next((o for o in command.options
                       if o.name == option_name), None)
        if option is None or option.autocomplete is None:
            raise SabaError(
                f"オプション {option_name} に autocomplete が"
                "ありません。", command.line, self.program.filename)
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        self._register_guild(guild)
        interaction = FakeInteraction(
            member=member, channel=channel, guild=guild)
        context = {
            "interaction": interaction, "member": member,
            "author": member, "channel": channel, "guild": guild,
            "bot": self.bot_info,
        }
        runtime = Runtime(self.program, self.adapter, context, "command",
                          store=self.store)
        value = await runtime.call_function(
            option.autocomplete, [current], option.line)
        return normalize_autocomplete(value, option)

    # 📌 同期計画の確認
    def command_sync_plan(self) -> dict[str, Any]:
        """コマンド登録の計画（全体用とサーバー専用）を返す。"""
        return sync_plan(self.program)

    def registered_commands(
            self, guild_id: str | None = None) -> list[str]:
        """指定サーバー（省略時は全体）へ登録されるコマンド名。"""
        return registered_names(self.program, guild_id)

    # 📌 コマンド実行の共通処理
    async def _execute_command(
        self,
        command: ast.Command,
        values: dict[str, Any],
        *,
        member: FakeMember,
        channel: FakeChannel,
        guild: FakeGuild,
        context: str,
        install: str,
        extra: dict[str, Any] | None = None,
        context_kind: str = "command",
    ) -> ExecutionResult:
        known = {option.name for option in command.options}
        for key in values:
            if key not in known:
                raise SabaError(
                    f"コマンド {command.qualified_name} にオプション "
                    f"{key} がありません。",
                    command.line,
                    self.program.filename,
                )
        notice_text = context_notice(
            command, context=context, install=install,
            guild_id=guild.id if context == "guild" else "")
        if notice_text is not None:
            return ExecutionResult(actions=[Action(
                kind="notice", text=notice_text, ephemeral=True)])
        if command.permissions and context != "guild":
            return ExecutionResult(actions=[Action(
                kind="notice",
                text="このコマンドを使う権限がありません。",
                ephemeral=True)])
        notice = self._permission_notice(
            command.permissions, actor=member, check_actor=True)
        if notice is not None:
            return notice
        interaction = FakeInteraction(
            member=member, channel=channel, guild=guild)
        context_vars: dict[str, Any] = {
            "interaction": interaction,
            "member": member,
            "author": member,
            "channel": channel,
            "guild": guild,
            "bot": self.bot_info,
        }
        context_vars.update(extra or {})
        for option in command.options:
            if option.name in values:
                value = values[option.name]
                self._validate_option_value(command, option, value)
                if option.type_name == "mentionable":
                    if isinstance(value, FakeRole):
                        value = FakeMentionable.from_role(value)
                    elif isinstance(value, FakeMember):
                        value = FakeMentionable.from_member(value)
                context_vars[option.name] = value
            elif option.has_default:
                context_vars[option.name] = option.default
            elif option.required:
                raise SabaError(
                    f"オプション {option.name} が必要です。",
                    option.line,
                    self.program.filename,
                )
            else:
                context_vars[option.name] = None
        remaining = self.cooldowns.check(
            command, user_id=member.id,
            guild_id=guild.id if context == "guild" else "",
            channel_id=channel.id, now=self.now)
        if remaining > 0:
            return ExecutionResult(actions=[Action(
                kind="notice", text=cooldown_notice(remaining),
                ephemeral=True)])
        runtime = Runtime(
            self.program, self.adapter, context_vars, context_kind,
            store=self.store)
        result = await runtime.run_body(command.body)
        self._register_sessions(result, member)
        return result

    # 📌 定時実行
    def set_clock(self, when: datetime) -> None:
        """偽の時計を設定する。過ぎた定時実行は再実行しない。"""
        if when.tzinfo is None:
            when = when.replace(tzinfo=timezone.utc)
        self.clock = when.astimezone(timezone.utc)
        self._next_due = {
            decl.name: next_run(self.clock, decl)
            for decl in self.program.schedules}

    def next_schedule_time(self, name: str) -> datetime | None:
        return self._next_due.get(name)

    def dispatch_schedule(self, name: str,
                          guild: FakeGuild | None = None
                          ) -> ExecutionResult:
        """定時実行を手動で1回流す（次回時刻は変えない）。"""
        return asyncio.run(self._dispatch_schedule(name, guild=guild))

    async def _dispatch_schedule(self, name: str,
                                 guild: FakeGuild | None = None
                                 ) -> ExecutionResult:
        decl = next((d for d in self.program.schedules
                     if d.name == name), None)
        if decl is None:
            raise SabaError(
                f"schedule {name} がありません。", None,
                self.program.filename)
        merged = ExecutionResult()
        if decl.per_guild:
            targets = [guild] if guild is not None else (
                list(self.guilds) or [self._schedule_default_guild()])
            for target in targets:
                self._register_guild(target)
                result = await self._run_schedule(decl, target)
                merged.actions.extend(result.actions)
                merged.stopped = merged.stopped or result.stopped
        else:
            result = await self._run_schedule(decl, None)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        return merged

    def _schedule_default_guild(self) -> FakeGuild:
        if self._default_guild is None:
            self._default_guild = FakeGuild()
            self._register_guild(self._default_guild)
        return self._default_guild

    async def _run_schedule(self, decl: ast.ScheduleDecl,
                            guild: FakeGuild | None) -> ExecutionResult:
        notice = self._permission_notice(decl.permissions)
        if notice is not None:
            return notice
        context: dict[str, Any] = {"bot": self.bot_info}
        if decl.per_guild:
            context["guild"] = guild
        runtime = Runtime(
            self.program, self.adapter, context,
            "schedule" if decl.per_guild else "schedule_global",
            store=self.store)
        result = await runtime.run_body(decl.body)
        self._register_sessions(result, None)
        return result

    # 📌 部品操作
    def advance_time(self, seconds: float) -> ExecutionResult:
        """偽の時計を進める。期限切れと定時実行の両方に効く。"""
        return asyncio.run(self._advance_time(seconds))

    async def _advance_time(self, seconds: float) -> ExecutionResult:
        self.now += seconds
        target = self.clock + timedelta(seconds=seconds)
        merged = ExecutionResult()
        executions = 0
        while True:
            due = [(when, name) for name, when in self._next_due.items()
                   if when <= target]
            if not due:
                break
            when, name = min(due)
            decl = next(d for d in self.program.schedules
                        if d.name == name)
            self.clock = when
            result = await self._dispatch_schedule(name)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
            self._next_due[name] = advance_due(when, decl)
            executions += 1
            if executions >= 1000:
                # 💡 進めすぎた分は取りこぼしとして飛ばす
                for decl2 in self.program.schedules:
                    while self._next_due[decl2.name] <= target:
                        self._next_due[decl2.name] = advance_due(
                            self._next_due[decl2.name], decl2)
                break
        self.clock = target
        return merged

    def _register_sessions(self, result: ExecutionResult,
                           owner: FakeMember | None) -> None:
        for action in result.actions:
            payload = action.payload or {}
            timeout = payload.get("timeout")
            for component in action.components:
                persistent = bool(component.get("persistent"))
                self.sessions[component["id"]] = {
                    "owner_id": owner.id if owner else None,
                    "owner_only": bool(payload.get("owner_only")),
                    "expires_at": None if persistent else self.now + (
                        float(timeout) if timeout is not None else 180.0),
                    "persistent": persistent,
                    "payload": payload,
                    "component": component,
                }
            if action.modal is not None:
                self.sessions[action.modal["id"]] = {
                    "owner_id": owner.id if owner else None,
                    "owner_only": True,
                    "expires_at": self.now + 900.0,
                    "persistent": False,
                    "payload": payload,
                    "component": {"kind": "modal", "id": action.modal["id"]},
                }

    def _persistent_ids(self, kind: str) -> set[str]:
        found: set[str] = set()
        bodies = [h.body for h in self.program.handlers]
        bodies.extend(c.body for c in self.program.all_commands())
        stack: list[Any] = [stmt for body in bodies for stmt in body]
        while stack:
            node = stack.pop()
            payload = getattr(node, "payload", None)
            if payload is not None:
                items = payload.buttons if kind == "button" else payload.selects
                found.update(item.id for item in items if item.persistent)
            for attr in ("then_body", "else_body"):
                stack.extend(getattr(node, attr, []) or [])
        return found

    def _session_gate(self, kind: str, component_id: str,
                      member: FakeMember) -> tuple[dict[str, Any] | None,
                                                   ExecutionResult | None]:
        session = self.sessions.get(component_id)
        if session is None:
            if component_id in self._persistent_ids(kind):
                return {"owner_id": None, "owner_only": False,
                        "expires_at": None, "persistent": True,
                        "payload": {}, "component": {}}, None
            return None, ExecutionResult(actions=[Action(
                kind="notice",
                text="この部品は期限切れか、もう使えません。")])
        expires_at = session.get("expires_at")
        if expires_at is not None and self.now > expires_at:
            return None, ExecutionResult(actions=[Action(
                kind="notice",
                text="この部品は期限切れです。もう一度コマンドを実行してください。")])
        if session.get("owner_only") and session.get("owner_id") not in (
                None, member.id):
            return None, ExecutionResult(actions=[Action(
                kind="notice",
                text="この操作は実行した人だけが使えます。")])
        return session, None

    def dispatch_button(self, component_id: str, *,
                        member: FakeMember | None = None,
                        channel: FakeChannel | None = None,
                        guild: FakeGuild | None = None) -> ExecutionResult:
        return asyncio.run(self._dispatch_button(
            component_id, member=member, channel=channel, guild=guild))

    async def _dispatch_button(self, component_id: str, *,
                               member: FakeMember | None = None,
                               channel: FakeChannel | None = None,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        session, notice = self._session_gate("button", component_id, member)
        if notice is not None:
            return notice
        assert session is not None
        if component_id in {"page_prev", "page_next", "page_info"}:
            return self._turn_page(session, component_id)
        return await self._run_component_handler(
            "button", component_id, member, channel, guild, {})

    def _turn_page(self, session: dict[str, Any],
                   component_id: str) -> ExecutionResult:
        payload = dict(session.get("payload") or {})
        pages = payload.get("pages") or []
        if not pages:
            return ExecutionResult(actions=[Action(
                kind="notice", text="ページがありません。")])
        index = int(payload.get("page_index", 0))
        if component_id == "page_prev":
            index = max(0, index - 1)
        elif component_id == "page_next":
            index = min(len(pages) - 1, index + 1)
        payload["page_index"] = index
        payload["content"] = pages[index]["content"]
        payload["embeds"] = pages[index]["embeds"]
        payload["components"] = Runtime._page_components(index, len(pages))
        session["payload"] = payload
        for component in payload["components"]:
            if component["id"] in self.sessions:
                self.sessions[component["id"]]["payload"] = payload
        action = Action(kind="update", text=payload["content"],
                        embeds=payload["embeds"],
                        components=payload["components"], payload=payload)
        self.adapter.actions.append(action)
        return ExecutionResult(actions=[action])

    def dispatch_select(self, component_id: str,
                        values: str | list[str], *,
                        member: FakeMember | None = None,
                        channel: FakeChannel | None = None,
                        guild: FakeGuild | None = None) -> ExecutionResult:
        return asyncio.run(self._dispatch_select(
            component_id, values, member=member, channel=channel,
            guild=guild))

    async def _dispatch_select(self, component_id: str,
                               values: str | list[str], *,
                               member: FakeMember | None = None,
                               channel: FakeChannel | None = None,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        session, notice = self._session_gate("select", component_id, member)
        if notice is not None:
            return notice
        assert session is not None
        selected_values = [values] if isinstance(values, str) else list(values)
        component = session.get("component") or {}
        options = component.get("options") or []
        known = {option["value"] for option in options}
        if known and any(value not in known for value in selected_values):
            raise SabaError("選択肢に無い値が選ばれました。",
                            None, self.program.filename)
        min_values = int(component.get("min_values", 1))
        max_values = int(component.get("max_values", 1))
        if not min_values <= len(selected_values) <= max_values:
            raise SabaError(
                f"選択は{min_values}〜{max_values}件にしてください。",
                None, self.program.filename)
        extra = {
            "selected": selected_values[0] if selected_values else "",
            "selected_count": len(selected_values),
        }
        return await self._run_component_handler(
            "select", component_id, member, channel, guild, extra)

    def submit_modal(self, modal_id: str, fields: dict[str, str], *,
                     member: FakeMember | None = None,
                     channel: FakeChannel | None = None,
                     guild: FakeGuild | None = None) -> ExecutionResult:
        return asyncio.run(self._submit_modal(
            modal_id, fields, member=member, channel=channel, guild=guild))

    async def _submit_modal(self, modal_id: str, fields: dict[str, str], *,
                            member: FakeMember | None = None,
                            channel: FakeChannel | None = None,
                            guild: FakeGuild | None = None
                            ) -> ExecutionResult:
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        session, notice = self._session_gate("modal", modal_id, member)
        if notice is not None:
            return notice
        modal = next((m for m in self.program.modals if m.id == modal_id), None)
        if modal is None:
            raise SabaError(f"モーダル {modal_id} がありません。",
                            None, self.program.filename)
        values: dict[str, Any] = {}
        for field_decl in modal.fields:
            value = fields.get(field_decl.name, field_decl.default)
            if field_decl.required and not str(value).strip():
                raise SabaError(f"{field_decl.label} が必要です。",
                                field_decl.line, self.program.filename)
            if field_decl.min_length is not None and len(value) < field_decl.min_length:
                raise SabaError(
                    f"{field_decl.label} は{field_decl.min_length}文字以上"
                    "にしてください。", field_decl.line,
                    self.program.filename)
            if field_decl.max_length is not None and len(value) > field_decl.max_length:
                raise SabaError(
                    f"{field_decl.label} は{field_decl.max_length}文字以内"
                    "にしてください。", field_decl.line,
                    self.program.filename)
            values[field_decl.name] = sanitize_mentions(str(value))
        return await self._run_component_handler(
            "modal", modal_id, member, channel, guild, values)

    async def _run_component_handler(
            self, event: str, target_id: str, member: FakeMember,
            channel: FakeChannel, guild: FakeGuild,
            extra: dict[str, Any]) -> ExecutionResult:
        handler = next((h for h in self.program.handlers
                        if h.event == event and h.target_id == target_id), None)
        if handler is None:
            raise SabaError(f"on {event} {target_id} がありません。",
                            None, self.program.filename)
        interaction = FakeInteraction(member=member, channel=channel,
                                      guild=guild)
        message = FakeMessage(author=member, channel=channel, guild=guild)
        context: dict[str, Any] = {
            "interaction": interaction, "member": member, "author": member,
            "channel": channel, "guild": guild, "bot": self.bot_info,
            "message": message, "component": FakeComponent(id=target_id),
        }
        context.update(extra)
        runtime = Runtime(self.program, self.adapter, context, event,
                          store=self.store)
        result = await runtime.run_body(handler.body)
        self._register_sessions(result, member)
        return result


    def _validate_option_value(
        self, command: ast.Command, option: ast.Option, value: Any
    ) -> None:
        ok = {
            "string": isinstance(value, str),
            "number": isinstance(value, (int, float))
            and not isinstance(value, bool),
            "boolean": isinstance(value, bool),
            "member": isinstance(value, FakeMember),
            "channel": isinstance(value, FakeChannel),
            "voice_channel": isinstance(value, FakeChannel)
            and value.voice,
            "role": isinstance(value, FakeRole),
            "user": isinstance(value, FakeMember),
            "mentionable": isinstance(
                value, (FakeMentionable, FakeMember, FakeRole)),
            "attachment": isinstance(value, FakeAttachment),
        }[option.type_name]
        if not ok:
            raise SabaError(
                f"オプション {option.name} の値が型と合っていません。",
                option.line,
                self.program.filename,
            )
        if option.type_name == "number":
            if option.minimum is not None and value < option.minimum:
                raise SabaError(
                    f"オプション {option.name} は {option.minimum} 以上に"
                    "してください。",
                    option.line,
                    self.program.filename,
                )
            if option.maximum is not None and value > option.maximum:
                raise SabaError(
                    f"オプション {option.name} は {option.maximum} 以下に"
                    "してください。",
                    option.line,
                    self.program.filename,
                )
        if option.choices and value not in {
                choice.value for choice in option.choices}:
            raise SabaError(
                f"オプション {option.name} は選択肢の中から"
                "選んでください。",
                option.line,
                self.program.filename,
            )
        if option.type_name == "string":
            if (option.min_length is not None
                    and len(value) < option.min_length):
                raise SabaError(
                    f"オプション {option.name} は "
                    f"{option.min_length} 文字以上にしてください。",
                    option.line,
                    self.program.filename,
                )
            if (option.max_length is not None
                    and len(value) > option.max_length):
                raise SabaError(
                    f"オプション {option.name} は "
                    f"{option.max_length} 文字以内にしてください。",
                    option.line,
                    self.program.filename,
                )
        if option.type_name == "attachment":
            if (option.max_size is not None
                    and value.size > option.max_size):
                raise SabaError(
                    f"オプション {option.name} のファイルが大きすぎます"
                    f"（{option.max_size}バイトまで）。",
                    option.line,
                    self.program.filename,
                )
            if option.extensions:
                suffix = value.filename.rsplit(".", 1)[-1].lower() \
                    if "." in value.filename else ""
                if suffix not in option.extensions:
                    raise SabaError(
                        f"オプション {option.name} は "
                        + "、".join(option.extensions)
                        + " のファイルだけ受け付けます。",
                        option.line,
                        self.program.filename,
                    )
