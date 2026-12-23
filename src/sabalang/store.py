# 📌 保存領域
"""store の保存先（メモリ / SQLite）と範囲ビュー。"""

import json
import math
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
