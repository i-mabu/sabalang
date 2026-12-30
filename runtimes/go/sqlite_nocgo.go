//go:build !cgo || !linux

// 📌 SQLite書き込みが使えない環境では読み取り専用＋明示エラー
package main

import (
	"fmt"
	"os"
)

// 💡 このビルドはSQLite storeへ書き込めない（読み取り専用）
const sqliteWritable = false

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
			"JSON storeへ移行するか、Linuxでcgo有効・"+
			"libsqlite3ありのビルドを使ってください。\n", path)
	return rows, nil
}

// 💡 SQLiteへ書けない場合はJSONへ落とさず止める
func sqliteSaveRows(path string, rows []sqliteRow) error {
	return fmt.Errorf(
		"SQLite store %s へはこのビルドでは書き込めません。"+
			"saba migrate-store %s --out <store.json> で"+
			"JSON storeへ移行するか、Linuxでcgo有効・"+
			"libsqlite3ありのビルドを使ってください。",
		path, path)
}
