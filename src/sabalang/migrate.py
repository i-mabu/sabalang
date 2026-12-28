# 📌 store への移行支援
"""既存 SQLite / JSON / CSV から store へ取り込む。

入力形式:
- JSON: {"member": {"<範囲ID>": {"points": 10}}} の形か、
  [{"scope": "member", "scope_id": "...", "field": "points",
    "value": 10}] の形
- CSV: scope,scope_id,field,value の列。または
  --scope / --field / --id-column / --value-column で
  既存表の列を指定する
- SQLite: sabalang_store 表があればそのまま、無ければ
  --table / --scope / --field / --id-column / --value-column で
  既存表を指定する（読み取り専用で開く）

値は bot の store 宣言で型検査し、shared の項目は共有storeへ
入れる。既存の値は既定では上書きせず、--overwrite のときだけ
上書きする。値そのものは表示しない。
"""

import csv
import json
import sqlite3
from dataclasses import dataclass, field as dc_field
from pathlib import Path
from typing import Any

from . import ast_nodes as ast
from .errors import SabaError
from .store import validate_store_value

# 📌 上限
MAX_IMPORT_ROWS = 100000


@dataclass(slots=True)
class ImportReport:
    """取り込み結果の件数（値は含めない）。"""

    total: int = 0
    imported: int = 0
    skipped_existing: int = 0
    dry_run: bool = False
    fields: dict[str, int] = dc_field(default_factory=dict)


def _convert_value(field_decl: ast.StoreField, value: Any) -> Any:
    """CSV / 既存表の文字列値を宣言の型へ寄せる。"""
    if isinstance(value, str):
        text = value.strip()
        if field_decl.type_name == "number":
            try:
                number = float(text)
            except ValueError:
                return value
            return int(number) if number.is_integer() else number
        if field_decl.type_name == "boolean":
            if text.lower() in {"true", "1", "yes"}:
                return True
            if text.lower() in {"false", "0", "no"}:
                return False
            return value
        if field_decl.type_name == "dict":
            try:
                parsed = json.loads(text)
            except ValueError:
                return value
            return parsed
        return value
    return value


def _rows_from_json(path: Path) -> list[tuple[str, str, str, Any]]:
    try:
        data = json.loads(path.read_text(encoding="utf-8-sig"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise SabaError(
            f"移行元 {path} を JSON として読めませんでした。"
            ) from exc
    rows: list[tuple[str, str, str, Any]] = []
    if isinstance(data, list):
        for item in data:
            if not isinstance(item, dict):
                raise SabaError(
                    "JSON の移行元は、scope / scope_id / field / "
                    "value を持つレコードのリストか、"
                    '{"member": {"ID": {"points": 10}}} の形に'
                    "してください。")
            rows.append((str(item.get("scope", "")),
                         str(item.get("scope_id", "")),
                         str(item.get("field", "")),
                         item.get("value")))
        return rows
    if isinstance(data, dict):
        for scope, by_id in data.items():
            if not isinstance(by_id, dict):
                raise SabaError(
                    "JSON の移行元は、scope / scope_id / field / "
                    "value を持つレコードのリストか、"
                    '{"member": {"ID": {"points": 10}}} の形に'
                    "してください。")
            for scope_id, fields in by_id.items():
                if not isinstance(fields, dict):
                    raise SabaError(
                        "JSON の移行元の項目部分は辞書に"
                        "してください。")
                for field_name, value in fields.items():
                    rows.append((str(scope), str(scope_id),
                                 str(field_name), value))
        return rows
    raise SabaError("JSON の移行元の形が正しくありません。")


def _rows_from_csv(
        path: Path, *, scope: str, field_name: str,
        id_column: str, value_column: str,
) -> list[tuple[str, str, str, Any]]:
    try:
        text = path.read_text(encoding="utf-8-sig")
    except (OSError, UnicodeDecodeError) as exc:
        raise SabaError(
            f"移行元 {path} を読めませんでした。") from exc
    reader = csv.DictReader(text.splitlines())
    if not reader.fieldnames:
        raise SabaError("CSV の移行元にヘッダー行がありません。")
    rows: list[tuple[str, str, str, Any]] = []
    if scope and field_name:
        id_col = id_column or "id"
        value_col = value_column or field_name
        for column in (id_col, value_col):
            if column not in reader.fieldnames:
                raise SabaError(
                    f"CSV に列 {column} がありません。"
                    f"ある列: {', '.join(reader.fieldnames)}")
        for record in reader:
            rows.append((scope, str(record.get(id_col, "") or ""),
                         field_name, record.get(value_col)))
        return rows
    for column in ("scope", "scope_id", "field", "value"):
        if column not in reader.fieldnames:
            raise SabaError(
                "CSV の移行元には scope,scope_id,field,value の列が"
                "必要です。既存表の形なら --scope と --field と "
                "--id-column / --value-column で指定してください。")
    for record in reader:
        rows.append((str(record.get("scope", "") or ""),
                     str(record.get("scope_id", "") or ""),
                     str(record.get("field", "") or ""),
                     record.get("value")))
    return rows


def _rows_from_sqlite(
        path: Path, *, table: str, scope: str, field_name: str,
        id_column: str, value_column: str,
) -> list[tuple[str, str, str, Any]]:
    if not path.is_file():
        raise SabaError(f"移行元 {path} がありません。")
    # 💡 実DBを壊さないよう読み取り専用で開く
    uri = f"file:{path.resolve()}?mode=ro"
    try:
        conn = sqlite3.connect(uri, uri=True)
    except sqlite3.Error as exc:
        raise SabaError(
            f"移行元 {path} を SQLite として開けませんでした。"
            ) from exc
    try:
        tables = {row[0] for row in conn.execute(
            "SELECT name FROM sqlite_master WHERE type='table'")}
        if not table and "sabalang_store" in tables:
            found = conn.execute(
                "SELECT scope, scope_id, field, value "
                "FROM sabalang_store").fetchall()
            rows = []
            for scope_name, scope_id, name, raw in found:
                try:
                    value = json.loads(raw)
                except (ValueError, TypeError):
                    value = raw
                rows.append((str(scope_name), str(scope_id),
                             str(name), value))
            return rows
        if not table or not scope or not field_name:
            raise SabaError(
                "sabalang_store 表が無い SQLite では、--table と "
                "--scope と --field（必要なら --id-column / "
                "--value-column）の指定が必要です。")
        if table not in tables:
            raise SabaError(
                f"移行元に表 {table} がありません。"
                f"ある表: {', '.join(sorted(tables))}")
        columns = [row[1] for row in conn.execute(
            f"PRAGMA table_info({table})")]
        id_col = id_column or "id"
        value_col = value_column or field_name
        for column in (id_col, value_col):
            if column not in columns:
                raise SabaError(
                    f"表 {table} に列 {column} がありません。"
                    f"ある列: {', '.join(columns)}")
        found = conn.execute(
            f'SELECT "{id_col}", "{value_col}" FROM "{table}"'
        ).fetchall()
        return [(scope, str(scope_id), field_name, value)
                for scope_id, value in found]
    except sqlite3.Error as exc:
        raise SabaError(
            f"移行元 {path} の読み取りに失敗しました。") from exc
    finally:
        conn.close()


def load_import_rows(
        path_text: str, *, table: str = "", scope: str = "",
        field_name: str = "", id_column: str = "",
        value_column: str = "",
) -> list[tuple[str, str, str, Any]]:
    """移行元から (scope, scope_id, field, value) の並びを読む。"""
    path = Path(path_text)
    if not path.is_file():
        raise SabaError(f"移行元 {path} がありません。")
    suffix = path.suffix.lower()
    if suffix == ".json":
        rows = _rows_from_json(path)
    elif suffix == ".csv":
        rows = _rows_from_csv(
            path, scope=scope, field_name=field_name,
            id_column=id_column, value_column=value_column)
    elif suffix in {".db", ".sqlite", ".sqlite3"}:
        rows = _rows_from_sqlite(
            path, table=table, scope=scope, field_name=field_name,
            id_column=id_column, value_column=value_column)
    else:
        raise SabaError(
            "移行元は .json / .csv / .db / .sqlite / .sqlite3 の"
            "どれかにしてください。")
    if len(rows) > MAX_IMPORT_ROWS:
        raise SabaError(
            f"移行元は{MAX_IMPORT_ROWS}件までです。")
    return rows


def import_rows(
        program: ast.Program,
        rows: list[tuple[str, str, str, Any]],
        store: Any, shared_store: Any = None, *,
        overwrite: bool = False, dry_run: bool = False,
) -> ImportReport:
    """行を store 宣言で検査して取り込む。"""
    decls = {decl.scope: decl for decl in program.stores}
    report = ImportReport(total=len(rows), dry_run=dry_run)
    # 💡 先に全部検査してから書く（途中まで入る形にしない）
    prepared: list[tuple[Any, str, str, str, Any]] = []
    for index, (scope, scope_id, field_name, value) in enumerate(
            rows, start=1):
        decl = decls.get(scope)
        if decl is None:
            raise SabaError(
                f"移行元の{index}件目: store {scope} の宣言が"
                "ありません。bot の store 宣言と合わせてください。")
        field_decl = next(
            (f for f in decl.fields if f.name == field_name), None)
        if field_decl is None:
            raise SabaError(
                f"移行元の{index}件目: {scope}_store に項目 "
                f"{field_name} がありません。使えるのは "
                + "、".join(f.name for f in decl.fields) + " です。")
        if scope != "global" and not str(scope_id).strip():
            raise SabaError(
                f"移行元の{index}件目: scope_id が空です。")
        converted = _convert_value(field_decl, value)
        try:
            checked = validate_store_value(field_decl, converted)
        except SabaError as exc:
            raise SabaError(
                f"移行元の{index}件目: {exc.message}") from exc
        backend = store
        if decl.is_shared(field_decl):
            if shared_store is None:
                raise SabaError(
                    f"{scope}.{field_name} は shared の項目です。"
                    "--shared-store で共有storeの保存先を"
                    "指定してください。")
            backend = shared_store
        prepared.append((backend, scope, str(scope_id),
                         field_name, checked))
        key = f"{scope}.{field_name}"
        report.fields[key] = report.fields.get(key, 0) + 1
    for backend, scope, scope_id, field_name, value in prepared:
        if not overwrite and backend.has(scope, scope_id, field_name):
            report.skipped_existing += 1
            continue
        if not dry_run:
            backend.set(scope, scope_id, field_name, value)
        report.imported += 1
    return report
