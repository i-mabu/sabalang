// 📌 メソッド呼び出しの直接実行（生成コードの高速化）
// 💡 生成コードは receiver.method(args) をここへ直接つなぐ。
// 💡 受け手が想定した型でない場合は通常の属性取得＋呼び出しへ
// 💡 戻すので、意味は pyGetAttr＋pyCall の経路と変わらない
package main

import (
	"math"
	"strings"
	"unicode"
	"unicode/utf8"
)

// 💡 通常経路へのフォールバック
func pyMethodFallback(recv interface{}, name string,
	pos ...interface{}) interface{} {
	return pyCall(pyGetAttr(recv, name), pos, nil)
}

// 📌 リスト・集合・辞書の更新系
func pyAppend(recv, item interface{}) interface{} {
	if list, ok := recv.(*pyList); ok {
		list.items = append(list.items, item)
		return nil
	}
	return pyMethodFallback(recv, "append", item)
}

func pyExtend(recv, iterable interface{}) interface{} {
	if list, ok := recv.(*pyList); ok {
		list.items = append(list.items, pyIter(iterable)...)
		return nil
	}
	return pyMethodFallback(recv, "extend", iterable)
}

func pyInsert(recv, index, item interface{}) interface{} {
	if list, ok := recv.(*pyList); ok {
		at, _ := pyIntValue(index)
		if at < 0 {
			at += int64(len(list.items))
		}
		if at < 0 {
			at = 0
		}
		if at > int64(len(list.items)) {
			at = int64(len(list.items))
		}
		list.items = append(list.items, nil)
		copy(list.items[at+1:], list.items[at:])
		list.items[at] = item
		return nil
	}
	return pyMethodFallback(recv, "insert", index, item)
}

func pyRemove(recv, item interface{}) interface{} {
	switch c := recv.(type) {
	case *pyList:
		for i, entry := range c.items {
			if pyEq(entry, item) {
				c.items = append(c.items[:i], c.items[i+1:]...)
				return nil
			}
		}
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"list.remove(x): x not in list"}})
	case *pySet:
		if !c.has(item) {
			panic(&pyExc{typeName: "KeyError",
				args: []interface{}{item}})
		}
		delete(c.seen, pyKeyOf(item))
		for i, entry := range c.items {
			if pyEq(entry, item) {
				c.items = append(c.items[:i], c.items[i+1:]...)
				break
			}
		}
		return nil
	}
	return pyMethodFallback(recv, "remove", item)
}

func pyAdd(recv, item interface{}) interface{} {
	if set, ok := recv.(*pySet); ok {
		set.add(item)
		return nil
	}
	return pyMethodFallback(recv, "add", item)
}

func pyDiscard(recv, item interface{}) interface{} {
	if set, ok := recv.(*pySet); ok {
		if set.has(item) {
			delete(set.seen, pyKeyOf(item))
			for i, entry := range set.items {
				if pyEq(entry, item) {
					set.items = append(set.items[:i],
						set.items[i+1:]...)
					break
				}
			}
		}
		return nil
	}
	return pyMethodFallback(recv, "discard", item)
}

func pyUpdate(recv, other interface{}) interface{} {
	switch c := recv.(type) {
	case *pyDict:
		if source, ok := other.(*pyDict); ok {
			for i, key := range source.keys {
				c.set(key, source.values[i])
			}
			return nil
		}
		for _, pair := range pyIter(other) {
			items := pyIter(pair)
			c.set(items[0], items[1])
		}
		return nil
	case *pySet:
		for _, item := range pyIter(other) {
			c.add(item)
		}
		return nil
	}
	return pyMethodFallback(recv, "update", other)
}

func pyClear(recv interface{}) interface{} {
	switch c := recv.(type) {
	case *pyList:
		c.items = nil
		return nil
	case *pyDict:
		c.keys = nil
		c.values = nil
		c.index = nil
		return nil
	case *pySet:
		c.items = nil
		c.seen = nil
		return nil
	}
	return pyMethodFallback(recv, "clear")
}

func pyCopy(recv interface{}) interface{} {
	switch c := recv.(type) {
	case *pyList:
		out := make([]interface{}, len(c.items))
		copy(out, c.items)
		return &pyList{items: out}
	case *pyDict:
		out := &pyDict{
			keys:   make([]interface{}, len(c.keys)),
			values: make([]interface{}, len(c.values)),
		}
		copy(out.keys, c.keys)
		copy(out.values, c.values)
		if len(out.keys) > pyContainerMapThreshold {
			out.index = make(map[interface{}]int, len(out.keys)*2)
			for i, key := range out.keys {
				out.index[pyKeyOf(key)] = i
			}
		}
		return out
	case *pySet:
		out := &pySet{items: make([]interface{}, 0, len(c.items))}
		for _, item := range c.items {
			out.add(item)
		}
		return out
	}
	return pyMethodFallback(recv, "copy")
}

func pySort(recv interface{}) interface{} {
	if list, ok := recv.(*pyList); ok {
		list.items = pySorted(list.items, nil, false)
		return nil
	}
	return pyMethodFallback(recv, "sort")
}

func pyReverse(recv interface{}) interface{} {
	if list, ok := recv.(*pyList); ok {
		for i, j := 0, len(list.items)-1; i < j; i, j = i+1, j-1 {
			list.items[i], list.items[j] = list.items[j], list.items[i]
		}
		return nil
	}
	return pyMethodFallback(recv, "reverse")
}

// 📌 辞書の読み取り系
func pyDictGet(recv, key, def interface{}) interface{} {
	if dict, ok := recv.(*pyDict); ok {
		if value, exists := dict.get(key); exists {
			return value
		}
		return def
	}
	return pyMethodFallback(recv, "get", key, def)
}

func pyKeys(recv interface{}) interface{} {
	if dict, ok := recv.(*pyDict); ok {
		out := make([]interface{}, len(dict.keys))
		copy(out, dict.keys)
		return &pyList{items: out}
	}
	return pyMethodFallback(recv, "keys")
}

func pyValues(recv interface{}) interface{} {
	if dict, ok := recv.(*pyDict); ok {
		out := make([]interface{}, len(dict.values))
		copy(out, dict.values)
		return &pyList{items: out}
	}
	return pyMethodFallback(recv, "values")
}

func pyItems(recv interface{}) interface{} {
	if dict, ok := recv.(*pyDict); ok {
		out := &pyList{items: make([]interface{}, 0, len(dict.keys))}
		for i, key := range dict.keys {
			out.items = append(out.items,
				&pyTuple{items: []interface{}{key, dict.values[i]}})
		}
		return out
	}
	return pyMethodFallback(recv, "items")
}

func pySetDefault(recv, key, def interface{}) interface{} {
	if dict, ok := recv.(*pyDict); ok {
		if value, exists := dict.get(key); exists {
			return value
		}
		dict.set(key, def)
		return def
	}
	return pyMethodFallback(recv, "setdefault", key, def)
}

// 💡 pop は引数の個数で意味が変わるため個数も渡す
func pyPop(recv interface{}, arity int, arg, def interface{}) interface{} {
	switch c := recv.(type) {
	case *pyList:
		if len(c.items) == 0 {
			panic(&pyExc{typeName: "IndexError",
				args: []interface{}{"pop from empty list"}})
		}
		at := len(c.items) - 1
		if arity > 0 {
			at = pyIndexInt(arg, len(c.items))
		}
		value := c.items[at]
		c.items = append(c.items[:at], c.items[at+1:]...)
		return value
	case *pyDict:
		value, exists := c.get(arg)
		if !exists {
			if arity > 1 {
				return def
			}
			panic(&pyExc{typeName: "KeyError",
				args: []interface{}{arg}})
		}
		c.del(arg)
		return value
	}
	switch arity {
	case 0:
		return pyMethodFallback(recv, "pop")
	case 1:
		return pyMethodFallback(recv, "pop", arg)
	default:
		return pyMethodFallback(recv, "pop", arg, def)
	}
}

// 📌 文字列のメソッド
func pyJoin(recv, iterable interface{}) interface{} {
	if sep, ok := recv.(string); ok {
		items := pyIter(iterable)
		parts := make([]string, len(items))
		for i, item := range items {
			parts[i] = pyStr(item)
		}
		return strings.Join(parts, sep)
	}
	return pyMethodFallback(recv, "join", iterable)
}

// 💡 strip 系（chars が nil なら空白を落とす）
func pyStrip(recv, chars interface{}, mode int) interface{} {
	text, ok := recv.(string)
	if !ok {
		name := []string{"strip", "lstrip", "rstrip"}[mode]
		if chars == nil {
			return pyMethodFallback(recv, name)
		}
		return pyMethodFallback(recv, name, chars)
	}
	trim := func(r rune) bool {
		if chars == nil {
			return unicode.IsSpace(r)
		}
		return strings.ContainsRune(pyStr(chars), r)
	}
	switch mode {
	case 1:
		return strings.TrimLeftFunc(text, trim)
	case 2:
		return strings.TrimRightFunc(text, trim)
	default:
		return strings.TrimFunc(text, trim)
	}
}

func pyLower(recv interface{}) interface{} {
	if text, ok := recv.(string); ok {
		return strings.ToLower(text)
	}
	return pyMethodFallback(recv, "lower")
}

func pyUpper(recv interface{}) interface{} {
	if text, ok := recv.(string); ok {
		return strings.ToUpper(text)
	}
	return pyMethodFallback(recv, "upper")
}

func pyStartsWith(recv, prefix interface{}) interface{} {
	if text, ok := recv.(string); ok {
		for _, candidate := range pyIterOrSingle(prefix) {
			if strings.HasPrefix(text, pyStr(candidate)) {
				return true
			}
		}
		return false
	}
	return pyMethodFallback(recv, "startswith", prefix)
}

func pyEndsWith(recv, suffix interface{}) interface{} {
	if text, ok := recv.(string); ok {
		for _, candidate := range pyIterOrSingle(suffix) {
			if strings.HasSuffix(text, pyStr(candidate)) {
				return true
			}
		}
		return false
	}
	return pyMethodFallback(recv, "endswith", suffix)
}

func pySplit(recv, sep, maxSplit interface{},
	name string) interface{} {
	if text, ok := recv.(string); ok {
		pos := []interface{}{sep, maxSplit}
		return pyStringSplit(text, name, pos, nil)
	}
	return pyMethodFallback(recv, name, sep, maxSplit)
}

func pyReplace(recv, old, newText, count interface{}) interface{} {
	if text, ok := recv.(string); ok {
		n := -1
		if count != nil {
			v, _ := pyIntValue(count)
			n = int(v)
		}
		return strings.Replace(text, pyStr(old), pyStr(newText), n)
	}
	if count == nil {
		return pyMethodFallback(recv, "replace", old, newText)
	}
	return pyMethodFallback(recv, "replace", old, newText, count)
}

func pyFind(recv, sub interface{}, name string) interface{} {
	if text, ok := recv.(string); ok {
		at := strings.Index(text, pyStr(sub))
		if name == "rfind" || name == "rindex" {
			at = strings.LastIndex(text, pyStr(sub))
		}
		if at < 0 {
			if name == "index" || name == "rindex" {
				panic(&pyExc{typeName: "ValueError",
					args: []interface{}{"substring not found"}})
			}
			return int64(-1)
		}
		return int64(utf8.RuneCountInString(text[:at]))
	}
	return pyMethodFallback(recv, name, sub)
}

func pyCount(recv, item interface{}) interface{} {
	switch c := recv.(type) {
	case string:
		return int64(strings.Count(c, pyStr(item)))
	case *pyList:
		return pyCountItems(c.items, item)
	case *pyTuple:
		return pyCountItems(c.items, item)
	}
	return pyMethodFallback(recv, "count", item)
}

func pyCountItems(items []interface{}, item interface{}) interface{} {
	count := int64(0)
	for _, entry := range items {
		if pyEq(entry, item) {
			count++
		}
	}
	return count
}

func pyIndexOf(recv, item interface{}) interface{} {
	switch c := recv.(type) {
	case string:
		return pyFind(recv, item, "index")
	case *pyList:
		for i, entry := range c.items {
			if pyEq(entry, item) {
				return int64(i)
			}
		}
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"value is not in list"}})
	case *pyTuple:
		for i, entry := range c.items {
			if pyEq(entry, item) {
				return int64(i)
			}
		}
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"tuple.index(x): x not in tuple"}})
	}
	return pyMethodFallback(recv, "index", item)
}

// 💡 isdigit 等の文字種判定（kind は生成コードが渡す定数）
func pyStrPred(recv interface{}, kind int) interface{} {
	text, ok := recv.(string)
	if !ok {
		name := []string{"isdigit", "isalpha", "isalnum",
			"isspace", "isupper", "islower"}[kind]
		return pyMethodFallback(recv, name)
	}
	if text == "" {
		return false
	}
	for _, r := range text {
		var ok bool
		switch kind {
		case 0:
			ok = unicode.IsDigit(r)
		case 1:
			ok = unicode.IsLetter(r)
		case 2:
			ok = unicode.IsLetter(r) || unicode.IsDigit(r)
		case 3:
			ok = unicode.IsSpace(r)
		case 4:
			ok = !unicode.IsLetter(r) || unicode.IsUpper(r)
		default:
			ok = !unicode.IsLetter(r) || unicode.IsLower(r)
		}
		if !ok {
			return false
		}
	}
	return true
}

func pyIsInteger(recv interface{}) interface{} {
	switch v := recv.(type) {
	case float64:
		return v == math.Trunc(v)
	case int64:
		return true
	}
	return pyMethodFallback(recv, "is_integer")
}

// 📌 組み込み関数の直接実行
func pyGetAttrCall(obj, name, def interface{},
	hasDef bool) interface{} {
	attr := pyStr(name)
	if hasDef {
		if pyHasAttr(obj, attr) {
			return pyGetAttr(obj, attr)
		}
		return def
	}
	return pyGetAttr(obj, attr)
}

func pyHasAttrCall(obj, name interface{}) interface{} {
	return pyHasAttr(obj, pyStr(name))
}

func pySetAttrCall(obj, name, value interface{}) interface{} {
	pySetAttr(obj, pyStr(name), value)
	return nil
}

// 💡 type(x) の結果は型名ごとに使い回す
var pyTypeValues = map[string]interface{}{}

func pyTypeCall(value interface{}) interface{} {
	name := pyTypeName(value)
	if cached, ok := pyTypeValues[name]; ok {
		return cached
	}
	out := &pyType{name: name}
	pyTypeValues[name] = out
	return out
}

// 💡 _fields タプルはノード種別ごとに使い回す
var pyFieldsTuples = map[string]interface{}{}

func pyFieldsTuple(kind string) interface{} {
	if cached, ok := pyFieldsTuples[kind]; ok {
		return cached
	}
	out := &pyTuple{}
	for _, field := range astNodeFields[kind] {
		out.items = append(out.items, field)
	}
	pyFieldsTuples[kind] = out
	return out
}
