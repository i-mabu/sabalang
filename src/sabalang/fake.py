# 📌 偽Discord環境
"""実Discordへ接続せず、イベントを流して検証するための環境。"""

import random
import threading
import weakref
import re
from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .checker import check_program
from .commands import (
    CooldownTracker,
    channel_notice,
    context_notice,
    cooldown_notice,
    normalize_autocomplete,
    registered_names,
    registration_options,
    split_prefix_args,
    sync_plan,
    usage_text,
)
from .commands import PERMISSION_NAMES
from .env_config import BOT_OWNER_NOTICE, is_bot_owner_id
from .errors import SabaError
from .media import (
    AUDIO_FILE_EXTENSIONS,
    DEFAULT_DOWNLOAD_SIZE,
    IMAGE_EXTENSIONS,
    MAX_ATTACHMENT_SIZE,
    SEND_EXTENSIONS,
    VIDEO_EXTENSIONS,
    LocalFile,
    extension_of,
    guess_content_type,
    image_info as media_image_info,
    make_image_bytes,
    frame_image_bytes,
    quote_image_bytes,
    overlay_image_bytes,
    process_image_bytes,
    validate_relative_path,
)
from .loader import ProgramReloader, load_program
from .logbook import redact
from .numfmt import canonical_json_dumps, canonical_json_loads
from .stt import Recording, Transcript
from .parser import parse_source
from .runtime import (
    Action,
    ExecutionResult,
    Runtime,
    embed_record,
    sanitize_mentions,
)
from .scheduling import advance_due, next_run
from .store import MemoryStore, SqliteStore, has_shared_store


# 📌 偽オブジェクト
@dataclass(slots=True)
class FakeRole:
    id: str = "600000000000000001"
    name: str = "member"
    color: str = "#99AAB5"
    position: int = 1
    managed: bool = False
    guild: Any = None
    deleted: bool = False
    hoist: bool = False
    mentionable: bool = False
    created_at: str = "2026-01-01T00:00:00+00:00"
    permissions: list[str] = field(default_factory=list)
    icon_url: str = ""
    unicode_emoji: str = ""
    is_default: bool = False
    members: list[Any] = field(default_factory=list)

    @property
    def mention(self) -> str:
        return f"<@&{self.id}>"

    @property
    def member_count(self) -> int:
        return len(self.members)


@dataclass(slots=True)
class FakePresence:
    status: str = "online"
    activity: str = ""
    activities: list[Any] = field(default_factory=list)
    member: Any = None
    guild: Any = None
    mobile_status: str = "offline"
    desktop_status: str = "online"
    web_status: str = "offline"


@dataclass(slots=True)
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
    global_name: str = ""
    nickname: str = ""
    avatar_url: str = ""
    created_at: str = "2025-01-01T00:00:00+00:00"
    status: str = "online"
    activity: str = ""
    activities: list[Any] = field(default_factory=list)
    pending: bool = False
    premium_since: str = ""
    timed_out_until: str = ""
    is_on_mobile: bool = False
    guild: Any = None
    dm_channel: Any = None
    suppress: bool = True
    speaker: bool = False
    voice_mute: bool = False
    voice_deaf: bool = False

    def __post_init__(self) -> None:
        if not self.global_name:
            self.global_name = self.display_name
        if self.nickname:
            self.display_name = self.nickname
        if not self.avatar_url:
            self.avatar_url = (
                "https://cdn.discordapp.com/embed/avatars/0.png")
        if self.activity and not self.activities:
            self.activities = [self.activity]

    @property
    def username(self) -> str:
        return self.name

    @property
    def nick(self) -> str:
        return self.nickname

    @nick.setter
    def nick(self, value: str) -> None:
        self.nickname = value

    @property
    def mention(self) -> str:
        return f"<@{self.id}>"

    @property
    def top_role(self) -> FakeRole | None:
        if not self.roles:
            return None
        return max(self.roles, key=lambda role: role.position)

    @property
    def role_count(self) -> int:
        return len(self.roles)

    @property
    def role_names(self) -> list[str]:
        return [role.name for role in self.roles]

    @property
    def color(self) -> str:
        top = self.top_role
        return top.color if top is not None else "#000000"

    @property
    def presence(self) -> FakePresence:
        return FakePresence(
            status=self.status, activity=self.activity,
            activities=list(self.activities), member=self,
            guild=self.guild,
            mobile_status="online" if self.is_on_mobile else "offline")


# 💡 user オプション用。メンバーとほぼ同じ形にする
@dataclass(slots=True)
class FakeUser(FakeMember):
    pass


@dataclass(slots=True)
class FakeAttachment:
    # 💡 attachment オプションと送信添付の両方を表す
    id: str = "700000000000000001"
    filename: str = "file.png"
    size: int = 1024
    content_type: str = "image/png"
    url: str = "https://cdn.discordapp.com/attachments/example/file.png"
    width: int = 0
    height: int = 0
    description: str = ""
    proxy_url: str = ""
    spoiler: bool = False
    ephemeral: bool = False
    duration_seconds: float = 0.0
    # 💡 偽環境だけが持つ仮想の中身（実接続では保持しない）
    data: bytes = field(default=b"", repr=False)

    def __post_init__(self) -> None:
        if not self.proxy_url:
            self.proxy_url = self.url
        if self.filename.startswith("SPOILER_"):
            self.spoiler = True
        if self.data and not self.size:
            self.size = len(self.data)

    @property
    def extension(self) -> str:
        return extension_of(self.filename).lstrip(".")

    @property
    def is_image(self) -> bool:
        return extension_of(self.filename) in IMAGE_EXTENSIONS

    @property
    def is_video(self) -> bool:
        return extension_of(self.filename) in VIDEO_EXTENSIONS

    @property
    def is_audio(self) -> bool:
        return extension_of(self.filename) in AUDIO_FILE_EXTENSIONS

    @property
    def is_gif(self) -> bool:
        return extension_of(self.filename) == ".gif"

    def __str__(self) -> str:
        return self.filename


@dataclass(slots=True)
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


@dataclass(slots=True)
class FakeChannel:
    id: str = "200000000000000001"
    name: str = "general"
    type: str = "text"
    topic: str = ""
    guild: Any = None
    deleted: bool = False
    messages: list[Any] = field(default_factory=list)
    position: int = 0
    category: Any = None
    parent: Any = None
    slowmode_delay: int = 0
    nsfw: bool = False
    created_at: str = "2026-01-01T00:00:00+00:00"
    members: list[Any] = field(default_factory=list)
    overwrites: list[dict[str, Any]] = field(default_factory=list)
    invites: list[Any] = field(default_factory=list)
    webhooks: list[Any] = field(default_factory=list)
    available_tags: list[Any] = field(default_factory=list)
    applied_tags: list[Any] = field(default_factory=list)
    default_sort_order: str = "latest_activity"
    default_layout: str = "not_set"
    require_tag: bool = False
    default_thread_slowmode: int = 0
    default_reaction_emoji: str = ""
    stage_instance: Any = None
    threads: list[Any] = field(default_factory=list)

    def __post_init__(self) -> None:
        if self.parent is not None and self.category is None:
            self.category = self.parent
        if self.category is not None and self.parent is None:
            self.parent = self.category

    @property
    def mention(self) -> str:
        return f"<#{self.id}>"

    @property
    def voice(self) -> bool:
        return self.type in {"voice", "stage_voice"}

    @property
    def category_id(self) -> str:
        return str(getattr(self.category, "id", "") or "")

    @property
    def member_count(self) -> int:
        return len(self.members)

    @property
    def jump_url(self) -> str:
        guild_id = str(getattr(self.guild, "id", "") or "@me")
        return f"https://discord.com/channels/{guild_id}/{self.id}"


@dataclass(slots=True)
class FakeThread(FakeChannel):
    type: str = "public_thread"
    owner: Any = None
    archived: bool = False
    locked: bool = False
    private: bool = False
    auto_archive_duration: int = 1440
    message_count: int = 0
    archived_at: str = ""
    members_count: int = 0
    pinned: bool = False
    invitable: bool = True
    starter_message: Any = None

    @property
    def tag_names(self) -> list[str]:
        return [str(getattr(tag, "name", tag))
                for tag in self.applied_tags]

    @property
    def member_count(self) -> int:  # type: ignore[override]
        return max(len(self.members), self.members_count)


@dataclass(slots=True)
class FakeTrack:
    title: str = ""
    kind: str = ""  # 💡 play / speak


@dataclass(slots=True)
class FakeInvite:
    code: str = "saba0001"
    channel: Any = None
    guild: Any = None
    inviter: Any = None
    uses: int = 0
    max_uses: int = 0
    max_age: int = 86400
    temporary: bool = False
    created_at: str = "2026-01-01T00:00:00+00:00"
    expires_at: str = ""
    deleted: bool = False

    @property
    def url(self) -> str:
        return f"https://discord.gg/{self.code}"

    def __str__(self) -> str:
        return self.url


@dataclass(slots=True)
class FakeEmoji:
    id: str = "800000000000000001"
    name: str = "saba"
    url: str = "https://cdn.discordapp.com/emojis/800000000000000001.png"
    animated: bool = False
    available: bool = True
    managed: bool = False
    require_colons: bool = True
    created_at: str = "2026-01-01T00:00:00+00:00"
    guild: Any = None
    roles: list[Any] = field(default_factory=list)
    deleted: bool = False

    @property
    def mention(self) -> str:
        prefix = "a" if self.animated else ""
        return f"<{prefix}:{self.name}:{self.id}>"


@dataclass(slots=True)
class FakeSticker:
    id: str = "810000000000000001"
    name: str = "saba"
    description: str = ""
    format: str = "png"
    url: str = "https://cdn.discordapp.com/stickers/810000000000000001.png"
    available: bool = True
    tags: str = ""
    emoji: str = ""
    guild: Any = None
    deleted: bool = False


@dataclass(slots=True)
class FakeScheduledEvent:
    id: str = "820000000000000001"
    name: str = "イベント"
    description: str = ""
    location: str = ""
    channel: Any = None
    guild: Any = None
    creator: Any = None
    start_at: str = "2026-01-02T00:00:00+00:00"
    end_at: str = ""
    status: str = "scheduled"
    entity_type: str = "external"
    user_count: int = 0
    cover_url: str = ""
    created_at: str = "2026-01-01T00:00:00+00:00"
    privacy_level: str = "guild_only"
    deleted: bool = False

    @property
    def url(self) -> str:
        guild_id = str(getattr(self.guild, "id", "") or "")
        return (f"https://discord.com/events/{guild_id}/{self.id}"
                if guild_id else "")


@dataclass(slots=True)
class FakeAutoModRule:
    id: str = "830000000000000001"
    name: str = "AutoMod"
    guild: Any = None
    enabled: bool = True
    event_type: str = "message_send"
    trigger_type: str = "keyword"
    actions: list[Any] = field(default_factory=list)
    exempt_role_ids: list[str] = field(default_factory=list)
    exempt_channel_ids: list[str] = field(default_factory=list)
    keywords: list[str] = field(default_factory=list)
    regex_patterns: list[str] = field(default_factory=list)
    presets: list[str] = field(default_factory=list)
    allow_list: list[str] = field(default_factory=list)
    mention_limit: int = 0
    mention_raid_protection: bool = False
    creator: Any = None
    deleted: bool = False


@dataclass(slots=True)
class FakeAutoModExecution:
    rule_id: str = "830000000000000001"
    rule_name: str = "AutoMod"
    action_type: str = "block_message"
    member: Any = None
    channel: Any = None
    guild: Any = None
    message_id: str = ""
    content: str = ""
    matched_keyword: str = ""
    matched_content: str = ""
    alert_message_id: str = ""

    @property
    def user(self) -> Any:
        return self.member


@dataclass(slots=True)
class FakeAuditLogEntry:
    id: str = "840000000000000001"
    action: str = "channel_update"
    category: str = "update"
    user: Any = None
    target_id: str = ""
    target_type: str = ""
    reason: str = ""
    created_at: str = "2026-01-01T00:00:00+00:00"
    guild: Any = None

    @property
    def member(self) -> Any:
        return self.user



@dataclass(slots=True)
class FakeForumTag:
    id: str = "860000000000000001"
    name: str = "質問"
    emoji: str = ""
    moderated: bool = False
    channel: Any = None
    guild: Any = None
    deleted: bool = False

    def __str__(self) -> str:
        return self.name


@dataclass(slots=True)
class FakeStageInstance:
    id: str = "870000000000000001"
    topic: str = "ステージ"
    privacy_level: str = "guild_only"
    channel: Any = None
    guild: Any = None
    scheduled_event: Any = None
    deleted: bool = False

    def __str__(self) -> str:
        return self.topic


@dataclass(slots=True)
class FakeSoundboardSound:
    id: str = "880000000000000001"
    name: str = "saba"
    volume: float = 1.0
    emoji: str = ""
    url: str = ""
    available: bool = True
    created_at: str = "2026-01-01T00:00:00+00:00"
    guild: Any = None
    creator: Any = None
    deleted: bool = False

    def __str__(self) -> str:
        return self.name

@dataclass(slots=True)
class FakeWebhook:
    # 💡 URLとトークンは秘密情報のため保持しない
    id: str = "850000000000000001"
    name: str = "webhook"
    channel: Any = None
    guild: Any = None
    avatar_url: str = ""
    created_at: str = "2026-01-01T00:00:00+00:00"
    type: str = "incoming"
    deleted: bool = False

    def __str__(self) -> str:
        return self.name


@dataclass(slots=True)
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
    description: str = ""
    icon_url: str = ""
    banner_url: str = ""
    splash_url: str = ""
    discovery_splash_url: str = ""
    system_channel_flags: list[str] = field(default_factory=list)
    created_at: str = "2025-01-01T00:00:00+00:00"
    premium_tier: int = 0
    boost_count: int = 0
    emojis: list[FakeEmoji] = field(default_factory=list)
    stickers: list[FakeSticker] = field(default_factory=list)
    threads: list[FakeThread] = field(default_factory=list)
    invites: list[FakeInvite] = field(default_factory=list)
    webhooks: list[FakeWebhook] = field(default_factory=list)
    scheduled_events: list[FakeScheduledEvent] = field(
        default_factory=list)
    automod_rules: list[FakeAutoModRule] = field(default_factory=list)
    audit_log_entries: list[FakeAuditLogEntry] = field(
        default_factory=list)
    soundboard_sounds: list[FakeSoundboardSound] = field(
        default_factory=list)
    stage_instances: list[FakeStageInstance] = field(
        default_factory=list)
    afk_channel: Any = None
    afk_timeout: int = 300
    system_channel: Any = None
    rules_channel: Any = None
    public_updates_channel: Any = None
    verification_level: str = "none"
    default_notifications: str = "all_messages"
    explicit_content_filter: str = "disabled"
    preferred_locale: str = "ja"
    premium_progress_bar_enabled: bool = False
    features: list[str] = field(default_factory=list)
    # 💡 Bot自身が退出したかどうか（leave_guild の反映先）
    left: bool = False
    leave_reason: str = ""

    def __post_init__(self) -> None:
        self.sync()

    def sync(self) -> None:
        """配下オブジェクトへサーバー参照とロール所属をそろえる。"""
        for channel in self.channels:
            if channel.guild is None:
                channel.guild = self
        for role in self.roles:
            if role.guild is None:
                role.guild = self
        for member in self.members:
            if member.guild is None:
                member.guild = self
            for role in member.roles:
                if role.guild is None:
                    role.guild = self
                if not _has_member(role.members, member):
                    role.members.append(member)
        for thread in self.threads:
            if thread.guild is None:
                thread.guild = self
        for collection in (self.emojis, self.stickers,
                           self.scheduled_events, self.automod_rules,
                           self.audit_log_entries,
                           self.soundboard_sounds,
                           self.stage_instances):
            for item in collection:
                if getattr(item, "guild", None) is None:
                    item.guild = self
        for channel in self.channels:
            for tag in channel.available_tags:
                if getattr(tag, "channel", None) is None:
                    tag.channel = channel
                if getattr(tag, "guild", None) is None:
                    tag.guild = self

    @property
    def role_count(self) -> int:
        return len([r for r in self.roles if not r.deleted])

    @property
    def channel_count(self) -> int:
        return len([c for c in self.channels if not c.deleted])

    @property
    def emoji_count(self) -> int:
        return len(self.emojis)

    @property
    def sticker_count(self) -> int:
        return len(self.stickers)

    @property
    def categories(self) -> list[FakeChannel]:
        return [c for c in self.channels
                if c.type == "category" and not c.deleted]

    @property
    def text_channels(self) -> list[FakeChannel]:
        return [c for c in self.channels
                if c.type in {"text", "news"} and not c.deleted]

    @property
    def voice_channels(self) -> list[FakeChannel]:
        return [c for c in self.channels
                if c.type in {"voice", "stage_voice"} and not c.deleted]

    @property
    def forums(self) -> list[FakeChannel]:
        return [c for c in self.channels
                if c.type in {"forum", "media"} and not c.deleted]

    @property
    def stage_channels(self) -> list[FakeChannel]:
        return [c for c in self.channels
                if c.type == "stage_voice" and not c.deleted]


@dataclass(slots=True)
class FakePollAnswer:
    text: str = ""
    emoji: str | None = None
    votes: int = 0
    id: int = 1


@dataclass(slots=True)
class FakePoll:
    question: str = ""
    answers: list[FakePollAnswer] = field(default_factory=list)
    multiple: bool = False
    duration_hours: int = 24
    expires_at: str = ""
    finalized: bool = False

    @property
    def total_votes(self) -> int:
        return sum(answer.votes for answer in self.answers)

    @property
    def answer_count(self) -> int:
        return len(self.answers)

    @property
    def victor(self) -> str:
        if not self.answers or self.total_votes == 0:
            return ""
        return max(self.answers, key=lambda a: a.votes).text


@dataclass(slots=True)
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
    created_at: str = "2026-01-01T00:00:00+00:00"
    edited_at: str = ""
    reference: Any = None
    mentions: list[Any] = field(default_factory=list)
    role_mentions: list[Any] = field(default_factory=list)
    channel_mentions: list[Any] = field(default_factory=list)
    mention_everyone: bool = False
    type: str = "default"
    system: bool = False
    tts: bool = False
    webhook_id: str = ""
    embeds: list[dict[str, Any]] = field(default_factory=list)
    poll: FakePoll | None = None
    layout: dict[str, Any] | None = None
    components: list[dict[str, Any]] = field(default_factory=list)
    crossposted: bool = False
    # 💡 silent修飾で通知なし送信されたかどうか
    silent: bool = False
    stickers: list[Any] = field(default_factory=list)
    # 💡 絵文字ごとのリアクションしたユーザー
    reaction_users: dict[str, list[Any]] = field(default_factory=dict)

    # 💡 埋め込みは実接続と同じ平らなレコードへそろえる
    def __post_init__(self) -> None:
        self.embeds = [embed_record(e) for e in self.embeds or []]

    @property
    def jump_url(self) -> str:
        return (f"https://discord.com/channels/{self.guild.id}/"
                f"{self.channel.id}/{self.id}")

    @property
    def clean_content(self) -> str:
        return self.content

    @property
    def edited(self) -> bool:
        return bool(self.edited_at)

    @property
    def reference_id(self) -> str:
        return str(getattr(self.reference, "id", "") or "")

    @property
    def attachment_count(self) -> int:
        return len(self.attachments)

    @property
    def embed_count(self) -> int:
        return len(self.embeds)

    @property
    def reaction_count(self) -> int:
        return len(self.reactions)

    @property
    def sticker_count(self) -> int:
        return len(self.stickers)

    @property
    def mention_count(self) -> int:
        return len(self.mentions)


@dataclass(slots=True)
class FakeReaction:
    emoji: str = "👍"
    count: int = 1
    message: FakeMessage = field(default_factory=FakeMessage)
    member: FakeMember = field(default_factory=FakeMember)
    channel: FakeChannel = field(default_factory=FakeChannel)
    guild: FakeGuild = field(default_factory=FakeGuild)
    emoji_id: str = ""
    emoji_name: str = ""
    animated: bool = False
    custom: bool = False
    me: bool = False

    def __post_init__(self) -> None:
        match = re.fullmatch(
            r"<(a)?:([A-Za-z0-9_]+):(\d+)>", self.emoji or "")
        if match:
            self.animated = bool(match.group(1))
            self.emoji_name = self.emoji_name or match.group(2)
            self.emoji_id = self.emoji_id or match.group(3)
            self.custom = True
        elif not self.emoji_name:
            self.emoji_name = self.emoji


@dataclass(slots=True)
class FakeVoiceState:
    channel: FakeChannel | None = None
    self_mute: bool = False
    self_deaf: bool = False
    mute: bool = False
    deaf: bool = False
    streaming: bool = False
    video: bool = False
    suppress: bool = False
    requested_to_speak_at: str = ""


@dataclass(slots=True)
class FakeInteraction:
    member: FakeMember = field(default_factory=FakeMember)
    channel: FakeChannel = field(default_factory=FakeChannel)
    guild: FakeGuild = field(default_factory=FakeGuild)
    id: str = "500000000000000001"

    @property
    def author(self) -> FakeMember:
        return self.member


@dataclass(slots=True)
class FakeComponent:
    id: str = ""


# 💡 プレフィックス引数の変換失敗を表す印
_PREFIX_INVALID = object()


# 📌 イベントループを閉じる（後始末用）
def _close_loop(loop: Any) -> None:
    if loop is not None and not loop.is_closed():
        try:
            loop.close()
        except RuntimeError:
            pass


# 📌 メンバー所属の確認
def _has_member(members: list[Any], member: Any) -> bool:
    # 💡 dataclass の全体比較は重いため、同一物かID一致で見る
    member_id = getattr(member, "id", None)
    return any(known is member or getattr(known, "id", None) == member_id
               for known in members)


@dataclass(slots=True)
class FakeBotInfo:
    name: str = ""
    id: str = "100000000000000000"
    avatar_url: str = ""
    status: str = "online"
    activity: str = ""
    shard_count: int = 1
    shard_ids: list[int] = field(default_factory=list)
    timezone: str = "Asia/Tokyo"
    # 💡 Gateway 遅延（ミリ秒）。偽Discordでは決定的な既定値で、
    # テストから fake.bot_info.ping へ代入して変えられる
    ping: float = 42.0
    # 💡 稼働時間の基準。FakeDiscord が偽の時計へつなぐ
    _uptime_offset: float = field(default=0.0, repr=False)
    _now_source: Any = field(default=None, repr=False)

    @property
    def mention(self) -> str:
        return f"<@{self.id}>"

    @property
    def uptime(self) -> float:
        """起動からの経過秒数（advance_time で進む）。"""
        elapsed = self._now_source() if self._now_source else 0.0
        return self._uptime_offset + elapsed

    @uptime.setter
    def uptime(self, value: float) -> None:
        elapsed = self._now_source() if self._now_source else 0.0
        self._uptime_offset = float(value) - elapsed


class _RecordingAdapter:
    """送信内容を記録するだけのアダプタ。"""

    def __init__(self) -> None:
        self.actions: list[Action] = []
        # 💡 サーバーごとの音声状態
        self.voice_states: dict[str, dict[str, Any]] = {}
        # 💡 チャンネルごとのメッセージ履歴（古い順）
        self.histories: dict[str, list[FakeMessage]] = {}
        # 💡 履歴の重複確認用索引（全件走査を避ける）
        self._history_ids: dict[str, set[str]] = {}
        self._channel_message_ids: dict[int, tuple[int, set[str]]] = {}
        self.current_channel: Any = None
        self.current_guild: Any = None
        self.current_author: Any = None
        self.bot_member = FakeMember(
            id="100000000000000000", name="sabalang",
            display_name="SabaLang", bot=True,
            permissions=set(PERMISSION_NAMES))
        # 💡 Botフォルダ内の仮想ファイル（パス→中身）
        self.files: dict[str, bytes] = {}
        self._next_recording = 0
        self._next_message_id = 400000000000000100
        # 💡 インタラクションの応答状態（defer / followup の確認用）
        self.deferred = False
        self.responded = False
        # 💡 Bot自身のプレゼンスとDM・招待・Webhookの採番
        self.presence: dict[str, Any] = {
            "status": "online", "activity": "", "text": "", "url": ""}
        self.bot_info: Any = None
        # 💡 環境変数の偽の読み取り元（既定は空。実環境は読まない）
        self.environ: dict[str, str] = {}
        self.dm_channels: dict[str, FakeChannel] = {}
        self._next_invite = 0
        self._next_webhook_id = 850000000000000100
        self._next_channel_id = 200000000000000100
        self._next_role_id = 600000000000000100
        self._next_thread_id = 200000000000001000
        self._next_tag_id = 860000000000000100
        self._next_stage_id = 870000000000000100
        self._next_sound_id = 880000000000000100
        self._next_event_id = 820000000000000100
        self._next_rule_id = 830000000000000100
        self._next_emoji_id = 800000000000000100
        self._next_sticker_id = 810000000000000100
        # 💡 外部HTTPのスタブと記録（認証情報は伏せて記録する）
        self.http_stubs: dict[tuple[str, str], dict[str, Any]] = {}
        self.http_requests: list[dict[str, Any]] = []
        # 💡 実行ログ（execution_log enabled のときだけ入る）
        self.execution_logs: list[str] = []
        # 💡 話者一覧のスタブ（未設定なら未設定エラー）
        self.tts_speakers_stub: list[dict[str, Any]] | None = None
        # 💡 外部コマンドのスタブ（名前→結果レコード）。
        # 偽Discordでは実コマンドを実行しない
        self.external_stubs: dict[str, Any] = {}
        self.external_calls: list[dict[str, Any]] = []
        self.clock_now: Any = None

    def set_context(self, context: dict[str, Any]) -> None:
        self.current_channel = context.get("channel")
        self.current_guild = context.get("guild")
        self.current_author = context.get("author") or context.get("member")
        self.deferred = False
        self.responded = False

    # 📌 履歴への登録
    def register_message(self, message: FakeMessage) -> FakeMessage:
        channel_id = str(getattr(message.channel, "id", "") or "")
        history = self.histories.setdefault(channel_id, [])
        known_ids = self._history_ids.get(channel_id)
        if known_ids is None or len(known_ids) != len(history):
            # 💡 外から履歴を差し替えられた場合に備えて作り直す
            known_ids = {known.id for known in history}
            self._history_ids[channel_id] = known_ids
        if message.id not in known_ids:
            history.append(message)
            known_ids.add(message.id)
        channel_messages = getattr(message.channel, "messages", None)
        if isinstance(channel_messages, list):
            cached = self._channel_message_ids.get(id(channel_messages))
            if cached is None or cached[0] != len(channel_messages):
                channel_ids = {known.id for known in channel_messages}
            else:
                channel_ids = cached[1]
            if message.id not in channel_ids:
                channel_messages.append(message)
                channel_ids.add(message.id)
            self._channel_message_ids[id(channel_messages)] = (
                len(channel_messages), channel_ids)
        return message

    def _sent_message(self, payload: dict[str, Any], channel: Any,
                      guild: Any = None,
                      register: bool = True) -> FakeMessage:
        self._next_message_id += 1
        poll = None
        if payload.get("poll"):
            data = payload["poll"]
            poll = FakePoll(
                question=data["question"],
                answers=[FakePollAnswer(
                    text=answer["text"], emoji=answer.get("emoji"),
                    id=index + 1)
                    for index, answer in enumerate(data["answers"])],
                multiple=bool(data.get("multiple")),
                duration_hours=int(data.get("duration_hours", 24)))
        message = FakeMessage(
            content=payload.get("content", ""),
            author=self.bot_member,
            channel=channel if isinstance(channel, FakeChannel)
            else FakeChannel(id=str(getattr(channel, "id", "") or ""),
                             name="dm", type="private"),
            guild=guild or self.current_guild or FakeGuild(),
            id=str(self._next_message_id),
            is_self=True,
            reference=payload.get("reference"),
            embeds=list(payload["embeds"]) if payload.get("embeds") else [],
            poll=poll,
            layout=payload.get("layout"),
            components=(list(payload["components"])
                        if payload.get("components") else []),
            attachments=(self._fake_attachments(payload)
                         if payload.get("attachments") else []),
            stickers=(list(payload["stickers"])
                      if payload.get("stickers") else []),
            silent=bool(payload.get("silent", False)),
        )
        payload["message"] = message
        if register:
            return self.register_message(message)
        return message

    def _fake_attachments(self, payload: dict[str, Any]
                          ) -> list[FakeAttachment]:
        result: list[FakeAttachment] = []
        for entry in payload.get("attachments", []) or []:
            source = entry.get("source")
            data = b""
            if isinstance(source, LocalFile):
                data = source.data or self.files.get(source.path, b"")
            elif isinstance(source, FakeAttachment):
                data = source.data
            elif entry.get("path"):
                data = self.files.get(str(entry["path"]), b"")
            filename = str(entry.get("filename", "file"))
            result.append(FakeAttachment(
                id=str(700000000000000100 + len(result)
                       + self._next_message_id % 1000),
                filename=filename,
                size=int(entry.get("size", 0) or len(data)),
                content_type=guess_content_type(filename),
                url=("https://cdn.discordapp.com/attachments/"
                     f"example/{filename}"),
                description=str(entry.get("description", "") or ""),
                spoiler=bool(entry.get("spoiler")),
                data=data))
        return result

    def _payload_action(self, kind: str, payload: Any,
                        channel: Any = None,
                        ephemeral: bool = False) -> dict[str, Any]:
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [], "components": []}
        self.actions.append(Action(
            kind=kind, text=payload.get("content", ""),
            ephemeral=ephemeral,
            silent=bool(payload.get("silent", False)),
            channel=channel,
            embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload))
        return payload

    def reply(self, payload: Any,
              ephemeral: bool = False) -> FakeMessage:
        payload = self._payload_action("reply", payload,
                                       ephemeral=ephemeral)
        self.responded = True
        return self._sent_message(
            payload, self.current_channel or FakeChannel(),
            register=not ephemeral)

    def followup(self, payload: Any,
                 ephemeral: bool = False) -> FakeMessage:
        if not (self.deferred or self.responded):
            raise SabaError(
                "followup の前に defer か reply が必要です。")
        payload = self._payload_action("followup", payload,
                                       ephemeral=ephemeral)
        self.responded = True
        return self._sent_message(
            payload, self.current_channel or FakeChannel(),
            register=not ephemeral)

    def defer(self, ephemeral: bool = False,
              thinking: bool = False) -> None:
        if self.deferred or self.responded:
            raise SabaError("defer は最初の応答として1回だけ使えます。")
        self.deferred = True
        self.actions.append(Action(
            kind="defer", ephemeral=ephemeral,
            details={"thinking": thinking}))

    def send(self, channel: Any, payload: Any) -> FakeMessage:
        payload = self._payload_action("send", payload, channel=channel)
        return self._sent_message(payload, channel)

    def execution_log(self, text: str) -> None:
        self.execution_logs.append(text)

    def tts_speakers(self) -> list[dict[str, Any]]:
        if self.tts_speakers_stub is None:
            raise SabaError(
                "読み上げエンジンが設定されていません。"
                "話者一覧を取得するには環境変数 SABA_TTS_URL"
                "（例: http://127.0.0.1:50021）を"
                "設定してください。")
        return [dict(item) for item in self.tts_speakers_stub]

    def run_external(self, decl: Any, args: list[str],
                     input_text: str,
                     timeout_seconds: float | None) -> dict[str, Any]:
        # 💡 偽Discordでは実コマンドを実行せず、スタブだけを返す
        self.external_calls.append({
            "name": decl.name, "args": list(args),
            "input": input_text})
        stub = self.external_stubs.get(decl.name)
        if stub is None:
            raise SabaError(
                f"外部コマンド {decl.name} は dry-run / テストでは"
                "実行しません。偽Discordの external_stubs へ"
                "結果を用意してください。")
        if callable(stub):
            return dict(stub(list(args), input_text))
        return dict(stub)

    def update(self, payload: Any) -> None:
        payload = self._payload_action("update", payload)
        self.responded = True

    def edit_message(self, message: Any, payload: Any) -> None:
        payload = self._payload_action("edit_message", payload)
        message.content = payload.get("content", "")
        message.embeds = [
            embed_record(e) for e in payload.get("embeds", [])]
        message.layout = payload.get("layout")
        message.components = list(payload.get("components", []))
        if payload.get("clear_attachments"):
            message.attachments = []
        elif payload.get("attachments"):
            message.attachments = self._fake_attachments(payload)
        message.edited_at = "2026-01-01T00:00:01+00:00"
        payload["message"] = message

    def typing(self, channel: Any) -> None:
        self.actions.append(Action(
            kind="typing", channel=channel, target=channel))

    def show_modal(self, modal: dict[str, Any]) -> None:
        self.responded = True
        self.actions.append(Action(kind="modal", modal=modal))

    def disable_components(self) -> None:
        self.actions.append(Action(kind="disable"))

    def log(self, text: str, level: str = "info") -> None:
        self.actions.append(Action(
            kind="log", text=text, details={"level": level}))

    def http_request(self, prepared: dict[str, Any]) -> dict[str, Any]:
        """外部HTTPのスタブ応答を返す。実通信はしない。"""

        headers = {
            str(k): ("***" if str(k).lower() in {
                "authorization", "cookie", "x-api-key"} else str(v))
            for k, v in (prepared.get("headers") or {}).items()}
        body = prepared.get("body")
        self.http_requests.append({
            "method": prepared["method"], "url": prepared["url"],
            "headers": headers,
            "body": redact(body.decode("utf-8", errors="replace"))
            if isinstance(body, bytes) else "",
        })
        stub = self.http_stubs.get(
            (prepared["method"], prepared["url"]))
        if stub is None:
            stub = self.http_stubs.get(("", prepared["url"]))
        if stub is None:
            return {
                "status": 404, "ok": False, "headers": {},
                "text": "", "json": None, "url": prepared["url"],
                "bytes": 0,
            }
        status = int(stub.get("status", 200))
        response_headers = {
            str(k).lower(): str(v)
            for k, v in (stub.get("headers") or {}).items()}
        if stub.get("json") is not None:
            response_text = canonical_json_dumps(stub["json"])
            response_headers.setdefault(
                "content-type", "application/json")
            # 💡 大きな整数は実行値として倍精度へ丸める
            parsed = canonical_json_loads(response_text)
        else:
            response_text = str(stub.get("text", ""))
            parsed = None
            if response_text.lstrip()[:1] in {"{", "["}:
                try:
                    parsed = canonical_json_loads(response_text)
                except ValueError:
                    parsed = None
        size = len(response_text.encode("utf-8"))
        if size > int(prepared.get("max_bytes", 262144)):
            raise SabaError(
                "http の応答が上限（"
                f"{prepared.get('max_bytes')}バイト）を超えました。")
        return {
            "status": status, "ok": 200 <= status < 300,
            "headers": response_headers, "text": response_text,
            "json": parsed, "url": prepared["url"], "bytes": size,
        }

    # 📌 履歴取得と一括削除
    def _history(self, channel: Any) -> list[FakeMessage]:
        channel_id = str(getattr(channel, "id", "") or "")
        history = self.histories.get(channel_id)
        if history is None:
            history = list(getattr(channel, "messages", []) or [])
            self.histories[channel_id] = history
            self._history_ids[channel_id] = {
                known.id for known in history}
        return history

    def fetch_message(self, channel: Any,
                      message_id: str) -> FakeMessage | None:
        for message in self._history(channel):
            if message.id == str(message_id) and not message.deleted:
                return message
        return None

    def fetch_messages(self, channel: Any, limit: int,
                       options: dict[str, Any]) -> list[FakeMessage]:
        messages = [m for m in self._history(channel) if not m.deleted]
        before = options.get("before")
        after = options.get("after")
        if before is not None:
            messages = [m for m in messages
                        if int(m.id) < int(getattr(before, "id", 0))]
        if after is not None:
            messages = [m for m in messages
                        if int(m.id) > int(getattr(after, "id", 0))]
        # 💡 絞り込みがあるときは新しい順に最大200件を走査する
        scan = 200 if (options.get("from")
                       or options.get("contains")) else limit
        messages = list(reversed(messages))[:scan]
        sender = options.get("from")
        if sender is not None:
            messages = [m for m in messages
                        if m.author.id == str(getattr(sender, "id", ""))]
        contains = options.get("contains")
        if contains:
            messages = [m for m in messages if contains in m.content]
        # 💡 新しい順に返す
        return messages[:limit]

    def purge_messages(self, channel: Any,
                       options: dict[str, Any]) -> int:
        limit = int(options["limit"])
        # 💡 limit は走査件数の上限でもある（実Discordの purge と同じ）
        candidates = self.fetch_messages(channel, limit, {
            key: options[key] for key in ("before", "after")
            if key in options})
        deleted = 0
        for message in candidates:
            sender = options.get("from")
            if sender is not None and message.author.id != str(
                    getattr(sender, "id", "")):
                continue
            contains = options.get("contains")
            if contains and contains not in message.content:
                continue
            # 💡 ピン留めは安全側として残す
            if message.pinned:
                continue
            message.deleted = True
            deleted += 1
        self._record("purge_messages", channel,
                     {**options, "deleted_count": deleted},
                     text=str(deleted))
        return deleted

    def end_poll(self, message: Any, options: dict[str, Any]) -> None:
        if getattr(message, "poll", None) is not None:
            message.poll.finalized = True
        self._record("end_poll", message, options)

    # 📌 サーバー管理操作（偽の状態へ反映する）
    def _record(self, kind: str, target: Any, options: dict[str, Any],
                text: str = "") -> None:
        self.actions.append(Action(
            kind=kind, text=text, target=target,
            reason=str(options.get("reason", "")), details=dict(options)))

    def leave_guild(self, guild: Any,
                    options: dict[str, Any]) -> None:
        # 💡 実Discordへは接続せず、退出した状態だけを記録する
        guild.left = True
        guild.leave_reason = str(options.get("reason", ""))
        self._record("leave_guild", guild, options,
                     text=str(getattr(guild, "name", "") or ""))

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
        if not _has_member(role.members, member):
            role.members.append(member)
        self._record("add_role", member, options, text=role.name)

    def remove_role(self, member: Any, role: Any,
                    options: dict[str, Any]) -> None:
        if role in member.roles:
            member.roles.remove(role)
        if _has_member(role.members, member):
            role.members.remove(member)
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
        users = message.reaction_users.setdefault(emoji, [])
        if all(user.id != self.bot_member.id for user in users):
            users.append(self.bot_member)
        self._record("add_reaction", message, options, text=emoji)

    def remove_reaction(self, message: Any, emoji: str,
                        options: dict[str, Any]) -> None:
        users = message.reaction_users.get(emoji, [])
        message.reaction_users[emoji] = [
            user for user in users if user.id != self.bot_member.id]
        if not message.reaction_users[emoji] and (
                emoji in message.reactions):
            message.reactions.remove(emoji)
        self._record("remove_reaction", message, options, text=emoji)

    def clear_reactions(self, message: Any, options: dict[str, Any]) -> None:
        message.reactions.clear()
        message.reaction_users.clear()
        self._record("clear_reactions", message, options)

    def remove_user_reaction(self, message: Any, emoji: str,
                             member: Any,
                             options: dict[str, Any]) -> None:
        users = message.reaction_users.get(emoji, [])
        message.reaction_users[emoji] = [
            user for user in users
            if str(getattr(user, "id", "")) != str(
                getattr(member, "id", ""))]
        if not message.reaction_users[emoji] and (
                emoji in message.reactions):
            message.reactions.remove(emoji)
        self._record("remove_user_reaction", message, options,
                     text=emoji)

    def clear_reaction(self, message: Any, emoji: str,
                       options: dict[str, Any]) -> None:
        if emoji in message.reactions:
            message.reactions.remove(emoji)
        message.reaction_users.pop(emoji, None)
        self._record("clear_reaction", message, options, text=emoji)

    def reaction_users(self, message: Any, emoji: str,
                       limit: int) -> list[Any]:
        users = getattr(message, "reaction_users", {}).get(emoji, [])
        return list(users)[:limit]

    def resolve_emoji(self, guild: Any, text: str) -> str:
        if text.startswith("<"):
            return text
        name = text.strip(":")
        for emoji in getattr(guild, "emojis", []) or []:
            if not getattr(emoji, "deleted", False) and name in {
                    str(getattr(emoji, "id", "")),
                    str(getattr(emoji, "name", ""))}:
                return str(getattr(emoji, "mention", text))
        if text.startswith(":") and text.endswith(":"):
            raise SabaError(
                f"カスタム絵文字 {name} が見つかりません。"
                "list_emojis で確認してください。")
        return text

    def resolve_sticker(self, guild: Any, value: Any) -> Any:
        if not isinstance(value, str):
            return value
        for sticker in getattr(guild, "stickers", []) or []:
            if not getattr(sticker, "deleted", False) and value in {
                    str(getattr(sticker, "id", "")),
                    str(getattr(sticker, "name", ""))}:
                return sticker
        raise SabaError(
            f"ステッカー {value} が見つかりません。"
            "list_stickers で確認してください。")

    def send_sticker(self, channel: Any, sticker: Any,
                     options: dict[str, Any]) -> None:
        payload: dict[str, Any] = {
            "content": "", "embeds": [], "components": [],
            "attachments": [], "stickers": [sticker],
            "media_urls": []}
        self.actions.append(Action(
            kind="send_sticker",
            text=str(getattr(sticker, "name", sticker)),
            channel=channel, target=channel, payload=payload,
            reason=str(options.get("reason", "")),
            details=dict(options)))
        self._sent_message(payload, channel)

    def send_dm(self, member: Any, payload: Any) -> None:
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [], "components": []}
        self.actions.append(Action(
            kind="send_dm", text=payload.get("content", ""),
            silent=bool(payload.get("silent", False)),
            channel=member, target=member,
            embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload))
        self._sent_message(payload, self._dm_channel(member))

    # 📌 メンバー・ロール・チャンネル操作（偽の状態へ反映する）
    def apply_presence(self, status: str, activity: str, text: str,
                       url: str = "") -> None:
        self.presence = {"status": status, "activity": activity,
                         "text": text, "url": url}
        shown = text if activity and activity != "none" else ""
        self.bot_member.status = status
        self.bot_member.activity = shown
        self.bot_member.activities = [shown] if shown else []
        if self.bot_info is not None:
            self.bot_info.status = status
            self.bot_info.activity = shown

    def set_presence(self, status: str, activity: str, text: str,
                     url: str = "") -> None:
        self.apply_presence(status, activity, text, url)
        self._record("set_presence", self.bot_member,
                     {"status": status, "activity": activity,
                      "text": text, "url": url}, text=text)

    def set_nickname(self, member: Any, nickname: str,
                     options: dict[str, Any]) -> None:
        member.nickname = nickname
        member.display_name = nickname or (
            getattr(member, "global_name", "") or member.name)
        self._record("set_nickname", member, options, text=nickname)

    def edit_role(self, role: Any, options: dict[str, Any]) -> None:
        for key in ("name", "color", "position", "hoist",
                    "mentionable", "permissions"):
            if key in options:
                setattr(role, key, options[key])
        self._record("edit_role", role, options,
                     text=str(options.get("name", "")))

    def edit_channel(self, channel: Any,
                     options: dict[str, Any]) -> None:
        for key in ("name", "topic", "position", "slowmode_delay",
                    "nsfw", "default_sort_order", "default_layout",
                    "require_tag", "default_thread_slowmode",
                    "default_reaction_emoji"):
            if key in options:
                setattr(channel, key, options[key])
        if "category" in options:
            channel.category = options["category"]
            channel.parent = options["category"]
        recorded = {k: v for k, v in options.items() if k != "category"}
        recorded["category_id"] = str(getattr(
            options.get("category"), "id", "") or "")
        self._record("edit_channel", channel, recorded,
                     text=str(options.get("name", "")))

    def set_channel_overwrite(self, channel: Any, target: Any,
                              options: dict[str, Any]) -> None:
        target_id = str(getattr(target, "id", "") or "")
        kind = str(getattr(target, "kind", "") or "")
        if not kind:
            mention = str(getattr(target, "mention", "") or "")
            kind = "role" if mention.startswith("<@&") else "member"
        entry = {
            "target_id": target_id, "target_type": kind,
            "target_name": str(getattr(target, "name", "") or ""),
            "allow": list(options.get("allow", [])),
            "deny": list(options.get("deny", [])),
        }
        channel.overwrites = [
            item for item in channel.overwrites
            if item.get("target_id") != target_id]
        channel.overwrites.append(entry)
        self._record("set_channel_overwrite", channel, options,
                     text=entry["target_name"])

    def clear_channel_overwrite(self, channel: Any, target: Any,
                                options: dict[str, Any]) -> None:
        target_id = str(getattr(target, "id", "") or "")
        channel.overwrites = [
            item for item in channel.overwrites
            if item.get("target_id") != target_id]
        self._record("clear_channel_overwrite", channel, options)

    def channel_overwrites(self, channel: Any
                           ) -> list[dict[str, Any]]:
        return [dict(item) for item in (
            getattr(channel, "overwrites", None) or [])]

    def _overwrite_entry(self, channel: Any, target: Any
                         ) -> dict[str, Any]:
        target_id = str(getattr(target, "id", "") or "")
        for entry in channel.overwrites:
            if entry.get("target_id") == target_id:
                return entry
        kind = str(getattr(target, "kind", "") or "")
        if not kind:
            mention = str(getattr(target, "mention", "") or "")
            kind = "role" if mention.startswith("<@&") else "member"
        entry = {"target_id": target_id, "target_type": kind,
                 "target_name": str(
                     getattr(target, "name", "") or ""),
                 "allow": [], "deny": []}
        channel.overwrites.append(entry)
        return entry

    def edit_channel_overwrite(self, channel: Any, target: Any,
                               options: dict[str, Any]) -> None:
        entry = self._overwrite_entry(channel, target)
        allow = set(entry.get("allow", []))
        deny = set(entry.get("deny", []))
        for name in options.get("allow", []):
            allow.add(name)
            deny.discard(name)
        for name in options.get("deny", []):
            deny.add(name)
            allow.discard(name)
        for name in options.get("neutral", []):
            allow.discard(name)
            deny.discard(name)
        entry["allow"] = sorted(allow)
        entry["deny"] = sorted(deny)
        self._record("edit_channel_overwrite", channel, options,
                     text=entry["target_name"])

    def sync_channel_permissions(self, channel: Any,
                                 options: dict[str, Any]) -> None:
        category = getattr(channel, "category", None) or getattr(
            channel, "parent", None)
        if category is None:
            raise SabaError(
                "カテゴリに属していないチャンネルは同期できません。")
        channel.overwrites = [
            {"target_id": item.get("target_id", ""),
             "target_type": item.get("target_type", ""),
             "target_name": item.get("target_name", ""),
             "allow": list(item.get("allow", [])),
             "deny": list(item.get("deny", []))}
            for item in getattr(category, "overwrites", []) or []]
        self._record("sync_channel_permissions", channel, options)

    def _everyone_role(self, channel: Any) -> FakeRole:
        guild = getattr(channel, "guild", None) or self.current_guild
        guild_id = str(getattr(guild, "id", "") or "")
        for role in getattr(guild, "roles", []) or []:
            if getattr(role, "is_default", False) or (
                    guild_id and str(role.id) == guild_id):
                return role
        return FakeRole(id=guild_id or "300000000000000001",
                        name="@everyone", is_default=True,
                        guild=guild)

    def lock_channel(self, channel: Any,
                     options: dict[str, Any]) -> None:
        permission = ("connect" if getattr(channel, "voice", False)
                      else "send_messages")
        self.edit_channel_overwrite(
            channel, self._everyone_role(channel),
            {"allow": [], "deny": [permission], "neutral": []})
        self._record("lock_channel", channel, options,
                     text=permission)

    def unlock_channel(self, channel: Any,
                       options: dict[str, Any]) -> None:
        permission = ("connect" if getattr(channel, "voice", False)
                      else "send_messages")
        self.edit_channel_overwrite(
            channel, self._everyone_role(channel),
            {"allow": [], "deny": [], "neutral": [permission]})
        self._record("unlock_channel", channel, options,
                     text=permission)

    def permission_names_for(self, member: Any,
                             channel: Any = None) -> list[str]:
        names: set[str] = set(
            str(item) for item in (
                getattr(member, "permissions", None) or []))
        roles = list(getattr(member, "roles", None) or [])
        guild = (getattr(member, "guild", None)
                 or getattr(channel, "guild", None)
                 or self.current_guild)
        # 💡 @everyone の権限は全員に付く
        if guild is not None:
            everyone = self._everyone_role(
                channel or FakeChannel(guild=guild))
            names.update(str(item) for item in everyone.permissions)
        for role in roles:
            names.update(str(item) for item in (
                getattr(role, "permissions", None) or []))
        if "administrator" in names:
            return sorted(PERMISSION_NAMES)
        if channel is not None:
            guild_id = str(getattr(guild, "id", "") or "")
            role_ids = {str(getattr(role, "id", "") or "")
                        for role in roles}
            member_id = str(getattr(member, "id", "") or "")
            entries = [item for item in (
                getattr(channel, "overwrites", None) or [])
                if isinstance(item, dict)]

            def apply(entry: dict[str, Any]) -> None:
                for item in entry.get("deny", []):
                    names.discard(str(item))
                for item in entry.get("allow", []):
                    names.add(str(item))

            for entry in entries:
                if str(entry.get("target_id", "")) == guild_id:
                    apply(entry)
            role_allow: set[str] = set()
            role_deny: set[str] = set()
            for entry in entries:
                if str(entry.get("target_id", "")) in role_ids:
                    role_allow.update(
                        str(item) for item in entry.get("allow", []))
                    role_deny.update(
                        str(item) for item in entry.get("deny", []))
            names.difference_update(role_deny)
            names.update(role_allow)
            for entry in entries:
                if str(entry.get("target_id", "")) == member_id:
                    apply(entry)
            if "administrator" in names:
                return sorted(PERMISSION_NAMES)
        return sorted(names & set(PERMISSION_NAMES))

    # 📌 仮想ファイルとメディア処理
    def _synthetic_bytes(self, path: str) -> bytes:
        suffix = extension_of(path)
        if suffix == ".png":
            return make_image_bytes(64, 64)
        if suffix in {".txt", ".md", ".csv", ".json", ".log"}:
            return f"SabaLang fake file: {path}\n".encode()
        return b"SabaLang fake file\n"

    def _store_file(self, path: str, data: bytes, options: dict[str, Any],
                    what: str) -> LocalFile:
        if path in self.files and not options.get("overwrite"):
            raise SabaError(
                f"{path} はすでにあります。overwrite: true で"
                "上書きできます。")
        if len(data) > MAX_ATTACHMENT_SIZE:
            raise SabaError(
                f"{what} が大きすぎます"
                f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
        self.files[path] = data
        result = LocalFile(
            path=path, size=len(data),
            content_type=guess_content_type(path),
            spoiler=bool(options.get("spoiler")),
            description=str(options.get("description", "") or ""),
            data=data)
        if result.spoiler and not result.filename.startswith(
                "SPOILER_"):
            result.filename = "SPOILER_" + result.filename
        return result

    def _source_bytes(self, source: Any, what: str
                      ) -> tuple[bytes, str]:
        if isinstance(source, LocalFile):
            data = source.data or self.files.get(source.path)
            if data is None:
                data = self._synthetic_bytes(source.path)
                self.files[source.path] = data
            return data, source.filename
        if isinstance(source, FakeAttachment):
            data = source.data or self._synthetic_bytes(
                source.filename)
            return data, source.filename
        if isinstance(source, str):
            path = validate_relative_path(source, what)
            data = self.files.get(path)
            if data is None:
                data = self._synthetic_bytes(path)
                self.files[path] = data
            return data, path.rsplit("/", 1)[-1]
        raise SabaError(f"{what} の対象が分かりません。")

    def local_file(self, path: str,
                   options: dict[str, Any]) -> LocalFile:
        path = validate_relative_path(path, "local_file",
                                      SEND_EXTENSIONS)
        data = self.files.get(path)
        if data is None:
            data = self._synthetic_bytes(path)
            self.files[path] = data
        result = LocalFile(
            path=path, size=len(data),
            content_type=guess_content_type(path), data=data)
        if extension_of(path) == ".png":
            info = media_image_info(data, result.filename)
            result.width = int(info["width"])
            result.height = int(info["height"])
        return result

    def download_attachment(self, source: Any, dest: str,
                            options: dict[str, Any]) -> LocalFile:
        dest = validate_relative_path(dest, "download_attachment",
                                      SEND_EXTENSIONS)
        extensions = options.get("extensions")
        if extensions:
            allowed = {
                "." + str(item).lstrip(".").lower()
                for item in extensions}
            if extension_of(dest) not in allowed:
                raise SabaError(
                    "保存先の拡張子が extensions に入っていません。")
        data, _ = self._source_bytes(source, "download_attachment")
        declared = int(getattr(source, "size", 0) or 0)
        max_size = int(options.get("max_size")
                       or DEFAULT_DOWNLOAD_SIZE)
        if max(len(data), declared) > max_size:
            raise SabaError(
                f"添付ファイルが大きすぎます（{max_size}バイトまで）。")
        return self._store_file(dest, data, options,
                                "download_attachment")

    def make_image(self, dest: str,
                   options: dict[str, Any]) -> LocalFile:
        dest = validate_relative_path(dest, "make_image", {".png"})
        data = make_image_bytes(
            int(options.get("width", 800)),
            int(options.get("height", 450)),
            color=str(options.get("color", "#5865F2") or "#5865F2"),
            accent=str(options.get("accent", "") or ""),
            text=str(options.get("text", "") or ""))
        result = self._store_file(dest, data, options, "make_image")
        result.width = int(options.get("width", 800))
        result.height = int(options.get("height", 450))
        return result

    def process_image(self, source: Any, dest: str,
                      options: dict[str, Any]) -> LocalFile:
        dest = validate_relative_path(dest, "process_image",
                                      IMAGE_EXTENSIONS)
        data, filename = self._source_bytes(source, "process_image")
        max_size = options.get("max_size")
        if max_size is not None and len(data) > int(max_size):
            raise SabaError(
                f"画像が大きすぎます（{int(max_size)}バイトまで）。")
        output, width, height = process_image_bytes(
            data, filename, dest.rsplit("/", 1)[-1], options)
        result = self._store_file(dest, output, options,
                                  "process_image")
        result.width = width
        result.height = height
        return result

    def overlay_image(self, source: Any, overlay: Any, dest: str,
                      options: dict[str, Any]) -> LocalFile:
        dest = validate_relative_path(dest, "overlay_image",
                                      IMAGE_EXTENSIONS)
        data, filename = self._source_bytes(source, "overlay_image")
        over, over_name = self._source_bytes(overlay, "overlay_image")
        max_size = options.get("max_size")
        if max_size is not None and max(len(data), len(over)) > int(
                max_size):
            raise SabaError(
                f"画像が大きすぎます（{int(max_size)}バイトまで）。")
        output, width, height = overlay_image_bytes(
            data, filename, over, over_name,
            dest.rsplit("/", 1)[-1], options)
        result = self._store_file(dest, output, options,
                                  "overlay_image")
        result.width = width
        result.height = height
        return result

    def frame_image(self, source: Any, dest: str,
                    options: dict[str, Any]) -> LocalFile:
        dest = validate_relative_path(dest, "frame_image",
                                      IMAGE_EXTENSIONS)
        data, filename = self._source_bytes(source, "frame_image")
        max_size = options.get("max_size")
        if max_size is not None and len(data) > int(max_size):
            raise SabaError(
                f"画像が大きすぎます（{int(max_size)}バイトまで）。")
        output, width, height = frame_image_bytes(
            data, filename, dest.rsplit("/", 1)[-1], options)
        result = self._store_file(dest, output, options,
                                  "frame_image")
        result.width = width
        result.height = height
        return result

    def make_quote_image(self, source: Any, dest: str,
                         options: dict[str, Any]) -> LocalFile:
        dest = validate_relative_path(dest, "make_quote_image",
                                      IMAGE_EXTENSIONS)
        # 💡 アバターURLは偽Discordでは合成PNGで代用する
        if isinstance(source, str) and source.startswith("https://"):
            source = "generated/avatar.png"
        data, filename = self._source_bytes(source, "make_quote_image")
        max_size = options.get("max_size")
        if max_size is not None and len(data) > int(max_size):
            raise SabaError(
                f"画像が大きすぎます（{int(max_size)}バイトまで）。")
        output, width, height = quote_image_bytes(
            data, filename, dest.rsplit("/", 1)[-1], options)
        result = self._store_file(dest, output, options,
                                  "make_quote_image")
        result.width = width
        result.height = height
        return result

    def image_info(self, source: Any,
                   options: dict[str, Any]) -> dict[str, Any]:
        data, filename = self._source_bytes(source, "image_info")
        info = media_image_info(data, filename)
        width = int(getattr(source, "width", 0) or 0)
        height = int(getattr(source, "height", 0) or 0)
        if width and height and not getattr(source, "data", b""):
            info["width"] = width
            info["height"] = height
        return info

    def transcribe_file(self, source: Any,
                        options: dict[str, Any]) -> Transcript:
        if isinstance(source, str):
            path = validate_relative_path(
                source, "transcribe_file", AUDIO_FILE_EXTENSIONS)
            filename = path.rsplit("/", 1)[-1]
        else:
            filename = str(getattr(source, "filename", "") or "")
            if extension_of(filename) not in AUDIO_FILE_EXTENSIONS:
                raise SabaError(
                    "transcribe_file できるのは音声ファイルだけです"
                    "（mp3、wav、ogg、opus、m4a、flac、webm）。")
        # 💡 偽環境では決定的な文章を返す
        return Transcript(
            text="（偽Discordの文字起こし）",
            language=str(options.get("language", "") or ""),
            channel=self.current_channel, guild=self.current_guild)

    def delete_recording(self, source: Any,
                         options: dict[str, Any]) -> bool:
        # 💡 偽環境では削除済み印だけ付ける
        path = (source if isinstance(source, str)
                else str(getattr(source, "path", "") or ""))
        path = validate_relative_path(
            path, "delete_recording", AUDIO_FILE_EXTENSIONS)
        if not path.startswith("recordings/"):
            raise SabaError(
                "delete_recording できるのは recordings/ 配下の"
                "録音だけです。")
        if not isinstance(source, str):
            source.deleted = True
            source.size = 0
        self._record("delete_recording", None, {}, text=path)
        return True

    def _dm_channel(self, member: Any) -> FakeChannel:
        member_id = str(getattr(member, "id", "") or "")
        channel = self.dm_channels.get(member_id)
        if channel is None:
            channel = FakeChannel(
                id=f"210000000000000{member_id[-3:] or '001'}",
                name=str(getattr(member, "name", "dm") or "dm"),
                type="private", members=[member])
            self.dm_channels[member_id] = channel
            try:
                member.dm_channel = channel
            except (AttributeError, TypeError):
                pass
        return channel

    def create_dm(self, member: Any) -> FakeChannel:
        channel = self._dm_channel(member)
        self._record("create_dm", member, {},
                     text=str(getattr(member, "name", "") or ""))
        return channel

    def _find(self, guild: Any, attr: str, wanted: str) -> Any:
        for item in getattr(guild, attr, []) or []:
            if getattr(item, "deleted", False):
                continue
            names = {
                str(getattr(item, "id", "") or ""),
                str(getattr(item, "name", "") or ""),
                str(getattr(item, "display_name", "") or ""),
                str(getattr(item, "nickname", "") or ""),
            }
            if wanted in names:
                return item
        return None

    def find_channel(self, guild: Any, wanted: str) -> Any:
        return self._find(guild, "channels", wanted)

    def find_role(self, guild: Any, wanted: str) -> Any:
        return self._find(guild, "roles", wanted)

    def find_member(self, guild: Any, wanted: str) -> Any:
        return self._find(guild, "members", wanted)

    def fetch_member(self, guild: Any, member_id: str) -> Any:
        return self._find(guild, "members", member_id)

    def search_members(self, guild: Any, query: str,
                       limit: int) -> list[Any]:
        found = []
        for member in getattr(guild, "members", []) or []:
            names = " ".join([
                member.name, member.display_name, member.nickname,
                member.id]).lower()
            if query.lower() in names:
                found.append(member)
            if len(found) >= limit:
                break
        return found

    def list_members(self, guild: Any, limit: int) -> list[Any]:
        return list(getattr(guild, "members", []) or [])[:limit]

    def create_invite(self, channel: Any,
                      options: dict[str, Any]) -> FakeInvite:
        self._next_invite += 1
        guild = getattr(channel, "guild", None) or self.current_guild
        invite = FakeInvite(
            code=f"saba{self._next_invite:04d}", channel=channel,
            guild=guild, inviter=self.current_author,
            max_uses=int(options.get("max_uses", 0)),
            max_age=int(options.get("max_age", 86400)),
            temporary=bool(options.get("temporary", False)))
        if guild is not None and invite not in guild.invites:
            guild.invites.append(invite)
        if invite not in channel.invites:
            channel.invites.append(invite)
        self._record("create_invite", invite, options, text=invite.code)
        return invite

    def list_invites(self, target: Any) -> list[Any]:
        invites = getattr(target, "invites", []) or []
        return [invite for invite in invites if not invite.deleted]

    def delete_invite(self, invite: Any,
                      options: dict[str, Any]) -> None:
        if isinstance(invite, str):
            code = invite.rstrip("/").rsplit("/", 1)[-1]
            found = None
            guild = self.current_guild
            for candidate in getattr(guild, "invites", []) or []:
                if candidate.code == code:
                    found = candidate
                    break
            if found is None:
                raise SabaError(
                    "招待が見つかりませんでした。")
            invite = found
        invite.deleted = True
        self._record("delete_invite", invite, options,
                     text=str(getattr(invite, "code", "") or ""))

    def create_webhook(self, channel: Any, name: str,
                       options: dict[str, Any]) -> FakeWebhook:
        self._next_webhook_id += 1
        guild = getattr(channel, "guild", None) or self.current_guild
        webhook = FakeWebhook(
            id=str(self._next_webhook_id), name=name, channel=channel,
            guild=guild)
        if guild is not None and webhook not in guild.webhooks:
            guild.webhooks.append(webhook)
        if webhook not in channel.webhooks:
            channel.webhooks.append(webhook)
        # 💡 URL・トークンは保持も記録もしない
        self._record("create_webhook", webhook, options, text=name)
        return webhook

    def list_webhooks(self, target: Any) -> list[Any]:
        webhooks = getattr(target, "webhooks", []) or []
        return [hook for hook in webhooks if not hook.deleted]

    def delete_webhook(self, webhook: Any,
                       options: dict[str, Any]) -> None:
        webhook.deleted = True
        self._record("delete_webhook", webhook, options,
                     text=str(getattr(webhook, "name", "") or ""))

    def edit_webhook(self, webhook: Any,
                     options: dict[str, Any]) -> None:
        if "name" in options:
            webhook.name = options["name"]
        self._record("edit_webhook", webhook, options,
                     text=str(options.get("name", "")))

    def send_webhook(self, webhook: Any, payload: Any) -> None:
        if getattr(webhook, "deleted", False):
            raise SabaError("このWebhookは削除されています。")
        if isinstance(payload, str):
            payload = {"content": payload, "embeds": [],
                       "components": []}
        username = str(payload.get("username", "") or webhook.name)
        self.actions.append(Action(
            kind="send_webhook", text=payload.get("content", ""),
            silent=bool(payload.get("silent", False)),
            channel=webhook.channel, target=webhook,
            embeds=payload.get("embeds", []),
            components=payload.get("components", []), payload=payload,
            details={"username": username,
                     "webhook_name": webhook.name}))
        author = FakeMember(
            id=str(getattr(webhook, "id", "") or ""),
            name=username, display_name=username, bot=True)
        self._next_message_id += 1
        message = FakeMessage(
            content=payload.get("content", ""), author=author,
            channel=webhook.channel,
            guild=getattr(webhook, "guild", None) or FakeGuild(),
            id=str(self._next_message_id),
            webhook_id=str(getattr(webhook, "id", "") or ""),
            embeds=list(payload.get("embeds", [])),
            attachments=self._fake_attachments(payload),
            silent=bool(payload.get("silent", False)),
            stickers=list(payload.get("stickers", [])))
        payload["message"] = message
        self.register_message(message)

    # 📌 音声操作（偽の状態へ反映する）
    def _voice_state(self, guild: Any) -> dict[str, Any]:
        guild_id = str(getattr(guild, "id", "") or "")
        state = self.voice_states.get(guild_id)
        if state is None:
            state = {"guild": guild, "channel": None, "current": None,
                     "queue": [], "paused": False,
                     "listening": False, "recording": None,
                     "transcribing": False, "stream": ""}
            self.voice_states[guild_id] = state
        state["guild"] = guild
        return state

    def voice_status(self, guild: Any) -> dict[str, Any]:
        if guild is None or not str(getattr(guild, "id", "") or ""):
            return {"connected": False, "playing": False,
                    "paused": False, "channel": None,
                    "queue_count": 0, "current": "",
                    "recording": False, "transcribing": False,
                    "listening": False, "streaming": False,
                    "stream": ""}
        state = self._voice_state(guild)
        current = state["current"]
        return {
            "connected": state["channel"] is not None,
            "playing": current is not None and not state["paused"],
            "paused": bool(state["paused"] and current is not None),
            "channel": state["channel"],
            "queue_count": len(state["queue"]),
            "current": current["title"] if current else "",
            "recording": state.get("recording") is not None,
            "transcribing": bool(state.get("transcribing")),
            "listening": bool(state.get("listening")),
            "streaming": bool(state.get("stream")),
            "stream": str(state.get("stream", "") or ""),
        }

    def join_voice(self, channel: Any, guild: Any,
                   options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["channel"] = channel
        state["listening"] = bool(options.get("listen", False))
        self._record("join_voice", channel, options,
                     text=getattr(channel, "name", ""))

    def leave_voice(self, guild: Any, options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["channel"] = None
        state["current"] = None
        state["queue"] = []
        state["paused"] = False
        state["listening"] = False
        state["recording"] = None
        state["transcribing"] = False
        state["stream"] = ""
        self._record("leave_voice", guild, options)

    # 📌 VCメンバー管理と録音
    def mute_member(self, member: Any,
                    options: dict[str, Any]) -> None:
        member.voice_mute = True
        self._record("mute_member", member, options)

    def unmute_member(self, member: Any,
                      options: dict[str, Any]) -> None:
        member.voice_mute = False
        self._record("unmute_member", member, options)

    def deafen_member(self, member: Any,
                      options: dict[str, Any]) -> None:
        member.voice_deaf = True
        self._record("deafen_member", member, options)

    def undeafen_member(self, member: Any,
                        options: dict[str, Any]) -> None:
        member.voice_deaf = False
        self._record("undeafen_member", member, options)

    def move_member(self, member: Any, channel: Any,
                    options: dict[str, Any]) -> None:
        member.voice_channel = channel
        self._record("move_member", member, options,
                     text=str(getattr(channel, "name", "") or ""))

    def disconnect_member(self, member: Any,
                          options: dict[str, Any]) -> None:
        member.voice_channel = None
        self._record("disconnect_member", member, options)

    def start_recording(self, guild: Any,
                        options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        if state["channel"] is None:
            raise SabaError("まだVCに参加していません。")
        if not state.get("listening"):
            raise SabaError(
                "音声を受け取る参加になっていません。"
                "join_voice listen で参加してください。")
        if state.get("recording") is not None:
            raise SabaError("すでに録音中です。")
        state["recording"] = dict(options)
        self._record("start_recording", guild, options,
                     text=str(options.get("consent_notice", "")))

    def stop_recording(self, guild: Any,
                       options: dict[str, Any]) -> Recording:
        state = self._voice_state(guild)
        started = state.get("recording")
        if started is None:
            raise SabaError("録音中ではありません。")
        state["recording"] = None
        transcribe = bool(options.get("transcribe")
                          or started.get("transcribe"))
        keep = bool(options.get("keep_recording")
                    or started.get("keep_recording"))
        self._next_recording += 1
        path = f"recordings/recording-{self._next_recording}.wav"
        data = b"RIFF" + b"\x00" * 40
        if keep:
            self.files[path] = data
        recording = Recording(
            path=path, size=len(data), duration_seconds=1.0,
            channel=state["channel"], guild=guild,
            member_count=len(getattr(
                state["channel"], "members", []) or []),
            transcribed=transcribe, deleted=not keep)
        state["last_recording"] = recording
        state["last_transcript"] = (
            Transcript(
                text="（偽Discordの文字起こし）",
                language=str(started.get("language", "") or ""),
                duration_seconds=1.0, channel=state["channel"],
                guild=guild, recording=recording)
            if transcribe else None)
        self._record("stop_recording", guild, options, text=path)
        return recording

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

    def start_video(self, guild: Any, source: str,
                    options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        if state["channel"] is None:
            raise SabaError(
                "まだVCに参加していません。先に join_voice で"
                "参加してください。")
        state["stream"] = source
        self._record("start_video", guild, options, text=source)

    def stop_video(self, guild: Any,
                   options: dict[str, Any]) -> None:
        state = self._voice_state(guild)
        state["stream"] = ""
        self._record("stop_video", guild, options)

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

    # 📌 スレッド・フォーラム・ステージ（偽の状態へ反映する）
    def _resolve_tags(self, channel: Any,
                      tags: list[Any]) -> list[Any]:
        available = list(getattr(channel, "available_tags", []) or [])
        parent = getattr(channel, "parent", None)
        if parent is not None:
            available.extend(
                getattr(parent, "available_tags", []) or [])
        resolved: list[Any] = []
        for tag in tags:
            if isinstance(tag, str):
                found = next(
                    (item for item in available
                     if tag in {str(getattr(item, "id", "")),
                                str(getattr(item, "name", ""))}),
                    None)
                if found is None:
                    raise SabaError(
                        f"フォーラムタグ {tag} が見つかりません。"
                        "list_forum_tags で確認してください。")
                resolved.append(found)
            else:
                resolved.append(tag)
        return resolved

    def create_thread(self, channel: Any, name: str,
                      options: dict[str, Any]) -> FakeThread:
        self._next_thread_id += 1
        guild = getattr(channel, "guild", None) or self.current_guild
        private = bool(options.get("private", False))
        thread = FakeThread(
            id=str(self._next_thread_id), name=name,
            type="private_thread" if private else "public_thread",
            guild=guild, parent=channel, category=channel,
            owner=self.current_author, private=private,
            auto_archive_duration=int(
                options.get("auto_archive_minutes", 1440)),
            slowmode_delay=int(options.get("slowmode_delay", 0)),
            invitable=bool(options.get("invitable", True)),
            members=[self.bot_member])
        message = options.get("message")
        if message is not None:
            thread.starter_message = message
        if guild is not None and thread not in guild.threads:
            guild.threads.append(thread)
        if thread not in channel.threads:
            channel.threads.append(thread)
        recorded = {k: v for k, v in options.items()
                    if k != "message"}
        self._record("create_thread", thread, recorded, text=name)
        return thread

    def create_forum_post(self, channel: Any, name: str,
                          content: str,
                          options: dict[str, Any]) -> FakeThread:
        self._next_thread_id += 1
        guild = getattr(channel, "guild", None) or self.current_guild
        tags = self._resolve_tags(channel, options.get("tags", []))
        thread = FakeThread(
            id=str(self._next_thread_id), name=name,
            type="public_thread", guild=guild, parent=channel,
            category=channel, owner=self.current_author,
            auto_archive_duration=int(
                options.get("auto_archive_minutes", 1440)),
            slowmode_delay=int(options.get("slowmode_delay", 0)),
            applied_tags=list(tags), members=[self.bot_member])
        message = FakeMessage(
            content=content, author=self.bot_member, channel=thread,
            guild=guild or FakeGuild(), is_self=True)
        self._next_message_id += 1
        message.id = str(self._next_message_id)
        thread.starter_message = message
        thread.message_count = 1
        self.register_message(message)
        if guild is not None and thread not in guild.threads:
            guild.threads.append(thread)
        if thread not in channel.threads:
            channel.threads.append(thread)
        recorded = {k: v for k, v in options.items() if k != "tags"}
        recorded["tags"] = [tag.name for tag in tags]
        recorded["content"] = content
        self._record("create_forum_post", thread, recorded, text=name)
        return thread

    def list_threads(self, target: Any,
                     limit: int = 100) -> list[Any]:
        threads = getattr(target, "threads", []) or []
        return [t for t in threads
                if not getattr(t, "deleted", False)][:limit]

    def find_thread(self, guild: Any, wanted: str) -> Any:
        return self._find(guild, "threads", wanted)

    def create_forum_tag(self, channel: Any, name: str,
                         options: dict[str, Any]) -> FakeForumTag:
        self._next_tag_id += 1
        guild = getattr(channel, "guild", None) or self.current_guild
        tag = FakeForumTag(
            id=str(self._next_tag_id), name=name,
            emoji=str(options.get("emoji", "") or ""),
            moderated=bool(options.get("moderated", False)),
            channel=channel, guild=guild)
        channel.available_tags.append(tag)
        self._record("create_forum_tag", tag, options, text=name)
        return tag

    def list_forum_tags(self, channel: Any) -> list[Any]:
        return [tag for tag in channel.available_tags
                if not tag.deleted]

    def edit_forum_tag(self, tag: Any,
                       options: dict[str, Any]) -> None:
        for key in ("name", "emoji", "moderated"):
            if key in options:
                setattr(tag, key, options[key])
        self._record("edit_forum_tag", tag, options,
                     text=str(options.get("name", "")))

    def delete_forum_tag(self, tag: Any,
                         options: dict[str, Any]) -> None:
        tag.deleted = True
        channel = getattr(tag, "channel", None)
        if channel is not None and tag in channel.available_tags:
            channel.available_tags.remove(tag)
        self._record("delete_forum_tag", tag, options,
                     text=tag.name)

    def join_thread(self, thread: Any,
                    options: dict[str, Any]) -> None:
        if not _has_member(thread.members, self.bot_member):
            thread.members.append(self.bot_member)
        thread.archived = False
        self._record("join_thread", thread, options,
                     text=thread.name)

    def leave_thread(self, thread: Any,
                     options: dict[str, Any]) -> None:
        if _has_member(thread.members, self.bot_member):
            thread.members.remove(self.bot_member)
        self._record("leave_thread", thread, options,
                     text=thread.name)

    def add_thread_member(self, thread: Any, member: Any,
                          options: dict[str, Any]) -> None:
        if not _has_member(thread.members, member):
            thread.members.append(member)
        self._record("add_thread_member", thread, options,
                     text=str(getattr(member, "name", "") or ""))

    def remove_thread_member(self, thread: Any, member: Any,
                             options: dict[str, Any]) -> None:
        if _has_member(thread.members, member):
            thread.members.remove(member)
        self._record("remove_thread_member", thread, options,
                     text=str(getattr(member, "name", "") or ""))

    def archive_thread(self, thread: Any,
                       options: dict[str, Any]) -> None:
        thread.archived = True
        self._record("archive_thread", thread, options,
                     text=thread.name)

    def unarchive_thread(self, thread: Any,
                         options: dict[str, Any]) -> None:
        thread.archived = False
        self._record("unarchive_thread", thread, options,
                     text=thread.name)

    def lock_thread(self, thread: Any,
                    options: dict[str, Any]) -> None:
        thread.locked = True
        self._record("lock_thread", thread, options,
                     text=thread.name)

    def unlock_thread(self, thread: Any,
                      options: dict[str, Any]) -> None:
        thread.locked = False
        self._record("unlock_thread", thread, options,
                     text=thread.name)

    def edit_thread(self, thread: Any,
                    options: dict[str, Any]) -> None:
        for key in ("name", "archived", "locked", "invitable",
                    "pinned", "slowmode_delay"):
            if key in options:
                setattr(thread, key, options[key])
        if "auto_archive_minutes" in options:
            thread.auto_archive_duration = int(
                options["auto_archive_minutes"])
        recorded = dict(options)
        if "tags" in options:
            parent = getattr(thread, "parent", None) or thread
            thread.applied_tags = self._resolve_tags(
                parent, options["tags"])
            recorded["tags"] = [
                tag.name for tag in thread.applied_tags]
        self._record("edit_thread", thread, recorded,
                     text=str(options.get("name", "")))

    def delete_thread(self, thread: Any,
                      options: dict[str, Any]) -> None:
        thread.deleted = True
        self._record("delete_thread", thread, options,
                     text=thread.name)

    def _change_thread_tags(self, kind: str, thread: Any,
                            tags: list[Any],
                            options: dict[str, Any]) -> None:
        parent = getattr(thread, "parent", None) or thread
        resolved = self._resolve_tags(parent, tags)
        if kind == "set_thread_tags":
            thread.applied_tags = list(resolved)
        elif kind == "add_thread_tags":
            for tag in resolved:
                if tag not in thread.applied_tags:
                    thread.applied_tags.append(tag)
            if len(thread.applied_tags) > 5:
                raise SabaError("tags は5件までにしてください。")
        else:
            thread.applied_tags = [
                tag for tag in thread.applied_tags
                if tag not in resolved]
        recorded = dict(options)
        recorded["tags"] = [tag.name for tag in resolved]
        self._record(kind, thread, recorded,
                     text="、".join(recorded["tags"]))

    def add_thread_tags(self, thread: Any, tags: list[Any],
                        options: dict[str, Any]) -> None:
        self._change_thread_tags(
            "add_thread_tags", thread, tags, options)

    def remove_thread_tags(self, thread: Any, tags: list[Any],
                           options: dict[str, Any]) -> None:
        self._change_thread_tags(
            "remove_thread_tags", thread, tags, options)

    def set_thread_tags(self, thread: Any, tags: list[Any],
                        options: dict[str, Any]) -> None:
        self._change_thread_tags(
            "set_thread_tags", thread, tags, options)

    def crosspost(self, message: Any,
                  options: dict[str, Any]) -> None:
        channel = getattr(message, "channel", None)
        if str(getattr(channel, "type", "") or "") not in {
                "news", ""}:
            raise SabaError(
                "crosspost はアナウンスチャンネルのメッセージだけに"
                "使えます。")
        message.crossposted = True
        self._record("crosspost", message, options,
                     text=str(getattr(message, "content", "") or ""))

    def start_stage(self, channel: Any, topic: str,
                    options: dict[str, Any]) -> FakeStageInstance:
        if getattr(channel, "stage_instance", None) is not None and (
                not channel.stage_instance.deleted):
            raise SabaError(
                "このステージチャンネルでは既にステージが"
                "始まっています。")
        self._next_stage_id += 1
        guild = getattr(channel, "guild", None) or self.current_guild
        instance = FakeStageInstance(
            id=str(self._next_stage_id), topic=topic,
            privacy_level=str(options.get("privacy", "guild_only")),
            channel=channel, guild=guild,
            scheduled_event=options.get("scheduled_event"))
        channel.stage_instance = instance
        if guild is not None and instance not in guild.stage_instances:
            guild.stage_instances.append(instance)
        recorded = {k: v for k, v in options.items()
                    if k != "scheduled_event"}
        self._record("start_stage", instance, recorded, text=topic)
        return instance

    def stage_instance(self, channel: Any) -> Any:
        instance = getattr(channel, "stage_instance", None)
        if instance is not None and instance.deleted:
            return None
        return instance

    def _stage_target(self, target: Any) -> FakeStageInstance:
        instance = target
        if not isinstance(target, FakeStageInstance):
            instance = getattr(target, "stage_instance", None)
        if instance is None or instance.deleted:
            raise SabaError("ステージが始まっていません。")
        return instance

    def edit_stage(self, target: Any,
                   options: dict[str, Any]) -> None:
        instance = self._stage_target(target)
        if "topic" in options:
            instance.topic = options["topic"]
        if "privacy" in options:
            instance.privacy_level = options["privacy"]
        self._record("edit_stage", instance, options,
                     text=str(options.get("topic", "")))

    def end_stage(self, target: Any,
                  options: dict[str, Any]) -> None:
        instance = self._stage_target(target)
        instance.deleted = True
        channel = getattr(instance, "channel", None)
        if channel is not None:
            channel.stage_instance = None
        guild = getattr(instance, "guild", None)
        if guild is not None and instance in guild.stage_instances:
            guild.stage_instances.remove(instance)
        self._record("end_stage", instance, options,
                     text=instance.topic)

    def invite_speaker(self, member: Any,
                       options: dict[str, Any]) -> None:
        member.suppress = False
        member.speaker = True
        self._record("invite_speaker", member, options,
                     text=str(getattr(member, "name", "") or ""))

    def move_to_audience(self, member: Any,
                         options: dict[str, Any]) -> None:
        member.suppress = True
        member.speaker = False
        self._record("move_to_audience", member, options,
                     text=str(getattr(member, "name", "") or ""))

    # 📌 スケジュールイベント・監査ログ・AutoMod（偽の状態へ反映する）
    def create_scheduled_event(
            self, guild: Any, name: str,
            options: dict[str, Any]) -> FakeScheduledEvent:
        self._next_event_id += 1
        start_at = options["start_at"]
        end_at = options.get("end_at")
        event = FakeScheduledEvent(
            id=str(self._next_event_id), name=name,
            description=str(options.get("description", "") or ""),
            location=str(options.get("location", "") or ""),
            channel=options.get("channel"), guild=guild,
            creator=self.current_author,
            start_at=start_at.isoformat()
            if hasattr(start_at, "isoformat") else str(start_at),
            end_at=end_at.isoformat()
            if hasattr(end_at, "isoformat") else str(end_at or ""),
            entity_type=str(options.get("entity_type", "external")),
            cover_url=str(options.get("image", "") or ""),
            privacy_level=str(options.get("privacy", "guild_only")))
        guild.scheduled_events.append(event)
        recorded = {
            key: (value.isoformat()
                  if hasattr(value, "isoformat") else value)
            for key, value in options.items() if key != "channel"}
        self._record("create_scheduled_event", event, recorded,
                     text=name)
        return event

    def list_scheduled_events(self, guild: Any) -> list[Any]:
        return [event for event in guild.scheduled_events
                if not event.deleted]

    def find_scheduled_event(self, guild: Any,
                             wanted: str) -> Any:
        return self._find(guild, "scheduled_events", wanted)

    def edit_scheduled_event(self, event: Any,
                             options: dict[str, Any]) -> None:
        for key in ("name", "description", "location", "channel"):
            if key in options:
                setattr(event, key, options[key])
        if "entity_type" in options:
            event.entity_type = options["entity_type"]
        if "privacy" in options:
            event.privacy_level = options["privacy"]
        if "image" in options:
            event.cover_url = str(options["image"] or "")
        if options.get("clear_image"):
            event.cover_url = ""
        for key, attr in (("start_at", "start_at"),
                          ("end_at", "end_at")):
            if key in options:
                value = options[key]
                setattr(event, attr, value.isoformat()
                        if hasattr(value, "isoformat")
                        else str(value or ""))
        recorded = {
            key: (value.isoformat()
                  if hasattr(value, "isoformat") else value)
            for key, value in options.items() if key != "channel"}
        self._record("edit_scheduled_event", event, recorded,
                     text=str(options.get("name", "")))

    def delete_scheduled_event(self, event: Any,
                               options: dict[str, Any]) -> None:
        event.deleted = True
        self._record("delete_scheduled_event", event, options,
                     text=event.name)

    def start_scheduled_event(self, event: Any,
                              options: dict[str, Any]) -> None:
        event.status = "active"
        self._record("start_scheduled_event", event, options,
                     text=event.name)

    def end_scheduled_event(self, event: Any,
                            options: dict[str, Any]) -> None:
        event.status = "completed"
        self._record("end_scheduled_event", event, options,
                     text=event.name)

    def cancel_scheduled_event(self, event: Any,
                               options: dict[str, Any]) -> None:
        event.status = "canceled"
        self._record("cancel_scheduled_event", event, options,
                     text=event.name)

    def fetch_audit_logs(self, guild: Any, limit: int,
                         options: dict[str, Any]) -> list[Any]:
        entries = [entry for entry in guild.audit_log_entries]
        action = options.get("action")
        if action:
            entries = [e for e in entries if e.action == action]
        user = options.get("user")
        if user is not None:
            user_id = str(getattr(user, "id", user))
            entries = [
                e for e in entries
                if str(getattr(getattr(e, "user", None), "id", ""))
                == user_id]
        before = options.get("before")
        if before is not None:
            before_id = int(getattr(before, "id", before))
            entries = [e for e in entries if int(e.id) < before_id]
        after = options.get("after")
        if after is not None:
            after_id = int(getattr(after, "id", after))
            entries = [e for e in entries if int(e.id) > after_id]
        entries.sort(key=lambda e: int(e.id),
                     reverse=not options.get("oldest_first", False))
        return entries[:limit]

    def create_automod_rule(self, guild: Any, name: str,
                            options: dict[str, Any]
                            ) -> FakeAutoModRule:
        self._next_rule_id += 1
        rule = FakeAutoModRule(
            id=str(self._next_rule_id), name=name, guild=guild,
            enabled=bool(options.get("enabled", False)),
            event_type=str(options.get("event_type", "message_send")),
            trigger_type=str(options.get("trigger_type", "keyword")),
            actions=list(options.get("actions", ["block_message"])),
            exempt_role_ids=[
                str(getattr(role, "id", role))
                for role in options.get("exempt_roles", [])],
            exempt_channel_ids=[
                str(getattr(channel, "id", channel))
                for channel in options.get("exempt_channels", [])],
            keywords=list(options.get("keywords", [])),
            regex_patterns=list(options.get("regex_patterns", [])),
            presets=list(options.get("presets", [])),
            allow_list=list(options.get("allow_list", [])),
            mention_limit=int(options.get("mention_limit", 0)),
            mention_raid_protection=bool(
                options.get("mention_raid_protection", False)),
            creator=self.current_author)
        guild.automod_rules.append(rule)
        recorded = {k: v for k, v in options.items()
                    if k not in {"alert_channel", "exempt_roles",
                                 "exempt_channels"}}
        self._record("create_automod_rule", rule, recorded, text=name)
        return rule

    def list_automod_rules(self, guild: Any) -> list[Any]:
        return [rule for rule in guild.automod_rules
                if not rule.deleted]

    def edit_automod_rule(self, rule: Any,
                          options: dict[str, Any]) -> None:
        for key in ("name", "enabled", "event_type", "actions",
                    "keywords", "regex_patterns", "presets",
                    "allow_list", "mention_limit",
                    "mention_raid_protection"):
            if key in options:
                setattr(rule, key, options[key])
        if "exempt_roles" in options:
            rule.exempt_role_ids = [
                str(getattr(role, "id", role))
                for role in options["exempt_roles"]]
        if "exempt_channels" in options:
            rule.exempt_channel_ids = [
                str(getattr(channel, "id", channel))
                for channel in options["exempt_channels"]]
        recorded = {k: v for k, v in options.items()
                    if k not in {"alert_channel", "exempt_roles",
                                 "exempt_channels"}}
        self._record("edit_automod_rule", rule, recorded,
                     text=str(options.get("name", "")))

    def delete_automod_rule(self, rule: Any,
                            options: dict[str, Any]) -> None:
        rule.deleted = True
        self._record("delete_automod_rule", rule, options,
                     text=rule.name)

    # 📌 サーバー設定・絵文字・ステッカー・サウンドボード
    def edit_guild(self, guild: Any,
                   options: dict[str, Any]) -> None:
        for key in ("name", "description", "afk_channel",
                    "afk_timeout", "system_channel", "rules_channel",
                    "public_updates_channel", "preferred_locale",
                    "verification_level", "default_notifications",
                    "explicit_content_filter"):
            if key in options:
                setattr(guild, key, options[key])
        if "premium_progress_bar" in options:
            guild.premium_progress_bar_enabled = bool(
                options["premium_progress_bar"])
        if "icon" in options:
            guild.icon_url = str(options["icon"])
        if options.get("clear_icon"):
            guild.icon_url = ""
        if "banner" in options:
            guild.banner_url = str(options["banner"])
        if options.get("clear_banner"):
            guild.banner_url = ""
        if "splash" in options:
            guild.splash_url = str(options["splash"])
        if options.get("clear_splash"):
            guild.splash_url = ""
        if "discovery_splash" in options:
            guild.discovery_splash_url = str(
                options["discovery_splash"])
        if options.get("clear_discovery_splash"):
            guild.discovery_splash_url = ""
        if "system_channel_flags" in options:
            guild.system_channel_flags = list(
                options["system_channel_flags"])
        recorded = {
            key: value for key, value in options.items()
            if key not in {"afk_channel", "system_channel",
                           "rules_channel", "public_updates_channel"}}
        self._record("edit_guild", guild, recorded,
                     text=str(options.get("name", "")))

    def create_emoji(self, guild: Any, name: str, path: str,
                     options: dict[str, Any]) -> FakeEmoji:
        self._next_emoji_id += 1
        emoji = FakeEmoji(
            id=str(self._next_emoji_id), name=name,
            url=f"https://cdn.discordapp.com/emojis/"
                f"{self._next_emoji_id}.png",
            animated=path.lower().endswith(".gif"), guild=guild,
            roles=list(options.get("roles", [])))
        guild.emojis.append(emoji)
        recorded = {k: v for k, v in options.items() if k != "roles"}
        recorded["path"] = path
        self._record("create_emoji", emoji, recorded, text=name)
        return emoji

    def list_emojis(self, guild: Any) -> list[Any]:
        return [emoji for emoji in guild.emojis if not emoji.deleted]

    def find_emoji(self, guild: Any, wanted: str) -> Any:
        return self._find(guild, "emojis", wanted)

    def edit_emoji(self, emoji: Any,
                   options: dict[str, Any]) -> None:
        if "name" in options:
            emoji.name = options["name"]
        if "roles" in options:
            emoji.roles = list(options["roles"])
        recorded = {k: v for k, v in options.items() if k != "roles"}
        self._record("edit_emoji", emoji, recorded,
                     text=str(options.get("name", "")))

    def delete_emoji(self, emoji: Any,
                     options: dict[str, Any]) -> None:
        emoji.deleted = True
        self._record("delete_emoji", emoji, options, text=emoji.name)

    def create_sticker(self, guild: Any, name: str, path: str,
                       options: dict[str, Any]) -> FakeSticker:
        self._next_sticker_id += 1
        suffix = path.rsplit(".", 1)[-1].lower()
        sticker = FakeSticker(
            id=str(self._next_sticker_id), name=name,
            description=str(options.get("description", "") or ""),
            format=suffix,
            url=f"https://cdn.discordapp.com/stickers/"
                f"{self._next_sticker_id}.png",
            emoji=str(options.get("emoji", "") or ""), guild=guild)
        guild.stickers.append(sticker)
        recorded = dict(options)
        recorded["path"] = path
        self._record("create_sticker", sticker, recorded, text=name)
        return sticker

    def list_stickers(self, guild: Any) -> list[Any]:
        return [sticker for sticker in guild.stickers
                if not sticker.deleted]

    def find_sticker(self, guild: Any, wanted: str) -> Any:
        return self._find(guild, "stickers", wanted)

    def edit_sticker(self, sticker: Any,
                     options: dict[str, Any]) -> None:
        for key in ("name", "description", "emoji"):
            if key in options:
                setattr(sticker, key, options[key])
        self._record("edit_sticker", sticker, options,
                     text=str(options.get("name", "")))

    def delete_sticker(self, sticker: Any,
                       options: dict[str, Any]) -> None:
        sticker.deleted = True
        self._record("delete_sticker", sticker, options,
                     text=sticker.name)

    def create_soundboard_sound(
            self, guild: Any, name: str, path: str,
            options: dict[str, Any]) -> FakeSoundboardSound:
        self._next_sound_id += 1
        sound = FakeSoundboardSound(
            id=str(self._next_sound_id), name=name,
            volume=float(options.get("volume", 1)),
            emoji=str(options.get("emoji", "") or ""),
            guild=guild, creator=self.current_author)
        guild.soundboard_sounds.append(sound)
        recorded = dict(options)
        recorded["path"] = path
        self._record("create_soundboard_sound", sound, recorded,
                     text=name)
        return sound

    def list_soundboard_sounds(self, guild: Any) -> list[Any]:
        return [sound for sound in guild.soundboard_sounds
                if not sound.deleted]

    def find_soundboard_sound(self, guild: Any,
                              wanted: str) -> Any:
        return self._find(guild, "soundboard_sounds", wanted)

    def edit_soundboard_sound(self, sound: Any,
                              options: dict[str, Any]) -> None:
        for key in ("name", "volume", "emoji"):
            if key in options:
                setattr(sound, key, options[key])
        self._record("edit_soundboard_sound", sound, options,
                     text=str(options.get("name", "")))

    def delete_soundboard_sound(self, sound: Any,
                                options: dict[str, Any]) -> None:
        sound.deleted = True
        self._record("delete_soundboard_sound", sound, options,
                     text=sound.name)

    def play_soundboard_sound(self, channel: Any, sound: Any,
                              options: dict[str, Any]) -> None:
        if isinstance(sound, str):
            guild = getattr(channel, "guild", None) or (
                self.current_guild)
            found = self.find_soundboard_sound(guild, sound) \
                if guild is not None else None
            if found is None:
                raise SabaError(
                    f"サウンドボード音声 {sound} が見つかりません。")
            sound = found
        if getattr(sound, "deleted", False):
            raise SabaError("このサウンドボード音声は削除されています。")
        self._record("play_soundboard_sound", sound, options,
                     text=str(getattr(sound, "name", "") or ""))

    def create_role(self, guild: Any, name: str, color: str,
                    options: dict[str, Any] | None = None) -> FakeRole:
        options = options or {}
        self._next_role_id += 1
        role = FakeRole(
            id=str(self._next_role_id),
            name=name, color=color or "#99AAB5",
            position=int(options.get(
                "position", len(guild.roles) + 1)),
            guild=guild,
            hoist=bool(options.get("hoist", False)),
            mentionable=bool(options.get("mentionable", False)),
            permissions=list(options.get("permissions", [])))
        guild.roles.append(role)
        self._record("create_role", role, options, text=name)
        return role

    def create_channel(self, guild: Any, name: str,
                       channel_type: str,
                       options: dict[str, Any] | None = None
                       ) -> FakeChannel:
        options = options or {}
        self._next_channel_id += 1
        category = options.get("category")
        channel = FakeChannel(
            id=str(self._next_channel_id),
            name=name, type=channel_type or "text", guild=guild,
            topic=str(options.get("topic", "") or ""),
            position=int(options.get(
                "position", len(guild.channels))),
            category=category, parent=category,
            slowmode_delay=int(options.get("slowmode_delay", 0)),
            nsfw=bool(options.get("nsfw", False)),
            default_sort_order=str(options.get(
                "default_sort_order", "latest_activity")),
            default_layout=str(options.get(
                "default_layout", "not_set")),
            require_tag=bool(options.get("require_tag", False)),
            default_thread_slowmode=int(options.get(
                "default_thread_slowmode", 0)),
            default_reaction_emoji=str(options.get(
                "default_reaction_emoji", "") or ""))
        guild.channels.append(channel)
        recorded = {k: v for k, v in options.items() if k != "category"}
        recorded["category_id"] = str(getattr(category, "id", "") or "")
        self._record("create_channel", channel, recorded, text=name)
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
                 seed: int | None = None,
                 environ: dict[str, str] | None = None,
                 shared_store: Any = None,
                 shared_store_path: str | Path | None = None) -> None:
        if program.imports:
            raise SabaError(
                "import を使う場合は FakeDiscord.from_file で"
                "読み込んでください（相対パスの解決にファイルの"
                "場所が必要です）。", None, program.filename)
        self.warnings = check_program(program).warnings
        self.program = program
        # 💡 同期API用のイベントループとコマンド索引（使い回す）
        self._loop: Any = None
        self._loop_thread: int | None = None
        self._command_index: dict[str, ast.Command] | None = None
        self.adapter = _RecordingAdapter()
        # 💡 env() / owner_env の読み取り元。既定は空で実環境は
        # 読まない（テストの再現性と秘密情報の混入防止のため）
        self._environ: dict[str, str] = dict(environ or {})
        self.adapter.environ = self._environ
        self._reloader: ProgramReloader | None = None
        # 💡 種を指定すると乱数の結果を再現できる
        self.adapter.rng = random.Random(seed)
        bot_name = program.bot.name if program.bot else ""
        self.bot_info = FakeBotInfo(name=bot_name)
        if program.bot is not None:
            self.bot_info.timezone = program.bot.timezone_name
            self.bot_info.shard_count = (
                program.bot.shard_count or 1)
            self.bot_info.shard_ids = list(program.bot.shard_ids)
        self.adapter.bot_info = self.bot_info
        self.disconnect_count = 0
        self.reconnect_count = 0
        if program.bot is not None and program.bot.presence_status:
            self.adapter.apply_presence(
                program.bot.presence_status,
                program.bot.presence_activity,
                program.bot.presence_text,
                program.bot.presence_url)
        self.sessions: dict[str, dict[str, Any]] = {}
        self.now = 0.0
        # 💡 bot.uptime は偽の時計（advance_time）で進む
        self.bot_info._now_source = lambda: self.now
        self.cooldowns = CooldownTracker()
        # 💡 偽Botの権限。既定は全部あり、テストで絞れる
        self._bot_permissions: set[str] | None = None
        # 💡 store は既定でメモリ内。store_path で永続化を再現できる
        if store is not None:
            self.store = store
        elif store_path is not None:
            self.store = SqliteStore(store_path)
        else:
            self.store = MemoryStore()
        # 💡 共有storeも既定はメモリ内。複数Botの連携は、同じ
        # shared_store（メモリ）か同じ shared_store_path（SQLite）を
        # 複数の FakeDiscord へ渡して再現する。注入された共有側は
        # close() で閉じない（他のBotが使い続けるため）
        self._owns_shared_store = False
        if shared_store is not None:
            self.shared_store = shared_store
        elif shared_store_path is not None:
            self.shared_store = SqliteStore(shared_store_path)
            self._owns_shared_store = True
        elif has_shared_store(program):
            self.shared_store = MemoryStore()
            self._owns_shared_store = True
        else:
            self.shared_store = None
        if self.shared_store is not None:
            try:
                # 💡 型と default の食い違いは起動時に分かる形にする
                self.shared_store.register_shared_schema(
                    program.stores, program.filename,
                    histories=program.histories)
            except BaseException:
                # 💡 初期化に失敗したら開いたDBを閉じる
                # 💡 （Windowsでは開いたままのファイルが消せない）
                if store_path is not None:
                    self.store.close()
                if self._owns_shared_store:
                    self.shared_store.close()
                raise
        # 💡 定時実行用の偽の時計
        self.clock = (clock or datetime.now(timezone.utc)).astimezone(
            timezone.utc)
        self.guilds: list[FakeGuild] = []
        self._guild_ids: set[str] = set()
        self._default_guild: FakeGuild | None = None
        self._next_due: dict[str, datetime] = {
            decl.name: next_run(self.clock, decl)
            for decl in program.schedules}
        self.adapter.clock_now = lambda: self.clock
        # 💡 再起動時 skip の場合は期限切れを落としておく
        if (program.bot is not None
                and program.bot.reminder_restart == "skip"):
            self.store.drop_overdue_reminders(self.clock.timestamp())

    @property
    def environ(self) -> dict[str, str]:
        """env() / owner_env が読む偽の環境変数。"""
        return self._environ

    @environ.setter
    def environ(self, value: dict[str, str]) -> None:
        self._environ = dict(value)
        self.adapter.environ = self._environ

    @property
    def bot_permissions(self) -> set[str] | None:
        return self._bot_permissions

    @bot_permissions.setter
    def bot_permissions(self, value: set[str] | None) -> None:
        self._bot_permissions = value
        self.adapter.bot_member.permissions = (
            set(PERMISSION_NAMES) if value is None else set(value))

    @property
    def execution_logs(self) -> list[str]:
        """実行ログ（execution_log enabled のときだけ入る）。"""
        return list(self.adapter.execution_logs)

    def set_tts_speakers(
            self, speakers: list[dict[str, Any]]) -> None:
        """話者一覧のスタブを用意する（実取得はしない）。"""
        self.adapter.tts_speakers_stub = [dict(s) for s in speakers]

    def set_external_stub(self, name: str, result: Any) -> None:
        """外部コマンドのスタブ結果を用意する（実実行はしない）。"""
        self.adapter.external_stubs[name] = result

    @property
    def external_calls(self) -> list[dict[str, Any]]:
        return list(self.adapter.external_calls)

    def add_file(self, path: str, data: bytes) -> None:
        """Botフォルダ内の仮想ファイルを用意する。"""
        self.adapter.files[
            validate_relative_path(path, "add_file")] = data

    def file_bytes(self, path: str) -> bytes | None:
        """仮想ファイルの中身を返す。無ければ None。"""
        return self.adapter.files.get(path)

    def __del__(self) -> None:
        # 💡 close 忘れでもイベントループの警告を出さない
        loop = getattr(self, "_loop", None)
        if loop is not None and not loop.is_closed():
            try:
                loop.close()
            except RuntimeError:
                pass

    def close(self) -> None:
        if self._loop is not None and not self._loop.is_closed():
            import asyncio

            pending = [task for task in asyncio.all_tasks(self._loop)
                       if not task.done()]
            for task in pending:
                task.cancel()
            if pending:
                self._loop.run_until_complete(
                    asyncio.gather(*pending, return_exceptions=True))
            self._loop.close()
        self._loop = None
        self._loop_thread = None
        self.store.close()
        if self._owns_shared_store and self.shared_store is not None:
            self.shared_store.close()

    # 📌 同期APIの実行（イベントループを使い回す）
    def _run_sync(self, coroutine: Any) -> Any:
        import asyncio

        try:
            asyncio.get_running_loop()
        except RuntimeError:
            pass
        else:
            coroutine.close()
            raise RuntimeError(
                "asyncio.run() cannot be called from a running "
                "event loop")
        thread_id = threading.get_ident()
        if (self._loop is None or self._loop.is_closed()
                or self._loop_thread != thread_id):
            self._loop = asyncio.new_event_loop()
            self._loop_thread = thread_id
            weakref.finalize(self, _close_loop, self._loop)
        asyncio.set_event_loop(self._loop)
        try:
            return self._loop.run_until_complete(coroutine)
        finally:
            asyncio.set_event_loop(None)

    def _register_guild(self, guild: FakeGuild | None) -> None:
        if guild is not None:
            guild.sync()
            if guild.id and guild.id not in self._guild_ids:
                # 💡 外から guilds を差し替えられた場合に備える
                if len(self._guild_ids) != len(self.guilds):
                    self._guild_ids = {known.id for known in self.guilds}
                if guild.id not in self._guild_ids:
                    self.guilds.append(guild)
                    self._guild_ids.add(guild.id)

    # 📌 読み込み
    @classmethod
    def from_source(
        cls, source: str, filename: str | None = None, **kwargs: Any
    ) -> "FakeDiscord":
        return cls(parse_source(source, filename), **kwargs)

    @classmethod
    def from_file(cls, path: str | Path, **kwargs: Any) -> "FakeDiscord":
        # 💡 import を解決して読み込む
        program = load_program(path)
        fake = cls(program, **kwargs)
        try:
            fake._reloader = ProgramReloader(path)
            fake._reloader.program = program
            fake._reloader._stamps = (
                ProgramReloader._current_stamps(program))
        except SabaError:
            fake._reloader = None
        return fake

    # 📌 外部HTTPスタブとホットリロード
    def add_http_response(
            self, url: str, status: int = 200, text: str = "",
            json_data: Any = None,
            headers: dict[str, str] | None = None,
            method: str | None = None) -> None:
        """外部HTTPのスタブ応答を用意する（実通信はしない）。"""
        key = ((method or "").upper(), url)
        self.adapter.http_stubs[key] = {
            "status": status, "text": text, "json": json_data,
            "headers": headers or {},
        }

    @property
    def http_requests(self) -> list[dict[str, Any]]:
        """記録された外部HTTPリクエスト（認証情報は伏せ済み）。"""
        return list(self.adapter.http_requests)

    def guild_shard_id(self, guild: FakeGuild) -> int:
        """サーバーが属するシャード番号を返す。"""
        count = self.bot_info.shard_count or 1
        try:
            return (int(guild.id) >> 22) % count
        except (TypeError, ValueError):
            return 0

    def reload(self) -> bool:
        """ファイルが変わっていれば読み直す。採用したら True。

        壊れた版は SabaError になり、前の版で動き続ける。
        from_file で読み込んだ場合だけ使える。
        """
        if self._reloader is None:
            raise SabaError(
                "reload は FakeDiscord.from_file で読み込んだ"
                "場合だけ使えます。", None, self.program.filename)
        candidate = self._reloader.check_changed()
        if candidate is None:
            return False
        self._adopt_program(candidate)
        return True

    def reload_program(self, program: ast.Program) -> None:
        """検査を通ったプログラムへ差し替える（テスト用）。"""
        self.warnings = check_program(program).warnings
        self._adopt_program(program)

    def _adopt_program(self, program: ast.Program) -> None:
        if has_shared_store(program):
            if self.shared_store is None:
                self.shared_store = MemoryStore()
                self._owns_shared_store = True
            self.shared_store.register_shared_schema(
                program.stores, program.filename,
                histories=program.histories)
        self.program = program
        self._command_index = None
        if program.bot is not None:
            self.bot_info.name = program.bot.name
            self.bot_info.timezone = program.bot.timezone_name
            self.bot_info.shard_count = program.bot.shard_count or 1
            self.bot_info.shard_ids = list(program.bot.shard_ids)
            if program.bot.presence_status:
                self.adapter.apply_presence(
                    program.bot.presence_status,
                    program.bot.presence_activity,
                    program.bot.presence_text,
                    program.bot.presence_url)
        self._next_due = {
            decl.name: next_run(self.clock, decl)
            for decl in program.schedules}
        # 💡 永続でない部品セッションは捨てる
        self.sessions = {
            key: value for key, value in self.sessions.items()
            if value.get("persistent")}

    # 📌 履歴の種まきと投票の再現
    def add_message(self, content: str = "", *,
                    author: FakeMember | None = None,
                    channel: FakeChannel | None = None,
                    guild: FakeGuild | None = None,
                    **kwargs: Any) -> FakeMessage:
        """履歴へメッセージを1件足す（fetch / purge の検証用）。"""
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        self._register_guild(guild)
        if "id" not in kwargs:
            self.adapter._next_message_id += 1
            kwargs["id"] = str(self.adapter._next_message_id)
        message = FakeMessage(
            content=content, author=author, channel=channel,
            guild=guild, **kwargs)
        return self.adapter.register_message(message)

    def messages(self, channel: FakeChannel | None = None
                 ) -> list[FakeMessage]:
        """チャンネル履歴（古い順、削除済みを除く）を返す。"""
        channel = channel or FakeChannel()
        return [m for m in self.adapter._history(channel)
                if not m.deleted]

    def vote_poll(self, message: FakeMessage,
                  answer: str | int, *,
                  member: FakeMember | None = None) -> FakePoll:
        """投票へ1票入れる。answer は本文か1始まりの番号。"""
        if message.poll is None:
            raise SabaError("このメッセージには投票がありません。",
                            None, self.program.filename)
        if message.poll.finalized:
            raise SabaError("この投票は終了しています。",
                            None, self.program.filename)
        target = None
        for index, candidate in enumerate(message.poll.answers):
            if answer == candidate.text or answer == index + 1:
                target = candidate
                break
        if target is None:
            raise SabaError("投票の選択肢がありません。",
                            None, self.program.filename)
        target.votes += 1
        return message.poll

    # 📌 イベント投入
    def dispatch_ready(self) -> ExecutionResult:
        return self._run_sync(self._dispatch_ready())

    async def _dispatch_ready(self) -> ExecutionResult:
        if (self.program.bot is not None
                and self.program.bot.presence_status):
            self.adapter.apply_presence(
                self.program.bot.presence_status,
                self.program.bot.presence_activity,
                self.program.bot.presence_text,
                self.program.bot.presence_url)
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                self.program, self.adapter, {"bot": self.bot_info}, "ready",
                store=self.store, shared_store=self.shared_store)
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        # 💡 再起動時に期限を過ぎていた分はここで1回だけ実行する
        due_result = await self._dispatch_due_reminders()
        merged.actions.extend(due_result.actions)
        merged.stopped = merged.stopped or due_result.stopped
        self._register_sessions(merged, None)
        return merged

    # 📌 権限ゲート
    def _permission_notice(
            self, permissions: list[str],
            bot_permissions: list[str] | None = None,
            actor: FakeMember | None = None,
            check_actor: bool = False,
            check_bot: bool = True,
            bot_owner_only: bool = False
    ) -> ExecutionResult | None:
        """実行者・Botオーナー・Botの順に宣言を判定する。

        permission は実行者（check_actor のとき）とBotの両方、
        bot_permission はBotだけに要求する。ハンドラでは
        従来どおり実行者権限は判定しない。
        """
        if check_actor and actor is not None and permissions:
            if "administrator" not in actor.permissions and not set(
                    permissions) <= actor.permissions:
                return ExecutionResult(actions=[Action(
                    kind="notice",
                    text="このコマンドを使う権限がありません。")])
        if bot_owner_only:
            actor_id = actor.id if actor is not None else ""
            if not is_bot_owner_id(
                    self.program, actor_id, self._environ):
                return ExecutionResult(actions=[Action(
                    kind="notice", text=BOT_OWNER_NOTICE)])
        required = set(permissions) | set(bot_permissions or [])
        if check_bot and self.bot_permissions is not None and required:
            if "administrator" not in self.bot_permissions and not (
                    required <= self.bot_permissions):
                return ExecutionResult(actions=[Action(
                    kind="notice",
                    text="Botに必要な権限がありません。"
                    "Botの権限とロール順位を確認してください。")])
        return None

    # 📌 追加イベントの投入
    def dispatch_event(self, event: str, context: dict[str, Any] | None = None,
                       *, member: FakeMember | None = None,
                       guild: FakeGuild | None = None) -> ExecutionResult:
        return self._run_sync(self._dispatch_event(
            event, context or {}, member=member, guild=guild))

    async def _dispatch_event(self, event: str, context: dict[str, Any],
                              *, member: FakeMember | None = None,
                              guild: FakeGuild | None = None
                              ) -> ExecutionResult:
        guild = guild or context.get("guild") or FakeGuild()
        self._register_guild(guild)
        member = member or context.get("member") or FakeMember()
        if guild.id:
            if member.guild is None:
                member.guild = guild
            if all(known.id != member.id for known in guild.members):
                guild.members.append(member)
            guild.sync()
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != event:
                continue
            notice = self._permission_notice(
                handler.permissions, handler.bot_permissions,
                actor=member,
                bot_owner_only=handler.bot_owner_only)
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
                              store=self.store, shared_store=self.shared_store)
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
        if not _has_member(guild.members, member):
            guild.members.append(member)
        return self.dispatch_event(
            "member_join", {"member": member, "guild": guild},
            member=member, guild=guild)

    def dispatch_member_leave(self, member: FakeMember | None = None,
                              guild: FakeGuild | None = None
                              ) -> ExecutionResult:
        member = member or FakeMember()
        guild = guild or FakeGuild()
        if _has_member(guild.members, member):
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
                              guild: FakeGuild | None = None,
                              embeds: list[dict[str, Any]] | None = None
                              ) -> ExecutionResult:
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        before_msg = FakeMessage(content=before, author=author,
                                 channel=channel, guild=guild)
        after_msg = FakeMessage(content=after, author=author,
                                channel=channel, guild=guild,
                                embeds=list(embeds or []))
        return self.dispatch_event(
            "message_edit",
            {"message": after_msg, "before": before_msg,
             "after": after_msg, "author": author, "member": author,
             "channel": channel, "guild": guild},
            member=author, guild=guild)

    def dispatch_message_delete(self, content: str = "", *,
                                author: FakeMember | None = None,
                                channel: FakeChannel | None = None,
                                guild: FakeGuild | None = None,
                                embeds: list[dict[str, Any]] | None = None
                                ) -> ExecutionResult:
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        self._register_guild(guild)
        message = FakeMessage(content=content, author=author,
                              channel=channel, guild=guild, deleted=True,
                              embeds=list(embeds or []))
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
        users = message.reaction_users.setdefault(emoji, [])
        if event == "reaction_add":
            if emoji not in message.reactions:
                message.reactions.append(emoji)
            if all(user.id != member.id for user in users):
                users.append(member)
        if event == "reaction_remove":
            users = [user for user in users if user.id != member.id]
            message.reaction_users[emoji] = users
            if not users and emoji in message.reactions:
                message.reactions.remove(emoji)
        reaction = FakeReaction(
            emoji=emoji,
            count=len(message.reaction_users.get(emoji, [])),
            message=message, member=member,
            channel=message.channel, guild=guild,
            me=any(user.id == self.adapter.bot_member.id
                   for user in message.reaction_users.get(emoji, [])))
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

    def finish_recording(self, guild: FakeGuild | None = None
                         ) -> ExecutionResult:
        """録音を終えたことにし、終了・文字起こしイベントを流す。

        stop_recording の後に呼ぶ。文字起こし指定があった場合は
        on transcription も流す。
        """
        state = None
        if guild is not None:
            state = self.adapter._voice_state(guild)
        else:
            state = next(
                (st for st in self.adapter.voice_states.values()
                 if st.get("last_recording") is not None), None)
        if state is None or state.get("last_recording") is None:
            return ExecutionResult()
        recording = state["last_recording"]
        transcript = state.get("last_transcript")
        state["last_recording"] = None
        state["last_transcript"] = None
        target_guild = guild or state["guild"]
        merged = self.dispatch_event(
            "recording_end",
            {"recording": recording, "channel": recording.channel,
             "guild": target_guild}, guild=target_guild)
        if transcript is not None:
            extra = self.dispatch_event(
                "transcription",
                {"transcript": transcript,
                 "channel": recording.channel,
                 "guild": target_guild}, guild=target_guild)
            merged.actions.extend(extra.actions)
            merged.stopped = merged.stopped or extra.stopped
        return merged

    def dispatch_transcription(
            self, text: str = "（偽Discordの文字起こし）", *,
            member: FakeMember | None = None,
            channel: FakeChannel | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = channel or FakeChannel(guild=guild)
        transcript = Transcript(
            text=text, member=member, channel=channel, guild=guild)
        return self.dispatch_event(
            "transcription",
            {"transcript": transcript, "member": member,
             "author": member, "channel": channel, "guild": guild},
            member=member, guild=guild)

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
        # 💡 再参加したら退出状態を戻す
        guild.left = False
        guild.leave_reason = ""
        return self.dispatch_event(
            "guild_join", {"guild": guild}, guild=guild)

    def dispatch_guild_leave(self, guild: FakeGuild | None = None
                             ) -> ExecutionResult:
        guild = guild or FakeGuild()
        guild.left = True
        return self.dispatch_event(
            "guild_leave", {"guild": guild}, guild=guild)

    def dispatch_channel_update(self, before: FakeChannel,
                                after: FakeChannel,
                                guild: FakeGuild | None = None
                                ) -> ExecutionResult:
        guild = guild or after.guild or FakeGuild()
        return self.dispatch_event(
            "channel_update",
            {"channel": after, "before": before, "after": after,
             "guild": guild}, guild=guild)

    def dispatch_role_update(self, before: FakeRole, after: FakeRole,
                             guild: FakeGuild | None = None
                             ) -> ExecutionResult:
        guild = guild or after.guild or FakeGuild()
        return self.dispatch_event(
            "role_update",
            {"role": after, "before": before, "after": after,
             "guild": guild}, guild=guild)

    def dispatch_message_bulk_delete(
            self, messages: list[FakeMessage] | int = 3, *,
            channel: FakeChannel | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = channel or FakeChannel(guild=guild)
        if isinstance(messages, int):
            items = [
                self.add_message(f"削除対象{i + 1}", channel=channel,
                                 guild=guild)
                for i in range(messages)]
        else:
            items = list(messages)
            for message in items:
                self.adapter.register_message(message)
        for message in items:
            message.deleted = True
        return self.dispatch_event(
            "message_bulk_delete",
            {"messages": items, "message_count": len(items),
             "channel": channel, "guild": guild}, guild=guild)

    def dispatch_thread_create(self, thread: FakeThread | None = None,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        guild = guild or FakeGuild()
        thread = thread or FakeThread(name="new-thread", guild=guild)
        thread.guild = guild
        if thread not in guild.threads:
            guild.threads.append(thread)
        return self.dispatch_event(
            "thread_create",
            {"thread": thread, "channel": thread, "guild": guild},
            guild=guild)

    def dispatch_thread_delete(self, thread: FakeThread | None = None,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        guild = guild or FakeGuild()
        thread = thread or FakeThread(name="old-thread", guild=guild)
        thread.deleted = True
        if thread in guild.threads:
            guild.threads.remove(thread)
        return self.dispatch_event(
            "thread_delete",
            {"thread": thread, "channel": thread, "guild": guild},
            guild=guild)

    def dispatch_thread_update(self, before: FakeThread,
                               after: FakeThread,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        guild = guild or after.guild or FakeGuild()
        return self.dispatch_event(
            "thread_update",
            {"thread": after, "channel": after, "before": before,
             "after": after, "guild": guild}, guild=guild)

    def dispatch_thread_member_join(
            self, member: FakeMember | None = None, *,
            thread: FakeThread | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        member = member or FakeMember(guild=guild)
        thread = thread or FakeThread(name="thread", guild=guild)
        if not _has_member(thread.members, member):
            thread.members.append(member)
        return self.dispatch_event(
            "thread_member_join",
            {"thread": thread, "channel": thread, "member": member,
             "guild": guild}, member=member, guild=guild)

    def dispatch_thread_member_leave(
            self, member: FakeMember | None = None, *,
            thread: FakeThread | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        member = member or FakeMember(guild=guild)
        thread = thread or FakeThread(name="thread", guild=guild)
        if _has_member(thread.members, member):
            thread.members.remove(member)
        return self.dispatch_event(
            "thread_member_leave",
            {"thread": thread, "channel": thread, "member": member,
             "guild": guild}, member=member, guild=guild)

    def dispatch_invite_create(self, invite: FakeInvite | None = None,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = FakeChannel(guild=guild)
        invite = invite or FakeInvite(channel=channel, guild=guild)
        invite.guild = guild
        if invite.channel is None:
            invite.channel = channel
        if invite not in guild.invites:
            guild.invites.append(invite)
        return self.dispatch_event(
            "invite_create",
            {"invite": invite, "channel": invite.channel,
             "guild": guild}, guild=guild)

    def dispatch_invite_delete(self, invite: FakeInvite | None = None,
                               guild: FakeGuild | None = None
                               ) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = FakeChannel(guild=guild)
        invite = invite or FakeInvite(channel=channel, guild=guild)
        invite.deleted = True
        if invite in guild.invites:
            guild.invites.remove(invite)
        return self.dispatch_event(
            "invite_delete",
            {"invite": invite, "channel": invite.channel or channel,
             "guild": guild}, guild=guild)

    def dispatch_emoji_update(
            self, before: list[FakeEmoji] | None = None,
            after: list[FakeEmoji] | None = None, *,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        before = list(before or [])
        after = list(after if after is not None
                     else [FakeEmoji(guild=guild)])
        for emoji in after:
            emoji.guild = guild
        guild.emojis = after
        return self.dispatch_event(
            "emoji_update",
            {"guild": guild, "before": before, "after": after,
             "emojis": after}, guild=guild)

    def dispatch_sticker_update(
            self, before: list[FakeSticker] | None = None,
            after: list[FakeSticker] | None = None, *,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        before = list(before or [])
        after = list(after if after is not None
                     else [FakeSticker(guild=guild)])
        for sticker in after:
            sticker.guild = guild
        guild.stickers = after
        return self.dispatch_event(
            "sticker_update",
            {"guild": guild, "before": before, "after": after,
             "stickers": after}, guild=guild)

    def dispatch_presence_update(
            self, member: FakeMember | None = None, *,
            before_status: str = "offline",
            after_status: str = "online", activity: str = "",
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        member = member or FakeMember(guild=guild)
        member.guild = guild
        before = FakePresence(
            status=before_status, member=member, guild=guild)
        member.status = after_status
        member.activity = activity
        member.activities = [activity] if activity else []
        after = member.presence
        return self.dispatch_event(
            "presence_update",
            {"member": member, "before": before, "after": after,
             "presence": after, "guild": guild},
            member=member, guild=guild)

    def dispatch_typing_start(
            self, member: FakeMember | None = None, *,
            channel: FakeChannel | None = None,
            guild: FakeGuild | None = None,
            dm: bool = False) -> ExecutionResult:
        member = member or FakeMember()
        if dm:
            channel = channel or FakeChannel(
                name="dm", type="private")
            guild = guild or FakeGuild(id="", name="")
        else:
            guild = guild or FakeGuild()
            channel = channel or FakeChannel(guild=guild)
            member.guild = guild
        return self.dispatch_event(
            "typing_start",
            {"member": member, "author": member, "channel": channel,
             "guild": guild,
             "started_at": "2026-01-01T00:00:00+00:00"},
            member=member, guild=guild)

    def dispatch_webhook_update(
            self, channel: FakeChannel | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        channel = channel or FakeChannel(guild=guild)
        return self.dispatch_event(
            "webhook_update", {"channel": channel, "guild": guild},
            guild=guild)

    def _dispatch_scheduled_event(
            self, event: str,
            scheduled: FakeScheduledEvent | None,
            guild: FakeGuild | None) -> ExecutionResult:
        guild = guild or FakeGuild()
        scheduled = scheduled or FakeScheduledEvent(guild=guild)
        scheduled.guild = guild
        if event == "scheduled_event_start":
            scheduled.status = "active"
        elif event == "scheduled_event_end":
            scheduled.status = "completed"
        elif event == "scheduled_event_delete":
            if scheduled in guild.scheduled_events:
                guild.scheduled_events.remove(scheduled)
        elif scheduled not in guild.scheduled_events:
            guild.scheduled_events.append(scheduled)
        return self.dispatch_event(
            event,
            {"event": scheduled, "scheduled_event": scheduled,
             "channel": scheduled.channel, "guild": guild},
            guild=guild)

    def dispatch_scheduled_event_create(
            self, event: FakeScheduledEvent | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        return self._dispatch_scheduled_event(
            "scheduled_event_create", event, guild)

    def dispatch_scheduled_event_update(
            self, before: FakeScheduledEvent,
            after: FakeScheduledEvent,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or after.guild or FakeGuild()
        after.guild = guild
        return self.dispatch_event(
            "scheduled_event_update",
            {"event": after, "scheduled_event": after,
             "before": before, "after": after,
             "channel": after.channel, "guild": guild}, guild=guild)

    def dispatch_scheduled_event_delete(
            self, event: FakeScheduledEvent | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        return self._dispatch_scheduled_event(
            "scheduled_event_delete", event, guild)

    def dispatch_scheduled_event_start(
            self, event: FakeScheduledEvent | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        return self._dispatch_scheduled_event(
            "scheduled_event_start", event, guild)

    def dispatch_scheduled_event_end(
            self, event: FakeScheduledEvent | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        return self._dispatch_scheduled_event(
            "scheduled_event_end", event, guild)

    def dispatch_automod_rule_create(
            self, rule: FakeAutoModRule | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        rule = rule or FakeAutoModRule(guild=guild)
        rule.guild = guild
        return self.dispatch_event(
            "automod_rule_create", {"rule": rule, "guild": guild},
            guild=guild)

    def dispatch_automod_rule_update(
            self, before: FakeAutoModRule, after: FakeAutoModRule,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or after.guild or FakeGuild()
        return self.dispatch_event(
            "automod_rule_update",
            {"rule": after, "before": before, "after": after,
             "guild": guild}, guild=guild)

    def dispatch_automod_rule_delete(
            self, rule: FakeAutoModRule | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        rule = rule or FakeAutoModRule(guild=guild)
        return self.dispatch_event(
            "automod_rule_delete", {"rule": rule, "guild": guild},
            guild=guild)

    def dispatch_automod_execution(
            self, execution: FakeAutoModExecution | None = None, *,
            member: FakeMember | None = None,
            channel: FakeChannel | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        member = member or FakeMember(guild=guild)
        channel = channel or FakeChannel(guild=guild)
        execution = execution or FakeAutoModExecution(
            member=member, channel=channel, guild=guild)
        execution.member = execution.member or member
        execution.channel = execution.channel or channel
        execution.guild = guild
        rule = FakeAutoModRule(
            id=execution.rule_id, name=execution.rule_name,
            guild=guild)
        return self.dispatch_event(
            "automod_execution",
            {"execution": execution, "rule": rule,
             "member": execution.member,
             "author": execution.member,
             "channel": execution.channel, "guild": guild},
            member=execution.member, guild=guild)

    def dispatch_audit_log_create(
            self, entry: FakeAuditLogEntry | None = None, *,
            member: FakeMember | None = None,
            guild: FakeGuild | None = None) -> ExecutionResult:
        guild = guild or FakeGuild()
        member = member or FakeMember(guild=guild)
        entry = entry or FakeAuditLogEntry(user=member, guild=guild)
        entry.user = entry.user or member
        entry.guild = guild
        return self.dispatch_event(
            "audit_log_create",
            {"entry": entry, "member": entry.user,
             "author": entry.user, "guild": guild},
            member=entry.user, guild=guild)

    def dispatch_disconnect(self) -> ExecutionResult:
        self.disconnect_count += 1
        return self._run_sync(self._dispatch_connection(
            "disconnect",
            {"bot": self.bot_info,
             "disconnect_count": self.disconnect_count}))

    def dispatch_reconnect(self) -> ExecutionResult:
        self.reconnect_count += 1
        return self._run_sync(self._dispatch_connection(
            "reconnect",
            {"bot": self.bot_info,
             "reconnect_count": self.reconnect_count}))

    async def _dispatch_connection(
            self, event: str, context: dict[str, Any]
            ) -> ExecutionResult:
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != event:
                continue
            runtime = Runtime(
                self.program, self.adapter, context, event,
                store=self.store, shared_store=self.shared_store)
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        return merged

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
        return self._run_sync(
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
        self.adapter.register_message(message)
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
            notice = self._permission_notice(
                handler.permissions, handler.bot_permissions,
                actor=author, check_bot=not dm,
                bot_owner_only=handler.bot_owner_only)
            if notice is not None:
                merged.actions.extend(notice.actions)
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
                              store=self.store, shared_store=self.shared_store)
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
        if kind == "integer":
            try:
                return int(token)
            except ValueError:
                return _PREFIX_INVALID
        if kind == "boolean":
            lowered = token.lower()
            if lowered in {"true", "yes", "on", "1", "はい"}:
                return True
            if lowered in {"false", "no", "off", "0", "いいえ"}:
                return False
            return _PREFIX_INVALID
        if kind in {"member", "user", "mentionable", "role", "channel",
                    "text_channel", "voice_channel"}:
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
        if kind in {"channel", "text_channel", "voice_channel"}:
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
            if kind == "text_channel" and channel.type not in {
                    "text", "news"}:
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
        if self._command_index is None:
            self._command_index = {
                command.qualified_name: command
                for command in self.program.slash_commands()}
        found = self._command_index.get(name)
        if found is not None:
            return found
        normalized = " ".join(name.replace("/", " ").split())
        return self._command_index.get(normalized)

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
        return self._run_sync(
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
        return self._run_sync(self._run_context_menu(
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
        return self._run_sync(self._autocomplete(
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
        if command.bot_owner_only and not is_bot_owner_id(
                self.program, member.id, self._environ):
            return []
        if channel_notice(command, self.program, self._environ,
                          channel.id,
                          shared_store=self.shared_store) is not None:
            return []
        self._register_guild(guild)
        if guild.id:
            if member.guild is None:
                member.guild = guild
            if channel.guild is None:
                channel.guild = guild
            if all(known.id != member.id for known in guild.members):
                guild.members.append(member)
            guild.sync()
        interaction = FakeInteraction(
            member=member, channel=channel, guild=guild)
        context = {
            "interaction": interaction, "member": member,
            "author": member, "channel": channel, "guild": guild,
            "bot": self.bot_info,
        }
        runtime = Runtime(self.program, self.adapter, context, "command",
                          store=self.store, shared_store=self.shared_store)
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

    def registered_option_names(self, name: str) -> list[str]:
        """Discord へ登録される順のオプション名（required 優先）。"""
        command = self.find_command(name)
        if command is None:
            raise SabaError(
                f"コマンド {name} がありません。", None,
                self.program.filename)
        return [option.name
                for option in registration_options(command)]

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
        known = {option.name for option in command.options} \
            if values else ()
        for key in values:
            if key not in known:
                raise SabaError(
                    f"コマンド {command.qualified_name} にオプション "
                    f"{key} がありません。",
                    command.line,
                    self.program.filename,
                )
        # 💡 制限なし・通常文脈は判定関数を呼ばない高速経路
        unrestricted = (
            context == "guild" and install == "guild"
            and not command.guild_ids and command.contexts is None
            and command.installs is None
            and not command.channel_ids and not command.channel_env
            and not command.permissions
            and not command.bot_permissions
            and not command.bot_owner_only
            and not command.cooldown_seconds)
        notice_text = None if unrestricted else context_notice(
            command, context=context, install=install,
            guild_id=guild.id if context == "guild" else "")
        if notice_text is not None:
            return ExecutionResult(actions=[Action(
                kind="notice", text=notice_text, ephemeral=True)])
        channel_text = None if unrestricted else channel_notice(
            command, self.program, self._environ, channel.id,
            shared_store=self.shared_store)
        if channel_text is not None:
            return ExecutionResult(actions=[Action(
                kind="notice", text=channel_text, ephemeral=True)])
        if command.permissions and context != "guild":
            return ExecutionResult(actions=[Action(
                kind="notice",
                text="このコマンドを使う権限がありません。",
                ephemeral=True)])
        notice = None if unrestricted else self._permission_notice(
            command.permissions, command.bot_permissions,
            actor=member, check_actor=True,
            check_bot=context == "guild",
            bot_owner_only=command.bot_owner_only)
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
        remaining = 0.0 if unrestricted else self.cooldowns.check(
            command, user_id=member.id,
            guild_id=guild.id if context == "guild" else "",
            channel_id=channel.id, now=self.now)
        if remaining > 0:
            return ExecutionResult(actions=[Action(
                kind="notice", text=cooldown_notice(remaining),
                ephemeral=True)])
        runtime = Runtime(
            self.program, self.adapter, context_vars, context_kind,
            store=self.store, shared_store=self.shared_store)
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
        return self._run_sync(self._dispatch_schedule(name, guild=guild))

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
        notice = self._permission_notice(
            decl.permissions, decl.bot_permissions)
        if notice is not None:
            return notice
        context: dict[str, Any] = {"bot": self.bot_info}
        if decl.per_guild:
            context["guild"] = guild
        runtime = Runtime(
            self.program, self.adapter, context,
            "schedule" if decl.per_guild else "schedule_global",
            store=self.store, shared_store=self.shared_store)
        result = await runtime.run_body(decl.body)
        self._register_sessions(result, None)
        return result

    # 📌 部品操作
    def advance_time(self, seconds: float) -> ExecutionResult:
        """偽の時計を進める。期限切れと定時実行の両方に効く。"""
        return self._run_sync(self._advance_time(seconds))

    async def _advance_time(self, seconds: float) -> ExecutionResult:
        self.now += seconds
        target = self.clock + timedelta(seconds=seconds)
        merged = ExecutionResult()
        executions = 0
        while True:
            due = [(when, name) for name, when in self._next_due.items()
                   if when <= target]
            pending = self.store.list_reminders(limit=1)
            reminder_when = None
            if pending:
                candidate = datetime.fromtimestamp(
                    float(pending[0]["due_at"]), timezone.utc)
                if candidate <= target:
                    reminder_when = candidate
            if not due and reminder_when is None:
                break
            # 💡 早い方から順に発火する
            if reminder_when is not None and (
                    not due or reminder_when <= min(due)[0]):
                self.clock = max(self.clock, reminder_when)
                result = await self._dispatch_due_reminders()
                merged.actions.extend(result.actions)
                merged.stopped = merged.stopped or result.stopped
                executions += 1
            else:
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
                # 💡 進めすぎた定時実行は取りこぼしとして飛ばす
                for decl2 in self.program.schedules:
                    while self._next_due[decl2.name] <= target:
                        self._next_due[decl2.name] = advance_due(
                            self._next_due[decl2.name], decl2)
                break
        self.clock = target
        return merged

    # 📌 リマインダー
    def list_reminders(self) -> list[dict[str, Any]]:
        """未実行のリマインダーを返す。"""
        return self.store.list_reminders(limit=100)

    def cancel_reminder(self, reminder_id: str) -> bool:
        """リマインダーを取り消す。"""
        return self.store.cancel_reminder(str(reminder_id))

    def dispatch_due_reminders(self) -> ExecutionResult:
        """期限を過ぎたリマインダーを実行する。"""
        return self._run_sync(self._dispatch_due_reminders())

    async def _dispatch_due_reminders(self) -> ExecutionResult:
        merged = ExecutionResult()
        for record in self.store.claim_due_reminders(
                self.clock.timestamp()):
            result = await self._run_reminder(record)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        return merged

    async def _run_reminder(
            self, record: dict[str, Any]) -> ExecutionResult:
        decl = next((d for d in self.program.reminders
                     if d.name == record["name"]), None)
        if decl is None:
            return ExecutionResult(actions=[Action(
                kind="notice",
                text=f"reminder {record['name']} が宣言されて"
                     "いないため実行しませんでした。")])
        notice = self._permission_notice(
            decl.permissions, decl.bot_permissions)
        if notice is not None:
            return notice
        guild = next(
            (g for g in self.guilds
             if g.id == record.get("guild_id")), None)
        if guild is None:
            guild = FakeGuild(
                id=record.get("guild_id") or "300000000000000001",
                name=record.get("guild_name") or "テストサーバー")
            self._register_guild(guild)
        channel = next(
            (c for c in guild.channels
             if c.id == record.get("channel_id")), None)
        if channel is None:
            channel = FakeChannel(
                id=record.get("channel_id") or "200000000000000001",
                name=record.get("channel_name") or "general")
            guild.channels.append(channel)
            guild.sync()
        member = next(
            (m for m in guild.members
             if m.id == record.get("member_id")), None)
        if member is None:
            member = FakeMember(
                id=record.get("member_id") or "100000000000000001",
                name=record.get("member_name") or "テスター",
                display_name=record.get("member_name") or "テスター")
            guild.members.append(member)
            guild.sync()
        context: dict[str, Any] = {
            "bot": self.bot_info, "guild": guild,
            "channel": channel, "member": member,
            "author": member,
        }
        for _key, _value in (record.get("payload") or {}).items():
            if _key not in ("bot", "guild", "channel", "member",
                            "author", "voice"):
                context[_key] = _value
        runtime = Runtime(
            self.program, self.adapter, context, "reminder",
            store=self.store, shared_store=self.shared_store)
        result = await runtime.run_body(decl.body)
        result.actions.insert(0, Action(
            kind="reminder_fired", text=decl.name,
            details={"id": str(record["id"]), "name": decl.name}))
        self._register_sessions(result, member)
        return result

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
                    "modal": action.modal,
                    "component": {"kind": "modal", "id": action.modal["id"]},
                }

    def _persistent_ids(self, kind: str) -> set[str]:
        found: set[str] = set()
        bodies = [h.body for h in self.program.handlers]
        bodies.extend(c.body for c in self.program.all_commands())
        bodies.extend(f.body for f in self.program.functions)
        bodies.extend(d.body for d in self.program.schedules)
        bodies.extend(d.body for d in self.program.reminders)
        stack: list[Any] = [stmt for body in bodies for stmt in body]
        while stack:
            node = stack.pop()
            payload = getattr(node, "payload", None)
            if payload is not None:
                items = (payload.buttons if kind == "button"
                         else payload.selects)
                found.update(item.id for item in items if item.persistent)
                layout = getattr(payload, "layout", None)
                if layout is not None:
                    layout_stack = list(layout.items)
                    while layout_stack:
                        item = layout_stack.pop()
                        layout_stack.extend(item.children)
                        accessory = getattr(item, "accessory", None)
                        if accessory is not None and hasattr(
                                accessory, "persistent"):
                            if kind == "button" and accessory.persistent:
                                found.add(accessory.id)
                        elif accessory is not None:
                            layout_stack.append(accessory)
                        layout_items = (item.buttons if kind == "button"
                                        else item.selects)
                        found.update(
                            entry.id for entry in layout_items
                            if entry.persistent)
            for attr in ("then_body", "else_body", "body"):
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

    def _select_decl_component(self, component_id: str) -> dict[str, Any]:
        # 💡 再起動後相当（セッションなし）でも宣言から種類を引く
        bodies = [h.body for h in self.program.handlers]
        bodies.extend(c.body for c in self.program.all_commands())
        bodies.extend(f.body for f in self.program.functions)
        bodies.extend(d.body for d in self.program.schedules)
        stack: list[Any] = [stmt for body in bodies for stmt in body]
        while stack:
            node = stack.pop()
            payload = getattr(node, "payload", None)
            if payload is not None:
                selects = list(payload.selects)
                layout = getattr(payload, "layout", None)
                if layout is not None:
                    layout_stack = list(layout.items)
                    while layout_stack:
                        item = layout_stack.pop()
                        layout_stack.extend(item.children)
                        accessory = getattr(item, "accessory", None)
                        if accessory is not None and not hasattr(
                                accessory, "persistent"):
                            layout_stack.append(accessory)
                        selects.extend(item.selects)
                for decl in selects:
                    if decl.id == component_id:
                        return {
                            "select_kind": decl.kind,
                            "options": [{"value": o.value}
                                        for o in decl.options],
                            "channel_types": list(decl.channel_types),
                            "min_values": decl.min_values,
                            "max_values": decl.max_values,
                        }
            for attr in ("then_body", "else_body", "body"):
                stack.extend(getattr(node, attr, []) or [])
        return {}

    def dispatch_button(self, component_id: str, *,
                        member: FakeMember | None = None,
                        channel: FakeChannel | None = None,
                        guild: FakeGuild | None = None) -> ExecutionResult:
        return self._run_sync(self._dispatch_button(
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
                        values: Any, *,
                        member: FakeMember | None = None,
                        channel: FakeChannel | None = None,
                        guild: FakeGuild | None = None) -> ExecutionResult:
        return self._run_sync(self._dispatch_select(
            component_id, values, member=member, channel=channel,
            guild=guild))

    def _resolve_selected(self, kind: str, raw: Any,
                          guild: FakeGuild) -> Any:
        """選択値を対象オブジェクトへ解決する。"""
        import re as _re

        if kind == "string":
            return str(raw)
        if not isinstance(raw, str):
            if kind == "mentionable" and isinstance(
                    raw, (FakeMember, FakeRole)):
                return (FakeMentionable.from_role(raw)
                        if isinstance(raw, FakeRole)
                        else FakeMentionable.from_member(raw))
            return raw
        text = raw.strip()
        member_match = _re.fullmatch(r"<@!?([0-9]+)>", text)
        role_match = _re.fullmatch(r"<@&([0-9]+)>", text)
        channel_match = _re.fullmatch(r"<#([0-9]+)>", text)
        if kind == "user":
            wanted = member_match.group(1) if member_match else text
            return next((m for m in guild.members if m.id == wanted),
                        FakeMember(id=wanted))
        if kind == "role":
            wanted = role_match.group(1) if role_match else text
            return next((r for r in guild.roles if r.id == wanted),
                        FakeRole(id=wanted))
        if kind == "channel":
            wanted = channel_match.group(1) if channel_match else text
            return next((c for c in guild.channels if c.id == wanted),
                        FakeChannel(id=wanted))
        # 💡 mentionable
        if role_match:
            role = next((r for r in guild.roles
                         if r.id == role_match.group(1)),
                        FakeRole(id=role_match.group(1)))
            return FakeMentionable.from_role(role)
        wanted = member_match.group(1) if member_match else text
        member = next((m for m in guild.members if m.id == wanted), None)
        if member is not None:
            return FakeMentionable.from_member(member)
        role = next((r for r in guild.roles if r.id == wanted), None)
        if role is not None:
            return FakeMentionable.from_role(role)
        return FakeMentionable(id=wanted, mention=f"<@{wanted}>")

    async def _dispatch_select(self, component_id: str,
                               values: Any, *,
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
        if isinstance(values, (str, FakeMember, FakeRole, FakeChannel,
                               FakeMentionable)):
            raw_values = [values]
        else:
            raw_values = list(values)
        component = session.get("component") or {}
        if not component:
            component = self._select_decl_component(component_id)
        kind = component.get("select_kind", "string")
        if kind == "string":
            selected_values = [str(v) for v in raw_values]
            options = component.get("options") or []
            known = {option["value"] for option in options}
            if known and any(value not in known
                             for value in selected_values):
                raise SabaError("選択肢に無い値が選ばれました。",
                                None, self.program.filename)
            selected_items: list[Any] = list(selected_values)
            selected_ids = list(selected_values)
            selected_text = selected_values[0] if selected_values else ""
        else:
            selected_items = [self._resolve_selected(kind, raw, guild)
                              for raw in raw_values]
            channel_types = component.get("channel_types") or []
            if kind == "channel" and channel_types:
                for item in selected_items:
                    if getattr(item, "type", "text") not in channel_types:
                        raise SabaError(
                            "選べない種類のチャンネルが選ばれました。",
                            None, self.program.filename)
            selected_ids = [str(getattr(item, "id", ""))
                            for item in selected_items]
            first = selected_items[0] if selected_items else None
            selected_text = str(getattr(first, "mention", "")
                                or getattr(first, "name", "") or "")
        min_values = int(component.get("min_values", 1))
        max_values = int(component.get("max_values", 1))
        if not min_values <= len(raw_values) <= max_values:
            raise SabaError(
                f"選択は{min_values}〜{max_values}件にしてください。",
                None, self.program.filename)
        extra = {
            "selected": selected_text,
            "selected_count": len(raw_values),
            "selected_items": selected_items,
            "selected_ids": selected_ids,
        }
        return await self._run_component_handler(
            "select", component_id, member, channel, guild, extra)

    def submit_modal(self, modal_id: str, fields: dict[str, Any], *,
                     member: FakeMember | None = None,
                     channel: FakeChannel | None = None,
                     guild: FakeGuild | None = None) -> ExecutionResult:
        return self._run_sync(self._submit_modal(
            modal_id, fields, member=member, channel=channel, guild=guild))

    async def _submit_modal(self, modal_id: str,
                            fields: dict[str, Any], *,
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
        shown = {}
        if session is not None and session.get("modal"):
            shown = {f["name"]: f for f in session["modal"]["fields"]}
        values: dict[str, Any] = {}
        for field_decl in modal.fields:
            shown_field = shown.get(field_decl.name, {})
            if field_decl.name in fields:
                raw = fields[field_decl.name]
            elif field_decl.kind == "text":
                raw = shown_field.get("default", field_decl.default)
            else:
                raw = shown_field.get("default_values", [])
            if field_decl.kind == "text":
                value = str(raw)
                if field_decl.required and not value.strip():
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
                values[field_decl.name] = sanitize_mentions(value)
                continue
            raw_values = raw if isinstance(raw, list) else (
                [] if raw in (None, "") else [raw])
            min_values = field_decl.min_values or 0
            max_values = field_decl.max_values or 1
            if not min_values <= len(raw_values) <= max_values:
                raise SabaError(
                    f"{field_decl.label} は{min_values}〜{max_values}件に"
                    "してください。", field_decl.line,
                    self.program.filename)
            if field_decl.kind == "file_upload":
                attachments = []
                max_size = field_decl.max_size or 10_000_000
                for item in raw_values:
                    if not isinstance(item, FakeAttachment):
                        raise SabaError(
                            f"{field_decl.label} にはファイルが必要です。",
                            field_decl.line, self.program.filename)
                    if item.size > max_size:
                        raise SabaError(
                            f"{field_decl.label} のファイルが大きすぎます"
                            f"（{max_size}バイトまで）。",
                            field_decl.line, self.program.filename)
                    if field_decl.extensions:
                        suffix = (item.filename.rsplit(".", 1)[-1].lower()
                                  if "." in item.filename else "")
                        if suffix not in field_decl.extensions:
                            raise SabaError(
                                f"{field_decl.label} は "
                                + "、".join(field_decl.extensions)
                                + " のファイルだけ受け付けます。",
                                field_decl.line, self.program.filename)
                    attachments.append(item)
                values[f"{field_decl.name}_values"] = attachments
                values[field_decl.name] = (
                    attachments[0] if max_values == 1 and attachments
                    else attachments if max_values != 1 else None)
                continue
            kind_map = {
                "select": "string", "user_select": "user",
                "role_select": "role", "channel_select": "channel",
                "mentionable_select": "mentionable",
            }
            kind = kind_map[field_decl.kind]
            items = [self._resolve_selected(kind, item, guild)
                     for item in raw_values]
            if kind == "string":
                known = {str(o.value.value) for o in field_decl.options
                         if hasattr(o.value, "value")}
                if known and any(item not in known for item in items):
                    raise SabaError(
                        f"{field_decl.label} に選択肢に無い値が"
                        "選ばれました。", field_decl.line,
                        self.program.filename)
                items = [sanitize_mentions(item) for item in items]
            if kind == "channel" and field_decl.channel_types:
                for item in items:
                    if getattr(item, "type", "text") not in (
                            field_decl.channel_types):
                        raise SabaError(
                            f"{field_decl.label} に選べない種類の"
                            "チャンネルが選ばれました。",
                            field_decl.line, self.program.filename)
            values[f"{field_decl.name}_values"] = items
            values[field_decl.name] = (
                items[0] if max_values == 1 and items
                else items if max_values != 1 else "")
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
        notice = self._permission_notice(
            handler.permissions, handler.bot_permissions,
            actor=member, check_bot=bool(guild.id),
            bot_owner_only=handler.bot_owner_only)
        if notice is not None:
            return notice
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
                          store=self.store, shared_store=self.shared_store)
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
            "integer": isinstance(value, int)
            and not isinstance(value, bool),
            "boolean": isinstance(value, bool),
            "member": isinstance(value, FakeMember),
            "channel": isinstance(value, FakeChannel),
            "text_channel": isinstance(value, FakeChannel)
            and value.type in {"text", "news"},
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
        if option.type_name in {"number", "integer"}:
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
