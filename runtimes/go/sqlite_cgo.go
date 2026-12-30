//go:build cgo && linux

// 📌 SQLite接続（システムlibsqlite3をcgoで使う・追加依存なし）
package main

/*
#cgo LDFLAGS: -ldl
#include <stdlib.h>
#include <string.h>
#include <dlfcn.h>
typedef struct sqlite3 sqlite3;
typedef struct sqlite3_stmt sqlite3_stmt;
// 💡 libsqlite3.so.0はdlopenで読み、リンク時の開発パッケージを不要にする。
// 💡 -l:libsqlite3.so.0形式は新しいGoのcgoフラグ許可リストで弾かれるため使わない
static void *saba_sqlite_handle;
static int (*p_sqlite3_open)(const char *, sqlite3 **);
static int (*p_sqlite3_open_v2)(const char *, sqlite3 **, int,
	const char *);
static int (*p_sqlite3_column_count)(sqlite3_stmt *);
static int (*p_sqlite3_column_type)(sqlite3_stmt *, int);
static long long (*p_sqlite3_column_int64)(sqlite3_stmt *, int);
static double (*p_sqlite3_column_double)(sqlite3_stmt *, int);
static const void *(*p_sqlite3_column_blob)(sqlite3_stmt *, int);
static int (*p_sqlite3_column_bytes)(sqlite3_stmt *, int);
static int (*p_sqlite3_close)(sqlite3 *);
static int (*p_sqlite3_exec)(sqlite3 *, const char *,
	int (*)(void*,int,char**,char**), void *, char **);
static void (*p_sqlite3_free)(void *);
static int (*p_sqlite3_prepare_v2)(sqlite3 *, const char *, int,
	sqlite3_stmt **, const char **);
static int (*p_sqlite3_step)(sqlite3_stmt *);
static int (*p_sqlite3_finalize)(sqlite3_stmt *);
static int (*p_sqlite3_bind_text)(sqlite3_stmt *, int,
	const char *, int, void (*)(void*));
static const unsigned char *(*p_sqlite3_column_text)(
	sqlite3_stmt *, int);
static const char *(*p_sqlite3_errmsg)(sqlite3 *);
static int (*p_sqlite3_reset)(sqlite3_stmt *);
static int (*p_sqlite3_clear_bindings)(sqlite3_stmt *);
// 💡 必要な記号をすべて解決できた場合だけ1を返す
static int saba_sqlite_load(void) {
	if (saba_sqlite_handle) return 1;
	void *handle = dlopen("libsqlite3.so.0", RTLD_NOW);
	if (!handle) return 0;
	p_sqlite3_open = dlsym(handle, "sqlite3_open");
	p_sqlite3_open_v2 = dlsym(handle, "sqlite3_open_v2");
	p_sqlite3_column_count = dlsym(handle, "sqlite3_column_count");
	p_sqlite3_column_type = dlsym(handle, "sqlite3_column_type");
	p_sqlite3_column_int64 = dlsym(handle, "sqlite3_column_int64");
	p_sqlite3_column_double = dlsym(handle, "sqlite3_column_double");
	p_sqlite3_column_blob = dlsym(handle, "sqlite3_column_blob");
	p_sqlite3_column_bytes = dlsym(handle, "sqlite3_column_bytes");
	p_sqlite3_close = dlsym(handle, "sqlite3_close");
	p_sqlite3_exec = dlsym(handle, "sqlite3_exec");
	p_sqlite3_free = dlsym(handle, "sqlite3_free");
	p_sqlite3_prepare_v2 = dlsym(handle, "sqlite3_prepare_v2");
	p_sqlite3_step = dlsym(handle, "sqlite3_step");
	p_sqlite3_finalize = dlsym(handle, "sqlite3_finalize");
	p_sqlite3_bind_text = dlsym(handle, "sqlite3_bind_text");
	p_sqlite3_column_text = dlsym(handle, "sqlite3_column_text");
	p_sqlite3_errmsg = dlsym(handle, "sqlite3_errmsg");
	p_sqlite3_reset = dlsym(handle, "sqlite3_reset");
	p_sqlite3_clear_bindings =
		dlsym(handle, "sqlite3_clear_bindings");
	if (!p_sqlite3_open || !p_sqlite3_open_v2 ||
		!p_sqlite3_column_count || !p_sqlite3_column_type ||
		!p_sqlite3_column_int64 || !p_sqlite3_column_double ||
		!p_sqlite3_column_blob || !p_sqlite3_column_bytes ||
		!p_sqlite3_close || !p_sqlite3_exec ||
		!p_sqlite3_free || !p_sqlite3_prepare_v2 ||
		!p_sqlite3_step || !p_sqlite3_finalize ||
		!p_sqlite3_bind_text || !p_sqlite3_column_text ||
		!p_sqlite3_errmsg || !p_sqlite3_reset ||
		!p_sqlite3_clear_bindings) {
		dlclose(handle);
		return 0;
	}
	saba_sqlite_handle = handle;
	return 1;
}
static int sqlite3_open(const char *filename, sqlite3 **db) {
	if (!saba_sqlite_load()) return 1;
	return p_sqlite3_open(filename, db);
}
static int sqlite3_open_v2(const char *filename, sqlite3 **db,
	int flags, const char *vfs) {
	if (!saba_sqlite_load()) return 1;
	return p_sqlite3_open_v2(filename, db, flags, vfs);
}
static int sqlite3_column_count(sqlite3_stmt *stmt) {
	return p_sqlite3_column_count(stmt);
}
static int sqlite3_column_type(sqlite3_stmt *stmt, int col) {
	return p_sqlite3_column_type(stmt, col);
}
static long long sqlite3_column_int64(sqlite3_stmt *stmt, int col) {
	return p_sqlite3_column_int64(stmt, col);
}
static double sqlite3_column_double(sqlite3_stmt *stmt, int col) {
	return p_sqlite3_column_double(stmt, col);
}
static const void *sqlite3_column_blob(sqlite3_stmt *stmt, int col) {
	return p_sqlite3_column_blob(stmt, col);
}
static int sqlite3_column_bytes(sqlite3_stmt *stmt, int col) {
	return p_sqlite3_column_bytes(stmt, col);
}
static int sqlite3_close(sqlite3 *db) {
	return p_sqlite3_close(db);
}
static int sqlite3_exec(sqlite3 *db, const char *sql,
	int (*callback)(void*,int,char**,char**), void *arg,
	char **errmsg) {
	return p_sqlite3_exec(db, sql, callback, arg, errmsg);
}
static void sqlite3_free(void *p) { p_sqlite3_free(p); }
static int sqlite3_prepare_v2(sqlite3 *db, const char *sql,
	int nbyte, sqlite3_stmt **stmt, const char **tail) {
	return p_sqlite3_prepare_v2(db, sql, nbyte, stmt, tail);
}
static int sqlite3_step(sqlite3_stmt *stmt) {
	return p_sqlite3_step(stmt);
}
static int sqlite3_finalize(sqlite3_stmt *stmt) {
	return p_sqlite3_finalize(stmt);
}
static const unsigned char *sqlite3_column_text(
	sqlite3_stmt *stmt, int col) {
	return p_sqlite3_column_text(stmt, col);
}
static const char *sqlite3_errmsg(sqlite3 *db) {
	if (!db || !p_sqlite3_errmsg) return "libsqlite3がありません";
	return p_sqlite3_errmsg(db);
}
static int sqlite3_reset(sqlite3_stmt *stmt) {
	return p_sqlite3_reset(stmt);
}
static int sqlite3_clear_bindings(sqlite3_stmt *stmt) {
	return p_sqlite3_clear_bindings(stmt);
}
static int bind_text_transient(sqlite3_stmt *stmt, int idx,
	const char *text, int n) {
	return p_sqlite3_bind_text(stmt, idx, text, n,
		(void (*)(void *))-1);
}
*/
import "C"

import (
	"fmt"
	"os"
	"path/filepath"
	"unsafe"
)

// 💡 このビルドはSQLite storeへ書き込める
const sqliteWritable = true

// 💡 SQLite接続を開き、Python版と同じ表を用意する
func sqliteOpen(path string) (*C.sqlite3, error) {
	dir := filepath.Dir(path)
	if dir != "." && dir != "" {
		if err := os.MkdirAll(dir, 0o700); err != nil {
			return nil, err
		}
	}
	cpath := C.CString(path)
	defer C.free(unsafe.Pointer(cpath))
	var db *C.sqlite3
	if rc := C.sqlite3_open(cpath, &db); rc != 0 {
		if db != nil {
			C.sqlite3_close(db)
		}
		return nil, fmt.Errorf(
			"SQLite storeを開けません: %s（libsqlite3が必要です）", path)
	}
	setup := "PRAGMA journal_mode=WAL;" +
		"PRAGMA busy_timeout=5000;" +
		"CREATE TABLE IF NOT EXISTS sabalang_store (" +
		"scope TEXT NOT NULL, scope_id TEXT NOT NULL, " +
		"field TEXT NOT NULL, value TEXT NOT NULL, " +
		"updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, " +
		"PRIMARY KEY(scope, scope_id, field));" +
		"CREATE TABLE IF NOT EXISTS sabalang_history (" +
		"name TEXT NOT NULL, member_id TEXT NOT NULL, " +
		"record TEXT NOT NULL, " +
		"created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);" +
		"CREATE TABLE IF NOT EXISTS sabalang_reminders (" +
		"id TEXT PRIMARY KEY, name TEXT NOT NULL, " +
		"args TEXT NOT NULL, delay_seconds REAL, at_text TEXT);" +
		"CREATE TABLE IF NOT EXISTS sabalang_shared_schema (" +
		"scope TEXT NOT NULL, field TEXT NOT NULL, " +
		"type_name TEXT NOT NULL, default_value TEXT, " +
		"PRIMARY KEY(scope, field));" +
		"CREATE INDEX IF NOT EXISTS idx_sabalang_history " +
		"ON sabalang_history(name, member_id);" +
		"CREATE INDEX IF NOT EXISTS idx_sabalang_reminders " +
		"ON sabalang_reminders(name);"
	if err := sqliteExec(db, setup); err != nil {
		C.sqlite3_close(db)
		return nil, err
	}
	for _, suffix := range []string{"", "-wal", "-shm"} {
		_ = os.Chmod(path+suffix, 0o600)
	}
	return db, nil
}

// 💡 SQL文を実行する（値の埋め込みはしない）
func sqliteExec(db *C.sqlite3, sql string) error {
	csql := C.CString(sql)
	defer C.free(unsafe.Pointer(csql))
	var errmsg *C.char
	if rc := C.sqlite3_exec(db, csql, nil, nil, &errmsg); rc != 0 {
		message := C.GoString(C.sqlite3_errmsg(db))
		if errmsg != nil {
			C.sqlite3_free(unsafe.Pointer(errmsg))
		}
		return fmt.Errorf("SQLite storeの操作に失敗しました: %s", message)
	}
	return nil
}

// 💡 sabalang_storeの全行を読む
func sqliteLoadRows(path string) ([]sqliteRow, error) {
	db, err := sqliteOpen(path)
	if err != nil {
		return nil, err
	}
	defer C.sqlite3_close(db)
	query := "SELECT scope, scope_id, field, value " +
		"FROM sabalang_store ORDER BY scope, scope_id, field"
	cquery := C.CString(query)
	defer C.free(unsafe.Pointer(cquery))
	var stmt *C.sqlite3_stmt
	if rc := C.sqlite3_prepare_v2(db, cquery, -1, &stmt, nil); rc != 0 {
		return nil, fmt.Errorf(
			"SQLite storeを読めません: %s",
			C.GoString(C.sqlite3_errmsg(db)))
	}
	defer C.sqlite3_finalize(stmt)
	var rows []sqliteRow
	for {
		rc := C.sqlite3_step(stmt)
		if rc == 101 {
			break
		}
		if rc != 100 {
			return nil, fmt.Errorf(
				"SQLite storeを読めません: %s",
				C.GoString(C.sqlite3_errmsg(db)))
		}
		column := func(index C.int) string {
			text := C.sqlite3_column_text(stmt, index)
			if text == nil {
				return ""
			}
			return C.GoString((*C.char)(unsafe.Pointer(text)))
		}
		rows = append(rows, sqliteRow{
			scope: column(0), scopeID: column(1),
			field: column(2), value: column(3)})
	}
	return rows, nil
}

// 💡 sabalang_storeへ行をupsertする（prepared statementのみ）
func sqliteSaveRows(path string, rows []sqliteRow) error {
	db, err := sqliteOpen(path)
	if err != nil {
		return err
	}
	defer C.sqlite3_close(db)
	if err := sqliteExec(db, "BEGIN IMMEDIATE"); err != nil {
		return err
	}
	committed := false
	defer func() {
		if !committed {
			_ = sqliteExec(db, "ROLLBACK")
		}
	}()
	query := "INSERT INTO sabalang_store " +
		"(scope, scope_id, field, value, updated_at) " +
		"VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP) " +
		"ON CONFLICT(scope, scope_id, field) DO UPDATE SET " +
		"value = excluded.value, updated_at = CURRENT_TIMESTAMP"
	cquery := C.CString(query)
	defer C.free(unsafe.Pointer(cquery))
	var stmt *C.sqlite3_stmt
	if rc := C.sqlite3_prepare_v2(db, cquery, -1, &stmt, nil); rc != 0 {
		return fmt.Errorf(
			"SQLite storeへ書けません: %s",
			C.GoString(C.sqlite3_errmsg(db)))
	}
	defer C.sqlite3_finalize(stmt)
	for _, row := range rows {
		values := []string{row.scope, row.scopeID, row.field, row.value}
		for i, value := range values {
			cvalue := C.CString(value)
			// 💡 SQLITE_TRANSIENT相当としてコピーさせるため-1を渡す
			rc := C.bind_text_transient(stmt, C.int(i+1),
				cvalue, C.int(len(value)))
			C.free(unsafe.Pointer(cvalue))
			if rc != 0 {
				return fmt.Errorf(
					"SQLite storeへ書けません: %s",
					C.GoString(C.sqlite3_errmsg(db)))
			}
		}
		if rc := C.sqlite3_step(stmt); rc != 101 {
			return fmt.Errorf(
				"SQLite storeへ書けません: %s",
				C.GoString(C.sqlite3_errmsg(db)))
		}
		C.sqlite3_reset(stmt)
		C.sqlite3_clear_bindings(stmt)
	}
	if err := sqliteExec(db, "COMMIT"); err != nil {
		return err
	}
	committed = true
	for _, suffix := range []string{"", "-wal", "-shm"} {
		_ = os.Chmod(path+suffix, 0o600)
	}
	return nil
}

// 💡 移行元SQLiteを読み取り専用で開いて1文だけ実行する
// 🔐 実DBを壊さないよう、表の作成もWAL化もしない
func sqliteQueryReadOnly(path, query string) ([][]sqliteCell, error) {
	cpath := C.CString(path)
	defer C.free(unsafe.Pointer(cpath))
	var db *C.sqlite3
	// 💡 SQLITE_OPEN_READONLY は 0x00000001
	if rc := C.sqlite3_open_v2(cpath, &db, 1, nil); rc != 0 {
		message := "libsqlite3がありません"
		if db != nil {
			message = C.GoString(C.sqlite3_errmsg(db))
			C.sqlite3_close(db)
		}
		return nil, &sqliteQueryError{open: true,
			message: "SQLiteを開けません: " + message}
	}
	defer C.sqlite3_close(db)
	cquery := C.CString(query)
	defer C.free(unsafe.Pointer(cquery))
	var stmt *C.sqlite3_stmt
	if rc := C.sqlite3_prepare_v2(db, cquery, -1, &stmt, nil); rc != 0 {
		return nil, &sqliteQueryError{message: "SQLiteを読めません: " +
			C.GoString(C.sqlite3_errmsg(db))}
	}
	defer C.sqlite3_finalize(stmt)
	var rows [][]sqliteCell
	for {
		rc := C.sqlite3_step(stmt)
		if rc == 101 {
			break
		}
		if rc != 100 {
			return nil, &sqliteQueryError{
				message: "SQLiteを読めません: " +
					C.GoString(C.sqlite3_errmsg(db))}
		}
		count := int(C.sqlite3_column_count(stmt))
		row := make([]sqliteCell, count)
		for i := 0; i < count; i++ {
			index := C.int(i)
			cell := sqliteCell{
				kind: int(C.sqlite3_column_type(stmt, index))}
			switch cell.kind {
			case 1:
				cell.integer = int64(
					C.sqlite3_column_int64(stmt, index))
			case 2:
				cell.real = float64(
					C.sqlite3_column_double(stmt, index))
			case 3:
				text := C.sqlite3_column_text(stmt, index)
				if text != nil {
					cell.text = C.GoString(
						(*C.char)(unsafe.Pointer(text)))
				}
			case 4:
				size := int(C.sqlite3_column_bytes(stmt, index))
				blob := C.sqlite3_column_blob(stmt, index)
				if blob != nil && size > 0 {
					cell.blob = C.GoBytes(blob, C.int(size))
				} else {
					cell.blob = []byte{}
				}
			}
			row[i] = cell
		}
		rows = append(rows, row)
	}
	return rows, nil
}
