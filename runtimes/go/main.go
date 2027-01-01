// 📌 中間表現のGo実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、この実行系が同じIRを読む
// 💡 標準ライブラリのみでdry-runとDiscord実接続（Gateway・REST）を通す
// 🔐 安全機構（命令数上限・メンション無効化・未知版拒否）は他実行系と共通
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"math"
	"os"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"
)

// 💡 命令数上限は全実行系で共通の10000
const maxSteps = 10000

// 💡 対応するIRの版は1・2・3・4・5
var supportedIRVersions = []int{1, 2, 3, 4, 5}

// 📌 IR全体の入れ物
type IR struct {
	Format         string                   `json:"format"`
	Version        int                      `json:"version"`
	Bot            map[string]interface{}   `json:"bot"`
	Handlers       []map[string]interface{} `json:"handlers"`
	Commands       []map[string]interface{} `json:"commands"`
	CommandGroups  []map[string]interface{} `json:"command_groups"`
	Stores         []map[string]interface{} `json:"stores"`
	Schedules      []map[string]interface{} `json:"schedules"`
	Modals         []map[string]interface{} `json:"modals"`
	ContextMenus   []map[string]interface{} `json:"context_menus"`
	PrefixCommands []map[string]interface{} `json:"prefix_commands"`
	Reminders      []map[string]interface{} `json:"reminders"`
	Histories      []map[string]interface{} `json:"histories"`
	Functions      []map[string]interface{} `json:"functions"`
}

// 📌 キー順を保つJSONオブジェクト
// 💡 Node.js実行系のpayload・アクションとキー順までそろえるために使う
type ordered struct {
	keys []string
	vals map[string]interface{}
}

// 💡 キーと値の並びから順序付きオブジェクトを作る
// 💡 容量を指定して順序付きオブジェクトを作る
func newOrderedCap(capacity int) *ordered {
	if capacity <= 0 {
		return &ordered{vals: map[string]interface{}{}}
	}
	return &ordered{
		keys: make([]string, 0, capacity),
		vals: make(map[string]interface{}, capacity),
	}
}

// 💡 キーと値の並びから順序付きオブジェクトを作る
func newOrdered(pairs ...interface{}) *ordered {
	o := newOrderedCap(len(pairs) / 2)
	for i := 0; i+1 < len(pairs); i += 2 {
		key, ok := pairs[i].(string)
		if !ok {
			key = toText(pairs[i])
		}
		o.set(key, pairs[i+1])
	}
	return o
}

// 💡 既存キーは位置を保ったまま値を差し替える
func (o *ordered) set(key string, value interface{}) {
	if _, exists := o.vals[key]; !exists {
		o.keys = append(o.keys, key)
	}
	o.vals[key] = value
}

// 💡 指定キーの直後へ挿入する（既存なら位置を保って差し替え）
func (o *ordered) setAfter(after, key string,
	value interface{}) {
	if _, exists := o.vals[key]; exists {
		o.vals[key] = value
		return
	}
	index := len(o.keys)
	for i, existing := range o.keys {
		if existing == after {
			index = i + 1
			break
		}
	}
	o.keys = append(o.keys, "")
	copy(o.keys[index+1:], o.keys[index:])
	o.keys[index] = key
	o.vals[key] = value
}

// 💡 JSONをキー順付きで読む（数値は倍精度、他実行系と同じ）
func decodeOrderedJSON(data []byte) (interface{}, error) {
	decoder := json.NewDecoder(bytes.NewReader(data))
	value, err := readOrderedValue(decoder)
	if err != nil {
		return nil, err
	}
	if decoder.More() {
		return nil, fmt.Errorf("JSONの後ろに余分な内容があります")
	}
	return value, nil
}

// 💡 JSON値をキー順付きで1件読む
func readOrderedValue(
	decoder *json.Decoder) (interface{}, error) {
	token, err := decoder.Token()
	if err != nil {
		return nil, err
	}
	delim, isDelim := token.(json.Delim)
	if !isDelim {
		return token, nil
	}
	switch delim {
	case '{':
		record := newOrdered()
		for decoder.More() {
			keyToken, err := decoder.Token()
			if err != nil {
				return nil, err
			}
			key, _ := keyToken.(string)
			value, err := readOrderedValue(decoder)
			if err != nil {
				return nil, err
			}
			record.set(key, value)
		}
		if _, err := decoder.Token(); err != nil {
			return nil, err
		}
		return record, nil
	case '[':
		items := []interface{}{}
		for decoder.More() {
			value, err := readOrderedValue(decoder)
			if err != nil {
				return nil, err
			}
			items = append(items, value)
		}
		if _, err := decoder.Token(); err != nil {
			return nil, err
		}
		return items, nil
	}
	return nil, fmt.Errorf("JSONの形が正しくありません")
}

// 💡 無いキーはnilを返す
func (o *ordered) get(key string) interface{} {
	if o == nil {
		return nil
	}
	return o.vals[key]
}

// 💡 HTML符号化をせずNode.jsのJSON.stringifyへそろえて書き出す
// 💡 数値は正準表記（1.0は1、-0は0、有限でなければnull）
func marshalJSONValue(v interface{}) ([]byte, error) {
	var buf bytes.Buffer
	if err := writeJSONValue(&buf, v); err != nil {
		return nil, err
	}
	return buf.Bytes(), nil
}

// 💡 値をJSONとして書き足す（キー順はorderedの挿入順、
// 💡 mapはencoding/jsonと同じくキー順）
func writeJSONValue(buf *bytes.Buffer, v interface{}) error {
	switch typed := v.(type) {
	case nil:
		buf.WriteString("null")
	case bool:
		if typed {
			buf.WriteString("true")
		} else {
			buf.WriteString("false")
		}
	case float64:
		if math.IsNaN(typed) || math.IsInf(typed, 0) {
			buf.WriteString("null")
		} else {
			buf.WriteString(jsNumberText(typed))
		}
	case float32:
		return writeJSONValue(buf, float64(typed))
	case int:
		var scratch [24]byte
		buf.Write(strconv.AppendInt(scratch[:0], int64(typed), 10))
	case int64:
		var scratch [24]byte
		buf.Write(strconv.AppendInt(scratch[:0], typed, 10))
	case int32:
		var scratch [24]byte
		buf.Write(strconv.AppendInt(scratch[:0], int64(typed), 10))
	case uint64:
		var scratch [24]byte
		buf.Write(strconv.AppendUint(scratch[:0], typed, 10))
	case json.Number:
		if strings.ContainsAny(string(typed), ".eE") {
			number, err := typed.Float64()
			if err != nil || math.IsNaN(number) ||
				math.IsInf(number, 0) {
				buf.WriteString("null")
			} else {
				buf.WriteString(jsNumberText(number))
			}
		} else if string(typed) == "-0" {
			buf.WriteString("0")
		} else {
			buf.WriteString(string(typed))
		}
	case string:
		return writeJSONString(buf, typed)
	case *ordered:
		if typed == nil {
			buf.WriteString("null")
			return nil
		}
		buf.WriteByte('{')
		for i, key := range typed.keys {
			if i > 0 {
				buf.WriteByte(',')
			}
			if err := writeJSONString(buf, key); err != nil {
				return err
			}
			buf.WriteByte(':')
			if err := writeJSONValue(buf,
				typed.vals[key]); err != nil {
				return err
			}
		}
		buf.WriteByte('}')
	case *storeBucket:
		if typed == nil || typed.ordered == nil {
			buf.WriteString("null")
			return nil
		}
		return writeJSONValue(buf, typed.ordered)
	case *listValue:
		if typed == nil || typed.items == nil {
			buf.WriteString("[]")
			return nil
		}
		return writeJSONArray(buf, typed.items)
	case []interface{}:
		if typed == nil {
			buf.WriteString("null")
			return nil
		}
		return writeJSONArray(buf, typed)
	case []*ordered:
		buf.WriteByte('[')
		for i, item := range typed {
			if i > 0 {
				buf.WriteByte(',')
			}
			if err := writeJSONValue(buf, item); err != nil {
				return err
			}
		}
		buf.WriteByte(']')
	case []string:
		buf.WriteByte('[')
		for i, item := range typed {
			if i > 0 {
				buf.WriteByte(',')
			}
			if err := writeJSONString(buf, item); err != nil {
				return err
			}
		}
		buf.WriteByte(']')
	case map[string]interface{}:
		if typed == nil {
			buf.WriteString("null")
			return nil
		}
		keys := make([]string, 0, len(typed))
		for key := range typed {
			keys = append(keys, key)
		}
		sort.Strings(keys)
		buf.WriteByte('{')
		for i, key := range keys {
			if i > 0 {
				buf.WriteByte(',')
			}
			if err := writeJSONString(buf, key); err != nil {
				return err
			}
			buf.WriteByte(':')
			if err := writeJSONValue(buf, typed[key]); err != nil {
				return err
			}
		}
		buf.WriteByte('}')
	default:
		// 💡 構造体等は従来どおりencoding/jsonへ任せる
		var inner bytes.Buffer
		enc := json.NewEncoder(&inner)
		enc.SetEscapeHTML(false)
		if err := enc.Encode(v); err != nil {
			return err
		}
		buf.Write(bytes.TrimRight(inner.Bytes(), "\n"))
	}
	return nil
}

// 💡 配列をJSONとして書き足す
func writeJSONArray(buf *bytes.Buffer,
	items []interface{}) error {
	buf.WriteByte('[')
	for i, item := range items {
		if i > 0 {
			buf.WriteByte(',')
		}
		if err := writeJSONValue(buf, item); err != nil {
			return err
		}
	}
	buf.WriteByte(']')
	return nil
}

// 💡 文字列をHTML符号化なしでJSON文字列として書き足す
func writeJSONString(buf *bytes.Buffer, text string) error {
	const hex = "0123456789abcdef"
	buf.WriteByte('"')
	start := 0
	for i := 0; i < len(text); {
		if b := text[i]; b < utf8.RuneSelf {
			if b >= 0x20 && b != '\\' && b != '"' {
				i++
				continue
			}
			if start < i {
				buf.WriteString(text[start:i])
			}
			switch b {
			case '\\', '"':
				buf.WriteByte('\\')
				buf.WriteByte(b)
			case '\b':
				buf.WriteString(`\b`)
			case '\f':
				buf.WriteString(`\f`)
			case '\n':
				buf.WriteString(`\n`)
			case '\r':
				buf.WriteString(`\r`)
			case '\t':
				buf.WriteString(`\t`)
			default:
				buf.WriteString(`\u00`)
				buf.WriteByte(hex[b>>4])
				buf.WriteByte(hex[b&0x0f])
			}
			i++
			start = i
			continue
		}
		r, size := utf8.DecodeRuneInString(text[i:])
		if r == utf8.RuneError && size == 1 {
			if start < i {
				buf.WriteString(text[start:i])
			}
			buf.WriteString(`\ufffd`)
			i += size
			start = i
			continue
		}
		if r == '\u2028' || r == '\u2029' {
			if start < i {
				buf.WriteString(text[start:i])
			}
			if r == '\u2028' {
				buf.WriteString(`\u2028`)
			} else {
				buf.WriteString(`\u2029`)
			}
			i += size
			start = i
			continue
		}
		i += size
	}
	if start < len(text) {
		buf.WriteString(text[start:])
	}
	buf.WriteByte('"')
	return nil
}

// 💡 挿入順のままJSONへ変換する
func (o *ordered) MarshalJSON() ([]byte, error) {
	var buf bytes.Buffer
	buf.WriteByte('{')
	for i, key := range o.keys {
		if i > 0 {
			buf.WriteByte(',')
		}
		if err := writeJSONString(&buf, key); err != nil {
			return nil, err
		}
		buf.WriteByte(':')
		if err := writeJSONValue(&buf, o.vals[key]); err != nil {
			return nil, err
		}
	}
	buf.WriteByte('}')
	return buf.Bytes(), nil
}

type flow struct {
	kind  string
	value interface{}
	line  int
}

// 💡 制御の流れをerrorとして運ぶための表示
func (f *flow) Error() string {
	return "flow: " + f.kind
}

// 📌 行番号付きの実行時エラー（catchのlineへ渡す）
type sabaError struct {
	message string
	line    int
}

// 💡 エラー文面そのままを返す
func (e *sabaError) Error() string {
	return e.message
}

// 💡 catch変数へ入れるエラーレコード（本体と同じ形）
func catchRecord(err error, tryLine int) *ordered {
	if f, ok := err.(*flow); ok && f.kind == "throw" {
		message := ""
		if record := obj(f.value); record != nil {
			if inner, exists := record["message"]; exists {
				message = toText(inner)
			} else {
				message = toText(f.value)
			}
		} else {
			message = toText(f.value)
		}
		line := f.line
		if line <= 0 {
			line = tryLine
		}
		return newOrdered("message", message,
			"line", float64(line), "filename", "")
	}
	line := tryLine
	if e, ok := err.(*sabaError); ok && e.line > 0 {
		line = e.line
	}
	return newOrdered("message", err.Error(),
		"line", float64(line), "filename", "")
}

// 📌 IRを実行する仮想機械
type VM struct {
	ir              *IR
	actions         []*ordered
	steps           int
	functions       map[string]map[string]interface{}
	storeData       map[string]interface{}
	storePath       string
	sharedData      map[string]interface{}
	sharedStorePath string
	storeOrder      []string
	sharedOrder     []string
	commandIndex    map[string]map[string]interface{}
	handlerIndex    map[string][]map[string]interface{}
	// 💡 IR v5ホスト境界の状態（dry-run・実接続・決定的応答）
	dryRun bool
	host   hostBoundary
	// 💡 音声状態はサーバーごとに保持し、voice.* へ反映する
	voiceStatuses map[string]*ordered
	voiceQueues   map[string][]string
	// 💡 storeビューは使い回す（毎イベントの再生成を避ける）
	storeViews     map[string]interface{}
	hostCounter    int
	messageCounter int
	lastMessage    interface{}
	rngState       uint32
	// 💡 saba test の偽Discord状態（fake.py 相当。dry-runとは分ける）
	testFake      bool
	fakeHistory   []*ordered
	fakeChannelID string
	fakeBot       interface{}
}

// 💡 値の文字列化（Node.js実行系のString()へそろえる）
func toText(v interface{}) string {
	switch t := v.(type) {
	case nil:
		return ""
	case bool:
		if t {
			return "true"
		}
		return "false"
	case float64:
		return jsNumberText(t)
	case int:
		return strconv.Itoa(t)
	case int64:
		return strconv.FormatInt(t, 10)
	case string:
		return t
	case *listValue:
		return joinListText(t.items)
	case []interface{}:
		return joinListText(t)
	default:
		// 💡 レコードの文字列化はNode.jsと同じ表記にする
		return "[object Object]"
	}
}

// 💡 リスト要素をカンマ区切り文字列へ変換する
func joinListText(items []interface{}) string {
	if len(items) == 0 {
		return ""
	}
	if len(items) == 1 {
		if items[0] == nil {
			return ""
		}
		return toText(items[0])
	}
	var b strings.Builder
	for i, item := range items {
		if i > 0 {
			b.WriteByte(',')
		}
		if item != nil {
			b.WriteString(toText(item))
		}
	}
	return b.String()
}

// 💡 数値の正準表記（JSのString(number)と同じ形）
// 💡 整数値は小数点なし（1.0は1）、-0は0、指数表記は
// 💡 絶対値が1e21以上か1e-6未満（0を除く）のときだけ使う
func jsNumberText(t float64) string {
	if math.IsNaN(t) {
		return "NaN"
	}
	if math.IsInf(t, 1) {
		return "Infinity"
	}
	if math.IsInf(t, -1) {
		return "-Infinity"
	}
	if t == 0 {
		return "0"
	}
	if t == math.Trunc(t) && t >= -(1<<53) && t <= (1<<53) {
		return strconv.FormatInt(int64(t), 10)
	}
	sign := ""
	if t < 0 {
		sign = "-"
	}
	// 💡 指数表記から最短数字列と10進指数を取り出す
	sci := strconv.FormatFloat(math.Abs(t), 'e', -1, 64)
	mantissa, expText, _ := strings.Cut(sci, "e")
	exponent, _ := strconv.Atoi(expText)
	digits := strings.TrimRight(
		strings.Replace(mantissa, ".", "", 1), "0")
	if digits == "" {
		digits = "0"
	}
	// 💡 小数点の位置（値 = 0.<digits> × 10^point）
	point := exponent + 1
	count := len(digits)
	switch {
	case count <= point && point <= 21:
		return sign + digits + strings.Repeat("0", point-count)
	case 0 < point && point <= 21:
		return sign + digits[:point] + "." + digits[point:]
	case -6 < point && point <= 0:
		return sign + "0." + strings.Repeat("0", -point) + digits
	default:
		if count > 1 {
			mantissa = digits[:1] + "." + digits[1:]
		} else {
			mantissa = digits
		}
		expSign := "+"
		if exponent < 0 {
			expSign = "-"
			exponent = -exponent
		}
		return fmt.Sprintf("%s%se%s%d",
			sign, mantissa, expSign, exponent)
	}
}

// 💡 JSONへ書く数値（有限でなければnull）
func jsJSONNumberText(value float64) string {
	if math.IsNaN(value) || math.IsInf(value, 0) {
		return "null"
	}
	return jsNumberText(value)
}

// 💡 JSON数値トークンを正準表記へ（整数は原文のまま保つ）
func canonicalJSONNumberText(text string) string {
	trimmed := strings.TrimPrefix(text, "-")
	if trimmed != "" &&
		strings.Trim(trimmed, "0123456789") == "" {
		return text
	}
	value, err := strconv.ParseFloat(text, 64)
	if err != nil {
		return text
	}
	return jsJSONNumberText(value)
}

// 📌 参照型のリスト（append・添字代入が元の変数へ効くようにする）
type listValue struct {
	items []interface{}
}

// 💡 リストをJSON配列として書き出す
func (l *listValue) MarshalJSON() ([]byte, error) {
	if l == nil || l.items == nil {
		return []byte("[]"), nil
	}
	return marshalJSONValue(l.items)
}

// 💡 リストとして読める値なら中身を返す
func listItems(v interface{}) ([]interface{}, bool) {
	switch t := v.(type) {
	case *listValue:
		return t.items, true
	case []interface{}:
		return t, true
	}
	return nil, false
}

// 💡 値の深い複製（store既定値・履歴・reminder一覧で使う）
func cloneValue(v interface{}) interface{} {
	switch t := v.(type) {
	case *listValue:
		items := make([]interface{}, len(t.items))
		for i, item := range t.items {
			items[i] = cloneValue(item)
		}
		return &listValue{items: items}
	case []interface{}:
		items := make([]interface{}, len(t))
		for i, item := range t {
			items[i] = cloneValue(item)
		}
		return &listValue{items: items}
	case *storeBucket:
		out := newOrdered()
		for _, key := range t.keys {
			out.set(key, cloneValue(t.vals[key]))
		}
		return out
	case *ordered:
		out := newOrdered()
		for _, key := range t.keys {
			out.set(key, cloneValue(t.vals[key]))
		}
		return out
	case map[string]interface{}:
		out := map[string]interface{}{}
		for key, item := range t {
			out[key] = cloneValue(item)
		}
		return out
	default:
		return v
	}
}

// 💡 JSONから読んだ配列を参照型リストへ変換する（保存先の読み戻し用）
func wrapLists(v interface{}) interface{} {
	switch t := v.(type) {
	case []interface{}:
		items := make([]interface{}, len(t))
		for i, item := range t {
			items[i] = wrapLists(item)
		}
		return &listValue{items: items}
	case *storeBucket:
		for _, key := range t.keys {
			t.vals[key] = wrapLists(t.vals[key])
		}
		return t
	case *ordered:
		for _, key := range t.keys {
			t.vals[key] = wrapLists(t.vals[key])
		}
		return t
	case map[string]interface{}:
		for key, item := range t {
			// 💡 履歴・reminderの内部配列は素の配列のまま保つ
			if key == "__histories__" || key == "__reminders__" ||
				key == "__reminder_contexts__" {
				continue
			}
			t[key] = wrapLists(item)
		}
		return t
	default:
		return v
	}
}

// 💡 オブジェクトのキー一覧（順序付きは挿入順、リストは添字）
func objectKeys(v interface{}) ([]string, bool) {
	if o, ok := v.(*storeBucket); ok {
		return append([]string{}, o.keys...), true
	}
	if o, ok := v.(*ordered); ok {
		return append([]string{}, o.keys...), true
	}
	if m, ok := v.(map[string]interface{}); ok {
		keys := make([]string, 0, len(m))
		for key := range m {
			keys = append(keys, key)
		}
		sort.Strings(keys)
		return keys, true
	}
	if items, ok := listItems(v); ok {
		keys := make([]string, len(items))
		for i := range items {
			keys[i] = fmt.Sprintf("%d", i)
		}
		return keys, true
	}
	if text, ok := v.(string); ok {
		keys := make([]string, textLen(text))
		for i := range keys {
			keys[i] = fmt.Sprintf("%d", i)
		}
		return keys, true
	}
	return nil, false
}

// 💡 オブジェクト・リストからキーで値を取る
func objectGet(v interface{}, key string) (interface{}, bool) {
	if text, ok := v.(string); ok {
		i, err := parseIndexKey(key)
		runes := []rune(text)
		if err == nil && i >= 0 && i < len(runes) {
			return string(runes[i]), true
		}
		return nil, false
	}
	if items, ok := listItems(v); ok {
		i, err := parseIndexKey(key)
		if err == nil && i >= 0 && i < len(items) {
			return items[i], true
		}
		return nil, false
	}
	if m := obj(v); m != nil {
		value, exists := m[key]
		return value, exists
	}
	return nil, false
}

// 💡 オブジェクトへキーで値を入れる（順序付きはキー順も保つ）
func objectSet(v interface{}, key string, value interface{}) bool {
	if o, ok := v.(*storeBucket); ok {
		o.set(key, value)
		if target := o.targets[key]; target != nil {
			target[key] = value
		}
		return true
	}
	if o, ok := v.(*ordered); ok {
		o.set(key, value)
		return true
	}
	if m, ok := v.(map[string]interface{}); ok {
		m[key] = value
		return true
	}
	return false
}

// 💡 オブジェクトからキーを消して元の値を返す
func objectDelete(v interface{}, key string) (interface{}, bool) {
	if o, ok := v.(*storeBucket); ok {
		value, exists := objectDelete(o.ordered, key)
		if exists {
			if target := o.targets[key]; target != nil {
				delete(target, key)
			}
		}
		return value, exists
	}
	if o, ok := v.(*ordered); ok {
		value, exists := o.vals[key]
		if exists {
			delete(o.vals, key)
			for i, k := range o.keys {
				if k == key {
					o.keys = append(o.keys[:i], o.keys[i+1:]...)
					break
				}
			}
		}
		return value, exists
	}
	if m, ok := v.(map[string]interface{}); ok {
		value, exists := m[key]
		delete(m, key)
		return value, exists
	}
	return nil, false
}

// 💡 添字キーを整数として読む
func parseIndexKey(key string) (int, error) {
	n, err := strconv.Atoi(key)
	return n, err
}

func neutralize(text string, allow ...[]interface{}) string {
	if !strings.ContainsRune(text, '@') {
		return text
	}
	allowEveryone := false
	allowHere := false
	if len(allow) > 0 {
		for _, v := range allow[0] {
			switch toText(v) {
			case "everyone":
				allowEveryone = true
			case "here":
				allowHere = true
			}
		}
	}
	if !allowEveryone {
		text = strings.ReplaceAll(text, "@everyone", "@ everyone")
	}
	if !allowHere && !allowEveryone {
		text = strings.ReplaceAll(text, "@here", "@ here")
	}
	return text
}

func truthy(v interface{}) bool {
	switch t := v.(type) {
	case nil:
		return false
	case bool:
		return t
	case float64:
		return t != 0
	case string:
		return t != ""
	default:
		return true
	}
}

func asFloat(v interface{}) float64 {
	if f, ok := v.(float64); ok {
		return f
	}
	return 0
}

func suggestion(name string, candidates []string) string {
	dist := func(a, b string) int {
		ra, rb := []rune(a), []rune(b)
		dp := make([][]int, len(ra)+1)
		for i := range dp {
			dp[i] = make([]int, len(rb)+1)
			dp[i][0] = i
		}
		for j := range dp[0] {
			dp[0][j] = j
		}
		for i := 1; i <= len(ra); i++ {
			for j := 1; j <= len(rb); j++ {
				cost := 1
				if ra[i-1] == rb[j-1] {
					cost = 0
				}
				dp[i][j] = min3(dp[i-1][j]+1, dp[i][j-1]+1,
					dp[i-1][j-1]+cost)
			}
		}
		return dp[len(ra)][len(rb)]
	}
	seen := map[string]bool{}
	var close []string
	for _, c := range candidates {
		if seen[c] {
			continue
		}
		seen[c] = true
		limit := len([]rune(name)) / 3
		if limit < 1 {
			limit = 1
		}
		if dist(name, c) <= limit {
			close = append(close, c)
		}
	}
	if len(close) == 1 {
		return "もしかして " + close[0] + " ですか。"
	}
	return ""
}

func min3(a, b, c int) int {
	m := a
	if b < m {
		m = b
	}
	if c < m {
		m = c
	}
	return m
}

func str(m map[string]interface{}, key string) string {
	if v, ok := m[key].(string); ok {
		return v
	}
	return ""
}

func list(m map[string]interface{}, key string) []interface{} {
	if v, ok := m[key].([]interface{}); ok {
		return v
	}
	return nil
}

// 💡 値がオブジェクトならmapとして返す
func obj(v interface{}) map[string]interface{} {
	if m, ok := v.(map[string]interface{}); ok {
		return m
	}
	if o, ok := v.(*storeBucket); ok {
		return o.vals
	}
	if o, ok := v.(*ordered); ok {
		return o.vals
	}
	return nil
}

// 💡 値が配列ならそのまま、違えば空配列を返す
func listOf(v interface{}) []interface{} {
	if items, ok := listItems(v); ok {
		return items
	}
	return []interface{}{}
}

// 💡 真偽値として読む（真以外は偽）
func boolOf(v interface{}) bool {
	return v == true
}

// 💡 対象のid・name・文字列化の順で表示名を取る
func targetLabel(v interface{}) interface{} {
	if m := obj(v); m != nil {
		if m["id"] != nil {
			return m["id"]
		}
		return m["name"]
	}
	return toText(v)
}

func (vm *VM) storeFor(scopeName string,
	context map[string]interface{},
	memberID, guildID interface{}) (interface{}, error) {
	var decl map[string]interface{}
	for _, st := range vm.ir.Stores {
		if str(st, "scope") == scopeName {
			decl = st
		}
	}
	if decl == nil {
		return nil, fmt.Errorf(
			"%s のstoreが宣言されていません。"+
				"store %s { ... } を追加してください。",
			scopeName, scopeName)
	}
	gid := "dry-run-guild"
	if guildID != nil {
		gid = toText(guildID)
	} else if g := obj(context["guild"]); g != nil && g["id"] != nil {
		gid = toText(g["id"])
	}
	mid := "dry-run-member"
	if memberID != nil {
		mid = toText(memberID)
	} else if m := obj(context["member"]); m != nil && m["id"] != nil {
		mid = toText(m["id"])
	} else if m := obj(context["author"]); m != nil && m["id"] != nil {
		mid = toText(m["id"])
	}
	key := "global"
	if scopeName == "guild" {
		key = "guild:" + gid
	} else if scopeName != "global" {
		key = "member:" + gid + ":" + mid
	}
	viewKey := scopeName + ":" + key
	if vm.storeViews == nil {
		vm.storeViews = map[string]interface{}{}
	}
	if cached, exists := vm.storeViews[viewKey]; exists {
		return cached, nil
	}
	bucket := &storeBucket{ordered: newOrdered(),
		targets: map[string]map[string]interface{}{}}
	for _, fv := range list(decl, "fields") {
		f := obj(fv)
		name := str(f, "name")
		shared := f["shared"] == true
		if shared && vm.host != nil && vm.sharedStorePath == "" {
			return nil, fmt.Errorf("共有store項目には " +
				"SABA_SHARED_STORE_PATH の指定が必要です。")
		}
		var target map[string]interface{}
		if shared {
			target = vm.dataBucket(true, key)
		} else {
			target = vm.dataBucket(false, key)
		}
		if _, exists := target[name]; !exists {
			if f["has_default"] == true {
				target[name] = wrapLists(cloneValue(f["default"]))
			} else {
				target[name] = nil
			}
		}
		bucket.set(name, target[name])
		bucket.targets[name] = target
	}
	vm.storeViews[viewKey] = bucket
	return bucket, nil
}

// 💡 サーバーごとの音声状態（voice.connected 等の実体）
func (vm *VM) voiceStatusFor(guildID string,
	provided interface{}) *ordered {
	if vm.voiceStatuses == nil {
		vm.voiceStatuses = map[string]*ordered{}
		vm.voiceQueues = map[string][]string{}
	}
	if status, exists := vm.voiceStatuses[guildID]; exists {
		return status
	}
	status := initialVoiceStatus()
	queue := []string{}
	if record := obj(provided); record != nil {
		if _, exists := record["connected"]; exists {
			// 💡 ホストが渡した実状態の写しを初期値として採用する
			for _, key := range status.keys {
				if value, exists := record[key]; exists {
					status.set(key, wrapLists(cloneValue(value)))
				}
			}
			if count, ok := voiceNumber(
				status.get("queue_count")); ok {
				for i := 0; i < int(count); i++ {
					queue = append(queue, "")
				}
			}
		}
	}
	vm.voiceStatuses[guildID] = status
	vm.voiceQueues[guildID] = queue
	return status
}

// 💡 サイドカー応答のstatusで写しを更新する
func (vm *VM) updateVoiceStatus(guildID string,
	provided interface{}) {
	record := obj(provided)
	if record == nil {
		return
	}
	status := vm.voiceStatusFor(guildID, nil)
	for _, key := range voiceStatusKeys {
		if value, exists := record[key]; exists {
			status.set(key, wrapLists(cloneValue(value)))
		}
	}
	queue := vm.voiceQueues[guildID]
	wanted := 0
	if count, ok := voiceNumber(status.get("queue_count")); ok {
		wanted = int(count)
	}
	for len(queue) > wanted {
		queue = queue[:len(queue)-1]
	}
	for len(queue) < wanted {
		queue = append(queue, "")
	}
	vm.voiceQueues[guildID] = queue
}

func (vm *VM) scope(
	context map[string]interface{}) (map[string]interface{}, error) {
	scope := make(map[string]interface{},
		len(context)+len(vm.ir.Stores)+2)
	for k, v := range context {
		scope[k] = v
	}
	scope["__context__"] = context
	if vm.testFake {
		if channel := obj(context["channel"]); channel != nil {
			vm.fakeChannelID = toText(channel["id"])
		}
		if context["bot"] != nil {
			vm.fakeBot = context["bot"]
		}
	}
	guildID := ""
	if guild := obj(context["guild"]); guild != nil {
		guildID = toText(guild["id"])
	}
	scope["voice"] = vm.voiceStatusFor(guildID, context["voice"])
	for _, st := range vm.ir.Stores {
		bucket, err := vm.storeFor(str(st, "scope"), context,
			nil, nil)
		if err != nil {
			return nil, err
		}
		scope[str(st, "scope")+"_store"] = bucket
	}
	return scope, nil
}

func (vm *VM) saveStore() error {
	if vm.storePath != "" {
		if err := vm.saveStorePath(vm.storePath, false); err != nil {
			return err
		}
	}
	if vm.sharedStorePath != "" {
		if err := vm.saveStorePath(vm.sharedStorePath, true); err != nil {
			return err
		}
	}
	return nil
}

// 💡 ブロックスコープ（runtime._exec_block と同じ）。
// 💡 ブロック内でletし直した既存の名前は外側の値へ戻し、
// 💡 初めてletした名前は外でも使える。代入はそのまま残る
func (vm *VM) execBlock(body []interface{},
	scope map[string]interface{}) error {
	names := map[string]bool{}
	stack := append([]interface{}{}, body...)
	for len(stack) > 0 {
		item := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		stmt := obj(item)
		if stmt == nil {
			continue
		}
		if str(stmt, "op") == "let" {
			names[str(stmt, "name")] = true
		}
		for _, attr := range []string{
			"then", "else", "body", "catch_body",
			"finally_body"} {
			stack = append(stack, list(stmt, attr)...)
		}
	}
	shadowed := map[string]interface{}{}
	for name := range names {
		if value, exists := scope[name]; exists {
			shadowed[name] = value
		}
	}
	var result error
	for _, sv := range body {
		if err := vm.stmt(obj(sv), scope); err != nil {
			result = err
			break
		}
	}
	for name, value := range shadowed {
		scope[name] = value
	}
	return result
}

func (vm *VM) runBody(body []interface{},
	scope map[string]interface{}) error {
	for _, sv := range body {
		if err := vm.stmt(obj(sv), scope); err != nil {
			if f, ok := err.(*flow); ok && f.kind == "stop" {
				return nil
			}
			return err
		}
	}
	return nil
}

func (vm *VM) applyAssign(current, value interface{},
	op string) (interface{}, error) {
	if op == "=" || op == "" {
		return value, nil
	}
	base := current
	if base == nil {
		base = float64(0)
	}
	switch op {
	case "+=":
		return plusValues(base, value), nil
	case "-=":
		return toNumber(base) - toNumber(value), nil
	case "*=":
		return toNumber(base) * toNumber(value), nil
	case "/=":
		return toNumber(base) / toNumber(value), nil
	}
	return nil, fmt.Errorf("代入演算子に対応していません: %s", op)
}

func (vm *VM) histories() map[string]interface{} {
	h := obj(vm.storeData["__histories__"])
	if h == nil {
		h = map[string]interface{}{}
		vm.storeData["__histories__"] = h
		vm.trackStoreKey(false, "__histories__")
	}
	return h
}

func (vm *VM) pendingReminders() []interface{} {
	if v, ok := vm.storeData["__reminders__"].([]interface{}); ok {
		return v
	}
	v := []interface{}{}
	vm.storeData["__reminders__"] = v
	vm.trackStoreKey(false, "__reminders__")
	return v
}

func (vm *VM) setPendingReminders(v []interface{}) {
	vm.storeData["__reminders__"] = v
	vm.trackStoreKey(false, "__reminders__")
}

// 💡 式があれば評価し、無ければnilを返す
func (vm *VM) exprOrNil(raw interface{},
	scope map[string]interface{}) (interface{}, error) {
	if raw == nil {
		return nil, nil
	}
	return vm.expr(obj(raw), scope)
}

// 💡 式を評価してメンション無効化済みの文字列にする
func (vm *VM) textExpr(raw interface{},
	scope map[string]interface{},
	allow []interface{}) (interface{}, error) {
	if raw == nil {
		return nil, nil
	}
	v, err := vm.expr(obj(raw), scope)
	if err != nil {
		return nil, err
	}
	return neutralize(toText(v), allow), nil
}

// 📌 payloadの評価（Node.js実行系のpayload()が正本でキー順もそろえる）
func (vm *VM) payload(raw interface{},
	scope map[string]interface{}) (*ordered, error) {
	payload := obj(raw)
	if payload == nil {
		return nil, nil
	}
	allow := list(payload, "allow_mentions")
	embeds, err := vm.evalEmbeds(list(payload, "embeds"), scope, allow)
	if err != nil {
		return nil, err
	}
	rawButtons := list(payload, "buttons")
	buttons := make([]interface{}, 0, len(rawButtons))
	for _, bv := range rawButtons {
		b := obj(bv)
		label, err := vm.textExpr(b["label"], scope, allow)
		if err != nil {
			return nil, err
		}
		url, err := vm.exprOrNil(b["url"], scope)
		if err != nil {
			return nil, err
		}
		emoji, err := vm.exprOrNil(b["emoji"], scope)
		if err != nil {
			return nil, err
		}
		style := str(b, "style")
		if style == "" {
			style = "primary"
		}
		buttons = append(buttons, newOrdered(
			"id", str(b, "id"), "label", label, "style", style,
			"url", url, "emoji", emoji,
			"disabled", b["disabled"] == true,
			"persistent", b["persistent"] == true))
	}
	rawSelects := list(payload, "selects")
	selects := make([]interface{}, 0, len(rawSelects))
	for _, sv := range rawSelects {
		sel := obj(sv)
		kind := str(sel, "kind")
		if kind == "" {
			kind = "string"
		}
		placeholder, err := vm.textExpr(
			sel["placeholder"], scope, allow)
		if err != nil {
			return nil, err
		}
		rawOptions := list(sel, "options")
		options := make([]interface{}, 0, len(rawOptions))
		for _, ov := range rawOptions {
			o := obj(ov)
			value, err := vm.exprOrNil(o["value"], scope)
			if err != nil {
				return nil, err
			}
			label, err := vm.textExpr(o["label"], scope, allow)
			if err != nil {
				return nil, err
			}
			description, err := vm.textExpr(
				o["description"], scope, allow)
			if err != nil {
				return nil, err
			}
			emoji, err := vm.exprOrNil(o["emoji"], scope)
			if err != nil {
				return nil, err
			}
			options = append(options, newOrdered(
				"value", value, "label", label,
				"description", description, "emoji", emoji,
				"default", o["default"] == true))
		}
		minValues := sel["min_values"]
		if minValues == nil {
			minValues = float64(1)
		}
		maxValues := sel["max_values"]
		if maxValues == nil {
			maxValues = float64(1)
		}
		channelTypes := list(sel, "channel_types")
		if channelTypes == nil {
			channelTypes = []interface{}{}
		}
		def, err := vm.exprOrNil(sel["default"], scope)
		if err != nil {
			return nil, err
		}
		selects = append(selects, newOrdered(
			"id", str(sel, "id"), "kind", kind,
			"placeholder", placeholder, "options", options,
			"min_values", minValues, "max_values", maxValues,
			"disabled", sel["disabled"] == true,
			"persistent", sel["persistent"] == true,
			"channel_types", channelTypes, "default", def))
	}
	var poll interface{}
	if rawPoll := obj(payload["poll"]); rawPoll != nil {
		question, err := vm.textExpr(
			rawPoll["question"], scope, allow)
		if err != nil {
			return nil, err
		}
		rawAnswers := list(rawPoll, "answers")
		answers := make([]interface{}, 0, len(rawAnswers))
		for _, av := range rawAnswers {
			a := obj(av)
			text, err := vm.textExpr(a["text"], scope, allow)
			if err != nil {
				return nil, err
			}
			emoji, err := vm.exprOrNil(a["emoji"], scope)
			if err != nil {
				return nil, err
			}
			answers = append(answers, newOrdered(
				"text", text, "emoji", emoji))
		}
		duration, err := vm.exprOrNil(
			rawPoll["duration_hours"], scope)
		if err != nil {
			return nil, err
		}
		poll = newOrdered(
			"question", question, "answers", answers,
			"duration_hours", duration,
			"multiple", rawPoll["multiple"] == true)
	}
	content, err := vm.textExpr(payload["content"], scope, allow)
	if err != nil {
		return nil, err
	}
	reference, err := vm.exprOrNil(payload["reference"], scope)
	if err != nil {
		return nil, err
	}
	rawStickers := list(payload, "stickers")
	stickers := make([]interface{}, 0, len(rawStickers))
	for _, stv := range rawStickers {
		v, err := vm.expr(obj(stv), scope)
		if err != nil {
			return nil, err
		}
		stickers = append(stickers, v)
	}
	rawMediaURLs := list(payload, "media_urls")
	mediaURLs := make([]interface{}, 0, len(rawMediaURLs))
	for _, mv := range rawMediaURLs {
		pair, _ := mv.([]interface{})
		if len(pair) < 2 {
			continue
		}
		v, err := vm.expr(obj(pair[1]), scope)
		if err != nil {
			return nil, err
		}
		mediaURLs = append(mediaURLs,
			[]interface{}{pair[0], toText(v)})
	}
	rawTargets := list(payload, "allow_targets")
	targets := make([]interface{}, 0, len(rawTargets))
	for _, tv := range rawTargets {
		v, err := vm.expr(obj(tv), scope)
		if err != nil {
			return nil, err
		}
		targets = append(targets, v)
	}
	rawPages := list(payload, "pages")
	pages := make([]interface{}, 0, len(rawPages))
	for _, pv := range rawPages {
		page := obj(pv)
		pageContent, err := vm.textExpr(
			page["content"], scope, allow)
		if err != nil {
			return nil, err
		}
		pageEmbeds, err := vm.evalEmbeds(
			list(page, "embeds"), scope, allow)
		if err != nil {
			return nil, err
		}
		pages = append(pages, newOrdered(
			"content", pageContent,
			"embeds", pageEmbeds))
	}
	layout, err := vm.layoutEval(payload["layout"], scope, allow)
	if err != nil {
		return nil, err
	}
	rawAttachments := list(payload, "attachments")
	attachments := make([]interface{}, 0, len(rawAttachments))
	for _, av := range rawAttachments {
		v, err := vm.expr(obj(av), scope)
		if err != nil {
			return nil, err
		}
		attachments = append(attachments, hostSummary(v))
	}
	if allow == nil {
		allow = []interface{}{}
	}
	result := newOrdered(
		"content", content, "embeds", embeds,
		"buttons", buttons, "selects", selects, "poll", poll,
		"reference", reference, "stickers", stickers,
		"media_urls", mediaURLs, "pages", pages,
		"timeout", payload["timeout"],
		"owner_only", payload["owner_only"] == true,
		"silent", payload["silent"] == true,
		"allow_mentions", allow, "allow_targets", targets,
		"attachments", attachments,
		"clear_attachments", payload["clear_attachments"] == true)
	// 💡 layoutが無いときはキー自体を出さない
	// 💡 （他実行系のdry-run出力とそろえる）
	if layout != nil {
		result.setAfter("pages", "layout", layout)
	}
	return result, nil
}

// 💡 Embed配列を評価する（payloadとページ内Embedで共用）
func (vm *VM) evalEmbeds(rawEmbeds []interface{},
	scope map[string]interface{},
	allow []interface{}) ([]interface{}, error) {
	embeds := make([]interface{}, 0, len(rawEmbeds))
	for _, ev := range rawEmbeds {
		embed := obj(ev)
		rawItems := list(embed, "items")
		item := newOrderedCap(len(rawItems) + 1)
		for _, iv := range rawItems {
			parts, _ := iv.([]interface{})
			if len(parts) < 2 {
				continue
			}
			v, err := vm.expr(obj(parts[1]), scope)
			if err != nil {
				return nil, err
			}
			if text, ok := v.(string); ok {
				v = neutralize(text, allow)
			}
			item.set(toText(parts[0]), v)
		}
		rawFields := list(embed, "fields")
		fields := make([]interface{}, 0, len(rawFields))
		for _, fv := range rawFields {
			f := obj(fv)
			name, err := vm.textExpr(f["name"], scope, allow)
			if err != nil {
				return nil, err
			}
			value, err := vm.textExpr(f["value"], scope, allow)
			if err != nil {
				return nil, err
			}
			fields = append(fields, newOrdered(
				"name", name, "value", value,
				"inline", f["inline"] == true))
		}
		item.set("fields", fields)
		embeds = append(embeds, item)
	}
	return embeds, nil
}

// 💡 メッセージ系アクションを組み立てる（selects・pollも直下へ載せる）
func (vm *VM) messageAction(kind string,
	stmt map[string]interface{},
	scope map[string]interface{}) (*ordered, error) {
	payload, err := vm.payload(stmt["payload"], scope)
	if err != nil {
		return nil, err
	}
	text := ""
	if payload != nil && payload.vals["content"] != nil {
		text = toText(payload.vals["content"])
	} else if stmt["value"] != nil {
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return nil, err
		}
		var allow []interface{}
		if payload != nil {
			allow = listOf(payload.vals["allow_mentions"])
		}
		text = neutralize(toText(v), allow)
	}
	capacity := 3
	if payload != nil {
		capacity = 10
	}
	action := newOrderedCap(capacity)
	action.set("kind", kind)
	action.set("text", text)
	if payload != nil {
		action.set("payload", payload)
		action.set("embeds", payload.vals["embeds"])
		action.set("buttons", payload.vals["buttons"])
		action.set("selects", payload.vals["selects"])
		action.set("poll", payload.vals["poll"])
		action.set("pages", payload.vals["pages"])
		if layout := payload.vals["layout"]; layout != nil {
			action.set("layout", layout)
		}
	}
	return action, nil
}

var modalFieldKeyOrder = []string{
	"name", "label", "style", "required",
	"placeholder", "default", "min_length", "max_length",
	"kind", "description", "options", "min_values",
	"max_values", "channel_types", "default_expr",
	"max_size", "extensions",
}

var modalFieldKnownKeys = func() map[string]bool {
	known := make(map[string]bool, len(modalFieldKeyOrder))
	for _, key := range modalFieldKeyOrder {
		known[key] = true
	}
	return known
}()

// 💡 モーダル項目をIRのキー順（name・label・style…）で並べ直す
func modalFields(modal map[string]interface{}) []interface{} {
	rawFields := list(modal, "fields")
	fields := make([]interface{}, 0, len(rawFields))
	for _, fv := range rawFields {
		f := obj(fv)
		item := newOrderedCap(len(f))
		for _, key := range modalFieldKeyOrder {
			if v, exists := f[key]; exists {
				item.set(key, v)
			}
		}
		// 💡 知らないキーは落とさず後ろへ足す
		var extra []string
		for key := range f {
			if !modalFieldKnownKeys[key] {
				extra = append(extra, key)
			}
		}
		sort.Strings(extra)
		for _, key := range extra {
			item.set(key, f[key])
		}
		fields = append(fields, item)
	}
	return fields
}

// 💡 式の行番号（無ければ1行目）
func exprLine(expr map[string]interface{}) int {
	line := int(asFloat(expr["line"]))
	if line <= 0 {
		return 1
	}
	return line
}

// 💡 文1件を実行する（命令数上限を超えたら日本語エラーで止める）
func (vm *VM) stmt(stmt map[string]interface{},
	scope map[string]interface{}) error {
	vm.steps++
	if vm.steps > maxSteps {
		line := int(asFloat(stmt["line"]))
		if line <= 0 {
			line = 1
		}
		return fmt.Errorf(
			"実行が長すぎるため止めました（命令数上限 %d）。"+
				"ループの条件を確認してください。（%d行目）",
			maxSteps, line)
	}
	op := str(stmt, "op")
	switch op {
	case "reply", "update", "followup":
		action, err := vm.messageAction(op, stmt, scope)
		if err != nil {
			return err
		}
		action.set("ephemeral", stmt["ephemeral"] == true)
		if err := vm.emitMessage(action); err != nil {
			return err
		}
	case "remind":
		var args []interface{}
		for _, av := range list(stmt, "args") {
			v, err := vm.expr(obj(av), scope)
			if err != nil {
				return err
			}
			args = append(args, v)
		}
		if args == nil {
			args = []interface{}{}
		}
		var delay, atText interface{}
		if stmt["delay_seconds"] != nil {
			v, err := vm.expr(obj(stmt["delay_seconds"]), scope)
			if err != nil {
				return err
			}
			delay = v
		}
		if stmt["at_text"] != nil {
			v, err := vm.expr(obj(stmt["at_text"]), scope)
			if err != nil {
				return err
			}
			atText = v
		}
		pending := vm.pendingReminders()
		record := map[string]interface{}{
			"id":   fmt.Sprintf("%d", len(pending)+1),
			"name": str(stmt, "name"), "args": args,
			"delay_seconds": delay, "at_text": atText}
		vm.setPendingReminders(append(pending, record))
		action := newOrdered("kind", "remind",
			"id", record["id"], "name", record["name"],
			"args", record["args"],
			"delay_seconds", record["delay_seconds"],
			"at_text", record["at_text"])
		vm.actions = append(vm.actions, action)
	case "log":
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		level := str(stmt, "level")
		if level == "" {
			level = "info"
		}
		vm.actions = append(vm.actions, newOrdered(
			"kind", "log", "text", toText(v), "level", level))
	case "send":
		channel, err := vm.expr(obj(stmt["channel"]), scope)
		if err != nil {
			return err
		}
		action, err := vm.messageAction("send", stmt, scope)
		if err != nil {
			return err
		}
		action.set("channel", targetLabel(channel))
		if err := vm.emitMessage(action); err != nil {
			return err
		}
	case "show_modal":
		var modal map[string]interface{}
		var ids []string
		for _, m := range vm.ir.Modals {
			ids = append(ids, str(m, "id"))
			if str(m, "id") == str(stmt, "modal") {
				modal = m
			}
		}
		if modal == nil {
			return fmt.Errorf("モーダルがありません: %s。%s",
				str(stmt, "modal"),
				suggestion(str(stmt, "modal"), ids))
		}
		var defaults interface{}
		if stmt["defaults"] != nil {
			v, err := vm.expr(obj(stmt["defaults"]), scope)
			if err != nil {
				return err
			}
			defaults = v
		}
		vm.actions = append(vm.actions, newOrdered(
			"kind", "show_modal", "modal", str(stmt, "modal"),
			"title", str(modal, "title"),
			"fields", modalFields(modal), "defaults", defaults))
	case "defer":
		vm.actions = append(vm.actions, newOrdered(
			"kind", "defer",
			"ephemeral", stmt["ephemeral"] == true,
			"thinking", stmt["thinking"] == true))
	case "disable_components":
		vm.actions = append(vm.actions,
			newOrdered("kind", "disable_components"))
	case "if":
		cond, err := vm.expr(obj(stmt["condition"]), scope)
		if err != nil {
			return err
		}
		branch := list(stmt, "else")
		if truthy(cond) {
			branch = list(stmt, "then")
		}
		if err := vm.execBlock(branch, scope); err != nil {
			return err
		}
	case "let", "assign":
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		if op == "assign" {
			v, err = vm.applyAssign(scope[str(stmt, "name")], v,
				str(stmt, "assign_op"))
			if err != nil {
				return err
			}
		}
		scope[str(stmt, "name")] = v
	case "assign_property":
		targetV, err := vm.expr(obj(stmt["target"]), scope)
		if err != nil {
			return err
		}
		target := obj(targetV)
		if target == nil {
			return fmt.Errorf(
				"保存先が見つかりません。storeの項目へ代入してください。")
		}
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		nv, err := vm.applyAssign(target[str(stmt, "name")], v,
			str(stmt, "assign_op"))
		if err != nil {
			return err
		}
		objectSet(targetV, str(stmt, "name"), nv)
	case "reset":
		targetExpr := obj(stmt["target"])
		targetV, err := vm.expr(obj(targetExpr["target"]), scope)
		if err != nil {
			return err
		}
		var fallback interface{}
		for _, st := range vm.ir.Stores {
			for _, fv := range list(st, "fields") {
				f := obj(fv)
				if str(f, "name") == str(targetExpr, "name") &&
					f["has_default"] == true {
					fallback = f["default"]
				}
			}
		}
		if obj(targetV) != nil {
			objectSet(targetV, str(targetExpr, "name"),
				cloneValue(fallback))
		}
	case "stop":
		return &flow{kind: "stop"}
	case "break":
		return &flow{kind: "break"}
	case "continue":
		return &flow{kind: "continue"}
	case "return":
		var v interface{}
		if stmt["value"] != nil {
			var err error
			v, err = vm.expr(obj(stmt["value"]), scope)
			if err != nil {
				return err
			}
		}
		return &flow{kind: "return", value: v}
	case "throw":
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		return &flow{kind: "throw", value: v,
			line: int(asFloat(stmt["line"]))}
	case "try":
		err := vm.execBlock(list(stmt, "body"), scope)
		if err != nil {
			if f, ok := err.(*flow); ok && f.kind != "throw" {
				// 💡 stop / return / break でもfinallyは実行する
			} else if stmt["has_catch"] != true {
				// 💡 catchが無ければfinallyの後でそのまま返す
			} else {
				if name := str(stmt, "catch_name"); name != "" {
					scope[name] = catchRecord(
						err, exprLine(stmt))
				}
				err = vm.execBlock(
					list(stmt, "catch_body"), scope)
			}
		}
		if finallyErr := vm.execBlock(
			list(stmt, "finally_body"), scope); finallyErr != nil {
			return finallyErr
		}
		if err != nil {
			return err
		}
	case "for":
		iterable, err := vm.expr(obj(stmt["iterable"]), scope)
		if err != nil {
			return err
		}
		type entry struct {
			key, value interface{}
		}
		var entries []entry
		if items, ok := listItems(iterable); ok {
			for _, item := range items {
				entries = append(entries, entry{item, nil})
			}
		} else if text, ok := iterable.(string); ok {
			for _, r := range text {
				entries = append(entries,
					entry{string(r), nil})
			}
		} else if keys, ok := objectKeys(iterable); ok {
			for _, k := range keys {
				value, _ := objectGet(iterable, k)
				entries = append(entries, entry{k, value})
			}
		}
		previous, hadPrevious := scope[str(stmt, "name")]
		var previousValue interface{}
		hadPreviousValue := false
		if vn := str(stmt, "value_name"); vn != "" {
			previousValue, hadPreviousValue = scope[vn]
		}
		var loopErr error
		for _, e := range entries {
			scope[str(stmt, "name")] = e.key
			if vn := str(stmt, "value_name"); vn != "" {
				scope[vn] = e.value
			}
			if err := vm.execBlock(
				list(stmt, "body"), scope); err != nil {
				if f, ok := err.(*flow); ok &&
					f.kind == "break" {
					break
				} else if ok && f.kind == "continue" {
					continue
				}
				loopErr = err
				break
			}
		}
		if hadPrevious {
			scope[str(stmt, "name")] = previous
		} else {
			delete(scope, str(stmt, "name"))
		}
		if vn := str(stmt, "value_name"); vn != "" {
			if hadPreviousValue {
				scope[vn] = previousValue
			} else {
				delete(scope, vn)
			}
		}
		if loopErr != nil {
			return loopErr
		}
	case "while":
		for {
			cond, err := vm.expr(obj(stmt["condition"]), scope)
			if err != nil {
				return err
			}
			if !truthy(cond) {
				break
			}
			if err := vm.execBlock(
				list(stmt, "body"), scope); err != nil {
				if f, ok := err.(*flow); ok &&
					f.kind == "break" {
					break
				} else if ok && f.kind == "continue" {
					continue
				}
				return err
			}
		}
	case "assign_index":
		target, err := vm.expr(obj(stmt["target"]), scope)
		if err != nil {
			return err
		}
		index, err := vm.expr(obj(stmt["index"]), scope)
		if err != nil {
			return err
		}
		if obj(target) == nil {
			if _, isList := listItems(target); !isList {
				return fmt.Errorf(
					"代入先が見つかりません。" +
						"レコードかリストへ代入してください。")
			}
		}
		var current interface{}
		if items, isList := listItems(target); isList {
			i := truncInt(toNumber(index))
			if i < 0 {
				i += len(items)
			}
			if i >= 0 && i < len(items) {
				current = items[i]
			}
		} else {
			current, _ = objectGet(target, toText(index))
		}
		v, err := vm.expr(obj(stmt["value"]), scope)
		if err != nil {
			return err
		}
		nv, err := vm.applyAssign(current, v,
			str(stmt, "assign_op"))
		if err != nil {
			return err
		}
		if list, isList := target.(*listValue); isList {
			i := truncInt(toNumber(index))
			if i < 0 {
				i += len(list.items)
			}
			if i < 0 {
				return fmt.Errorf("範囲外です: %d",
					int(toNumber(index)))
			}
			for len(list.items) <= i {
				list.items = append(list.items, nil)
			}
			list.items[i] = nv
		} else if items, isList := listItems(target); isList {
			i := truncInt(toNumber(index))
			if i < 0 || i >= len(items) {
				return fmt.Errorf("範囲外です: %d", i)
			}
			items[i] = nv
		} else {
			objectSet(target, toText(index), nv)
		}
	case "action":
		if err := vm.runActionStatement(stmt, scope); err != nil {
			return err
		}
	case "edit_message":
		target, err := vm.expr(obj(stmt["target"]), scope)
		if err != nil {
			return err
		}
		action, err := vm.messageAction("edit_message", stmt, scope)
		if err != nil {
			return err
		}
		action.set("target", targetLabel(target))
		vm.actions = append(vm.actions, action)
	case "typing":
		var channel interface{}
		if stmt["channel"] != nil {
			v, err := vm.expr(obj(stmt["channel"]), scope)
			if err != nil {
				return err
			}
			channel = targetLabel(v)
		}
		vm.actions = append(vm.actions, newOrdered(
			"kind", "typing", "channel", channel))
	case "expr":
		_, err := vm.expr(obj(stmt["value"]), scope)
		return err
	default:
		line := int(asFloat(stmt["line"]))
		if line <= 0 {
			line = 1
		}
		return fmt.Errorf(
			"中間表現の命令に対応していません: %s（%d行目）",
			op, line)
	}
	return nil
}

func (vm *VM) expr(expr map[string]interface{},
	scope map[string]interface{}) (interface{}, error) {
	kind := str(expr, "kind")
	switch kind {
	case "literal":
		return expr["value"], nil
	case "template":
		var b strings.Builder
		for _, part := range list(expr, "parts") {
			if s, ok := part.(string); ok {
				b.WriteString(s)
			} else {
				v, err := vm.expr(obj(part), scope)
				if err != nil {
					return nil, err
				}
				b.WriteString(toText(v))
			}
		}
		return b.String(), nil
	case "var":
		v, ok := scope[str(expr, "name")]
		if !ok {
			var names []string
			for k := range scope {
				if !strings.HasPrefix(k, "__") {
					names = append(names, k)
				}
			}
			return nil, fmt.Errorf("知らない名前です: %s。%s（%d行目）",
				str(expr, "name"),
				suggestion(str(expr, "name"), names),
				exprLine(expr))
		}
		return v, nil
	case "record":
		out := newOrdered()
		for _, item := range list(expr, "items") {
			pair, _ := item.([]interface{})
			if len(pair) == 2 {
				v, err := vm.expr(obj(pair[1]), scope)
				if err != nil {
					return nil, err
				}
				out.set(toText(pair[0]), v)
			}
		}
		return out, nil
	case "message_effect":
		if err := vm.stmt(obj(expr["stmt"]), scope); err != nil {
			return nil, err
		}
		return vm.lastMessage, nil
	case "method":
		target, err := vm.expr(obj(expr["target"]), scope)
		if err != nil {
			return nil, err
		}
		var args []interface{}
		for _, av := range list(expr, "args") {
			v, err := vm.expr(obj(av), scope)
			if err != nil {
				return nil, err
			}
			args = append(args, v)
		}
		name := str(expr, "name")
		switch name {
		case "has_role", "has_any_role", "has_all_roles",
			"has_permission", "has_any_permission",
			"has_all_permissions":
			context := obj(scope["__context__"])
			return vm.rolePermissionBuiltin(name,
				append([]interface{}{target}, args...), context)
		}
		label := name
		if len(args) > 0 {
			label = toText(args[0])
		}
		return newOrdered(
			"id", label, "name", label,
			"kind", name), nil
	case "property":
			target, err := vm.expr(obj(expr["target"]), scope)
			if err != nil {
				return nil, err
			}
			name := str(expr, "name")
			if m := obj(target); m != nil {
				// 💡 実フィールド（voice.queue_count・attachment.size等）を
				// 💡 優先し、無いときだけ要素数や *_count を件数として補う
				if value, ok := m[name]; ok {
					return value, nil
				}
				if name == "length" || name == "count" || name == "size" {
					return float64(len(m)), nil
				}
				if strings.HasSuffix(name, "_count") {
					base := strings.TrimSuffix(name, "_count") + "s"
					if items, ok := listItems(m[base]); ok {
						return float64(len(items)), nil
					}
					return float64(0), nil
				}
				return m[name], nil
			}
			if name == "length" || name == "count" || name == "size" {
				if items, ok := listItems(target); ok {
					return float64(len(items)), nil
				}
				if text, ok := target.(string); ok {
					return float64(len([]rune(text))), nil
				}
				if keys, ok := objectKeys(target); ok {
					return float64(len(keys)), nil
				}
			}
			return nil, nil
	case "unary":
		v, err := vm.expr(obj(expr["operand"]), scope)
		if err != nil {
			return nil, err
		}
		switch str(expr, "op") {
		case "not":
			return !truthy(v), nil
		case "exists":
			return v != nil, nil
		default:
			return -toNumber(v), nil
		}
	case "list":
		out := &listValue{items: []interface{}{}}
		for _, item := range list(expr, "items") {
			v, err := vm.expr(obj(item), scope)
			if err != nil {
				return nil, err
			}
			out.items = append(out.items, v)
		}
		return out, nil
	case "index":
		target, err := vm.expr(obj(expr["target"]), scope)
		if err != nil {
			return nil, err
		}
		index, err := vm.expr(obj(expr["index"]), scope)
		if err != nil {
			return nil, err
		}
		// 💡 添字エラーは本体と同じ文面で、行番号は別に保持する
		line := int(asFloat(expr["line"]))
		failIndex := func(message string) (interface{}, error) {
			return nil, &sabaError{message: message, line: line}
		}
		if obj(target) != nil {
			key, ok := index.(string)
			if !ok {
				return failIndex(
					"レコードのキーは文字列にしてください。")
			}
			value, exists := objectGet(target, key)
			if !exists {
				return failIndex(fmt.Sprintf(
					"レコードにキー %s がありません。", key))
			}
			return value, nil
		}
		items, isList := listItems(target)
		text, isText := target.(string)
		if isList || isText {
			// 💡 真偽値は添字に使えない（数値型だけ受ける）
			var number float64
			switch t := index.(type) {
			case float64:
				number = t
			case int:
				number = float64(t)
			case int64:
				number = float64(t)
			default:
				return failIndex("添字は整数にしてください。")
			}
			if math.IsNaN(number) || math.IsInf(number, 0) ||
				number != math.Trunc(number) {
				return failIndex("添字は整数にしてください。")
			}
			// 💡 文字列はコードポイント（rune）単位で数える
			length := len(items)
			var runes []rune
			if isText {
				runes = []rune(text)
				length = len(runes)
			}
			if number < float64(-length) ||
				number >= float64(length) {
				return failIndex(fmt.Sprintf(
					"添字 %s は範囲外です（%d件）。",
					jsNumberText(number), length))
			}
			at := int(number)
			if at < 0 {
				at += length
			}
			if isText {
				return string(runes[at]), nil
			}
			return items[at], nil
		}
		return failIndex(
			"添字を使えるのはリスト・文字列・レコードです。")
	case "binary":
		return vm.binary(expr, scope)
	case "call":
		return vm.call(expr, scope)
	}
	return nil, fmt.Errorf(
		"中間表現の式に対応していません: %s（%d行目）",
		kind, exprLine(expr))
}

// 💡 値の等しさ（複合型は同じ実体かどうかで比べる）
func valuesEqual(left, right interface{}) bool {
	if left == nil || right == nil {
		return left == nil && right == nil
	}
	if ll, ok := left.(*listValue); ok {
		rl, ok := right.(*listValue)
		return ok && ll == rl
	}
	if lo, ok := left.(*ordered); ok {
		ro, ok := right.(*ordered)
		return ok && lo == ro
	}
	if _, ok := left.(map[string]interface{}); ok {
		_, ok := right.(map[string]interface{})
		return ok && fmt.Sprintf("%p", left) ==
			fmt.Sprintf("%p", right)
	}
	if _, ok := left.([]interface{}); ok {
		_, ok := right.([]interface{})
		return ok && fmt.Sprintf("%p", left) ==
			fmt.Sprintf("%p", right)
	}
	return left == right
}

// 💡 contains演算（文字列の部分・リストの要素）
func contains(left, right interface{}) bool {
	if s, ok := left.(string); ok {
		return strings.Contains(s, toText(right))
	}
	if items, ok := listItems(left); ok {
		for _, item := range items {
			if valuesEqual(item, right) {
				return true
			}
		}
	}
	return false
}

// 💡 in演算（リスト・文字列・レコードのキー）
func valueIn(left, right interface{}) bool {
	if obj(right) != nil {
		_, exists := objectGet(right, toText(left))
		return exists
	}
	return contains(right, left)
}

// 💡 加算（文字列・リスト・レコードが混ざれば文字列連結）
func plusValues(left, right interface{}) interface{} {
	_, leftList := listItems(left)
	_, rightList := listItems(right)
	_, leftText := left.(string)
	_, rightText := right.(string)
	if leftText || rightText || leftList || rightList ||
		obj(left) != nil || obj(right) != nil {
		return toText(left) + toText(right)
	}
	return toNumber(left) + toNumber(right)
}

// 💡 大小比較（文字列同士は辞書順、それ以外は数値）
func compareValues(left, right interface{}) int {
	ls, lok := left.(string)
	rs, rok := right.(string)
	if lok && rok {
		return strings.Compare(ls, rs)
	}
	ln, rn := toNumber(left), toNumber(right)
	if ln < rn {
		return -1
	}
	if ln > rn {
		return 1
	}
	return 0
}

// 💡 二項演算を実行する
func (vm *VM) binary(expr map[string]interface{},
	scope map[string]interface{}) (interface{}, error) {
	op := str(expr, "op")
	left, err := vm.expr(obj(expr["left"]), scope)
	if err != nil {
		return nil, err
	}
	if op == "and" && !truthy(left) {
		return false, nil
	}
	if op == "or" && truthy(left) {
		return true, nil
	}
	right, err := vm.expr(obj(expr["right"]), scope)
	if err != nil {
		return nil, err
	}
	switch op {
	case "and", "or":
		return truthy(right), nil
	case "==":
		return valuesEqual(left, right), nil
	case "!=":
		return !valuesEqual(left, right), nil
	case "<":
		return compareValues(left, right) < 0, nil
	case "<=":
		return compareValues(left, right) <= 0, nil
	case ">":
		return compareValues(left, right) > 0, nil
	case ">=":
		return compareValues(left, right) >= 0, nil
	case "+":
		return plusValues(left, right), nil
	case "-":
		return toNumber(left) - toNumber(right), nil
	case "*":
		return toNumber(left) * toNumber(right), nil
	case "/":
		return toNumber(left) / toNumber(right), nil
	case "%":
		return math.Mod(toNumber(left), toNumber(right)), nil
	case "contains":
		return contains(left, right), nil
	case "in":
		return valueIn(left, right), nil
	}
	return nil, fmt.Errorf("中間表現の演算子に対応していません: %s", op)
}

func (vm *VM) call(expr map[string]interface{},
	scope map[string]interface{}) (interface{}, error) {
	name := str(expr, "name")
	var args []interface{}
	for _, av := range list(expr, "args") {
		v, err := vm.expr(obj(av), scope)
		if err != nil {
			return nil, err
		}
		args = append(args, v)
	}
	switch {
	case (name == "append" || name == "push") && len(args) == 2:
		if list, ok := args[0].(*listValue); ok {
			list.items = append(list.items, args[1])
			return list, nil
		}
		if items, ok := listItems(args[0]); ok {
			return &listValue{
				items: append(items, args[1])}, nil
		}
		return nil, fmt.Errorf(
			"%s の1番目はリストにしてください。", name)
	case (name == "len" || name == "count") && len(args) == 1:
		if text, ok := args[0].(string); ok {
			return float64(len([]rune(text))), nil
		}
		if items, ok := listItems(args[0]); ok {
			return float64(len(items)), nil
		}
		if keys, ok := objectKeys(args[0]); ok {
			return float64(len(keys)), nil
		}
		return float64(0), nil
	case (name == "member_store_for" ||
		name == "guild_store_for") && len(args) == 1:
		var tid interface{}
		if m := obj(args[0]); m != nil {
			tid = m["id"]
		} else {
			tid = args[0]
		}
		context := obj(scope["__context__"])
		if name == "member_store_for" {
			return vm.storeFor("member", context, tid, nil)
		}
		return vm.storeFor("guild", context, nil, tid)
	case name == "text" && len(args) == 1:
		return toText(args[0]), nil
	case name == "number" && len(args) == 1:
		return toNumber(args[0]), nil
	case name == "integer" && len(args) == 1:
		return math.Trunc(toNumber(args[0])), nil
	case name == "append_record" && len(args) == 3:
		historyName := toText(args[0])
		var decl map[string]interface{}
		for _, h := range vm.ir.Histories {
			if str(h, "name") == historyName {
				decl = h
			}
		}
		if decl == nil {
			return nil, fmt.Errorf(
				"履歴 %s が宣言されていません。", historyName)
		}
		histories := vm.histories()
		entries, _ := histories[historyName].([]interface{})
		var memberID interface{}
		if m := obj(args[1]); m != nil {
			memberID = m["id"]
		} else {
			memberID = args[1]
		}
		entries = append(entries, map[string]interface{}{
			"member_id": memberID, "record": cloneValue(args[2])})
		limit := int(asFloat(decl["limit"]))
		if limit <= 0 {
			limit = 10000
		}
		if len(entries) > limit {
			entries = entries[len(entries)-limit:]
		}
		histories[historyName] = entries
		return nil, nil
	case (name == "recent_records" || name == "count_records") &&
		len(args) >= 1:
		historyName := toText(args[0])
		var member interface{}
		if len(args) > 2 {
			member = args[2]
		}
		if name == "count_records" && len(args) == 2 {
			member = args[1]
		}
		var memberID interface{}
		if m := obj(member); m != nil {
			memberID = m["id"]
		} else {
			memberID = member
		}
		var entries []interface{}
		all, _ := vm.histories()[historyName].([]interface{})
		for _, ev := range all {
			e := obj(ev)
			if member == nil || e["member_id"] == memberID {
				entries = append(entries, e)
			}
		}
		if name == "count_records" {
			return float64(len(entries)), nil
		}
		limit := 20
		if len(args) > 1 {
			limit = int(asFloat(args[1]))
		}
		if len(entries) > limit {
			entries = entries[len(entries)-limit:]
		}
		records := &listValue{items: []interface{}{}}
		for i := len(entries) - 1; i >= 0; i-- {
			records.items = append(records.items,
				cloneValue(obj(entries[i])["record"]))
		}
		return records, nil
	case name == "reminder_count" && len(args) == 0:
		return float64(len(vm.pendingReminders())), nil
	case name == "schedule_reminder" && len(args) >= 2:
		var decl map[string]interface{}
		for _, r := range vm.ir.Reminders {
			if str(r, "name") == toText(args[0]) {
				decl = r
			}
		}
		if decl == nil {
			return nil, fmt.Errorf(
				"reminder %s が宣言されていません。", toText(args[0]))
		}
		values := obj(nil)
		if len(args) > 2 {
			values = obj(args[2])
		}
		var params []interface{}
		for _, pv := range list(decl, "params") {
			if values != nil {
				params = append(params, values[toText(pv)])
			} else {
				params = append(params, nil)
			}
		}
		if params == nil {
			params = []interface{}{}
		}
		pending := vm.pendingReminders()
		record := map[string]interface{}{
			"id":   fmt.Sprintf("%d", len(pending)+1),
			"name": toText(args[0]), "args": params,
			"delay_seconds": args[1], "at_text": nil}
		vm.setPendingReminders(append(pending, record))
		return record["id"], nil
	case name == "cancel_reminder" && len(args) == 1:
		pending := vm.pendingReminders()
		var kept []interface{}
		for _, rv := range pending {
			if str(obj(rv), "id") != toText(args[0]) {
				kept = append(kept, rv)
			}
		}
		if kept == nil {
			kept = []interface{}{}
		}
		vm.setPendingReminders(kept)
		return len(kept) != len(pending), nil
	case name == "list_reminders" && len(args) == 0:
		return cloneValue(vm.pendingReminders()), nil
	}
	// 💡 ホスト組み込み（env・http・Discord参照・session等）
	if isHostBuiltin(name) {
		context := obj(scope["__context__"])
		if context == nil {
			context = map[string]interface{}{}
		}
		return vm.hostBuiltin(name, args, context)
	}
	// 💡 純粋な組み込み（文字列・数値・レコード・リスト・日時・乱数）
	if pure, handled, err := vm.pureBuiltin(name, args); handled {
		return pure, err
	}
	if fn, ok := vm.functions[name]; ok {
		inner := map[string]interface{}{}
		for k, v := range scope {
			inner[k] = v
		}
		params := list(fn, "params")
		for i, pv := range params {
			if i < len(args) {
				inner[toText(pv)] = args[i]
			}
		}
		for _, sv := range list(fn, "body") {
			if err := vm.stmt(obj(sv), inner); err != nil {
				if f, ok := err.(*flow); ok &&
					f.kind == "return" {
					return f.value, nil
				}
				if f, ok := err.(*flow); ok &&
					f.kind == "stop" {
					return nil, nil
				}
				return nil, err
			}
		}
		return nil, nil
	}
	known := append([]string{"append", "push", "len", "count",
		"text", "number", "integer", "member_store_for",
		"guild_store_for", "append_record", "recent_records",
		"count_records", "reminder_count", "schedule_reminder",
		"cancel_reminder", "list_reminders"}, pureBuiltinNames...)
	known = append(known, hostBuiltinNames...)
	for fnName := range vm.functions {
		known = append(known, fnName)
	}
	return nil, fmt.Errorf(
		"中間表現の組み込みに対応していません: %s。%s"+
			"Python版ではそのまま実行できます。",
		name, suggestion(name, known))
}

func (vm *VM) runHandler(event string,
	context map[string]interface{}, targetID string) error {
	for _, h := range vm.handlerIndex[event] {
		if targetID != "" && str(h, "target_id") != targetID {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		if err := vm.runBody(list(h, "body"), scope); err != nil {
			return err
		}
	}
	return vm.saveStore()
}

func (vm *VM) runCommand(name string,
	options, context map[string]interface{}) error {
	cmd := vm.findCommand(name)
	if cmd == nil {
		var names []string
		for _, c := range vm.ir.Commands {
			names = append(names, commandQualifiedName(c))
		}
		return fmt.Errorf("コマンドがありません: %s。%s",
			name, suggestion(name, names))
	}
	scope, err := vm.scope(context)
	if err != nil {
		return err
	}
	for _, ov := range list(cmd, "options") {
		o := obj(ov)
		optName := str(o, "name")
		if v, ok := options[optName]; ok {
			scope[optName] = v
		} else if o["has_default"] == true {
			scope[optName] = o["default"]
		} else {
			scope[optName] = nil
		}
	}
	if err := vm.runBody(list(cmd, "body"), scope); err != nil {
		return err
	}
	return vm.saveStore()
}

func (vm *VM) runSchedule(name string,
	context map[string]interface{}) error {
	var names []string
	for _, sc := range vm.ir.Schedules {
		names = append(names, str(sc, "name"))
		if str(sc, "name") != name {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		if err := vm.runBody(list(sc, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("scheduleがありません: %s。%s",
		name, suggestion(name, names))
}

func (vm *VM) runContextMenu(name, kind string,
	context map[string]interface{}) error {
	var names []string
	for _, cmd := range vm.ir.ContextMenus {
		names = append(names, str(cmd, "name"))
		if str(cmd, "name") != name ||
			(kind != "" && str(cmd, "kind") != kind) {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		if err := vm.runBody(list(cmd, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("コンテキストメニューがありません: %s。%s",
		name, suggestion(name, names))
}

func (vm *VM) runPrefixCommand(name string,
	options, context map[string]interface{}) error {
	var names []string
	for _, cmd := range vm.ir.PrefixCommands {
		names = append(names, str(cmd, "name"))
		matched := str(cmd, "name") == name
		for _, av := range list(cmd, "aliases") {
			names = append(names, toText(av))
			if toText(av) == name {
				matched = true
			}
		}
		if !matched {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		for _, ov := range list(cmd, "options") {
			o := obj(ov)
			if v, ok := options[str(o, "name")]; ok {
				scope[str(o, "name")] = v
			} else if o["has_default"] == true {
				scope[str(o, "name")] = o["default"]
			}
		}
		if err := vm.runBody(list(cmd, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf(
		"プレフィックスコマンドがありません: %s。%s",
		name, suggestion(name, names))
}

func (vm *VM) runReminder(name string, args []interface{},
	context map[string]interface{}) error {
	var names []string
	for _, decl := range vm.ir.Reminders {
		names = append(names, str(decl, "name"))
		if str(decl, "name") != name {
			continue
		}
		scope, err := vm.scope(context)
		if err != nil {
			return err
		}
		for i, pv := range list(decl, "params") {
			if i < len(args) {
				scope[toText(pv)] = args[i]
			}
		}
		if err := vm.runBody(list(decl, "body"), scope); err != nil {
			return err
		}
		vm.saveStore()
		return nil
	}
	return fmt.Errorf("reminderがありません: %s。%s",
		name, suggestion(name, names))
}

// 💡 autocomplete関数を評価して候補リストを返す
func (vm *VM) runAutocomplete(functionName string,
	args []interface{},
	context map[string]interface{}) ([]interface{}, error) {
	fn, ok := vm.functions[functionName]
	if !ok {
		return []interface{}{}, nil
	}
	scope, err := vm.scope(context)
	if err != nil {
		return nil, err
	}
	for i, pv := range list(fn, "params") {
		if i < len(args) {
			scope[toText(pv)] = args[i]
		} else {
			scope[toText(pv)] = nil
		}
	}
	var result interface{}
	for _, sv := range list(fn, "body") {
		if err := vm.stmt(obj(sv), scope); err != nil {
			if f, ok := err.(*flow); ok && f.kind == "return" {
				result = f.value
				break
			}
			if f, ok := err.(*flow); ok && f.kind == "stop" {
				break
			}
			return nil, err
		}
	}
	if items, ok := listItems(result); ok {
		return items, nil
	}
	return []interface{}{}, nil
}

// 💡 per_guild scheduleをギルドごとに実行する
func (vm *VM) runSchedulePerGuild(name string,
	guilds []interface{},
	baseContext map[string]interface{}) error {
	var decl map[string]interface{}
	for _, sc := range vm.ir.Schedules {
		if str(sc, "name") == name {
			decl = sc
		}
	}
	if decl == nil || decl["per_guild"] != true {
		return vm.runSchedule(name, baseContext)
	}
	for _, guild := range guilds {
		context := map[string]interface{}{}
		for k, v := range baseContext {
			context[k] = v
		}
		context["guild"] = guild
		if err := vm.runSchedule(name, context); err != nil {
			return err
		}
	}
	return vm.saveStore()
}

// 💡 IRファイルを読み、形式と版を検査する（未知の版は日本語エラー）
func loadIR(path string) (*IR, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf(
			"中間表現ファイルを読めません: %s。"+
				"saba compile で作ったIRファイルの場所を確認してください。",
			path)
	}
	return parseIR(data)
}

// 💡 IRのJSONを読み、形式と版を検査する
// 💡 options等のキー順を保つため順序付きで読む（dry-runの
// 💡 アクションJSONをPython/Rustとキー順までそろえる）
func parseIR(data []byte) (*IR, error) {
	decoded, err := decodeOrderedJSON(data)
	root, isObject := decoded.(*ordered)
	if err != nil || !isObject {
		return nil, fmt.Errorf(
			"中間表現を読めません。saba compile で作り直してください。")
	}
	ir := IR{Bot: obj(root.get("bot"))}
	format, formatOK := root.get("format").(string)
	version, versionOK := root.get("version").(float64)
	if !formatOK || !versionOK ||
		version != float64(int(version)) {
		return nil, fmt.Errorf(
			"中間表現を読めません。saba compile で作り直してください。")
	}
	ir.Format = format
	ir.Version = int(version)
	decls := func(key string) ([]map[string]interface{}, error) {
		raw := root.get(key)
		if raw == nil {
			return nil, nil
		}
		items, isList := raw.([]interface{})
		if !isList {
			return nil, fmt.Errorf("中間表現を読めません")
		}
		out := make([]map[string]interface{}, 0, len(items))
		for _, item := range items {
			decl := obj(item)
			if decl == nil {
				return nil, fmt.Errorf("中間表現を読めません")
			}
			out = append(out, decl)
		}
		return out, nil
	}
	for _, entry := range []struct {
		key  string
		dest *[]map[string]interface{}
	}{
		{"handlers", &ir.Handlers},
		{"commands", &ir.Commands},
		{"command_groups", &ir.CommandGroups},
		{"stores", &ir.Stores},
		{"schedules", &ir.Schedules},
		{"modals", &ir.Modals},
		{"context_menus", &ir.ContextMenus},
		{"prefix_commands", &ir.PrefixCommands},
		{"reminders", &ir.Reminders},
		{"histories", &ir.Histories},
		{"functions", &ir.Functions},
	} {
		value, declErr := decls(entry.key)
		if declErr != nil {
			return nil, fmt.Errorf(
				"中間表現を読めません。saba compile で作り直してください。")
		}
		*entry.dest = value
	}
	if ir.Format != "sabalang-ir" {
		return nil, fmt.Errorf(
			"中間表現の形式が違います: %s", ir.Format)
	}
	for _, v := range supportedIRVersions {
		if ir.Version == v {
			return &ir, nil
		}
	}
	return nil, fmt.Errorf(
		"中間表現の版に対応していません: %d（対応: 1, 2, 3, 4, 5）。"+
			"saba compile で作り直してください。", ir.Version)
}

// 💡 store保存先はホストが環境変数で指定した場合だけ読み書きする
func newVM(ir *IR) (*VM, error) {
	vm := &VM{ir: ir,
		functions:       map[string]map[string]interface{}{},
		storeData:       map[string]interface{}{},
		sharedData:      map[string]interface{}{},
		storePath:       os.Getenv("SABA_IR_STORE_PATH"),
		sharedStorePath: os.Getenv("SABA_SHARED_STORE_PATH"),
		rngState:        uint32(time.Now().UnixNano()) ^ uint32(os.Getpid())}
	if vm.rngState == 0 {
		vm.rngState = 42
	}
	for _, fn := range ir.Functions {
		vm.functions[str(fn, "name")] = fn
	}
	// 💡 コマンドとハンドラは索引化して毎回の線形走査を避ける
	vm.commandIndex = map[string]map[string]interface{}{}
	for _, cmd := range ir.Commands {
		markRestricted(cmd)
		vm.commandIndex[commandQualifiedName(cmd)] = cmd
		if _, exists := vm.commandIndex[str(cmd, "name")]; !exists {
			vm.commandIndex[str(cmd, "name")] = cmd
		}
	}
	for _, cmd := range ir.ContextMenus {
		markRestricted(cmd)
	}
	for _, cmd := range ir.PrefixCommands {
		markRestricted(cmd)
	}
	vm.handlerIndex = map[string][]map[string]interface{}{}
	for _, h := range ir.Handlers {
		event := str(h, "event")
		vm.handlerIndex[event] = append(vm.handlerIndex[event], h)
	}
	if err := vm.loadStores(); err != nil {
		return nil, err
	}
	// 💡 読み戻した配列は参照型リストへ変換する
	wrapLists(vm.storeData)
	wrapLists(vm.sharedData)
	// 💡 履歴と未実行リマインダーの入れ物を先に用意する
	vm.histories()
	vm.pendingReminders()
	return vm, nil
}

// 💡 dry-runの添付ダミー（他実行系と同じ形）
func dryRunAttachment(extensions []interface{},
	size float64) *ordered {
	extension := "png"
	for _, item := range extensions {
		if text := toText(item); text != "" {
			extension = text
			break
		}
	}
	filename := "test." + extension
	return newOrdered(
		"id", "dry-run-attachment", "name", filename,
		"filename", filename, "url", "", "size", size,
		"spoiler", false)
}

// 💡 dry-runのmentionableダミー（文脈のメンバーを指す）
func dryRunMentionable(member interface{}) *ordered {
	record := obj(member)
	return newOrdered(
		"id", record["id"], "name", record["name"],
		"mention", record["mention"], "kind", "member",
		"target", member)
}

// 💡 数値項目があれば値と有無を返す
func dryRunNumber(record map[string]interface{},
	key string) (float64, bool) {
	if value, ok := record[key].(float64); ok {
		return value, true
	}
	return 0, false
}

// 💡 必須オプションへdry-run用の値を入れる
// 💡 宣言した型どおりのダミー値にする（偽Discordの
// 💡 dummyOptionsと同じ。数値へ文字列を渡して落ちないように）
func dryRunOptions(command map[string]interface{},
	ctx map[string]interface{}) map[string]interface{} {
	options := map[string]interface{}{}
	member := ctx["member"]
	for _, optionValue := range list(command, "options") {
		option := obj(optionValue)
		if option["required"] != true {
			continue
		}
		name := str(option, "name")
		if choices := list(option, "choices"); len(choices) > 0 {
			options[name] = obj(choices[0])["value"]
			continue
		}
		switch str(option, "type") {
		case "string":
			value := "テスト"
			if minimum, ok := dryRunNumber(
				option, "min_length"); ok {
				for float64(len([]rune(value))) < minimum {
					value += "あ"
				}
			}
			if maximum, ok := dryRunNumber(
				option, "max_length"); ok {
				runes := []rune(value)
				limit := int(math.Max(maximum, 0))
				if len(runes) > limit {
					value = string(runes[:limit])
				}
			}
			options[name] = value
		case "number", "integer":
			value := float64(1)
			if minimum, ok := dryRunNumber(
				option, "minimum"); ok {
				value = minimum
			}
			if maximum, ok := dryRunNumber(
				option, "maximum"); ok && value > maximum {
				value = maximum
			}
			if str(option, "type") == "integer" {
				value = math.Trunc(value)
			}
			options[name] = value
		case "boolean":
			options[name] = false
		case "channel", "text_channel":
			options[name] = ctx["channel"]
		case "voice_channel":
			options[name] = obj(member)["voice_channel"]
		case "role":
			roles := list(obj(ctx["guild"]), "roles")
			if len(roles) > 0 {
				options[name] = roles[0]
			} else {
				options[name] = nil
			}
		case "mentionable":
			options[name] = dryRunMentionable(member)
		case "attachment":
			size := float64(1024)
			if maximum, ok := dryRunNumber(
				option, "max_size"); ok && size > maximum {
				size = maximum
			}
			options[name] = dryRunAttachment(
				list(option, "extensions"), size)
		default: // 💡 member / user は文脈のメンバーを渡す
			options[name] = member
		}
	}
	return options
}

// 💡 モーダル送信のdry-run値を項目の種類どおりに作る
// 💡 選択・ファイル系は偽Discordと同じく
// 💡 <名前>_values の一覧と単体値の両方を渡す
func dryRunModalValues(modal map[string]interface{},
	ctx map[string]interface{}) map[string]interface{} {
	values := map[string]interface{}{}
	member := ctx["member"]
	for _, fieldValue := range list(modal, "fields") {
		field := obj(fieldValue)
		name := str(field, "name")
		kind := str(field, "kind")
		if kind == "" || kind == "text" {
			value := "テスト"
			for _, suffix := range []string{
				"capacity", "count", "number", "amount"} {
				if strings.HasSuffix(name, suffix) {
					value = "1"
				}
			}
			values[name] = value
			continue
		}
		var item interface{} = "テスト"
		switch kind {
		case "select":
			if options := list(field, "options"); len(
				options) > 0 {
				raw := obj(obj(options[0])["value"])["value"]
				if raw != nil {
					item = raw
				}
			}
		case "user_select":
			item = member
		case "role_select":
			roles := list(obj(ctx["guild"]), "roles")
			if len(roles) > 0 {
				item = roles[0]
			} else {
				item = nil
			}
		case "channel_select":
			item = ctx["channel"]
		case "mentionable_select":
			item = dryRunMentionable(member)
		case "file_upload":
			item = dryRunAttachment(
				list(field, "extensions"), 1024)
		}
		values[name+"_values"] = &listValue{
			items: []interface{}{item}}
		maxValues, ok := dryRunNumber(field, "max_values")
		if !ok {
			maxValues = 1
		}
		if maxValues == 1 {
			values[name] = item
		} else {
			values[name] = &listValue{
				items: []interface{}{item}}
		}
	}
	return values
}

// 📌 dry-run: Python版run_dry_runと同じ順序・文脈で実行する
func runDryRun(vm *VM) error {
	ir := vm.ir
	vm.dryRun = true
	vm.rngState = 42
	vm.hostCounter = 0
	vm.messageCounter = 0
	vm.lastMessage = nil
	ctx := dryRunContext()
	if err := vm.runHandler("ready", ctx, ""); err != nil {
		return err
	}
	if err := vm.runHandler("message", ctx, ""); err != nil {
		return err
	}
	for _, event := range []string{
		"guild_join", "member_join", "member_leave", "member_update",
		"message_edit", "message_delete", "message_bulk_delete",
		"voice_state", "thread_create", "invite_create",
		"channel_delete", "channel_create", "channel_update",
		"role_create", "role_delete", "role_update",
		"reaction_add", "reaction_remove", "playback_end",
		"recording_end", "transcription",
	} {
		eventCtx := ctx
		if event == "voice_state" {
			eventCtx = make(map[string]interface{}, len(ctx)+2)
			for k, v := range ctx {
				eventCtx[k] = v
			}
			voiceState := newOrdered(
				"channel", nil, "self_mute", false,
				"self_deaf", false, "mute", false,
				"deaf", false, "streaming", false,
				"video", false, "suppress", false,
				"requested_to_speak_at", "")
			eventCtx["before"] = voiceState
			after := newOrderedCap(len(voiceState.keys))
			for _, key := range voiceState.keys {
				after.set(key, voiceState.get(key))
			}
			after.set("channel", ctx["voice_channel"])
			eventCtx["after"] = after
		}
		if err := vm.runHandler(event, eventCtx, ""); err != nil {
			return err
		}
	}
	for _, cmd := range ir.Commands {
		options := dryRunOptions(cmd, ctx)
		var path []string
		for _, pv := range list(cmd, "path") {
			path = append(path, toText(pv))
		}
		if len(path) == 0 {
			path = []string{str(cmd, "name")}
		}
		if err := vm.runCommand(
			strings.Join(path, " "), options, ctx); err != nil {
			return err
		}
	}
	for _, cmd := range ir.ContextMenus {
		if err := vm.runContextMenu(
			str(cmd, "name"), str(cmd, "kind"), ctx); err != nil {
			return err
		}
	}
	for _, cmd := range ir.PrefixCommands {
		options := dryRunOptions(cmd, ctx)
		if err := vm.runPrefixCommand(
			str(cmd, "name"), options, ctx); err != nil {
			return err
		}
	}
	for _, h := range ir.Handlers {
		event := str(h, "event")
		if event != "button" && event != "select" {
			continue
		}
		values := make(map[string]interface{}, len(ctx)+6)
		for k, v := range ctx {
			values[k] = v
		}
		values["selected"] = "テスト"
		// 💡 選択件数・一覧・IDも偽Discordと同じ形で渡す
		values["selected_count"] = float64(1)
		values["selected_items"] = &listValue{
			items: []interface{}{"テスト"}}
		values["selected_ids"] = &listValue{
			items: []interface{}{"テスト"}}
		values["values"] = &listValue{items: []interface{}{"テスト"}}
		values["component"] = newOrdered("id", h["target_id"])
		if err := vm.runHandler(event, values,
			str(h, "target_id")); err != nil {
			return err
		}
	}
	for _, modal := range ir.Modals {
		modalValues := dryRunModalValues(modal, ctx)
		values := make(map[string]interface{},
			len(ctx)+len(modalValues))
		for k, v := range ctx {
			values[k] = v
		}
		for name, value := range modalValues {
			values[name] = value
		}
		if err := vm.runHandler(
			"modal", values, str(modal, "id")); err != nil {
			return err
		}
	}
	for _, sc := range ir.Schedules {
		if err := vm.runSchedule(str(sc, "name"), ctx); err != nil {
			return err
		}
	}
	for _, decl := range ir.Reminders {
		var args []interface{}
		for range list(decl, "params") {
			args = append(args, "テスト")
		}
		if err := vm.runReminder(
			str(decl, "name"), args, ctx); err != nil {
			return err
		}
	}
	if vm.actions == nil {
		vm.actions = []*ordered{}
	}
	out, err := marshalJSONValue(vm.actions)
	if err != nil {
		return err
	}
	fmt.Println(string(out))
	return nil
}

// 📌 入口（check/compile/run はコンパイラ統合CLI、それ以外は
// 💡 従来どおりIRファイル実行。--dry-runが無ければDiscordへ実接続）
func main() {
	args := os.Args[1:]
	if code, handled := runCompilerCLI(args); handled {
		os.Exit(code)
	}
	var ir *IR
	var err error
	if embeddedIR != "" && (len(args) == 0 || args[0] == "--dry-run") {
		// 💡 再コンパイル生成物: 埋め込みプログラムを使う
		ir, err = parseIR([]byte(embeddedIR))
	} else {
		if len(args) < 1 {
			fmt.Fprintln(os.Stderr,
				"使い方: saba-vm bot.ir.json [--dry-run]")
			fmt.Fprintln(os.Stderr,
				"実接続では環境変数DISCORD_TOKENにBotトークンを設定してください。")
			os.Exit(2)
		}
		ir, err = loadIR(args[0])
		args = args[1:]
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "エラー:", err)
		os.Exit(1)
	}
	vm, err := newVM(ir)
	if err != nil {
		fmt.Fprintln(os.Stderr, "エラー:", err)
		os.Exit(1)
	}
	dryRun := false
	for _, arg := range args {
		if arg == "--dry-run" {
			dryRun = true
		} else {
			fmt.Fprintln(os.Stderr,
				"エラー: 知らない引数です:", arg,
				"（使えるのは --dry-run だけです）")
			os.Exit(2)
		}
	}
	if dryRun {
		err = runDryRun(vm)
	} else {
		// 🔐 トークンはランタイムだけが環境変数から読む
		err = runDiscord(ir, vm, os.Getenv("DISCORD_TOKEN"))
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "エラー:", err)
		os.Exit(1)
	}
}
