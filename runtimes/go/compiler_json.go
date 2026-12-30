// 📌 Python版と同じJSON書き出し
// 💡 saba compile の出力（json.dumps(..., ensure_ascii=False,
// 💡 indent=2)）とバイト単位でそろえるための書き出し
package main

import (
	"fmt"
	"strings"
)

// 💡 Pythonの json.dumps 既定（区切りは ", " と ": "）
func pyJSONText(value interface{}) string {
	var out strings.Builder
	pyWriteJSON(&out, value, -1, 0)
	return out.String()
}

// 💡 Pythonの json.dumps(indent=2) と同じ形
func pyJSONIndent(value interface{}) string {
	var out strings.Builder
	pyWriteJSON(&out, value, 2, 0)
	return out.String()
}

// 💡 値をJSONへ書き出す。indent が負なら1行
func pyWriteJSON(out *strings.Builder, value interface{}, indent,
	depth int) {
	switch v := value.(type) {
	case nil:
		out.WriteString("null")
	case bool:
		if v {
			out.WriteString("true")
		} else {
			out.WriteString("false")
		}
	case int64:
		fmt.Fprintf(out, "%d", v)
	case float64:
		out.WriteString(pyFloatStr(v))
	case string:
		out.WriteString(pyJSONString(v))
	case *pyList:
		pyWriteJSONArray(out, v.items, indent, depth)
	case *pyTuple:
		pyWriteJSONArray(out, v.items, indent, depth)
	case *pyDict:
		if len(v.keys) == 0 {
			out.WriteString("{}")
			return
		}
		out.WriteByte('{')
		for i, key := range v.keys {
			if i > 0 {
				out.WriteByte(',')
			}
			if indent >= 0 {
				out.WriteByte('\n')
				out.WriteString(strings.Repeat(" ",
					indent*(depth+1)))
			} else if i > 0 {
				out.WriteByte(' ')
			}
			out.WriteString(pyJSONString(pyStr(key)))
			out.WriteString(": ")
			item, _ := v.get(key)
			pyWriteJSON(out, item, indent, depth+1)
		}
		if indent >= 0 {
			out.WriteByte('\n')
			out.WriteString(strings.Repeat(" ", indent*depth))
		}
		out.WriteByte('}')
	default:
		panic(&pyExc{typeName: "TypeError", args: []interface{}{
			"JSONへ変換できない値です: " + pyTypeName(value)}})
	}
}

// 💡 配列をJSONへ書き出す
func pyWriteJSONArray(out *strings.Builder, items []interface{},
	indent, depth int) {
	if len(items) == 0 {
		out.WriteString("[]")
		return
	}
	out.WriteByte('[')
	for i, item := range items {
		if i > 0 {
			out.WriteByte(',')
		}
		if indent >= 0 {
			out.WriteByte('\n')
			out.WriteString(strings.Repeat(" ", indent*(depth+1)))
		} else if i > 0 {
			out.WriteByte(' ')
		}
		pyWriteJSON(out, item, indent, depth+1)
	}
	if indent >= 0 {
		out.WriteByte('\n')
		out.WriteString(strings.Repeat(" ", indent*depth))
	}
	out.WriteByte(']')
}

// 💡 文字列をJSON文字列へ（ensure_ascii=False と同じ逃がし方）
func pyJSONString(text string) string {
	var out strings.Builder
	out.WriteByte('"')
	for _, r := range text {
		switch r {
		case '"':
			out.WriteString("\\\"")
		case '\\':
			out.WriteString("\\\\")
		case '\n':
			out.WriteString("\\n")
		case '\r':
			out.WriteString("\\r")
		case '\t':
			out.WriteString("\\t")
		case '\b':
			out.WriteString("\\b")
		case '\f':
			out.WriteString("\\f")
		default:
			if r < 0x20 {
				fmt.Fprintf(&out, "\\u%04x", r)
			} else {
				out.WriteRune(r)
			}
		}
	}
	out.WriteByte('"')
	return out.String()
}
