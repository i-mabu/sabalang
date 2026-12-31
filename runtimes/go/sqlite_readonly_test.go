// 📌 SQLite読み取り専用パーサと移行のテスト
package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 💡 フィクスチャはtestdata/gen_sqlite_fixture.pyで生成する
// 💡 （page_size=512でoverflowと内部ページを必ず通す）
func sqliteFixture(t *testing.T) []byte {
	t.Helper()
	raw, err := os.ReadFile(
		filepath.Join("testdata", "sqlite_store_fixture.db"))
	if err != nil {
		t.Fatal(err)
	}
	return raw
}

// 🧪 全行・overflow・内部ページ・対象外表の件数を読む
func TestParseSQLiteStoreFixture(t *testing.T) {
	dump, err := parseSQLiteStore(sqliteFixture(t))
	if err != nil {
		t.Fatal(err)
	}
	if !dump.storeFound {
		t.Fatal("sabalang_storeが見つかりません")
	}
	if len(dump.rows) != 212 {
		t.Fatalf("行数 = %d, want 212", len(dump.rows))
	}
	byKey := map[string]string{}
	for _, row := range dump.rows {
		byKey[row.scope+"/"+row.scopeID+"/"+row.field] = row.value
	}
	checks := map[string]string{
		"global/global/counter":            "42",
		"global/global/ratio":              "3.5",
		"global/global/enabled":            "true",
		"global/global/nothing":            "null",
		"guild/111111111111111111/welcome": `"ようこそ"`,
		"member/333333333333333333/points": "128",
		"member/100000000000000199/points": "199",
		"env_override/GREETING/state":      `{"value": "やあ", "enabled": true}`,
		"global/global/tags":               `["夜桜", "月", "凪"]`,
	}
	for key, want := range checks {
		if got := byKey[key]; got != want {
			t.Errorf("%s = %q, want %q", key, got, want)
		}
	}
	// 💡 overflowページをまたぐ大きな値が欠けていない
	var big string
	if err := json.Unmarshal(
		[]byte(byKey["global/global/big_text"]), &big); err != nil {
		t.Fatal(err)
	}
	if big != strings.Repeat("あ", 3000) {
		t.Errorf("big_textの長さ = %d文字", len([]rune(big)))
	}
	if dump.otherCounts["sabalang_history"] != 2 ||
		dump.otherCounts["sabalang_reminders"] != 1 ||
		dump.otherCounts["sabalang_shared_schema"] != 1 {
		t.Errorf("対象外表の件数 = %v", dump.otherCounts)
	}
}

// 🧪 移行で全キー・値がJSON storeへ移り、元DBが変わらない
func TestMigrateSQLiteStoreToJSON(t *testing.T) {
	dir := t.TempDir()
	source := filepath.Join(dir, "store.db")
	raw := sqliteFixture(t)
	if err := os.WriteFile(source, raw, 0o600); err != nil {
		t.Fatal(err)
	}
	before := sha256.Sum256(raw)
	dest := filepath.Join(dir, "store.json")
	report, err := migrateSQLiteStoreToJSON(source, dest, false)
	if err != nil {
		t.Fatal(err)
	}
	if report.rows != 212 {
		t.Fatalf("移行件数 = %d, want 212", report.rows)
	}
	afterRaw, err := os.ReadFile(source)
	if err != nil {
		t.Fatal(err)
	}
	if sha256.Sum256(afterRaw) != before {
		t.Fatal("元DBが変更されています")
	}
	for _, suffix := range []string{"-wal", "-shm", "-journal"} {
		if _, err := os.Stat(source + suffix); !os.IsNotExist(err) {
			t.Fatalf("元DBの横に%sが作られています", suffix)
		}
	}
	info, err := os.Stat(dest)
	if err != nil {
		t.Fatal(err)
	}
	if info.Mode().Perm() != 0o600 {
		t.Errorf("移行先の権限 = %o, want 600", info.Mode().Perm())
	}
	encoded, err := os.ReadFile(dest)
	if err != nil {
		t.Fatal(err)
	}
	data, _, err := decodeStoreJSON(encoded)
	if err != nil {
		t.Fatal(err)
	}
	global := obj(data["global"])
	if global["counter"] != float64(42) ||
		global["announcement"] != "月夜のお知らせ🌙" {
		t.Errorf("global = %v", global)
	}
	if obj(data["guild:111111111111111111"])["welcome"] !=
		"ようこそ" {
		t.Errorf("guild = %v", data["guild:111111111111111111"])
	}
	if obj(data["member:100000000000000042"])["points"] !=
		float64(42) {
		t.Errorf("member = %v", data["member:100000000000000042"])
	}
	override := obj(obj(data["__env_override__"])["GREETING"])
	if override["value"] != "やあ" {
		t.Errorf("env_override = %v", override)
	}
	// 💡 既存の移行先は--forceなしで上書きしない
	if _, err := migrateSQLiteStoreToJSON(
		source, dest, false); err == nil {
		t.Fatal("既存ファイルへの上書きが通っています")
	}
	if _, err := migrateSQLiteStoreToJSON(
		source, dest, true); err != nil {
		t.Fatal(err)
	}
}

// 🧪 壊れたDB・WAL未反映・未知scopeは明示エラーになる
func TestSQLiteStoreErrors(t *testing.T) {
	raw := sqliteFixture(t)
	corrupt := map[string][]byte{
		"ヘッダ不一致": []byte("not a sqlite file at all......"),
		"途中で切れた": raw[:len(raw)-100],
		"空":      {},
	}
	// 💡 空は空DBとして読めるが、移行では表なしエラーになる
	if dump, err := parseSQLiteStore(corrupt["空"]); err != nil ||
		dump.storeFound {
		t.Errorf("空DB = %v, %v", dump, err)
	}
	delete(corrupt, "空")
	flipped := append([]byte{}, raw...)
	flipped[16], flipped[17] = 0xff, 0xff
	corrupt["ページサイズ不正"] = flipped
	for name, data := range corrupt {
		if _, err := parseSQLiteStore(data); err == nil {
			t.Errorf("%s: エラーになりませんでした", name)
		}
	}
	dir := t.TempDir()
	source := filepath.Join(dir, "store.db")
	if err := os.WriteFile(source, raw, 0o600); err != nil {
		t.Fatal(err)
	}
	// 💡 WALに未反映分がある間は古い内容で移行しない
	if err := os.WriteFile(
		source+"-wal", []byte("pending"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := migrateSQLiteStoreToJSON(
		source, filepath.Join(dir, "out.json"), false); err == nil ||
		!strings.Contains(err.Error(), "未反映") {
		t.Fatalf("WAL未反映のエラー = %v", err)
	}
	if _, err := sqliteLoadRowsReadOnly(source); err == nil {
		t.Fatal("WAL未反映の読み取りが通っています")
	}
	if err := os.Remove(source + "-wal"); err != nil {
		t.Fatal(err)
	}
	// 💡 未知scope・JSONでない値は黙って落とさない
	if _, err := sqliteRowsToJSONStore([]sqliteRow{
		{scope: "channel", scopeID: "1", field: "x", value: "1"},
	}); err == nil {
		t.Fatal("未知scopeが通っています")
	}
	if _, err := sqliteRowsToJSONStore([]sqliteRow{
		{scope: "global", scopeID: "global",
			field: "x", value: "{broken"},
	}); err == nil {
		t.Fatal("壊れたJSON値が通っています")
	}
	// 💡 無いDBの読み取りは空、移行はエラー
	missing := filepath.Join(dir, "missing.db")
	if rows, err := sqliteLoadRowsReadOnly(missing); err != nil ||
		len(rows) != 0 {
		t.Errorf("無いDBの読み取り = %v, %v", rows, err)
	}
	if _, err := migrateSQLiteStoreToJSON(
		missing, filepath.Join(dir, "out.json"), false); err == nil {
		t.Fatal("無いDBの移行が通っています")
	}
	// 💡 移行先がSQLite拡張子なら拒否する
	if _, err := migrateSQLiteStoreToJSON(
		source, filepath.Join(dir, "out.db"), false); err == nil {
		t.Fatal("SQLiteへの移行が通っています")
	}
	if !bytes.Contains(raw, []byte("sabalang_store")) {
		t.Fatal("フィクスチャが想定と違います")
	}
}
