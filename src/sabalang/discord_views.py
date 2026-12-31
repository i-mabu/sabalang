# 📌 実Discord接続の表示用ビューと共通部品
"""discord.py のオブジェクトを言語側の値へ包むビュー群。

run_bot 本体（discord_adapter）と各部品モジュールから共有する。
公開名は discord_adapter からも再公開する（互換維持）。
"""

import time
from pathlib import Path
from types import SimpleNamespace
from typing import Any

from .errors import SabaError
from .media import (
    AUDIO_FILE_EXTENSIONS,
    IMAGE_EXTENSIONS,
    VIDEO_EXTENSIONS,
    extension_of,
)
from .logbook import log_message
from .runtime import embed_record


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
    except ImportError as exc:
        log_message(
            "debug",
            f"DAVE復号を組み込めませんでした（{type(exc).__name__}）。")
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
            except Exception as exc:
                log_message(
                    "debug",
                    "権限上書きを読めませんでした"
                    f"（{type(exc).__name__}）。")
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
        if raw_owner is not None:
            return _MemberView(raw_owner)
        # 💡 メンバーキャッシュに無くてもowner_idから最小形を返す
        # 💡 （Bot自身が作ったスレッドで作った人が不明になる穴を塞ぐ）
        owner_id = getattr(self.raw, "owner_id", None)
        if owner_id:
            guild = getattr(self.raw, "guild", None)
            get_member = getattr(guild, "get_member", None)
            member = get_member(owner_id) if callable(get_member) else None
            if member is not None:
                return _MemberView(member)
            return _MemberView(SimpleNamespace(id=owner_id))
        return None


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
