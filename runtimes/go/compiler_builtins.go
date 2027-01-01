// 📌 コンパイラ移植の組み込み関数とメソッド
// 💡 Python版コンパイラが使う組み込み・文字列/入れ物メソッド・
// 💡 標準ライブラリ相当（re・difflib等）と、checkerが借りる
// 💡 http・media・logbook・scheduling の検査関数をGoで用意する
package main

import (
	"math"
	"net"
	"net/url"
	"regexp"
	"strconv"
	"strings"
	"time"
	"unicode"
	"unicode/utf8"

	_ "time/tzdata"
)

// 📌 呼び出しの振り分け
func pyCall(fn interface{}, pos []interface{},
	kw *pyDict) interface{} {
	pos = pyExpandArgs(pos)
	switch f := fn.(type) {
	case *pyFunc:
		return f.fn(f.self, pos, kw)
	case *pyClass:
		return pyConstruct(f, pos, kw)
	case *pyType:
		return pyBuiltinTypeCall(f.name, pos, kw)
	case string:
		// 💡 組み込み関数は名前の文字列で運ぶ
		if strings.HasPrefix(f, "\x00builtin\x00") {
			return pyBuiltin(strings.TrimPrefix(f, "\x00builtin\x00"),
				pos, kw)
		}
	}
	panic(&pyExc{typeName: "TypeError",
		args: []interface{}{"呼べない値です: " + pyTypeName(fn)}})
}

// 💡 組み込み関数の値（呼び出しのたびに文字列を作らない）
var pyBuiltinValues = map[string]interface{}{}

func pyBuiltinValue(name string) interface{} {
	if value, ok := pyBuiltinValues[name]; ok {
		return value
	}
	value := "\x00builtin\x00" + name
	pyBuiltinValues[name] = value
	return value
}

// 📌 クラスの生成（構文木ノード・dataclass・__init__持ち）
func pyConstruct(class *pyClass, pos []interface{}, kw *pyDict) interface{} {
	if class.name == "SabaError" {
		message := pyPos(pos, kw, 0, "message", pyMissing)
		line := pyPos(pos, kw, 1, "line", nil)
		filename := pyPos(pos, kw, 2, "filename", nil)
		return &pySabaError{message: pyStr(message), line: line,
			filename: filename}
	}
	node := &pyNode{kind: class.name,
		fields: make(map[string]interface{}, 8)}
	if fields, ok := astNodeFields[class.name]; ok {
		defaults := astNodeDefaults[class.name]
		for i, name := range fields {
			def, hasDef := defaults[name]
			if !hasDef {
				def = pyMissing
			}
			value := pyPos(pos, kw, i, name, def)
			if value == def {
				// 💡 list/dict の既定値は生成のたびに新しくする
				switch def.(type) {
				case *pyList:
					value = &pyList{}
				case *pyDict:
					value = newPyDict()
				case *pyTuple:
					value = &pyTuple{}
				}
			}
			node.fields[name] = value
		}
		if kw != nil {
			if filename, ok := kw.get("filename"); ok {
				node.filename = filename
				if _, hasField := node.fields["filename"]; hasField {
					node.fields["filename"] = filename
				}
			}
		}
		if _, hasField := node.fields["filename"]; hasField &&
			node.filename == nil {
			node.filename = node.fields["filename"]
		}
		return node
	}
	if fields, ok := pyDataclassFields[class.name]; ok {
		for i, name := range fields {
			def, hasDef := pyDataclassDefaults[class.name][name]
			if !hasDef {
				def = pyMissing
			}
			value := pyPos(pos, kw, i, name, def)
			if _, isList := value.(*pyList); isList && value == def {
				value = &pyList{}
			}
			node.fields[name] = value
		}
		return node
	}
	if init, ok := class.methods["__init__"]; ok {
		init.fn(node, pos, kw)
	}
	return node
}

// 💡 dataclass相当の項目（Token・CheckResult）
var pyDataclassFields = map[string][]string{
	"Token":       {"kind", "value", "line"},
	"CheckResult": {"warnings"},
}
var pyDataclassDefaults = map[string]map[string]interface{}{
	"CheckResult": {"warnings": &pyList{}},
}

// 📌 属性の読み取り
func pyGetAttr(obj interface{}, name string) interface{} {
	switch o := obj.(type) {
	case *pyNode:
		if name == "filename" {
			if value, ok := o.fields["filename"]; ok {
				return value
			}
			return o.filename
		}
		if name == "extension_name" {
			return o.extName
		}
		if value, ok := o.fields[name]; ok {
			return value
		}
		if method := pyNodeMethod(o, name); method != nil {
			return method
		}
		if name == "__dict__" {
			dict := newPyDict()
			for key, value := range o.fields {
				dict.set(key, value)
			}
			return dict
		}
	case *pySabaError:
		switch name {
		case "message":
			return o.message
		case "line":
			return o.line
		case "filename":
			return o.filename
		case "format":
			return &pyFunc{name: "format",
				fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} { return o.format() }}
		}
	case *pyExc:
		if name == "args" {
			return &pyTuple{items: o.args}
		}
	case *pyType:
		switch name {
		case "__name__":
			return o.name
		case "_fields":
			return pyFieldsTuple(o.name)
		case "fromkeys":
			return &pyFunc{name: "fromkeys",
				fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
					dict := newPyDict()
					value := pyPos(pos, kw, 1, "value", nil)
					for _, key := range pyIter(pyPos(pos, kw, 0, "keys",
						pyMissing)) {
						dict.set(key, value)
					}
					return dict
				}}
		case "fromisoformat":
			return &pyFunc{name: "fromisoformat",
				fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
					return pyFromISOFormat(pyStr(pyPos(pos, kw, 0,
						"text", pyMissing)))
				}}
		}
	case *pyClass:
		if name == "__name__" {
			return o.name
		}
		if name == "_fields" {
			out := &pyTuple{}
			for _, field := range astNodeFields[o.name] {
				out.items = append(out.items, field)
			}
			return out
		}
	case *pyModule:
		return pyModuleAttr(o.name, name)
	case *pyRegex:
		return pyRegexMethod(o, name)
	case *pyMatch:
		return pyMatchMethod(o, name)
	case string:
		return pyStringMethod(o, name)
	case *pyList:
		return pyListMethod(o, name)
	case *pyTuple:
		return pyTupleMethod(o, name)
	case *pyDict:
		return pyDictMethod(o, name)
	case *pySet:
		return pySetMethod(o, name)
	case float64:
		if name == "is_integer" {
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				return o == math.Trunc(o)
			}}
		}
	case int64:
		if name == "is_integer" {
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				return true
			}}
		}
	}
	panic(&pyExc{typeName: "AttributeError", args: []interface{}{
		pyTypeName(obj) + " に " + name + " はありません"}})
}

// 💡 属性があるか（例外を出さない）
func pyHasAttr(obj interface{}, name string) (result bool) {
	if node, ok := obj.(*pyNode); ok {
		if name == "filename" || name == "extension_name" ||
			name == "__dict__" {
			return true
		}
		if _, exists := node.fields[name]; exists {
			return true
		}
		if name == "qualified_name" &&
			(node.kind == "Command" || node.kind == "CommandGroup") {
			return true
		}
		if name == "guild_guaranteed" && node.kind == "Command" {
			return true
		}
		switch node.kind + "." + name {
		case "Program.slash_commands", "Program.all_commands",
			"StoreDecl.is_shared":
			return true
		}
		if class, exists := pyClasses[node.kind]; exists {
			_, hasMethod := class.methods[name]
			return hasMethod
		}
		return false
	}
	defer func() {
		if recover() != nil {
			result = false
		}
	}()
	pyGetAttr(obj, name)
	return true
}

// 📌 属性への代入
func pySetAttr(obj interface{}, name string, value interface{}) {
	switch o := obj.(type) {
	case *pyNode:
		if name == "filename" {
			o.filename = value
			if _, ok := o.fields["filename"]; ok {
				o.fields["filename"] = value
			}
			return
		}
		if name == "extension_name" {
			o.extName = pyStr(value)
			return
		}
		o.fields[name] = value
		return
	case *pySabaError:
		switch name {
		case "message":
			o.message = pyStr(value)
		case "line":
			o.line = value
		case "filename":
			o.filename = value
		}
		return
	}
	panic(&pyExc{typeName: "AttributeError", args: []interface{}{
		pyTypeName(obj) + " の " + name + " へ代入できません"}})
}

// 💡 ノードのメソッドとプロパティ（ast_nodes.py の定義どおり）
func pyNodeMethod(node *pyNode, name string) interface{} {
	if node.kind == "<SequenceMatcher>" && name == "ratio" {
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pySequenceRatio(pyStr(node.fields["left"]),
				pyStr(node.fields["right"]))
		}}
	}
	if node.kind == "<super>" {
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return nil
		}}
	}
	// 💡 Program の集計メソッド
	switch node.kind + "." + name {
	case "Program.slash_commands", "Program.all_commands":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pyProgramCommands(node, name == "all_commands")
		}}
	case "StoreDecl.is_shared":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			field := pyPos(pos, kw, 0, "field_decl", pyMissing)
			if pyTruthy(node.fields["shared"]) {
				return true
			}
			if fieldNode, ok := field.(*pyNode); ok {
				return pyTruthy(fieldNode.fields["shared"])
			}
			return false
		}}
	}
	if name == "qualified_name" &&
		(node.kind == "Command" || node.kind == "CommandGroup") {
		path := pyIter(node.fields["path"])
		if len(path) > 0 {
			parts := make([]string, len(path))
			for i, item := range path {
				parts[i] = pyStr(item)
			}
			return strings.Join(parts, " ")
		}
		return node.fields["name"]
	}
	if name == "guild_guaranteed" && node.kind == "Command" {
		if pyTruthy(node.fields["guild_only"]) ||
			pyTruthy(node.fields["guild_ids"]) {
			return true
		}
		contexts := node.fields["contexts"]
		return contexts != nil && pyEq(contexts,
			&pyList{items: []interface{}{"guild"}})
	}
	if class, ok := pyClasses[node.kind]; ok {
		if method, exists := class.methods[name]; exists {
			// 💡 Parser・Checker等のselfメソッドは同じ束縛を使い回す
			if node.bound == nil {
				node.bound = map[string]interface{}{}
			}
			if bound, cached := node.bound[name]; cached {
				return bound
			}
			bound := &pyFunc{name: name, self: node, fn: method.fn}
			node.bound[name] = bound
			return bound
		}
	}
	return nil
}

// 💡 slash_commands / all_commands の実装
func pyProgramCommands(program *pyNode, all bool) interface{} {
	found := &pyList{}
	found.items = append(found.items,
		pyIter(program.fields["commands"])...)
	queue := pyIter(program.fields["command_groups"])
	for len(queue) > 0 {
		group := queue[0].(*pyNode)
		queue = queue[1:]
		found.items = append(found.items,
			pyIter(group.fields["commands"])...)
		queue = append(queue, pyIter(group.fields["groups"])...)
	}
	if all {
		found.items = append(found.items,
			pyIter(program.fields["context_menus"])...)
		found.items = append(found.items,
			pyIter(program.fields["prefix_commands"])...)
	}
	return found
}

// 💡 クラス登録表（生成コードが init で埋める）
var pyClasses = map[string]*pyClass{}

// 📌 isinstance の判定
func pyIsInstance(value interface{}, types interface{}) bool {
	if tuple, ok := types.(*pyTuple); ok {
		for _, entry := range tuple.items {
			if pyIsInstanceOne(value, entry) {
				return true
			}
		}
		return false
	}
	return pyIsInstanceOne(value, types)
}

// 💡 1つの型に対する判定
func pyIsInstanceOne(value interface{}, typ interface{}) bool {
	name := ""
	switch t := typ.(type) {
	case *pyClass:
		name = t.name
	case *pyType:
		name = t.name
	default:
		return false
	}
	switch name {
	case "str":
		_, ok := value.(string)
		return ok
	case "bool":
		_, ok := value.(bool)
		return ok
	case "int":
		switch value.(type) {
		case int64, bool:
			return true
		}
		return false
	case "float":
		_, ok := value.(float64)
		return ok
	case "list":
		_, ok := value.(*pyList)
		return ok
	case "tuple":
		_, ok := value.(*pyTuple)
		return ok
	case "dict":
		_, ok := value.(*pyDict)
		return ok
	case "set", "frozenset":
		_, ok := value.(*pySet)
		return ok
	case "NoneType":
		return value == nil
	case "Node":
		node, ok := value.(*pyNode)
		if !ok {
			return false
		}
		_, isAST := astNodeFields[node.kind]
		return isAST
	case "SabaError":
		_, ok := value.(*pySabaError)
		return ok
	case "Exception":
		switch value.(type) {
		case *pyExc, *pySabaError:
			return true
		}
		return false
	default:
		node, ok := value.(*pyNode)
		return ok && node.kind == name
	}
}

// 📌 組み込み関数
func pyBuiltin(name string, pos []interface{}, kw *pyDict) interface{} {
	arg0 := func() interface{} { return pyPos(pos, kw, 0, "value", pyMissing) }
	switch name {
	case "len":
		return pyLen(arg0())
	case "str":
		if len(pos) == 0 {
			return ""
		}
		return pyStr(arg0())
	case "repr":
		return pyRepr(arg0())
	case "bool":
		if len(pos) == 0 {
			return false
		}
		return pyTruthy(arg0())
	case "int":
		return pyToInt(pos, kw)
	case "float":
		return pyToFloat(arg0())
	case "list":
		if len(pos) == 0 {
			return &pyList{}
		}
		return &pyList{items: pyIter(arg0())}
	case "tuple":
		if len(pos) == 0 {
			return &pyTuple{}
		}
		return &pyTuple{items: pyIter(arg0())}
	case "set", "frozenset":
		out := &pySet{}
		if len(pos) > 0 {
			for _, item := range pyIter(arg0()) {
				out.add(item)
			}
		}
		return out
	case "dict":
		out := newPyDict()
		if len(pos) > 0 {
			switch source := arg0().(type) {
			case *pyDict:
				for _, key := range source.keys {
					value, _ := source.get(key)
					out.set(key, value)
				}
			default:
				for _, pair := range pyIter(source) {
					items := pyIter(pair)
					out.set(items[0], items[1])
				}
			}
		}
		if kw != nil {
			for _, key := range kw.keys {
				value, _ := kw.get(key)
				out.set(key, value)
			}
		}
		return out
	case "sorted":
		var keyFn interface{}
		reverse := false
		if kw != nil {
			keyFn, _ = kw.get("key")
			if value, ok := kw.get("reverse"); ok {
				reverse = pyTruthy(value)
			}
		}
		return &pyList{items: pySorted(pyIter(arg0()), keyFn, reverse)}
	case "reversed":
		items := pyIter(arg0())
		out := &pyList{}
		for i := len(items) - 1; i >= 0; i-- {
			out.items = append(out.items, items[i])
		}
		return out
	case "any":
		for _, item := range pyIter(arg0()) {
			if pyTruthy(item) {
				return true
			}
		}
		return false
	case "all":
		for _, item := range pyIter(arg0()) {
			if !pyTruthy(item) {
				return false
			}
		}
		return true
	case "sum":
		total := pyPos(pos, kw, 1, "start", int64(0))
		for _, item := range pyIter(arg0()) {
			total = pyBinOp("+", total, item)
		}
		return total
	case "min", "max":
		return pyMinMax(name == "max", pos, kw)
	case "abs":
		if n, ok := pyIntValue(arg0()); ok {
			if n < 0 {
				return -n
			}
			return n
		}
		f, _ := pyNumber(arg0())
		return math.Abs(f)
	case "round":
		f, _ := pyNumber(arg0())
		if len(pos) < 2 {
			return int64(math.RoundToEven(f))
		}
		digits, _ := pyIntValue(pos[1])
		scale := math.Pow(10, float64(digits))
		return math.RoundToEven(f*scale) / scale
	case "range":
		return pyRange(pos, kw)
	case "enumerate":
		start := int64(0)
		if len(pos) > 1 {
			start, _ = pyIntValue(pos[1])
		}
		out := &pyList{}
		for i, item := range pyIter(arg0()) {
			out.items = append(out.items, &pyTuple{items: []interface{}{
				start + int64(i), item}})
		}
		return out
	case "zip":
		lists := make([][]interface{}, len(pos))
		size := -1
		for i, arg := range pos {
			lists[i] = pyIter(arg)
			if size < 0 || len(lists[i]) < size {
				size = len(lists[i])
			}
		}
		out := &pyList{}
		for i := 0; i < size; i++ {
			row := &pyTuple{}
			for _, list := range lists {
				row.items = append(row.items, list[i])
			}
			out.items = append(out.items, row)
		}
		return out
	case "next":
		items := pyIter(arg0())
		if len(items) > 0 {
			return items[0]
		}
		if len(pos) > 1 {
			return pos[1]
		}
		panic(&pyExc{typeName: "StopIteration"})
	case "isinstance":
		return pyIsInstance(arg0(), pyPos(pos, kw, 1, "types", pyMissing))
	case "getattr":
		obj := arg0()
		attr := pyStr(pyPos(pos, kw, 1, "name", pyMissing))
		if len(pos) > 2 {
			if pyHasAttr(obj, attr) {
				return pyGetAttr(obj, attr)
			}
			return pos[2]
		}
		return pyGetAttr(obj, attr)
	case "hasattr":
		return pyHasAttr(arg0(), pyStr(pyPos(pos, kw, 1, "name", pyMissing)))
	case "setattr":
		pySetAttr(arg0(), pyStr(pyPos(pos, kw, 1, "name", pyMissing)),
			pyPos(pos, kw, 2, "value", pyMissing))
		return nil
	case "type":
		if len(pos) == 1 {
			return &pyType{name: pyTypeName(arg0())}
		}
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"type() のこの形は未対応です"}})
	case "id":
		return pyID(arg0())
	case "super":
		return &pyNode{kind: "<super>", fields: map[string]interface{}{}}
	case "print":
		parts := make([]string, len(pos))
		for i, arg := range pos {
			parts[i] = pyStr(arg)
		}
		println(strings.Join(parts, " "))
		return nil
	}
	panic(&pyExc{typeName: "NameError",
		args: []interface{}{"知らない組み込みです: " + name}})
}

// 💡 int() 変換
func pyToInt(pos []interface{}, kw *pyDict) interface{} {
	if len(pos) == 0 {
		return int64(0)
	}
	value := pos[0]
	if len(pos) > 1 {
		base, _ := pyIntValue(pos[1])
		text := strings.TrimSpace(pyStr(value))
		parsed, err := strconv.ParseInt(text, int(base), 64)
		if err != nil {
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"invalid literal for int(): " +
					pyRepr(value)}})
		}
		return parsed
	}
	switch v := value.(type) {
	case bool:
		if v {
			return int64(1)
		}
		return int64(0)
	case int64:
		return v
	case float64:
		return int64(v)
	case string:
		text := strings.TrimSpace(strings.ReplaceAll(v, "_", ""))
		parsed, err := strconv.ParseInt(text, 10, 64)
		if err != nil {
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"invalid literal for int(): " +
					pyRepr(value)}})
		}
		return parsed
	}
	panic(&pyExc{typeName: "TypeError",
		args: []interface{}{"int() へ変換できません"}})
}

// 💡 float() 変換
func pyToFloat(value interface{}) interface{} {
	switch v := value.(type) {
	case bool:
		if v {
			return float64(1)
		}
		return float64(0)
	case int64:
		return float64(v)
	case float64:
		return v
	case string:
		text := strings.TrimSpace(strings.ReplaceAll(v, "_", ""))
		switch strings.ToLower(text) {
		case "inf", "+inf", "infinity", "+infinity":
			return math.Inf(1)
		case "-inf", "-infinity":
			return math.Inf(-1)
		case "nan":
			return math.NaN()
		}
		parsed, err := strconv.ParseFloat(text, 64)
		if err != nil {
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"could not convert string to float: " +
					pyRepr(value)}})
		}
		return parsed
	}
	panic(&pyExc{typeName: "TypeError",
		args: []interface{}{"float() へ変換できません"}})
}

// 💡 min / max
func pyMinMax(isMax bool, pos []interface{}, kw *pyDict) interface{} {
	var items []interface{}
	if len(pos) == 1 {
		items = pyIter(pos[0])
	} else {
		items = pos
	}
	var keyFn interface{}
	if kw != nil {
		keyFn, _ = kw.get("key")
	}
	if len(items) == 0 {
		if kw != nil {
			if def, ok := kw.get("default"); ok {
				return def
			}
		}
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"空の並びです"}})
	}
	best := items[0]
	bestKey := best
	if keyFn != nil {
		bestKey = pyCall(keyFn, []interface{}{best}, nil)
	}
	for _, item := range items[1:] {
		key := item
		if keyFn != nil {
			key = pyCall(keyFn, []interface{}{item}, nil)
		}
		cmp := pyCompare(key, bestKey)
		if (isMax && cmp > 0) || (!isMax && cmp < 0) {
			best, bestKey = item, key
		}
	}
	return best
}

// 💡 range() をリストで返す
func pyRange(pos []interface{}, kw *pyDict) interface{} {
	var start, stop, step int64 = 0, 0, 1
	switch len(pos) {
	case 1:
		stop, _ = pyIntValue(pos[0])
	case 2:
		start, _ = pyIntValue(pos[0])
		stop, _ = pyIntValue(pos[1])
	case 3:
		start, _ = pyIntValue(pos[0])
		stop, _ = pyIntValue(pos[1])
		step, _ = pyIntValue(pos[2])
	default:
		panic(&pyExc{typeName: "TypeError",
			args: []interface{}{"range() の引数が正しくありません"}})
	}
	out := &pyList{}
	if step > 0 {
		for i := start; i < stop; i += step {
			out.items = append(out.items, i)
		}
	} else if step < 0 {
		for i := start; i > stop; i += step {
			out.items = append(out.items, i)
		}
	}
	return out
}

// 💡 型名での生成（str() 等を型として呼ぶ形）
func pyBuiltinTypeCall(name string, pos []interface{}, kw *pyDict) interface{} {
	switch name {
	case "str", "int", "float", "bool", "list", "tuple", "set",
		"frozenset", "dict":
		return pyBuiltin(name, pos, kw)
	case "NoneType":
		return nil
	default:
		if class, ok := pyClasses[name]; ok {
			return pyConstruct(class, pos, kw)
		}
		if _, ok := astNodeFields[name]; ok {
			return pyConstruct(&pyClass{name: name}, pos, kw)
		}
		// 💡 例外型の生成（ValueError("...") 等）
		return &pyExc{typeName: name, args: pos}
	}
}

// 📌 モジュール属性（re・math・difflib・ast_nodes 等）
// 💡 モジュール属性は同じ値を使い回す（クラス生成のたびに作らない）
type pyModuleAttrKey struct{ module, name string }

var pyModuleAttrCache = map[pyModuleAttrKey]interface{}{}

func pyModuleAttr(module, name string) interface{} {
	key := pyModuleAttrKey{module, name}
	if value, ok := pyModuleAttrCache[key]; ok {
		return value
	}
	value := pyModuleAttrFresh(module, name)
	pyModuleAttrCache[key] = value
	return value
}

func pyModuleAttrFresh(module, name string) interface{} {
	switch module {
	case "ast_nodes":
		if name == "Node" {
			return &pyType{name: "Node"}
		}
		if _, ok := astNodeFields[name]; ok {
			return &pyClass{name: name}
		}
	case "re":
		switch name {
		case "compile":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				return pyCompileRegex(pyStr(pyPos(pos, kw, 0, "pattern",
					pyMissing)))
			}}
		case "fullmatch", "match", "search":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				regex := pyCompileRegex(pyStr(pyPos(pos, kw, 0, "pattern",
					pyMissing)))
				return pyRegexRun(regex, name,
					pyStr(pyPos(pos, kw, 1, "text", pyMissing)))
			}}
		case "split":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				regex := pyCompileRegex(pyStr(pyPos(pos, kw, 0, "pattern",
					pyMissing)))
				return pyRegexSplit(regex,
					pyStr(pyPos(pos, kw, 1, "text", pyMissing)))
			}}
		case "sub":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				regex := pyCompileRegex(pyStr(pyPos(pos, kw, 0, "pattern",
					pyMissing)))
				return pyRegexSub(regex,
					pyStr(pyPos(pos, kw, 1, "repl", pyMissing)),
					pyStr(pyPos(pos, kw, 2, "text", pyMissing)))
			}}
		}
	case "math":
		switch name {
		case "ceil":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				f, _ := pyNumber(pyPos(pos, kw, 0, "value", pyMissing))
				return int64(math.Ceil(f))
			}}
		case "floor":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				f, _ := pyNumber(pyPos(pos, kw, 0, "value", pyMissing))
				return int64(math.Floor(f))
			}}
		case "isfinite":
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				f, _ := pyNumber(pyPos(pos, kw, 0, "value", pyMissing))
				return !math.IsInf(f, 0) && !math.IsNaN(f)
			}}
		}
	case "difflib":
		if name == "SequenceMatcher" {
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				// 💡 SequenceMatcher(None, a, b).ratio() だけ使う
				left := pyStr(pyPos(pos, kw, 1, "a", pyMissing))
				right := pyStr(pyPos(pos, kw, 2, "b", pyMissing))
				node := &pyNode{kind: "<SequenceMatcher>",
					fields: map[string]interface{}{
						"left": left, "right": right}}
				return node
			}}
		}
	case "shlex":
		if name == "split" {
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				return pyShlexSplit(pyStr(pyPos(pos, kw, 0, "text",
					pyMissing)))
			}}
		}
	case "datetime":
		if name == "datetime" {
			return &pyType{name: "datetime"}
		}
	case "zoneinfo":
		if name == "available_timezones" {
			return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
				return pyAvailableTimezones()
			}}
		}
	}
	panic(&pyExc{typeName: "AttributeError", args: []interface{}{
		module + " に " + name + " はありません"}})
}

// 📌 正規表現（Pythonの re を RE2 で賄う）
func pyCompileRegex(pattern string) *pyRegex {
	// 💡 Pythonの (?P<name>...) は RE2 でも読める。先読みは
	// 💡 コンパイラ側のパターンでは使われていない
	compiled, err := regexp.Compile(pattern)
	if err != nil {
		panic(&pyExc{typeName: "error",
			args: []interface{}{"正規表現が正しくありません: " + pattern}})
	}
	return &pyRegex{re: compiled, pattern: pattern}
}

// 💡 match / fullmatch / search の実行
func pyRegexRun(regex *pyRegex, mode, text string) interface{} {
	loc := regex.re.FindStringSubmatchIndex(text)
	if loc == nil {
		return nil
	}
	if mode == "match" && loc[0] != 0 {
		return nil
	}
	if mode == "fullmatch" && (loc[0] != 0 || loc[1] != len(text)) {
		return nil
	}
	groups := make([]string, len(loc)/2)
	for i := range groups {
		if loc[2*i] < 0 {
			groups[i] = ""
		} else {
			groups[i] = text[loc[2*i]:loc[2*i+1]]
		}
	}
	return &pyMatch{text: text, groups: groups, found: true}
}

// 💡 正規表現で分割する（捕捉グループも残す）
func pyRegexSplit(regex *pyRegex, text string) interface{} {
	out := &pyList{}
	last := 0
	for _, loc := range regex.re.FindAllStringSubmatchIndex(text, -1) {
		out.items = append(out.items, text[last:loc[0]])
		for i := 1; i < len(loc)/2; i++ {
			if loc[2*i] < 0 {
				out.items = append(out.items, nil)
			} else {
				out.items = append(out.items, text[loc[2*i]:loc[2*i+1]])
			}
		}
		last = loc[1]
	}
	out.items = append(out.items, text[last:])
	return out
}

// 💡 正規表現で置き換える（\1 形式の後方参照に対応）
func pyRegexSub(regex *pyRegex, repl, text string) interface{} {
	template := regexp.MustCompile(`\\(\d)`).ReplaceAllString(repl, "$$$1")
	return regex.re.ReplaceAllString(text, template)
}

// 💡 コンパイル済み正規表現のメソッド
func pyRegexMethod(regex *pyRegex, name string) interface{} {
	switch name {
	case "match", "fullmatch", "search":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pyRegexRun(regex, name,
				pyStr(pyPos(pos, kw, 0, "text", pyMissing)))
		}}
	case "split":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pyRegexSplit(regex,
				pyStr(pyPos(pos, kw, 0, "text", pyMissing)))
		}}
	case "sub":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pyRegexSub(regex,
				pyStr(pyPos(pos, kw, 0, "repl", pyMissing)),
				pyStr(pyPos(pos, kw, 1, "text", pyMissing)))
		}}
	case "findall":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			text := pyStr(pyPos(pos, kw, 0, "text", pyMissing))
			out := &pyList{}
			for _, match := range regex.re.FindAllStringSubmatch(
				text, -1) {
				if len(match) == 1 {
					out.items = append(out.items, match[0])
				} else if len(match) == 2 {
					out.items = append(out.items, match[1])
				} else {
					row := &pyTuple{}
					for _, group := range match[1:] {
						row.items = append(row.items, group)
					}
					out.items = append(out.items, row)
				}
			}
			return out
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"正規表現に " + name + " はありません"}})
}

// 💡 マッチ結果のメソッド
func pyMatchMethod(match *pyMatch, name string) interface{} {
	switch name {
	case "group":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			index := int64(0)
			if len(pos) > 0 {
				index, _ = pyIntValue(pos[0])
			}
			if index < 0 || int(index) >= len(match.groups) {
				panic(&pyExc{typeName: "IndexError",
					args: []interface{}{"no such group"}})
			}
			return match.groups[index]
		}}
	case "groups":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			out := &pyTuple{}
			for _, group := range match.groups[1:] {
				out.items = append(out.items, group)
			}
			return out
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"マッチ結果に " + name + " はありません"}})
}

// 📌 文字列メソッド
func pyStringMethod(text, name string) interface{} {
	strArg := func(pos []interface{}, kw *pyDict, index int) string {
		return pyStr(pyPos(pos, kw, index, "value", pyMissing))
	}
	switch name {
	case "strip", "lstrip", "rstrip":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			chars := ""
			if len(pos) > 0 && pos[0] != nil {
				chars = pyStr(pos[0])
			}
			trim := func(r rune) bool {
				if chars == "" {
					return unicode.IsSpace(r)
				}
				return strings.ContainsRune(chars, r)
			}
			switch name {
			case "strip":
				return strings.TrimFunc(text, trim)
			case "lstrip":
				return strings.TrimLeftFunc(text, trim)
			default:
				return strings.TrimRightFunc(text, trim)
			}
		}}
	case "lower":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return strings.ToLower(text)
		}}
	case "upper":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return strings.ToUpper(text)
		}}
	case "title":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return strings.Title(strings.ToLower(text)) //nolint:staticcheck
		}}
	case "capitalize":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			runes := []rune(strings.ToLower(text))
			if len(runes) > 0 {
				runes[0] = unicode.ToUpper(runes[0])
			}
			return string(runes)
		}}
	case "startswith", "endswith":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			for _, prefix := range pyIterOrSingle(pos[0]) {
				candidate := pyStr(prefix)
				if name == "startswith" &&
					strings.HasPrefix(text, candidate) {
					return true
				}
				if name == "endswith" &&
					strings.HasSuffix(text, candidate) {
					return true
				}
			}
			return false
		}}
	case "replace":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			count := -1
			if len(pos) > 2 {
				n, _ := pyIntValue(pos[2])
				count = int(n)
			}
			return strings.Replace(text, strArg(pos, kw, 0),
				strArg(pos, kw, 1), count)
		}}
	case "split", "rsplit":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pyStringSplit(text, name, pos, kw)
		}}
	case "join":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			parts := []string{}
			for _, item := range pyIter(pos[0]) {
				parts = append(parts, pyStr(item))
			}
			return strings.Join(parts, text)
		}}
	case "isdigit", "isalpha", "isalnum", "isspace", "isupper",
		"islower":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			if text == "" {
				return false
			}
			for _, r := range text {
				ok := false
				switch name {
				case "isdigit":
					ok = unicode.IsDigit(r)
				case "isalpha":
					ok = unicode.IsLetter(r)
				case "isalnum":
					ok = unicode.IsLetter(r) || unicode.IsDigit(r)
				case "isspace":
					ok = unicode.IsSpace(r)
				case "isupper":
					ok = !unicode.IsLetter(r) || unicode.IsUpper(r)
				case "islower":
					ok = !unicode.IsLetter(r) || unicode.IsLower(r)
				}
				if !ok {
					return false
				}
			}
			return true
		}}
	case "removeprefix":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return strings.TrimPrefix(text, strArg(pos, kw, 0))
		}}
	case "removesuffix":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return strings.TrimSuffix(text, strArg(pos, kw, 0))
		}}
	case "count":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return int64(strings.Count(text, strArg(pos, kw, 0)))
		}}
	case "find", "index":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			at := strings.Index(text, strArg(pos, kw, 0))
			if at < 0 {
				if name == "index" {
					panic(&pyExc{typeName: "ValueError",
						args: []interface{}{"substring not found"}})
				}
				return int64(-1)
			}
			return int64(utf8.RuneCountInString(text[:at]))
		}}
	case "rfind", "rindex":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			at := strings.LastIndex(text, strArg(pos, kw, 0))
			if at < 0 {
				if name == "rindex" {
					panic(&pyExc{typeName: "ValueError",
						args: []interface{}{"substring not found"}})
				}
				return int64(-1)
			}
			return int64(utf8.RuneCountInString(text[:at]))
		}}
	case "partition", "rpartition":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			sep := strArg(pos, kw, 0)
			at := strings.Index(text, sep)
			if name == "rpartition" {
				at = strings.LastIndex(text, sep)
			}
			if at < 0 {
				if name == "partition" {
					return &pyTuple{items: []interface{}{text, "", ""}}
				}
				return &pyTuple{items: []interface{}{"", "", text}}
			}
			return &pyTuple{items: []interface{}{
				text[:at], sep, text[at+len(sep):]}}
		}}
	case "zfill":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			width, _ := pyIntValue(pos[0])
			for int64(utf8.RuneCountInString(text)) < width {
				text = "0" + text
			}
			return text
		}}
	case "format":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return pyStringFormat(text, pos, kw)
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"文字列に " + name + " はありません"}})
}

// 💡 タプルか単一値かを並びに開く
func pyIterOrSingle(value interface{}) []interface{} {
	if tuple, ok := value.(*pyTuple); ok {
		return tuple.items
	}
	return []interface{}{value}
}

// 💡 文字列の分割（区切りなしは空白区切り）
func pyStringSplit(text, name string, pos []interface{}, kw *pyDict) interface{} {
	maxSplit := -1
	if len(pos) > 1 && pos[1] != nil {
		n, _ := pyIntValue(pos[1])
		maxSplit = int(n)
	}
	var parts []string
	if len(pos) == 0 || pos[0] == nil {
		fields := strings.Fields(text)
		if maxSplit < 0 || len(fields) <= maxSplit {
			parts = fields
		} else if name == "split" {
			rest := strings.TrimLeftFunc(text, unicode.IsSpace)
			for i := 0; i < maxSplit; i++ {
				at := strings.IndexFunc(rest, unicode.IsSpace)
				parts = append(parts, rest[:at])
				rest = strings.TrimLeftFunc(rest[at:], unicode.IsSpace)
			}
			parts = append(parts, rest)
		} else {
			parts = append(append([]string{}, fields[:len(fields)-maxSplit]...),
				strings.Join(fields[len(fields)-maxSplit:], " "))
		}
	} else {
		sep := pyStr(pos[0])
		if sep == "" {
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"empty separator"}})
		}
		if maxSplit < 0 {
			parts = strings.Split(text, sep)
		} else if name == "split" {
			parts = strings.SplitN(text, sep, maxSplit+1)
		} else {
			all := strings.Split(text, sep)
			if len(all) <= maxSplit+1 {
				parts = all
			} else {
				parts = append([]string{
					strings.Join(all[:len(all)-maxSplit], sep)},
					all[len(all)-maxSplit:]...)
			}
		}
	}
	out := &pyList{}
	for _, part := range parts {
		out.items = append(out.items, part)
	}
	return out
}

// 💡 文字列の format（{} と {0} と {name} 程度）
func pyStringFormat(format string, pos []interface{}, kw *pyDict) string {
	var out strings.Builder
	autoIndex := 0
	for i := 0; i < len(format); i++ {
		if format[i] == '{' && i+1 < len(format) && format[i+1] == '{' {
			out.WriteByte('{')
			i++
			continue
		}
		if format[i] == '}' && i+1 < len(format) && format[i+1] == '}' {
			out.WriteByte('}')
			i++
			continue
		}
		if format[i] != '{' {
			out.WriteByte(format[i])
			continue
		}
		end := strings.IndexByte(format[i:], '}')
		if end < 0 {
			out.WriteByte(format[i])
			continue
		}
		field := format[i+1 : i+end]
		i += end
		if field == "" {
			out.WriteString(pyStr(pos[autoIndex]))
			autoIndex++
		} else if index, err := strconv.Atoi(field); err == nil {
			out.WriteString(pyStr(pos[index]))
		} else if kw != nil {
			value, _ := kw.get(field)
			out.WriteString(pyStr(value))
		}
	}
	return out.String()
}

// 📌 リストのメソッド
func pyListMethod(list *pyList, name string) interface{} {
	switch name {
	case "append":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			list.items = append(list.items, pos[0])
			return nil
		}}
	case "extend":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			list.items = append(list.items, pyIter(pos[0])...)
			return nil
		}}
	case "insert":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			at, _ := pyIntValue(pos[0])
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
			list.items[at] = pos[1]
			return nil
		}}
	case "pop":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			if len(list.items) == 0 {
				panic(&pyExc{typeName: "IndexError",
					args: []interface{}{"pop from empty list"}})
			}
			at := len(list.items) - 1
			if len(pos) > 0 {
				at = pyIndexInt(pos[0], len(list.items))
			}
			value := list.items[at]
			list.items = append(list.items[:at], list.items[at+1:]...)
			return value
		}}
	case "remove":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			for i, item := range list.items {
				if pyEq(item, pos[0]) {
					list.items = append(list.items[:i],
						list.items[i+1:]...)
					return nil
				}
			}
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"list.remove(x): x not in list"}})
		}}
	case "clear":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			list.items = nil
			return nil
		}}
	case "sort":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			var keyFn interface{}
			reverse := false
			if kw != nil {
				keyFn, _ = kw.get("key")
				if value, ok := kw.get("reverse"); ok {
					reverse = pyTruthy(value)
				}
			}
			list.items = pySorted(list.items, keyFn, reverse)
			return nil
		}}
	case "reverse":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			for i, j := 0, len(list.items)-1; i < j; i, j = i+1, j-1 {
				list.items[i], list.items[j] = list.items[j], list.items[i]
			}
			return nil
		}}
	case "count":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			count := int64(0)
			for _, item := range list.items {
				if pyEq(item, pos[0]) {
					count++
				}
			}
			return count
		}}
	case "index":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			for i, item := range list.items {
				if pyEq(item, pos[0]) {
					return int64(i)
				}
			}
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"value is not in list"}})
		}}
	case "copy":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return &pyList{items: append([]interface{}{}, list.items...)}
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"リストに " + name + " はありません"}})
}

// 💡 タプルのメソッド
func pyTupleMethod(tuple *pyTuple, name string) interface{} {
	switch name {
	case "count":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			count := int64(0)
			for _, item := range tuple.items {
				if pyEq(item, pos[0]) {
					count++
				}
			}
			return count
		}}
	case "index":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			for i, item := range tuple.items {
				if pyEq(item, pos[0]) {
					return int64(i)
				}
			}
			panic(&pyExc{typeName: "ValueError",
				args: []interface{}{"tuple.index(x): x not in tuple"}})
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"タプルに " + name + " はありません"}})
}

// 📌 辞書のメソッド
func pyDictMethod(dict *pyDict, name string) interface{} {
	switch name {
	case "get":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			value, ok := dict.get(pos[0])
			if !ok {
				if len(pos) > 1 {
					return pos[1]
				}
				return nil
			}
			return value
		}}
	case "keys":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			return &pyList{items: append([]interface{}{}, dict.keys...)}
		}}
	case "values":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			out := &pyList{}
			for _, key := range dict.keys {
				value, _ := dict.get(key)
				out.items = append(out.items, value)
			}
			return out
		}}
	case "items":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			out := &pyList{}
			for _, key := range dict.keys {
				value, _ := dict.get(key)
				out.items = append(out.items,
					&pyTuple{items: []interface{}{key, value}})
			}
			return out
		}}
	case "setdefault":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			if value, ok := dict.get(pos[0]); ok {
				return value
			}
			var def interface{}
			if len(pos) > 1 {
				def = pos[1]
			}
			dict.set(pos[0], def)
			return def
		}}
	case "update":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			if len(pos) > 0 {
				switch source := pos[0].(type) {
				case *pyDict:
					for _, key := range source.keys {
						value, _ := source.get(key)
						dict.set(key, value)
					}
				default:
					for _, pair := range pyIter(source) {
						items := pyIter(pair)
						dict.set(items[0], items[1])
					}
				}
			}
			if kw != nil {
				for _, key := range kw.keys {
					value, _ := kw.get(key)
					dict.set(key, value)
				}
			}
			return nil
		}}
	case "pop":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			value, ok := dict.get(pos[0])
			if !ok {
				if len(pos) > 1 {
					return pos[1]
				}
				panic(&pyExc{typeName: "KeyError",
					args: []interface{}{pos[0]}})
			}
			dict.del(pos[0])
			return value
		}}
	case "clear":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			dict.keys = nil
			dict.values = nil
			dict.index = nil
			return nil
		}}
	case "copy":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			out := newPyDict()
			for _, key := range dict.keys {
				value, _ := dict.get(key)
				out.set(key, value)
			}
			return out
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"辞書に " + name + " はありません"}})
}

// 📌 集合のメソッド
func pySetMethod(set *pySet, name string) interface{} {
	switch name {
	case "add":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			set.add(pos[0])
			return nil
		}}
	case "update":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			for _, arg := range pos {
				for _, item := range pyIter(arg) {
					set.add(item)
				}
			}
			return nil
		}}
	case "discard", "remove":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			if !set.has(pos[0]) {
				if name == "remove" {
					panic(&pyExc{typeName: "KeyError",
						args: []interface{}{pos[0]}})
				}
				return nil
			}
			delete(set.seen, pyKeyOf(pos[0]))
			for i, item := range set.items {
				if pyEq(item, pos[0]) {
					set.items = append(set.items[:i], set.items[i+1:]...)
					break
				}
			}
			return nil
		}}
	case "clear":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			set.items = nil
			set.seen = map[interface{}]bool{}
			return nil
		}}
	case "union", "intersection", "difference":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			other := &pySet{}
			for _, item := range pyIter(pos[0]) {
				other.add(item)
			}
			out := &pySet{}
			switch name {
			case "union":
				for _, item := range set.items {
					out.add(item)
				}
				for _, item := range other.items {
					out.add(item)
				}
			case "intersection":
				for _, item := range set.items {
					if other.has(item) {
						out.add(item)
					}
				}
			case "difference":
				for _, item := range set.items {
					if !other.has(item) {
						out.add(item)
					}
				}
			}
			return out
		}}
	case "issubset", "issuperset", "isdisjoint":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			other := &pySet{}
			for _, item := range pyIter(pos[0]) {
				other.add(item)
			}
			switch name {
			case "issubset":
				for _, item := range set.items {
					if !other.has(item) {
						return false
					}
				}
				return true
			case "issuperset":
				for _, item := range other.items {
					if !set.has(item) {
						return false
					}
				}
				return true
			default:
				for _, item := range set.items {
					if other.has(item) {
						return false
					}
				}
				return true
			}
		}}
	case "copy":
		return &pyFunc{name: name, fn: func(self interface{}, pos []interface{}, kw *pyDict) interface{} {
			out := &pySet{}
			for _, item := range set.items {
				out.add(item)
			}
			return out
		}}
	}
	panic(&pyExc{typeName: "AttributeError",
		args: []interface{}{"集合に " + name + " はありません"}})
}

// 📌 difflib.SequenceMatcher.ratio 相当（打ち間違い候補用）
// 💡 Python版と同じ最長一致ブロックの再帰で一致数を数える
func pySequenceRatio(left, right string) float64 {
	a := []rune(left)
	b := []rune(right)
	if len(a)+len(b) == 0 {
		return 1.0
	}
	matches := pyMatchingBlocks(a, b)
	return 2.0 * float64(matches) / float64(len(a)+len(b))
}

// 💡 最長一致ブロックを再帰的に集めた一致文字数
func pyMatchingBlocks(a, b []rune) int {
	// 💡 b の位置表（出現位置の並び）
	positions := map[rune][]int{}
	for i, r := range b {
		positions[r] = append(positions[r], i)
	}
	var count func(alo, ahi, blo, bhi int) int
	count = func(alo, ahi, blo, bhi int) int {
		bestI, bestJ, bestSize := alo, blo, 0
		lengths := map[int]int{}
		for i := alo; i < ahi; i++ {
			next := map[int]int{}
			for _, j := range positions[a[i]] {
				if j < blo {
					continue
				}
				if j >= bhi {
					break
				}
				size := lengths[j-1] + 1
				next[j] = size
				if size > bestSize {
					bestI, bestJ, bestSize = i-size+1, j-size+1, size
				}
			}
			lengths = next
		}
		if bestSize == 0 {
			return 0
		}
		return count(alo, bestI, blo, bestJ) + bestSize +
			count(bestI+bestSize, ahi, bestJ+bestSize, bhi)
	}
	return count(0, len(a), 0, len(b))
}

// 📌 shlex.split 相当（プレフィックスコマンドの引数分割）
func pyShlexSplit(text string) interface{} {
	out := &pyList{}
	var current strings.Builder
	hasCurrent := false
	var quote rune
	escaped := false
	for _, r := range text {
		if escaped {
			current.WriteRune(r)
			hasCurrent = true
			escaped = false
			continue
		}
		if quote != 0 {
			if r == quote {
				quote = 0
				continue
			}
			if r == '\\' && quote == '"' {
				escaped = true
				continue
			}
			current.WriteRune(r)
			hasCurrent = true
			continue
		}
		switch {
		case r == '\\':
			escaped = true
			hasCurrent = true
		case r == '\'' || r == '"':
			quote = r
			hasCurrent = true
		case unicode.IsSpace(r):
			if hasCurrent {
				out.items = append(out.items, current.String())
				current.Reset()
				hasCurrent = false
			}
		default:
			current.WriteRune(r)
			hasCurrent = true
		}
	}
	if quote != 0 || escaped {
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"No closing quotation"}})
	}
	if hasCurrent {
		out.items = append(out.items, current.String())
	}
	return out
}

// 📌 datetime.fromisoformat 相当（checkerの日時検査用）
var pyISODateTime = regexp.MustCompile(
	`^(\d{4})-(\d{2})-(\d{2})` +
		`(?:[T ](\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,6}))?)?` +
		`([+-]\d{2}:\d{2}(?::\d{2})?|[+-]\d{4}|[+-]\d{2})?)?$`)

// 💡 ISO 8601 日時を検査し、tzinfo の有無を持つ値を返す
func pyFromISOFormat(text string) interface{} {
	match := pyISODateTime.FindStringSubmatch(strings.TrimSpace(text))
	if match == nil {
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"Invalid isoformat string: " +
				pyRepr(text)}})
	}
	year, _ := strconv.Atoi(match[1])
	month, _ := strconv.Atoi(match[2])
	day, _ := strconv.Atoi(match[3])
	hour, _ := strconv.Atoi(match[4])
	minute, _ := strconv.Atoi(match[5])
	second, _ := strconv.Atoi(match[6])
	probe := time.Date(year, time.Month(month), day, hour, minute,
		second, 0, time.UTC)
	if probe.Year() != year || int(probe.Month()) != month ||
		probe.Day() != day || probe.Hour() != hour ||
		probe.Minute() != minute || probe.Second() != second {
		panic(&pyExc{typeName: "ValueError",
			args: []interface{}{"Invalid isoformat string: " +
				pyRepr(text)}})
	}
	var tzinfo interface{}
	if match[8] != "" {
		tzinfo = match[8]
	}
	return &pyNode{kind: "datetime",
		fields: map[string]interface{}{"tzinfo": tzinfo}}
}

// 📌 checkerが借りる検査関数（http_client・media・logbook・scheduling）

// 💡 ホスト名の形（http_client._HOST_NAME と同じ条件）
func pyValidHostName(host string) bool {
	if len(host) < 1 || len(host) > 253 {
		return false
	}
	labels := strings.Split(host, ".")
	if len(labels) < 2 {
		return false
	}
	labelPattern := regexp.MustCompile(
		`^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$`)
	for _, label := range labels {
		if !labelPattern.MatchString(label) {
			return false
		}
	}
	return true
}

// 💡 allow に書けるホスト指定かどうか
func pyValidAllowHost(pattern string) bool {
	text := strings.ToLower(strings.TrimSpace(pattern))
	text = strings.TrimPrefix(text, "*.")
	return pyValidHostName(text)
}

// 💡 ホストが許可一覧に合うかどうか
func pyHostAllowed(host string, patterns []interface{}) bool {
	lowered := strings.TrimSuffix(
		strings.ToLower(strings.TrimSpace(host)), ".")
	for _, entryValue := range patterns {
		entry := strings.ToLower(strings.TrimSpace(pyStr(entryValue)))
		if strings.HasPrefix(entry, "*.") {
			suffix := entry[1:]
			if strings.HasSuffix(lowered, suffix) &&
				lowered != entry[2:] {
				return true
			}
		} else if lowered == entry {
			return true
		}
	}
	return false
}

// 💡 allow_local の1件を (ホスト, ポート) にする。不正なら nil
func pyParseAllowLocal(entry string) interface{} {
	text := strings.ToLower(strings.TrimSpace(entry))
	if text == "" || strings.ContainsAny(text, "*/@") {
		return nil
	}
	var host, portText string
	if strings.HasPrefix(text, "[") {
		closing := strings.Index(text, "]")
		if closing < 0 || closing+1 >= len(text) ||
			text[closing+1] != ':' {
			return nil
		}
		host = text[1:closing]
		portText = text[closing+2:]
	} else {
		at := strings.LastIndex(text, ":")
		if at < 0 {
			return nil
		}
		host, portText = text[:at], text[at+1:]
	}
	if portText == "" {
		return nil
	}
	for _, r := range portText {
		if !unicode.IsDigit(r) {
			return nil
		}
	}
	port, err := strconv.Atoi(portText)
	if err != nil || port < 1 || port > 65535 {
		return nil
	}
	host = strings.TrimSuffix(host, ".")
	if host == "localhost" {
		return &pyTuple{items: []interface{}{host, int64(port)}}
	}
	ip := net.ParseIP(host)
	if ip == nil || !ip.IsLoopback() {
		return nil
	}
	return &pyTuple{items: []interface{}{ip.String(), int64(port)}}
}

// 💡 localhost かループバックIPかどうか
func pyIsLocalHost(host string) bool {
	if host == "localhost" {
		return true
	}
	ip := net.ParseIP(host)
	return ip != nil && ip.IsLoopback()
}

// 💡 ホスト:ポートが allow_local に完全一致するかどうか
func pyLocalAllowed(host string, port int, entries []interface{}) bool {
	lowered := strings.TrimSuffix(
		strings.ToLower(strings.TrimSpace(host)), ".")
	if ip := net.ParseIP(lowered); ip != nil {
		lowered = ip.String()
	}
	for _, entry := range entries {
		parsed := pyParseAllowLocal(pyStr(entry))
		if tuple, ok := parsed.(*pyTuple); ok &&
			tuple.items[0] == lowered &&
			tuple.items[1] == int64(port) {
			return true
		}
	}
	return false
}

// 💡 URLの形と送信先を検査する（http_client.validate_url と同じ文面）
func pyValidateURL(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	rawURL := pyPos(pos, kw, 0, "url", pyMissing)
	allowHosts := pyIter(pyPos(pos, kw, 1, "allow_hosts", pyMissing))
	allowHTTP := pyTruthy(pyPos(pos, kw, 2, "allow_http", false))
	line := pyPos(pos, kw, 3, "line", nil)
	filename := pyPos(pos, kw, 4, "filename", nil)
	var allowLocal []interface{}
	if value := pyKw(kw, "allow_local", nil); value != nil {
		allowLocal = pyIter(value)
	}
	fail := func(message string) {
		panic(&pySabaError{message: message, line: line,
			filename: filename})
	}
	text, isText := rawURL.(string)
	if !isText || strings.TrimSpace(text) == "" ||
		utf8.RuneCountInString(text) > 2048 {
		fail("http のURLは2048文字以内の文字列にしてください。")
	}
	for _, r := range text {
		if r < 0x20 {
			fail("http のURLに制御文字は使えません。")
		}
	}
	parts, err := url.Parse(strings.TrimSpace(text))
	if err != nil {
		fail("http のURLは https:// で始めてください。")
	}
	scheme := strings.ToLower(parts.Scheme)
	if scheme != "https" && scheme != "http" {
		fail("http のURLは https:// で始めてください。")
	}
	if parts.User != nil {
		fail("http のURLに認証情報を埋め込めません。")
	}
	host := strings.TrimSuffix(strings.ToLower(parts.Hostname()), ".")
	if host == "" {
		fail("http のURLにホストがありません。")
	}
	portText := parts.Port()
	port := -1
	if portText != "" {
		parsed, convErr := strconv.Atoi(portText)
		if convErr != nil || parsed < 0 || parsed > 65535 {
			fail("http のURLのポートが正しくありません。")
		}
		port = parsed
	}
	expectedPort := 443
	if scheme == "http" {
		expectedPort = 80
	}
	effectivePort := port
	if effectivePort < 0 {
		effectivePort = expectedPort
	}
	if pyIsLocalHost(host) {
		if pyLocalAllowed(host, effectivePort, allowLocal) {
			return &pyNode{kind: "ParseResult",
				fields: map[string]interface{}{}}
		}
		fail("http の送信先にローカルなホストは使えません。" +
			"同一マシンのサービスへつなぐ場合は、bot 宣言の " +
			"http に allow_local \"127.0.0.1:11434\" のように" +
			"ホスト:ポートを明示してください" +
			"（許可したポート以外へは送れません）。")
	}
	if scheme == "http" && !allowHTTP {
		fail("http:// は既定で使えません。bot 宣言の http に " +
			"allow_http を書いた場合だけ使えます。")
	}
	for _, suffix := range []string{".local", ".internal", ".home",
		".lan"} {
		if strings.HasSuffix(host, suffix) {
			fail("http の送信先にローカルなホストは使えません。")
		}
	}
	if net.ParseIP(host) != nil {
		fail("http の送信先はIPアドレスではなく、許可した" +
			"ホスト名で書いてください。同一マシンへは " +
			"allow_local でループバックを指定してください。")
	}
	if !pyValidHostName(host) {
		fail("http のホスト名が正しくありません。")
	}
	if len(allowHosts) == 0 {
		fail("外部HTTPを使うには、bot 宣言に http { allow " +
			"\"api.example.com\" } のように許可先が必要です。")
	}
	if !pyHostAllowed(host, allowHosts) {
		fail("http の送信先 " + host + " は許可されていません。" +
			"bot 宣言の http allow へ追加してください。")
	}
	if port >= 0 && port != expectedPort {
		fail("http のポートは " + strconv.Itoa(expectedPort) +
			" だけ使えます。")
	}
	return &pyNode{kind: "ParseResult", fields: map[string]interface{}{}}
}

// 💡 送信できる拡張子（media.SEND_EXTENSIONS）
var pySendExtensions = func() *pySet {
	set := &pySet{}
	for _, ext := range []string{
		".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp",
		".mp4", ".webm", ".mov", ".m4v",
		".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac",
		".pdf", ".txt", ".md", ".csv", ".json", ".zip", ".log",
	} {
		set.add(ext)
	}
	return set
}()

// 💡 実行形式の拡張子（paths.BLOCKED_EXTENSIONS）
var pyBlockedExtensions = map[string]bool{
	".exe": true, ".dll": true, ".bat": true, ".cmd": true,
	".sh": true, ".ps1": true, ".msi": true, ".com": true,
	".scr": true, ".jar": true, ".app": true, ".dmg": true,
	".vbs": true, ".js": true, ".html": true, ".htm": true,
}

// 💡 ファイル名から拡張子を取り出す
func pyExtensionOf(filename string) string {
	name := strings.ReplaceAll(filename, "\\", "/")
	if at := strings.LastIndex(name, "/"); at >= 0 {
		name = name[at+1:]
	}
	// 🔐 Windowsの代替データストリームと末尾ドット・空白を
	// 🔐 実ファイル名側へ丸めて判定する（paths.pyと同じ）
	if at := strings.Index(name, ":"); at >= 0 {
		name = name[:at]
	}
	name = strings.TrimRight(name, ". ")
	at := strings.LastIndex(name, ".")
	if at < 0 {
		return ""
	}
	return "." + strings.ToLower(name[at+1:])
}

// 💡 Botフォルダ内の相対パスだけを受け付ける（paths.py と同じ文面）
func pyValidateRelativePath(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	text := pyStr(pyPos(pos, kw, 0, "text", pyMissing))
	what := pyStr(pyPos(pos, kw, 1, "what", pyMissing))
	extensions := pyPos(pos, kw, 2, "extensions", nil)
	line := pyPos(pos, kw, 3, "line", nil)
	cleaned := strings.ReplaceAll(strings.TrimSpace(text), "\\", "/")
	if strings.Contains(cleaned, "://") ||
		strings.HasPrefix(cleaned, "http:") ||
		strings.HasPrefix(cleaned, "https:") {
		panic(&pySabaError{message: what + " ではURLを使えません。" +
			"Botフォルダへ置いたファイルの相対パスを指定してください。",
			line: line})
	}
	parts := []string{}
	for _, part := range strings.Split(cleaned, "/") {
		if part != "" && part != "." {
			parts = append(parts, part)
		}
	}
	hasParent := false
	hasTrailing := false
	for _, part := range parts {
		if part == ".." {
			hasParent = true
		}
		if strings.HasSuffix(part, ".") ||
			strings.HasSuffix(part, " ") {
			hasTrailing = true
		}
	}
	if len(parts) == 0 || strings.HasPrefix(cleaned, "/") ||
		strings.HasPrefix(cleaned, "~") || hasParent ||
		strings.Contains(cleaned, ":") || hasTrailing {
		panic(&pySabaError{message: what +
			" のパスはBotフォルダ内の相対パスにしてください" +
			"（例: assets/cat.png）。", line: line})
	}
	normalized := strings.Join(parts, "/")
	suffix := pyExtensionOf(normalized)
	if pyBlockedExtensions[suffix] {
		panic(&pySabaError{message: what + " では実行形式のファイル（" +
			suffix + "）を扱えません。", line: line})
	}
	if extensions != nil {
		allowed := pyIter(extensions)
		found := false
		names := []string{}
		for _, entry := range allowed {
			names = append(names, pyStr(entry))
			if pyStr(entry) == suffix {
				found = true
			}
		}
		if !found {
			sortStrings(names)
			panic(&pySabaError{message: what + " に使えるのは " +
				strings.Join(names, "、") + " ファイルです。",
				line: line})
		}
	}
	return normalized
}

// 💡 文字列の並べ替え
func sortStrings(values []string) {
	for i := 1; i < len(values); i++ {
		for j := i; j > 0 && values[j] < values[j-1]; j-- {
			values[j], values[j-1] = values[j-1], values[j]
		}
	}
}

// 💡 ログ形式の一覧（logbook.LOG_FORMATS）
var pyLogFormats = &pyTuple{items: []interface{}{"text", "json"}}

// 💡 レベル名をそろえる（logbook.normalize_level）
func pyNormalizeLevel(name string) interface{} {
	lowered := strings.ToLower(strings.TrimSpace(name))
	if lowered == "warning" {
		return "warn"
	}
	switch lowered {
	case "debug", "info", "warn", "error":
		return lowered
	}
	return nil
}

// 💡 タイムゾーン名を読み込む。使えない名前は nil
func pyLoadTimezone(name string) interface{} {
	if name == "" || name == "Local" {
		return nil
	}
	if _, err := time.LoadLocation(name); err != nil {
		return nil
	}
	return &pyNode{kind: "ZoneInfo",
		fields: map[string]interface{}{"key": name}}
}

// 💡 HH:MM 形式を時刻へ変換する。形が違う場合は nil
func pyParseDailyTime(text string) interface{} {
	parts := strings.Split(text, ":")
	if len(parts) != 2 || len(parts[0]) != 2 || len(parts[1]) != 2 {
		return nil
	}
	hour, err1 := strconv.Atoi(parts[0])
	minute, err2 := strconv.Atoi(parts[1])
	if err1 != nil || err2 != nil || hour < 0 || hour > 23 ||
		minute < 0 || minute > 59 {
		return nil
	}
	return &pyNode{kind: "time", fields: map[string]interface{}{
		"hour": int64(hour), "minute": int64(minute)}}
}

// 💡 store へ入れる値の型と大きさを検査する（store.py と同じ上限・文面）
func pyValidateStoreValue(self interface{}, pos []interface{}, kw *pyDict) interface{} {
	fieldDecl := pyPos(pos, kw, 0, "field_decl", pyMissing).(*pyNode)
	value := pyPos(pos, kw, 1, "value", pyMissing)
	line := pyPos(pos, kw, 2, "line", nil)
	filename := pyPos(pos, kw, 3, "filename", nil)
	typeName := pyStr(fieldDecl.fields["type_name"])
	fieldName := pyStr(fieldDecl.fields["name"])
	ok := false
	switch typeName {
	case "string":
		_, ok = value.(string)
	case "number":
		switch value.(type) {
		case int64, float64:
			ok = true
		}
	case "boolean":
		_, ok = value.(bool)
	case "dict":
		_, ok = value.(*pyDict)
	}
	if !ok {
		names := map[string]string{"string": "文字列", "number": "数値",
			"boolean": "真偽値", "dict": "辞書"}
		label, exists := names[typeName]
		if !exists {
			label = typeName
		}
		panic(&pySabaError{message: "store の項目 " + fieldName + " は" +
			label + "にしてください。", line: line, filename: filename})
	}
	if typeName == "dict" {
		if !pyValidateJSONValue(value, 0) {
			panic(&pySabaError{message: "store の項目 " + fieldName +
				"（辞書）には、文字列キーと、文字列・数値・真偽値・" +
				"none・リスト・辞書だけ入れられます" +
				"（項目は1000件まで、入れ子は8段まで、文字列は" +
				"4000文字まで）。", line: line, filename: filename})
		}
		if utf8.RuneCountInString(pyJSONText(value)) > 65536 {
			panic(&pySabaError{message: "store の項目 " + fieldName +
				"（辞書）が大きすぎます（65536文字分まで）。",
				line: line, filename: filename})
		}
		return pyCopyStoreValue(value)
	}
	if typeName == "string" &&
		utf8.RuneCountInString(value.(string)) > 4000 {
		panic(&pySabaError{message: "store の項目 " + fieldName +
			" は4000文字以内にしてください。", line: line,
			filename: filename})
	}
	if typeName == "number" {
		number, _ := pyNumber(value)
		if math.IsInf(number, 0) || math.IsNaN(number) {
			panic(&pySabaError{message: "store の項目 " + fieldName +
				" には有限の数値を入れてください。", line: line,
				filename: filename})
		}
	}
	return value
}

// 💡 辞書へ入れられる値かどうか（JSONで保存できる形だけ）
func pyValidateJSONValue(value interface{}, depth int) bool {
	if depth > 8 {
		return false
	}
	switch v := value.(type) {
	case nil, bool:
		return true
	case string:
		return utf8.RuneCountInString(v) <= 4000
	case int64:
		return true
	case float64:
		return !math.IsInf(v, 0) && !math.IsNaN(v)
	case *pyList:
		if len(v.items) > 1000 {
			return false
		}
		for _, item := range v.items {
			if !pyValidateJSONValue(item, depth+1) {
				return false
			}
		}
		return true
	case *pyDict:
		if len(v.keys) > 1000 {
			return false
		}
		for _, key := range v.keys {
			keyText, isText := key.(string)
			if !isText || keyText == "" ||
				utf8.RuneCountInString(keyText) > 200 {
				return false
			}
			item, _ := v.get(key)
			if !pyValidateJSONValue(item, depth+1) {
				return false
			}
		}
		return true
	}
	return false
}

// 💡 辞書・リストを複製する
func pyCopyStoreValue(value interface{}) interface{} {
	switch v := value.(type) {
	case *pyDict:
		out := newPyDict()
		for _, key := range v.keys {
			item, _ := v.get(key)
			out.set(key, pyCopyStoreValue(item))
		}
		return out
	case *pyList:
		out := &pyList{}
		for _, item := range v.items {
			out.items = append(out.items, pyCopyStoreValue(item))
		}
		return out
	default:
		return value
	}
}
