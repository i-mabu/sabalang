# 📌 実Discord接続
"""discord.py を使う実接続。任意依存として分離する。"""

import inspect
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .runtime import Runtime


# 📌 値の包み直し
class _MemberView:
    """discord.Member / User を SabaLang のプロパティ形へそろえる。"""

    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.name = str(getattr(raw, "name", ""))
        self.display_name = str(getattr(raw, "display_name", self.name))
        self.mention = str(getattr(raw, "mention", f"<@{self.id}>"))
        self.bot = bool(getattr(raw, "bot", False))


class _ChannelView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", ""))
        self.name = str(getattr(raw, "name", "DM"))
        self.mention = str(getattr(raw, "mention", f"<#{self.id}>"))
        self.type = str(getattr(raw, "type", "text"))


class _GuildView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(getattr(raw, "id", "")) if raw is not None else ""
        self.name = str(getattr(raw, "name", "")) if raw is not None else ""
        self.member_count = (
            int(getattr(raw, "member_count", 0) or 0) if raw is not None else 0
        )


class _MessageView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.content = str(getattr(raw, "content", ""))
        self.author = _MemberView(raw.author)
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))


class _InteractionView:
    def __init__(self, raw: Any) -> None:
        self.raw = raw
        self.id = str(raw.id)
        self.member = _MemberView(raw.user)
        self.author = self.member
        self.channel = _ChannelView(raw.channel)
        self.guild = _GuildView(getattr(raw, "guild", None))


class _BotInfo:
    def __init__(self, name: str) -> None:
        self.name = name


def _unwrap(value: Any) -> Any:
    return getattr(value, "raw", value)


def run_bot(program: ast.Program, token: str) -> None:
    """実Discordへ接続して Bot を動かす。"""
    try:
        import discord
        from discord import app_commands
    except ImportError as exc:
        raise SabaError(
            "discord.py が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。"
        ) from exc

    assert program.bot is not None
    bot_decl = program.bot

    intents = discord.Intents.none()
    for name in bot_decl.intents:
        if hasattr(intents, name):
            setattr(intents, name, True)

    class SabaClient(discord.Client):
        def __init__(self) -> None:
            super().__init__(intents=intents)
            self.tree = app_commands.CommandTree(self)

        async def setup_hook(self) -> None:
            await self.tree.sync()

    client = SabaClient()
    bot_info = _BotInfo(bot_decl.name)

    # 📌 送信アダプタ
    class MessageAdapter:
        def __init__(self, message: Any) -> None:
            self.message = message

        async def reply(self, text: str, ephemeral: bool = False) -> None:
            await self.message.reply(
                text, allowed_mentions=discord.AllowedMentions.none()
            )

        async def send(self, channel: Any, text: str) -> None:
            await _unwrap(channel).send(
                text, allowed_mentions=discord.AllowedMentions.none()
            )

        def log(self, text: str) -> None:
            print(text)

    class InteractionAdapter:
        def __init__(self, interaction: Any) -> None:
            self.interaction = interaction

        async def reply(self, text: str, ephemeral: bool = False) -> None:
            if self.interaction.response.is_done():
                await self.interaction.followup.send(
                    text,
                    ephemeral=ephemeral,
                    allowed_mentions=discord.AllowedMentions.none(),
                )
            else:
                await self.interaction.response.send_message(
                    text,
                    ephemeral=ephemeral,
                    allowed_mentions=discord.AllowedMentions.none(),
                )

        async def send(self, channel: Any, text: str) -> None:
            await _unwrap(channel).send(
                text, allowed_mentions=discord.AllowedMentions.none()
            )

        def log(self, text: str) -> None:
            print(text)

    class LogAdapter:
        async def reply(self, text: str, ephemeral: bool = False) -> None:
            print(text)

        async def send(self, channel: Any, text: str) -> None:
            await _unwrap(channel).send(
                text, allowed_mentions=discord.AllowedMentions.none()
            )

        def log(self, text: str) -> None:
            print(text)

    # 📌 イベント
    @client.event
    async def on_ready() -> None:
        for handler in program.handlers:
            if handler.event != "ready":
                continue
            runtime = Runtime(
                program, LogAdapter(), {"bot": bot_info}, "ready"
            )
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                print(exc.format())

    @client.event
    async def on_message(message: Any) -> None:
        # 💡 Bot自身のメッセージは既定で処理しない
        if client.user is not None and message.author.id == client.user.id:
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
            runtime = Runtime(program, MessageAdapter(message), context, "message")
            try:
                await runtime.run_body(handler.body)
            except SabaError as exc:
                print(exc.format())

    # 📌 スラッシュコマンド登録
    type_map = {
        "string": str,
        "number": float,
        "boolean": bool,
        "member": discord.Member,
        "channel": discord.TextChannel,
    }

    def make_callback(command: ast.Command) -> Any:
        async def callback(interaction: Any, **kwargs: Any) -> None:
            view = _InteractionView(interaction)
            context: dict[str, Any] = {
                "interaction": view,
                "member": view.member,
                "author": view.member,
                "channel": view.channel,
                "guild": view.guild,
                "bot": bot_info,
            }
            for option in command.options:
                value = kwargs.get(option.name)
                if value is None and option.has_default:
                    value = option.default
                if option.type_name == "member" and value is not None:
                    value = _MemberView(value)
                elif option.type_name == "channel" and value is not None:
                    value = _ChannelView(value)
                context[option.name] = value
            runtime = Runtime(
                program, InteractionAdapter(interaction), context, "command"
            )
            try:
                await runtime.run_body(command.body)
            except SabaError as exc:
                print(exc.format())
                adapter = InteractionAdapter(interaction)
                await adapter.reply("エラーが発生しました。", ephemeral=True)

        # 💡 discord.py が読む署名と型注釈を組み立てる
        params = [
            inspect.Parameter(
                "interaction",
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=discord.Interaction,
            )
        ]
        annotations: dict[str, Any] = {"interaction": discord.Interaction}
        for option in command.options:
            annotation = type_map[option.type_name]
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

    for command in program.commands:
        app_command = app_commands.Command(
            name=command.name,
            description=command.description[:100],
            callback=make_callback(command),
        )
        for option in command.options:
            if option.name in app_command._params:  # noqa: SLF001
                param = app_command._params[option.name]  # noqa: SLF001
                param.description = option.description[:100]
                if option.type_name == "number":
                    if option.minimum is not None:
                        param.min_value = float(option.minimum)
                    if option.maximum is not None:
                        param.max_value = float(option.maximum)
        client.tree.add_command(app_command)

    client.run(token)
