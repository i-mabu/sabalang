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
from .runtime import Action, ExecutionResult, Runtime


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
class FakeBotInfo:
    name: str = ""


class _RecordingAdapter:
    """送信内容を記録するだけのアダプタ。"""

    def __init__(self) -> None:
        self.actions: list[Action] = []

    def reply(self, text: str, ephemeral: bool = False) -> None:
        self.actions.append(Action(kind="reply", text=text, ephemeral=ephemeral))

    def send(self, channel: Any, text: str) -> None:
        self.actions.append(Action(kind="send", text=text, channel=channel))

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
        return await runtime.run_body(command.body)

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
