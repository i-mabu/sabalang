// 📌 SQLite storeの純Go読み取り専用パーサ（書き込みはしない）
package main

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"math"
	"os"
	"sort"
	"strings"
	"unicode/utf8"
)

// 💡 書き込み互換は実装しない。WAL・B-tree再配置・overflow・
// 💡 索引維持・複数プロセスのロックと取引をlibsqlite3互換に
// 💡 再現しないと、同じファイルにある履歴・reminder・共有
// 💡 スキーマを壊す恐れがあるため。読み取りだけを純Goで担い、
// 💡 既存DBはJSON storeへ移行（migrate-store）するか、
// 💡 Linux・cgo・libsqlite3ありのビルドでそのまま使う。

// 💡 読み取りの安全上限（壊れたDBで際限なく確保しない）
const (
	sqliteMaxFileBytes = 512 << 20
	sqliteMaxRows      = 2000000
	sqliteMaxDepth     = 100
)

// 💡 解析結果（store行と、移行対象外の表の件数）
type sqliteStoreDump struct {
	rows        []sqliteRow
	storeFound  bool
	otherCounts map[string]int
}

// 💡 SQLiteファイル1件の読み取り状態
type sqliteFile struct {
	data     []byte
	pageSize int
	usable   int
	pages    int
}

// 💡 WAL・hot journalに未反映分がある場合は黙って古い内容を
// 💡 読まず明示エラーにする（checkpoint後に再実行してもらう）
func sqliteCheckSidecars(path string) error {
	for _, suffix := range []string{"-wal", "-journal"} {
		info, err := os.Stat(path + suffix)
		if err == nil && info.Size() > 0 {
			return fmt.Errorf(
				"SQLite store %s には未反映の%sがあります。"+
					"Botを停止してcheckpoint（WALを本体へ反映）"+
					"してから再実行するか、Linux/macOSでcgo有効・"+
					"libsqlite3ありのビルドを使ってください。",
				path, suffix)
		}
	}
	return nil
}

// 💡 純Goパーサでsabalang_storeを読む（無ければ空、書かない）
func sqliteLoadRowsReadOnly(path string) ([]sqliteRow, error) {
	if err := sqliteCheckSidecars(path); err != nil {
		return nil, err
	}
	raw, err := os.ReadFile(path)
	if err != nil {
		if os.IsNotExist(err) {
			return nil, nil
		}
		return nil, fmt.Errorf(
			"SQLite storeを読めません: %s", path)
	}
	dump, err := parseSQLiteStore(raw)
	if err != nil {
		return nil, fmt.Errorf(
			"SQLite store %s を読めません: %w", path, err)
	}
	return dump.rows, nil
}

// 💡 SQLiteファイル全体を解析してsabalang_storeの行を取り出す
func parseSQLiteStore(raw []byte) (*sqliteStoreDump, error) {
	dump := &sqliteStoreDump{otherCounts: map[string]int{}}
	if len(raw) == 0 {
		// 💡 0バイトはSQLiteでは空のDBとして扱われる
		return dump, nil
	}
	if len(raw) > sqliteMaxFileBytes {
		return nil, fmt.Errorf(
			"ファイルが大きすぎます（上限%dMiB）",
			sqliteMaxFileBytes>>20)
	}
	file, err := openSQLiteFile(raw)
	if err != nil {
		return nil, err
	}
	master, err := file.walkTable(1)
	if err != nil {
		return nil, err
	}
	type tableInfo struct {
		root int
		sql  string
	}
	tables := map[string]tableInfo{}
	for _, record := range master {
		if len(record) < 5 {
			return nil, fmt.Errorf("sqlite_masterの行が壊れています")
		}
		kind, _ := record[0].(string)
		name, _ := record[1].(string)
		root, _ := record[3].(int64)
		sql, _ := record[4].(string)
		if kind == "table" && name != "" {
			tables[name] = tableInfo{root: int(root), sql: sql}
		}
	}
	// 💡 移行対象外の表は件数だけ数えて警告材料にする
	for _, name := range []string{
		"sabalang_history", "sabalang_reminders",
		"sabalang_shared_schema"} {
		if table, ok := tables[name]; ok && table.root > 0 {
			records, err := file.walkTable(table.root)
			if err != nil {
				return nil, err
			}
			dump.otherCounts[name] = len(records)
		}
	}
	table, ok := tables["sabalang_store"]
	if !ok {
		return dump, nil
	}
	dump.storeFound = true
	if table.root <= 0 {
		return nil, fmt.Errorf(
			"sabalang_store表のrootページが不正です")
	}
	if strings.Contains(strings.ToUpper(table.sql),
		"WITHOUT ROWID") {
		return nil, fmt.Errorf(
			"WITHOUT ROWIDのsabalang_store表には対応していません")
	}
	columns, err := sqliteTableColumns(table.sql)
	if err != nil {
		return nil, err
	}
	index := map[string]int{}
	for i, column := range columns {
		index[strings.ToLower(column)] = i
	}
	for _, required := range []string{
		"scope", "scope_id", "field", "value"} {
		if _, ok := index[required]; !ok {
			return nil, fmt.Errorf(
				"sabalang_store表に列%sがありません", required)
		}
	}
	records, err := file.walkTable(table.root)
	if err != nil {
		return nil, err
	}
	if len(records) > sqliteMaxRows {
		return nil, fmt.Errorf(
			"sabalang_storeの行数が多すぎます（上限%d件）",
			sqliteMaxRows)
	}
	seen := map[string]bool{}
	for _, record := range records {
		text := func(column string) (string, error) {
			pos := index[column]
			if pos >= len(record) {
				return "", fmt.Errorf(
					"sabalang_storeの行に列%sがありません", column)
			}
			value, ok := record[pos].(string)
			if !ok {
				return "", fmt.Errorf(
					"sabalang_storeの列%sがテキストではありません",
					column)
			}
			if !utf8.ValidString(value) {
				return "", fmt.Errorf(
					"sabalang_storeの列%sがUTF-8ではありません",
					column)
			}
			return value, nil
		}
		row := sqliteRow{}
		if row.scope, err = text("scope"); err != nil {
			return nil, err
		}
		if row.scopeID, err = text("scope_id"); err != nil {
			return nil, err
		}
		if row.field, err = text("field"); err != nil {
			return nil, err
		}
		if row.value, err = text("value"); err != nil {
			return nil, err
		}
		key := row.scope + "\x00" + row.scopeID + "\x00" + row.field
		if seen[key] {
			return nil, fmt.Errorf(
				"sabalang_storeに重複行があります: %s/%s/%s",
				row.scope, row.scopeID, row.field)
		}
		seen[key] = true
		dump.rows = append(dump.rows, row)
	}
	sort.Slice(dump.rows, func(i, j int) bool {
		a, b := dump.rows[i], dump.rows[j]
		if a.scope != b.scope {
			return a.scope < b.scope
		}
		if a.scopeID != b.scopeID {
			return a.scopeID < b.scopeID
		}
		return a.field < b.field
	})
	return dump, nil
}

// 💡 ヘッダを検証してページ寸法を決める
func openSQLiteFile(raw []byte) (*sqliteFile, error) {
	if len(raw) < 100 ||
		!bytes.Equal(raw[:16], []byte("SQLite format 3\x00")) {
		return nil, fmt.Errorf(
			"SQLiteファイルではありません（ヘッダ不一致）")
	}
	pageSize := int(binary.BigEndian.Uint16(raw[16:18]))
	if pageSize == 1 {
		pageSize = 65536
	}
	if pageSize < 512 || pageSize&(pageSize-1) != 0 {
		return nil, fmt.Errorf(
			"ページサイズが不正です: %d", pageSize)
	}
	if len(raw)%pageSize != 0 {
		return nil, fmt.Errorf(
			"ファイルが途中で切れています（%dバイト）", len(raw))
	}
	// 💡 書式版は1（rollback）か2（WAL）だけを受ける
	if raw[18] > 2 || raw[19] > 2 || raw[18] == 0 || raw[19] == 0 {
		return nil, fmt.Errorf(
			"対応していないSQLite書式版です: %d/%d",
			raw[18], raw[19])
	}
	if raw[21] != 64 || raw[22] != 32 || raw[23] != 32 {
		return nil, fmt.Errorf("SQLiteヘッダの割合値が壊れています")
	}
	encoding := binary.BigEndian.Uint32(raw[56:60])
	if encoding != 1 {
		return nil, fmt.Errorf(
			"UTF-8以外のSQLite（encoding=%d）には"+
				"対応していません", encoding)
	}
	reserved := int(raw[20])
	if reserved >= pageSize {
		return nil, fmt.Errorf("予約領域が不正です: %d", reserved)
	}
	return &sqliteFile{
		data: raw, pageSize: pageSize,
		usable: pageSize - reserved,
		pages:  len(raw) / pageSize}, nil
}

// 💡 ページ番号（1始まり）のバイト列を返す
func (file *sqliteFile) page(number int) ([]byte, error) {
	if number < 1 || number > file.pages {
		return nil, fmt.Errorf(
			"ページ番号が範囲外です: %d（全%dページ）",
			number, file.pages)
	}
	start := (number - 1) * file.pageSize
	return file.data[start : start+file.pageSize], nil
}

// 💡 SQLiteの可変長整数を読む
func sqliteVarint(buf []byte, pos int) (int64, int, error) {
	var value int64
	for i := 0; i < 9; i++ {
		if pos+i >= len(buf) {
			return 0, 0, fmt.Errorf("可変長整数が途中で切れています")
		}
		b := buf[pos+i]
		if i == 8 {
			value = value<<8 | int64(b)
			return value, 9, nil
		}
		value = value<<7 | int64(b&0x7f)
		if b&0x80 == 0 {
			return value, i + 1, nil
		}
	}
	return 0, 0, fmt.Errorf("可変長整数が不正です")
}

// 💡 表B-treeをたどって全レコードを集める（循環・深さを検査）
func (file *sqliteFile) walkTable(root int) ([][]interface{}, error) {
	var records [][]interface{}
	visited := map[int]bool{}
	var walk func(page int, depth int) error
	walk = func(pageNumber int, depth int) error {
		if depth > sqliteMaxDepth {
			return fmt.Errorf("B-treeが深すぎます")
		}
		if visited[pageNumber] {
			return fmt.Errorf(
				"B-treeに循環があります（ページ%d）", pageNumber)
		}
		visited[pageNumber] = true
		page, err := file.page(pageNumber)
		if err != nil {
			return err
		}
		offset := 0
		if pageNumber == 1 {
			offset = 100
		}
		if offset+8 > len(page) {
			return fmt.Errorf("ページ%dが壊れています", pageNumber)
		}
		kind := page[offset]
		if kind != 0x05 && kind != 0x0d {
			return fmt.Errorf(
				"ページ%dは表B-treeではありません（種別0x%02x）",
				pageNumber, kind)
		}
		headerSize := 8
		if kind == 0x05 {
			headerSize = 12
		}
		cellCount := int(binary.BigEndian.Uint16(
			page[offset+3 : offset+5]))
		pointerBase := offset + headerSize
		if pointerBase+2*cellCount > file.usable {
			return fmt.Errorf(
				"ページ%dのセル数が不正です: %d",
				pageNumber, cellCount)
		}
		for i := 0; i < cellCount; i++ {
			cellPos := int(binary.BigEndian.Uint16(
				page[pointerBase+2*i : pointerBase+2*i+2]))
			if cellPos >= file.usable {
				return fmt.Errorf(
					"ページ%dのセル位置が不正です: %d",
					pageNumber, cellPos)
			}
			if kind == 0x05 {
				if cellPos+4 > file.usable {
					return fmt.Errorf(
						"ページ%dの内部セルが壊れています",
						pageNumber)
				}
				child := int(binary.BigEndian.Uint32(
					page[cellPos : cellPos+4]))
				if err := walk(child, depth+1); err != nil {
					return err
				}
				continue
			}
			record, err := file.readLeafCell(page, cellPos)
			if err != nil {
				return err
			}
			records = append(records, record)
			if len(records) > sqliteMaxRows {
				return fmt.Errorf(
					"行数が多すぎます（上限%d件）", sqliteMaxRows)
			}
		}
		if kind == 0x05 {
			rightmost := int(binary.BigEndian.Uint32(
				page[offset+8 : offset+12]))
			if err := walk(rightmost, depth+1); err != nil {
				return err
			}
		}
		return nil
	}
	if err := walk(root, 0); err != nil {
		return nil, err
	}
	return records, nil
}

// 💡 表の葉セル1件（payloadとoverflow）をレコードへ変換する
func (file *sqliteFile) readLeafCell(
	page []byte, pos int) ([]interface{}, error) {
	payloadLen, used, err := sqliteVarint(page, pos)
	if err != nil {
		return nil, err
	}
	pos += used
	// 💡 rowidは使わないが形式検査のため読む
	if _, used, err = sqliteVarint(page, pos); err != nil {
		return nil, err
	}
	pos += used
	if payloadLen < 0 || payloadLen > sqliteMaxFileBytes {
		return nil, fmt.Errorf(
			"レコード長が不正です: %d", payloadLen)
	}
	local := int(payloadLen)
	// 💡 overflow時のローカル分はSQLite仕様の式で決まる
	threshold := file.usable - 35
	if local > threshold {
		minLocal := ((file.usable-12)*32/255 - 23)
		candidate := minLocal +
			(int(payloadLen)-minLocal)%(file.usable-4)
		if candidate <= threshold {
			local = candidate
		} else {
			local = minLocal
		}
	}
	if pos+local > file.usable {
		return nil, fmt.Errorf("レコードがページからはみ出しています")
	}
	payload := append([]byte{}, page[pos:pos+local]...)
	if int(payloadLen) > local {
		if pos+local+4 > file.usable {
			return nil, fmt.Errorf("overflow参照が壊れています")
		}
		overflow := int(binary.BigEndian.Uint32(
			page[pos+local : pos+local+4]))
		visited := map[int]bool{}
		for len(payload) < int(payloadLen) {
			if overflow == 0 || visited[overflow] {
				return nil, fmt.Errorf(
					"overflowページの連なりが壊れています")
			}
			visited[overflow] = true
			overPage, err := file.page(overflow)
			if err != nil {
				return nil, err
			}
			next := int(binary.BigEndian.Uint32(overPage[:4]))
			take := file.usable - 4
			if remaining := int(payloadLen) - len(payload); remaining < take {
				take = remaining
			}
			payload = append(payload, overPage[4:4+take]...)
			overflow = next
		}
	}
	return sqliteRecord(payload)
}

// 💡 レコード形式（ヘッダ＋直列型ごとの値）を解釈する
func sqliteRecord(payload []byte) ([]interface{}, error) {
	headerLen, used, err := sqliteVarint(payload, 0)
	if err != nil {
		return nil, err
	}
	if headerLen < int64(used) || headerLen > int64(len(payload)) {
		return nil, fmt.Errorf("レコードヘッダ長が不正です: %d", headerLen)
	}
	var serials []int64
	for pos := used; pos < int(headerLen); {
		serial, n, err := sqliteVarint(payload, pos)
		if err != nil {
			return nil, err
		}
		serials = append(serials, serial)
		pos += n
	}
	values := make([]interface{}, 0, len(serials))
	pos := int(headerLen)
	for _, serial := range serials {
		size, err := sqliteSerialSize(serial)
		if err != nil {
			return nil, err
		}
		if pos+size > len(payload) {
			return nil, fmt.Errorf("レコードの値が途中で切れています")
		}
		raw := payload[pos : pos+size]
		pos += size
		switch {
		case serial == 0:
			values = append(values, nil)
		case serial >= 1 && serial <= 6:
			var value int64
			for _, b := range raw {
				value = value<<8 | int64(b)
			}
			// 💡 符号拡張（最上位ビットが立っていれば負数）
			if size > 0 && raw[0]&0x80 != 0 {
				value -= int64(1) << uint(8*size)
			}
			values = append(values, value)
		case serial == 7:
			values = append(values, math.Float64frombits(
				binary.BigEndian.Uint64(raw)))
		case serial == 8:
			values = append(values, int64(0))
		case serial == 9:
			values = append(values, int64(1))
		case serial >= 12 && serial%2 == 0:
			values = append(values, append([]byte{}, raw...))
		default:
			values = append(values, string(raw))
		}
	}
	return values, nil
}

// 💡 直列型から値のバイト数を決める
func sqliteSerialSize(serial int64) (int, error) {
	switch serial {
	case 0, 8, 9:
		return 0, nil
	case 1:
		return 1, nil
	case 2:
		return 2, nil
	case 3:
		return 3, nil
	case 4:
		return 4, nil
	case 5:
		return 6, nil
	case 6, 7:
		return 8, nil
	case 10, 11:
		return 0, fmt.Errorf("予約済みの直列型です: %d", serial)
	}
	if serial < 12 {
		return 0, fmt.Errorf("直列型が不正です: %d", serial)
	}
	if serial%2 == 0 {
		return int((serial - 12) / 2), nil
	}
	return int((serial - 13) / 2), nil
}

// 💡 CREATE TABLE文から列名の並びを取り出す
func sqliteTableColumns(sql string) ([]string, error) {
	start := strings.Index(sql, "(")
	if start < 0 {
		return nil, fmt.Errorf("表定義を読めません")
	}
	depth := 0
	end := -1
	var quote byte
	for i := start; i < len(sql); i++ {
		c := sql[i]
		if quote != 0 {
			if c == quote {
				quote = 0
			}
			continue
		}
		switch c {
		case '\'', '"', '`':
			quote = c
		case '(':
			depth++
		case ')':
			depth--
			if depth == 0 {
				end = i
			}
		}
		if end >= 0 {
			break
		}
	}
	if end < 0 {
		return nil, fmt.Errorf("表定義を読めません")
	}
	var parts []string
	depth = 0
	quote = 0
	last := start + 1
	for i := start + 1; i < end; i++ {
		c := sql[i]
		if quote != 0 {
			if c == quote {
				quote = 0
			}
			continue
		}
		switch c {
		case '\'', '"', '`':
			quote = c
		case '(':
			depth++
		case ')':
			depth--
		case ',':
			if depth == 0 {
				parts = append(parts, sql[last:i])
				last = i + 1
			}
		}
	}
	parts = append(parts, sql[last:end])
	var columns []string
	for _, part := range parts {
		fields := strings.Fields(strings.TrimSpace(part))
		if len(fields) == 0 {
			continue
		}
		name := strings.Trim(fields[0], "\"`[]")
		switch strings.ToUpper(name) {
		case "PRIMARY", "UNIQUE", "CHECK", "FOREIGN", "CONSTRAINT":
			continue
		}
		columns = append(columns, name)
	}
	if len(columns) == 0 {
		return nil, fmt.Errorf("表定義に列がありません")
	}
	return columns, nil
}
