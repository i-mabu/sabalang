//go:build !cgo || !linux

// 📌 SQLite接続が使えない環境では明示エラーにする
package main

import "fmt"

// 📌 SQLiteが使えないビルドでの明示エラー
type sqliteUnavailable struct{ path string }

// 💡 使えない理由と代わりの手段を伝える
func (e *sqliteUnavailable) Error() string {
	return fmt.Sprintf(
		"SQLite store %s はこのビルドでは使えません。"+
			"Linuxでcgo有効・libsqlite3ありのビルドを使うか、"+
			"JSON保存先を指定してください。", e.path)
}

// 💡 errSQLiteUnavailable として判定できるようにする
func (e *sqliteUnavailable) Is(target error) bool {
	return target == errSQLiteUnavailable
}

// 💡 使えない理由を1か所にまとめる
func sqliteUnavailableError(path string) error {
	return &sqliteUnavailable{path: path}
}

// 💡 SQLiteを読めない場合はJSONへ落とさず止める
func sqliteLoadRows(path string) ([]sqliteRow, error) {
	return nil, sqliteUnavailableError(path)
}

// 💡 SQLiteへ書けない場合はJSONへ落とさず止める
func sqliteSaveRows(path string, rows []sqliteRow) error {
	return sqliteUnavailableError(path)
}

// 💡 移行元SQLiteも読めない場合は明示エラーにする
func sqliteQueryReadOnly(path, query string) ([][]sqliteCell, error) {
	return nil, sqliteUnavailableError(path)
}
