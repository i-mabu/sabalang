// 📌 store保存（JSON互換・共有store・SQLite）
package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

// 💡 SQLiteがこのビルドで使えない場合の印（明示エラー用）
var errSQLiteUnavailable = errors.New("SQLiteは使えません")

// 📌 SQLiteのセル1件（型を保ったまま読む。import-store用）
// 💡 kind はSQLiteの型番号（整数1・実数2・文字列3・
// 💡 バイナリ4・NULL5）と同じ
type sqliteCell struct {
	kind    int
	text    string
	integer int64
	real    float64
	blob    []byte
}

// 💡 セルをPython版sqlite3と同じ型の値へ変える
func (cell sqliteCell) value() interface{} {
	switch cell.kind {
	case 1:
		return cell.integer
	case 2:
		return cell.real
	case 3:
		return cell.text
	case 4:
		return cell.blob
	default:
		return nil
	}
}

// 📌 SQLite読み取りの失敗（開けない／読み取り失敗の区別用）
type sqliteQueryError struct {
	open    bool
	message string
}

// 💡 失敗の説明を返す
func (e *sqliteQueryError) Error() string {
	return e.message
}

// 💡 storeトップレベルのキー順を記録する
func (vm *VM) trackStoreKey(shared bool, key string) {
	order := &vm.storeOrder
	if shared {
		order = &vm.sharedOrder
	}
	for _, existing := range *order {
		if existing == key {
			return
		}
	}
	*order = append(*order, key)
}

// 💡 storeバケット（通常・共有）を読む
func (vm *VM) dataBucket(shared bool, key string) map[string]interface{} {
	data := vm.storeData
	if shared {
		data = vm.sharedData
	}
	bucket := obj(data[key])
	if bucket == nil {
		bucket = map[string]interface{}{}
		data[key] = bucket
		vm.trackStoreKey(shared, key)
	}
	return bucket
}

// 💡 SQLite保存先かどうか（拡張子で判定）
func isSQLitePath(path string) bool {
	lower := strings.ToLower(path)
	return strings.HasSuffix(lower, ".db") ||
		strings.HasSuffix(lower, ".sqlite") ||
		strings.HasSuffix(lower, ".sqlite3")
}

// 💡 JSON storeをキー順付きで読む
func decodeStoreJSON(raw []byte) (map[string]interface{}, []string, error) {
	decoder := json.NewDecoder(bytes.NewReader(raw))
	token, err := decoder.Token()
	if err != nil {
		return nil, nil, err
	}
	if delim, ok := token.(json.Delim); !ok || delim != '{' {
		return nil, nil, fmt.Errorf("store JSONはレコードにしてください")
	}
	data := map[string]interface{}{}
	var order []string
	for decoder.More() {
		keyToken, err := decoder.Token()
		if err != nil {
			return nil, nil, err
		}
		key, _ := keyToken.(string)
		var value interface{}
		if err := decoder.Decode(&value); err != nil {
			return nil, nil, err
		}
		data[key] = value
		order = append(order, key)
	}
	return data, order, nil
}

// 💡 store保存先1件を読む（無ければ空）
func (vm *VM) loadStorePath(path string,
	shared bool) (map[string]interface{}, []string, error) {
	if path == "" {
		return map[string]interface{}{}, nil, nil
	}
	if isSQLitePath(path) {
		return vm.loadSQLiteStore(path, shared)
	}
	raw, err := os.ReadFile(path)
	if err != nil {
		if os.IsNotExist(err) {
			return map[string]interface{}{}, nil, nil
		}
		return nil, nil, fmt.Errorf(
			"storeの保存ファイルを読めません: %s", path)
	}
	data, order, err := decodeStoreJSON(raw)
	if err != nil {
		return nil, nil, fmt.Errorf(
			"storeの保存ファイルを読めません。" +
				"壊れている場合は退避してから再実行してください。")
	}
	return data, order, nil
}

// 💡 通常・共有storeを読む
func (vm *VM) loadStores() error {
	data, order, err := vm.loadStorePath(vm.storePath, false)
	if err != nil {
		return err
	}
	vm.storeData = data
	vm.storeOrder = order
	shared, sharedOrder, err := vm.loadStorePath(
		vm.sharedStorePath, true)
	if err != nil {
		return err
	}
	vm.sharedData = shared
	vm.sharedOrder = sharedOrder
	return nil
}

// 💡 JSONを一時ファイル経由で原子的に書く（権限0600）
func writeJSONAtomic(path string, value interface{}) error {
	data, err := marshalJSONValue(value)
	if err != nil {
		return err
	}
	dir := filepath.Dir(path)
	if dir != "." && dir != "" {
		if err := os.MkdirAll(dir, 0o700); err != nil {
			return err
		}
	}
	tmp, err := os.CreateTemp(dir, ".sabalang-store-*")
	if err != nil {
		return err
	}
	tmpName := tmp.Name()
	defer os.Remove(tmpName)
	if err := tmp.Chmod(0o600); err != nil {
		tmp.Close()
		return err
	}
	if _, err := tmp.Write(data); err != nil {
		tmp.Close()
		return err
	}
	if err := tmp.Close(); err != nil {
		return err
	}
	if err := os.Rename(tmpName, path); err != nil {
		return err
	}
	return os.Chmod(path, 0o600)
}

// 💡 store保存先1件へ書く（SQLiteはJSONへ落とさない）
func (vm *VM) saveStorePath(path string, shared bool) error {
	if isSQLitePath(path) {
		return vm.saveSQLiteStore(path, shared)
	}
	if shared {
		return writeJSONAtomic(path, vm.sharedData)
	}
	return writeJSONAtomic(path, vm.storeData)
}

// 💡 SQLiteの行（Python版sabalang_storeと同じ表）
type sqliteRow struct {
	scope   string
	scopeID string
	field   string
	value   string
}

// 💡 storeキーからSQLiteのscope・scope_idを作る
func sqliteScopeOf(key string) (string, string) {
	if key == "global" {
		return "global", "global"
	}
	if strings.HasPrefix(key, "guild:") {
		return "guild", strings.TrimPrefix(key, "guild:")
	}
	if strings.HasPrefix(key, "member:") {
		return "member", strings.TrimPrefix(key, "member:")
	}
	return "", ""
}

// 💡 SQLite storeを読む（宣言項目とenv上書きだけ）
func (vm *VM) loadSQLiteStore(path string,
	shared bool) (map[string]interface{}, []string, error) {
	rows, err := sqliteLoadRows(path)
	if err != nil {
		return nil, nil, err
	}
	data := map[string]interface{}{}
	var order []string
	track := func(key string) {
		for _, existing := range order {
			if existing == key {
				return
			}
		}
		order = append(order, key)
	}
	// 💡 宣言順に項目を読み、Python版と同じく両保存先から拾う
	for _, st := range vm.ir.Stores {
		scopeName := str(st, "scope")
		for _, fv := range list(st, "fields") {
			field := str(obj(fv), "name")
			for _, row := range rows {
				if row.scope != scopeName || row.field != field {
					continue
				}
				key := "global"
				if scopeName == "guild" {
					key = "guild:" + row.scopeID
				} else if scopeName != "global" {
					key = "member:" + row.scopeID
				}
				bucket := obj(data[key])
				if bucket == nil {
					bucket = map[string]interface{}{}
					data[key] = bucket
					track(key)
				}
				var value interface{}
				if err := json.Unmarshal(
					[]byte(row.value), &value); err != nil {
					return nil, nil, fmt.Errorf(
						"SQLite storeの値を読めません: %s/%s",
						scopeName, field)
				}
				bucket[field] = wrapLists(value)
			}
		}
	}
	overrides := map[string]interface{}{}
	for _, name := range vm.botStringList("env_override") {
		for _, row := range rows {
			if row.scope == "env_override" &&
				row.scopeID == name && row.field == "state" {
				var value interface{}
				if err := json.Unmarshal(
					[]byte(row.value), &value); err != nil {
					return nil, nil, fmt.Errorf(
						"SQLite storeのenv上書きを読めません: %s", name)
				}
				overrides[name] = normalizeEnvState(value)
			}
		}
	}
	if len(overrides) > 0 {
		data["__env_override__"] = overrides
		track("__env_override__")
	}
	_ = shared
	return data, order, nil
}

// 💡 SQLite storeへ書く（共有項目と通常項目を分ける）
func (vm *VM) saveSQLiteStore(path string, shared bool) error {
	data := vm.storeData
	order := vm.storeOrder
	if shared {
		data = vm.sharedData
		order = vm.sharedOrder
	}
	// 💡 宣言項目の共有・通常を引く
	fieldShared := map[string]map[string]bool{}
	for _, st := range vm.ir.Stores {
		scopeName := str(st, "scope")
		fieldShared[scopeName] = map[string]bool{}
		for _, fv := range list(st, "fields") {
			f := obj(fv)
			fieldShared[scopeName][str(f, "name")] =
				f["shared"] == true
		}
	}
	var rows []sqliteRow
	keys := append([]string{}, order...)
	seen := map[string]bool{}
	for _, key := range keys {
		seen[key] = true
	}
	var extra []string
	for key := range data {
		if !seen[key] {
			extra = append(extra, key)
		}
	}
	sort.Strings(extra)
	keys = append(keys, extra...)
	for _, key := range keys {
		scopeName, scopeID := sqliteScopeOf(key)
		if scopeName == "" {
			continue
		}
		bucket := obj(data[key])
		if bucket == nil {
			continue
		}
		for _, st := range vm.ir.Stores {
			if str(st, "scope") != scopeName {
				continue
			}
			for _, fv := range list(st, "fields") {
				f := obj(fv)
				field := str(f, "name")
				if (f["shared"] == true) != shared {
					continue
				}
				value, exists := bucket[field]
				if !exists {
					continue
				}
				encoded, err := marshalJSONValue(value)
				if err != nil {
					return err
				}
				rows = append(rows, sqliteRow{
					scope: scopeName, scopeID: scopeID,
					field: field, value: string(encoded)})
			}
		}
	}
	if shared {
		if overrides := obj(vm.sharedData["__env_override__"]); overrides != nil {
			var names []string
			for name := range overrides {
				names = append(names, name)
			}
			sort.Strings(names)
			for _, name := range names {
				encoded, err := marshalJSONValue(
					normalizeEnvState(overrides[name]))
				if err != nil {
					return err
				}
				rows = append(rows, sqliteRow{
					scope: "env_override", scopeID: name,
					field: "state", value: string(encoded)})
			}
		}
	}
	return sqliteSaveRows(path, rows)
}
