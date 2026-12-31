// 📌 コンパイラ移植の実行時基盤
// 💡 Python版コンパイラ（lexer・parser・checker・IR生成）をGoへ
// 💡 忠実に移植するための動的な値と演算。生成コード
// 💡 （compiler_gen_*.go）はこの基盤の上でPython版と同じ手順を踏む
// 💡 標準ライブラリのみ。値は nil・bool・int64・float64・string と
// 💡 下の入れ物型で表し、Pythonの真偽・等価・順序の意味にそろえる
package main

import (
	"fmt"
	"math"
	"reflect"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
	"unsafe"
)

// 📌 Pythonの入れ物に対応する型
type pyList struct{ items []interface{} }
type pyTuple struct{ items []interface{} }

// 💡 小さい辞書・集合はmapを作らず並びの線形探索で済ませる
// 💡 （集合リテラルやキーワード引数が評価のたびに作られるため）
type pyDict struct {
	keys   []interface{}
	values []interface{}
	index  map[interface{}]int
}
type pySet struct {
	items []interface{}
	seen  map[interface{}]bool
}

// 💡 mapへ切り替える要素数
const pyContainerMapThreshold = 24

// 📌 構文木ノードとクラス・関数・型の値
type pyNode struct {
	kind     string
	fields   map[string]interface{}
	filename interface{}
	extName  string
	bound    map[string]interface{}
}

// 💡 selfは束縛メソッドの受け手（通常の関数ではnil）。
// 💡 呼び出しのたびに引数用の構造体やself差し込み用の
// 💡 並びを確保しないための呼び出し規約
type pyFunc struct {
	name string
	self interface{}
	fn   func(self interface{}, pos []interface{},
		kw *pyDict) interface{}
}
type pyClass struct {
	name    string
	methods map[string]*pyFunc
}
type pyType struct{ name string }
type pyModule struct{ name string }
type pyRegex struct {
	re      *regexp.Regexp
	pattern string
}
type pyMatch struct {
	text   string
	groups []string
	found  bool
}

// 📌 Python例外の値（raiseとexceptの照合に使う）
type pyExc struct {
	typeName string
	args     []interface{}
}

// 💡 例外の表示は引数の文字列化
func (e *pyExc) Error() string {
	if len(e.args) == 0 {
		return e.typeName
	}
	return pyStr(e.args[0])
}

// 📌 行番号付き日本語エラー（Python版SabaErrorと同じ形）
type pySabaError struct {
	message  string
	line     interface{}
	filename interface{}
}

// 💡 場所が分かる場合はファイル名と行番号を先頭へ付ける
func (e *pySabaError) format() string {
	if pyTruthy(e.filename) && e.line != nil {
		return fmt.Sprintf("%s:%s: %s", pyStr(e.filename),
			pyStr(e.line), e.message)
	}
	if e.line != nil {
		return fmt.Sprintf("%s行目: %s", pyStr(e.line), e.message)
	}
	if pyTruthy(e.filename) {
		return fmt.Sprintf("%s: %s", pyStr(e.filename), e.message)
	}
	return e.message
}

// 💡 エラー文面そのままを返す
func (e *pySabaError) Error() string { return e.format() }

// 📌 引数の受け渡し
// 💡 必須引数の目印
var pyMissing = &pyType{name: "<missing>"}

// 💡 位置引数を取り出す（キーワード指定も拾う）
func pyPos(pos []interface{}, kw *pyDict, index int, name string,
	def interface{}) interface{} {
	if index < len(pos) {
		return pos[index]
	}
	if kw != nil {
		if value, ok := kw.get(name); ok {
			return value
		}
	}
	if def == pyMissing {
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"missing argument: " + name}})
	}
	return def
}

// 💡 キーワード専用引数を取り出す
func pyKw(kw *pyDict, name string, def interface{}) interface{} {
	if kw != nil {
		if value, ok := kw.get(name); ok {
			return value
		}
	}
	if def == pyMissing {
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"missing argument: " + name}})
	}
	return def
}

// 💡 可変長位置引数をタプルで返す
func pyVarargs(pos []interface{}, from int) interface{} {
	if from >= len(pos) {
		return &pyTuple{}
	}
	return &pyTuple{items: append([]interface{}{}, pos[from:]...)}
}

// 💡 残りのキーワード引数を辞書で返す
func pyKwargs(kw *pyDict, known ...string) interface{} {
	out := newPyDict()
	if kw == nil {
		return out
	}
	skip := map[string]bool{}
	for _, name := range known {
		skip[name] = true
	}
	for _, key := range kw.keys {
		if name, ok := key.(string); ok && skip[name] {
			continue
		}
		value, _ := kw.get(key)
		out.set(key, value)
	}
	return out
}

// 📌 辞書と集合の基本操作
func newPyDict() *pyDict {
	return &pyDict{}
}

// 💡 キーは等価な値同士で同一視する（数値の型違いも含む）
func pyKeyOf(value interface{}) interface{} {
	switch v := value.(type) {
	case int64:
		return float64(v)
	case bool:
		if v {
			return float64(1)
		}
		return float64(0)
	case *pyTuple:
		// 💡 型タグ＋長さ付きで符号化し、要素境界の衝突を避ける
		var out strings.Builder
		out.WriteString("\x00tuple\x00")
		for _, item := range v.items {
			pyWriteKeyPart(&out, pyKeyOf(item))
		}
		return out.String()
	default:
		return value
	}
}

// 💡 タプルキーの1要素分を書く
func pyWriteKeyPart(out *strings.Builder, key interface{}) {
	switch v := key.(type) {
	case nil:
		out.WriteString("n;")
	case float64:
		out.WriteString("f")
		out.WriteString(strconv.FormatFloat(v, 'g', -1, 64))
		out.WriteByte(';')
	case string:
		out.WriteString("s")
		out.WriteString(strconv.Itoa(len(v)))
		out.WriteByte(':')
		out.WriteString(v)
		out.WriteByte(';')
	default:
		// 💡 ノード等は同一性で区別する
		out.WriteString("p")
		out.WriteString(strconv.FormatInt(pyID(key), 10))
		out.WriteByte(';')
	}
}

// 💡 キーの位置を探す。無ければ -1
func (d *pyDict) find(key interface{}) int {
	k := pyKeyOf(key)
	if d.index != nil {
		if at, ok := d.index[k]; ok {
			return at
		}
		return -1
	}
	for i, existing := range d.keys {
		if pyKeyOf(existing) == k {
			return i
		}
	}
	return -1
}

// 💡 値を引く。無ければ ok が false
func (d *pyDict) get(key interface{}) (interface{}, bool) {
	if at := d.find(key); at >= 0 {
		return d.values[at], true
	}
	return nil, false
}

// 💡 挿入順を保って入れる
func (d *pyDict) set(key, value interface{}) {
	if at := d.find(key); at >= 0 {
		d.values[at] = value
		return
	}
	if d.index != nil {
		d.index[pyKeyOf(key)] = len(d.keys)
	}
	d.keys = append(d.keys, key)
	d.values = append(d.values, value)
	if d.index == nil && len(d.keys) > pyContainerMapThreshold {
		d.index = make(map[interface{}]int, len(d.keys)*2)
		for i, existing := range d.keys {
			d.index[pyKeyOf(existing)] = i
		}
	}
}

// 💡 キーを消す
func (d *pyDict) del(key interface{}) {
	at := d.find(key)
	if at < 0 {
		panic(&pyExc{typeName: "KeyError", args: []interface{}{key}})
	}
	d.keys = append(d.keys[:at], d.keys[at+1:]...)
	d.values = append(d.values[:at], d.values[at+1:]...)
	if d.index != nil {
		// 💡 位置がずれるので索引を作り直す（削除はまれ）
		d.index = make(map[interface{}]int, len(d.keys)*2)
		for i, existing := range d.keys {
			d.index[pyKeyOf(existing)] = i
		}
	}
}

// 💡 集合へ足す（重複は無視）
func (s *pySet) add(value interface{}) {
	if s.has(value) {
		return
	}
	if s.seen != nil {
		s.seen[pyKeyOf(value)] = true
	}
	s.items = append(s.items, value)
	if s.seen == nil && len(s.items) > pyContainerMapThreshold {
		s.seen = make(map[interface{}]bool, len(s.items)*2)
		for _, item := range s.items {
			s.seen[pyKeyOf(item)] = true
		}
	}
}

// 💡 集合に含まれるか
func (s *pySet) has(value interface{}) bool {
	k := pyKeyOf(value)
	if s.seen != nil {
		return s.seen[k]
	}
	for _, item := range s.items {
		if pyKeyOf(item) == k {
			return true
		}
	}
	return false
}

// 📌 大きい文字列の文字位置キャッシュ
// 💡 字句解析はソース全文へ1文字ずつ添字・スライスで触るため、
// 💡 毎回全文を走査・変換すると二乗になる。文字のバイト位置表を
// 💡 文字列ごとに1回だけ作って使い回す。表は文字列本体への参照を
// 💡 保持するので、同じ先頭ポインタ＋長さは同じ内容を指す
type pyStringIndex struct {
	text    string
	offsets []int
}

var pyStringCache [4]pyStringIndex
var pyStringCacheNext int

// 💡 キャッシュ対象にする最小バイト数（小さい文字列は直接走査）
const pyStringCacheMin = 512

// 💡 文字位置表を引く。対象外の小さい文字列では nil を返す
func pyRuneOffsets(text string) []int {
	if len(text) < pyStringCacheMin {
		return nil
	}
	data := unsafe.StringData(text)
	for i := range pyStringCache {
		slot := &pyStringCache[i]
		if slot.offsets != nil && len(slot.text) == len(text) &&
			unsafe.StringData(slot.text) == data {
			return slot.offsets
		}
	}
	offsets := make([]int, 0, len(text)/2+2)
	for at := range text {
		offsets = append(offsets, at)
	}
	offsets = append(offsets, len(text))
	slot := &pyStringCache[pyStringCacheNext]
	pyStringCacheNext = (pyStringCacheNext + 1) % len(pyStringCache)
	slot.text = text
	slot.offsets = offsets
	return offsets
}

// 💡 文字数を数える（大きい文字列は位置表を使い回す）
func pyRuneCount(text string) int {
	if offsets := pyRuneOffsets(text); offsets != nil {
		return len(offsets) - 1
	}
	return utf8.RuneCountInString(text)
}

// 💡 リスト・タプル・辞書・集合・文字列を反復用に開く
func pyIter(value interface{}) []interface{} {
	switch v := value.(type) {
	case *pyList:
		out := make([]interface{}, len(v.items))
		copy(out, v.items)
		return out
	case *pyTuple:
		out := make([]interface{}, len(v.items))
		copy(out, v.items)
		return out
	case *pyDict:
		out := make([]interface{}, len(v.keys))
		copy(out, v.keys)
		return out
	case *pySet:
		out := make([]interface{}, len(v.items))
		copy(out, v.items)
		return out
	case string:
		// 💡 1文字ずつ部分文字列で切り出す（確保なし）
		out := make([]interface{}, 0, pyRuneCount(v))
		for at := 0; at < len(v); {
			_, size := utf8.DecodeRuneInString(v[at:])
			out = append(out, v[at:at+size])
			at += size
		}
		return out
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"反復できない値です: " + pyTypeName(value)}})
	}
}

// 💡 長さ（文字列は文字数）
func pyLen(value interface{}) int64 {
	switch v := value.(type) {
	case string:
		return int64(pyRuneCount(v))
	case *pyList:
		return int64(len(v.items))
	case *pyTuple:
		return int64(len(v.items))
	case *pyDict:
		return int64(len(v.keys))
	case *pySet:
		return int64(len(v.items))
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"長さを持たない値です: " + pyTypeName(value)}})
	}
}

// 💡 Pythonの真偽判定
func pyTruthy(value interface{}) bool {
	switch v := value.(type) {
	case nil:
		return false
	case bool:
		return v
	case int64:
		return v != 0
	case float64:
		return v != 0
	case string:
		return v != ""
	case *pyList:
		return len(v.items) > 0
	case *pyTuple:
		return len(v.items) > 0
	case *pyDict:
		return len(v.keys) > 0
	case *pySet:
		return len(v.items) > 0
	default:
		return true
	}
}

// 💡 型名（isinstanceとエラー表示用）
func pyTypeName(value interface{}) string {
	switch v := value.(type) {
	case nil:
		return "NoneType"
	case bool:
		return "bool"
	case int64:
		return "int"
	case float64:
		return "float"
	case string:
		return "str"
	case *pyList:
		return "list"
	case *pyTuple:
		return "tuple"
	case *pyDict:
		return "dict"
	case *pySet:
		return "set"
	case *pyNode:
		return v.kind
	case *pySabaError:
		return "SabaError"
	case *pyExc:
		return v.typeName
	case *pyFunc:
		return "function"
	case *pyClass:
		return "type"
	case *pyType:
		return "type"
	default:
		return fmt.Sprintf("%T", value)
	}
}

// 💡 数値として読む（boolは 0/1）
func pyNumber(value interface{}) (float64, bool) {
	switch v := value.(type) {
	case bool:
		if v {
			return 1, true
		}
		return 0, true
	case int64:
		return float64(v), true
	case float64:
		return v, true
	default:
		return 0, false
	}
}

// 💡 整数として読む
func pyIntValue(value interface{}) (int64, bool) {
	switch v := value.(type) {
	case bool:
		if v {
			return 1, true
		}
		return 0, true
	case int64:
		return v, true
	default:
		return 0, false
	}
}

// 📌 等価判定（Pythonの ==）
func pyEq(left, right interface{}) bool {
	if left == nil || right == nil {
		return left == nil && right == nil
	}
	if ln, ok := pyNumber(left); ok {
		rn, rok := pyNumber(right)
		return rok && ln == rn
	}
	switch l := left.(type) {
	case string:
		r, ok := right.(string)
		return ok && l == r
	case *pyList:
		r, ok := right.(*pyList)
		return ok && pyItemsEq(l.items, r.items)
	case *pyTuple:
		r, ok := right.(*pyTuple)
		return ok && pyItemsEq(l.items, r.items)
	case *pyDict:
		r, ok := right.(*pyDict)
		if !ok || len(l.keys) != len(r.keys) {
			return false
		}
		for _, key := range l.keys {
			lv, _ := l.get(key)
			rv, exists := r.get(key)
			if !exists || !pyEq(lv, rv) {
				return false
			}
		}
		return true
	case *pySet:
		r, ok := right.(*pySet)
		if !ok || len(l.items) != len(r.items) {
			return false
		}
		for _, item := range l.items {
			if !r.has(item) {
				return false
			}
		}
		return true
	case *pyNode:
		r, ok := right.(*pyNode)
		if !ok || l.kind != r.kind {
			return false
		}
		// 💡 構文木ノードは項目の等価で比べる（Python版と同じ）
		if fields, isAST := astNodeFields[l.kind]; isAST {
			for _, name := range fields {
				if !pyEq(l.fields[name], r.fields[name]) {
					return false
				}
			}
			return true
		}
		return l == r
	default:
		return left == right
	}
}

// 💡 並びの等価判定
func pyItemsEq(left, right []interface{}) bool {
	if len(left) != len(right) {
		return false
	}
	for i := range left {
		if !pyEq(left[i], right[i]) {
			return false
		}
	}
	return true
}

// 💡 同一性（Pythonの is）。小さい整数と真偽値は値で比べる
func pyIs(left, right interface{}) bool {
	if left == nil || right == nil {
		return left == nil && right == nil
	}
	switch l := left.(type) {
	case bool:
		r, ok := right.(bool)
		return ok && l == r
	case int64:
		r, ok := right.(int64)
		return ok && l == r
	case string:
		r, ok := right.(string)
		return ok && l == r
	default:
		return left == right
	}
}

// 📌 順序比較（Pythonの < など）。比べられなければ例外
func pyCompare(left, right interface{}) int {
	if ln, ok := pyNumber(left); ok {
		if rn, rok := pyNumber(right); rok {
			switch {
			case ln < rn:
				return -1
			case ln > rn:
				return 1
			default:
				return 0
			}
		}
	}
	if ls, ok := left.(string); ok {
		if rs, rok := right.(string); rok {
			return strings.Compare(ls, rs)
		}
	}
	if lt, ok := left.(*pyTuple); ok {
		if rt, rok := right.(*pyTuple); rok {
			return pyItemsCompare(lt.items, rt.items)
		}
	}
	if ll, ok := left.(*pyList); ok {
		if rl, rok := right.(*pyList); rok {
			return pyItemsCompare(ll.items, rl.items)
		}
	}
	panic(&pyExc{typeName: "TypeError", args: []interface{}{
		"比べられない値です: " + pyTypeName(left) + " と " +
			pyTypeName(right)}})
}

// 💡 並び同士の辞書式比較
func pyItemsCompare(left, right []interface{}) int {
	for i := 0; i < len(left) && i < len(right); i++ {
		if !pyEq(left[i], right[i]) {
			return pyCompare(left[i], right[i])
		}
	}
	switch {
	case len(left) < len(right):
		return -1
	case len(left) > len(right):
		return 1
	default:
		return 0
	}
}

// 💡 含まれるか（Pythonの in）
func pyIn(item, container interface{}) bool {
	switch c := container.(type) {
	case string:
		s, ok := item.(string)
		return ok && strings.Contains(c, s)
	case *pyList:
		for _, entry := range c.items {
			if pyEq(entry, item) {
				return true
			}
		}
		return false
	case *pyTuple:
		for _, entry := range c.items {
			if pyEq(entry, item) {
				return true
			}
		}
		return false
	case *pyDict:
		_, ok := c.get(item)
		return ok
	case *pySet:
		return c.has(item)
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"in の右辺に使えない値です"}})
	}
}

// 📌 四則演算（Pythonの意味にそろえる）
func pyBinOp(op string, left, right interface{}) interface{} {
	switch op {
	case "+":
		if ls, ok := left.(string); ok {
			if rs, rok := right.(string); rok {
				return ls + rs
			}
		}
		if ll, ok := left.(*pyList); ok {
			if rl, rok := right.(*pyList); rok {
				return &pyList{items: append(
					append([]interface{}{}, ll.items...), rl.items...)}
			}
		}
		if lt, ok := left.(*pyTuple); ok {
			if rt, rok := right.(*pyTuple); rok {
				return &pyTuple{items: append(
					append([]interface{}{}, lt.items...), rt.items...)}
			}
		}
	case "*":
		if ls, ok := left.(string); ok {
			if n, nok := pyIntValue(right); nok {
				if n <= 0 {
					return ""
				}
				return strings.Repeat(ls, int(n))
			}
		}
		if ll, ok := left.(*pyList); ok {
			if n, nok := pyIntValue(right); nok {
				out := &pyList{}
				for i := int64(0); i < n; i++ {
					out.items = append(out.items, ll.items...)
				}
				return out
			}
		}
	case "%":
		if ls, ok := left.(string); ok {
			return pyPercentFormat(ls, right)
		}
	case "|":
		if ls, ok := left.(*pySet); ok {
			if rs, rok := right.(*pySet); rok {
				out := &pySet{}
				for _, item := range ls.items {
					out.add(item)
				}
				for _, item := range rs.items {
					out.add(item)
				}
				return out
			}
		}
		if ld, ok := left.(*pyDict); ok {
			if rd, rok := right.(*pyDict); rok {
				out := newPyDict()
				for _, key := range ld.keys {
					value, _ := ld.get(key)
					out.set(key, value)
				}
				for _, key := range rd.keys {
					value, _ := rd.get(key)
					out.set(key, value)
				}
				return out
			}
		}
	case "&":
		if ls, ok := left.(*pySet); ok {
			if rs, rok := right.(*pySet); rok {
				out := &pySet{}
				for _, item := range ls.items {
					if rs.has(item) {
						out.add(item)
					}
				}
				return out
			}
		}
	case "-":
		if ls, ok := left.(*pySet); ok {
			if rs, rok := right.(*pySet); rok {
				out := &pySet{}
				for _, item := range ls.items {
					if !rs.has(item) {
						out.add(item)
					}
				}
				return out
			}
		}
	}
	ln, lok := pyNumber(left)
	rn, rok := pyNumber(right)
	if !lok || !rok {
		panic(&pyExc{typeName: "TypeError", args: []interface{}{
			"演算できない値です: " + pyTypeName(left) + " " + op +
				" " + pyTypeName(right)}})
	}
	li, lIsInt := pyIntValue(left)
	ri, rIsInt := pyIntValue(right)
	bothInt := lIsInt && rIsInt
	switch op {
	case "+":
		if bothInt {
			return li + ri
		}
		return ln + rn
	case "-":
		if bothInt {
			return li - ri
		}
		return ln - rn
	case "*":
		if bothInt {
			return li * ri
		}
		return ln * rn
	case "/":
		if rn == 0 {
			panic(&pyExc{typeName: "ZeroDivisionError",
				args: []interface{}{"division by zero"}})
		}
		return ln / rn
	case "//":
		if rn == 0 {
			panic(&pyExc{typeName: "ZeroDivisionError",
				args: []interface{}{"division by zero"}})
		}
		if bothInt {
			q := li / ri
			if (li%ri != 0) && ((li < 0) != (ri < 0)) {
				q--
			}
			return q
		}
		return math.Floor(ln / rn)
	case "%":
		if rn == 0 {
			panic(&pyExc{typeName: "ZeroDivisionError",
				args: []interface{}{"modulo by zero"}})
		}
		if bothInt {
			r := li % ri
			if r != 0 && ((r < 0) != (ri < 0)) {
				r += ri
			}
			return r
		}
		return ln - math.Floor(ln/rn)*rn
	case "**":
		if bothInt && ri >= 0 {
			return int64(math.Pow(float64(li), float64(ri)))
		}
		return math.Pow(ln, rn)
	case "&":
		if bothInt {
			return li & ri
		}
	case "|":
		if bothInt {
			return li | ri
		}
	case "^":
		if bothInt {
			return li ^ ri
		}
	case "<<":
		if bothInt {
			return li << uint(ri)
		}
	case ">>":
		if bothInt {
			return li >> uint(ri)
		}
	}
	panic(&pyExc{typeName: "TypeError",
		args: []interface{}{"演算できない値です: " + op}})
}

// 💡 文字列の % 書式（%s・%d・%r 程度）
func pyPercentFormat(format string, right interface{}) string {
	values := []interface{}{right}
	if tuple, ok := right.(*pyTuple); ok {
		values = tuple.items
	}
	var out strings.Builder
	index := 0
	for i := 0; i < len(format); i++ {
		if format[i] != '%' || i+1 >= len(format) {
			out.WriteByte(format[i])
			continue
		}
		verb := format[i+1]
		i++
		if verb == '%' {
			out.WriteByte('%')
			continue
		}
		var value interface{}
		if index < len(values) {
			value = values[index]
			index++
		}
		switch verb {
		case 's':
			out.WriteString(pyStr(value))
		case 'r':
			out.WriteString(pyRepr(value))
		case 'd', 'i':
			n, _ := pyNumber(value)
			out.WriteString(strconv.FormatInt(int64(n), 10))
		default:
			out.WriteByte('%')
			out.WriteByte(verb)
		}
	}
	return out.String()
}

// 💡 単項演算
func pyUnaryOp(op string, value interface{}) interface{} {
	switch op {
	case "not":
		return !pyTruthy(value)
	case "-":
		if n, ok := pyIntValue(value); ok {
			return -n
		}
		if f, ok := pyNumber(value); ok {
			return -f
		}
	case "+":
		if n, ok := pyIntValue(value); ok {
			return n
		}
		if f, ok := pyNumber(value); ok {
			return f
		}
	case "~":
		if n, ok := pyIntValue(value); ok {
			return ^n
		}
	}
	panic(&pyExc{typeName: "TypeError",
		args: []interface{}{"単項演算できない値です: " + op}})
}

// 💡 複合代入（リストの += はその場で伸ばす）
func pyAugOp(op string, current, value interface{}) interface{} {
	if op == "+=" {
		if list, ok := current.(*pyList); ok {
			list.items = append(list.items, pyIter(value)...)
			return list
		}
		if set, ok := current.(*pySet); ok {
			_ = set
		}
	}
	if op == "|=" {
		if set, ok := current.(*pySet); ok {
			for _, item := range pyIter(value) {
				set.add(item)
			}
			return set
		}
		if dict, ok := current.(*pyDict); ok {
			if other, ook := value.(*pyDict); ook {
				for _, key := range other.keys {
					v, _ := other.get(key)
					dict.set(key, v)
				}
				return dict
			}
		}
	}
	return pyBinOp(strings.TrimSuffix(op, "="), current, value)
}

// 📌 添字アクセス
func pyIndex(container, index interface{}) interface{} {
	switch c := container.(type) {
	case string:
		if offsets := pyRuneOffsets(c); offsets != nil {
			i := pyIndexInt(index, len(offsets)-1)
			return c[offsets[i]:offsets[i+1]]
		}
		return pyStringCharAt(c, index)
	case *pyList:
		return c.items[pyIndexInt(index, len(c.items))]
	case *pyTuple:
		return c.items[pyIndexInt(index, len(c.items))]
	case *pyDict:
		value, ok := c.get(index)
		if !ok {
			panic(&pyExc{typeName: "KeyError", args: []interface{}{index}})
		}
		return value
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"添字で読めない値です: " +
				pyTypeName(container)}})
	}
}

// 💡 小さい文字列の添字（全文変換せず必要な位置まで走査）
func pyStringCharAt(text string, index interface{}) string {
	n, ok := pyIntValue(index)
	if !ok {
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"添字は整数にしてください"}})
	}
	if n < 0 {
		n += int64(utf8.RuneCountInString(text))
	}
	if n < 0 {
		panic(&pyExc{typeName: "IndexError",
			args: []interface{}{"index out of range"}})
	}
	at := int64(0)
	for pos := 0; pos < len(text); {
		_, size := utf8.DecodeRuneInString(text[pos:])
		if at == n {
			return text[pos : pos+size]
		}
		at++
		pos += size
	}
	panic(&pyExc{typeName: "IndexError",
		args: []interface{}{"index out of range"}})
}

// 💡 添字を範囲内へそろえる（負数は末尾から）
func pyIndexInt(index interface{}, size int) int {
	n, ok := pyIntValue(index)
	if !ok {
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"添字は整数にしてください"}})
	}
	if n < 0 {
		n += int64(size)
	}
	if n < 0 || n >= int64(size) {
		panic(&pyExc{typeName: "IndexError",
			args: []interface{}{"index out of range"}})
	}
	return int(n)
}

// 💡 スライスの範囲をPythonの規則でそろえる
func pySliceBounds(size int64, lo, hi interface{},
	stride int64) (int64, int64) {
	bound := func(value interface{}, def int64) int64 {
		if value == nil {
			return def
		}
		n, ok := pyIntValue(value)
		if !ok {
			panic(&pyExc{typeName: "TypeError",
				args: []interface{}{"スライスは整数にしてください"}})
		}
		if n < 0 {
			n += size
		}
		if stride > 0 {
			if n < 0 {
				n = 0
			}
			if n > size {
				n = size
			}
		} else {
			if n < -1 {
				n = -1
			}
			if n > size-1 {
				n = size - 1
			}
		}
		return n
	}
	if stride > 0 {
		return bound(lo, 0), bound(hi, size)
	}
	return bound(lo, size-1), bound(hi, -1)
}

// 💡 スライス（文字列・リスト・タプル）
func pySlice(container, lo, hi, step interface{}) interface{} {
	stride := int64(1)
	if step != nil {
		s, ok := pyIntValue(step)
		if !ok || s == 0 {
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"slice step cannot be zero"}})
		}
		stride = s
	}
	if text, isStr := container.(string); isStr {
		return pyStringSlice(text, lo, hi, stride)
	}
	var items []interface{}
	switch c := container.(type) {
	case *pyList:
		items = c.items
	case *pyTuple:
		items = c.items
	default:
		// 💡 辞書・集合は従来どおり反復順で開く
		items = pyIter(container)
	}
	start, stop := pySliceBounds(int64(len(items)), lo, hi, stride)
	out := []interface{}{}
	if stride > 0 {
		for i := start; i < stop; i += stride {
			out = append(out, items[i])
		}
	} else {
		for i := start; i > stop; i += stride {
			out = append(out, items[i])
		}
	}
	if _, isTuple := container.(*pyTuple); isTuple {
		return &pyTuple{items: out}
	}
	return &pyList{items: out}
}

// 💡 文字列のスライス（全文を1文字ずつの並びへ展開しない）
func pyStringSlice(text string, lo, hi interface{},
	stride int64) string {
	offsets := pyRuneOffsets(text)
	if offsets == nil {
		// 💡 小さい文字列は位置表をその場で作る
		offsets = make([]int, 0, len(text)+1)
		for at := range text {
			offsets = append(offsets, at)
		}
		offsets = append(offsets, len(text))
	}
	start, stop := pySliceBounds(int64(len(offsets)-1), lo, hi, stride)
	if stride == 1 {
		if start >= stop {
			return ""
		}
		return text[offsets[start]:offsets[stop]]
	}
	var out strings.Builder
	if stride > 0 {
		for i := start; i < stop; i += stride {
			out.WriteString(text[offsets[i]:offsets[i+1]])
		}
	} else {
		for i := start; i > stop; i += stride {
			out.WriteString(text[offsets[i]:offsets[i+1]])
		}
	}
	return out.String()
}

// 💡 添字への代入
func pySetIndex(container, index, value interface{}) {
	switch c := container.(type) {
	case *pyList:
		c.items[pyIndexInt(index, len(c.items))] = value
	case *pyDict:
		c.set(index, value)
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"添字へ代入できない値です"}})
	}
}

// 💡 添字の削除
func pyDelIndex(container, index interface{}) {
	switch c := container.(type) {
	case *pyDict:
		c.del(index)
	case *pyList:
		i := pyIndexInt(index, len(c.items))
		c.items = append(c.items[:i], c.items[i+1:]...)
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"添字を消せない値です"}})
	}
}

// 📌 文字列化（Pythonの str）
func pyStr(value interface{}) string {
	switch v := value.(type) {
	case nil:
		return "None"
	case bool:
		if v {
			return "True"
		}
		return "False"
	case int64:
		return strconv.FormatInt(v, 10)
	case float64:
		return pyFloatStr(v)
	case string:
		return v
	case *pySabaError:
		return v.format()
	case *pyExc:
		if len(v.args) == 1 {
			return pyStr(v.args[0])
		}
		return pyRepr(value)
	case *pyType:
		return "<class '" + v.name + "'>"
	case *pyClass:
		return "<class '" + v.name + "'>"
	default:
		return pyRepr(value)
	}
}

// 💡 小数の表示（Pythonの repr と同じ最短形、整数値でも .0 を付ける）
func pyFloatStr(value float64) string {
	if math.IsInf(value, 1) {
		return "inf"
	}
	if math.IsInf(value, -1) {
		return "-inf"
	}
	if math.IsNaN(value) {
		return "nan"
	}
	text := strconv.FormatFloat(value, 'g', -1, 64)
	if strings.ContainsAny(text, ".eE") {
		// 💡 指数表記は Python 形式（1e+16）へそろえる
		if i := strings.IndexAny(text, "eE"); i >= 0 {
			mantissa := text[:i]
			exp, _ := strconv.Atoi(text[i+1:])
			sign := "+"
			if exp < 0 {
				sign = "-"
				exp = -exp
			}
			return fmt.Sprintf("%se%s%02d", mantissa, sign, exp)
		}
		return text
	}
	return text + ".0"
}

// 📌 表現文字列（Pythonの repr）
func pyRepr(value interface{}) string {
	switch v := value.(type) {
	case string:
		return pyReprString(v)
	case *pyList:
		parts := make([]string, len(v.items))
		for i, item := range v.items {
			parts[i] = pyRepr(item)
		}
		return "[" + strings.Join(parts, ", ") + "]"
	case *pyTuple:
		parts := make([]string, len(v.items))
		for i, item := range v.items {
			parts[i] = pyRepr(item)
		}
		if len(parts) == 1 {
			return "(" + parts[0] + ",)"
		}
		return "(" + strings.Join(parts, ", ") + ")"
	case *pyDict:
		parts := []string{}
		for _, key := range v.keys {
			item, _ := v.get(key)
			parts = append(parts, pyRepr(key)+": "+pyRepr(item))
		}
		return "{" + strings.Join(parts, ", ") + "}"
	case *pySet:
		if len(v.items) == 0 {
			return "set()"
		}
		parts := make([]string, len(v.items))
		for i, item := range v.items {
			parts[i] = pyRepr(item)
		}
		return "{" + strings.Join(parts, ", ") + "}"
	case *pyNode:
		if fields, ok := astNodeFields[v.kind]; ok {
			parts := make([]string, len(fields))
			for i, name := range fields {
				parts[i] = name + "=" + pyRepr(v.fields[name])
			}
			return v.kind + "(" + strings.Join(parts, ", ") + ")"
		}
		return "<" + v.kind + ">"
	default:
		return pyStr(value)
	}
}

// 💡 文字列の repr（引用符とエスケープは Python 形式）
func pyReprString(text string) string {
	quote := '\''
	if strings.Contains(text, "'") && !strings.Contains(text, "\"") {
		quote = '"'
	}
	var out strings.Builder
	out.WriteRune(quote)
	for _, r := range text {
		switch {
		case r == quote || r == '\\':
			out.WriteByte('\\')
			out.WriteRune(r)
		case r == '\n':
			out.WriteString("\\n")
		case r == '\r':
			out.WriteString("\\r")
		case r == '\t':
			out.WriteString("\\t")
		case r < 0x20 || r == 0x7f:
			fmt.Fprintf(&out, "\\x%02x", r)
		case !unicode.IsPrint(r):
			if r <= 0xffff {
				fmt.Fprintf(&out, "\\u%04x", r)
			} else {
				fmt.Fprintf(&out, "\\U%08x", r)
			}
		default:
			out.WriteRune(r)
		}
	}
	out.WriteRune(quote)
	return out.String()
}

// 💡 並べ替え（Pythonの sorted。安定ソート）
func pySorted(items []interface{}, keyFn interface{},
	reverse bool) []interface{} {
	type entry struct {
		value interface{}
		key   interface{}
	}
	entries := make([]entry, len(items))
	for i, item := range items {
		key := item
		if keyFn != nil {
			key = pyCall(keyFn, []interface{}{item}, nil)
		}
		entries[i] = entry{value: item, key: key}
	}
	sort.SliceStable(entries, func(i, j int) bool {
		cmp := pyCompare(entries[i].key, entries[j].key)
		if reverse {
			return cmp > 0
		}
		return cmp < 0
	})
	out := make([]interface{}, len(entries))
	for i, e := range entries {
		out[i] = e.value
	}
	return out
}

// 💡 オブジェクトの識別子（Pythonの id）
var pyIDCounter int64 = 1 << 20
var pyIDMap = map[interface{}]int64{}

// 💡 同じオブジェクトには同じ番号を返す
func pyID(value interface{}) int64 {
	switch value.(type) {
	case nil, bool, int64, float64, string:
		return int64(reflect.ValueOf(&value).Pointer())
	}
	if id, ok := pyIDMap[value]; ok {
		return id
	}
	pyIDCounter++
	pyIDMap[value] = pyIDCounter
	return pyIDCounter
}

// 📌 生成コード用の入れ物生成
type pyStar struct{ value interface{} }

// 💡 リストリテラル（*展開を含む）
func pyListOf(items ...interface{}) interface{} {
	out := &pyList{items: make([]interface{}, 0, len(items))}
	for _, item := range items {
		if star, ok := item.(*pyStar); ok {
			out.items = append(out.items, pyIter(star.value)...)
		} else {
			out.items = append(out.items, item)
		}
	}
	return out
}

// 💡 タプルリテラル（*展開を含む）
func pyTupleOf(items ...interface{}) interface{} {
	out := &pyTuple{items: make([]interface{}, 0, len(items))}
	for _, item := range items {
		if star, ok := item.(*pyStar); ok {
			out.items = append(out.items, pyIter(star.value)...)
		} else {
			out.items = append(out.items, item)
		}
	}
	return out
}

// 💡 集合リテラル（*展開を含む）
func pySetOf(items ...interface{}) interface{} {
	out := &pySet{items: make([]interface{}, 0, len(items))}
	for _, item := range items {
		if star, ok := item.(*pyStar); ok {
			for _, entry := range pyIter(star.value) {
				out.add(entry)
			}
		} else {
			out.add(item)
		}
	}
	return out
}

// 💡 辞書リテラル（キーと値の交互、**展開は pyStar で渡す）
func pyDictOf(pairs ...interface{}) interface{} {
	out := &pyDict{keys: make([]interface{}, 0, len(pairs)/2),
		values: make([]interface{}, 0, len(pairs)/2)}
	for i := 0; i < len(pairs); i++ {
		if star, ok := pairs[i].(*pyStar); ok {
			if dict, isDict := star.value.(*pyDict); isDict {
				for _, key := range dict.keys {
					value, _ := dict.get(key)
					out.set(key, value)
				}
			}
			continue
		}
		out.set(pairs[i], pairs[i+1])
		i++
	}
	return out
}

// 💡 キーワード引数の辞書
func pyKwDict(pairs ...interface{}) *pyDict {
	if len(pairs) == 0 {
		return nil
	}
	out := &pyDict{keys: make([]interface{}, 0, len(pairs)/2),
		values: make([]interface{}, 0, len(pairs)/2)}
	for i := 0; i+1 < len(pairs); i += 2 {
		out.set(pairs[i], pairs[i+1])
	}
	return out
}

// 💡 呼び出し引数の*展開（無ければ並びをそのまま使う）
func pyExpandArgs(pos []interface{}) []interface{} {
	hasStar := false
	for _, item := range pos {
		if _, ok := item.(*pyStar); ok {
			hasStar = true
			break
		}
	}
	if !hasStar {
		return pos
	}
	out := make([]interface{}, 0, len(pos))
	for _, item := range pos {
		if star, ok := item.(*pyStar); ok {
			out = append(out, pyIter(star.value)...)
		} else {
			out = append(out, item)
		}
	}
	return out
}

// 💡 キーワード展開を混ぜる
func pyMergeKw(kw *pyDict, extra interface{}) *pyDict {
	if kw == nil {
		kw = newPyDict()
	}
	if dict, ok := extra.(*pyDict); ok {
		for _, key := range dict.keys {
			value, _ := dict.get(key)
			kw.set(key, value)
		}
	}
	return kw
}

// 📌 例外の送出と捕捉
// 💡 raise 文。例外でない値は TypeError にする
func pyRaise(value interface{}) {
	switch value.(type) {
	case *pySabaError, *pyExc:
		panic(value)
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"例外でない値を raise できません"}})
	}
}

// 💡 例外の型名
func pyExcTypeName(value interface{}) string {
	switch v := value.(type) {
	case *pySabaError:
		return "SabaError"
	case *pyExc:
		return v.typeName
	default:
		return ""
	}
}

// 💡 except の型指定に合うか
func pyExcMatches(value interface{}, types []string) bool {
	if len(types) == 0 {
		return true
	}
	name := pyExcTypeName(value)
	for _, typ := range types {
		if typ == name || typ == "Exception" ||
			typ == "BaseException" {
			return true
		}
		// 💡 LookupError は KeyError / IndexError の親
		if typ == "LookupError" &&
			(name == "KeyError" || name == "IndexError") {
			return true
		}
	}
	return false
}

// 📌 try 文の実行（return/break/continue は流れとして返す）
type pyHandler struct {
	types []string
	fn    func(exc interface{}) (string, interface{})
}

// 💡 本体・ハンドラ・finally を Python の順序で実行する
func pyTry(body func() (string, interface{}), handlers []pyHandler,
	finallyFn func() (string, interface{})) (string, interface{}) {
	flow, value, pending := pyRunCatching(body)
	if pending != nil {
		matched := false
		for _, handler := range handlers {
			if pyExcMatches(pending, handler.types) {
				flow, value, pending = pyRunCatching(
					func() (string, interface{}) {
						return handler.fn(pending)
					})
				matched = true
				break
			}
		}
		_ = matched
	}
	if finallyFn != nil {
		fFlow, fValue, fPending := pyRunCatching(finallyFn)
		if fPending != nil {
			panic(fPending)
		}
		if fFlow != "" {
			return fFlow, fValue
		}
	}
	if pending != nil {
		panic(pending)
	}
	return flow, value
}

// 💡 例外を捕まえて流れと一緒に返す
func pyRunCatching(fn func() (string, interface{})) (
	flow string, value interface{}, pending interface{}) {
	defer func() {
		if recovered := recover(); recovered != nil {
			if pyExcTypeName(recovered) == "" {
				panic(recovered)
			}
			pending = recovered
			flow, value = "", nil
		}
	}()
	flow, value = fn()
	return flow, value, nil
}

// 💡 タプル展開の要素数検査
func pyUnpack(value interface{}, count int) []interface{} {
	items := pyIter(value)
	if len(items) != count {
		panic(&pyExc{typeName: "ValueError", args: []interface{}{
			"展開する要素数が合いません"}})
	}
	return items
}

// 💡 f文字列の書式指定（.2f・,・% 程度）
func pyFormatSpec(value interface{}, spec string) string {
	if spec == "" {
		return pyStr(value)
	}
	number, ok := pyNumber(value)
	if !ok {
		return pyStr(value)
	}
	// 💡 例: .2f / ,.0f / .1% / 05d
	percent := strings.HasSuffix(spec, "%")
	trimmed := strings.TrimSuffix(spec, "%")
	comma := strings.Contains(trimmed, ",")
	trimmed = strings.ReplaceAll(trimmed, ",", "")
	verb := byte('f')
	if trimmed != "" {
		last := trimmed[len(trimmed)-1]
		if last == 'f' || last == 'd' || last == 'g' || last == 'e' {
			verb = last
			trimmed = trimmed[:len(trimmed)-1]
		}
	}
	precision := -1
	width := 0
	zeroPad := false
	if dot := strings.Index(trimmed, "."); dot >= 0 {
		precision, _ = strconv.Atoi(trimmed[dot+1:])
		trimmed = trimmed[:dot]
	}
	if trimmed != "" {
		if strings.HasPrefix(trimmed, "0") && len(trimmed) > 1 {
			zeroPad = true
		}
		width, _ = strconv.Atoi(trimmed)
	}
	if percent {
		number *= 100
	}
	var text string
	switch verb {
	case 'd':
		text = strconv.FormatInt(int64(number), 10)
	case 'g':
		if precision < 0 {
			precision = 6
		}
		text = strconv.FormatFloat(number, 'g', precision, 64)
	case 'e':
		if precision < 0 {
			precision = 6
		}
		text = strconv.FormatFloat(number, 'e', precision, 64)
	default:
		if precision < 0 {
			precision = 6
		}
		text = strconv.FormatFloat(number, 'f', precision, 64)
	}
	if comma {
		text = pyAddCommas(text)
	}
	if percent {
		text += "%"
	}
	for len(text) < width {
		if zeroPad && !strings.HasPrefix(text, "-") {
			text = "0" + text
		} else if zeroPad {
			text = "-" + "0" + text[1:]
		} else {
			text = " " + text
		}
	}
	return text
}

// 💡 整数部へ3桁区切りを入れる
func pyAddCommas(text string) string {
	sign := ""
	if strings.HasPrefix(text, "-") {
		sign = "-"
		text = text[1:]
	}
	intPart := text
	rest := ""
	if dot := strings.Index(text, "."); dot >= 0 {
		intPart, rest = text[:dot], text[dot:]
	}
	var out strings.Builder
	for i, r := range intPart {
		if i > 0 && (len(intPart)-i)%3 == 0 {
			out.WriteByte(',')
		}
		out.WriteRune(r)
	}
	return sign + out.String() + rest
}

// 💡 スライスの削除
func pyDelSlice(container, lo, hi, step interface{}) {
	list, ok := container.(*pyList)
	if !ok {
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"スライスを消せない値です"}})
	}
	size := int64(len(list.items))
	bound := func(value interface{}, def int64) int64 {
		if value == nil {
			return def
		}
		n, _ := pyIntValue(value)
		if n < 0 {
			n += size
		}
		if n < 0 {
			n = 0
		}
		if n > size {
			n = size
		}
		return n
	}
	start := bound(lo, 0)
	stop := bound(hi, size)
	if start < stop {
		list.items = append(list.items[:start], list.items[stop:]...)
	}
}

// 💡 raise 文の値形式（必ず panic する）
func pyRaiseValue(value interface{}) interface{} {
	pyRaise(value)
	return nil
}
