# 📌 実Discord接続のコマンド登録・実行
"""スラッシュ／コンテキストメニューの登録、同期、実行。"""

import inspect
import os
import time
from typing import Any

from . import ast_nodes as ast
from .commands import (
    channel_notice,
    context_notice,
    cooldown_notice,
    normalize_autocomplete,
    registration_options,
    sync_plan,
)
from .discord_context import BotContext
from .discord_views import (
    _AttachmentView,
    _ChannelView,
    _InteractionView,
    _MemberView,
    _MentionableView,
    _MessageView,
    _RoleView,
)
from .env_config import (
    BOT_OWNER_NOTICE,
    BOT_PERMISSION_NOTICE,
    is_bot_owner_id,
)
from .logbook import log_message
from .runtime import Runtime


# 📌 オプション型の対応表
def make_type_map(ctx: BotContext) -> dict[str, Any]:
    # 📌 コマンド登録
    # 💡 channel は全ギルドチャンネル、text_channel はテキスト
    # （アナウンス含む）だけ、voice_channel はVCだけに絞る
    ctx.type_map = {
        "string": str,
        "number": float,
        "integer": int,
        "boolean": bool,
        "member": ctx.discord.Member,
        "channel": ctx.discord.abc.GuildChannel,
        "text_channel": ctx.discord.TextChannel,
        "voice_channel": ctx.discord.VoiceChannel,
        "role": ctx.discord.Role,
        "user": ctx.discord.User,
        "mentionable": ctx.discord.Member | ctx.discord.Role,
        "attachment": ctx.discord.Attachment,
    }
    return ctx.type_map


def localized(ctx: BotContext, text: str, localizations: dict[str, str]) -> Any:
    # 💡 多言語化は locale_str の追加情報として持ち、Translator が返す
    if localizations:
        return ctx.app_commands.locale_str(text, **localizations)
    return text


# 📌 翻訳器生成
def make_translator_class(ctx: BotContext) -> Any:
    """app_commands.Translator の派生クラスを作る。"""
    class SabaTranslator(ctx.app_commands.Translator):
        async def translate(self, string: Any, locale: Any,
                            context: Any) -> str | None:
            return string.extras.get(locale.value)
    return SabaTranslator


async def sync_commands(ctx: BotContext) -> None:
    """同期計画に沿ってコマンドを登録する。"""
    await ctx.client.tree.set_translator(ctx.SabaTranslator())
    plan = sync_plan(ctx.program)
    if plan["mode"] == "manual" and not ctx.sync_only:
        log_message(
            "info",
            "command_sync manual: 起動時の同期をしません。"
            "saba sync で同期してください。")
        return
    if plan["global"]:
        try:
            synced = await ctx.client.tree.sync()
        except Exception:
            if ctx.sync_only:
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
        guild_obj = ctx.discord.Object(id=int(guild_id))
        if (plan["mode"] == "guilds"
                and guild_id in ctx.bot_decl.sync_guild_ids):
            # 💡 全体用コマンドを指定サーバーへ写して即時反映する
            ctx.client.tree.copy_global_to(guild=guild_obj)
        try:
            synced = await ctx.client.tree.sync(guild=guild_obj)
        except Exception:
            if ctx.sync_only:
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


def allowed_contexts(ctx: BotContext, target: Any) -> Any:
    if target.contexts is None:
        return None
    return ctx.app_commands.AppCommandContext(
        guild="guild" in target.contexts,
        dm_channel="bot_dm" in target.contexts,
        private_channel="private_channel" in target.contexts)


def allowed_installs(ctx: BotContext, target: Any) -> Any:
    if target.installs is None:
        return None
    return ctx.app_commands.AppInstallationType(
        guild="guild" in target.installs,
        user="user" in target.installs)


def interaction_context(ctx: BotContext, interaction: Any) -> str:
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


def interaction_install(ctx: BotContext, interaction: Any) -> str:
    try:
        user_install = bool(interaction.is_user_integration())
        guild_install = bool(interaction.is_guild_integration())
    except (AttributeError, TypeError):
        return "guild"
    if user_install and not guild_install:
        return "user"
    return "guild"


async def execute_interaction(ctx: BotContext, 
        command: ast.Command, interaction: Any,
        values: dict[str, Any],
        extra: dict[str, Any] | None = None) -> None:
    """スラッシュ／コンテキストメニューの共通実行。"""
    adapter = ctx.InteractionAdapter(interaction)

    async def notice(text: str) -> None:
        await adapter.reply(
            {"content": text, "embeds": [], "components": []},
            ephemeral=True)

    context_name = ctx.interaction_context(interaction)
    guild = getattr(interaction, "guild", None)
    notice_text = context_notice(
        command, context=context_name,
        install=ctx.interaction_install(interaction),
        guild_id=str(guild.id) if guild is not None else "")
    if notice_text is not None:
        await notice(notice_text)
        return
    channel_text = channel_notice(
        command, ctx.program, os.environ,
        str(getattr(interaction.channel, "id", "") or ""),
        shared_store=ctx.shared_store_backend)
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
            ctx.program, interaction.user.id, os.environ):
        await notice(BOT_OWNER_NOTICE)
        return
    # 💡 bot_permission は default_permissions へ出さず、
    # Bot側の権限だけを実行時に確認する
    if guild is not None and not ctx._bot_has_permissions(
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
        "bot": ctx.bot_info,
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
                kind = ("role" if isinstance(value, ctx.discord.Role)
                        else "member")
                value = _MentionableView(value, kind)
            elif option.type_name == "attachment":
                value = _AttachmentView(value)
            problem = ctx.option_problem(option, value)
            if problem is not None:
                await notice(problem)
                return
        context[option.name] = value
    remaining = ctx.cooldowns.check(
        command, user_id=str(interaction.user.id),
        guild_id=str(guild.id) if guild is not None else "",
        channel_id=str(getattr(interaction.channel, "id", "")),
        now=time.monotonic())
    if remaining > 0:
        await notice(cooldown_notice(remaining))
        return
    runtime = Runtime(
        ctx.program, adapter, context, "command", store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
    adapter.start_auto_defer()
    try:
        await runtime.run_body(command.body)
    except Exception as exc:  # 💡 利用者には詳細を出さない
        await ctx.report_error(
            f"command {command.qualified_name}", exc)
        await notice("エラーが発生しました。")
    finally:
        adapter.stop_auto_defer()


def make_callback(ctx: BotContext, command: ast.Command) -> Any:
    async def callback(interaction: Any, **kwargs: Any) -> None:
        await ctx.execute_interaction(command, interaction, kwargs)

    # 💡 discord.py が読む署名と型注釈を組み立てる
    params = [
        inspect.Parameter(
            "interaction",
            inspect.Parameter.POSITIONAL_OR_KEYWORD,
            annotation=ctx.discord.Interaction,
        )
    ]
    annotations: dict[str, Any] = {"interaction": ctx.discord.Interaction}
    # 💡 宣言順は自由だが、Discord の登録と Python の署名は
    # required を前に並べる決まりのため、登録時に並べ替える
    for option in registration_options(command):
        annotation = ctx.type_map[option.type_name]
        if option.type_name == "string" and (
                option.min_length is not None
                or option.max_length is not None):
            annotation = ctx.app_commands.Range[  # type: ignore[valid-type]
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


def customize_params(ctx: BotContext, app_command: Any, command: ast.Command) -> None:
    for option in command.options:
        if option.name not in app_command._params:  # noqa: SLF001
            continue
        param = app_command._params[option.name]  # noqa: SLF001
        param.description = ctx.localized(
            option.description[:100],
            option.description_localizations)
        if option.name_localizations:
            param._rename = ctx.localized(  # noqa: SLF001
                option.name, option.name_localizations)
        if option.type_name in {"number", "integer"}:
            cast = int if option.type_name == "integer" else float
            if option.minimum is not None:
                param.min_value = cast(option.minimum)
            if option.maximum is not None:
                param.max_value = cast(option.maximum)
        if option.choices:
            param.choices = [
                ctx.app_commands.Choice(
                    name=ctx.localized(
                        choice.name, choice.name_localizations),
                    value=choice.value)
                for choice in option.choices]
        if option.autocomplete is not None:
            ctx.register_autocomplete(app_command, command, option)


def register_autocomplete(ctx: BotContext, app_command: Any, command: ast.Command,
                          option: ast.Option) -> None:
    async def autocomplete_callback(
            interaction: Any, current: Any) -> list[Any]:
        if command.bot_owner_only and not is_bot_owner_id(
                ctx.program, interaction.user.id, os.environ):
            return []
        if channel_notice(
                command, ctx.program, os.environ,
                str(getattr(interaction.channel, "id", "") or ""),
                shared_store=ctx.shared_store_backend) is not None:
            return []
        view = _InteractionView(interaction)
        context = {
            "interaction": view, "member": view.member,
            "author": view.member, "channel": view.channel,
            "guild": view.guild, "bot": ctx.bot_info,
        }
        runtime = Runtime(
            ctx.program, ctx.InteractionAdapter(interaction), context,
            "command", store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
        try:
            value = await runtime.call_function(
                option.autocomplete or "", [current], option.line)
            choices = normalize_autocomplete(value, option)
        except Exception as exc:  # 💡 候補が出せない場合は空で返す
            await ctx.report_error(
                f"autocomplete {command.qualified_name}", exc)
            return []
        return [ctx.app_commands.Choice(
            name=choice["name"], value=choice["value"])
            for choice in choices]

    autocomplete_callback.__annotations__ = {
        "interaction": ctx.discord.Interaction,
        "current": (int if option.type_name == "integer"
                    else float if option.type_name == "number"
                    else str),
    }
    app_command.autocomplete(option.name)(autocomplete_callback)


def build_slash_command(ctx: BotContext, command: ast.Command,
                        parent: Any = None) -> Any:
    kwargs: dict[str, Any] = {}
    if parent is None:
        kwargs["guild_ids"] = (
            [int(g) for g in command.guild_ids]
            if command.guild_ids else None)
        kwargs["allowed_contexts"] = ctx.allowed_contexts(command)
        kwargs["allowed_installs"] = ctx.allowed_installs(command)
    app_command = ctx.app_commands.Command(
        name=ctx.localized(command.name, command.name_localizations),
        description=ctx.localized(
            command.description[:100],
            command.description_localizations),
        callback=ctx.make_callback(command),
        parent=parent,
        **kwargs,
    )
    ctx.customize_params(app_command, command)
    if command.permissions:
        app_command.default_permissions = ctx.discord.Permissions(
            **{name: True for name in command.permissions})
    if parent is None and command.guild_only and (
            command.contexts is None):
        app_command.guild_only = True
    return app_command


def build_group(ctx: BotContext, group: ast.CommandGroup,
                parent: Any = None) -> Any:
    kwargs: dict[str, Any] = {}
    if parent is None:
        kwargs["guild_ids"] = (
            [int(g) for g in group.guild_ids]
            if group.guild_ids else None)
        kwargs["allowed_contexts"] = ctx.allowed_contexts(group)
        kwargs["allowed_installs"] = ctx.allowed_installs(group)
        if group.permissions:
            kwargs["default_permissions"] = ctx.discord.Permissions(
                **{name: True for name in group.permissions})
        if group.guild_only and group.contexts is None:
            kwargs["guild_only"] = True
    app_group = ctx.app_commands.Group(
        name=ctx.localized(group.name, group.name_localizations),
        description=ctx.localized(
            group.description[:100],
            group.description_localizations),
        parent=parent,
        **kwargs,
    )
    for command in group.commands:
        app_group.add_command(
            ctx.build_slash_command(command, parent=app_group))
    for subgroup in group.groups:
        # 💡 parent 付き Group は親へ自動で登録される
        ctx.build_group(subgroup, parent=app_group)
    return app_group


def make_context_callback(ctx: BotContext, command: ast.Command) -> Any:
    async def callback(interaction: Any, target: Any) -> None:
        if command.kind == "context_user":
            extra = {"target": _MemberView(target)}
        else:
            view = _MessageView(target)
            extra = {"target": view, "message": view}
        await ctx.execute_interaction(command, interaction, {}, extra)

    target_type = (ctx.discord.Member
                   if command.kind == "context_user"
                   else ctx.discord.Message)
    callback.__signature__ = inspect.Signature([
        inspect.Parameter(
            "interaction",
            inspect.Parameter.POSITIONAL_OR_KEYWORD,
            annotation=ctx.discord.Interaction),
        inspect.Parameter(
            "target", inspect.Parameter.POSITIONAL_OR_KEYWORD,
            annotation=target_type),
    ])  # type: ignore[attr-defined]
    callback.__annotations__ = {
        "interaction": ctx.discord.Interaction, "target": target_type}
    return callback


def register_commands(ctx: BotContext) -> None:
    """現在のプログラムのコマンドをツリーへ登録する。"""
    for command in ctx.program.commands:
        ctx.client.tree.add_command(ctx.build_slash_command(command))
    for group in ctx.program.command_groups:
        ctx.client.tree.add_command(ctx.build_group(group))
    for command in ctx.program.context_menus:
        menu = ctx.app_commands.ContextMenu(
            name=ctx.localized(command.name, command.name_localizations),
            callback=ctx.make_context_callback(command),
            type=(ctx.discord.AppCommandType.user
                  if command.kind == "context_user"
                  else ctx.discord.AppCommandType.message),
            guild_ids=([int(g) for g in command.guild_ids]
                       if command.guild_ids else None),
            allowed_contexts=ctx.allowed_contexts(command),
            allowed_installs=ctx.allowed_installs(command),
        )
        if command.permissions:
            menu.default_permissions = ctx.discord.Permissions(
                **{name: True for name in command.permissions})
        if command.guild_only and command.contexts is None:
            menu.guild_only = True
        ctx.client.tree.add_command(menu)
