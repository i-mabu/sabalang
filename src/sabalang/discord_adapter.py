# 📌 実Discord接続
"""discord.py を使う実接続。任意依存として分離する。

部品は役割ごとに分け、共有状態は BotContext 経由で渡す。

- discord_views: 表示用ビューと共通部品（ここから再公開）
- discord_context: 共有状態とエラー通知
- discord_payload: 埋め込み・部品・モーダルの組み立て
- discord_adapters: 送信アダプタ
- discord_moderation: サーバー管理操作（種類別ミックスイン）
- discord_events: イベント処理
- discord_commands: コマンド登録・同期・実行
- discord_schedules: 定期実行・リマインダー・再読み込み

このモジュールは run_bot の組み立てだけを持つ。
"""

import os
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .commands import CooldownTracker, resolve_commands
from .discord_adapters import make_adapter_classes
# 💡 部品関数は _PART_FUNCTIONS の名前で束縛するため直接参照しない
from .discord_commands import (  # noqa: F401
    allowed_contexts,
    allowed_installs,
    build_group,
    build_slash_command,
    customize_params,
    execute_interaction,
    interaction_context,
    interaction_install,
    localized,
    make_callback,
    make_context_callback,
    make_translator_class,
    make_type_map,
    register_autocomplete,
    register_commands,
    sync_commands,
)
# 💡 部品関数は _PART_FUNCTIONS の名前で束縛するため直接参照しない
from .discord_context import (  # noqa: F401
    BotContext,
    make_client_class,
    notify_text,
    report_error,
)
# 💡 部品関数は _PART_FUNCTIONS の名前で束縛するため直接参照しない
from .discord_events import (  # noqa: F401
    dispatch_event,
    dispatch_prefix,
    on_message,
    register_events,
)
# 💡 部品関数は _PART_FUNCTIONS の名前で束縛するため直接参照しない
from .discord_payload import (  # noqa: F401
    _bot_has_permissions,
    _dispatch_component_locked,
    _scheduled_context,
    _thread_member_view,
    build_allowed_mentions,
    build_embed,
    build_files,
    build_modal,
    build_poll,
    build_stickers,
    convert_prefix_value,
    dispatch_component,
    edit_kwargs,
    make_button,
    make_select,
    make_view,
    make_view_classes,
    option_problem,
    payload_kwargs,
    wrap_selected,
)
# 💡 部品関数は _PART_FUNCTIONS の名前で束縛するため直接参照しない
from .discord_schedules import (  # noqa: F401
    _dispatch_playback_end,
    _dispatch_recording_end,
    adopt_reloaded,
    apply_declared_presence,
    register_persistent,
    reminder_loop,
    run_reminder_once,
    run_schedule_once,
    schedule_loop,
    start_reminders,
    start_schedules,
    start_watch,
    watch_loop,
)
# 💡 互換維持: ビューと共通部品はここからも読めるようにする
from .discord_views import (  # noqa: F401
    INTENT_MAP,
    ComponentLock,
    _AttachmentView,
    _AuditLogEntryView,
    _AutoModExecutionView,
    _AutoModRuleView,
    _BotInfo,
    _ChannelView,
    _ComponentView,
    _EmojiView,
    _ForumTagView,
    _GuildView,
    _InteractionView,
    _InviteView,
    _MemberView,
    _MentionableView,
    _MessageView,
    _PollView,
    _PresenceView,
    _ReactionView,
    _RoleView,
    _ScheduledEventView,
    _SoundboardSoundView,
    _StageInstanceView,
    _StickerView,
    _ThreadView,
    _VoiceStateView,
    _WebhookView,
    _activity_text,
    _apply_intents,
    _asset_url,
    _install_dave_decrypt_shim,
    _is_unknown_interaction,
    _iso,
    _permission_names,
    _read_file_or_error,
    _silent_kwargs,
    _unwrap,
    _view_kwargs,
    _voice_connect_error,
    _write_file_or_error,
    split_persistent_components,
)
from .errors import SabaError
from .logbook import configure_logging, log_message
from .ops import ErrorNotifier
from .store import (
    SHARED_STORE_ENV,
    MemoryStore,
    SqliteStore,
    has_shared_store,
    needs_private_store,
)
from .tts import TextToSpeech
from .voice_manager import VoiceManager

# 📌 ctxへ束縛する部品関数（名前と処理関数の対応）
_PART_FUNCTIONS = (
    "notify_text", "report_error", "build_embed",
    "build_allowed_mentions", "build_poll", "build_files",
    "build_stickers", "payload_kwargs", "edit_kwargs",
    "dispatch_component", "_dispatch_component_locked",
    "wrap_selected", "make_button", "make_select", "make_view",
    "build_modal", "register_persistent", "run_schedule_once",
    "schedule_loop", "start_schedules", "run_reminder_once",
    "reminder_loop", "start_reminders", "adopt_reloaded",
    "watch_loop", "start_watch", "_dispatch_playback_end",
    "_dispatch_recording_end", "apply_declared_presence",
    "dispatch_prefix", "convert_prefix_value", "option_problem",
    "_bot_has_permissions", "dispatch_event", "_thread_member_view",
    "_scheduled_context", "localized", "sync_commands",
    "allowed_contexts", "allowed_installs", "interaction_context",
    "interaction_install", "execute_interaction", "make_callback",
    "customize_params", "register_autocomplete",
    "build_slash_command", "build_group", "make_context_callback",
    "register_commands", "on_message",
)


# 📌 部品の束縛
def _bind_parts(ctx: BotContext) -> None:
    """部品関数へ ctx を束縛し、クラス部品を生成する。"""
    for name in _PART_FUNCTIONS:
        ctx.bind(name, globals()[name])
    ctx.SabaView, ctx.SabaLayoutView = make_view_classes(ctx)
    (ctx.MessageAdapter, ctx.InteractionAdapter,
     ctx.LogAdapter) = make_adapter_classes(ctx)
    ctx.SabaTranslator = make_translator_class(ctx)
    ctx.type_map = make_type_map(ctx)


# 📌 実行
def run_bot(program: ast.Program, token: str,
            store_path: str | None = None,
            shared_store_path: str | None = None,
            sync_only: bool = False,
            watch: bool = False,
            log_level: str | None = None,
            log_format: str | None = None) -> None:
    """実Discordへ接続して Bot を動かす。"""
    # 💡 設定の不備（共有storeの保存先未指定など）は、接続用
    # ライブラリの読み込みより先に分かる形にする
    assert program.bot is not None
    bot_decl = program.bot
    resolve_commands(program)
    cooldowns = CooldownTracker()

    # 💡 ロギング（CLI指定 > 環境変数 > bot宣言）
    log_env = dict(os.environ)
    if log_level:
        log_env["SABA_LOG_LEVEL"] = log_level
    if log_format:
        log_env["SABA_LOG_FORMAT"] = log_format
    configure_logging(bot_decl.log_level, bot_decl.log_format,
                      env=log_env)

    # 💡 store とリマインダーは SQLite へ永続化する
    resolved_store_path = (
        store_path or os.environ.get("SABA_STORE_PATH")
        or "sabalang-store.db")
    if needs_private_store(program):
        store_backend: Any = SqliteStore(resolved_store_path)
    else:
        store_backend = MemoryStore()
    # 💡 共有storeは明示opt-in。shared の項目・共有履歴・
    # env override があるのに保存先が無ければ、黙ってBot専用
    # ファイルへ入れず起動エラーにする
    resolved_shared_store_path = (
        shared_store_path or os.environ.get(SHARED_STORE_ENV) or "")
    shared_store_backend: Any = None
    if has_shared_store(program) and (
            resolved_shared_store_path or not sync_only):
        if not resolved_shared_store_path:
            store_backend.close()
            raise SabaError(
                "共有store（shared の項目・共有履歴・"
                "env override）の保存先が指定されていません。"
                "--shared-store か環境変数 "
                f"{SHARED_STORE_ENV} で、共有するBot全員に同じ"
                "SQLiteファイルを指定してください。")
        shared_store_backend = SqliteStore(resolved_shared_store_path)
        try:
            # 💡 型と default / limit の食い違いは起動時に分かる形にする
            shared_store_backend.register_shared_schema(
                program.stores, program.filename,
                histories=program.histories)
        except BaseException:
            shared_store_backend.close()
            store_backend.close()
            raise
    if bot_decl.reminder_restart == "skip":
        dropped = store_backend.drop_overdue_reminders(
            datetime.now(timezone.utc).timestamp())
        if dropped:
            log_message(
                "warn",
                f"期限切れリマインダー {dropped} 件を"
                "reminder_restart skip のため実行しませんでした。")

    try:
        import discord
        from discord import app_commands
    except ImportError as exc:
        store_backend.close()
        if shared_store_backend is not None:
            shared_store_backend.close()
        raise SabaError(
            "discord.py が入っていません。"
            "pip install 'sabalang[discord]' で入れてください。"
        ) from exc

    intents = discord.Intents.none()
    _apply_intents(intents, bot_decl.intents)

    # 💡 シャーディング（環境変数で配置ごとに上書きできる）
    shard_mode = bot_decl.shard_mode
    shard_count = bot_decl.shard_count
    shard_ids = list(bot_decl.shard_ids)
    env_count = os.environ.get("SABA_SHARD_COUNT", "").strip()
    env_ids = os.environ.get("SABA_SHARD_IDS", "").strip()
    if env_count or env_ids:
        shard_mode = shard_mode or "manual"
        if env_count:
            if not env_count.isdigit() or not (
                    1 <= int(env_count) <= 1024):
                raise SabaError(
                    "SABA_SHARD_COUNT は1〜1024の整数に"
                    "してください。")
            shard_count = int(env_count)
        if env_ids:
            try:
                shard_ids = [int(part) for part in
                             env_ids.split(",") if part.strip()]
            except ValueError:
                raise SabaError(
                    "SABA_SHARD_IDS は 0,1 のような整数の並びに"
                    "してください。") from None
    if shard_ids and shard_count is None:
        raise SabaError(
            "sharding ids を使う場合は count も必要です"
            "（全体のシャード数）。")
    if shard_count is not None and any(
            shard_id < 0 or shard_id >= shard_count
            for shard_id in shard_ids):
        raise SabaError(
            "sharding ids は0以上、count 未満にしてください。")
    client_base = (
        discord.AutoShardedClient if shard_mode else discord.Client)

    ctx = BotContext(
        program=program, bot_decl=bot_decl, token=token,
        sync_only=sync_only, watch=watch, discord=discord,
        app_commands=app_commands, client_base=client_base,
        intents=intents, shard_mode=shard_mode,
        shard_count=shard_count, shard_ids=list(shard_ids),
        cooldowns=cooldowns, store_backend=store_backend,
        shared_store_backend=shared_store_backend,
        resolved_store_path=resolved_store_path,
        resolved_shared_store_path=resolved_shared_store_path)
    _bind_parts(ctx)

    client = make_client_class(ctx)()
    ctx.client = client
    ctx.component_lock = ComponentLock()
    bot_info = _BotInfo(bot_decl.name)
    bot_info.client = client
    bot_info.timezone = bot_decl.timezone_name
    bot_info.shard_count = shard_count or 1
    bot_info.shard_ids = list(shard_ids)
    ctx.bot_info = bot_info
    if shard_mode:
        log_message(
            "info",
            f"シャーディング {shard_mode} "
            f"count={shard_count} ids={shard_ids} で接続します。")
    # 💡 エラー通知先は環境変数だけ。同じ通知は60秒に1回まで
    ctx.notifier = ErrorNotifier.from_env()

    # 📌 音声接続と再生キュー（サーバーごと）
    ctx.tts_engine = TextToSpeech.from_env()
    audio_base_text = os.environ.get("SABA_AUDIO_DIR", "").strip()
    if audio_base_text:
        audio_base = Path(audio_base_text).expanduser().resolve()
    elif program.filename:
        audio_base = Path(program.filename).resolve().parent
    else:
        audio_base = Path.cwd().resolve()
    ctx.audio_base = audio_base

    # 💡 音声接続の実体は voice_manager.VoiceManager（サイドカーと共通）。
    # 💡 DAVE復号補助とエラー案内はここから渡す
    ctx.voice_manager = VoiceManager(
        client=client, discord_module=discord,
        tts_engine=ctx.tts_engine, audio_base=audio_base,
        report_error=ctx.report_error, channel_view=_ChannelView,
        unwrap=_unwrap,
        install_dave_shim=_install_dave_decrypt_shim,
        connect_error=_voice_connect_error)
    ctx.voice_manager.on_track_end = ctx._dispatch_playback_end
    ctx.voice_manager.on_recording_end = ctx._dispatch_recording_end

    register_events(ctx)
    ctx.register_commands()

    try:
        client.run(token)
    except discord.LoginFailure as exc:
        raise SabaError(
            "Discordへログインできませんでした。DISCORD_TOKEN が"
            "正しいか、開発者ポータルでトークンを再発行して"
            "いないか確認してください。トークンの値は表示しません。"
        ) from exc
    except discord.PrivilegedIntentsRequired as exc:
        raise SabaError(
            "特権intentが開発者ポータルで有効になっていません。"
            "message_content / guild_members など、bot宣言で"
            "使っているintentをポータル側でも有効化してください。"
            "saba doctor でも確認できます。"
        ) from exc
    except (OSError, TimeoutError) as exc:
        # 💡 DNS失敗など接続そのものの失敗も生の例外で落とさない
        raise SabaError(
            "Discordへ接続できませんでした。ネットワークやDNS、"
            "プロキシの設定を確認してからもう一度試してください。"
        ) from exc
    finally:
        # 💡 ホットリロードで差し替わった保存先も閉じる
        ctx.store_backend.close()
        if ctx.shared_store_backend is not None:
            ctx.shared_store_backend.close()
