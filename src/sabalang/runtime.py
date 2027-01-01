# 📌 実行部
"""構文木の評価。Discord への送信はアダプタへ委ねる。"""

import fnmatch
import inspect
import logging
import math
import os
import random
import re
from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from typing import Any

from . import ast_nodes as ast
from .commands import (
    ACTIVITY_TYPES,
    AUDIT_LOG_ACTIONS,
    AUTOMOD_ACTION_TYPES,
    AUTOMOD_EVENT_TYPES,
    AUTOMOD_PRESETS,
    AUTOMOD_TRIGGER_TYPES,
    GUILD_CONTENT_FILTERS,
    GUILD_NOTIFICATION_LEVELS,
    FORUM_LAYOUTS,
    FORUM_SORT_ORDERS,
    GUILD_VERIFICATION_LEVELS,
    LOCALES,
    PERMISSION_NAMES,
    PRESENCE_STATUSES,
    SCHEDULED_EVENT_ENTITY_TYPES,
    SCHEDULED_EVENT_PRIVACY_LEVELS,
    STAGE_PRIVACY_LEVELS,
    SYSTEM_CHANNEL_FLAGS,
    THREAD_AUTO_ARCHIVE_MINUTES,
)
from .env_config import (
    ENV_OVERRIDE_ITEM_LIMIT,
    ENV_OVERRIDE_LIST_LIMIT,
    ENV_OVERRIDE_VALUE_LIMIT,
    allowed_env_names,
    effective_env_list,
    env_name_problem,
    env_value,
    is_bot_owner_id,
    override_env_names,
    parse_env_list,
    resolve_owner_ids,
)
from .errors import SabaError
from .numfmt import (
    canonical_json_dumps, canonical_number_text, normalize_number)
from .media import (
    MAX_ATTACHMENT_SIZE,
    SEND_EXTENSIONS,
    LocalFile,
    extension_of,
    validate_relative_path,
)
from .extras import (
    external_decl,
    format_percent,
    replace_dict as _replace_dict,
    round_number,
    validate_external_args,
)
# 💡 音声の正規形は voice_spec が正本。本体実行系も同じ定義を使う
from .voice_spec import (
    AUDIO_EXTENSIONS,
    SPEECH_LIMIT,
    VOICE_ACTIONS as _VOICE_ACTION_NAMES,
    VOICE_QUEUE_LIMIT,
    clean_speech_text,
    sanitize_mentions,
    split_speech,
)
from .scheduling import load_timezone
from .store import SHARED_STORE_ENV, MemoryStore, StoreScopeView

_MISSING = object()


# 📌 await可能判定（inspect.isawaitableより軽い経路）
def _awaitable(value: Any) -> bool:
    return hasattr(value, "__await__")


# 📌 音声操作
VOICE_ACTIONS = set(_VOICE_ACTION_NAMES)


def to_text(value: Any) -> str:
    """値を表示用文字列へ変換する。"""
    if type(value) is str:
        return value
    if isinstance(value, list):
        return "、".join(to_text(item) for item in value)
    if isinstance(value, dict):
        return "、".join(
            f"{key}: {to_text(item)}" for key, item in value.items())
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return ""
    if isinstance(value, (int, float)):
        return canonical_number_text(normalize_number(value))
    mention = getattr(value, "mention", None)
    if isinstance(mention, str) and mention:
        return mention
    name = getattr(value, "name", None)
    if isinstance(name, str) and name:
        return name
    return str(value)


# 💡 受信した埋め込みを、送信時の書き方と同じ名前のレコードにする
def embed_record(data: Any) -> dict[str, Any]:
    """埋め込み1件を初心者向けの平らなレコードへそろえる。

    色は送信時と同じ ``#RRGGBB``、無い項目は空文字・0・空リストで
    返し、読む側で存在確認をしなくてよい形にする。入れ子形式
    （footer.text 等）と平らな形式（footer 等）のどちらも受ける。
    """
    source = data if isinstance(data, dict) else {}

    # 💡 文字列項目はNoneを空文字へそろえる
    def text(key: str, nested: str = "", sub: str = "") -> str:
        value = source.get(key)
        if (value is None or isinstance(value, dict)) and nested:
            holder = source.get(nested)
            if isinstance(holder, dict):
                value = holder.get(sub or key)
        if value is None or isinstance(value, (dict, list)):
            return ""
        return str(value)

    # 💡 色は数値でも #RRGGBB でも同じ表記へそろえる
    raw_color = source.get("color", source.get("colour"))
    if isinstance(raw_color, bool) or raw_color is None:
        color = ""
    elif isinstance(raw_color, (int, float)):
        color = f"#{int(raw_color) & 0xFFFFFF:06X}"
    else:
        color_text = str(raw_color).strip()
        if re.fullmatch(r"#?[0-9A-Fa-f]{6}", color_text):
            color = "#" + color_text.lstrip("#").upper()
        else:
            # 💡 discord.pyのColour等はvalue属性から読む
            value = getattr(raw_color, "value", None)
            color = (f"#{int(value) & 0xFFFFFF:06X}"
                     if isinstance(value, int) else "")

    # 💡 画像・サムネイルの大きさは数値で返す（無ければ0）
    def number(key: str, nested: str, sub: str) -> int:
        value = source.get(key)
        if value is None:
            holder = source.get(nested)
            if isinstance(holder, dict):
                value = holder.get(sub)
        try:
            return int(value) if value is not None else 0
        except (TypeError, ValueError):
            return 0

    fields = []
    raw_fields = source.get("fields")
    if isinstance(raw_fields, list):
        for item in raw_fields:
            if isinstance(item, dict):
                fields.append({
                    "name": str(item.get("name") or ""),
                    "value": str(item.get("value") or ""),
                    "inline": bool(item.get("inline")),
                })
    timestamp = source.get("timestamp")
    if timestamp is None:
        timestamp_text = ""
    elif hasattr(timestamp, "isoformat"):
        timestamp_text = str(timestamp.isoformat())
    else:
        timestamp_text = str(timestamp)
    return {
        "title": text("title"),
        "description": text("description"),
        "url": text("url"),
        "type": text("type"),
        "color": color,
        "timestamp": timestamp_text,
        "footer": text("footer", "footer", "text"),
        "footer_icon": text("footer_icon", "footer", "icon_url"),
        "author": text("author", "author", "name"),
        "author_url": text("author_url", "author", "url"),
        "author_icon": text("author_icon", "author", "icon_url"),
        "thumbnail": text("thumbnail", "thumbnail", "url"),
        "thumbnail_width": number(
            "thumbnail_width", "thumbnail", "width"),
        "thumbnail_height": number(
            "thumbnail_height", "thumbnail", "height"),
        "image": text("image", "image", "url"),
        "image_width": number("image_width", "image", "width"),
        "image_height": number("image_height", "image", "height"),
        "video": text("video", "video", "url"),
        "provider": text("provider", "provider", "name"),
        "provider_url": text("provider_url", "provider", "url"),
        "fields": fields,
        "field_count": len(fields),
    }


@dataclass(slots=True)
class Action:
    """送信・返信・ログの記録。"""

    kind: str  # 💡 reply / send / log / update / modal / notice / disable
    text: str = ""
    ephemeral: bool = False
    # 💡 通知なし送信（silent修飾）かどうか。既定は通知あり
    silent: bool = False
    channel: Any = None
    embeds: list[dict[str, Any]] = field(default_factory=list)
    components: list[dict[str, Any]] = field(default_factory=list)
    modal: dict[str, Any] | None = None
    payload: dict[str, Any] | None = None
    target: Any = None
    reason: str = ""
    details: dict[str, Any] = field(default_factory=dict)

    @property
    def poll(self) -> dict[str, Any] | None:
        return self.payload.get("poll") if self.payload else None

    @property
    def layout(self) -> dict[str, Any] | None:
        return self.payload.get("layout") if self.payload else None


@dataclass(slots=True)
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
    def followups(self) -> list[str]:
        return [a.text for a in self.actions if a.kind == "followup"]

    @property
    def polls(self) -> list[dict[str, Any]]:
        return [a.payload["poll"] for a in self.actions
                if a.payload and a.payload.get("poll")]

    @property
    def attachments(self) -> list[dict[str, Any]]:
        return [item for a in self.actions if a.payload
                for item in a.payload.get("attachments", [])]

    @property
    def stickers(self) -> list[Any]:
        return [item for a in self.actions if a.payload
                for item in a.payload.get("stickers", [])]

    @property
    def layouts(self) -> list[dict[str, Any]]:
        return [a.payload["layout"] for a in self.actions
                if a.payload and a.payload.get("layout")]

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
    def history_appends(self) -> list[Action]:
        return [a for a in self.actions if a.kind == "history_append"]

    @property
    def guild_leaves(self) -> list[Action]:
        return [a for a in self.actions if a.kind == "leave_guild"]

    @property
    def env_overrides(self) -> list[Action]:
        # 💡 記録には名前と操作だけが入り、値は入らない
        return [a for a in self.actions if a.kind == "env_override"]

    @property
    def reminders(self) -> list[Action]:
        return [a for a in self.actions
                if a.kind in {"reminder_scheduled",
                              "reminder_cancelled",
                              "reminder_fired"}]

    @property
    def voice_actions(self) -> list[Action]:
        return [a for a in self.actions if a.kind in VOICE_ACTIONS]

    @property
    def moderations(self) -> list[Action]:
        kinds = {
            "kick", "ban", "unban", "timeout", "remove_timeout",
            "add_role", "remove_role", "delete_role", "delete_channel",
            "rename_channel", "set_topic", "pin", "unpin",
            "delete_message", "purge_messages", "end_poll",
            "add_reaction", "remove_reaction",
            "clear_reactions", "create_role", "create_channel",
            "set_nickname", "edit_role", "edit_channel",
            "set_channel_overwrite", "clear_channel_overwrite",
            "create_invite", "delete_invite", "create_webhook",
            "delete_webhook", "edit_webhook", "send_webhook",
            "set_presence", "create_dm",
            "join_thread", "leave_thread", "add_thread_member",
            "remove_thread_member", "archive_thread",
            "unarchive_thread", "lock_thread", "unlock_thread",
            "edit_thread", "delete_thread", "add_thread_tags",
            "remove_thread_tags", "set_thread_tags", "crosspost",
            "edit_stage", "end_stage", "invite_speaker",
            "move_to_audience", "edit_scheduled_event",
            "delete_scheduled_event", "start_scheduled_event",
            "end_scheduled_event", "cancel_scheduled_event",
            "edit_automod_rule", "delete_automod_rule",
            "edit_guild", "edit_emoji", "delete_emoji",
            "edit_forum_tag", "delete_forum_tag",
            "edit_sticker", "delete_sticker",
            "edit_soundboard_sound", "delete_soundboard_sound",
            "play_soundboard_sound", "create_thread",
            "create_forum_post", "create_forum_tag", "start_stage",
            "create_scheduled_event", "fetch_audit_logs",
            "create_automod_rule", "create_emoji",
            "create_sticker", "create_soundboard_sound",
            "mute_member", "unmute_member", "deafen_member",
            "undeafen_member", "move_member", "disconnect_member",
            "remove_user_reaction", "clear_reaction",
            "edit_channel_overwrite", "sync_channel_permissions",
            "lock_channel", "unlock_channel", "send_sticker",
            "leave_guild",
            "download_attachment", "make_image", "process_image",
            "overlay_image", "frame_image", "make_quote_image",
            "transcribe_file",
            "delete_recording",
            "reaction_users",
        }
        return [a for a in self.actions if a.kind in kinds]


class VoiceView:
    """サーバーの音声状態。アダプタの voice_status へ委ねる。"""
    __slots__ = ('_adapter', '_guild')

    def __init__(self, adapter: Any, guild: Any) -> None:
        self._adapter = adapter
        self._guild = guild

    def _status(self) -> dict[str, Any]:
        func = getattr(self._adapter, "voice_status", None)
        if func is None:
            return {}
        try:
            status = func(self._guild)
        except Exception as exc:
            # 💡 音声状態が取れないときは未接続として扱う
            logging.getLogger("sabalang.runtime").debug(
                "voice_status を取得できませんでした: %s",
                type(exc).__name__)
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

    @property
    def recording(self) -> bool:
        return bool(self._status().get("recording"))

    @property
    def transcribing(self) -> bool:
        return bool(self._status().get("transcribing"))

    @property
    def listening(self) -> bool:
        return bool(self._status().get("listening"))

    @property
    def streaming(self) -> bool:
        return bool(self._status().get("streaming"))

    @property
    def stream(self) -> str:
        return str(self._status().get("stream", "") or "")


class _StopSignal(Exception):
    """stop 文による正常終了。"""


class _ReturnSignal(Exception):
    """return 文による関数からの復帰。"""

    def __init__(self, value: Any) -> None:
        self.value = value


class _BreakSignal(Exception):
    """break 文による繰り返しの終了。"""


class _ContinueSignal(Exception):
    """continue 文による次の周回への移動。"""


# 📌 繰り返しと再帰の上限
LOOP_LIMIT = 10000
CALL_DEPTH_LIMIT = 100
LIST_LIMIT = 10000
RECORD_TEXT_LIMIT = 8000


# 💡 プログラム単位の索引キャッシュ（id→(program, 索引)）。
# 参照を保持してid再利用を防ぎ、上限で全消去する
_PROGRAM_INDEX: dict[int, tuple[Any, dict[str, Any]]] = {}


def _program_index(program: Any) -> dict[str, Any]:
    key = id(program)
    cached = _PROGRAM_INDEX.get(key)
    if cached is not None and cached[0] is program:
        return cached[1]
    bot = program.bot
    index = {
        "stores": {decl.scope: decl for decl in program.stores},
        "execution_log": bool(bot is not None and bot.execution_log),
        "functions": {decl.name: decl for decl in program.functions},
    }
    if len(_PROGRAM_INDEX) >= 64:
        _PROGRAM_INDEX.clear()
    _PROGRAM_INDEX[key] = (program, index)
    return index


class Runtime:
    """1イベント分の実行を担当する。

    アダプタは reply / send / log メソッドを持ち、同期・非同期の
    どちらでもよい。非同期の場合は await する。
    """
    __slots__ = ('program', 'adapter', 'context', 'env', 'context_kind', 'result', 'store', 'shared_store', 'rng', '_call_depth', '_loop_depth', '_current_filename', '_index', '_execution_log_enabled', '_adapter_methods')

    def __init__(
        self,
        program: ast.Program,
        adapter: Any,
        context: dict[str, Any],
        context_kind: str,
        store: Any = None,
        rng: Any = None,
        shared_store: Any = None,
    ) -> None:
        self.program = program
        self.adapter = adapter
        self.context: dict[str, Any] = dict(context)
        self.env: dict[str, Any] = dict(context)
        self.context_kind = context_kind
        self.result = ExecutionResult()
        self.store = store if store is not None else MemoryStore()
        # 💡 共有store（shared の項目だけ）。未指定なら使うときに
        # 日本語エラーになる（黙ってBot専用側へ入れない）
        self.shared_store = shared_store
        # 💡 乱数はアダプタ側の rng を優先し、種で再現できるようにする
        self.rng = rng or getattr(adapter, "rng", None) or random.Random()
        self._call_depth = 0
        self._loop_depth = 0
        self._index = _program_index(program)
        self._execution_log_enabled = self._index["execution_log"]
        self._adapter_methods: dict[str, Any] = {}
        self._current_filename = program.filename
        set_context = getattr(adapter, "set_context", None)
        if set_context is not None:
            set_context(context)
        if "guild" in context:
            self.env["voice"] = VoiceView(adapter, context.get("guild"))
        self._inject_stores(context)

    # 📌 store の注入
    def _inject_stores(self, context: dict[str, Any]) -> None:
        decls = self._index["stores"]
        if not decls:
            return
        guild = context.get("guild")
        guild_id = str(getattr(guild, "id", "") or "")
        if "global" in decls:
            self.env["global_store"] = StoreScopeView(
                self.store, decls["global"], "global",
                shared_backend=self.shared_store)
        if "guild" in decls and "guild" in context:
            if guild_id:
                self.env["guild_store"] = StoreScopeView(
                    self.store, decls["guild"], guild_id,
                    shared_backend=self.shared_store)
            else:
                self.env["guild_store"] = StoreScopeView(
                    self.store, decls["guild"], "",
                    unavailable="guild_store はサーバー内だけで使えます。",
                    shared_backend=self.shared_store)
        if "member" in decls and (
                "author" in context or "member" in context):
            # 💡 実行している人を対象にする（参加イベントでは参加者）
            person = context.get("author") or context.get("member")
            person_id = str(getattr(person, "id", "") or "")
            if person_id:
                scope_id = (f"{guild_id}:{person_id}" if guild_id
                            else f"dm:{person_id}")
                self.env["member_store"] = StoreScopeView(
                    self.store, decls["member"], scope_id,
                    shared_backend=self.shared_store)
            else:
                self.env["member_store"] = StoreScopeView(
                    self.store, decls["member"], "",
                    unavailable="member_store の対象がありません。",
                    shared_backend=self.shared_store)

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
        return StoreScopeView(self.store, decl, scope_id,
                              shared_backend=self.shared_store)

    def error(self, message: str, line: int) -> SabaError:
        return SabaError(
            message, line,
            self._current_filename or self.program.filename)

    def _now_utc(self) -> datetime:
        """現在時刻（UTC）。偽Discordでは偽の時計を使う。"""
        provider = getattr(self.adapter, "clock_now", None)
        if callable(provider):
            value = provider()
            if isinstance(value, datetime):
                if value.tzinfo is None:
                    value = value.replace(tzinfo=timezone.utc)
                return value.astimezone(timezone.utc)
        return datetime.now(timezone.utc)

    def _timezone(self, name: Any, line: int) -> Any:
        """タイムゾーン名を解決する。省略時は bot 宣言の既定。"""
        text = to_text(name).strip() if name is not None else ""
        if not text:
            bot = self.program.bot
            text = bot.timezone_name if bot else "Asia/Tokyo"
        zone = load_timezone(text)
        if zone is None:
            raise self.error(
                f"知らない timezone {text} です。"
                '例: "Asia/Tokyo"', line)
        return zone, text

    def _execution_log(self, phase: str, detail: str = "") -> None:
        """実行ログ（bot宣言の execution_log enabled のときだけ）。

        本文や値は出さず、文脈・対象ID・件数だけを残す。
        """
        if not self._execution_log_enabled:
            return
        guild = self.context.get("guild")
        channel = self.context.get("channel")
        member = self.context.get("author") or self.context.get("member")
        parts = [f"execution {phase}", f"context={self.context_kind}"]
        for label, target in (("guild", guild), ("channel", channel),
                              ("member", member)):
            target_id = str(getattr(target, "id", "") or "")
            if target_id:
                parts.append(f"{label}={target_id}")
        if detail:
            parts.append(detail)
        text = " ".join(parts)
        sink = getattr(self.adapter, "execution_log", None)
        if callable(sink):
            sink(text)
        else:
            self.result.actions.append(Action(
                kind="execution_log", text=text))

    async def run_body(self, body: list[Any]) -> ExecutionResult:
        if not self._execution_log_enabled:
            # 💡 実行ログ無効時は計時・ログ組み立てを丸ごと省く
            try:
                for stmt in body:
                    await self.exec_statement(stmt)
            except (_StopSignal, _ReturnSignal):
                self.result.stopped = True
            return self.result
        import time as _time
        started = _time.monotonic()
        self._execution_log("start")
        try:
            for stmt in body:
                await self.exec_statement(stmt)
        except (_StopSignal, _ReturnSignal):
            self.result.stopped = True
        except BaseException as exc:
            elapsed_ms = int((_time.monotonic() - started) * 1000)
            self._execution_log(
                "error",
                f"elapsed_ms={elapsed_ms} "
                f"error={type(exc).__name__}")
            raise
        elapsed_ms = int((_time.monotonic() - started) * 1000)
        self._execution_log(
            "end",
            f"elapsed_ms={elapsed_ms} "
            f"actions={len(self.result.actions)}"
            + (" stopped=true" if self.result.stopped else ""))
        return self.result

    # 📌 ブロックスコープ
    _let_cache: dict[int, tuple[Any, frozenset]] = {}

    @classmethod
    def _let_names(cls, body: list[Any]) -> frozenset:
        """ブロック内で let される名前（入れ子も含む）。"""
        cached = cls._let_cache.get(id(body))
        if cached is not None and cached[0] is body:
            return cached[1]
        names: set[str] = set()
        stack = list(body)
        while stack:
            stmt = stack.pop()
            if isinstance(stmt, ast.Let):
                names.add(stmt.name)
            for attr in ("then_body", "else_body", "body",
                         "catch_body", "finally_body"):
                child = getattr(stmt, attr, None)
                if isinstance(child, list):
                    stack.extend(child)
        frozen = frozenset(names)
        if len(cls._let_cache) >= 512:
            cls._let_cache.clear()
        cls._let_cache[id(body)] = (body, frozen)
        return frozen

    async def _exec_block(self, body: list[Any]) -> None:
        """ブロックを実行する。

        ブロック内で let し直した既存の名前は、外側の値へ戻す
        （シャドーイング）。ブロックで初めて let した名前は
        従来どおり外でも使える（後方互換）。代入はそのまま残る。
        """
        shadowed = {name: self.env[name]
                    for name in self._let_names(body)
                    if name in self.env}
        try:
            for inner in body:
                await self.exec_statement(inner)
        finally:
            for name, value in shadowed.items():
                self.env[name] = value

    # 📌 文の実行
    async def exec_statement(self, stmt: Any) -> None:
        filename = getattr(stmt, "filename", None)
        if filename and filename != self._current_filename:
            self._current_filename = filename
        if type(stmt) is ast.Reply or type(stmt) is ast.Followup:
            await self._exec_reply(stmt)
        elif isinstance(stmt, ast.Let):
            self.env[stmt.name] = await self.eval_expr(stmt.value)
        elif isinstance(stmt, ast.Assign):
            await self._exec_assign(stmt)
        elif isinstance(stmt, ast.Reset):
            view = await self.eval_expr(stmt.target.target)
            if not isinstance(view, StoreScopeView):
                raise self.error(
                    "reset できるのは store の項目だけです。", stmt.line)
            value = await view.reset_field_async(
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
            await self._exec_block(body)
        elif isinstance(stmt, ast.Defer):
            self.result.actions.append(Action(
                kind="defer", ephemeral=stmt.ephemeral,
                details={"thinking": stmt.thinking}))
            await self._call_adapter(
                "defer", stmt.ephemeral, stmt.thinking, line=stmt.line)
        elif isinstance(stmt, ast.Send):
            await self._exec_send(stmt)
        elif isinstance(stmt, ast.Update):
            payload = await self._payload(
                stmt.payload, stmt.value, stmt.line, stmt.options)
            action = self._action("update", payload)
            self.result.actions.append(action)
            await self._call_adapter("update", payload, line=stmt.line)
        elif isinstance(stmt, ast.EditMessage):
            target = await self.eval_expr(stmt.target)
            if target is None:
                raise self.error(
                    "編集するメッセージがありません。", stmt.line)
            payload = await self._payload(
                stmt.payload, stmt.value, stmt.line, stmt.options)
            action = self._action("edit_message", payload, target=target)
            self.result.actions.append(action)
            await self._call_adapter(
                "edit_message", target, payload, line=stmt.line)
        elif isinstance(stmt, ast.Typing):
            channel = (await self.eval_expr(stmt.channel)
                       if stmt.channel is not None
                       else self.env.get("channel"))
            if channel is None:
                raise self.error(
                    "タイピング表示のチャンネルがありません。", stmt.line)
            self._check_channel_kind(
                channel,
                {"voice", "stage_voice", "category", "forum", "media"},
                "typing", stmt.line)
            self.result.actions.append(Action(
                kind="typing", channel=channel, target=channel))
            await self._call_adapter("typing", channel, line=stmt.line)
        elif isinstance(stmt, ast.PurgeMessages):
            channel = await self.eval_expr(stmt.channel)
            self._check_channel_kind(
                channel,
                {"voice", "stage_voice", "category", "forum", "media"},
                "purge_messages", stmt.line)
            options = await self._purge_options(stmt.options, stmt.line)
            action = Action(kind="purge_messages", channel=channel,
                            target=channel, details=dict(options))
            self.result.actions.append(action)
            deleted = await self._call_adapter(
                "purge_messages", channel, options, line=stmt.line)
            action.details["deleted_count"] = (
                int(deleted) if isinstance(deleted, (int, float))
                and not isinstance(deleted, bool) else 0)
            action.text = str(action.details["deleted_count"])
        elif isinstance(stmt, ast.ShowModal):
            modal = await self._modal_payload(
                stmt.modal_id, stmt.line, stmt.defaults)
            self.result.actions.append(Action(kind="modal", modal=modal))
            await self._call_adapter("show_modal", modal, line=stmt.line)
        elif isinstance(stmt, ast.DisableComponents):
            self.result.actions.append(Action(kind="disable"))
            await self._call_adapter("disable_components")
        elif isinstance(stmt, ast.ActionStmt):
            await self._exec_action(stmt)
        elif isinstance(stmt, ast.Return):
            value = (await self.eval_expr(stmt.value)
                     if stmt.value is not None else None)
            raise _ReturnSignal(value)
        elif isinstance(stmt, ast.Break):
            if self._loop_depth == 0:
                raise self.error(
                    "break は for / while の中だけで使えます。",
                    stmt.line)
            raise _BreakSignal()
        elif isinstance(stmt, ast.Continue):
            if self._loop_depth == 0:
                raise self.error(
                    "continue は for / while の中だけで使えます。",
                    stmt.line)
            raise _ContinueSignal()
        elif isinstance(stmt, ast.While):
            iterations = 0
            self._loop_depth += 1
            try:
                while True:
                    condition = await self.eval_expr(stmt.condition)
                    if not isinstance(condition, bool):
                        raise self.error(
                            "while の条件は真偽値にしてください。",
                            stmt.line)
                    if not condition:
                        break
                    iterations += 1
                    if iterations > LOOP_LIMIT:
                        raise self.error(
                            f"while は{LOOP_LIMIT}回までです。"
                            "条件が変わるか見直してください。",
                            stmt.line)
                    try:
                        await self._exec_block(stmt.body)
                    except _ContinueSignal:
                        continue
            except _BreakSignal:
                pass
            finally:
                self._loop_depth -= 1
        elif isinstance(stmt, ast.Try):
            try:
                try:
                    await self._exec_block(stmt.body)
                except SabaError as exc:
                    if not stmt.has_catch:
                        raise
                    if stmt.catch_name:
                        self.env[stmt.catch_name] = {
                            "message": exc.message,
                            "line": exc.line or stmt.line,
                            "filename": exc.filename or "",
                        }
                    await self._exec_block(stmt.catch_body)
            finally:
                # 💡 finally は stop / return / break でも実行する
                await self._exec_block(stmt.finally_body)
        elif isinstance(stmt, ast.Throw):
            value = await self.eval_expr(stmt.value)
            if isinstance(value, dict) and "message" in value:
                raise self.error(to_text(value["message"]), stmt.line)
            raise self.error(to_text(value), stmt.line)
        elif isinstance(stmt, ast.Remind):
            args = [await self.eval_expr(arg) for arg in stmt.args]
            if stmt.at_text is not None:
                at_value = await self.eval_expr(stmt.at_text)
                due = self._parse_datetime_value(at_value, stmt.line)
                delay = (due - self._now_utc()).total_seconds()
            else:
                delay_value = await self.eval_expr(stmt.delay_seconds)
                if not self._is_number(delay_value):
                    raise self.error(
                        "remind の遅延は数値にしてください。",
                        stmt.line)
                delay = float(delay_value)
            await self._schedule_reminder(
                stmt.name, args, None, delay, stmt.line)
        elif isinstance(stmt, ast.For):
            iterable = await self.eval_expr(stmt.iterable)
            pairs: list[tuple[Any, Any]] | None = None
            if isinstance(iterable, dict):
                pairs = list(iterable.items())
                items = [key for key, _value in pairs]
            elif isinstance(iterable, str):
                items = list(iterable)
            elif isinstance(iterable, list):
                items = list(iterable)
            else:
                raise self.error(
                    "for で回せるのはリスト・文字列・辞書です。",
                    stmt.line)
            if len(items) > LOOP_LIMIT:
                raise self.error(
                    f"for は{LOOP_LIMIT}件までです。", stmt.line)
            if stmt.value_name and pairs is None:
                # 💡 リストの {key, value} / [key, value] も受け付ける
                pairs = []
                for item in items:
                    if isinstance(item, dict) and "key" in item:
                        pairs.append((item["key"], item.get("value")))
                    elif isinstance(item, list) and len(item) == 2:
                        pairs.append((item[0], item[1]))
                    else:
                        raise self.error(
                            "for key, value で回せるのは辞書か、"
                            "key と value を持つレコードのリストです。",
                            stmt.line)
            missing = object()
            previous = self.env.get(stmt.name, missing)
            previous_value = (
                self.env.get(stmt.value_name, missing)
                if stmt.value_name else missing)
            self._loop_depth += 1
            try:
                entries = pairs if pairs is not None else [
                    (item, None) for item in items]
                for key, value in entries:
                    self.env[stmt.name] = key
                    if stmt.value_name:
                        self.env[stmt.value_name] = value
                    try:
                        await self._exec_block(stmt.body)
                    except _ContinueSignal:
                        continue
            except _BreakSignal:
                pass
            finally:
                self._loop_depth -= 1
                if previous is missing:
                    self.env.pop(stmt.name, None)
                else:
                    self.env[stmt.name] = previous
                if stmt.value_name:
                    if previous_value is missing:
                        self.env.pop(stmt.value_name, None)
                    else:
                        self.env[stmt.value_name] = previous_value
        elif isinstance(stmt, ast.ExprStmt):
            await self.eval_expr(stmt.value)
        elif isinstance(stmt, ast.Log):
            text = to_text(await self.eval_expr(stmt.value))
            level = getattr(stmt, "level", "info") or "info"
            self.result.actions.append(Action(
                kind="log", text=text, details={"level": level}))
            log_func = getattr(self.adapter, "log", None)
            if log_func is not None:
                try:
                    params = inspect.signature(log_func).parameters
                    accepts_level = (
                        len(params) >= 2
                        or any(p.kind == inspect.Parameter.VAR_POSITIONAL
                               for p in params.values()))
                except (TypeError, ValueError):
                    accepts_level = False
                if accepts_level:
                    await self._call_adapter("log", text, level)
                else:
                    await self._call_adapter("log", text)
        elif isinstance(stmt, ast.Stop):
            raise _StopSignal()
        else:  # pragma: no cover - 内部エラー
            raise self.error("知らない文です。", getattr(stmt, "line", 1))

    # 📌 チャンネル種別の事前判定
    def _check_channel_kind(self, channel: Any, forbidden: set[str],
                            what: str, line: int) -> None:
        # 💡 種別が分かる場合だけ、APIを叩く前に日本語で弾く
        raw_type = str(getattr(channel, "type", "") or "")
        kind = raw_type.rsplit(".", 1)[-1].strip().lower()
        if kind in forbidden:
            raise self.error(
                f"{what} はこのチャンネル種別（{kind}）では"
                "使えません。対象のチャンネルを確認してください。",
                line)

    # 📌 送信（戻り値は送信したメッセージ）
    async def _exec_send(self, stmt: Any) -> Any:
        channel = await self.eval_expr(stmt.channel)
        if channel is None:
            raise self.error("送信先のチャンネルがありません。", stmt.line)
        self._check_channel_kind(
            channel,
            {"voice", "stage_voice", "category", "forum", "media"},
            "send", stmt.line)
        payload = await self._payload(
            stmt.payload, stmt.value, stmt.line, stmt.options)
        action = self._action("send", payload, channel=channel)
        self.result.actions.append(action)
        sent = await self._call_adapter(
            "send", channel, payload, line=stmt.line)
        if sent is None:
            sent = payload.get("message")
        if sent is not None:
            action.target = sent
            action.details["message_id"] = str(
                getattr(sent, "id", "") or "")
        return sent

    async def _exec_reply(self, stmt: Any) -> Any:
        kind = "reply" if isinstance(stmt, ast.Reply) else "followup"
        payload = await self._payload(
            stmt.payload, stmt.value, stmt.line, stmt.options)
        action = self._action(kind, payload, ephemeral=stmt.ephemeral)
        self.result.actions.append(action)
        sent = await self._call_adapter(
            kind, payload, stmt.ephemeral, line=stmt.line)
        if sent is None:
            sent = payload.get("message")
        if sent is not None:
            action.target = sent
            action.details["message_id"] = str(
                getattr(sent, "id", "") or "")
        return sent

    # 📌 画面部品の評価
    def _action(self, kind: str, payload: dict[str, Any], **kwargs: Any) -> Action:
        # 💡 silent はpayloadからアクション記録へも写す
        kwargs.setdefault("silent", bool(payload.get("silent", False)))
        return Action(kind=kind, text=payload.get("content", ""),
                      embeds=payload.get("embeds", []),
                      components=payload.get("components", []),
                      payload=payload, **kwargs)

    async def _allowed_mentions(self, categories: list[str],
                                target_exprs: list[Any],
                                line: int) -> tuple[dict[str, Any], set[str]]:
        """メンション許可を解決する。既定は全部無効。"""
        allowed: dict[str, Any] = {
            "users": False, "roles": False, "everyone": False,
            "replied_user": False, "user_ids": [], "role_ids": [],
        }
        sanitize_allowed: set[str] = set()
        for kind in categories:
            if kind not in {"users", "roles", "everyone", "replied_user"}:
                raise self.error(
                    f"知らないメンション種別 {kind} です。", line)
            allowed[kind] = True
            if kind in {"everyone", "roles"}:
                sanitize_allowed.add(kind)
        for expr in target_exprs:
            target = await self.eval_expr(expr)
            if target is None:
                raise self.error(
                    "allow_mention の対象がありません。", line)
            target_id = str(getattr(target, "id", "") or "")
            if not target_id:
                raise self.error(
                    "allow_mention の対象が正しくありません。", line)
            kind = str(getattr(target, "kind", "") or "")
            mention = str(getattr(target, "mention", "") or "")
            if kind == "role" or mention.startswith("<@&"):
                allowed["role_ids"].append(target_id)
                sanitize_allowed.add("roles")
            else:
                allowed["user_ids"].append(target_id)
        return allowed, sanitize_allowed

    async def _resolve_emoji(self, value: Any, line: int) -> str:
        """絵文字指定を Discord へ渡せる文字列へそろえる。"""
        if value is None:
            raise self.error("絵文字がありません。", line)
        mention = str(getattr(value, "mention", "") or "")
        if mention.startswith("<"):
            return mention
        text = to_text(value).strip()
        if not text:
            raise self.error("絵文字が空です。", line)
        guild = self.env.get("guild") or self.context.get("guild")
        resolver = getattr(self.adapter, "resolve_emoji", None)
        if resolver is not None and guild is not None:
            outcome = resolver(guild, text)
            if _awaitable(outcome):
                outcome = await outcome
            return str(outcome)
        # 💡 :name: 形式はサーバーの絵文字から引く
        name = text.strip(":")
        emojis = getattr(guild, "emojis", None) or []
        for emoji in emojis:
            if str(getattr(emoji, "name", "")) == name:
                return str(getattr(emoji, "mention", text))
        if text.startswith(":") and text.endswith(":"):
            raise self.error(
                f"カスタム絵文字 {name} が見つかりません。"
                "list_emojis で確認してください。", line)
        return text

    def _attachment_entry(self, value: Any, line: int) -> dict[str, Any]:
        if isinstance(value, LocalFile):
            path = validate_relative_path(
                value.path, "attach", SEND_EXTENSIONS, line)
            if value.size > MAX_ATTACHMENT_SIZE:
                raise self.error(
                    "添付ファイルが大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。", line)
            return {"kind": "local", "path": path,
                    "filename": value.filename, "size": value.size,
                    "spoiler": bool(value.spoiler),
                    "description": value.description,
                    "source": value}
        if isinstance(value, str):
            path = validate_relative_path(
                value, "attach", SEND_EXTENSIONS, line)
            return {"kind": "local", "path": path,
                    "filename": path.rsplit("/", 1)[-1], "size": 0,
                    "spoiler": False, "description": "",
                    "source": None}
        filename = str(getattr(value, "filename", "") or "")
        if filename:
            suffix = extension_of(filename)
            if suffix not in SEND_EXTENSIONS:
                raise self.error(
                    f"attach できないファイルです（{suffix}）。", line)
            size = int(getattr(value, "size", 0) or 0)
            if size > MAX_ATTACHMENT_SIZE:
                raise self.error(
                    "添付ファイルが大きすぎます"
                    f"（{MAX_ATTACHMENT_SIZE}バイトまで）。", line)
            return {"kind": "attachment", "path": "",
                    "filename": filename, "size": size,
                    "spoiler": bool(getattr(value, "spoiler", False)),
                    "description": str(
                        getattr(value, "description", "") or ""),
                    "source": value}
        raise self.error(
            "attach の後ろにはファイルのパス、file、attachment が"
            "必要です。", line)

    async def _media_parts(
            self, attachment_exprs: list[Any], sticker_exprs: list[Any],
            media_url_exprs: list[Any], line: int
    ) -> tuple[list[dict[str, Any]], list[Any], list[str]]:
        attachments: list[dict[str, Any]] = []
        for expr in attachment_exprs:
            value = await self.eval_expr(expr)
            values = value if isinstance(value, list) else [value]
            for item in values:
                if item is None:
                    raise self.error(
                        "attach するファイルがありません。", line)
                attachments.append(self._attachment_entry(item, line))
        if len(attachments) > 10:
            raise self.error("attach は10件までです。", line)
        stickers: list[Any] = []
        guild = self.env.get("guild") or self.context.get("guild")
        for expr in sticker_exprs:
            value = await self.eval_expr(expr)
            if value is None:
                raise self.error("sticker がありません。", line)
            resolver = getattr(self.adapter, "resolve_sticker", None)
            if resolver is not None and guild is not None:
                outcome = resolver(guild, value)
                if _awaitable(outcome):
                    outcome = await outcome
                value = outcome
            stickers.append(value)
        if len(stickers) > 3:
            raise self.error("sticker は3件までです。", line)
        urls: list[str] = []
        for kind, expr in media_url_exprs:
            url = to_text(await self.eval_expr(expr)).strip()
            if not url.startswith("https://"):
                raise self.error(
                    f"{kind} のURLは https:// で始めてください。",
                    line)
            path = url.split("?", 1)[0].split("#", 1)[0].lower()
            if kind == "video" and not path.endswith(
                    (".mp4", ".webm", ".mov", ".m4v")):
                raise self.error(
                    "video のURLは mp4、webm、mov、m4v のどれかで"
                    "終わるものにしてください。", line)
            if kind == "gif" and not (
                    path.endswith(".gif") or "tenor.com" in url
                    or "giphy.com" in url):
                raise self.error(
                    "gif のURLは .gif で終わるか、Tenor / GIPHY の"
                    "URLにしてください。", line)
            urls.append(url)
        if len(urls) > 5:
            raise self.error(
                "video / gif は合わせて5件までです。", line)
        return attachments, stickers, urls

    async def _payload(self, decl: Any, value: Any, line: int,
                       options: dict[str, Any] | None = None
                       ) -> dict[str, Any]:
        options = options or {}
        if decl is None:
            if not options:
                # 💡 単純な本文だけの送信は高速経路（安全側の既定値は同じ）
                # 💡 リテラル本文は評価を省き、無害化済みで使う
                if type(value) is ast.Literal and \
                        type(value.value) is str:
                    text = sanitize_mentions(value.value)
                else:
                    text = sanitize_mentions(
                        to_text(await self.eval_expr(value)))
                self._check_length(text, 2000, "本文", line)
                return {"content": text, "embeds": [], "components": [],
                        "timeout": None, "owner_only": False, "pages": [],
                        "layout": None, "poll": None, "silent": False,
                        "attachments": [], "stickers": [],
                        "media_urls": [], "clear_attachments": False,
                        "allowed_mentions": {
                            "users": False, "roles": False,
                            "everyone": False, "replied_user": False,
                            "user_ids": [], "role_ids": []},
                        "reference": None}
            categories = list(options.get("allow_mentions", []))
            allowed, sanitize_allowed = await self._allowed_mentions(
                categories, list(options.get("allow_targets", [])), line)
            text = sanitize_mentions(
                to_text(await self.eval_expr(value)), sanitize_allowed)
            self._check_length(text, 2000, "本文", line)
            reference = None
            if options.get("reference") is not None:
                reference = await self.eval_expr(options["reference"])
                if reference is None:
                    raise self.error(
                        "reply_to のメッセージがありません。", line)
            attachments, stickers, urls = await self._media_parts(
                list(options.get("attachments", [])),
                list(options.get("stickers", [])),
                list(options.get("media_urls", [])), line)
            if urls:
                text = (text + "\n" if text else "") + "\n".join(urls)
                self._check_length(text, 2000, "本文", line)
            return {"content": text, "embeds": [], "components": [],
                    "timeout": None, "owner_only": False, "pages": [],
                    "layout": None, "poll": None,
                    # 💡 silent は通知なし送信の明示だけを保持する
                    "silent": bool(options.get("silent", False)),
                    "attachments": attachments, "stickers": stickers,
                    "media_urls": urls, "clear_attachments": False,
                    "allowed_mentions": allowed, "reference": reference}
        allowed, sanitize_allowed = await self._allowed_mentions(
            list(decl.allow_mentions), list(decl.allow_targets), line)
        reference = None
        if decl.reference is not None:
            reference = await self.eval_expr(decl.reference)
            if reference is None:
                raise self.error(
                    "reply_to のメッセージがありません。", line)
        pages = [await self._page(page, sanitize_allowed)
                 for page in decl.pages]
        layout = None
        poll = None
        if pages:
            content = pages[0]["content"]
            embeds = pages[0]["embeds"]
            components = self._page_components(0, len(pages))
        elif decl.layout is not None:
            content = ""
            embeds = []
            layout, components = await self._layout(
                decl.layout, sanitize_allowed)
        else:
            content = ""
            if decl.content is not None:
                content = sanitize_mentions(
                    to_text(await self.eval_expr(decl.content)),
                    sanitize_allowed)
            embeds = [await self._embed(e, sanitize_allowed)
                      for e in decl.embeds]
            components = [await self._button(b, sanitize_allowed)
                          for b in decl.buttons]
            components.extend(
                [await self._select(sel, sanitize_allowed)
                 for sel in decl.selects])
            if decl.poll is not None:
                poll = await self._poll(decl.poll, sanitize_allowed)
        attachments, stickers, urls = await self._media_parts(
            list(decl.attachments), list(decl.stickers),
            list(decl.media_urls), line)
        if urls:
            content = ((content + "\n" if content else "")
                       + "\n".join(urls))
        self._check_length(content, 2000, "本文", line)
        # 💡 Embed 合計は全件で6000文字まで
        embed_total = sum(self._embed_total(e) for e in embeds)
        if embed_total > 6000:
            raise self.error(
                "embed の合計は全件で6000文字以内です。", line)
        return {"content": content, "embeds": embeds,
                "components": components, "timeout": decl.timeout,
                "owner_only": decl.owner_only, "pages": pages,
                # 💡 silent は通知なし送信の明示だけを保持する
                "silent": bool(getattr(decl, "silent", False)),
                "page_index": 0, "layout": layout, "poll": poll,
                "attachments": attachments, "stickers": stickers,
                "media_urls": urls,
                "clear_attachments": bool(decl.clear_attachments),
                "allowed_mentions": allowed, "reference": reference}

    @staticmethod
    def _embed_total(embed: dict[str, Any]) -> int:
        total = sum(len(str(embed.get(key, ""))) for key in (
            "title", "description", "footer", "author"))
        total += sum(len(f["name"]) + len(f["value"])
                     for f in embed.get("fields", []))
        return total

    async def _page(self, page: Any,
                    sanitize_allowed: set[str] = frozenset()
                    ) -> dict[str, Any]:
        content = ""
        if page.content is not None:
            content = sanitize_mentions(
                to_text(await self.eval_expr(page.content)),
                sanitize_allowed)
        self._check_length(content, 2000, "本文", page.line)
        embeds = [await self._embed(e, sanitize_allowed)
                  for e in page.embeds]
        if sum(self._embed_total(e) for e in embeds) > 6000:
            raise self.error(
                "embed の合計は全件で6000文字以内です。", page.line)
        return {"content": content, "embeds": embeds}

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

    async def _embed(self, decl: Any,
                     sanitize_allowed: set[str] = frozenset()
                     ) -> dict[str, Any]:
        embed: dict[str, Any] = {"fields": []}
        limits = {"title": 256, "description": 4096, "footer": 2048,
                  "author": 256}
        for key, expr, line in decl.items:
            text = sanitize_mentions(
                to_text(await self.eval_expr(expr)), sanitize_allowed)
            if key in limits:
                self._check_length(text, limits[key], key, line)
            if key == "color":
                if not re.fullmatch(r"#[0-9A-Fa-f]{6}", text):
                    raise self.error(
                        "color は #RRGGBB の形で書いてください。", line)
                embed[key] = int(text[1:], 16)
            elif key == "timestamp":
                embed[key] = self._timestamp_text(text, line)
            elif key in {"url", "thumbnail", "image", "author_url",
                         "author_icon", "footer_icon"}:
                self._check_url(text, line, f"embed の {key}")
                embed[key] = text
            else:
                embed[key] = text
        for field_decl in decl.fields:
            name = sanitize_mentions(
                to_text(await self.eval_expr(field_decl.name)),
                sanitize_allowed)
            value = sanitize_mentions(
                to_text(await self.eval_expr(field_decl.value)),
                sanitize_allowed)
            self._check_length(name, 256, "field 名", field_decl.line)
            self._check_length(value, 1024, "field の値", field_decl.line)
            embed["fields"].append({"name": name, "value": value,
                                    "inline": field_decl.inline})
        if self._embed_total(embed) > 6000:
            raise self.error("embed の合計は6000文字以内です。", decl.line)
        return embed

    def _timestamp_text(self, text: str, line: int) -> str:
        if text == "now":
            return datetime.now(timezone.utc).isoformat()
        candidate = text[:-1] + "+00:00" if text.endswith("Z") else text
        try:
            parsed = datetime.fromisoformat(candidate)
        except ValueError:
            raise self.error(
                "timestamp は now か ISO 8601 形式"
                "（例: \"2026-12-23T12:00:00+09:00\"）で"
                "書いてください。", line) from None
        if parsed.tzinfo is None:
            parsed = parsed.replace(tzinfo=timezone.utc)
        return parsed.isoformat()

    def _check_url(self, text: str, line: int, what: str) -> None:
        if not (text.startswith(("https://", "http://", "attachment://"))
                and len(text) <= 2048):
            raise self.error(
                f"{what} は https:// か http:// で始まるURLに"
                "してください。", line)

    async def _button(self, decl: Any,
                      sanitize_allowed: set[str] = frozenset()
                      ) -> dict[str, Any]:
        label = sanitize_mentions(
            to_text(await self.eval_expr(decl.label)), sanitize_allowed)
        self._check_length(label, 80, "button のラベル", decl.line)
        url = (to_text(await self.eval_expr(decl.url))
               if decl.url else None)
        if url:
            self._check_url(url, decl.line, "link ボタンの url")
        return {"kind": "button", "id": decl.id, "label": label,
                "style": decl.style, "url": url,
                "emoji": to_text(await self.eval_expr(decl.emoji)) if decl.emoji else None,
                "disabled": decl.disabled, "persistent": decl.persistent}

    async def _select_options(self, decl_options: list[Any],
                              sanitize_allowed: set[str]
                              ) -> list[dict[str, Any]]:
        options = []
        for option in decl_options:
            value = to_text(await self.eval_expr(option.value))
            label = sanitize_mentions(
                to_text(await self.eval_expr(option.label)),
                sanitize_allowed)
            self._check_length(value, 100, "option の値", option.line)
            self._check_length(label, 100, "option のラベル", option.line)
            description = None
            if option.description is not None:
                description = sanitize_mentions(
                    to_text(await self.eval_expr(option.description)),
                    sanitize_allowed)
                self._check_length(description, 100, "option の説明",
                                   option.line)
            options.append({
                "value": value, "label": label,
                "description": description,
                "emoji": to_text(await self.eval_expr(option.emoji))
                if option.emoji else None,
                "default": bool(getattr(option, "default", False))})
        return options

    async def _select(self, decl: Any,
                      sanitize_allowed: set[str] = frozenset()
                      ) -> dict[str, Any]:
        placeholder = sanitize_mentions(
            to_text(await self.eval_expr(decl.placeholder)),
            sanitize_allowed)
        self._check_length(placeholder, 150, "placeholder", decl.line)
        options = await self._select_options(
            decl.options, sanitize_allowed)
        default_values: list[Any] = []
        if decl.default is not None:
            raw = await self.eval_expr(decl.default)
            default_values = raw if isinstance(raw, list) else [raw]
            if decl.kind == "string":
                default_values = [to_text(v) for v in default_values]
                known = {o["value"] for o in options}
                for value in default_values:
                    if value not in known:
                        raise self.error(
                            "select の default が選択肢にありません。",
                            decl.line)
                for option in options:
                    option["default"] = option["value"] in default_values
            else:
                for target in default_values:
                    if target is None or not str(
                            getattr(target, "id", "") or ""):
                        raise self.error(
                            "select の default の対象がありません。",
                            decl.line)
            if not decl.min_values <= len(default_values) <= max(
                    decl.max_values, len(default_values)):
                raise self.error(
                    "select の default の件数が正しくありません。",
                    decl.line)
            if len(default_values) > decl.max_values:
                raise self.error(
                    "select の default が max_values を超えています。",
                    decl.line)
        return {"kind": "select", "select_kind": decl.kind,
                "id": decl.id, "placeholder": placeholder,
                "options": options,
                "channel_types": list(decl.channel_types),
                "default_values": default_values,
                "min_values": decl.min_values,
                "max_values": decl.max_values,
                "disabled": decl.disabled, "persistent": decl.persistent}

    # 📌 投票の評価
    async def _poll(self, decl: Any,
                    sanitize_allowed: set[str]) -> dict[str, Any]:
        question = sanitize_mentions(
            to_text(await self.eval_expr(decl.question)),
            sanitize_allowed)
        if not 1 <= len(question) <= 300:
            raise self.error(
                "poll の question は1〜300文字にしてください。", decl.line)
        if not 2 <= len(decl.answers) <= 10:
            raise self.error(
                "poll の answer は2〜10件にしてください。", decl.line)
        answers = []
        for text_expr, emoji_expr, line in decl.answers:
            text = sanitize_mentions(
                to_text(await self.eval_expr(text_expr)), sanitize_allowed)
            if not 1 <= len(text) <= 55:
                raise self.error(
                    "poll の answer は1〜55文字にしてください。", line)
            emoji = (to_text(await self.eval_expr(emoji_expr))
                     if emoji_expr is not None else None)
            answers.append({"text": text, "emoji": emoji})
        duration_hours = 24
        if decl.duration_hours is not None:
            raw = await self.eval_expr(decl.duration_hours)
            if (not self._is_number(raw)
                    or not float(raw).is_integer()
                    or not 1 <= raw <= 768):
                raise self.error(
                    "poll の期間は1〜768時間（32日）にしてください。",
                    decl.line)
            duration_hours = int(raw)
        return {"question": question, "answers": answers,
                "duration_hours": duration_hours,
                "multiple": bool(decl.multiple)}

    # 📌 Components V2 レイアウトの評価
    async def _layout(self, decl: Any, sanitize_allowed: set[str]
                      ) -> tuple[dict[str, Any], list[dict[str, Any]]]:
        components: list[dict[str, Any]] = []
        state = {"count": 0, "text_total": 0}

        async def walk(item: Any) -> dict[str, Any]:
            state["count"] += 1
            if item.kind == "container":
                color = None
                if item.options.get("color") is not None:
                    text = to_text(await self.eval_expr(
                        item.options["color"]))
                    if not re.fullmatch(r"#[0-9A-Fa-f]{6}", text):
                        raise self.error(
                            "color は #RRGGBB の形で書いてください。",
                            item.line)
                    color = int(text[1:], 16)
                return {"kind": "container", "color": color,
                        "spoiler": bool(item.options.get("spoiler")),
                        "children": [await walk(child)
                                     for child in item.children]}
            if item.kind == "text":
                text = sanitize_mentions(
                    to_text(await self.eval_expr(item.value)),
                    sanitize_allowed)
                state["text_total"] += len(text)
                if not text:
                    raise self.error(
                        "layout の text が空です。", item.line)
                return {"kind": "text", "content": text}
            if item.kind == "separator":
                return {"kind": "separator",
                        "visible": item.options.get("visible", True),
                        "spacing": item.options.get("spacing", "small")}
            if item.kind == "section":
                children = [await walk(child) for child in item.children]
                accessory = item.accessory
                if isinstance(accessory, ast.ButtonDecl):
                    state["count"] += 1
                    button = await self._button(
                        accessory, sanitize_allowed)
                    components.append(button)
                    accessory_data: dict[str, Any] = button
                else:
                    accessory_data = await walk(accessory)
                return {"kind": "section", "children": children,
                        "accessory": accessory_data}
            if item.kind == "thumbnail":
                url = to_text(await self.eval_expr(item.value))
                self._check_url(url, item.line, "thumbnail")
                description = None
                if item.options.get("description") is not None:
                    description = sanitize_mentions(
                        to_text(await self.eval_expr(
                            item.options["description"])),
                        sanitize_allowed)
                    self._check_length(
                        description, 1024, "thumbnail の description",
                        item.line)
                return {"kind": "thumbnail", "url": url,
                        "description": description,
                        "spoiler": bool(item.options.get("spoiler"))}
            if item.kind == "gallery":
                return {"kind": "gallery",
                        "children": [await walk(child)
                                     for child in item.children]}
            if item.kind == "image":
                url = to_text(await self.eval_expr(item.value))
                self._check_url(url, item.line, "gallery の image")
                description = None
                if item.options.get("description") is not None:
                    description = sanitize_mentions(
                        to_text(await self.eval_expr(
                            item.options["description"])),
                        sanitize_allowed)
                    self._check_length(
                        description, 1024, "image の description",
                        item.line)
                return {"kind": "image", "url": url,
                        "description": description,
                        "spoiler": bool(item.options.get("spoiler"))}
            if item.kind == "action_row":
                buttons = []
                for button_decl in item.buttons:
                    state["count"] += 1
                    button = await self._button(
                        button_decl, sanitize_allowed)
                    buttons.append(button)
                    components.append(button)
                selects = []
                for select_decl in item.selects:
                    state["count"] += 1
                    select = await self._select(
                        select_decl, sanitize_allowed)
                    selects.append(select)
                    components.append(select)
                return {"kind": "action_row", "buttons": buttons,
                        "selects": selects}
            raise self.error("知らない layout 部品です。", item.line)

        items = [await walk(item) for item in decl.items]
        if state["count"] > 40:
            raise self.error(
                "layout の部品は合計40件までです。", decl.line)
        if state["text_total"] > 4000:
            raise self.error(
                "layout の text は合計4000文字以内にしてください。",
                decl.line)
        return {"kind": "layout", "items": items}, components

    # 📌 モーダルの組み立て（動的な初期値を含む）
    async def _modal_payload(self, modal_id: str, line: int,
                             defaults_expr: Any = None
                             ) -> dict[str, Any]:
        modal = next((m for m in self.program.modals if m.id == modal_id), None)
        if modal is None:
            raise self.error(f"モーダル {modal_id} がありません。", line)
        overrides: dict[str, Any] = {}
        if defaults_expr is not None:
            raw = await self.eval_expr(defaults_expr)
            if not isinstance(raw, dict):
                raise self.error(
                    "show_modal の with の後ろにはレコードが必要です。",
                    line)
            overrides = raw
            known = {f.name for f in modal.fields}
            for key in overrides:
                if key not in known:
                    raise self.error(
                        f"モーダル {modal_id} にフィールド {key} が"
                        "ありません。", line)
        fields = []
        for field_decl in modal.fields:
            if field_decl.name in overrides:
                default_raw = overrides[field_decl.name]
                has_default = True
            elif field_decl.default_expr is not None:
                default_raw = await self.eval_expr(
                    field_decl.default_expr)
                has_default = True
            elif field_decl.default:
                default_raw = field_decl.default
                has_default = True
            else:
                default_raw = None
                has_default = False
            fields.append(await self._modal_field(
                field_decl, default_raw, has_default, line))
        return {"id": modal.id, "title": modal.title, "fields": fields}

    async def _modal_field(self, field_decl: Any, default_raw: Any,
                           has_default: bool, line: int
                           ) -> dict[str, Any]:
        kind = field_decl.kind
        base: dict[str, Any] = {
            "name": field_decl.name, "label": field_decl.label,
            "description": field_decl.description, "kind": kind,
            "style": field_decl.style, "required": field_decl.required,
            "placeholder": field_decl.placeholder,
            "default": "", "default_values": [],
            "min_length": field_decl.min_length,
            "max_length": field_decl.max_length,
            "min_values": field_decl.min_values,
            "max_values": field_decl.max_values,
            "channel_types": list(field_decl.channel_types),
            "options": [], "max_size": field_decl.max_size,
            "extensions": list(field_decl.extensions),
        }
        if kind == "text":
            if has_default and default_raw is not None:
                text = sanitize_mentions(to_text(default_raw))
                self._check_length(text, 4000, "default", line)
                if (field_decl.max_length is not None
                        and len(text) > field_decl.max_length):
                    raise self.error(
                        "default が max_length を超えています。", line)
                base["default"] = text
            return base
        if kind == "file_upload":
            if has_default:
                raise self.error(
                    "file_upload に default は書けません。", line)
            return base
        if kind == "select":
            base["options"] = await self._select_options(
                field_decl.options, set())
            # 💡 option の default は初期選択として扱う
            base["default_values"] = [
                o["value"] for o in base["options"] if o.get("default")]
        if has_default and default_raw is not None:
            values = (default_raw if isinstance(default_raw, list)
                      else [default_raw])
            if kind == "select":
                values = [to_text(v) for v in values]
                known = {o["value"] for o in base["options"]}
                for value in values:
                    if value not in known:
                        raise self.error(
                            "モーダルの default が選択肢にありません。",
                            line)
                for option in base["options"]:
                    option["default"] = option["value"] in values
            else:
                for target in values:
                    if target is None or not str(
                            getattr(target, "id", "") or ""):
                        raise self.error(
                            "モーダルの default の対象がありません。",
                            line)
            max_values = field_decl.max_values or 1
            if len(values) > max_values:
                raise self.error(
                    "モーダルの default が max_values を超えています。",
                    line)
            base["default_values"] = values
        return base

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
        if isinstance(stmt.target, ast.Index):
            container = await self.eval_expr(stmt.target.target)
            index = await self.eval_expr(stmt.target.index)
            if isinstance(container, dict):
                if not isinstance(index, str):
                    raise self.error(
                        "辞書のキーは文字列にしてください。",
                        stmt.line)
                if len(container) >= LIST_LIMIT and index not in container:
                    raise self.error(
                        f"辞書は{LIST_LIMIT}件までです。", stmt.line)
                if stmt.op != "=":
                    if index not in container:
                        raise self.error(
                            f"辞書にキー {index} がありません。",
                            stmt.line)
                    value = self._augmented(
                        container[index], value, stmt.op, stmt.line)
                container[index] = value
                return
            if isinstance(container, list):
                if (not self._is_number(index)
                        or not float(index).is_integer()):
                    raise self.error(
                        "添字は整数にしてください。", stmt.line)
                position = int(index)
                if position < 0:
                    position += len(container)
                if not 0 <= position < len(container):
                    raise self.error(
                        f"添字 {int(index)} は範囲外です"
                        f"（{len(container)}件）。", stmt.line)
                if stmt.op != "=":
                    value = self._augmented(
                        container[position], value, stmt.op,
                        stmt.line)
                container[position] = value
                return
            raise self.error(
                "添字へ代入できるのは辞書とリストです。", stmt.line)
        if isinstance(stmt.target, ast.Property):
            view = await self.eval_expr(stmt.target.target)
            if isinstance(view, dict):
                if (len(view) >= LIST_LIMIT
                        and stmt.target.name not in view):
                    raise self.error(
                        f"辞書は{LIST_LIMIT}件までです。", stmt.line)
                if stmt.op != "=":
                    if stmt.target.name not in view:
                        raise self.error(
                            f"辞書にキー {stmt.target.name} が"
                            "ありません。", stmt.line)
                    value = self._augmented(
                        view[stmt.target.name], value, stmt.op,
                        stmt.line)
                view[stmt.target.name] = value
                return
            if not isinstance(view, StoreScopeView):
                raise self.error(
                    "代入できるのは変数・store の項目・辞書・"
                    "リストの要素だけです。", stmt.line)
            field_decl = view.field_decl(stmt.target.name)
            if (stmt.op in {"+=", "-="} and field_decl is not None
                    and field_decl.type_name == "number"
                    and self._is_number(value)):
                # 💡 ポイント加減のような競合で値が消えないよう、
                # 現在値の読み取りから保存までを保存先側で完結させる
                delta = value if stmt.op == "+=" else -value
                saved = await view.add_field_async(
                    stmt.target.name, delta, stmt.line,
                    self.program.filename)
            elif (stmt.op == "+=" and field_decl is not None
                    and field_decl.type_name == "string"):
                saved = await view.add_field_async(
                    stmt.target.name, to_text(value), stmt.line,
                    self.program.filename)
            else:
                if stmt.op != "=":
                    current = await view.get_field_async(
                        stmt.target.name, stmt.line,
                        self.program.filename)
                    value = self._augmented(
                        current, value, stmt.op, stmt.line)
                saved = await view.set_field_async(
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
            "代入できるのは変数・store の項目・辞書・リストの"
            "要素だけです。", stmt.line)

    def _augmented(self, current: Any, value: Any, op: str,
                   line: int) -> Any:
        if op == "+=":
            if isinstance(current, dict) and isinstance(value, dict):
                merged = dict(current)
                merged.update(value)
                if len(merged) > LIST_LIMIT:
                    raise self.error(
                        f"辞書は{LIST_LIMIT}件までです。", line)
                return merged
            if isinstance(current, list) and isinstance(value, list):
                return current + value
            if isinstance(current, str):
                return current + to_text(value)
            if self._is_number(current) and self._is_number(value):
                return normalize_number(current + value)
            raise self.error(
                "+= の両側は数値か文字列にしてください。", line)
        if self._is_number(current) and self._is_number(value):
            return normalize_number(current - value)
        raise self.error("-= の両側は数値にしてください。", line)

    async def _purge_options(self, option_exprs: dict[str, Any],
                             line: int) -> dict[str, Any]:
        options: dict[str, Any] = {}
        for key, expr in option_exprs.items():
            value = await self.eval_expr(expr)
            if key == "limit":
                if (not self._is_number(value)
                        or not float(value).is_integer()
                        or not 1 <= value <= 100):
                    raise self.error(
                        "purge_messages の limit は1〜100の整数に"
                        "してください。", line)
                value = int(value)
            elif key in {"contains", "reason"}:
                value = sanitize_mentions(to_text(value))
                if key == "reason":
                    self._check_length(value, 512, "reason", line)
                if key == "contains" and not value:
                    raise self.error(
                        "purge_messages の contains が空です。", line)
            elif key in {"from", "before", "after"}:
                if value is None:
                    raise self.error(
                        f"purge_messages の {key} の対象がありません。",
                        line)
            options[key] = value
        if "limit" not in options:
            raise self.error(
                "purge_messages には上限が必須です"
                "（例: purge_messages channel limit 50）。", line)
        return options

    # 📌 サーバー管理操作の実行
    def _validate_permission_names(self, value: Any, line: int,
                                   what: str) -> list[str]:
        if not isinstance(value, list):
            raise self.error(
                f"{what} は権限名のリストにしてください。", line)
        names: list[str] = []
        for item in value:
            name = to_text(item).strip()
            if name not in PERMISSION_NAMES:
                raise self.error(
                    f"知らない権限 {name} です。", line)
            if name not in names:
                names.append(name)
        return names


    # 📌 新しい操作の値の整形
    def _option_text(self, options: dict[str, Any], key: str,
                     line: int, maximum: int,
                     minimum: int = 0) -> None:
        if key not in options:
            return
        value = sanitize_mentions(to_text(options[key]).strip())
        if not minimum <= len(value) <= maximum:
            raise self.error(
                f"{key} は{minimum}〜{maximum}文字にしてください。",
                line)
        options[key] = value

    def _option_bool(self, options: dict[str, Any], key: str,
                     line: int) -> None:
        if key in options and not isinstance(options[key], bool):
            raise self.error(
                f"{key} は true か false にしてください。", line)

    def _option_int(self, options: dict[str, Any], key: str,
                    line: int, minimum: int, maximum: int) -> None:
        if key not in options:
            return
        value = options[key]
        if (not self._is_number(value)
                or not float(value).is_integer()
                or not minimum <= value <= maximum):
            raise self.error(
                f"{key} は{minimum}〜{maximum}の整数に"
                "してください。", line)
        options[key] = int(value)

    def _option_enum(self, options: dict[str, Any], key: str,
                     line: int, values: set[str]) -> None:
        if key not in options:
            return
        value = to_text(options[key]).strip()
        if value not in values:
            raise self.error(
                f"{key} は " + "、".join(sorted(values))
                + " のどれかにしてください。", line)
        options[key] = value

    def _string_list(self, value: Any, line: int, what: str,
                     max_count: int, max_length: int,
                     values: set[str] | None = None) -> list[str]:
        if not isinstance(value, list):
            raise self.error(
                f"{what} はリストにしてください。", line)
        if len(value) > max_count:
            raise self.error(
                f"{what} は{max_count}件までにしてください。", line)
        result: list[str] = []
        for item in value:
            text = sanitize_mentions(to_text(item).strip())
            if not text or len(text) > max_length:
                raise self.error(
                    f"{what} の各項目は1〜{max_length}文字に"
                    "してください。", line)
            if values is not None and text not in values:
                raise self.error(
                    f"{what} は " + "、".join(sorted(values))
                    + " のどれかにしてください。", line)
            if text not in result:
                result.append(text)
        return result

    def _object_list(self, value: Any, line: int,
                     what: str) -> list[Any]:
        if not isinstance(value, list):
            raise self.error(
                f"{what} はリストにしてください。", line)
        if len(value) > 100:
            raise self.error(f"{what} は100件までにしてください。", line)
        for item in value:
            if item is None:
                raise self.error(f"{what} の対象がありません。", line)
        return list(value)

    def _tag_list(self, value: Any, line: int) -> list[Any]:
        if not isinstance(value, list):
            raise self.error(
                "tags はタグ名かタグのリストにしてください"
                "（例: tags [\"質問\"]）。", line)
        if len(value) > 5:
            raise self.error("tags は5件までにしてください。", line)
        result: list[Any] = []
        for item in value:
            if isinstance(item, str):
                text = sanitize_mentions(item.strip())
                if not text or len(text) > 100:
                    raise self.error(
                        "tags の各項目は1〜100文字にしてください。",
                        line)
                result.append(text)
            elif item is None:
                raise self.error("tags の対象がありません。", line)
            else:
                result.append(item)
        return result

    def _parse_datetime(self, value: Any, line: int,
                        what: str) -> datetime:
        text = to_text(value).strip()
        normalized = text[:-1] + "+00:00" if text.endswith("Z") else text
        try:
            parsed = datetime.fromisoformat(normalized)
        except ValueError:
            raise self.error(
                f"{what} は ISO 8601 の日時にしてください"
                "（例: \"2026-12-24T19:00:00+09:00\"）。",
                line) from None
        if parsed.tzinfo is None:
            raise self.error(
                f"{what} にはタイムゾーンが必要です"
                "（例: \"2026-12-24T19:00:00+09:00\"）。", line)
        return parsed.astimezone(timezone.utc)

    def _validate_asset_path(self, value: Any, line: int, what: str,
                             extensions: set[str]) -> str:
        text = to_text(value).strip()
        if "://" in text or text.startswith(("http:", "https:")):
            raise self.error(
                f"{what} ではURLを使えません。Botフォルダへ置いた"
                "ファイルの相対パスを指定してください。", line)
        if text.startswith(("/", "~")) or ".." in text.split("/"):
            raise self.error(
                f"{what} のパスはBotフォルダ内の相対パスに"
                "してください（例: assets/icon.png）。", line)
        suffix = "." + text.rsplit(".", 1)[-1].lower() \
            if "." in text else ""
        if suffix not in extensions:
            raise self.error(
                f"{what} に使えるのは "
                + "、".join(sorted(extensions))
                + " ファイルです。", line)
        return text

    async def _exec_leave_guild(self, stmt: Any) -> None:
        """Bot自身が現在のサーバーから退出する。

        検査を通っていないプログラムでも誤退出しないよう、
        opt-in・対象・理由を実行時にも確かめる。退出できるのは
        いま処理しているサーバーだけで、退出したらその
        ハンドラの実行はそこで終わる（退出後の返信や二重退出を
        防ぐため。確認の返信やログは退出前に書く）。
        """
        bot = self.program.bot
        if bot is None or not bot.guild_leave:
            raise self.error(
                "leave_guild には bot 宣言の guild_leave enabled "
                "が必要です。誤退出を防ぐため、退出を使うBotだけ"
                "明示してください（既定は無効です）。", stmt.line)
        if len(stmt.args) != 1:
            raise self.error(
                "leave_guild の後ろには対象のサーバーが必要です。",
                stmt.line)
        target = await self.eval_expr(stmt.args[0])
        options: dict[str, Any] = {}
        for key, expr in stmt.options.items():
            if key != "reason":
                raise self.error(
                    f"leave_guild に {key} は書けません。", stmt.line)
            options[key] = await self.eval_expr(expr)
        reason = sanitize_mentions(
            to_text(options.get("reason", "")).strip())
        if not 1 <= len(reason) <= 512:
            raise self.error(
                "leave_guild には1〜512文字の reason が必要です"
                "（例: leave_guild guild reason "
                "\"許可サーバーではありません\"）。", stmt.line)
        options["reason"] = reason
        current = self.env.get("guild") or self.context.get("guild")
        target_id = str(getattr(target, "id", "") or "")
        current_id = str(getattr(current, "id", "") or "")
        if not target_id or not current_id or target_id != current_id:
            raise self.error(
                "leave_guild で退出できるのは、いま処理している"
                "サーバーだけです。対象を見直してください。",
                stmt.line)
        if getattr(self.adapter, "leave_guild", None) is None:
            raise self.error(
                "この実行環境では leave_guild を実行できません。",
                stmt.line)
        guild_name = str(getattr(target, "name", "") or "")
        self.result.actions.append(Action(
            kind="leave_guild", text=guild_name, target=target,
            reason=reason,
            details={"guild_id": target_id, "reason": reason}))
        await self._call_adapter(
            "leave_guild", target, options, line=stmt.line)
        raise _StopSignal()

    async def _exec_action(self, stmt: Any) -> None:
        if stmt.kind == "leave_guild":
            await self._exec_leave_guild(stmt)
            return
        if stmt.kind in VOICE_ACTIONS:
            await self._exec_voice_action(stmt)
            return
        args = [await self.eval_expr(arg) for arg in stmt.args]
        options: dict[str, Any] = {}
        for key, expr in stmt.options.items():
            if stmt.kind in {"send_dm", "send_webhook"} and key in {
                    "allow_mentions", "allow_targets", "reference",
                    "attachments", "stickers", "media_urls", "silent"}:
                # 💡 送信修飾は式ではないので評価せず、後段の
                # _payload が stmt.options からそのまま読む
                options[key] = expr
                continue
            value = await self.eval_expr(expr)
            if key == "reason":
                value = sanitize_mentions(to_text(value))
                self._check_length(value, 512, "reason", stmt.line)
            options[key] = value
        if stmt.kind == "set_presence":
            status = to_text(args[0]) if args else "online"
            activity = to_text(args[1]) if len(args) > 1 else ""
            text = sanitize_mentions(
                to_text(args[2]).strip()) if len(args) > 2 else ""
            url = to_text(options.get("url", "")).strip()
            if status not in PRESENCE_STATUSES:
                raise self.error(
                    "プレゼンスの状態は online、idle、dnd、"
                    "invisible、offline のどれかです。", stmt.line)
            if activity and activity not in ACTIVITY_TYPES:
                raise self.error(
                    "アクティビティの種類が正しくありません。",
                    stmt.line)
            if activity and activity != "none":
                if not text:
                    raise self.error(
                        "アクティビティの文章が空です。", stmt.line)
                self._check_length(
                    text, 128, "アクティビティの文章", stmt.line)
            if activity == "streaming" and not url.startswith(
                    "https://"):
                raise self.error(
                    "streaming には https の url が必要です。",
                    stmt.line)
            if url and activity != "streaming":
                raise self.error(
                    "url は streaming のときだけ書けます。", stmt.line)
            presence_options = {
                "status": status, "activity": activity, "text": text,
                "url": url}
            self.result.actions.append(Action(
                kind="set_presence", text=text,
                details=dict(presence_options)))
            await self._call_adapter(
                "set_presence", status, activity, text, url,
                line=stmt.line)
            bot = self.env.get("bot")
            if bot is not None:
                try:
                    bot.status = status
                    bot.activity = text if activity != "none" else ""
                except (AttributeError, TypeError):
                    pass
            return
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
        if stmt.kind == "delete_message" and "delay" in options:
            delay = options["delay"]
            if not self._is_number(delay) or not 0 <= delay <= 3600:
                raise self.error(
                    "delay は0〜3600秒にしてください。", stmt.line)
            options["delay"] = float(delay)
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
        # 💡 チャンネル対象の操作は種別不一致を事前に弾く
        _channel_forbidden = {
            "set_topic": {"voice", "stage_voice", "category",
                          "private", "group"},
            "create_thread": {"voice", "stage_voice", "category",
                              "private", "group"},
            "create_forum_post": {"voice", "stage_voice", "category",
                                  "text", "news", "private", "group",
                                  "public_thread", "private_thread"},
            "start_stage": {"voice", "category", "text", "news",
                            "forum", "media", "private", "group"},
            "create_webhook": {"voice", "stage_voice", "category",
                               "private", "group"},
            "lock_channel": {"private", "group"},
            "unlock_channel": {"private", "group"},
            "sync_channel_permissions": {"private", "group"},
            "edit_channel_overwrite": {"private", "group"},
        }.get(stmt.kind)
        if _channel_forbidden:
            self._check_channel_kind(
                target, _channel_forbidden, stmt.kind, stmt.line)
        if stmt.kind in {"send_dm", "send_webhook"}:
            if stmt.payload is not None:
                payload = await self._payload(stmt.payload, None, stmt.line)
            else:
                send_options = {
                    key: stmt.options[key]
                    for key in ("allow_mentions", "allow_targets",
                                "reference", "attachments",
                                "stickers", "media_urls", "silent")
                    if key in stmt.options}
                payload = await self._payload(
                    None, stmt.args[1], stmt.line, send_options)
            if stmt.kind == "send_webhook":
                username = to_text(
                    options.get("username", "")).strip()
                if username:
                    self._check_length(
                        username, 80, "username", stmt.line)
                    payload["username"] = sanitize_mentions(username)
                avatar_url = to_text(
                    options.get("avatar_url", "")).strip()
                if avatar_url:
                    if not avatar_url.startswith("https://"):
                        raise self.error(
                            "avatar_url は https のURLに"
                            "してください。", stmt.line)
                    payload["avatar_url"] = avatar_url
            action = self._action(stmt.kind, payload, channel=target)
            action.target = target
            self.result.actions.append(action)
            await self._call_adapter(stmt.kind, target, payload,
                                     line=stmt.line)
            return
        # 💡 新しい管理操作の値の整形と検査
        text = ""
        if stmt.kind == "set_nickname":
            text = sanitize_mentions(to_text(args[1]).strip())
            self._check_length(text, 32, "ニックネーム", stmt.line)
            args[1] = text
        elif stmt.kind in {"edit_role", "edit_channel", "edit_webhook"}:
            for key in ("name", "color", "topic"):
                if key in options:
                    options[key] = sanitize_mentions(
                        to_text(options[key]).strip()
                        if key != "topic" else to_text(options[key]))
            if "name" in options and not 1 <= len(
                    options["name"]) <= 100:
                raise self.error(
                    "name は1〜100文字にしてください。", stmt.line)
            if "color" in options and not re.fullmatch(
                    r"#[0-9A-Fa-f]{6}", options["color"]):
                raise self.error(
                    "color は #RRGGBB の形で書いてください。",
                    stmt.line)
            if "topic" in options:
                self._check_length(
                    options["topic"], 1024, "topic", stmt.line)
            if "position" in options:
                position = options["position"]
                if (not self._is_number(position)
                        or not float(position).is_integer()
                        or not 0 <= position <= 1000):
                    raise self.error(
                        "position は0〜1000の整数にしてください。",
                        stmt.line)
                options["position"] = int(position)
            if "slowmode" in options:
                slowmode = options["slowmode"]
                if (not self._is_number(slowmode)
                        or not float(slowmode).is_integer()
                        or not 0 <= slowmode <= 21600):
                    raise self.error(
                        "slowmode は0〜21600秒の整数に"
                        "してください。", stmt.line)
                options["slowmode_delay"] = int(
                    options.pop("slowmode"))
            for key in ("hoist", "mentionable", "nsfw",
                        "require_tag"):
                if key in options and not isinstance(
                        options[key], bool):
                    raise self.error(
                        f"{key} は true か false にしてください。",
                        stmt.line)
            self._option_enum(options, "default_sort_order",
                              stmt.line, FORUM_SORT_ORDERS)
            self._option_enum(options, "default_layout",
                              stmt.line, FORUM_LAYOUTS)
            self._option_text(options, "default_reaction_emoji",
                              stmt.line, 100)
            if "default_thread_slowmode" in options:
                self._option_int(options, "default_thread_slowmode",
                                 stmt.line, 0, 21600)
            if "permissions" in options:
                options["permissions"] = self._validate_permission_names(
                    options["permissions"], stmt.line, "permissions")
            if "category" in options:
                options["category"] = await self._resolve_category(
                    options["category"], stmt.line)
            text = str(options.get("name", ""))
        elif stmt.kind == "set_channel_overwrite":
            if len(args) < 2 or args[1] is None:
                raise self.error(
                    "set_channel_overwrite の対象がありません。",
                    stmt.line)
            allow = self._validate_permission_names(
                options.get("allow", []), stmt.line, "allow")
            deny = self._validate_permission_names(
                options.get("deny", []), stmt.line, "deny")
            overlap = sorted(set(allow) & set(deny))
            if overlap:
                raise self.error(
                    "allow と deny に同じ権限は書けません: "
                    + "、".join(overlap), stmt.line)
            if not allow and not deny:
                raise self.error(
                    "set_channel_overwrite には allow か deny が"
                    "必要です。", stmt.line)
            options["allow"] = allow
            options["deny"] = deny
        elif stmt.kind == "clear_channel_overwrite":
            if len(args) < 2 or args[1] is None:
                raise self.error(
                    "clear_channel_overwrite の対象がありません。",
                    stmt.line)
        elif stmt.kind in {"rename_channel", "set_topic"}:
            text = sanitize_mentions(to_text(args[1]))
            limit = 100 if stmt.kind == "rename_channel" else 1024
            if stmt.kind == "set_topic":
                self._check_length(text, limit, "topic", stmt.line)
            if stmt.kind == "rename_channel":
                args[1] = text.strip()
                text = args[1]
        elif stmt.kind in {"add_thread_tags", "remove_thread_tags",
                           "set_thread_tags"}:
            if len(args) < 2:
                raise self.error(
                    f"{stmt.kind} のタグがありません。", stmt.line)
            args[1] = self._tag_list(args[1], stmt.line)
            text = "、".join(
                to_text(tag) for tag in args[1])
        elif stmt.kind == "edit_thread":
            self._option_text(options, "name", stmt.line, 100, 1)
            for key in ("archived", "locked", "invitable", "pinned"):
                self._option_bool(options, key, stmt.line)
            if "slowmode" in options:
                self._option_int(options, "slowmode", stmt.line,
                                 0, 21600)
                options["slowmode_delay"] = options.pop("slowmode")
            if "auto_archive_minutes" in options:
                value = options["auto_archive_minutes"]
                if value not in THREAD_AUTO_ARCHIVE_MINUTES:
                    raise self.error(
                        "auto_archive_minutes は60、1440、4320、"
                        "10080のどれかにしてください。", stmt.line)
                options["auto_archive_minutes"] = int(value)
            if "tags" in options:
                options["tags"] = self._tag_list(
                    options["tags"], stmt.line)
            text = str(options.get("name", ""))
        elif stmt.kind == "edit_stage":
            self._option_text(options, "topic", stmt.line, 120, 1)
            self._option_enum(options, "privacy", stmt.line,
                              STAGE_PRIVACY_LEVELS)
            text = str(options.get("topic", ""))
        elif stmt.kind == "edit_scheduled_event":
            self._option_text(options, "name", stmt.line, 100, 1)
            self._option_text(options, "description", stmt.line, 1000)
            self._option_text(options, "location", stmt.line, 100)
            self._option_enum(options, "entity_type", stmt.line,
                              SCHEDULED_EVENT_ENTITY_TYPES)
            self._option_enum(options, "privacy", stmt.line,
                              SCHEDULED_EVENT_PRIVACY_LEVELS)
            for key in ("start_at", "end_at"):
                if key in options and options[key] is not None:
                    options[key] = self._parse_datetime(
                        options[key], stmt.line, key)
            if ("start_at" in options and "end_at" in options
                    and options["end_at"] is not None
                    and options["end_at"] <= options["start_at"]):
                raise self.error(
                    "end_at は start_at より後にしてください。",
                    stmt.line)
            if "image" in options and options["image"] is not None:
                options["image"] = self._validate_asset_path(
                    options["image"], stmt.line, "image",
                    {".png", ".jpg", ".jpeg", ".gif", ".webp"})
            if "image" in options and options.get("clear_image"):
                raise self.error(
                    "image と clear_image は同時に書けません。",
                    stmt.line)
            text = str(options.get("name", ""))
        elif stmt.kind == "edit_automod_rule":
            self._option_text(options, "name", stmt.line, 100, 1)
            self._option_bool(options, "enabled", stmt.line)
            self._option_bool(
                options, "mention_raid_protection", stmt.line)
            self._option_enum(options, "event_type", stmt.line,
                              AUTOMOD_EVENT_TYPES)
            self._option_text(
                options, "custom_message", stmt.line, 150)
            self._option_int(options, "mention_limit", stmt.line,
                             1, 50)
            self._option_int(options, "timeout_minutes", stmt.line,
                             1, 40320)
            for key, max_count, max_length, values in (
                    ("keywords", 1000, 60, None),
                    ("regex_patterns", 10, 260, None),
                    ("presets", 3, 30, AUTOMOD_PRESETS),
                    ("allow_list", 1000, 60, None),
                    ("actions", 5, 40, AUTOMOD_ACTION_TYPES)):
                if key in options:
                    options[key] = self._string_list(
                        options[key], stmt.line, key, max_count,
                        max_length, values)
            for key in ("exempt_roles", "exempt_channels"):
                if key in options:
                    options[key] = self._object_list(
                        options[key], stmt.line, key)
            text = str(options.get("name", ""))
        elif stmt.kind == "edit_guild":
            self._option_text(options, "name", stmt.line, 100, 2)
            self._option_text(options, "description", stmt.line, 1000)
            self._option_enum(options, "verification_level",
                              stmt.line, GUILD_VERIFICATION_LEVELS)
            self._option_enum(options, "default_notifications",
                              stmt.line, GUILD_NOTIFICATION_LEVELS)
            self._option_enum(options, "explicit_content_filter",
                              stmt.line, GUILD_CONTENT_FILTERS)
            if "preferred_locale" in options:
                locale = to_text(options["preferred_locale"]).strip()
                if locale not in LOCALES:
                    raise self.error(
                        "preferred_locale は ja や en-US のような"
                        "ロケールにしてください。", stmt.line)
                options["preferred_locale"] = locale
            if "afk_timeout" in options:
                value = options["afk_timeout"]
                if value not in {60, 300, 900, 1800, 3600}:
                    raise self.error(
                        "afk_timeout は60、300、900、1800、3600の"
                        "どれかにしてください。", stmt.line)
                options["afk_timeout"] = int(value)
            self._option_bool(
                options, "premium_progress_bar", stmt.line)
            for key in ("icon", "banner", "splash",
                        "discovery_splash"):
                if key in options and options[key] is not None:
                    options[key] = self._validate_asset_path(
                        options[key], stmt.line, key,
                        {".png", ".jpg", ".jpeg", ".gif", ".webp"})
            for key, clear_key in (("icon", "clear_icon"),
                                   ("banner", "clear_banner"),
                                   ("splash", "clear_splash"),
                                   ("discovery_splash",
                                    "clear_discovery_splash")):
                if key in options and options.get(clear_key):
                    raise self.error(
                        f"{key} と {clear_key} は同時に"
                        "書けません。", stmt.line)
            if "system_channel_flags" in options:
                options["system_channel_flags"] = (
                    self._string_list(
                        options["system_channel_flags"], stmt.line,
                        "system_channel_flags", 10, 60,
                        SYSTEM_CHANNEL_FLAGS))
            text = str(options.get("name", ""))
        elif stmt.kind == "edit_forum_tag":
            self._option_text(options, "name", stmt.line, 20, 1)
            self._option_text(options, "emoji", stmt.line, 100)
            self._option_bool(options, "moderated", stmt.line)
            text = str(options.get("name", ""))
        elif stmt.kind in {"edit_emoji", "edit_sticker",
                           "edit_soundboard_sound"}:
            self._option_text(options, "name", stmt.line, 32, 2)
            self._option_text(options, "description", stmt.line, 100)
            self._option_text(options, "emoji", stmt.line, 100)
            if "roles" in options:
                options["roles"] = self._object_list(
                    options["roles"], stmt.line, "roles")
            if "volume" in options:
                volume = options["volume"]
                if not self._is_number(volume) or not 0 <= volume <= 1:
                    raise self.error(
                        "volume は0〜1にしてください。", stmt.line)
                options["volume"] = float(volume)
            text = str(options.get("name", ""))
        elif stmt.kind in {"add_reaction", "remove_reaction",
                           "clear_reaction", "remove_user_reaction"}:
            emoji_index = 1
            args[emoji_index] = await self._resolve_emoji(
                args[emoji_index], stmt.line)
            text = args[emoji_index]
            if stmt.kind == "remove_user_reaction" and (
                    len(args) < 3 or args[2] is None):
                raise self.error(
                    "remove_user_reaction の対象メンバーが"
                    "ありません。", stmt.line)
        elif stmt.kind == "edit_channel_overwrite":
            if len(args) < 2 or args[1] is None:
                raise self.error(
                    "edit_channel_overwrite の対象がありません。",
                    stmt.line)
            for key in ("allow", "deny", "neutral"):
                options[key] = self._validate_permission_names(
                    options.get(key, []), stmt.line, key)
            overlap = sorted(
                (set(options["allow"]) & set(options["deny"]))
                | (set(options["allow"]) & set(options["neutral"]))
                | (set(options["deny"]) & set(options["neutral"])))
            if overlap:
                raise self.error(
                    "allow、deny、neutral に同じ権限は書けません: "
                    + "、".join(overlap), stmt.line)
            if not (options["allow"] or options["deny"]
                    or options["neutral"]):
                raise self.error(
                    "edit_channel_overwrite には allow、deny、"
                    "neutral のどれかが必要です。", stmt.line)
        elif stmt.kind == "send_sticker":
            if len(args) < 2 or args[1] is None:
                raise self.error(
                    "send_sticker のステッカーがありません。",
                    stmt.line)
            guild = self.env.get("guild") or self.context.get("guild")
            resolver = getattr(self.adapter, "resolve_sticker", None)
            if resolver is not None and guild is not None:
                outcome = resolver(guild, args[1])
                if _awaitable(outcome):
                    outcome = await outcome
                args[1] = outcome
            text = to_text(args[1])
        elif stmt.kind in {"mute_member", "unmute_member",
                           "deafen_member", "undeafen_member",
                           "disconnect_member"}:
            text = str(getattr(target, "name", "") or "")
        elif stmt.kind == "move_member":
            if len(args) < 2:
                raise self.error(
                    "move_member の移動先がありません。", stmt.line)
            channel = args[1]
            if channel is not None:
                channel_type = str(
                    getattr(channel, "type", "") or "")
                is_voice = bool(
                    getattr(channel, "voice", False)) or (
                    channel_type in {"voice", "stage_voice"})
                if not is_voice:
                    raise self.error(
                        "move_member の移動先はボイスチャンネルに"
                        "してください（none で切断します）。",
                        stmt.line)
                text = str(getattr(channel, "name", "") or "")
        elif stmt.kind == "play_soundboard_sound":
            if len(args) < 2 or args[1] is None or (
                    isinstance(args[1], str) and not args[1].strip()):
                raise self.error(
                    "play_soundboard_sound の音声がありません。",
                    stmt.line)
            text = to_text(args[1])
        action = Action(
            kind=stmt.kind, text=text, target=target,
            reason=str(options.get("reason", "")),
            details={**options, "args": args[1:]})
        self.result.actions.append(action)
        await self._call_adapter(stmt.kind, *args, options, line=stmt.line)

    async def _resolve_category(self, value: Any, line: int) -> Any:
        """カテゴリ指定（対象・名前・ID・none）を解決する。"""
        if value is None:
            return None
        if isinstance(value, str):
            guild = self.env.get("guild") or self.context.get("guild")
            found = await self._find_in_guild(
                guild, "channels", value.strip(), line)
            if found is None or str(
                    getattr(found, "type", "")) != "category":
                raise self.error(
                    f"カテゴリ {value} が見つかりません。", line)
            return found
        if str(getattr(value, "type", "")) not in {"category", ""}:
            raise self.error(
                "category にはカテゴリチャンネルが必要です。", line)
        return value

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
            options["listen"] = bool(options.get("listen", False))
            text = str(getattr(channel, "name", "") or "")
            self.result.actions.append(Action(
                kind=stmt.kind, text=text, target=target,
                details={**options, "guild": guild}))
            await self._call_adapter(
                "join_voice", channel, guild, options, line=stmt.line)
            return
        if stmt.kind in {"start_recording", "stop_recording"}:
            if stmt.kind == "start_recording":
                if not view.connected:
                    raise self.error(
                        "まだVCに参加していません。先に join_voice "
                        "listen で参加してください。", stmt.line)
                if view.recording:
                    raise self.error(
                        "すでに録音中です。stop_recording で止めて"
                        "ください。", stmt.line)
                notice = sanitize_mentions(
                    to_text(options.get("consent_notice", "")).strip())
                if not 1 <= len(notice) <= 500:
                    raise self.error(
                        "consent_notice は1〜500文字にしてください。",
                        stmt.line)
                max_seconds = options.get("max_seconds", 60)
                if (not self._is_number(max_seconds)
                        or not float(max_seconds).is_integer()
                        or not 1 <= max_seconds <= 600):
                    raise self.error(
                        "max_seconds は1〜600の整数にしてください。",
                        stmt.line)
                options["max_seconds"] = int(max_seconds)
                options["consent_notice"] = notice
                options["language"] = to_text(
                    options.get("language", "")).strip()
                options["transcribe"] = bool(
                    options.get("transcribe", False))
                options["keep_recording"] = bool(
                    options.get("keep_recording", False))
                notice_channel = options.pop("notice_channel", None)
                if notice_channel is None:
                    notice_channel = self.env.get("channel")
                if notice_channel is None:
                    raise self.error(
                        "録音の告知先チャンネルがありません。"
                        "notice_channel で指定してください。",
                        stmt.line)
                # 💡 告知してから録音を始める（プライバシー配慮）
                notice_payload = {
                    "content": notice, "embeds": [], "components": [],
                    "timeout": None, "owner_only": False, "pages": [],
                    "layout": None, "poll": None, "silent": False,
                    "attachments": [],
                    "stickers": [], "media_urls": [],
                    "clear_attachments": False,
                    "allowed_mentions": {
                        "users": False, "roles": False,
                        "everyone": False, "replied_user": False,
                        "user_ids": [], "role_ids": []},
                    "reference": None}
                self.result.actions.append(Action(
                    kind="send", text=notice, channel=notice_channel,
                    payload=notice_payload,
                    details={"recording_notice": True}))
                await self._call_adapter(
                    "send", notice_channel, notice_payload,
                    line=stmt.line)
                self.result.actions.append(Action(
                    kind=stmt.kind, text=notice, target=target,
                    details={**options, "guild": guild}))
                await self._call_adapter(
                    "start_recording", guild, options, line=stmt.line)
                return
            options["transcribe"] = bool(
                options.get("transcribe", False))
            options["keep_recording"] = bool(
                options.get("keep_recording", False))
            action = Action(
                kind=stmt.kind, target=target,
                details={**options, "guild": guild})
            self.result.actions.append(action)
            recording = await self._call_adapter(
                "stop_recording", guild, options, line=stmt.line)
            if recording is not None:
                action.details["recording"] = recording
                action.text = to_text(recording)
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
                    clean_speech_text(to_text(args[0]), limit=None))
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
            if stmt.kind == "speak":
                # 💡 上限は bot宣言 speech と環境変数
                # SABA_TTS_MAX_CHARS（こちらが優先）で決まる。
                # 超過時は on_exceed（error / truncate / split）
                limit = self._speech_limit(stmt.line)
                on_exceed = (self.program.bot.speech_on_exceed
                             if self.program.bot else "error")
                if len(text) > limit and on_exceed == "error":
                    raise self.error(
                        f"speak の文章は{limit}文字以内に"
                        "してください。上限は bot 宣言の "
                        "speech { max_chars 数値 } か環境変数 "
                        "SABA_TTS_MAX_CHARS で変えられ、"
                        "on_exceed split / truncate も選べます。",
                        stmt.line)
                if on_exceed == "truncate":
                    chunks = [text[:limit]]
                elif on_exceed == "split":
                    chunks = split_speech(text, limit)
                else:
                    chunks = [text]
                if view.queue_count + len(chunks) > VOICE_QUEUE_LIMIT:
                    raise self.error(
                        f"再生キューがいっぱいです"
                        f"（{VOICE_QUEUE_LIMIT}件まで）。"
                        "stop_playback で止めるか、終わるまで"
                        "待ってください。", stmt.line)
                for chunk in chunks:
                    self.result.actions.append(Action(
                        kind=stmt.kind, text=chunk, target=target,
                        details={**options, "guild": guild}))
                    await self._call_adapter(
                        stmt.kind, guild, chunk, options,
                        line=stmt.line)
                return
            self.result.actions.append(Action(
                kind=stmt.kind, text=text, target=target,
                details={**options, "guild": guild}))
            await self._call_adapter(
                stmt.kind, guild, text, options, line=stmt.line)
            return
        if stmt.kind == "start_video":
            if not view.connected:
                raise self.error(
                    "まだVCに参加していません。"
                    "先に join_voice で参加してください。", stmt.line)
            text = to_text(args[0]).strip()
            self._check_video_path(text, stmt.line)
            options["loop"] = bool(options.get("loop", False))
            self.result.actions.append(Action(
                kind=stmt.kind, text=text, target=target,
                details={**options, "guild": guild}))
            await self._call_adapter(
                stmt.kind, guild, text, options, line=stmt.line)
            return
        # 💡 leave_voice / pause_playback / resume_playback /
        # 💡 stop_playback / stop_video
        self.result.actions.append(Action(
            kind=stmt.kind, text=text, target=target,
            details={**options, "guild": guild}))
        await self._call_adapter(stmt.kind, guild, options, line=stmt.line)

    def _speech_limit(self, line: int) -> int:
        """speak の文字数上限。環境変数が bot宣言より優先。"""
        limit = (self.program.bot.speech_max_chars
                 if self.program.bot else SPEECH_LIMIT)
        raw = str(self._environ().get(
            "SABA_TTS_MAX_CHARS", "") or "").strip()
        if raw:
            try:
                value = int(raw)
            except ValueError:
                raise self.error(
                    "環境変数 SABA_TTS_MAX_CHARS は整数に"
                    "してください。", line) from None
            if not 1 <= value <= 2000:
                raise self.error(
                    "環境変数 SABA_TTS_MAX_CHARS は1〜2000に"
                    "してください。", line)
            limit = value
        return limit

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
        func = self._adapter_methods.get(method, _MISSING)
        if func is _MISSING:
            func = getattr(self.adapter, method, None)
            self._adapter_methods[method] = func
        if func is None:
            return None
        try:
            outcome = func(*args)
            if _awaitable(outcome):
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
    # 💡 実行値は倍精度へそろえる（大きな整数は丸める）
    async def eval_expr(self, expr: Any) -> Any:
        return normalize_number(
            await self._eval_expr_inner(expr))

    async def _eval_expr_inner(self, expr: Any) -> Any:
        if type(expr) is ast.Literal:
            return expr.value
        filename = getattr(expr, "filename", None)
        if filename and filename != self._current_filename:
            self._current_filename = filename
        if isinstance(expr, ast.StringTemplate):
            chunks: list[str] = []
            for part in expr.parts:
                if isinstance(part, str):
                    chunks.append(part)
                else:
                    chunks.append(to_text(await self.eval_expr(part)))
            return "".join(chunks)
        if isinstance(expr, ast.ListLiteral):
            if len(expr.items) > LIST_LIMIT:
                raise self.error(
                    f"リストは{LIST_LIMIT}件までです。", expr.line)
            return [await self.eval_expr(item) for item in expr.items]
        if isinstance(expr, ast.RecordLiteral):
            if len(expr.items) > LIST_LIMIT:
                raise self.error(
                    f"辞書は{LIST_LIMIT}件までです。", expr.line)
            record: dict[str, Any] = {}
            for key, value_expr in expr.items:
                if key in record:
                    raise self.error(
                        f"レコードのキー {key} が重なっています。",
                        expr.line)
                record[key] = await self.eval_expr(value_expr)
            return record
        if isinstance(expr, ast.Index):
            target = await self.eval_expr(expr.target)
            index = await self.eval_expr(expr.index)
            if isinstance(target, dict):
                if not isinstance(index, str):
                    raise self.error(
                        "レコードのキーは文字列にしてください。",
                        expr.line)
                if index not in target:
                    raise self.error(
                        f"レコードにキー {index} がありません。",
                        expr.line)
                return target[index]
            if not isinstance(target, (list, str)):
                raise self.error(
                    "添字を使えるのはリスト・文字列・レコードです。",
                    expr.line)
            if (not self._is_number(index)
                    or not float(index).is_integer()):
                raise self.error(
                    "添字は整数にしてください。", expr.line)
            position = int(index)
            if position < 0:
                position += len(target)
            if not 0 <= position < len(target):
                raise self.error(
                    f"添字 {int(index)} は範囲外です"
                    f"（{len(target)}件）。", expr.line)
            return target[position]
        if isinstance(expr, ast.Var):
            if expr.name not in self.env:
                raise self.error(f"変数 {expr.name} がありません。", expr.line)
            return self.env[expr.name]
        if isinstance(expr, ast.Property):
            target = await self.eval_expr(expr.target)
            return await self._get_property(target, expr.name, expr.line)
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
        if isinstance(expr, ast.Send):
            return await self._exec_send(expr)
        if isinstance(expr, (ast.Reply, ast.Followup)):
            return await self._exec_reply(expr)
        if isinstance(expr, ast.Call):
            return await self._eval_call(expr)
        if isinstance(expr, ast.Binary):
            return await self._eval_binary(expr)
        raise self.error("知らない式です。", getattr(expr, "line", 1))

    # 📌 関数呼び出し
    async def call_function(self, name: str, args: list[Any],
                            line: int = 1) -> Any:
        """名前でユーザー定義関数を呼ぶ（オートコンプリート用）。"""
        decl = next((d for d in self.program.functions
                     if d.name == name), None)
        if decl is None:
            raise self.error(f"関数 {name} がありません。", line)
        return await self._call_function(decl, args, line)

    async def _call_function(self, decl: Any, args: list[Any],
                             line: int) -> Any:
        if len(args) != len(decl.params):
            raise self.error(
                f"関数 {decl.name} の引数は{len(decl.params)}個です。",
                line)
        if self._call_depth >= CALL_DEPTH_LIMIT:
            raise self.error(
                "関数の呼び出しが深すぎます。再帰を見直してください。",
                line)
        # 💡 関数は文脈変数と引数だけを見て、呼び出し元の局所変数は見ない
        saved_env = self.env
        new_env: dict[str, Any] = dict(self.context)
        for key in ("guild_store", "member_store", "global_store",
                    "voice"):
            if key in saved_env:
                new_env[key] = saved_env[key]
        for (param_name, _type_name), value in zip(decl.params, args):
            new_env[param_name] = value
        self.env = new_env
        self._call_depth += 1
        try:
            for stmt in decl.body:
                await self.exec_statement(stmt)
            return None
        except _ReturnSignal as signal:
            return signal.value
        finally:
            self._call_depth -= 1
            self.env = saved_env

    # 📌 組み込みの補助

    def _check_video_path(self, text: str, line: int) -> None:
        # 💡 安全側として、Botフォルダ内の相対パスだけを許可する
        if "://" in text or text.startswith(("http:", "https:")):
            raise self.error(
                "start_video ではURLを配信できません。Botフォルダへ"
                "置いた動画ファイルの相対パスを指定してください。", line)
        if (not text or text.startswith(("/", "~"))
                or ".." in text.replace("\\", "/").split("/")):
            raise self.error(
                "start_video のパスはBotフォルダ内の相対パスに"
                "してください（例: video/clip.mp4）。", line)
        suffix = "." + text.rsplit(".", 1)[-1].lower() \
            if "." in text else ""
        if suffix not in {".mp4", ".mov", ".webm", ".mkv"}:
            raise self.error(
                "start_video できるのは mp4、mov、webm、mkv "
                "ファイルです。", line)
    def _require_args(self, name: str, args: list[Any],
                      counts: set[int], line: int) -> None:
        if len(args) not in counts:
            raise self.error(
                f"{name} の引数の数が正しくありません。", line)

    def _require_number(self, name: str, value: Any, line: int) -> float:
        if not self._is_number(value):
            raise self.error(f"{name} の引数は数値にしてください。", line)
        return float(value)

    def _require_int(self, name: str, value: Any, line: int) -> int:
        number = self._require_number(name, value, line)
        if not number.is_integer():
            raise self.error(f"{name} の引数は整数にしてください。", line)
        return int(number)

    def _require_list(self, name: str, value: Any, line: int) -> list[Any]:
        if not isinstance(value, list):
            raise self.error(f"{name} の引数はリストにしてください。", line)
        return value

    # 📌 store呼び出し（SQLiteは専用スレッドで実行する）
    async def _store_call(self, backend: Any, method: str,
                          *args: Any, **kwargs: Any) -> Any:
        """保存先の同期操作を呼ぶ。

        SQLiteは他プロセスとの競合で busy_timeout（5秒）まで
        待つことがあるため専用スレッドへ逃がし、イベント
        ループを止めない。メモリ保存はその場で実行する。
        """
        func = getattr(backend, method)
        run_async = getattr(backend, "run_async", None)
        if run_async is None:
            return func(*args, **kwargs)
        return await run_async(func, *args, **kwargs)

    def _history_decl(self, name: Any, line: int) -> Any:
        decl = next((d for d in self.program.histories
                     if d.name == name), None)
        if decl is None:
            raise self.error(
                f"履歴 {name} が宣言されていません。"
                f"history {name} {{ limit 1000 }} のように"
                "宣言してください。", line)
        return decl

    def _history_backend(self, decl: Any, line: int) -> Any:
        """履歴の保存先。shared の履歴だけ共有側へ振り分ける。"""
        if not getattr(decl, "shared", False):
            return self.store
        if self.shared_store is None:
            raise self.error(
                f"共有履歴 {decl.name} の保存先が指定されて"
                "いません。--shared-store か環境変数 "
                f"{SHARED_STORE_ENV} で、共有するBot全員に同じ"
                "SQLiteファイルを指定してください。", line)
        return self.shared_store

    def _guild_id(self) -> str:
        guild = self.env.get("guild") or self.context.get("guild")
        return str(getattr(guild, "id", "") or "")

    # 📌 文字列・辞書・日付時刻・HTTP・リマインダーの組み込み
    def _require_text(self, name: str, value: Any, line: int) -> str:
        if not isinstance(value, str):
            raise self.error(
                f"{name} の引数は文字列にしてください。", line)
        if len(value) > 100000:
            raise self.error(
                f"{name} の文字列は100000文字までです。", line)
        return value

    def _require_record(self, name: str, value: Any,
                        line: int) -> dict[str, Any]:
        if not isinstance(value, dict):
            raise self.error(
                f"{name} の引数は辞書（レコード）にしてください。",
                line)
        return value

    def _string_builtin(self, name: str, args: list[Any],
                        line: int) -> Any:
        if name in {"trim", "strip", "lower", "upper", "title_case",
                    "capitalize", "reverse_text", "lines", "words",
                    "is_blank"}:
            self._require_args(name, args, {1}, line)
            text = self._require_text(name, args[0], line)
            if name in {"trim", "strip"}:
                return text.strip()
            if name == "lower":
                return text.lower()
            if name == "upper":
                return text.upper()
            if name == "title_case":
                return text.title()
            if name == "capitalize":
                return text.capitalize()
            if name == "reverse_text":
                return text[::-1]
            if name == "lines":
                return text.splitlines()[:LIST_LIMIT]
            if name == "words":
                return text.split()[:LIST_LIMIT]
            return not text.strip()
        if name in {"starts_with", "ends_with",
                    "index_of", "find_text", "last_index_of",
                    "remove_prefix", "remove_suffix", "matches",
                    "count_text"}:
            self._require_args(name, args, {2}, line)
            text = self._require_text(name, args[0], line)
            other = self._require_text(name, args[1], line)
            if name == "starts_with":
                return text.startswith(other)
            if name == "ends_with":
                return text.endswith(other)
            if name in {"index_of", "find_text"}:
                return text.find(other)
            if name == "last_index_of":
                return text.rfind(other)
            if name == "remove_prefix":
                return (text[len(other):]
                        if other and text.startswith(other) else text)
            if name == "remove_suffix":
                return (text[:-len(other)]
                        if other and text.endswith(other) else text)
            if name == "matches":
                if len(other) > 200:
                    raise self.error(
                        "matches のパターンは200文字までです。", line)
                return fnmatch.fnmatchcase(text, other)
            if name == "count_text":
                if not other:
                    raise self.error(
                        "count_text の2番目が空です。", line)
                return text.count(other)
        if name == "replace":
            self._require_args(name, args, {3}, line)
            text = self._require_text(name, args[0], line)
            before = self._require_text(name, args[1], line)
            after = self._require_text(name, args[2], line)
            if not before:
                raise self.error(
                    "replace の2番目が空です。", line)
            result = text.replace(before, after)
            if len(result) > 100000:
                raise self.error(
                    "replace の結果が長すぎます。", line)
            return result
        if name == "split":
            self._require_args(name, args, {1, 2}, line)
            text = self._require_text(name, args[0], line)
            if len(args) == 1:
                return text.split()[:LIST_LIMIT]
            separator = self._require_text(name, args[1], line)
            if not separator:
                raise self.error("split の区切りが空です。", line)
            parts = text.split(separator)
            if len(parts) > LIST_LIMIT:
                raise self.error(
                    f"split の結果は{LIST_LIMIT}件までです。", line)
            return parts
        if name in {"substring", "slice_text"}:
            self._require_args(name, args, {2, 3}, line)
            text = self._require_text(name, args[0], line)
            start = self._require_int(name, args[1], line)
            end = (self._require_int(name, args[2], line)
                   if len(args) > 2 else len(text))
            if start < 0:
                start += len(text)
            if end < 0:
                end += len(text)
            start = min(max(start, 0), len(text))
            end = min(max(end, 0), len(text))
            return text[start:end] if end >= start else ""
        if name == "repeat_text":
            self._require_args(name, args, {2}, line)
            text = self._require_text(name, args[0], line)
            count = self._require_int(name, args[1], line)
            if not 0 <= count <= 10000 or len(text) * count > 100000:
                raise self.error(
                    "repeat_text の結果は100000文字までです。", line)
            return text * count
        if name in {"pad_left", "pad_right"}:
            self._require_args(name, args, {2, 3}, line)
            text = self._require_text(name, args[0], line)
            width = self._require_int(name, args[1], line)
            fill = (self._require_text(name, args[2], line)
                    if len(args) > 2 else " ")
            if not 0 <= width <= 10000 or len(fill) != 1:
                raise self.error(
                    f"{name} の幅は0〜10000、埋める文字は1文字に"
                    "してください。", line)
            return (text.rjust(width, fill) if name == "pad_left"
                    else text.ljust(width, fill))
        if name == "truncate_text":
            self._require_args(name, args, {2, 3}, line)
            text = self._require_text(name, args[0], line)
            limit = self._require_int(name, args[1], line)
            suffix = (self._require_text(name, args[2], line)
                      if len(args) > 2 else "…")
            if not 0 <= limit <= 100000:
                raise self.error(
                    "truncate_text の上限が正しくありません。", line)
            if len(text) <= limit:
                return text
            if limit <= len(suffix):
                return suffix[:limit]
            return text[:limit - len(suffix)] + suffix
        if name in {"parse_number", "to_number"}:
            self._require_args(name, args, {1}, line)
            if self._is_number(args[0]):
                return args[0]
            text = self._require_text(name, args[0], line).strip()
            try:
                value = float(text.replace(",", ""))
            except ValueError:
                raise self.error(
                    f"{name} で数値にできませんでした: {text[:50]}",
                    line) from None
            if not math.isfinite(value):
                raise self.error(
                    f"{name} の結果が有限の数値ではありません。", line)
            return int(value) if value.is_integer() else value
        if name in {"to_text", "to_string"}:
            self._require_args(name, args, {1}, line)
            return to_text(args[0])
        if name == "format_number":
            self._require_args(name, args, {1, 2}, line)
            value = self._require_number(name, args[0], line)
            decimals = (self._require_int(name, args[1], line)
                        if len(args) > 1 else 0)
            if not 0 <= decimals <= 10:
                raise self.error(
                    "format_number の小数桁は0〜10にしてください。",
                    line)
            return f"{value:,.{decimals}f}"
        if name in {"replace_dict", "apply_dictionary"}:
            # 💡 最長一致で置換し、置換結果は再置換しない
            self._require_args(name, args, {2}, line)
            text = self._require_text(name, args[0], line)
            mapping = self._require_record(name, args[1], line)
            try:
                return _replace_dict(text, mapping)
            except SabaError as exc:
                raise self.error(exc.message, line) from exc
        if name in {"round_number", "floor_number", "ceil_number",
                    "abs_number"}:
            self._require_args(
                name, args, {1, 2} if name == "round_number" else {1},
                line)
            value = self._require_number(name, args[0], line)
            if name == "abs_number":
                return abs(value)
            if name == "floor_number":
                return math.floor(value)
            if name == "ceil_number":
                return math.ceil(value)
            digits = (self._require_int(name, args[1], line)
                      if len(args) > 1 else 0)
            if not -10 <= digits <= 10:
                raise self.error(
                    "round_number の桁は-10〜10にしてください。",
                    line)
            return round_number(value, digits)
        if name in {"percent", "format_percent"}:
            self._require_args(name, args, {1, 2}, line)
            value = self._require_number(name, args[0], line)
            digits = (self._require_int(name, args[1], line)
                      if len(args) > 1 else 1)
            if not 0 <= digits <= 10:
                raise self.error(
                    f"{name} の小数桁は0〜10にしてください。", line)
            return format_percent(value, digits)
        if name == "clamp_number":
            self._require_args(name, args, {3}, line)
            value = self._require_number(name, args[0], line)
            low = self._require_number(name, args[1], line)
            high = self._require_number(name, args[2], line)
            if low > high:
                raise self.error(
                    "clamp_number は小さい順に書いてください"
                    "（例: clamp_number(x, 0, 100)）。", line)
            return min(max(value, low), high)
        if name in {"min_number", "max_number"}:
            self._require_args(name, args, {2}, line)
            first = self._require_number(name, args[0], line)
            second = self._require_number(name, args[1], line)
            return (min(first, second) if name == "min_number"
                    else max(first, second))
        raise self.error(f"{name} は呼び出せません。", line)

    def _dict_builtin(self, name: str, args: list[Any],
                      line: int) -> Any:
        if name in {"values", "dict_values", "entries",
                    "dict_entries"}:
            self._require_args(name, args, {1}, line)
            record = self._require_record(name, args[0], line)
            if name in {"values", "dict_values"}:
                return list(record.values())
            return [{"key": key, "value": value}
                    for key, value in record.items()]
        if name in {"dict_get", "get_value"}:
            self._require_args(name, args, {2, 3}, line)
            record = self._require_record(name, args[0], line)
            key = self._require_text(name, args[1], line)
            return record.get(key, args[2] if len(args) > 2 else None)
        if name in {"dict_set", "set_value"}:
            self._require_args(name, args, {3}, line)
            record = self._require_record(name, args[0], line)
            key = self._require_text(name, args[1], line)
            if len(record) >= LIST_LIMIT and key not in record:
                raise self.error(
                    f"辞書は{LIST_LIMIT}件までです。", line)
            record[key] = args[2]
            return record
        if name in {"dict_remove", "remove_key", "delete_key"}:
            self._require_args(name, args, {2}, line)
            record = self._require_record(name, args[0], line)
            key = self._require_text(name, args[1], line)
            return record.pop(key, None)
        if name in {"dict_has", "has_key"}:
            self._require_args(name, args, {2}, line)
            record = self._require_record(name, args[0], line)
            return self._require_text(name, args[1], line) in record
        if name in {"dict_merge", "merge_records", "merge"}:
            self._require_args(name, args, {2}, line)
            merged = dict(self._require_record(name, args[0], line))
            merged.update(self._require_record(name, args[1], line))
            if len(merged) > LIST_LIMIT:
                raise self.error(
                    f"辞書は{LIST_LIMIT}件までです。", line)
            return merged
        if name == "dict_from_entries":
            self._require_args(name, args, {1}, line)
            items = self._require_list(name, args[0], line)
            record: dict[str, Any] = {}
            for item in items:
                if isinstance(item, dict) and "key" in item:
                    record[to_text(item["key"])] = item.get("value")
                elif isinstance(item, list) and len(item) == 2:
                    record[to_text(item[0])] = item[1]
                else:
                    raise self.error(
                        "dict_from_entries には key と value を"
                        "持つレコードのリストが必要です。", line)
            return record
        if name == "range":
            self._require_args(name, args, {1, 2, 3}, line)
            numbers = [self._require_int(name, arg, line)
                       for arg in args]
            if len(numbers) == 1:
                start, end, step = 0, numbers[0], 1
            elif len(numbers) == 2:
                start, end, step = numbers[0], numbers[1], 1
            else:
                start, end, step = numbers
            if step == 0:
                raise self.error(
                    "range の刻みは0にできません。", line)
            result = list(range(start, end, step))
            if len(result) > LIST_LIMIT:
                raise self.error(
                    f"range は{LIST_LIMIT}件までです。", line)
            return result
        if name == "enumerate":
            self._require_args(name, args, {1}, line)
            items = self._require_list(name, args[0], line)
            return [{"index": index, "value": value}
                    for index, value in enumerate(items)]
        if name in {"sort_list", "sorted_list"}:
            self._require_args(name, args, {1, 2}, line)
            items = list(self._require_list(name, args[0], line))
            reverse = bool(args[1]) if len(args) > 1 else False
            try:
                return sorted(items, reverse=reverse)
            except TypeError:
                raise self.error(
                    "sort_list の要素の型がそろっていません。",
                    line) from None
        if name in {"reverse_list", "reversed_list"}:
            self._require_args(name, args, {1}, line)
            return list(reversed(
                self._require_list(name, args[0], line)))
        if name in {"unique_list", "unique"}:
            self._require_args(name, args, {1}, line)
            result: list[Any] = []
            for item in self._require_list(name, args[0], line):
                if item not in result:
                    result.append(item)
            return result
        raise self.error(f"{name} は呼び出せません。", line)

    # 📌 日付・時刻
    def _parse_datetime_value(self, value: Any, line: int,
                              timezone_name: Any = None) -> datetime:
        """日時文字列・epoch秒・レコードを UTC の datetime へ。"""
        zone, _name = self._timezone(timezone_name, line)
        if isinstance(value, dict):
            if "timestamp" in value:
                value = value["timestamp"]
            elif "iso" in value:
                value = value["iso"]
            elif "date" in value:
                value = value["date"]
        if self._is_number(value):
            try:
                return datetime.fromtimestamp(
                    float(value), timezone.utc)
            except (OverflowError, OSError, ValueError):
                raise self.error(
                    "日時の数値が範囲外です。", line) from None
        if not isinstance(value, str) or not value.strip():
            raise self.error(
                "日時は ISO 8601 文字列（例: "
                '"2026-12-23T09:00:00+09:00"）か epoch 秒で'
                "書いてください。", line)
        text = value.strip()
        try:
            if re.fullmatch(r"\d{4}-\d{2}-\d{2}", text):
                parsed = datetime.strptime(text, "%Y-%m-%d")
                parsed = parsed.replace(tzinfo=zone)
            elif re.fullmatch(r"\d{2}:\d{2}(:\d{2})?", text):
                today = self._now_utc().astimezone(zone).date()
                clock = datetime.strptime(
                    text, "%H:%M:%S" if len(text) == 8 else "%H:%M")
                parsed = datetime.combine(
                    today, clock.time(), tzinfo=zone)
            else:
                parsed = datetime.fromisoformat(
                    text.replace("Z", "+00:00"))
                if parsed.tzinfo is None:
                    parsed = parsed.replace(tzinfo=zone)
        except ValueError:
            raise self.error(
                f"日時 {text[:60]} を読み取れませんでした。"
                'ISO 8601（例: "2026-12-23T09:00:00+09:00"）で'
                "書いてください。", line) from None
        return parsed.astimezone(timezone.utc)

    def _datetime_record(self, moment: datetime,
                         timezone_name: Any,
                         line: int) -> dict[str, Any]:
        zone, name = self._timezone(timezone_name, line)
        local = moment.astimezone(zone)
        weekday_names = ["monday", "tuesday", "wednesday",
                         "thursday", "friday", "saturday", "sunday"]
        return {
            "iso": local.isoformat(timespec="seconds"),
            "date": local.strftime("%Y-%m-%d"),
            "time": local.strftime("%H:%M:%S"),
            "year": local.year, "month": local.month,
            "day": local.day, "hour": local.hour,
            "minute": local.minute, "second": local.second,
            "weekday": local.isoweekday(),
            "weekday_name": weekday_names[local.weekday()],
            "timestamp": int(moment.timestamp()),
            "timezone": name,
        }

    def _datetime_builtin(self, name: str, args: list[Any],
                          line: int) -> Any:
        if name in {"now", "now_text", "today", "current_time"}:
            self._require_args(name, args, {0, 1}, line)
            zone_name = args[0] if args else None
            record = self._datetime_record(
                self._now_utc(), zone_name, line)
            if name == "now":
                return record
            if name == "now_text":
                return record["iso"]
            return record["date"] if name == "today" else record["time"]
        if name == "timestamp":
            self._require_args(name, args, {0, 1}, line)
            if not args:
                return int(self._now_utc().timestamp())
            return int(self._parse_datetime_value(
                args[0], line).timestamp())
        if name in {"date_parts", "parse_datetime"}:
            self._require_args(name, args, {1, 2}, line)
            zone_name = args[1] if len(args) > 1 else None
            moment = self._parse_datetime_value(
                args[0], line, zone_name)
            return self._datetime_record(moment, zone_name, line)
        if name == "format_datetime":
            self._require_args(name, args, {2, 3}, line)
            pattern = self._require_text(name, args[1], line)
            if len(pattern) > 100:
                raise self.error(
                    "format_datetime の形式は100文字までです。", line)
            allowed = set("YymdHMSjUWwAaBbBpPzZ%")
            for code in re.findall(r"%(.)", pattern):
                if code not in allowed:
                    raise self.error(
                        f"format_datetime で %{code} は使えません。",
                        line)
            zone_name = args[2] if len(args) > 2 else None
            zone, _zone_name = self._timezone(zone_name, line)
            moment = self._parse_datetime_value(
                args[0], line, zone_name)
            return moment.astimezone(zone).strftime(pattern)
        if name in {"add_seconds", "add_minutes", "add_hours",
                    "add_days"}:
            self._require_args(name, args, {2, 3}, line)
            zone_name = args[2] if len(args) > 2 else None
            moment = self._parse_datetime_value(
                args[0], line, zone_name)
            amount = self._require_number(name, args[1], line)
            factor = {"add_seconds": 1, "add_minutes": 60,
                      "add_hours": 3600, "add_days": 86400}[name]
            if abs(amount * factor) > 100 * 365 * 86400:
                raise self.error(
                    f"{name} の幅が大きすぎます。", line)
            shifted = moment + timedelta(seconds=amount * factor)
            return self._datetime_record(
                shifted, zone_name, line)["iso"]
        if name in {"seconds_between", "minutes_between",
                    "hours_between", "days_between",
                    "is_before", "is_after"}:
            self._require_args(name, args, {2}, line)
            first = self._parse_datetime_value(args[0], line)
            second = self._parse_datetime_value(args[1], line)
            if name == "is_before":
                return first < second
            if name == "is_after":
                return first > second
            seconds = (second - first).total_seconds()
            factor = {"seconds_between": 1, "minutes_between": 60,
                      "hours_between": 3600,
                      "days_between": 86400}[name]
            value = seconds / factor
            return int(value) if float(value).is_integer() else value
        if name in {"weekday", "weekday_name", "is_today"}:
            self._require_args(name, args, {1, 2}, line)
            zone_name = args[1] if len(args) > 1 else None
            moment = self._parse_datetime_value(
                args[0], line, zone_name)
            record = self._datetime_record(moment, zone_name, line)
            if name == "weekday":
                return record["weekday"]
            if name == "weekday_name":
                return record["weekday_name"]
            today = self._datetime_record(
                self._now_utc(), zone_name, line)["date"]
            return record["date"] == today
        if name == "time_until":
            self._require_args(name, args, {1}, line)
            moment = self._parse_datetime_value(args[0], line)
            return int((moment - self._now_utc()).total_seconds())
        if name == "duration_text":
            self._require_args(name, args, {1}, line)
            seconds = int(self._require_number(name, args[0], line))
            sign = "-" if seconds < 0 else ""
            rest = abs(seconds)
            days, rest = divmod(rest, 86400)
            hours, rest = divmod(rest, 3600)
            minutes, secs = divmod(rest, 60)
            parts = []
            if days:
                parts.append(f"{days}日")
            if hours:
                parts.append(f"{hours}時間")
            if minutes:
                parts.append(f"{minutes}分")
            if secs or not parts:
                parts.append(f"{secs}秒")
            return sign + "".join(parts)
        raise self.error(f"{name} は呼び出せません。", line)

    # 📌 外部HTTP通信
    async def _http_builtin(self, name: str, args: list[Any],
                            line: int) -> Any:
        bot = self.program.bot
        allow_hosts = list(bot.http_allow_hosts) if bot else []
        allow_local = list(bot.http_allow_local) if bot else []
        allow_http = bool(bot.http_allow_http) if bot else False
        default_timeout = bot.http_timeout if bot else 5.0
        default_max = bot.http_max_bytes if bot else 262144
        option_keys = {
            "headers", "body", "json", "timeout", "max_bytes",
            "follow_redirects", "bearer_env", "header_env", "query"}
        if name == "http_request":
            self._require_args(name, args, {2, 3}, line)
            method = to_text(args[0]).upper()
            url = args[1]
            options = args[2] if len(args) > 2 else {}
        elif name in {"http_get", "http_delete", "http_head"}:
            self._require_args(name, args, {1, 2}, line)
            method = name.removeprefix("http_").upper()
            url = args[0]
            options = args[1] if len(args) > 1 else {}
        else:
            self._require_args(name, args, {1, 2, 3}, line)
            method = name.removeprefix("http_").upper()
            url = args[0]
            options = {}
            if len(args) > 1 and args[1] is not None:
                payload = args[1]
                if (isinstance(payload, dict) and payload
                        and set(payload) <= option_keys
                        and set(payload) & option_keys):
                    options = dict(payload)
                elif isinstance(payload, dict) or isinstance(
                        payload, list):
                    options = {"json": payload}
                else:
                    options = {"body": to_text(payload)}
            if len(args) > 2 and args[2] is not None:
                if not isinstance(args[2], dict):
                    raise self.error(
                        f"{name} のオプションはレコードに"
                        "してください。", line)
                options.update(args[2])
        if options is None:
            options = {}
        if not isinstance(options, dict):
            raise self.error(
                f"{name} のオプションはレコードにしてください。",
                line)
        if not isinstance(url, str):
            raise self.error(
                f"{name} のURLは文字列にしてください。", line)
        # 💡 偽Discordでも許可先・SSRFの形は同じに検査する
        from .http_client import perform_request, prepare_request

        prepared = prepare_request(
            method, url, options, allow_hosts, allow_http,
            default_timeout, default_max, line,
            self._current_filename, allow_local=allow_local)
        handler = getattr(self.adapter, "http_request", None)
        if handler is not None:
            outcome = handler(prepared)
            if _awaitable(outcome):
                outcome = await outcome
            if not isinstance(outcome, dict) or "status" not in outcome:
                raise self.error(
                    "http の応答が正しくありません。", line)
            result = outcome
        else:
            import asyncio

            result = await asyncio.to_thread(
                perform_request, method, url, options, allow_hosts,
                allow_http, default_timeout, default_max, line,
                self._current_filename, allow_local=allow_local)
        self.result.actions.append(Action(
            kind="http_request", text=url,
            details={"method": method, "url": url,
                     "status": result.get("status")}))
        return result

    # 📌 リマインダー
    def _public_reminder(self, record: dict[str, Any]) -> dict[str, Any]:
        due = datetime.fromtimestamp(
            float(record["due_at"]), timezone.utc)
        return {
            "id": str(record["id"]), "name": record["name"],
            "due_at": self._datetime_record(due, None, 1)["iso"],
            "guild_id": record.get("guild_id", ""),
            "channel_id": record.get("channel_id", ""),
            "member_id": record.get("member_id", ""),
            "payload": dict(record.get("payload") or {}),
        }

    async def _schedule_reminder(
            self, name: str, args: list[Any] | None,
            payload: dict[str, Any] | None, delay: float,
            line: int) -> dict[str, Any]:
        decl = next((d for d in self.program.reminders
                     if d.name == name), None)
        if decl is None:
            raise self.error(
                f"reminder {name} が宣言されていません。"
                f"reminder {name} {{ ... }} のように"
                "宣言してください。", line)
        if args is not None:
            if len(args) != len(decl.params):
                raise self.error(
                    f"reminder {name} の引数は"
                    f"{len(decl.params)}個です。", line)
            payload = {
                param: value
                for (param, _type), value in zip(decl.params, args)}
        payload = dict(payload or {})
        known = {param for param, _type in decl.params}
        for key in payload:
            if key not in known:
                raise self.error(
                    f"reminder {name} に引数 {key} はありません。",
                    line)
        missing = [param for param, _type in decl.params
                   if param not in payload]
        if missing:
            raise self.error(
                f"reminder {name} の引数 "
                + "、".join(missing) + " がありません。", line)
        if not math.isfinite(delay) or not 1 <= delay <= 365 * 86400:
            raise self.error(
                "リマインダーの遅延は1秒〜365日にしてください。",
                line)
        try:
            encoded = canonical_json_dumps(payload)
        except (TypeError, ValueError):
            raise self.error(
                "リマインダーの引数には文字列・数値・真偽値・"
                "リスト・辞書だけ入れられます。", line) from None
        if len(encoded) > 8000:
            raise self.error(
                "リマインダーの引数は8000文字以内にしてください。",
                line)
        guild = self.env.get("guild") or self.context.get("guild")
        channel = self.env.get("channel") or self.context.get(
            "channel")
        member = (self.context.get("author")
                  or self.context.get("member")
                  or self.env.get("author")
                  or self.env.get("member"))
        guild_id = str(getattr(guild, "id", "") or "")
        channel_id = str(getattr(channel, "id", "") or "")
        member_id = str(getattr(member, "id", "") or "")
        if decl.guild_only and not guild_id:
            raise self.error(
                f"reminder {name} はサーバー内だけで予約できます。",
                line)
        count_total = await self._store_call(
            self.store, "count_reminders")
        if count_total >= 10000:
            raise self.error(
                "未実行のリマインダーが上限（10000件）に"
                "達しています。", line)
        if member_id and await self._store_call(self.store, "count_reminders",
                guild_id or None, member_id) >= 100:
            raise self.error(
                "未実行のリマインダーは1人100件までです。", line)
        if guild_id and await self._store_call(self.store, "count_reminders",
                guild_id) >= 1000:
            raise self.error(
                "未実行のリマインダーは1サーバー1000件までです。",
                line)
        due_at = self._now_utc().timestamp() + delay
        record = await self._store_call(self.store, "schedule_reminder",
            name, due_at, guild_id, channel_id, member_id, payload,
            guild_name=str(getattr(guild, "name", "") or ""),
            channel_name=str(getattr(channel, "name", "") or ""),
            member_name=str(
                getattr(member, "display_name", "")
                or getattr(member, "name", "") or ""))
        public = self._public_reminder(record)
        self.result.actions.append(Action(
            kind="reminder_scheduled", text=name,
            details={"reminder": public}))
        return public

    def _reminder_scope(self) -> tuple[str | None, str | None]:
        guild = self.env.get("guild") or self.context.get("guild")
        member = (self.context.get("author")
                  or self.context.get("member"))
        guild_id = str(getattr(guild, "id", "") or "") or None
        member_id = str(getattr(member, "id", "") or "") or None
        return guild_id, member_id

    async def _reminder_builtin(self, name: str, args: list[Any],
                                line: int) -> Any:
        if name == "schedule_reminder":
            self._require_args(name, args, {2, 3}, line)
            reminder_name = self._require_text(name, args[0], line)
            delay = self._require_number(name, args[1], line)
            payload = args[2] if len(args) > 2 else {}
            if payload is None:
                payload = {}
            if not isinstance(payload, dict):
                raise self.error(
                    "schedule_reminder の3番目は辞書に"
                    "してください。", line)
            return await self._schedule_reminder(
                reminder_name, None, payload, float(delay), line)
        guild_id, member_id = self._reminder_scope()
        if name == "cancel_reminder":
            self._require_args(name, args, {1}, line)
            reminder_id = to_text(args[0]).strip()
            cancelled = await self._store_call(self.store, "cancel_reminder",
                reminder_id, guild_id, member_id)
            if cancelled:
                self.result.actions.append(Action(
                    kind="reminder_cancelled", text=reminder_id,
                    details={"id": reminder_id}))
            return cancelled
        if name == "list_reminders":
            self._require_args(name, args, {0, 1}, line)
            limit = (self._require_int(name, args[0], line)
                     if args else 20)
            if not 1 <= limit <= 100:
                raise self.error(
                    "list_reminders の件数は1〜100にしてください。",
                    line)
            return [self._public_reminder(record)
                    for record in await self._store_call(
                        self.store, "list_reminders",
                        guild_id, member_id, limit)]
        if name == "reminder_count":
            self._require_args(name, args, {0}, line)
            return await self._store_call(
                self.store, "count_reminders", guild_id, member_id)
        raise self.error(f"{name} は呼び出せません。", line)

    # 📌 環境変数とBotオーナー
    def _environ(self) -> Any:
        """環境変数の読み取り元。

        偽Discordは渡された辞書だけを見る（既定は空で、
        実環境は読まない）。実接続はプロセスの環境変数。
        """
        environ = getattr(self.adapter, "environ", None)
        return os.environ if environ is None else environ

    def _env_name_arg(self, name: str, args: list[Any],
                      line: int) -> str:
        """環境変数名の引数を検査する（固定文字列・許可リスト）。"""
        env_name = args[0] if args else None
        if not isinstance(env_name, str):
            raise self.error(
                f"{name} の1番目は環境変数名の固定文字列に"
                f'してください（例: {name}("ALLOWED_GUILD_IDS")）。',
                line)
        problem = env_name_problem(env_name)
        if problem is not None:
            raise self.error(problem, line)
        if env_name not in allowed_env_names(self.program):
            raise self.error(
                f"環境変数 {env_name} は bot 宣言の env allow に"
                "ありません。bot 宣言へ "
                f'env {{ allow "{env_name}" }} のように'
                "許可してください。", line)
        return env_name

    def _env_override_backend(self, name: str, env_name: str,
                              line: int) -> Any:
        """上書き用共有store。未宣言・未指定は日本語エラー。"""
        if env_name not in override_env_names(self.program):
            raise self.error(
                f"環境変数 {env_name} は上書きが許可されていません。"
                "bot 宣言へ env { allow "
                f'"{env_name}" override "{env_name}" }} のように'
                "明示してください（既定では環境変数は"
                "読み取り専用です）。", line)
        if self.shared_store is None:
            raise self.error(
                f"環境変数 {env_name} の上書き保存先が指定されて"
                "いません。--shared-store か環境変数 "
                f"{SHARED_STORE_ENV} で、共有するBot全員に同じ"
                "SQLiteファイルを指定してください。", line)
        if not hasattr(self.shared_store, "mutate_env_override"):
            raise self.error(
                "この保存先では環境変数の上書きを使えません。", line)
        return self.shared_store

    async def _env_override_state(self, env_name: str,
                            line: int) -> dict[str, Any] | None:
        """上書き宣言がある名前の状態。無ければ None。"""
        if env_name not in override_env_names(self.program):
            return None
        backend = self._env_override_backend(
            "env", env_name, line)
        try:
            return await self._store_call(
                backend, "get_env_override", env_name)
        except SabaError as exc:
            raise self.error(exc.message, line) from exc

    async def _effective_env(self, env_name: str, default: str,
                       line: int) -> tuple[str, dict[str, Any] | None]:
        """初期値へ上書きを当てた実効値と上書き状態。

        上書きの値（env_set）があればそれが初期値を差し替え、
        空文字列への差し替えで初期値を無効化できる。
        """
        state = await self._env_override_state(env_name, line)
        if state is not None and state.get("has_set"):
            return str(state.get("set", "")), state
        value = env_value(self.program, env_name, self._environ())
        return (default if value is None else value), state

    async def _env_builtin(self, name: str, args: list[Any],
                     line: int) -> Any:
        self._require_args(name, args, {1, 2}, line)
        env_name = self._env_name_arg(name, args, line)
        default = ""
        if len(args) > 1:
            if not isinstance(args[1], str):
                raise self.error(
                    f"{name} の2番目（未設定時の値）は文字列に"
                    "してください。", line)
            default = args[1]
        value, state = await self._effective_env(env_name, default, line)
        if name == "env":
            return value
        base = parse_env_list(value)
        if state is None:
            return base
        return effective_env_list(base, state)

    async def _env_override_builtin(self, name: str, args: list[Any],
                              line: int) -> Any:
        """共有store側の上書きを書き換える組み込み。

        環境変数そのものは書き換えない。env_set は値の差し替え、
        env_list_add / env_list_remove はリストへの追加と
        削除印で、初期リストの項目も削除印で無効化できる。
        記録には名前と操作だけを残し、値は残さない。
        """
        self._require_args(
            name, args,
            {2} if name in {"env_set", "env_list_add",
                            "env_list_remove"} else {1}, line)
        env_name = self._env_name_arg(name, args, line)
        backend = self._env_override_backend(name, env_name, line)
        value = ""
        if len(args) > 1:
            if not isinstance(args[1], str):
                raise self.error(
                    f"{name} の2番目は文字列にしてください。", line)
            value = args[1]
            if name == "env_set":
                if len(value) > ENV_OVERRIDE_VALUE_LIMIT:
                    raise self.error(
                        f"env_set の値は{ENV_OVERRIDE_VALUE_LIMIT}"
                        "文字以内にしてください。", line)
            else:
                value = value.strip()
                if (not value
                        or len(value) > ENV_OVERRIDE_ITEM_LIMIT
                        or any(ch.isspace() or ch == ","
                               for ch in value)):
                    raise self.error(
                        f"{name} の項目は空白・カンマを含まない"
                        f"1〜{ENV_OVERRIDE_ITEM_LIMIT}文字に"
                        "してください（例: guild.id）。", line)

        def change(state: dict[str, Any]) -> dict[str, Any]:
            updated = {
                "has_set": bool(state.get("has_set")),
                "set": str(state.get("set", "")),
                "add": list(state.get("add", [])),
                "remove": list(state.get("remove", [])),
            }
            if name == "env_set":
                updated["has_set"] = True
                updated["set"] = value
            elif name == "env_clear":
                updated["has_set"] = False
                updated["set"] = ""
            elif name == "env_list_add":
                if value in updated["remove"]:
                    updated["remove"].remove(value)
                if value not in updated["add"]:
                    if len(updated["add"]) >= (
                            ENV_OVERRIDE_LIST_LIMIT):
                        raise self.error(
                            "env_list_add の追加は"
                            f"{ENV_OVERRIDE_LIST_LIMIT}件までです。",
                            line)
                    updated["add"].append(value)
            elif name == "env_list_remove":
                if value in updated["add"]:
                    updated["add"].remove(value)
                if value not in updated["remove"]:
                    if len(updated["remove"]) >= (
                            ENV_OVERRIDE_LIST_LIMIT):
                        raise self.error(
                            "env_list_remove の削除印は"
                            f"{ENV_OVERRIDE_LIST_LIMIT}件までです。",
                            line)
                    updated["remove"].append(value)
            elif name == "env_list_reset":
                updated["add"] = []
                updated["remove"] = []
            return updated

        try:
            state = await self._store_call(
                backend, "mutate_env_override", env_name, change)
        except SabaError as exc:
            if exc.line is not None:
                raise
            raise self.error(exc.message, line) from exc
        initial = env_value(
            self.program, env_name, self._environ())
        raw = (str(state.get("set", ""))
               if state.get("has_set")
               else ("" if initial is None else initial))
        if name in {"env_set", "env_clear"}:
            result: Any = raw
            count = len(parse_env_list(raw))
        else:
            result = effective_env_list(parse_env_list(raw), state)
            count = len(result)
        self.result.actions.append(Action(
            kind="env_override", text=env_name,
            details={"name": env_name, "operation": name,
                     "count": count}))
        return result

    # 📌 セッション状態（メッセージ・部品単位の可変状態）
    # 💡 保存先はBot専用storeの内部領域。キーは呼び出し側が
    # メッセージID等で分ける（例: "panel:" + sent.id）ことで、
    # ロールパネル・募集・ゲームを複数同時に保持できる
    _SESSION_SCOPE = "__session"
    _SESSION_FIELD = "state"
    _SESSION_LIMIT = 10000
    _SESSION_DEFAULT_TTL = 86400

    def _session_key(self, name: str, value: Any, line: int) -> str:
        key = to_text(value).strip()
        if not 1 <= len(key) <= 200 or "\x00" in key:
            raise self.error(
                f"{name} のキーは1〜200文字にしてください"
                '（例: "panel:" + sent.id）。', line)
        return key

    async def _session_prune(self) -> None:
        now = self._now_utc().timestamp()
        try:
            entries = await self._store_call(self.store, "entries",
                self._SESSION_SCOPE, self._SESSION_FIELD)
        except Exception as exc:
            # 💡 期限切れ掃除の失敗で本処理を止めない
            logging.getLogger("sabalang.runtime").debug(
                "セッション掃除に失敗しました: %s",
                type(exc).__name__)
            return
        for key, record in entries:
            if isinstance(record, dict):
                expires = record.get("expires_at")
                if expires is not None and float(expires) <= now:
                    await self._store_call(self.store, "delete",
                        self._SESSION_SCOPE, key, self._SESSION_FIELD)

    async def _session_builtin(self, name: str, args: list[Any],
                         line: int) -> Any:
        if name == "session_set":
            self._require_args(name, args, {2, 3}, line)
            key = self._session_key(name, args[0], line)
            value = args[1]
            options = self._options_record(
                name, args, 2, {"ttl_seconds"}, line)
            ttl = options.get("ttl_seconds", self._SESSION_DEFAULT_TTL)
            if (not self._is_number(ttl)
                    or not float(ttl).is_integer()
                    or not 0 <= ttl <= 30 * 86400):
                raise self.error(
                    "session_set の ttl_seconds は0〜2592000"
                    "（30日）の整数にしてください"
                    "（0は期限なし、既定は86400）。", line)
            try:
                encoded = canonical_json_dumps(value)
            except (TypeError, ValueError):
                raise self.error(
                    "session_set の値には文字列・数値・真偽値・"
                    "none・リスト・辞書だけ入れられます。",
                    line) from None
            if len(encoded) > 16384:
                raise self.error(
                    "session_set の値は16384文字分以内に"
                    "してください。", line)
            await self._session_prune()
            existing = await self._store_call(self.store, "entries",
                self._SESSION_SCOPE, self._SESSION_FIELD)
            if (len(existing) >= self._SESSION_LIMIT
                    and all(k != key for k, _v in existing)):
                raise self.error(
                    f"セッションは{self._SESSION_LIMIT}件までです。"
                    "session_delete で破棄してください。", line)
            now = self._now_utc().timestamp()
            record = {
                "value": value,
                "expires_at": (None if int(ttl) == 0
                               else now + int(ttl)),
                "updated_at": now,
            }
            await self._store_call(self.store, "set", self._SESSION_SCOPE, key,
                           self._SESSION_FIELD, record)
            self.result.actions.append(Action(
                kind="session_set", text=key,
                details={"key": key, "ttl_seconds": int(ttl)}))
            return value
        if name in {"session_get", "session_exists",
                    "session_delete"}:
            self._require_args(
                name, args, {1, 2} if name == "session_get" else {1},
                line)
            key = self._session_key(name, args[0], line)
            await self._session_prune()
            record = await self._store_call(self.store, "get",
                self._SESSION_SCOPE, key, self._SESSION_FIELD)
            if name == "session_delete":
                existed = record is not None
                await self._store_call(self.store, "delete",
                    self._SESSION_SCOPE, key, self._SESSION_FIELD)
                self.result.actions.append(Action(
                    kind="session_delete", text=key,
                    details={"key": key, "existed": existed}))
                return existed
            if name == "session_exists":
                return record is not None
            if record is None:
                return args[1] if len(args) > 1 else None
            return record.get("value") if isinstance(
                record, dict) else None
        if name == "session_keys":
            self._require_args(name, args, {0, 1}, line)
            prefix = to_text(args[0]) if args else ""
            await self._session_prune()
            keys = [key for key, _v in await self._store_call(
                self.store, "entries",
                self._SESSION_SCOPE, self._SESSION_FIELD)
                if key.startswith(prefix)]
            return sorted(keys)[:1000]
        raise self.error(f"{name} は呼び出せません。", line)

    # 📌 招待追跡（参加者と招待者の突き合わせ・実績集計）
    _INVITE_SCOPE = "__invite"

    async def _invite_snapshot(self, guild: Any,
                               line: int) -> dict[str, Any]:
        invites = await self._call_adapter(
            "list_invites", guild, line=line)
        snapshot: dict[str, Any] = {}
        for invite in invites or []:
            code = str(getattr(invite, "code", "") or "")
            if not code:
                continue
            inviter = getattr(invite, "inviter", None)
            snapshot[code] = {
                "uses": int(getattr(invite, "uses", 0) or 0),
                "inviter_id": str(
                    getattr(inviter, "id", "") or ""),
                "channel_id": str(getattr(
                    getattr(invite, "channel", None), "id", "")
                    or ""),
            }
        return snapshot

    async def _invite_builtin(self, name: str, args: list[Any],
                              line: int) -> Any:
        guild = self.env.get("guild")
        guild_id = str(getattr(guild, "id", "") or "")
        if name in {"invite_join", "invite_leave",
                    "invite_snapshot"} and (guild is None
                                            or not guild_id):
            raise self.error(
                f"{name} はサーバー内だけで使えます。", line)
        if name == "invite_snapshot":
            self._require_args(name, args, {0}, line)
            snapshot = await self._invite_snapshot(guild, line)
            await self._store_call(
                self.store, "set", self._INVITE_SCOPE, guild_id,
                           "snapshot", snapshot)
            return {"guild_id": guild_id,
                    "invite_count": len(snapshot)}
        if name == "invite_join":
            self._require_args(name, args, {0, 1}, line)
            member = args[0] if args else (
                self.env.get("member") or self.env.get("author"))
            member_id = str(getattr(member, "id", "") or "")
            if not member_id:
                raise self.error(
                    "invite_join の対象メンバーがありません。", line)
            before = await self._store_call(self.store, "get",
                self._INVITE_SCOPE, guild_id, "snapshot") or {}
            after = await self._invite_snapshot(guild, line)
            await self._store_call(
                self.store, "set", self._INVITE_SCOPE, guild_id,
                           "snapshot", after)
            # 💡 使用回数が増えた招待を参加経路とみなす。
            # 複数増えた・消えた場合は特定できないため known=false
            increased = [
                code for code, info in after.items()
                if info["uses"] > int(
                    (before.get(code) or {}).get("uses", 0))]
            vanished = [code for code in before if code not in after]
            known = len(increased) == 1 and not vanished
            code = increased[0] if known else ""
            inviter_id = (after[code]["inviter_id"] if known else "")
            record = {
                "guild_id": guild_id,
                "member_id": member_id,
                "inviter_id": inviter_id,
                "code": code,
                "known": known,
                "joined_at": self._now_utc().isoformat(),
                "left_at": "",
                "present": True,
            }
            await self._store_call(self.store, "set", self._INVITE_SCOPE,
                           f"{guild_id}:{member_id}",
                           "member", record)
            self.result.actions.append(Action(
                kind="invite_join", text=code,
                details={"member_id": member_id,
                         "inviter_id": inviter_id,
                         "known": known}))
            return dict(record)
        if name == "invite_leave":
            self._require_args(name, args, {0, 1}, line)
            member = args[0] if args else (
                self.env.get("member") or self.env.get("author"))
            member_id = str(getattr(member, "id", "") or "")
            if not member_id:
                raise self.error(
                    "invite_leave の対象メンバーがありません。", line)
            record = await self._store_call(self.store, "get",
                self._INVITE_SCOPE, f"{guild_id}:{member_id}",
                "member")
            if not isinstance(record, dict):
                return {"guild_id": guild_id,
                        "member_id": member_id, "inviter_id": "",
                        "code": "", "known": False,
                        "joined_at": "", "left_at":
                        self._now_utc().isoformat(),
                        "present": False}
            record = dict(record)
            record["left_at"] = self._now_utc().isoformat()
            record["present"] = False
            await self._store_call(self.store, "set", self._INVITE_SCOPE,
                           f"{guild_id}:{member_id}",
                           "member", record)
            self.result.actions.append(Action(
                kind="invite_leave", text=str(record.get("code", "")),
                details={"member_id": member_id,
                         "inviter_id": str(
                             record.get("inviter_id", "")),
                         "known": bool(record.get("known"))}))
            return record
        if name in {"invite_stats", "invite_stats_for"}:
            self._require_args(
                name, args, {0} if name == "invite_stats" else {1},
                line)
            if not guild_id:
                raise self.error(
                    f"{name} はサーバー内だけで使えます。", line)
            stats: dict[str, dict[str, Any]] = {}
            for scope_id, record in await self._store_call(
                self.store, "entries",
                    self._INVITE_SCOPE, "member"):
                if not scope_id.startswith(f"{guild_id}:"):
                    continue
                if not isinstance(record, dict):
                    continue
                inviter_id = str(record.get("inviter_id", "") or "")
                entry = stats.setdefault(inviter_id, {
                    "inviter_id": inviter_id, "joins": 0,
                    "leaves": 0, "current": 0, "net": 0})
                entry["joins"] += 1
                if record.get("present"):
                    entry["current"] += 1
                else:
                    entry["leaves"] += 1
                entry["net"] = entry["current"]
            if name == "invite_stats_for":
                target = args[0]
                target_id = str(getattr(target, "id", target) or "")
                return stats.get(target_id, {
                    "inviter_id": target_id, "joins": 0,
                    "leaves": 0, "current": 0, "net": 0})
            return sorted(
                stats.values(),
                key=lambda e: (-e["current"], -e["joins"],
                               e["inviter_id"]))
        raise self.error(f"{name} は呼び出せません。", line)

    # 📌 話者一覧・外部コマンド
    async def _tts_speakers_builtin(self, args: list[Any],
                                    line: int) -> Any:
        self._require_args("tts_speakers", args, {0}, line)
        func = getattr(self.adapter, "tts_speakers", None)
        if not callable(func):
            raise self.error(
                "読み上げエンジンが設定されていません。"
                "話者一覧を取得するには環境変数 SABA_TTS_URL"
                "（例: http://127.0.0.1:50021）を"
                "設定してください。", line)
        result = func()
        if _awaitable(result):
            result = await result
        return list(result or [])

    async def _external_builtin(self, args: list[Any],
                                line: int) -> Any:
        self._require_args("run_external", args, {1, 2, 3}, line)
        name = args[0]
        if not isinstance(name, str):
            raise self.error(
                "run_external の1番目は外部コマンド名の"
                "固定文字列にしてください。", line)
        decl = external_decl(self.program, name)
        if decl is None:
            raise self.error(
                f"外部コマンド {name} は bot 宣言の "
                "external_commands で許可されていません。"
                "明示opt-inが必要です。", line)
        raw_args = args[1] if len(args) > 1 else []
        if not isinstance(raw_args, list):
            raise self.error(
                "run_external の2番目は引数のリストに"
                "してください。", line)
        try:
            argv = validate_external_args(raw_args)
        except SabaError as exc:
            raise self.error(exc.message, line) from exc
        options = self._options_record(
            "run_external", args, 2,
            {"input", "timeout_seconds"}, line)
        input_text = to_text(options.get("input", ""))
        timeout = options.get("timeout_seconds")
        if timeout is not None and not self._is_number(timeout):
            raise self.error(
                "run_external の timeout_seconds は数値に"
                "してください。", line)
        func = getattr(self.adapter, "run_external", None)
        if not callable(func):
            raise self.error(
                f"外部コマンド {name} はこの環境では"
                "実行できません。", line)
        timeout_value = (float(timeout)
                         if timeout is not None else None)
        if getattr(self.adapter, "_external_in_thread", False):
            # 💡 実コマンドはイベントループを止めないよう別スレッドで
            import asyncio

            result = await asyncio.to_thread(
                func, decl, argv, input_text, timeout_value)
        else:
            result = func(decl, argv, input_text, timeout_value)
            if _awaitable(result):
                result = await result
        record = {
            "exit_code": int(result.get("exit_code", 0)),
            "stdout": str(result.get("stdout", "")),
            "stderr": str(result.get("stderr", "")),
            "truncated": bool(result.get("truncated", False)),
        }
        self.result.actions.append(Action(
            kind="external_command", text=name,
            details={"name": name, "args": argv,
                     "exit_code": record["exit_code"],
                     "truncated": record["truncated"]}))
        return record

    async def _builtin(self, name: str, args: list[Any],
                       line: int) -> Any:
        # 💡 セッション状態・招待追跡・話者・外部コマンド
        if name in {"session_set", "session_get", "session_exists",
                    "session_delete", "session_keys"}:
            return await self._session_builtin(name, args, line)
        if name in {"invite_join", "invite_leave", "invite_snapshot",
                    "invite_stats", "invite_stats_for"}:
            return await self._invite_builtin(name, args, line)
        if name == "tts_speakers":
            return await self._tts_speakers_builtin(args, line)
        if name == "run_external":
            return await self._external_builtin(args, line)
        # 💡 環境変数（許可リスト制）
        if name in {"env", "env_list"}:
            return await self._env_builtin(name, args, line)
        if name in {"env_set", "env_clear", "env_list_add",
                    "env_list_remove", "env_list_reset"}:
            return await self._env_override_builtin(name, args, line)
        # 💡 文字列操作
        if name in {
                "trim", "strip", "lower", "upper", "title_case",
                "capitalize", "reverse_text", "lines", "words",
                "is_blank", "starts_with", "ends_with", "index_of",
                "find_text", "last_index_of", "remove_prefix",
                "remove_suffix", "matches", "count_text", "replace",
                "split", "substring", "slice_text", "repeat_text",
                "pad_left", "pad_right", "truncate_text",
                "parse_number", "to_number", "to_text", "to_string",
                "format_number", "replace_dict", "apply_dictionary",
                "round_number", "floor_number", "ceil_number",
                "percent", "format_percent", "clamp_number",
                "abs_number", "min_number", "max_number"}:
            return self._string_builtin(name, args, line)
        # 💡 辞書とリストの補助
        if name in {
                "values", "dict_values", "entries", "dict_entries",
                "dict_get", "get_value", "dict_set", "set_value",
                "dict_remove", "remove_key", "delete_key", "dict_has",
                "has_key", "dict_merge", "merge_records", "merge",
                "dict_from_entries", "range", "enumerate",
                "sort_list", "sorted_list", "reverse_list",
                "reversed_list", "unique_list", "unique"}:
            return self._dict_builtin(name, args, line)
        # 💡 日付・時刻
        if name in {
                "now", "now_text", "today", "current_time",
                "timestamp", "date_parts", "parse_datetime",
                "format_datetime", "add_seconds", "add_minutes",
                "add_hours", "add_days", "seconds_between",
                "minutes_between", "hours_between", "days_between",
                "is_before", "is_after", "weekday", "weekday_name",
                "is_today", "time_until", "duration_text"}:
            return self._datetime_builtin(name, args, line)
        # 💡 外部HTTP通信
        if name in {
                "http_get", "http_post", "http_put", "http_patch",
                "http_delete", "http_head", "http_request"}:
            return await self._http_builtin(name, args, line)
        # 💡 リマインダー
        if name in {
                "schedule_reminder", "cancel_reminder",
                "list_reminders", "reminder_count"}:
            return await self._reminder_builtin(name, args, line)
        # 💡 乱数
        if name == "random_int":
            self._require_args(name, args, {2}, line)
            low = self._require_int(name, args[0], line)
            high = self._require_int(name, args[1], line)
            if low > high:
                raise self.error(
                    "random_int は小さい順に書いてください"
                    "（例: random_int(1, 6)）。", line)
            return self.rng.randint(low, high)
        if name == "random_number":
            self._require_args(name, args, {0, 2}, line)
            if not args:
                return self.rng.random()
            low = self._require_number(name, args[0], line)
            high = self._require_number(name, args[1], line)
            if low > high:
                raise self.error(
                    "random_number は小さい順に書いてください。", line)
            return self.rng.uniform(low, high)
        if name == "chance":
            self._require_args(name, args, {1}, line)
            probability = self._require_number(name, args[0], line)
            if not 0 <= probability <= 1:
                raise self.error(
                    "chance は0〜1の割合で書いてください"
                    "（例: chance(0.05)）。", line)
            return self.rng.random() < probability
        if name in {"choice", "random_choice"}:
            self._require_args(name, args, {1}, line)
            items = self._require_list(name, args[0], line)
            if not items:
                raise self.error(
                    f"{name} のリストが空です。", line)
            return self.rng.choice(items)
        if name == "shuffle":
            self._require_args(name, args, {1}, line)
            items = list(self._require_list(name, args[0], line))
            self.rng.shuffle(items)
            return items
        # 💡 リスト
        if name == "count":
            self._require_args(name, args, {1}, line)
            if isinstance(args[0], (list, str, dict)):
                return len(args[0])
            raise self.error(
                "count の引数はリスト・文字列・レコードに"
                "してください。", line)
        if name in {"append", "push"}:
            self._require_args(name, args, {2}, line)
            items = self._require_list(name, args[0], line)
            if len(items) >= LIST_LIMIT:
                raise self.error(
                    f"リストは{LIST_LIMIT}件までです。", line)
            items.append(args[1])
            return items
        if name == "join":
            self._require_args(name, args, {1, 2}, line)
            items = self._require_list(name, args[0], line)
            separator = to_text(args[1]) if len(args) > 1 else "、"
            return separator.join(to_text(item) for item in items)
        if name in {"first", "last"}:
            self._require_args(name, args, {1}, line)
            items = self._require_list(name, args[0], line)
            if not items:
                return None
            return items[0] if name == "first" else items[-1]
        if name == "sum":
            self._require_args(name, args, {1}, line)
            items = self._require_list(name, args[0], line)
            total: float = 0
            for item in items:
                total += self._require_number(name, item, line)
            return int(total) if float(total).is_integer() else total
        if name == "keys":
            self._require_args(name, args, {1}, line)
            if not isinstance(args[0], dict):
                raise self.error(
                    "keys の引数は辞書（レコード）にしてください。", line)
            return list(args[0].keys())
        # 💡 store の列挙・集計
        if name in {"store_entries", "store_sum", "store_count",
                    "top_members"}:
            return await self._store_aggregate(name, args, line)
        # 💡 履歴
        if name == "append_record":
            self._require_args(name, args, {3}, line)
            decl = self._history_decl(args[0], line)
            member = args[1]
            member_id = ("" if member is None else
                         str(getattr(member, "id", "") or ""))
            if member is not None and not member_id:
                raise self.error(
                    "append_record の対象メンバーがありません。", line)
            data = args[2]
            if not isinstance(data, dict):
                raise self.error(
                    "append_record の3番目はレコードにしてください"
                    "（例: {game: \"dice\"}）。", line)
            reserved = {"id", "guild_id", "member_id", "created_at"}
            if reserved & set(data):
                raise self.error(
                    "履歴レコードに id、guild_id、member_id、"
                    "created_at は書けません。自動で付きます。", line)
            try:
                encoded = canonical_json_dumps(data)
            except (TypeError, ValueError):
                raise self.error(
                    "履歴レコードには文字列・数値・真偽値・リスト・"
                    "レコードだけ入れられます。", line) from None
            if len(encoded) > RECORD_TEXT_LIMIT:
                raise self.error(
                    f"履歴レコードは{RECORD_TEXT_LIMIT}文字以内に"
                    "してください。", line)
            record = await self._store_call(
                self._history_backend(decl, line), "append_history",
                decl.name, self._guild_id(), member_id, data,
                decl.limit)
            self.result.actions.append(Action(
                kind="history_append", text=decl.name,
                details={"history": decl.name, "record": record,
                         "shared": bool(decl.shared)}))
            return record
        if name in {"recent_records", "count_records"}:
            self._require_args(
                name, args, {2, 3} if name == "recent_records" else {1, 2},
                line)
            decl = self._history_decl(args[0], line)
            member_id: str | None = None
            limit = 20
            rest = args[1:]
            if name == "recent_records":
                limit = self._require_int(name, rest[0], line)
                if not 1 <= limit <= 1000:
                    raise self.error(
                        "recent_records の件数は1〜1000にしてください。",
                        line)
                rest = rest[1:]
            if rest:
                member = rest[0]
                member_id = ("" if member is None else
                             str(getattr(member, "id", "") or ""))
                if member is not None and not member_id:
                    raise self.error(
                        f"{name} の対象メンバーがありません。", line)
            backend = self._history_backend(decl, line)
            if name == "count_records":
                return await self._store_call(backend, "count_history",
                    decl.name, self._guild_id(), member_id)
            return await self._store_call(backend, "list_history",
                decl.name, self._guild_id(), member_id, limit)
        if name in {"fetch_message", "fetch_messages",
                    "search_messages", "purge_messages"}:
            return await self._message_builtin(name, args, line)
        if name in {
                "local_file", "spoiler_file", "download_attachment",
                "make_image", "process_image", "overlay_image",
                "frame_image", "make_quote_image", "image_info",
                "transcribe_file",
                "delete_recording",
                "reaction_users",
                "list_reaction_users", "guild_emoji", "emoji_mention",
                "has_permission", "has_any_permission",
                "has_all_permissions", "member_permissions",
                "bot_permissions", "has_role", "has_any_role",
                "has_all_roles", "is_owner", "is_administrator",
                "is_bot_owner", "bot_owner_ids",
                "list_channel_overwrites", "channel_overwrite",
                "first_attachment"}:
            return await self._media_builtin(name, args, line)
        raise self.error(f"{name} は呼び出せません。", line)

    # 📌 メディア・リアクション・権限チェックの組み込み
    def _options_record(self, name: str, args: list[Any], index: int,
                        allowed: set[str], line: int) -> dict[str, Any]:
        if len(args) <= index or args[index] is None:
            return {}
        value = args[index]
        if not isinstance(value, dict):
            raise self.error(
                f"{name} のオプションはレコードにしてください。", line)
        for key in value:
            if key not in allowed:
                raise self.error(
                    f"{name} に {key} は書けません。使えるのは "
                    + "、".join(sorted(allowed)) + " です。", line)
        return dict(value)

    def _permission_name_list(self, name: str, value: Any,
                              line: int) -> list[str]:
        if isinstance(value, str):
            names = [value]
        elif isinstance(value, list):
            names = [to_text(item).strip() for item in value]
        else:
            raise self.error(
                f"{name} の権限名は文字列かリストにしてください。",
                line)
        for item in names:
            if item not in PERMISSION_NAMES:
                raise self.error(
                    f"知らない権限 {item} です。使えるのは "
                    + "、".join(PERMISSION_NAMES) + " です。", line)
        return names

    async def _permission_names_for(self, member: Any,
                                    channel: Any = None,
                                    line: int = 1) -> list[str]:
        if member is None:
            raise self.error("権限を確認する対象がありません。", line)
        finder = getattr(self.adapter, "permission_names_for", None)
        if finder is not None:
            outcome = finder(member, channel)
            if _awaitable(outcome):
                outcome = await outcome
            if outcome is not None:
                names = [str(item) for item in outcome]
                if "administrator" in names:
                    return sorted(PERMISSION_NAMES)
                return names
        # 💡 アダプタが無い場合は属性から組み立てる
        names: set[str] = set()
        own = getattr(member, "permissions", None) or []
        names.update(str(item) for item in own)
        roles = getattr(member, "roles", None) or []
        for role in roles:
            names.update(
                str(item)
                for item in (getattr(role, "permissions", None) or []))
        if "administrator" in names:
            return sorted(PERMISSION_NAMES)
        if channel is not None:
            guild = self.env.get("guild") or self.context.get("guild")
            guild_id = str(getattr(guild, "id", "") or "")
            role_ids = {str(getattr(role, "id", "") or "")
                        for role in roles}
            member_id = str(getattr(member, "id", "") or "")
            overwrites = getattr(channel, "overwrites", None) or []
            entries = [item for item in overwrites
                       if isinstance(item, dict)]

            def apply(entry: dict[str, Any]) -> None:
                for item in entry.get("deny", []):
                    names.discard(str(item))
                for item in entry.get("allow", []):
                    names.add(str(item))

            for entry in entries:
                if str(entry.get("target_id", "")) == guild_id:
                    apply(entry)
            role_allow: set[str] = set()
            role_deny: set[str] = set()
            for entry in entries:
                if str(entry.get("target_id", "")) in role_ids:
                    role_allow.update(
                        str(item) for item in entry.get("allow", []))
                    role_deny.update(
                        str(item) for item in entry.get("deny", []))
            names.difference_update(role_deny)
            names.update(role_allow)
            for entry in entries:
                if str(entry.get("target_id", "")) == member_id:
                    apply(entry)
            if "administrator" in names:
                return sorted(PERMISSION_NAMES)
        return sorted(names & set(PERMISSION_NAMES))

    def _member_has_role(self, member: Any, wanted: Any) -> bool:
        roles = getattr(member, "roles", None) or []
        wanted_id = str(getattr(wanted, "id", "") or "")
        wanted_name = (to_text(wanted).strip()
                       if isinstance(wanted, str)
                       else str(getattr(wanted, "name", "") or ""))
        for role in roles:
            if wanted_id and str(
                    getattr(role, "id", "") or "") == wanted_id:
                return True
            if wanted_name and str(
                    getattr(role, "name", "") or "") == wanted_name:
                return True
        return False

    async def _media_builtin(self, name: str, args: list[Any],
                             line: int) -> Any:
        guild = self.env.get("guild") or self.context.get("guild")
        if name in {"local_file", "spoiler_file"}:
            self._require_args(name, args, {1, 2}, line)
            options = self._options_record(
                name, args, 1,
                {"filename", "description", "spoiler", "max_size"},
                line)
            path = validate_relative_path(
                to_text(args[0]), name, SEND_EXTENSIONS, line)
            finder = getattr(self.adapter, "local_file", None)
            if finder is not None:
                outcome = finder(path, options)
                if _awaitable(outcome):
                    outcome = await outcome
                result = outcome
            else:
                result = LocalFile(path=path)
            if isinstance(result, LocalFile):
                if name == "spoiler_file" or options.get("spoiler"):
                    result.spoiler = True
                    if not result.filename.startswith("SPOILER_"):
                        result.filename = "SPOILER_" + result.filename
                if options.get("filename"):
                    result.filename = to_text(
                        options["filename"]).strip()
                if options.get("description") is not None:
                    result.description = to_text(
                        options["description"])[:1024]
                max_size = options.get("max_size")
                if max_size is not None and result.size > int(
                        max_size):
                    raise self.error(
                        "ファイルが大きすぎます"
                        f"（{int(max_size)}バイトまで）。", line)
            self.result.actions.append(Action(
                kind=name, text=to_text(result), target=result))
            return result
        if name in {"download_attachment", "make_image",
                    "process_image", "overlay_image", "frame_image", "make_quote_image",
                    "image_info", "transcribe_file",
                    "delete_recording"}:
            allowed = {
                "download_attachment": {"max_size", "extensions",
                                        "overwrite"},
                "make_image": {"width", "height", "color", "accent",
                               "text", "description", "spoiler",
                               "overwrite"},
                "process_image": {"width", "height", "crop_x",
                                  "crop_y", "crop_width",
                                  "crop_height", "grayscale", "flip",
                                  "rotate", "description", "spoiler",
                                  "overwrite", "max_size"},
                "overlay_image": {"x", "y", "width", "height",
                                  "description", "spoiler",
                                  "overwrite", "max_size"},
                "frame_image": {"style", "shadow", "title", "author",
                                "width", "frame_width", "description",
                                "spoiler", "overwrite", "max_size"},
                "make_quote_image": {"text", "author", "username",
                                     "description", "spoiler",
                                     "overwrite", "max_size"},
                "image_info": set(),
                "transcribe_file": {"language", "prompt"},
                "delete_recording": set(),
            }[name]
            counts = {
                "download_attachment": {2, 3}, "make_image": {1, 2},
                "process_image": {2, 3}, "overlay_image": {3, 4},
                "frame_image": {2, 3}, "make_quote_image": {2, 3},
                "image_info": {1}, "transcribe_file": {1, 2},
                "delete_recording": {1},
            }[name]
            self._require_args(name, args, counts, line)
            option_index = {
                "download_attachment": 2, "make_image": 1,
                "process_image": 2, "overlay_image": 3,
                "frame_image": 2, "make_quote_image": 2,
                "image_info": 1, "transcribe_file": 1,
                "delete_recording": 1,
            }[name]
            options = self._options_record(
                name, args, option_index, allowed, line)
            func = getattr(self.adapter, name, None)
            if func is None:
                raise self.error(
                    f"{name} はこの実行環境では使えません。", line)
            call_args = list(args[:option_index]) + [options]
            outcome = func(*call_args)
            if _awaitable(outcome):
                outcome = await outcome
            self.result.actions.append(Action(
                kind=name, text=to_text(outcome), target=outcome,
                details=dict(options)))
            return outcome
        if name in {"reaction_users", "list_reaction_users"}:
            self._require_args(name, args, {1, 2, 3}, line)
            target = args[0]
            if target is None:
                raise self.error(
                    f"{name} の対象がありません。", line)
            message = target
            emoji: Any = None
            limit = 100
            rest = list(args[1:])
            if hasattr(target, "emoji") and hasattr(target, "message"):
                message = getattr(target, "message")
                emoji = getattr(target, "emoji")
            elif rest:
                emoji = rest.pop(0)
            if rest:
                limit = self._require_int(name, rest[0], line)
            if not 1 <= limit <= 100:
                raise self.error(
                    f"{name} の件数は1〜100にしてください。", line)
            if emoji is None:
                raise self.error(
                    f"{name} には絵文字が必要です。", line)
            emoji_text = await self._resolve_emoji(emoji, line)
            func = getattr(self.adapter, "reaction_users", None)
            if func is not None:
                outcome = func(message, emoji_text, limit)
                if _awaitable(outcome):
                    outcome = await outcome
                users = list(outcome or [])
            else:
                table = getattr(message, "reaction_users", None) or {}
                users = list(table.get(emoji_text, []))[:limit]
            self.result.actions.append(Action(
                kind="reaction_users", text=str(len(users)),
                target=message,
                details={"emoji": emoji_text, "limit": limit,
                         "count": len(users)}))
            return users
        if name == "guild_emoji":
            self._require_args(name, args, {1}, line)
            wanted = to_text(args[0]).strip().strip(":")
            finder = getattr(self.adapter, "find_emoji", None)
            if finder is not None and guild is not None:
                outcome = finder(guild, wanted)
                if _awaitable(outcome):
                    outcome = await outcome
                return outcome
            for emoji in getattr(guild, "emojis", None) or []:
                if wanted in {str(getattr(emoji, "id", "")),
                              str(getattr(emoji, "name", ""))}:
                    return emoji
            return None
        if name == "emoji_mention":
            self._require_args(name, args, {1}, line)
            return await self._resolve_emoji(args[0], line)
        if name == "first_attachment":
            self._require_args(name, args, {1}, line)
            attachments = getattr(args[0], "attachments", None) or []
            return attachments[0] if attachments else None
        if name in {"has_permission", "has_any_permission",
                    "has_all_permissions", "member_permissions"}:
            self._require_args(name, args, {1, 2, 3}, line)
            member = args[0]
            channel = None
            names: list[str] = []
            if name == "member_permissions":
                if len(args) > 1:
                    channel = args[1]
            else:
                if len(args) < 2:
                    raise self.error(
                        f"{name} には権限名が必要です。", line)
                names = self._permission_name_list(name, args[1], line)
                if len(args) > 2:
                    channel = args[2]
            owned = set(await self._permission_names_for(
                member, channel, line))
            if name == "member_permissions":
                return sorted(owned)
            if name == "has_all_permissions":
                return all(item in owned for item in names)
            return any(item in owned for item in names)
        if name == "bot_permissions":
            self._require_args(name, args, {0, 1}, line)
            channel = args[0] if args else None
            bot_member = getattr(self.adapter, "bot_member", None)
            if bot_member is None and guild is not None:
                bot_member = getattr(guild, "me", None)
            if bot_member is None:
                # 💡 偽環境などでは宣言済み権限の確認に使えるよう
                # 空ではなく全権限を返さず、空リストにする
                return []
            return await self._permission_names_for(
                bot_member, channel, line)
        if name in {"has_role", "has_any_role", "has_all_roles"}:
            self._require_args(name, args, {2}, line)
            member, wanted = args
            if member is None:
                raise self.error(f"{name} の対象がありません。", line)
            if name == "has_role":
                return self._member_has_role(member, wanted)
            if not isinstance(wanted, list):
                raise self.error(
                    f"{name} の2番目はリストにしてください。", line)
            results = [self._member_has_role(member, item)
                       for item in wanted]
            return all(results) if name == "has_all_roles" else any(
                results)
        if name == "is_owner":
            self._require_args(name, args, {1}, line)
            owner = getattr(guild, "owner", None)
            return bool(owner is not None and args[0] is not None
                        and str(getattr(owner, "id", ""))
                        == str(getattr(args[0], "id", "")))
        if name == "is_bot_owner":
            self._require_args(name, args, {1}, line)
            target = args[0]
            user_id = (target if isinstance(target, str)
                       else getattr(target, "id", ""))
            return is_bot_owner_id(
                self.program, user_id, self._environ())
        if name == "bot_owner_ids":
            self._require_args(name, args, {0}, line)
            return sorted(resolve_owner_ids(
                self.program, self._environ()))
        if name == "is_administrator":
            self._require_args(name, args, {1}, line)
            owned = await self._permission_names_for(args[0], None, line)
            return "administrator" in owned or len(owned) >= len(
                PERMISSION_NAMES)
        if name in {"list_channel_overwrites", "channel_overwrite"}:
            self._require_args(
                name, args, {1} if name.startswith("list") else {2},
                line)
            channel = args[0]
            if channel is None:
                raise self.error(f"{name} のチャンネルがありません。",
                                 line)
            func = getattr(self.adapter, "channel_overwrites", None)
            if func is not None:
                outcome = func(channel)
                if _awaitable(outcome):
                    outcome = await outcome
                entries = list(outcome or [])
            else:
                entries = [dict(item) for item in (
                    getattr(channel, "overwrites", None) or [])
                    if isinstance(item, dict)]
            if name == "list_channel_overwrites":
                return entries
            wanted_id = str(getattr(args[1], "id", "") or "")
            for entry in entries:
                if str(entry.get("target_id", "")) == wanted_id:
                    return entry
            return None
        raise self.error(f"{name} は呼び出せません。", line)

    async def _message_builtin(self, name: str, args: list[Any],
                               line: int) -> Any:
        if name == "purge_messages":
            self._require_args(name, args, {2, 3}, line)
            channel, limit = args[0], args[1]
            if channel is None:
                raise self.error(
                    "purge_messages のチャンネルがありません。", line)
            if (not self._is_number(limit)
                    or not float(limit).is_integer()
                    or not 1 <= limit <= 100):
                raise self.error(
                    "purge_messages の上限は1〜100の整数に"
                    "してください。", line)
            options: dict[str, Any] = {"limit": int(limit)}
            if len(args) == 3:
                if not isinstance(args[2], dict):
                    raise self.error(
                        "purge_messages の3番目はレコードに"
                        "してください。", line)
                for key, value in args[2].items():
                    if key not in {"from", "contains", "reason",
                                   "before", "after"}:
                        raise self.error(
                            f"purge_messages に {key} は書けません。",
                            line)
                    if key in {"contains", "reason"}:
                        value = sanitize_mentions(to_text(value))
                    if value is None:
                        raise self.error(
                            f"purge_messages の {key} の対象が"
                            "ありません。", line)
                    options[key] = value
            action = Action(kind="purge_messages", channel=channel,
                            target=channel, details=dict(options))
            self.result.actions.append(action)
            deleted = await self._call_adapter(
                "purge_messages", channel, options, line=line)
            count = (int(deleted) if isinstance(deleted, (int, float))
                     and not isinstance(deleted, bool) else 0)
            action.details["deleted_count"] = count
            action.text = str(count)
            return count
        if name == "fetch_message":
            self._require_args(name, args, {2}, line)
            channel, message_id = args
            if channel is None or not to_text(message_id).strip():
                raise self.error(
                    "fetch_message の対象がありません。", line)
            found = await self._call_adapter(
                "fetch_message", channel, to_text(message_id).strip(),
                line=line)
            self.result.actions.append(Action(
                kind="fetch_message", channel=channel, target=found,
                text=to_text(message_id)))
            return found
        if name == "fetch_messages":
            self._require_args(name, args, {2, 3}, line)
            channel, limit = args[0], args[1]
            options = {}
            if len(args) == 3:
                if not isinstance(args[2], dict):
                    raise self.error(
                        "fetch_messages の3番目はレコードに"
                        "してください。", line)
                for key, value in args[2].items():
                    if key not in {"before", "after", "from"}:
                        raise self.error(
                            f"fetch_messages に {key} は書けません。",
                            line)
                    options[key] = value
        else:
            self._require_args(name, args, {3}, line)
            channel, keyword, limit = args
            if not to_text(keyword).strip():
                raise self.error(
                    "search_messages のキーワードが空です。", line)
            options = {"contains": to_text(keyword)}
        if channel is None:
            raise self.error(f"{name} のチャンネルがありません。", line)
        if (not self._is_number(limit)
                or not float(limit).is_integer()
                or not 1 <= limit <= 100):
            raise self.error(
                "履歴取得の件数は1〜100の整数にしてください。", line)
        found = await self._call_adapter(
            "fetch_messages", channel, int(limit), options, line=line)
        messages = list(found) if isinstance(found, list) else []
        self.result.actions.append(Action(
            kind=name, channel=channel, text=str(len(messages)),
            details={"limit": int(limit), "count": len(messages),
                     **{k: v for k, v in options.items()
                        if k == "contains"}}))
        return messages

    async def _store_aggregate(self, name: str, args: list[Any],
                               line: int) -> Any:
        if name == "top_members":
            self._require_args(name, args, {2}, line)
            scope_name, field_name = "member", args[0]
            limit = self._require_int(name, args[1], line)
            if not 1 <= limit <= 100:
                raise self.error(
                    "top_members の件数は1〜100にしてください。", line)
        else:
            self._require_args(name, args, {2}, line)
            scope_name, field_name = args
            limit = 0
        if scope_name not in {"guild", "member", "global"}:
            raise self.error(
                "store の範囲は guild、member、global のどれかです。",
                line)
        decl = next((d for d in self.program.stores
                     if d.scope == scope_name), None)
        if decl is None:
            raise self.error(
                f"store {scope_name} の宣言が必要です。", line)
        field_decl = next((f for f in decl.fields
                           if f.name == field_name), None)
        if field_decl is None:
            raise self.error(
                f"{scope_name}_store に項目 {field_name} が"
                "ありません。使えるのは "
                + "、".join(f.name for f in decl.fields) + " です。",
                line)
        if decl.is_shared(field_decl):
            if self.shared_store is None:
                raise self.error(
                    f"共有store {scope_name}.{field_name} の保存先が"
                    "指定されていません。--shared-store か環境変数 "
                    f"{SHARED_STORE_ENV} で指定してください。", line)
            entries = await self._store_call(self.shared_store, "entries",
                scope_name, str(field_name))
        else:
            entries = await self._store_call(
                self.store, "entries", scope_name, str(field_name))
        guild_id = self._guild_id()
        rows: list[dict[str, Any]] = []
        for scope_id, value in entries:
            if scope_name == "member":
                saved_guild, _, member_id = scope_id.partition(":")
                if guild_id and saved_guild != guild_id:
                    continue
                rows.append({
                    "id": scope_id, "guild_id": saved_guild,
                    "member_id": member_id, "value": value})
            elif scope_name == "guild":
                rows.append({
                    "id": scope_id, "guild_id": scope_id,
                    "value": value})
            else:
                rows.append({"id": scope_id, "value": value})
        if name == "store_count":
            return len(rows)
        if name == "store_sum":
            if field_decl.type_name != "number":
                raise self.error(
                    "store_sum は数値の項目だけに使えます。", line)
            total = sum(float(row["value"]) for row in rows)
            return int(total) if float(total).is_integer() else total
        if name == "store_entries":
            rows.sort(key=lambda row: str(row["id"]))
            return rows
        # 💡 top_members: 数値の大きい順、同点はID順
        if field_decl.type_name != "number":
            raise self.error(
                "top_members は数値の項目だけに使えます。", line)
        if not guild_id:
            raise self.error(
                "top_members はサーバー内だけで使えます。", line)
        rows.sort(key=lambda row: (-float(row["value"]),
                                   str(row["member_id"])))
        guild = self.env.get("guild") or self.context.get("guild")
        result: list[dict[str, Any]] = []
        for rank, row in enumerate(rows[:limit], start=1):
            member_id = str(row["member_id"])
            member = await self._resolve_member(guild, member_id)
            display = str(getattr(member, "display_name", "") or
                          getattr(member, "name", "") or member_id)
            mention = str(getattr(member, "mention", "") or
                          f"<@{member_id}>")
            result.append({
                "rank": rank, "member_id": member_id, "name": display,
                "mention": mention, "value": row["value"],
                "member": member})
        return result

    async def _resolve_member(self, guild: Any,
                              member_id: str) -> Any:
        resolver = getattr(self.adapter, "resolve_member", None)
        if resolver is not None:
            try:
                outcome = resolver(guild, member_id)
                if _awaitable(outcome):
                    outcome = await outcome
                if outcome is not None:
                    return outcome
            except Exception as exc:
                logging.getLogger("sabalang.runtime").debug(
                    "resolve_member に失敗しました: %s",
                    type(exc).__name__)
        finder = getattr(self.adapter, "find_member", None)
        if finder is not None:
            try:
                outcome = finder(guild, member_id)
                if _awaitable(outcome):
                    outcome = await outcome
                return outcome
            except Exception as exc:
                logging.getLogger("sabalang.runtime").debug(
                    "find_member に失敗しました: %s",
                    type(exc).__name__)
                return None
        # 💡 実行者本人は文脈から名前を引ける
        for key in ("member", "author"):
            person = self.context.get(key)
            if person is not None and str(
                    getattr(person, "id", "")) == member_id:
                return person
        members = getattr(guild, "members", None) or []
        for member in members:
            if str(getattr(member, "id", "")) == member_id:
                return member
        return None

    # 📌 組み込み呼び出しの評価
    async def _eval_call(self, expr: Any) -> Any:
        args = [await self.eval_expr(arg) for arg in expr.args]
        if isinstance(expr.func, ast.Var):
            name = expr.func.name
            if name in {"member_store_for", "guild_store_for"}:
                scope = "member" if name == "member_store_for" else "guild"
                return self._store_view_for(scope, args[0], expr.line)
            if name in {"find_channel", "find_role", "find_member",
                        "search_members", "list_members", "fetch_member",
                        "create_dm", "open_dm", "role_members",
                        "list_roles", "search_roles", "list_channels",
                        "search_channels", "list_categories",
                        "create_invite", "list_invites",
                        "create_webhook", "list_webhooks",
                        "create_role", "create_channel",
                        "create_thread", "create_forum_post",
                        "list_threads", "find_thread",
                        "create_forum_tag", "list_forum_tags",
                        "start_stage", "stage_instance",
                        "create_scheduled_event",
                        "list_scheduled_events",
                        "find_scheduled_event", "fetch_audit_logs",
                        "create_automod_rule", "list_automod_rules",
                        "create_emoji", "list_emojis", "find_emoji",
                        "create_sticker", "list_stickers",
                        "find_sticker", "create_soundboard_sound",
                        "list_soundboard_sounds",
                        "find_soundboard_sound"}:
                return await self._community_builtin(name, args, expr.line)
            decl = next((d for d in self.program.functions
                         if d.name == name), None)
            if decl is not None:
                return await self._call_function(decl, args, expr.line)
            return await self._builtin(name, args, expr.line)
        if isinstance(expr.func, ast.Property):
            target = await self.eval_expr(expr.func.target)
            method = expr.func.name
            if isinstance(target, str):
                method_map = {
                    "trim": "trim", "strip": "strip",
                    "lower": "lower", "upper": "upper",
                    "title_case": "title_case",
                    "capitalize": "capitalize",
                    "reverse": "reverse_text",
                    "lines": "lines", "words": "words",
                    "replace": "replace", "split": "split",
                    "starts_with": "starts_with",
                    "ends_with": "ends_with",
                    "index_of": "index_of",
                    "last_index_of": "last_index_of",
                    "substring": "substring",
                    "repeat": "repeat_text",
                    "pad_left": "pad_left",
                    "pad_right": "pad_right",
                    "remove_prefix": "remove_prefix",
                    "remove_suffix": "remove_suffix",
                    "matches": "matches",
                    "truncate": "truncate_text",
                }
                if method == "contains":
                    self._require_args(method, args, {1}, expr.line)
                    return self._require_text(
                        method, args[0], expr.line) in target
                if method in {"count", "length"}:
                    self._require_args(method, args, {0}, expr.line)
                    return len(target)
                if method in method_map:
                    return self._string_builtin(
                        method_map[method], [target, *args],
                        expr.line)
                raise self.error(
                    f"文字列にメソッド {method} はありません。",
                    expr.line)
            if isinstance(target, dict):
                if method == "keys":
                    self._require_args(method, args, {0}, expr.line)
                    return list(target.keys())
                if method in {"count", "length"}:
                    self._require_args(method, args, {0}, expr.line)
                    return len(target)
                method_map = {
                    "values": "values", "entries": "entries",
                    "get": "dict_get", "set": "dict_set",
                    "remove": "dict_remove", "has": "dict_has",
                    "merge": "dict_merge",
                }
                if method in method_map:
                    return self._dict_builtin(
                        method_map[method], [target, *args],
                        expr.line)
                raise self.error(
                    f"辞書にメソッド {method} はありません。"
                    "値の参照は辞書.キー か辞書[\"キー\"] です。",
                    expr.line)
            if isinstance(target, list):
                if method in {"count", "length"}:
                    self._require_args(method, args, {0}, expr.line)
                    return len(target)
                if method == "contains":
                    self._require_args(method, args, {1}, expr.line)
                    return args[0] in target
                if method == "index_of":
                    self._require_args(method, args, {1}, expr.line)
                    return (target.index(args[0])
                            if args[0] in target else -1)
                if method in {"join", "first", "last", "append",
                              "push"}:
                    return await self._builtin(
                        method, [target, *args], expr.line)
                method_map = {
                    "sorted": "sort_list", "sort": "sort_list",
                    "reversed": "reverse_list",
                    "reverse": "reverse_list",
                    "unique": "unique_list",
                }
                if method in method_map:
                    return self._dict_builtin(
                        method_map[method], [target, *args],
                        expr.line)
                raise self.error(
                    f"リストにメソッド {method} はありません。",
                    expr.line)
            if method in {"channel", "role", "member", "category"}:
                attr = {"channel": "channels", "role": "roles",
                        "member": "members",
                        "category": "channels"}[method]
                found = await self._find_in_guild(
                    target, attr, to_text(args[0]), expr.line)
                if method == "category" and found is not None and str(
                        getattr(found, "type", "")) != "category":
                    return None
                return found
            if method == "has_member":
                members = getattr(target, "members", None) or []
                wanted_id = str(getattr(args[0], "id", args[0]))
                return any(str(getattr(m, "id", m)) == wanted_id
                           for m in members)
            if method in {"has_role", "has_any_role",
                          "has_all_roles"}:
                if method == "has_role":
                    return self._member_has_role(target, args[0])
                wanted = args[0]
                if not isinstance(wanted, list):
                    raise self.error(
                        f"{method} の引数はリストにしてください。",
                        expr.line)
                results = [self._member_has_role(target, item)
                           for item in wanted]
                return (all(results) if method == "has_all_roles"
                        else any(results))
            if method in {"has_permission", "has_any_permission",
                          "has_all_permissions", "permissions"}:
                channel = None
                names: list[str] = []
                if method == "permissions":
                    channel = args[0] if args else None
                else:
                    if not args:
                        raise self.error(
                            f"{method} には権限名が必要です。",
                            expr.line)
                    names = self._permission_name_list(
                        method, args[0], expr.line)
                    channel = args[1] if len(args) > 1 else None
                owned = set(await self._permission_names_for(
                    target, channel, expr.line))
                if method == "permissions":
                    return sorted(owned)
                if method == "has_all_permissions":
                    return all(item in owned for item in names)
                return any(item in owned for item in names)
            if method == "permissions_for":
                return await self._permission_names_for(
                    args[0], target, expr.line)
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
            if _awaitable(outcome):
                outcome = await outcome
            if outcome is not None:
                return outcome
        items = getattr(guild, attr, None)
        if items is None:
            raw = getattr(guild, "raw", guild)
            items = getattr(raw, attr, [])
        for item in items or []:
            if str(getattr(item, "id", "")) == wanted:
                return item
            if by_id:
                continue
            names = {
                str(getattr(item, "name", "") or ""),
                str(getattr(item, "display_name", "") or ""),
                str(getattr(item, "nickname", "") or ""),
            }
            if wanted in names:
                return item
        return None

    # 📌 メンバー・ロール・チャンネル系組み込み
    async def _community_builtin(self, name: str, args: list[Any],
                                 line: int) -> Any:
        handler = getattr(
            self, self._COMMUNITY_HANDLERS.get(
                name, "_community_create_channel_role"))
        return await handler(name, args, line)

    # 📌 名前と処理関数の対応表（_community_builtin）
    _COMMUNITY_HANDLERS = {
        "find_channel": "_community_find_channel",
        "find_role": "_community_find_channel",
        "find_member": "_community_find_channel",
        "fetch_member": "_community_fetch_member",
        "search_members": "_community_search_members",
        "search_roles": "_community_search_members",
        "search_channels": "_community_search_members",
        "list_members": "_community_search_members",
        "list_roles": "_community_search_members",
        "list_channels": "_community_search_members",
        "list_categories": "_community_search_members",
        "create_dm": "_community_create_dm",
        "open_dm": "_community_create_dm",
        "role_members": "_community_role_members",
        "create_invite": "_community_create_invite",
        "list_invites": "_community_list_invites",
        "create_webhook": "_community_create_webhook",
        "list_webhooks": "_community_list_webhooks",
        "create_thread": "_community_create_thread",
        "create_forum_post": "_community_create_thread",
        "list_threads": "_community_list_threads",
        "find_thread": "_community_list_threads",
        "list_forum_tags": "_community_list_threads",
        "stage_instance": "_community_list_threads",
        "create_forum_tag": "_community_create_forum_tag",
        "start_stage": "_community_start_stage",
        "create_scheduled_event": "_community_create_scheduled_event",
        "list_scheduled_events": "_community_list_scheduled_events",
        "find_scheduled_event": "_community_list_scheduled_events",
        "list_automod_rules": "_community_list_scheduled_events",
        "list_emojis": "_community_list_scheduled_events",
        "list_stickers": "_community_list_scheduled_events",
        "list_soundboard_sounds": "_community_list_scheduled_events",
        "find_emoji": "_community_list_scheduled_events",
        "find_sticker": "_community_list_scheduled_events",
        "find_soundboard_sound": "_community_list_scheduled_events",
        "fetch_audit_logs": "_community_fetch_audit_logs",
        "create_automod_rule": "_community_create_automod_rule",
        "create_emoji": "_community_create_emoji",
        "create_sticker": "_community_create_emoji",
        "create_soundboard_sound": "_community_create_emoji",
        "create_channel": "_community_create_channel_role",
        "create_role": "_community_create_channel_role",
    }

    async def _community_find_channel(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2}, line)
        attr = {"find_channel": "channels", "find_role": "roles",
                "find_member": "members"}[name]
        return await self._find_in_guild(
            args[0], attr, to_text(args[1]).strip(), line)

    async def _community_fetch_member(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2}, line)
        guild, member_id = args[0], to_text(args[1]).strip()
        if guild is None or not member_id:
            raise self.error(
                "fetch_member の対象がありません。", line)
        found = await self._call_adapter(
            "fetch_member", guild, member_id, line=line)
        if found is None:
            found = await self._find_in_guild(
                guild, "members", member_id, line)
        return found

    async def _community_search_members(self, name: str, args: list[Any],
                                 line: int) -> Any:
        return await self._list_builtin(name, args, line)

    async def _community_create_dm(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {1}, line)
        member = args[0]
        if member is None:
            raise self.error(
                f"{name} の対象メンバーがありません。", line)
        channel = await self._call_adapter(
            "create_dm", member, line=line)
        self.result.actions.append(Action(
            kind="create_dm", target=member, channel=channel,
            text=str(getattr(member, "name", "") or "")))
        return channel

    async def _community_role_members(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {1}, line)
        role = args[0]
        if role is None:
            raise self.error(
                "role_members の対象ロールがありません。", line)
        members = getattr(role, "members", None)
        if members is None:
            guild = (getattr(role, "guild", None)
                     or self.env.get("guild"))
            all_members = await self._list_builtin(
                "list_members", [guild, 1000], line)
            role_id = str(getattr(role, "id", ""))
            members = [
                m for m in all_members
                if any(str(getattr(r, "id", "")) == role_id
                       for r in getattr(m, "roles", []) or [])]
        return list(members)

    async def _community_create_invite(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {1, 2}, line)
        channel = args[0]
        if channel is None:
            raise self.error(
                "create_invite のチャンネルがありません。", line)
        options = self._record_options(name, args, 1, line, {
            "max_age", "max_uses", "temporary", "unique", "reason"})
        max_age = options.get("max_age", 86400)
        max_uses = options.get("max_uses", 0)
        for key, value, maximum in (
                ("max_age", max_age, 604800),
                ("max_uses", max_uses, 100)):
            if (not self._is_number(value)
                    or not float(value).is_integer()
                    or not 0 <= value <= maximum):
                raise self.error(
                    f"{key} は0〜{maximum}の整数に"
                    "してください。", line)
            options[key] = int(value)
        for key in ("temporary", "unique"):
            if key in options and not isinstance(options[key], bool):
                raise self.error(
                    f"{key} は true か false にしてください。", line)
        if "reason" in options:
            options["reason"] = sanitize_mentions(
                to_text(options["reason"]))
            self._check_length(
                options["reason"], 512, "reason", line)
        invite = await self._call_adapter(
            "create_invite", channel, options, line=line)
        self.result.actions.append(Action(
            kind="create_invite", channel=channel, target=invite,
            text=str(getattr(invite, "code", "") or ""),
            details=dict(options)))
        return invite

    async def _community_list_invites(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {1}, line)
        if args[0] is None:
            raise self.error(
                "list_invites の対象がありません。", line)
        found = await self._call_adapter(
            "list_invites", args[0], line=line)
        return list(found) if isinstance(found, list) else []

    async def _community_create_webhook(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2, 3}, line)
        channel, webhook_name = args[0], to_text(args[1]).strip()
        if channel is None:
            raise self.error(
                "create_webhook のチャンネルがありません。", line)
        if (not 1 <= len(webhook_name) <= 80
                or "discord" in webhook_name.lower()
                or "clyde" in webhook_name.lower()):
            raise self.error(
                "Webhookの名前は1〜80文字で、discord / clyde を"
                "含められません。", line)
        options = self._record_options(
            name, args, 2, line, {"reason"})
        if "reason" in options:
            options["reason"] = sanitize_mentions(
                to_text(options["reason"]))
        webhook = await self._call_adapter(
            "create_webhook", channel, webhook_name, options,
            line=line)
        # 💡 URL・トークンは記録しない
        self.result.actions.append(Action(
            kind="create_webhook", channel=channel, target=webhook,
            text=webhook_name, details=dict(options)))
        return webhook

    async def _community_list_webhooks(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {1}, line)
        if args[0] is None:
            raise self.error(
                "list_webhooks の対象がありません。", line)
        found = await self._call_adapter(
            "list_webhooks", args[0], line=line)
        return list(found) if isinstance(found, list) else []

    # 📌 スレッド・フォーラム・ステージ
    async def _community_create_thread(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(
            name, args, {2, 3} if name == "create_thread"
            else {3, 4}, line)
        channel = args[0]
        label = sanitize_mentions(to_text(args[1]).strip())
        if channel is None:
            raise self.error(
                f"{name} のチャンネルがありません。", line)
        if not 1 <= len(label) <= 100:
            raise self.error(
                "スレッドの名前は1〜100文字にしてください。",
                line)
        channel_type = str(getattr(channel, "type", "") or "")
        if name == "create_thread" and channel_type in {
                "forum", "media"}:
            raise self.error(
                "フォーラムへ投稿するには create_forum_post を"
                "使ってください。", line)
        if name == "create_forum_post" and channel_type not in {
                "forum", "media", ""}:
            raise self.error(
                "create_forum_post にはフォーラムチャンネルが"
                "必要です。", line)
        options_index = 2 if name == "create_thread" else 3
        allowed = (
            {"message", "private", "auto_archive_minutes",
             "slowmode", "invitable", "reason"}
            if name == "create_thread" else
            {"tags", "auto_archive_minutes", "slowmode",
             "reason"})
        options = self._record_options(
            name, args, options_index, line, allowed)
        for key in ("private", "invitable"):
            self._option_bool(options, key, line)
        if "auto_archive_minutes" in options:
            value = options["auto_archive_minutes"]
            if value not in THREAD_AUTO_ARCHIVE_MINUTES:
                raise self.error(
                    "auto_archive_minutes は60、1440、4320、"
                    "10080のどれかにしてください。", line)
            options["auto_archive_minutes"] = int(value)
        if "slowmode" in options:
            self._option_int(options, "slowmode", line, 0, 21600)
            options["slowmode_delay"] = options.pop("slowmode")
        if "tags" in options:
            options["tags"] = self._tag_list(options["tags"], line)
        if "reason" in options:
            options["reason"] = sanitize_mentions(
                to_text(options["reason"]))
            self._check_length(options["reason"], 512, "reason",
                               line)
        content = ""
        if name == "create_forum_post":
            content = sanitize_mentions(to_text(args[2]))
            if not content.strip():
                raise self.error(
                    "create_forum_post の本文が空です。", line)
            self._check_length(content, 2000, "本文", line)
            created = await self._call_adapter(
                name, channel, label, content, options, line=line)
        else:
            created = await self._call_adapter(
                name, channel, label, options, line=line)
        recorded = {
            key: value for key, value in options.items()
            if key not in {"message", "tags"}}
        if "tags" in options:
            recorded["tags"] = [
                to_text(tag) for tag in options["tags"]]
        self.result.actions.append(Action(
            kind=name, text=label, channel=channel,
            target=created, details=recorded))
        return created

    async def _community_list_threads(self, name: str, args: list[Any],
                                 line: int) -> Any:
        if name == "find_thread":
            self._require_args(name, args, {2}, line)
            if args[0] is None:
                raise self.error(
                    "find_thread のサーバーがありません。", line)
            found = await self._call_adapter(
                name, args[0], to_text(args[1]).strip(), line=line)
            if found is None:
                found = await self._find_in_guild(
                    args[0], "threads",
                    to_text(args[1]).strip(), line)
            return found
        self._require_args(
            name, args, {1, 2} if name == "list_threads"
            else {1}, line)
        if args[0] is None:
            raise self.error(f"{name} の対象がありません。", line)
        limit = 100
        if name == "list_threads" and len(args) == 2:
            limit = self._require_int(name, args[1], line)
            if not 1 <= limit <= 100:
                raise self.error(
                    "list_threads の件数は1〜100に"
                    "してください。", line)
        found = await self._call_adapter(
            name, args[0], limit, line=line) \
            if name == "list_threads" else await self._call_adapter(
                name, args[0], line=line)
        if name == "stage_instance":
            return found
        return list(found)[:limit] if isinstance(found, list) \
            else []

    async def _community_create_forum_tag(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2, 3}, line)
        channel = args[0]
        label = sanitize_mentions(to_text(args[1]).strip())
        if channel is None:
            raise self.error(
                "create_forum_tag のチャンネルがありません。",
                line)
        if not 1 <= len(label) <= 20:
            raise self.error(
                "フォーラムタグの名前は1〜20文字に"
                "してください。", line)
        options = self._record_options(
            name, args, 2, line, {"emoji", "moderated", "reason"})
        self._option_bool(options, "moderated", line)
        self._option_text(options, "emoji", line, 100)
        tag = await self._call_adapter(
            name, channel, label, options, line=line)
        self.result.actions.append(Action(
            kind=name, text=label, channel=channel, target=tag,
            details=dict(options)))
        return tag

    async def _community_start_stage(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2, 3}, line)
        channel = args[0]
        topic = sanitize_mentions(to_text(args[1]).strip())
        if channel is None:
            raise self.error(
                "start_stage のチャンネルがありません。", line)
        if str(getattr(channel, "type", "") or "") not in {
                "stage_voice", ""}:
            raise self.error(
                "start_stage にはステージチャンネルが"
                "必要です。", line)
        if not 1 <= len(topic) <= 120:
            raise self.error(
                "ステージのトピックは1〜120文字に"
                "してください。", line)
        options = self._record_options(
            name, args, 2, line,
            {"privacy", "send_start_notification",
             "scheduled_event", "reason"})
        self._option_enum(options, "privacy", line,
                          STAGE_PRIVACY_LEVELS)
        self._option_bool(
            options, "send_start_notification", line)
        instance = await self._call_adapter(
            name, channel, topic, options, line=line)
        recorded = {
            key: value for key, value in options.items()
            if key != "scheduled_event"}
        self.result.actions.append(Action(
            kind=name, text=topic, channel=channel,
            target=instance, details=recorded))
        return instance

    # 📌 スケジュールイベント・監査ログ・AutoMod
    async def _community_create_scheduled_event(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2}, line)
        guild = self.env.get("guild") or self.context.get("guild")
        if guild is None:
            raise self.error(
                "create_scheduled_event はサーバー内だけで"
                "使えます。", line)
        label = sanitize_mentions(to_text(args[0]).strip())
        if not 1 <= len(label) <= 100:
            raise self.error(
                "スケジュールイベントの名前は1〜100文字に"
                "してください。", line)
        options = self._record_options(
            name, args, 1, line,
            {"start_at", "end_at", "channel", "location",
             "description", "entity_type", "privacy", "image",
             "reason"})
        if "start_at" not in options:
            raise self.error(
                "create_scheduled_event には start_at が"
                "必要です。", line)
        options["start_at"] = self._parse_datetime(
            options["start_at"], line, "start_at")
        if options.get("end_at") is not None:
            options["end_at"] = self._parse_datetime(
                options["end_at"], line, "end_at")
            if options["end_at"] <= options["start_at"]:
                raise self.error(
                    "end_at は start_at より後にしてください。",
                    line)
        self._option_text(options, "description", line, 1000)
        self._option_text(options, "location", line, 100)
        self._option_enum(options, "entity_type", line,
                          SCHEDULED_EVENT_ENTITY_TYPES)
        self._option_enum(options, "privacy", line,
                          SCHEDULED_EVENT_PRIVACY_LEVELS)
        if "image" in options and options["image"] is not None:
            options["image"] = self._validate_asset_path(
                options["image"], line, "image",
                {".png", ".jpg", ".jpeg", ".gif", ".webp"})
        entity_type = options.get("entity_type", "")
        channel = options.get("channel")
        if not entity_type:
            channel_type = str(
                getattr(channel, "type", "") or "")
            entity_type = (
                "stage_instance"
                if channel_type == "stage_voice" else
                "voice" if channel is not None else "external")
            options["entity_type"] = entity_type
        if entity_type in {"voice", "stage_instance"} and (
                channel is None):
            raise self.error(
                f"entity_type {entity_type} には channel が"
                "必要です。", line)
        if entity_type == "external":
            if not options.get("location"):
                raise self.error(
                    "entity_type external には location が"
                    "必要です。", line)
            if options.get("end_at") is None:
                raise self.error(
                    "entity_type external には end_at が"
                    "必要です。", line)
        created = await self._call_adapter(
            name, guild, label, options, line=line)
        recorded = {
            key: (value.isoformat()
                  if isinstance(value, datetime) else value)
            for key, value in options.items()
            if key != "channel"}
        recorded["channel_id"] = str(
            getattr(channel, "id", "") or "")
        self.result.actions.append(Action(
            kind=name, text=label, target=created,
            details=recorded))
        return created

    async def _community_list_scheduled_events(self, name: str, args: list[Any],
                                 line: int) -> Any:
        if name.startswith("find_"):
            self._require_args(name, args, {2}, line)
            if args[0] is None:
                raise self.error(
                    f"{name} のサーバーがありません。", line)
            found = await self._call_adapter(
                name, args[0], to_text(args[1]).strip(), line=line)
            if found is None:
                attr = {
                    "find_scheduled_event": "scheduled_events",
                    "find_emoji": "emojis",
                    "find_sticker": "stickers",
                    "find_soundboard_sound": "soundboard_sounds",
                }[name]
                found = await self._find_in_guild(
                    args[0], attr, to_text(args[1]).strip(), line)
            return found
        self._require_args(name, args, {1}, line)
        if args[0] is None:
            raise self.error(
                f"{name} のサーバーがありません。", line)
        found = await self._call_adapter(
            name, args[0], line=line)
        return list(found) if isinstance(found, list) else []

    async def _community_fetch_audit_logs(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2, 3}, line)
        guild = args[0]
        if guild is None:
            raise self.error(
                "fetch_audit_logs のサーバーがありません。", line)
        limit = self._require_int(name, args[1], line)
        if not 1 <= limit <= 100:
            raise self.error(
                "fetch_audit_logs の件数は1〜100に"
                "してください。件数は必須です。", line)
        options = self._record_options(
            name, args, 2, line,
            {"action", "user", "before", "after",
             "oldest_first"})
        self._option_enum(options, "action", line,
                          AUDIT_LOG_ACTIONS)
        self._option_bool(options, "oldest_first", line)
        entries = await self._call_adapter(
            name, guild, limit, options, line=line)
        entries = list(entries)[:limit] if isinstance(
            entries, list) else []
        recorded = {
            key: value for key, value in options.items()
            if key not in {"user", "before", "after"}}
        recorded["count"] = len(entries)
        self.result.actions.append(Action(
            kind=name, text=str(len(entries)), target=guild,
            details=recorded))
        return entries

    async def _community_create_automod_rule(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2}, line)
        guild = self.env.get("guild") or self.context.get("guild")
        if guild is None:
            raise self.error(
                "create_automod_rule はサーバー内だけで"
                "使えます。", line)
        label = sanitize_mentions(to_text(args[0]).strip())
        if not 1 <= len(label) <= 100:
            raise self.error(
                "AutoModルールの名前は1〜100文字に"
                "してください。", line)
        options = self._record_options(
            name, args, 1, line,
            {"trigger_type", "event_type", "keywords",
             "regex_patterns", "presets", "allow_list",
             "mention_limit", "mention_raid_protection",
             "actions", "alert_channel", "timeout_minutes",
             "custom_message", "enabled", "exempt_roles",
             "exempt_channels", "reason"})
        self._option_enum(options, "trigger_type", line,
                          AUTOMOD_TRIGGER_TYPES)
        self._option_enum(options, "event_type", line,
                          AUTOMOD_EVENT_TYPES)
        self._option_bool(options, "enabled", line)
        self._option_bool(
            options, "mention_raid_protection", line)
        self._option_text(options, "custom_message", line, 150)
        self._option_int(options, "mention_limit", line, 1, 50)
        self._option_int(
            options, "timeout_minutes", line, 1, 40320)
        for key, max_count, max_length, values in (
                ("keywords", 1000, 60, None),
                ("regex_patterns", 10, 260, None),
                ("presets", 3, 30, AUTOMOD_PRESETS),
                ("allow_list", 1000, 60, None),
                ("actions", 5, 40, AUTOMOD_ACTION_TYPES)):
            if key in options:
                options[key] = self._string_list(
                    options[key], line, key, max_count,
                    max_length, values)
        for key in ("exempt_roles", "exempt_channels"):
            if key in options:
                options[key] = self._object_list(
                    options[key], line, key)
        trigger_type = options.get("trigger_type", "keyword")
        options["trigger_type"] = trigger_type
        if trigger_type in {"keyword", "member_profile"} and not (
                options.get("keywords")
                or options.get("regex_patterns")):
            raise self.error(
                f"trigger_type {trigger_type} には keywords か "
                "regex_patterns が必要です。", line)
        if trigger_type == "keyword_preset" and not options.get(
                "presets"):
            raise self.error(
                "trigger_type keyword_preset には presets が"
                "必要です。", line)
        if trigger_type == "mention_spam" and (
                "mention_limit" not in options):
            raise self.error(
                "trigger_type mention_spam には mention_limit が"
                "必要です。", line)
        actions = options.get("actions", ["block_message"])
        options["actions"] = actions
        if "send_alert_message" in actions and (
                options.get("alert_channel") is None):
            raise self.error(
                "send_alert_message には alert_channel が"
                "必要です。", line)
        if "timeout" in actions and (
                "timeout_minutes" not in options):
            raise self.error(
                "timeout には timeout_minutes が必要です。",
                line)
        # 💡 安全側として既定では無効で作る
        options.setdefault("enabled", False)
        options.setdefault("event_type", "message_send")
        created = await self._call_adapter(
            name, guild, label, options, line=line)
        recorded = {
            key: value for key, value in options.items()
            if key not in {"alert_channel", "exempt_roles",
                           "exempt_channels"}}
        self.result.actions.append(Action(
            kind=name, text=label, target=created,
            details=recorded))
        return created

    # 📌 絵文字・ステッカー・サウンドボード
    async def _community_create_emoji(self, name: str, args: list[Any],
                                 line: int) -> Any:
        self._require_args(name, args, {2, 3}, line)
        guild = self.env.get("guild") or self.context.get("guild")
        if guild is None:
            raise self.error(
                f"{name} はサーバー内だけで使えます。", line)
        label = sanitize_mentions(to_text(args[0]).strip())
        if name == "create_emoji" and not (
                2 <= len(label) <= 32
                and label.replace("_", "").isalnum()):
            raise self.error(
                "絵文字の名前は英数字と _ で2〜32文字に"
                "してください。", line)
        if name != "create_emoji" and not 2 <= len(label) <= 32:
            raise self.error(
                f"{name} の名前は2〜32文字にしてください。",
                line)
        extensions = (
            {".png", ".jpg", ".jpeg", ".gif"}
            if name == "create_emoji" else
            {".png", ".apng", ".gif", ".json"}
            if name == "create_sticker" else {".mp3", ".ogg"})
        path = self._validate_asset_path(
            args[1], line, name, extensions)
        allowed = {
            "create_emoji": {"roles", "reason"},
            "create_sticker": {"description", "emoji",
                               "reason"},
            "create_soundboard_sound": {"volume", "emoji",
                                        "reason"},
        }[name]
        options = self._record_options(
            name, args, 2, line, allowed)
        self._option_text(options, "description", line, 100)
        self._option_text(options, "emoji", line, 100)
        if name == "create_sticker" and not options.get("emoji"):
            raise self.error(
                "create_sticker には emoji が必要です"
                "（例: {emoji: \"📌\"}）。", line)
        if "roles" in options:
            options["roles"] = self._object_list(
                options["roles"], line, "roles")
        if "volume" in options:
            volume = options["volume"]
            if not self._is_number(volume) or not 0 <= volume <= 1:
                raise self.error(
                    "volume は0〜1にしてください。", line)
            options["volume"] = float(volume)
        created = await self._call_adapter(
            name, guild, label, path, options, line=line)
        recorded = {
            key: value for key, value in options.items()
            if key != "roles"}
        recorded["path"] = path
        self.result.actions.append(Action(
            kind=name, text=label, target=created,
            details=recorded))
        return created

    # 💡 create_role / create_channel
    async def _community_create_channel_role(self, name: str, args: list[Any],
                                 line: int) -> Any:
        guild = self.env.get("guild") or self.context.get("guild")
        if guild is None:
            raise self.error(
                f"{name} はサーバー内だけで使えます。", line)
        label = sanitize_mentions(to_text(args[0]).strip())
        if not 1 <= len(label) <= 100:
            raise self.error(
                f"{name} の名前は1〜100文字にしてください。", line)
        extra = ""
        options: dict[str, Any] = {}
        rest = args[1:]
        if rest and isinstance(rest[0], dict):
            options = dict(rest[0])
            rest = rest[1:]
        elif rest:
            extra = to_text(rest[0]).strip()
            rest = rest[1:]
        if rest:
            if not isinstance(rest[0], dict) or options:
                raise self.error(
                    f"{name} のオプションはレコード1つに"
                    "してください。", line)
            options = dict(rest[0])
        if name == "create_channel":
            channel_type = extra or "text"
            if channel_type not in {"text", "voice", "category",
                                    "news", "stage_voice", "forum",
                                    "media"}:
                raise self.error(
                    "チャンネルの種類は text、voice、category、"
                    "news、stage_voice、forum、media の"
                    "どれかです。", line)
            allowed = {"category", "topic", "position", "slowmode",
                       "nsfw", "reason", "bitrate", "user_limit",
                       "default_sort_order", "default_layout",
                       "require_tag", "default_thread_slowmode",
                       "default_reaction_emoji"}
            self._reject_unknown_options(name, options, allowed, line)
            if "category" in options:
                options["category"] = await self._resolve_category(
                    options["category"], line)
            if "topic" in options:
                options["topic"] = sanitize_mentions(
                    to_text(options["topic"]))
                self._check_length(
                    options["topic"], 1024, "topic", line)
            if "slowmode" in options:
                slowmode = options.pop("slowmode")
                if (not self._is_number(slowmode)
                        or not float(slowmode).is_integer()
                        or not 0 <= slowmode <= 21600):
                    raise self.error(
                        "slowmode は0〜21600秒の整数に"
                        "してください。", line)
                options["slowmode_delay"] = int(slowmode)
            if "position" in options:
                position = options["position"]
                if (not self._is_number(position)
                        or not float(position).is_integer()
                        or not 0 <= position <= 1000):
                    raise self.error(
                        "position は0〜1000の整数にしてください。",
                        line)
                options["position"] = int(position)
            if "nsfw" in options and not isinstance(
                    options["nsfw"], bool):
                raise self.error(
                    "nsfw は true か false にしてください。", line)
            self._option_enum(options, "default_sort_order", line,
                              FORUM_SORT_ORDERS)
            self._option_enum(options, "default_layout", line,
                              FORUM_LAYOUTS)
            self._option_bool(options, "require_tag", line)
            self._option_text(options, "default_reaction_emoji",
                              line, 100)
            if "default_thread_slowmode" in options:
                self._option_int(options, "default_thread_slowmode",
                                 line, 0, 21600)
            forum_keys = {"default_sort_order", "default_layout",
                          "require_tag", "default_thread_slowmode",
                          "default_reaction_emoji"}
            if forum_keys & set(options) and channel_type not in {
                    "forum", "media"}:
                raise self.error(
                    "フォーラム設定は forum / media チャンネル"
                    "だけに書けます。", line)
            created = await self._call_adapter(
                "create_channel", guild, label, channel_type, options,
                line=line)
            self.result.actions.append(Action(
                kind=name, text=label, target=created,
                details={"guild": guild, "extra": channel_type,
                         **{k: v for k, v in options.items()
                            if k != "category"},
                         "category_id": str(getattr(
                             options.get("category"), "id", "") or "")}))
            return created
        color = extra
        if "color" in options:
            color = to_text(options.pop("color")).strip()
        if color and not re.fullmatch(r"#[0-9A-Fa-f]{6}", color):
            raise self.error(
                "color は #RRGGBB の形で書いてください。", line)
        allowed = {"permissions", "hoist", "mentionable", "position",
                   "reason"}
        self._reject_unknown_options(name, options, allowed, line)
        if "permissions" in options:
            options["permissions"] = self._validate_permission_names(
                options["permissions"], line, "permissions")
        for key in ("hoist", "mentionable"):
            if key in options and not isinstance(options[key], bool):
                raise self.error(
                    f"{key} は true か false にしてください。", line)
        if "position" in options:
            position = options["position"]
            if (not self._is_number(position)
                    or not float(position).is_integer()
                    or not 0 <= position <= 1000):
                raise self.error(
                    "position は0〜1000の整数にしてください。", line)
            options["position"] = int(position)
        created = await self._call_adapter(
            "create_role", guild, label, color, options, line=line)
        self.result.actions.append(Action(
            kind=name, text=label, target=created,
            details={"guild": guild, "extra": color, **options}))
        return created

    def _record_options(self, name: str, args: list[Any], index: int,
                        line: int, allowed: set[str]) -> dict[str, Any]:
        if len(args) <= index:
            return {}
        if not isinstance(args[index], dict):
            raise self.error(
                f"{name} のオプションはレコードにしてください。",
                line)
        options = dict(args[index])
        self._reject_unknown_options(name, options, allowed, line)
        return options

    def _reject_unknown_options(self, name: str,
                                options: dict[str, Any],
                                allowed: set[str], line: int) -> None:
        for key in options:
            if key not in allowed:
                raise self.error(
                    f"{name} に {key} は書けません。", line)

    async def _list_builtin(self, name: str, args: list[Any],
                            line: int) -> list[Any]:
        guild = args[0] if args else None
        if guild is None:
            raise self.error(f"{name} のサーバーがありません。", line)
        query = ""
        limit = 1000
        channel_type = ""
        if name.startswith("search_"):
            self._require_args(name, args, {3}, line)
            query = to_text(args[1]).strip().lower()
            limit = self._require_int(name, args[2], line)
            if not 1 <= limit <= 100:
                raise self.error(
                    f"{name} の件数は1〜100にしてください。", line)
        elif name == "list_members":
            self._require_args(name, args, {2}, line)
            limit = self._require_int(name, args[1], line)
            if not 1 <= limit <= 1000:
                raise self.error(
                    "list_members の件数は1〜1000にしてください。",
                    line)
        elif name == "list_channels":
            self._require_args(name, args, {1, 2}, line)
            if len(args) == 2:
                channel_type = to_text(args[1]).strip()
        else:
            self._require_args(name, args, {1}, line)
        # 💡 実接続ではアダプタ側で取得し、偽環境では保持状態から返す
        adapter_method = {
            "search_members": "search_members",
            "list_members": "list_members",
        }.get(name)
        if adapter_method is not None:
            if name == "search_members":
                found = await self._call_adapter(
                    adapter_method, guild, query, limit, line=line)
            else:
                found = await self._call_adapter(
                    adapter_method, guild, limit, line=line)
            if isinstance(found, list):
                return found[:limit]
        attr = {
            "search_members": "members", "list_members": "members",
            "search_roles": "roles", "list_roles": "roles",
            "search_channels": "channels", "list_channels": "channels",
            "list_categories": "channels",
        }[name]
        items = getattr(guild, attr, None)
        if items is None:
            raw = getattr(guild, "raw", guild)
            items = getattr(raw, attr, []) or []
        result: list[Any] = []
        for item in items:
            if getattr(item, "deleted", False):
                continue
            if name == "list_categories" and str(
                    getattr(item, "type", "")) != "category":
                continue
            if channel_type and str(
                    getattr(item, "type", "")) != channel_type:
                continue
            if query:
                names = " ".join([
                    str(getattr(item, "name", "") or ""),
                    str(getattr(item, "display_name", "") or ""),
                    str(getattr(item, "nickname", "") or ""),
                    str(getattr(item, "id", "") or ""),
                ]).lower()
                if query not in names:
                    continue
            result.append(item)
            if len(result) >= limit:
                break
        return result

    async def _get_property(self, target: Any, name: str, line: int) -> Any:
        if isinstance(target, StoreScopeView):
            return await target.get_field_async(
                name, line, self.program.filename)
        if target is None:
            raise self.error(
                f"値が無いためプロパティ {name} を読めません。", line
            )
        if isinstance(target, dict):
            if name in target:
                return target[name]
            if name in {"count", "length"}:
                return len(target)
            raise self.error(f"プロパティ {name} がありません。", line)
        if isinstance(target, (list, tuple, set, str)) and name in {
                "count", "length"}:
            return len(target)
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
            if isinstance(left, list):
                return right in left
            if isinstance(left, dict):
                return isinstance(right, str) and right in left
            if not isinstance(left, str) or not isinstance(right, str):
                raise self.error(
                    "contains の左は文字列・リスト・レコードに"
                    "してください。", expr.line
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
            if isinstance(left, dict) and isinstance(right, dict):
                merged = dict(left)
                merged.update(right)
                if len(merged) > LIST_LIMIT:
                    raise self.error(
                        f"辞書は{LIST_LIMIT}件までです。", expr.line)
                return merged
            if isinstance(left, list) and isinstance(right, list):
                if len(left) + len(right) > LIST_LIMIT:
                    raise self.error(
                        f"リストは{LIST_LIMIT}件までです。", expr.line)
                return left + right
            if isinstance(left, str) or isinstance(right, str):
                return to_text(left) + to_text(right)
            if self._is_number(left) and self._is_number(right):
                return left + right
            raise self.error(
                "+ の両側は数値か文字列にしてください。", expr.line
            )
        if op == "*" and isinstance(left, (str, list)) and (
                self._is_number(right)
                and float(right).is_integer()):
            count = int(right)
            if not 0 <= count <= 10000 or len(left) * count > 100000:
                raise self.error(
                    "* の繰り返し結果が大きすぎます。", expr.line)
            return left * count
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
