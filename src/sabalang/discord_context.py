# 📌 実Discord接続の共有状態
"""run_bot の各部品が共有する状態（BotContext）と通知。

以前は run_bot のクロージャ変数だったものを、明示的な
コンテキストオブジェクトへ移した。ホットリロードで
program 等が差し替わるため、各部品は ctx 経由で読む。
"""

import sys
from dataclasses import dataclass, field
from functools import partial
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .logbook import log_message
from .ops import format_error_notice


# 📌 共有状態
@dataclass
class BotContext:
    """実接続1回分の共有状態。部品関数はこれを受け取る。"""

    program: ast.Program
    bot_decl: Any
    token: str = ""
    sync_only: bool = False
    watch: bool = False
    discord: Any = None
    app_commands: Any = None
    client: Any = None
    client_base: Any = None
    intents: Any = None
    shard_mode: Any = None
    shard_count: Any = None
    shard_ids: list = field(default_factory=list)
    cooldowns: Any = None
    component_lock: Any = None
    bot_info: Any = None
    notifier: Any = None
    store_backend: Any = None
    shared_store_backend: Any = None
    resolved_store_path: str = ""
    resolved_shared_store_path: str = ""
    tts_engine: Any = None
    audio_base: Any = None
    voice_manager: Any = None
    type_map: dict = field(default_factory=dict)
    # 💡 部品関数・クラス（run_bot が束縛して入れる）
    notify_text: Any = None
    report_error: Any = None
    build_embed: Any = None
    build_allowed_mentions: Any = None
    build_poll: Any = None
    build_files: Any = None
    build_stickers: Any = None
    payload_kwargs: Any = None
    edit_kwargs: Any = None
    dispatch_component: Any = None
    _dispatch_component_locked: Any = None
    wrap_selected: Any = None
    make_button: Any = None
    make_select: Any = None
    SabaView: Any = None
    SabaLayoutView: Any = None
    make_view: Any = None
    build_modal: Any = None
    MessageAdapter: Any = None
    InteractionAdapter: Any = None
    LogAdapter: Any = None
    register_persistent: Any = None
    run_schedule_once: Any = None
    schedule_loop: Any = None
    start_schedules: Any = None
    run_reminder_once: Any = None
    reminder_loop: Any = None
    start_reminders: Any = None
    adopt_reloaded: Any = None
    watch_loop: Any = None
    start_watch: Any = None
    _dispatch_playback_end: Any = None
    _dispatch_recording_end: Any = None
    apply_declared_presence: Any = None
    dispatch_prefix: Any = None
    convert_prefix_value: Any = None
    option_problem: Any = None
    _bot_has_permissions: Any = None
    dispatch_event: Any = None
    _thread_member_view: Any = None
    _scheduled_context: Any = None
    localized: Any = None
    SabaTranslator: Any = None
    sync_commands: Any = None
    allowed_contexts: Any = None
    allowed_installs: Any = None
    interaction_context: Any = None
    interaction_install: Any = None
    execute_interaction: Any = None
    make_callback: Any = None
    customize_params: Any = None
    register_autocomplete: Any = None
    build_slash_command: Any = None
    build_group: Any = None
    make_context_callback: Any = None
    register_commands: Any = None
    # 💡 実行中の状態
    _ready_count: int = 0
    _disconnect_count: int = 0
    _reconnect_count: int = 0
    _persistent_registered: bool = False
    _schedules_started: bool = False
    _schedule_tasks: list = field(default_factory=list)
    _reminder_task: Any = None
    _watch_task: Any = None

    def bind(self, name: str, func: Any) -> None:
        """部品関数へ ctx を束縛して属性へ入れる。"""
        setattr(self, name, partial(func, self))


async def notify_text(ctx, key: str, text: str) -> None:
    if not ctx.notifier.should_notify(key):
        return
    channel = ctx.client.get_channel(int(ctx.notifier.channel_id))
    if channel is None:
        try:
            channel = await ctx.client.fetch_channel(
                int(ctx.notifier.channel_id))
        except Exception as exc:
            print("エラー通知先チャンネルへ送れませんでした"
                  f"（{type(exc).__name__}）。"
                  "SABA_ERROR_CHANNEL_ID と、Botの閲覧・送信"
                  "権限を確認してください。", file=sys.stderr)
            return
    try:
        await channel.send(
            text[:1900],
            allowed_mentions=ctx.discord.AllowedMentions.none())
    except Exception as exc:
        print("エラー通知先チャンネルへ送れませんでした"
              f"（{type(exc).__name__}）。"
              "Botの送信権限を確認してください。", file=sys.stderr)


async def report_error(ctx, label: str, exc: BaseException) -> None:
    text = (exc.format() if isinstance(exc, SabaError)
            else f"{type(exc).__name__}: {exc}")
    log_message("error", f"エラー（{label}）: {text}")
    await ctx.notify_text(f"{label}:{text}",
                      format_error_notice(label, text))


# 📌 クライアント生成
def make_client_class(ctx: BotContext) -> Any:
    """discord.py の Client（シャーディング対応）を作る。"""
    class SabaClient(ctx.client_base):  # type: ignore[valid-type,misc]
        def __init__(self) -> None:
            kwargs: dict[str, Any] = {"intents": ctx.intents}
            if ctx.shard_mode:
                if ctx.shard_count is not None:
                    kwargs["shard_count"] = ctx.shard_count
                if ctx.shard_ids:
                    kwargs["shard_ids"] = ctx.shard_ids
            super().__init__(**kwargs)
            self.tree = ctx.app_commands.CommandTree(self)

        async def setup_hook(self) -> None:
            try:
                await ctx.sync_commands()
            except Exception as exc:
                if ctx.sync_only:
                    raise
                # 💡 同期に失敗してもBot自体は起動を続ける
                log_message(
                    "error",
                    "コマンド同期に失敗しましたが起動を続けます"
                    f"（{type(exc).__name__}）。権限と招待URLの"
                    "scopeを確認し、saba sync で再同期してください。")
            if ctx.sync_only:
                await self.close()
    return SabaClient
