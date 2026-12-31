# 📌 実Discord接続の定期実行・リマインダー・再読み込み
"""永続部品の登録、スケジュール、リマインダー、ホットリロード。"""

import asyncio
from datetime import datetime, timezone
from types import SimpleNamespace
from typing import Any

from . import ast_nodes as ast
from .commands import CooldownTracker, resolve_commands, sync_plan
from .discord_context import BotContext
from .discord_views import (
    _ChannelView,
    _GuildView,
    _MemberView,
    split_persistent_components,
)
from .errors import SabaError
from .loader import ProgramReloader
from .logbook import log_message
from .runtime import Runtime
from .scheduling import next_run
from .store import (
    SHARED_STORE_ENV,
    MemoryStore,
    SqliteStore,
    has_shared_store,
    needs_private_store,
)
from .stt import Recording, Transcript


async def register_persistent(ctx: BotContext) -> None:
    if ctx._persistent_registered:
        return
    ctx._persistent_registered = True
    # 💡 try/catch・for/while・ページ内など、どこに書かれた
    # 💡 永続部品も漏らさないようプログラム全体を再帰的に走査する
    components: list[dict[str, Any]] = []
    layout_payloads: list[dict[str, Any]] = []
    seen: set[str] = set()
    visited: set[int] = set()
    payload_decls: list[Any] = []
    stack: list[Any] = [ctx.program]
    while stack:
        node = stack.pop()
        if isinstance(node, (list, tuple)):
            stack.extend(node)
            continue
        if isinstance(node, dict):
            stack.extend(node.values())
            continue
        if id(node) in visited:
            continue
        if hasattr(node, "_fields"):
            visited.add(id(node))
            if isinstance(node, ast.PayloadDecl):
                payload_decls.append(node)
            stack.extend(
                getattr(node, name) for name in node._fields)
            continue
        if not hasattr(node, "__dict__"):
            continue
        visited.add(id(node))
        stack.extend(vars(node).values())
    # 💡 永続部品は固定ラベルだけなので、文脈なしで組み立てられる
    helper = Runtime(ctx.program, ctx.LogAdapter(), {}, "ready")
    for payload_decl in payload_decls:
        if getattr(payload_decl, "layout", None) is not None:
            layout = payload_decl.layout
            layout_stack = list(layout.items)
            has_persistent = False
            while layout_stack:
                item = layout_stack.pop()
                layout_stack.extend(item.children)
                accessory = getattr(item, "accessory", None)
                if accessory is not None and hasattr(
                        accessory, "persistent"):
                    has_persistent = has_persistent or bool(
                        accessory.persistent)
                elif accessory is not None:
                    layout_stack.append(accessory)
                has_persistent = has_persistent or any(
                    b.persistent for b in item.buttons) or any(
                    sel.persistent for sel in item.selects)
            if has_persistent:
                payload = await helper._payload(
                    payload_decl, None, payload_decl.line)
                key = ",".join(sorted(
                    c["id"] for c in payload["components"]))
                if key not in seen:
                    seen.add(key)
                    layout_payloads.append(payload)
        else:
            for button in payload_decl.buttons:
                if button.persistent and button.id not in seen:
                    seen.add(button.id)
                    components.append(await helper._button(button))
            for select in payload_decl.selects:
                if select.persistent and select.id not in seen:
                    seen.add(select.id)
                    components.append(await helper._select(select))
    # 💡 容量（5行）を超える分は複数のViewへ分けて登録する
    for group in split_persistent_components(components):
        try:
            ctx.client.add_view(ctx.SabaView({
                "content": "", "embeds": [], "components": group,
                "timeout": None, "owner_only": False, "pages": []}))
        except Exception as exc:
            log_message(
                "error",
                "永続部品の一部を登録できませんでした"
                f"（{type(exc).__name__}）。")
    for payload in layout_payloads:
        try:
            ctx.client.add_view(ctx.SabaLayoutView(payload))
        except Exception as exc:
            log_message(
                "error",
                "永続レイアウトの一部を登録できませんでした"
                f"（{type(exc).__name__}）。")


async def run_schedule_once(ctx: BotContext, decl: ast.ScheduleDecl) -> None:
    if decl.per_guild:
        guilds = list(ctx.client.guilds)
        if not guilds:
            log_message(
                "warn",
                f"schedule {decl.name}: 参加中のサーバーが"
                "ありません。")
            return
        for guild in guilds:
            if not ctx._bot_has_permissions(
                    guild,
                    decl.permissions + decl.bot_permissions):
                log_message(
                    "warn",
                    f"schedule {decl.name}: Botに必要な権限が"
                    "ありません。")
                continue
            runtime = Runtime(
                ctx.program, ctx.LogAdapter(guild=guild),
                {"guild": _GuildView(guild), "bot": ctx.bot_info},
                "schedule", store=ctx.store_backend,
                shared_store=ctx.shared_store_backend)
            try:
                await runtime.run_body(decl.body)
            except SabaError as exc:
                await ctx.report_error(f"schedule {decl.name}", exc)
    else:
        runtime = Runtime(
            ctx.program, ctx.LogAdapter(), {"bot": ctx.bot_info},
            "schedule_global", store=ctx.store_backend,
            shared_store=ctx.shared_store_backend)
        try:
            await runtime.run_body(decl.body)
        except SabaError as exc:
            await ctx.report_error(f"schedule {decl.name}", exc)


async def schedule_loop(ctx: BotContext, decl: ast.ScheduleDecl) -> None:
    # 💡 取りこぼした分は再実行せず、次回から数える
    while True:
        now = datetime.now(timezone.utc)
        delay = (next_run(now, decl) - now).total_seconds()
        await asyncio.sleep(max(delay, 0.0))
        try:
            await ctx.run_schedule_once(decl)
        except Exception as exc:  # 💡 落ちても次回は続ける
            await ctx.report_error(f"schedule {decl.name}", exc)


def start_schedules(ctx: BotContext, restart: bool = False) -> None:
    if ctx._schedules_started and not restart:
        return
    for task in ctx._schedule_tasks:
        task.cancel()
    ctx._schedule_tasks.clear()
    ctx._schedules_started = True
    for decl in ctx.program.schedules:
        ctx._schedule_tasks.append(
            asyncio.create_task(ctx.schedule_loop(decl)))


# 📌 リマインダー（遅延実行）
async def run_reminder_once(ctx: BotContext, record: dict[str, Any]) -> None:
    decl = next((d for d in ctx.program.reminders
                 if d.name == record["name"]), None)
    if decl is None:
        log_message(
            "warn",
            f"reminder {record['name']} が宣言されていない"
            "ため実行しませんでした。")
        return
    guild = None
    if record.get("guild_id"):
        guild = ctx.client.get_guild(int(record["guild_id"]))
        if guild is None:
            try:
                guild = await ctx.client.fetch_guild(
                    int(record["guild_id"]))
            except Exception as exc:
                log_message(
                    "debug",
                    "reminder のサーバーを取得できませんでした"
                    f"（{type(exc).__name__}）。")
                guild = None
    channel = None
    if record.get("channel_id"):
        channel = ctx.client.get_channel(int(record["channel_id"]))
        if channel is None:
            try:
                channel = await ctx.client.fetch_channel(
                    int(record["channel_id"]))
            except Exception as exc:
                log_message(
                    "debug",
                    "reminder のチャンネルを取得できませんでした"
                    f"（{type(exc).__name__}）。")
                channel = None
    if record.get("channel_id") and channel is None:
        log_message(
            "warn",
            f"reminder {decl.name}: 送信先チャンネルが"
            "見つからないため実行しませんでした。")
        return
    member = None
    if guild is not None and record.get("member_id"):
        member = guild.get_member(int(record["member_id"]))
        if member is None:
            try:
                member = await guild.fetch_member(
                    int(record["member_id"]))
            except Exception as exc:
                log_message(
                    "debug",
                    "reminder のメンバーを取得できませんでした"
                    f"（{type(exc).__name__}）。")
                member = None
    if guild is not None and not ctx._bot_has_permissions(
            guild, decl.permissions + decl.bot_permissions):
        log_message(
            "warn",
            f"reminder {decl.name}: Botに必要な権限が"
            "ありません。")
        return
    context: dict[str, Any] = {"bot": ctx.bot_info}
    if guild is not None:
        context["guild"] = _GuildView(guild)
    if channel is not None:
        context["channel"] = _ChannelView(channel)
    if member is not None:
        member_view = _MemberView(member)
        context["member"] = member_view
        context["author"] = member_view
    for _key, _value in (record.get("payload") or {}).items():
        if _key not in ("bot", "guild", "channel", "member",
                        "author", "voice"):
            context[_key] = _value
    runtime = Runtime(
        ctx.program, ctx.LogAdapter(guild=guild), context, "reminder",
        store=ctx.store_backend,
        shared_store=ctx.shared_store_backend)
    try:
        await runtime.run_body(decl.body)
    except SabaError as exc:
        await ctx.report_error(f"reminder {decl.name}", exc)


async def reminder_loop(ctx: BotContext) -> None:
    # 💡 期限切れは起動直後に1回だけ実行し、以後は近い順に待つ
    while True:
        try:
            now = datetime.now(timezone.utc).timestamp()
            # 💡 SQLiteの競合待ちでループを止めない
            claimed = await ctx.store_backend.run_async(
                ctx.store_backend.claim_due_reminders, now)
            for record in claimed:
                await ctx.run_reminder_once(record)
            pending = await ctx.store_backend.run_async(
                ctx.store_backend.list_reminders, limit=1)
            if pending:
                delay = max(
                    float(pending[0]["due_at"]) - now, 0.1)
                await asyncio.sleep(min(delay, 30.0))
            else:
                await asyncio.sleep(5.0)
        except asyncio.CancelledError:
            raise
        except Exception as exc:
            await ctx.report_error("reminder", exc)
            await asyncio.sleep(5.0)


def start_reminders(ctx: BotContext, restart: bool = False) -> None:
    if ctx._reminder_task is not None and not restart:
        return
    if ctx._reminder_task is not None:
        ctx._reminder_task.cancel()
    ctx._reminder_task = asyncio.create_task(ctx.reminder_loop())


# 📌 ホットリロード（--watch）
async def adopt_reloaded(ctx: BotContext, candidate: ast.Program) -> None:
    assert candidate.bot is not None
    # 💡 保存先の用意と定義検査が通るまでは旧版で動き続ける
    if needs_private_store(candidate) and isinstance(
            ctx.store_backend, MemoryStore):
        ctx.store_backend = SqliteStore(ctx.resolved_store_path)
    if has_shared_store(candidate):
        if ctx.shared_store_backend is None:
            if not ctx.resolved_shared_store_path:
                raise SabaError(
                    "共有store（shared の項目・共有履歴・"
                    "env override）の保存先が指定されていません。"
                    "--shared-store か"
                    f"環境変数 {SHARED_STORE_ENV} で指定して"
                    "ください。")
            ctx.shared_store_backend = SqliteStore(
                ctx.resolved_shared_store_path)
        ctx.shared_store_backend.register_shared_schema(
            candidate.stores, candidate.filename,
            histories=candidate.histories)
    ctx.program = candidate
    ctx.bot_decl = candidate.bot
    resolve_commands(ctx.program)
    ctx.cooldowns = CooldownTracker()
    ctx.bot_info.name = ctx.bot_decl.name
    ctx.bot_info.timezone = ctx.bot_decl.timezone_name
    # 💡 コマンドを登録し直して同期する
    ctx.client.tree.clear_commands(guild=None)
    for guild_id in sync_plan(ctx.program)["guilds"]:
        ctx.client.tree.clear_commands(
            guild=ctx.discord.Object(id=int(guild_id)))
    ctx.register_commands()
    await ctx.sync_commands()
    ctx._persistent_registered = False
    await ctx.register_persistent()
    ctx.start_schedules(restart=True)
    ctx.start_reminders(restart=True)
    try:
        await ctx.apply_declared_presence()
    except Exception as exc:
        await ctx.report_error("presence", exc)
    log_message(
        "info",
        "ソースの変更を読み直しました"
        f"（{len(ctx.program.source_files)} ファイル）。")


async def watch_loop(ctx: BotContext) -> None:
    entry = ctx.program.entry_file or ctx.program.filename
    if not entry:
        log_message(
            "warn",
            "--watch はファイルから読み込んだ場合だけ"
            "使えます。")
        return
    reloader = ProgramReloader(entry)
    reloader.program = ctx.program
    reloader._stamps = ProgramReloader._current_stamps(ctx.program)
    log_message("info", "ホットリロードの監視を始めました。")
    while True:
        await asyncio.sleep(1.0)
        try:
            candidate = await asyncio.to_thread(
                reloader.check_changed)
        except SabaError as exc:
            # 💡 壊れた版は採用せず、前の版で動き続ける
            await ctx.report_error("hot reload", exc)
            reloader.mark_seen()
            continue
        except Exception as exc:
            await ctx.report_error("hot reload", exc)
            reloader.mark_seen()
            continue
        if candidate is not None:
            try:
                await ctx.adopt_reloaded(candidate)
            except Exception as exc:
                await ctx.report_error("hot reload", exc)


def start_watch(ctx: BotContext) -> None:
    if not ctx.watch or ctx._watch_task is not None:
        return
    ctx._watch_task = asyncio.create_task(ctx.watch_loop())


async def _dispatch_playback_end(ctx: BotContext, guild: Any,
                                 track: dict[str, Any]) -> None:
    await ctx.dispatch_event(
        "playback_end",
        {"guild": _GuildView(guild),
         "track": SimpleNamespace(title=track["title"],
                                  kind=track["kind"])},
        ctx.LogAdapter(guild=guild), guild)


async def _dispatch_recording_end(ctx: BotContext, 
        guild: Any, recording: Recording,
        transcript: Transcript | None) -> None:
    guild_view = _GuildView(guild)
    await ctx.dispatch_event(
        "recording_end",
        {"guild": guild_view, "recording": recording,
         "channel": recording.channel},
        ctx.LogAdapter(guild=guild), guild)
    if transcript is not None:
        await ctx.dispatch_event(
            "transcription",
            {"guild": guild_view, "transcript": transcript,
             "channel": recording.channel},
            ctx.LogAdapter(guild=guild), guild)


async def apply_declared_presence(ctx: BotContext) -> None:
    if ctx.bot_decl.presence_status:
        await ctx.LogAdapter().set_presence(
            ctx.bot_decl.presence_status, ctx.bot_decl.presence_activity,
            ctx.bot_decl.presence_text, ctx.bot_decl.presence_url)
