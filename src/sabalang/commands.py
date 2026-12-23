# 📌 コマンド共通処理
"""コマンド宣言の継承解決、クールダウン、同期計画、引数解析。"""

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
        "cooldown_seconds": group.cooldown_seconds,
        "cooldown_scope": group.cooldown_scope,
        "cooldown_rate": group.cooldown_rate,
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
        if (command.cooldown_seconds is None
                and effective["cooldown_seconds"] is not None):
            command.cooldown_seconds = effective["cooldown_seconds"]
            command.cooldown_scope = effective["cooldown_scope"]
            command.cooldown_rate = effective["cooldown_rate"]
    for subgroup in group.groups:
        _resolve_group(subgroup, path + (subgroup.name,), effective)


# 📌 クールダウン
class CooldownTracker:
    """コマンドごとのクールダウンを数える。

    時刻は呼び出し側が渡す（偽Discordは偽の時計、実接続は単調時計）。
    """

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
        window = [t for t in self._uses.get(key, [])
                  if now - t < seconds]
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
        if option.type_name == "number":
            if not isinstance(value, (int, float)) or isinstance(
                    value, bool):
                raise SabaError(
                    "autocomplete の候補は数値にしてください。",
                    option.line)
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
