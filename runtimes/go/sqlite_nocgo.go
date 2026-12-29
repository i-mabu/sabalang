//go:build !cgo || !linux

// 📌 SQLite接続が使えない環境では明示エラーにする
package main

import "fmt"

// 💡 SQLiteを読めない場合はJSONへ落とさず止める
func sqliteLoadRows(path string) ([]sqliteRow, error) {
	return nil, fmt.Errorf(
		"SQLite store %s はこのビルドでは使えません。"+
			"Linuxでcgo有効・libsqlite3ありのビルドを使うか、"+
			"JSON保存先を指定してください。", path)
}

// 💡 SQLiteへ書けない場合はJSONへ落とさず止める
func sqliteSaveRows(path string, rows []sqliteRow) error {
	return fmt.Errorf(
		"SQLite store %s はこのビルドでは使えません。"+
			"Linuxでcgo有効・libsqlite3ありのビルドを使うか、"+
			"JSON保存先を指定してください。", path)
}
