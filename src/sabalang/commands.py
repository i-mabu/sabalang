# 📌 コマンド共通処理
"""コマンド宣言の継承解決、クールダウン、同期計画、引数解析。"""

import logging
import math
import re
import shlex
from typing import Any

from . import ast_nodes as ast

# 📌 Discord が受け付けるロケール
LOCALES = {
    "en-US", "en-GB", "bg", "zh-CN", "zh-TW", "hr", "cs", "da", "nl",
    "fi", "fr", "de", "el", "hi", "hu", "id", "it", "ja", "ko",
    "lt", "no", "pl", "pt-BR", "ro", "ru", "es-ES", "es-419",
    "sv-SE", "th", "tr", "uk", "vi",
}

# 📌 Discord の権限名と日本語名
PERMISSION_NAMES = {
    "create_instant_invite": "招待の作成",
    "kick_members": "メンバーをキック",
    "ban_members": "メンバーをBAN",
    "administrator": "管理者",
    "manage_channels": "チャンネルの管理",
    "manage_guild": "サーバーの管理",
    "add_reactions": "リアクションの追加",
    "view_audit_log": "監査ログの閲覧",
    "priority_speaker": "優先スピーカー",
    "stream": "配信",
    "view_channel": "チャンネルの閲覧",
    "send_messages": "メッセージの送信",
    "send_tts_messages": "TTSメッセージの送信",
    "manage_messages": "メッセージの管理",
    "embed_links": "リンクの埋め込み",
    "attach_files": "ファイルの添付",
    "read_message_history": "メッセージ履歴の閲覧",
    "mention_everyone": "everyone のメンション",
    "use_external_emojis": "外部絵文字の使用",
    "view_guild_insights": "サーバーインサイトの閲覧",
    "connect": "ボイスチャンネルへの接続",
    "speak": "ボイスチャンネルでの発言",
    "mute_members": "メンバーのミュート",
    "deafen_members": "メンバーのスピーカーミュート",
    "move_members": "メンバーの移動",
    "use_voice_activation": "音声検出の使用",
    "change_nickname": "ニックネームの変更",
    "manage_nicknames": "ニックネームの管理",
    "manage_roles": "ロールの管理",
    "manage_webhooks": "Webhookの管理",
    "manage_emojis_and_stickers": "絵文字・ステッカーの管理",
    "use_application_commands": "アプリコマンドの使用",
    "request_to_speak": "スピーカー希望",
    "manage_events": "イベントの管理",
    "manage_threads": "スレッドの管理",
    "create_public_threads": "公開スレッドの作成",
    "create_private_threads": "プライベートスレッドの作成",
    "use_external_stickers": "外部ステッカーの使用",
    "send_messages_in_threads": "スレッドでの送信",
    "use_embedded_activities": "アクティビティの使用",
    "moderate_members": "メンバーをタイムアウト",
    "use_soundboard": "サウンドボードの使用",
    "create_events": "イベントの作成",
    "send_voice_messages": "ボイスメッセージの送信",
    "send_polls": "投票の作成",
    "use_external_apps": "外部アプリの使用",
    "create_expressions": "絵文字・ステッカー・サウンドの作成",
    "manage_expressions": "絵文字・ステッカー・サウンドの管理",
    "use_external_sounds": "外部サウンドボードの使用",
    "pin_messages": "メッセージのピン留め",
    "bypass_slowmode": "スローモードの回避",
    "manage_permissions": "権限の管理",
    "set_voice_channel_status": "ボイスチャンネル状態の設定",
    "create_polls": "投票の作成",
}

# 📌 スレッド・フォーラム・ステージの定数
THREAD_AUTO_ARCHIVE_MINUTES = {60, 1440, 4320, 10080}
STAGE_PRIVACY_LEVELS = {"guild_only"}

# 📌 スケジュールイベントの定数
SCHEDULED_EVENT_ENTITY_TYPES = {"voice", "stage_instance", "external"}
SCHEDULED_EVENT_PRIVACY_LEVELS = {"guild_only"}

# 📌 AutoMod の定数
AUTOMOD_EVENT_TYPES = {"message_send", "member_update"}
AUTOMOD_TRIGGER_TYPES = {
    "keyword", "spam", "keyword_preset", "mention_spam",
    "member_profile", "harmful_link",
}
AUTOMOD_ACTION_TYPES = {
    "block_message", "send_alert_message", "timeout",
    "block_member_interactions",
}
AUTOMOD_PRESETS = {"profanity", "sexual_content", "slurs"}

# 📌 監査ログの操作名（discord.py AuditLogAction と同じ名前）
AUDIT_LOG_ACTIONS = {
    "app_command_permission_update", "automod_block_message",
    "automod_flag_message", "automod_quarantine_user",
    "automod_rule_create", "automod_rule_delete",
    "automod_rule_update", "automod_timeout_member", "ban",
    "bot_add", "channel_create", "channel_delete", "channel_update",
    "creator_monetization_request_created",
    "creator_monetization_terms_accepted", "emoji_create",
    "emoji_delete", "emoji_update", "guild_update",
    "home_settings_create", "home_settings_update",
    "integration_create", "integration_delete", "integration_update",
    "invite_create", "invite_delete", "invite_update", "kick",
    "member_disconnect", "member_move", "member_prune",
    "member_role_update", "member_update", "message_bulk_delete",
    "message_delete", "message_pin", "message_unpin",
    "onboarding_create", "onboarding_prompt_create",
    "onboarding_prompt_delete", "onboarding_prompt_update",
    "onboarding_update", "overwrite_create", "overwrite_delete",
    "overwrite_update", "role_create", "role_delete", "role_update",
    "scheduled_event_create", "scheduled_event_delete",
    "scheduled_event_update", "soundboard_sound_create",
    "soundboard_sound_delete", "soundboard_sound_update",
    "stage_instance_create", "stage_instance_delete",
    "stage_instance_update", "sticker_create", "sticker_delete",
    "sticker_update", "thread_create", "thread_delete",
    "thread_update", "unban", "webhook_create", "webhook_delete",
    "webhook_update",
}

# 📌 サーバー設定の定数
GUILD_VERIFICATION_LEVELS = {
    "none", "low", "medium", "high", "highest",
}
GUILD_NOTIFICATION_LEVELS = {"all_messages", "only_mentions"}
GUILD_CONTENT_FILTERS = {
    "disabled", "no_role", "all_members",
}
# 💡 システムチャンネルの通知フラグ（抑制する通知の名前）
SYSTEM_CHANNEL_FLAGS = {
    "join_notifications", "premium_subscriptions",
    "guild_reminder_notifications", "join_notification_replies",
    "role_subscription_purchase_notifications",
    "role_subscription_purchase_notification_replies",
}
# 📌 フォーラムの既定並び順・レイアウト
FORUM_SORT_ORDERS = {"latest_activity", "creation_date"}
FORUM_LAYOUTS = {"not_set", "list_view", "gallery_view"}

# 📌 プレゼンスの状態とアクティビティ種別
PRESENCE_STATUSES = {"online", "idle", "dnd", "invisible", "offline"}
ACTIVITY_TYPES = {
    "playing", "streaming", "listening", "watching", "competing",
    "custom", "none",
}

# 📌 実行文脈とインストール種別
CONTEXT_NAMES = {"guild", "bot_dm", "private_channel"}
INSTALL_NAMES = {"guild", "user"}
COOLDOWN_SCOPES = {"user", "guild", "channel", "global"}

_GUILD_ID = re.compile(r"^[0-9]{17,20}$")


def is_guild_id(text: str) -> bool:
    """サーバーIDらしい数字列かどうか。"""
    return bool(_GUILD_ID.match(text))


# 📌 グループ設定の継承
def resolve_commands(program: ast.Program) -> None:
    """グループの設定を配下のコマンドへ伝播し、経路を付ける。

    何度呼んでも結果が変わらないようにする（検査と実行の両方で呼ぶ）。
    """
    for command in program.commands:
        if not command.path:
            command.path = (command.name,)
    for group in program.command_groups:
        _resolve_group(group, (group.name,), {})


def _resolve_group(group: ast.CommandGroup, path: tuple[str, ...],
                   inherited: dict[str, Any]) -> None:
    group.path = path
    # 💡 外側グループの設定で、未指定の項目だけを埋める
    if group.contexts is None and inherited.get("contexts") is not None:
        group.contexts = list(inherited["contexts"])
    if group.installs is None and inherited.get("installs") is not None:
        group.installs = list(inherited["installs"])
    if not group.guild_ids and inherited.get("guild_ids"):
        group.guild_ids = list(inherited["guild_ids"])
    if group.guild_only is False and inherited.get("guild_only"):
        group.guild_only = True
    for permission in inherited.get("permissions", []):
        if permission not in group.permissions:
            group.permissions.append(permission)
    for permission in inherited.get("bot_permissions", []):
        if permission not in group.bot_permissions:
            group.bot_permissions.append(permission)
    if inherited.get("bot_owner_only"):
        group.bot_owner_only = True
    if not group.channel_ids and inherited.get("channel_ids"):
        group.channel_ids = list(inherited["channel_ids"])
    if not group.channel_env and inherited.get("channel_env"):
        group.channel_env = inherited["channel_env"]
    if (group.cooldown_seconds is None
            and inherited.get("cooldown_seconds") is not None):
        group.cooldown_seconds = inherited["cooldown_seconds"]
        group.cooldown_scope = inherited.get("cooldown_scope", "user")
        group.cooldown_rate = inherited.get("cooldown_rate", 1)

    effective = {
        "contexts": group.contexts,
        "installs": group.installs,
        "guild_ids": group.guild_ids,
        "guild_only": group.guild_only,
        "permissions": list(group.permissions),
        "bot_permissions": list(group.bot_permissions),
        "bot_owner_only": group.bot_owner_only,
        "cooldown_seconds": group.cooldown_seconds,
        "cooldown_scope": group.cooldown_scope,
        "cooldown_rate": group.cooldown_rate,
        "channel_ids": list(group.channel_ids),
        "channel_env": group.channel_env,
    }
    for command in group.commands:
        command.path = path + (command.name,)
        if command.contexts is None and effective["contexts"] is not None:
            command.contexts = list(effective["contexts"])
        if command.installs is None and effective["installs"] is not None:
            command.installs = list(effective["installs"])
        if not command.guild_ids and effective["guild_ids"]:
            command.guild_ids = list(effective["guild_ids"])
        if effective["guild_only"]:
            command.guild_only = True
        for permission in effective["permissions"]:
            if permission not in command.permissions:
                command.permissions.append(permission)
        for permission in effective["bot_permissions"]:
            if permission not in command.bot_permissions:
                command.bot_permissions.append(permission)
        if effective["bot_owner_only"]:
            command.bot_owner_only = True
        if not command.channel_ids and effective["channel_ids"]:
            command.channel_ids = list(effective["channel_ids"])
        if not command.channel_env and effective["channel_env"]:
            command.channel_env = effective["channel_env"]
        if (command.cooldown_seconds is None
                and effective["cooldown_seconds"] is not None):
            command.cooldown_seconds = effective["cooldown_seconds"]
            command.cooldown_scope = effective["cooldown_scope"]
            command.cooldown_rate = effective["cooldown_rate"]
    for subgroup in group.groups:
        _resolve_group(subgroup, path + (subgroup.name,), effective)


# 📌 登録時のオプション順
def registration_options(command: ast.Command) -> list[ast.Option]:
    """Discord へ登録する順のオプション一覧を返す。

    宣言順は自由に書けるが、Discord の登録では required を
    任意より前に並べる決まりがあるため、required 優先で
    安定に並べ替える（各グループ内は宣言順のまま）。
    Discord クライアントでの表示順もこの順になる。
    """
    return ([option for option in command.options if option.required]
            + [option for option in command.options
               if not option.required])


# 📌 クールダウン
class CooldownTracker:
    """コマンドごとのクールダウンを数える。

    時刻は呼び出し側が渡す（偽Discordは偽の時計、実接続は単調時計）。
    """
    __slots__ = ('_uses',)

    def __init__(self) -> None:
        self._uses: dict[str, list[float]] = {}

    def check(self, command: ast.Command, *, user_id: str,
              guild_id: str = "", channel_id: str = "",
              now: float) -> float:
        """使える場合は記録して0、待つ場合は残り秒数を返す。"""
        seconds = command.cooldown_seconds
        if not seconds:
            return 0.0
        scope = command.cooldown_scope
        if scope == "guild":
            scope_id = guild_id or f"dm:{user_id}"
        elif scope == "channel":
            scope_id = channel_id or f"dm:{user_id}"
        elif scope == "global":
            scope_id = "global"
        else:
            scope_id = user_id
        key = f"{command.kind}:{command.qualified_name}:{scope}:{scope_id}"
        # 💡 古い記録は先頭から落とす（全走査しない）
        window = self._uses.get(key, [])
        drop = 0
        while drop < len(window) and now - window[drop] >= seconds:
            drop += 1
        if drop:
            del window[:drop]
        if len(window) >= max(1, command.cooldown_rate):
            remaining = seconds - (now - window[0])
            self._uses[key] = window
            return max(remaining, 0.0)
        window.append(now)
        self._uses[key] = window
        return 0.0

    def reset(self) -> None:
        self._uses.clear()


def cooldown_notice(remaining: float) -> str:
    """クールダウン中の案内文。"""
    wait = max(1, math.ceil(remaining))
    if wait >= 3600:
        text = f"約{math.ceil(wait / 3600)}時間"
    elif wait >= 60:
        text = f"約{math.ceil(wait / 60)}分"
    else:
        text = f"あと{wait}秒"
    return f"クールダウン中です。{text}待ってからもう一度試してください。"


# 📌 実行可否（文脈・インストール・サーバー指定）
def context_notice(command: ast.Command, *, context: str,
                   install: str, guild_id: str) -> str | None:
    """この文脈で実行できない場合の案内文。実行できる場合は None。"""
    installs = command.installs if command.installs is not None else ["guild"]
    if install not in installs:
        if install == "user":
            return "このコマンドはユーザーインストールでは使えません。"
        return "このコマンドはサーバーへのインストールでは使えません。"
    if command.guild_ids:
        if context != "guild" or guild_id not in command.guild_ids:
            return "このコマンドはこのサーバーでは使えません。"
        return None
    if command.contexts is not None:
        if context not in command.contexts:
            if context == "guild":
                return "このコマンドはサーバー内では使えません。"
            return "このコマンドはサーバー内だけで使えます。"
    elif command.guild_only and context != "guild":
        return "このコマンドはサーバー内だけで使えます。"
    return None


# 📌 チャンネル制限（only_in_channels / only_in_channel_env）
CHANNEL_NOTICE = "このコマンドは決められたチャンネルでだけ使えます。"


def channel_restriction_ids(
        command: ast.Command, program: ast.Program,
        environ: Any, shared_store: Any = None) -> list[str] | None:
    """実行できるチャンネルID。制限が無ければ None。

    only_in_channel_env の環境変数が設定されていれば、その
    リストで宣言側のIDを上書きする（env override 宣言があれば
    共有store側の上書きも当てる）。環境変数だけを指定して
    未設定の場合は、安全側として空リスト（どこでも使えない）。
    """
    if not command.channel_ids and not command.channel_env:
        return None
    if command.channel_env:
        from .env_config import (
            effective_env_list, env_value, override_env_names,
            parse_env_list)
        raw = env_value(program, command.channel_env, environ)
        if raw is not None and raw.strip():
            ids = parse_env_list(raw)
            bot = program.bot
            if (bot is not None
                    and command.channel_env in override_env_names(program)
                    and shared_store is not None):
                try:
                    state = shared_store.get_env_override(
                        command.channel_env)
                except Exception as exc:
                    # 💡 共有storeが読めないときは上書きなしで続ける
                    logging.getLogger("sabalang.commands").debug(
                        "env override を読めませんでした: %s",
                        type(exc).__name__)
                    state = None
                if state is not None:
                    if state.get("has_set"):
                        ids = parse_env_list(str(state.get("set", "")))
                    ids = effective_env_list(ids, state)
            return [item for item in ids if item.isdigit()]
        if not command.channel_ids:
            return []
    return list(command.channel_ids)


def channel_notice(command: ast.Command, program: ast.Program,
                   environ: Any, channel_id: str,
                   shared_store: Any = None) -> str | None:
    """チャンネル制限で実行できない場合の案内文。"""
    allowed = channel_restriction_ids(
        command, program, environ, shared_store)
    if allowed is None:
        return None
    if str(channel_id or "") in allowed:
        return None
    return CHANNEL_NOTICE


# 📌 同期計画
def sync_plan(program: ast.Program) -> dict[str, Any]:
    """コマンド登録の計画を返す。

    戻り値: {"mode": ..., "global": [名前], "guilds": {ID: [名前]}}
    mode が guilds のときは、全体用コマンドも指定サーバーへ登録する。
    manual のときは起動時に同期しない（計画自体は全体用として返す）。
    """
    resolve_commands(program)
    bot = program.bot
    mode = bot.sync_mode if bot else "global"
    global_names: list[str] = []
    guild_names: dict[str, list[str]] = {}

    def label(command: ast.Command) -> str:
        if command.kind == "context_user":
            return f"user:{command.name}"
        if command.kind == "context_message":
            return f"message:{command.name}"
        return "/" + command.qualified_name

    # 💡 グループは最上位の名前で1件として登録される
    top_level: list[tuple[str, list[str]]] = []
    for command in program.commands:
        top_level.append((label(command), command.guild_ids))
    for group in program.command_groups:
        top_level.append(("/" + group.name, group.guild_ids))
    for command in program.context_menus:
        top_level.append((label(command), command.guild_ids))

    for name, guild_ids in top_level:
        if guild_ids:
            for guild_id in guild_ids:
                guild_names.setdefault(guild_id, []).append(name)
        elif mode == "guilds" and bot and bot.sync_guild_ids:
            for guild_id in bot.sync_guild_ids:
                guild_names.setdefault(guild_id, []).append(name)
        else:
            global_names.append(name)
    return {"mode": mode, "global": global_names, "guilds": guild_names}


def registered_names(program: ast.Program,
                     guild_id: str | None = None) -> list[str]:
    """指定サーバー（省略時は全体）へ登録されるコマンド名の一覧。"""
    plan = sync_plan(program)
    if guild_id is None:
        return list(plan["global"])
    return list(plan["guilds"].get(guild_id, []))


# 📌 プレフィックスコマンドの引数解析
def split_prefix_args(text: str) -> list[str] | None:
    """引用符を尊重して引数を分ける。閉じていない引用符は None。"""
    try:
        return shlex.split(text)
    except ValueError:
        return None


def usage_text(command: ast.Command, prefix: str) -> str:
    """プレフィックスコマンドの使い方の行。"""
    parts = [f"{prefix}{command.name}"]
    for option in command.options:
        shown = f"<{option.name}>"
        if option.choices:
            shown = "<" + "|".join(
                str(choice.value) for choice in option.choices) + ">"
        parts.append(shown if option.required else f"[{shown[1:-1]}]")
    return " ".join(parts)


# 📌 オートコンプリート候補の整形
def normalize_autocomplete(values: Any, option: ast.Option) -> list[dict[str, Any]]:
    """関数の戻り値を候補一覧（name / value）へそろえる。

    文字列・数値のリストか、{name: ..., value: ...} のレコードの
    リストを受け付ける。Discord の上限25件で打ち切る。
    """
    from .errors import SabaError

    if not isinstance(values, list):
        raise SabaError(
            "autocomplete の関数はリストを返してください"
            '（例: return ["apple", "banana"]）。', option.line)
    choices: list[dict[str, Any]] = []
    for item in values[:25]:
        if isinstance(item, dict):
            name = item.get("name")
            value = item.get("value", name)
        else:
            name = item
            value = item
        if option.type_name in {"number", "integer"}:
            if not isinstance(value, (int, float)) or isinstance(
                    value, bool):
                raise SabaError(
                    "autocomplete の候補は数値にしてください。",
                    option.line)
            if option.type_name == "integer":
                if not float(value).is_integer():
                    raise SabaError(
                        "autocomplete の候補は整数にしてください。",
                        option.line)
                value = int(value)
            shown = str(name)
        else:
            if not isinstance(value, str):
                raise SabaError(
                    "autocomplete の候補は文字列にしてください。",
                    option.line)
            shown = str(name)
            if len(value) > 100:
                raise SabaError(
                    "autocomplete の候補は100文字以内にしてください。",
                    option.line)
        if not shown.strip():
            raise SabaError(
                "autocomplete の候補名が空です。", option.line)
        choices.append({"name": shown[:100], "value": value})
    return choices
