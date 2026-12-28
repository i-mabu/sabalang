# 📌 実Discord接続
"""discord.py を使う実接続。任意依存として分離する。"""

import asyncio
import inspect
import os
import re
import shutil
import sys
import time
from collections import deque
from datetime import datetime, timedelta, timezone
from pathlib import Path
from types import SimpleNamespace
from typing import Any

from . import ast_nodes as ast
from .commands import (
    CooldownTracker,
    context_notice,
    channel_notice,
    cooldown_notice,
    normalize_autocomplete,
    registration_options,
    resolve_commands,
    split_prefix_args,
    sync_plan,
    usage_text,
)
from .env_config import (
    BOT_OWNER_NOTICE,
    BOT_PERMISSION_NOTICE,
    is_bot_owner_id,
)
from .errors import SabaError
from .ops import (
    ErrorNotifier,
    disconnect_guidance,
    format_error_notice,
    reconnect_guidance,
)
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
    overlay_image_bytes,
    process_image_bytes,
    validate_relative_path,
)
from .loader import ProgramReloader
from .logbook import configure_logging, log_message
from .runtime import VOICE_QUEUE_LIMIT, Runtime, embed_record
from .stt import Recording, SpeechToText, Transcript
from .scheduling import next_run
from .tts import TextToSpeech
from .store import (
    SHARED_STORE_ENV,
    MemoryStore,
    SqliteStore,
    has_shared_store,
    needs_private_store,
)


# 📌 値の包み直し
def _iso(value: Any) -> str:
    return value.isoformat() if value is not None else ""


def _asset_url(value: Any) -> str:
    return str(getattr(value, "url", "") or "") if value else ""


def _activity_text(raw: Any) -> str:
    activity = getattr(raw, "activity", None)
    return str(getattr(activity, "name", "") or "") if activity else ""


def _permission_names(raw: Any) -> list[str]:
    permissions = getattr(raw, "permissions", None)
    if permissions is None:
        permissions = raw
    try:
        return [name for name, enabled in permissions if enabled]
    except TypeError:
        return []


# 📌 音声受信のDAVE復号（discord.py 2.7.1＋voice-recv互換）
# 💡 Discordの音声はDAVEで暗号化されるため、voice-recvが外側を
# 💡 解いただけではOpus復号できません。discord.pyが保持する
# 💡 DAVEセッションで話者ごとに復号してから元の処理へ渡します。
# 💡 失敗したパケットは無音へ置き換え、受信スレッドを落としません
_DAVE_SHIM_INSTALLED = False
_DAVE_FAIL_COUNT = 0


def _install_dave_decrypt_shim(voice_recv: Any) -> bool:
    """voice-recvのPacketDecoderへDAVE復号を一度だけ組み込む。"""
    global _DAVE_SHIM_INSTALLED
    if _DAVE_SHIM_INSTALLED:
        return True
    try:
        import davey
        from discord.ext.voice_recv import opus as vr_opus
        from discord.ext.voice_recv.rtp import OPUS_SILENCE
    except Exception:
        return False
    decoder = getattr(vr_opus, "PacketDecoder", None)
    original = getattr(decoder, "_decode_packet", None)
    if decoder is None or not callable(original):
        return False
    if getattr(original, "_sabalang_dave_shim", False):
        _DAVE_SHIM_INSTALLED = True
        return True

    def decode_packet(self: Any, packet: Any) -> Any:
        global _DAVE_FAIL_COUNT
        data = getattr(packet, "decrypted_data", None) if packet else None
        if data and len(data) > 3:
            try:
                voice_client = self.sink.voice_client
                state = voice_client._connection
                session = getattr(state, "dave_session", None)
                version = getattr(state, "dave_protocol_version", 0)
                if session is not None and version:
                    user_id = getattr(self, "_cached_id", None)
                    if not user_id:
                        user_id = voice_client._get_id_from_ssrc(
                            self.ssrc)
                    if not user_id:
                        raise LookupError(
                            f"no user mapped to ssrc {self.ssrc}")
                    packet.decrypted_data = session.decrypt(
                        int(user_id), davey.MediaType.audio, data)
            except Exception as exc:
                packet.decrypted_data = OPUS_SILENCE
                _DAVE_FAIL_COUNT += 1
                if _DAVE_FAIL_COUNT % 50 == 1:
                    log_message(
                        "warn",
                        "DAVE復号に失敗した音声パケットを無音へ"
                        f"置き換えました（{_DAVE_FAIL_COUNT}件目、"
                        f"{type(exc).__name__}）")
        return original(self, packet)

    decode_packet._sabalang_dave_shim = True  # type: ignore[attr-defined]
    decoder._decode_packet = decode_packet
    _DAVE_SHIM_INSTALLED = True
    return True


def _voice_connect_error(exc: BaseException) -> SabaError:
    """音声接続の失敗原因を、不足している依存ごとに案内する。"""
    detail = str(exc)
    lowered = detail.lower()
    if "davey" in lowered:
        return SabaError(
            "音声接続に必要な davey が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。")
    if "nacl" in lowered:
        return SabaError(
            "音声接続に必要な PyNaCl が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。")
    return SabaError(
        "ボイスチャンネルへ参加できませんでした。"
        "Botの接続権限と、チャンネルの定員を確認してください。"
        f"（{type(exc).__name__}: {detail[:200]}）")


# 📌 部品の実行中ロック（連打対策）
class ComponentLock:
    """同じ部品・同じメッセージ・同じ人の同時実行を1つに絞る。"""

    def __init__(self) -> None:
        self._active: set[tuple[str, str, str, str]] = set()

    def acquire(self, event: str, target_id: str, message_id: str,
                user_id: str) -> bool:
        key = (event, target_id, message_id, user_id)
        if key in self._active:
            return False
        self._active.add(key)
        return True

    def release(self, event: str, target_id: str, message_id: str,
                user_id: str) -> None:
        self._active.discard((event, target_id, message_id, user_id))


# 📌 永続部品の容量分割
def split_persistent_components(
        components: list[dict[str, Any]]) -> list[list[dict[str, Any]]]:
    """1つのViewは5行まで。ボタンは1行5個、選択は1行占有で分割する。"""
    groups: list[list[dict[str, Any]]] = []
    current: list[dict[str, Any]] = []
    rows = 0
    button_run = 0
    for component in components:
        if component.get("kind") == "select":
            need, button_run = 1, 0
        else:
            need = 1 if button_run % 5 == 0 else 0
            button_run += 1
        if rows + need > 5 and current:
            groups.append(current)
            current, rows = [], 0
            if component.get("kind") != "select":
                button_run = 1
                need = 1
        rows += need
        current.append(component)
    if current:
        groups.append(current)
    return groups


# 📌 intent名の対応表
# 💡 SabaLangのintent名はDiscord APIの名称で、discord.pyの属性名と
# 💡 食い違うものがある。対応表なしだと黙って無効になる
# 💡 （2026-12-24監査で発見）
INTENT_MAP = {
    "guilds": "guilds",
    "guild_members": "members",
    "guild_moderation": "moderation",
    "guild_emojis_and_stickers": "emojis_and_stickers",
    "guild_integrations": "integrations",
    "guild_webhooks": "webhooks",
    "guild_invites": "invites",
    "guild_voice_states": "voice_states",
    "guild_presences": "presences",
    "guild_messages": "guild_messages",
    "guild_reactions": "guild_reactions",
    "guild_typing": "guild_typing",
    "direct_messages": "dm_messages",
    "direct_reactions": "dm_reactions",
    "direct_typing": "dm_typing",
    "message_content": "message_content",
    "guild_scheduled_events": "guild_scheduled_events",
    "auto_moderation_configuration": "auto_moderation_configuration",
    "auto_moderation_execution": "auto_moderation_execution",
    "guild_polls": "guild_polls",
    "direct_polls": "dm_polls",
}


def _apply_intents(intents: Any, names: Any) -> None:
    for name in names:
        attr = INTENT_MAP.get(name)
        if attr is None or not hasattr(intents, attr):
            raise SabaError(
                f"intent {name} は実接続で使えません。"
                "bot宣言のintentsを確認してください。")
        setattr(intents, attr, True)


# 💡 Botフォルダへの書き込み失敗（読み取り専用配置など）は、
# 💡 捕捉できないOSErrorではなく日本語のSabaErrorにする
# 💡 （2026-12-23実機で /frame が汎用エラーになった）
def _write_file_or_error(relative: str, path: Path, data: bytes,
                         what: str) -> None:
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    except OSError as exc:
        raise SabaError(
            f"{what} で {relative} へ書き込めませんでした。"
            "Botフォルダの書き込み権限を確認してください"
            f"（{exc.strerror or exc}）。") from exc


# 💡 読み込み失敗も捕捉可能な日本語エラーにする
def _read_file_or_error(relative: str, path: Path,
                        what: str) -> bytes:
    try:
        return path.read_bytes()
    except OSError as exc:
        raise SabaError(
            f"{what} で {relative} を読み込めませんでした。"
            "ファイルの有無と読み取り権限を確認してください"
            f"（{exc.strerror or exc}）。") from exc


class _MemberView:
    """discord.Member / User を SabaLang のプロパティ形へそろえる。"""

    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", ""))
        self.username = self.name
        self.global_name = str(
            getattr(raw, "global_name", "") or
            getattr(raw, "display_name", self.name))
        self.display_name = str(getattr(raw, "display_name", self.name))
        self.nickname = str(getattr(raw, "nick", "") or "")
        self.nick = self.nickname
        self.mention = str(getattr(raw, "mention", f"<@{self.id}>"))
        self.bot = bool(getattr(raw, "bot", False))
        self.avatar_url = _asset_url(
            getattr(raw, "display_avatar", None)
            or getattr(raw, "avatar", None))
        self.created_at = _iso(getattr(raw, "created_at", None))
        self.roles = [_RoleView(role) for role in getattr(raw, "roles", [])]
        self.role_count = len(self.roles)
        self.role_names = [role.name for role in self.roles]
        top = getattr(raw, "top_role", None)
        self.top_role = _RoleView(top) if top is not None else None
        color = getattr(raw, "color", None)
        self.color = f"#{int(color):06X}" if color is not None else "#000000"
        joined = getattr(raw, "joined_at", None)
        self.joined_at = joined.isoformat() if joined is not None else ""
        voice = getattr(raw, "voice", None)
        voice_channel = getattr(voice, "channel", None)
        self.voice_channel = (
            _ChannelView(voice_channel) if voice_channel is not None
            else None)
        self.status = str(getattr(raw, "status", "offline"))
        self.activity = _activity_text(raw)
        self.activities = [
            str(getattr(item, "name", "") or "")
            for item in getattr(raw, "activities", []) or []]
        self.pending = bool(getattr(raw, "pending", False))
        self.premium_since = _iso(getattr(raw, "premium_since", None))
        self.timed_out_until = _iso(
            getattr(raw, "timed_out_until", None))
        is_mobile = getattr(raw, "is_on_mobile", None)
        self.is_on_mobile = bool(is_mobile()) if callable(
            is_mobile) else False
        guild_permissions = getattr(raw, "guild_permissions", None)
        self.permissions = _permission_names(
            guild_permissions if guild_permissions is not None else raw)
        self.voice_mute = bool(getattr(voice, "mute", False))
        self.voice_deaf = bool(getattr(voice, "deaf", False))
        self.suppress = bool(getattr(voice, "suppress", False))
        self.speaker = not self.suppress if voice is not None else False

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def presence(self) -> Any:
        return _PresenceView(self.raw)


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
        self.hoist = bool(getattr(raw, "hoist", False))
        self.mentionable = bool(getattr(raw, "mentionable", False))
        self.created_at = _iso(getattr(raw, "created_at", None))
        self.permissions = _permission_names(raw)
        self.icon_url = _asset_url(getattr(raw, "icon", None))
        self.unicode_emoji = str(
            getattr(raw, "unicode_emoji", "") or "")
        self.is_default = bool(
            getattr(raw, "is_default", lambda: False)()
            if callable(getattr(raw, "is_default", None)) else False)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def members(self) -> list[Any]:
        return [_MemberView(member)
                for member in getattr(self.raw, "members", []) or []]

    @property
    def member_count(self) -> int:
        return len(getattr(self.raw, "members", []) or [])


class _ChannelView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", "DM"))
        self.mention = str(getattr(raw, "mention", f"<#{self.id}>"))
        self.type = str(getattr(raw, "type", "text"))
        self.topic = str(getattr(raw, "topic", "") or "")
        self.voice = self.type in {"voice", "stage_voice"}
        self.position = int(getattr(raw, "position", 0) or 0)
        self.slowmode_delay = int(
            getattr(raw, "slowmode_delay", 0) or 0)
        self.nsfw = bool(
            getattr(raw, "nsfw", False)
            or (callable(getattr(raw, "is_nsfw", None))
                and raw.is_nsfw()))
        self.created_at = _iso(getattr(raw, "created_at", None))
        self.jump_url = str(getattr(raw, "jump_url", "") or "")

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def overwrites(self) -> list[dict[str, Any]]:
        entries: list[dict[str, Any]] = []
        raw_overwrites = getattr(self.raw, "overwrites", None) or {}
        items = (raw_overwrites.items()
                 if hasattr(raw_overwrites, "items") else [])
        for target, overwrite in items:
            # 💡 権限上書きの形が想定と違っても一覧取得で落ちないようにする
            try:
                allow, deny = overwrite.pair()
                allow_names = _permission_names(allow)
                deny_names = _permission_names(deny)
            except Exception:
                allow_names, deny_names = [], []
            entries.append({
                "target_id": str(getattr(target, "id", "") or ""),
                "target_type": (
                    "role" if hasattr(target, "mention")
                    and str(getattr(target, "mention", ""))
                    .startswith("<@&") else "member"),
                "target_name": str(getattr(target, "name", "") or ""),
                "allow": allow_names,
                "deny": deny_names,
            })
        return entries

    @property
    def category(self) -> Any:
        raw_category = getattr(self.raw, "category", None)
        return (_ChannelView(raw_category)
                if raw_category is not None else None)

    @property
    def category_id(self) -> str:
        return str(getattr(self.raw, "category_id", "") or "")

    @property
    def parent(self) -> Any:
        raw_parent = (getattr(self.raw, "parent", None)
                      or getattr(self.raw, "category", None))
        return _ChannelView(raw_parent) if raw_parent is not None else None

    @property
    def members(self) -> list[Any]:
        return [_MemberView(member)
                for member in getattr(self.raw, "members", []) or []]

    @property
    def available_tags(self) -> list[Any]:
        return [_ForumTagView(tag, self.raw)
                for tag in getattr(self.raw, "available_tags", [])
                or []]

    @property
    def applied_tags(self) -> list[Any]:
        return [_ForumTagView(tag, getattr(self.raw, "parent", None))
                for tag in getattr(self.raw, "applied_tags", [])
                or []]

    @property
    def default_sort_order(self) -> str:
        value = getattr(self.raw, "default_sort_order", "")
        return str(getattr(value, "name", value) or
                   "latest_activity")

    @property
    def default_layout(self) -> str:
        value = getattr(self.raw, "default_layout", "")
        return str(getattr(value, "name", value) or "not_set")

    @property
    def require_tag(self) -> bool:
        flags = getattr(self.raw, "flags", None)
        return bool(getattr(flags, "require_tag", False))

    @property
    def default_thread_slowmode(self) -> int:
        return int(getattr(
            self.raw, "default_thread_slowmode_delay", 0) or 0)

    @property
    def default_reaction_emoji(self) -> str:
        return str(getattr(
            self.raw, "default_reaction_emoji", "") or "")

    @property
    def stage_instance(self) -> Any:
        raw_instance = getattr(self.raw, "instance", None)
        return (_StageInstanceView(raw_instance)
                if raw_instance is not None else None)

    @property
    def member_count(self) -> int:
        count = getattr(self.raw, "member_count", None)
        if isinstance(count, int):
            return count
        return len(getattr(self.raw, "members", []) or [])


class _ThreadView(_ChannelView):
    def __init__(self, raw: Any) -> None:
        super().__init__(raw)
        self.archived = bool(getattr(raw, "archived", False))
        self.locked = bool(getattr(raw, "locked", False))
        self.private = self.type == "private_thread"
        self.auto_archive_duration = int(
            getattr(raw, "auto_archive_duration", 0) or 0)
        self.message_count = int(
            getattr(raw, "message_count", 0) or 0)
        self.archived_at = _iso(getattr(raw, "archive_timestamp", None))
        self.pinned = bool(getattr(raw, "pinned", False))
        self.invitable = bool(getattr(raw, "invitable", True))

    @property
    def tag_names(self) -> list[str]:
        return [str(getattr(tag, "name", "") or "")
                for tag in getattr(self.raw, "applied_tags", [])
                or []]

    @property
    def owner(self) -> Any:
        raw_owner = getattr(self.raw, "owner", None)
        return _MemberView(raw_owner) if raw_owner is not None else None


class _GuildView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "")) if raw is not None else ""
        self.name = str(getattr(raw, "name", "")) if raw is not None else ""
        self.description = str(
            getattr(raw, "description", "") or "") if raw else ""
        self.icon_url = _asset_url(getattr(raw, "icon", None)) if raw else ""
        self.banner_url = _asset_url(
            getattr(raw, "banner", None)) if raw else ""
        self.splash_url = _asset_url(
            getattr(raw, "splash", None)) if raw else ""
        self.discovery_splash_url = _asset_url(
            getattr(raw, "discovery_splash", None)) if raw else ""
        flags = getattr(raw, "system_channel_flags", None) \
            if raw else None
        self.system_channel_flags = [
            name for name in (
                "join_notifications", "premium_subscriptions",
                "guild_reminder_notifications",
                "join_notification_replies",
                "role_subscription_purchase_notifications",
                "role_subscription_purchase_notification_replies")
            if flags is not None and getattr(flags, name, False)]
        self.created_at = _iso(
            getattr(raw, "created_at", None)) if raw else ""
        self.member_count = (
            int(getattr(raw, "member_count", 0) or 0) if raw is not None else 0
        )
        owner = getattr(raw, "owner", None) if raw is not None else None
        self.owner = _MemberView(owner) if owner is not None else None
        self.role_count = len(getattr(raw, "roles", []) or []) if raw else 0
        self.channel_count = (
            len(getattr(raw, "channels", []) or []) if raw else 0)
        self.emoji_count = len(getattr(raw, "emojis", []) or []) if raw else 0
        self.sticker_count = (
            len(getattr(raw, "stickers", []) or []) if raw else 0)
        self.premium_tier = int(
            getattr(raw, "premium_tier", 0) or 0) if raw else 0
        self.boost_count = int(
            getattr(raw, "premium_subscription_count", 0) or 0
        ) if raw else 0
        self.afk_timeout = int(
            getattr(raw, "afk_timeout", 0) or 0) if raw else 0
        for attr in ("verification_level", "default_notifications",
                     "explicit_content_filter", "preferred_locale"):
            value = getattr(raw, attr, "") if raw else ""
            setattr(self, attr,
                    str(getattr(value, "name", value) or ""))
        self.premium_progress_bar_enabled = bool(
            getattr(raw, "premium_progress_bar_enabled", False)
        ) if raw else False
        self.features = list(
            getattr(raw, "features", []) or []) if raw else []

    @property
    def members(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_MemberView(m) for m in getattr(self.raw, "members", [])]

    @property
    def roles(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_RoleView(r) for r in getattr(self.raw, "roles", [])]

    @property
    def channels(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ChannelView(c) for c in getattr(self.raw, "channels", [])]

    @property
    def categories(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ChannelView(c)
                for c in getattr(self.raw, "categories", [])]

    @property
    def text_channels(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ChannelView(c)
                for c in getattr(self.raw, "text_channels", [])]

    @property
    def voice_channels(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ChannelView(c)
                for c in getattr(self.raw, "voice_channels", [])]

    @property
    def threads(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ThreadView(t) for t in getattr(self.raw, "threads", [])]

    @property
    def emojis(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_EmojiView(e) for e in getattr(self.raw, "emojis", [])]

    @property
    def stickers(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_StickerView(s) for s in getattr(self.raw, "stickers", [])]

    @property
    def scheduled_events(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ScheduledEventView(event) for event in
                getattr(self.raw, "scheduled_events", []) or []]

    @property
    def automod_rules(self) -> list[Any]:
        # 💡 一覧は list_automod_rules で取得する（キャッシュなし）
        return []

    @property
    def soundboard_sounds(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_SoundboardSoundView(sound) for sound in
                getattr(self.raw, "soundboard_sounds", []) or []]

    @property
    def stage_instances(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_StageInstanceView(instance) for instance in
                getattr(self.raw, "stage_instances", []) or []]

    @property
    def forums(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ChannelView(c)
                for c in getattr(self.raw, "forums", []) or []]

    @property
    def stage_channels(self) -> list[Any]:
        if self.raw is None:
            return []
        return [_ChannelView(c) for c in
                getattr(self.raw, "stage_channels", []) or []]

    @property
    def afk_channel(self) -> Any:
        raw_channel = getattr(self.raw, "afk_channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def system_channel(self) -> Any:
        raw_channel = getattr(self.raw, "system_channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def rules_channel(self) -> Any:
        raw_channel = getattr(self.raw, "rules_channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def public_updates_channel(self) -> Any:
        raw_channel = getattr(
            self.raw, "public_updates_channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)


class _InviteView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.code = str(getattr(raw, "code", "") or "")
        self.url = str(getattr(raw, "url", "") or
                       (f"https://discord.gg/{self.code}"
                        if self.code else ""))
        self.uses = int(getattr(raw, "uses", 0) or 0)
        self.max_uses = int(getattr(raw, "max_uses", 0) or 0)
        self.max_age = int(getattr(raw, "max_age", 0) or 0)
        self.temporary = bool(getattr(raw, "temporary", False))
        self.created_at = _iso(getattr(raw, "created_at", None))
        self.expires_at = _iso(getattr(raw, "expires_at", None))

    @property
    def channel(self) -> Any:
        raw_channel = getattr(self.raw, "channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def inviter(self) -> Any:
        raw_inviter = getattr(self.raw, "inviter", None)
        return (_MemberView(raw_inviter)
                if raw_inviter is not None else None)

    def __str__(self) -> str:
        return self.url


class _EmojiView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.url = _asset_url(raw)
        self.animated = bool(getattr(raw, "animated", False))
        self.available = bool(getattr(raw, "available", True))
        self.managed = bool(getattr(raw, "managed", False))
        self.require_colons = bool(getattr(raw, "require_colons", True))
        self.created_at = _iso(getattr(raw, "created_at", None))
        prefix = "a" if self.animated else ""
        self.mention = f"<{prefix}:{self.name}:{self.id}>"

    @property
    def roles(self) -> list[Any]:
        return [_RoleView(role)
                for role in getattr(self.raw, "roles", []) or []]

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None


class _StickerView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.description = str(getattr(raw, "description", "") or "")
        sticker_format = getattr(raw, "format", "")
        self.format = str(getattr(sticker_format, "name", sticker_format))
        self.url = _asset_url(raw)
        self.available = bool(getattr(raw, "available", True))
        self.tags = str(getattr(raw, "tags", "") or "")
        self.emoji = str(getattr(raw, "emoji", "") or "")

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None


class _PresenceView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.status = str(getattr(raw, "status", "offline"))
        self.activity = _activity_text(raw)
        self.activities = [
            str(getattr(item, "name", "") or "")
            for item in getattr(raw, "activities", []) or []]
        self.mobile_status = str(
            getattr(raw, "mobile_status", "offline"))
        self.desktop_status = str(
            getattr(raw, "desktop_status", "offline"))
        self.web_status = str(getattr(raw, "web_status", "offline"))

    @property
    def member(self) -> Any:
        return _MemberView(self.raw)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None


class _ScheduledEventView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.description = str(getattr(raw, "description", "") or "")
        self.location = str(getattr(raw, "location", "") or "")
        self.start_at = _iso(getattr(raw, "start_time", None))
        self.end_at = _iso(getattr(raw, "end_time", None))
        status = getattr(raw, "status", "")
        self.status = str(getattr(status, "name", status))
        entity_type = getattr(raw, "entity_type", "")
        self.entity_type = str(getattr(entity_type, "name", entity_type))
        self.user_count = int(getattr(raw, "user_count", 0) or 0)
        self.cover_url = _asset_url(getattr(raw, "cover", None))
        self.url = str(getattr(raw, "url", "") or "")
        self.created_at = _iso(getattr(raw, "created_at", None))
        privacy = getattr(raw, "privacy_level", "")
        self.privacy_level = str(getattr(privacy, "name", privacy))

    @property
    def channel(self) -> Any:
        raw_channel = getattr(self.raw, "channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def creator(self) -> Any:
        raw_creator = getattr(self.raw, "creator", None)
        return (_MemberView(raw_creator)
                if raw_creator is not None else None)


class _AutoModRuleView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.enabled = bool(getattr(raw, "enabled", True))
        event_type = getattr(raw, "event_type", "")
        self.event_type = str(getattr(event_type, "name", event_type))
        trigger = getattr(raw, "trigger", None)
        trigger_type = getattr(trigger, "type", "")
        self.trigger_type = str(
            getattr(trigger_type, "name", trigger_type))
        self.actions = [
            str(getattr(getattr(action, "type", ""), "name",
                        getattr(action, "type", "")))
            for action in getattr(raw, "actions", []) or []]
        self.exempt_role_ids = [
            str(role_id) for role_id in
            getattr(raw, "exempt_role_ids", []) or []]
        self.exempt_channel_ids = [
            str(channel_id) for channel_id in
            getattr(raw, "exempt_channel_ids", []) or []]
        self.keywords = list(
            getattr(trigger, "keyword_filter", []) or [])
        self.regex_patterns = list(
            getattr(trigger, "regex_patterns", []) or [])
        presets = getattr(trigger, "presets", None)
        self.presets = [
            name for name in ("profanity", "sexual_content", "slurs")
            if presets is not None and getattr(presets, name, False)]
        self.allow_list = list(
            getattr(trigger, "allow_list", []) or [])
        self.mention_limit = int(
            getattr(trigger, "mention_limit", 0) or 0)
        self.mention_raid_protection = bool(
            getattr(trigger, "mention_raid_protection", False))

    @property
    def creator(self) -> Any:
        raw_creator = getattr(self.raw, "creator", None)
        return (_MemberView(raw_creator)
                if raw_creator is not None else None)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None


class _AutoModExecutionView:
    def __init__(self, raw: Any, member: Any = None,
                 channel: Any = None) -> None:
        self.raw = raw
        self.rule_id = str(getattr(raw, "rule_id", "") or "")
        self.rule_name = ""
        action = getattr(raw, "action", None)
        action_type = getattr(action, "type", "")
        self.action_type = str(getattr(action_type, "name", action_type))
        self.message_id = str(getattr(raw, "message_id", "") or "")
        self.content = str(getattr(raw, "content", "") or "")
        self.matched_keyword = str(
            getattr(raw, "matched_keyword", "") or "")
        self.matched_content = str(
            getattr(raw, "matched_content", "") or "")
        self.alert_message_id = str(
            getattr(raw, "alert_system_message_id", "") or "")
        self._member = member
        self._channel = channel

    @property
    def member(self) -> Any:
        return _MemberView(self._member) if self._member else None

    @property
    def user(self) -> Any:
        return self.member

    @property
    def channel(self) -> Any:
        return _ChannelView(self._channel) if self._channel else None

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None


class _AuditLogEntryView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        action = getattr(raw, "action", "")
        self.action = str(getattr(action, "name", action))
        category = getattr(raw, "category", "")
        self.category = str(getattr(category, "name", category))
        target = getattr(raw, "target", None)
        self.target_id = str(getattr(target, "id", "") or "")
        self.target_type = type(target).__name__ if target else ""
        self.reason = str(getattr(raw, "reason", "") or "")
        self.created_at = _iso(getattr(raw, "created_at", None))

    @property
    def user(self) -> Any:
        raw_user = getattr(self.raw, "user", None)
        return _MemberView(raw_user) if raw_user is not None else None

    @property
    def member(self) -> Any:
        return self.user

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None



class _ForumTagView:
    def __init__(self, raw: Any, channel: Any = None) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.emoji = str(getattr(raw, "emoji", "") or "")
        self.moderated = bool(getattr(raw, "moderated", False))
        self._channel = channel

    @property
    def channel(self) -> Any:
        return (_ChannelView(self._channel)
                if self._channel is not None else None)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self._channel, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    def __str__(self) -> str:
        return self.name


class _StageInstanceView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.topic = str(getattr(raw, "topic", "") or "")
        privacy = getattr(raw, "privacy_level", "")
        self.privacy_level = str(getattr(privacy, "name", privacy))

    @property
    def channel(self) -> Any:
        raw_channel = getattr(self.raw, "channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def scheduled_event(self) -> Any:
        raw_event = getattr(self.raw, "scheduled_event", None)
        return (_ScheduledEventView(raw_event)
                if raw_event is not None else None)

    def __str__(self) -> str:
        return self.topic


class _SoundboardSoundView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.volume = float(getattr(raw, "volume", 1) or 0)
        self.emoji = str(getattr(raw, "emoji", "") or "")
        self.url = str(getattr(raw, "url", "") or "")
        self.available = bool(getattr(raw, "available", True))
        self.created_at = _iso(getattr(raw, "created_at", None))

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    @property
    def creator(self) -> Any:
        raw_user = getattr(self.raw, "user", None)
        return _MemberView(raw_user) if raw_user is not None else None

    def __str__(self) -> str:
        return self.name

class _WebhookView:
    # 💡 URLとトークンは秘密情報のため公開しない
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "") or "")
        self.name = str(getattr(raw, "name", "") or "")
        self.avatar_url = _asset_url(getattr(raw, "avatar", None))
        self.created_at = _iso(getattr(raw, "created_at", None))
        webhook_type = getattr(raw, "type", "")
        self.type = str(getattr(webhook_type, "name", webhook_type))

    @property
    def channel(self) -> Any:
        raw_channel = getattr(self.raw, "channel", None)
        return (_ChannelView(raw_channel)
                if raw_channel is not None else None)

    @property
    def guild(self) -> Any:
        raw_guild = getattr(self.raw, "guild", None)
        return _GuildView(raw_guild) if raw_guild is not None else None

    def __str__(self) -> str:
        return self.name


class _PollView:
    """投票の結果。answers はレコードのリストで返す。"""

    def __init__(self, raw: Any) -> None:
        self.raw = raw
        question = getattr(raw, "question", "")
        self.question = str(getattr(question, "text", question) or "")
        self.answers = []
        for answer in getattr(raw, "answers", []) or []:
            media = getattr(answer, "media", None)
            self.answers.append({
                "id": int(getattr(answer, "id", 0) or 0),
                "text": str(getattr(media, "text", "") or ""),
                "emoji": str(getattr(media, "emoji", "") or ""),
                "votes": int(getattr(answer, "vote_count", 0) or 0),
            })
        self.answer_count = len(self.answers)
        self.total_votes = int(getattr(raw, "total_votes", 0) or 0)
        self.multiple = bool(getattr(raw, "multiple", False))
        expires = getattr(raw, "expires_at", None)
        self.expires_at = expires.isoformat() if expires else ""
        self.finalized = bool(
            getattr(raw, "is_finalised", False)
            or getattr(raw, "is_finalized", False))
        victor_id = getattr(raw, "victor_answer_id", None)
        self.victor = next(
            (a["text"] for a in self.answers if a["id"] == victor_id), "")


class _MessageView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.content = str(getattr(raw, "content", ""))
        self.clean_content = str(
            getattr(raw, "clean_content", self.content) or "")
        self.author = _MemberView(raw.author)
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))
        self.pinned = bool(getattr(raw, "pinned", False))
        self.jump_url = str(getattr(raw, "jump_url", ""))
        created = getattr(raw, "created_at", None)
        self.created_at = created.isoformat() if created else ""
        edited = getattr(raw, "edited_at", None)
        self.edited_at = edited.isoformat() if edited else ""
        self.edited = edited is not None
        reference = getattr(raw, "reference", None)
        resolved = getattr(reference, "resolved", None)
        self.reference = (
            _MessageView(resolved)
            if resolved is not None and hasattr(resolved, "author")
            else None)
        self.reference_id = str(
            getattr(reference, "message_id", "") or "")
        self.attachments = [
            _AttachmentView(item)
            for item in getattr(raw, "attachments", []) or []]
        self.attachment_count = len(self.attachments)
        # 💡 埋め込みは題名だけでなくフィールド・フッター・色・
        # 💡 画像・著者・時刻まで、送信時と同じ名前で読める形にする
        self.embeds = [
            embed_record({
                "title": getattr(e, "title", ""),
                "description": getattr(e, "description", ""),
                "url": getattr(e, "url", ""),
                "type": getattr(e, "type", ""),
                "color": getattr(e, "color", None),
                "timestamp": getattr(e, "timestamp", None),
                "footer": {
                    "text": getattr(
                        getattr(e, "footer", None), "text", ""),
                    "icon_url": getattr(
                        getattr(e, "footer", None), "icon_url", ""),
                },
                "author": {
                    "name": getattr(
                        getattr(e, "author", None), "name", ""),
                    "url": getattr(
                        getattr(e, "author", None), "url", ""),
                    "icon_url": getattr(
                        getattr(e, "author", None), "icon_url", ""),
                },
                "thumbnail": {
                    "url": getattr(
                        getattr(e, "thumbnail", None), "url", ""),
                    "width": getattr(
                        getattr(e, "thumbnail", None), "width", 0),
                    "height": getattr(
                        getattr(e, "thumbnail", None), "height", 0),
                },
                "image": {
                    "url": getattr(
                        getattr(e, "image", None), "url", ""),
                    "width": getattr(
                        getattr(e, "image", None), "width", 0),
                    "height": getattr(
                        getattr(e, "image", None), "height", 0),
                },
                "video": {
                    "url": getattr(
                        getattr(e, "video", None), "url", ""),
                },
                "provider": {
                    "name": getattr(
                        getattr(e, "provider", None), "name", ""),
                    "url": getattr(
                        getattr(e, "provider", None), "url", ""),
                },
                "fields": [
                    {"name": getattr(f, "name", ""),
                     "value": getattr(f, "value", ""),
                     "inline": getattr(f, "inline", False)}
                    for f in getattr(e, "fields", []) or []],
            })
            for e in getattr(raw, "embeds", []) or []]
        self.embed_count = len(self.embeds)
        self.reactions = []
        for reaction in getattr(raw, "reactions", []) or []:
            emoji = getattr(reaction, "emoji", "")
            self.reactions.append({
                "emoji": str(emoji),
                "emoji_id": str(getattr(emoji, "id", "") or ""),
                "emoji_name": str(
                    getattr(emoji, "name", "") or str(emoji)),
                "animated": bool(getattr(emoji, "animated", False)),
                "custom": bool(getattr(emoji, "id", None)),
                "me": bool(getattr(reaction, "me", False)),
                "count": int(getattr(reaction, "count", 0) or 0),
            })
        self.reaction_count = len(self.reactions)
        self.stickers = [
            _StickerView(item)
            for item in getattr(raw, "stickers", []) or []]
        self.sticker_count = len(self.stickers)
        self.mentions = [
            _MemberView(item)
            for item in getattr(raw, "mentions", []) or []]
        self.mention_count = len(self.mentions)
        self.role_mentions = [
            _RoleView(item)
            for item in getattr(raw, "role_mentions", []) or []]
        self.channel_mentions = [
            _ChannelView(item)
            for item in getattr(raw, "channel_mentions", []) or []]
        self.mention_everyone = bool(
            getattr(raw, "mention_everyone", False))
        self.type = str(getattr(getattr(raw, "type", None), "name", "")
                        or getattr(raw, "type", "default"))
        self.system = bool(
            getattr(raw, "is_system", lambda: False)()
            if callable(getattr(raw, "is_system", None))
            else getattr(raw, "system", False))
        self.tts = bool(getattr(raw, "tts", False))
        self.webhook_id = str(getattr(raw, "webhook_id", "") or "")
        poll = getattr(raw, "poll", None)
        self.poll = _PollView(poll) if poll is not None else None
        self.crossposted = bool(
            getattr(getattr(raw, "flags", None),
                    "crossposted", False))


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
        emoji = getattr(raw, "emoji", "")
        self.emoji = str(emoji)
        self.emoji_id = str(getattr(emoji, "id", "") or "")
        self.emoji_name = str(
            getattr(emoji, "name", "") or self.emoji)
        self.animated = bool(getattr(emoji, "animated", False))
        self.custom = bool(getattr(emoji, "id", None))
        self.me = bool(getattr(raw, "me", False))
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
        self.suppress = bool(getattr(raw, "suppress", False))
        requested = getattr(raw, "requested_to_speak_at", None)
        self.requested_to_speak_at = _iso(requested)


class _ComponentView:
    def __init__(self, component_id: str) -> None:
        self.id = component_id


class _MentionableView:
    # 💡 mentionable オプション（メンバーかロール）
    def __init__(self, raw: Any, kind: str) -> None:
        self.raw = raw
        self.kind = kind
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", ""))
        self.mention = str(getattr(raw, "mention", f"<@{self.id}>"))

    def __str__(self) -> str:
        return self.mention


class _AttachmentView:
    # 💡 attachment オプションとメッセージ添付
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.filename = str(getattr(raw, "filename", ""))
        self.size = int(getattr(raw, "size", 0) or 0)
        self.content_type = str(getattr(raw, "content_type", "") or "")
        self.url = str(getattr(raw, "url", "") or "")
        self.proxy_url = str(getattr(raw, "proxy_url", "") or self.url)
        self.width = int(getattr(raw, "width", 0) or 0)
        self.height = int(getattr(raw, "height", 0) or 0)
        self.description = str(getattr(raw, "description", "") or "")
        self.spoiler = bool(
            getattr(raw, "is_spoiler", lambda: False)()
            if callable(getattr(raw, "is_spoiler", None))
            else self.filename.startswith("SPOILER_"))
        self.ephemeral = bool(getattr(raw, "ephemeral", False))
        self.duration_seconds = float(
            getattr(raw, "duration", 0) or 0)
        suffix = extension_of(self.filename)
        self.extension = suffix.lstrip(".")
        self.is_image = suffix in IMAGE_EXTENSIONS
        self.is_video = suffix in VIDEO_EXTENSIONS
        self.is_audio = suffix in AUDIO_FILE_EXTENSIONS
        self.is_gif = suffix == ".gif"

    def __str__(self) -> str:
        return self.filename


class _BotInfo:
    def __init__(self, name: str) -> None:
        self.name = name
        self.id = ""
        self.avatar_url = ""
        self.status = "online"
        self.activity = ""
        self.shard_count = 1
        self.shard_ids: list[int] = []
        self.timezone = "Asia/Tokyo"
        # 💡 稼働時間の起点（プロセス起動時）。ホットリロードでは
        # 引き継ぐため、読み直しても稼働時間は戻らない
        self._started_at = time.monotonic()
        # 💡 Gateway 遅延の取得元。接続後に run_bot が差し込む
        self.client: Any = None

    @property
    def mention(self) -> str:
        return f"<@{self.id}>" if self.id else self.name

    @property
    def ping(self) -> float:
        """Gateway 遅延（ミリ秒）。未接続・未計測時は -1。"""
        latency = getattr(self.client, "latency", None)
        if not isinstance(latency, (int, float)):
            return -1.0
        millis = float(latency) * 1000.0
        # 💡 接続前は無限大が返るため、未計測として -1 にそろえる
        if millis != millis or millis in {float("inf"), float("-inf")}:
            return -1.0
        return millis

    @property
    def uptime(self) -> float:
        """起動からの経過秒数。"""
        return max(0.0, time.monotonic() - self._started_at)


def _unwrap(value: Any) -> Any:
    return getattr(value, "raw", value)


# 💡 discord.py は view=None の明示を送信系で受け付けないため、
# 部品が無いときは引数自体を渡さない（2026-12-23実機で発見）
def _view_kwargs(view: Any) -> dict[str, Any]:
    return {} if view is None else {"view": view}


# 💡 silent はSUPPRESS_NOTIFICATIONS（4096）で通知なし送信。
# 明示したときだけ discord.py の silent=True を渡し、
# 既定（通知あり）では引数自体を渡さない。編集では使わない
def _silent_kwargs(payload: dict[str, Any]) -> dict[str, Any]:
    return {"silent": True} if payload.get("silent") else {}


# 💡 応答が3秒を超えるとインタラクションが期限切れになる判定
def _is_unknown_interaction(exc: BaseException) -> bool:
    return (type(exc).__name__ == "NotFound"
            and getattr(exc, "code", None) == 10062)


def run_bot(program: ast.Program, token: str,
            store_path: str | None = None,
            shared_store_path: str | None = None,
            sync_only: bool = False,
            watch: bool = False,
            log_level: str | None = None,
            log_format: str | None = None) -> None:
    """実Discordへ接続して Bot を動かす。"""
    # 💡 設定の不備（共有storeの保存先未指定など）は、接続用
    # ライブラリの読み込みより先に分かる形にする
    assert program.bot is not None
    bot_decl = program.bot
    resolve_commands(program)
    cooldowns = CooldownTracker()

    # 💡 ロギング（CLI指定 > 環境変数 > bot宣言）
    log_env = dict(os.environ)
    if log_level:
        log_env["SABA_LOG_LEVEL"] = log_level
    if log_format:
        log_env["SABA_LOG_FORMAT"] = log_format
    configure_logging(bot_decl.log_level, bot_decl.log_format,
                      env=log_env)

    # 💡 store とリマインダーは SQLite へ永続化する
    resolved_store_path = (
        store_path or os.environ.get("SABA_STORE_PATH")
        or "sabalang-store.db")
    if needs_private_store(program):
        store_backend: Any = SqliteStore(resolved_store_path)
    else:
        store_backend = MemoryStore()
    # 💡 共有storeは明示opt-in。shared の項目・共有履歴・
    # env override があるのに保存先が無ければ、黙ってBot専用
    # ファイルへ入れず起動エラーにする
    resolved_shared_store_path = (
        shared_store_path or os.environ.get(SHARED_STORE_ENV) or "")
    shared_store_backend: Any = None
    if has_shared_store(program) and (
            resolved_shared_store_path or not sync_only):
        if not resolved_shared_store_path:
            store_backend.close()
            raise SabaError(
                "共有store（shared の項目・共有履歴・"
                "env override）の保存先が指定されていません。"
                "--shared-store か環境変数 "
                f"{SHARED_STORE_ENV} で、共有するBot全員に同じ"
                "SQLiteファイルを指定してください。")
        shared_store_backend = SqliteStore(resolved_shared_store_path)
        try:
            # 💡 型と default / limit の食い違いは起動時に分かる形にする
            shared_store_backend.register_shared_schema(
                program.stores, program.filename,
                histories=program.histories)
        except BaseException:
            shared_store_backend.close()
            store_backend.close()
            raise
    if bot_decl.reminder_restart == "skip":
        dropped = store_backend.drop_overdue_reminders(
            datetime.now(timezone.utc).timestamp())
        if dropped:
            log_message(
                "warn",
                f"期限切れリマインダー {dropped} 件を"
                "reminder_restart skip のため実行しませんでした。")

    try:
        import discord
        from discord import app_commands
    except ImportError as exc:
        store_backend.close()
        if shared_store_backend is not None:
            shared_store_backend.close()
        raise SabaError(
            "discord.py が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。"
        ) from exc

    intents = discord.Intents.none()
    _apply_intents(intents, bot_decl.intents)

    # 💡 シャーディング（環境変数で配置ごとに上書きできる）
    shard_mode = bot_decl.shard_mode
    shard_count = bot_decl.shard_count
    shard_ids = list(bot_decl.shard_ids)
    env_count = os.environ.get("SABA_SHARD_COUNT", "").strip()
    env_ids = os.environ.get("SABA_SHARD_IDS", "").strip()
    if env_count or env_ids:
        shard_mode = shard_mode or "manual"
        if env_count:
            if not env_count.isdigit() or not (
                    1 <= int(env_count) <= 1024):
                raise SabaError(
                    "SABA_SHARD_COUNT は1〜1024の整数に"
                    "してください。")
            shard_count = int(env_count)
        if env_ids:
            try:
                shard_ids = [int(part) for part in
                             env_ids.split(",") if part.strip()]
            except ValueError:
                raise SabaError(
                    "SABA_SHARD_IDS は 0,1 のような整数の並びに"
                    "してください。") from None
    if shard_ids and shard_count is None:
        raise SabaError(
            "sharding ids を使う場合は count も必要です"
            "（全体のシャード数）。")
    if shard_count is not None and any(
            shard_id < 0 or shard_id >= shard_count
            for shard_id in shard_ids):
        raise SabaError(
            "sharding ids は0以上、count 未満にしてください。")
    client_base = (
        discord.AutoShardedClient if shard_mode else discord.Client)

    class SabaClient(client_base):  # type: ignore[valid-type,misc]
        def __init__(self) -> None:
            kwargs: dict[str, Any] = {"intents": intents}
            if shard_mode:
                if shard_count is not None:
                    kwargs["shard_count"] = shard_count
                if shard_ids:
                    kwargs["shard_ids"] = shard_ids
            super().__init__(**kwargs)
            self.tree = app_commands.CommandTree(self)

        async def setup_hook(self) -> None:
            try:
                await sync_commands()
            except Exception as exc:
                if sync_only:
                    raise
                # 💡 同期に失敗してもBot自体は起動を続ける
                log_message(
                    "error",
                    "コマンド同期に失敗しましたが起動を続けます"
                    f"（{type(exc).__name__}）。権限と招待URLの"
                    "scopeを確認し、saba sync で再同期してください。")
            if sync_only:
                await self.close()

    client = SabaClient()
    component_lock = ComponentLock()
    bot_info = _BotInfo(bot_decl.name)
    bot_info.client = client
    bot_info.timezone = bot_decl.timezone_name
    bot_info.shard_count = shard_count or 1
    bot_info.shard_ids = list(shard_ids)
    if shard_mode:
        log_message(
            "info",
            f"シャーディング {shard_mode} "
            f"count={shard_count} ids={shard_ids} で接続します。")
    # 💡 エラー通知先は環境変数だけ。同じ通知は60秒に1回まで
    notifier = ErrorNotifier.from_env()
    _ready_count = 0
    _disconnect_count = 0
    _reconnect_count = 0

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
        log_message("error", f"エラー（{label}）: {text}")
        await notify_text(f"{label}:{text}",
                          format_error_notice(label, text))

    # 📌 画面部品の変換
    def build_embed(data: dict[str, Any]) -> Any:
        timestamp = None
        if data.get("timestamp"):
            timestamp = datetime.fromisoformat(data["timestamp"])
        embed = discord.Embed(
            title=data.get("title") or None,
            description=data.get("description") or None,
            color=data.get("color"),
            url=data.get("url") or None,
            timestamp=timestamp,
        )
        if data.get("footer") or data.get("footer_icon"):
            embed.set_footer(
                text=data.get("footer") or None,
                icon_url=data.get("footer_icon") or None)
        if data.get("author"):
            embed.set_author(
                name=data["author"],
                url=data.get("author_url") or None,
                icon_url=data.get("author_icon") or None)
        if data.get("thumbnail"):
            embed.set_thumbnail(url=data["thumbnail"])
        if data.get("image"):
            embed.set_image(url=data["image"])
        for field_data in data.get("fields", []):
            embed.add_field(name=field_data["name"],
                            value=field_data["value"],
                            inline=field_data.get("inline", False))
        return embed

    def build_allowed_mentions(payload: dict[str, Any]) -> Any:
        data = payload.get("allowed_mentions") or {}
        user_ids = data.get("user_ids") or []
        role_ids = data.get("role_ids") or []
        return discord.AllowedMentions(
            everyone=bool(data.get("everyone")),
            users=([discord.Object(id=int(uid)) for uid in user_ids]
                   if user_ids else bool(data.get("users"))),
            roles=([discord.Object(id=int(rid)) for rid in role_ids]
                   if role_ids else bool(data.get("roles"))),
            replied_user=bool(data.get("replied_user")),
        )

    def build_poll(data: dict[str, Any]) -> Any:
        poll = discord.Poll(
            question=data["question"],
            duration=timedelta(hours=int(data.get("duration_hours", 24))),
            multiple=bool(data.get("multiple")),
        )
        for answer in data.get("answers", []):
            poll.add_answer(text=answer["text"],
                            emoji=answer.get("emoji") or None)
        return poll

    async def build_files(payload: dict[str, Any]) -> list[Any]:
        """添付指定を discord.File へ変換する（上限と場所を検査）。"""
        import io
        files: list[Any] = []
        for entry in payload.get("attachments", []) or []:
            filename = str(entry.get("filename", "file"))
            description = str(entry.get("description", "") or "") or None
            spoiler = bool(entry.get("spoiler"))
            if entry.get("kind") == "attachment":
                source = entry.get("source")
                raw = _unwrap(source)
                size = int(getattr(raw, "size", 0) or 0)
                if size > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        "添付ファイルが大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                data = await raw.read()
                if len(data) > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        "添付ファイルが大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                files.append(discord.File(
                    io.BytesIO(data), filename=filename,
                    description=description, spoiler=spoiler))
                continue
            relative = validate_relative_path(
                str(entry.get("path", "")), "attach", SEND_EXTENSIONS)
            path = (audio_base / relative).resolve()
            if not path.is_relative_to(audio_base):
                raise SabaError(
                    "attach のパスはBotフォルダ内の相対パスに"
                    "してください。")
            if not path.is_file():
                raise SabaError(
                    f"ファイル {relative} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if path.stat().st_size > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    f"ファイル {relative} が大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            files.append(discord.File(
                path, filename=filename, description=description,
                spoiler=spoiler))
        return files

    def build_stickers(payload: dict[str, Any]) -> list[Any]:
        stickers: list[Any] = []
        for sticker in payload.get("stickers", []) or []:
            if isinstance(sticker, str):
                raise SabaError(
                    f"ステッカー {sticker} が見つかりません。"
                    "list_stickers で確認してください。")
            stickers.append(_unwrap(sticker))
        return stickers

    async def payload_kwargs(payload: dict[str, Any], *,
                             reference: bool = False
                             ) -> dict[str, Any]:
        kwargs: dict[str, Any] = {
            "allowed_mentions": build_allowed_mentions(payload)}
        # 💡 layoutの早期returnより前に付けて全送信経路で効かせる。
        # 編集(edit_kwargs)には付けない
        kwargs.update(_silent_kwargs(payload))
        files = await build_files(payload)
        if files:
            kwargs["files"] = files
        if payload.get("layout"):
            # 💡 Components V2 は content / embeds と併用できない
            return kwargs
        if payload.get("content"):
            kwargs["content"] = payload["content"]
        embeds = [build_embed(e) for e in payload.get("embeds", [])]
        if embeds:
            kwargs["embeds"] = embeds
        stickers = build_stickers(payload)
        if stickers:
            kwargs["stickers"] = stickers
        if payload.get("poll"):
            kwargs["poll"] = build_poll(payload["poll"])
        if reference and payload.get("reference") is not None:
            kwargs["reference"] = _unwrap(payload["reference"])
            allowed = payload.get("allowed_mentions") or {}
            kwargs["mention_author"] = bool(allowed.get("replied_user"))
        return kwargs

    async def edit_kwargs(payload: dict[str, Any]) -> dict[str, Any]:
        kwargs: dict[str, Any] = {
            "allowed_mentions": build_allowed_mentions(payload)}
        if payload.get("clear_attachments"):
            kwargs["attachments"] = []
        elif payload.get("attachments"):
            kwargs["attachments"] = await build_files(payload)
        if payload.get("layout"):
            kwargs["content"] = None
            kwargs["embeds"] = []
            return kwargs
        kwargs["content"] = payload.get("content") or None
        kwargs["embeds"] = [build_embed(e)
                            for e in payload.get("embeds", [])]
        return kwargs

    async def dispatch_component(event: str, target_id: str,
                                 interaction: Any,
                                 extra: dict[str, Any] | None = None,
                                 view: Any = None) -> None:
        # 💡 連打で同じ処理が二重に走らないよう実行中は弾く
        _lock_message = str(getattr(
            getattr(interaction, "message", None), "id", "") or "")
        _lock_user = str(getattr(
            getattr(interaction, "user", None), "id", "") or "")
        if not component_lock.acquire(
                event, target_id, _lock_message, _lock_user):
            if not interaction.response.is_done():
                await interaction.response.send_message(
                    "処理中です。少し待ってからもう一度押してください。",
                    ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
            return
        try:
            await _dispatch_component_locked(
                event, target_id, interaction, extra, view)
        finally:
            component_lock.release(
                event, target_id, _lock_message, _lock_user)

    async def _dispatch_component_locked(
            event: str, target_id: str, interaction: Any,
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
        # 💡 bot_owner_only とBot側の権限だけをここで判定する
        if handler.bot_owner_only and not is_bot_owner_id(
                program, interaction.user.id, os.environ):
            if not interaction.response.is_done():
                await interaction.response.send_message(
                    BOT_OWNER_NOTICE, ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
            return
        if not _bot_has_permissions(
                getattr(interaction, "guild", None),
                handler.permissions + handler.bot_permissions,
                getattr(interaction, "channel", None)):
            if not interaction.response.is_done():
                await interaction.response.send_message(
                    BOT_PERMISSION_NOTICE, ephemeral=True,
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
        adapter = InteractionAdapter(interaction, view)
        runtime = Runtime(
            program, adapter, context, event,
            store=store_backend,
            shared_store=shared_store_backend)
        adapter.start_auto_defer()
        try:
            await runtime.run_body(handler.body)
        except Exception as exc:  # 💡 利用者には詳細を出さない
            await report_error(f"on {event} {target_id}", exc)
            await adapter.reply(
                {"content": "エラーが発生しました。", "embeds": [],
                 "components": []}, ephemeral=True)
        finally:
            adapter.stop_auto_defer()

    def wrap_selected(kind: str, values: list[Any]) -> list[Any]:
        wrapped = []
        for value in values:
            if kind == "string":
                wrapped.append(str(value))
            elif kind == "user":
                wrapped.append(_MemberView(value))
            elif kind == "role":
                wrapped.append(_RoleView(value))
            elif kind == "channel":
                wrapped.append(_ChannelView(value))
            elif kind == "mentionable":
                is_role = value.__class__.__name__ == "Role"
                wrapped.append(_MentionableView(
                    value, "role" if is_role else "member"))
            else:
                wrapped.append(value)
        return wrapped

    def make_button(component: dict[str, Any], view: Any) -> Any:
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
                    await view._turn_page(interaction, cid)
                else:
                    await dispatch_component(
                        "button", cid, interaction, view=view)
            button.callback = callback
        return button

    def make_select(component: dict[str, Any], view: Any = None,
                    *, in_modal: bool = False) -> Any:
        kind = component.get("select_kind", "string")
        common: dict[str, Any] = {
            "placeholder": component.get("placeholder") or None,
            "min_values": int(component.get("min_values", 1)),
            "max_values": int(component.get("max_values", 1)),
            "disabled": bool(component.get("disabled")),
            "custom_id": f"sabalang:{component['id']}"
            if not in_modal else component["id"],
        }
        if in_modal:
            common["required"] = common["min_values"] >= 1
            common.pop("disabled")
        if kind == "string":
            options = [
                discord.SelectOption(
                    label=option["label"], value=option["value"],
                    description=option.get("description"),
                    emoji=option.get("emoji"),
                    default=bool(option.get("default")))
                for option in component.get("options", [])]
            select = discord.ui.Select(options=options, **common)
        else:
            defaults = []
            for value in component.get("default_values", []):
                raw = _unwrap(value)
                if isinstance(raw, (discord.Object, discord.User,
                                    discord.Member, discord.Role,
                                    discord.abc.GuildChannel,
                                    discord.Thread)):
                    defaults.append(raw)
                    continue
                # 💡 偽Discordの対象などはIDだけのObjectへ寄せる
                if kind == "mentionable":
                    object_type = (discord.Role if getattr(
                        value, "kind", "") == "role" else discord.User)
                else:
                    object_type = {
                        "user": discord.User,
                        "role": discord.Role,
                        "channel": discord.abc.GuildChannel,
                    }[kind]
                defaults.append(discord.Object(
                    id=int(getattr(value, "id")), type=object_type))
            if defaults:
                common["default_values"] = defaults
            cls = {
                "user": discord.ui.UserSelect,
                "role": discord.ui.RoleSelect,
                "channel": discord.ui.ChannelSelect,
                "mentionable": discord.ui.MentionableSelect,
            }[kind]
            if kind == "channel" and component.get("channel_types"):
                common["channel_types"] = [
                    getattr(discord.ChannelType, name)
                    for name in component["channel_types"]]
            select = cls(**common)
        if not in_modal:
            async def callback(interaction: Any,
                               cid: str = component["id"],
                               item: Any = select,
                               select_kind: str = kind) -> None:
                raw_values = list(item.values)
                items = wrap_selected(select_kind, raw_values)
                if select_kind == "string":
                    selected = items[0] if items else ""
                    selected_ids = list(items)
                else:
                    selected = (str(getattr(items[0], "mention", "")
                                    or getattr(items[0], "name", ""))
                                if items else "")
                    selected_ids = [str(getattr(i, "id", ""))
                                    for i in items]
                await dispatch_component(
                    "select", cid, interaction,
                    {"selected": selected,
                     "selected_count": len(items),
                     "selected_items": items,
                     "selected_ids": selected_ids}, view=view)

            select.callback = callback
        return select

    class _ViewCommon:
        payload: dict[str, Any]
        owner_id: int | None
        owner_only: bool
        message: Any
        page_index: int

        async def interaction_check(self, interaction: Any) -> bool:
            if (self.owner_only and self.owner_id is not None
                    and interaction.user.id != self.owner_id):
                await interaction.response.send_message(
                    "この操作は実行した人だけが使えます。",
                    ephemeral=True,
                    allowed_mentions=discord.AllowedMentions.none())
                return False
            return True

        def _disable_all(self) -> None:
            stack = list(self.children)  # type: ignore[attr-defined]
            while stack:
                item = stack.pop()
                if hasattr(item, "disabled"):
                    try:
                        item.disabled = True
                    except Exception:
                        pass
                stack.extend(getattr(item, "children", []) or [])
                accessory = getattr(item, "accessory", None)
                if accessory is not None:
                    stack.append(accessory)

        async def on_timeout(self) -> None:
            self._disable_all()
            if self.message is not None:
                try:
                    await self.message.edit(view=self)
                except Exception:
                    pass

        def _init_common(self, payload: dict[str, Any],
                         owner_id: int | None) -> None:
            self.payload = payload
            self.owner_id = owner_id
            self.owner_only = bool(payload.get("owner_only"))
            self.message = None
            self.page_index = int(payload.get("page_index", 0))

        @staticmethod
        def _timeout_for(payload: dict[str, Any]) -> float | None:
            components = payload.get("components", [])
            if any(c.get("persistent") for c in components):
                return None
            timeout = payload.get("timeout")
            return float(timeout) if timeout is not None else 180.0

    class SabaView(_ViewCommon, discord.ui.View):
        def __init__(self, payload: dict[str, Any],
                     owner_id: int | None = None) -> None:
            super().__init__(timeout=self._timeout_for(payload))
            self._init_common(payload, owner_id)
            for component in payload.get("components", []):
                if component["kind"] == "select":
                    self.add_item(make_select(component, self))
                else:
                    self.add_item(make_button(component, self))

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
            kwargs = await edit_kwargs(new_payload)
            await interaction.response.edit_message(
                view=new_view, **kwargs)

    class SabaLayoutView(_ViewCommon, discord.ui.LayoutView):
        """Components V2 のレイアウト。"""

        def __init__(self, payload: dict[str, Any],
                     owner_id: int | None = None) -> None:
            super().__init__(timeout=self._timeout_for(payload))
            self._init_common(payload, owner_id)
            layout = payload.get("layout") or {"items": []}
            for item in layout.get("items", []):
                self.add_item(self._build(item))

        def _build(self, item: dict[str, Any]) -> Any:
            kind = item["kind"]
            if kind == "container":
                return discord.ui.Container(
                    *[self._build(child) for child in item["children"]],
                    accent_colour=item.get("color"),
                    spoiler=bool(item.get("spoiler")))
            if kind == "text":
                return discord.ui.TextDisplay(item["content"])
            if kind == "separator":
                spacing = (discord.SeparatorSpacing.large
                           if item.get("spacing") == "large"
                           else discord.SeparatorSpacing.small)
                return discord.ui.Separator(
                    visible=bool(item.get("visible", True)),
                    spacing=spacing)
            if kind == "section":
                accessory = item["accessory"]
                if accessory.get("kind") == "button":
                    accessory_item = make_button(accessory, self)
                else:
                    accessory_item = self._build(accessory)
                return discord.ui.Section(
                    *[self._build(child) for child in item["children"]],
                    accessory=accessory_item)
            if kind == "thumbnail":
                return discord.ui.Thumbnail(
                    item["url"],
                    description=item.get("description"),
                    spoiler=bool(item.get("spoiler")))
            if kind == "gallery":
                return discord.ui.MediaGallery(*[
                    discord.MediaGalleryItem(
                        child["url"],
                        description=child.get("description"),
                        spoiler=bool(child.get("spoiler")))
                    for child in item["children"]])
            if kind == "action_row":
                children = [make_button(b, self)
                            for b in item.get("buttons", [])]
                children.extend(make_select(sel, self)
                                for sel in item.get("selects", []))
                return discord.ui.ActionRow(*children)
            raise SabaError(f"知らない layout 部品 {kind} です。")

    def make_view(payload: dict[str, Any],
                  owner_id: int | None = None) -> Any:
        if payload.get("layout"):
            return SabaLayoutView(payload, owner_id)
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
                self.field_data = {f["name"]: f for f in data["fields"]}
                for field_data in data["fields"]:
                    item = self._make_field(field_data)
                    self.inputs[field_data["name"]] = item
                    self.add_item(discord.ui.Label(
                        text=field_data["label"],
                        description=field_data.get("description") or None,
                        component=item))

            def _make_field(self, field_data: dict[str, Any]) -> Any:
                kind = field_data.get("kind", "text")
                if kind == "text":
                    return discord.ui.TextInput(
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
                if kind == "file_upload":
                    return discord.ui.FileUpload(
                        custom_id=field_data["name"],
                        required=field_data["required"],
                        min_values=field_data.get("min_values"),
                        max_values=field_data.get("max_values"),
                    )
                select_kind = {
                    "select": "string", "user_select": "user",
                    "role_select": "role", "channel_select": "channel",
                    "mentionable_select": "mentionable",
                }[kind]
                component = {
                    "id": field_data["name"], "select_kind": select_kind,
                    "placeholder": field_data.get("placeholder"),
                    "options": field_data.get("options", []),
                    "channel_types": field_data.get("channel_types", []),
                    "default_values": field_data.get("default_values", []),
                    "min_values": field_data.get("min_values") or 0,
                    "max_values": field_data.get("max_values") or 1,
                    "disabled": False,
                }
                return make_select(component, in_modal=True)

            async def on_submit(self, interaction: Any) -> None:
                values: dict[str, Any] = {}
                for name, item in self.inputs.items():
                    field_data = self.field_data[name]
                    kind = field_data.get("kind", "text")
                    if kind == "text":
                        values[name] = str(item.value)
                        continue
                    raw_values = list(getattr(item, "values", []) or [])
                    max_values = int(field_data.get("max_values") or 1)
                    if kind == "file_upload":
                        attachments = [_AttachmentView(v)
                                       for v in raw_values]
                        problem = self._file_problem(
                            field_data, attachments)
                        if problem:
                            await interaction.response.send_message(
                                problem, ephemeral=True,
                                allowed_mentions=(
                                    discord.AllowedMentions.none()))
                            return
                        values[f"{name}_values"] = attachments
                        values[name] = (
                            attachments[0]
                            if max_values == 1 and attachments
                            else attachments if max_values != 1 else None)
                        continue
                    select_kind = {
                        "select": "string", "user_select": "user",
                        "role_select": "role",
                        "channel_select": "channel",
                        "mentionable_select": "mentionable",
                    }[kind]
                    items = wrap_selected(select_kind, raw_values)
                    values[f"{name}_values"] = items
                    values[name] = (
                        items[0] if max_values == 1 and items
                        else items if max_values != 1 else "")
                await dispatch_component(
                    "modal", data["id"], interaction, values)

            @staticmethod
            def _file_problem(field_data: dict[str, Any],
                              attachments: list[Any]) -> str | None:
                # 💡 サイズと拡張子は安全側に検査してから渡す
                max_size = field_data.get("max_size") or 10_000_000
                extensions = field_data.get("extensions") or []
                for attachment in attachments:
                    if attachment.size > max_size:
                        return (f"{field_data['label']} のファイルが"
                                f"大きすぎます（{max_size}バイトまで）。")
                    if extensions:
                        suffix = (attachment.filename.rsplit(".", 1)[-1]
                                  .lower()
                                  if "." in attachment.filename else "")
                        if suffix not in extensions:
                            return (f"{field_data['label']} は "
                                    + "、".join(extensions)
                                    + " のファイルだけ受け付けます。")
                return None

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
            self._locks: dict[int, asyncio.Lock] = {}
            self.on_track_end: Any = None
            self.on_recording_end: Any = None
            self.loop: Any = None

        def _state(self, guild_id: int) -> dict[str, Any]:
            state = self.states.get(guild_id)
            if state is None:
                state = {"queue": deque(), "current": None,
                         "listening": False, "recording": None,
                         "transcribing": False}
                self.states[guild_id] = state
            return state

        def _lock(self, guild_id: int) -> asyncio.Lock:
            # 💡 参加・退出・再生開始の競合をギルド単位で直列化する
            lock = self._locks.get(guild_id)
            if lock is None:
                lock = self._locks[guild_id] = asyncio.Lock()
            return lock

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
                        "queue_count": 0, "current": "",
                        "recording": False, "transcribing": False,
                        "listening": False}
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
                "recording": state.get("recording") is not None,
                "transcribing": bool(state.get("transcribing")),
                "listening": bool(state.get("listening") and connected),
            }

        async def join_voice(self, channel: Any, guild: Any,
                             options: dict[str, Any]) -> None:
            async with self._lock(self._guild_id(guild)):
                await self._join_voice(channel, guild, options)

        async def _join_voice(self, channel: Any, guild: Any,
                              options: dict[str, Any]) -> None:
            # 💡 再生スレッドから戻るため、ループを保持しておく
            self.loop = asyncio.get_running_loop()
            raw_channel = _unwrap(channel)
            guild_id = self._guild_id(guild)
            state = self._state(guild_id)
            listen = bool(options.get("listen", False))
            voice_client = self._voice_client(guild_id)
            try:
                if voice_client is not None and voice_client.is_connected():
                    if bool(state.get("listening")) != listen:
                        raise SabaError(
                            "音声の受け取り有無は参加時に決まります。"
                            "leave_voice してから参加し直してください。")
                    if int(voice_client.channel.id) != int(raw_channel.id):
                        await voice_client.move_to(raw_channel)
                    return
                # 💡 既定は音声を受け取らない。listen のときだけ受ける
                connect_kwargs: dict[str, Any] = {
                    "self_deaf": not listen, "reconnect": True}
                if listen:
                    # 💡 受信対応クライアントが無いまま参加すると
                    # 💡 聞こえない状態になるため、参加前に止める
                    try:
                        from discord.ext import voice_recv
                    except Exception:
                        voice_recv = None  # type: ignore[assignment]
                    client_cls = getattr(
                        voice_recv, "VoiceRecvClient", None)
                    if client_cls is None:
                        raise SabaError(
                            "音声受信に必要な "
                            "discord-ext-voice-recv が入っていません。"
                            "pip install 'sabalang[voice-recv]' で"
                            "入れてください。")
                    _install_dave_decrypt_shim(voice_recv)
                    connect_kwargs["cls"] = client_cls
                await raw_channel.connect(**connect_kwargs)
                state["listening"] = listen
            except SabaError:
                raise
            except Exception as exc:
                raise _voice_connect_error(exc) from exc

        async def leave_voice(self, guild: Any,
                              options: dict[str, Any]) -> None:
            async with self._lock(self._guild_id(guild)):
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
            state["recording"] = None
            state["transcribing"] = False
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

        async def start_recording(self, guild: Any,
                                  options: dict[str, Any]) -> None:
            """告知済みの録音を開始する。

            discord.py 本体には音声受信 sink が無いため、受信に
            対応したクライアント（start_recording を持つもの）が
            入っている場合だけ開始し、無ければ日本語で案内する。
            偽Discordでは常に対象の流れを検証できる。
            """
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
            sinks = getattr(discord, "sinks", None)
            wave_sink = getattr(sinks, "WaveSink", None)
            if wave_sink is None:
                # 💡 discord-ext-voice-recv の WaveSink を探す
                try:
                    from discord.ext import voice_recv
                except Exception:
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
            recordings = audio_base / "recordings"
            try:
                recordings.mkdir(parents=True, exist_ok=True)
            except OSError as exc:
                raise SabaError(
                    "録音の保存先 recordings を作れませんでした。"
                    "Botフォルダの書き込み権限を確認してください"
                    f"（{exc.strerror or exc}）。") from exc
            stamp = datetime.now(timezone.utc).strftime(
                "%Y%m%d%H%M%S")
            path = recordings / f"recording-{guild_id}-{stamp}.wav"
            sink = wave_sink(str(path))
            started = {**options, "path": path,
                       "channel": _ChannelView(voice_client.channel),
                       "guild": guild, "timer": None}
            state["recording"] = started
            try:
                outcome = start(sink, self._recording_finished)
                if inspect.isawaitable(outcome):
                    await outcome
            except Exception:
                state["recording"] = None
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
                    await report_error("録音", exc)

        def _recording_finished(self, *args: Any) -> None:
            # 💡 sink 側の完了通知。停止処理は stop_recording が行う
            return None

        async def stop_recording(self, guild: Any,
                                 options: dict[str, Any]) -> Recording:
            guild_id = self._guild_id(guild)
            state = self._state(guild_id)
            started = state.get("recording")
            if started is None:
                raise SabaError("録音中ではありません。")
            state["recording"] = None
            timer = started.get("timer")
            if timer is not None and not timer.done():
                timer.cancel()
            voice_client = self._voice_client(guild_id)
            stop = getattr(voice_client, "stop_recording", None)
            if not callable(stop):
                stop = getattr(
                    voice_client, "stop_listening", None)
            if callable(stop):
                outcome = stop()
                if inspect.isawaitable(outcome):
                    await outcome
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
            relative = str(path.relative_to(audio_base))
            recording = Recording(
                path=relative,
                size=path.stat().st_size if path.is_file() else 0,
                channel=started.get("channel"), guild=guild,
                transcribed=transcribe, deleted=not keep)
            transcript: Transcript | None = None
            if transcribe:
                if not path.is_file():
                    raise SabaError(
                        "録音ファイルが見つかりませんでした。")
                state["transcribing"] = True
                try:
                    transcript = await asyncio.to_thread(
                        SpeechToText.from_env().transcribe, path,
                        str(started.get("language", "") or ""))
                    transcript.channel = recording.channel
                    transcript.guild = guild
                    transcript.recording = recording
                finally:
                    state["transcribing"] = False
            if not keep:
                path.unlink(missing_ok=True)
            if self.on_recording_end is not None:
                await self.on_recording_end(
                    _unwrap(guild), recording, transcript)
            return recording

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
        # 💡 外部コマンドは別スレッドで実行する
        _external_in_thread = True

        def _guild_raw(self) -> Any:
            return None

        def execution_log(self, text: str) -> None:
            log_message("info", text)

        def tts_speakers(self) -> list[dict[str, Any]]:
            return TextToSpeech.from_env().list_speakers()

        def run_external(self, decl: Any, args: list[str],
                         input_text: str,
                         timeout_seconds: float | None
                         ) -> dict[str, Any]:
            from .extras import run_external_command
            base = None
            entry = getattr(program, "entry_file", None)
            if entry:
                base = Path(entry).resolve().parent
            return run_external_command(
                decl, args, input_text, timeout_seconds, cwd=base)

        @staticmethod
        def _reason(options: dict[str, Any]) -> str | None:
            return str(options.get("reason") or "") or None

        async def leave_guild(self, guild: Any,
                              options: dict[str, Any]) -> None:
            # 💡 Discord側に理由欄は無いため、理由はログにだけ残す。
            # 対象は実行部で現在のサーバーに絞ってある
            raw = _unwrap(guild)
            if raw is None or not hasattr(raw, "leave"):
                raise SabaError(
                    "退出するサーバーが見つかりませんでした。")
            await raw.leave()
            log_message(
                "warn",
                "サーバーから退出しました: "
                f"{getattr(raw, 'name', '')} "
                f"({getattr(raw, 'id', '')}) 理由: "
                f"{options.get('reason', '')}")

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
            delay = options.get("delay")
            await _unwrap(message).delete(
                delay=float(delay) if delay else None)

        async def edit_message(self, message: Any,
                               payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = make_view(payload)
            sent = await _unwrap(message).edit(
                view=view, **await edit_kwargs(payload))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def typing(self, channel: Any) -> None:
            await _unwrap(channel).typing()

        async def fetch_message(self, channel: Any,
                                message_id: str) -> Any:
            try:
                found = await _unwrap(channel).fetch_message(
                    int(message_id))
            except Exception as exc:
                if type(exc).__name__ == "NotFound":
                    return None
                raise
            return _MessageView(found)

        async def fetch_messages(self, channel: Any, limit: int,
                                 options: dict[str, Any]) -> list[Any]:
            raw_channel = _unwrap(channel)
            kwargs: dict[str, Any] = {}
            for key in ("before", "after"):
                if options.get(key) is not None:
                    kwargs[key] = _unwrap(options[key])
            # 💡 絞り込みがあるときは多めに読んでから絞る（上限200件）
            scan = 200 if (options.get("from")
                           or options.get("contains")) else limit
            found = []
            async for message in raw_channel.history(
                    limit=scan, **kwargs):
                sender = options.get("from")
                if sender is not None and str(
                        message.author.id) != str(
                        getattr(sender, "id", "")):
                    continue
                contains = options.get("contains")
                if contains and contains not in (
                        getattr(message, "content", "") or ""):
                    continue
                found.append(_MessageView(message))
                if len(found) >= limit:
                    break
            return found

        async def purge_messages(self, channel: Any,
                                 options: dict[str, Any]) -> int:
            raw_channel = _unwrap(channel)
            limit = int(options["limit"])

            def check(message: Any) -> bool:
                # 💡 ピン留めは安全側として残す
                if getattr(message, "pinned", False):
                    return False
                sender = options.get("from")
                if sender is not None and str(
                        message.author.id) != str(
                        getattr(sender, "id", "")):
                    return False
                contains = options.get("contains")
                if contains and contains not in (
                        getattr(message, "content", "") or ""):
                    return False
                return True

            kwargs: dict[str, Any] = {
                "limit": limit, "check": check,
                "reason": self._reason(options)}
            for key in ("before", "after"):
                if options.get(key) is not None:
                    kwargs[key] = _unwrap(options[key])
            deleted = await raw_channel.purge(**kwargs)
            return len(deleted)

        async def end_poll(self, message: Any,
                           options: dict[str, Any]) -> None:
            await _unwrap(message).end_poll()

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
                **_view_kwargs(view), **await payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def set_presence(self, status: str, activity: str,
                               text: str, url: str = "") -> None:
            status_map = {
                "online": discord.Status.online,
                "idle": discord.Status.idle,
                "dnd": discord.Status.dnd,
                "invisible": discord.Status.invisible,
                "offline": discord.Status.offline,
            }
            activity_obj = None
            if activity == "playing":
                activity_obj = discord.Game(name=text)
            elif activity == "streaming":
                activity_obj = discord.Streaming(name=text, url=url)
            elif activity in {"listening", "watching", "competing"}:
                activity_obj = discord.Activity(
                    type=getattr(discord.ActivityType, activity),
                    name=text)
            elif activity == "custom":
                activity_obj = discord.CustomActivity(name=text)
            await client.change_presence(
                status=status_map.get(status, discord.Status.online),
                activity=activity_obj)
            bot_info.status = status
            bot_info.activity = text if activity not in {
                "", "none"} else ""

        async def set_nickname(self, member: Any, nickname: str,
                               options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                nick=nickname or None, reason=self._reason(options))

        async def edit_role(self, role: Any,
                            options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "color" in options:
                kwargs["color"] = discord.Color(
                    int(str(options["color"]).lstrip("#"), 16))
            if "position" in options:
                kwargs["position"] = int(options["position"])
            if "hoist" in options:
                kwargs["hoist"] = bool(options["hoist"])
            if "mentionable" in options:
                kwargs["mentionable"] = bool(options["mentionable"])
            if "permissions" in options:
                kwargs["permissions"] = discord.Permissions(
                    **{name: True for name in options["permissions"]})
            await _unwrap(role).edit(
                reason=self._reason(options), **kwargs)

        async def edit_channel(self, channel: Any,
                               options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            for key in ("name", "topic", "position", "nsfw"):
                if key in options:
                    kwargs[key] = options[key]
            if "default_sort_order" in options:
                kwargs["default_sort_order"] = getattr(
                    discord.ForumOrderType,
                    options["default_sort_order"])
            if "default_layout" in options:
                kwargs["default_layout"] = getattr(
                    discord.ForumLayoutType,
                    options["default_layout"])
            if "require_tag" in options:
                kwargs["require_tag"] = bool(
                    options["require_tag"])
            if "default_thread_slowmode" in options:
                kwargs["default_thread_slowmode_delay"] = int(
                    options["default_thread_slowmode"])
            if "default_reaction_emoji" in options:
                emoji = options["default_reaction_emoji"]
                kwargs["default_reaction_emoji"] = (
                    discord.PartialEmoji.from_str(emoji)
                    if isinstance(emoji, str) and emoji else None)
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if "category" in options:
                category = options["category"]
                kwargs["category"] = (
                    _unwrap(category) if category is not None else None)
            await _unwrap(channel).edit(
                reason=self._reason(options), **kwargs)

        async def set_channel_overwrite(
                self, channel: Any, target: Any,
                options: dict[str, Any]) -> None:
            overwrite_kwargs: dict[str, bool] = {}
            for name in options.get("allow", []):
                overwrite_kwargs[name] = True
            for name in options.get("deny", []):
                overwrite_kwargs[name] = False
            await _unwrap(channel).set_permissions(
                _unwrap(target),
                overwrite=discord.PermissionOverwrite(
                    **overwrite_kwargs),
                reason=self._reason(options))

        async def clear_channel_overwrite(
                self, channel: Any, target: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(channel).set_permissions(
                _unwrap(target), overwrite=None,
                reason=self._reason(options))

        async def create_dm(self, member: Any) -> Any:
            channel = await _unwrap(member).create_dm()
            return _ChannelView(channel)

        async def fetch_member(self, guild: Any,
                               member_id: str) -> Any:
            try:
                found = await _unwrap(guild).fetch_member(
                    int(member_id))
            except Exception as exc:
                if type(exc).__name__ == "NotFound":
                    return None
                raise
            return _MemberView(found)

        async def search_members(self, guild: Any, query: str,
                                 limit: int) -> list[Any]:
            found = await _unwrap(guild).query_members(
                query=query, limit=limit)
            return [_MemberView(member) for member in found]

        async def list_members(self, guild: Any,
                               limit: int) -> list[Any]:
            found = []
            async for member in _unwrap(guild).fetch_members(
                    limit=limit):
                found.append(_MemberView(member))
            return found

        async def create_invite(self, channel: Any,
                                options: dict[str, Any]) -> Any:
            invite = await _unwrap(channel).create_invite(
                max_age=int(options.get("max_age", 86400)),
                max_uses=int(options.get("max_uses", 0)),
                temporary=bool(options.get("temporary", False)),
                unique=bool(options.get("unique", True)),
                reason=self._reason(options))
            return _InviteView(invite)

        async def list_invites(self, target: Any) -> list[Any]:
            invites = await _unwrap(target).invites()
            return [_InviteView(invite) for invite in invites]

        async def delete_invite(self, invite: Any,
                                options: dict[str, Any]) -> None:
            if isinstance(invite, str):
                code = invite.rstrip("/").rsplit("/", 1)[-1]
                found = await client.fetch_invite(code)
                await found.delete(reason=self._reason(options))
            else:
                await _unwrap(invite).delete(
                    reason=self._reason(options))

        async def create_webhook(self, channel: Any, name: str,
                                 options: dict[str, Any]) -> Any:
            webhook = await _unwrap(channel).create_webhook(
                name=name, reason=self._reason(options))
            return _WebhookView(webhook)

        async def list_webhooks(self, target: Any) -> list[Any]:
            webhooks = await _unwrap(target).webhooks()
            return [_WebhookView(hook) for hook in webhooks]

        async def delete_webhook(self, webhook: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(webhook).delete(
                reason=self._reason(options))

        async def edit_webhook(self, webhook: Any,
                               options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            if "name" in options:
                kwargs["name"] = options["name"]
            await _unwrap(webhook).edit(
                reason=self._reason(options), **kwargs)

        async def send_webhook(self, webhook: Any,
                               payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            if payload.get("stickers"):
                raise SabaError(
                    "Webhook ではステッカーを送れません。")
            view = make_view(payload)
            kwargs = await payload_kwargs(payload)
            if payload.get("username"):
                kwargs["username"] = payload["username"]
            if payload.get("avatar_url"):
                kwargs["avatar_url"] = payload["avatar_url"]
            sent = await _unwrap(webhook).send(
                **_view_kwargs(view), wait=True, **kwargs)
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def create_role(self, guild: Any, name: str,
                              color: str,
                              options: dict[str, Any] | None = None
                              ) -> Any:
            options = options or {}
            kwargs: dict[str, Any] = {"name": name}
            if color:
                kwargs["color"] = discord.Color(
                    int(color.lstrip("#"), 16))
            if "permissions" in options:
                kwargs["permissions"] = discord.Permissions(
                    **{n: True for n in options["permissions"]})
            if "hoist" in options:
                kwargs["hoist"] = bool(options["hoist"])
            if "mentionable" in options:
                kwargs["mentionable"] = bool(options["mentionable"])
            kwargs["reason"] = self._reason(options)
            created = await _unwrap(guild).create_role(**kwargs)
            if "position" in options:
                await created.edit(
                    position=int(options["position"]),
                    reason=self._reason(options))
            return _RoleView(created)

        async def create_channel(self, guild: Any, name: str,
                                 channel_type: str,
                                 options: dict[str, Any] | None = None
                                 ) -> Any:
            options = options or {}
            raw_guild = _unwrap(guild)
            kwargs: dict[str, Any] = {}
            if options.get("category") is not None:
                kwargs["category"] = _unwrap(options["category"])
            if "position" in options:
                kwargs["position"] = int(options["position"])
            kwargs["reason"] = self._reason(options)
            if channel_type == "voice":
                if "bitrate" in options:
                    kwargs["bitrate"] = int(options["bitrate"])
                if "user_limit" in options:
                    kwargs["user_limit"] = int(options["user_limit"])
                created = await raw_guild.create_voice_channel(
                    name, **kwargs)
            elif channel_type == "stage_voice":
                created = await raw_guild.create_stage_channel(
                    name, **kwargs)
            elif channel_type == "category":
                created = await raw_guild.create_category(name, **kwargs)
            elif channel_type in {"forum", "media"}:
                if "topic" in options:
                    kwargs["topic"] = options["topic"]
                if "slowmode_delay" in options:
                    kwargs["default_thread_slowmode_delay"] = int(
                        options["slowmode_delay"])
                if "default_thread_slowmode" in options:
                    kwargs["default_thread_slowmode_delay"] = int(
                        options["default_thread_slowmode"])
                if "nsfw" in options:
                    kwargs["nsfw"] = bool(options["nsfw"])
                if "default_sort_order" in options:
                    kwargs["default_sort_order"] = getattr(
                        discord.ForumOrderType,
                        options["default_sort_order"])
                if "default_layout" in options:
                    kwargs["default_layout"] = getattr(
                        discord.ForumLayoutType,
                        options["default_layout"])
                if "require_tag" in options:
                    kwargs["require_tag"] = bool(
                        options["require_tag"])
                if "default_reaction_emoji" in options:
                    emoji = options["default_reaction_emoji"]
                    kwargs["default_reaction_emoji"] = (
                        discord.PartialEmoji.from_str(emoji)
                        if isinstance(emoji, str) and emoji
                        else None)
                # 💡 mediaはcreate_forum(media=True)で作る
                # 💡 （create_media_channelはdiscord.pyに無い）
                if channel_type == "media":
                    kwargs["media"] = True
                created = await raw_guild.create_forum(
                    name, **kwargs)
            else:
                if "topic" in options:
                    kwargs["topic"] = options["topic"]
                if "slowmode_delay" in options:
                    kwargs["slowmode_delay"] = int(
                        options["slowmode_delay"])
                if "nsfw" in options:
                    kwargs["nsfw"] = bool(options["nsfw"])
                created = await raw_guild.create_text_channel(
                    name, **kwargs)
                if channel_type == "news":
                    await created.edit(
                        type=discord.ChannelType.news,
                        reason=self._reason(options))
            return _ChannelView(created)

        # 📌 素材ファイル（Botフォルダ内だけ）
        def _read_asset(self, source: str,
                        max_bytes: int) -> bytes:
            path = (audio_base / source).resolve()
            if not path.is_relative_to(audio_base):
                raise SabaError(
                    "ファイルのパスはBotフォルダ内の相対パスに"
                    "してください。")
            if not path.is_file():
                raise SabaError(
                    f"ファイル {source} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if path.stat().st_size > max_bytes:
                raise SabaError(
                    f"ファイル {source} が大きすぎます"
                    f"（{max_bytes}バイトまで）。")
            return _read_file_or_error(source, path, "素材ファイル")

        def _resolve_tags(self, channel: Any,
                          tags: list[Any]) -> list[Any]:
            raw_channel = _unwrap(channel)
            parent = getattr(raw_channel, "parent", None) or raw_channel
            available = list(
                getattr(parent, "available_tags", []) or [])
            resolved = []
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
                    resolved.append(_unwrap(tag))
            return resolved

        # 📌 スレッド・フォーラム・ステージ（実Discord）
        async def create_thread(self, channel: Any, name: str,
                                options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "name": name, "reason": self._reason(options)}
            if options.get("message") is not None:
                kwargs["message"] = _unwrap(options["message"])
            if "auto_archive_minutes" in options:
                kwargs["auto_archive_duration"] = int(
                    options["auto_archive_minutes"])
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if "invitable" in options:
                kwargs["invitable"] = bool(options["invitable"])
            if options.get("private"):
                kwargs["type"] = discord.ChannelType.private_thread
            created = await _unwrap(channel).create_thread(**kwargs)
            return _ThreadView(created)

        async def create_forum_post(
                self, channel: Any, name: str, content: str,
                options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "name": name, "content": content,
                "allowed_mentions": discord.AllowedMentions.none(),
                "reason": self._reason(options)}
            if "auto_archive_minutes" in options:
                kwargs["auto_archive_duration"] = int(
                    options["auto_archive_minutes"])
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if options.get("tags"):
                kwargs["applied_tags"] = self._resolve_tags(
                    channel, options["tags"])
            created = await _unwrap(channel).create_thread(**kwargs)
            # 💡 フォーラム投稿は ThreadWithMessage で返る
            thread = getattr(created, "thread", created)
            return _ThreadView(thread)

        async def list_threads(self, target: Any,
                               limit: int = 100) -> list[Any]:
            raw_target = _unwrap(target)
            threads = list(getattr(raw_target, "threads", []) or [])
            if not threads and hasattr(raw_target, "active_threads"):
                threads = await raw_target.active_threads()
            return [_ThreadView(thread) for thread in threads[:limit]]

        def find_thread(self, guild: Any, wanted: str) -> Any:
            found = self._find(_unwrap(guild).threads, wanted)
            return _ThreadView(found) if found is not None else None

        async def create_forum_tag(
                self, channel: Any, name: str,
                options: dict[str, Any]) -> Any:
            emoji = options.get("emoji") or None
            if isinstance(emoji, str) and emoji:
                emoji = discord.PartialEmoji.from_str(emoji)
            tag = await _unwrap(channel).create_tag(
                name=name, emoji=emoji,
                moderated=bool(options.get("moderated", False)),
                reason=self._reason(options))
            return _ForumTagView(tag, _unwrap(channel))

        async def list_forum_tags(self, channel: Any) -> list[Any]:
            raw_channel = _unwrap(channel)
            return [_ForumTagView(tag, raw_channel) for tag in
                    getattr(raw_channel, "available_tags", []) or []]

        async def edit_forum_tag(self, tag: Any,
                                 options: dict[str, Any]) -> None:
            raw_tag = _unwrap(tag)
            parent = getattr(tag, "_channel", None)
            edit = getattr(raw_tag, "edit", None)
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "moderated" in options:
                kwargs["moderated"] = bool(options["moderated"])
            if "emoji" in options:
                emoji = options["emoji"]
                kwargs["emoji"] = (
                    discord.PartialEmoji.from_str(emoji)
                    if isinstance(emoji, str) and emoji else None)
            if callable(edit):
                await edit(**kwargs)
            elif parent is not None:
                # 💡 ForumTag.editは無いためタグ一覧の編集で代用する
                current = list(
                    getattr(parent, "available_tags", []) or [])
                updated = []
                for item in current:
                    if int(getattr(item, "id", 0) or 0) == int(
                            getattr(raw_tag, "id", 0) or 0):
                        updated.append(discord.ForumTag(
                            name=kwargs.get(
                                "name",
                                str(getattr(item, "name", ""))),
                            emoji=kwargs.get(
                                "emoji",
                                getattr(item, "emoji", None)),
                            moderated=kwargs.get(
                                "moderated",
                                bool(getattr(
                                    item, "moderated", False))),
                            id=int(getattr(item, "id", 0) or 0)))
                    else:
                        updated.append(item)
                await parent.edit(
                    available_tags=updated,
                    reason=self._reason(options))
            else:
                raise SabaError(
                    "この discord.py ではフォーラムタグを"
                    "編集できません。discord.py 2.7 以上へ"
                    "更新してください。")

        async def delete_forum_tag(
                self, tag: Any,
                options: dict[str, Any]) -> None:
            raw_tag = _unwrap(tag)
            parent = getattr(tag, "_channel", None)
            delete = getattr(raw_tag, "delete", None)
            if callable(delete):
                await delete(reason=self._reason(options))
            elif parent is not None:
                current = [
                    item for item in
                    getattr(parent, "available_tags", []) or []
                    if int(getattr(item, "id", 0) or 0) != int(
                        getattr(raw_tag, "id", 0) or 0)]
                await parent.edit(
                    available_tags=current,
                    reason=self._reason(options))
            else:
                raise SabaError(
                    "この discord.py ではフォーラムタグを"
                    "削除できません。discord.py 2.7 以上へ"
                    "更新してください。")

        async def join_thread(self, thread: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(thread).join()

        async def leave_thread(self, thread: Any,
                               options: dict[str, Any]) -> None:
            await _unwrap(thread).leave()

        async def add_thread_member(
                self, thread: Any, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(thread).add_user(_unwrap(member))

        async def remove_thread_member(
                self, thread: Any, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(thread).remove_user(_unwrap(member))

        async def archive_thread(self, thread: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                archived=True, reason=self._reason(options))

        async def unarchive_thread(self, thread: Any,
                                   options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                archived=False, reason=self._reason(options))

        async def lock_thread(self, thread: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                locked=True, reason=self._reason(options))

        async def unlock_thread(self, thread: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                locked=False, reason=self._reason(options))

        async def edit_thread(self, thread: Any,
                              options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            for key in ("name", "archived", "locked", "invitable",
                        "pinned"):
                if key in options:
                    kwargs[key] = options[key]
            if "slowmode_delay" in options:
                kwargs["slowmode_delay"] = int(
                    options["slowmode_delay"])
            if "auto_archive_minutes" in options:
                kwargs["auto_archive_duration"] = int(
                    options["auto_archive_minutes"])
            if "tags" in options:
                kwargs["applied_tags"] = self._resolve_tags(
                    thread, options["tags"])
            await _unwrap(thread).edit(
                reason=self._reason(options), **kwargs)

        async def delete_thread(self, thread: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(thread).delete(
                reason=self._reason(options))

        async def add_thread_tags(
                self, thread: Any, tags: list[Any],
                options: dict[str, Any]) -> None:
            await _unwrap(thread).add_tags(
                *self._resolve_tags(thread, tags),
                reason=self._reason(options))

        async def remove_thread_tags(
                self, thread: Any, tags: list[Any],
                options: dict[str, Any]) -> None:
            await _unwrap(thread).remove_tags(
                *self._resolve_tags(thread, tags),
                reason=self._reason(options))

        async def set_thread_tags(
                self, thread: Any, tags: list[Any],
                options: dict[str, Any]) -> None:
            await _unwrap(thread).edit(
                applied_tags=self._resolve_tags(thread, tags),
                reason=self._reason(options))

        async def crosspost(self, message: Any,
                            options: dict[str, Any]) -> None:
            await _unwrap(message).publish()

        async def start_stage(self, channel: Any, topic: str,
                              options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "topic": topic,
                "privacy_level": discord.PrivacyLevel.guild_only,
                "send_start_notification": bool(
                    options.get("send_start_notification", False)),
                "reason": self._reason(options)}
            if options.get("scheduled_event") is not None:
                kwargs["scheduled_event"] = _unwrap(
                    options["scheduled_event"])
            instance = await _unwrap(channel).create_instance(
                **kwargs)
            return _StageInstanceView(instance)

        async def stage_instance(self, channel: Any) -> Any:
            raw_channel = _unwrap(channel)
            instance = getattr(raw_channel, "instance", None)
            if instance is None:
                try:
                    instance = await raw_channel.fetch_instance()
                except Exception as exc:
                    if type(exc).__name__ == "NotFound":
                        return None
                    raise
            return (_StageInstanceView(instance)
                    if instance is not None else None)

        def _stage_raw(self, target: Any) -> Any:
            raw_target = _unwrap(target)
            instance = getattr(raw_target, "instance", None)
            return instance if instance is not None else raw_target

        async def edit_stage(self, target: Any,
                             options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {}
            if "topic" in options:
                kwargs["topic"] = options["topic"]
            if "privacy" in options:
                kwargs["privacy_level"] = (
                    discord.PrivacyLevel.guild_only)
            await self._stage_raw(target).edit(
                reason=self._reason(options), **kwargs)

        async def end_stage(self, target: Any,
                            options: dict[str, Any]) -> None:
            await self._stage_raw(target).delete(
                reason=self._reason(options))

        async def invite_speaker(
                self, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                suppress=False, reason=self._reason(options))

        async def move_to_audience(
                self, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                suppress=True, reason=self._reason(options))

        # 📌 スケジュールイベント・監査ログ・AutoMod（実Discord）
        def _scheduled_kwargs(self, options: dict[str, Any]
                              ) -> dict[str, Any]:
            kwargs: dict[str, Any] = {}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "description" in options:
                kwargs["description"] = options["description"]
            if "location" in options:
                kwargs["location"] = options["location"]
            if "channel" in options:
                channel = options["channel"]
                kwargs["channel"] = (
                    _unwrap(channel) if channel is not None else None)
            if "start_at" in options:
                kwargs["start_time"] = options["start_at"]
            if "end_at" in options:
                kwargs["end_time"] = options["end_at"]
            if "entity_type" in options:
                kwargs["entity_type"] = getattr(
                    discord.EntityType, options["entity_type"])
            if "privacy" in options:
                kwargs["privacy_level"] = (
                    discord.PrivacyLevel.guild_only)
            if "image" in options and options["image"]:
                kwargs["image"] = self._read_asset(
                    options["image"], 10_000_000)
            if options.get("clear_image"):
                kwargs["image"] = None
            kwargs["reason"] = self._reason(options)
            return kwargs

        async def create_scheduled_event(
                self, guild: Any, name: str,
                options: dict[str, Any]) -> Any:
            kwargs = self._scheduled_kwargs(options)
            kwargs["name"] = name
            kwargs.setdefault(
                "privacy_level", discord.PrivacyLevel.guild_only)
            created = await _unwrap(guild).create_scheduled_event(
                **kwargs)
            return _ScheduledEventView(created)

        async def list_scheduled_events(
                self, guild: Any) -> list[Any]:
            events = await _unwrap(guild).fetch_scheduled_events()
            return [_ScheduledEventView(event) for event in events]

        def find_scheduled_event(self, guild: Any,
                                 wanted: str) -> Any:
            found = self._find(
                _unwrap(guild).scheduled_events, wanted)
            return (_ScheduledEventView(found)
                    if found is not None else None)

        async def edit_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).edit(
                **self._scheduled_kwargs(options))

        async def delete_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).delete(
                reason=self._reason(options))

        async def start_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).start(
                reason=self._reason(options))

        async def end_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).end(reason=self._reason(options))

        async def cancel_scheduled_event(
                self, event: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(event).cancel(
                reason=self._reason(options))

        async def fetch_audit_logs(
                self, guild: Any, limit: int,
                options: dict[str, Any]) -> list[Any]:
            kwargs: dict[str, Any] = {"limit": limit}
            if options.get("action"):
                kwargs["action"] = getattr(
                    discord.AuditLogAction, options["action"])
            if options.get("user") is not None:
                kwargs["user"] = _unwrap(options["user"])
            for key in ("before", "after"):
                if options.get(key) is not None:
                    value = options[key]
                    kwargs[key] = (
                        _unwrap(value)
                        if hasattr(value, "id")
                        else discord.Object(id=int(value)))
            if "oldest_first" in options:
                kwargs["oldest_first"] = bool(
                    options["oldest_first"])
            entries = []
            async for entry in _unwrap(guild).audit_logs(**kwargs):
                entries.append(_AuditLogEntryView(entry))
            return entries

        def _automod_trigger(self, options: dict[str, Any],
                             current: Any = None) -> Any:
            trigger_type = options.get("trigger_type")
            if trigger_type is None and current is not None:
                trigger_type = str(getattr(
                    getattr(current, "type", ""), "name", "keyword"))
            kwargs: dict[str, Any] = {
                "type": getattr(
                    discord.AutoModRuleTriggerType,
                    trigger_type or "keyword")}
            if "keywords" in options:
                kwargs["keyword_filter"] = list(options["keywords"])
            elif current is not None:
                kwargs["keyword_filter"] = list(
                    getattr(current, "keyword_filter", []) or [])
            if "regex_patterns" in options:
                kwargs["regex_patterns"] = list(
                    options["regex_patterns"])
            elif current is not None:
                kwargs["regex_patterns"] = list(
                    getattr(current, "regex_patterns", []) or [])
            if "allow_list" in options:
                kwargs["allow_list"] = list(options["allow_list"])
            elif current is not None:
                kwargs["allow_list"] = list(
                    getattr(current, "allow_list", []) or [])
            presets = options.get("presets")
            if presets is not None:
                kwargs["presets"] = discord.AutoModPresets(
                    **{name: name in presets for name in (
                        "profanity", "sexual_content", "slurs")})
            elif current is not None:
                kwargs["presets"] = getattr(
                    current, "presets", None)
            if "mention_limit" in options:
                kwargs["mention_limit"] = int(
                    options["mention_limit"])
            elif current is not None:
                kwargs["mention_limit"] = getattr(
                    current, "mention_limit", None)
            if "mention_raid_protection" in options:
                kwargs["mention_raid_protection"] = bool(
                    options["mention_raid_protection"])
            elif current is not None:
                kwargs["mention_raid_protection"] = getattr(
                    current, "mention_raid_protection", None)
            return discord.AutoModTrigger(**kwargs)

        def _automod_actions(self, options: dict[str, Any],
                             current: Any = None) -> list[Any]:
            names = options.get("actions")
            if names is None:
                return list(current or [])
            actions = []
            for name in names:
                kwargs: dict[str, Any] = {
                    "type": getattr(
                        discord.AutoModRuleActionType, name)}
                if name == "block_message" and options.get(
                        "custom_message"):
                    kwargs["custom_message"] = options[
                        "custom_message"]
                if name == "send_alert_message":
                    channel = options.get("alert_channel")
                    kwargs["channel_id"] = int(
                        getattr(channel, "id", channel))
                if name == "timeout":
                    kwargs["duration"] = timedelta(
                        minutes=int(options["timeout_minutes"]))
                actions.append(discord.AutoModRuleAction(**kwargs))
            return actions

        async def create_automod_rule(
                self, guild: Any, name: str,
                options: dict[str, Any]) -> Any:
            created = await _unwrap(guild).create_automod_rule(
                name=name,
                event_type=getattr(
                    discord.AutoModRuleEventType,
                    options.get("event_type", "message_send")),
                trigger=self._automod_trigger(options),
                actions=self._automod_actions(options),
                enabled=bool(options.get("enabled", False)),
                exempt_roles=[
                    _unwrap(role)
                    for role in options.get("exempt_roles", [])],
                exempt_channels=[
                    _unwrap(channel)
                    for channel in options.get(
                        "exempt_channels", [])],
                reason=self._reason(options))
            return _AutoModRuleView(created)

        async def list_automod_rules(
                self, guild: Any) -> list[Any]:
            rules = await _unwrap(guild).fetch_automod_rules()
            return [_AutoModRuleView(rule) for rule in rules]

        async def edit_automod_rule(
                self, rule: Any,
                options: dict[str, Any]) -> None:
            raw_rule = _unwrap(rule)
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "enabled" in options:
                kwargs["enabled"] = bool(options["enabled"])
            if "event_type" in options:
                kwargs["event_type"] = getattr(
                    discord.AutoModRuleEventType,
                    options["event_type"])
            trigger_keys = {
                "keywords", "regex_patterns", "presets",
                "allow_list", "mention_limit",
                "mention_raid_protection"}
            if trigger_keys & set(options):
                kwargs["trigger"] = self._automod_trigger(
                    options, getattr(raw_rule, "trigger", None))
            if {"actions", "alert_channel", "timeout_minutes",
                    "custom_message"} & set(options):
                current_actions = getattr(raw_rule, "actions", [])
                if "actions" not in options:
                    # 💡 既存アクションの種別を引き継いで作り直す
                    options = {
                        **options,
                        "actions": [
                            str(getattr(
                                getattr(action, "type", ""),
                                "name", ""))
                            for action in current_actions]}
                    for action in current_actions:
                        if getattr(action, "channel_id", None):
                            options.setdefault(
                                "alert_channel",
                                SimpleNamespace(
                                    id=action.channel_id))
                        if getattr(action, "duration", None):
                            options.setdefault(
                                "timeout_minutes", int(
                                    action.duration.total_seconds()
                                    // 60))
                kwargs["actions"] = self._automod_actions(options)
            if "exempt_roles" in options:
                kwargs["exempt_roles"] = [
                    _unwrap(role) for role in options["exempt_roles"]]
            if "exempt_channels" in options:
                kwargs["exempt_channels"] = [
                    _unwrap(channel)
                    for channel in options["exempt_channels"]]
            await raw_rule.edit(**kwargs)

        async def delete_automod_rule(
                self, rule: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(rule).delete(
                reason=self._reason(options))

        # 📌 サーバー設定・絵文字・ステッカー・サウンドボード
        async def edit_guild(self, guild: Any,
                             options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            for key in ("name", "description", "preferred_locale",
                        "afk_timeout"):
                if key in options:
                    kwargs[key] = options[key]
            for key in ("afk_channel", "system_channel",
                        "rules_channel", "public_updates_channel"):
                if key in options:
                    channel = options[key]
                    kwargs[key] = (
                        _unwrap(channel)
                        if channel is not None else None)
            if "verification_level" in options:
                kwargs["verification_level"] = getattr(
                    discord.VerificationLevel,
                    options["verification_level"])
            if "default_notifications" in options:
                kwargs["default_notifications"] = getattr(
                    discord.NotificationLevel,
                    options["default_notifications"])
            if "explicit_content_filter" in options:
                kwargs["explicit_content_filter"] = getattr(
                    discord.ContentFilter,
                    options["explicit_content_filter"])
            if "premium_progress_bar" in options:
                kwargs["premium_progress_bar_enabled"] = bool(
                    options["premium_progress_bar"])
            if "icon" in options:
                kwargs["icon"] = self._read_asset(
                    options["icon"], 10_000_000)
            if options.get("clear_icon"):
                kwargs["icon"] = None
            if "banner" in options:
                kwargs["banner"] = self._read_asset(
                    options["banner"], 10_000_000)
            if options.get("clear_banner"):
                kwargs["banner"] = None
            if "splash" in options:
                kwargs["splash"] = self._read_asset(
                    options["splash"], 10_000_000)
            if options.get("clear_splash"):
                kwargs["splash"] = None
            if "discovery_splash" in options:
                kwargs["discovery_splash"] = self._read_asset(
                    options["discovery_splash"], 10_000_000)
            if options.get("clear_discovery_splash"):
                kwargs["discovery_splash"] = None
            if "system_channel_flags" in options:
                kwargs["system_channel_flags"] = (
                    discord.SystemChannelFlags(
                        **{name: True for name in
                           options["system_channel_flags"]}))
            await _unwrap(guild).edit(**kwargs)

        async def create_emoji(self, guild: Any, name: str,
                               path: str,
                               options: dict[str, Any]) -> Any:
            kwargs: dict[str, Any] = {
                "name": name,
                "image": self._read_asset(path, 256_000),
                "reason": self._reason(options)}
            if options.get("roles"):
                kwargs["roles"] = [
                    _unwrap(role) for role in options["roles"]]
            created = await _unwrap(guild).create_custom_emoji(
                **kwargs)
            return _EmojiView(created)

        async def list_emojis(self, guild: Any) -> list[Any]:
            emojis = await _unwrap(guild).fetch_emojis()
            return [_EmojiView(emoji) for emoji in emojis]

        def find_emoji(self, guild: Any, wanted: str) -> Any:
            found = self._find(_unwrap(guild).emojis, wanted)
            return _EmojiView(found) if found is not None else None

        async def edit_emoji(self, emoji: Any,
                             options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "roles" in options:
                kwargs["roles"] = [
                    _unwrap(role) for role in options["roles"]]
            await _unwrap(emoji).edit(**kwargs)

        async def delete_emoji(self, emoji: Any,
                               options: dict[str, Any]) -> None:
            await _unwrap(emoji).delete(
                reason=self._reason(options))

        async def create_sticker(self, guild: Any, name: str,
                                 path: str,
                                 options: dict[str, Any]) -> Any:
            asset_path = (audio_base / path).resolve()
            if not asset_path.is_relative_to(audio_base):
                raise SabaError(
                    "ファイルのパスはBotフォルダ内の相対パスに"
                    "してください。")
            if not asset_path.is_file():
                raise SabaError(
                    f"ファイル {path} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if asset_path.stat().st_size > 512_000:
                raise SabaError(
                    f"ファイル {path} が大きすぎます"
                    "（512000バイトまで）。")
            created = await _unwrap(guild).create_sticker(
                name=name,
                description=options.get("description") or None,
                emoji=str(options.get("emoji", "")),
                file=discord.File(asset_path),
                reason=self._reason(options))
            return _StickerView(created)

        async def list_stickers(self, guild: Any) -> list[Any]:
            stickers = await _unwrap(guild).fetch_stickers()
            return [_StickerView(sticker) for sticker in stickers]

        def find_sticker(self, guild: Any, wanted: str) -> Any:
            found = self._find(_unwrap(guild).stickers, wanted)
            return (_StickerView(found)
                    if found is not None else None)

        async def edit_sticker(self, sticker: Any,
                               options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            for key in ("name", "description", "emoji"):
                if key in options:
                    kwargs[key] = options[key]
            await _unwrap(sticker).edit(**kwargs)

        async def delete_sticker(self, sticker: Any,
                                 options: dict[str, Any]) -> None:
            await _unwrap(sticker).delete(
                reason=self._reason(options))

        async def create_soundboard_sound(
                self, guild: Any, name: str, path: str,
                options: dict[str, Any]) -> Any:
            emoji = options.get("emoji") or None
            if isinstance(emoji, str) and emoji:
                emoji = discord.PartialEmoji.from_str(emoji)
            created = await _unwrap(guild).create_soundboard_sound(
                name=name, sound=self._read_asset(path, 512_000),
                volume=float(options.get("volume", 1)),
                emoji=emoji, reason=self._reason(options))
            return _SoundboardSoundView(created)

        async def list_soundboard_sounds(
                self, guild: Any) -> list[Any]:
            sounds = await _unwrap(guild).fetch_soundboard_sounds()
            return [_SoundboardSoundView(sound) for sound in sounds]

        def find_soundboard_sound(self, guild: Any,
                                  wanted: str) -> Any:
            found = self._find(
                _unwrap(guild).soundboard_sounds, wanted)
            return (_SoundboardSoundView(found)
                    if found is not None else None)

        async def edit_soundboard_sound(
                self, sound: Any,
                options: dict[str, Any]) -> None:
            kwargs: dict[str, Any] = {
                "reason": self._reason(options)}
            if "name" in options:
                kwargs["name"] = options["name"]
            if "volume" in options:
                kwargs["volume"] = float(options["volume"])
            if "emoji" in options:
                emoji = options["emoji"]
                kwargs["emoji"] = (
                    discord.PartialEmoji.from_str(emoji)
                    if isinstance(emoji, str) and emoji else None)
            await _unwrap(sound).edit(**kwargs)

        async def delete_soundboard_sound(
                self, sound: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(sound).delete(
                reason=self._reason(options))

        async def play_soundboard_sound(
                self, channel: Any, sound: Any,
                options: dict[str, Any]) -> None:
            raw_sound = sound
            if isinstance(sound, str):
                guild = self._guild_raw()
                found = None
                if guild is not None:
                    found = self._find(
                        guild.soundboard_sounds, sound)
                if found is None:
                    raise SabaError(
                        f"サウンドボード音声 {sound} が"
                        "見つかりません。")
                raw_sound = found
            else:
                raw_sound = _unwrap(sound)
            await _unwrap(channel).send_sound(raw_sound)

        # 📌 メディア・リアクション・権限（実Discord）
        @property
        def bot_member(self) -> Any:
            guild = self._guild_raw()
            me = getattr(guild, "me", None) if guild else None
            return _MemberView(me) if me is not None else None

        def _resolve_bot_path(self, relative: str, what: str,
                              extensions: Any = None) -> tuple[str, Path]:
            relative = validate_relative_path(
                relative, what, extensions)
            path = (audio_base / relative).resolve()
            if not path.is_relative_to(audio_base):
                raise SabaError(
                    f"{what} のパスはBotフォルダ内の相対パスに"
                    "してください。")
            return relative, path

        def _local_result(self, relative: str, path: Path,
                          options: dict[str, Any]) -> LocalFile:
            result = LocalFile(
                path=relative, size=path.stat().st_size,
                content_type=guess_content_type(relative),
                spoiler=bool(options.get("spoiler")),
                description=str(options.get("description", "") or ""))
            if extension_of(relative) == ".png":
                info = media_image_info(
                    _read_file_or_error(relative, path, "local_file"),
                    result.filename)
                result.width = int(info["width"])
                result.height = int(info["height"])
            return result

        def _write_bot_file(self, relative: str, path: Path,
                            data: bytes, options: dict[str, Any],
                            what: str) -> LocalFile:
            if path.exists() and not options.get("overwrite"):
                raise SabaError(
                    f"{relative} はすでにあります。"
                    "overwrite: true で上書きできます。")
            if len(data) > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    f"{what} が大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            _write_file_or_error(relative, path, data, what)
            return self._local_result(relative, path, options)

        async def _source_bytes(self, source: Any, what: str
                                ) -> tuple[bytes, str]:
            if isinstance(source, LocalFile):
                relative, path = self._resolve_bot_path(
                    source.path, what, SEND_EXTENSIONS)
                if not path.is_file():
                    raise SabaError(
                        f"ファイル {relative} が見つかりません。")
                if path.stat().st_size > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        f"ファイル {relative} が大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                return (_read_file_or_error(relative, path, what),
                        source.filename)
            if isinstance(source, str):
                relative, path = self._resolve_bot_path(source, what)
                if not path.is_file():
                    raise SabaError(
                        f"ファイル {relative} が見つかりません。")
                if path.stat().st_size > MAX_ATTACHMENT_SIZE:
                    raise SabaError(
                        f"ファイル {relative} が大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                return (_read_file_or_error(relative, path, what),
                        path.name)
            raw = _unwrap(source)
            filename = str(getattr(raw, "filename", "") or "")
            if filename and hasattr(raw, "read"):
                if int(getattr(raw, "size", 0) or 0) > (
                        MAX_ATTACHMENT_SIZE):
                    raise SabaError(
                        "添付ファイルが大きすぎます"
                        f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
                return await raw.read(), filename
            raise SabaError(f"{what} の対象が分かりません。")

        def local_file(self, path: str,
                       options: dict[str, Any]) -> LocalFile:
            relative, resolved = self._resolve_bot_path(
                path, "local_file", SEND_EXTENSIONS)
            if not resolved.is_file():
                raise SabaError(
                    f"ファイル {relative} が見つかりません。"
                    "Botフォルダからの相対パスを確認してください。")
            if resolved.stat().st_size > MAX_ATTACHMENT_SIZE:
                raise SabaError(
                    f"ファイル {relative} が大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。")
            return self._local_result(relative, resolved, options)

        async def download_attachment(
                self, source: Any, dest: str,
                options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "download_attachment", SEND_EXTENSIONS)
            extensions = options.get("extensions")
            if extensions:
                allowed = {
                    "." + str(item).lstrip(".").lower()
                    for item in extensions}
                if extension_of(relative) not in allowed:
                    raise SabaError(
                        "保存先の拡張子が extensions に"
                        "入っていません。")
            data, _ = await self._source_bytes(
                source, "download_attachment")
            max_size = int(options.get("max_size")
                           or DEFAULT_DOWNLOAD_SIZE)
            if len(data) > max_size:
                raise SabaError(
                    f"添付ファイルが大きすぎます"
                    f"（{max_size}バイトまで）。")
            return self._write_bot_file(
                relative, path, data, options, "download_attachment")

        async def make_image(self, dest: str,
                             options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "make_image", {".png"})
            # 💡 画像生成は重いので別スレッドで回す
            data = await asyncio.to_thread(
                make_image_bytes,
                int(options.get("width", 800)),
                int(options.get("height", 450)),
                color=str(options.get("color", "#5865F2") or "#5865F2"),
                accent=str(options.get("accent", "") or ""),
                text=str(options.get("text", "") or ""))
            result = self._write_bot_file(
                relative, path, data, options, "make_image")
            result.width = int(options.get("width", 800))
            result.height = int(options.get("height", 450))
            return result

        async def process_image(self, source: Any, dest: str,
                                options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "process_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "process_image")
            max_size = options.get("max_size")
            if max_size is not None and len(data) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            output, width, height = await asyncio.to_thread(
                process_image_bytes, data, filename, path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "process_image")
            result.width = width
            result.height = height
            return result

        async def overlay_image(self, source: Any, overlay: Any,
                                dest: str,
                                options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "overlay_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "overlay_image")
            over, over_name = await self._source_bytes(
                overlay, "overlay_image")
            max_size = options.get("max_size")
            if max_size is not None and max(
                    len(data), len(over)) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            output, width, height = await asyncio.to_thread(
                overlay_image_bytes, data, filename, over, over_name,
                path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "overlay_image")
            result.width = width
            result.height = height
            return result

        async def frame_image(self, source: Any, dest: str,
                              options: dict[str, Any]) -> LocalFile:
            relative, path = self._resolve_bot_path(
                dest, "frame_image", IMAGE_EXTENSIONS)
            data, filename = await self._source_bytes(
                source, "frame_image")
            max_size = options.get("max_size")
            if max_size is not None and len(data) > int(max_size):
                raise SabaError(
                    f"画像が大きすぎます（{int(max_size)}バイトまで）。")
            # 💡 画像生成は重いので別スレッドで回す
            output, width, height = await asyncio.to_thread(
                frame_image_bytes, data, filename, path.name, options)
            result = self._write_bot_file(
                relative, path, output, options, "frame_image")
            result.width = width
            result.height = height
            return result

        async def image_info(self, source: Any,
                             options: dict[str, Any]) -> dict[str, Any]:
            data, filename = await self._source_bytes(
                source, "image_info")
            return media_image_info(data, filename)

        async def transcribe_file(self, source: Any,
                                  options: dict[str, Any]) -> Transcript:
            if isinstance(source, str):
                relative, path = self._resolve_bot_path(
                    source, "transcribe_file", AUDIO_FILE_EXTENSIONS)
            elif isinstance(source, LocalFile):
                relative, path = self._resolve_bot_path(
                    source.path, "transcribe_file",
                    AUDIO_FILE_EXTENSIONS)
            else:
                # 💡 添付は一時的に保存せず、Botフォルダへ置いてから
                filename = str(getattr(source, "filename", "") or "")
                if extension_of(filename) not in AUDIO_FILE_EXTENSIONS:
                    raise SabaError(
                        "transcribe_file できるのは音声ファイルだけです"
                        "（mp3、wav、ogg、opus、m4a、flac、webm）。")
                data, _ = await self._source_bytes(
                    source, "transcribe_file")
                relative = f"recordings/transcribe-{filename}"
                relative, path = self._resolve_bot_path(
                    relative, "transcribe_file", AUDIO_FILE_EXTENSIONS)
                _write_file_or_error(
                    relative, path, data, "transcribe_file")
                try:
                    return await asyncio.to_thread(
                        SpeechToText.from_env().transcribe, path,
                        str(options.get("language", "") or ""),
                        str(options.get("prompt", "") or ""))
                finally:
                    path.unlink(missing_ok=True)
            if not path.is_file():
                raise SabaError(
                    f"ファイル {relative} が見つかりません。")
            return await asyncio.to_thread(
                SpeechToText.from_env().transcribe, path,
                str(options.get("language", "") or ""),
                str(options.get("prompt", "") or ""))

        async def delete_recording(self, source: Any,
                                   options: dict[str, Any]) -> bool:
            # 💡 recordings/ 配下の音声だけを消せる（保持した録音の後始末用）
            raw = (source if isinstance(source, str)
                   else str(getattr(source, "path", "") or ""))
            relative, path = self._resolve_bot_path(
                raw, "delete_recording", AUDIO_FILE_EXTENSIONS)
            if not relative.startswith("recordings/"):
                raise SabaError(
                    "delete_recording できるのは recordings/ 配下の"
                    "録音だけです。")
            try:
                existed = path.is_file()
                path.unlink(missing_ok=True)
            except OSError:
                raise SabaError(
                    "録音ファイルを削除できませんでした。") from None
            if not isinstance(source, str):
                source.deleted = True
                source.size = 0
            return existed

        def resolve_emoji(self, guild: Any, text: str) -> str:
            if text.startswith("<"):
                return text
            name = text.strip(":")
            raw_guild = _unwrap(guild)
            for emoji in getattr(raw_guild, "emojis", []) or []:
                if name in {str(getattr(emoji, "id", "")),
                            str(getattr(emoji, "name", ""))}:
                    return str(emoji)
            if text.startswith(":") and text.endswith(":"):
                raise SabaError(
                    f"カスタム絵文字 {name} が見つかりません。"
                    "list_emojis で確認してください。")
            return text

        def resolve_sticker(self, guild: Any, value: Any) -> Any:
            if not isinstance(value, str):
                return value
            raw_guild = _unwrap(guild)
            for sticker in getattr(raw_guild, "stickers", []) or []:
                if value in {str(getattr(sticker, "id", "")),
                             str(getattr(sticker, "name", ""))}:
                    return _StickerView(sticker)
            raise SabaError(
                f"ステッカー {value} が見つかりません。"
                "list_stickers で確認してください。")

        async def send_sticker(self, channel: Any, sticker: Any,
                               options: dict[str, Any]) -> None:
            await _unwrap(channel).send(
                stickers=[_unwrap(sticker)],
                allowed_mentions=discord.AllowedMentions.none())

        async def remove_user_reaction(
                self, message: Any, emoji: str, member: Any,
                options: dict[str, Any]) -> None:
            await _unwrap(message).remove_reaction(
                emoji, _unwrap(member))

        async def clear_reaction(self, message: Any, emoji: str,
                                 options: dict[str, Any]) -> None:
            await _unwrap(message).clear_reaction(emoji)

        async def reaction_users(self, message: Any, emoji: str,
                                 limit: int) -> list[Any]:
            raw_message = _unwrap(message)
            for reaction in getattr(raw_message, "reactions", []) or []:
                if str(getattr(reaction, "emoji", "")) != emoji:
                    continue
                users: list[Any] = []
                async for user in reaction.users(limit=limit):
                    users.append(_MemberView(user))
                return users
            return []

        async def mute_member(self, member: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                mute=True, reason=self._reason(options))

        async def unmute_member(self, member: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                mute=False, reason=self._reason(options))

        async def deafen_member(self, member: Any,
                                options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                deafen=True, reason=self._reason(options))

        async def undeafen_member(self, member: Any,
                                  options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                deafen=False, reason=self._reason(options))

        async def move_member(self, member: Any, channel: Any,
                              options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                voice_channel=(_unwrap(channel)
                               if channel is not None else None),
                reason=self._reason(options))

        async def disconnect_member(self, member: Any,
                                    options: dict[str, Any]) -> None:
            await _unwrap(member).edit(
                voice_channel=None, reason=self._reason(options))

        def channel_overwrites(self, channel: Any
                               ) -> list[dict[str, Any]]:
            view = channel if hasattr(channel, "overwrites") else (
                _ChannelView(_unwrap(channel)))
            return list(view.overwrites)

        async def edit_channel_overwrite(
                self, channel: Any, target: Any,
                options: dict[str, Any]) -> None:
            raw_channel = _unwrap(channel)
            raw_target = _unwrap(target)
            current = raw_channel.overwrites.get(raw_target)
            overwrite = (discord.PermissionOverwrite.from_pair(
                *current.pair()) if current is not None
                else discord.PermissionOverwrite())
            for name in options.get("allow", []):
                setattr(overwrite, name, True)
            for name in options.get("deny", []):
                setattr(overwrite, name, False)
            for name in options.get("neutral", []):
                setattr(overwrite, name, None)
            await raw_channel.set_permissions(
                raw_target, overwrite=overwrite,
                reason=self._reason(options))

        async def sync_channel_permissions(
                self, channel: Any, options: dict[str, Any]) -> None:
            raw_channel = _unwrap(channel)
            if getattr(raw_channel, "category", None) is None:
                raise SabaError(
                    "カテゴリに属していないチャンネルは"
                    "同期できません。")
            await raw_channel.edit(
                sync_permissions=True, reason=self._reason(options))

        async def _lock_like(self, channel: Any,
                             options: dict[str, Any],
                             lock: bool) -> None:
            raw_channel = _unwrap(channel)
            guild = getattr(raw_channel, "guild", None)
            everyone = getattr(guild, "default_role", None)
            if everyone is None:
                raise SabaError("サーバーが分かりません。")
            channel_type = str(
                getattr(getattr(raw_channel, "type", None), "name", "")
                or "")
            permission = ("connect" if channel_type in {
                "voice", "stage_voice"} else "send_messages")
            await self.edit_channel_overwrite(
                channel,
                _RoleView(everyone),
                {"allow": [],
                 "deny": [permission] if lock else [],
                 "neutral": [] if lock else [permission],
                 "reason": options.get("reason", "")})

        async def lock_channel(self, channel: Any,
                               options: dict[str, Any]) -> None:
            await self._lock_like(channel, options, True)

        async def unlock_channel(self, channel: Any,
                                 options: dict[str, Any]) -> None:
            await self._lock_like(channel, options, False)

        def permission_names_for(self, member: Any,
                                 channel: Any = None) -> list[str]:
            raw_member = _unwrap(member)
            if channel is not None:
                raw_channel = _unwrap(channel)
                permissions_for = getattr(
                    raw_channel, "permissions_for", None)
                if callable(permissions_for):
                    return _permission_names(
                        permissions_for(raw_member))
            guild_permissions = getattr(
                raw_member, "guild_permissions", None)
            if guild_permissions is not None:
                return _permission_names(guild_permissions)
            return _permission_names(raw_member)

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

        async def start_recording(self, guild: Any,
                                  options: dict[str, Any]) -> None:
            await voice_manager.start_recording(guild, options)

        async def stop_recording(self, guild: Any,
                                 options: dict[str, Any]) -> Any:
            return await voice_manager.stop_recording(guild, options)

        @staticmethod
        def _find(items: Any, wanted: str) -> Any:
            for item in items or []:
                names = {
                    str(getattr(item, "id", "") or ""),
                    str(getattr(item, "name", "") or ""),
                    str(getattr(item, "display_name", "") or ""),
                    str(getattr(item, "nick", "") or ""),
                }
                if wanted in names:
                    return item
            return None

        def find_channel(self, guild: Any, name: str) -> Any:
            found = self._find(_unwrap(guild).channels, name)
            return _ChannelView(found) if found is not None else None

        def find_role(self, guild: Any, name: str) -> Any:
            found = self._find(_unwrap(guild).roles, name)
            return _RoleView(found) if found is not None else None

        def find_member(self, guild: Any, member_id: str) -> Any:
            found = self._find(_unwrap(guild).members, member_id)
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
            if payload.get("reference") is not None:
                sent = await self.message.channel.send(
                    **_view_kwargs(view), **await payload_kwargs(payload, reference=True))
            else:
                allowed = payload.get("allowed_mentions") or {}
                sent = await self.message.reply(
                    **_view_kwargs(view), mention_author=bool(
                        allowed.get("replied_user")),
                    **await payload_kwargs(payload))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload, self.message.author.id)
            sent = await _unwrap(channel).send(
                **_view_kwargs(view), **await payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def defer(self, ephemeral: bool = False,
                        thinking: bool = False) -> None:
            raise SabaError(
                "defer はコマンドや部品の応答でだけ使えます。")

        async def followup(self, payload: Any,
                           ephemeral: bool = False) -> None:
            raise SabaError(
                "followup はコマンドや部品の応答でだけ使えます。")

        async def show_modal(self, modal: dict[str, Any]) -> None:
            print("モーダルはコマンドかボタンから開いてください。")

        def log(self, text: str, level: str = "info") -> None:
            log_message(level, text)

    class InteractionAdapter(ModerationMixin):
        # 💡 応答期限（3秒）対策: 処理が長引いたら自動で defer し、
        # それでも期限切れになったらチャンネル送信へ倒す
        # （2026-12-23実機で /ranking の応答が期限切れになった）
        AUTO_DEFER_SECONDS = 2.0

        def __init__(self, interaction: Any, view: Any = None) -> None:
            self.interaction = interaction
            self.view = view
            self._response_lock = asyncio.Lock()
            self._responding = False
            self._auto_deferred = False
            self._auto_defer_task: Any = None

        def _guild_raw(self) -> Any:
            return getattr(self.interaction, "guild", None)

        def start_auto_defer(self) -> None:
            if self._auto_defer_task is None:
                self._auto_defer_task = asyncio.ensure_future(
                    self._auto_defer())

        def stop_auto_defer(self) -> None:
            task = self._auto_defer_task
            self._auto_defer_task = None
            if task is not None and not task.done():
                task.cancel()

        async def _auto_defer(self) -> None:
            try:
                await asyncio.sleep(self.AUTO_DEFER_SECONDS)
                async with self._response_lock:
                    if (self._responding
                            or self.interaction.response.is_done()):
                        return
                    self._responding = True
                    try:
                        await self.interaction.response.defer(
                            thinking=True)
                        self._auto_deferred = True
                    finally:
                        self._responding = False
            except asyncio.CancelledError:
                raise
            except Exception:
                # 💡 自動defer失敗時は通常の応答経路に任せる
                pass

        async def _fallback_send(self, payload: dict[str, Any],
                                 view: Any, ephemeral: bool) -> Any:
            """期限切れ時に通常メッセージとして届ける。"""
            kwargs = await payload_kwargs(payload)
            if ephemeral:
                # 💡 本人だけに見せる意図を保つためDMへ送る
                return await self.interaction.user.send(
                    **_view_kwargs(view), **kwargs)
            channel = getattr(self.interaction, "channel", None)
            if channel is None:
                raise SabaError(
                    "応答の期限が切れ、送信先も分かりませんでした。")
            return await channel.send(
                **_view_kwargs(view), **kwargs)

        async def _cleanup_auto_defer(self) -> None:
            if not self._auto_deferred:
                return
            self._auto_deferred = False
            try:
                await self.interaction.delete_original_response()
            except Exception:
                pass

        async def defer(self, ephemeral: bool = False,
                        thinking: bool = False) -> None:
            async with self._response_lock:
                if self._auto_deferred:
                    # 💡 自動defer済みなら明示deferは成功扱いにする
                    return
                if self.interaction.response.is_done():
                    raise SabaError(
                        "defer は最初の応答として1回だけ使えます。")
                self._responding = True
                try:
                    await self.interaction.response.defer(
                        ephemeral=ephemeral, thinking=thinking)
                finally:
                    self._responding = False

        async def followup(self, payload: Any,
                           ephemeral: bool = False) -> None:
            if not self.interaction.response.is_done():
                raise SabaError(
                    "followup の前に defer か reply が必要です。")
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            if payload.get("reference") is not None:
                raise SabaError(
                    "followup に reply_to は使えません。"
                    "send で送ってください。")
            view = make_view(payload, self.interaction.user.id)
            try:
                sent = await self.interaction.followup.send(
                    ephemeral=ephemeral, **_view_kwargs(view), wait=True,
                    **await payload_kwargs(payload))
            except Exception as exc:
                if not _is_unknown_interaction(exc):
                    raise
                sent = await self._fallback_send(payload, view, ephemeral)
            await self._cleanup_auto_defer()
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def reply(self, payload: Any, ephemeral: bool = False) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            if payload.get("reference") is not None:
                raise SabaError(
                    "コマンドや部品の reply に reply_to は使えません。"
                    "send で送ってください。")
            view = make_view(payload, self.interaction.user.id)
            async with self._response_lock:
                self._responding = True
                try:
                    if self.interaction.response.is_done():
                        sent = await self.interaction.followup.send(
                            ephemeral=ephemeral, **_view_kwargs(view),
                            wait=True, **await payload_kwargs(payload))
                    else:
                        response = await (
                            self.interaction.response.send_message(
                                ephemeral=ephemeral,
                                **_view_kwargs(view),
                                **await payload_kwargs(payload)))
                        try:
                            sent = await (
                                self.interaction.original_response())
                        except Exception:
                            # 💡 送信自体は済んでいるため、IDだけの
                            # 表示で続行する
                            sent = SimpleNamespace(
                                id=getattr(response, "message_id", 0),
                                author=getattr(client, "user", None)
                                or self.interaction.user,
                                channel=self.interaction.channel,
                                guild=getattr(
                                    self.interaction, "guild", None),
                                content=payload.get("content", ""))
                except Exception as exc:
                    if not _is_unknown_interaction(exc):
                        raise
                    sent = await self._fallback_send(
                        payload, view, ephemeral)
                finally:
                    self._responding = False
            await self._cleanup_auto_defer()
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = make_view(payload, self.interaction.user.id)
            sent = await _unwrap(channel).send(
                **_view_kwargs(view), **await payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def update(self, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [],
                           "components": []}
            view = make_view(payload, self.interaction.user.id)
            kwargs = await edit_kwargs(payload)
            async with self._response_lock:
                self._responding = True
                try:
                    if self.interaction.response.is_done():
                        message = getattr(
                            self.interaction, "message", None)
                        if message is not None:
                            await message.edit(view=view, **kwargs)
                    else:
                        await self.interaction.response.edit_message(
                            view=view, **kwargs)
                finally:
                    self._responding = False
            # 💡 自動deferの「考え中」を孤児にしない
            await self._cleanup_auto_defer()
            if view is not None:
                view.message = getattr(self.interaction, "message", None)

        async def show_modal(self, modal: dict[str, Any]) -> None:
            async with self._response_lock:
                if self.interaction.response.is_done():
                    raise SabaError(
                        "モーダルは最初の応答として開いてください。"
                        "defer や reply の後には開けません。")
                self._responding = True
                try:
                    await self.interaction.response.send_modal(
                        build_modal(modal))
                finally:
                    self._responding = False

        async def disable_components(self) -> None:
            if self.view is None:
                return
            disable = getattr(self.view, "_disable_all", None)
            if disable is not None:
                disable()
            else:
                for item in self.view.children:
                    item.disabled = True
            message = getattr(self.interaction, "message", None)
            if message is not None:
                await message.edit(view=self.view)

        def log(self, text: str, level: str = "info") -> None:
            log_message(level, text)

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
                if payload.get("reference") is not None:
                    sent = await self.message.channel.send(
                        **_view_kwargs(view),
                        **await payload_kwargs(payload, reference=True))
                else:
                    sent = await self.message.reply(
                        **_view_kwargs(view), **await payload_kwargs(payload))
                if view is not None:
                    view.message = sent
                payload["message"] = _MessageView(sent)
                return payload["message"]
            print(payload.get("content", "") if isinstance(payload, dict)
                  else payload)

        async def send(self, channel: Any, payload: Any) -> None:
            if isinstance(payload, str):
                payload = {"content": payload, "embeds": [], "components": []}
            view = make_view(payload)
            sent = await _unwrap(channel).send(
                **_view_kwargs(view), **await payload_kwargs(payload, reference=True))
            if view is not None:
                view.message = sent
            payload["message"] = _MessageView(sent)
            return payload["message"]

        async def defer(self, ephemeral: bool = False,
                        thinking: bool = False) -> None:
            raise SabaError(
                "defer はコマンドや部品の応答でだけ使えます。")

        async def followup(self, payload: Any,
                           ephemeral: bool = False) -> None:
            raise SabaError(
                "followup はコマンドや部品の応答でだけ使えます。")

        def log(self, text: str, level: str = "info") -> None:
            log_message(level, text)

    # 📌 イベント
    _persistent_registered = False

    async def register_persistent() -> None:
        nonlocal _persistent_registered
        if _persistent_registered:
            return
        _persistent_registered = True
        # 💡 try/catch・for/while・ページ内など、どこに書かれた
        # 💡 永続部品も漏らさないようプログラム全体を再帰的に走査する
        components: list[dict[str, Any]] = []
        layout_payloads: list[dict[str, Any]] = []
        seen: set[str] = set()
        visited: set[int] = set()
        payload_decls: list[Any] = []
        stack: list[Any] = [program]
        while stack:
            node = stack.pop()
            if isinstance(node, (list, tuple)):
                stack.extend(node)
                continue
            if isinstance(node, dict):
                stack.extend(node.values())
                continue
            if id(node) in visited:
                continue
            if hasattr(node, "_fields"):
                visited.add(id(node))
                if isinstance(node, ast.PayloadDecl):
                    payload_decls.append(node)
                stack.extend(
                    getattr(node, name) for name in node._fields)
                continue
            if not hasattr(node, "__dict__"):
                continue
            visited.add(id(node))
            stack.extend(vars(node).values())
        # 💡 永続部品は固定ラベルだけなので、文脈なしで組み立てられる
        helper = Runtime(program, LogAdapter(), {}, "ready")
        for payload_decl in payload_decls:
            if getattr(payload_decl, "layout", None) is not None:
                layout = payload_decl.layout
                layout_stack = list(layout.items)
                has_persistent = False
                while layout_stack:
                    item = layout_stack.pop()
                    layout_stack.extend(item.children)
                    accessory = getattr(item, "accessory", None)
                    if accessory is not None and hasattr(
                            accessory, "persistent"):
                        has_persistent = has_persistent or bool(
                            accessory.persistent)
                    elif accessory is not None:
                        layout_stack.append(accessory)
                    has_persistent = has_persistent or any(
                        b.persistent for b in item.buttons) or any(
                        sel.persistent for sel in item.selects)
                if has_persistent:
                    payload = await helper._payload(
                        payload_decl, None, payload_decl.line)
                    key = ",".join(sorted(
                        c["id"] for c in payload["components"]))
                    if key not in seen:
                        seen.add(key)
                        layout_payloads.append(payload)
            else:
                for button in payload_decl.buttons:
                    if button.persistent and button.id not in seen:
                        seen.add(button.id)
                        components.append(await helper._button(button))
                for select in payload_decl.selects:
                    if select.persistent and select.id not in seen:
                        seen.add(select.id)
                        components.append(await helper._select(select))
        # 💡 容量（5行）を超える分は複数のViewへ分けて登録する
        for group in split_persistent_components(components):
            try:
                client.add_view(SabaView({
                    "content": "", "embeds": [], "components": group,
                    "timeout": None, "owner_only": False, "pages": []}))
            except Exception as exc:
                log_message(
                    "error",
                    "永続部品の一部を登録できませんでした"
                    f"（{type(exc).__name__}）。")
        for payload in layout_payloads:
            try:
                client.add_view(SabaLayoutView(payload))
            except Exception as exc:
                log_message(
                    "error",
                    "永続レイアウトの一部を登録できませんでした"
                    f"（{type(exc).__name__}）。")

    # 📌 定時実行
    _schedules_started = False
    _schedule_tasks: list[asyncio.Task] = []
    _reminder_task: asyncio.Task | None = None
    _watch_task: asyncio.Task | None = None

    async def run_schedule_once(decl: ast.ScheduleDecl) -> None:
        if decl.per_guild:
            guilds = list(client.guilds)
            if not guilds:
                log_message(
                    "warn",
                    f"schedule {decl.name}: 参加中のサーバーが"
                    "ありません。")
                return
            for guild in guilds:
                if not _bot_has_permissions(
                        guild,
                        decl.permissions + decl.bot_permissions):
                    log_message(
                        "warn",
                        f"schedule {decl.name}: Botに必要な権限が"
                        "ありません。")
                    continue
                runtime = Runtime(
                    program, LogAdapter(guild=guild),
                    {"guild": _GuildView(guild), "bot": bot_info},
                    "schedule", store=store_backend,
                    shared_store=shared_store_backend)
                try:
                    await runtime.run_body(decl.body)
                except SabaError as exc:
                    await report_error(f"schedule {decl.name}", exc)
        else:
            runtime = Runtime(
                program, LogAdapter(), {"bot": bot_info},
                "schedule_global", store=store_backend,
                shared_store=shared_store_backend)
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

    def start_schedules(restart: bool = False) -> None:
        nonlocal _schedules_started
        if _schedules_started and not restart:
            return
        for task in _schedule_tasks:
            task.cancel()
        _schedule_tasks.clear()
        _schedules_started = True
        for decl in program.schedules:
            _schedule_tasks.append(
                asyncio.create_task(schedule_loop(decl)))

    # 📌 リマインダー（遅延実行）
    async def run_reminder_once(record: dict[str, Any]) -> None:
        decl = next((d for d in program.reminders
                     if d.name == record["name"]), None)
        if decl is None:
            log_message(
                "warn",
                f"reminder {record['name']} が宣言されていない"
                "ため実行しませんでした。")
            return
        guild = None
        if record.get("guild_id"):
            guild = client.get_guild(int(record["guild_id"]))
            if guild is None:
                try:
                    guild = await client.fetch_guild(
                        int(record["guild_id"]))
                except Exception:
                    guild = None
        channel = None
        if record.get("channel_id"):
            channel = client.get_channel(int(record["channel_id"]))
            if channel is None:
                try:
                    channel = await client.fetch_channel(
                        int(record["channel_id"]))
                except Exception:
                    channel = None
        if record.get("channel_id") and channel is None:
            log_message(
                "warn",
                f"reminder {decl.name}: 送信先チャンネルが"
                "見つからないため実行しませんでした。")
            return
        member = None
        if guild is not None and record.get("member_id"):
            member = guild.get_member(int(record["member_id"]))
            if member is None:
                try:
                    member = await guild.fetch_member(
                        int(record["member_id"]))
                except Exception:
                    member = None
        if guild is not None and not _bot_has_permissions(
                guild, decl.permissions + decl.bot_permissions):
            log_message(
                "warn",
                f"reminder {decl.name}: Botに必要な権限が"
                "ありません。")
            return
        context: dict[str, Any] = {"bot": bot_info}
        if guild is not None:
            context["guild"] = _GuildView(guild)
        if channel is not None:
            context["channel"] = _ChannelView(channel)
        if member is not None:
            member_view = _MemberView(member)
            context["member"] = member_view
            context["author"] = member_view
        for _key, _value in (record.get("payload") or {}).items():
            if _key not in ("bot", "guild", "channel", "member",
                            "author", "voice"):
                context[_key] = _value
        runtime = Runtime(
            program, LogAdapter(guild=guild), context, "reminder",
            store=store_backend,
            shared_store=shared_store_backend)
        try:
            await runtime.run_body(decl.body)
        except SabaError as exc:
            await report_error(f"reminder {decl.name}", exc)

    async def reminder_loop() -> None:
        # 💡 期限切れは起動直後に1回だけ実行し、以後は近い順に待つ
        while True:
            try:
                now = datetime.now(timezone.utc).timestamp()
                claimed = store_backend.claim_due_reminders(now)
                for record in claimed:
                    await run_reminder_once(record)
                pending = store_backend.list_reminders(limit=1)
                if pending:
                    delay = max(
                        float(pending[0]["due_at"]) - now, 0.1)
                    await asyncio.sleep(min(delay, 30.0))
                else:
                    await asyncio.sleep(5.0)
            except asyncio.CancelledError:
                raise
            except Exception as exc:
                await report_error("reminder", exc)
                await asyncio.sleep(5.0)

    def start_reminders(restart: bool = False) -> None:
        nonlocal _reminder_task
        if _reminder_task is not None and not restart:
            return
        if _reminder_task is not None:
            _reminder_task.cancel()
        _reminder_task = asyncio.create_task(reminder_loop())

    # 📌 ホットリロード（--watch）
    async def adopt_reloaded(candidate: ast.Program) -> None:
        nonlocal program, bot_decl, store_backend, cooldowns
        nonlocal shared_store_backend
        nonlocal _persistent_registered
        assert candidate.bot is not None
        # 💡 保存先の用意と定義検査が通るまでは旧版で動き続ける
        if needs_private_store(candidate) and isinstance(
                store_backend, MemoryStore):
            store_backend = SqliteStore(resolved_store_path)
        if has_shared_store(candidate):
            if shared_store_backend is None:
                if not resolved_shared_store_path:
                    raise SabaError(
                        "共有store（shared の項目・共有履歴・"
                        "env override）の保存先が指定されていません。"
                        "--shared-store か"
                        f"環境変数 {SHARED_STORE_ENV} で指定して"
                        "ください。")
                shared_store_backend = SqliteStore(
                    resolved_shared_store_path)
            shared_store_backend.register_shared_schema(
                candidate.stores, candidate.filename,
                histories=candidate.histories)
        program = candidate
        bot_decl = candidate.bot
        resolve_commands(program)
        cooldowns = CooldownTracker()
        bot_info.name = bot_decl.name
        bot_info.timezone = bot_decl.timezone_name
        # 💡 コマンドを登録し直して同期する
        client.tree.clear_commands(guild=None)
        for guild_id in sync_plan(program)["guilds"]:
            client.tree.clear_commands(
                guild=discord.Object(id=int(guild_id)))
        register_commands()
        await sync_commands()
        _persistent_registered = False
        await register_persistent()
        start_schedules(restart=True)
        start_reminders(restart=True)
        try:
            await apply_declared_presence()
        except Exception as exc:
            await report_error("presence", exc)
        log_message(
            "info",
            "ソースの変更を読み直しました"
            f"（{len(program.source_files)} ファイル）。")

    async def watch_loop() -> None:
        entry = program.entry_file or program.filename
        if not entry:
            log_message(
                "warn",
                "--watch はファイルから読み込んだ場合だけ"
                "使えます。")
            return
        reloader = ProgramReloader(entry)
        reloader.program = program
        reloader._stamps = ProgramReloader._current_stamps(program)
        log_message("info", "ホットリロードの監視を始めました。")
        while True:
            await asyncio.sleep(1.0)
            try:
                candidate = await asyncio.to_thread(
                    reloader.check_changed)
            except SabaError as exc:
                # 💡 壊れた版は採用せず、前の版で動き続ける
                await report_error("hot reload", exc)
                reloader.mark_seen()
                continue
            except Exception as exc:
                await report_error("hot reload", exc)
                reloader.mark_seen()
                continue
            if candidate is not None:
                try:
                    await adopt_reloaded(candidate)
                except Exception as exc:
                    await report_error("hot reload", exc)

    def start_watch() -> None:
        nonlocal _watch_task
        if not watch or _watch_task is not None:
            return
        _watch_task = asyncio.create_task(watch_loop())

    async def _dispatch_playback_end(guild: Any,
                                     track: dict[str, Any]) -> None:
        await dispatch_event(
            "playback_end",
            {"guild": _GuildView(guild),
             "track": SimpleNamespace(title=track["title"],
                                      kind=track["kind"])},
            LogAdapter(guild=guild), guild)

    voice_manager.on_track_end = _dispatch_playback_end

    async def _dispatch_recording_end(
            guild: Any, recording: Recording,
            transcript: Transcript | None) -> None:
        guild_view = _GuildView(guild)
        await dispatch_event(
            "recording_end",
            {"guild": guild_view, "recording": recording,
             "channel": recording.channel},
            LogAdapter(guild=guild), guild)
        if transcript is not None:
            await dispatch_event(
                "transcription",
                {"guild": guild_view, "transcript": transcript,
                 "channel": recording.channel},
                LogAdapter(guild=guild), guild)

    voice_manager.on_recording_end = _dispatch_recording_end

    async def apply_declared_presence() -> None:
        if bot_decl.presence_status:
            await LogAdapter().set_presence(
                bot_decl.presence_status, bot_decl.presence_activity,
                bot_decl.presence_text, bot_decl.presence_url)

    @client.event
    async def on_ready() -> None:
        nonlocal _ready_count, _reconnect_count
        _ready_count += 1
        if client.user is not None:
            bot_info.id = str(client.user.id)
            bot_info.avatar_url = _asset_url(
                getattr(client.user, "display_avatar", None))
        if _ready_count > 1:
            guidance = reconnect_guidance(_ready_count - 1)
            log_message("warn", guidance)
            await notify_text(f"reconnect:{_ready_count}",
                              f"ℹ️ {guidance}")
        await register_persistent()
        start_schedules()
        start_reminders()
        start_watch()
        try:
            await apply_declared_presence()
        except Exception as exc:
            await report_error("presence", exc)
        for handler in program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                program, LogAdapter(), {"bot": bot_info}, "ready",
                store=store_backend,
            shared_store=shared_store_backend)
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                await report_error("on ready", exc)
        if _ready_count > 1:
            _reconnect_count += 1
            await dispatch_event(
                "reconnect",
                {"bot": bot_info,
                 "reconnect_count": _reconnect_count},
                LogAdapter())

    @client.event
    async def on_disconnect() -> None:
        nonlocal _disconnect_count
        _disconnect_count += 1
        log_message("warn", disconnect_guidance())
        await dispatch_event(
            "disconnect",
            {"bot": bot_info, "disconnect_count": _disconnect_count},
            LogAdapter())

    @client.event
    async def on_resumed() -> None:
        nonlocal _reconnect_count
        _reconnect_count += 1
        log_message("info", "Discordとの接続が再開しました。")
        await dispatch_event(
            "reconnect",
            {"bot": bot_info, "reconnect_count": _reconnect_count},
            LogAdapter())

    # 📌 プレフィックスコマンド（実Discord）
    async def dispatch_prefix(message: Any) -> bool:
        """一致したら実行して True。一致しなければ False。"""
        matched: tuple[ast.Command, str, str] | None = None
        for command in program.prefix_commands:
            prefix = command.prefix or bot_decl.prefix
            if not prefix or not message.content.startswith(prefix):
                continue
            rest = message.content[len(prefix):]
            head, _, tail = rest.partition(" ")
            names = [command.name, *command.aliases]
            if head.strip().lower() in {n.lower() for n in names}:
                if matched is None or len(prefix) > len(matched[1]):
                    matched = (command, prefix, tail.strip())
        if matched is None:
            return False
        command, prefix, arg_text = matched
        usage = usage_text(command, prefix)
        adapter = MessageAdapter(message)

        async def notice(text: str) -> bool:
            await adapter.reply(
                {"content": f"{text}\n使い方: {usage}"[:1900],
                 "embeds": [], "components": []})
            return True

        guild = getattr(message, "guild", None)
        context_name = "guild" if guild is not None else "bot_dm"
        notice_text = context_notice(
            command, context=context_name, install="guild",
            guild_id=str(guild.id) if guild is not None else "")
        if notice_text is not None:
            return await notice(notice_text)
        channel_text = channel_notice(
            command, program, os.environ,
            str(getattr(message.channel, "id", "") or ""),
            shared_store=shared_store_backend)
        if channel_text is not None:
            return await notice(channel_text)
        if command.permissions:
            if guild is None:
                return await notice("このコマンドを使う権限がありません。")
            actor_perms = getattr(message.author, "guild_permissions", None)
            if actor_perms is not None and not (
                    getattr(actor_perms, "administrator", False)
                    or all(bool(getattr(actor_perms, name, False))
                           for name in command.permissions)):
                return await notice("このコマンドを使う権限がありません。")
        if command.bot_owner_only and not is_bot_owner_id(
                program, message.author.id, os.environ):
            return await notice(BOT_OWNER_NOTICE)
        if guild is not None and not _bot_has_permissions(
                guild, command.permissions + command.bot_permissions):
            return await notice(BOT_PERMISSION_NOTICE)
        tokens = split_prefix_args(arg_text) if arg_text else []
        if tokens is None:
            return await notice("引数の引用符が閉じていません。")
        values: dict[str, Any] = {}
        attachments = list(getattr(message, "attachments", []) or [])
        index = 0
        for position, option in enumerate(command.options):
            last = position == len(command.options) - 1
            if option.type_name == "attachment":
                if attachments:
                    values[option.name] = _AttachmentView(
                        attachments.pop(0))
                elif option.required:
                    return await notice(
                        f"オプション {option.name} にはファイルの"
                        "添付が必要です。")
                continue
            if index >= len(tokens):
                if option.required:
                    return await notice(
                        f"オプション {option.name} が必要です。")
                continue
            if option.type_name == "string" and last:
                values[option.name] = " ".join(tokens[index:])
                index = len(tokens)
                continue
            token = tokens[index]
            index += 1
            converted = convert_prefix_value(option, token, guild)
            if converted is None:
                return await notice(
                    f"オプション {option.name} の値が正しくありません。")
            values[option.name] = converted
        if index < len(tokens):
            return await notice("引数が多すぎます。")
        # 💡 選択肢・長さ・添付制限の確認
        for option in command.options:
            if option.name not in values:
                if option.has_default:
                    values[option.name] = option.default
                else:
                    values[option.name] = None
                continue
            problem = option_problem(option, values[option.name])
            if problem is not None:
                return await notice(problem)
        remaining = cooldowns.check(
            command, user_id=str(message.author.id),
            guild_id=str(guild.id) if guild is not None else "",
            channel_id=str(message.channel.id), now=time.monotonic())
        if remaining > 0:
            return await notice(cooldown_notice(remaining))
        view = _MessageView(message)
        context: dict[str, Any] = {
            "message": view, "author": view.author,
            "member": view.author, "channel": view.channel,
            "guild": view.guild, "bot": bot_info,
        }
        context.update(values)
        runtime = Runtime(program, adapter, context, "prefix_command",
                          store=store_backend,
            shared_store=shared_store_backend)
        try:
            await runtime.run_body(command.body)
        except Exception as exc:  # 💡 利用者には詳細を出さない
            await report_error(f"prefix_command {command.name}", exc)
            await adapter.reply(
                {"content": "エラーが発生しました。", "embeds": [],
                 "components": []})
        return True

    def convert_prefix_value(option: ast.Option, token: str,
                             guild: Any) -> Any:
        kind = option.type_name
        if kind == "string":
            return token
        if kind == "number":
            try:
                value = float(token)
            except ValueError:
                return None
            return int(value) if value.is_integer() else value
        if kind == "integer":
            try:
                return int(token)
            except ValueError:
                return None
        if kind == "boolean":
            lowered = token.lower()
            if lowered in {"true", "yes", "on", "1", "はい"}:
                return True
            if lowered in {"false", "no", "off", "0", "いいえ"}:
                return False
            return None
        member_match = re.fullmatch(r"<@!?([0-9]+)>", token)
        role_match = re.fullmatch(r"<@&([0-9]+)>", token)
        channel_match = re.fullmatch(r"<#([0-9]+)>", token)

        def find_member() -> Any:
            if guild is None:
                return None
            if member_match:
                return guild.get_member(int(member_match.group(1)))
            return next((m for m in guild.members
                         if token in {m.name, m.display_name}), None)

        def find_role() -> Any:
            if guild is None:
                return None
            if role_match:
                return guild.get_role(int(role_match.group(1)))
            return next((r for r in guild.roles if r.name == token), None)

        if kind in {"member", "user"}:
            found = find_member()
            return _MemberView(found) if found is not None else None
        if kind == "role":
            found = find_role()
            return _RoleView(found) if found is not None else None
        if kind in {"channel", "text_channel", "voice_channel"}:
            if guild is None:
                return None
            if channel_match:
                found = guild.get_channel(int(channel_match.group(1)))
            else:
                found = next((c for c in guild.channels
                              if getattr(c, "name", "") == token), None)
            if found is None:
                return None
            view = _ChannelView(found)
            if kind == "voice_channel" and not view.voice:
                return None
            if kind == "text_channel" and view.type not in {
                    "text", "news"}:
                return None
            return view
        if kind == "mentionable":
            if role_match:
                found = find_role()
                return (_MentionableView(found, "role")
                        if found is not None else None)
            found = find_member()
            if found is not None:
                return _MentionableView(found, "member")
            found = find_role()
            if found is not None:
                return _MentionableView(found, "role")
            return None
        return None

    def option_problem(option: ast.Option, value: Any) -> str | None:
        """選択肢・長さ・添付制限に反する場合の案内文。"""
        if value is None:
            return None
        if option.choices and value not in {
                choice.value for choice in option.choices}:
            return (f"オプション {option.name} は選択肢の中から"
                    "選んでください。")
        if option.type_name == "string" and isinstance(value, str):
            if (option.min_length is not None
                    and len(value) < option.min_length):
                return (f"オプション {option.name} は "
                        f"{option.min_length} 文字以上にしてください。")
            if (option.max_length is not None
                    and len(value) > option.max_length):
                return (f"オプション {option.name} は "
                        f"{option.max_length} 文字以内にしてください。")
        if option.type_name in {"number", "integer"} and isinstance(
                value, (int, float)):
            if option.minimum is not None and value < option.minimum:
                return (f"オプション {option.name} は "
                        f"{option.minimum} 以上にしてください。")
            if option.maximum is not None and value > option.maximum:
                return (f"オプション {option.name} は "
                        f"{option.maximum} 以下にしてください。")
        if option.type_name == "attachment":
            size = int(getattr(value, "size", 0) or 0)
            filename = str(getattr(value, "filename", ""))
            if option.max_size is not None and size > option.max_size:
                return (f"オプション {option.name} のファイルが"
                        f"大きすぎます（{option.max_size}バイトまで）。")
            if option.extensions:
                suffix = (filename.rsplit(".", 1)[-1].lower()
                          if "." in filename else "")
                if suffix not in option.extensions:
                    return (f"オプション {option.name} は "
                            + "、".join(option.extensions)
                            + " のファイルだけ受け付けます。")
        return None

    @client.event
    async def on_message(message: Any) -> None:
        # 💡 Bot自身のメッセージは既定で処理しない
        if client.user is not None and message.author.id == client.user.id:
            return
        # 💡 プレフィックスコマンドが一致したら、そちらだけを実行する
        if await dispatch_prefix(message):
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
            if handler.bot_owner_only and not is_bot_owner_id(
                    program, message.author.id, os.environ):
                continue
            if not _bot_has_permissions(
                    getattr(message, "guild", None),
                    handler.permissions + handler.bot_permissions):
                log_message(
                    "warn",
                    "on message: Botに必要な権限がありません。")
                continue
            runtime = Runtime(program, MessageAdapter(message), context,
                              "message", store=store_backend,
            shared_store=shared_store_backend)
            try:
                await runtime.run_body(handler.body)
            except Exception as exc:
                # 💡 1つのハンドラの失敗で後続を止めない
                await report_error("on message", exc)

    # 📌 追加イベント
    def _bot_has_permissions(guild: Any, permissions: list[str],
                             channel: Any = None) -> bool:
        if not permissions or guild is None:
            return True
        me = getattr(guild, "me", None)
        # 💡 チャンネルが分かれば権限上書きを反映した実効権限で判定する
        raw_channel = _unwrap(channel) if channel is not None else None
        permissions_for = getattr(raw_channel, "permissions_for", None)
        if me is not None and callable(permissions_for):
            try:
                perms = permissions_for(me)
            except Exception:
                perms = getattr(me, "guild_permissions", None)
        else:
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
            if handler.bot_owner_only:
                actor = (context.get("member")
                         or context.get("author"))
                if not is_bot_owner_id(
                        program, getattr(actor, "id", ""),
                        os.environ):
                    continue
            if not _bot_has_permissions(
                    guild,
                    handler.permissions + handler.bot_permissions):
                print(
                    f"on {event}: Botに必要な権限がありません。"
                    "Botの権限とロール順位を確認してください。")
                continue
            runtime = Runtime(program, adapter, context, event,
                              store=store_backend,
            shared_store=shared_store_backend)
            try:
                await runtime.run_body(handler.body)
            except Exception as exc:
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

    @client.event
    async def on_bulk_message_delete(messages: Any) -> None:
        items = list(messages)
        if not items:
            return
        channel = items[0].channel
        guild = getattr(channel, "guild", None)
        views = [_MessageView(message) for message in items]
        await dispatch_event(
            "message_bulk_delete",
            {"messages": views, "message_count": len(views),
             "channel": _ChannelView(channel),
             "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_thread_create(thread: Any) -> None:
        view = _ThreadView(thread)
        await dispatch_event(
            "thread_create",
            {"thread": view, "channel": view,
             "guild": _GuildView(thread.guild)},
            LogAdapter(guild=thread.guild), thread.guild)

    @client.event
    async def on_thread_delete(thread: Any) -> None:
        view = _ThreadView(thread)
        await dispatch_event(
            "thread_delete",
            {"thread": view, "channel": view,
             "guild": _GuildView(thread.guild)},
            LogAdapter(guild=thread.guild), thread.guild)

    @client.event
    async def on_thread_update(before: Any, after: Any) -> None:
        view = _ThreadView(after)
        await dispatch_event(
            "thread_update",
            {"thread": view, "channel": view,
             "before": _ThreadView(before), "after": view,
             "guild": _GuildView(after.guild)},
            LogAdapter(guild=after.guild), after.guild)

    def _thread_member_view(thread_member: Any) -> Any:
        thread = thread_member.thread
        guild = thread.guild
        member = guild.get_member(thread_member.id)
        if member is None:
            member = SimpleNamespace(
                id=thread_member.id, name=str(thread_member.id),
                display_name=str(thread_member.id), guild=guild,
                roles=[], bot=False)
        return _MemberView(member), thread, guild

    @client.event
    async def on_thread_member_join(thread_member: Any) -> None:
        member_view, thread, guild = _thread_member_view(thread_member)
        view = _ThreadView(thread)
        await dispatch_event(
            "thread_member_join",
            {"thread": view, "channel": view, "member": member_view,
             "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_thread_member_remove(thread_member: Any) -> None:
        member_view, thread, guild = _thread_member_view(thread_member)
        view = _ThreadView(thread)
        await dispatch_event(
            "thread_member_leave",
            {"thread": view, "channel": view, "member": member_view,
             "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_invite_create(invite: Any) -> None:
        view = _InviteView(invite)
        guild = getattr(invite, "guild", None)
        await dispatch_event(
            "invite_create",
            {"invite": view, "channel": view.channel,
             "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_invite_delete(invite: Any) -> None:
        view = _InviteView(invite)
        guild = getattr(invite, "guild", None)
        await dispatch_event(
            "invite_delete",
            {"invite": view, "channel": view.channel,
             "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_guild_emojis_update(
            guild: Any, before: Any, after: Any) -> None:
        after_views = [_EmojiView(emoji) for emoji in after]
        await dispatch_event(
            "emoji_update",
            {"guild": _GuildView(guild),
             "before": [_EmojiView(emoji) for emoji in before],
             "after": after_views, "emojis": after_views},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_guild_stickers_update(
            guild: Any, before: Any, after: Any) -> None:
        after_views = [_StickerView(sticker) for sticker in after]
        await dispatch_event(
            "sticker_update",
            {"guild": _GuildView(guild),
             "before": [_StickerView(sticker) for sticker in before],
             "after": after_views, "stickers": after_views},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_presence_update(before: Any, after: Any) -> None:
        await dispatch_event(
            "presence_update",
            {"member": _MemberView(after),
             "before": _PresenceView(before),
             "after": _PresenceView(after),
             "presence": _PresenceView(after),
             "guild": _GuildView(after.guild)},
            LogAdapter(guild=after.guild), after.guild)

    @client.event
    async def on_typing(channel: Any, user: Any, when: Any) -> None:
        if client.user is not None and user.id == client.user.id:
            return
        guild = getattr(channel, "guild", None)
        member_view = _MemberView(user)
        await dispatch_event(
            "typing_start",
            {"member": member_view, "author": member_view,
             "channel": _ChannelView(channel),
             "guild": _GuildView(guild),
             "started_at": _iso(when)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_webhooks_update(channel: Any) -> None:
        guild = getattr(channel, "guild", None)
        await dispatch_event(
            "webhook_update",
            {"channel": _ChannelView(channel),
             "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    def _scheduled_context(event: Any) -> dict[str, Any]:
        view = _ScheduledEventView(event)
        return {"event": view, "scheduled_event": view,
                "channel": view.channel,
                "guild": _GuildView(event.guild)}

    @client.event
    async def on_scheduled_event_create(event: Any) -> None:
        await dispatch_event(
            "scheduled_event_create", _scheduled_context(event),
            LogAdapter(guild=event.guild), event.guild)

    @client.event
    async def on_scheduled_event_update(
            before: Any, after: Any) -> None:
        context = _scheduled_context(after)
        context["before"] = _ScheduledEventView(before)
        context["after"] = context["event"]
        await dispatch_event(
            "scheduled_event_update", context,
            LogAdapter(guild=after.guild), after.guild)
        before_status = str(getattr(
            getattr(before, "status", ""), "name",
            getattr(before, "status", "")))
        after_status = str(getattr(
            getattr(after, "status", ""), "name",
            getattr(after, "status", "")))
        if after_status == "active" and before_status != "active":
            await dispatch_event(
                "scheduled_event_start", _scheduled_context(after),
                LogAdapter(guild=after.guild), after.guild)
        elif after_status in {"completed", "canceled"} and (
                before_status != after_status):
            await dispatch_event(
                "scheduled_event_end", _scheduled_context(after),
                LogAdapter(guild=after.guild), after.guild)

    @client.event
    async def on_scheduled_event_delete(event: Any) -> None:
        await dispatch_event(
            "scheduled_event_delete", _scheduled_context(event),
            LogAdapter(guild=event.guild), event.guild)

    @client.event
    async def on_automod_rule_create(rule: Any) -> None:
        await dispatch_event(
            "automod_rule_create",
            {"rule": _AutoModRuleView(rule),
             "guild": _GuildView(rule.guild)},
            LogAdapter(guild=rule.guild), rule.guild)

    @client.event
    async def on_automod_rule_update(before: Any, after: Any) -> None:
        await dispatch_event(
            "automod_rule_update",
            {"rule": _AutoModRuleView(after),
             "before": _AutoModRuleView(before),
             "after": _AutoModRuleView(after),
             "guild": _GuildView(after.guild)},
            LogAdapter(guild=after.guild), after.guild)

    @client.event
    async def on_automod_rule_delete(rule: Any) -> None:
        await dispatch_event(
            "automod_rule_delete",
            {"rule": _AutoModRuleView(rule),
             "guild": _GuildView(rule.guild)},
            LogAdapter(guild=rule.guild), rule.guild)

    @client.event
    async def on_automod_action(execution: Any) -> None:
        guild = execution.guild
        member = None
        if getattr(execution, "user_id", None):
            member = guild.get_member(execution.user_id)
        channel = None
        if getattr(execution, "channel_id", None):
            channel = guild.get_channel(execution.channel_id)
        view = _AutoModExecutionView(execution, member, channel)
        member_view = view.member
        rule = _AutoModRuleView(SimpleNamespace(
            id=getattr(execution, "rule_id", ""), name="",
            guild=guild, enabled=True, actions=[]))
        await dispatch_event(
            "automod_execution",
            {"execution": view, "rule": rule,
             "member": member_view, "author": member_view,
             "channel": view.channel, "guild": _GuildView(guild)},
            LogAdapter(guild=guild), guild)

    @client.event
    async def on_audit_log_entry_create(entry: Any) -> None:
        view = _AuditLogEntryView(entry)
        member_view = view.user
        if member_view is None and client.user is not None:
            member_view = _MemberView(client.user)
        await dispatch_event(
            "audit_log_create",
            {"entry": view, "member": member_view,
             "author": member_view,
             "guild": _GuildView(entry.guild)},
            LogAdapter(guild=entry.guild), entry.guild)


    # 📌 コマンド登録
    # 💡 channel は全ギルドチャンネル、text_channel はテキスト
    # （アナウンス含む）だけ、voice_channel はVCだけに絞る
    type_map = {
        "string": str,
        "number": float,
        "integer": int,
        "boolean": bool,
        "member": discord.Member,
        "channel": discord.abc.GuildChannel,
        "text_channel": discord.TextChannel,
        "voice_channel": discord.VoiceChannel,
        "role": discord.Role,
        "user": discord.User,
        "mentionable": discord.Member | discord.Role,
        "attachment": discord.Attachment,
    }

    def localized(text: str, localizations: dict[str, str]) -> Any:
        # 💡 多言語化は locale_str の追加情報として持ち、Translator が返す
        if localizations:
            return app_commands.locale_str(text, **localizations)
        return text

    class SabaTranslator(app_commands.Translator):
        async def translate(self, string: Any, locale: Any,
                            context: Any) -> str | None:
            return string.extras.get(locale.value)

    async def sync_commands() -> None:
        """同期計画に沿ってコマンドを登録する。"""
        await client.tree.set_translator(SabaTranslator())
        plan = sync_plan(program)
        if plan["mode"] == "manual" and not sync_only:
            log_message(
                "info",
                "command_sync manual: 起動時の同期をしません。"
                "saba sync で同期してください。")
            return
        if plan["global"]:
            try:
                synced = await client.tree.sync()
            except Exception:
                if sync_only:
                    raise
                log_message(
                    "error",
                    "全体用コマンドの同期に失敗しました。"
                    "サーバー単位の同期は続けます。")
            else:
                log_message(
                    "info",
                    f"全体用コマンドを同期しました（{len(synced)}件）。")
        for guild_id in plan["guilds"]:
            guild_obj = discord.Object(id=int(guild_id))
            if (plan["mode"] == "guilds"
                    and guild_id in bot_decl.sync_guild_ids):
                # 💡 全体用コマンドを指定サーバーへ写して即時反映する
                client.tree.copy_global_to(guild=guild_obj)
            try:
                synced = await client.tree.sync(guild=guild_obj)
            except Exception:
                if sync_only:
                    raise
                log_message(
                    "error",
                    f"サーバー {guild_id} へのコマンド同期に"
                    "失敗しました。他のサーバーは続けます。")
                continue
            log_message(
                "info",
                f"サーバー {guild_id} へコマンドを同期しました"
                f"（{len(synced)}件）。")

    def allowed_contexts(target: Any) -> Any:
        if target.contexts is None:
            return None
        return app_commands.AppCommandContext(
            guild="guild" in target.contexts,
            dm_channel="bot_dm" in target.contexts,
            private_channel="private_channel" in target.contexts)

    def allowed_installs(target: Any) -> Any:
        if target.installs is None:
            return None
        return app_commands.AppInstallationType(
            guild="guild" in target.installs,
            user="user" in target.installs)

    def interaction_context(interaction: Any) -> str:
        raw = getattr(interaction, "context", None)
        name = str(getattr(raw, "name", raw) or "")
        if name in {"guild", "bot_dm", "private_channel"}:
            return name
        if getattr(interaction, "guild", None) is not None:
            return "guild"
        channel = getattr(interaction, "channel", None)
        if channel is not None and str(
                getattr(channel, "type", "")) == "group":
            return "private_channel"
        return "bot_dm"

    def interaction_install(interaction: Any) -> str:
        try:
            user_install = bool(interaction.is_user_integration())
            guild_install = bool(interaction.is_guild_integration())
        except Exception:
            return "guild"
        if user_install and not guild_install:
            return "user"
        return "guild"

    async def execute_interaction(
            command: ast.Command, interaction: Any,
            values: dict[str, Any],
            extra: dict[str, Any] | None = None) -> None:
        """スラッシュ／コンテキストメニューの共通実行。"""
        adapter = InteractionAdapter(interaction)

        async def notice(text: str) -> None:
            await adapter.reply(
                {"content": text, "embeds": [], "components": []},
                ephemeral=True)

        context_name = interaction_context(interaction)
        guild = getattr(interaction, "guild", None)
        notice_text = context_notice(
            command, context=context_name,
            install=interaction_install(interaction),
            guild_id=str(guild.id) if guild is not None else "")
        if notice_text is not None:
            await notice(notice_text)
            return
        channel_text = channel_notice(
            command, program, os.environ,
            str(getattr(interaction.channel, "id", "") or ""),
            shared_store=shared_store_backend)
        if channel_text is not None:
            await notice(channel_text)
            return
        if command.permissions:
            if guild is None:
                await notice("このコマンドを使う権限がありません。")
                return
            actor_perms = getattr(
                interaction.user, "guild_permissions", None)
            if actor_perms is not None and not (
                    getattr(actor_perms, "administrator", False)
                    or all(bool(getattr(actor_perms, name, False))
                           for name in command.permissions)):
                await notice("このコマンドを使う権限がありません。")
                return
        if command.bot_owner_only and not is_bot_owner_id(
                program, interaction.user.id, os.environ):
            await notice(BOT_OWNER_NOTICE)
            return
        # 💡 bot_permission は default_permissions へ出さず、
        # Bot側の権限だけを実行時に確認する
        if guild is not None and not _bot_has_permissions(
                guild, command.permissions + command.bot_permissions,
                getattr(interaction, "channel", None)):
            await notice(BOT_PERMISSION_NOTICE)
            return
        view = _InteractionView(interaction)
        context: dict[str, Any] = {
            "interaction": view,
            "member": view.member,
            "author": view.member,
            "channel": view.channel,
            "guild": view.guild,
            "bot": bot_info,
        }
        context.update(extra or {})
        for option in command.options:
            value = values.get(option.name)
            if value is None and option.has_default:
                value = option.default
            if value is not None:
                if option.type_name == "member":
                    value = _MemberView(value)
                elif option.type_name in {
                        "channel", "text_channel", "voice_channel"}:
                    value = _ChannelView(value)
                elif option.type_name == "role":
                    value = _RoleView(value)
                elif option.type_name == "user":
                    value = _MemberView(value)
                elif option.type_name == "mentionable":
                    kind = ("role" if isinstance(value, discord.Role)
                            else "member")
                    value = _MentionableView(value, kind)
                elif option.type_name == "attachment":
                    value = _AttachmentView(value)
                problem = option_problem(option, value)
                if problem is not None:
                    await notice(problem)
                    return
            context[option.name] = value
        remaining = cooldowns.check(
            command, user_id=str(interaction.user.id),
            guild_id=str(guild.id) if guild is not None else "",
            channel_id=str(getattr(interaction.channel, "id", "")),
            now=time.monotonic())
        if remaining > 0:
            await notice(cooldown_notice(remaining))
            return
        runtime = Runtime(
            program, adapter, context, "command", store=store_backend,
            shared_store=shared_store_backend)
        adapter.start_auto_defer()
        try:
            await runtime.run_body(command.body)
        except Exception as exc:  # 💡 利用者には詳細を出さない
            await report_error(
                f"command {command.qualified_name}", exc)
            await notice("エラーが発生しました。")
        finally:
            adapter.stop_auto_defer()

    def make_callback(command: ast.Command) -> Any:
        async def callback(interaction: Any, **kwargs: Any) -> None:
            await execute_interaction(command, interaction, kwargs)

        # 💡 discord.py が読む署名と型注釈を組み立てる
        params = [
            inspect.Parameter(
                "interaction",
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=discord.Interaction,
            )
        ]
        annotations: dict[str, Any] = {"interaction": discord.Interaction}
        # 💡 宣言順は自由だが、Discord の登録と Python の署名は
        # required を前に並べる決まりのため、登録時に並べ替える
        for option in registration_options(command):
            annotation = type_map[option.type_name]
            if option.type_name == "string" and (
                    option.min_length is not None
                    or option.max_length is not None):
                annotation = app_commands.Range[  # type: ignore[valid-type]
                    str,
                    option.min_length or 0,
                    option.max_length or 6000]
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

    def customize_params(app_command: Any, command: ast.Command) -> None:
        for option in command.options:
            if option.name not in app_command._params:  # noqa: SLF001
                continue
            param = app_command._params[option.name]  # noqa: SLF001
            param.description = localized(
                option.description[:100],
                option.description_localizations)
            if option.name_localizations:
                param._rename = localized(  # noqa: SLF001
                    option.name, option.name_localizations)
            if option.type_name in {"number", "integer"}:
                cast = int if option.type_name == "integer" else float
                if option.minimum is not None:
                    param.min_value = cast(option.minimum)
                if option.maximum is not None:
                    param.max_value = cast(option.maximum)
            if option.choices:
                param.choices = [
                    app_commands.Choice(
                        name=localized(
                            choice.name, choice.name_localizations),
                        value=choice.value)
                    for choice in option.choices]
            if option.autocomplete is not None:
                register_autocomplete(app_command, command, option)

    def register_autocomplete(app_command: Any, command: ast.Command,
                              option: ast.Option) -> None:
        async def autocomplete_callback(
                interaction: Any, current: Any) -> list[Any]:
            if command.bot_owner_only and not is_bot_owner_id(
                    program, interaction.user.id, os.environ):
                return []
            if channel_notice(
                    command, program, os.environ,
                    str(getattr(interaction.channel, "id", "") or ""),
                    shared_store=shared_store_backend) is not None:
                return []
            view = _InteractionView(interaction)
            context = {
                "interaction": view, "member": view.member,
                "author": view.member, "channel": view.channel,
                "guild": view.guild, "bot": bot_info,
            }
            runtime = Runtime(
                program, InteractionAdapter(interaction), context,
                "command", store=store_backend,
            shared_store=shared_store_backend)
            try:
                value = await runtime.call_function(
                    option.autocomplete or "", [current], option.line)
                choices = normalize_autocomplete(value, option)
            except Exception as exc:  # 💡 候補が出せない場合は空で返す
                await report_error(
                    f"autocomplete {command.qualified_name}", exc)
                return []
            return [app_commands.Choice(
                name=choice["name"], value=choice["value"])
                for choice in choices]

        autocomplete_callback.__annotations__ = {
            "interaction": discord.Interaction,
            "current": (int if option.type_name == "integer"
                        else float if option.type_name == "number"
                        else str),
        }
        app_command.autocomplete(option.name)(autocomplete_callback)

    def build_slash_command(command: ast.Command,
                            parent: Any = None) -> Any:
        kwargs: dict[str, Any] = {}
        if parent is None:
            kwargs["guild_ids"] = (
                [int(g) for g in command.guild_ids]
                if command.guild_ids else None)
            kwargs["allowed_contexts"] = allowed_contexts(command)
            kwargs["allowed_installs"] = allowed_installs(command)
        app_command = app_commands.Command(
            name=localized(command.name, command.name_localizations),
            description=localized(
                command.description[:100],
                command.description_localizations),
            callback=make_callback(command),
            parent=parent,
            **kwargs,
        )
        customize_params(app_command, command)
        if command.permissions:
            app_command.default_permissions = discord.Permissions(
                **{name: True for name in command.permissions})
        if parent is None and command.guild_only and (
                command.contexts is None):
            app_command.guild_only = True
        return app_command

    def build_group(group: ast.CommandGroup,
                    parent: Any = None) -> Any:
        kwargs: dict[str, Any] = {}
        if parent is None:
            kwargs["guild_ids"] = (
                [int(g) for g in group.guild_ids]
                if group.guild_ids else None)
            kwargs["allowed_contexts"] = allowed_contexts(group)
            kwargs["allowed_installs"] = allowed_installs(group)
            if group.permissions:
                kwargs["default_permissions"] = discord.Permissions(
                    **{name: True for name in group.permissions})
            if group.guild_only and group.contexts is None:
                kwargs["guild_only"] = True
        app_group = app_commands.Group(
            name=localized(group.name, group.name_localizations),
            description=localized(
                group.description[:100],
                group.description_localizations),
            parent=parent,
            **kwargs,
        )
        for command in group.commands:
            app_group.add_command(
                build_slash_command(command, parent=app_group))
        for subgroup in group.groups:
            # 💡 parent 付き Group は親へ自動で登録される
            build_group(subgroup, parent=app_group)
        return app_group

    def make_context_callback(command: ast.Command) -> Any:
        async def callback(interaction: Any, target: Any) -> None:
            if command.kind == "context_user":
                extra = {"target": _MemberView(target)}
            else:
                view = _MessageView(target)
                extra = {"target": view, "message": view}
            await execute_interaction(command, interaction, {}, extra)

        target_type = (discord.Member
                       if command.kind == "context_user"
                       else discord.Message)
        callback.__signature__ = inspect.Signature([
            inspect.Parameter(
                "interaction",
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=discord.Interaction),
            inspect.Parameter(
                "target", inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=target_type),
        ])  # type: ignore[attr-defined]
        callback.__annotations__ = {
            "interaction": discord.Interaction, "target": target_type}
        return callback

    def register_commands() -> None:
        """現在のプログラムのコマンドをツリーへ登録する。"""
        for command in program.commands:
            client.tree.add_command(build_slash_command(command))
        for group in program.command_groups:
            client.tree.add_command(build_group(group))
        for command in program.context_menus:
            menu = app_commands.ContextMenu(
                name=localized(command.name, command.name_localizations),
                callback=make_context_callback(command),
                type=(discord.AppCommandType.user
                      if command.kind == "context_user"
                      else discord.AppCommandType.message),
                guild_ids=([int(g) for g in command.guild_ids]
                           if command.guild_ids else None),
                allowed_contexts=allowed_contexts(command),
                allowed_installs=allowed_installs(command),
            )
            if command.permissions:
                menu.default_permissions = discord.Permissions(
                    **{name: True for name in command.permissions})
            if command.guild_only and command.contexts is None:
                menu.guild_only = True
            client.tree.add_command(menu)

    register_commands()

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
    except (OSError, TimeoutError) as exc:
        # 💡 DNS失敗など接続そのものの失敗も生の例外で落とさない
        raise SabaError(
            "Discordへ接続できませんでした。ネットワークやDNS、"
            "プロキシの設定を確認してからもう一度試してください。"
        ) from exc
    finally:
        store_backend.close()
        if shared_store_backend is not None:
            shared_store_backend.close()
