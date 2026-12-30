# 📌 中間表現（IR）
"""Java方式の中間表現: .sabaを一度IRへコンパイルし、
Python / Node.js / Go の各実行系が同じIRを読む。

IRはJSONで、形式名と版を持つ。実行系は未知の版を
日本語エラーで拒否する（後方互換は版を上げて管理する）。
命令は文単位、式は木構造で、行番号を保持して
日本語エラーへつなげる。Discord API呼び出しは
reply / log のような高水準命令として表し、
各実行系が discord.py / discord.js / discordgo へ接続する。
"""

from typing import Any

from . import ast_nodes as ast
from .errors import SabaError

IR_FORMAT = "sabalang-ir"
IR_VERSION = 5
# 💡 実行系が読める版（古いIRもそのまま実行できる）
SUPPORTED_IR_VERSIONS = (1, 2, 3, 4, 5)


# 💡 未対応の構文は黙って落とさず、行番号付きで知らせる
def _unsupported(node: Any) -> SabaError:
    line = getattr(node, "line", 1)
    names = {
        "Reply": "未対応のpayload付きreply",
        "Send": "未対応のpayload付きsend",
        "Update": "未対応のpayload付きupdate",
        "Followup": "未対応のpayload付きfollowup",
        "ActionStmt": "Discord操作の文",
        "Call": "メソッド呼び出し",
    }
    label = names.get(type(node).__name__, type(node).__name__)
    return SabaError(
        f"中間表現への変換はまだ対応していません: "
        f"{label}（{line}行目）。"
        f"Python版ではそのまま実行できます。"
        f"IRで使える範囲はIR.mdの「現在の対応範囲」を"
        f"確認してください。", line)


# 💡 操作オプションは式・リテラル・入れ子を保ってIRへ運ぶ
def _option_value(value: Any) -> Any:
    if value is None or isinstance(value, (str, int, float, bool)):
        return {"kind": "literal", "value": value, "line": 1}
    if isinstance(value, (list, tuple)):
        return {"kind": "list", "line": 1,
                "items": [_option_value(v) for v in value]}
    if isinstance(value, dict):
        return {"kind": "record", "line": 1, "items": [
            [str(k), _option_value(v)] for k, v in value.items()]}
    return _expr(value)


def _options(options: dict[str, Any] | None) -> dict[str, Any]:
    return {str(k): _option_value(v)
            for k, v in (options or {}).items()}


def _expr(expr: Any) -> dict[str, Any]:
    if isinstance(expr, (ast.Reply, ast.Send, ast.Update,
                         ast.Followup, ast.EditMessage)):
        # 💡 send等の戻り値（メッセージ）を使う形もIR v5で運ぶ
        return {"kind": "message_effect", "stmt": _stmt(expr),
                "line": expr.line}
    if isinstance(expr, ast.Literal):
        return {"kind": "literal", "value": expr.value,
                "line": expr.line}
    if isinstance(expr, ast.StringTemplate):
        return {"kind": "template", "line": expr.line, "parts": [
            p if isinstance(p, str) else _expr(p)
            for p in expr.parts]}
    if isinstance(expr, ast.Var):
        return {"kind": "var", "name": expr.name, "line": expr.line}
    if isinstance(expr, ast.Property):
        return {"kind": "property", "name": expr.name,
                "target": _expr(expr.target), "line": expr.line}
    if isinstance(expr, ast.Unary):
        return {"kind": "unary", "op": expr.op,
                "operand": _expr(expr.operand), "line": expr.line}
    if isinstance(expr, ast.Binary):
        return {"kind": "binary", "op": expr.op,
                "left": _expr(expr.left),
                "right": _expr(expr.right), "line": expr.line}
    if isinstance(expr, ast.ListLiteral):
        return {"kind": "list", "line": expr.line,
                "items": [_expr(i) for i in expr.items]}
    if isinstance(expr, ast.RecordLiteral):
        return {"kind": "record", "line": expr.line,
                "items": [[k, _expr(v)] for k, v in expr.items]}
    if isinstance(expr, ast.Index):
        return {"kind": "index", "target": _expr(expr.target),
                "index": _expr(expr.index), "line": expr.line}
    if isinstance(expr, ast.Call):
        func = expr.func
        if isinstance(func, ast.Var):
            return {"kind": "call", "name": func.name,
                    "args": [_expr(a) for a in expr.args],
                    "line": expr.line}
        if isinstance(func, ast.Property):
            return {"kind": "method",
                    "target": _expr(func.target),
                    "name": func.name,
                    "args": [_expr(a) for a in expr.args],
                    "line": expr.line}
    raise _unsupported(expr)



# 💡 Embed 1件をIRへ（項目は式のまま保持する）
def _embed(embed: Any) -> dict[str, Any]:
    return {
        "line": embed.line,
        "items": [[key, _expr(value), line]
                  for key, value, line in embed.items],
        "fields": [{
            "name": _expr(f.name), "value": _expr(f.value),
            "inline": f.inline, "line": f.line,
        } for f in embed.fields],
    }


# 💡 ボタン1件をIRへ
def _button(button: Any) -> dict[str, Any]:
    return {
        "id": button.id, "label": _expr(button.label),
        "style": button.style,
        "url": _expr(button.url) if button.url is not None else None,
        "emoji": _expr(button.emoji)
        if button.emoji is not None else None,
        "disabled": button.disabled,
        "persistent": button.persistent,
        "line": button.line,
    }



# 💡 選択肢1件をIRへ
def _select_option(o: Any) -> dict[str, Any]:
    return {
        "value": _expr(o.value), "label": _expr(o.label),
        "description": _expr(o.description)
        if o.description is not None else None,
        "emoji": _expr(o.emoji) if o.emoji is not None else None,
        "default": o.default, "line": o.line,
    }


# 💡 選択メニュー1件をIRへ
def _select(select: Any) -> dict[str, Any]:
    return {
        "id": select.id, "kind": select.kind,
        "placeholder": _expr(select.placeholder)
        if select.placeholder is not None else None,
        "options": [{
            "value": _expr(o.value), "label": _expr(o.label),
            "description": _expr(o.description)
            if o.description is not None else None,
            "emoji": _expr(o.emoji) if o.emoji is not None else None,
            "default": o.default, "line": o.line,
        } for o in select.options],
        "min_values": select.min_values,
        "max_values": select.max_values,
        "disabled": select.disabled,
        "persistent": select.persistent,
        "channel_types": list(select.channel_types),
        "default": _expr(select.default)
        if select.default is not None else None,
        "line": select.line,
    }


# 💡 Components V2レイアウト部品1件をIRへ
def _layout_item(item: Any) -> dict[str, Any]:
    accessory = item.accessory
    if accessory is None:
        accessory_ir = None
    elif isinstance(accessory, ast.ButtonDecl):
        accessory_ir = {"button": _button(accessory)}
    else:
        accessory_ir = {"item": _layout_item(accessory)}
    return {
        "kind": item.kind, "line": item.line,
        "value": _expr(item.value)
        if item.value is not None else None,
        "children": [_layout_item(child)
                     for child in item.children],
        "buttons": [_button(b) for b in item.buttons],
        "selects": [_select(sel) for sel in item.selects],
        "accessory": accessory_ir,
        "options": _options(item.options),
    }


# 💡 Components V2レイアウトをIRへ
def _layout(layout: Any) -> dict[str, Any] | None:
    if layout is None:
        return None
    return {
        "line": layout.line,
        "items": [_layout_item(item) for item in layout.items],
    }


# 💡 投票をIRへ
def _poll(poll: Any) -> dict[str, Any] | None:
    if poll is None:
        return None
    return {
        "question": _expr(poll.question)
        if poll.question is not None else None,
        "answers": [{
            "text": _expr(text),
            "emoji": _expr(emoji) if emoji is not None else None,
            "line": line,
        } for text, emoji, line in poll.answers],
        "duration_hours": _expr(poll.duration_hours)
        if poll.duration_hours is not None else None,
        "multiple": poll.multiple,
        "line": poll.line,
    }

# 💡 reply等のpayloadをIRへ。Embedとボタン以外は黙って落とさない
def _payload(stmt: Any) -> dict[str, Any] | None:
    payload = getattr(stmt, "payload", None)
    options = getattr(stmt, "options", {}) or {}
    if payload is None and not options:
        return None
    # 💡 添付は式として運び、実ファイル読み取りはホスト境界で制限する
    if payload is None:
        # 💡 単文送信の後置修飾（reply_to等）もpayloadとして保持する
        return {
            "line": stmt.line, "content": None, "embeds": [],
            "buttons": [], "timeout": None, "owner_only": False,
            "allow_mentions": list(options.get("allow_mentions", [])),
            "allow_targets": [_expr(t) for t in
                              options.get("allow_targets", [])],
            "selects": [], "poll": None,
            "reference": _expr(options["reference"])
            if options.get("reference") is not None else None,
            "stickers": [_expr(st) for st in
                         options.get("stickers", [])],
            "media_urls": [[kind, _expr(url)] for kind, url in
                           options.get("media_urls", [])],
            "pages": [], "layout": None,
            # 💡 silent は通知なし送信の明示だけを保持する
            "silent": bool(options.get("silent", False)),
            "attachments": [_expr(a) for a in
                            options.get("attachments", [])],
            "clear_attachments": bool(
                options.get("clear_attachments", False)),
        }
    return {
        "line": payload.line,
        "content": _expr(payload.content)
        if payload.content is not None else None,
        "embeds": [_embed(e) for e in payload.embeds],
        "buttons": [_button(b) for b in payload.buttons],
        "timeout": payload.timeout,
        "owner_only": payload.owner_only,
        "allow_mentions": list(payload.allow_mentions),
        "allow_targets": [_expr(t) for t in payload.allow_targets],
        "selects": [_select(sel) for sel in payload.selects],
        "poll": _poll(payload.poll),
        "reference": _expr(payload.reference)
        if payload.reference is not None else None,
        "stickers": [_expr(st) for st in payload.stickers],
        "media_urls": [[kind, _expr(url)]
                       for kind, url in payload.media_urls],
        "pages": [{
            "content": _expr(page.content)
            if page.content is not None else None,
            "embeds": [_embed(e) for e in page.embeds],
            "line": page.line,
        } for page in payload.pages],
        "layout": _layout(payload.layout),
        # 💡 silent は通知なし送信の明示だけを保持する
        "silent": bool(payload.silent),
        "attachments": [_expr(a) for a in payload.attachments],
        "clear_attachments": bool(payload.clear_attachments),
    }

def _stmt(stmt: Any) -> dict[str, Any]:
    if isinstance(stmt, ast.Reply):
        return {"op": "reply", "value": _expr(stmt.value)
                if stmt.value is not None else None,
                "payload": _payload(stmt),
                "ephemeral": stmt.ephemeral, "line": stmt.line}
    if isinstance(stmt, ast.Log):
        return {"op": "log", "value": _expr(stmt.value),
                "level": stmt.level, "line": stmt.line}
    if isinstance(stmt, ast.If):
        return {"op": "if", "condition": _expr(stmt.condition),
                "then": [_stmt(s) for s in stmt.then_body],
                "else": [_stmt(s) for s in stmt.else_body],
                "line": stmt.line}
    if isinstance(stmt, ast.Let):
        return {"op": "let", "name": stmt.name,
                "value": _expr(stmt.value), "line": stmt.line}
    if isinstance(stmt, ast.Assign) and isinstance(
            stmt.target, ast.Var):
        return {"op": "assign", "name": stmt.target.name,
                "assign_op": stmt.op,
                "value": _expr(stmt.value), "line": stmt.line}
    if isinstance(stmt, ast.Stop):
        return {"op": "stop", "line": stmt.line}
    if isinstance(stmt, ast.Return):
        return {"op": "return", "line": stmt.line,
                "value": _expr(stmt.value)
                if stmt.value is not None else None}
    if isinstance(stmt, ast.For):
        return {"op": "for", "name": stmt.name,
                "value_name": stmt.value_name,
                "iterable": _expr(stmt.iterable),
                "body": [_stmt(s) for s in stmt.body],
                "line": stmt.line}
    if isinstance(stmt, ast.While):
        return {"op": "while",
                "condition": _expr(stmt.condition),
                "body": [_stmt(s) for s in stmt.body],
                "line": stmt.line}
    if isinstance(stmt, ast.Assign) and isinstance(
            stmt.target, ast.Property):
        return {"op": "assign_property",
                "target": _expr(stmt.target.target),
                "name": stmt.target.name,
                "assign_op": stmt.op,
                "value": _expr(stmt.value), "line": stmt.line}
    if isinstance(stmt, ast.Reset):
        return {"op": "reset", "target": _expr(stmt.target),
                "line": stmt.line}
    if isinstance(stmt, ast.ShowModal):
        return {"op": "show_modal", "modal": stmt.modal_id,
                "defaults": _expr(stmt.defaults)
                if stmt.defaults is not None else None,
                "line": stmt.line}
    if isinstance(stmt, ast.Send):
        return {"op": "send", "channel": _expr(stmt.channel),
                "value": _expr(stmt.value)
                if stmt.value is not None else None,
                "payload": _payload(stmt), "line": stmt.line}
    if isinstance(stmt, ast.Update):
        return {"op": "update", "value": _expr(stmt.value)
                if stmt.value is not None else None,
                "payload": _payload(stmt), "line": stmt.line}
    if isinstance(stmt, ast.Followup):
        return {"op": "followup", "value": _expr(stmt.value)
                if stmt.value is not None else None,
                "payload": _payload(stmt),
                "ephemeral": stmt.ephemeral, "line": stmt.line}
    if isinstance(stmt, ast.Defer):
        return {"op": "defer", "ephemeral": stmt.ephemeral,
                "thinking": stmt.thinking, "line": stmt.line}
    if isinstance(stmt, ast.DisableComponents):
        return {"op": "disable_components", "line": stmt.line}
    if isinstance(stmt, ast.Break):
        return {"op": "break", "line": stmt.line}
    if isinstance(stmt, ast.Continue):
        return {"op": "continue", "line": stmt.line}
    if isinstance(stmt, ast.Try):
        return {"op": "try",
                "body": [_stmt(s) for s in stmt.body],
                "catch_name": stmt.catch_name,
                "catch_body": [_stmt(s) for s in stmt.catch_body],
                "finally_body": [_stmt(s)
                                 for s in stmt.finally_body],
                "has_catch": stmt.has_catch, "line": stmt.line}
    if isinstance(stmt, ast.Throw):
        return {"op": "throw", "value": _expr(stmt.value),
                "line": stmt.line}
    if isinstance(stmt, ast.Remind):
        return {"op": "remind", "name": stmt.name,
                "args": [_expr(a) for a in stmt.args],
                "delay_seconds": _expr(stmt.delay_seconds)
                if stmt.delay_seconds is not None else None,
                "at_text": _expr(stmt.at_text)
                if stmt.at_text is not None else None,
                "line": stmt.line}
    if isinstance(stmt, ast.Assign) and isinstance(
            stmt.target, ast.Index):
        return {"op": "assign_index",
                "target": _expr(stmt.target.target),
                "index": _expr(stmt.target.index),
                "assign_op": stmt.op,
                "value": _expr(stmt.value), "line": stmt.line}
    if isinstance(stmt, ast.EditMessage):
        return {"op": "edit_message", "target": _expr(stmt.target),
                "value": _expr(stmt.value)
                if stmt.value is not None else None,
                "payload": _payload(stmt), "line": stmt.line}
    if isinstance(stmt, ast.Typing):
        return {"op": "typing",
                "channel": _expr(stmt.channel)
                if stmt.channel is not None else None,
                "line": stmt.line}
    if isinstance(stmt, ast.ActionStmt):
        # 💡 音声操作も action として保持する。実接続は各実行系が
        # 💡 共通の音声サイドカーへ委譲し、安全機構の宣言
        # 💡 （speech・voice_recording等）は bot へ保持済み。
        # 💡 正規形と委譲手順は VOICE_SIDECAR.md が正本
        return {"op": "action", "name": stmt.kind,
                "args": [_expr(a) for a in stmt.args],
                "options": _options(stmt.options),
                "payload": _payload(stmt) if getattr(
                    stmt, "payload", None) is not None else None,
                "line": stmt.line}
    if isinstance(stmt, ast.PurgeMessages):
        return {"op": "action", "name": "purge_messages",
                "args": [_expr(stmt.channel)],
                "options": _options(stmt.options),
                "payload": None, "line": stmt.line}
    if isinstance(stmt, ast.ExprStmt):
        return {"op": "expr", "value": _expr(stmt.value),
                "line": stmt.line}
    raise _unsupported(stmt)


# 💡 オプション1件をIRへ（選択肢と制限も保持する）
def _option(o: Any) -> dict[str, Any]:
    return {
        "name": o.name, "type": o.type_name,
        "description": o.description,
        "required": o.required,
        "default": o.default if o.has_default else None,
        "has_default": o.has_default,
        "minimum": o.minimum, "maximum": o.maximum,
        "min_length": o.min_length, "max_length": o.max_length,
        "choices": [{"name": c.name, "value": c.value}
                    for c in o.choices],
        "autocomplete": o.autocomplete,
        "max_size": o.max_size,
        "extensions": list(o.extensions),
        "name_localizations": dict(o.name_localizations),
        "description_localizations":
            dict(o.description_localizations),
    }


# 💡 コマンド1件をIRへ（サブコマンドは経路付きで平らにする）
def _command(cmd: Any) -> dict[str, Any]:
    return {
        "name": cmd.name,
        "path": list(cmd.path) if cmd.path else [cmd.name],
        "description": cmd.description,
        "line": cmd.line,
        "permissions": list(cmd.permissions),
        "bot_permissions": list(cmd.bot_permissions),
        "bot_owner_only": cmd.bot_owner_only,
        "guild_only": cmd.guild_only,
        "kind": cmd.kind,
        "aliases": list(cmd.aliases),
        "prefix": cmd.prefix,
        "contexts": list(cmd.contexts)
        if cmd.contexts is not None else None,
        "installs": list(cmd.installs)
        if cmd.installs is not None else None,
        "guild_ids": list(cmd.guild_ids),
        "cooldown_seconds": cmd.cooldown_seconds,
        "cooldown_scope": cmd.cooldown_scope,
        "cooldown_rate": cmd.cooldown_rate,
        "name_localizations": dict(cmd.name_localizations),
        "description_localizations":
            dict(cmd.description_localizations),
        "channel_ids": list(cmd.channel_ids),
        "channel_env": cmd.channel_env,
        "options": [_option(o) for o in cmd.options],
        "body": [_stmt(s) for s in cmd.body],
    }


# 💡 コマンドグループの入れ子を登録用メタデータとして保持する
def _group(group: Any) -> dict[str, Any]:
    return {
        "name": group.name,
        "path": list(group.path) if group.path else [group.name],
        "description": group.description,
        "line": group.line,
        "permissions": list(group.permissions),
        "bot_permissions": list(group.bot_permissions),
        "bot_owner_only": group.bot_owner_only,
        "guild_only": group.guild_only,
        # 💡 登録時の表示制御（contexts・installs・guild限定）に使う
        "contexts": list(group.contexts)
        if group.contexts is not None else None,
        "installs": list(group.installs)
        if group.installs is not None else None,
        "guild_ids": list(group.guild_ids),
        "channel_ids": list(group.channel_ids),
        "channel_env": group.channel_env,
        "cooldown_seconds": group.cooldown_seconds,
        "cooldown_scope": group.cooldown_scope,
        "cooldown_rate": group.cooldown_rate,
        "commands": [c.name for c in group.commands],
        "groups": [_group(g) for g in group.groups],
    }


# 📌 プログラム全体をIRへ
def compile_program(program: ast.Program) -> dict[str, Any]:
    """検査済みプログラムを中間表現（dict）へ変換する。"""
    if program.bot is None:
        raise SabaError("bot宣言がありません。", 1)
    commands = []
    for cmd in program.slash_commands():
        if cmd.kind != "slash":
            raise _unsupported(cmd)
        commands.append(_command(cmd))
    return {
        "format": IR_FORMAT,
        "version": IR_VERSION,
        "bot": {"name": program.bot.name,
                "intents": list(program.bot.intents),
                "presence_status": program.bot.presence_status,
                "presence_activity": program.bot.presence_activity,
                "presence_text": program.bot.presence_text,
                "prefix": program.bot.prefix,
                "timezone": program.bot.timezone_name,
                "reminder_restart": program.bot.reminder_restart,
                # 💡 bot_owner_only判定用。値はIDと環境変数名だけで、
                # 💡 環境変数の値そのものはIRへ入れない
                "owner_ids": list(program.bot.owner_ids),
                "owner_env": program.bot.owner_env,
                # 💡 IR v5: 安全機構の宣言を黙って落とさない。
                # 💡 値は許可リストと上限だけで、秘密値自体は含まない
                "sync_mode": program.bot.sync_mode,
                "sync_guild_ids": list(program.bot.sync_guild_ids),
                "presence_url": program.bot.presence_url,
                "voice_recording": program.bot.voice_recording,
                "shard_mode": program.bot.shard_mode,
                "shard_count": program.bot.shard_count,
                "shard_ids": list(program.bot.shard_ids),
                "log_level": program.bot.log_level,
                "log_format": program.bot.log_format,
                "http_allow_hosts": list(
                    program.bot.http_allow_hosts),
                "http_allow_local": list(
                    program.bot.http_allow_local),
                "http_allow_http": program.bot.http_allow_http,
                "http_timeout": program.bot.http_timeout,
                "http_max_bytes": program.bot.http_max_bytes,
                "env_allow": list(program.bot.env_allow),
                "env_override": list(program.bot.env_override),
                "guild_leave": program.bot.guild_leave,
                "speech_max_chars": program.bot.speech_max_chars,
                "speech_on_exceed": program.bot.speech_on_exceed,
                "execution_log": program.bot.execution_log,
                # 💡 外部コマンドの許可リストも黙って落とさない。
                # 💡 実行は各実行系がシェルなし・上限付きで行い、
                # 💡 dry-run / テストでは実行しない
                "external_commands": [{
                    "name": decl.name, "command": decl.command,
                    "timeout_seconds": decl.timeout_seconds,
                    "max_output_bytes": decl.max_output_bytes,
                    "max_input_bytes": decl.max_input_bytes,
                    "line": decl.line,
                } for decl in program.bot.external_commands]},
        "handlers": [{
            "event": h.event, "target_id": h.target_id,
            "line": h.line,
            "permissions": list(h.permissions),
            "bot_permissions": list(h.bot_permissions),
            "bot_owner_only": h.bot_owner_only,
            "guild_only": h.guild_only,
            "body": [_stmt(s) for s in h.body],
        } for h in program.handlers],
        "commands": commands,
        "command_groups": [_group(g)
                           for g in program.command_groups],
        "stores": [{
            "scope": st.scope, "shared": st.shared,
            "line": st.line,
            "fields": [{
                "name": f.name, "type": f.type_name,
                "default": f.default if f.has_default else None,
                "has_default": f.has_default,
                "shared": st.is_shared(f),
            } for f in st.fields],
        } for st in program.stores],
        "schedules": [{
            "name": sc.name, "kind": sc.kind,
            "time": sc.time_text,
            "timezone": sc.timezone_name,
            "interval_seconds": sc.interval_seconds,
            "per_guild": sc.per_guild, "line": sc.line,
            "permissions": list(sc.permissions),
            "bot_permissions": list(sc.bot_permissions),
            "bot_owner_only": sc.bot_owner_only,
            "body": [_stmt(s) for s in sc.body],
        } for sc in program.schedules],
        "modals": [{
            "id": m.id, "title": m.title, "line": m.line,
            "fields": [{
                "name": f.name, "label": f.label,
                "style": f.style, "required": f.required,
                "placeholder": f.placeholder,
                "default": f.default,
                "min_length": f.min_length,
                "max_length": f.max_length,
                "kind": f.kind,
                "description": f.description,
                "options": [_select_option(o) for o in f.options],
                "min_values": f.min_values,
                "max_values": f.max_values,
                "channel_types": list(f.channel_types),
                "default_expr": _expr(f.default_expr)
                if f.default_expr is not None else None,
                "max_size": f.max_size,
                "extensions": list(f.extensions),
            } for f in m.fields],
        } for m in program.modals],
        "context_menus": [_command(c)
                          for c in program.context_menus],
        "prefix_commands": [_command(c)
                            for c in program.prefix_commands],
        "reminders": [{
            "name": r.name,
            "params": [p[0] for p in r.params],
            "param_types": [p[1] for p in r.params],
            "line": r.line,
            "permissions": list(r.permissions),
            "bot_permissions": list(r.bot_permissions),
            "bot_owner_only": r.bot_owner_only,
            "guild_only": r.guild_only,
            "body": [_stmt(s) for s in r.body],
        } for r in program.reminders],
        "histories": [{
            "name": h.name, "limit": h.limit,
            "shared": h.shared, "line": h.line,
        } for h in program.histories],
        "functions": [{
            "name": f.name,
            "params": [p[0] for p in f.params],
            "param_types": [p[1] for p in f.params],
            "permissions": list(f.permissions),
            "bot_permissions": list(f.bot_permissions),
            "bot_owner_only": f.bot_owner_only,
            "guild_only": f.guild_only,
            "line": f.line,
            "body": [_stmt(s) for s in f.body],
        } for f in program.functions],
    }
