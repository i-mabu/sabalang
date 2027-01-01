# 📌 実Discord接続のイベント処理
"""Discordイベントを言語側ハンドラへ振り分ける。"""

import os
import time
from types import SimpleNamespace
from typing import Any

from . import ast_nodes as ast
from .commands import (
    channel_notice,
    context_notice,
    cooldown_notice,
    split_prefix_args,
    usage_text,
)
from .discord_context import BotContext
from .discord_views import (
    _AttachmentView,
    _AuditLogEntryView,
    _AutoModExecutionView,
    _AutoModRuleView,
    _ChannelView,
    _EmojiView,
    _GuildView,
    _InviteView,
    _MemberView,
    _MessageView,
    _PresenceView,
    _ReactionView,
    _RoleView,
    _ScheduledEventView,
    _StickerView,
    _ThreadView,
    _VoiceStateView,
    _asset_url,
    _iso,
)
from .env_config import (
    BOT_OWNER_NOTICE,
    BOT_PERMISSION_NOTICE,
    is_bot_owner_id,
)
from .errors import SabaError
from .logbook import log_message
from .ops import disconnect_guidance, reconnect_guidance
from .runtime import Runtime


async def on_ready(ctx: BotContext) -> None:
    ctx._ready_count += 1
    if ctx.client.user is not None:
        ctx.bot_info.id = str(ctx.client.user.id)
        ctx.bot_info.avatar_url = _asset_url(
            getattr(ctx.client.user, "display_avatar", None))
    if ctx._ready_count > 1:
        guidance = reconnect_guidance(ctx._ready_count - 1)
        log_message("warn", guidance)
        await ctx.notify_text(f"reconnect:{ctx._ready_count}",
                          f"ℹ️ {guidance}")
    await ctx.register_persistent()
    ctx.start_schedules()
    ctx.start_reminders()
    ctx.start_watch()
    try:
        await ctx.apply_declared_presence()
    except Exception as exc:
        await ctx.report_error("presence", exc)
    for handler in ctx.program.handlers:
        if handler.event != "ready":
            continue
        runtime = Runtime(
            ctx.program, ctx.LogAdapter(), {"bot": ctx.bot_info}, "ready",
            store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
        try:
            await runtime.run_body(handler.body)
        except SabaError as exc:
            await ctx.report_error("on ready", exc)
    if ctx._ready_count > 1:
        ctx._reconnect_count += 1
        await ctx.dispatch_event(
            "reconnect",
            {"bot": ctx.bot_info,
             "reconnect_count": ctx._reconnect_count},
            ctx.LogAdapter())


async def on_disconnect(ctx: BotContext) -> None:
    ctx._disconnect_count += 1
    log_message("warn", disconnect_guidance())
    await ctx.dispatch_event(
        "disconnect",
        {"bot": ctx.bot_info, "disconnect_count": ctx._disconnect_count},
        ctx.LogAdapter())


async def on_resumed(ctx: BotContext) -> None:
    ctx._reconnect_count += 1
    log_message("info", "Discordとの接続が再開しました。")
    await ctx.dispatch_event(
        "reconnect",
        {"bot": ctx.bot_info, "reconnect_count": ctx._reconnect_count},
        ctx.LogAdapter())


# 📌 プレフィックスコマンド（実Discord）
async def dispatch_prefix(ctx: BotContext, message: Any) -> bool:
    """一致したら実行して True。一致しなければ False。"""
    matched: tuple[ast.Command, str, str] | None = None
    for command in ctx.program.prefix_commands:
        prefix = command.prefix or ctx.bot_decl.prefix
        if not prefix or not message.content.startswith(prefix):
            continue
        rest = message.content[len(prefix):]
        head, _, tail = rest.partition(" ")
        names = [command.name, *command.aliases]
        if head.strip().lower() in {n.lower() for n in names}:
            if matched is None or len(prefix) > len(matched[1]):
                matched = (command, prefix, tail.strip())
    if matched is None:
        return False
    command, prefix, arg_text = matched
    usage = usage_text(command, prefix)
    adapter = ctx.MessageAdapter(message)

    async def notice(text: str) -> bool:
        await adapter.reply(
            {"content": f"{text}\n使い方: {usage}"[:1900],
             "embeds": [], "components": []})
        return True

    guild = getattr(message, "guild", None)
    context_name = "guild" if guild is not None else "bot_dm"
    notice_text = context_notice(
        command, context=context_name, install="guild",
        guild_id=str(guild.id) if guild is not None else "")
    if notice_text is not None:
        return await notice(notice_text)
    channel_text = channel_notice(
        command, ctx.program, os.environ,
        str(getattr(message.channel, "id", "") or ""),
        shared_store=ctx.shared_store_backend)
    if channel_text is not None:
        return await notice(channel_text)
    if command.permissions:
        if guild is None:
            return await notice("このコマンドを使う権限がありません。")
        actor_perms = getattr(message.author, "guild_permissions", None)
        if actor_perms is not None and not (
                getattr(actor_perms, "administrator", False)
                or all(bool(getattr(actor_perms, name, False))
                       for name in command.permissions)):
            return await notice("このコマンドを使う権限がありません。")
    if command.bot_owner_only and not is_bot_owner_id(
            ctx.program, message.author.id, os.environ):
        return await notice(BOT_OWNER_NOTICE)
    if guild is not None and not ctx._bot_has_permissions(
            guild, command.permissions + command.bot_permissions):
        return await notice(BOT_PERMISSION_NOTICE)
    tokens = split_prefix_args(arg_text) if arg_text else []
    if tokens is None:
        return await notice("引数の引用符が閉じていません。")
    values: dict[str, Any] = {}
    attachments = list(getattr(message, "attachments", []) or [])
    index = 0
    for position, option in enumerate(command.options):
        last = position == len(command.options) - 1
        if option.type_name == "attachment":
            if attachments:
                values[option.name] = _AttachmentView(
                    attachments.pop(0))
            elif option.required:
                return await notice(
                    f"オプション {option.name} にはファイルの"
                    "添付が必要です。")
            continue
        if index >= len(tokens):
            if option.required:
                return await notice(
                    f"オプション {option.name} が必要です。")
            continue
        if option.type_name == "string" and last:
            values[option.name] = " ".join(tokens[index:])
            index = len(tokens)
            continue
        token = tokens[index]
        index += 1
        converted = ctx.convert_prefix_value(option, token, guild)
        if converted is None:
            return await notice(
                f"オプション {option.name} の値が正しくありません。")
        values[option.name] = converted
    if index < len(tokens):
        return await notice("引数が多すぎます。")
    # 💡 選択肢・長さ・添付制限の確認
    for option in command.options:
        if option.name not in values:
            if option.has_default:
                values[option.name] = option.default
            else:
                values[option.name] = None
            continue
        problem = ctx.option_problem(option, values[option.name])
        if problem is not None:
            return await notice(problem)
    remaining = ctx.cooldowns.check(
        command, user_id=str(message.author.id),
        guild_id=str(guild.id) if guild is not None else "",
        channel_id=str(message.channel.id), now=time.monotonic())
    if remaining > 0:
        return await notice(cooldown_notice(remaining))
    view = _MessageView(message)
    context: dict[str, Any] = {
        "message": view, "author": view.author,
        "member": view.author, "channel": view.channel,
        "guild": view.guild, "bot": ctx.bot_info,
    }
    context.update(values)
    runtime = Runtime(ctx.program, adapter, context, "prefix_command",
                      store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
    try:
        await runtime.run_body(command.body)
    except Exception as exc:  # 💡 利用者には詳細を出さない
        await ctx.report_error(f"prefix_command {command.name}", exc)
        await adapter.reply(
            {"content": "エラーが発生しました。", "embeds": [],
             "components": []})
    return True


async def on_message(ctx: BotContext, message: Any) -> None:
    # 💡 Bot自身のメッセージは既定で処理しない
    if ctx.client.user is not None and message.author.id == ctx.client.user.id:
        return
    # 💡 プレフィックスコマンドが一致したら、そちらだけを実行する
    if await ctx.dispatch_prefix(message):
        return
    view = _MessageView(message)
    context = {
        "message": view,
        "author": view.author,
        "member": view.author,
        "channel": view.channel,
        "guild": view.guild,
        "bot": ctx.bot_info,
    }
    for handler in ctx.program.handlers:
        if handler.event != "message":
            continue
        if handler.bot_owner_only and not is_bot_owner_id(
                ctx.program, message.author.id, os.environ):
            continue
        if not ctx._bot_has_permissions(
                getattr(message, "guild", None),
                handler.permissions + handler.bot_permissions):
            log_message(
                "warn",
                "on message: Botに必要な権限がありません。")
            continue
        runtime = Runtime(ctx.program, ctx.MessageAdapter(message), context,
                          "message", store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
        try:
            await runtime.run_body(handler.body)
        except Exception as exc:
            # 💡 1つのハンドラの失敗で後続を止めない
            await ctx.report_error("on message", exc)


async def dispatch_event(ctx: BotContext, event: str, context: dict[str, Any],
                         adapter: Any, guild: Any = None) -> None:
    context.setdefault("bot", ctx.bot_info)
    for handler in ctx.program.handlers:
        if handler.event != event:
            continue
        if handler.bot_owner_only:
            actor = (context.get("member")
                     or context.get("author"))
            if not is_bot_owner_id(
                    ctx.program, getattr(actor, "id", ""),
                    os.environ):
                continue
        if not ctx._bot_has_permissions(
                guild,
                handler.permissions + handler.bot_permissions):
            print(
                f"on {event}: Botに必要な権限がありません。"
                "Botの権限とロール順位を確認してください。")
            continue
        runtime = Runtime(ctx.program, adapter, context, event,
                          store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
        try:
            await runtime.run_body(handler.body)
        except Exception as exc:
            await ctx.report_error(f"on {event}", exc)


async def on_member_join(ctx: BotContext, member: Any) -> None:
    view = _MemberView(member)
    guild_view = _GuildView(member.guild)
    await ctx.dispatch_event(
        "member_join",
        {"member": view, "guild": guild_view},
        ctx.LogAdapter(guild=member.guild), member.guild)


async def on_member_remove(ctx: BotContext, member: Any) -> None:
    view = _MemberView(member)
    guild_view = _GuildView(member.guild)
    await ctx.dispatch_event(
        "member_leave",
        {"member": view, "guild": guild_view},
        ctx.LogAdapter(guild=member.guild), member.guild)


async def on_member_update(ctx: BotContext, before: Any, after: Any) -> None:
    await ctx.dispatch_event(
        "member_update",
        {"member": _MemberView(after), "before": _MemberView(before),
         "after": _MemberView(after),
         "guild": _GuildView(after.guild)},
        ctx.LogAdapter(guild=after.guild), after.guild)


async def on_message_edit(ctx: BotContext, before: Any, after: Any) -> None:
    if ctx.client.user is not None and after.author.id == ctx.client.user.id:
        return
    view = _MessageView(after)
    await ctx.dispatch_event(
        "message_edit",
        {"message": view, "before": _MessageView(before),
         "after": view, "author": view.author, "member": view.author,
         "channel": view.channel, "guild": view.guild},
        ctx.MessageAdapter(after), getattr(after, "guild", None))


async def on_message_delete(ctx: BotContext, message: Any) -> None:
    view = _MessageView(message)
    await ctx.dispatch_event(
        "message_delete",
        {"message": view, "author": view.author, "member": view.author,
         "channel": view.channel, "guild": view.guild},
        ctx.LogAdapter(guild=getattr(message, "guild", None),
                   message=message),
        getattr(message, "guild", None))


async def on_reaction_add(ctx: BotContext, reaction: Any, user: Any) -> None:
    if ctx.client.user is not None and user.id == ctx.client.user.id:
        return
    view = _ReactionView(reaction, user)
    await ctx.dispatch_event(
        "reaction_add",
        {"reaction": view, "message": view.message,
         "member": view.member, "author": view.member,
         "channel": view.channel, "guild": view.guild},
        ctx.LogAdapter(guild=getattr(reaction.message, "guild", None),
                   message=reaction.message),
        getattr(reaction.message, "guild", None))


async def on_reaction_remove(ctx: BotContext, reaction: Any, user: Any) -> None:
    view = _ReactionView(reaction, user)
    await ctx.dispatch_event(
        "reaction_remove",
        {"reaction": view, "message": view.message,
         "member": view.member, "author": view.member,
         "channel": view.channel, "guild": view.guild},
        ctx.LogAdapter(guild=getattr(reaction.message, "guild", None),
                   message=reaction.message),
        getattr(reaction.message, "guild", None))


async def on_voice_state_update(ctx: BotContext, member: Any, before: Any,
                                after: Any) -> None:
    after_view = _VoiceStateView(after)
    await ctx.dispatch_event(
        "voice_state",
        {"member": _MemberView(member),
         "before": _VoiceStateView(before), "after": after_view,
         "channel": after_view.channel,
         "guild": _GuildView(member.guild)},
        ctx.LogAdapter(guild=member.guild), member.guild)


async def on_guild_channel_create(ctx: BotContext, channel: Any) -> None:
    await ctx.dispatch_event(
        "channel_create",
        {"channel": _ChannelView(channel),
         "guild": _GuildView(channel.guild)},
        ctx.LogAdapter(guild=channel.guild), channel.guild)


async def on_guild_channel_delete(ctx: BotContext, channel: Any) -> None:
    await ctx.dispatch_event(
        "channel_delete",
        {"channel": _ChannelView(channel),
         "guild": _GuildView(channel.guild)},
        ctx.LogAdapter(guild=channel.guild), channel.guild)


async def on_guild_channel_update(ctx: BotContext, before: Any, after: Any) -> None:
    await ctx.dispatch_event(
        "channel_update",
        {"channel": _ChannelView(after),
         "before": _ChannelView(before),
         "after": _ChannelView(after),
         "guild": _GuildView(after.guild)},
        ctx.LogAdapter(guild=after.guild), after.guild)


async def on_guild_role_create(ctx: BotContext, role: Any) -> None:
    await ctx.dispatch_event(
        "role_create",
        {"role": _RoleView(role), "guild": _GuildView(role.guild)},
        ctx.LogAdapter(guild=role.guild), role.guild)


async def on_guild_role_delete(ctx: BotContext, role: Any) -> None:
    await ctx.dispatch_event(
        "role_delete",
        {"role": _RoleView(role), "guild": _GuildView(role.guild)},
        ctx.LogAdapter(guild=role.guild), role.guild)


async def on_guild_role_update(ctx: BotContext, before: Any, after: Any) -> None:
    await ctx.dispatch_event(
        "role_update",
        {"role": _RoleView(after), "before": _RoleView(before),
         "after": _RoleView(after), "guild": _GuildView(after.guild)},
        ctx.LogAdapter(guild=after.guild), after.guild)


async def on_guild_join(ctx: BotContext, guild: Any) -> None:
    await ctx.dispatch_event(
        "guild_join", {"guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_guild_remove(ctx: BotContext, guild: Any) -> None:
    await ctx.dispatch_event(
        "guild_leave", {"guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_bulk_message_delete(ctx: BotContext, messages: Any) -> None:
    items = list(messages)
    if not items:
        return
    channel = items[0].channel
    guild = getattr(channel, "guild", None)
    views = [_MessageView(message) for message in items]
    await ctx.dispatch_event(
        "message_bulk_delete",
        {"messages": views, "message_count": len(views),
         "channel": _ChannelView(channel),
         "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_thread_create(ctx: BotContext, thread: Any) -> None:
    view = _ThreadView(thread)
    await ctx.dispatch_event(
        "thread_create",
        {"thread": view, "channel": view,
         "guild": _GuildView(thread.guild)},
        ctx.LogAdapter(guild=thread.guild), thread.guild)


async def on_thread_delete(ctx: BotContext, thread: Any) -> None:
    view = _ThreadView(thread)
    await ctx.dispatch_event(
        "thread_delete",
        {"thread": view, "channel": view,
         "guild": _GuildView(thread.guild)},
        ctx.LogAdapter(guild=thread.guild), thread.guild)


async def on_thread_update(ctx: BotContext, before: Any, after: Any) -> None:
    view = _ThreadView(after)
    await ctx.dispatch_event(
        "thread_update",
        {"thread": view, "channel": view,
         "before": _ThreadView(before), "after": view,
         "guild": _GuildView(after.guild)},
        ctx.LogAdapter(guild=after.guild), after.guild)


async def on_thread_member_join(ctx: BotContext, thread_member: Any) -> None:
    member_view, thread, guild = ctx._thread_member_view(thread_member)
    view = _ThreadView(thread)
    await ctx.dispatch_event(
        "thread_member_join",
        {"thread": view, "channel": view, "member": member_view,
         "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_thread_member_remove(ctx: BotContext, thread_member: Any) -> None:
    member_view, thread, guild = ctx._thread_member_view(thread_member)
    view = _ThreadView(thread)
    await ctx.dispatch_event(
        "thread_member_leave",
        {"thread": view, "channel": view, "member": member_view,
         "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_invite_create(ctx: BotContext, invite: Any) -> None:
    view = _InviteView(invite)
    guild = getattr(invite, "guild", None)
    await ctx.dispatch_event(
        "invite_create",
        {"invite": view, "channel": view.channel,
         "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_invite_delete(ctx: BotContext, invite: Any) -> None:
    view = _InviteView(invite)
    guild = getattr(invite, "guild", None)
    await ctx.dispatch_event(
        "invite_delete",
        {"invite": view, "channel": view.channel,
         "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_guild_emojis_update(ctx: BotContext, 
        guild: Any, before: Any, after: Any) -> None:
    after_views = [_EmojiView(emoji) for emoji in after]
    await ctx.dispatch_event(
        "emoji_update",
        {"guild": _GuildView(guild),
         "before": [_EmojiView(emoji) for emoji in before],
         "after": after_views, "emojis": after_views},
        ctx.LogAdapter(guild=guild), guild)


async def on_guild_stickers_update(ctx: BotContext, 
        guild: Any, before: Any, after: Any) -> None:
    after_views = [_StickerView(sticker) for sticker in after]
    await ctx.dispatch_event(
        "sticker_update",
        {"guild": _GuildView(guild),
         "before": [_StickerView(sticker) for sticker in before],
         "after": after_views, "stickers": after_views},
        ctx.LogAdapter(guild=guild), guild)


async def on_presence_update(ctx: BotContext, before: Any, after: Any) -> None:
    await ctx.dispatch_event(
        "presence_update",
        {"member": _MemberView(after),
         "before": _PresenceView(before),
         "after": _PresenceView(after),
         "presence": _PresenceView(after),
         "guild": _GuildView(after.guild)},
        ctx.LogAdapter(guild=after.guild), after.guild)


async def on_typing(ctx: BotContext, channel: Any, user: Any, when: Any) -> None:
    if ctx.client.user is not None and user.id == ctx.client.user.id:
        return
    guild = getattr(channel, "guild", None)
    member_view = _MemberView(user)
    await ctx.dispatch_event(
        "typing_start",
        {"member": member_view, "author": member_view,
         "channel": _ChannelView(channel),
         "guild": _GuildView(guild),
         "started_at": _iso(when)},
        ctx.LogAdapter(guild=guild), guild)


async def on_webhooks_update(ctx: BotContext, channel: Any) -> None:
    guild = getattr(channel, "guild", None)
    await ctx.dispatch_event(
        "webhook_update",
        {"channel": _ChannelView(channel),
         "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_scheduled_event_create(ctx: BotContext, event: Any) -> None:
    await ctx.dispatch_event(
        "scheduled_event_create", ctx._scheduled_context(event),
        ctx.LogAdapter(guild=event.guild), event.guild)


async def on_scheduled_event_update(ctx: BotContext, 
        before: Any, after: Any) -> None:
    context = ctx._scheduled_context(after)
    context["before"] = _ScheduledEventView(before)
    context["after"] = context["event"]
    await ctx.dispatch_event(
        "scheduled_event_update", context,
        ctx.LogAdapter(guild=after.guild), after.guild)
    before_status = str(getattr(
        getattr(before, "status", ""), "name",
        getattr(before, "status", "")))
    after_status = str(getattr(
        getattr(after, "status", ""), "name",
        getattr(after, "status", "")))
    if after_status == "active" and before_status != "active":
        await ctx.dispatch_event(
            "scheduled_event_start", ctx._scheduled_context(after),
            ctx.LogAdapter(guild=after.guild), after.guild)
    elif after_status in {"completed", "canceled"} and (
            before_status != after_status):
        await ctx.dispatch_event(
            "scheduled_event_end", ctx._scheduled_context(after),
            ctx.LogAdapter(guild=after.guild), after.guild)


async def on_scheduled_event_delete(ctx: BotContext, event: Any) -> None:
    await ctx.dispatch_event(
        "scheduled_event_delete", ctx._scheduled_context(event),
        ctx.LogAdapter(guild=event.guild), event.guild)


async def on_automod_rule_create(ctx: BotContext, rule: Any) -> None:
    await ctx.dispatch_event(
        "automod_rule_create",
        {"rule": _AutoModRuleView(rule),
         "guild": _GuildView(rule.guild)},
        ctx.LogAdapter(guild=rule.guild), rule.guild)


async def on_automod_rule_update(ctx: BotContext, before: Any, after: Any) -> None:
    await ctx.dispatch_event(
        "automod_rule_update",
        {"rule": _AutoModRuleView(after),
         "before": _AutoModRuleView(before),
         "after": _AutoModRuleView(after),
         "guild": _GuildView(after.guild)},
        ctx.LogAdapter(guild=after.guild), after.guild)


async def on_automod_rule_delete(ctx: BotContext, rule: Any) -> None:
    await ctx.dispatch_event(
        "automod_rule_delete",
        {"rule": _AutoModRuleView(rule),
         "guild": _GuildView(rule.guild)},
        ctx.LogAdapter(guild=rule.guild), rule.guild)


async def on_automod_action(ctx: BotContext, execution: Any) -> None:
    guild = execution.guild
    member = None
    if getattr(execution, "user_id", None):
        member = guild.get_member(execution.user_id)
    channel = None
    if getattr(execution, "channel_id", None):
        channel = guild.get_channel(execution.channel_id)
    view = _AutoModExecutionView(execution, member, channel)
    member_view = view.member
    rule = _AutoModRuleView(SimpleNamespace(
        id=getattr(execution, "rule_id", ""), name="",
        guild=guild, enabled=True, actions=[]))
    await ctx.dispatch_event(
        "automod_execution",
        {"execution": view, "rule": rule,
         "member": member_view, "author": member_view,
         "channel": view.channel, "guild": _GuildView(guild)},
        ctx.LogAdapter(guild=guild), guild)


async def on_audit_log_entry_create(ctx: BotContext, entry: Any) -> None:
    view = _AuditLogEntryView(entry)
    member_view = view.user
    if member_view is None and ctx.client.user is not None:
        member_view = _MemberView(ctx.client.user)
    await ctx.dispatch_event(
        "audit_log_create",
        {"entry": view, "member": member_view,
         "author": member_view,
         "guild": _GuildView(entry.guild)},
        ctx.LogAdapter(guild=entry.guild), entry.guild)

# 📌 登録するイベントハンドラ（名前と処理関数の対応）
EVENT_HANDLERS = [
    on_ready,
    on_disconnect,
    on_resumed,
    on_message,
    on_member_join,
    on_member_remove,
    on_member_update,
    on_message_edit,
    on_message_delete,
    on_reaction_add,
    on_reaction_remove,
    on_voice_state_update,
    on_guild_channel_create,
    on_guild_channel_delete,
    on_guild_channel_update,
    on_guild_role_create,
    on_guild_role_delete,
    on_guild_role_update,
    on_guild_join,
    on_guild_remove,
    on_bulk_message_delete,
    on_thread_create,
    on_thread_delete,
    on_thread_update,
    on_thread_member_join,
    on_thread_member_remove,
    on_invite_create,
    on_invite_delete,
    on_guild_emojis_update,
    on_guild_stickers_update,
    on_presence_update,
    on_typing,
    on_webhooks_update,
    on_scheduled_event_create,
    on_scheduled_event_update,
    on_scheduled_event_delete,
    on_automod_rule_create,
    on_automod_rule_update,
    on_automod_rule_delete,
    on_automod_action,
    on_audit_log_entry_create,
]

# 📌 イベント登録
def register_events(ctx: BotContext) -> None:
    """on_* ハンドラをクライアントへ登録する。"""
    for handler in EVENT_HANDLERS:
        async def _bound(*args: Any, _handler: Any = handler,
                         **kwargs: Any) -> Any:
            return await _handler(ctx, *args, **kwargs)

        # 💡 discord.py は関数名（on_*）で登録先を決める
        _bound.__name__ = handler.__name__
        ctx.client.event(_bound)
