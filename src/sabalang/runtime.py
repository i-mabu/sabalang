# 📌 実行部
"""構文木の評価。Discord への送信はアダプタへ委ねる。"""

import inspect
import re
from dataclasses import dataclass, field
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .store import MemoryStore, StoreScopeView

# 📌 メンション無効化
_ROLE_MENTION = re.compile(r"<@&(\d+)>")

# 📌 音声操作
VOICE_ACTIONS = {
    "join_voice", "leave_voice", "play", "speak",
    "pause_playback", "resume_playback", "stop_playback",
}
AUDIO_EXTENSIONS = {".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac",
                    ".webm"}
VOICE_QUEUE_LIMIT = 20
SPEECH_LIMIT = 200

_MENTION_MARKUP = re.compile(r"<@[!&]?\d+>|<#\d+>")
_URL_TEXT = re.compile(r"https?://\S+")
_CUSTOM_EMOJI = re.compile(r"<a?:([A-Za-z0-9_]+):\d+>")


def clean_speech_text(text: str) -> str:
    """読み上げ用に文章を整える。メンションやURLはそのまま読まない。"""
    text = _CUSTOM_EMOJI.sub(r"\1", text)
    text = _MENTION_MARKUP.sub("メンション", text)
    text = _URL_TEXT.sub("リンク", text)
    text = text.replace("@everyone", "全員").replace("@here", "ここにいる人")
    text = " ".join(text.split())
    if len(text) > SPEECH_LIMIT:
        text = text[:SPEECH_LIMIT] + "、以下省略"
    return text


def sanitize_mentions(text: str) -> str:
    """@everyone / @here / ロールメンションを既定で無効化する。"""
    text = text.replace("@everyone", "@\u200beveryone")
    text = text.replace("@here", "@\u200bhere")
    return _ROLE_MENTION.sub("<@\u200b&\\1>", text)


def to_text(value: Any) -> str:
    """値を表示用文字列へ変換する。"""
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return ""
    if isinstance(value, float) and value.is_integer():
        return str(int(value))
    mention = getattr(value, "mention", None)
    if isinstance(mention, str) and mention:
        return mention
    name = getattr(value, "name", None)
    if isinstance(name, str) and name:
        return name
    return str(value)


@dataclass
class Action:
    """送信・返信・ログの記録。"""

    kind: str  # 💡 reply / send / log / update / modal / notice / disable
    text: str = ""
    ephemeral: bool = False
    channel: Any = None
    embeds: list[dict[str, Any]] = field(default_factory=list)
    components: list[dict[str, Any]] = field(default_factory=list)
    modal: dict[str, Any] | None = None
    payload: dict[str, Any] | None = None
    target: Any = None
    reason: str = ""
    details: dict[str, Any] = field(default_factory=dict)


@dataclass
class ExecutionResult:
    actions: list[Action] = field(default_factory=list)
    stopped: bool = False

    @property
    def replies(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "reply"]

    @property
    def sends(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "send"]

    @property
    def logs(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "log"]

    @property
    def updates(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "update"]

    @property
    def notices(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "notice"]

    @property
    def embeds(self) -> list[dict[str, Any]]:
        return [e for a in self.actions for e in a.embeds]

    @property
    def components(self) -> list[dict[str, Any]]:
        return [c for a in self.actions for c in a.components]

    @property
    def modals(self) -> list[dict[str, Any]]:
        return [a.modal for a in self.actions if a.modal is not None]

    @property
    def store_writes(self) -> list[Action]:
        return [a for a in self.actions
                if a.kind in {"store_set", "store_reset"}]

    @property
    def voice_actions(self) -> list[Action]:
        return [a for a in self.actions if a.kind in VOICE_ACTIONS]

    @property
    def moderations(self) -> list[Action]:
        kinds = {
            "kick", "ban", "unban", "timeout", "remove_timeout",
            "add_role", "remove_role", "delete_role", "delete_channel",
            "rename_channel", "set_topic", "pin", "unpin",
            "delete_message", "add_reaction", "remove_reaction",
            "clear_reactions", "create_role", "create_channel",
        }
        return [a for a in self.actions if a.kind in kinds]


class VoiceView:
    """サーバーの音声状態。アダプタの voice_status へ委ねる。"""

    def __init__(self, adapter: Any, guild: Any) -> None:
        self._adapter = adapter
        self._guild = guild

    def _status(self) -> dict[str, Any]:
        func = getattr(self._adapter, "voice_status", None)
        if func is None:
            return {}
        try:
            status = func(self._guild)
        except Exception:
            return {}
        return status if isinstance(status, dict) else {}

    @property
    def connected(self) -> bool:
        return bool(self._status().get("connected"))

    @property
    def playing(self) -> bool:
        return bool(self._status().get("playing"))

    @property
    def paused(self) -> bool:
        return bool(self._status().get("paused"))

    @property
    def channel(self) -> Any:
        return self._status().get("channel")

    @property
    def queue_count(self) -> int:
        return int(self._status().get("queue_count", 0) or 0)

    @property
    def current(self) -> str:
        return str(self._status().get("current", "") or "")


class _StopSignal(Exception):
    """stop 文による正常終了。"""


class Runtime:
    """1イベント分の実行を担当する。

    アダプタは reply / send / log メソッドを持ち、同期・非同期の
    どちらでもよい。非同期の場合は await する。
    """

    def __init__(
        self,
        program: ast.Program,
        adapter: Any,
        context: dict[str, Any],
        context_kind: str,
        store: Any = None,
    ) -> None:
        self.program = program
        self.adapter = adapter
        self.env: dict[str, Any] = dict(context)
        self.context_kind = context_kind
        self.result = ExecutionResult()
        self.store = store if store is not None else MemoryStore()
        if "guild" in context:
            self.env["voice"] = VoiceView(adapter, context.get("guild"))
        self._inject_stores(context)

    # 📌 store の注入
    def _inject_stores(self, context: dict[str, Any]) -> None:
        decls = {decl.scope: decl for decl in self.program.stores}
        if not decls:
            return
        guild = context.get("guild")
        guild_id = str(getattr(guild, "id", "") or "")
        if "global" in decls:
            self.env["global_store"] = StoreScopeView(
                self.store, decls["global"], "global")
        if "guild" in decls and "guild" in context:
            if guild_id:
                self.env["guild_store"] = StoreScopeView(
                    self.store, decls["guild"], guild_id)
            else:
                self.env["guild_store"] = StoreScopeView(
                    self.store, decls["guild"], "",
                    unavailable="guild_store はサーバー内だけで使えます。")
        if "member" in decls and (
                "author" in context or "member" in context):
            # 💡 実行している人を対象にする（参加イベントでは参加者）
            person = context.get("author") or context.get("member")
            person_id = str(getattr(person, "id", "") or "")
            if person_id:
                scope_id = (f"{guild_id}:{person_id}" if guild_id
                            else f"dm:{person_id}")
                self.env["member_store"] = StoreScopeView(
                    self.store, decls["member"], scope_id)
            else:
                self.env["member_store"] = StoreScopeView(
                    self.store, decls["member"], "",
                    unavailable="member_store の対象がありません。")

    def _store_view_for(self, scope: str, target: Any,
                        line: int) -> StoreScopeView:
        decl = next((d for d in self.program.stores if d.scope == scope),
                    None)
        if decl is None:
            raise self.error(
                f"store {scope} の宣言が必要です。", line)
        if target is None:
            raise self.error("store の対象がありません。", line)
        target_id = str(getattr(target, "id", "") or "")
        if not target_id:
            raise self.error("store の対象がありません。", line)
        if scope == "member":
            guild = self.env.get("guild")
            guild_id = str(getattr(guild, "id", "") or "")
            scope_id = (f"{guild_id}:{target_id}" if guild_id
                        else f"dm:{target_id}")
        else:
            scope_id = target_id
        return StoreScopeView(self.store, decl, scope_id)

    def error(self, message: str, line: int) -> SabaError:
        return SabaError(message, line, self.program.filename)

    async def run_body(self, body: list[Any]) -> ExecutionResult:
        try:
            for stmt in body:
                await self.exec_statement(stmt)
        except _StopSignal:
            self.result.stopped = True
        return self.result

    # 📌 文の実行
    async def exec_statement(self, stmt: Any) -> None:
        if isinstance(stmt, ast.Let):
            self.env[stmt.name] = await self.eval_expr(stmt.value)
        elif isinstance(stmt, ast.Assign):
            await self._exec_assign(stmt)
        elif isinstance(stmt, ast.Reset):
            view = await self.eval_expr(stmt.target.target)
            if not isinstance(view, StoreScopeView):
                raise self.error(
                    "reset できるのは store の項目だけです。", stmt.line)
            value = view.reset_field(
                stmt.target.name, stmt.line, self.program.filename)
            self.result.actions.append(Action(
                kind="store_reset",
                text=f"{view.scope}_store.{stmt.target.name}",
                details={"scope": view.scope,
                         "scope_id": view.scope_id,
                         "field": stmt.target.name, "value": value}))
        elif isinstance(stmt, ast.If):
            condition = await self.eval_expr(stmt.condition)
            if not isinstance(condition, bool):
                raise self.error("if の条件は真偽値にしてください。", stmt.line)
            body = stmt.then_body if condition else stmt.else_body
            for inner in body:
                await self.exec_statement(inner)
        elif isinstance(stmt, ast.Reply):
            payload = await self._payload(stmt.payload, stmt.value, stmt.line)
            action = self._action("reply", payload, ephemeral=stmt.ephemeral)
            self.result.actions.append(action)
            await self._call_adapter("reply", payload, stmt.ephemeral)
        elif isinstance(stmt, ast.Send):
            channel = await self.eval_expr(stmt.channel)
            payload = await self._payload(stmt.payload, stmt.value, stmt.line)
            action = self._action("send", payload, channel=channel)
            self.result.actions.append(action)
            await self._call_adapter("send", channel, payload)
        elif isinstance(stmt, ast.Update):
            payload = await self._payload(stmt.payload, stmt.value, stmt.line)
            action = self._action("update", payload)
            self.result.actions.append(action)
            await self._call_adapter("update", payload)
        elif isinstance(stmt, ast.ShowModal):
            modal = self._modal_payload(stmt.modal_id, stmt.line)
            self.result.actions.append(Action(kind="modal", modal=modal))
            await self._call_adapter("show_modal", modal)
        elif isinstance(stmt, ast.DisableComponents):
            self.result.actions.append(Action(kind="disable"))
            await self._call_adapter("disable_components")
        elif isinstance(stmt, ast.ActionStmt):
            await self._exec_action(stmt)
        elif isinstance(stmt, ast.Log):
            text = to_text(await self.eval_expr(stmt.value))
            self.result.actions.append(Action(kind="log", text=text))
            await self._call_adapter("log", text)
        elif isinstance(stmt, ast.Stop):
            raise _StopSignal()
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    # 📌 画面部品の評価
    def _action(self, kind: str, payload: dict[str, Any], **kwargs: Any) -> Action:
        return Action(kind=kind, text=payload.get("content", ""),
                      embeds=payload.get("embeds", []),
                      components=payload.get("components", []),
                      payload=payload, **kwargs)

    async def _payload(self, decl: Any, value: Any, line: int) -> dict[str, Any]:
        if decl is None:
            text = sanitize_mentions(to_text(await self.eval_expr(value)))
            self._check_length(text, 2000, "本文", line)
            return {"content": text, "embeds": [], "components": [],
                    "timeout": None, "owner_only": False, "pages": []}
        pages = [await self._page(page) for page in decl.pages]
        if pages:
            content = pages[0]["content"]
            embeds = pages[0]["embeds"]
            components = self._page_components(0, len(pages))
        else:
            content = ""
            if decl.content is not None:
                content = sanitize_mentions(
                    to_text(await self.eval_expr(decl.content)))
            embeds = [await self._embed(e) for e in decl.embeds]
            components = [await self._button(b) for b in decl.buttons]
            components.extend([await self._select(sel) for sel in decl.selects])
        self._check_length(content, 2000, "本文", line)
        return {"content": content, "embeds": embeds,
                "components": components, "timeout": decl.timeout,
                "owner_only": decl.owner_only, "pages": pages,
                "page_index": 0}

    async def _page(self, page: Any) -> dict[str, Any]:
        content = ""
        if page.content is not None:
            content = sanitize_mentions(to_text(await self.eval_expr(page.content)))
        self._check_length(content, 2000, "本文", page.line)
        return {"content": content,
                "embeds": [await self._embed(e) for e in page.embeds]}

    @staticmethod
    def _page_components(index: int, total: int) -> list[dict[str, Any]]:
        return [
            {"kind": "button", "id": "page_prev", "label": "前へ",
             "style": "secondary", "disabled": index <= 0,
             "persistent": False, "url": None, "emoji": None},
            {"kind": "button", "id": "page_info",
             "label": f"{index + 1} / {total}", "style": "secondary",
             "disabled": True, "persistent": False, "url": None,
             "emoji": None},
            {"kind": "button", "id": "page_next", "label": "次へ",
             "style": "secondary", "disabled": index >= total - 1,
             "persistent": False, "url": None, "emoji": None},
        ]

    async def _embed(self, decl: Any) -> dict[str, Any]:
        embed: dict[str, Any] = {"fields": []}
        limits = {"title": 256, "description": 4096, "footer": 2048,
                  "author": 256}
        for key, expr, line in decl.items:
            text = sanitize_mentions(to_text(await self.eval_expr(expr)))
            if key in limits:
                self._check_length(text, limits[key], key, line)
            if key == "color":
                if not re.fullmatch(r"#[0-9A-Fa-f]{6}", text):
                    raise self.error(
                        "color は #RRGGBB の形で書いてください。", line)
                embed[key] = int(text[1:], 16)
            else:
                embed[key] = text
        for field_decl in decl.fields:
            name = sanitize_mentions(to_text(await self.eval_expr(field_decl.name)))
            value = sanitize_mentions(to_text(await self.eval_expr(field_decl.value)))
            self._check_length(name, 256, "field 名", field_decl.line)
            self._check_length(value, 1024, "field の値", field_decl.line)
            embed["fields"].append({"name": name, "value": value,
                                    "inline": field_decl.inline})
        total = sum(len(str(v)) for k, v in embed.items() if k != "fields")
        total += sum(len(f["name"]) + len(f["value"]) for f in embed["fields"])
        if total > 6000:
            raise self.error("embed の合計は6000文字以内です。", decl.line)
        return embed

    async def _button(self, decl: Any) -> dict[str, Any]:
        label = sanitize_mentions(to_text(await self.eval_expr(decl.label)))
        self._check_length(label, 80, "button のラベル", decl.line)
        return {"kind": "button", "id": decl.id, "label": label,
                "style": decl.style,
                "url": to_text(await self.eval_expr(decl.url)) if decl.url else None,
                "emoji": to_text(await self.eval_expr(decl.emoji)) if decl.emoji else None,
                "disabled": decl.disabled, "persistent": decl.persistent}

    async def _select(self, decl: Any) -> dict[str, Any]:
        placeholder = sanitize_mentions(
            to_text(await self.eval_expr(decl.placeholder)))
        self._check_length(placeholder, 150, "placeholder", decl.line)
        options = []
        for option in decl.options:
            value = to_text(await self.eval_expr(option.value))
            label = sanitize_mentions(to_text(await self.eval_expr(option.label)))
            self._check_length(value, 100, "option の値", option.line)
            self._check_length(label, 100, "option のラベル", option.line)
            description = None
            if option.description is not None:
                description = sanitize_mentions(
                    to_text(await self.eval_expr(option.description)))
                self._check_length(description, 100, "option の説明",
                                   option.line)
            options.append({
                "value": value, "label": label,
                "description": description,
                "emoji": to_text(await self.eval_expr(option.emoji))
                if option.emoji else None})
        return {"kind": "select", "id": decl.id,
                "placeholder": placeholder, "options": options,
                "min_values": decl.min_values,
                "max_values": decl.max_values,
                "disabled": decl.disabled, "persistent": decl.persistent}

    def _modal_payload(self, modal_id: str, line: int) -> dict[str, Any]:
        modal = next((m for m in self.program.modals if m.id == modal_id), None)
        if modal is None:
            raise self.error(f"モーダル {modal_id} がありません。", line)
        return {"id": modal.id, "title": modal.title, "fields": [
            {"name": f.name, "label": f.label, "style": f.style,
             "required": f.required, "placeholder": f.placeholder,
             "default": f.default, "min_length": f.min_length,
             "max_length": f.max_length} for f in modal.fields]}

    def _check_length(self, text: str, limit: int, what: str, line: int) -> None:
        if len(text) > limit:
            raise self.error(f"{what}は{limit}文字以内にしてください。", line)


    # 📌 代入の実行
    async def _exec_assign(self, stmt: Any) -> None:
        value = await self.eval_expr(stmt.value)
        if isinstance(stmt.target, ast.Var):
            name = stmt.target.name
            if stmt.op == "=":
                self.env[name] = value
                return
            current = self.env.get(name)
            self.env[name] = self._augmented(
                current, value, stmt.op, stmt.line)
            return
        if isinstance(stmt.target, ast.Property):
            view = await self.eval_expr(stmt.target.target)
            if not isinstance(view, StoreScopeView):
                raise self.error(
                    "代入できるのは変数と store の項目だけです。",
                    stmt.line)
            if stmt.op != "=":
                current = view.get_field(
                    stmt.target.name, stmt.line, self.program.filename)
                value = self._augmented(
                    current, value, stmt.op, stmt.line)
            saved = view.set_field(
                stmt.target.name, value, stmt.line,
                self.program.filename)
            self.result.actions.append(Action(
                kind="store_set",
                text=f"{view.scope}_store.{stmt.target.name}",
                details={"scope": view.scope,
                         "scope_id": view.scope_id,
                         "field": stmt.target.name, "value": saved}))
            return
        raise self.error(
            "代入できるのは変数と store の項目だけです。", stmt.line)

    def _augmented(self, current: Any, value: Any, op: str,
                   line: int) -> Any:
        if op == "+=":
            if isinstance(current, str):
                return current + to_text(value)
            if self._is_number(current) and self._is_number(value):
                return current + value
            raise self.error(
                "+= の両側は数値か文字列にしてください。", line)
        if self._is_number(current) and self._is_number(value):
            return current - value
        raise self.error("-= の両側は数値にしてください。", line)

    # 📌 サーバー管理操作の実行
    async def _exec_action(self, stmt: Any) -> None:
        if stmt.kind in VOICE_ACTIONS:
            await self._exec_voice_action(stmt)
            return
        args = [await self.eval_expr(arg) for arg in stmt.args]
        options: dict[str, Any] = {}
        for key, expr in stmt.options.items():
            value = await self.eval_expr(expr)
            if key == "reason":
                value = sanitize_mentions(to_text(value))
                self._check_length(value, 512, "reason", stmt.line)
            options[key] = value
        if stmt.kind == "timeout":
            minutes = None
            for key, factor in (("minutes", 1), ("hours", 60),
                                ("days", 1440)):
                if key in options:
                    minutes = float(options.pop(key)) * factor
            if minutes is None or not 1 <= minutes <= 40320:
                raise self.error(
                    "timeout は1分〜28日にしてください。", stmt.line)
            options["duration_minutes"] = minutes
        if stmt.kind == "ban" and "delete_days" in options:
            days = options["delete_days"]
            if not float(days).is_integer() or not 0 <= days <= 7:
                raise self.error(
                    "delete_days は0〜7の整数にしてください。", stmt.line)
            options["delete_days"] = int(days)
        target = args[0] if args else None
        if target is None:
            raise self.error(
                f"{stmt.kind} の対象がありません。", stmt.line)
        payload = None
        if stmt.kind == "send_dm":
            if stmt.payload is not None:
                payload = await self._payload(stmt.payload, None, stmt.line)
            else:
                payload = await self._payload(None, stmt.args[1], stmt.line)
            action = self._action("send_dm", payload, channel=target)
            action.target = target
            self.result.actions.append(action)
            await self._call_adapter("send_dm", target, payload,
                                     line=stmt.line)
            return
        text = ""
        if stmt.kind in {"rename_channel", "set_topic",
                         "add_reaction", "remove_reaction"}:
            text = sanitize_mentions(to_text(args[1]))
            limit = 100 if stmt.kind == "rename_channel" else 1024
            if stmt.kind == "set_topic":
                self._check_length(text, limit, "topic", stmt.line)
        action = Action(
            kind=stmt.kind, text=text, target=target,
            reason=str(options.get("reason", "")),
            details={**options, "args": args[1:]})
        self.result.actions.append(action)
        await self._call_adapter(stmt.kind, *args, options, line=stmt.line)

    # 📌 音声操作の実行
    async def _exec_voice_action(self, stmt: Any) -> None:
        args = [await self.eval_expr(arg) for arg in stmt.args]
        options: dict[str, Any] = {}
        for key, expr in stmt.options.items():
            options[key] = await self.eval_expr(expr)
        guild = self.env.get("guild")
        if guild is None or not str(getattr(guild, "id", "") or ""):
            raise self.error(
                f"{stmt.kind} はサーバー内だけで使えます。", stmt.line)
        view = VoiceView(self.adapter, guild)
        text = ""
        target: Any = guild
        if stmt.kind == "join_voice":
            channel = args[0] if args else None
            if channel is None:
                raise self.error(
                    "参加先のボイスチャンネルがありません。"
                    "先にVCへ入ってから実行してください。", stmt.line)
            channel_type = str(getattr(channel, "type", "") or "")
            is_voice = bool(getattr(channel, "voice", False)) or (
                channel_type in {"voice", "stage_voice"})
            if not is_voice:
                raise self.error(
                    "join_voice にはボイスチャンネルが必要です。"
                    "member.voice_channel や voice_channel 型の"
                    "オプションを使ってください。", stmt.line)
            target = channel
            text = str(getattr(channel, "name", "") or "")
            self.result.actions.append(Action(
                kind=stmt.kind, text=text, target=target,
                details={**options, "guild": guild}))
            await self._call_adapter(
                "join_voice", channel, guild, options, line=stmt.line)
            return
        if stmt.kind in {"play", "speak"}:
            if not view.connected:
                raise self.error(
                    "まだVCに参加していません。"
                    "先に join_voice で参加してください。", stmt.line)
            if view.queue_count >= VOICE_QUEUE_LIMIT:
                raise self.error(
                    f"再生キューがいっぱいです"
                    f"（{VOICE_QUEUE_LIMIT}件まで）。"
                    "stop_playback で止めるか、終わるまで"
                    "待ってください。", stmt.line)
            volume = options.get("volume", 1)
            if not self._is_number(volume) or not 0 <= volume <= 2:
                raise self.error(
                    "volume は0〜2にしてください。", stmt.line)
            options["volume"] = float(volume)
            if stmt.kind == "play":
                text = to_text(args[0]).strip()
                self._check_audio_path(text, stmt.line)
                options["loop"] = bool(options.get("loop", False))
            else:
                text = sanitize_mentions(
                    clean_speech_text(to_text(args[0])))
                if not text:
                    raise self.error(
                        "speak の文章が空です。", stmt.line)
                rate = options.get("rate", 1)
                if not self._is_number(rate) or not 0.5 <= rate <= 2:
                    raise self.error(
                        "rate は0.5〜2にしてください。", stmt.line)
                options["rate"] = float(rate)
                speaker = options.get("speaker")
                if speaker is not None:
                    if (not self._is_number(speaker)
                            or not float(speaker).is_integer()
                            or not 0 <= speaker <= 10000):
                        raise self.error(
                            "speaker は0〜10000の整数にしてください。",
                            stmt.line)
                    options["speaker"] = int(speaker)
            self.result.actions.append(Action(
                kind=stmt.kind, text=text, target=target,
                details={**options, "guild": guild}))
            await self._call_adapter(
                stmt.kind, guild, text, options, line=stmt.line)
            return
        # 💡 leave_voice / pause_playback / resume_playback / stop_playback
        self.result.actions.append(Action(
            kind=stmt.kind, text=text, target=target,
            details={**options, "guild": guild}))
        await self._call_adapter(stmt.kind, guild, options, line=stmt.line)

    def _check_audio_path(self, text: str, line: int) -> None:
        # 💡 安全側として、Botフォルダ内の相対パスだけを許可する
        if "://" in text or text.startswith(("http:", "https:")):
            raise self.error(
                "play ではURLを再生できません。Botフォルダへ置いた"
                "音声ファイルの相対パスを指定してください。", line)
        if (not text or text.startswith(("/", "~"))
                or ".." in text.replace("\\", "/").split("/")):
            raise self.error(
                "play のパスはBotフォルダ内の相対パスにしてください"
                "（例: audio/chime.mp3）。", line)
        suffix = "." + text.rsplit(".", 1)[-1].lower() if "." in text else ""
        if suffix not in AUDIO_EXTENSIONS:
            raise self.error(
                "play できるのは mp3、wav、ogg、opus、m4a、flac、"
                "webm ファイルです。", line)

    async def _call_adapter(self, method: str, *args: Any,
                            line: int | None = None) -> Any:
        func = getattr(self.adapter, method, None)
        if func is None:
            return None
        try:
            outcome = func(*args)
            if inspect.isawaitable(outcome):
                outcome = await outcome
        except SabaError:
            raise
        except Exception as exc:
            # 💡 権限不足などを日本語エラーへそろえる
            name = type(exc).__name__
            if name in {"Forbidden", "MissingPermissions"}:
                raise self.error(
                    "権限が足りないため操作できませんでした。"
                    "Botの権限とロール順位を確認してください。",
                    line or 1) from exc
            if name in {"NotFound", "Unknown"}:
                raise self.error(
                    "対象が見つかりませんでした。削除済みの"
                    "可能性があります。", line or 1) from exc
            raise self.error(
                f"Discord側でエラーが発生しました（{name}）。",
                line or 1) from exc
        return outcome

    # 📌 式の評価
    async def eval_expr(self, expr: Any) -> Any:
        if isinstance(expr, ast.Literal):
            return expr.value
        if isinstance(expr, ast.StringTemplate):
            chunks: list[str] = []
            for part in expr.parts:
                if isinstance(part, str):
                    chunks.append(part)
                else:
                    chunks.append(to_text(await self.eval_expr(part)))
            return "".join(chunks)
        if isinstance(expr, ast.Var):
            if expr.name not in self.env:
                raise self.error(f"変数 {expr.name} がありません。", expr.line)
            return self.env[expr.name]
        if isinstance(expr, ast.Property):
            target = await self.eval_expr(expr.target)
            return self._get_property(target, expr.name, expr.line)
        if isinstance(expr, ast.Unary):
            value = await self.eval_expr(expr.operand)
            if expr.op == "exists":
                return value is not None
            if expr.op == "not":
                if not isinstance(value, bool):
                    raise self.error(
                        "not の後ろは真偽値にしてください。", expr.line
                    )
                return not value
            if not self._is_number(value):
                raise self.error("- の後ろは数値にしてください。", expr.line)
            return -value
        if isinstance(expr, ast.Call):
            return await self._eval_call(expr)
        if isinstance(expr, ast.Binary):
            return await self._eval_binary(expr)
        raise self.error("知らない式です。", getattr(expr, "line", 1))

    # 📌 組み込み呼び出しの評価
    async def _eval_call(self, expr: Any) -> Any:
        args = [await self.eval_expr(arg) for arg in expr.args]
        if isinstance(expr.func, ast.Var):
            name = expr.func.name
            if name in {"member_store_for", "guild_store_for"}:
                scope = "member" if name == "member_store_for" else "guild"
                return self._store_view_for(scope, args[0], expr.line)
            if name in {"find_channel", "find_role"}:
                guild, wanted = args
                return await self._find_in_guild(
                    guild, "channels" if name == "find_channel" else "roles",
                    to_text(wanted), expr.line)
            if name in {"create_role", "create_channel"}:
                guild = self.env.get("guild")
                if guild is None:
                    raise self.error(
                        f"{name} はサーバー内だけで使えます。", expr.line)
                label = to_text(args[0]).strip()
                if not label:
                    raise self.error(
                        f"{name} の名前が空です。", expr.line)
                extra = to_text(args[1]) if len(args) > 1 else (
                    "" if name == "create_role" else "text")
                created = await self._call_adapter(
                    name, guild, label, extra, line=expr.line)
                self.result.actions.append(Action(
                    kind=name, text=label, target=created,
                    details={"guild": guild, "extra": extra}))
                return created
            raise self.error(f"{name} は呼び出せません。", expr.line)
        if isinstance(expr.func, ast.Property):
            target = await self.eval_expr(expr.func.target)
            method = expr.func.name
            if method in {"channel", "role", "member"}:
                attr = {"channel": "channels", "role": "roles",
                        "member": "members"}[method]
                return await self._find_in_guild(
                    target, attr, to_text(args[0]), expr.line,
                    by_id=(method == "member"))
            if method == "has_role":
                roles = getattr(target, "roles", None)
                if roles is None:
                    raw = getattr(target, "raw", target)
                    roles = getattr(raw, "roles", [])
                wanted = args[0]
                wanted_id = str(getattr(wanted, "id", wanted))
                return any(str(getattr(role, "id", role)) == wanted_id
                           for role in roles)
            raise self.error(
                f"メソッド {method} はありません。", expr.line)
        raise self.error("この形の呼び出しは使えません。", expr.line)

    async def _find_in_guild(self, guild: Any, attr: str, wanted: str,
                             line: int, by_id: bool = False) -> Any:
        if guild is None:
            return None
        finder = getattr(self.adapter, f"find_{attr[:-1]}", None)
        if finder is not None:
            outcome = finder(guild, wanted)
            if inspect.isawaitable(outcome):
                outcome = await outcome
            return outcome
        items = getattr(guild, attr, None)
        if items is None:
            raw = getattr(guild, "raw", guild)
            items = getattr(raw, attr, [])
        for item in items:
            if by_id:
                if str(getattr(item, "id", "")) == wanted:
                    return item
            elif str(getattr(item, "name", "")) == wanted:
                return item
        return None

    def _get_property(self, target: Any, name: str, line: int) -> Any:
        if isinstance(target, StoreScopeView):
            return target.get_field(name, line, self.program.filename)
        if target is None:
            raise self.error(
                f"値が無いためプロパティ {name} を読めません。", line
            )
        if isinstance(target, dict):
            if name in target:
                return target[name]
            raise self.error(f"プロパティ {name} がありません。", line)
        if hasattr(target, name):
            return getattr(target, name)
        raise self.error(f"プロパティ {name} がありません。", line)

    @staticmethod
    def _is_number(value: Any) -> bool:
        return isinstance(value, (int, float)) and not isinstance(value, bool)

    async def _eval_binary(self, expr: ast.Binary) -> Any:
        op = expr.op
        # 💡 and / or は短絡評価する
        if op == "and":
            left = await self.eval_expr(expr.left)
            if not isinstance(left, bool):
                raise self.error("and の両側は真偽値にしてください。", expr.line)
            if not left:
                return False
            right = await self.eval_expr(expr.right)
            if not isinstance(right, bool):
                raise self.error("and の両側は真偽値にしてください。", expr.line)
            return right
        if op == "or":
            left = await self.eval_expr(expr.left)
            if not isinstance(left, bool):
                raise self.error("or の両側は真偽値にしてください。", expr.line)
            if left:
                return True
            right = await self.eval_expr(expr.right)
            if not isinstance(right, bool):
                raise self.error("or の両側は真偽値にしてください。", expr.line)
            return right

        left = await self.eval_expr(expr.left)
        right = await self.eval_expr(expr.right)

        if op == "contains":
            if not isinstance(left, str) or not isinstance(right, str):
                raise self.error(
                    "contains の両側は文字列にしてください。", expr.line
                )
            return right in left
        if op == "==":
            return left == right
        if op == "!=":
            return left != right
        if op in {"<", "<=", ">", ">="}:
            try:
                if op == "<":
                    return left < right
                if op == "<=":
                    return left <= right
                if op == ">":
                    return left > right
                return left >= right
            except TypeError:
                raise self.error(
                    "比べる値の型が合っていません。", expr.line
                ) from None
        if op == "+":
            if isinstance(left, str) or isinstance(right, str):
                return to_text(left) + to_text(right)
            if self._is_number(left) and self._is_number(right):
                return left + right
            raise self.error(
                "+ の両側は数値か文字列にしてください。", expr.line
            )
        if not self._is_number(left) or not self._is_number(right):
            raise self.error(f"{op} の両側は数値にしてください。", expr.line)
        if op == "-":
            return left - right
        if op == "*":
            return left * right
        if op == "/":
            if right == 0:
                raise self.error("0 では割れません。", expr.line)
            return left / right
        if op == "%":
            if right == 0:
                raise self.error("0 では割れません。", expr.line)
            return left % right
        raise self.error(f"知らない演算子 {op} です。", expr.line)
