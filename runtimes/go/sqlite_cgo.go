//go:build cgo && linux

// 📌 SQLite接続（システムlibsqlite3をcgoで使う・追加依存なし）
package main

/*
#cgo LDFLAGS: -l:libsqlite3.so.0
#include <stdlib.h>
#include <string.h>
typedef struct sqlite3 sqlite3;
typedef struct sqlite3_stmt sqlite3_stmt;
int sqlite3_open(const char *filename, sqlite3 **db);
int sqlite3_close(sqlite3 *db);
int sqlite3_exec(sqlite3 *db, const char *sql,
	int (*callback)(void*,int,char**,char**), void *arg, char **errmsg);
void sqlite3_free(void *p);
int sqlite3_prepare_v2(sqlite3 *db, const char *sql, int nbyte,
	sqlite3_stmt **stmt, const char **tail);
int sqlite3_step(sqlite3_stmt *stmt);
int sqlite3_finalize(sqlite3_stmt *stmt);
int sqlite3_bind_text(sqlite3_stmt *stmt, int idx,
	const char *text, int n, void (*destructor)(void*));
const unsigned char *sqlite3_column_text(sqlite3_stmt *stmt, int col);
const char *sqlite3_errmsg(sqlite3 *db);
int sqlite3_reset(sqlite3_stmt *stmt);
int sqlite3_clear_bindings(sqlite3_stmt *stmt);
static int bind_text_transient(sqlite3_stmt *stmt, int idx,
	const char *text, int n) {
	return sqlite3_bind_text(stmt, idx, text, n,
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
