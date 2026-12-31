//go:build cgo && (linux || darwin)

// 📌 SQLite書き込みの安全策テスト
package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 🧪 退避コピーの一覧
func sqliteBackups(t *testing.T, dir string) []string {
	t.Helper()
	entries, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	var found []string
	for _, entry := range entries {
		if strings.Contains(entry.Name(), ".bak-") {
			found = append(found, entry.Name())
		}
	}
	return found
}

// 🧪 壊れた既存DBは上書きせず明示エラーになること
func TestSQLiteCorruptDBRejectedUnchanged(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	garbage := []byte("not a sqlite database at all")
	if err := os.WriteFile(path, garbage, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := sqliteLoadRows(path); err == nil {
		t.Fatal("壊れたDBを読めてしまいました")
	}
	raw, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if string(raw) != string(garbage) {
		t.Error("壊れたDBが書き換えられています")
	}
	if backups := sqliteBackups(t, dir); len(backups) != 0 {
		t.Errorf("退避コピーが増えています: %v", backups)
	}
}

// 🧪 形を変える前に退避コピーを取り、既存行を残すこと
func TestSQLiteMigrationTakesBackupAndKeepsRows(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	rows := []sqliteRow{
		{scope: "global", scopeID: "global",
			field: "count", value: "3"},
	}
	if err := sqliteSaveRows(path, rows); err != nil {
		t.Fatal(err)
	}
	// 🧪 新規作成では退避コピーを作らない
	if backups := sqliteBackups(t, dir); len(backups) != 0 {
		t.Fatalf("新規作成で退避コピーができました: %v", backups)
	}
	// 🧪 旧版の形（updated_atなし）を再現する
	db, err := sqliteOpen(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := sqliteExec(db,
		"ALTER TABLE sabalang_store DROP COLUMN updated_at",
	); err != nil {
		t.Fatal(err)
	}
	sqliteClose(db)
	loaded, err := sqliteLoadRows(path)
	if err != nil {
		t.Fatal(err)
	}
	if backups := sqliteBackups(t, dir); len(backups) != 1 {
		t.Fatalf("退避コピーが1件ではありません: %v", backups)
	}
	if len(loaded) != 1 || loaded[0].value != "3" {
		t.Errorf("既存行が残っていません: %+v", loaded)
	}
	// 🧪 形がそろった後は退避コピーを増やさない
	if _, err := sqliteLoadRows(path); err != nil {
		t.Fatal(err)
	}
	if backups := sqliteBackups(t, dir); len(backups) != 1 {
		t.Errorf("退避コピーが増えています: %v", backups)
	}
}
