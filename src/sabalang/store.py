# 📌 保存領域
"""store の保存先（メモリ / SQLite）と範囲ビュー。"""

import json
import math
from datetime import datetime, timezone
import os
import sqlite3
import threading
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError

# 📌 上限
MAX_STRING_LENGTH = 4000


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
    }.get(type_name, False)
    if not ok:
        names = {"string": "文字列", "number": "数値", "boolean": "真偽値"}
        raise SabaError(
            f"store の項目 {field_decl.name} は"
            f"{names.get(type_name, type_name)}にしてください。",
            line, filename)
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
        self._lock = threading.Lock()

    def get(self, scope: str, scope_id: str, field_name: str) -> Any:
        with self._lock:
            return self._data.get((scope, scope_id, field_name))

    def has(self, scope: str, scope_id: str, field_name: str) -> bool:
        with self._lock:
            return (scope, scope_id, field_name) in self._data

    def set(self, scope: str, scope_id: str, field_name: str,
            value: Any) -> None:
        with self._lock:
            self._data[(scope, scope_id, field_name)] = value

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

    def close(self) -> None:
        pass


# 📌 SQLite保存（実接続用）
class SqliteStore:
    """SQLite ファイルへ永続化する保存先。"""

    def __init__(self, path: str | Path) -> None:
        self.path = Path(path)
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            self._conn = sqlite3.connect(
                str(self.path), check_same_thread=False)
        except (OSError, sqlite3.Error) as exc:
            raise SabaError(
                f"store の保存先 {self.path} を開けませんでした。"
                "書き込める場所を指定してください。") from exc
        self._lock = threading.Lock()
        with self._lock:
            self._conn.execute("PRAGMA journal_mode=WAL")
            self._conn.execute(
                "CREATE TABLE IF NOT EXISTS sabalang_store ("
                "scope TEXT NOT NULL, scope_id TEXT NOT NULL, "
                "field TEXT NOT NULL, value TEXT NOT NULL, "
                "updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, "
                "PRIMARY KEY (scope, scope_id, field))")
            self._conn.execute(
                "CREATE TABLE IF NOT EXISTS sabalang_history ("
                "id INTEGER PRIMARY KEY AUTOINCREMENT, "
                "name TEXT NOT NULL, guild_id TEXT NOT NULL, "
                "member_id TEXT NOT NULL, data TEXT NOT NULL, "
                "created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)")
            self._conn.execute(
                "CREATE INDEX IF NOT EXISTS sabalang_history_lookup "
                "ON sabalang_history (name, guild_id, member_id, id)")
            self._conn.commit()
        # 💡 保存内容を他人に読まれにくくする
        try:
            os.chmod(self.path, 0o600)
        except OSError:
            pass

    def get(self, scope: str, scope_id: str, field_name: str) -> Any:
        with self._lock:
            row = self._conn.execute(
                "SELECT value FROM sabalang_store "
                "WHERE scope=? AND scope_id=? AND field=?",
                (scope, scope_id, field_name)).fetchone()
        if row is None:
            return None
        try:
            return json.loads(row[0])
        except (ValueError, TypeError) as exc:
            raise SabaError(
                "store の保存内容が壊れています。"
                f"（{scope}.{field_name}）") from exc

    def has(self, scope: str, scope_id: str, field_name: str) -> bool:
        with self._lock:
            row = self._conn.execute(
                "SELECT 1 FROM sabalang_store "
                "WHERE scope=? AND scope_id=? AND field=?",
                (scope, scope_id, field_name)).fetchone()
        return row is not None

    def set(self, scope: str, scope_id: str, field_name: str,
            value: Any) -> None:
        with self._lock:
            self._conn.execute(
                "INSERT INTO sabalang_store (scope, scope_id, field, value) "
                "VALUES (?, ?, ?, ?) "
                "ON CONFLICT(scope, scope_id, field) "
                "DO UPDATE SET value=excluded.value, "
                "updated_at=CURRENT_TIMESTAMP",
                (scope, scope_id, field_name,
                 json.dumps(value, ensure_ascii=False)))
            self._conn.commit()

    def delete(self, scope: str, scope_id: str, field_name: str) -> None:
        with self._lock:
            self._conn.execute(
                "DELETE FROM sabalang_store "
                "WHERE scope=? AND scope_id=? AND field=?",
                (scope, scope_id, field_name))
            self._conn.commit()

    def entries(self, scope: str,
                field_name: str) -> list[tuple[str, Any]]:
        """保存済みの (範囲ID, 値) を列挙する。"""
        with self._lock:
            rows = self._conn.execute(
                "SELECT scope_id, value FROM sabalang_store "
                "WHERE scope=? AND field=?",
                (scope, field_name)).fetchall()
        result: list[tuple[str, Any]] = []
        for scope_id, raw in rows:
            try:
                result.append((scope_id, json.loads(raw)))
            except (ValueError, TypeError) as exc:
                raise SabaError(
                    "store の保存内容が壊れています。"
                    f"（{scope}.{field_name}）") from exc
        return result

    def append_history(self, name: str, guild_id: str, member_id: str,
                       data: dict[str, Any],
                       limit: int) -> dict[str, Any]:
        created_at = datetime.now(timezone.utc).isoformat()
        with self._lock:
            cursor = self._conn.execute(
                "INSERT INTO sabalang_history "
                "(name, guild_id, member_id, data, created_at) "
                "VALUES (?, ?, ?, ?, ?)",
                (name, guild_id, member_id,
                 json.dumps(data, ensure_ascii=False), created_at))
            record_id = int(cursor.lastrowid or 0)
            # 💡 保持上限を超えた古い分を落とす
            self._conn.execute(
                "DELETE FROM sabalang_history WHERE name=? "
                "AND guild_id=? AND id NOT IN ("
                "SELECT id FROM sabalang_history WHERE name=? "
                "AND guild_id=? ORDER BY id DESC LIMIT ?)",
                (name, guild_id, name, guild_id, limit))
            self._conn.commit()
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
        with self._lock:
            rows = self._conn.execute(query, params).fetchall()
        result: list[dict[str, Any]] = []
        for record_id, saved_guild, saved_member, raw, created_at in rows:
            try:
                data = json.loads(raw)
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
        with self._lock:
            row = self._conn.execute(query, params).fetchone()
        return int(row[0]) if row else 0

    def close(self) -> None:
        with self._lock:
            self._conn.close()


# 📌 範囲ビュー
class StoreScopeView:
    """guild_store / member_store / global_store の実体。"""

    def __init__(self, backend: Any, decl: ast.StoreDecl, scope_id: str,
                 unavailable: str = "") -> None:
        self._backend = backend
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

    def get_field(self, name: str, line: int | None = None,
                  filename: str | None = None) -> Any:
        self._require_available(line, filename)
        field_decl = self._fields.get(name)
        if field_decl is None:
            raise SabaError(
                f"{self._decl.scope}_store に項目 {name} がありません。",
                line, filename)
        if self._backend.has(self._decl.scope, self._scope_id, name):
            value = self._backend.get(
                self._decl.scope, self._scope_id, name)
            return validate_store_value(field_decl, value, line, filename)
        return field_decl.default

    def set_field(self, name: str, value: Any, line: int | None = None,
                  filename: str | None = None) -> Any:
        self._require_available(line, filename)
        field_decl = self._fields.get(name)
        if field_decl is None:
            raise SabaError(
                f"{self._decl.scope}_store に項目 {name} がありません。",
                line, filename)
        value = validate_store_value(field_decl, value, line, filename)
        self._backend.set(self._decl.scope, self._scope_id, name, value)
        return value

    def reset_field(self, name: str, line: int | None = None,
                    filename: str | None = None) -> Any:
        self._require_available(line, filename)
        field_decl = self._fields.get(name)
        if field_decl is None:
            raise SabaError(
                f"{self._decl.scope}_store に項目 {name} がありません。",
                line, filename)
        self._backend.delete(self._decl.scope, self._scope_id, name)
        return field_decl.default

    def __getattr__(self, name: str) -> Any:
        # 💡 宣言された項目だけを属性として読める
        fields = self.__dict__.get("_fields", {})
        if name in fields:
            return self.get_field(name)
        raise AttributeError(name)
