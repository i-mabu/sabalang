# 📌 偽Discord環境
"""実Discordへ接続せず、イベントを流して検証するための環境。"""

import asyncio
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .checker import check_program
from .errors import SabaError
from .parser import parse_source
from .runtime import Action, ExecutionResult, Runtime, sanitize_mentions


# 📌 偽オブジェクト
@dataclass
class FakeMember:
    id: str = "100000000000000001"
    name: str = "tester"
    display_name: str = "テスター"
    bot: bool = False

    @property
    def mention(self) -> str:
        return f"<@{self.id}>"


@dataclass
class FakeChannel:
    id: str = "200000000000000001"
    name: str = "general"
    type: str = "text"

    @property
    def mention(self) -> str:
        return f"<#{self.id}>"


@dataclass
class FakeGuild:
    id: str = "300000000000000001"
    name: str = "テストサーバー"
    member_count: int = 10


@dataclass
class FakeMessage:
    content: str = ""
    author: FakeMember = field(default_factory=FakeMember)
    channel: FakeChannel = field(default_factory=FakeChannel)
    guild: FakeGuild = field(default_factory=FakeGuild)
    id: str = "400000000000000001"
    is_self: bool = False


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


@dataclass
class FakeBotInfo:
    name: str = ""


class _RecordingAdapter:
    """送信内容を記録するだけのアダプタ。"""

    def __init__(self) -> None:
        self.actions: list[Action] = []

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


class FakeDiscord:
    """テスト用API。

    >>> fake = FakeDiscord.from_source(source)
    >>> result = fake.dispatch_message("おはよう")
    >>> result.replies
    """

    def __init__(self, program: ast.Program) -> None:
        self.warnings = check_program(program).warnings
        self.program = program
        self.adapter = _RecordingAdapter()
        bot_name = program.bot.name if program.bot else ""
        self.bot_info = FakeBotInfo(name=bot_name)
        self.sessions: dict[str, dict[str, Any]] = {}
        self.now = 0.0

    # 📌 読み込み
    @classmethod
    def from_source(
        cls, source: str, filename: str | None = None
    ) -> "FakeDiscord":
        return cls(parse_source(source, filename))

    @classmethod
    def from_file(cls, path: str | Path) -> "FakeDiscord":
        path = Path(path)
        return cls.from_source(path.read_text(encoding="utf-8"), str(path))

    # 📌 イベント投入
    def dispatch_ready(self) -> ExecutionResult:
        return asyncio.run(self._dispatch_ready())

    async def _dispatch_ready(self) -> ExecutionResult:
        merged = ExecutionResult()
        for handler in self.program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                self.program, self.adapter, {"bot": self.bot_info}, "ready"
            )
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        self._register_sessions(merged, None)
        return merged

    def dispatch_message(
        self,
        content: str,
        *,
        author: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
        is_self: bool = False,
    ) -> ExecutionResult:
        return asyncio.run(
            self._dispatch_message(
                content,
                author=author,
                channel=channel,
                guild=guild,
                is_self=is_self,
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
    ) -> ExecutionResult:
        author = author or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        message = FakeMessage(
            content=content,
            author=author,
            channel=channel,
            guild=guild,
            is_self=is_self,
        )
        # 💡 Bot自身のメッセージは既定で処理しない
        if is_self:
            return ExecutionResult(stopped=True)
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
            runtime = Runtime(self.program, self.adapter, context, "message")
            result = await runtime.run_body(handler.body)
            merged.actions.extend(result.actions)
            merged.stopped = merged.stopped or result.stopped
        self._register_sessions(merged, author)
        return merged

    def run_command(
        self,
        name: str,
        options: dict[str, Any] | None = None,
        *,
        member: FakeMember | None = None,
        channel: FakeChannel | None = None,
        guild: FakeGuild | None = None,
    ) -> ExecutionResult:
        return asyncio.run(
            self._run_command(
                name, options, member=member, channel=channel, guild=guild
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
    ) -> ExecutionResult:
        command = next(
            (c for c in self.program.commands if c.name == name), None
        )
        if command is None:
            raise SabaError(
                f"コマンド {name} がありません。", None, self.program.filename
            )
        values = dict(options or {})
        known = {option.name for option in command.options}
        for key in values:
            if key not in known:
                raise SabaError(
                    f"コマンド {name} にオプション {key} がありません。",
                    command.line,
                    self.program.filename,
                )
        member = member or FakeMember()
        channel = channel or FakeChannel()
        guild = guild or FakeGuild()
        interaction = FakeInteraction(member=member, channel=channel, guild=guild)
        context: dict[str, Any] = {
            "interaction": interaction,
            "member": member,
            "author": member,
            "channel": channel,
            "guild": guild,
            "bot": self.bot_info,
        }
        for option in command.options:
            if option.name in values:
                value = values[option.name]
                self._validate_option_value(command, option, value)
                context[option.name] = value
            elif option.has_default:
                context[option.name] = option.default
            elif option.required:
                raise SabaError(
                    f"オプション {option.name} が必要です。",
                    option.line,
                    self.program.filename,
                )
            else:
                context[option.name] = None
        runtime = Runtime(self.program, self.adapter, context, "command")
        result = await runtime.run_body(command.body)
        self._register_sessions(result, member)
        return result

    # 📌 部品操作
    def advance_time(self, seconds: float) -> None:
        """偽の時計を進める（期限切れ確認用）。"""
        self.now += seconds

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
        bodies.extend(c.body for c in self.program.commands)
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
        runtime = Runtime(self.program, self.adapter, context, event)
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
