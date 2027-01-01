# 📌 保存領域
"""store の保存先（メモリ / SQLite）と範囲ビュー。"""

from __future__ import annotations

import math
from datetime import datetime, timezone
from functools import partial
import os
import sqlite3
import threading
import time
from pathlib import Path
from typing import TYPE_CHECKING, Any, Callable

from . import ast_nodes as ast
from .env_config import normalize_env_override
from .errors import SabaError
from .numfmt import (
    canonical_json_dumps, canonical_json_loads,
    canonical_number_text, normalize_number, normalize_value)

if TYPE_CHECKING:
    from concurrent.futures import ThreadPoolExecutor

# 📌 上限
MAX_STRING_LENGTH = 4000
# 💡 dict 型の上限（項目数・入れ子の深さ・JSON化した長さ）
MAX_DICT_ENTRIES = 1000
MAX_DICT_DEPTH = 8
MAX_DICT_TEXT_LENGTH = 65536

# 📌 共有store
# 💡 複数Bot（複数プロセス）で同じSQLiteを指すための環境変数名。
# 共有は shared と書いた項目・履歴と env override だけが対象で、
# 指定が無ければ実接続では起動エラーにする
# （黙って別ファイルにしない）
SHARED_STORE_ENV = "SABA_SHARED_STORE_PATH"


def shared_store_fields(
        program: ast.Program) -> list[tuple[ast.StoreDecl,
                                              ast.StoreField]]:
    """共有storeへ入れる (宣言, 項目) の並び。"""
    return [(decl, field_decl)
            for decl in program.stores
            for field_decl in decl.fields
            if decl.is_shared(field_decl)]


def shared_histories(
        program: ast.Program) -> list[ast.HistoryDecl]:
    """共有storeへ入れる履歴宣言の並び。"""
    return [decl for decl in program.histories if decl.shared]


def shared_store_items(program: ast.Program) -> list[str]:
    """共有storeを使うものの表示名（値は含めない）。"""
    items = [f"{decl.scope}.{field_decl.name}"
             for decl, field_decl in shared_store_fields(program)]
    items.extend(f"history {decl.name}"
                 for decl in shared_histories(program))
    bot = program.bot
    if bot is not None:
        items.extend(f"env override {name}"
                     for name in bot.env_override)
    return items


def has_shared_store(program: ast.Program) -> bool:
    """共有storeを使う宣言が1つでもあるかどうか。

    shared の項目・共有履歴・env override のどれかがあると、
    実接続では共有先の指定が必須になる。
    """
    return bool(shared_store_items(program))


# 💡 Bot専用storeの内部領域を使う組み込み
_PRIVATE_STORE_BUILTINS = frozenset({
    "session_set", "session_get", "session_exists",
    "session_delete", "session_keys", "invite_join",
    "invite_leave", "invite_snapshot", "invite_stats",
    "invite_stats_for",
})


def _uses_private_store_builtin(node: Any) -> bool:
    """AST のどこかで内部領域の組み込みを使っているか。"""
    if isinstance(node, ast.Call) and isinstance(
            node.func, ast.Var) and (
            node.func.name in _PRIVATE_STORE_BUILTINS):
        return True
    if isinstance(node, (list, tuple)):
        return any(_uses_private_store_builtin(item)
                   for item in node)
    fields = getattr(node, "__dataclass_fields__", None)
    if fields:
        return any(_uses_private_store_builtin(
            getattr(node, name, None)) for name in fields)
    return False


def needs_private_store(program: ast.Program) -> bool:
    """Bot専用の保存先が要るかどうか。

    共有でない項目・履歴・リマインダーはBot専用側へ入る。
    セッション状態と招待記録も内部領域へ入るため、
    store宣言が無くても専用側が要る。
    共有履歴と env override だけなら専用側は要らない。
    """
    if program.reminders:
        return True
    if any(not decl.shared for decl in program.histories):
        return True
    if any(not decl.is_shared(field_decl)
           for decl in program.stores
           for field_decl in decl.fields):
        return True
    return _uses_private_store_builtin(program)


def _default_text(value: Any) -> str:
    if isinstance(value, (str, dict, list)):
        return canonical_json_dumps(value)
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return canonical_number_text(value)
    return str(value)


def _validate_json_value(value: Any, depth: int) -> bool:
    """辞書へ入れられる値かどうか（JSONで保存できる形だけ）。"""
    if depth > MAX_DICT_DEPTH:
        return False
    if value is None or isinstance(value, bool):
        return True
    if isinstance(value, str):
        return len(value) <= MAX_STRING_LENGTH
    if isinstance(value, (int, float)):
        return math.isfinite(float(value))
    if isinstance(value, list):
        return len(value) <= MAX_DICT_ENTRIES and all(
            _validate_json_value(item, depth + 1) for item in value)
    if isinstance(value, dict):
        return len(value) <= MAX_DICT_ENTRIES and all(
            isinstance(key, str) and 0 < len(key) <= 200
            and _validate_json_value(item, depth + 1)
            for key, item in value.items())
    return False


def copy_store_value(value: Any) -> Any:
    """辞書・リストを複製する（呼び出し側の変更で保存値を壊さない）。"""
    if isinstance(value, dict):
        return {key: copy_store_value(item)
                for key, item in value.items()}
    if isinstance(value, list):
        return [copy_store_value(item) for item in value]
    return value


def _schema_mismatch(scope: str, field_decl: ast.StoreField,
                     registered_type: str, registered_default: Any,
                     filename: str | None) -> SabaError:
    """共有先の登録済み定義と食い違うときのエラー。"""
    return SabaError(
        f"共有store {scope}.{field_decl.name} の定義が、共有先に"
        f"登録済みの定義と合いません（登録済み: {registered_type} "
        f"default {_default_text(registered_default)} / このBot: "
        f"{field_decl.type_name} default "
        f"{_default_text(field_decl.default)}）。"
        "共有するBot同士で型と default をそろえてください。",
        field_decl.line, filename)


def _history_schema_mismatch(
        decl: ast.HistoryDecl, registered_limit: Any,
        filename: str | None) -> SabaError:
    """共有履歴の limit が登録済み定義と食い違うときのエラー。"""
    return SabaError(
        f"共有履歴 {decl.name} の limit が、共有先に登録済みの"
        f"定義と合いません（登録済み: limit {registered_limit} / "
        f"このBot: limit {decl.limit}）。"
        "共有するBot同士で limit をそろえてください。",
        decl.line, filename)


def _env_override_corrupt(name: str) -> SabaError:
    """上書き状態が壊れているときのエラー（値は出さない）。"""
    return SabaError(
        f"環境変数 {name} の上書き状態が壊れています。"
        "共有storeの内容を確認してください（値は表示しません）。")


def validate_store_value(field_decl: ast.StoreField, value: Any,
                         line: int | None = None,
                         filename: str | None = None) -> Any:
    """store へ入れる値の型と大きさを検査する。"""
    type_name = field_decl.type_name
    ok = {
        "string": isinstance(value, str),
        "number": isinstance(value, (int, float))
        and not isinstance(value, bool),
        "boolean": isinstance(value, bool),
        "dict": isinstance(value, dict),
    }.get(type_name, False)
    if not ok:
        names = {"string": "文字列", "number": "数値",
                 "boolean": "真偽値", "dict": "辞書"}
        raise SabaError(
            f"store の項目 {field_decl.name} は"
            f"{names.get(type_name, type_name)}にしてください。",
            line, filename)
    if type_name == "dict":
        if not _validate_json_value(value, 0):
            raise SabaError(
                f"store の項目 {field_decl.name}（辞書）には、"
                "文字列キーと、文字列・数値・真偽値・none・"
                "リスト・辞書だけ入れられます"
                f"（項目は{MAX_DICT_ENTRIES}件まで、入れ子は"
                f"{MAX_DICT_DEPTH}段まで、文字列は"
                f"{MAX_STRING_LENGTH}文字まで）。",
                line, filename)
        if len(canonical_json_dumps(value)) > \
                MAX_DICT_TEXT_LENGTH:
            raise SabaError(
                f"store の項目 {field_decl.name}（辞書）が"
                f"大きすぎます（{MAX_DICT_TEXT_LENGTH}文字分まで）。",
                line, filename)
        return copy_store_value(value)
    if type_name == "string" and len(value) > MAX_STRING_LENGTH:
        raise SabaError(
            f"store の項目 {field_decl.name} は"
            f"{MAX_STRING_LENGTH}文字以内にしてください。",
            line, filename)
    if type_name == "number" and not math.isfinite(float(value)):
        raise SabaError(
            f"store の項目 {field_decl.name} には有限の数値を"
            "入れてください。", line, filename)
    return value


# 📌 メモリ保存（dry-run・テスト用）
class MemoryStore:
    """プロセス内だけに残る保存先。"""

    def __init__(self) -> None:
        self._data: dict[tuple[str, str, str], Any] = {}
        self._history: list[dict[str, Any]] = []
        self._next_history_id = 1
        self._reminders: list[dict[str, Any]] = []
        self._next_reminder_id = 1
        # 💡 共有storeの登録済み定義（範囲, 項目）→（型, default）
        self._shared_schema: dict[tuple[str, str],
                                  tuple[str, Any]] = {}
        self._lock = threading.Lock()

    # 📌 共有storeの定義登録
    def register_shared_schema(
            self, decls: list[ast.StoreDecl],
            filename: str | None = None,
            histories: list[ast.HistoryDecl] | None = None) -> None:
        """共有項目と共有履歴の定義を登録し、食い違いを弾く。

        同じ名前（範囲と項目名）の共有項目は、どのBotから見ても
        同じデータを指す。片方にしか無い項目はそのまま使える。
        共有履歴は同じ名前で同じ履歴を指し、limit の食い違いは
        間引きで他Botの記録を消しかねないため起動時に弾く。
        """
        with self._lock:
            for history in histories or []:
                if not history.shared:
                    continue
                key = ("history", history.name)
                registered = self._shared_schema.get(key)
                if registered is None:
                    self._shared_schema[key] = (
                        "history", history.limit)
                elif (registered[0] != "history"
                      or registered[1] != history.limit):
                    raise _history_schema_mismatch(
                        history, registered[1], filename)
            for decl in decls:
                for field_decl in decl.fields:
                    if not decl.is_shared(field_decl):
                        continue
                    key = (decl.scope, field_decl.name)
                    registered = self._shared_schema.get(key)
                    if registered is None:
                        self._shared_schema[key] = (
                            field_decl.type_name, field_decl.default)
                    elif (registered[0] != field_decl.type_name
                          or registered[1] != field_decl.default):
                        raise _schema_mismatch(
                            decl.scope, field_decl, registered[0],
                            registered[1], filename)

    # 📌 原子的な加減・追記
    def add(self, scope: str, scope_id: str,
            field_decl: ast.StoreField, delta: Any,
            line: int | None = None,
            filename: str | None = None) -> Any:
        """現在値へ delta を足して保存し、新しい値を返す。

        読み取りと書き込みを同じロックの中で行うので、
        同時実行でも加減が消えない。
        """
        with self._lock:
            key = (scope, scope_id, field_decl.name)
            current = self._data.get(key, field_decl.default)
            current = validate_store_value(
                field_decl, current, line, filename)
            value = validate_store_value(
                field_decl, normalize_number(current + delta),
                line, filename)
            self._data[key] = value
            return value

    def get(self, scope: str, scope_id: str, field_name: str) -> Any:
        with self._lock:
            return copy_store_value(
                self._data.get((scope, scope_id, field_name)))

    def has(self, scope: str, scope_id: str, field_name: str) -> bool:
        with self._lock:
            return (scope, scope_id, field_name) in self._data

    def set(self, scope: str, scope_id: str, field_name: str,
            value: Any) -> None:
        with self._lock:
            self._data[(scope, scope_id, field_name)] = \
                copy_store_value(value)

    def delete(self, scope: str, scope_id: str, field_name: str) -> None:
        with self._lock:
            self._data.pop((scope, scope_id, field_name), None)

    def entries(self, scope: str,
                field_name: str) -> list[tuple[str, Any]]:
        """保存済みの (範囲ID, 値) を列挙する。"""
        with self._lock:
            return [(scope_id, value)
                    for (saved_scope, scope_id, saved_field), value
                    in self._data.items()
                    if saved_scope == scope
                    and saved_field == field_name]

    # 📌 環境変数の上書き（共有store側）
    def get_env_override(self, name: str) -> dict[str, Any]:
        """上書き状態を返す。無ければ空の状態。値は表示しない。"""
        with self._lock:
            raw = self._data.get(("env_override", name, "state"))
            state = normalize_env_override(raw)
            if state is None:
                raise _env_override_corrupt(name)
            return state

    def mutate_env_override(
            self, name: str,
            change: Callable[[dict[str, Any]], dict[str, Any]],
            ) -> dict[str, Any]:
        """上書き状態を原子的に書き換えて新しい状態を返す。

        読み取り・変更・保存を同じロックの中で行うので、
        複数Botが同時に足し引きしても上書きが消えない。
        """
        with self._lock:
            raw = self._data.get(("env_override", name, "state"))
            state = normalize_env_override(raw)
            if state is None:
                raise _env_override_corrupt(name)
            updated = normalize_env_override(change(state))
            if updated is None:
                raise _env_override_corrupt(name)
            self._data[("env_override", name, "state")] = updated
            return normalize_env_override(updated) or updated

    def append_history(self, name: str, guild_id: str, member_id: str,
                       data: dict[str, Any],
                       limit: int) -> dict[str, Any]:
        with self._lock:
            record = {
                **data, "id": self._next_history_id,
                "guild_id": guild_id, "member_id": member_id,
                "created_at": datetime.now(timezone.utc).isoformat(),
            }
            self._next_history_id += 1
            self._history.append({"name": name, **record})
            # 💡 保持上限を超えた古い分を落とす
            same = [r for r in self._history
                    if r["name"] == name and r["guild_id"] == guild_id]
            excess = len(same) - limit
            if excess > 0:
                drop_ids = {r["id"] for r in same[:excess]}
                self._history = [
                    r for r in self._history if r["id"] not in drop_ids]
            return dict(record)

    def list_history(self, name: str, guild_id: str,
                     member_id: str | None,
                     limit: int) -> list[dict[str, Any]]:
        with self._lock:
            rows = [r for r in self._history
                    if r["name"] == name
                    and r["guild_id"] == guild_id
                    and (member_id is None
                         or r["member_id"] == member_id)]
            rows.sort(key=lambda r: r["id"], reverse=True)
            return [{k: v for k, v in r.items() if k != "name"}
                    for r in rows[:limit]]

    def count_history(self, name: str, guild_id: str,
                      member_id: str | None) -> int:
        with self._lock:
            return sum(
                1 for r in self._history
                if r["name"] == name and r["guild_id"] == guild_id
                and (member_id is None or r["member_id"] == member_id))

    # 📌 リマインダー（遅延実行）
    def schedule_reminder(self, name: str, due_at: float,
                          guild_id: str, channel_id: str,
                          member_id: str, payload: dict[str, Any],
                          guild_name: str = "",
                          channel_name: str = "",
                          member_name: str = "") -> dict[str, Any]:
        with self._lock:
            record = {
                "id": str(self._next_reminder_id), "name": name,
                "due_at": float(due_at), "guild_id": guild_id,
                "channel_id": channel_id, "member_id": member_id,
                "guild_name": guild_name,
                "channel_name": channel_name,
                "member_name": member_name,
                "payload": dict(payload), "status": "pending",
                "created_at": datetime.now(timezone.utc).isoformat(),
            }
            self._next_reminder_id += 1
            self._reminders.append(record)
            return {**record, "payload": dict(payload)}

    def list_reminders(self, guild_id: str | None = None,
                       member_id: str | None = None,
                       limit: int = 100) -> list[dict[str, Any]]:
        with self._lock:
            rows = [r for r in self._reminders
                    if r["status"] == "pending"
                    and (guild_id is None
                         or r["guild_id"] == guild_id)
                    and (member_id is None
                         or r["member_id"] == member_id)]
            rows.sort(key=lambda r: (r["due_at"], int(r["id"])))
            return [{**r, "payload": dict(r["payload"])}
                    for r in rows[:limit]]

    def count_reminders(self, guild_id: str | None = None,
                        member_id: str | None = None) -> int:
        return len(self.list_reminders(guild_id, member_id, 100000))

    def cancel_reminder(self, reminder_id: str,
                        guild_id: str | None = None,
                        member_id: str | None = None) -> bool:
        with self._lock:
            for record in self._reminders:
                if (record["id"] == str(reminder_id)
                        and record["status"] == "pending"
                        and (guild_id is None
                             or record["guild_id"] == guild_id)
                        and (member_id is None
                             or record["member_id"] == member_id)):
                    record["status"] = "cancelled"
                    return True
            return False

    def claim_due_reminders(self, now: float,
                            limit: int = 100) -> list[dict[str, Any]]:
        """期限を過ぎた分を実行済みにして返す（二重実行を防ぐ）。"""
        with self._lock:
            due = [r for r in self._reminders
                   if r["status"] == "pending"
                   and r["due_at"] <= now]
            due.sort(key=lambda r: (r["due_at"], int(r["id"])))
            claimed = due[:limit]
            for record in claimed:
                record["status"] = "done"
            # 💡 古い実行済み・取消済みは掃除する
            self._reminders = [
                r for r in self._reminders
                if r["status"] == "pending"
                or r["due_at"] > now - 7 * 86400]
            return [{**r, "payload": dict(r["payload"])}
                    for r in claimed]

    def drop_overdue_reminders(self, now: float) -> int:
        """期限を過ぎた分を実行せずに落とす（再起動時 skip 用）。"""
        with self._lock:
            dropped = 0
            for record in self._reminders:
                if (record["status"] == "pending"
                        and record["due_at"] <= now):
                    record["status"] = "skipped"
                    dropped += 1
            return dropped

    # 📌 非同期実行（メモリはその場で実行する）
    async def run_async(self, func: Callable[..., Any], *args: Any,
                        **kwargs: Any) -> Any:
        """同期の保存操作を非同期文脈から呼ぶ。メモリは即時。"""
        return func(*args, **kwargs)

    def close(self) -> None:
        pass


# 📌 SQLite保存（実接続用）
class SqliteStore:
    """SQLite ファイルへ永続化する保存先。"""

    # 💡 競合時の再試行回数（busy_timeout と合わせて待つ）
    _RETRY_LIMIT = 12

    # 💡 これを超えた読み書きは警告ログへ残す（実測は通常
    # 0.01〜0.5ms、WALチェックポイント等で60ms級の山もある。
    # 競合時は busy_timeout 5秒まで待つため、イベントループを
    # 止めないよう専用スレッドで実行する）
    _SLOW_SECONDS = 0.25

    def __init__(self, path: str | Path) -> None:
        self.path = Path(path)
        self._lock = threading.Lock()
        self._executor: ThreadPoolExecutor | None = None
        self._executor_lock = threading.Lock()
        # 💡 計測（件数・合計・最大・遅い件数）
        self._timing = {"read_count": 0, "write_count": 0,
                        "read_seconds": 0.0, "write_seconds": 0.0,
                        "read_max_seconds": 0.0,
                        "write_max_seconds": 0.0, "slow_count": 0}
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            # 💡 取引は自前で制御する（BEGIN IMMEDIATE を使うため）
            self._conn = sqlite3.connect(
                str(self.path), check_same_thread=False,
                timeout=5.0, isolation_level=None)
            # 💡 複数プロセスで同じファイルを使う前提の設定。
            # WAL で読み書きを並行させ、競合時は最大5秒待つ
            self._conn.execute("PRAGMA journal_mode=WAL")
            self._conn.execute("PRAGMA busy_timeout=5000")
            self._write(self._create_tables)
        except SabaError:
            raise
        except (OSError, sqlite3.Error) as exc:
            raise SabaError(
                f"store の保存先 {self.path} を開けませんでした。"
                "書き込める場所を指定してください。") from exc
        # 💡 保存内容を他人に読まれにくくする（WAL側も含める）
        for suffix in ("", "-wal", "-shm"):
            try:
                os.chmod(str(self.path) + suffix, 0o600)
            except OSError:
                pass

    @staticmethod
    def _create_tables(conn: sqlite3.Connection) -> None:
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sabalang_store ("
            "scope TEXT NOT NULL, scope_id TEXT NOT NULL, "
            "field TEXT NOT NULL, value TEXT NOT NULL, "
            "updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, "
            "PRIMARY KEY (scope, scope_id, field))")
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sabalang_history ("
            "id INTEGER PRIMARY KEY AUTOINCREMENT, "
            "name TEXT NOT NULL, guild_id TEXT NOT NULL, "
            "member_id TEXT NOT NULL, data TEXT NOT NULL, "
            "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)")
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sabalang_reminders ("
            "id INTEGER PRIMARY KEY AUTOINCREMENT, "
            "name TEXT NOT NULL, due_at REAL NOT NULL, "
            "guild_id TEXT NOT NULL DEFAULT '', "
            "channel_id TEXT NOT NULL DEFAULT '', "
            "member_id TEXT NOT NULL DEFAULT '', "
            "guild_name TEXT NOT NULL DEFAULT '', "
            "channel_name TEXT NOT NULL DEFAULT '', "
            "member_name TEXT NOT NULL DEFAULT '', "
            "payload TEXT NOT NULL DEFAULT '{}', "
            "status TEXT NOT NULL DEFAULT 'pending', "
            "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)")
        # 💡 共有storeの登録済み定義（型と default の食い違い検出用）
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sabalang_shared_schema ("
            "scope TEXT NOT NULL, field TEXT NOT NULL, "
            "type_name TEXT NOT NULL, default_value TEXT NOT NULL, "
            "PRIMARY KEY (scope, field))")
        SqliteStore._ensure_columns(conn)
        # 💡 索引は列追加の後で作る（旧版DBの列不足で失敗させない）
        conn.execute(
            "CREATE INDEX IF NOT EXISTS sabalang_history_lookup "
            "ON sabalang_history (name, guild_id, member_id, id)")
        conn.execute(
            "CREATE INDEX IF NOT EXISTS sabalang_reminders_due "
            "ON sabalang_reminders (status, due_at, id)")

    # 📌 旧版DBへの列追加（後方互換）
    @staticmethod
    def _ensure_columns(conn: sqlite3.Connection) -> None:
        # 💡 CREATE TABLE IF NOT EXISTSだけでは旧版DBに新しい列が
        # 💡 増えず、読み書きが列不足で失敗するため不足分を足す
        # 💡 ALTER TABLEではCURRENT_TIMESTAMPを既定値にできないため
        # 💡 移行で足す時刻列は空文字既定にする（書き込み時は明示する）
        wanted: dict[str, dict[str, str]] = {
            "sabalang_store": {
                "updated_at": "TEXT NOT NULL DEFAULT ''"},
            "sabalang_history": {
                "created_at": "TEXT NOT NULL DEFAULT ''"},
            "sabalang_reminders": {
                "guild_id": "TEXT NOT NULL DEFAULT ''",
                "channel_id": "TEXT NOT NULL DEFAULT ''",
                "member_id": "TEXT NOT NULL DEFAULT ''",
                "guild_name": "TEXT NOT NULL DEFAULT ''",
                "channel_name": "TEXT NOT NULL DEFAULT ''",
                "member_name": "TEXT NOT NULL DEFAULT ''",
                "payload": "TEXT NOT NULL DEFAULT '{}'",
                "status": "TEXT NOT NULL DEFAULT 'pending'",
                "created_at": "TEXT NOT NULL DEFAULT ''"},
        }
        for table, columns in wanted.items():
            existing = {row[1] for row in conn.execute(
                f"PRAGMA table_info({table})")}
            for name, definition in columns.items():
                if name not in existing:
                    conn.execute(
                        f"ALTER TABLE {table} "
                        f"ADD COLUMN {name} {definition}")

    # 📌 計測と専用スレッド実行
    def _record_timing(self, kind: str, started: float) -> None:
        elapsed = time.perf_counter() - started
        timing = self._timing
        timing[f"{kind}_count"] += 1
        timing[f"{kind}_seconds"] += elapsed
        if elapsed > timing[f"{kind}_max_seconds"]:
            timing[f"{kind}_max_seconds"] = elapsed
        if elapsed >= self._SLOW_SECONDS:
            timing["slow_count"] += 1
            # 💡 ログ基盤の読み込みは遅いときだけ（循環回避）
            from .logbook import log_message

            log_message(
                "warn",
                f"store の{kind}に {elapsed * 1000:.0f}ms "
                f"かかりました（{self.path}）。他のBotとの競合か"
                "ディスクの遅延が考えられます。")

    def timing_stats(self) -> dict[str, Any]:
        """読み書きの計測値（件数・合計秒・最大秒・遅い件数）。"""
        return dict(self._timing)

    def _get_executor(self) -> ThreadPoolExecutor:
        with self._executor_lock:
            if self._executor is None:
                from concurrent.futures import ThreadPoolExecutor
                self._executor = ThreadPoolExecutor(
                    max_workers=1,
                    thread_name_prefix="sabalang-store")
            return self._executor

    async def run_async(self, func: Callable[..., Any], *args: Any,
                        **kwargs: Any) -> Any:
        """同期の保存操作を専用スレッドで実行する。

        通常は0.01〜0.5msだが、他プロセスと競合すると
        busy_timeout（5秒）＋再試行まで待つ。イベントループ
        （Discordのheartbeat）で待たないための分離で、
        専用スレッド1本なので実行順序は呼び出し順に保たれる。
        """
        import asyncio
        loop = asyncio.get_running_loop()
        return await loop.run_in_executor(
            self._get_executor(), partial(func, *args, **kwargs))

    # 📌 競合対策（即時取引と再試行）
    @staticmethod
    def _is_locked(exc: sqlite3.OperationalError) -> bool:
        text = str(exc).lower()
        return "locked" in text or "busy" in text

    def _write(self, work: Callable[[sqlite3.Connection], Any]) -> Any:
        started = time.perf_counter()
        try:
            return self._write_inner(work)
        finally:
            self._record_timing("write", started)

    def _write_inner(
            self, work: Callable[[sqlite3.Connection], Any]) -> Any:
        """BEGIN IMMEDIATE の取引で書き込み、競合時は再試行する。

        取引の開始時点で書き込みロックを取るので、読み取りを
        含む書き換え（加減・履歴の間引き等）が他プロセスと
        競合しても値が壊れない。
        """
        delay = 0.02
        for attempt in range(self._RETRY_LIMIT):
            try:
                with self._lock:
                    self._conn.execute("BEGIN IMMEDIATE")
                    try:
                        result = work(self._conn)
                    except BaseException:
                        if self._conn.in_transaction:
                            self._conn.execute("ROLLBACK")
                        raise
                    self._conn.execute("COMMIT")
                    return result
            except sqlite3.OperationalError as exc:
                if not self._is_locked(exc):
                    raise SabaError(
                        "store への書き込みに失敗しました。"
                        f"（{self.path}）") from exc
                if attempt + 1 >= self._RETRY_LIMIT:
                    raise SabaError(
                        "store が他のBotに使われていて書き込め"
                        "ませんでした。少し待ってからもう一度"
                        f"試してください。（{self.path}）") from exc
            except sqlite3.DatabaseError as exc:
                raise SabaError(
                    "store への書き込みに失敗しました。"
                    f"（{self.path}）") from exc
            time.sleep(delay)
            delay = min(delay * 2, 0.5)
        raise AssertionError("到達しません")

    def _read(self, work: Callable[[sqlite3.Connection], Any]) -> Any:
        started = time.perf_counter()
        try:
            return self._read_inner(work)
        finally:
            self._record_timing("read", started)

    def _read_inner(
            self, work: Callable[[sqlite3.Connection], Any]) -> Any:
        """読み取り。競合時は少し待って再試行する。"""
        delay = 0.02
        for attempt in range(self._RETRY_LIMIT):
            try:
                with self._lock:
                    return work(self._conn)
            except sqlite3.OperationalError as exc:
                if not self._is_locked(exc):
                    raise SabaError(
                        "store の読み取りに失敗しました。"
                        f"（{self.path}）") from exc
                if attempt + 1 >= self._RETRY_LIMIT:
                    raise SabaError(
                        "store が他のBotに使われていて読み取れ"
                        "ませんでした。少し待ってからもう一度"
                        f"試してください。（{self.path}）") from exc
            except sqlite3.DatabaseError as exc:
                raise SabaError(
                    "store の読み取りに失敗しました。"
                    f"（{self.path}）") from exc
            time.sleep(delay)
            delay = min(delay * 2, 0.5)
        raise AssertionError("到達しません")

    # 📌 共有storeの定義登録
    def register_shared_schema(
            self, decls: list[ast.StoreDecl],
            filename: str | None = None,
            histories: list[ast.HistoryDecl] | None = None) -> None:
        """共有項目と共有履歴の定義を登録し、食い違いを弾く。

        同じ名前（範囲と項目名）の共有項目は、どのBotから見ても
        同じデータを指す。片方にしか無い項目はそのまま使える。
        共有履歴は同じ名前で同じ履歴を指し、limit の食い違いは
        間引きで他Botの記録を消しかねないため起動時に弾く。
        登録と検査は同じ即時取引で行うので、複数Botが同時に
        起動しても食い違いを見逃さない。
        """
        def work(conn: sqlite3.Connection) -> None:
            for history in histories or []:
                if not history.shared:
                    continue
                row = conn.execute(
                    "SELECT type_name, default_value "
                    "FROM sabalang_shared_schema "
                    "WHERE scope=? AND field=?",
                    ("history", history.name)).fetchone()
                if row is None:
                    conn.execute(
                        "INSERT INTO sabalang_shared_schema "
                        "(scope, field, type_name, default_value) "
                        "VALUES (?, ?, ?, ?)",
                        ("history", history.name, "history",
                         canonical_json_dumps(history.limit)))
                    continue
                try:
                    registered_limit = canonical_json_loads(row[1])
                except (ValueError, TypeError) as exc:
                    raise SabaError(
                        "共有履歴の登録済み定義が壊れています。"
                        f"（{history.name}）",
                        history.line, filename) from exc
                if row[0] != "history" or (
                        registered_limit != history.limit):
                    raise _history_schema_mismatch(
                        history, registered_limit, filename)
            for decl in decls:
                for field_decl in decl.fields:
                    if not decl.is_shared(field_decl):
                        continue
                    row = conn.execute(
                        "SELECT type_name, default_value "
                        "FROM sabalang_shared_schema "
                        "WHERE scope=? AND field=?",
                        (decl.scope, field_decl.name)).fetchone()
                    if row is None:
                        conn.execute(
                            "INSERT INTO sabalang_shared_schema "
                            "(scope, field, type_name, default_value) "
                            "VALUES (?, ?, ?, ?)",
                            (decl.scope, field_decl.name,
                             field_decl.type_name,
                             canonical_json_dumps(field_decl.default)))
                        continue
                    try:
                        registered_default = canonical_json_loads(row[1])
                    except (ValueError, TypeError) as exc:
                        raise SabaError(
                            "共有storeの登録済み定義が壊れています。"
                            f"（{decl.scope}.{field_decl.name}）",
                            field_decl.line, filename) from exc
                    if (row[0] != field_decl.type_name
                            or registered_default
                            != normalize_value(
                                field_decl.default)):
                        raise _schema_mismatch(
                            decl.scope, field_decl, row[0],
                            registered_default, filename)
        self._write(work)

    # 📌 原子的な加減・追記
    def add(self, scope: str, scope_id: str,
            field_decl: ast.StoreField, delta: Any,
            line: int | None = None,
            filename: str | None = None) -> Any:
        """現在値へ delta を足して保存し、新しい値を返す。

        読み取り・計算・書き込みを BEGIN IMMEDIATE の取引内で
        完結させるので、複数Botが同時に加減しても消えない。
        """
        def work(conn: sqlite3.Connection) -> Any:
            row = conn.execute(
                "SELECT value FROM sabalang_store "
                "WHERE scope=? AND scope_id=? AND field=?",
                (scope, scope_id, field_decl.name)).fetchone()
            if row is None:
                current = field_decl.default
            else:
                try:
                    current = canonical_json_loads(row[0])
                except (ValueError, TypeError) as exc:
                    raise SabaError(
                        "store の保存内容が壊れています。"
                        f"（{scope}.{field_decl.name}）",
                        line, filename) from exc
            current = validate_store_value(
                field_decl, current, line, filename)
            value = validate_store_value(
                field_decl, normalize_number(current + delta),
                line, filename)
            conn.execute(
                "INSERT INTO sabalang_store "
                "(scope, scope_id, field, value) VALUES (?, ?, ?, ?) "
                "ON CONFLICT(scope, scope_id, field) "
                "DO UPDATE SET value=excluded.value, "
                "updated_at=CURRENT_TIMESTAMP",
                (scope, scope_id, field_decl.name,
                 canonical_json_dumps(value)))
            return value
        return self._write(work)

    def get(self, scope: str, scope_id: str, field_name: str) -> Any:
        row = self._read(lambda conn: conn.execute(
            "SELECT value FROM sabalang_store "
            "WHERE scope=? AND scope_id=? AND field=?",
            (scope, scope_id, field_name)).fetchone())
        if row is None:
            return None
        try:
            return canonical_json_loads(row[0])
        except (ValueError, TypeError) as exc:
            raise SabaError(
                "store の保存内容が壊れています。"
                f"（{scope}.{field_name}）") from exc

    def has(self, scope: str, scope_id: str, field_name: str) -> bool:
        row = self._read(lambda conn: conn.execute(
            "SELECT 1 FROM sabalang_store "
            "WHERE scope=? AND scope_id=? AND field=?",
            (scope, scope_id, field_name)).fetchone())
        return row is not None

    def set(self, scope: str, scope_id: str, field_name: str,
            value: Any) -> None:
        self._write(lambda conn: conn.execute(
            "INSERT INTO sabalang_store (scope, scope_id, field, value) "
            "VALUES (?, ?, ?, ?) "
            "ON CONFLICT(scope, scope_id, field) "
            "DO UPDATE SET value=excluded.value, "
            "updated_at=CURRENT_TIMESTAMP",
            (scope, scope_id, field_name,
             canonical_json_dumps(value))))

    def delete(self, scope: str, scope_id: str, field_name: str) -> None:
        self._write(lambda conn: conn.execute(
            "DELETE FROM sabalang_store "
            "WHERE scope=? AND scope_id=? AND field=?",
            (scope, scope_id, field_name)))

    def entries(self, scope: str,
                field_name: str) -> list[tuple[str, Any]]:
        """保存済みの (範囲ID, 値) を列挙する。"""
        rows = self._read(lambda conn: conn.execute(
            "SELECT scope_id, value FROM sabalang_store "
            "WHERE scope=? AND field=?",
            (scope, field_name)).fetchall())
        result: list[tuple[str, Any]] = []
        for scope_id, raw in rows:
            try:
                result.append((scope_id, canonical_json_loads(raw)))
            except (ValueError, TypeError) as exc:
                raise SabaError(
                    "store の保存内容が壊れています。"
                    f"（{scope}.{field_name}）") from exc
        return result

    # 📌 環境変数の上書き（共有store側）
    def get_env_override(self, name: str) -> dict[str, Any]:
        """上書き状態を返す。無ければ空の状態。値は表示しない。"""
        row = self._read(lambda conn: conn.execute(
            "SELECT value FROM sabalang_store "
            "WHERE scope=? AND scope_id=? AND field=?",
            ("env_override", name, "state")).fetchone())
        if row is None:
            state = normalize_env_override(None)
            assert state is not None
            return state
        try:
            raw = canonical_json_loads(row[0])
        except (ValueError, TypeError) as exc:
            raise _env_override_corrupt(name) from exc
        state = normalize_env_override(raw)
        if state is None:
            raise _env_override_corrupt(name)
        return state

    def mutate_env_override(
            self, name: str,
            change: Callable[[dict[str, Any]], dict[str, Any]],
            ) -> dict[str, Any]:
        """上書き状態を原子的に書き換えて新しい状態を返す。

        読み取り・変更・保存を BEGIN IMMEDIATE の取引内で
        完結させるので、複数Botが同時に足し引きしても
        上書きが消えない。値はエラー文へ含めない。
        """
        def work(conn: sqlite3.Connection) -> dict[str, Any]:
            row = conn.execute(
                "SELECT value FROM sabalang_store "
                "WHERE scope=? AND scope_id=? AND field=?",
                ("env_override", name, "state")).fetchone()
            if row is None:
                state = normalize_env_override(None)
            else:
                try:
                    state = normalize_env_override(
                        canonical_json_loads(row[0]))
                except (ValueError, TypeError) as exc:
                    raise _env_override_corrupt(name) from exc
            if state is None:
                raise _env_override_corrupt(name)
            updated = normalize_env_override(change(state))
            if updated is None:
                raise _env_override_corrupt(name)
            conn.execute(
                "INSERT INTO sabalang_store "
                "(scope, scope_id, field, value) VALUES (?, ?, ?, ?) "
                "ON CONFLICT(scope, scope_id, field) "
                "DO UPDATE SET value=excluded.value, "
                "updated_at=CURRENT_TIMESTAMP",
                ("env_override", name, "state",
                 canonical_json_dumps(updated)))
            return updated
        return self._write(work)

    def append_history(self, name: str, guild_id: str, member_id: str,
                       data: dict[str, Any],
                       limit: int) -> dict[str, Any]:
        created_at = datetime.now(timezone.utc).isoformat()

        def work(conn: sqlite3.Connection) -> int:
            cursor = conn.execute(
                "INSERT INTO sabalang_history "
                "(name, guild_id, member_id, data, created_at) "
                "VALUES (?, ?, ?, ?, ?)",
                (name, guild_id, member_id,
                 canonical_json_dumps(data), created_at))
            record_id = int(cursor.lastrowid or 0)
            # 💡 保持上限を超えた古い分を落とす
            conn.execute(
                "DELETE FROM sabalang_history WHERE name=? "
                "AND guild_id=? AND id NOT IN ("
                "SELECT id FROM sabalang_history WHERE name=? "
                "AND guild_id=? ORDER BY id DESC LIMIT ?)",
                (name, guild_id, name, guild_id, limit))
            return record_id

        record_id = self._write(work)
        return {**data, "id": record_id, "guild_id": guild_id,
                "member_id": member_id, "created_at": created_at}

    def list_history(self, name: str, guild_id: str,
                     member_id: str | None,
                     limit: int) -> list[dict[str, Any]]:
        query = ("SELECT id, guild_id, member_id, data, created_at "
                 "FROM sabalang_history WHERE name=? AND guild_id=?")
        params: list[Any] = [name, guild_id]
        if member_id is not None:
            query += " AND member_id=?"
            params.append(member_id)
        query += " ORDER BY id DESC LIMIT ?"
        params.append(limit)
        rows = self._read(
            lambda conn: conn.execute(query, params).fetchall())
        result: list[dict[str, Any]] = []
        for record_id, saved_guild, saved_member, raw, created_at in rows:
            try:
                data = canonical_json_loads(raw)
            except (ValueError, TypeError) as exc:
                raise SabaError(
                    f"履歴 {name} の保存内容が壊れています。") from exc
            result.append({
                **data, "id": record_id, "guild_id": saved_guild,
                "member_id": saved_member, "created_at": created_at})
        return result

    def count_history(self, name: str, guild_id: str,
                      member_id: str | None) -> int:
        query = ("SELECT COUNT(*) FROM sabalang_history "
                 "WHERE name=? AND guild_id=?")
        params: list[Any] = [name, guild_id]
        if member_id is not None:
            query += " AND member_id=?"
            params.append(member_id)
        row = self._read(
            lambda conn: conn.execute(query, params).fetchone())
        return int(row[0]) if row else 0

    # 📌 リマインダー（遅延実行）
    _REMINDER_COLUMNS = (
        "id, name, due_at, guild_id, channel_id, member_id, "
        "guild_name, channel_name, member_name, payload, status, "
        "created_at")

    @staticmethod
    def _reminder_record(row: Any) -> dict[str, Any]:
        try:
            payload = canonical_json_loads(row[9])
        except (ValueError, TypeError) as exc:
            raise SabaError(
                "リマインダーの保存内容が壊れています。") from exc
        return {
            "id": str(row[0]), "name": row[1],
            "due_at": float(row[2]), "guild_id": row[3],
            "channel_id": row[4], "member_id": row[5],
            "guild_name": row[6], "channel_name": row[7],
            "member_name": row[8],
            "payload": payload if isinstance(payload, dict) else {},
            "status": row[10], "created_at": row[11],
        }

    def schedule_reminder(self, name: str, due_at: float,
                          guild_id: str, channel_id: str,
                          member_id: str, payload: dict[str, Any],
                          guild_name: str = "",
                          channel_name: str = "",
                          member_name: str = "") -> dict[str, Any]:
        created_at = datetime.now(timezone.utc).isoformat()
        reminder_id = self._write(lambda conn: int(conn.execute(
            "INSERT INTO sabalang_reminders (name, due_at, "
            "guild_id, channel_id, member_id, guild_name, "
            "channel_name, member_name, payload, status, "
            "created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, "
            "'pending', ?)",
            (name, float(due_at), guild_id, channel_id,
             member_id, guild_name, channel_name, member_name,
             canonical_json_dumps(payload),
             created_at)).lastrowid or 0))
        return {
            "id": str(reminder_id), "name": name,
            "due_at": float(due_at), "guild_id": guild_id,
            "channel_id": channel_id, "member_id": member_id,
            "guild_name": guild_name, "channel_name": channel_name,
            "member_name": member_name, "payload": dict(payload),
            "status": "pending", "created_at": created_at,
        }

    def list_reminders(self, guild_id: str | None = None,
                       member_id: str | None = None,
                       limit: int = 100) -> list[dict[str, Any]]:
        query = (f"SELECT {self._REMINDER_COLUMNS} "
                 "FROM sabalang_reminders WHERE status='pending'")
        params: list[Any] = []
        if guild_id is not None:
            query += " AND guild_id=?"
            params.append(guild_id)
        if member_id is not None:
            query += " AND member_id=?"
            params.append(member_id)
        query += " ORDER BY due_at, id LIMIT ?"
        params.append(limit)
        rows = self._read(
            lambda conn: conn.execute(query, params).fetchall())
        return [self._reminder_record(row) for row in rows]

    def count_reminders(self, guild_id: str | None = None,
                        member_id: str | None = None) -> int:
        query = ("SELECT COUNT(*) FROM sabalang_reminders "
                 "WHERE status='pending'")
        params: list[Any] = []
        if guild_id is not None:
            query += " AND guild_id=?"
            params.append(guild_id)
        if member_id is not None:
            query += " AND member_id=?"
            params.append(member_id)
        row = self._read(
            lambda conn: conn.execute(query, params).fetchone())
        return int(row[0]) if row else 0

    def cancel_reminder(self, reminder_id: str,
                        guild_id: str | None = None,
                        member_id: str | None = None) -> bool:
        query = ("UPDATE sabalang_reminders SET status='cancelled' "
                 "WHERE id=? AND status='pending'")
        params: list[Any] = [str(reminder_id)]
        if guild_id is not None:
            query += " AND guild_id=?"
            params.append(guild_id)
        if member_id is not None:
            query += " AND member_id=?"
            params.append(member_id)
        cursor = self._write(
            lambda conn: conn.execute(query, params))
        return bool(cursor.rowcount)

    def claim_due_reminders(self, now: float,
                            limit: int = 100) -> list[dict[str, Any]]:
        """期限を過ぎた分を実行済みにして返す（二重実行を防ぐ）。

        複数プロセス（シャード分割）で同じDBを共有しても、
        status の更新に成功したプロセスだけが実行する。
        """
        def work(conn: sqlite3.Connection) -> list[dict[str, Any]]:
            claimed: list[dict[str, Any]] = []
            rows = conn.execute(
                f"SELECT {self._REMINDER_COLUMNS} "
                "FROM sabalang_reminders WHERE status='pending' "
                "AND due_at<=? ORDER BY due_at, id LIMIT ?",
                (now, limit)).fetchall()
            for row in rows:
                cursor = conn.execute(
                    "UPDATE sabalang_reminders SET status='done' "
                    "WHERE id=? AND status='pending'", (row[0],))
                if cursor.rowcount:
                    record = self._reminder_record(row)
                    record["status"] = "done"
                    claimed.append(record)
            conn.execute(
                "DELETE FROM sabalang_reminders "
                "WHERE status!='pending' AND due_at<?",
                (now - 7 * 86400,))
            return claimed

        return self._write(work)

    def drop_overdue_reminders(self, now: float) -> int:
        """期限を過ぎた分を実行せずに落とす（再起動時 skip 用）。"""
        cursor = self._write(lambda conn: conn.execute(
            "UPDATE sabalang_reminders SET status='skipped' "
            "WHERE status='pending' AND due_at<=?", (now,)))
        return int(cursor.rowcount or 0)

    def close(self) -> None:
        with self._executor_lock:
            executor, self._executor = self._executor, None
        if executor is not None:
            executor.shutdown(wait=True)
        with self._lock:
            self._conn.close()


# 📌 範囲ビュー
class StoreScopeView:
    """guild_store / member_store / global_store の実体。"""
    __slots__ = ('_backend', '_shared_backend', '_decl', '_scope_id', '_unavailable', '_fields')

    def __init__(self, backend: Any, decl: ast.StoreDecl, scope_id: str,
                 unavailable: str = "",
                 shared_backend: Any = None) -> None:
        self._backend = backend
        self._shared_backend = shared_backend
        self._decl = decl
        self._scope_id = scope_id
        self._unavailable = unavailable
        self._fields = {f.name: f for f in decl.fields}

    @property
    def scope(self) -> str:
        return self._decl.scope

    @property
    def scope_id(self) -> str:
        return self._scope_id

    def field_decl(self, name: str) -> ast.StoreField | None:
        return self._fields.get(name)

    def _require_available(self, line: int | None = None,
                           filename: str | None = None) -> None:
        if self._unavailable:
            raise SabaError(self._unavailable, line, filename)

    def _backend_for(self, field_decl: ast.StoreField,
                     line: int | None = None,
                     filename: str | None = None) -> Any:
        """項目の保存先。shared の項目だけ共有側へ振り分ける。"""
        if not self._decl.is_shared(field_decl):
            return self._backend
        if self._shared_backend is None:
            raise SabaError(
                f"共有store {self._decl.scope}.{field_decl.name} の"
                "保存先が指定されていません。--shared-store か"
                f"環境変数 {SHARED_STORE_ENV} で、共有するBot全員に"
                "同じSQLiteファイルを指定してください。",
                line, filename)
        return self._shared_backend

    def _require_field(self, name: str, line: int | None,
                       filename: str | None) -> ast.StoreField:
        self._require_available(line, filename)
        field_decl = self._fields.get(name)
        if field_decl is None:
            raise SabaError(
                f"{self._decl.scope}_store に項目 {name} がありません。",
                line, filename)
        return field_decl

    def get_field(self, name: str, line: int | None = None,
                  filename: str | None = None) -> Any:
        field_decl = self._require_field(name, line, filename)
        backend = self._backend_for(field_decl, line, filename)
        if backend.has(self._decl.scope, self._scope_id, name):
            value = backend.get(
                self._decl.scope, self._scope_id, name)
            return normalize_value(validate_store_value(
                field_decl, value, line, filename))
        return normalize_value(
            copy_store_value(field_decl.default))

    def set_field(self, name: str, value: Any, line: int | None = None,
                  filename: str | None = None) -> Any:
        field_decl = self._require_field(name, line, filename)
        value = validate_store_value(field_decl, value, line, filename)
        backend = self._backend_for(field_decl, line, filename)
        backend.set(self._decl.scope, self._scope_id, name, value)
        return value

    def add_field(self, name: str, delta: Any, line: int | None = None,
                  filename: str | None = None) -> Any:
        """+= / -= を原子的に行い、新しい値を返す。"""
        field_decl = self._require_field(name, line, filename)
        backend = self._backend_for(field_decl, line, filename)
        return backend.add(self._decl.scope, self._scope_id,
                           field_decl, delta, line, filename)

    def reset_field(self, name: str, line: int | None = None,
                    filename: str | None = None) -> Any:
        field_decl = self._require_field(name, line, filename)
        backend = self._backend_for(field_decl, line, filename)
        backend.delete(self._decl.scope, self._scope_id, name)
        return normalize_value(
            copy_store_value(field_decl.default))

    # 📌 非同期版（SQLiteは専用スレッドで実行する）
    async def _run_async(self, name: str, func: Callable[..., Any],
                         *args: Any) -> Any:
        field_decl = self._require_field(name, None, None)
        backend = self._backend_for(field_decl, None, None)
        run_async = getattr(backend, "run_async", None)
        if run_async is None:
            return func(*args)
        return await run_async(func, *args)

    async def get_field_async(self, name: str,
                              line: int | None = None,
                              filename: str | None = None) -> Any:
        return await self._run_async(
            name, self.get_field, name, line, filename)

    async def set_field_async(self, name: str, value: Any,
                              line: int | None = None,
                              filename: str | None = None) -> Any:
        return await self._run_async(
            name, self.set_field, name, value, line, filename)

    async def add_field_async(self, name: str, delta: Any,
                              line: int | None = None,
                              filename: str | None = None) -> Any:
        return await self._run_async(
            name, self.add_field, name, delta, line, filename)

    async def reset_field_async(self, name: str,
                                line: int | None = None,
                                filename: str | None = None) -> Any:
        return await self._run_async(
            name, self.reset_field, name, line, filename)

    def __getattr__(self, name: str) -> Any:
        # 💡 宣言された項目だけを属性として読める
        fields = self.__dict__.get("_fields", {})
        if name in fields:
            return self.get_field(name)
        raise AttributeError(name)
