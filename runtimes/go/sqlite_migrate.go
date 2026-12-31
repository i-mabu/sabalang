// 📌 SQLite storeからJSON storeへの移行（元DBは変更しない）
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"sort"
)

// 💡 移行結果の件数（値そのものは含めない）
type sqliteMigrateReport struct {
	rows        int
	buckets     int
	otherCounts map[string]int
}

// 💡 SQLite storeをJSON store形式へ変換して原子的に書く。
// 💡 元DBは読み取り専用パーサで読むだけで一切変更しない。
// 💡 履歴・reminder・共有スキーマは移行対象外で件数を返す。
func migrateSQLiteStoreToJSON(
	source string, dest string, force bool,
) (*sqliteMigrateReport, error) {
	if !isSQLitePath(source) {
		return nil, fmt.Errorf(
			"移行元は.db / .sqlite / .sqlite3の"+
				"SQLite storeを指定してください: %s", source)
	}
	if isSQLitePath(dest) || filepath.Ext(dest) != ".json" {
		return nil, fmt.Errorf(
			"移行先は.jsonのJSON storeを指定してください: %s", dest)
	}
	sourceAbs, err := filepath.Abs(source)
	if err != nil {
		return nil, err
	}
	destAbs, err := filepath.Abs(dest)
	if err != nil {
		return nil, err
	}
	if sourceAbs == destAbs {
		return nil, fmt.Errorf("移行元と移行先が同じファイルです")
	}
	if _, err := os.Stat(source); err != nil {
		if os.IsNotExist(err) {
			return nil, fmt.Errorf("移行元 %s がありません", source)
		}
		return nil, fmt.Errorf("移行元 %s を読めません", source)
	}
	if _, err := os.Stat(dest); err == nil && !force {
		return nil, fmt.Errorf(
			"移行先 %s が既にあります。"+
				"上書きする場合は--forceを指定してください", dest)
	}
	if err := sqliteCheckSidecars(source); err != nil {
		return nil, err
	}
	raw, err := os.ReadFile(source)
	if err != nil {
		return nil, fmt.Errorf("移行元 %s を読めません", source)
	}
	dump, err := parseSQLiteStore(raw)
	if err != nil {
		return nil, fmt.Errorf(
			"移行元 %s をSQLite storeとして読めません: %w",
			source, err)
	}
	if !dump.storeFound {
		return nil, fmt.Errorf(
			"移行元 %s にsabalang_store表がありません", source)
	}
	data, err := sqliteRowsToJSONStore(dump.rows)
	if err != nil {
		return nil, err
	}
	if err := writeJSONAtomic(dest, data); err != nil {
		return nil, fmt.Errorf(
			"移行先 %s へ書けません: %w", dest, err)
	}
	return &sqliteMigrateReport{
		rows: len(dump.rows), buckets: len(data),
		otherCounts: dump.otherCounts}, nil
}

// 💡 sabalang_storeの行をJSON storeの入れ子へ変換する。
// 💡 未知のscopeやJSONでない値は黙って落とさず明示エラー。
func sqliteRowsToJSONStore(
	rows []sqliteRow) (map[string]interface{}, error) {
	data := map[string]interface{}{}
	bucket := func(key string) map[string]interface{} {
		existing, ok := data[key].(map[string]interface{})
		if !ok {
			existing = map[string]interface{}{}
			data[key] = existing
		}
		return existing
	}
	for _, row := range rows {
		var key string
		switch row.scope {
		case "global":
			if row.scopeID != "global" {
				return nil, fmt.Errorf(
					"global scopeのscope_idが不正です: %s",
					row.scopeID)
			}
			key = "global"
		case "guild", "member":
			if row.scopeID == "" {
				return nil, fmt.Errorf(
					"%s scopeのscope_idが空です", row.scope)
			}
			key = row.scope + ":" + row.scopeID
		case "env_override":
			if row.field != "state" || row.scopeID == "" {
				return nil, fmt.Errorf(
					"env_override行が不正です: %s/%s",
					row.scopeID, row.field)
			}
			key = "__env_override__"
		default:
			return nil, fmt.Errorf(
				"未知のscope %s はJSON storeへ移行できません",
				row.scope)
		}
		value, err := decodeStoreValue(row.value)
		if err != nil {
			return nil, fmt.Errorf(
				"SQLite storeの値をJSONとして読めません: %s/%s/%s",
				row.scope, row.scopeID, row.field)
		}
		field := row.field
		if row.scope == "env_override" {
			field = row.scopeID
		}
		bucket(key)[field] = value
	}
	return data, nil
}

// 💡 数値の精度を落とさないようUseNumberでJSON値を読む
func decodeStoreValue(raw string) (interface{}, error) {
	decoder := json.NewDecoder(bytes.NewReader([]byte(raw)))
	decoder.UseNumber()
	var value interface{}
	if err := decoder.Decode(&value); err != nil {
		return nil, err
	}
	if _, err := decoder.Token(); err != io.EOF {
		return nil, fmt.Errorf("値の後ろに余分なデータがあります")
	}
	return value, nil
}

// 📌 migrate-store サブコマンド
func cliMigrateStore(args []string) int {
	usage := "使い方: saba migrate-store <store.db> " +
		"--out <store.json> [--force]"
	var source, dest string
	force := false
	for i := 0; i < len(args); i++ {
		switch args[i] {
		case "--out":
			if i+1 >= len(args) {
				fmt.Fprintln(os.Stderr, usage)
				return 2
			}
			i++
			dest = args[i]
		case "--force":
			force = true
		default:
			if source != "" {
				fmt.Fprintln(os.Stderr, usage)
				return 2
			}
			source = args[i]
		}
	}
	if source == "" || dest == "" {
		fmt.Fprintln(os.Stderr, usage)
		return 2
	}
	report, err := migrateSQLiteStoreToJSON(source, dest, force)
	if err != nil {
		return cliError(err)
	}
	fmt.Printf("移行しました: %s -> %s（%d件、%d区分）\n",
		source, dest, report.rows, report.buckets)
	// 💡 移行対象外の表は件数を明示して取りこぼしを防ぐ
	names := make([]string, 0, len(report.otherCounts))
	for name := range report.otherCounts {
		names = append(names, name)
	}
	sort.Strings(names)
	for _, name := range names {
		if report.otherCounts[name] > 0 {
			fmt.Fprintf(os.Stderr,
				"警告: %s の%d件はJSON storeへ移行されません。"+
					"必要な場合は元DBを残してください。\n",
				name, report.otherCounts[name])
		}
	}
	fmt.Println("元DBは変更していません。保存先を" +
		"JSONへ切り替えてから動作確認してください。")
	return 0
}
