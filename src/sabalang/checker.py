# 📌 検査
"""型・権限・intent などの実行前検査。"""

import re
from dataclasses import dataclass, field
from typing import Any

from . import ast_nodes as ast
from .commands import (
    ACTIVITY_TYPES,
    AUDIT_LOG_ACTIONS,
    AUTOMOD_ACTION_TYPES,
    AUTOMOD_EVENT_TYPES,
    AUTOMOD_PRESETS,
    AUTOMOD_TRIGGER_TYPES,
    GUILD_CONTENT_FILTERS,
    GUILD_NOTIFICATION_LEVELS,
    GUILD_VERIFICATION_LEVELS,
    CONTEXT_NAMES,
    FORUM_LAYOUTS,
    FORUM_SORT_ORDERS,
    COOLDOWN_SCOPES,
    INSTALL_NAMES,
    LOCALES,
    PERMISSION_NAMES,
    PRESENCE_STATUSES,
    SCHEDULED_EVENT_ENTITY_TYPES,
    SCHEDULED_EVENT_PRIVACY_LEVELS,
    STAGE_PRIVACY_LEVELS,
    SYSTEM_CHANNEL_FLAGS,
    THREAD_AUTO_ARCHIVE_MINUTES,
    is_guild_id,
    resolve_commands,
)
from .env_config import env_name_problem, owner_configured
from .errors import SabaError, suggestion_suffix
from .http_client import (
    parse_allow_local,
    valid_allow_host,
    validate_url,
)
from .logbook import LOG_FORMATS, normalize_level
from .media import SEND_EXTENSIONS, validate_relative_path
from .scheduling import load_timezone, parse_daily_time

# 💡 タイムゾーン一覧は走査が重いため1回だけ作って使い回す
_TIMEZONES: frozenset | None = None


def _available_timezones() -> frozenset:
    global _TIMEZONES
    if _TIMEZONES is None:
        from zoneinfo import available_timezones

        _TIMEZONES = frozenset(available_timezones())
    return _TIMEZONES

# 📌 既知の intent
KNOWN_INTENTS = {
    "guilds",
    "guild_members",
    "guild_moderation",
    "guild_emojis_and_stickers",
    "guild_integrations",
    "guild_webhooks",
    "guild_invites",
    "guild_voice_states",
    "guild_presences",
    "guild_messages",
    "guild_reactions",
    "guild_typing",
    "direct_messages",
    "direct_reactions",
    "direct_typing",
    "message_content",
    "guild_scheduled_events",
    "auto_moderation_configuration",
    "auto_moderation_execution",
    "guild_polls",
    "direct_polls",
}

# 📌 オプション型
# 💡 integer は整数だけ（Discord の INTEGER）、text_channel は
# テキストチャンネルだけ（アナウンス含む）に絞る型。
# 本文での型はそれぞれ number / channel として扱う
OPTION_TYPES = {"string", "number", "integer", "boolean", "member",
                "channel", "text_channel", "voice_channel", "role",
                "user", "mentionable", "attachment"}
# 📌 関数・reminderの引数型
PARAM_TYPES = {
    "unknown", "string", "number", "boolean", "list", "record",
    "dict", "datetime", "member", "user", "channel", "guild",
    "role", "message", "mentionable", "attachment", "thread",
    "invite", "emoji", "sticker", "presence", "scheduled_event",
    "automod_rule", "automod_execution", "audit_log_entry",
    "webhook", "forum_tag", "stage_instance", "soundboard_sound",
    "file", "recording", "transcript",
}
REMINDER_PARAM_TYPES = {
    "unknown", "string", "number", "boolean", "list", "record",
    "dict", "datetime",
}
# 📌 storeの型
STORE_TYPES = {"string", "number", "boolean", "dict"}

OPTION_TYPE_MAP = {
    "string": "string",
    "number": "number",
    "integer": "number",
    "boolean": "boolean",
    "member": "member",
    "channel": "channel",
    "text_channel": "channel",
    "voice_channel": "channel",
    "role": "role",
    "user": "user",
    "mentionable": "mentionable",
    "attachment": "attachment",
}

# 📌 プロパティの型表
_MEMBER_PROPS = {
    "id": "string",
    "name": "string",
    "username": "string",
    "global_name": "string",
    "display_name": "string",
    "nickname": "string",
    "nick": "string",
    "mention": "string",
    "bot": "boolean",
    "avatar_url": "string",
    "created_at": "string",
    "joined_at": "string",
    "roles": "list",
    "role_count": "number",
    "role_names": "list",
    "top_role": "role",
    "color": "string",
    "guild": "guild",
    "voice_channel": "channel",
    "status": "string",
    "activity": "string",
    "activities": "list",
    "presence": "presence",
    "pending": "boolean",
    "premium_since": "string",
    "timed_out_until": "string",
    "is_on_mobile": "boolean",
    "voice_mute": "boolean",
    "voice_deaf": "boolean",
    "permissions": "list",
}
_CHANNEL_PROPS = {
    "id": "string",
    "name": "string",
    "mention": "string",
    "type": "string",
    "voice": "boolean",
    "topic": "string",
    "guild": "guild",
    "position": "number",
    "category": "channel",
    "category_id": "string",
    "slowmode_delay": "number",
    "nsfw": "boolean",
    "created_at": "string",
    "jump_url": "string",
    "member_count": "number",
    "members": "list",
    "overwrites": "list",
    "parent": "channel",
    "available_tags": "list",
    "applied_tags": "list",
    "default_sort_order": "string",
    "default_layout": "string",
    "require_tag": "boolean",
    "default_thread_slowmode": "number",
    "default_reaction_emoji": "string",
    "stage_instance": "stage_instance",
}
PROPERTIES: dict[str, dict[str, str]] = {
    "message": {
        "id": "string",
        "content": "string",
        "clean_content": "string",
        "author": "member",
        "channel": "channel",
        "guild": "guild",
        "pinned": "boolean",
        "jump_url": "string",
        "created_at": "string",
        "edited_at": "string",
        "edited": "boolean",
        "reference": "message",
        "reference_id": "string",
        "attachments": "list",
        "attachment_count": "number",
        "embeds": "list",
        "embed_count": "number",
        "reactions": "list",
        "reaction_count": "number",
        "mentions": "list",
        "mention_count": "number",
        "role_mentions": "list",
        "channel_mentions": "list",
        "mention_everyone": "boolean",
        "type": "string",
        "system": "boolean",
        "tts": "boolean",
        "webhook_id": "string",
        "poll": "poll",
        "stickers": "list",
        "sticker_count": "number",
    },
    "poll": {
        "question": "string",
        "answers": "list",
        "answer_count": "number",
        "total_votes": "number",
        "multiple": "boolean",
        "expires_at": "string",
        "finalized": "boolean",
        "victor": "string",
    },
    "member": dict(_MEMBER_PROPS),
    "user": dict(_MEMBER_PROPS),
    "channel": dict(_CHANNEL_PROPS),
    "thread": {
        **_CHANNEL_PROPS,
        "parent": "channel",
        "owner": "member",
        "archived": "boolean",
        "locked": "boolean",
        "private": "boolean",
        "auto_archive_duration": "number",
        "message_count": "number",
        "archived_at": "string",
        "applied_tags": "list",
        "tag_names": "list",
        "pinned": "boolean",
        "invitable": "boolean",
    },
    "guild": {
        "id": "string",
        "name": "string",
        "description": "string",
        "icon_url": "string",
        "banner_url": "string",
        "splash_url": "string",
        "discovery_splash_url": "string",
        "system_channel_flags": "list",
        "created_at": "string",
        "member_count": "number",
        "owner": "member",
        "role_count": "number",
        "channel_count": "number",
        "emoji_count": "number",
        "sticker_count": "number",
        "premium_tier": "number",
        "boost_count": "number",
        "members": "list",
        "roles": "list",
        "channels": "list",
        "categories": "list",
        "text_channels": "list",
        "voice_channels": "list",
        "threads": "list",
        "emojis": "list",
        "stickers": "list",
        "scheduled_events": "list",
        "automod_rules": "list",
        "soundboard_sounds": "list",
        "stage_instances": "list",
        "forums": "list",
        "stage_channels": "list",
        "afk_channel": "channel",
        "afk_timeout": "number",
        "system_channel": "channel",
        "rules_channel": "channel",
        "public_updates_channel": "channel",
        "verification_level": "string",
        "default_notifications": "string",
        "explicit_content_filter": "string",
        "preferred_locale": "string",
        "premium_progress_bar_enabled": "boolean",
        "features": "list",
    },
    "role": {
        "id": "string",
        "name": "string",
        "mention": "string",
        "color": "string",
        "position": "number",
        "managed": "boolean",
        "hoist": "boolean",
        "mentionable": "boolean",
        "created_at": "string",
        "member_count": "number",
        "members": "list",
        "permissions": "list",
        "icon_url": "string",
        "unicode_emoji": "string",
        "is_default": "boolean",
        "guild": "guild",
    },
    "reaction": {
        "emoji": "string",
        "emoji_id": "string",
        "emoji_name": "string",
        "animated": "boolean",
        "custom": "boolean",
        "me": "boolean",
        "count": "number",
        "message": "message",
        "member": "member",
        "channel": "channel",
        "guild": "guild",
    },
    "voice_state": {
        "channel": "channel",
        "self_mute": "boolean",
        "self_deaf": "boolean",
        "mute": "boolean",
        "deaf": "boolean",
        "streaming": "boolean",
        "video": "boolean",
        "suppress": "boolean",
        "requested_to_speak_at": "string",
    },
    "mentionable": {
        "id": "string",
        "name": "string",
        "mention": "string",
        # 💡 kind は member / user / role
        "kind": "string",
    },
    "attachment": {
        "id": "string",
        "filename": "string",
        "size": "number",
        "content_type": "string",
        "url": "string",
        "width": "number",
        "height": "number",
        "description": "string",
        "proxy_url": "string",
        "extension": "string",
        "spoiler": "boolean",
        "ephemeral": "boolean",
        "duration_seconds": "number",
        "is_image": "boolean",
        "is_video": "boolean",
        "is_audio": "boolean",
        "is_gif": "boolean",
    },
    "file": {
        "path": "string",
        "filename": "string",
        "size": "number",
        "content_type": "string",
        "extension": "string",
        "spoiler": "boolean",
        "description": "string",
        "width": "number",
        "height": "number",
        "is_image": "boolean",
        "is_video": "boolean",
        "is_audio": "boolean",
        "is_gif": "boolean",
    },
    "recording": {
        "path": "string",
        "filename": "string",
        "size": "number",
        "duration_seconds": "number",
        "channel": "channel",
        "guild": "guild",
        "member_count": "number",
        "transcribed": "boolean",
        "deleted": "boolean",
    },
    "transcript": {
        "text": "string",
        "language": "string",
        "duration_seconds": "number",
        "member": "member",
        "channel": "channel",
        "guild": "guild",
        "recording": "recording",
    },
    "interaction": {
        "id": "string",
        "member": "member",
        "author": "member",
        "channel": "channel",
        "guild": "guild",
    },
    "bot": {
        "name": "string",
        "id": "string",
        "mention": "string",
        "avatar_url": "string",
        "status": "string",
        "activity": "string",
        "shard_count": "number",
        "shard_ids": "list",
        "timezone": "string",
        # 💡 ping は Gateway 遅延（ミリ秒、未接続時は -1）、
        # uptime は起動からの経過秒数
        "ping": "number",
        "uptime": "number",
    },
    "component": {
        "id": "string",
    },
    "voice": {
        "connected": "boolean",
        "playing": "boolean",
        "paused": "boolean",
        "channel": "channel",
        "queue_count": "number",
        "current": "string",
        "recording": "boolean",
        "transcribing": "boolean",
        "listening": "boolean",
        "streaming": "boolean",
        "stream": "string",
    },
    "track": {
        "title": "string",
        "kind": "string",
    },
    "invite": {
        "code": "string",
        "url": "string",
        "channel": "channel",
        "guild": "guild",
        "inviter": "member",
        "uses": "number",
        "max_uses": "number",
        "max_age": "number",
        "temporary": "boolean",
        "created_at": "string",
        "expires_at": "string",
    },
    "emoji": {
        "id": "string",
        "name": "string",
        "mention": "string",
        "url": "string",
        "animated": "boolean",
        "available": "boolean",
        "managed": "boolean",
        "require_colons": "boolean",
        "created_at": "string",
        "guild": "guild",
        "roles": "list",
    },
    "sticker": {
        "id": "string",
        "name": "string",
        "description": "string",
        "format": "string",
        "url": "string",
        "available": "boolean",
        "tags": "string",
        "emoji": "string",
        "guild": "guild",
    },
    "presence": {
        "status": "string",
        "activity": "string",
        "activities": "list",
        "member": "member",
        "guild": "guild",
        "mobile_status": "string",
        "desktop_status": "string",
        "web_status": "string",
    },
    "scheduled_event": {
        "id": "string",
        "name": "string",
        "description": "string",
        "location": "string",
        "channel": "channel",
        "guild": "guild",
        "creator": "member",
        "start_at": "string",
        "end_at": "string",
        "status": "string",
        "entity_type": "string",
        "user_count": "number",
        "cover_url": "string",
        "url": "string",
        "created_at": "string",
        "privacy_level": "string",
    },
    "automod_rule": {
        "id": "string",
        "name": "string",
        "guild": "guild",
        "enabled": "boolean",
        "event_type": "string",
        "trigger_type": "string",
        "actions": "list",
        "exempt_role_ids": "list",
        "exempt_channel_ids": "list",
        "keywords": "list",
        "regex_patterns": "list",
        "presets": "list",
        "allow_list": "list",
        "mention_limit": "number",
        "mention_raid_protection": "boolean",
        "creator": "member",
    },
    "automod_execution": {
        "rule_id": "string",
        "rule_name": "string",
        "action_type": "string",
        "member": "member",
        "user": "member",
        "channel": "channel",
        "guild": "guild",
        "message_id": "string",
        "content": "string",
        "matched_keyword": "string",
        "matched_content": "string",
        "alert_message_id": "string",
    },
    "audit_log_entry": {
        "id": "string",
        "action": "string",
        "category": "string",
        "user": "member",
        "member": "member",
        "target_id": "string",
        "target_type": "string",
        "reason": "string",
        "created_at": "string",
        "guild": "guild",
    },
    "webhook": {
        # 💡 URLとトークンは秘密情報のため公開しない
        "id": "string",
        "name": "string",
        "channel": "channel",
        "guild": "guild",
        "avatar_url": "string",
        "created_at": "string",
        "type": "string",
    },
    "forum_tag": {
        "id": "string",
        "name": "string",
        "emoji": "string",
        "moderated": "boolean",
        "channel": "channel",
        "guild": "guild",
    },
    "stage_instance": {
        "id": "string",
        "topic": "string",
        "privacy_level": "string",
        "channel": "channel",
        "guild": "guild",
        "scheduled_event": "scheduled_event",
    },
    "soundboard_sound": {
        "id": "string",
        "name": "string",
        "volume": "number",
        "emoji": "string",
        "url": "string",
        "available": "boolean",
        "created_at": "string",
        "guild": "guild",
        "creator": "member",
    },
}

# 📌 文脈変数
CONTEXTS: dict[str, dict[str, str]] = {
    "ready": {"bot": "bot"},
    "message": {
        "message": "message",
        "author": "member",
        "member": "member",
        "channel": "channel",
        "guild": "guild",
        "bot": "bot",
    },
    "command": {
        "interaction": "interaction",
        "member": "member",
        "author": "member",
        "channel": "channel",
        "guild": "guild",
        "bot": "bot",
    },
    "prefix_command": {
        "message": "message",
        "author": "member",
        "member": "member",
        "channel": "channel",
        "guild": "guild",
        "bot": "bot",
    },
    "button": {
        "interaction": "interaction", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot", "message": "message", "component": "component",
    },
    "select": {
        "interaction": "interaction", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot", "message": "message", "component": "component",
        "selected": "string", "selected_count": "number",
        "selected_items": "list", "selected_ids": "list",
    },
    "modal": {
        "interaction": "interaction", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot",
    },
    "member_join": {"member": "member", "guild": "guild", "bot": "bot"},
    "member_leave": {"member": "member", "guild": "guild", "bot": "bot"},
    "member_update": {
        "member": "member", "before": "member", "after": "member",
        "guild": "guild", "bot": "bot"},
    "message_edit": {
        "message": "message", "before": "message", "after": "message",
        "author": "member", "member": "member", "channel": "channel",
        "guild": "guild", "bot": "bot"},
    "message_delete": {
        "message": "message", "author": "member", "member": "member",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "reaction_add": {
        "reaction": "reaction", "message": "message", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot"},
    "reaction_remove": {
        "reaction": "reaction", "message": "message", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot"},
    "voice_state": {
        "member": "member", "before": "voice_state",
        "after": "voice_state", "channel": "channel", "guild": "guild",
        "bot": "bot"},
    "channel_create": {"channel": "channel", "guild": "guild", "bot": "bot"},
    "channel_delete": {"channel": "channel", "guild": "guild", "bot": "bot"},
    "channel_update": {
        "channel": "channel", "before": "channel", "after": "channel",
        "guild": "guild", "bot": "bot"},
    "role_create": {"role": "role", "guild": "guild", "bot": "bot"},
    "role_delete": {"role": "role", "guild": "guild", "bot": "bot"},
    "role_update": {
        "role": "role", "before": "role", "after": "role",
        "guild": "guild", "bot": "bot"},
    "guild_join": {"guild": "guild", "bot": "bot"},
    "guild_leave": {"guild": "guild", "bot": "bot"},
    "playback_end": {
        "guild": "guild", "bot": "bot", "track": "track"},
    "message_bulk_delete": {
        "messages": "list", "message_count": "number",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "thread_create": {
        "thread": "thread", "channel": "thread", "guild": "guild",
        "bot": "bot"},
    "thread_delete": {
        "thread": "thread", "channel": "thread", "guild": "guild",
        "bot": "bot"},
    "thread_update": {
        "thread": "thread", "channel": "thread", "before": "thread",
        "after": "thread", "guild": "guild", "bot": "bot"},
    "thread_member_join": {
        "thread": "thread", "channel": "thread", "member": "member",
        "guild": "guild", "bot": "bot"},
    "thread_member_leave": {
        "thread": "thread", "channel": "thread", "member": "member",
        "guild": "guild", "bot": "bot"},
    "invite_create": {
        "invite": "invite", "channel": "channel", "guild": "guild",
        "bot": "bot"},
    "invite_delete": {
        "invite": "invite", "channel": "channel", "guild": "guild",
        "bot": "bot"},
    "emoji_update": {
        "guild": "guild", "before": "list", "after": "list",
        "emojis": "list", "bot": "bot"},
    "sticker_update": {
        "guild": "guild", "before": "list", "after": "list",
        "stickers": "list", "bot": "bot"},
    "presence_update": {
        "member": "member", "before": "presence", "after": "presence",
        "presence": "presence", "guild": "guild", "bot": "bot"},
    "typing_start": {
        "member": "member", "author": "member", "channel": "channel",
        "guild": "guild", "bot": "bot", "started_at": "string"},
    "webhook_update": {
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "scheduled_event_create": {
        "event": "scheduled_event", "scheduled_event": "scheduled_event",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "scheduled_event_update": {
        "event": "scheduled_event", "scheduled_event": "scheduled_event",
        "before": "scheduled_event", "after": "scheduled_event",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "scheduled_event_delete": {
        "event": "scheduled_event", "scheduled_event": "scheduled_event",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "scheduled_event_start": {
        "event": "scheduled_event", "scheduled_event": "scheduled_event",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "scheduled_event_end": {
        "event": "scheduled_event", "scheduled_event": "scheduled_event",
        "channel": "channel", "guild": "guild", "bot": "bot"},
    "automod_rule_create": {
        "rule": "automod_rule", "guild": "guild", "bot": "bot"},
    "automod_rule_update": {
        "rule": "automod_rule", "before": "automod_rule",
        "after": "automod_rule", "guild": "guild", "bot": "bot"},
    "automod_rule_delete": {
        "rule": "automod_rule", "guild": "guild", "bot": "bot"},
    "automod_execution": {
        "execution": "automod_execution", "rule": "automod_rule",
        "member": "member", "author": "member", "channel": "channel",
        "guild": "guild", "bot": "bot"},
    "audit_log_create": {
        "entry": "audit_log_entry", "member": "member",
        "author": "member", "guild": "guild", "bot": "bot"},
    "transcription": {
        "transcript": "transcript", "member": "member",
        "author": "member", "channel": "channel", "guild": "guild",
        "bot": "bot"},
    "recording_end": {
        "recording": "recording", "channel": "channel",
        "guild": "guild", "bot": "bot"},
    "disconnect": {"bot": "bot", "disconnect_count": "number"},
    "reconnect": {"bot": "bot", "reconnect_count": "number"},
}

# 💡 サーバーがある文脈では音声状態 voice も使える
for _context in CONTEXTS.values():
    if "guild" in _context:
        _context["voice"] = "voice"

# 📌 権限一覧と操作ごとの必須権限
PERMISSIONS = PERMISSION_NAMES
ACTION_PERMISSIONS = {
    "kick": "kick_members",
    "ban": "ban_members",
    "unban": "ban_members",
    "timeout": "moderate_members",
    "remove_timeout": "moderate_members",
    "add_role": "manage_roles",
    "remove_role": "manage_roles",
    "delete_role": "manage_roles",
    "create_role": "manage_roles",
    "edit_role": "manage_roles",
    "delete_channel": "manage_channels",
    "create_channel": "manage_channels",
    "rename_channel": "manage_channels",
    "set_topic": "manage_channels",
    "edit_channel": "manage_channels",
    "set_channel_overwrite": "manage_roles",
    "clear_channel_overwrite": "manage_roles",
    "set_nickname": "manage_nicknames",
    "create_invite": "create_instant_invite",
    "delete_invite": "manage_guild",
    "list_invites": "manage_guild",
    "create_webhook": "manage_webhooks",
    "delete_webhook": "manage_webhooks",
    "edit_webhook": "manage_webhooks",
    "list_webhooks": "manage_webhooks",
    "pin": "manage_messages",
    "unpin": "manage_messages",
    "delete_message": "manage_messages",
    "purge_messages": "manage_messages",
    "end_poll": "manage_messages",
    "clear_reactions": "manage_messages",
    "join_thread": "send_messages_in_threads",
    "leave_thread": "send_messages_in_threads",
    "add_thread_member": "manage_threads",
    "remove_thread_member": "manage_threads",
    "archive_thread": "manage_threads",
    "unarchive_thread": "manage_threads",
    "lock_thread": "manage_threads",
    "unlock_thread": "manage_threads",
    "edit_thread": "manage_threads",
    "delete_thread": "manage_threads",
    "add_thread_tags": "manage_threads",
    "remove_thread_tags": "manage_threads",
    "set_thread_tags": "manage_threads",
    "create_thread": "create_public_threads",
    "create_private_thread": "create_private_threads",
    "create_forum_post": "create_public_threads",
    "create_forum_tag": "manage_channels",
    "edit_forum_tag": "manage_channels",
    "delete_forum_tag": "manage_channels",
    "crosspost": "manage_messages",
    "start_stage": "manage_channels",
    "edit_stage": "manage_channels",
    "end_stage": "manage_channels",
    "invite_speaker": "mute_members",
    "move_to_audience": "mute_members",
    "create_scheduled_event": "manage_events",
    "edit_scheduled_event": "manage_events",
    "delete_scheduled_event": "manage_events",
    "start_scheduled_event": "manage_events",
    "end_scheduled_event": "manage_events",
    "cancel_scheduled_event": "manage_events",
    "fetch_audit_logs": "view_audit_log",
    "create_automod_rule": "manage_guild",
    "edit_automod_rule": "manage_guild",
    "delete_automod_rule": "manage_guild",
    "list_automod_rules": "manage_guild",
    "edit_guild": "manage_guild",
    "create_emoji": "create_expressions",
    "edit_emoji": "manage_expressions",
    "delete_emoji": "manage_expressions",
    "create_sticker": "create_expressions",
    "edit_sticker": "manage_expressions",
    "delete_sticker": "manage_expressions",
    "create_soundboard_sound": "create_expressions",
    "edit_soundboard_sound": "manage_expressions",
    "delete_soundboard_sound": "manage_expressions",
    "play_soundboard_sound": "use_soundboard",
    "mute_member": "mute_members",
    "unmute_member": "mute_members",
    "deafen_member": "deafen_members",
    "undeafen_member": "deafen_members",
    "move_member": "move_members",
    "disconnect_member": "move_members",
    "remove_user_reaction": "manage_messages",
    "clear_reaction": "manage_messages",
    "edit_channel_overwrite": "manage_roles",
    "sync_channel_permissions": "manage_roles",
    "lock_channel": "manage_roles",
    "unlock_channel": "manage_roles",
    "send_sticker": "use_external_stickers",
    "start_recording": "connect",
    "stop_recording": "connect",
    "join_voice": "connect",
    "leave_voice": "connect",
    "play": "speak",
    "speak": "speak",
    "start_video": "stream",
    "stop_video": "stream",
}
# 📌 イベントごとの必須intent
EVENT_INTENTS = {
    "member_join": "guild_members",
    "member_leave": "guild_members",
    "member_update": "guild_members",
    "message": "guild_messages",
    "message_edit": "guild_messages",
    "message_delete": "guild_messages",
    "reaction_add": "guild_reactions",
    "reaction_remove": "guild_reactions",
    "voice_state": "guild_voice_states",
    "channel_create": "guilds",
    "channel_delete": "guilds",
    "channel_update": "guilds",
    "role_create": "guilds",
    "role_delete": "guilds",
    "role_update": "guilds",
    "guild_join": "guilds",
    "guild_leave": "guilds",
    "playback_end": "guild_voice_states",
    "message_bulk_delete": "guild_messages",
    "thread_create": "guilds",
    "thread_delete": "guilds",
    "thread_update": "guilds",
    "thread_member_join": "guild_members",
    "thread_member_leave": "guild_members",
    "invite_create": "guild_invites",
    "invite_delete": "guild_invites",
    "emoji_update": "guild_emojis_and_stickers",
    "sticker_update": "guild_emojis_and_stickers",
    "presence_update": "guild_presences",
    "typing_start": "guild_typing",
    "webhook_update": "guild_webhooks",
    "scheduled_event_create": "guild_scheduled_events",
    "scheduled_event_update": "guild_scheduled_events",
    "scheduled_event_delete": "guild_scheduled_events",
    "scheduled_event_start": "guild_scheduled_events",
    "scheduled_event_end": "guild_scheduled_events",
    "automod_rule_create": "auto_moderation_configuration",
    "automod_rule_update": "auto_moderation_configuration",
    "automod_rule_delete": "auto_moderation_configuration",
    "automod_execution": "auto_moderation_execution",
    "audit_log_create": "guild_moderation",
    "transcription": "guild_voice_states",
    "recording_end": "guild_voice_states",
}
# 📌 サーバー内が保証される文脈
GUILD_CONTEXTS = {
    "schedule",
    "member_join", "member_leave", "member_update", "reaction_add",
    "reaction_remove", "voice_state", "channel_create", "channel_delete",
    "channel_update", "role_create", "role_delete", "role_update",
    "guild_join", "guild_leave", "playback_end",
    "message_bulk_delete", "thread_create", "thread_delete",
    "thread_update", "thread_member_join", "thread_member_leave",
    "invite_create", "invite_delete", "emoji_update",
    "sticker_update", "presence_update", "webhook_update",
    "scheduled_event_create", "scheduled_event_update",
    "scheduled_event_delete", "scheduled_event_start",
    "scheduled_event_end", "automod_rule_create",
    "automod_rule_update", "automod_rule_delete",
    "automod_execution", "audit_log_create",
    "transcription", "recording_end",
}

# 📌 音声操作と再生できる拡張子
VOICE_ACTIONS = {
    "join_voice", "leave_voice", "play", "speak",
    "pause_playback", "resume_playback", "stop_playback",
    "start_recording", "stop_recording",
    "start_video", "stop_video",
}
AUDIO_EXTENSIONS = {".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac",
                    ".webm"}
VIDEO_EXTENSIONS = {".mp4", ".mov", ".webm", ".mkv"}

_COMMAND_NAME = re.compile(r"^[a-z0-9_-]{1,32}$")
_TOKEN_LIKE = re.compile(
    r"(?:[A-Za-z0-9_-]{24,}\.[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{27,}"
    r"|mfa\.[A-Za-z0-9_-]{20,})"
)

_TYPE_NAMES_JA = {
    "string": "文字列",
    "number": "数値",
    "boolean": "真偽値",
    "member": "メンバー",
    "channel": "チャンネル",
    "guild": "サーバー",
    "message": "メッセージ",
    "interaction": "インタラクション",
    "bot": "Bot",
    "component": "部品",
    "role": "ロール",
    "user": "ユーザー",
    "mentionable": "メンション対象",
    "attachment": "添付ファイル",
    "reaction": "リアクション",
    "voice_state": "VC状態",
    "voice": "音声",
    "track": "再生中の曲",
    "poll": "投票",
    "thread": "スレッド",
    "invite": "招待",
    "emoji": "絵文字",
    "sticker": "ステッカー",
    "presence": "プレゼンス",
    "scheduled_event": "スケジュールイベント",
    "automod_rule": "AutoModルール",
    "automod_execution": "AutoMod実行",
    "audit_log_entry": "監査ログ",
    "webhook": "Webhook",
    "forum_tag": "フォーラムタグ",
    "stage_instance": "ステージ",
    "soundboard_sound": "サウンドボード音声",
    "file": "ファイル",
    "recording": "録音",
    "transcript": "文字起こし",
    "none": "値なし",
    "unknown": "不明",
    "list": "リスト",
    "record": "辞書（レコード）",
    "dict": "辞書",
    "datetime": "日時",
    "store_guild": "サーバーの保存領域",
    "store_member": "メンバーの保存領域",
    "store_global": "全体の保存領域",
}


# 📌 選択メニューの種類とチャンネル種別
SELECT_KINDS = {"string", "user", "role", "channel", "mentionable"}
CHANNEL_TYPES = {
    "text", "voice", "category", "news", "stage_voice", "forum",
    "media", "public_thread", "private_thread", "news_thread",
}
MODAL_FIELD_KINDS = {
    "text", "select", "user_select", "role_select", "channel_select",
    "mentionable_select", "file_upload",
}
MENTION_KINDS = {"users", "roles", "everyone", "replied_user"}
# 💡 モーダル内ファイルの既定上限（10MB）。宣言で下げられる
MODAL_FILE_DEFAULT_MAX_SIZE = 10_000_000
MODAL_FILE_MAX_SIZE = 25_000_000


def _modal_value_type(field_decl: ast.ModalField) -> str:
    """モーダル送信値の型。複数選択はリストになる。"""
    if field_decl.kind == "text":
        return "string"
    single = {
        "select": "string", "user_select": "member",
        "role_select": "role", "channel_select": "channel",
        "mentionable_select": "mentionable",
        "file_upload": "attachment",
    }.get(field_decl.kind, "string")
    max_values = field_decl.max_values
    if max_values is None:
        max_values = 1
    return single if max_values == 1 else "list"


def _literal_number(expr: object) -> float | None:
    """固定の数値式なら値を返す（remind の上限検査用）。"""
    if isinstance(expr, ast.Literal) and isinstance(
            expr.value, (int, float)) and not isinstance(
            expr.value, bool):
        return float(expr.value)
    if isinstance(expr, ast.Binary) and expr.op == "*":
        left = _literal_number(expr.left)
        right = _literal_number(expr.right)
        if left is not None and right is not None:
            return left * right
    if isinstance(expr, ast.Unary) and expr.op == "-":
        value = _literal_number(expr.operand)
        return -value if value is not None else None
    return None


# 📌 組み込み関数名（リファレンスと補完でも使う）
BUILTIN_NAMES = frozenset({
    "random_int", "random_number", "chance", "choice",
    "random_choice", "shuffle", "count", "append", "push",
    "join", "first", "last", "sum", "keys", "store_entries",
    "store_sum", "store_count", "top_members",
    "append_record", "recent_records", "count_records",
    "find_channel", "find_role", "create_role",
    "fetch_message", "fetch_messages", "search_messages",
    "purge_messages",
    "create_channel", "member_store_for", "guild_store_for",
    "find_member", "search_members", "list_members",
    "fetch_member", "create_dm", "open_dm", "role_members",
    "list_roles", "search_roles", "list_channels",
    "search_channels", "list_categories", "create_invite",
    "list_invites", "create_webhook", "list_webhooks",
    "create_thread", "create_forum_post", "list_threads",
    "find_thread", "create_forum_tag", "list_forum_tags",
    "start_stage", "stage_instance",
    "create_scheduled_event", "list_scheduled_events",
    "find_scheduled_event", "fetch_audit_logs",
    "create_automod_rule", "list_automod_rules",
    "create_emoji", "list_emojis", "find_emoji",
    "create_sticker", "list_stickers", "find_sticker",
    "create_soundboard_sound", "list_soundboard_sounds",
    "find_soundboard_sound",
    "local_file", "spoiler_file", "download_attachment",
    "make_image", "process_image", "overlay_image",
    "frame_image", "make_quote_image",
    "image_info", "transcribe_file", "delete_recording",
    "reaction_users",
    "list_reaction_users", "guild_emoji", "emoji_mention",
    "has_permission", "has_any_permission",
    "has_all_permissions", "member_permissions",
    "bot_permissions", "has_role", "has_any_role",
    "has_all_roles", "is_owner", "is_administrator",
    "is_bot_owner", "bot_owner_ids", "env", "env_list",
    "env_set", "env_clear", "env_list_add",
    "env_list_remove", "env_list_reset",
    "list_channel_overwrites", "channel_overwrite",
    "first_attachment",
    "trim", "strip", "lower", "upper", "title_case",
    "capitalize", "reverse_text", "lines", "words",
    "is_blank", "starts_with", "ends_with", "index_of",
    "find_text", "last_index_of", "remove_prefix",
    "remove_suffix", "matches", "count_text", "replace",
    "split", "substring", "slice_text", "repeat_text",
    "pad_left", "pad_right", "truncate_text",
    "parse_number", "to_number", "to_text", "to_string",
    "format_number", "values", "dict_values", "entries",
    "dict_entries", "dict_get", "get_value", "dict_set",
    "set_value", "dict_remove", "remove_key", "delete_key",
    "dict_has", "has_key", "dict_merge", "merge_records",
    "merge", "dict_from_entries", "range", "enumerate",
    "sort_list", "sorted_list", "reverse_list",
    "reversed_list", "unique_list", "unique",
    "now", "now_text", "today", "current_time", "timestamp",
    "date_parts", "parse_datetime", "format_datetime",
    "add_seconds", "add_minutes", "add_hours", "add_days",
    "seconds_between", "minutes_between", "hours_between",
    "days_between", "is_before", "is_after", "weekday",
    "weekday_name", "is_today", "time_until",
    "duration_text", "http_get", "http_post", "http_put",
    "http_patch", "http_delete", "http_head",
    "http_request", "schedule_reminder", "cancel_reminder",
    "list_reminders", "reminder_count",
    "session_set", "session_get", "session_exists",
    "session_delete", "session_keys", "invite_join",
    "invite_leave", "invite_snapshot", "invite_stats",
    "invite_stats_for", "tts_speakers", "run_external",
    "replace_dict", "apply_dictionary", "round_number",
    "floor_number", "ceil_number", "percent",
    "format_percent", "clamp_number", "abs_number",
    "min_number", "max_number",
})


@dataclass(slots=True)
class CheckResult:
    warnings: list[str] = field(default_factory=list)


# 📌 アクション引数の型（名前と型の対応表）
_ACTION_ARG_TYPES = {k: tuple(v) for k, v in {
    "kick": ["member"], "ban": ["member"], "unban": ["user"],
    "timeout": ["member"], "remove_timeout": ["member"],
    "add_role": ["member", "role"],
    "remove_role": ["member", "role"],
    "delete_role": ["role"], "delete_channel": ["channel"],
    "rename_channel": ["channel", "string"],
    "set_topic": ["channel", "string"],
    "pin": ["message"], "unpin": ["message"],
    "delete_message": ["message"], "end_poll": ["message"],
    "add_reaction": ["message", "string"],
    "remove_reaction": ["message", "string"],
    "clear_reactions": ["message"], "send_dm": ["member"],
    "join_voice": ["channel"], "leave_voice": [],
    "play": ["string"], "speak": ["string"],
    "pause_playback": [], "resume_playback": [],
    "stop_playback": [],
    "set_nickname": ["member", "string"],
    "edit_role": ["role"],
    "edit_channel": ["channel"],
    "set_channel_overwrite": ["channel", "role"],
    "clear_channel_overwrite": ["channel", "role"],
    "delete_invite": ["invite"],
    "delete_webhook": ["webhook"],
    "edit_webhook": ["webhook"],
    "send_webhook": ["webhook"],
    "join_thread": ["thread"], "leave_thread": ["thread"],
    "add_thread_member": ["thread", "member"],
    "remove_thread_member": ["thread", "member"],
    "archive_thread": ["thread"],
    "unarchive_thread": ["thread"],
    "lock_thread": ["thread"], "unlock_thread": ["thread"],
    "edit_thread": ["thread"], "delete_thread": ["thread"],
    "add_thread_tags": ["thread", "list"],
    "remove_thread_tags": ["thread", "list"],
    "set_thread_tags": ["thread", "list"],
    "crosspost": ["message"],
    "edit_stage": ["stage_instance"],
    "end_stage": ["stage_instance"],
    "invite_speaker": ["member"],
    "move_to_audience": ["member"],
    "edit_scheduled_event": ["scheduled_event"],
    "delete_scheduled_event": ["scheduled_event"],
    "start_scheduled_event": ["scheduled_event"],
    "end_scheduled_event": ["scheduled_event"],
    "cancel_scheduled_event": ["scheduled_event"],
    "edit_automod_rule": ["automod_rule"],
    "delete_automod_rule": ["automod_rule"],
    "edit_guild": ["guild"],
    "edit_emoji": ["emoji"], "delete_emoji": ["emoji"],
    "edit_forum_tag": ["forum_tag"],
    "delete_forum_tag": ["forum_tag"],
    "edit_sticker": ["sticker"],
    "delete_sticker": ["sticker"],
    "edit_soundboard_sound": ["soundboard_sound"],
    "delete_soundboard_sound": ["soundboard_sound"],
    "play_soundboard_sound": ["channel", "soundboard_sound"],
    "mute_member": ["member"], "unmute_member": ["member"],
    "deafen_member": ["member"],
    "undeafen_member": ["member"],
    "move_member": ["member", "channel"],
    "disconnect_member": ["member"],
    "remove_user_reaction": ["message", "string", "member"],
    "clear_reaction": ["message", "string"],
    "edit_channel_overwrite": ["channel", "role"],
    "sync_channel_permissions": ["channel"],
    "lock_channel": ["channel"],
    "unlock_channel": ["channel"],
    "send_sticker": ["channel", "sticker"],
    "start_recording": [], "stop_recording": [],
    "start_video": ["string"], "stop_video": [],
}.items()}


# 📌 アクションで書けるオプション（名前と項目の対応表）
_ACTION_ALLOWED_OPTIONS = {k: frozenset(v) for k, v in {
    "kick": {"reason"}, "ban": {"reason", "delete_days"},
    "unban": {"reason"},
    "timeout": {"reason", "minutes", "hours", "days"},
    "remove_timeout": {"reason"}, "delete_role": {"reason"},
    "delete_channel": {"reason"}, "rename_channel": {"reason"},
    "set_topic": {"reason"}, "add_role": {"reason"},
    "remove_role": {"reason"},
    "delete_message": {"delay"},
    "play": {"volume", "loop"},
    "speak": {"speaker", "rate", "volume"},
    "set_nickname": {"reason"},
    "edit_role": {"name", "color", "position", "hoist",
                  "mentionable", "permissions", "reason"},
    "edit_channel": {"name", "topic", "category", "position",
                     "slowmode", "nsfw", "reason",
                     "default_sort_order", "default_layout",
                     "require_tag", "default_thread_slowmode",
                     "default_reaction_emoji"},
    "set_channel_overwrite": {"allow", "deny", "reason"},
    "clear_channel_overwrite": {"reason"},
    "delete_invite": {"reason"},
    "delete_webhook": {"reason"},
    "edit_webhook": {"name", "reason"},
    "send_webhook": {"username", "avatar_url"},
    "join_thread": {"reason"}, "leave_thread": {"reason"},
    "add_thread_member": {"reason"},
    "remove_thread_member": {"reason"},
    "archive_thread": {"reason"},
    "unarchive_thread": {"reason"},
    "lock_thread": {"reason"}, "unlock_thread": {"reason"},
    "edit_thread": {"name", "archived", "locked",
                    "invitable", "pinned", "slowmode",
                    "auto_archive_minutes", "tags", "reason"},
    "delete_thread": {"reason"},
    "add_thread_tags": {"reason"},
    "remove_thread_tags": {"reason"},
    "set_thread_tags": {"reason"},
    "crosspost": {"reason"},
    "edit_stage": {"topic", "privacy", "reason"},
    "end_stage": {"reason"},
    "invite_speaker": {"reason"},
    "move_to_audience": {"reason"},
    "edit_scheduled_event": {
        "name", "description", "channel", "location",
        "start_at", "end_at", "entity_type", "privacy",
        "image", "clear_image", "reason"},
    "delete_scheduled_event": {"reason"},
    "start_scheduled_event": {"reason"},
    "end_scheduled_event": {"reason"},
    "cancel_scheduled_event": {"reason"},
    "edit_automod_rule": {
        "name", "enabled", "keywords", "regex_patterns",
        "presets", "allow_list", "mention_limit",
        "mention_raid_protection", "actions",
        "alert_channel", "timeout_minutes",
        "custom_message", "exempt_roles",
        "exempt_channels", "event_type", "reason"},
    "delete_automod_rule": {"reason"},
    "edit_guild": {
        "name", "description", "icon", "banner",
        "clear_icon", "clear_banner",
        "splash", "discovery_splash",
        "clear_splash", "clear_discovery_splash",
        "system_channel_flags", "afk_channel",
        "afk_timeout", "system_channel", "rules_channel",
        "public_updates_channel", "preferred_locale",
        "verification_level", "default_notifications",
        "explicit_content_filter", "premium_progress_bar",
        "reason"},
    "edit_emoji": {"name", "roles", "reason"},
    "delete_emoji": {"reason"},
    "edit_sticker": {"name", "description", "emoji",
                     "reason"},
    "delete_sticker": {"reason"},
    "edit_soundboard_sound": {"name", "volume", "emoji",
                              "reason"},
    "delete_soundboard_sound": {"reason"},
    "edit_forum_tag": {"name", "emoji", "moderated",
                       "reason"},
    "delete_forum_tag": {"reason"},
    "play_soundboard_sound": {"reason"},
    "join_voice": {"listen", "reason"},
    "mute_member": {"reason"}, "unmute_member": {"reason"},
    "deafen_member": {"reason"},
    "undeafen_member": {"reason"},
    "move_member": {"reason"},
    "disconnect_member": {"reason"},
    "edit_channel_overwrite": {
        "allow", "deny", "neutral", "reason"},
    "sync_channel_permissions": {"reason"},
    "lock_channel": {"reason"}, "unlock_channel": {"reason"},
    "start_recording": {
        "consent_notice", "notice_channel", "max_seconds",
        "language", "transcribe", "keep_recording"},
    "stop_recording": {"transcribe", "keep_recording"},
    "start_video": {"loop"},
    "stop_video": set(),
}.items()}


class Checker:
    """プログラムを検査する。"""

    def __init__(self, program: ast.Program) -> None:
        self.program = program
        self.warnings: list[str] = []
        self.component_ids: dict[str, list[tuple[str, int, bool]]] = {
            "button": [], "select": []}
        self.modal_ids: set[str] = set()
        self.store_decls: dict[str, ast.StoreDecl] = {}
        self.function_decls: dict[str, ast.FunctionDecl] = {}
        self.history_decls: dict[str, ast.HistoryDecl] = {}
        self.reminder_decls: dict[str, ast.ReminderDecl] = {}
        self._loop_depth = 0
        self._in_function = False
        # 💡 検査中の宣言の実行者権限（permission だけ）。
        # 本体検査へ渡す権限集合は bot_permission との合併で、
        # administrator 付与と関数伝播だけ実行者側で判定する
        self._actor_permissions: frozenset = frozenset()
        self._actor_bot_owner_only = False
        self._uses_bot_owner = False
        self._current_filename = program.filename

    def error(self, message: str, line: int) -> SabaError:
        return SabaError(
            message, line,
            self._current_filename or self.program.filename)

    def check(self) -> CheckResult:
        program = self.program
        if program.bot is None:
            raise self.error("bot 宣言が必要です。", 1)
        bot = program.bot
        if not bot.name.strip():
            raise self.error("bot の名前が空です。", bot.line)
        seen_intents: set[str] = set()
        for intent in bot.intents:
            if intent not in KNOWN_INTENTS:
                raise self.error(
                    f"知らない intent {intent} です。"
                    + suggestion_suffix(intent, KNOWN_INTENTS),
                    bot.line)
            if intent in seen_intents:
                raise self.error(f"intent {intent} が重なっています。", bot.line)
            seen_intents.add(intent)
        self._warn_token_like(bot.name, bot.line)
        self._check_bot_settings(bot)
        resolve_commands(program)

        if len(set(program.extensions)) != len(program.extensions):
            raise self.error(
                "extension 名が重なっています。", bot.line)
        if (not program.handlers and not program.all_commands()
                and not program.schedules and not program.reminders):
            raise self.error(
                "on ハンドラ、command、schedule、reminder の"
                "どれかが1つ以上必要です。", bot.line
            )

        self._check_stores()
        self._check_histories()
        self._check_functions()
        self._check_modals()
        seen_handlers: set[tuple[str, str | None]] = set()
        for handler in program.handlers:
            if (handler.event not in CONTEXTS
                    or handler.event in {"command", "prefix_command"}):
                raise self.error(
                    f"on {handler.event} は使えません。"
                    + suggestion_suffix(
                        handler.event,
                        [name for name in CONTEXTS
                         if name not in {"command", "prefix_command"}])
                    + "使えるイベントは "
                    + "、".join(
                        f"on {name}" for name in CONTEXTS
                        if name not in {"command", "prefix_command"})
                    + " です。",
                    handler.line,
                )
            self._check_declared_permissions(handler)
            if handler.bot_owner_only:
                self._uses_bot_owner = True
                if not ({"member", "author"}
                        & set(CONTEXTS[handler.event])):
                    raise self.error(
                        f"on {handler.event} には bot_owner_only を"
                        "書けません（実行者がいないイベントです）。",
                        handler.line)
            required_intent = EVENT_INTENTS.get(handler.event)
            if required_intent and required_intent not in bot.intents:
                raise self.error(
                    f"on {handler.event} には bot 宣言の intents に "
                    f"{required_intent} が必要です。",
                    handler.line,
                )
            if handler.event in {"button", "select", "modal"}:
                if not handler.target_id:
                    raise self.error(
                        f"on {handler.event} には部品IDが必要です。",
                        handler.line)
            elif handler.target_id:
                raise self.error(
                    f"on {handler.event} には部品IDを書けません。",
                    handler.line)
            key = (handler.event, handler.target_id)
            if key in seen_handlers:
                raise self.error("同じハンドラが重なっています。", handler.line)
            seen_handlers.add(key)
            scope = dict(CONTEXTS[handler.event])
            self._inject_store_scope(scope)
            if handler.event == "modal":
                modal = next((m for m in program.modals
                              if m.id == handler.target_id), None)
                if modal is None:
                    raise self.error(
                        f"モーダル {handler.target_id} が宣言されていません。"
                        + suggestion_suffix(
                            handler.target_id or "", self.modal_ids),
                        handler.line)
                for field_decl in modal.fields:
                    scope[field_decl.name] = _modal_value_type(field_decl)
                    if field_decl.kind != "text":
                        scope[f"{field_decl.name}_values"] = "list"
            self._check_declared_body(
                handler, handler.body, scope, handler.event,
                handler.guild_only)

        self._check_all_commands()

        self._check_schedules()
        self._check_reminders()

        self._check_component_handlers(seen_handlers)
        if self._uses_bot_owner and not owner_configured(program):
            self.warnings.append(
                "bot_owner_only / is_bot_owner を使っていますが、"
                "bot 宣言に owner_id も owner_env もありません。"
                "このままでは誰もBotオーナーになれません。")
        return CheckResult(warnings=self.warnings)

    # 📌 宣言つき本体の検査
    def _check_declared_body(self, decl: object, body: list,
                             scope: dict[str, str], context: str,
                             guild_only: bool) -> None:
        """permission と bot_permission の合併で本体を検査する。

        危険な操作はどちらかの宣言で守られる。実行者側の
        判定が要る箇所のため、permission だけを別に保持する。
        """
        previous_permissions = self._actor_permissions
        previous_owner_only = self._actor_bot_owner_only
        self._actor_permissions = frozenset(
            decl.permissions)  # type: ignore[attr-defined]
        self._actor_bot_owner_only = bool(
            decl.bot_owner_only)  # type: ignore[attr-defined]
        if decl.bot_owner_only:  # type: ignore[attr-defined]
            self._uses_bot_owner = True
        try:
            self._check_body(
                body, scope, context,
                frozenset(decl.permissions)  # type: ignore[attr-defined]
                | frozenset(
                    decl.bot_permissions),  # type: ignore[attr-defined]
                guild_only)
        finally:
            self._actor_permissions = previous_permissions
            self._actor_bot_owner_only = previous_owner_only

    # 📌 store 検査
    def _check_stores(self) -> None:
        for decl in self.program.stores:
            if decl.scope in self.store_decls:
                raise self.error(
                    f"store {decl.scope} が重なっています。", decl.line)
            self.store_decls[decl.scope] = decl
            if not decl.fields:
                raise self.error(
                    f"store {decl.scope} には項目が1つ以上必要です。",
                    decl.line)
            if len(decl.fields) > 100:
                raise self.error(
                    "store の項目は100件までです。", decl.line)
            seen: set[str] = set()
            for field_decl in decl.fields:
                if field_decl.name in seen:
                    raise self.error(
                        f"store の項目 {field_decl.name} が重なっています。",
                        field_decl.line)
                seen.add(field_decl.name)
                if field_decl.type_name not in STORE_TYPES:
                    raise self.error(
                        f"知らない store の型 {field_decl.type_name} です。"
                        + suggestion_suffix(
                            field_decl.type_name, STORE_TYPES)
                        + "store の型は string、number、boolean、dict "
                        "のどれかです（例: data: dict default {}）。",
                        field_decl.line)
                if not field_decl.has_default:
                    raise self.error(
                        f"store の項目 {field_decl.name} には default が"
                        "必要です。", field_decl.line)
                value = field_decl.default
                ok = {
                    "string": isinstance(value, str),
                    "number": isinstance(value, (int, float))
                    and not isinstance(value, bool),
                    "boolean": isinstance(value, bool),
                    "dict": isinstance(value, dict),
                }[field_decl.type_name]
                if not ok:
                    raise self.error(
                        f"store の項目 {field_decl.name} の default が"
                        "型と合っていません。", field_decl.line)
                if isinstance(value, str):
                    if len(value) > 4000:
                        raise self.error(
                            "store の文字列は4000文字以内にしてください。",
                            field_decl.line)
                    self._warn_token_like(value, field_decl.line)
                if field_decl.type_name == "dict":
                    # 💡 既定値も保存時と同じ上限で検査する
                    from .store import validate_store_value
                    try:
                        validate_store_value(
                            field_decl, value, field_decl.line,
                            self._current_filename)
                    except SabaError as exc:
                        raise self.error(
                            exc.message, field_decl.line) from exc

    # 📌 履歴検査
    def _check_histories(self) -> None:
        for decl in self.program.histories:
            if decl.name in self.history_decls:
                raise self.error(
                    f"history {decl.name} が重なっています。", decl.line)
            self.history_decls[decl.name] = decl
            if not 1 <= decl.limit <= 100000:
                raise self.error(
                    "history の limit は1〜100000にしてください。",
                    decl.line)

    # 📌 関数検査
    def _check_functions(self) -> None:
        builtin_names = BUILTIN_NAMES
        for decl in self.program.functions:
            if decl.name in self.function_decls:
                raise self.error(
                    f"関数 {decl.name} が重なっています。", decl.line)
            if decl.name in builtin_names:
                raise self.error(
                    f"関数名 {decl.name} は組み込みと重なっています。",
                    decl.line)
            self.function_decls[decl.name] = decl
        for decl in self.program.functions:
            self._check_declared_permissions(decl)
            if len(decl.params) > 10:
                raise self.error(
                    "関数の引数は10個までです。", decl.line)
            # 💡 関数は文脈変数と引数だけを見る
            scope: dict[str, str] = {
                "bot": "bot", "guild": "guild", "member": "member",
                "author": "member", "channel": "channel",
                "message": "message", "interaction": "interaction",
                "voice": "voice", "thread": "thread",
                "invite": "invite", "webhook": "webhook",
                "event": "scheduled_event",
                "scheduled_event": "scheduled_event",
                "rule": "automod_rule", "entry": "audit_log_entry",
                "emoji": "emoji", "sticker": "sticker",
                "tag": "forum_tag", "stage": "stage_instance",
                "sound": "soundboard_sound",
            }
            seen: set[str] = set()
            for param_name, type_name in decl.params:
                if param_name in seen:
                    raise self.error(
                        f"引数 {param_name} が重なっています。", decl.line)
                seen.add(param_name)
                if type_name not in PARAM_TYPES:
                    raise self.error(
                        f"知らない引数の型 {type_name} です。"
                        + suggestion_suffix(type_name, PARAM_TYPES),
                        decl.line)
                scope[param_name] = (
                    "record" if type_name in {"dict", "datetime"}
                    else type_name)
            self._inject_store_scope(scope)
            self._in_function = True
            try:
                self._check_declared_body(
                    decl, decl.body, scope, "function",
                    decl.guild_only)
            finally:
                self._in_function = False

    def _inject_store_scope(self, scope: dict[str, str]) -> None:
        # 💡 文脈にある対象の保存領域だけを使えるようにする
        if "global" in self.store_decls:
            scope["global_store"] = "store_global"
        if "guild" in self.store_decls and "guild" in scope:
            scope["guild_store"] = "store_guild"
        if "member" in self.store_decls and (
                "member" in scope or "author" in scope):
            scope["member_store"] = "store_member"

    # 📌 schedule 検査
    def _check_schedules(self) -> None:
        seen: set[str] = set()
        for decl in self.program.schedules:
            if decl.name in seen:
                raise self.error(
                    f"schedule {decl.name} が重なっています。", decl.line)
            seen.add(decl.name)
            self._check_declared_permissions(decl)
            if decl.bot_owner_only:
                raise self.error(
                    "schedule には bot_owner_only を書けません"
                    "（実行者がいないためです）。", decl.line)
            if decl.kind == "daily":
                if parse_daily_time(decl.time_text) is None:
                    raise self.error(
                        'daily at は "07:00" のような HH:MM 形式で'
                        "書いてください。", decl.line)
                if load_timezone(decl.timezone_name) is None:
                    raise self.error(
                        f"知らない timezone {decl.timezone_name} です。"
                        + suggestion_suffix(
                            decl.timezone_name, _available_timezones())
                        + '例: "Asia/Tokyo"', decl.line)
            else:
                if not 60 <= decl.interval_seconds <= 7 * 86400:
                    raise self.error(
                        "every の間隔は1分〜7日にしてください。",
                        decl.line)
            if decl.per_guild:
                scope = {"guild": "guild", "bot": "bot", "voice": "voice"}
                context = "schedule"
            else:
                scope = {"bot": "bot"}
                context = "schedule_global"
            self._inject_store_scope(scope)
            self._check_declared_body(
                decl, decl.body, scope, context, decl.per_guild)

    # 📌 reminder 検査
    def _check_reminders(self) -> None:
        for decl in self.program.reminders:
            filename = getattr(decl, "filename", None)
            if filename:
                self._current_filename = filename
            if decl.name in self.reminder_decls:
                raise self.error(
                    f"reminder {decl.name} が重なっています。",
                    decl.line)
            if decl.name in self.function_decls:
                raise self.error(
                    f"reminder {decl.name} は関数名と重なっています。",
                    decl.line)
            self.reminder_decls[decl.name] = decl
        for decl in self.program.reminders:
            filename = getattr(decl, "filename", None)
            if filename:
                self._current_filename = filename
            self._check_declared_permissions(decl)
            if decl.bot_owner_only:
                raise self.error(
                    "reminder には bot_owner_only を書けません"
                    "（実行者がいないためです）。", decl.line)
            if len(decl.params) > 10:
                raise self.error(
                    "reminder の引数は10個までです。", decl.line)
            scope: dict[str, str] = {
                "bot": "bot", "guild": "guild", "member": "member",
                "author": "member", "channel": "channel",
                "voice": "voice",
            }
            seen: set[str] = set()
            for param_name, type_name in decl.params:
                if param_name in seen or param_name in scope:
                    raise self.error(
                        f"reminder の引数 {param_name} が"
                        "重なっています。", decl.line)
                seen.add(param_name)
                if type_name not in REMINDER_PARAM_TYPES:
                    raise self.error(
                        f"知らない reminder の引数の型 {type_name} です。"
                        + suggestion_suffix(
                            type_name, REMINDER_PARAM_TYPES)
                        + "reminder の引数には文字列・数値・真偽値・"
                        "リスト・辞書だけ使えます"
                        "（保存して再起動後も使うため）。",
                        decl.line)
                scope[param_name] = (
                    "record" if type_name in {"dict", "datetime"}
                    else type_name)
            self._inject_store_scope(scope)
            self._check_declared_body(
                decl, decl.body, scope, "reminder", decl.guild_only)

    # 📌 モーダル検査
    def _check_modals(self) -> None:
        for modal in self.program.modals:
            if modal.id in self.modal_ids:
                raise self.error(
                    f"モーダル {modal.id} が重なっています。", modal.line)
            self.modal_ids.add(modal.id)
            if not modal.title.strip() or len(modal.title) > 45:
                raise self.error(
                    "モーダルの title は1〜45文字にしてください。", modal.line)
            if not 1 <= len(modal.fields) <= 5:
                raise self.error(
                    "モーダルの field は1〜5件にしてください。", modal.line)
            seen: set[str] = set()
            for field_decl in modal.fields:
                if (field_decl.name in seen
                        or field_decl.name in CONTEXTS["modal"]
                        or f"{field_decl.name}_values" in seen):
                    raise self.error(
                        f"フィールド {field_decl.name} が重なっています。",
                        field_decl.line)
                seen.add(field_decl.name)
                seen.add(f"{field_decl.name}_values")
                self._check_modal_field(field_decl)

    def _check_modal_field(self, field_decl: ast.ModalField) -> None:
        line = field_decl.line
        if not field_decl.label.strip() or len(field_decl.label) > 45:
            raise self.error(
                "フィールドの label は1〜45文字にしてください。", line)
        if len(field_decl.description) > 100:
            raise self.error(
                "フィールドの description は100文字以内にしてください。",
                line)
        if field_decl.kind not in MODAL_FIELD_KINDS:
            raise self.error(
                "フィールドの type は text、select、user_select、"
                "role_select、channel_select、mentionable_select、"
                "file_upload のどれかです。", line)
        self._warn_token_like(field_decl.label, line)
        self._warn_token_like(field_decl.description, line)
        self._warn_token_like(field_decl.placeholder, line)
        if len(field_decl.placeholder) > 100:
            raise self.error(
                "placeholder は100文字以内にしてください。", line)
        # 💡 動的な初期値は表示する文脈の変数で書ける
        if field_decl.default_expr is not None:
            scope = {
                "bot": "bot", "guild": "guild", "member": "member",
                "author": "member", "channel": "channel",
                "message": "message", "interaction": "interaction",
            }
            self._inject_store_scope(scope)
            self._check_expr(field_decl.default_expr, scope, "function")
        if field_decl.kind == "text":
            if field_decl.style not in {"short", "paragraph"}:
                raise self.error(
                    "フィールドの style は short か paragraph です。", line)
            if field_decl.options or field_decl.channel_types:
                raise self.error(
                    "テキスト入力に option / channel_types は"
                    "書けません。", line)
            if (field_decl.min_values is not None
                    or field_decl.max_values is not None
                    or field_decl.max_size is not None
                    or field_decl.extensions):
                raise self.error(
                    "テキスト入力に min_values / max_values / max_size / "
                    "extensions は書けません。", line)
            for value in (field_decl.min_length, field_decl.max_length):
                if value is not None and not 0 <= value <= 4000:
                    raise self.error(
                        "min_length と max_length は0〜4000です。", line)
            if (field_decl.min_length is not None
                    and field_decl.max_length is not None
                    and field_decl.min_length > field_decl.max_length):
                raise self.error(
                    "min_length が max_length より大きくなっています。",
                    line)
            if (field_decl.max_length is not None
                    and len(field_decl.default) > field_decl.max_length):
                raise self.error(
                    "default が max_length を超えています。", line)
            if len(field_decl.default) > 4000:
                raise self.error(
                    "default は4000文字以内にしてください。", line)
            return
        # 💡 選択メニューとファイルアップロード
        if field_decl.style != "short":
            raise self.error(
                "style はテキスト入力だけに書けます。", line)
        if (field_decl.min_length is not None
                or field_decl.max_length is not None):
            raise self.error(
                "min_length / max_length はテキスト入力だけに"
                "書けます。", line)
        min_values = field_decl.min_values
        max_values = field_decl.max_values
        if field_decl.kind == "file_upload":
            if field_decl.placeholder:
                raise self.error(
                    "file_upload に placeholder は書けません。", line)
            if field_decl.options or field_decl.channel_types:
                raise self.error(
                    "file_upload に option / channel_types は"
                    "書けません。", line)
            if field_decl.default or field_decl.default_expr is not None:
                raise self.error(
                    "file_upload に default は書けません。", line)
            if min_values is None:
                min_values = 1 if field_decl.required else 0
            if max_values is None:
                max_values = 1
            if not 0 <= min_values <= 10 or not 1 <= max_values <= 10:
                raise self.error(
                    "file_upload の min_values は0〜10、max_values は"
                    "1〜10です。", line)
            if min_values > max_values:
                raise self.error(
                    "min_values が max_values より大きくなっています。",
                    line)
            if field_decl.required and min_values < 1:
                raise self.error(
                    "required の file_upload は min_values を1以上に"
                    "してください。", line)
            if (field_decl.max_size is not None
                    and not 1 <= field_decl.max_size
                    <= MODAL_FILE_MAX_SIZE):
                raise self.error(
                    "file_upload の max_size は1〜25000000バイトに"
                    "してください。", line)
            for ext in field_decl.extensions:
                if not re.fullmatch(r"[A-Za-z0-9]{1,16}", ext):
                    raise self.error(
                        f"拡張子 {ext} の書き方が正しくありません。",
                        line)
            field_decl.min_values = min_values
            field_decl.max_values = max_values
            return
        if field_decl.max_size is not None or field_decl.extensions:
            raise self.error(
                "max_size / extensions は file_upload だけに書けます。",
                line)
        if min_values is None:
            min_values = 1 if field_decl.required else 0
        if max_values is None:
            max_values = 1
        if not 0 <= min_values <= 25 or not 1 <= max_values <= 25:
            raise self.error(
                "min_values は0〜25、max_values は1〜25です。", line)
        if min_values > max_values:
            raise self.error(
                "min_values が max_values より大きくなっています。", line)
        if field_decl.required and min_values < 1:
            raise self.error(
                "required の選択メニューは min_values を1以上に"
                "してください。", line)
        field_decl.min_values = min_values
        field_decl.max_values = max_values
        if field_decl.kind == "select":
            if field_decl.channel_types:
                raise self.error(
                    "channel_types は channel_select だけに書けます。",
                    line)
            self._check_select_options(
                field_decl.options, line, {}, "function",
                frozenset(), False, persistent=False)
            if max_values > len(field_decl.options):
                raise self.error(
                    "max_values は option の件数以下にしてください。",
                    line)
            defaults = [o for o in field_decl.options if o.default]
            if len(defaults) > max_values:
                raise self.error(
                    "default の option が max_values を超えています。",
                    line)
        else:
            if field_decl.options:
                raise self.error(
                    "対象を選ぶ選択メニューに option は書けません。",
                    line)
            if field_decl.kind == "channel_select":
                for channel_type in field_decl.channel_types:
                    if channel_type not in CHANNEL_TYPES:
                        raise self.error(
                            f"知らないチャンネルの種類 {channel_type} です。"
                            + suggestion_suffix(channel_type, CHANNEL_TYPES)
                            + "使えるのは "
                            + "、".join(sorted(CHANNEL_TYPES))
                            + " です。", line)
            elif field_decl.channel_types:
                raise self.error(
                    "channel_types は channel_select だけに書けます。",
                    line)

    def _check_component_handlers(
            self, seen_handlers: set[tuple[str, str | None]]) -> None:
        for kind, entries in self.component_ids.items():
            for component_id, line, needs_handler in entries:
                if needs_handler and (kind, component_id) not in seen_handlers:
                    raise self.error(
                        f"{kind} {component_id} に対応する "
                        f"on {kind} {component_id} が必要です。", line)
        for event, target_id in seen_handlers:
            if event in {"button", "select"}:
                known = {entry[0] for entry in self.component_ids[event]}
                if target_id not in known:
                    # 💡 永続部品だけの再起動時ハンドラもあり得るため警告に留める
                    self.warnings.append(
                        f"on {event} {target_id} に対応する部品が"
                        "このファイルにありません。")


    # 📌 bot 宣言の追加設定検査
    def _check_bot_settings(self, bot: ast.BotDecl) -> None:
        if bot.prefix is not None:
            self._check_prefix_text(bot.prefix, bot.line)
        if bot.sync_mode not in {"global", "guilds", "manual"}:
            raise self.error(
                "command_sync は global、guilds、manual のどれかです。",
                bot.line)
        seen: set[str] = set()
        for guild_id in bot.sync_guild_ids:
            if not is_guild_id(guild_id):
                raise self.error(
                    "command_sync guilds にはサーバーID"
                    "（17〜20桁の数字）を書いてください。", bot.line)
            if guild_id in seen:
                raise self.error(
                    "command_sync guilds のサーバーIDが重なっています。",
                    bot.line)
            seen.add(guild_id)
        if bot.presence_status:
            self._check_presence_values(
                bot.presence_status, bot.presence_activity,
                bot.presence_text, bot.presence_url, bot.line)
        if bot.voice_recording and (
                "guild_voice_states" not in bot.intents):
            raise self.error(
                "voice_recording enabled には intents に "
                "guild_voice_states が必要です。", bot.line)
        if bot.sync_mode == "guilds" and not bot.sync_guild_ids:
            raise self.error(
                "command_sync guilds にはサーバーIDが必要です。",
                bot.line)
        if load_timezone(bot.timezone_name) is None:
            raise self.error(
                f"知らない timezone {bot.timezone_name} です。"
                + suggestion_suffix(
                    bot.timezone_name, _available_timezones())
                + '例: timezone "Asia/Tokyo"', bot.line)
        if bot.shard_mode not in {"", "auto", "manual"}:
            raise self.error(
                "sharding は auto、manual、off のどれかです。",
                bot.line)
        if bot.shard_mode == "manual" and bot.shard_count is None:
            raise self.error(
                "sharding manual には count が必要です"
                "（例: sharding manual count 4）。", bot.line)
        if bot.shard_count is not None and not (
                1 <= bot.shard_count <= 1024):
            raise self.error(
                "sharding count は1〜1024にしてください。", bot.line)
        if len(set(bot.shard_ids)) != len(bot.shard_ids):
            raise self.error(
                "sharding ids が重なっています。", bot.line)
        for shard_id in bot.shard_ids:
            if shard_id < 0 or (
                    bot.shard_count is not None
                    and shard_id >= bot.shard_count):
                raise self.error(
                    "sharding ids は0以上、count 未満に"
                    "してください。", bot.line)
        if bot.shard_ids and not bot.shard_mode:
            raise self.error(
                "sharding ids は sharding auto / manual と一緒に"
                "書いてください。", bot.line)
        if normalize_level(bot.log_level) is None:
            raise self.error(
                "logging level は debug、info、warn、error の"
                "どれかです。", bot.line)
        if bot.log_format not in LOG_FORMATS:
            raise self.error(
                "logging format は text か json です。", bot.line)
        if len(bot.http_allow_hosts) > 50:
            raise self.error(
                "http allow は50件までです。", bot.line)
        seen_hosts: set[str] = set()
        for host in bot.http_allow_hosts:
            if not valid_allow_host(host):
                raise self.error(
                    f"http allow のホスト {host} が正しく"
                    "ありません（例: allow \"api.example.com\"、"
                    'サブドメインは "*.example.com"）。', bot.line)
            lowered = host.lower()
            if lowered in seen_hosts:
                raise self.error(
                    f"http allow {host} が重なっています。",
                    bot.line)
            seen_hosts.add(lowered)
        if len(bot.http_allow_local) > 50:
            raise self.error(
                "http allow_local は50件までです。", bot.line)
        seen_local: set[tuple[str, int]] = set()
        for entry in bot.http_allow_local:
            parsed_local = parse_allow_local(entry)
            if parsed_local is None:
                raise self.error(
                    f"http allow_local の指定 {entry} が正しく"
                    "ありません。ループバックのホスト:ポートを"
                    '書いてください（例: allow_local '
                    '"127.0.0.1:11434"）。ワイルドカードや'
                    "プライベートLAN・メタデータ宛先は"
                    "書けません。", bot.line)
            if parsed_local in seen_local:
                raise self.error(
                    f"http allow_local {entry} が重なっています。",
                    bot.line)
            seen_local.add(parsed_local)
        if not 0.1 <= bot.http_timeout <= 30:
            raise self.error(
                "http timeout は0.1〜30秒にしてください。",
                bot.line)
        if not 1024 <= bot.http_max_bytes <= 1048576:
            raise self.error(
                "http max_bytes は1024〜1048576にしてください。",
                bot.line)
        if bot.reminder_restart not in {"fire", "skip"}:
            raise self.error(
                "reminder_restart は fire か skip です。", bot.line)
        if len(bot.env_allow) > 50:
            raise self.error(
                "env allow は50件までです。", bot.line)
        seen_env: set[str] = set()
        for name in bot.env_allow:
            problem = env_name_problem(name)
            if problem is not None:
                raise self.error(problem, bot.line)
            if name in seen_env:
                raise self.error(
                    f"env allow {name} が重なっています。", bot.line)
            seen_env.add(name)
        if len(bot.env_override) > 50:
            raise self.error(
                "env override は50件までです。", bot.line)
        seen_override: set[str] = set()
        for name in bot.env_override:
            problem = env_name_problem(name)
            if problem is not None:
                raise self.error(problem, bot.line)
            if name in seen_override:
                raise self.error(
                    f"env override {name} が重なっています。", bot.line)
            seen_override.add(name)
            if name not in seen_env:
                raise self.error(
                    f"env override {name} は env allow にも"
                    "書いてください（例: env { allow "
                    f'"{name}" override "{name}" }}）。'
                    "上書きできるのは、読むことを許可した"
                    "非秘密の設定だけです。", bot.line)
        if bot.owner_env and bot.owner_env in seen_override:
            raise self.error(
                "owner_env の環境変数は env override できません。"
                "Botオーナーの判定は上書きの影響を受けないため、"
                "紛らわしい宣言は弾きます。", bot.line)
        seen_owners: set[str] = set()
        for owner_id in bot.owner_ids:
            if not is_guild_id(owner_id):
                raise self.error(
                    "owner_id にはユーザーID（17〜20桁の数字）を"
                    "書いてください。", bot.line)
            if owner_id in seen_owners:
                raise self.error(
                    "owner_id が重なっています。", bot.line)
            seen_owners.add(owner_id)
        if bot.owner_env:
            problem = env_name_problem(bot.owner_env)
            if problem is not None:
                raise self.error(problem, bot.line)
        if not 1 <= bot.speech_max_chars <= 2000:
            raise self.error(
                "speech max_chars は1〜2000にしてください"
                "（既定は200。環境変数 SABA_TTS_MAX_CHARS でも"
                "上書きできます）。", bot.line)
        if bot.speech_on_exceed not in {"error", "truncate", "split"}:
            raise self.error(
                "speech on_exceed は error、truncate、split の"
                "どれかです。", bot.line)
        if len(bot.external_commands) > 20:
            raise self.error(
                "external_commands allow は20件までです。", bot.line)
        seen_external: set[str] = set()
        for entry in bot.external_commands:
            if not re.fullmatch(r"[a-z][a-z0-9_-]{0,31}", entry.name):
                raise self.error(
                    "external_commands の名前は小文字の英数字、-、_ "
                    "の1〜32文字にしてください。", entry.line)
            if entry.name in seen_external:
                raise self.error(
                    f"external_commands {entry.name} が"
                    "重なっています。", entry.line)
            seen_external.add(entry.name)
            if (not entry.command.strip()
                    or any(ch.isspace() for ch in entry.command)
                    or "\x00" in entry.command):
                raise self.error(
                    "external_commands command には実行ファイルの"
                    "場所を1つだけ書いてください（シェルは使いません。"
                    "引数は run_external のリストで渡します）。",
                    entry.line)
            if not 0.1 <= entry.timeout_seconds <= 60:
                raise self.error(
                    "external_commands timeout は0.1〜60秒に"
                    "してください。", entry.line)
            if not 1024 <= entry.max_output_bytes <= 1048576:
                raise self.error(
                    "external_commands max_output_bytes は"
                    "1024〜1048576にしてください。", entry.line)
            if not 0 <= entry.max_input_bytes <= 1048576:
                raise self.error(
                    "external_commands max_input_bytes は"
                    "0〜1048576にしてください。", entry.line)

    def _check_presence_values(self, status: str, activity: str,
                               text: str, url: str, line: int) -> None:
        if status not in PRESENCE_STATUSES:
            raise self.error(
                "プレゼンスの状態は online、idle、dnd、invisible、"
                "offline のどれかです。", line)
        if activity and activity not in ACTIVITY_TYPES:
            raise self.error(
                "アクティビティは playing、streaming、listening、"
                "watching、competing、custom、none のどれかです。", line)
        if activity and activity != "none" and not text.strip():
            raise self.error(
                "アクティビティの文章が空です。", line)
        if len(text) > 128:
            raise self.error(
                "アクティビティの文章は128文字以内にしてください。", line)
        if activity == "streaming":
            if not url.startswith("https://"):
                raise self.error(
                    "streaming には https の url が必要です"
                    '（例: url "https://twitch.tv/example"）。', line)
        elif url:
            raise self.error(
                "url は streaming のときだけ書けます。", line)
        self._warn_token_like(text, line)

    def _check_prefix_text(self, prefix: str, line: int) -> None:
        if not prefix or len(prefix) > 5 or any(
                ch.isspace() for ch in prefix):
            raise self.error(
                "prefix は空白を含まない1〜5文字にしてください"
                '（例: prefix "!"）。', line)
        if prefix.startswith("/") or prefix.startswith("<@"):
            raise self.error(
                "prefix に / やメンションは使えません。", line)
        self._warn_token_like(prefix, line)

    # 📌 コマンド検査
    def _check_all_commands(self) -> None:
        program = self.program
        # 💡 最上位のスラッシュコマンド名はグループと共通の名前空間
        seen_top: set[str] = set()
        for command in program.commands:
            self._check_command_name(command.name, command.line)
            if command.name in seen_top:
                raise self.error(
                    f"コマンド {command.name} が重なっています。",
                    command.line)
            seen_top.add(command.name)
            self._check_command(command)
        for group in program.command_groups:
            self._check_command_name(group.name, group.line)
            if group.name in seen_top:
                raise self.error(
                    f"コマンド {group.name} が重なっています。",
                    group.line)
            seen_top.add(group.name)
            self._check_group(group)
        if len(seen_top) > 100:
            raise self.error(
                "スラッシュコマンドは100件までです。",
                program.bot.line if program.bot else 1)
        # 💡 コンテキストメニューは種類ごとに名前が重ならないこと
        for kind in ("context_user", "context_message"):
            seen: set[str] = set()
            for command in program.context_menus:
                if command.kind != kind:
                    continue
                if command.name in seen:
                    raise self.error(
                        f"コンテキストメニュー {command.name} が"
                        "重なっています。", command.line)
                seen.add(command.name)
                self._check_command(command)
            if len(seen) > 15:
                raise self.error(
                    "コンテキストメニューは種類ごとに15件までです。",
                    program.bot.line if program.bot else 1)
        # 💡 プレフィックスコマンドは名前と別名が重ならないこと
        seen_prefix: set[str] = set()
        for command in program.prefix_commands:
            self._check_command_name(command.name, command.line)
            for alias in [command.name, *command.aliases]:
                self._check_command_name(alias, command.line)
                if alias in seen_prefix:
                    raise self.error(
                        f"プレフィックスコマンド {alias} が"
                        "重なっています。", command.line)
                seen_prefix.add(alias)
            self._check_command(command)

    def _check_command_name(self, name: str, line: int) -> None:
        if not _COMMAND_NAME.match(name):
            raise self.error(
                "コマンド名は小文字の英数字、-、_ の1〜32文字に"
                "してください。", line)

    def _check_group(self, group: ast.CommandGroup) -> None:
        if not group.description.strip():
            raise self.error(
                f"command_group {group.name} には description が"
                "必要です。", group.line)
        if len(group.description) > 100:
            raise self.error(
                "description は100文字以内にしてください。", group.line)
        self._warn_token_like(group.description, group.line)
        self._check_declared_permissions(group)
        self._check_command_settings(group)
        self._check_localizations(group, name_is_command=True)
        children = len(group.commands) + len(group.groups)
        if children == 0:
            raise self.error(
                f"command_group {group.name} には command が"
                "1つ以上必要です。", group.line)
        if children > 25:
            raise self.error(
                "command_group の中身は25件までです。", group.line)
        seen: set[str] = set()
        for command in group.commands:
            self._check_command_name(command.name, command.line)
            if command.name in seen:
                raise self.error(
                    f"コマンド {command.qualified_name} が"
                    "重なっています。", command.line)
            seen.add(command.name)
            self._check_command(command)
        for subgroup in group.groups:
            self._check_command_name(subgroup.name, subgroup.line)
            if subgroup.name in seen:
                raise self.error(
                    f"コマンド {subgroup.qualified_name} が"
                    "重なっています。", subgroup.line)
            seen.add(subgroup.name)
            self._check_group(subgroup)

    def _check_command_settings(self, target: object) -> None:
        """contexts / installs / guilds / cooldown の共通検査。"""
        line = target.line  # type: ignore[attr-defined]
        contexts = target.contexts  # type: ignore[attr-defined]
        installs = target.installs  # type: ignore[attr-defined]
        guild_ids = target.guild_ids  # type: ignore[attr-defined]
        if contexts is not None:
            if not contexts or len(set(contexts)) != len(contexts):
                raise self.error(
                    "contexts は重ならないよう1つ以上書いてください。",
                    line)
            for context in contexts:
                if context not in CONTEXT_NAMES:
                    raise self.error(
                        f"知らない実行文脈 {context} です。"
                        + suggestion_suffix(context, CONTEXT_NAMES)
                        + "使えるのは "
                        "guild、bot_dm、private_channel です。", line)
            if (target.guild_only  # type: ignore[attr-defined]
                    and contexts != ["guild"]):
                raise self.error(
                    "guild_only と contexts が食い違っています。"
                    "どちらかだけ書いてください。", line)
        if installs is not None:
            if not installs or len(set(installs)) != len(installs):
                raise self.error(
                    "installs は重ならないよう1つ以上書いてください。",
                    line)
            for install in installs:
                if install not in INSTALL_NAMES:
                    raise self.error(
                        f"知らないインストール種別 {install} です。"
                        + suggestion_suffix(install, INSTALL_NAMES)
                        + "使えるのは guild、user です。", line)
        effective_installs = installs if installs is not None else ["guild"]
        if (contexts is not None and "private_channel" in contexts
                and "user" not in effective_installs):
            raise self.error(
                "private_channel で使うには installs に user が"
                "必要です（ユーザーインストール）。", line)
        seen_guilds: set[str] = set()
        for guild_id in guild_ids:
            if not is_guild_id(guild_id):
                raise self.error(
                    "guilds にはサーバーID（17〜20桁の数字）を"
                    "書いてください。", line)
            if guild_id in seen_guilds:
                raise self.error(
                    "guilds のサーバーIDが重なっています。", line)
            seen_guilds.add(guild_id)
        if guild_ids and "user" in effective_installs:
            raise self.error(
                "guilds で指定したサーバー専用コマンドは、"
                "ユーザーインストールでは使えません。", line)
        if guild_ids and contexts is not None and contexts != ["guild"]:
            raise self.error(
                "guilds で指定したコマンドの contexts は guild "
                "だけにしてください。", line)
        channel_ids = target.channel_ids  # type: ignore[attr-defined]
        if len(channel_ids) > 100:
            raise self.error(
                "only_in_channels は100件までです。", line)
        seen_channels: set[str] = set()
        for channel_id in channel_ids:
            if not is_guild_id(channel_id):
                raise self.error(
                    "only_in_channels にはチャンネルID"
                    "（17〜20桁の数字）を書いてください。", line)
            if channel_id in seen_channels:
                raise self.error(
                    "only_in_channels のチャンネルIDが"
                    "重なっています。", line)
            seen_channels.add(channel_id)
        channel_env = target.channel_env  # type: ignore[attr-defined]
        if channel_env:
            problem = env_name_problem(channel_env)
            if problem is not None:
                raise self.error(problem, line)
            bot = self.program.bot
            if bot is None or channel_env not in bot.env_allow:
                raise self.error(
                    f"only_in_channel_env の環境変数 {channel_env} は"
                    "bot 宣言の env allow にありません。bot 宣言へ "
                    f'env {{ allow "{channel_env}" }} のように'
                    "許可してください。", line)
        seconds = target.cooldown_seconds  # type: ignore[attr-defined]
        if seconds is not None:
            if not 1 <= seconds <= 7 * 86400:
                raise self.error(
                    "cooldown は1秒〜7日にしてください。", line)
            if (target.cooldown_scope  # type: ignore[attr-defined]
                    not in COOLDOWN_SCOPES):
                raise self.error(
                    "cooldown の per は user、guild、channel、global "
                    "のどれかです。", line)
            if not (1 <= target.cooldown_rate  # type: ignore[attr-defined]
                    <= 100):
                raise self.error(
                    "cooldown の rate は1〜100にしてください。", line)

    def _check_localizations(self, target: object, *,
                             name_is_command: bool = False,
                             name_allows_space: bool = False) -> None:
        line = target.line  # type: ignore[attr-defined]
        for locale, text in (
                target.name_localizations  # type: ignore[attr-defined]
                .items()):
            if locale not in LOCALES:
                raise self.error(
                    f"知らないロケール {locale} です。"
                    + suggestion_suffix(locale, LOCALES)
                    + "例: ja、en-US、zh-CN", line)
            if not text.strip() or len(text) > 32:
                raise self.error(
                    "name_localization は1〜32文字にしてください。", line)
            if name_is_command and not name_allows_space:
                if any(ch.isspace() for ch in text):
                    raise self.error(
                        "コマンド名の多言語化に空白は使えません。", line)
                if text != text.lower():
                    raise self.error(
                        "コマンド名の多言語化は小文字にしてください。",
                        line)
            self._warn_token_like(text, line)
        for locale, text in (
                target.description_localizations  # type: ignore[attr-defined]
                .items()):
            if locale not in LOCALES:
                raise self.error(
                    f"知らないロケール {locale} です。"
                    + suggestion_suffix(locale, LOCALES)
                    + "例: ja、en-US、zh-CN", line)
            if not text.strip() or len(text) > 100:
                raise self.error(
                    "description_localization は1〜100文字に"
                    "してください。", line)
            self._warn_token_like(text, line)

    def _check_command(self, command: ast.Command) -> None:
        bot = self.program.bot
        assert bot is not None
        if command.kind in {"context_user", "context_message"}:
            if not command.name.strip() or len(command.name) > 32:
                raise self.error(
                    "context_menu の名前は1〜32文字にしてください。",
                    command.line)
            if command.description or command.options:
                raise self.error(
                    "context_menu には description と option を"
                    "書けません。", command.line)
        elif command.kind == "prefix":
            if len(command.description) > 100:
                raise self.error(
                    "description は100文字以内にしてください。",
                    command.line)
            prefix = command.prefix or bot.prefix
            if not prefix:
                raise self.error(
                    "prefix_command には接頭辞が必要です。bot 宣言に "
                    'prefix "!" を書くか、prefix_command の中に '
                    'prefix "!" を書いてください。', command.line)
            self._check_prefix_text(prefix, command.line)
            if command.installs is not None:
                raise self.error(
                    "prefix_command には installs を書けません"
                    "（メッセージで受け取るため）。", command.line)
            if command.guild_ids:
                raise self.error(
                    "prefix_command には guilds を書けません。",
                    command.line)
            if command.contexts is not None and any(
                    c not in {"guild", "bot_dm"}
                    for c in command.contexts):
                raise self.error(
                    "prefix_command の contexts は guild と bot_dm "
                    "だけです。", command.line)
            if "message_content" not in bot.intents:
                raise self.error(
                    "prefix_command には bot 宣言の intents に "
                    "message_content が必要です。", command.line)
            contexts = command.contexts or (
                ["guild"] if command.guild_only
                else ["guild", "bot_dm"])
            if "guild" in contexts and "guild_messages" not in bot.intents:
                raise self.error(
                    "prefix_command には bot 宣言の intents に "
                    "guild_messages が必要です。", command.line)
            if "bot_dm" in contexts and "direct_messages" not in bot.intents:
                raise self.error(
                    "DMで使う prefix_command には bot 宣言の intents "
                    "に direct_messages が必要です。", command.line)
            if command.name_localizations or (
                    command.description_localizations):
                raise self.error(
                    "prefix_command には多言語化を書けません"
                    "（別名 aliases を使ってください）。", command.line)
        else:
            if not command.description.strip():
                raise self.error(
                    f"コマンド {command.qualified_name} には "
                    "description が必要です。", command.line)
            if len(command.description) > 100:
                raise self.error(
                    "コマンドの description は100文字以内に"
                    "してください。", command.line)
        self._warn_token_like(command.description, command.line)
        self._check_declared_permissions(command)
        self._check_command_settings(command)
        self._check_localizations(
            command,
            name_is_command=command.kind == "slash",
            name_allows_space=command.kind != "slash")
        if (command.permissions and command.contexts is not None
                and command.contexts != ["guild"]):
            self.warnings.append(
                f"コマンド {command.qualified_name} の permission は"
                "サーバー内だけの制限です。DMなどでは実行できません。")
        if len(command.options) > 25:
            raise self.error(
                "オプションは25件までです。", command.line)

        if command.kind == "prefix":
            scope = dict(CONTEXTS["prefix_command"])
            context_kind = "prefix_command"
        else:
            scope = dict(CONTEXTS["command"])
            context_kind = "command"
            if command.kind == "context_user":
                scope["target"] = "user"
            elif command.kind == "context_message":
                scope["target"] = "message"
                scope["message"] = "message"
        seen_options: set[str] = set()
        seen_optional = False
        for option in command.options:
            if option.name in seen_options:
                raise self.error(
                    f"オプション {option.name} が重なっています。",
                    option.line)
            seen_options.add(option.name)
            # 💡 member / channel は対象として上書きを許可する
            reserved_names = {"interaction", "author", "bot", "voice"}
            if command.kind == "prefix":
                reserved_names.add("message")
            if option.name in reserved_names:
                raise self.error(
                    f"オプション名 {option.name} は文脈変数と"
                    "重なっています。", option.line)
            if option.type_name not in OPTION_TYPES:
                raise self.error(
                    f"知らないオプション型 {option.type_name} です。"
                    + suggestion_suffix(option.type_name, OPTION_TYPES)
                    + "使えるのは string、number、integer、boolean、"
                    "member、channel、text_channel、voice_channel、"
                    "role、user、mentionable、attachment です。",
                    option.line)
            if not option.description.strip():
                raise self.error(
                    f"オプション {option.name} には description が"
                    "必要です。", option.line)
            if len(option.description) > 100:
                raise self.error(
                    "オプションの description は100文字以内に"
                    "してください。", option.line)
            # 💡 スラッシュコマンドは宣言順を自由に書ける。
            # Discord の登録では required を前に並べる決まりのため、
            # 登録時に required 優先で並べ替える（commands.py）。
            # プレフィックスコマンドは位置で受け取るため、任意の
            # 後ろの required は省略できず従来どおり弾く
            if (option.required and seen_optional
                    and command.kind == "prefix"):
                raise self.error(
                    "prefix_command では required のオプションは、"
                    "任意のオプションより前に書いてください"
                    "（位置で受け取るため）。", option.line)
            if not option.required:
                seen_optional = True
            if option.required and option.has_default:
                raise self.error(
                    "required のオプションには default を書けません。",
                    option.line)
            self._check_option(command, option)
            if option.has_default:
                self._check_default(option)
            scope[option.name] = OPTION_TYPE_MAP[option.type_name]

        self._inject_store_scope(scope)
        self._check_declared_body(
            command, command.body, scope, context_kind,
            command.guild_guaranteed)

    def _check_option(self, command: ast.Command,
                      option: ast.Option) -> None:
        self._check_localizations(option, name_is_command=True)
        if command.kind == "prefix" and (
                option.name_localizations
                or option.description_localizations):
            raise self.error(
                "prefix_command のオプションには多言語化を"
                "書けません。", option.line)
        if (option.minimum is not None or option.maximum is not None) and (
                option.type_name not in {"number", "integer"}):
            raise self.error(
                "min と max は number 型か integer 型のオプションだけに"
                "書けます。", option.line)
        if option.type_name == "integer":
            for bound in (option.minimum, option.maximum):
                if bound is not None and not float(bound).is_integer():
                    raise self.error(
                        "integer 型の min と max は整数にしてください。",
                        option.line)
        if (option.minimum is not None and option.maximum is not None
                and option.minimum > option.maximum):
            raise self.error(
                "min が max より大きくなっています。", option.line)
        if (option.min_length is not None
                or option.max_length is not None):
            if option.type_name != "string":
                raise self.error(
                    "min_length と max_length は string 型の"
                    "オプションだけに書けます。", option.line)
            for value in (option.min_length, option.max_length):
                if value is not None and not 0 <= value <= 6000:
                    raise self.error(
                        "min_length と max_length は0〜6000です。",
                        option.line)
            if option.max_length is not None and option.max_length < 1:
                raise self.error(
                    "max_length は1以上にしてください。", option.line)
            if (option.min_length is not None
                    and option.max_length is not None
                    and option.min_length > option.max_length):
                raise self.error(
                    "min_length が max_length より大きくなっています。",
                    option.line)
        if option.choices:
            if option.type_name not in {"string", "number", "integer"}:
                raise self.error(
                    "choices は string 型、number 型、integer 型の"
                    "オプションだけに書けます。", option.line)
            if len(option.choices) > 25:
                raise self.error(
                    "choices は25件までです。", option.line)
            seen_names: set[str] = set()
            seen_values: set[object] = set()
            for choice in option.choices:
                if not choice.name.strip() or len(choice.name) > 100:
                    raise self.error(
                        "choice の表示名は1〜100文字にしてください。",
                        choice.line)
                if choice.name in seen_names:
                    raise self.error(
                        "choice の表示名が重なっています。", choice.line)
                seen_names.add(choice.name)
                value = choice.value
                if option.type_name == "string":
                    ok = isinstance(value, str)
                elif option.type_name == "integer":
                    ok = (isinstance(value, int)
                          and not isinstance(value, bool))
                else:
                    ok = (isinstance(value, (int, float))
                          and not isinstance(value, bool))
                if not ok:
                    raise self.error(
                        "choice の値がオプションの型と合っていません。",
                        choice.line)
                if isinstance(value, str) and len(value) > 100:
                    raise self.error(
                        "choice の文字列は100文字以内にしてください。",
                        choice.line)
                if value in seen_values:
                    raise self.error(
                        "choice の値が重なっています。", choice.line)
                seen_values.add(value)
                if option.type_name == "string":
                    if (option.min_length is not None
                            and len(str(value)) < option.min_length):
                        raise self.error(
                            "choice の値が min_length より短いです。",
                            choice.line)
                    if (option.max_length is not None
                            and len(str(value)) > option.max_length):
                        raise self.error(
                            "choice の値が max_length を超えています。",
                            choice.line)
                if option.type_name in {"number", "integer"}:
                    if (option.minimum is not None
                            and float(value) < option.minimum):
                        raise self.error(
                            "choice の値が min より小さいです。",
                            choice.line)
                    if (option.maximum is not None
                            and float(value) > option.maximum):
                        raise self.error(
                            "choice の値が max を超えています。",
                            choice.line)
                for locale, text in choice.name_localizations.items():
                    if locale not in LOCALES:
                        raise self.error(
                            f"知らないロケール {locale} です。"
                            + suggestion_suffix(locale, LOCALES),
                            choice.line)
                    if not text.strip() or len(text) > 100:
                        raise self.error(
                            "choice の name_localization は1〜100文字に"
                            "してください。", choice.line)
        if option.autocomplete is not None:
            if command.kind != "slash":
                raise self.error(
                    "autocomplete はスラッシュコマンドだけに書けます。",
                    option.line)
            if option.type_name not in {"string", "number", "integer"}:
                raise self.error(
                    "autocomplete は string 型、number 型、integer 型の"
                    "オプションだけに書けます。", option.line)
            if option.choices:
                raise self.error(
                    "choices と autocomplete は一緒に書けません。",
                    option.line)
            decl = self.function_decls.get(option.autocomplete)
            if decl is None:
                raise self.error(
                    f"autocomplete の関数 {option.autocomplete} が"
                    "ありません。"
                    + suggestion_suffix(
                        option.autocomplete, self.function_decls)
                    + "fn で宣言してください。", option.line)
            if len(decl.params) != 1:
                raise self.error(
                    "autocomplete の関数は引数を1つだけ受け取ります"
                    "（入力中の文字列）。", option.line)
            if (decl.permissions or decl.bot_permissions
                    or decl.bot_owner_only):
                raise self.error(
                    "autocomplete の関数に permission、"
                    "bot_permission、bot_owner_only は書けません。",
                    option.line)
        if option.max_size is not None or option.extensions:
            if option.type_name != "attachment":
                raise self.error(
                    "max_size と extensions は attachment 型の"
                    "オプションだけに書けます。", option.line)
            if option.max_size is not None and not (
                    1 <= option.max_size <= 500 * 1024 * 1024):
                raise self.error(
                    "max_size は1〜524288000バイトにしてください。",
                    option.line)
            seen_ext: set[str] = set()
            for ext in option.extensions:
                if not re.fullmatch(r"[a-z0-9]{1,10}", ext):
                    raise self.error(
                        "extensions は小文字の英数字で書いてください"
                        "（例: extensions png, jpg）。", option.line)
                if ext in seen_ext:
                    raise self.error(
                        "extensions が重なっています。", option.line)
                seen_ext.add(ext)

    def _check_default(self, option: ast.Option) -> None:
        value = option.default
        ok = {
            "string": isinstance(value, str),
            "number": isinstance(value, (int, float))
            and not isinstance(value, bool),
            "integer": isinstance(value, int)
            and not isinstance(value, bool),
            "boolean": isinstance(value, bool),
            "member": False,
            "channel": False,
            "text_channel": False,
            "voice_channel": False,
            "role": False,
            "user": False,
            "mentionable": False,
            "attachment": False,
        }[option.type_name]
        if not ok:
            raise self.error(
                f"オプション {option.name} の default が型と"
                "合っていません。", option.line)
        if isinstance(value, str):
            self._warn_token_like(value, option.line)
            if (option.min_length is not None
                    and len(value) < option.min_length):
                raise self.error(
                    "default が min_length より短いです。", option.line)
            if (option.max_length is not None
                    and len(value) > option.max_length):
                raise self.error(
                    "default が max_length を超えています。", option.line)
        if option.type_name in {"number", "integer"}:
            if option.minimum is not None and value < option.minimum:
                raise self.error(
                    "default が min より小さくなっています。", option.line)
            if option.maximum is not None and value > option.maximum:
                raise self.error(
                    "default が max より大きくなっています。", option.line)
        if option.choices and value not in {
                choice.value for choice in option.choices}:
            raise self.error(
                "default は choices の中から選んでください。",
                option.line)


    # 📌 権限宣言の検査
    def _check_declared_permissions(self, decl: object) -> None:
        """permission と bot_permission の両宣言を検査する。"""
        self._check_permissions(
            decl.permissions,  # type: ignore[attr-defined]
            decl.line, "permission")
        self._check_permissions(
            decl.bot_permissions,  # type: ignore[attr-defined]
            decl.line, "bot_permission")
        overlap = (set(decl.permissions)  # type: ignore[attr-defined]
                   & set(decl.bot_permissions))  # type: ignore[attr-defined]
        if overlap:
            self.warnings.append(
                "権限 " + "、".join(sorted(overlap))
                + " は permission と bot_permission の両方に"
                "書かれています。permission はBot側の確認も"
                "含むため、bot_permission 側は不要です。")

    def _check_permissions(self, permissions: list[str], line: int,
                           kind: str = "permission") -> None:
        seen: set[str] = set()
        for permission in permissions:
            if permission not in PERMISSIONS:
                raise self.error(
                    f"知らない権限 {permission} です。"
                    + suggestion_suffix(permission, PERMISSIONS)
                    + "使えるのは "
                    + "、".join(PERMISSIONS) + " です。", line)
            if permission in seen:
                raise self.error(
                    f"権限 {permission} が重なっています。", line)
            seen.add(permission)
        if "administrator" in seen and len(seen) > 1:
            self.warnings.append(
                "administrator はすべての権限を含むため、"
                "他の権限宣言は不要です。")
        elif "administrator" in seen:
            self.warnings.append(
                f"{kind} administrator は強すぎる権限です。"
                "必要な権限だけを宣言してください。")

    def _require_permission(self, action: str, permissions: frozenset,
                            guild_only: bool, context: str,
                            line: int) -> None:
        required = ACTION_PERMISSIONS.get(action)
        if required is None:
            return
        if required not in permissions and "administrator" not in permissions:
            raise self.error(
                f"{action} には permission {required}"
                f"（{PERMISSIONS[required]}）か "
                f"bot_permission {required} の宣言が必要です。", line)
        if context not in GUILD_CONTEXTS and not guild_only:
            raise self.error(
                f"{action} はサーバー内だけの操作です。"
                "guild_only を宣言してください。", line)

    def _require_voice_intent(self, line: int, what: str) -> None:
        if (self.program.bot is not None
                and "guild_voice_states" not in self.program.bot.intents):
            raise self.error(
                f"{what} には bot 宣言の intents に "
                "guild_voice_states が必要です。", line)

    # 📌 文の検査
    def _check_body(
        self, body: list[object], scope: dict[str, str], context: str,
        permissions: frozenset = frozenset(), guild_only: bool = False,
        block: bool = False,
    ) -> None:
        if not block:
            for stmt in body:
                self._check_statement(stmt, scope, context, permissions,
                                      guild_only)
            return
        # 💡 ブロックスコープ: 内側で let し直した名前は外側の型へ
        # 戻し、ブロックで初めて let した名前は従来どおり外でも
        # 使える（後方互換）
        inner = dict(scope)
        for stmt in body:
            self._check_statement(stmt, inner, context, permissions,
                                  guild_only)
        for name, type_name in inner.items():
            if name not in scope:
                scope[name] = type_name

    def _check_statement(
        self, stmt: object, scope: dict[str, str], context: str,
        permissions: frozenset = frozenset(), guild_only: bool = False,
    ) -> None:
        filename = getattr(stmt, "filename", None)
        if filename:
            self._current_filename = filename
        if isinstance(stmt, ast.Let):
            # 💡 再宣言を許可する。ブロック内では外側の名前を
            # 隠し（シャドーイング）、ブロックを出ると戻る。
            # store のビュー自体は隠せない
            if scope.get(stmt.name, "").startswith("store_"):
                raise self.error(
                    f"変数名に {stmt.name} は使えません"
                    "（store の保存領域です）。", stmt.line)
            scope[stmt.name] = self._check_expr(stmt.value, scope, context,
                permissions, guild_only)
        elif isinstance(stmt, ast.Assign):
            self._check_assign(stmt, scope, context, permissions,
                               guild_only)
        elif isinstance(stmt, ast.Reset):
            self._check_expr(
                stmt.target, scope, context, permissions, guild_only)
            base_type = self._check_expr(
                stmt.target.target, scope, context, permissions,
                guild_only)
            if not base_type.startswith("store_"):
                raise self.error(
                    "reset できるのは store の項目だけです。", stmt.line)
        elif isinstance(stmt, ast.If):
            cond_type = self._check_expr(stmt.condition, scope, context,
                permissions, guild_only)
            if cond_type not in {"boolean", "unknown"}:
                raise self.error("if の条件は真偽値にしてください。", stmt.line)
            self._check_body(stmt.then_body, scope, context,
                permissions, guild_only, block=True)
            self._check_body(stmt.else_body, scope, context,
                permissions, guild_only, block=True)
        elif context == "disconnect" and isinstance(
                stmt, (ast.Reply, ast.Followup, ast.Send, ast.Update,
                       ast.Defer, ast.ShowModal, ast.Typing,
                       ast.EditMessage, ast.PurgeMessages)):
            raise self.error(
                "on disconnect の中では送信できません。"
                "接続が切れているため、log と store への記録だけ"
                "にしてください。", stmt.line)
        elif isinstance(stmt, (ast.Reply, ast.Followup)):
            name = "reply" if isinstance(stmt, ast.Reply) else "followup"
            if name == "followup":
                if context not in {
                        "command", "button", "select", "modal",
                        "function"}:
                    raise self.error(
                        "followup は command、on button、on select、"
                        "on modal の中だけで使えます。defer の後で"
                        "追加送信するときに使ってください。", stmt.line)
            elif context not in {
                    "message", "command", "prefix_command", "button",
                    "select", "modal",
                    "message_edit", "reaction_add", "reaction_remove",
                    "function"}:
                where = ("schedule の中" if context.startswith("schedule")
                         else f"on {context} の中")
                raise self.error(
                    f"{where}では reply を使えません。"
                    "send でチャンネルへ送ってください。", stmt.line
                )
            if stmt.ephemeral and context not in {
                    "command", "button", "select", "modal", "function"}:
                raise self.error(
                    f"{name} ephemeral は command、button、select、"
                    "modal の中だけで使えます。", stmt.line
                )
            self._check_send_options(
                stmt.options, scope, context, permissions, guild_only,
                stmt.line, allow_reference=(
                    name == "reply" and context in {
                        "message", "prefix_command", "message_edit",
                        "reaction_add", "reaction_remove", "function"}))
            if stmt.payload is not None:
                if stmt.options:
                    raise self.error(
                        "ブロック形式では allow_mentions などを"
                        "ブロックの中へ書いてください。", stmt.line)
                self._check_payload(
                    stmt.payload, scope, context, permissions, guild_only,
                    ephemeral=stmt.ephemeral,
                    allow_reference=context in {
                        "message", "prefix_command", "message_edit",
                        "reaction_add", "reaction_remove", "function"})
            else:
                self._check_expr(stmt.value, scope, context,
                    permissions, guild_only)
        elif isinstance(stmt, ast.Defer):
            if context not in {
                    "command", "button", "select", "modal", "function"}:
                raise self.error(
                    "defer は command、on button、on select、on modal の"
                    "中だけで使えます。", stmt.line)
        elif isinstance(stmt, ast.EditMessage):
            target_type = self._check_expr(
                stmt.target, scope, context, permissions, guild_only)
            if target_type not in {"message", "unknown"}:
                raise self.error(
                    "edit_message の最初にはメッセージが必要です。",
                    stmt.line)
            self._check_send_options(
                stmt.options, scope, context, permissions, guild_only,
                stmt.line, allow_reference=False, allow_sticker=False,
                allow_silent=False)
            if stmt.payload is not None:
                if stmt.options:
                    raise self.error(
                        "ブロック形式では allow_mentions などを"
                        "ブロックの中へ書いてください。", stmt.line)
                self._check_payload(
                    stmt.payload, scope, context, permissions, guild_only,
                    allow_poll=False, allow_reference=False,
                    allow_sticker=False, allow_clear=True,
                    allow_silent=False)
            else:
                self._check_expr(stmt.value, scope, context,
                    permissions, guild_only)
        elif isinstance(stmt, ast.Typing):
            if stmt.channel is not None:
                channel_type = self._check_expr(
                    stmt.channel, scope, context, permissions, guild_only)
                if channel_type not in {"channel", "unknown"}:
                    raise self.error(
                        "typing の後ろにはチャンネルが必要です。",
                        stmt.line)
            elif "channel" not in scope:
                raise self.error(
                    "この場所では typing にチャンネルが必要です"
                    "（例: typing channel）。", stmt.line)
        elif isinstance(stmt, ast.PurgeMessages):
            self._check_purge(
                stmt.channel, stmt.options, scope, context, permissions,
                guild_only, stmt.line)
        elif isinstance(stmt, ast.Send):
            channel_type = self._check_expr(stmt.channel, scope, context,
                permissions, guild_only)
            if channel_type not in {"channel", "unknown"}:
                raise self.error(
                    "send の最初にはチャンネルが必要です。", stmt.line
                )
            self._check_send_options(
                stmt.options, scope, context, permissions, guild_only,
                stmt.line, allow_reference=True)
            if stmt.payload is not None:
                if stmt.options:
                    raise self.error(
                        "ブロック形式では allow_mentions などを"
                        "ブロックの中へ書いてください。", stmt.line)
                self._check_payload(stmt.payload, scope, context,
                    permissions, guild_only)
            else:
                self._check_expr(stmt.value, scope, context,
                    permissions, guild_only)
        elif isinstance(stmt, ast.Update):
            if context not in {"button", "select", "function"}:
                raise self.error(
                    "update は on button と on select の中だけで使えます。",
                    stmt.line)
            self._check_send_options(
                stmt.options, scope, context, permissions, guild_only,
                stmt.line, allow_reference=False, allow_sticker=False,
                allow_silent=False)
            if stmt.payload is not None:
                if stmt.options:
                    raise self.error(
                        "ブロック形式では allow_mentions などを"
                        "ブロックの中へ書いてください。", stmt.line)
                self._check_payload(
                    stmt.payload, scope, context, permissions, guild_only,
                    allow_poll=False, allow_reference=False,
                    allow_sticker=False, allow_clear=True,
                    allow_silent=False)
            else:
                self._check_expr(stmt.value, scope, context,
                    permissions, guild_only)
        elif isinstance(stmt, ast.ShowModal):
            if context not in {"command", "button", "select",
                               "function"}:
                raise self.error(
                    "show_modal は command、on button、on select の中だけで"
                    "使えます。", stmt.line)
            if stmt.modal_id not in self.modal_ids:
                raise self.error(
                    f"モーダル {stmt.modal_id} が宣言されていません。"
                    + suggestion_suffix(stmt.modal_id, self.modal_ids),
                    stmt.line)
            if not any(h.event == "modal" and h.target_id == stmt.modal_id
                       for h in self.program.handlers):
                raise self.error(
                    f"on modal {stmt.modal_id} が必要です。", stmt.line)
            if stmt.defaults is not None:
                defaults_type = self._check_expr(
                    stmt.defaults, scope, context, permissions, guild_only)
                if defaults_type not in {"record", "unknown"}:
                    raise self.error(
                        "show_modal の with の後ろにはレコードが必要です"
                        "（例: show_modal feedback with "
                        "{name: member.display_name}）。", stmt.line)
                if isinstance(stmt.defaults, ast.RecordLiteral):
                    modal = next(
                        (m for m in self.program.modals
                         if m.id == stmt.modal_id), None)
                    known = ({f.name for f in modal.fields}
                             if modal else set())
                    for key, _value in stmt.defaults.items:
                        if key not in known:
                            raise self.error(
                                f"モーダル {stmt.modal_id} にフィールド "
                                f"{key} がありません。"
                                + suggestion_suffix(key, known)
                                + "使えるのは "
                                + "、".join(sorted(known)) + " です。",
                                stmt.line)
        elif isinstance(stmt, ast.DisableComponents):
            if context not in {"button", "select", "function"}:
                raise self.error(
                    "disable buttons は on button と on select の中だけで"
                    "使えます。", stmt.line)
        elif isinstance(stmt, ast.ActionStmt):
            self._check_action(stmt, scope, context, permissions,
                               guild_only)
        elif isinstance(stmt, ast.Return):
            if stmt.value is not None:
                self._check_expr(stmt.value, scope, context, permissions,
                                 guild_only)
        elif isinstance(stmt, (ast.Break, ast.Continue)):
            if self._loop_depth == 0:
                name = "break" if isinstance(stmt, ast.Break) else "continue"
                raise self.error(
                    f"{name} は for / while の中だけで使えます。", stmt.line)
        elif isinstance(stmt, ast.For):
            iterable_type = self._check_expr(
                stmt.iterable, scope, context, permissions, guild_only)
            if iterable_type not in {
                    "list", "string", "record", "unknown"}:
                raise self.error(
                    "for で回せるのはリスト・文字列・辞書です。",
                    stmt.line)
            if stmt.value_name and iterable_type not in {
                    "record", "list", "unknown"}:
                raise self.error(
                    "for key, value で回せるのは辞書か、key と "
                    "value を持つレコードのリストです。", stmt.line)
            for var_name in (stmt.name, stmt.value_name):
                if var_name and var_name in scope and scope[
                        var_name].startswith("store_"):
                    raise self.error(
                        f"繰り返しの変数に {var_name} は使えません。",
                        stmt.line)
            if stmt.value_name == stmt.name:
                raise self.error(
                    "for の変数名が重なっています。", stmt.line)
            previous = scope.get(stmt.name)
            previous_value = (
                scope.get(stmt.value_name) if stmt.value_name
                else None)
            scope[stmt.name] = (
                "string" if iterable_type == "record" else "unknown")
            if stmt.value_name:
                scope[stmt.value_name] = "unknown"
            self._loop_depth += 1
            try:
                self._check_body(stmt.body, scope, context, permissions,
                                 guild_only, block=True)
            finally:
                self._loop_depth -= 1
                if previous is None:
                    scope.pop(stmt.name, None)
                else:
                    scope[stmt.name] = previous
                if stmt.value_name:
                    if previous_value is None:
                        scope.pop(stmt.value_name, None)
                    else:
                        scope[stmt.value_name] = previous_value
        elif isinstance(stmt, ast.While):
            cond_type = self._check_expr(
                stmt.condition, scope, context, permissions,
                guild_only)
            if cond_type not in {"boolean", "unknown"}:
                raise self.error(
                    "while の条件は真偽値にしてください。", stmt.line)
            self._loop_depth += 1
            try:
                self._check_body(stmt.body, scope, context,
                                 permissions, guild_only, block=True)
            finally:
                self._loop_depth -= 1
        elif isinstance(stmt, ast.Try):
            self._check_body(stmt.body, scope, context, permissions,
                             guild_only, block=True)
            if stmt.has_catch:
                previous = (
                    scope.get(stmt.catch_name)
                    if stmt.catch_name else None)
                if stmt.catch_name:
                    scope[stmt.catch_name] = "record"
                try:
                    self._check_body(stmt.catch_body, scope, context,
                                     permissions, guild_only, block=True)
                finally:
                    if stmt.catch_name:
                        if previous is None:
                            scope.pop(stmt.catch_name, None)
                        else:
                            scope[stmt.catch_name] = previous
            if stmt.finally_body:
                self._check_body(stmt.finally_body, scope, context,
                                 permissions, guild_only, block=True)
        elif isinstance(stmt, ast.Throw):
            value_type = self._check_expr(
                stmt.value, scope, context, permissions, guild_only)
            if value_type not in {"string", "record", "unknown"}:
                raise self.error(
                    "throw の後ろは文字列か、message を持つ"
                    "レコードにしてください。", stmt.line)
        elif isinstance(stmt, ast.Remind):
            decl = self.reminder_decls.get(stmt.name)
            if decl is None:
                # 💡 宣言より前に書かれた場合も拾えるよう全体から探す
                decl = next(
                    (d for d in self.program.reminders
                     if d.name == stmt.name), None)
            if decl is None:
                raise self.error(
                    f"reminder {stmt.name} が宣言されていません。"
                    + suggestion_suffix(
                        stmt.name,
                        [d.name for d in self.program.reminders])
                    + f"reminder {stmt.name} {{ ... }} のように"
                    "宣言してください。", stmt.line)
            if len(stmt.args) != len(decl.params):
                raise self.error(
                    f"reminder {stmt.name} の引数は"
                    f"{len(decl.params)}個です。", stmt.line)
            for arg in stmt.args:
                self._check_expr(arg, scope, context, permissions,
                                 guild_only)
            if stmt.at_text is not None:
                at_type = self._check_expr(
                    stmt.at_text, scope, context, permissions,
                    guild_only)
                if at_type not in {"string", "number", "record",
                                   "unknown"}:
                    raise self.error(
                        "remind at の後ろは日時文字列に"
                        "してください。", stmt.line)
                if isinstance(stmt.at_text, ast.Literal) and (
                        isinstance(stmt.at_text.value, str)):
                    self._check_datetime_text(
                        stmt.at_text.value, stmt.line, "remind at")
            else:
                delay_type = self._check_expr(
                    stmt.delay_seconds, scope, context, permissions,
                    guild_only)
                if delay_type not in {"number", "unknown"}:
                    raise self.error(
                        "remind の遅延は数値にしてください。",
                        stmt.line)
                literal = _literal_number(stmt.delay_seconds)
                if literal is not None and not (
                        1 <= literal <= 365 * 86400):
                    raise self.error(
                        "リマインダーの遅延は1秒〜365日に"
                        "してください。", stmt.line)
        elif isinstance(stmt, ast.ExprStmt):
            self._check_expr(stmt.value, scope, context, permissions,
                             guild_only)
        elif isinstance(stmt, ast.Log):
            if normalize_level(
                    getattr(stmt, "level", "info")) is None:
                raise self.error(
                    "log のレベルは debug、info、warn、error の"
                    "どれかです。", stmt.line)
            self._check_expr(stmt.value, scope, context,
                permissions, guild_only)
        elif isinstance(stmt, ast.Stop):
            pass
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    # 📌 代入の検査
    def _check_assign(self, stmt: ast.Assign, scope: dict[str, str],
                      context: str, permissions: frozenset,
                      guild_only: bool) -> None:
        value_type = self._check_expr(
            stmt.value, scope, context, permissions, guild_only)
        if isinstance(stmt.target, ast.Var):
            name = stmt.target.name
            if name not in scope:
                raise self.error(
                    f"変数 {name} がありません。"
                    + suggestion_suffix(name, scope)
                    + "最初は let で宣言してください。", stmt.line)
            expected = scope[name]
            if expected.startswith("store_"):
                raise self.error(
                    f"{name} 自体には代入できません。"
                    f"項目へ代入してください（例: {name}.points = 1）。",
                    stmt.line)
        elif isinstance(stmt.target, ast.Index):
            base_type = self._check_expr(
                stmt.target.target, scope, context, permissions,
                guild_only)
            index_type = self._check_expr(
                stmt.target.index, scope, context, permissions,
                guild_only)
            if base_type == "record":
                if index_type not in {"string", "unknown"}:
                    raise self.error(
                        "辞書のキーは文字列にしてください。",
                        stmt.line)
            elif base_type in {"list", "unknown"}:
                if index_type not in {"number", "unknown"}:
                    raise self.error(
                        "添字は整数にしてください。", stmt.line)
            else:
                raise self.error(
                    "添字へ代入できるのは辞書とリストです。",
                    stmt.line)
            expected = "unknown"
        elif isinstance(stmt.target, ast.Property):
            base_type = self._check_expr(
                stmt.target.target, scope, context, permissions,
                guild_only)
            if base_type == "record":
                expected = "unknown"
            elif not base_type.startswith("store_"):
                raise self.error(
                    "代入できるのは変数・store の項目・辞書・"
                    "リストの要素だけです。", stmt.line)
            else:
                expected = self._check_expr(
                    stmt.target, scope, context, permissions,
                    guild_only)
        else:
            raise self.error(
                "代入できるのは変数・store の項目・辞書・リストの"
                "要素だけです。", stmt.line)
        if stmt.op == "-=":
            if expected not in {"number", "unknown"} or value_type not in {
                    "number", "unknown"}:
                raise self.error(
                    "-= の両側は数値にしてください。", stmt.line)
            return
        if stmt.op == "+=":
            if expected == "record":
                if value_type not in {"record", "unknown"}:
                    raise self.error(
                        "+= で辞書へ足せるのは辞書です。", stmt.line)
                return
            if expected == "list":
                if value_type not in {"list", "unknown"}:
                    raise self.error(
                        "+= でリストへ足せるのはリストです。", stmt.line)
                return
            if expected == "string":
                if value_type not in {
                        "string", "number", "boolean", "unknown"}:
                    raise self.error(
                        "+= で文字列へ足せるのは文字列・数値・真偽値です。",
                        stmt.line)
                return
            if expected not in {"number", "unknown"} or value_type not in {
                    "number", "unknown"}:
                raise self.error(
                    "+= の両側は数値か文字列にしてください。", stmt.line)
            return
        if (expected != "unknown" and value_type != "unknown"
                and expected != value_type):
            raise self.error(
                f"代入先は{_TYPE_NAMES_JA.get(expected, expected)}ですが、"
                f"{_TYPE_NAMES_JA.get(value_type, value_type)}を"
                "入れようとしています。", stmt.line)

    # 📌 サーバー管理操作の検査
    def _check_permission_list(self, expr: object, scope: dict[str, str],
                               context: str, permissions: frozenset,
                               guild_only: bool, line: int,
                               what: str) -> None:
        value_type = self._check_expr(
            expr, scope, context, permissions, guild_only)
        if value_type not in {"list", "unknown"}:
            raise self.error(
                f"{what} は権限名の並びにしてください"
                "（例: permissions manage_messages, kick_members）。",
                line)
        if isinstance(expr, ast.ListLiteral):
            seen: set[str] = set()
            for item in expr.items:
                if not isinstance(item, ast.Literal) or not isinstance(
                        item.value, str):
                    continue
                name = item.value
                if name not in PERMISSIONS:
                    raise self.error(
                        f"知らない権限 {name} です。"
                        + suggestion_suffix(name, PERMISSIONS)
                        + "使えるのは "
                        + "、".join(PERMISSIONS) + " です。", line)
                if name in seen:
                    raise self.error(
                        f"権限 {name} が重なっています。", line)
                seen.add(name)
                if (name == "administrator"
                        and "administrator"
                        not in self._actor_permissions):
                    raise self.error(
                        "administrator 権限を与えるには "
                        "permission administrator の宣言が必要です。"
                        "強すぎるため、必要な権限だけにしてください。",
                        line)

    def _check_leave_guild(self, stmt: ast.ActionStmt,
                           scope: dict[str, str], context: str,
                           permissions: frozenset,
                           guild_only: bool) -> None:
        """Bot自身のギルド退出の安全条件を検査する。

        誤退出は取り消しにくいため、bot宣言の明示opt-in
        （guild_leave enabled）と、対象サーバー・理由を書いた
        明示文の両方がそろった場合だけ許可する。判断の場所が
        見えなくなる関数・リマインダーの中や、すでに退出済みの
        on guild_leave の中には書けない。
        """
        bot = self.program.bot
        if bot is None or not bot.guild_leave:
            raise self.error(
                "leave_guild には bot 宣言の guild_leave enabled "
                "が必要です。誤退出を防ぐため、退出を使うBotだけ"
                "明示してください（既定は無効です）。", stmt.line)
        if context in {"function", "reminder"}:
            raise self.error(
                "leave_guild は関数や reminder の中には書けません。"
                "退出の判断をしたハンドラやコマンドへ、"
                "明示文として直接書いてください。", stmt.line)
        if context in {"guild_leave", "disconnect", "reconnect",
                       "ready", "schedule_global"}:
            raise self.error(
                f"on {context} の中では leave_guild は使えません。"
                "サーバーが決まっている場所へ書いてください。",
                stmt.line)
        if context not in GUILD_CONTEXTS and not guild_only:
            raise self.error(
                "leave_guild はサーバー内だけの操作です。"
                "guild_only を宣言してください。", stmt.line)
        if len(stmt.args) != 1:
            raise self.error(
                "leave_guild の後ろには対象のサーバーが必要です"
                "（例: leave_guild guild reason "
                "\"許可サーバーではありません\"）。", stmt.line)
        actual = self._check_expr(
            stmt.args[0], scope, context, permissions, guild_only)
        if actual not in {"guild", "unknown"}:
            raise self.error(
                "leave_guild の対象はサーバーにしてください"
                "（例: leave_guild guild reason \"理由\"）。",
                stmt.line)
        for key in stmt.options:
            if key != "reason":
                raise self.error(
                    f"leave_guild に {key} は書けません。", stmt.line)
        if "reason" not in stmt.options:
            raise self.error(
                "leave_guild には reason が必要です"
                "（例: leave_guild guild reason "
                "\"許可サーバーではありません\"）。理由は"
                "記録に残ります。", stmt.line)
        self._check_text_expr(
            stmt.options["reason"], scope, context, "reason",
            permissions, guild_only)
        reason = stmt.options["reason"]
        if isinstance(reason, ast.Literal):
            text = str(reason.value).strip()
            if not 1 <= len(text) <= 512:
                raise self.error(
                    "leave_guild の reason は1〜512文字に"
                    "してください。", stmt.line)

    def _check_action(self, stmt: ast.ActionStmt, scope: dict[str, str],
                      context: str, permissions: frozenset,
                      guild_only: bool) -> None:
        if self._check_action_preconditions(
                stmt, scope, context, permissions, guild_only):
            return
        stmt_options = self._check_action_args(
            stmt, scope, context, permissions, guild_only)
        self._check_action_options(
            stmt, scope, context, permissions, guild_only,
            stmt_options)

    def _check_action_preconditions(self, stmt: ast.ActionStmt,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> bool:
        if stmt.kind == "leave_guild":
            self._check_leave_guild(
                stmt, scope, context, permissions, guild_only)
            return True
        self._require_permission(stmt.kind, permissions, guild_only,
                                 context, stmt.line)
        if stmt.kind == "play_soundboard_sound":
            if ("speak" not in permissions
                    and "administrator" not in permissions):
                raise self.error(
                    "play_soundboard_sound には permission speak"
                    "（ボイスチャンネルでの発言）か "
                    "bot_permission speak の宣言も必要です。",
                    stmt.line)
        if stmt.kind in {
                "mute_member", "unmute_member", "deafen_member",
                "undeafen_member", "move_member", "disconnect_member"}:
            self._require_voice_intent(stmt.line, stmt.kind)
        if stmt.kind == "join_voice" and "listen" in stmt.options:
            if not (self.program.bot is not None
                    and self.program.bot.voice_recording):
                raise self.error(
                    "join_voice listen には bot 宣言の "
                    "voice_recording enabled が必要です。"
                    "音声受信は明示opt-inのときだけ有効になります。",
                    stmt.line)
        if stmt.kind == "start_recording":
            if not (self.program.bot is not None
                    and self.program.bot.voice_recording):
                raise self.error(
                    "start_recording には bot 宣言の "
                    "voice_recording enabled が必要です。"
                    "録音は既定で無効です。", stmt.line)
            if "consent_notice" not in stmt.options:
                raise self.error(
                    "start_recording には consent_notice が必要です"
                    "（例: start_recording consent_notice "
                    "\"録音を開始します\" max_seconds 60）。"
                    "参加者への告知なしに録音はできません。",
                    stmt.line)
        if stmt.kind in VOICE_ACTIONS:
            self._require_voice_intent(stmt.line, stmt.kind)
            if context not in GUILD_CONTEXTS and not guild_only:
                raise self.error(
                    f"{stmt.kind} はサーバー内だけの操作です。"
                    "guild_only を宣言してください。", stmt.line)
        if stmt.kind == "set_presence":
            if context == "disconnect":
                raise self.error(
                    "on disconnect の中ではプレゼンスを変更できません。",
                    stmt.line)
            status = (stmt.args[0].value
                      if stmt.args and isinstance(
                          stmt.args[0], ast.Literal) else "")
            activity = (stmt.args[1].value
                        if len(stmt.args) > 1 and isinstance(
                            stmt.args[1], ast.Literal) else "")
            text = ""
            if len(stmt.args) > 2:
                text_type = self._check_expr(
                    stmt.args[2], scope, context, permissions, guild_only)
                if text_type not in {"string", "unknown"}:
                    raise self.error(
                        "アクティビティの文章は文字列にしてください。",
                        stmt.line)
                if isinstance(stmt.args[2], ast.Literal):
                    text = str(stmt.args[2].value)
            url = ""
            if "url" in stmt.options:
                self._check_text_expr(
                    stmt.options["url"], scope, context, "url",
                    permissions, guild_only)
                if isinstance(stmt.options["url"], ast.Literal):
                    url = str(stmt.options["url"].value)
            # 💡 式の文章・URLは実行時にも検査する
            if isinstance(stmt.args[2], ast.Literal) if len(
                    stmt.args) > 2 else True:
                self._check_presence_values(
                    str(status), str(activity), text, url, stmt.line)
            else:
                self._check_presence_values(
                    str(status), str(activity), "x",
                    url or ("https://example.com"
                            if activity == "streaming" else ""),
                    stmt.line)
            return True
        return False

    def _check_action_args(self, stmt: ast.ActionStmt, scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> dict:
        arg_types = _ACTION_ARG_TYPES[stmt.kind]
        for expr, expected in zip(stmt.args, arg_types):
            actual = self._check_expr(expr, scope, context, permissions,
                                      guild_only)
            allowed = {expected, "unknown"}
            if expected == "user":
                allowed.add("member")
            if expected == "member" and stmt.kind == "send_dm":
                allowed.add("user")
            if expected == "channel":
                allowed.add("thread")
            if expected == "role" and stmt.kind in {
                    "set_channel_overwrite",
                    "clear_channel_overwrite",
                    "edit_channel_overwrite"}:
                allowed.update({"member", "user", "mentionable"})
            if expected == "string" and stmt.kind in {
                    "add_reaction", "remove_reaction",
                    "clear_reaction", "remove_user_reaction"}:
                allowed.add("emoji")
            if expected == "sticker":
                allowed.add("string")
            if expected == "channel" and stmt.kind == "move_member":
                allowed.add("none")
            if expected == "member" and stmt.kind in {
                    "mute_member", "unmute_member", "deafen_member",
                    "undeafen_member", "move_member",
                    "disconnect_member", "remove_user_reaction"}:
                allowed.add("user")
            if expected == "invite":
                allowed.add("string")
            if expected == "thread":
                allowed.add("channel")
            if expected == "stage_instance":
                allowed.update({"channel", "thread"})
            if expected == "soundboard_sound":
                allowed.add("string")
            if expected == "member" and stmt.kind in {
                    "add_thread_member", "remove_thread_member",
                    "invite_speaker", "move_to_audience"}:
                allowed.add("user")
            if actual not in allowed:
                raise self.error(
                    f"{stmt.kind} の引数は"
                    f"{_TYPE_NAMES_JA.get(expected, expected)}に"
                    "してください。", stmt.line)
        if stmt.kind in {"send_dm", "send_webhook"}:
            self._check_send_options(
                {k: v for k, v in stmt.options.items()
                 if k in {"allow_mentions", "allow_targets", "reference",
                          "attachments", "stickers", "media_urls",
                          "silent"}},
                scope, context, permissions, guild_only, stmt.line,
                allow_reference=True,
                allow_sticker=stmt.kind != "send_webhook")
            if stmt.payload is not None:
                self._check_payload(
                    stmt.payload, scope, context, permissions,
                    guild_only,
                    allow_sticker=stmt.kind != "send_webhook")
            elif len(stmt.args) > 1:
                self._check_text_expr(
                    stmt.args[1], scope, context,
                    f"{stmt.kind} の本文", permissions, guild_only)
            stmt_options = {k: v for k, v in stmt.options.items()
                            if k not in {"allow_mentions",
                                         "allow_targets", "reference",
                                         "attachments", "stickers",
                                         "media_urls", "silent"}}
        else:
            stmt_options = stmt.options
        return stmt_options

    def _check_action_options(self, stmt: ast.ActionStmt,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool,
            stmt_options: dict) -> None:
        allowed_options = _ACTION_ALLOWED_OPTIONS.get(
            stmt.kind, frozenset())
        if stmt.kind in {
                "edit_role", "edit_channel", "edit_webhook",
                "edit_thread", "edit_stage", "edit_scheduled_event",
                "edit_automod_rule", "edit_guild", "edit_emoji",
                "edit_sticker", "edit_soundboard_sound",
                "edit_forum_tag"}:
            changed = set(stmt_options) - {"reason"}
            if not changed:
                raise self.error(
                    f"{stmt.kind} には変更する項目が必要です"
                    "（例: edit_role role name \"新しい名前\"）。",
                    stmt.line)
        if stmt.kind == "edit_scheduled_event":
            if "image" in stmt_options and (
                    "clear_image" in stmt_options):
                raise self.error(
                    "image と clear_image は同時に指定できません。",
                    stmt.line)
        if stmt.kind == "edit_guild":
            for key, clear_key in (("icon", "clear_icon"),
                                   ("banner", "clear_banner"),
                                   ("splash", "clear_splash"),
                                   ("discovery_splash",
                                    "clear_discovery_splash")):
                if key in stmt_options and clear_key in stmt_options:
                    raise self.error(
                        f"{key} と {clear_key} は同時に指定できません。",
                        stmt.line)
        if stmt.kind in {"add_thread_tags", "remove_thread_tags",
                         "set_thread_tags"} and len(stmt.args) > 1:
            self._check_string_list_literal(
                "tags", stmt.args[1], stmt.line)
        if stmt.kind == "set_channel_overwrite" and not (
                {"allow", "deny"} & set(stmt_options)):
            raise self.error(
                "set_channel_overwrite には allow か deny が"
                "必要です。", stmt.line)
        for key, expr in stmt_options.items():
            self._check_action_option(
                key, expr, stmt, allowed_options, scope, context,
                permissions, guild_only)
        if stmt.kind == "start_recording":
            notice = stmt.options.get("consent_notice")
            if isinstance(notice, ast.Literal) and not (
                    1 <= len(str(notice.value).strip()) <= 500):
                raise self.error(
                    "consent_notice は1〜500文字にしてください。",
                    stmt.line)
        if stmt.kind == "edit_channel_overwrite" and not (
                {"allow", "deny", "neutral"} & set(stmt_options)):
            raise self.error(
                "edit_channel_overwrite には allow、deny、neutral の"
                "どれかが必要です。", stmt.line)
        if stmt.kind == "set_nickname" and len(stmt.args) > 1:
            expr = stmt.args[1]
            if isinstance(expr, ast.Literal) and len(
                    str(expr.value)) > 32:
                raise self.error(
                    "ニックネームは32文字以内にしてください"
                    "（空文字で元に戻ります）。", stmt.line)
        if stmt.kind == "start_video" and stmt.args:
            expr = stmt.args[0]
            if isinstance(expr, ast.Literal) and isinstance(
                    expr.value, str):
                self._check_video_path(expr.value, stmt.line)
        if stmt.kind in {"play", "speak"} and stmt.args:
            expr = stmt.args[0]
            if isinstance(expr, ast.Literal) and isinstance(
                    expr.value, str):
                text = expr.value
                if stmt.kind == "play":
                    self._check_audio_path(text, stmt.line)
                elif len(text) > (
                        self.program.bot.speech_max_chars
                        if self.program.bot else 200) and (
                        not self.program.bot
                        or self.program.bot.speech_on_exceed
                        == "error"):
                    limit = (self.program.bot.speech_max_chars
                             if self.program.bot else 200)
                    raise self.error(
                        f"speak の文章は{limit}文字以内にしてください。"
                        "上限は bot 宣言の speech { max_chars 数値 } "
                        "で変えられ、on_exceed split / truncate も"
                        "選べます。",
                        stmt.line)
        if stmt.kind == "timeout":
            durations = [key for key in ("minutes", "hours", "days")
                         if key in stmt.options]
            if len(durations) != 1:
                raise self.error(
                    "timeout には minutes、hours、days のどれか1つが"
                    "必要です。", stmt.line)
            key = durations[0]
            expr = stmt.options[key]
            if isinstance(expr, ast.Literal):
                minutes = float(expr.value) * {
                    "minutes": 1, "hours": 60, "days": 1440}[key]
                if not 1 <= minutes <= 40320:
                    raise self.error(
                        "timeout は1分〜28日にしてください。", stmt.line)

    def _check_action_option(
            self, key: str, expr: Any, stmt: ast.ActionStmt,
            allowed_options: frozenset, scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> None:
        if key not in allowed_options:
            raise self.error(
                f"{stmt.kind} に {key} は書けません。", stmt.line)
        handler = getattr(
            self, self._ACTION_OPTION_HANDLERS.get(
                key, "_check_action_option_number"))
        handler(key, expr, stmt, scope, context, permissions,
                guild_only)

    # 📌 オプション名と検査関数の対応表
    _ACTION_OPTION_HANDLERS = {
        "reason": "_check_action_option_reason",
        "loop": "_check_action_option_loop",
        "clear_icon": "_check_action_option_loop",
        "clear_banner": "_check_action_option_loop",
        "clear_image": "_check_action_option_loop",
        "clear_splash": "_check_action_option_loop",
        "clear_discovery_splash": "_check_action_option_loop",
        "listen": "_check_action_option_loop",
        "transcribe": "_check_action_option_loop",
        "keep_recording": "_check_action_option_loop",
        "system_channel_flags": "_check_action_option_system_channel_flags",
        "permissions": "_check_action_option_permissions",
        "allow": "_check_action_option_permissions",
        "deny": "_check_action_option_permissions",
        "neutral": "_check_action_option_permissions",
        "name": "_check_action_option_name",
        "color": "_check_action_option_name",
        "topic": "_check_action_option_name",
        "username": "_check_action_option_name",
        "avatar_url": "_check_action_option_name",
        "description": "_check_action_option_name",
        "location": "_check_action_option_name",
        "start_at": "_check_action_option_name",
        "end_at": "_check_action_option_name",
        "entity_type": "_check_action_option_name",
        "privacy": "_check_action_option_name",
        "custom_message": "_check_action_option_name",
        "event_type": "_check_action_option_name",
        "trigger_type": "_check_action_option_name",
        "icon": "_check_action_option_name",
        "banner": "_check_action_option_name",
        "preferred_locale": "_check_action_option_name",
        "verification_level": "_check_action_option_name",
        "default_notifications": "_check_action_option_name",
        "explicit_content_filter": "_check_action_option_name",
        "emoji": "_check_action_option_name",
        "consent_notice": "_check_action_option_name",
        "language": "_check_action_option_name",
        "image": "_check_action_option_name",
        "splash": "_check_action_option_name",
        "discovery_splash": "_check_action_option_name",
        "default_sort_order": "_check_action_option_name",
        "default_layout": "_check_action_option_name",
        "default_reaction_emoji": "_check_action_option_name",
        "category": "_check_action_option_category",
        "tags": "_check_action_option_tags",
        "keywords": "_check_action_option_tags",
        "regex_patterns": "_check_action_option_tags",
        "presets": "_check_action_option_tags",
        "allow_list": "_check_action_option_tags",
        "actions": "_check_action_option_tags",
        "exempt_roles": "_check_action_option_tags",
        "exempt_channels": "_check_action_option_tags",
        "roles": "_check_action_option_tags",
        "channel": "_check_action_option_channel",
        "alert_channel": "_check_action_option_channel",
        "afk_channel": "_check_action_option_channel",
        "system_channel": "_check_action_option_channel",
        "rules_channel": "_check_action_option_channel",
        "public_updates_channel": "_check_action_option_channel",
        "notice_channel": "_check_action_option_channel",
        "hoist": "_check_action_option_hoist",
        "mentionable": "_check_action_option_hoist",
        "nsfw": "_check_action_option_hoist",
        "archived": "_check_action_option_hoist",
        "locked": "_check_action_option_hoist",
        "invitable": "_check_action_option_hoist",
        "pinned": "_check_action_option_hoist",
        "enabled": "_check_action_option_hoist",
        "mention_raid_protection": "_check_action_option_hoist",
        "premium_progress_bar": "_check_action_option_hoist",
        "require_tag": "_check_action_option_hoist",
        "moderated": "_check_action_option_hoist",
    }

    def _check_action_option_reason(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        self._check_text_expr(expr, scope, context, "reason",
                              permissions, guild_only)
        if isinstance(expr, ast.Literal) and len(
                str(expr.value)) > 512:
            raise self.error(
                "reason は512文字以内にしてください。", stmt.line)

    def _check_action_option_loop(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        return

    def _check_action_option_system_channel_flags(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        self._check_string_list_literal(
            key, expr, stmt.line)
        if isinstance(expr, ast.ListLiteral):
            for item in expr.items:
                if isinstance(item, ast.Literal) and (
                        str(item.value)
                        not in SYSTEM_CHANNEL_FLAGS):
                    raise self.error(
                        "system_channel_flags は "
                        + "、".join(
                            sorted(SYSTEM_CHANNEL_FLAGS))
                        + " のどれかにしてください。",
                        stmt.line)
        self._check_expr(expr, scope, context,
                         permissions, guild_only)

    def _check_action_option_permissions(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        self._check_permission_list(
            expr, scope, context, permissions, guild_only,
            stmt.line, key)

    def _check_action_option_name(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        self._check_text_expr(expr, scope, context, key,
                              permissions, guild_only)
        if isinstance(expr, ast.Literal):
            text = str(expr.value)
            if key == "color" and not re.fullmatch(
                    r"#[0-9A-Fa-f]{6}", text):
                raise self.error(
                    "color は #RRGGBB の形で書いてください。",
                    stmt.line)
            if key == "name" and not 1 <= len(text.strip()) <= 100:
                raise self.error(
                    "name は1〜100文字にしてください。", stmt.line)
            if key == "topic" and len(text) > 1024:
                raise self.error(
                    "topic は1024文字以内にしてください。",
                    stmt.line)
            if key == "username" and not 1 <= len(
                    text.strip()) <= 80:
                raise self.error(
                    "username は1〜80文字にしてください。",
                    stmt.line)
            if key == "avatar_url" and not text.startswith(
                    "https://"):
                raise self.error(
                    "avatar_url は https のURLにしてください。",
                    stmt.line)
            enum_values = {
                "entity_type": SCHEDULED_EVENT_ENTITY_TYPES,
                "privacy": (SCHEDULED_EVENT_PRIVACY_LEVELS
                            | STAGE_PRIVACY_LEVELS),
                "event_type": AUTOMOD_EVENT_TYPES,
                "trigger_type": AUTOMOD_TRIGGER_TYPES,
                "verification_level":
                    GUILD_VERIFICATION_LEVELS,
                "default_notifications":
                    GUILD_NOTIFICATION_LEVELS,
                "explicit_content_filter":
                    GUILD_CONTENT_FILTERS,
                "default_sort_order": FORUM_SORT_ORDERS,
                "default_layout": FORUM_LAYOUTS,
            }.get(key)
            if enum_values is not None and (
                    text not in enum_values):
                raise self.error(
                    f"{key} は "
                    + "、".join(sorted(enum_values))
                    + " のどれかにしてください。", stmt.line)
            if key in {"start_at", "end_at"}:
                self._check_datetime_text(text, stmt.line, key)
            if key in {"icon", "banner", "image", "splash",
                       "discovery_splash"}:
                self._check_asset_path(
                    text, stmt.line, key,
                    {".png", ".jpg", ".jpeg", ".gif", ".webp"})
            if key == "description" and len(text) > 1000:
                raise self.error(
                    "description は1000文字以内に"
                    "してください。", stmt.line)
            if key == "location" and len(text) > 100:
                raise self.error(
                    "location は100文字以内にしてください。",
                    stmt.line)
            if key == "custom_message" and len(text) > 150:
                raise self.error(
                    "custom_message は150文字以内に"
                    "してください。", stmt.line)
            if key == "preferred_locale" and (
                    text not in LOCALES):
                raise self.error(
                    "preferred_locale は ja や en-US のような"
                    "ロケールにしてください。", stmt.line)

    def _check_action_option_category(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        category_type = self._check_expr(
            expr, scope, context, permissions, guild_only)
        if category_type not in {"channel", "string", "none",
                                 "unknown"}:
            raise self.error(
                "category にはカテゴリチャンネルか none が"
                "必要です。", stmt.line)

    def _check_action_option_tags(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        value_type = self._check_expr(
            expr, scope, context, permissions, guild_only)
        if value_type not in {"list", "unknown"}:
            raise self.error(
                f"{key} はリストにしてください"
                f"（例: {key} [\"a\"]）。", stmt.line)
        self._check_string_list_literal(key, expr, stmt.line)

    def _check_action_option_channel(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        value_type = self._check_expr(
            expr, scope, context, permissions, guild_only)
        if value_type not in {"channel", "thread", "none",
                              "unknown"}:
            raise self.error(
                f"{key} にはチャンネルか none が必要です。",
                stmt.line)

    def _check_action_option_hoist(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        value_type = self._check_expr(
            expr, scope, context, permissions, guild_only)
        if value_type not in {"boolean", "unknown"}:
            raise self.error(
                f"{key} は true か false にしてください。",
                stmt.line)

    def _check_action_option_number(self, key: str, expr: Any,
            stmt: ast.ActionStmt,
            scope: dict[str, str], context: str,
            permissions: frozenset, guild_only: bool) -> None:
        value_type = self._check_expr(
            expr, scope, context, permissions, guild_only)
        if value_type not in {"number", "unknown"}:
            raise self.error(
                f"{key} は数値にしてください。", stmt.line)
        if isinstance(expr, ast.Literal):
            value = expr.value
            if key == "delete_days" and not (
                    float(value).is_integer() and 0 <= value <= 7):
                raise self.error(
                    "delete_days は0〜7の整数にしてください。",
                    stmt.line)
            if key == "volume" and not 0 <= value <= 2:
                raise self.error(
                    "volume は0〜2にしてください。", stmt.line)
            if key == "rate" and not 0.5 <= value <= 2:
                raise self.error(
                    "rate は0.5〜2にしてください。", stmt.line)
            if key == "speaker" and not (
                    float(value).is_integer()
                    and 0 <= value <= 10000):
                raise self.error(
                    "speaker は0〜10000の整数にしてください。",
                    stmt.line)
            if key == "delay" and not 0 <= value <= 3600:
                raise self.error(
                    "delay は0〜3600秒にしてください。",
                    stmt.line)
            if key == "position" and not (
                    float(value).is_integer()
                    and 0 <= value <= 1000):
                raise self.error(
                    "position は0〜1000の整数にしてください。",
                    stmt.line)
            if key == "default_thread_slowmode" and not (
                    float(value).is_integer()
                    and 0 <= value <= 21600):
                raise self.error(
                    "default_thread_slowmode は0〜21600秒の"
                    "整数にしてください。", stmt.line)
            if key == "slowmode" and not (
                    float(value).is_integer()
                    and 0 <= value <= 21600):
                raise self.error(
                    "slowmode は0〜21600秒の整数に"
                    "してください。", stmt.line)
            if key == "auto_archive_minutes" and (
                    value not in THREAD_AUTO_ARCHIVE_MINUTES):
                raise self.error(
                    "auto_archive_minutes は60、1440、4320、"
                    "10080のどれかにしてください。", stmt.line)
            if key == "mention_limit" and not (
                    float(value).is_integer()
                    and 1 <= value <= 50):
                raise self.error(
                    "mention_limit は1〜50の整数に"
                    "してください。", stmt.line)
            if key == "timeout_minutes" and not (
                    float(value).is_integer()
                    and 1 <= value <= 40320):
                raise self.error(
                    "timeout_minutes は1〜40320の整数に"
                    "してください。", stmt.line)
            if key == "afk_timeout" and value not in {
                    60, 300, 900, 1800, 3600}:
                raise self.error(
                    "afk_timeout は60、300、900、1800、"
                    "3600のどれかにしてください。", stmt.line)
            if key == "max_seconds" and not (
                    float(value).is_integer()
                    and 1 <= value <= 600):
                raise self.error(
                    "max_seconds は1〜600の整数に"
                    "してください。", stmt.line)
            if (key == "volume"
                    and stmt.kind == "edit_soundboard_sound"
                    and not 0 <= value <= 1):
                raise self.error(
                    "サウンドボードの volume は0〜1に"
                    "してください。", stmt.line)

    # 📌 日時・素材パス・文字列リストの検査
    def _check_datetime_text(self, text: str, line: int,
                             what: str) -> None:
        from datetime import datetime

        normalized = text.strip()
        if normalized.endswith("Z"):
            normalized = normalized[:-1] + "+00:00"
        try:
            parsed = datetime.fromisoformat(normalized)
        except ValueError:
            raise self.error(
                f"{what} は ISO 8601 の日時にしてください"
                "（例: \"2026-12-24T19:00:00+09:00\"）。",
                line) from None
        if parsed.tzinfo is None:
            raise self.error(
                f"{what} にはタイムゾーンが必要です"
                "（例: \"2026-12-24T19:00:00+09:00\"）。", line)

    def _check_asset_path(self, text: str, line: int, what: str,
                          extensions: set[str]) -> None:
        if "://" in text or text.startswith(("http:", "https:")):
            raise self.error(
                f"{what} ではURLを使えません。Botフォルダへ置いた"
                "ファイルの相対パスを指定してください。", line)
        if text.startswith(("/", "~")) or ".." in text.split("/"):
            raise self.error(
                f"{what} のパスはBotフォルダ内の相対パスに"
                "してください（例: assets/icon.png）。", line)
        suffix = "." + text.rsplit(".", 1)[-1].lower() \
            if "." in text else ""
        if suffix not in extensions:
            raise self.error(
                f"{what} に使えるのは "
                + "、".join(sorted(extensions))
                + " ファイルです。", line)

    def _check_string_list_literal(self, key: str, expr: object,
                                   line: int) -> None:
        if not isinstance(expr, ast.ListLiteral):
            return
        limits = {
            "tags": (5, 100), "keywords": (1000, 60),
            "regex_patterns": (10, 260), "allow_list": (1000, 60),
            "presets": (3, 30), "actions": (5, 40),
        }
        if key in limits:
            max_count, max_length = limits[key]
            if len(expr.items) > max_count:
                raise self.error(
                    f"{key} は{max_count}件までにしてください。",
                    line)
            for item in expr.items:
                if isinstance(item, ast.Literal) and isinstance(
                        item.value, str) and len(item.value) > max_length:
                    raise self.error(
                        f"{key} の各項目は{max_length}文字以内に"
                        "してください。", line)
        enum_values = {
            "presets": AUTOMOD_PRESETS,
            "actions": AUTOMOD_ACTION_TYPES,
        }.get(key)
        if enum_values is not None:
            for item in expr.items:
                if isinstance(item, ast.Literal) and isinstance(
                        item.value, str) and (
                        item.value not in enum_values):
                    raise self.error(
                        f"{key} は "
                        + "、".join(sorted(enum_values))
                        + " のどれかにしてください。", line)

    def _check_audio_path(self, text: str, line: int) -> None:
        # 💡 安全側として、Botフォルダ内の相対パスだけを許可する
        if "://" in text or text.startswith(("http:", "https:")):
            raise self.error(
                "play ではURLを再生できません。Botフォルダへ置いた"
                "音声ファイルの相対パスを指定してください。", line)
        if text.startswith(("/", "~")) or ".." in text.split("/"):
            raise self.error(
                "play のパスはBotフォルダ内の相対パスにしてください"
                "（例: audio/chime.mp3）。", line)
        suffix = "." + text.rsplit(".", 1)[-1].lower() if "." in text else ""
        if suffix not in AUDIO_EXTENSIONS:
            raise self.error(
                "play できるのは mp3、wav、ogg、opus、m4a、flac、"
                "webm ファイルです。", line)

    def _check_video_path(self, text: str, line: int) -> None:
        # 💡 playと同じく、Botフォルダ内の相対パスだけを許可する
        if "://" in text or text.startswith(("http:", "https:")):
            raise self.error(
                "start_video ではURLを配信できません。Botフォルダへ"
                "置いた動画ファイルの相対パスを指定してください。", line)
        if text.startswith(("/", "~")) or ".." in text.split("/"):
            raise self.error(
                "start_video のパスはBotフォルダ内の相対パスに"
                "してください（例: video/clip.mp4）。", line)
        suffix = "." + text.rsplit(".", 1)[-1].lower() if "." in text else ""
        if suffix not in VIDEO_EXTENSIONS:
            raise self.error(
                "start_video できるのは mp4、mov、webm、mkv "
                "ファイルです。", line)

    # 📌 メディア送信の検査
    def _require_declared(self, permission: str,
                          permissions: frozenset, line: int,
                          what: str) -> None:
        if (permission not in permissions
                and "administrator" not in permissions):
            raise self.error(
                f"{what} には permission {permission}"
                f"（{PERMISSIONS[permission]}）か "
                f"bot_permission {permission} の宣言が必要です。",
                line)

    def _check_media_send(self, attachments: list, stickers: list,
                          media_urls: list, scope: dict[str, str],
                          context: str, permissions: frozenset,
                          guild_only: bool, line: int, *,
                          allow_sticker: bool = True) -> None:
        if len(attachments) > 10:
            raise self.error("attach は10件までです。", line)
        if attachments:
            self._require_declared(
                "attach_files", permissions, line, "attach")
        for expr in attachments:
            value_type = self._check_expr(
                expr, scope, context, permissions, guild_only)
            if value_type not in {
                    "string", "file", "attachment", "list", "unknown"}:
                raise self.error(
                    "attach の後ろにはファイルのパス、file、"
                    "attachment が必要です"
                    "（例: attach \"assets/cat.png\"）。", line)
            if isinstance(expr, ast.Literal) and isinstance(
                    expr.value, str):
                try:
                    validate_relative_path(
                        expr.value, "attach", SEND_EXTENSIONS)
                except SabaError as exc:
                    raise self.error(str(exc), line) from exc
        if len(stickers) > 3:
            raise self.error("sticker は3件までです。", line)
        if stickers:
            if not allow_sticker:
                raise self.error(
                    "この送信では sticker を使えません。"
                    "reply / send で送ってください。", line)
            self._require_declared(
                "use_external_stickers", permissions, line, "sticker")
        for expr in stickers:
            value_type = self._check_expr(
                expr, scope, context, permissions, guild_only)
            if value_type not in {"sticker", "string", "unknown"}:
                raise self.error(
                    "sticker の後ろにはステッカーか名前・IDが"
                    "必要です。", line)
        if len(media_urls) > 5:
            raise self.error("video / gif は合わせて5件までです。", line)
        if media_urls:
            self._require_declared(
                "embed_links", permissions, line, "video / gif")
        for kind, expr in media_urls:
            value_type = self._check_expr(
                expr, scope, context, permissions, guild_only)
            if value_type not in {"string", "unknown"}:
                raise self.error(
                    f"{kind} の後ろにはURLの文字列が必要です。", line)
            if isinstance(expr, ast.Literal) and isinstance(
                    expr.value, str):
                self._check_media_url(kind, expr.value, line)

    def _check_media_url(self, kind: str, url: str, line: int) -> None:
        if not url.startswith("https://"):
            raise self.error(
                f"{kind} のURLは https:// で始めてください。", line)
        path = url.split("?", 1)[0].split("#", 1)[0].lower()
        if kind == "video" and not path.endswith(
                (".mp4", ".webm", ".mov", ".m4v")):
            raise self.error(
                "video のURLは mp4、webm、mov、m4v のどれかで"
                "終わるものにしてください。", line)
        if kind == "gif" and not (
                path.endswith(".gif")
                or "tenor.com" in url or "giphy.com" in url):
            raise self.error(
                "gif のURLは .gif で終わるか、Tenor / GIPHY の"
                "URLにしてください。", line)

    # 📌 送信オプションの検査
    def _check_send_options(self, options: dict, scope: dict[str, str],
                            context: str, permissions: frozenset,
                            guild_only: bool, line: int, *,
                            allow_reference: bool,
                            allow_sticker: bool = True,
                            allow_silent: bool = True) -> None:
        # 💡 silent は新規送信だけの修飾で、編集では使えない
        if "silent" in options:
            if not isinstance(options["silent"], bool):
                raise self.error(
                    "silent は引数を取らない修飾です。"
                    "そのまま silent と書いてください。", line)
            if options["silent"] and not allow_silent:
                raise self.error(
                    "silent は新規送信でだけ使えます。"
                    "edit_message と update の編集では"
                    "通知を抑えられません。", line)
        for kind in options.get("allow_mentions", []):
            if kind not in MENTION_KINDS:
                raise self.error(
                    f"知らないメンション種別 {kind} です。"
                    + suggestion_suffix(kind, MENTION_KINDS)
                    + "使えるのは "
                    "users、roles、everyone、replied_user です。", line)
        for expr in options.get("allow_targets", []):
            target_type = self._check_expr(
                expr, scope, context, permissions, guild_only)
            if target_type not in {
                    "member", "user", "role", "mentionable", "unknown"}:
                raise self.error(
                    "allow_mention の後ろにはメンバー・ユーザー・"
                    "ロール・mentionable が必要です。", line)
        reference = options.get("reference")
        if reference is not None:
            if not allow_reference:
                raise self.error(
                    "reply_to は send と、メッセージへの reply でだけ"
                    "使えます。コマンドや部品の返信には使えません。",
                    line)
            reference_type = self._check_expr(
                reference, scope, context, permissions, guild_only)
            if reference_type not in {"message", "unknown"}:
                raise self.error(
                    "reply_to の後ろにはメッセージが必要です。", line)
        self._check_media_send(
            list(options.get("attachments", [])),
            list(options.get("stickers", [])),
            list(options.get("media_urls", [])),
            scope, context, permissions, guild_only, line,
            allow_sticker=allow_sticker)

    # 📌 一括削除の検査
    def _check_purge(self, channel_expr: object, options: dict,
                     scope: dict[str, str], context: str,
                     permissions: frozenset, guild_only: bool,
                     line: int) -> None:
        self._require_permission(
            "purge_messages", permissions, guild_only, context, line)
        channel_type = self._check_expr(
            channel_expr, scope, context, permissions, guild_only)
        if channel_type not in {"channel", "unknown"}:
            raise self.error(
                "purge_messages の最初にはチャンネルが必要です。", line)
        if "limit" not in options:
            raise self.error(
                "purge_messages には上限が必須です"
                "（例: purge_messages channel limit 50）。", line)
        for key, expr in options.items():
            if key not in {"limit", "from", "contains", "reason",
                           "before", "after"}:
                raise self.error(
                    f"purge_messages に {key} は書けません。", line)
            value_type = self._check_expr(
                expr, scope, context, permissions, guild_only)
            if key == "limit":
                if value_type not in {"number", "unknown"}:
                    raise self.error(
                        "purge_messages の limit は整数にしてください。",
                        line)
                if isinstance(expr, ast.Literal):
                    value = expr.value
                    if (not isinstance(value, (int, float))
                            or isinstance(value, bool)
                            or not float(value).is_integer()
                            or not 1 <= value <= 100):
                        raise self.error(
                            "purge_messages の limit は1〜100の整数に"
                            "してください。", line)
            elif key == "from":
                if value_type not in {"member", "user", "unknown"}:
                    raise self.error(
                        "purge_messages の from にはメンバーが"
                        "必要です。", line)
            elif key in {"contains", "reason"}:
                if value_type not in {"string", "unknown"}:
                    raise self.error(
                        f"purge_messages の {key} は文字列に"
                        "してください。", line)
                if key == "contains" and (
                        self.program.bot is not None
                        and "message_content" not in self.program.bot.intents):
                    raise self.error(
                        "purge_messages の contains には bot 宣言の "
                        "intents に message_content が必要です。", line)
            elif key in {"before", "after"}:
                if value_type not in {"message", "unknown"}:
                    raise self.error(
                        f"purge_messages の {key} にはメッセージが"
                        "必要です。", line)

    # 📌 画面部品の検査
    def _check_payload(self, payload: ast.PayloadDecl,
                       scope: dict[str, str], context: str,
                       permissions: frozenset = frozenset(),
                       guild_only: bool = False, *,
                       ephemeral: bool = False,
                       allow_poll: bool = True,
                       allow_reference: bool = True,
                       allow_sticker: bool = True,
                       allow_clear: bool = False,
                       allow_silent: bool = True) -> None:
        if payload.content is not None:
            self._check_text_expr(payload.content, scope, context, "content",
                permissions, guild_only)
        if len(payload.embeds) > 10:
            raise self.error("embed は10件までです。", payload.line)
        for embed in payload.embeds:
            self._check_embed(embed, scope, context, permissions, guild_only)
        if len(payload.buttons) > 25:
            raise self.error("button は25件までです。", payload.line)
        if len(payload.selects) > 5:
            raise self.error("select は5件までです。", payload.line)
        if payload.pages and (payload.content is not None or payload.embeds):
            raise self.error(
                "pages と content / embed は同じ返信に書けません。",
                payload.line)
        if payload.pages and (payload.buttons or payload.selects):
            raise self.error(
                "pages と buttons / select は同じ返信に書けません。",
                payload.line)
        if payload.layout is not None:
            if (payload.content is not None or payload.embeds
                    or payload.pages or payload.buttons
                    or payload.selects or payload.poll is not None):
                raise self.error(
                    "layout と content / embed / pages / buttons / "
                    "select / poll は同じ返信に書けません。ボタンと"
                    "選択メニューは layout の action_row の中へ"
                    "書いてください。", payload.line)
            self._check_layout(payload.layout, scope, context,
                               permissions, guild_only)
        if payload.pages and (payload.attachments or payload.stickers
                              or payload.media_urls):
            raise self.error(
                "pages と attach / sticker / video / gif は同じ返信に"
                "書けません。", payload.line)
        if payload.layout is not None and (
                payload.stickers or payload.media_urls):
            raise self.error(
                "layout と sticker / video / gif は同じ返信に"
                "書けません。attach は書けます。", payload.line)
        if payload.poll is not None and (
                payload.attachments or payload.stickers
                or payload.media_urls):
            raise self.error(
                "poll と attach / sticker / video / gif は同じ返信に"
                "書けません。", payload.line)
        if payload.clear_attachments and not allow_clear:
            raise self.error(
                "clear_attachments は edit_message と update でだけ"
                "書けます。", payload.line)
        if payload.clear_attachments and payload.attachments:
            raise self.error(
                "clear_attachments と attach は同時に書けません。",
                payload.line)
        self._check_media_send(
            payload.attachments, payload.stickers, payload.media_urls,
            scope, context, permissions, guild_only, payload.line,
            allow_sticker=allow_sticker)
        if payload.poll is not None:
            if not allow_poll:
                raise self.error(
                    "poll は reply / followup / send / send_dm でだけ"
                    "使えます。", payload.line)
            if ephemeral:
                raise self.error(
                    "poll は ephemeral 返信には使えません。",
                    payload.line)
            if (payload.embeds or payload.pages or payload.buttons
                    or payload.selects):
                raise self.error(
                    "poll と embed / pages / buttons / select は"
                    "同じ返信に書けません。", payload.line)
            self._check_poll(payload.poll, scope, context, permissions,
                             guild_only)
        self._check_send_options(
            {"allow_mentions": payload.allow_mentions,
             "allow_targets": payload.allow_targets,
             "reference": payload.reference,
             "silent": bool(payload.silent)},
            scope, context, permissions, guild_only, payload.line,
            allow_reference=allow_reference,
            allow_silent=allow_silent)
        if payload.timeout is not None and not 1 <= payload.timeout <= 86400:
            raise self.error("timeout は1〜86400秒にしてください。", payload.line)
        # 💡 buttonとselectでIDを共有し、行数容量も検査する
        # 💡 （selectは1行占有、buttonは5件で1行、最大5行。
        # 💡 超えると実接続でView生成が失敗する）
        seen_components: set[str] = set()
        for button in payload.buttons:
            self._check_button(button, scope, context, permissions,
                               guild_only, seen_components)
        for select in payload.selects:
            self._check_select(select, scope, context, permissions,
                               guild_only, seen_components)
        if len(payload.buttons) + len(payload.selects) > 25:
            raise self.error(
                "button と select は合わせて25件までです。", payload.line)
        rows = len(payload.selects) + (
            (len(payload.buttons) + 4) // 5 if payload.buttons else 0)
        if rows > 5:
            raise self.error(
                "button と select は合わせて5行までです"
                "（selectは1行、buttonは5件で1行）。", payload.line)
        if payload.pages:
            if len(payload.pages) > 25:
                raise self.error("page は25件までです。", payload.line)
            for page in payload.pages:
                if page.content is None and not page.embeds:
                    raise self.error(
                        "page には content か embed が必要です。", page.line)
                if page.content is not None:
                    self._check_text_expr(
                        page.content, scope, context, "content",
                        permissions, guild_only)
                if len(page.embeds) > 10:
                    raise self.error("embed は10件までです。", page.line)
                for embed in page.embeds:
                    self._check_embed(embed, scope, context,
                        permissions, guild_only)
        if (payload.content is None and not payload.embeds
                and not payload.pages and not payload.buttons
                and not payload.selects and payload.layout is None
                and payload.poll is None and not payload.attachments
                and not payload.stickers and not payload.media_urls
                and not payload.clear_attachments):
            raise self.error("返信ブロックが空です。", payload.line)

    def _check_button(self, button: ast.ButtonDecl,
                      scope: dict[str, str], context: str,
                      permissions: frozenset, guild_only: bool,
                      seen: set[str]) -> None:
        if button.id in seen:
            raise self.error(
                f"ボタン {button.id} が重なっています。", button.line)
        seen.add(button.id)
        self._check_text_expr(button.label, scope, context, "button のラベル",
            permissions, guild_only)
        if button.style not in {
                "primary", "secondary", "success", "danger", "link"}:
            raise self.error(
                "button の style は primary、secondary、success、"
                "danger、link のどれかです。", button.line)
        if button.style == "link":
            if button.url is None:
                raise self.error(
                    "link ボタンには url が必要です。", button.line)
            self._check_text_expr(button.url, scope, context, "url",
                permissions, guild_only)
            self._check_url(button.url, button.line, "link ボタンの url")
            if button.persistent:
                raise self.error(
                    "link ボタンに persistent は書けません。", button.line)
        elif button.url is not None:
            raise self.error(
                "url は link ボタンだけに書けます。", button.line)
        if button.emoji is not None:
            self._check_text_expr(button.emoji, scope, context, "emoji",
                permissions, guild_only)
        if button.persistent:
            self._require_literal(button.label, button.line,
                                  "persistent ボタンのラベル")
            if button.emoji is not None:
                self._require_literal(button.emoji, button.line,
                                      "persistent ボタンの emoji")
        self.component_ids["button"].append(
            (button.id, button.line, button.style != "link"))

    def _check_select(self, select: ast.SelectDecl,
                      scope: dict[str, str], context: str,
                      permissions: frozenset, guild_only: bool,
                      seen: set[str]) -> None:
        if select.id in seen:
            raise self.error(
                f"選択メニュー {select.id} が重なっています。", select.line)
        seen.add(select.id)
        if select.kind not in SELECT_KINDS:
            raise self.error(
                "select の種類は user、role、channel、mentionable の"
                "どれかです（文字列選択は種類を書きません）。",
                select.line)
        self._check_text_expr(
            select.placeholder, scope, context, "placeholder",
            permissions, guild_only)
        if (not 0 <= select.min_values <= 25
                or not 1 <= select.max_values <= 25):
            raise self.error(
                "min_values と max_values の範囲が正しくありません。",
                select.line)
        if select.min_values > select.max_values:
            raise self.error(
                "min_values が max_values より大きくなっています。",
                select.line)
        if select.kind == "string":
            if select.channel_types:
                raise self.error(
                    "channel_types は channel 選択だけに書けます。",
                    select.line)
            self._check_select_options(
                select.options, select.line, scope, context,
                permissions, guild_only, persistent=select.persistent)
            if select.max_values > len(select.options):
                raise self.error(
                    "max_values は option の件数以下にしてください。",
                    select.line)
            defaults = [o for o in select.options if o.default]
            if select.default is not None and defaults:
                raise self.error(
                    "select の default と option の default は"
                    "どちらかだけ書いてください。", select.line)
            if len(defaults) > select.max_values:
                raise self.error(
                    "default の option が max_values を超えています。",
                    select.line)
        else:
            if select.options:
                raise self.error(
                    "対象を選ぶ選択メニューに option は書けません。",
                    select.line)
            if select.kind == "channel":
                for channel_type in select.channel_types:
                    if channel_type not in CHANNEL_TYPES:
                        raise self.error(
                            f"知らないチャンネルの種類 {channel_type} です。"
                                + suggestion_suffix(
                                    channel_type, CHANNEL_TYPES)
                                + "使えるのは "
                                + "、".join(sorted(CHANNEL_TYPES))
                                + " です。", select.line)
            elif select.channel_types:
                raise self.error(
                    "channel_types は channel 選択だけに書けます。",
                    select.line)
        if select.default is not None:
            default_type = self._check_expr(
                select.default, scope, context, permissions, guild_only)
            expected = {
                "string": {"string", "list"},
                "user": {"member", "user", "list"},
                "role": {"role", "list"},
                "channel": {"channel", "list"},
                "mentionable": {"mentionable", "member", "user",
                                "role", "list"},
            }[select.kind]
            if default_type not in expected | {"unknown"}:
                raise self.error(
                    "select の default の型が選択の種類と"
                    "合っていません。", select.line)
            if select.persistent:
                raise self.error(
                    "persistent select に default は書けません"
                    "（再起動後に復元できないためです）。",
                    select.line)
        if select.persistent:
            self._require_literal(
                select.placeholder, select.line,
                "persistent select の placeholder")
        self.component_ids["select"].append((select.id, select.line, True))

    def _check_select_options(self, options: list, line: int,
                              scope: dict[str, str], context: str,
                              permissions: frozenset, guild_only: bool,
                              *, persistent: bool) -> None:
        if not 1 <= len(options) <= 25:
            raise self.error(
                "select の option は1〜25件にしてください。", line)
        seen_values: set[str] = set()
        for option in options:
            if scope:
                self._check_text_expr(
                    option.value, scope, context, "option の値",
                    permissions, guild_only)
                self._check_text_expr(
                    option.label, scope, context, "option のラベル",
                    permissions, guild_only)
                if option.description is not None:
                    self._check_text_expr(
                        option.description, scope, context, "option の説明",
                        permissions, guild_only)
                if option.emoji is not None:
                    self._check_text_expr(
                        option.emoji, scope, context, "emoji",
                        permissions, guild_only)
            else:
                # 💡 モーダル宣言の option は固定文字列だけ
                for expr, what in (
                        (option.value, "値"), (option.label, "ラベル"),
                        (option.description, "説明"),
                        (option.emoji, "emoji")):
                    if expr is not None and not isinstance(
                            expr, ast.Literal):
                        raise self.error(
                            f"モーダルの option の{what}は固定の文字列に"
                            "してください。", option.line)
            if isinstance(option.value, ast.Literal):
                value = str(option.value.value)
                if value in seen_values:
                    raise self.error(
                        "select の option の値が重なっています。",
                        option.line)
                seen_values.add(value)
                if len(value) > 100:
                    raise self.error(
                        "option の値は100文字以内にしてください。",
                        option.line)
            if isinstance(option.label, ast.Literal) and len(
                    str(option.label.value)) > 100:
                raise self.error(
                    "option のラベルは100文字以内にしてください。",
                    option.line)
            if persistent:
                for expr, what in (
                        (option.value, "値"), (option.label, "ラベル"),
                        (option.description, "説明"),
                        (option.emoji, "emoji")):
                    if expr is not None:
                        self._require_literal(
                            expr, option.line,
                            f"persistent select の option の{what}")

    # 📌 投票の検査
    def _check_poll(self, poll: ast.PollDecl, scope: dict[str, str],
                    context: str, permissions: frozenset,
                    guild_only: bool) -> None:
        if "send_polls" not in permissions and (
                "administrator" not in permissions):
            raise self.error(
                "poll には permission send_polls（投票の作成）か "
                "bot_permission send_polls の宣言が必要です。",
                poll.line)
        if poll.question is None:
            raise self.error("poll には question が必要です。", poll.line)
        self._check_text_expr(
            poll.question, scope, context, "poll の question",
            permissions, guild_only)
        if isinstance(poll.question, ast.Literal) and not (
                1 <= len(str(poll.question.value)) <= 300):
            raise self.error(
                "poll の question は1〜300文字にしてください。",
                poll.line)
        if not 2 <= len(poll.answers) <= 10:
            raise self.error(
                "poll の answer は2〜10件にしてください。", poll.line)
        for text, emoji, line in poll.answers:
            self._check_text_expr(
                text, scope, context, "poll の answer",
                permissions, guild_only)
            if isinstance(text, ast.Literal) and not (
                    1 <= len(str(text.value)) <= 55):
                raise self.error(
                    "poll の answer は1〜55文字にしてください。", line)
            if emoji is not None:
                self._check_text_expr(
                    emoji, scope, context, "poll の emoji",
                    permissions, guild_only)
        if poll.duration_hours is not None:
            duration_type = self._check_expr(
                poll.duration_hours, scope, context, permissions,
                guild_only)
            if duration_type not in {"number", "unknown"}:
                raise self.error(
                    "poll の duration は数値にしてください。", poll.line)
            if isinstance(poll.duration_hours, ast.Literal):
                value = poll.duration_hours.value
                if (not float(value).is_integer()
                        or not 1 <= value <= 768):
                    raise self.error(
                        "poll の期間は1〜768時間（32日）に"
                        "してください。", poll.line)

    # 📌 Components V2 レイアウトの検査
    def _check_layout(self, layout: ast.LayoutDecl,
                      scope: dict[str, str], context: str,
                      permissions: frozenset, guild_only: bool) -> None:
        if not layout.items:
            raise self.error("layout が空です。", layout.line)
        seen_buttons: set[str] = set()
        seen_selects: set[str] = set()
        count = 0
        text_total = 0
        # 💡 永続部品を含む layout は再起動後に復元するため固定文字列だけ
        persistent_layout = False
        scan = list(layout.items)
        while scan:
            entry = scan.pop()
            scan.extend(entry.children)
            accessory = getattr(entry, "accessory", None)
            if accessory is not None and hasattr(accessory, "persistent"):
                persistent_layout = persistent_layout or bool(
                    accessory.persistent)
            elif accessory is not None:
                scan.append(accessory)
            persistent_layout = persistent_layout or any(
                b.persistent for b in entry.buttons) or any(
                sel.persistent for sel in entry.selects)

        def walk(item: ast.LayoutItem, inside_container: bool) -> None:
            nonlocal count, text_total
            count += 1
            if item.kind == "container":
                if inside_container:
                    raise self.error(
                        "container の中に container は書けません。",
                        item.line)
                color = item.options.get("color")
                if color is not None and persistent_layout:
                    self._require_literal(
                        color, item.line, "persistent layout の color")
                if color is not None:
                    self._check_text_expr(
                        color, scope, context, "container の color",
                        permissions, guild_only)
                    if isinstance(color, ast.Literal) and not re.fullmatch(
                            r"#[0-9A-Fa-f]{6}", str(color.value)):
                        raise self.error(
                            "color は #RRGGBB の形で書いてください。",
                            item.line)
                if not item.children:
                    raise self.error(
                        "container が空です。", item.line)
                for child in item.children:
                    walk(child, True)
            elif item.kind == "text":
                if persistent_layout:
                    self._require_literal(
                        item.value, item.line, "persistent layout の text")
                self._check_text_expr(
                    item.value, scope, context, "layout の text",
                    permissions, guild_only)
                if isinstance(item.value, ast.Literal):
                    text_total += len(str(item.value.value))
            elif item.kind == "separator":
                pass
            elif item.kind == "section":
                if not 1 <= len(item.children) <= 3:
                    raise self.error(
                        "section の text は1〜3件にしてください。",
                        item.line)
                if item.accessory is None:
                    raise self.error(
                        "section には thumbnail か button が必要です。",
                        item.line)
                for child in item.children:
                    walk(child, inside_container)
                accessory = item.accessory
                if isinstance(accessory, ast.ButtonDecl):
                    count += 1
                    self._check_button(
                        accessory, scope, context, permissions,
                        guild_only, seen_buttons)
                else:
                    walk(accessory, inside_container)
            elif item.kind == "thumbnail":
                if persistent_layout:
                    self._require_literal(
                        item.value, item.line,
                        "persistent layout の thumbnail")
                self._check_text_expr(
                    item.value, scope, context, "thumbnail",
                    permissions, guild_only)
                self._check_url(item.value, item.line, "thumbnail")
                description = item.options.get("description")
                if description is not None:
                    self._check_text_expr(
                        description, scope, context,
                        "thumbnail の description", permissions, guild_only)
            elif item.kind == "gallery":
                if not 1 <= len(item.children) <= 10:
                    raise self.error(
                        "gallery の image は1〜10件にしてください。",
                        item.line)
                for child in item.children:
                    walk(child, inside_container)
            elif item.kind == "image":
                if persistent_layout:
                    self._require_literal(
                        item.value, item.line,
                        "persistent layout の image")
                self._check_text_expr(
                    item.value, scope, context, "gallery の image",
                    permissions, guild_only)
                self._check_url(item.value, item.line, "gallery の image")
                description = item.options.get("description")
                if description is not None:
                    self._check_text_expr(
                        description, scope, context,
                        "image の description", permissions, guild_only)
            elif item.kind == "action_row":
                if item.selects and item.buttons:
                    raise self.error(
                        "action_row には button か select のどちらか"
                        "だけ書けます。", item.line)
                if len(item.selects) > 1:
                    raise self.error(
                        "action_row の select は1件だけです。", item.line)
                if len(item.buttons) > 5:
                    raise self.error(
                        "action_row の button は5件までです。", item.line)
                if not item.buttons and not item.selects:
                    raise self.error(
                        "action_row が空です。", item.line)
                for button in item.buttons:
                    count += 1
                    self._check_button(
                        button, scope, context, permissions, guild_only,
                        seen_buttons)
                for select in item.selects:
                    count += 1
                    self._check_select(
                        select, scope, context, permissions, guild_only,
                        seen_selects)
            else:  # pragma: no cover - 内部エラー
                raise self.error("知らない layout 部品です。", item.line)

        for item in layout.items:
            walk(item, False)
        if count > 40:
            raise self.error(
                "layout の部品は合計40件までです。", layout.line)
        if text_total > 4000:
            raise self.error(
                "layout の text は合計4000文字以内にしてください。",
                layout.line)

    def _check_url(self, expr: object, line: int, what: str) -> None:
        if isinstance(expr, ast.Literal):
            text = str(expr.value)
            if not (text.startswith(("https://", "http://",
                                      "attachment://"))
                    and len(text) <= 2048):
                raise self.error(
                    f"{what} は https:// か http:// で始まるURLに"
                    "してください。", line)

    def _check_embed(self, embed: ast.EmbedDecl,
                     scope: dict[str, str], context: str,
                     permissions: frozenset = frozenset(),
                     guild_only: bool = False) -> None:
        seen: set[str] = set()
        limits = {"title": 256, "description": 4096, "footer": 2048,
                  "author": 256}
        for key, expr, line in embed.items:
            if key in seen:
                raise self.error(f"embed の {key} が重なっています。", line)
            seen.add(key)
            self._check_text_expr(expr, scope, context, key,
                permissions, guild_only)
            if key in limits and isinstance(expr, ast.Literal):
                if len(str(expr.value)) > limits[key]:
                    raise self.error(
                        f"embed の {key} は{limits[key]}文字以内に"
                        "してください。", line)
            if key == "color" and isinstance(expr, ast.Literal):
                if not re.fullmatch(r"#[0-9A-Fa-f]{6}", str(expr.value)):
                    raise self.error(
                        "color は #RRGGBB の形で書いてください。", line)
            if key in {"url", "thumbnail", "image", "author_url",
                       "author_icon", "footer_icon"}:
                self._check_url(expr, line, f"embed の {key}")
            if key == "timestamp" and isinstance(expr, ast.Literal):
                text = str(expr.value)
                if text != "now" and not re.fullmatch(
                        r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2})?"
                        r"(\.\d+)?(Z|[+-]\d{2}:?\d{2})?", text):
                    raise self.error(
                        "timestamp は now か ISO 8601 形式"
                        "（例: \"2026-12-23T12:00:00+09:00\"）で"
                        "書いてください。", line)
        if len(embed.fields) > 25:
            raise self.error("embed の field は25件までです。", embed.line)
        for field_decl in embed.fields:
            self._check_text_expr(field_decl.name, scope, context, "field 名",
                permissions, guild_only)
            self._check_text_expr(field_decl.value, scope, context, "field の値",
                permissions, guild_only)
            if isinstance(field_decl.name, ast.Literal) and len(
                    str(field_decl.name.value)) > 256:
                raise self.error(
                    "field 名は256文字以内にしてください。", field_decl.line)
            if isinstance(field_decl.value, ast.Literal) and len(
                    str(field_decl.value.value)) > 1024:
                raise self.error(
                    "field の値は1024文字以内にしてください。",
                    field_decl.line)
        if not embed.items and not embed.fields:
            raise self.error("embed が空です。", embed.line)

    def _check_text_expr(self, expr: object, scope: dict[str, str],
                         context: str, what: str,
                         permissions: frozenset = frozenset(),
                         guild_only: bool = False) -> None:
        value_type = self._check_expr(expr, scope, context, permissions,
                                      guild_only)
        if value_type not in {"string", "number", "boolean", "unknown"}:
            raise self.error(f"{what} は文字列にしてください。",
                             getattr(expr, "line", 1))

    def _require_literal(self, expr: object, line: int, what: str) -> None:
        if not isinstance(expr, ast.Literal):
            raise self.error(
                f"{what}は固定の文字列にしてください。再起動後も"
                "部品を復元するためです。", line)


    # 📌 式の検査と型推論
    def _check_expr(
        self, expr: object, scope: dict[str, str], context: str,
        permissions: frozenset = frozenset(), guild_only: bool = False,
    ) -> str:
        filename = getattr(expr, "filename", None)
        if filename:
            self._current_filename = filename
        if isinstance(expr, ast.Literal):
            if expr.value is None:
                return "none"
            if isinstance(expr.value, bool):
                return "boolean"
            if isinstance(expr.value, str):
                self._warn_token_like(expr.value, expr.line)
                return "string"
            if isinstance(expr.value, (int, float)):
                return "number"
            return "unknown"
        if isinstance(expr, ast.ListLiteral):
            if len(expr.items) > 10000:
                raise self.error(
                    "リストは10000件までです。", expr.line)
            for item in expr.items:
                self._check_expr(item, scope, context, permissions,
                                 guild_only)
            return "list"
        if isinstance(expr, ast.RecordLiteral):
            seen_keys: set[str] = set()
            for key, value in expr.items:
                if key in seen_keys:
                    raise self.error(
                        f"レコードのキー {key} が重なっています。",
                        expr.line)
                seen_keys.add(key)
                self._check_expr(value, scope, context, permissions,
                                 guild_only)
            return "record"
        if isinstance(expr, ast.Index):
            target_type = self._check_expr(
                expr.target, scope, context, permissions, guild_only)
            index_type = self._check_expr(
                expr.index, scope, context, permissions, guild_only)
            if target_type == "record":
                if index_type not in {"string", "unknown"}:
                    raise self.error(
                        "レコードのキーは文字列にしてください。",
                        expr.line)
            elif target_type in {"list", "string", "unknown"}:
                if index_type not in {"number", "unknown"}:
                    raise self.error(
                        "添字は整数にしてください。", expr.line)
            else:
                raise self.error(
                    "添字を使えるのはリスト・文字列・レコードです。",
                    expr.line)
            return "string" if target_type == "string" else "unknown"
        if isinstance(expr, ast.StringTemplate):
            for part in expr.parts:
                if isinstance(part, str):
                    self._warn_token_like(part, expr.line)
                else:
                    self._check_expr(part, scope, context,
                        permissions, guild_only)
            return "string"
        if isinstance(expr, ast.Var):
            if expr.name not in scope:
                store_scopes = {
                    "guild_store": "guild", "member_store": "member",
                    "global_store": "global"}
                if expr.name in store_scopes:
                    scope_name = store_scopes[expr.name]
                    if scope_name not in self.store_decls:
                        raise self.error(
                            f"{expr.name} を使うには store {scope_name} の"
                            "宣言が必要です。", expr.line)
                    raise self.error(
                        f"この場所では {expr.name} を使えません。",
                        expr.line)
                raise self.error(
                    f"変数 {expr.name} がありません。"
                    + suggestion_suffix(expr.name, scope)
                    + "最初は let で宣言するか、"
                    "コマンドの option で受け取ってください。",
                    expr.line)
            if expr.name == "voice":
                self._require_voice_intent(expr.line, "voice")
            return scope[expr.name]
        if isinstance(expr, ast.Property):
            target_type = self._check_expr(expr.target, scope, context,
                permissions, guild_only)
            # 💡 message.content は特権 intent が必須
            if (target_type in {"member", "user"}
                    and expr.name in {"status", "activity", "activities",
                                      "presence", "is_on_mobile"}
                    and self.program.bot is not None
                    and "guild_presences" not in self.program.bot.intents):
                raise self.error(
                    f"member.{expr.name} を読むには、bot 宣言の "
                    "intents に guild_presences（特権intent）が"
                    "必要です。", expr.line)
            if target_type == "member" and expr.name == "voice_channel":
                self._require_voice_intent(
                    expr.line, "member.voice_channel")
            if (
                target_type == "message"
                and expr.name in {"content", "clean_content"}
                and self.program.bot is not None
                and "message_content" not in self.program.bot.intents
            ):
                raise self.error(
                    "message.content を読むには、bot 宣言の intents に "
                    "message_content が必要です。",
                    expr.line,
                )
            if target_type.startswith("store_"):
                decl = self.store_decls.get(target_type.removeprefix(
                    "store_"))
                if decl is not None:
                    for field_decl in decl.fields:
                        if field_decl.name == expr.name:
                            return ("record"
                                    if field_decl.type_name == "dict"
                                    else field_decl.type_name)
                    raise self.error(
                        f"{target_type.removeprefix('store_')}_store に"
                        f"項目 {expr.name} がありません。"
                        + suggestion_suffix(
                            expr.name,
                            [f.name for f in decl.fields])
                        + "使えるのは "
                        + "、".join(f.name for f in decl.fields)
                        + " です。", expr.line)
            if target_type == "record":
                return "number" if expr.name in {
                    "count", "length"} else "unknown"
            if target_type == "list":
                if expr.name in {"count", "length"}:
                    return "number"
                raise self.error(
                    f"リストにはプロパティ {expr.name} がありません。"
                    + suggestion_suffix(expr.name, {"count", "length"})
                    + "count(リスト) を使ってください。", expr.line)
            if target_type == "string":
                if expr.name in {"count", "length"}:
                    return "number"
                raise self.error(
                    f"文字列にはプロパティ {expr.name} が"
                    "ありません。"
                    + suggestion_suffix(expr.name, {"count", "length"})
                    + "count(文字列) を使ってください。",
                    expr.line)
            props = PROPERTIES.get(target_type)
            if props is None:
                if target_type == "unknown":
                    return "unknown"
                raise self.error(
                    f"{_TYPE_NAMES_JA.get(target_type, target_type)}には"
                    f"プロパティ {expr.name} がありません。",
                    expr.line,
                )
            if expr.name not in props:
                raise self.error(
                    f"{_TYPE_NAMES_JA.get(target_type, target_type)}には"
                    f"プロパティ {expr.name} がありません。"
                    + suggestion_suffix(expr.name, props),
                    expr.line,
                )
            return props[expr.name]
        if isinstance(expr, ast.Unary):
            operand_type = self._check_expr(expr.operand, scope, context,
                permissions, guild_only)
            if expr.op == "exists":
                return "boolean"
            if expr.op == "not":
                if operand_type not in {"boolean", "unknown"}:
                    raise self.error("not の後ろは真偽値にしてください。", expr.line)
                return "boolean"
            if operand_type not in {"number", "unknown"}:
                raise self.error("- の後ろは数値にしてください。", expr.line)
            return "number"
        if isinstance(expr, ast.Binary):
            return self._check_binary(expr, scope, context,
                permissions, guild_only)
        if isinstance(expr, (ast.Send, ast.Reply, ast.Followup)):
            # 💡 送信の戻り値（送信したメッセージ）を受ける式。
            # 文としての検査をそのまま通す
            self._check_statement(expr, scope, context, permissions,
                                  guild_only)
            return "message"
        if isinstance(expr, ast.Call):
            return self._check_call(expr, scope, context, permissions,
                                    guild_only)
        raise self.error("知らない式です。", getattr(expr, "line", 1))

    # 📌 組み込み呼び出しの検査
    def _check_call(self, expr: ast.Call, scope: dict[str, str],
                    context: str, permissions: frozenset,
                    guild_only: bool) -> str:
        def arg_types() -> list[str]:
            return [self._check_expr(arg, scope, context, permissions,
                                     guild_only) for arg in expr.args]

        def require(counts: set[int], what: str) -> None:
            if len(expr.args) not in counts:
                raise self.error(
                    f"{what} の引数の数が正しくありません。", expr.line)

        if isinstance(expr.func, ast.Var):
            name = expr.func.name
            if name in {"member_store_for", "guild_store_for"}:
                scope_name = (
                    "member" if name == "member_store_for" else "guild")
                if scope_name not in self.store_decls:
                    raise self.error(
                        f"{name} を使うには store {scope_name} の宣言が"
                        "必要です。", expr.line)
                require({1}, name)
                types = arg_types()
                allowed = ({"member", "user", "unknown"}
                           if scope_name == "member"
                           else {"guild", "unknown"})
                if types[0] not in allowed:
                    raise self.error(
                        f"{name} の引数が正しくありません。", expr.line)
                return f"store_{scope_name}"
            if name in {"find_channel", "find_role", "find_member",
                        "search_members", "list_members", "fetch_member",
                        "create_dm", "open_dm", "role_members",
                        "list_roles", "search_roles", "list_channels",
                        "search_channels", "list_categories",
                        "create_invite", "list_invites",
                        "create_webhook", "list_webhooks",
                        "create_role", "create_channel",
                        "create_thread", "create_forum_post",
                        "list_threads", "find_thread",
                        "create_forum_tag", "list_forum_tags",
                        "start_stage", "stage_instance",
                        "create_scheduled_event",
                        "list_scheduled_events",
                        "find_scheduled_event", "fetch_audit_logs",
                        "create_automod_rule", "list_automod_rules",
                        "create_emoji", "list_emojis", "find_emoji",
                        "create_sticker", "list_stickers",
                        "find_sticker", "create_soundboard_sound",
                        "list_soundboard_sounds",
                        "find_soundboard_sound"}:
                return self._check_community_builtin(
                    name, expr, scope, context, permissions, guild_only)
            # 💡 ユーザー定義関数
            decl = self.function_decls.get(name)
            if decl is not None:
                require({len(decl.params)}, name)
                types = arg_types()
                for (_param, expected), actual in zip(
                        decl.params, types):
                    if expected in ("dict", "datetime"):
                        expected = "record"
                    if (expected != "unknown" and actual != "unknown"
                            and expected != actual
                            and {expected, actual} != {"member", "user"}):
                        raise self.error(
                            f"関数 {name} の引数は"
                            f"{_TYPE_NAMES_JA.get(expected, expected)}に"
                            "してください。", expr.line)
                # 💡 関数内の危険な操作は呼び出し側の権限も要る。
                # permission は実行者側の宣言が根拠になり、
                # bot_permission は permission でも代替できる
                missing = (set(decl.permissions)
                           - set(self._actor_permissions))
                if (missing and "administrator"
                        not in self._actor_permissions):
                    raise self.error(
                        f"関数 {name} には permission "
                        + "、".join(sorted(missing))
                        + " の宣言が必要です。", expr.line)
                missing_bot = set(decl.bot_permissions) - set(permissions)
                if missing_bot and "administrator" not in permissions:
                    raise self.error(
                        f"関数 {name} には bot_permission "
                        + "、".join(sorted(missing_bot))
                        + "（または permission）の宣言が必要です。",
                        expr.line)
                if decl.bot_owner_only:
                    self._uses_bot_owner = True
                    if not self._actor_bot_owner_only:
                        raise self.error(
                            f"関数 {name} には bot_owner_only の"
                            "宣言が必要です。", expr.line)
                if (decl.guild_only and context not in GUILD_CONTEXTS
                        and not guild_only):
                    raise self.error(
                        f"関数 {name} はサーバー内だけの操作です。"
                        "guild_only を宣言してください。", expr.line)
                return "unknown"
            # 💡 乱数・リスト・集計・履歴の組み込み
            builtin_result = self._check_builtin(
                name, expr, scope, context, permissions, guild_only)
            if builtin_result is not None:
                return builtin_result
            known = [f.name for f in self.program.functions] + [
                "append", "count", "len", "text", "number",
                "integer", "random", "choice", "member_store_for",
                "guild_store_for", "env", "env_list"]
            raise self.error(
                f"{name} は呼び出せません。"
                + suggestion_suffix(name, known)
                + f"関数は fn {name}(...) "
                "で宣言してください。", expr.line)
        if isinstance(expr.func, ast.Property):
            target_type = self._check_expr(
                expr.func.target, scope, context, permissions, guild_only)
            method = expr.func.name
            if target_type in {"string", "record", "list"}:
                string_methods = {
                    "trim": "string", "strip": "string",
                    "lower": "string", "upper": "string",
                    "title_case": "string", "capitalize": "string",
                    "reverse": "string", "lines": "list",
                    "words": "list", "replace": "string",
                    "split": "list", "starts_with": "boolean",
                    "ends_with": "boolean", "contains": "boolean",
                    "index_of": "number", "last_index_of": "number",
                    "substring": "string", "repeat": "string",
                    "pad_left": "string", "pad_right": "string",
                    "remove_prefix": "string",
                    "remove_suffix": "string", "matches": "boolean",
                    "truncate": "string", "count": "number",
                    "length": "number",
                }
                record_methods = {
                    "keys": "list", "values": "list",
                    "entries": "list", "get": "unknown",
                    "set": "record", "remove": "unknown",
                    "has": "boolean", "merge": "record",
                    "count": "number", "length": "number",
                }
                list_methods = {
                    "count": "number", "length": "number",
                    "contains": "boolean", "index_of": "number",
                    "join": "string", "first": "unknown",
                    "last": "unknown", "append": "list",
                    "push": "list", "sorted": "list",
                    "sort": "list", "reversed": "list",
                    "reverse": "list", "unique": "list",
                }
                table = {
                    "string": string_methods,
                    "record": record_methods,
                    "list": list_methods,
                }[target_type]
                if method not in table:
                    label = {
                        "string": "文字列", "record": "辞書",
                        "list": "リスト"}[target_type]
                    raise self.error(
                        f"{label}にメソッド {method} はありません。"
                        + suggestion_suffix(method, table),
                        expr.line)
                arg_types()
                return table[method]
            if target_type == "guild" and method in {
                    "channel", "role", "member", "category"}:
                require({1}, f"guild.{method}")
                types = arg_types()
                if types[0] not in {"string", "unknown"}:
                    raise self.error(
                        f"guild.{method} の引数は文字列にしてください。",
                        expr.line)
                return {"channel": "channel", "role": "role",
                        "member": "member",
                        "category": "channel"}[method]
            if target_type == "role" and method == "has_member":
                require({1}, "role.has_member")
                types = arg_types()
                if types[0] not in {"member", "user", "unknown"}:
                    raise self.error(
                        "role.has_member の引数はメンバーに"
                        "してください。", expr.line)
                return "boolean"
            if target_type in {"member", "user"} and method in {
                    "has_role", "has_any_role", "has_all_roles"}:
                require({1}, f"member.{method}")
                types = arg_types()
                allowed = ({"role", "string", "unknown"}
                           if method == "has_role"
                           else {"list", "unknown"})
                if types[0] not in allowed:
                    raise self.error(
                        f"member.{method} の引数が正しくありません。",
                        expr.line)
                return "boolean"
            if target_type in {"member", "user", "role"} and method in {
                    "has_permission", "has_any_permission",
                    "has_all_permissions", "permissions"}:
                if method == "permissions":
                    require({0, 1}, f"{target_type}.permissions")
                elif method == "has_permission":
                    require({1, 2}, f"{target_type}.has_permission")
                else:
                    require({1, 2}, f"{target_type}.{method}")
                types = arg_types()
                if method != "permissions" and types:
                    wanted = ({"string", "unknown"}
                              if method == "has_permission"
                              else {"list", "unknown"})
                    if types[0] not in wanted:
                        raise self.error(
                            f"{method} の引数が正しくありません。",
                            expr.line)
                    self._check_permission_name_literal(expr)
                if len(types) > 1 and types[1] not in {
                        "channel", "thread", "unknown"}:
                    raise self.error(
                        f"{method} の2番目はチャンネルにしてください。",
                        expr.line)
                return "list" if method == "permissions" else "boolean"
            if target_type in {"channel", "thread"} and method == (
                    "permissions_for"):
                require({1}, "channel.permissions_for")
                types = arg_types()
                if types[0] not in {"member", "user", "role",
                                    "unknown"}:
                    raise self.error(
                        "channel.permissions_for の引数はメンバーか"
                        "ロールにしてください。", expr.line)
                return "list"
            raise self.error(
                f"{_TYPE_NAMES_JA.get(target_type, target_type)}に"
                f"メソッド {method} はありません。", expr.line)
        raise self.error("この形の呼び出しは使えません。", expr.line)

    def _check_permission_name_literal(self, expr: ast.Call) -> None:
        if not expr.args:
            return
        first = expr.args[0]
        names: list[str] = []
        if isinstance(first, ast.Literal) and isinstance(
                first.value, str):
            names = [first.value]
        elif isinstance(first, ast.ListLiteral):
            names = [str(item.value) for item in first.items
                     if isinstance(item, ast.Literal)
                     and isinstance(item.value, str)]
        for name in names:
            if name not in PERMISSIONS:
                raise self.error(
                    f"知らない権限 {name} です。"
                    + suggestion_suffix(name, PERMISSIONS)
                    + "使えるのは "
                    + "、".join(PERMISSIONS) + " です。", expr.line)

    # 📌 メンバー・ロール・チャンネル系組み込みの検査
    # 📌 コミュニティ系組み込み検査の共通部品
    def _community_check_helpers(
            self, name: str, expr: ast.Call, scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> Any:
        """types / require などの共通検査を束ねて返す。"""
        checker = self

        class _Check:
            @staticmethod
            def types() -> list[str]:
                return [checker._check_expr(
                    arg, scope, context, permissions, guild_only)
                    for arg in expr.args]

            @staticmethod
            def require(counts: set[int], shape: str) -> None:
                if len(expr.args) not in counts:
                    raise checker.error(
                        f"{name} は {shape} の形で書いてください。",
                        expr.line)

            @staticmethod
            def check_limit(arg: object, arg_type: str,
                            maximum: int) -> None:
                if arg_type not in {"number", "unknown"}:
                    raise checker.error(
                        f"{name} の件数は整数にしてください。", expr.line)
                if isinstance(arg, ast.Literal):
                    value = arg.value
                    if (not isinstance(value, (int, float))
                            or isinstance(value, bool)
                            or not float(value).is_integer()
                            or not 1 <= value <= maximum):
                        raise checker.error(
                            f"{name} の件数は1〜{maximum}の整数に"
                            "してください。", expr.line)

            @staticmethod
            def check_record(arg: object, allowed: set[str]) -> None:
                if not isinstance(arg, ast.RecordLiteral):
                    raise checker.error(
                        f"{name} のオプションはレコードにしてください"
                        "（例: {reason: \"理由\"}）。", expr.line)
                for key, _value in arg.items:
                    if key not in allowed:
                        raise checker.error(
                            f"{name} に {key} は書けません。使えるのは "
                            + "、".join(sorted(allowed)) + " です。",
                            expr.line)

            @staticmethod
            def require_members_intent() -> None:
                if (checker.program.bot is not None
                        and "guild_members"
                        not in checker.program.bot.intents):
                    raise checker.error(
                        f"{name} には bot 宣言の intents に "
                        "guild_members（特権intent）が必要です。",
                        expr.line)

        return _Check()

    def _check_community_builtin(
            self, name: str, expr: ast.Call, scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> str:
        check = self._community_check_helpers(
            name, expr, scope, context, permissions, guild_only)
        handler = getattr(
            self, self._CHECK_COMMUNITY_HANDLERS.get(
                name, "_check_community_create_channel_role"))
        return handler(name, expr, scope, context, permissions,
                       guild_only, check)

    # 📌 名前と処理関数の対応表（_check_community_builtin）
    _CHECK_COMMUNITY_HANDLERS = {
        "find_channel": "_check_community_find_channel",
        "find_role": "_check_community_find_channel",
        "find_member": "_check_community_find_channel",
        "fetch_member": "_check_community_fetch_member",
        "search_members": "_check_community_search_members",
        "search_roles": "_check_community_search_members",
        "search_channels": "_check_community_search_members",
        "list_members": "_check_community_list_members",
        "list_roles": "_check_community_list_roles",
        "list_categories": "_check_community_list_roles",
        "list_channels": "_check_community_list_channels",
        "create_dm": "_check_community_create_dm",
        "open_dm": "_check_community_create_dm",
        "role_members": "_check_community_role_members",
        "create_invite": "_check_community_create_invite",
        "list_invites": "_check_community_list_invites",
        "create_webhook": "_check_community_create_webhook",
        "list_webhooks": "_check_community_list_webhooks",
        "create_thread": "_check_community_create_thread",
        "create_forum_post": "_check_community_create_thread",
        "list_threads": "_check_community_list_threads",
        "find_thread": "_check_community_find_thread",
        "create_forum_tag": "_check_community_create_forum_tag",
        "list_forum_tags": "_check_community_list_forum_tags",
        "start_stage": "_check_community_start_stage",
        "stage_instance": "_check_community_stage_instance",
        "create_scheduled_event": "_check_community_create_scheduled_event",
        "list_scheduled_events": "_check_community_list_scheduled_events",
        "find_scheduled_event": "_check_community_find_scheduled_event",
        "fetch_audit_logs": "_check_community_fetch_audit_logs",
        "create_automod_rule": "_check_community_create_automod_rule",
        "list_automod_rules": "_check_community_list_automod_rules",
        "create_emoji": "_check_community_create_emoji",
        "create_sticker": "_check_community_create_emoji",
        "create_soundboard_sound": "_check_community_create_emoji",
        "list_emojis": "_check_community_list_emojis",
        "list_stickers": "_check_community_list_emojis",
        "list_soundboard_sounds": "_check_community_list_emojis",
        "find_emoji": "_check_community_find_emoji",
        "find_sticker": "_check_community_find_emoji",
        "find_soundboard_sound": "_check_community_find_emoji",
        "create_channel": "_check_community_create_channel_role",
        "create_role": "_check_community_create_channel_role",
    }

    def _check_community_find_channel(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({2}, "(guild, 名前かID)")
        found = check.types()
        if found[0] not in {"guild", "unknown"} or found[1] not in {
                "string", "unknown"}:
            raise self.error(
                f"{name} は (guild, 名前かID) の形で"
                "書いてください。", expr.line)
        return {"find_channel": "channel", "find_role": "role",
                "find_member": "member"}[name]

    def _check_community_fetch_member(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({2}, "(guild, メンバーID)")
        check.require_members_intent()
        found = check.types()
        if found[0] not in {"guild", "unknown"} or found[1] not in {
                "string", "unknown"}:
            raise self.error(
                "fetch_member は (guild, メンバーID) の形で"
                "書いてください。", expr.line)
        return "member"

    def _check_community_search_members(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({3}, "(guild, キーワード, 件数)")
        if name == "search_members":
            check.require_members_intent()
        found = check.types()
        if found[0] not in {"guild", "unknown"} or found[1] not in {
                "string", "unknown"}:
            raise self.error(
                f"{name} は (guild, キーワード, 件数) の形で"
                "書いてください。件数は必須です。", expr.line)
        check.check_limit(expr.args[2], found[2], 100)
        return "list"

    def _check_community_list_members(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({2}, "(guild, 件数)")
        check.require_members_intent()
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                "list_members は (guild, 件数) の形で"
                "書いてください。件数は必須です。", expr.line)
        check.check_limit(expr.args[1], found[1], 1000)
        return "list"

    def _check_community_list_roles(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(guild)")
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                f"{name} は (guild) の形で書いてください。",
                expr.line)
        return "list"

    def _check_community_list_channels(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1, 2}, "(guild) か (guild, 種類)")
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                "list_channels は (guild) の形で書いてください。",
                expr.line)
        if len(expr.args) == 2:
            if found[1] not in {"string", "unknown"}:
                raise self.error(
                    "list_channels の種類は文字列にしてください。",
                    expr.line)
            second = expr.args[1]
            if isinstance(second, ast.Literal) and second.value not in {
                    "text", "voice", "category", "news",
                    "stage_voice", "forum", "media",
                    "public_thread", "private_thread",
                    "news_thread"}:
                raise self.error(
                    "チャンネルの種類が正しくありません"
                    "（例: \"text\"、\"voice\"、\"category\"）。",
                    expr.line)
        return "list"

    def _check_community_create_dm(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(member)")
        found = check.types()
        if found[0] not in {"member", "user", "unknown"}:
            raise self.error(
                f"{name} の引数はメンバーにしてください。",
                expr.line)
        return "channel"

    def _check_community_role_members(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(role)")
        found = check.types()
        if found[0] not in {"role", "unknown"}:
            raise self.error(
                "role_members の引数はロールにしてください。",
                expr.line)
        return "list"

    def _check_community_create_invite(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({1, 2}, "(channel) か (channel, {max_age: 秒数})")
        found = check.types()
        if found[0] not in {"channel", "thread", "unknown"}:
            raise self.error(
                "create_invite の1番目はチャンネルに"
                "してください。", expr.line)
        if len(expr.args) == 2:
            check.check_record(expr.args[1], {
                "max_age", "max_uses", "temporary", "unique",
                "reason"})
            record = expr.args[1]
            if isinstance(record, ast.RecordLiteral):
                for key, value in record.items:
                    if not isinstance(value, ast.Literal):
                        continue
                    if key == "max_age" and not (
                            isinstance(value.value, (int, float))
                            and float(value.value).is_integer()
                            and 0 <= value.value <= 604800):
                        raise self.error(
                            "max_age は0〜604800秒の整数に"
                            "してください（0は無期限）。", expr.line)
                    if key == "max_uses" and not (
                            isinstance(value.value, (int, float))
                            and float(value.value).is_integer()
                            and 0 <= value.value <= 100):
                        raise self.error(
                            "max_uses は0〜100の整数に"
                            "してください（0は無制限）。", expr.line)
        return "invite"

    def _check_community_list_invites(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(guild) か (channel)")
        found = check.types()
        if found[0] not in {"guild", "channel", "thread",
                            "unknown"}:
            raise self.error(
                "list_invites は (guild) か (channel) の形で"
                "書いてください。", expr.line)
        return "list"

    def _check_community_create_webhook(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2, 3}, "(channel, 名前)")
        found = check.types()
        if found[0] not in {"channel", "thread", "unknown"} or (
                found[1] not in {"string", "unknown"}):
            raise self.error(
                "create_webhook は (channel, 名前) の形で"
                "書いてください。", expr.line)
        if isinstance(expr.args[1], ast.Literal):
            webhook_name = str(expr.args[1].value).strip()
            if not 1 <= len(webhook_name) <= 80 or (
                    "discord" in webhook_name.lower()
                    or "clyde" in webhook_name.lower()):
                raise self.error(
                    "Webhookの名前は1〜80文字で、discord / "
                    "clyde を含められません。", expr.line)
        if len(expr.args) == 3:
            check.check_record(expr.args[2], {"reason"})
        return "webhook"

    def _check_community_list_webhooks(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({1}, "(channel) か (guild)")
        found = check.types()
        if found[0] not in {"channel", "thread", "guild",
                            "unknown"}:
            raise self.error(
                "list_webhooks は (channel) か (guild) の形で"
                "書いてください。", expr.line)
        return "list"

    # 📌 スレッド・フォーラム・ステージ
    def _check_community_create_thread(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        if name == "create_thread":
            check.require({2, 3}, "(channel, 名前)")
        else:
            check.require({3, 4}, "(channel, 名前, 本文)")
        found = check.types()
        if found[0] not in {"channel", "thread", "unknown"} or (
                found[1] not in {"string", "unknown"}):
            raise self.error(
                f"{name} は (channel, 名前) の形で"
                "書いてください。", expr.line)
        if isinstance(expr.args[1], ast.Literal) and not 1 <= len(
                str(expr.args[1].value).strip()) <= 100:
            raise self.error(
                "スレッドの名前は1〜100文字にしてください。",
                expr.line)
        options_index = 2 if name == "create_thread" else 3
        if name == "create_forum_post" and found[2] not in {
                "string", "unknown"}:
            raise self.error(
                "create_forum_post の本文は文字列に"
                "してください。", expr.line)
        private_value: object = False
        if len(expr.args) > options_index:
            allowed_keys = (
                {"message", "private", "auto_archive_minutes",
                 "slowmode", "invitable", "reason"}
                if name == "create_thread" else
                {"tags", "auto_archive_minutes", "slowmode",
                 "reason"})
            check.check_record(expr.args[options_index], allowed_keys)
            record = expr.args[options_index]
            if isinstance(record, ast.RecordLiteral):
                for key, value in record.items:
                    if key == "private":
                        private_value = (
                            value.value
                            if isinstance(value, ast.Literal)
                            else None)
                    if key == "tags":
                        self._check_string_list_literal(
                            key, value, expr.line)
                    if key == "auto_archive_minutes" and (
                            isinstance(value, ast.Literal)
                            and value.value not in
                            THREAD_AUTO_ARCHIVE_MINUTES):
                        raise self.error(
                            "auto_archive_minutes は60、1440、"
                            "4320、10080のどれかにしてください。",
                            expr.line)
                    if key == "slowmode" and isinstance(
                            value, ast.Literal) and not (
                            float(value.value).is_integer()
                            and 0 <= value.value <= 21600):
                        raise self.error(
                            "slowmode は0〜21600秒の整数に"
                            "してください。", expr.line)
        if name == "create_forum_post" or private_value is False:
            self._require_permission(
                name, permissions, guild_only, context, expr.line)
        elif private_value is True:
            self._require_permission(
                "create_private_thread", permissions, guild_only,
                context, expr.line)
        else:
            # 💡 private が式のときは両方の宣言を要する
            self._require_permission(
                "create_thread", permissions, guild_only,
                context, expr.line)
            self._require_permission(
                "create_private_thread", permissions, guild_only,
                context, expr.line)
        return "thread"

    def _check_community_list_threads(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1, 2}, "(guild) か (channel, 件数)")
        found = check.types()
        if found[0] not in {"guild", "channel", "thread",
                            "unknown"}:
            raise self.error(
                "list_threads は (guild) か (channel) の形で"
                "書いてください。", expr.line)
        if len(expr.args) == 2:
            check.check_limit(expr.args[1], found[1], 100)
        return "list"

    def _check_community_find_thread(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({2}, "(guild, 名前かID)")
        found = check.types()
        if found[0] not in {"guild", "unknown"} or found[1] not in {
                "string", "unknown"}:
            raise self.error(
                "find_thread は (guild, 名前かID) の形で"
                "書いてください。", expr.line)
        return "thread"

    def _check_community_create_forum_tag(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2, 3}, "(channel, 名前)")
        found = check.types()
        if found[0] not in {"channel", "unknown"} or (
                found[1] not in {"string", "unknown"}):
            raise self.error(
                "create_forum_tag は (channel, 名前) の形で"
                "書いてください。", expr.line)
        if isinstance(expr.args[1], ast.Literal) and not 1 <= len(
                str(expr.args[1].value).strip()) <= 20:
            raise self.error(
                "フォーラムタグの名前は1〜20文字に"
                "してください。", expr.line)
        if len(expr.args) == 3:
            check.check_record(expr.args[2], {
                "emoji", "moderated", "reason"})
        return "forum_tag"

    def _check_community_list_forum_tags(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(channel)")
        found = check.types()
        if found[0] not in {"channel", "unknown"}:
            raise self.error(
                "list_forum_tags は (channel) の形で"
                "書いてください。", expr.line)
        return "list"

    def _check_community_start_stage(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2, 3}, "(channel, トピック)")
        found = check.types()
        if found[0] not in {"channel", "unknown"} or (
                found[1] not in {"string", "unknown"}):
            raise self.error(
                "start_stage は (channel, トピック) の形で"
                "書いてください。", expr.line)
        if isinstance(expr.args[1], ast.Literal) and not 1 <= len(
                str(expr.args[1].value).strip()) <= 120:
            raise self.error(
                "ステージのトピックは1〜120文字に"
                "してください。", expr.line)
        if len(expr.args) == 3:
            check.check_record(expr.args[2], {
                "privacy", "send_start_notification",
                "scheduled_event", "reason"})
        return "stage_instance"

    def _check_community_stage_instance(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(channel)")
        found = check.types()
        if found[0] not in {"channel", "unknown"}:
            raise self.error(
                "stage_instance は (channel) の形で"
                "書いてください。", expr.line)
        return "stage_instance"

    # 📌 スケジュールイベント・監査ログ・AutoMod
    def _check_community_create_scheduled_event(
            self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2}, "(名前, {start_at: 日時})")
        found = check.types()
        if found[0] not in {"string", "unknown"}:
            raise self.error(
                "create_scheduled_event の名前は文字列に"
                "してください。", expr.line)
        if isinstance(expr.args[0], ast.Literal) and not 1 <= len(
                str(expr.args[0].value).strip()) <= 100:
            raise self.error(
                "スケジュールイベントの名前は1〜100文字に"
                "してください。", expr.line)
        check.check_record(expr.args[1], {
            "start_at", "end_at", "channel", "location",
            "description", "entity_type", "privacy", "image",
            "reason"})
        record = expr.args[1]
        if isinstance(record, ast.RecordLiteral):
            keys = {key for key, _value in record.items}
            if "start_at" not in keys:
                raise self.error(
                    "create_scheduled_event には start_at が"
                    "必要です。", expr.line)
            for key, value in record.items:
                if not isinstance(value, ast.Literal):
                    continue
                text = str(value.value)
                if key in {"start_at", "end_at"}:
                    self._check_datetime_text(text, expr.line, key)
                if key == "entity_type" and (
                        text not in SCHEDULED_EVENT_ENTITY_TYPES):
                    raise self.error(
                        "entity_type は voice、stage_instance、"
                        "external のどれかにしてください。",
                        expr.line)
                if key == "privacy" and (
                        text not in
                        SCHEDULED_EVENT_PRIVACY_LEVELS):
                    raise self.error(
                        "privacy は guild_only にしてください。",
                        expr.line)
                if key == "description" and len(text) > 1000:
                    raise self.error(
                        "description は1000文字以内に"
                        "してください。", expr.line)
                if key == "location" and len(text) > 100:
                    raise self.error(
                        "location は100文字以内にしてください。",
                        expr.line)
                if key == "image":
                    self._check_asset_path(
                        text, expr.line, key,
                        {".png", ".jpg", ".jpeg", ".gif",
                         ".webp"})
        return "scheduled_event"

    def _check_community_list_scheduled_events(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(guild)")
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                "list_scheduled_events は (guild) の形で"
                "書いてください。", expr.line)
        return "list"

    def _check_community_find_scheduled_event(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({2}, "(guild, 名前かID)")
        found = check.types()
        if found[0] not in {"guild", "unknown"} or found[1] not in {
                "string", "unknown"}:
            raise self.error(
                "find_scheduled_event は (guild, 名前かID) の"
                "形で書いてください。", expr.line)
        return "scheduled_event"

    def _check_community_fetch_audit_logs(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2, 3}, "(guild, 件数)")
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                "fetch_audit_logs は (guild, 件数) の形で"
                "書いてください。件数は必須です。", expr.line)
        check.check_limit(expr.args[1], found[1], 100)
        if len(expr.args) == 3:
            check.check_record(expr.args[2], {
                "action", "user", "before", "after",
                "oldest_first"})
            record = expr.args[2]
            if isinstance(record, ast.RecordLiteral):
                for key, value in record.items:
                    if key == "action" and isinstance(
                            value, ast.Literal) and (
                            str(value.value)
                            not in AUDIT_LOG_ACTIONS):
                        raise self.error(
                            "知らない監査ログの操作 "
                            f"{value.value} です。"
                            + suggestion_suffix(
                                value.value, AUDIT_LOG_ACTIONS),
                            expr.line)
        return "list"

    def _check_community_create_automod_rule(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2}, "(名前, {keywords: [...]})")
        found = check.types()
        if found[0] not in {"string", "unknown"}:
            raise self.error(
                "create_automod_rule の名前は文字列に"
                "してください。", expr.line)
        if isinstance(expr.args[0], ast.Literal) and not 1 <= len(
                str(expr.args[0].value).strip()) <= 100:
            raise self.error(
                "AutoModルールの名前は1〜100文字に"
                "してください。", expr.line)
        check.check_record(expr.args[1], {
            "trigger_type", "event_type", "keywords",
            "regex_patterns", "presets", "allow_list",
            "mention_limit", "mention_raid_protection",
            "actions", "alert_channel", "timeout_minutes",
            "custom_message", "enabled", "exempt_roles",
            "exempt_channels", "reason"})
        record = expr.args[1]
        if isinstance(record, ast.RecordLiteral):
            for key, value in record.items:
                if key in {"keywords", "regex_patterns",
                           "presets", "allow_list", "actions"}:
                    self._check_string_list_literal(
                        key, value, expr.line)
                if isinstance(value, ast.Literal):
                    text = str(value.value)
                    if key == "trigger_type" and (
                            text not in AUTOMOD_TRIGGER_TYPES):
                        raise self.error(
                            "trigger_type は "
                            + "、".join(sorted(
                                AUTOMOD_TRIGGER_TYPES))
                            + " のどれかにしてください。",
                            expr.line)
                    if key == "event_type" and (
                            text not in AUTOMOD_EVENT_TYPES):
                        raise self.error(
                            "event_type は message_send か "
                            "member_update にしてください。",
                            expr.line)
                    if key == "custom_message" and len(text) > 150:
                        raise self.error(
                            "custom_message は150文字以内に"
                            "してください。", expr.line)
                    if key == "mention_limit" and not (
                            float(value.value).is_integer()
                            and 1 <= value.value <= 50):
                        raise self.error(
                            "mention_limit は1〜50の整数に"
                            "してください。", expr.line)
                    if key == "timeout_minutes" and not (
                            float(value.value).is_integer()
                            and 1 <= value.value <= 40320):
                        raise self.error(
                            "timeout_minutes は1〜40320の整数に"
                            "してください。", expr.line)
        return "automod_rule"

    def _check_community_list_automod_rules(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({1}, "(guild)")
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                "list_automod_rules は (guild) の形で"
                "書いてください。", expr.line)
        return "list"

    # 📌 絵文字・ステッカー・サウンドボード
    def _check_community_create_emoji(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(
            name, permissions, guild_only, context, expr.line)
        check.require({2, 3}, "(名前, ファイルの相対パス)")
        found = check.types()
        if found[0] not in {"string", "unknown"} or (
                found[1] not in {"string", "unknown"}):
            raise self.error(
                f"{name} は (名前, ファイルの相対パス) の形で"
                "書いてください。", expr.line)
        if isinstance(expr.args[0], ast.Literal):
            label = str(expr.args[0].value).strip()
            if name == "create_emoji" and not (
                    2 <= len(label) <= 32
                    and label.replace("_", "").isalnum()):
                raise self.error(
                    "絵文字の名前は英数字と _ で2〜32文字に"
                    "してください。", expr.line)
            if name != "create_emoji" and not 2 <= len(label) <= 32:
                raise self.error(
                    f"{name} の名前は2〜32文字にしてください。",
                    expr.line)
        if isinstance(expr.args[1], ast.Literal):
            extensions = (
                {".png", ".jpg", ".jpeg", ".gif"}
                if name == "create_emoji" else
                {".png", ".apng", ".gif", ".json"}
                if name == "create_sticker" else
                {".mp3", ".ogg"})
            self._check_asset_path(
                str(expr.args[1].value), expr.line, name,
                extensions)
        if len(expr.args) == 3:
            allowed_keys = {
                "create_emoji": {"roles", "reason"},
                "create_sticker": {"description", "emoji",
                                   "reason"},
                "create_soundboard_sound": {"volume", "emoji",
                                            "reason"},
            }[name]
            check.check_record(expr.args[2], allowed_keys)
            record = expr.args[2]
            if isinstance(record, ast.RecordLiteral):
                for key, value in record.items:
                    if key == "volume" and isinstance(
                            value, ast.Literal) and not (
                            0 <= value.value <= 1):
                        raise self.error(
                            "volume は0〜1にしてください。",
                            expr.line)
                    if key == "description" and isinstance(
                            value, ast.Literal) and len(
                            str(value.value)) > 100:
                        raise self.error(
                            "description は100文字以内に"
                            "してください。", expr.line)
        return {
            "create_emoji": "emoji",
            "create_sticker": "sticker",
            "create_soundboard_sound": "soundboard_sound",
        }[name]

    def _check_community_list_emojis(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({1}, "(guild)")
        found = check.types()
        if found[0] not in {"guild", "unknown"}:
            raise self.error(
                f"{name} は (guild) の形で書いてください。",
                expr.line)
        return "list"

    def _check_community_find_emoji(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        check.require({2}, "(guild, 名前かID)")
        found = check.types()
        if found[0] not in {"guild", "unknown"} or found[1] not in {
                "string", "unknown"}:
            raise self.error(
                f"{name} は (guild, 名前かID) の形で"
                "書いてください。", expr.line)
        return {
            "find_emoji": "emoji", "find_sticker": "sticker",
            "find_soundboard_sound": "soundboard_sound",
        }[name]

    # 💡 create_role / create_channel（オプション付き）
    def _check_community_create_channel_role(self, name: str, expr: ast.Call,
            scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool, check: Any) -> str:
        self._require_permission(name, permissions, guild_only,
                                 context, expr.line)
        check.require({1, 2, 3}, "(名前) など")
        found = check.types()
        if found[0] not in {"string", "unknown"}:
            raise self.error(
                f"{name} の名前は文字列にしてください。", expr.line)
        if isinstance(expr.args[0], ast.Literal) and not 1 <= len(
                str(expr.args[0].value).strip()) <= 100:
            raise self.error(
                f"{name} の名前は1〜100文字にしてください。",
                expr.line)
        options_arg = None
        if len(expr.args) >= 2:
            second = expr.args[1]
            if isinstance(second, ast.RecordLiteral):
                options_arg = second
            elif found[1] not in {"string", "unknown"}:
                raise self.error(
                    f"{name} の2番目は文字列かオプションの"
                    "レコードにしてください。", expr.line)
            elif name == "create_channel" and isinstance(
                    second, ast.Literal) and second.value not in {
                    "text", "voice", "category", "news",
                    "stage_voice", "forum", "media"}:
                raise self.error(
                    "チャンネルの種類は text、voice、category、"
                    "news、stage_voice、forum、media の"
                    "どれかです。",
                    expr.line)
            elif name == "create_role" and isinstance(
                    second, ast.Literal) and second.value and not (
                    re.fullmatch(r"#[0-9A-Fa-f]{6}",
                                 str(second.value))):
                raise self.error(
                    "color は #RRGGBB の形で書いてください。",
                    expr.line)
        if len(expr.args) == 3:
            if options_arg is not None:
                raise self.error(
                    f"{name} のオプションは1つだけ書けます。",
                    expr.line)
            options_arg = expr.args[2]
        if options_arg is not None:
            if name == "create_channel":
                check.check_record(options_arg, {
                    "category", "topic", "position", "slowmode",
                    "nsfw", "reason", "bitrate", "user_limit",
                    "default_sort_order", "default_layout",
                    "require_tag", "default_thread_slowmode",
                    "default_reaction_emoji"})
            else:
                check.check_record(options_arg, {
                    "color", "permissions", "hoist", "mentionable",
                    "position", "reason"})
                if isinstance(options_arg, ast.RecordLiteral):
                    for key, value in options_arg.items:
                        if key == "permissions":
                            self._check_permission_list(
                                value, scope, context, permissions,
                                guild_only, expr.line, "permissions")
        return "role" if name == "create_role" else "channel"

    # 📌 乱数・リスト・集計・履歴の組み込み検査
    def _check_builtin(
        self, name: str, expr: ast.Call, scope: dict[str, str],
        context: str, permissions: frozenset, guild_only: bool,
    ) -> str | None:
        def types() -> list[str]:
            return [self._check_expr(arg, scope, context, permissions,
                                     guild_only) for arg in expr.args]

        def require(counts: set[int]) -> None:
            if len(expr.args) not in counts:
                raise self.error(
                    f"{name} の引数の数が正しくありません。", expr.line)

        def literal(index: int) -> object:
            arg = expr.args[index]
            return arg.value if isinstance(arg, ast.Literal) else None

        if name in {"session_set", "session_get", "session_exists",
                    "session_delete", "session_keys"}:
            require({"session_set": {2, 3},
                     "session_get": {1, 2},
                     "session_keys": {0, 1}}.get(name, {1}))
            found = types()
            if name != "session_keys" and found[0] not in {
                    "string", "unknown"}:
                raise self.error(
                    f"{name} のキーは文字列にしてください"
                    '（例: "panel:" + sent.id）。', expr.line)
            if name == "session_keys" and found and found[0] not in {
                    "string", "unknown"}:
                raise self.error(
                    "session_keys の接頭辞は文字列にしてください。",
                    expr.line)
            if name == "session_set" and len(expr.args) > 2:
                options = expr.args[2]
                if isinstance(options, ast.RecordLiteral):
                    for key, _value in options.items:
                        if key != "ttl_seconds":
                            raise self.error(
                                "session_set のオプションは "
                                "ttl_seconds だけ書けます。",
                                expr.line)
            if name in {"session_exists", "session_delete"}:
                return "boolean"
            if name == "session_keys":
                return "list"
            return "unknown"
        if name in {"invite_join", "invite_leave",
                    "invite_snapshot", "invite_stats",
                    "invite_stats_for"}:
            require({"invite_join": {0, 1},
                     "invite_leave": {0, 1},
                     "invite_snapshot": {0},
                     "invite_stats": {0},
                     "invite_stats_for": {1}}[name])
            found = types()
            if name in {"invite_join", "invite_leave"} and found \
                    and found[0] not in {"member", "user", "unknown"}:
                raise self.error(
                    f"{name} の引数はメンバーにしてください。",
                    expr.line)
            if name in {"invite_join", "invite_leave"}:
                # 💡 招待一覧の取得には管理権限の宣言が要る
                self._require_permission(
                    "list_invites", permissions, guild_only,
                    context, expr.line)
            if context not in GUILD_CONTEXTS and not guild_only:
                raise self.error(
                    f"{name} はサーバー内だけの操作です。"
                    "guild_only を宣言してください。", expr.line)
            return "list" if name == "invite_stats" else "record"
        if name == "tts_speakers":
            require({0})
            return "list"
        if name == "run_external":
            require({1, 2, 3})
            name_arg = expr.args[0]
            if not (isinstance(name_arg, ast.Literal)
                    and isinstance(name_arg.value, str)):
                raise self.error(
                    "run_external の1番目は外部コマンド名の"
                    '固定文字列にしてください（例: run_external('
                    '"frame", ["--help"])）。', expr.line)
            bot = self.program.bot
            declared = {entry.name for entry in
                        (bot.external_commands if bot else [])}
            if name_arg.value not in declared:
                raise self.error(
                    f"外部コマンド {name_arg.value} は bot 宣言の "
                    "external_commands で許可されていません。"
                    "明示opt-inが必要です（例: external_commands "
                    '{ allow "' + name_arg.value + '" command '
                    '"/path/to/command" }）。', expr.line)
            found = types()
            if len(found) > 1 and found[1] not in {"list", "unknown"}:
                raise self.error(
                    "run_external の2番目は引数のリストに"
                    "してください。", expr.line)
            if len(expr.args) > 2 and isinstance(
                    expr.args[2], ast.RecordLiteral):
                for key, _value in expr.args[2].items:
                    if key not in {"input", "timeout_seconds"}:
                        raise self.error(
                            "run_external のオプションは input と "
                            "timeout_seconds だけ書けます。",
                            expr.line)
            return "record"
        if name in {"env_set", "env_clear", "env_list_add",
                    "env_list_remove", "env_list_reset"}:
            require({2} if name in {
                "env_set", "env_list_add", "env_list_remove"}
                else {1})
            name_arg = expr.args[0]
            if not (isinstance(name_arg, ast.Literal)
                    and isinstance(name_arg.value, str)):
                raise self.error(
                    f"{name} の1番目は環境変数名の固定文字列に"
                    f'してください（例: {name}("ALLOWED_GUILD_IDS"'
                    + (", guild.id" if len(expr.args) > 1 else "")
                    + ")）。", expr.line)
            env_name = name_arg.value
            problem = env_name_problem(env_name)
            if problem is not None:
                raise self.error(problem, expr.line)
            bot = self.program.bot
            allowed = list(bot.env_allow) if bot else []
            if env_name not in allowed:
                raise self.error(
                    f"環境変数 {env_name} は bot 宣言の env allow に"
                    "ありません。bot 宣言へ "
                    f'env {{ allow "{env_name}" }} のように'
                    "許可してください。", expr.line)
            override = list(bot.env_override) if bot else []
            if env_name not in override:
                raise self.error(
                    f"環境変数 {env_name} は上書きが許可されて"
                    "いません。bot 宣言へ env { allow "
                    f'"{env_name}" override "{env_name}" }} の'
                    "ように明示してください（既定では環境変数は"
                    "読み取り専用です）。", expr.line)
            if len(expr.args) > 1:
                value_type = self._check_expr(
                    expr.args[1], scope, context, permissions,
                    guild_only)
                if value_type not in {"string", "unknown"}:
                    raise self.error(
                        f"{name} の2番目は文字列にしてください。",
                        expr.line)
            return "string" if name in {
                "env_set", "env_clear"} else "list"
        if name in {"env", "env_list"}:
            require({1, 2})
            name_arg = expr.args[0]
            if not (isinstance(name_arg, ast.Literal)
                    and isinstance(name_arg.value, str)):
                raise self.error(
                    f"{name} の1番目は環境変数名の固定文字列に"
                    f'してください（例: {name}("ALLOWED_GUILD_IDS")）。',
                    expr.line)
            env_name = name_arg.value
            problem = env_name_problem(env_name)
            if problem is not None:
                raise self.error(problem, expr.line)
            bot = self.program.bot
            allowed = list(bot.env_allow) if bot else []
            if env_name not in allowed:
                raise self.error(
                    f"環境変数 {env_name} は bot 宣言の env allow に"
                    "ありません。bot 宣言へ "
                    f'env {{ allow "{env_name}" }} のように'
                    "許可してください。", expr.line)
            if len(expr.args) > 1:
                default_type = self._check_expr(
                    expr.args[1], scope, context, permissions,
                    guild_only)
                if default_type not in {"string", "unknown"}:
                    raise self.error(
                        f"{name} の2番目（未設定時の値）は文字列に"
                        "してください。", expr.line)
            return "string" if name == "env" else "list"
        if name == "random_int":
            require({2})
            if any(t not in {"number", "unknown"} for t in types()):
                raise self.error(
                    "random_int の引数は整数にしてください。", expr.line)
            low, high = literal(0), literal(1)
            if isinstance(low, (int, float)) and isinstance(
                    high, (int, float)) and low > high:
                raise self.error(
                    "random_int は小さい順に書いてください"
                    "（例: random_int(1, 6)）。", expr.line)
            return "number"
        if name == "random_number":
            require({0, 2})
            if any(t not in {"number", "unknown"} for t in types()):
                raise self.error(
                    "random_number の引数は数値にしてください。",
                    expr.line)
            return "number"
        if name == "chance":
            require({1})
            if types()[0] not in {"number", "unknown"}:
                raise self.error(
                    "chance は0〜1の割合で書いてください"
                    "（例: chance(0.05)）。", expr.line)
            value = literal(0)
            if isinstance(value, (int, float)) and not 0 <= value <= 1:
                raise self.error(
                    "chance は0〜1の割合で書いてください"
                    "（例: chance(0.05)）。", expr.line)
            return "boolean"
        if name in {"choice", "random_choice", "shuffle", "first",
                    "last"}:
            require({1})
            if types()[0] not in {"list", "unknown"}:
                raise self.error(
                    f"{name} の引数はリストにしてください。", expr.line)
            if name == "shuffle":
                return "list"
            return "unknown"
        if name == "count":
            require({1})
            if types()[0] not in {"list", "string", "record",
                                  "unknown"}:
                raise self.error(
                    "count の引数はリスト・文字列・レコードに"
                    "してください。", expr.line)
            return "number"
        if name in {"append", "push"}:
            require({2})
            if types()[0] not in {"list", "unknown"}:
                raise self.error(
                    f"{name} の1番目はリストにしてください。",
                    expr.line)
            return "list"
        if name == "join":
            require({1, 2})
            found = types()
            if found[0] not in {"list", "unknown"}:
                raise self.error(
                    "join の1番目はリストにしてください。", expr.line)
            if len(found) > 1 and found[1] not in {"string",
                                                    "unknown"}:
                raise self.error(
                    "join の区切りは文字列にしてください。", expr.line)
            return "string"
        if name == "sum":
            require({1})
            if types()[0] not in {"list", "unknown"}:
                raise self.error(
                    "sum の引数はリストにしてください。", expr.line)
            return "number"
        if name == "keys":
            require({1})
            if types()[0] not in {"record", "unknown"}:
                raise self.error(
                    "keys の引数はレコードにしてください。", expr.line)
            return "list"
        if name in {"store_entries", "store_sum", "store_count",
                    "top_members"}:
            require({2})
            found = types()
            if name == "top_members":
                if "member" not in self.store_decls:
                    raise self.error(
                        "top_members を使うには store member の宣言が"
                        "必要です。", expr.line)
                if found[0] not in {"string", "unknown"}:
                    raise self.error(
                        "top_members の1番目は項目名の文字列に"
                        "してください。", expr.line)
                if found[1] not in {"number", "unknown"}:
                    raise self.error(
                        "top_members の2番目は件数にしてください。",
                        expr.line)
                field_name = literal(0)
                if isinstance(field_name, str):
                    decl = self.store_decls["member"]
                    field_decl = next(
                        (f for f in decl.fields
                         if f.name == field_name), None)
                    if field_decl is None:
                        raise self.error(
                            f"member_store に項目 {field_name} が"
                            "ありません。"
                            + suggestion_suffix(
                                field_name,
                                [f.name for f in decl.fields])
                            + "使えるのは "
                            + "、".join(f.name for f in decl.fields)
                            + " です。", expr.line)
                    if field_decl.type_name != "number":
                        raise self.error(
                            "top_members は数値の項目だけに使えます。",
                            expr.line)
                if context not in GUILD_CONTEXTS and not guild_only:
                    raise self.error(
                        "top_members はサーバー内だけの操作です。"
                        "guild_only を宣言してください。", expr.line)
                return "list"
            scope_name = literal(0)
            if isinstance(scope_name, str):
                if scope_name not in {"guild", "member", "global"}:
                    raise self.error(
                        "store の範囲は guild、member、global の"
                        "どれかです。", expr.line)
                if scope_name not in self.store_decls:
                    raise self.error(
                        f"store {scope_name} の宣言が必要です。",
                        expr.line)
                field_name = literal(1)
                if isinstance(field_name, str):
                    decl = self.store_decls[scope_name]
                    field_decl = next(
                        (f for f in decl.fields
                         if f.name == field_name), None)
                    if field_decl is None:
                        raise self.error(
                            f"{scope_name}_store に項目 {field_name} "
                            "がありません。"
                            + suggestion_suffix(
                                field_name,
                                [f.name for f in decl.fields])
                            + "使えるのは "
                            + "、".join(f.name for f in decl.fields)
                            + " です。", expr.line)
                    if (name == "store_sum"
                            and field_decl.type_name != "number"):
                        raise self.error(
                            "store_sum は数値の項目だけに使えます。",
                            expr.line)
            return "list" if name == "store_entries" else "number"
        if name in {"append_record", "recent_records",
                    "count_records"}:
            if name == "append_record":
                require({3})
            elif name == "recent_records":
                require({2, 3})
            else:
                require({1, 2})
            found = types()
            history_name = literal(0)
            if isinstance(history_name, str) and (
                    history_name not in self.history_decls):
                raise self.error(
                    f"履歴 {history_name} が宣言されていません。"
                    + suggestion_suffix(
                        history_name, self.history_decls)
                    + f"history {history_name} {{ limit 1000 }} のように"
                    "宣言してください。", expr.line)
            if name == "append_record":
                if found[1] not in {"member", "user", "none",
                                    "unknown"}:
                    raise self.error(
                        "append_record の2番目はメンバーに"
                        "してください。", expr.line)
                if found[2] not in {"record", "unknown"}:
                    raise self.error(
                        "append_record の3番目はレコードに"
                        "してください（例: {game: \"dice\"}）。",
                        expr.line)
                return "record"
            if name == "recent_records":
                if found[1] not in {"number", "unknown"}:
                    raise self.error(
                        "recent_records の2番目は件数にしてください。",
                        expr.line)
                if len(found) > 2 and found[2] not in {
                        "member", "user", "none", "unknown"}:
                    raise self.error(
                        "recent_records の3番目はメンバーに"
                        "してください。", expr.line)
                return "list"
            if len(found) > 1 and found[1] not in {
                    "member", "user", "none", "unknown"}:
                raise self.error(
                    "count_records の2番目はメンバーにしてください。",
                    expr.line)
            return "number"
        # 💡 文字列操作
        if name in {
                "trim", "strip", "lower", "upper", "title_case",
                "capitalize", "reverse_text", "is_blank", "lines",
                "words", "split", "starts_with", "ends_with",
                "index_of", "find_text", "last_index_of", "replace",
                "remove_prefix", "remove_suffix", "matches",
                "count_text", "substring", "slice_text",
                "repeat_text", "pad_left", "pad_right",
                "truncate_text", "parse_number", "to_number",
                "to_text", "to_string", "format_number",
                "replace_dict", "apply_dictionary", "round_number",
                "floor_number", "ceil_number", "percent",
                "format_percent", "clamp_number", "abs_number",
                "min_number", "max_number"}:
            counts = {
                "replace": {3}, "split": {1, 2},
                "substring": {2, 3}, "slice_text": {2, 3},
                "repeat_text": {2}, "pad_left": {2, 3},
                "pad_right": {2, 3}, "truncate_text": {2, 3},
                "format_number": {1, 2},
                "replace_dict": {2}, "apply_dictionary": {2},
                "round_number": {1, 2}, "percent": {1, 2},
                "format_percent": {1, 2}, "clamp_number": {3},
                "min_number": {2}, "max_number": {2},
            }.get(name)
            if counts is None:
                counts = {2} if name in {
                    "starts_with", "ends_with", "index_of",
                    "find_text", "last_index_of", "remove_prefix",
                    "remove_suffix", "matches", "count_text"} else {1}
            require(counts)
            found = types()
            if name not in {"to_text", "to_string"} and found[0] not in {
                    "string", "number", "unknown"}:
                raise self.error(
                    f"{name} の1番目は文字列にしてください。",
                    expr.line)
            if name in {"replace_dict", "apply_dictionary"}:
                if found[0] not in {"string", "unknown"}:
                    raise self.error(
                        f"{name} の1番目は文字列にしてください。",
                        expr.line)
                if found[1] not in {"record", "unknown"}:
                    raise self.error(
                        f"{name} の2番目は辞書にしてください"
                        '（例: replace_dict(text, {"旧": "新"})）。',
                        expr.line)
                return "string"
            if name in {"round_number", "floor_number",
                        "ceil_number", "abs_number", "clamp_number",
                        "min_number", "max_number"}:
                if any(t not in {"number", "unknown"} for t in found):
                    raise self.error(
                        f"{name} の引数は数値にしてください。",
                        expr.line)
                return "number"
            if name in {"percent", "format_percent"}:
                if any(t not in {"number", "unknown"} for t in found):
                    raise self.error(
                        f"{name} の引数は数値にしてください"
                        "（例: percent(0.123)）。",
                        expr.line)
                return "string"
            if name in {"parse_number", "to_number"}:
                return "number"
            if name in {"is_blank", "starts_with", "ends_with",
                        "matches"}:
                return "boolean"
            if name in {"index_of", "find_text", "last_index_of",
                        "count_text"}:
                return "number"
            if name in {"lines", "words", "split"}:
                return "list"
            return "string"
        # 💡 辞書とリストの補助
        if name in {
                "values", "dict_values", "entries", "dict_entries",
                "dict_get", "get_value", "dict_set", "set_value",
                "dict_remove", "remove_key", "delete_key", "dict_has",
                "has_key", "dict_merge", "merge_records", "merge",
                "dict_from_entries", "range", "enumerate",
                "sort_list", "sorted_list", "reverse_list",
                "reversed_list", "unique_list", "unique"}:
            counts = {
                "dict_get": {2, 3}, "get_value": {2, 3},
                "dict_set": {3}, "set_value": {3},
                "dict_remove": {2}, "remove_key": {2},
                "delete_key": {2}, "dict_has": {2}, "has_key": {2},
                "dict_merge": {2}, "merge_records": {2},
                "merge": {2}, "range": {1, 2, 3},
                "sort_list": {1, 2}, "sorted_list": {1, 2},
            }.get(name, {1})
            require(counts)
            found = types()
            if name in {"range"}:
                if any(t not in {"number", "unknown"} for t in found):
                    raise self.error(
                        "range の引数は整数にしてください。",
                        expr.line)
                return "list"
            if name in {"enumerate", "sort_list", "sorted_list",
                        "reverse_list", "reversed_list",
                        "unique_list", "unique",
                        "dict_from_entries"}:
                if found[0] not in {"list", "unknown"}:
                    raise self.error(
                        f"{name} の引数はリストにしてください。",
                        expr.line)
                return "record" if name == "dict_from_entries" else "list"
            if found[0] not in {"record", "unknown"}:
                raise self.error(
                    f"{name} の1番目は辞書（レコード）に"
                    "してください。", expr.line)
            if name in {"values", "dict_values", "entries",
                        "dict_entries"}:
                return "list"
            if name in {"dict_has", "has_key"}:
                return "boolean"
            if name in {"dict_set", "set_value", "dict_merge",
                        "merge_records", "merge"}:
                return "record"
            return "unknown"
        # 💡 日付・時刻
        if name in {
                "now", "now_text", "today", "current_time",
                "timestamp", "date_parts", "parse_datetime",
                "format_datetime", "add_seconds", "add_minutes",
                "add_hours", "add_days", "seconds_between",
                "minutes_between", "hours_between", "days_between",
                "is_before", "is_after", "weekday", "weekday_name",
                "is_today", "time_until", "duration_text"}:
            counts = {
                "now": {0, 1}, "now_text": {0, 1}, "today": {0, 1},
                "current_time": {0, 1}, "timestamp": {0, 1},
                "date_parts": {1, 2}, "parse_datetime": {1, 2},
                "format_datetime": {2, 3},
                "add_seconds": {2, 3}, "add_minutes": {2, 3},
                "add_hours": {2, 3}, "add_days": {2, 3},
                "seconds_between": {2}, "minutes_between": {2},
                "hours_between": {2}, "days_between": {2},
                "is_before": {2}, "is_after": {2},
                "weekday": {1, 2}, "weekday_name": {1, 2},
                "is_today": {1, 2}, "time_until": {1},
                "duration_text": {1},
            }[name]
            require(counts)
            found = types()
            # 💡 タイムゾーン名の固定文字列は検査する
            tz_index = {
                "now": 0, "now_text": 0, "today": 0,
                "current_time": 0, "date_parts": 1,
                "parse_datetime": 1, "format_datetime": 2,
                "add_seconds": 2, "add_minutes": 2,
                "add_hours": 2, "add_days": 2, "weekday": 1,
                "weekday_name": 1, "is_today": 1,
            }.get(name)
            if tz_index is not None and len(expr.args) > tz_index:
                tz_value = literal(tz_index)
                if isinstance(tz_value, str) and (
                        load_timezone(tz_value) is None):
                    raise self.error(
                        f"知らない timezone {tz_value} です。"
                        + suggestion_suffix(
                            tz_value, _available_timezones())
                        + '例: "Asia/Tokyo"', expr.line)
            if name in {"now", "date_parts", "parse_datetime"}:
                return "record"
            if name in {"now_text", "today", "current_time",
                        "format_datetime", "add_seconds",
                        "add_minutes", "add_hours", "add_days",
                        "weekday_name", "duration_text"}:
                return "string"
            if name in {"is_before", "is_after", "is_today"}:
                return "boolean"
            return "number"
        # 💡 外部HTTP通信
        if name in {
                "http_get", "http_post", "http_put", "http_patch",
                "http_delete", "http_head", "http_request"}:
            return self._check_http_builtin(
                name, expr, scope, context, permissions, guild_only)
        # 💡 リマインダー
        if name in {
                "schedule_reminder", "cancel_reminder",
                "list_reminders", "reminder_count"}:
            if name == "schedule_reminder":
                require({2, 3})
                found = types()
                if found[0] not in {"string", "unknown"}:
                    raise self.error(
                        "schedule_reminder の1番目は reminder 名の"
                        "文字列にしてください。", expr.line)
                if found[1] not in {"number", "unknown"}:
                    raise self.error(
                        "schedule_reminder の2番目は遅延秒数に"
                        "してください。", expr.line)
                reminder_name = literal(0)
                if isinstance(reminder_name, str):
                    decl = next(
                        (d for d in self.program.reminders
                         if d.name == reminder_name), None)
                    if decl is None:
                        raise self.error(
                            f"reminder {reminder_name} が宣言されて"
                            "いません。"
                            + suggestion_suffix(
                                reminder_name, self.reminder_decls),
                            expr.line)
                    if len(expr.args) > 2 and isinstance(
                            expr.args[2], ast.RecordLiteral):
                        known = {p for p, _t in decl.params}
                        for key, _value in expr.args[2].items:
                            if known and key not in known:
                                raise self.error(
                                    f"reminder {reminder_name} に"
                                    f"引数 {key} はありません。"
                                    + suggestion_suffix(key, known),
                                    expr.line)
                delay = literal(1)
                if isinstance(delay, (int, float)) and not (
                        1 <= delay <= 365 * 86400):
                    raise self.error(
                        "リマインダーの遅延は1秒〜365日に"
                        "してください。", expr.line)
                return "record"
            if name == "cancel_reminder":
                require({1})
                types()
                return "boolean"
            if name == "list_reminders":
                require({0, 1})
                types()
                return "list"
            require({0})
            return "number"
        if name in {"fetch_message", "fetch_messages",
                    "search_messages", "purge_messages"}:
            return self._check_message_builtin(
                name, expr, scope, context, permissions, guild_only)
        if name in {
                "local_file", "spoiler_file", "download_attachment",
                "make_image", "process_image", "overlay_image",
                "frame_image", "make_quote_image",
                "image_info", "transcribe_file", "delete_recording",
            "reaction_users",
                "list_reaction_users", "guild_emoji", "emoji_mention",
                "has_permission", "has_any_permission",
                "has_all_permissions", "member_permissions",
                "bot_permissions", "has_role", "has_any_role",
                "has_all_roles", "is_owner", "is_administrator",
                "is_bot_owner", "bot_owner_ids",
                "list_channel_overwrites", "channel_overwrite",
                "first_attachment"}:
            return self._check_media_builtin(
                name, expr, scope, context, permissions, guild_only)
        return None

    # 📌 外部HTTP組み込みの検査
    def _check_http_builtin(
            self, name: str, expr: ast.Call, scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> str:
        def require(counts: set[int]) -> None:
            if len(expr.args) not in counts:
                raise self.error(
                    f"{name} の引数の数が正しくありません。",
                    expr.line)

        bot = self.program.bot
        allow_hosts = list(bot.http_allow_hosts) if bot else []
        allow_local = list(bot.http_allow_local) if bot else []
        if not allow_hosts and not allow_local:
            raise self.error(
                "外部HTTPを使うには、bot 宣言に http { allow "
                "\"api.example.com\" } のように許可先が必要です。"
                "同一マシン宛ては allow_local "
                "\"127.0.0.1:11434\" と書きます。",
                expr.line)
        if name == "http_request":
            require({2, 3})
            url_index = 1
            method_value = (
                expr.args[0].value
                if isinstance(expr.args[0], ast.Literal) else None)
            if isinstance(method_value, str) and (
                    method_value.upper() not in {
                        "GET", "POST", "PUT", "PATCH", "DELETE",
                        "HEAD"}):
                raise self.error(
                    "http_request のメソッドは GET、POST、PUT、"
                    "PATCH、DELETE、HEAD のどれかです。", expr.line)
        elif name in {"http_get", "http_delete", "http_head"}:
            require({1, 2})
            url_index = 0
        else:
            require({1, 2, 3})
            url_index = 0
        for arg in expr.args:
            self._check_expr(arg, scope, context, permissions,
                             guild_only)
        url_arg = expr.args[url_index]
        if isinstance(url_arg, ast.Literal) and isinstance(
                url_arg.value, str):
            # 💡 実行時と同じ検査（allow_local・SSRF含む）を先に行う
            try:
                validate_url(
                    url_arg.value, allow_hosts,
                    bool(bot and bot.http_allow_http),
                    allow_local=allow_local)
            except SabaError as exc:
                raise self.error(exc.message, expr.line) from exc
        # 💡 オプションの固定値は上限も検査する
        for arg in expr.args:
            if not isinstance(arg, ast.RecordLiteral):
                continue
            for key, value in arg.items:
                if key == "timeout" and isinstance(
                        value, ast.Literal) and isinstance(
                        value.value, (int, float)):
                    if not 0.1 <= float(value.value) <= 30:
                        raise self.error(
                            "http の timeout は0.1〜30秒に"
                            "してください。", expr.line)
                if key == "max_bytes" and isinstance(
                        value, ast.Literal) and isinstance(
                        value.value, (int, float)):
                    if not 1024 <= float(value.value) <= 1048576:
                        raise self.error(
                            "http の max_bytes は1024〜1048576に"
                            "してください。", expr.line)
        return "record"

    # 📌 メディア・リアクション・権限チェック組み込みの検査
    def _check_media_builtin(
            self, name: str, expr: ast.Call, scope: dict[str, str],
            context: str, permissions: frozenset,
            guild_only: bool) -> str:
        def types() -> list[str]:
            return [self._check_expr(arg, scope, context, permissions,
                                     guild_only) for arg in expr.args]

        def require(counts: set[int], shape: str) -> None:
            if len(expr.args) not in counts:
                raise self.error(
                    f"{name} は {shape} の形で書いてください。",
                    expr.line)

        def check_record(index: int, allowed: set[str]) -> None:
            if len(expr.args) <= index:
                return
            arg = expr.args[index]
            if not isinstance(arg, ast.RecordLiteral):
                raise self.error(
                    f"{name} のオプションはレコードにしてください。",
                    expr.line)
            for key, _value in arg.items:
                if key not in allowed:
                    raise self.error(
                        f"{name} に {key} は書けません。使えるのは "
                        + "、".join(sorted(allowed)) + " です。",
                        expr.line)

        def check_path_literal(index: int, extensions: set[str],
                               what: str) -> None:
            if len(expr.args) <= index:
                return
            arg = expr.args[index]
            if isinstance(arg, ast.Literal) and isinstance(
                    arg.value, str):
                try:
                    validate_relative_path(arg.value, what, extensions)
                except SabaError as exc:
                    raise self.error(str(exc), expr.line) from exc

        image_exts = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"}
        if name in {"local_file", "spoiler_file"}:
            require({1, 2}, f'{name}("assets/cat.png")')
            found = types()
            if found[0] not in {"string", "unknown"}:
                raise self.error(
                    f"{name} の1番目はパスの文字列にしてください。",
                    expr.line)
            check_path_literal(0, SEND_EXTENSIONS, name)
            check_record(1, {"filename", "description", "spoiler",
                             "max_size"})
            return "file"
        if name == "download_attachment":
            require({2, 3},
                    'download_attachment(file, "downloads/cat.png")')
            found = types()
            if found[0] not in {"attachment", "unknown"}:
                raise self.error(
                    "download_attachment の1番目は attachment に"
                    "してください。", expr.line)
            if found[1] not in {"string", "unknown"}:
                raise self.error(
                    "download_attachment の2番目は保存先のパスに"
                    "してください。", expr.line)
            check_path_literal(1, SEND_EXTENSIONS, name)
            check_record(2, {"max_size", "extensions", "overwrite"})
            return "file"
        if name == "make_image":
            require({1, 2}, 'make_image("generated/card.png", '
                            '{width: 800, height: 450, text: "hello"})')
            found = types()
            if found[0] not in {"string", "unknown"}:
                raise self.error(
                    "make_image の1番目は出力先のパスにしてください。",
                    expr.line)
            check_path_literal(0, {".png"}, name)
            check_record(1, {"width", "height", "color", "accent",
                             "text", "description", "spoiler",
                             "overwrite"})
            return "file"
        if name == "process_image":
            require({2, 3},
                    'process_image(file, "generated/small.png", '
                    '{width: 400})')
            found = types()
            if found[0] not in {"attachment", "file", "string",
                                "unknown"}:
                raise self.error(
                    "process_image の1番目は画像にしてください。",
                    expr.line)
            if found[1] not in {"string", "unknown"}:
                raise self.error(
                    "process_image の2番目は出力先のパスに"
                    "してください。", expr.line)
            check_path_literal(1, image_exts, name)
            check_record(2, {"width", "height", "crop_x", "crop_y",
                             "crop_width", "crop_height", "grayscale",
                             "flip", "rotate", "description",
                             "spoiler", "overwrite", "max_size"})
            return "file"
        if name == "overlay_image":
            require({3, 4},
                    'overlay_image(file, "assets/frame.png", '
                    '"generated/framed.png")')
            found = types()
            if found[0] not in {"attachment", "file", "string",
                                "unknown"} or found[1] not in {
                    "attachment", "file", "string", "unknown"}:
                raise self.error(
                    "overlay_image の1・2番目は画像にしてください。",
                    expr.line)
            if found[2] not in {"string", "unknown"}:
                raise self.error(
                    "overlay_image の3番目は出力先のパスに"
                    "してください。", expr.line)
            check_path_literal(2, image_exts, name)
            check_record(3, {"x", "y", "width", "height",
                             "description", "spoiler", "overwrite",
                             "max_size"})
            return "file"
        if name == "frame_image":
            require({2, 3},
                    'frame_image(file, "generated/framed.png", '
                    '{style: "gold", shadow: true, title: "題名", '
                    'author: "作者"})')
            found = types()
            if found[0] not in {"attachment", "file", "string",
                                "unknown"}:
                raise self.error(
                    "frame_image の1番目は画像にしてください。",
                    expr.line)
            if found[1] not in {"string", "unknown"}:
                raise self.error(
                    "frame_image の2番目は出力先のパスに"
                    "してください。", expr.line)
            check_path_literal(1, image_exts, name)
            check_record(2, {"style", "shadow", "title", "author",
                             "width", "frame_width", "description",
                             "spoiler", "overwrite", "max_size"})
            # 💡 固定値のstyleは検査時に弾く
            if len(expr.args) > 2 and isinstance(
                    expr.args[2], ast.RecordLiteral):
                for key, value in expr.args[2].items:
                    if key == "style" and isinstance(
                            value, ast.Literal) and isinstance(
                            value.value, str) and value.value.strip(
                            ).lower() not in {
                            "gold", "wood", "black", "white",
                            "silver", "金", "木", "黒", "白", "銀"}:
                        raise self.error(
                            "frame_image の style は gold（金）、"
                            "wood（木）、black（黒）、white（白）、"
                            "silver（銀）のどれかです。", expr.line)
            return "file"
        if name == "make_quote_image":
            require({2, 3},
                    'make_quote_image(avatar_url, '
                    '"generated/quote.png", {text: "名言", '
                    'author: "表示名", username: "user"})')
            found = types()
            if found[0] not in {"attachment", "file", "string",
                                "unknown"}:
                raise self.error(
                    "make_quote_image の1番目はアバター画像に"
                    "してください。", expr.line)
            if found[1] not in {"string", "unknown"}:
                raise self.error(
                    "make_quote_image の2番目は出力先のパスに"
                    "してください。", expr.line)
            check_path_literal(1, image_exts, name)
            check_record(2, {"text", "author", "username",
                             "description", "spoiler",
                             "overwrite", "max_size"})
            return "file"
        if name == "image_info":
            require({1}, "image_info(file)")
            found = types()
            if found[0] not in {"attachment", "file", "string",
                                "unknown"}:
                raise self.error(
                    "image_info の引数は画像にしてください。", expr.line)
            return "record"
        if name == "transcribe_file":
            require({1, 2},
                    'transcribe_file("recordings/voice.wav", '
                    '{language: "ja"})')
            found = types()
            if found[0] not in {"string", "file", "attachment",
                                "unknown"}:
                raise self.error(
                    "transcribe_file の1番目は音声ファイルに"
                    "してください。", expr.line)
            check_record(1, {"language", "prompt"})
            return "transcript"
        if name == "delete_recording":
            require({1}, 'delete_recording(recording)')
            if not self.program.bot.voice_recording:
                raise self.error(
                    "delete_recording には bot 宣言の "
                    "voice_recording enabled が必要です。", expr.line)
            found = types()
            if found[0] not in {"recording", "string", "unknown"}:
                raise self.error(
                    "delete_recording の引数は録音か "
                    "recordings/ 配下のパスにしてください。", expr.line)
            return "boolean"
        if name in {"reaction_users", "list_reaction_users"}:
            require({1, 2, 3},
                    'reaction_users(message, "👍", 100)')
            self._require_declared(
                "read_message_history", permissions, expr.line, name)
            found = types()
            if found[0] not in {"message", "reaction", "unknown"}:
                raise self.error(
                    f"{name} の1番目はメッセージかリアクションに"
                    "してください。", expr.line)
            if len(found) > 1 and found[0] != "reaction" and (
                    found[1] not in {"string", "emoji", "unknown"}):
                raise self.error(
                    f"{name} の2番目は絵文字にしてください。",
                    expr.line)
            return "list"
        if name == "guild_emoji":
            require({1}, 'guild_emoji("saba")')
            found = types()
            if found[0] not in {"string", "unknown"}:
                raise self.error(
                    "guild_emoji の引数は絵文字名にしてください。",
                    expr.line)
            return "emoji"
        if name == "emoji_mention":
            require({1}, 'emoji_mention("saba")')
            types()
            return "string"
        if name == "first_attachment":
            require({1}, "first_attachment(message)")
            found = types()
            if found[0] not in {"message", "unknown"}:
                raise self.error(
                    "first_attachment の引数はメッセージに"
                    "してください。", expr.line)
            return "attachment"
        if name in {"has_permission", "has_any_permission",
                    "has_all_permissions", "member_permissions"}:
            require({1, 2, 3}, f"{name}(member, ...)")
            found = types()
            if found[0] not in {"member", "user", "role", "unknown"}:
                raise self.error(
                    f"{name} の1番目はメンバーかロールに"
                    "してください。", expr.line)
            if name != "member_permissions" and len(found) < 2:
                raise self.error(
                    f"{name} には権限名が必要です。", expr.line)
            if len(found) > 1:
                wanted = ({"string", "unknown"}
                          if name == "has_permission"
                          else {"list", "channel", "thread", "unknown"})
                if found[1] not in wanted:
                    raise self.error(
                        f"{name} の2番目が正しくありません。",
                        expr.line)
                if name in {"has_permission", "has_any_permission",
                            "has_all_permissions"}:
                    shifted = ast.Call(
                        func=expr.func, args=expr.args[1:],
                        line=expr.line)
                    self._check_permission_name_literal(shifted)
            return ("list" if name == "member_permissions"
                    else "boolean")
        if name == "bot_permissions":
            require({0, 1}, "bot_permissions()")
            found = types()
            if found and found[0] not in {"channel", "thread",
                                          "unknown"}:
                raise self.error(
                    "bot_permissions の引数はチャンネルに"
                    "してください。", expr.line)
            return "list"
        if name in {"has_role", "has_any_role", "has_all_roles"}:
            require({2}, f"{name}(member, role)")
            found = types()
            if found[0] not in {"member", "user", "unknown"}:
                raise self.error(
                    f"{name} の1番目はメンバーにしてください。",
                    expr.line)
            wanted = ({"role", "string", "unknown"}
                      if name == "has_role" else {"list", "unknown"})
            if found[1] not in wanted:
                raise self.error(
                    f"{name} の2番目が正しくありません。", expr.line)
            return "boolean"
        if name in {"is_owner", "is_administrator"}:
            require({1}, f"{name}(member)")
            found = types()
            if found[0] not in {"member", "user", "unknown"}:
                raise self.error(
                    f"{name} の引数はメンバーにしてください。",
                    expr.line)
            return "boolean"
        if name == "is_bot_owner":
            require({1}, "is_bot_owner(member)")
            self._uses_bot_owner = True
            found = types()
            if found[0] not in {"member", "user", "string",
                                "unknown"}:
                raise self.error(
                    "is_bot_owner の引数はメンバーかユーザーIDの"
                    "文字列にしてください。", expr.line)
            return "boolean"
        if name == "bot_owner_ids":
            require({0}, "bot_owner_ids()")
            self._uses_bot_owner = True
            return "list"
        if name == "list_channel_overwrites":
            require({1}, "list_channel_overwrites(channel)")
            found = types()
            if found[0] not in {"channel", "thread", "unknown"}:
                raise self.error(
                    "list_channel_overwrites の引数はチャンネルに"
                    "してください。", expr.line)
            return "list"
        if name == "channel_overwrite":
            require({2}, "channel_overwrite(channel, role)")
            found = types()
            if found[0] not in {"channel", "thread", "unknown"}:
                raise self.error(
                    "channel_overwrite の1番目はチャンネルに"
                    "してください。", expr.line)
            if found[1] not in {"role", "member", "user",
                                "mentionable", "unknown"}:
                raise self.error(
                    "channel_overwrite の2番目はロールかメンバーに"
                    "してください。", expr.line)
            return "record"
        raise self.error(f"{name} は呼び出せません。", expr.line)

    # 📌 メッセージ履歴・一括削除の組み込み検査
    def _check_message_builtin(self, name: str, expr: ast.Call,
                               scope: dict[str, str], context: str,
                               permissions: frozenset,
                               guild_only: bool) -> str:
        def types() -> list[str]:
            return [self._check_expr(arg, scope, context, permissions,
                                     guild_only) for arg in expr.args]

        if name == "purge_messages":
            # 💡 purge_messages(channel, limit) /
            # 💡 (channel, limit, {from: member})
            if len(expr.args) not in {2, 3}:
                raise self.error(
                    "purge_messages は (channel, 上限) の形で"
                    "書いてください。上限は必須です。", expr.line)
            found = types()
            if found[0] not in {"channel", "unknown"}:
                raise self.error(
                    "purge_messages の1番目はチャンネルに"
                    "してください。", expr.line)
            if found[1] not in {"number", "unknown"}:
                raise self.error(
                    "purge_messages の上限は整数にしてください。",
                    expr.line)
            limit_arg = expr.args[1]
            if isinstance(limit_arg, ast.Literal):
                value = limit_arg.value
                if (not isinstance(value, (int, float))
                        or isinstance(value, bool)
                        or not float(value).is_integer()
                        or not 1 <= value <= 100):
                    raise self.error(
                        "purge_messages の上限は1〜100の整数に"
                        "してください。", expr.line)
            options: dict[str, object] = {"limit": limit_arg}
            if len(expr.args) == 3:
                record = expr.args[2]
                if not isinstance(record, ast.RecordLiteral):
                    raise self.error(
                        "purge_messages の3番目はレコードにしてください"
                        "（例: {from: member, contains: \"x\"}）。",
                        expr.line)
                for key, value_expr in record.items:
                    if key == "limit":
                        raise self.error(
                            "purge_messages の上限は2番目に書いて"
                            "ください。", expr.line)
                    options[key] = value_expr
            # 💡 型は上で確認済みのため、権限と絞り込みだけ再確認する
            self._require_permission(
                "purge_messages", permissions, guild_only, context,
                expr.line)
            for key, value_expr in options.items():
                if key == "limit":
                    continue
                if key not in {"from", "contains", "reason",
                               "before", "after"}:
                    raise self.error(
                        f"purge_messages に {key} は書けません。",
                        expr.line)
                # 💡 レコード内の式は types() で確認済み
                if key == "contains" and (
                        self.program.bot is not None
                        and "message_content" not in self.program.bot.intents):
                    raise self.error(
                        "purge_messages の contains には bot 宣言の "
                        "intents に message_content が必要です。",
                        expr.line)
            return "number"
        # 💡 履歴の閲覧は権限宣言が必須（サーバー外でも使える）
        if ("read_message_history" not in permissions
                and "administrator" not in permissions):
            raise self.error(
                f"{name} には permission read_message_history"
                "（メッセージ履歴の閲覧）か "
                "bot_permission read_message_history の宣言が"
                "必要です。", expr.line)
        if name == "fetch_message":
            if len(expr.args) != 2:
                raise self.error(
                    "fetch_message は (channel, メッセージID) の形で"
                    "書いてください。", expr.line)
            found = types()
            if found[0] not in {"channel", "unknown"} or found[1] not in {
                    "string", "unknown"}:
                raise self.error(
                    "fetch_message は (channel, メッセージID) の形で"
                    "書いてください。", expr.line)
            return "message"
        if name == "fetch_messages":
            if len(expr.args) not in {2, 3}:
                raise self.error(
                    "fetch_messages は (channel, 件数) の形で"
                    "書いてください。件数は必須です。", expr.line)
            found = types()
            if found[0] not in {"channel", "unknown"}:
                raise self.error(
                    "fetch_messages の1番目はチャンネルに"
                    "してください。", expr.line)
            self._check_history_limit(expr.args[1], found[1], expr.line)
            if len(expr.args) == 3:
                self._check_history_options(expr.args[2], expr.line)
            return "list"
        # 💡 search_messages(channel, キーワード, 件数)
        if len(expr.args) != 3:
            raise self.error(
                "search_messages は (channel, キーワード, 件数) の形で"
                "書いてください。件数は必須です。", expr.line)
        if (self.program.bot is not None
                and "message_content" not in self.program.bot.intents):
            raise self.error(
                "search_messages には bot 宣言の intents に "
                "message_content が必要です。", expr.line)
        found = types()
        if found[0] not in {"channel", "unknown"}:
            raise self.error(
                "search_messages の1番目はチャンネルにしてください。",
                expr.line)
        if found[1] not in {"string", "unknown"}:
            raise self.error(
                "search_messages のキーワードは文字列にしてください。",
                expr.line)
        self._check_history_limit(expr.args[2], found[2], expr.line)
        return "list"

    def _check_history_limit(self, arg: object, arg_type: str,
                             line: int) -> None:
        if arg_type not in {"number", "unknown"}:
            raise self.error(
                "履歴取得の件数は整数にしてください。", line)
        if isinstance(arg, ast.Literal):
            value = arg.value
            if (not isinstance(value, (int, float))
                    or isinstance(value, bool)
                    or not float(value).is_integer()
                    or not 1 <= value <= 100):
                raise self.error(
                    "履歴取得の件数は1〜100の整数にしてください。",
                    line)

    def _check_history_options(self, arg: object, line: int) -> None:
        if not isinstance(arg, ast.RecordLiteral):
            raise self.error(
                "fetch_messages の3番目はレコードにしてください"
                "（例: {before: message}）。", line)
        for key, _value in arg.items:
            if key not in {"before", "after", "from"}:
                raise self.error(
                    f"fetch_messages に {key} は書けません。"
                    "before、after、from だけ書けます。", line)

    def _check_binary(
        self, expr: ast.Binary, scope: dict[str, str], context: str,
        permissions: frozenset = frozenset(), guild_only: bool = False,
    ) -> str:
        left = self._check_expr(expr.left, scope, context, permissions,
                                guild_only)
        right = self._check_expr(expr.right, scope, context, permissions,
                                 guild_only)
        op = expr.op
        if op in {"and", "or"}:
            if left not in {"boolean", "unknown"} or right not in {
                "boolean",
                "unknown",
            }:
                raise self.error(
                    f"{op} の両側は真偽値にしてください。", expr.line
                )
            return "boolean"
        if op == "contains":
            if left in {"list", "record"}:
                return "boolean"
            if left not in {"string", "unknown"} or right not in {
                "string",
                "unknown",
            }:
                raise self.error(
                    "contains の左は文字列・リスト・レコードに"
                    "してください。", expr.line
                )
            return "boolean"
        if op in {"==", "!="}:
            if (
                left not in {"unknown", "none"}
                and right not in {"unknown", "none"}
                and left != right
                and {left, right} != {"member", "user"}
                and "mentionable" not in {left, right}
                and "list" not in {left, right}
                and "record" not in {left, right}
            ):
                raise self.error(
                    "比べる値の型が合っていません。", expr.line
                )
            return "boolean"
        if op in {"<", "<=", ">", ">="}:
            if left not in {"number", "string", "unknown"} or right not in {
                "number",
                "string",
                "unknown",
            }:
                raise self.error(
                    "大小を比べられるのは数値か文字列です。", expr.line
                )
            if left != "unknown" and right != "unknown" and left != right:
                raise self.error("比べる値の型が合っていません。", expr.line)
            return "boolean"
        if op == "+":
            if left == "record" and right in {"record", "unknown"}:
                return "record"
            if right == "record" and left == "unknown":
                return "record"
            if left == "list" and right in {"list", "unknown"}:
                return "list"
            if right == "list" and left == "unknown":
                return "list"
            if left == "string" or right == "string":
                return "string"
            if (left in {"number", "unknown"}
                    and right in {"number", "unknown"}):
                return "number"
            raise self.error("+ の両側は数値か文字列にしてください。", expr.line)
        # 💡 - * / %
        if op == "*" and left in {"string", "list"} and right in {
                "number", "unknown"}:
            return left
        if (left not in {"number", "unknown"}
                or right not in {"number", "unknown"}):
            raise self.error(f"{op} の両側は数値にしてください。", expr.line)
        return "number"

    # 📌 警告
    def _warn_token_like(self, text: str, line: int) -> None:
        if _TOKEN_LIKE.search(text):
            location = (
                f"{self.program.filename}:{line}"
                if self.program.filename
                else f"{line}行目"
            )
            self.warnings.append(
                f"{location}: トークンらしき文字列があります。"
                "トークンはコードへ書かず、環境変数 DISCORD_TOKEN を"
                "使ってください。"
            )


def check_program(program: ast.Program) -> CheckResult:
    """プログラムを検査し、警告を返す。"""
    return Checker(program).check()
