// 📌 import-store サブコマンド（cli.py / migrate.py の移植）
// 💡 既存JSON / CSV / SQLiteからstoreへ取り込む。値は表示しない
// 🔐 移行元SQLiteは読み取り専用で開き、実DBを壊さない
// 🔐 shared の項目は共有storeへ入れ、保存先が無ければ止める
package main

import (
	"bytes"
	"encoding/csv"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"unicode/utf8"
)

// 💡 取り込み件数の上限（migrate.py と同じ）
const maxImportRows = 100000

// 💡 store値の上限（store.py と同じ）
const (
	maxStoreStringLength = 4000
	maxStoreDictEntries  = 1000
	maxStoreDictDepth    = 8
	maxStoreDictText     = 65536
)

// 📌 移行元の1行（scope, scope_id, field, value）
type importRow struct {
	scope   string
	scopeID string
	field   string
	value   interface{}
}

// 📌 取り込み結果の件数（値は含めない）
type importReport struct {
	total           int
	imported        int
	skippedExisting int
	fields          map[string]int
}

// 📌 import-store の引数
type importStoreOptions struct {
	file, source          string
	store, sharedStore    string
	table, scope, field   string
	idColumn, valueColumn string
	overwrite, dryRun     bool
	sourceSet             bool
}

// 💡 int64に収まらない整数（Pythonの任意精度整数に合わせる）
type importBigInt string

// 💡 Pythonの str() と同じ文字列化（移行元のID等で使う）
func importPyStr(value interface{}) string {
	if big, ok := value.(importBigInt); ok {
		return string(big)
	}
	if blob, ok := value.([]byte); ok {
		return "b" + pyReprString(string(blob))
	}
	return pyStr(value)
}

// 📌 JSONの読み取り（キー順と整数・小数の区別を保つ）

// 💡 JSON値をPythonの型（pyDict / pyList / int64等）で読む
func decodeImportJSON(raw []byte) (interface{}, error) {
	decoder := json.NewDecoder(bytes.NewReader(raw))
	decoder.UseNumber()
	value, err := decodeImportJSONValue(decoder)
	if err != nil {
		return nil, err
	}
	// 💡 後ろに余分なものがあれば読めなかったことにする
	if _, err := decoder.Token(); err != io.EOF {
		if err == nil {
			return nil, fmt.Errorf("余分なデータがあります")
		}
		return nil, err
	}
	return value, nil
}

// 💡 JSON値1件を読む
func decodeImportJSONValue(decoder *json.Decoder) (interface{}, error) {
	token, err := decoder.Token()
	if err != nil {
		return nil, err
	}
	switch typed := token.(type) {
	case json.Delim:
		switch typed {
		case '{':
			dict := newPyDict()
			for decoder.More() {
				keyToken, err := decoder.Token()
				if err != nil {
					return nil, err
				}
				key, _ := keyToken.(string)
				item, err := decodeImportJSONValue(decoder)
				if err != nil {
					return nil, err
				}
				dict.set(key, item)
			}
			if _, err := decoder.Token(); err != nil {
				return nil, err
			}
			return dict, nil
		case '[':
			list := &pyList{}
			for decoder.More() {
				item, err := decodeImportJSONValue(decoder)
				if err != nil {
					return nil, err
				}
				list.items = append(list.items, item)
			}
			if _, err := decoder.Token(); err != nil {
				return nil, err
			}
			return list, nil
		}
		return nil, fmt.Errorf("JSONの形が正しくありません")
	case json.Number:
		return importJSONNumber(string(typed)), nil
	default:
		// 💡 文字列・真偽値・null はそのまま
		return token, nil
	}
}

// 💡 JSONの数値を整数・小数へ分ける（大きい整数は文字列で保つ）
func importJSONNumber(text string) interface{} {
	if strings.ContainsAny(text, ".eE") {
		number, _ := strconv.ParseFloat(text, 64)
		return number
	}
	if number, err := strconv.ParseInt(text, 10, 64); err == nil {
		return number
	}
	if text == "-0" {
		return int64(0)
	}
	return importBigInt(text)
}

// 💡 値を保存値の形で書く（区切りはPython既定、数値は正準表記）
func importJSONText(value interface{}) string {
	var out strings.Builder
	writeImportJSON(&out, value)
	return out.String()
}

// 💡 JSON書き出しの本体（区切りは ", " と ": "）
func writeImportJSON(out *strings.Builder, value interface{}) {
	switch typed := value.(type) {
	case nil:
		out.WriteString("null")
	case bool:
		if typed {
			out.WriteString("true")
		} else {
			out.WriteString("false")
		}
	case int64:
		fmt.Fprintf(out, "%d", typed)
	case importBigInt:
		out.WriteString(string(typed))
	case float64:
		if math.IsNaN(typed) || math.IsInf(typed, 0) {
			out.WriteString("null")
		} else {
			out.WriteString(jsNumberText(typed))
		}
	case string:
		out.WriteString(pyJSONString(typed))
	case *pyList:
		out.WriteByte('[')
		for i, item := range typed.items {
			if i > 0 {
				out.WriteString(", ")
			}
			writeImportJSON(out, item)
		}
		out.WriteByte(']')
	case *pyDict:
		out.WriteByte('{')
		for i, key := range typed.keys {
			if i > 0 {
				out.WriteString(", ")
			}
			out.WriteString(pyJSONString(importPyStr(key)))
			out.WriteString(": ")
			item, _ := typed.get(key)
			writeImportJSON(out, item)
		}
		out.WriteByte('}')
	default:
		out.WriteString(pyJSONString(importPyStr(value)))
	}
}

// 📌 移行元の読み取り（migrate.py load_import_rows の移植）

// 💡 移行元ファイルの形に合わせて行を読む
func loadImportRows(opts *importStoreOptions) ([]importRow, error) {
	path := opts.source
	if info, err := os.Stat(path); err != nil || info.IsDir() {
		return nil, &pySabaError{
			message: "移行元 " + path + " がありません。"}
	}
	var rows []importRow
	var err error
	switch strings.ToLower(filepath.Ext(path)) {
	case ".json":
		rows, err = importRowsFromJSON(path)
	case ".csv":
		rows, err = importRowsFromCSV(path, opts)
	case ".db", ".sqlite", ".sqlite3":
		rows, err = importRowsFromSQLite(path, opts)
	default:
		return nil, &pySabaError{message: "移行元は .json / .csv / " +
			".db / .sqlite / .sqlite3 のどれかにしてください。"}
	}
	if err != nil {
		return nil, err
	}
	if len(rows) > maxImportRows {
		return nil, &pySabaError{message: fmt.Sprintf(
			"移行元は%d件までです。", maxImportRows)}
	}
	return rows, nil
}

// 💡 JSONの移行元を読む（2つの形に対応）
func importRowsFromJSON(path string) ([]importRow, error) {
	shapeError := &pySabaError{message: "JSON の移行元は、scope / " +
		"scope_id / field / value を持つレコードのリストか、" +
		`{"member": {"ID": {"points": 10}}} の形にしてください。`}
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil, &pySabaError{message: "移行元 " + path +
			" を JSON として読めませんでした。"}
	}
	text := strings.TrimPrefix(string(raw), "\ufeff")
	if !utf8.ValidString(text) {
		return nil, &pySabaError{message: "移行元 " + path +
			" を JSON として読めませんでした。"}
	}
	data, err := decodeImportJSON([]byte(text))
	if err != nil {
		return nil, &pySabaError{message: "移行元 " + path +
			" を JSON として読めませんでした。"}
	}
	var rows []importRow
	switch typed := data.(type) {
	case *pyList:
		for _, item := range typed.items {
			record, ok := item.(*pyDict)
			if !ok {
				return nil, shapeError
			}
			get := func(key string) interface{} {
				value, _ := record.get(key)
				return value
			}
			rows = append(rows, importRow{
				scope:   importPyStr(get("scope")),
				scopeID: importPyStr(get("scope_id")),
				field:   importPyStr(get("field")),
				value:   get("value")})
		}
		return rows, nil
	case *pyDict:
		for _, scopeKey := range typed.keys {
			byIDValue, _ := typed.get(scopeKey)
			byID, ok := byIDValue.(*pyDict)
			if !ok {
				return nil, shapeError
			}
			for _, idKey := range byID.keys {
				fieldsValue, _ := byID.get(idKey)
				fields, ok := fieldsValue.(*pyDict)
				if !ok {
					return nil, &pySabaError{message: "JSON の" +
						"移行元の項目部分は辞書にしてください。"}
				}
				for _, fieldKey := range fields.keys {
					value, _ := fields.get(fieldKey)
					rows = append(rows, importRow{
						scope:   importPyStr(scopeKey),
						scopeID: importPyStr(idKey),
						field:   importPyStr(fieldKey),
						value:   value})
				}
			}
		}
		return rows, nil
	}
	return nil, &pySabaError{
		message: "JSON の移行元の形が正しくありません。"}
}

// 💡 CSVの移行元を読む（標準の列か、既存表の列指定）
func importRowsFromCSV(path string,
	opts *importStoreOptions) ([]importRow, error) {
	raw, err := os.ReadFile(path)
	if err != nil || !utf8.Valid(raw) {
		return nil, &pySabaError{
			message: "移行元 " + path + " を読めませんでした。"}
	}
	text := strings.TrimPrefix(string(raw), "\ufeff")
	reader := csv.NewReader(strings.NewReader(text))
	reader.FieldsPerRecord = -1
	records, err := reader.ReadAll()
	if err != nil {
		return nil, &pySabaError{
			message: "移行元 " + path + " を読めませんでした。"}
	}
	// 💡 空行はPythonのcsvと同じく飛ばす
	var kept [][]string
	for _, record := range records {
		if len(record) == 0 {
			continue
		}
		kept = append(kept, record)
	}
	if len(kept) == 0 {
		return nil, &pySabaError{
			message: "CSV の移行元にヘッダー行がありません。"}
	}
	header := kept[0]
	body := kept[1:]
	columnIndex := func(name string) int {
		// 💡 同名の列が重なった場合はPythonのcsvと同じく後ろが勝つ
		for i := len(header) - 1; i >= 0; i-- {
			if header[i] == name {
				return i
			}
		}
		return -1
	}
	cell := func(record []string, index int) interface{} {
		if index < 0 || index >= len(record) {
			return nil
		}
		return record[index]
	}
	cellText := func(record []string, index int) string {
		if value, ok := cell(record, index).(string); ok {
			return value
		}
		return ""
	}
	var rows []importRow
	if opts.scope != "" && opts.field != "" {
		idColumn := opts.idColumn
		if idColumn == "" {
			idColumn = "id"
		}
		valueColumn := opts.valueColumn
		if valueColumn == "" {
			valueColumn = opts.field
		}
		for _, column := range []string{idColumn, valueColumn} {
			if columnIndex(column) < 0 {
				return nil, &pySabaError{message: "CSV に列 " +
					column + " がありません。ある列: " +
					strings.Join(header, ", ")}
			}
		}
		for _, record := range body {
			rows = append(rows, importRow{
				scope:   opts.scope,
				scopeID: cellText(record, columnIndex(idColumn)),
				field:   opts.field,
				value:   cell(record, columnIndex(valueColumn))})
		}
		return rows, nil
	}
	for _, column := range []string{
		"scope", "scope_id", "field", "value"} {
		if columnIndex(column) < 0 {
			return nil, &pySabaError{message: "CSV の移行元には " +
				"scope,scope_id,field,value の列が必要です。" +
				"既存表の形なら --scope と --field と " +
				"--id-column / --value-column で指定してください。"}
		}
	}
	for _, record := range body {
		rows = append(rows, importRow{
			scope:   cellText(record, columnIndex("scope")),
			scopeID: cellText(record, columnIndex("scope_id")),
			field:   cellText(record, columnIndex("field")),
			value:   cell(record, columnIndex("value"))})
	}
	return rows, nil
}

// 💡 SQLiteの移行元を読む（読み取り専用）
func importRowsFromSQLite(path string,
	opts *importStoreOptions) ([]importRow, error) {
	query := func(sql string) ([][]sqliteCell, error) {
		rows, err := sqliteQueryReadOnly(path, sql)
		if err != nil {
			if errors.Is(err, errSQLiteUnavailable) {
				return nil, err
			}
			var queryErr *sqliteQueryError
			if errors.As(err, &queryErr) && queryErr.open {
				return nil, &pySabaError{message: "移行元 " + path +
					" を SQLite として開けませんでした。"}
			}
			return nil, &pySabaError{message: "移行元 " + path +
				" の読み取りに失敗しました。"}
		}
		return rows, nil
	}
	tableRows, err := query(
		"SELECT name FROM sqlite_master WHERE type='table'")
	if err != nil {
		return nil, err
	}
	tables := map[string]bool{}
	var tableNames []string
	for _, row := range tableRows {
		if len(row) > 0 {
			name := importPyStr(row[0].value())
			tables[name] = true
			tableNames = append(tableNames, name)
		}
	}
	if opts.table == "" && tables["sabalang_store"] {
		found, err := query("SELECT scope, scope_id, field, value " +
			"FROM sabalang_store")
		if err != nil {
			return nil, err
		}
		var rows []importRow
		for _, row := range found {
			if len(row) < 4 {
				continue
			}
			raw := row[3].value()
			value := raw
			if text, ok := raw.(string); ok {
				if parsed, parseErr := decodeImportJSON(
					[]byte(text)); parseErr == nil {
					value = parsed
				}
			}
			rows = append(rows, importRow{
				scope:   importPyStr(row[0].value()),
				scopeID: importPyStr(row[1].value()),
				field:   importPyStr(row[2].value()),
				value:   value})
		}
		return rows, nil
	}
	if opts.table == "" || opts.scope == "" || opts.field == "" {
		return nil, &pySabaError{message: "sabalang_store 表が無い " +
			"SQLite では、--table と --scope と --field" +
			"（必要なら --id-column / --value-column）の" +
			"指定が必要です。"}
	}
	if !tables[opts.table] {
		sort.Strings(tableNames)
		return nil, &pySabaError{message: "移行元に表 " + opts.table +
			" がありません。ある表: " +
			strings.Join(tableNames, ", ")}
	}
	escapedTable := strings.ReplaceAll(opts.table, "'", "''")
	columnRows, err := query("SELECT name FROM pragma_table_info('" +
		escapedTable + "')")
	if err != nil {
		return nil, err
	}
	var columns []string
	for _, row := range columnRows {
		if len(row) > 0 {
			columns = append(columns, importPyStr(row[0].value()))
		}
	}
	idColumn := opts.idColumn
	if idColumn == "" {
		idColumn = "id"
	}
	valueColumn := opts.valueColumn
	if valueColumn == "" {
		valueColumn = opts.field
	}
	for _, column := range []string{idColumn, valueColumn} {
		found := false
		for _, candidate := range columns {
			if candidate == column {
				found = true
			}
		}
		if !found {
			return nil, &pySabaError{message: "表 " + opts.table +
				" に列 " + column + " がありません。ある列: " +
				strings.Join(columns, ", ")}
		}
	}
	quote := func(name string) string {
		return `"` + strings.ReplaceAll(name, `"`, `""`) + `"`
	}
	found, err := query("SELECT " + quote(idColumn) + ", " +
		quote(valueColumn) + " FROM " + quote(opts.table))
	if err != nil {
		return nil, err
	}
	var rows []importRow
	for _, row := range found {
		if len(row) < 2 {
			continue
		}
		rows = append(rows, importRow{
			scope:   opts.scope,
			scopeID: importPyStr(row[0].value()),
			field:   opts.field,
			value:   row[1].value()})
	}
	return rows, nil
}

// 📌 値の型寄せと検査（migrate.py / store.py の移植）

// 💡 Pythonの float() と同じ読み方で文字列を数値にする
func parseImportFloat(text string) (float64, bool) {
	trimmed := strings.TrimSpace(text)
	if trimmed == "" || strings.ContainsAny(trimmed, "xX") {
		return 0, false
	}
	// 💡 下線は数字の間だけ許す（Pythonの float と同じ）
	for i, r := range trimmed {
		if r != '_' {
			continue
		}
		if i == 0 || i == len(trimmed)-1 {
			return 0, false
		}
		before, after := trimmed[i-1], trimmed[i+1]
		if before < '0' || before > '9' ||
			after < '0' || after > '9' {
			return 0, false
		}
	}
	number, err := strconv.ParseFloat(
		strings.ReplaceAll(trimmed, "_", ""), 64)
	if err != nil {
		// 💡 範囲外はPythonと同じく無限大として受ける
		if errors.Is(err, strconv.ErrRange) {
			return number, true
		}
		return 0, false
	}
	return number, true
}

// 💡 CSV / 既存表の文字列値を宣言の型へ寄せる
func convertImportValue(typeName string, value interface{}) interface{} {
	text, ok := value.(string)
	if !ok {
		return value
	}
	trimmed := strings.TrimSpace(text)
	switch typeName {
	case "number":
		number, ok := parseImportFloat(trimmed)
		if !ok {
			return value
		}
		if number == math.Trunc(number) &&
			!math.IsInf(number, 0) && !math.IsNaN(number) {
			if number >= math.MinInt64 && number <= math.MaxInt64 {
				return int64(number)
			}
			return importBigInt(
				strconv.FormatFloat(number, 'f', 0, 64))
		}
		return number
	case "boolean":
		switch strings.ToLower(trimmed) {
		case "true", "1", "yes":
			return true
		case "false", "0", "no":
			return false
		}
		return value
	case "dict":
		parsed, err := decodeImportJSON([]byte(trimmed))
		if err != nil {
			return value
		}
		return parsed
	}
	return value
}

// 💡 辞書へ入れられる値かどうか（JSONで保存できる形だけ）
func validateImportJSONValue(value interface{}, depth int) bool {
	if depth > maxStoreDictDepth {
		return false
	}
	switch typed := value.(type) {
	case nil, bool, int64, importBigInt:
		return true
	case float64:
		return !math.IsInf(typed, 0) && !math.IsNaN(typed)
	case string:
		return utf8.RuneCountInString(typed) <= maxStoreStringLength
	case *pyList:
		if len(typed.items) > maxStoreDictEntries {
			return false
		}
		for _, item := range typed.items {
			if !validateImportJSONValue(item, depth+1) {
				return false
			}
		}
		return true
	case *pyDict:
		if len(typed.keys) > maxStoreDictEntries {
			return false
		}
		for _, key := range typed.keys {
			keyText, ok := key.(string)
			if !ok || keyText == "" ||
				utf8.RuneCountInString(keyText) > 200 {
				return false
			}
			item, _ := typed.get(key)
			if !validateImportJSONValue(item, depth+1) {
				return false
			}
		}
		return true
	}
	return false
}

// 💡 storeへ入れる値の型と大きさを検査する
func validateImportValue(fieldName, typeName string,
	value interface{}) error {
	ok := false
	switch typeName {
	case "string":
		_, ok = value.(string)
	case "number":
		switch value.(type) {
		case int64, float64, importBigInt:
			ok = true
		}
	case "boolean":
		_, ok = value.(bool)
	case "dict":
		_, ok = value.(*pyDict)
	}
	if !ok {
		names := map[string]string{
			"string": "文字列", "number": "数値",
			"boolean": "真偽値", "dict": "辞書"}
		label, known := names[typeName]
		if !known {
			label = typeName
		}
		return &pySabaError{message: "store の項目 " + fieldName +
			" は" + label + "にしてください。"}
	}
	if typeName == "dict" {
		if !validateImportJSONValue(value, 0) {
			return &pySabaError{message: fmt.Sprintf(
				"store の項目 %s（辞書）には、文字列キーと、"+
					"文字列・数値・真偽値・none・リスト・辞書だけ"+
					"入れられます（項目は%d件まで、入れ子は%d段まで、"+
					"文字列は%d文字まで）。",
				fieldName, maxStoreDictEntries, maxStoreDictDepth,
				maxStoreStringLength)}
		}
		if utf8.RuneCountInString(importJSONText(value)) >
			maxStoreDictText {
			return &pySabaError{message: fmt.Sprintf(
				"store の項目 %s（辞書）が大きすぎます"+
					"（%d文字分まで）。", fieldName, maxStoreDictText)}
		}
	}
	if typeName == "string" {
		if utf8.RuneCountInString(value.(string)) >
			maxStoreStringLength {
			return &pySabaError{message: fmt.Sprintf(
				"store の項目 %s は%d文字以内にしてください。",
				fieldName, maxStoreStringLength)}
		}
	}
	if typeName == "number" {
		if number, isFloat := value.(float64); isFloat &&
			(math.IsInf(number, 0) || math.IsNaN(number)) {
			return &pySabaError{message: "store の項目 " + fieldName +
				" には有限の数値を入れてください。"}
		}
	}
	return nil
}

// 📌 取り込み先（メモリ / SQLite）

// 💡 取り込み先1件。既存キーの集合と、書く行をためる
type importBackend struct {
	path     string
	existing map[string]bool
	pending  []sqliteRow
}

// 💡 既存判定用のキー
func importKey(scope, scopeID, field string) string {
	return scope + "\x00" + scopeID + "\x00" + field
}

// 💡 保存先を開く（dry-runではファイルを作らない）
func openImportBackend(path string,
	dryRun bool) (*importBackend, error) {
	backend := &importBackend{path: path, existing: map[string]bool{}}
	if dryRun {
		return backend, nil
	}
	rows, err := sqliteLoadRows(path)
	if err != nil {
		if errors.Is(err, errSQLiteUnavailable) {
			return nil, err
		}
		return nil, &pySabaError{message: "store の保存先 " + path +
			" を開けませんでした。書き込める場所を指定してください。"}
	}
	for _, row := range rows {
		backend.existing[importKey(row.scope, row.scopeID,
			row.field)] = true
	}
	return backend, nil
}

// 💡 ためた行を書き込む
func (backend *importBackend) flush() error {
	if backend == nil || len(backend.pending) == 0 {
		return nil
	}
	if err := sqliteSaveRows(backend.path, backend.pending); err != nil {
		if errors.Is(err, errSQLiteUnavailable) {
			return err
		}
		return &pySabaError{message: "store への書き込みに" +
			"失敗しました。（" + backend.path + "）"}
	}
	backend.pending = nil
	return nil
}

// 📌 取り込み本体（migrate.py import_rows の移植）

// 💡 行をstore宣言で検査して取り込む
func importStoreRows(program *pyNode, rows []importRow,
	store, sharedStore *importBackend,
	opts *importStoreOptions) (*importReport, error) {
	type fieldDecl struct {
		name, typeName string
		shared         bool
	}
	decls := map[string][]fieldDecl{}
	for _, entry := range pyIter(program.fields["stores"]) {
		decl := entry.(*pyNode)
		scope := nodeStr(decl, "scope")
		var fields []fieldDecl
		for _, fieldEntry := range pyIter(decl.fields["fields"]) {
			field := fieldEntry.(*pyNode)
			fields = append(fields, fieldDecl{
				name:     nodeStr(field, "name"),
				typeName: nodeStr(field, "type_name"),
				shared: nodeBool(decl, "shared") ||
					nodeBool(field, "shared")})
		}
		decls[scope] = fields
	}
	report := &importReport{total: len(rows),
		fields: map[string]int{}}
	// 💡 先に全部検査してから書く（途中まで入る形にしない）
	type preparedRow struct {
		backend *importBackend
		row     importRow
		value   interface{}
	}
	var prepared []preparedRow
	for index, row := range rows {
		fields, known := decls[row.scope]
		if !known {
			return nil, &pySabaError{message: fmt.Sprintf(
				"移行元の%d件目: store %s の宣言がありません。"+
					"bot の store 宣言と合わせてください。",
				index+1, row.scope)}
		}
		var found *fieldDecl
		var names []string
		for i := range fields {
			names = append(names, fields[i].name)
			if fields[i].name == row.field {
				found = &fields[i]
			}
		}
		if found == nil {
			return nil, &pySabaError{message: fmt.Sprintf(
				"移行元の%d件目: %s_store に項目 %s がありません。"+
					"使えるのは %s です。",
				index+1, row.scope, row.field,
				strings.Join(names, "、"))}
		}
		if row.scope != "global" &&
			strings.TrimSpace(row.scopeID) == "" {
			return nil, &pySabaError{message: fmt.Sprintf(
				"移行元の%d件目: scope_id が空です。", index+1)}
		}
		converted := convertImportValue(found.typeName, row.value)
		if err := validateImportValue(found.name, found.typeName,
			converted); err != nil {
			return nil, &pySabaError{message: fmt.Sprintf(
				"移行元の%d件目: %s", index+1, err.Error())}
		}
		backend := store
		if found.shared {
			if sharedStore == nil {
				return nil, &pySabaError{message: row.scope + "." +
					row.field + " は shared の項目です。" +
					"--shared-store で共有storeの保存先を" +
					"指定してください。"}
			}
			backend = sharedStore
		}
		prepared = append(prepared, preparedRow{
			backend: backend, row: row, value: converted})
		report.fields[row.scope+"."+row.field]++
	}
	for _, item := range prepared {
		key := importKey(item.row.scope, item.row.scopeID,
			item.row.field)
		if !opts.overwrite && item.backend.existing[key] {
			report.skippedExisting++
			continue
		}
		if !opts.dryRun {
			item.backend.pending = append(item.backend.pending,
				sqliteRow{scope: item.row.scope,
					scopeID: item.row.scopeID,
					field:   item.row.field,
					value:   importJSONText(item.value)})
		}
		// 💡 同じ取り込み内の重複も既存として数える
		item.backend.existing[key] = true
		report.imported++
	}
	if err := store.flush(); err != nil {
		return nil, err
	}
	if err := sharedStore.flush(); err != nil {
		return nil, err
	}
	return report, nil
}

// 📌 import-store の実行本体（表示は呼び出し側）
func runImportStore(opts *importStoreOptions) (
	*importReport, string, error) {
	program, err := loadAndCheck(opts.file)
	if err != nil {
		return nil, "", err
	}
	rows, err := loadImportRows(opts)
	if err != nil {
		return nil, "", err
	}
	storePath := opts.store
	if storePath == "" {
		// 💡 既定は .saba ファイルの隣（例: bot.store.db）
		base := opts.file
		if ext := filepath.Ext(base); ext != "" &&
			len(filepath.Base(base)) > len(ext) {
			base = strings.TrimSuffix(base, ext)
		}
		storePath = base + ".store.db"
	}
	// 💡 dry-run では保存先ファイルを作らない
	store, err := openImportBackend(storePath, opts.dryRun)
	if err != nil {
		return nil, "", err
	}
	var sharedStore *importBackend
	if opts.sharedStore != "" {
		sharedStore, err = openImportBackend(opts.sharedStore,
			opts.dryRun)
		if err != nil {
			return nil, "", err
		}
	}
	report, err := importStoreRows(program, rows, store,
		sharedStore, opts)
	if err != nil {
		return nil, "", err
	}
	return report, storePath, nil
}

// 📌 import-store サブコマンド（Python版と同じ表示）
func cliImportStore(args []string) int {
	opts := &importStoreOptions{}
	valueFlags := map[string]*string{
		"--from": &opts.source, "--store": &opts.store,
		"--shared-store": &opts.sharedStore, "--table": &opts.table,
		"--scope": &opts.scope, "--field": &opts.field,
		"--id-column":    &opts.idColumn,
		"--value-column": &opts.valueColumn,
	}
	for i := 0; i < len(args); i++ {
		name, inline, hasInline := args[i], "", false
		if strings.HasPrefix(name, "--") {
			if cut := strings.Index(name, "="); cut >= 0 {
				name, inline, hasInline =
					name[:cut], name[cut+1:], true
			}
		}
		switch {
		case name == "--overwrite" && !hasInline:
			opts.overwrite = true
		case name == "--dry-run" && !hasInline:
			opts.dryRun = true
		case valueFlags[name] != nil:
			value := inline
			if !hasInline {
				if i+1 >= len(args) {
					fmt.Fprintln(os.Stderr,
						"エラー:", name, "には値が必要です。")
					return 2
				}
				i++
				value = args[i]
			}
			*valueFlags[name] = value
			if name == "--from" {
				opts.sourceSet = true
			}
		case !strings.HasPrefix(args[i], "-") && opts.file == "":
			opts.file = args[i]
		default:
			fmt.Fprintln(os.Stderr,
				"エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	if opts.file == "" || !opts.sourceSet {
		fmt.Fprintln(os.Stderr, "使い方: saba import-store "+
			"<file.saba> --from <移行元> [--store <保存先>] "+
			"[--shared-store <保存先>] [--table <表>] "+
			"[--scope <範囲>] [--field <項目>] "+
			"[--id-column <列>] [--value-column <列>] "+
			"[--overwrite] [--dry-run]")
		return 2
	}
	report, storePath, err := runImportStore(opts)
	if err != nil {
		return cliError(err)
	}
	label := "取り込み"
	if opts.dryRun {
		label = "dry-run（書き込みなし）"
	}
	fmt.Printf("%s: 全%d件、取り込み%d件、既存のため見送り%d件\n",
		label, report.total, report.imported,
		report.skippedExisting)
	var names []string
	for name := range report.fields {
		names = append(names, name)
	}
	sort.Strings(names)
	for _, name := range names {
		fmt.Printf("  %s: %d件\n", name, report.fields[name])
	}
	if !opts.dryRun {
		fmt.Println("保存先:", storePath)
	}
	return 0
}
