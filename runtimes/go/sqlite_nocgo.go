//go:build !cgo || (!linux && !darwin)

// 📌 SQLite書き込みが使えない環境では読み取り専用＋明示エラー
package main

import (
	"fmt"
	"os"
)

// 💡 このビルドはSQLite storeへ書き込めない（読み取り専用）
const sqliteWritable = false

// 📌 SQLiteが使えないビルドでの明示エラー
type sqliteUnavailable struct{ path string }

// 💡 使えない理由と代わりの手段を伝える
func (e *sqliteUnavailable) Error() string {
	return fmt.Sprintf(
		"SQLite store %s へはこのビルドでは書き込めません。"+
			"saba migrate-store %s --out <store.json> で"+
			"JSON storeへ移行するか、Linux/macOSでcgo有効・"+
			"libsqlite3ありのビルドを使ってください。",
		e.path, e.path)
}

// 💡 errSQLiteUnavailable として判定できるようにする
func (e *sqliteUnavailable) Is(target error) bool {
	return target == errSQLiteUnavailable
}

// 💡 使えない理由を1か所にまとめる
func sqliteUnavailableError(path string) error {
	return &sqliteUnavailable{path: path}
}

// 💡 読み取りは純Goパーサで担い、書き込み不可を警告する。
// 💡 WAL未反映・壊れたDBはパーサ側で明示エラーになる。
func sqliteLoadRows(path string) ([]sqliteRow, error) {
	rows, err := sqliteLoadRowsReadOnly(path)
	if err != nil {
		return nil, err
	}
	fmt.Fprintf(os.Stderr,
		"警告: SQLite store %s はこのビルドでは読み取り専用です。"+
			"書き込みは失敗します。saba migrate-store で"+
			"JSON storeへ移行するか、Linux/macOSでcgo有効・"+
			"libsqlite3ありのビルドを使ってください。\n", path)
	return rows, nil
}

// 💡 SQLiteへ書けない場合はJSONへ落とさず止める
func sqliteSaveRows(path string, rows []sqliteRow) error {
	return sqliteUnavailableError(path)
}

// 💡 任意クエリの読み取りは純Goパーサの対象外のため明示エラーにする。
// 💡 sabalang_store表の移行は saba migrate-store が担う。
func sqliteQueryReadOnly(path, query string) ([][]sqliteCell, error) {
	return nil, sqliteUnavailableError(path)
}
