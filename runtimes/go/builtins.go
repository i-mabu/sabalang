// 📌 純粋な組み込み（文字列・数値・レコード・リスト・日時）
// 💡 Node.js実行系のpureBuiltinとdatetimeRecord・parseMomentが正本
package main

import (
	"fmt"
	"math"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
	_ "time/tzdata"
	"unicode"
)

// 💡 lines組み込みで使い回す改行パターン
var lineBreakPattern = regexp.MustCompile(`\r\n|\r|\n`)

// 💡 純粋な組み込みの名前一覧（打ち間違い候補にも使う）
var pureBuiltinNames = []string{
	"trim", "strip", "lower", "upper", "title_case",
	"capitalize", "reverse_text", "lines", "words", "is_blank",
	"starts_with", "ends_with", "index_of", "find_text",
	"last_index_of", "remove_prefix", "remove_suffix",
	"count_text", "replace", "split", "substring", "slice_text",
	"repeat_text", "pad_left", "pad_right", "truncate_text",
	"parse_number", "to_number", "to_text", "to_string",
	"format_number", "replace_dict", "apply_dictionary",
	"round_number", "floor_number",
	"ceil_number", "abs_number", "percent", "format_percent",
	"clamp_number", "min_number", "max_number", "keys",
	"values", "dict_values", "entries", "dict_entries",
	"dict_get", "get_value", "dict_set", "set_value",
	"dict_remove", "remove_key", "delete_key", "dict_has",
	"has_key", "dict_merge", "merge_records", "merge",
	"dict_from_entries", "range", "enumerate", "sort_list",
	"sorted_list", "reverse_list", "reversed_list",
	"unique_list", "unique", "join", "first", "last", "sum",
	"now", "now_text", "today", "current_time", "timestamp",
	"date_parts", "parse_datetime", "format_datetime",
	"add_seconds", "add_minutes", "add_hours", "add_days",
	"seconds_between", "minutes_between", "hours_between",
	"days_between", "is_before", "is_after", "weekday",
	"weekday_name", "is_today", "time_until", "duration_text",
	"random_int", "random_number", "chance", "choice",
	"random_choice", "shuffle",
}

// 💡 値を数値として読む（Node.jsのNumber()へそろえる）
func toNumber(v interface{}) float64 {
	switch t := v.(type) {
	case nil:
		return 0
	case bool:
		if t {
			return 1
		}
		return 0
	case float64:
		return t
	case int:
		return float64(t)
	case int64:
		return float64(t)
	case string:
		text := strings.TrimSpace(t)
		if text == "" {
			return 0
		}
		if n, err := strconv.ParseFloat(text, 64); err == nil {
			return n
		}
		if strings.HasPrefix(text, "0x") ||
			strings.HasPrefix(text, "0X") {
			if n, err := strconv.ParseInt(text[2:], 16, 64); err == nil {
				return float64(n)
			}
		}
		return math.NaN()
	case *listValue:
		if len(t.items) == 0 {
			return 0
		}
		if len(t.items) == 1 {
			return toNumber(t.items[0])
		}
		return math.NaN()
	case []interface{}:
		return toNumber(&listValue{items: t})
	default:
		return math.NaN()
	}
}

// 💡 数値を整数へ切り捨てる（NaNは0として扱う）
func truncInt(v float64) int {
	if math.IsNaN(v) {
		return 0
	}
	if v > 1e9 {
		return 1000000000
	}
	if v < -1e9 {
		return -1000000000
	}
	return int(math.Trunc(v))
}

// 💡 四捨五入（0.5は絶対値側へ寄せる）
func roundHalf(v float64, digits int) float64 {
	factor := math.Pow(10, float64(digits))
	r := math.Floor(math.Abs(v)*factor+0.5) / factor
	signed := r
	if v < 0 {
		signed = -r
	}
	if digits <= 0 {
		return math.Trunc(signed)
	}
	return signed
}

// 💡 文字列の長さ（文字数）
func textLen(s string) int {
	return len([]rune(s))
}

// 💡 文字列を文字単位で切り取る
func textSlice(s string, start, end int) string {
	runes := []rune(s)
	if start < 0 {
		start = 0
	}
	if end > len(runes) {
		end = len(runes)
	}
	if end < start {
		return ""
	}
	return string(runes[start:end])
}

// 💡 引数の型が合わないときの日本語エラー
func builtinArgError(name string) error {
	return fmt.Errorf("%s の引数が正しくありません。", name)
}

// 💡 テスト等から使う純粋な組み込み（乱数は決定的に初期化する）
func pureBuiltin(name string,
	args []interface{}) (interface{}, bool, error) {
	vm := &VM{rngState: 42}
	return vm.pureBuiltin(name, args)
}

// 💡 Python版と同じ乱数列を1つ進める
func (vm *VM) nextRandom() float64 {
	if vm.rngState == 0 {
		vm.rngState = 42
	}
	vm.rngState += 0x6D2B79F5
	value := vm.rngState
	value = (value ^ (value >> 15)) * (value | 1)
	value ^= value + ((value ^ (value >> 7)) * (value | 61))
	return float64(value^(value>>14)) / 4294967296.0
}

// 💡 dry-runでは固定時刻、それ以外は現在時刻を返す
func (vm *VM) nowTime() time.Time {
	if vm.dryRun {
		return time.Date(2026, 1, 1, 0, 0, 0, 0, time.UTC)
	}
	return time.Now()
}

// 📌 純粋な組み込みを実行する（対応しない名前はhandled=false）
func (vm *VM) pureBuiltin(name string,
	args []interface{}) (interface{}, bool, error) {
	t := func(v interface{}) string { return toText(v) }
	n := func(v interface{}) float64 { return toNumber(v) }
	argc := len(args)
	switch name {
	case "trim", "strip":
		if argc == 1 {
			return strings.TrimSpace(t(args[0])), true, nil
		}
	case "lower":
		if argc == 1 {
			return strings.ToLower(t(args[0])), true, nil
		}
	case "upper":
		if argc == 1 {
			return strings.ToUpper(t(args[0])), true, nil
		}
	case "title_case":
		if argc == 1 {
			return titleCase(t(args[0])), true, nil
		}
	case "capitalize":
		if argc == 1 {
			s := t(args[0])
			if s == "" {
				return "", true, nil
			}
			runes := []rune(s)
			return strings.ToUpper(string(runes[0])) +
				strings.ToLower(string(runes[1:])), true, nil
		}
	case "reverse_text":
		if argc == 1 {
			runes := []rune(t(args[0]))
			for i, j := 0, len(runes)-1; i < j; i, j = i+1, j-1 {
				runes[i], runes[j] = runes[j], runes[i]
			}
			return string(runes), true, nil
		}
	case "lines":
		if argc == 1 {
			parts := lineBreakPattern.Split(t(args[0]), -1)
			return stringList(parts, 10000), true, nil
		}
	case "words":
		if argc == 1 {
			return stringList(
				strings.Fields(t(args[0])), 10000), true, nil
		}
	case "is_blank":
		if argc == 1 {
			return strings.TrimSpace(t(args[0])) == "", true, nil
		}
	case "starts_with":
		if argc == 2 {
			return strings.HasPrefix(t(args[0]), t(args[1])),
				true, nil
		}
	case "ends_with":
		if argc == 2 {
			return strings.HasSuffix(t(args[0]), t(args[1])),
				true, nil
		}
	case "index_of", "find_text":
		if argc == 2 {
			return float64(textIndex(t(args[0]), t(args[1]))),
				true, nil
		}
	case "last_index_of":
		if argc == 2 {
			return float64(
				textLastIndex(t(args[0]), t(args[1]))), true, nil
		}
	case "remove_prefix":
		if argc == 2 {
			a, b := t(args[0]), t(args[1])
			if b != "" && strings.HasPrefix(a, b) {
				return a[len(b):], true, nil
			}
			return a, true, nil
		}
	case "remove_suffix":
		if argc == 2 {
			a, b := t(args[0]), t(args[1])
			if b != "" && strings.HasSuffix(a, b) {
				return a[:len(a)-len(b)], true, nil
			}
			return a, true, nil
		}
	case "count_text":
		if argc == 2 {
			if t(args[1]) == "" {
				return nil, true, fmt.Errorf(
					"count_text の2番目が空です。")
			}
			return float64(strings.Count(t(args[0]), t(args[1]))),
				true, nil
		}
	case "replace":
		if argc == 3 {
			if t(args[1]) == "" {
				return nil, true, fmt.Errorf(
					"replace の2番目が空です。")
			}
			r := strings.ReplaceAll(
				t(args[0]), t(args[1]), t(args[2]))
			if textLen(r) > 100000 {
				return nil, true, fmt.Errorf(
					"replace の結果が長すぎます。")
			}
			return r, true, nil
		}
	case "split":
		if argc == 1 {
			return stringList(
				strings.Fields(t(args[0])), 10000), true, nil
		}
		if argc == 2 {
			if t(args[1]) == "" {
				return nil, true, fmt.Errorf(
					"split の区切りが空です。")
			}
			parts := strings.Split(t(args[0]), t(args[1]))
			if len(parts) > 10000 {
				return nil, true, fmt.Errorf(
					"split の結果は10000件までです。")
			}
			return stringList(parts, 10000), true, nil
		}
	case "substring", "slice_text":
		if argc >= 2 && argc <= 3 {
			s := t(args[0])
			length := textLen(s)
			start := truncInt(n(args[1]))
			end := length
			if argc > 2 {
				end = truncInt(n(args[2]))
			}
			if start < 0 {
				start += length
			}
			if end < 0 {
				end += length
			}
			start = min(max(start, 0), length)
			end = min(max(end, 0), length)
			if end < start {
				return "", true, nil
			}
			return textSlice(s, start, end), true, nil
		}
	case "repeat_text":
		if argc == 2 {
			count := truncInt(n(args[1]))
			if count < 0 || count > 10000 ||
				textLen(t(args[0]))*count > 100000 {
				return nil, true, fmt.Errorf(
					"repeat_text の結果は100000文字までです。")
			}
			return strings.Repeat(t(args[0]), count), true, nil
		}
	case "pad_left", "pad_right":
		if argc >= 2 && argc <= 3 {
			width := truncInt(n(args[1]))
			fill := " "
			if argc > 2 {
				fill = t(args[2])
			}
			if width < 0 || width > 10000 || textLen(fill) != 1 {
				return nil, true, fmt.Errorf(
					"%s の幅は0〜10000、埋める文字は1文字にしてください。",
					name)
			}
			s := t(args[0])
			for textLen(s) < width {
				if name == "pad_left" {
					s = fill + s
				} else {
					s += fill
				}
			}
			return s, true, nil
		}
	case "truncate_text":
		if argc >= 2 && argc <= 3 {
			s := t(args[0])
			limit := truncInt(n(args[1]))
			suffix := "…"
			if argc > 2 {
				suffix = t(args[2])
			}
			if textLen(s) <= limit {
				return s, true, nil
			}
			if limit <= textLen(suffix) {
				if limit < 0 {
					// 💡 Node.jsのslice(0, 負数)にそろえる
					return textSlice(suffix, 0,
						textLen(suffix)+limit), true, nil
				}
				return textSlice(suffix, 0, limit), true, nil
			}
			return textSlice(s, 0, limit-textLen(suffix)) + suffix,
				true, nil
		}
	case "parse_number", "to_number":
		if argc == 1 {
			if num, ok := args[0].(float64); ok {
				return num, true, nil
			}
			v := toNumber(strings.ReplaceAll(
				strings.TrimSpace(t(args[0])), ",", ""))
			if math.IsNaN(v) || math.IsInf(v, 0) {
				return nil, true, fmt.Errorf(
					"%s で数値にできませんでした: %s",
					name, textSlice(t(args[0]), 0, 50))
			}
			if v == math.Trunc(v) {
				return math.Trunc(v), true, nil
			}
			return v, true, nil
		}
	case "to_text", "to_string":
		if argc == 1 {
			return toText(args[0]), true, nil
		}
	case "format_number":
		if argc >= 1 && argc <= 2 {
			digits := 0
			if argc > 1 {
				digits = truncInt(n(args[1]))
			}
			return formatNumber(n(args[0]), digits), true, nil
		}
	case "replace_dict", "apply_dictionary":
		if argc == 2 {
			// 💡 最長一致で置換し、置換結果は再置換しない
			// 💡 （extras.replace_dict と同じ）
			keys, ok := objectKeys(args[1])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			type entry struct{ key, value string }
			var entries []entry
			for _, key := range keys {
				if key == "" {
					continue
				}
				value, _ := objectGet(args[1], key)
				entries = append(entries,
					entry{key, toText(value)})
			}
			if len(entries) > 1000 {
				return nil, true, fmt.Errorf(
					"replace_dict の辞書は1000件までです。")
			}
			sort.SliceStable(entries, func(i, j int) bool {
				return len([]rune(entries[i].key)) >
					len([]rune(entries[j].key))
			})
			source := []rune(t(args[0]))
			var out strings.Builder
			for i := 0; i < len(source); {
				matched := false
				for _, e := range entries {
					keyRunes := []rune(e.key)
					if i+len(keyRunes) <= len(source) &&
						string(source[i:i+len(keyRunes)]) ==
							e.key {
						out.WriteString(e.value)
						i += len(keyRunes)
						matched = true
						break
					}
				}
				if !matched {
					out.WriteRune(source[i])
					i++
				}
			}
			return out.String(), true, nil
		}
	case "abs_number":
		if argc == 1 {
			return math.Abs(n(args[0])), true, nil
		}
	case "floor_number":
		if argc == 1 {
			return math.Floor(n(args[0])), true, nil
		}
	case "ceil_number":
		if argc == 1 {
			return math.Ceil(n(args[0])), true, nil
		}
	case "round_number":
		if argc >= 1 && argc <= 2 {
			digits := 0
			if argc > 1 {
				digits = truncInt(n(args[1]))
			}
			return roundHalf(n(args[0]), digits), true, nil
		}
	case "percent", "format_percent":
		if argc >= 1 && argc <= 2 {
			digits := 1
			if argc > 1 {
				digits = truncInt(n(args[1]))
			}
			v := roundHalf(n(args[0])*100, digits)
			if digits <= 0 {
				return fmt.Sprintf("%d%%", int64(math.Trunc(v))),
					true, nil
			}
			return fmt.Sprintf("%.*f%%", digits, v), true, nil
		}
	case "clamp_number":
		if argc == 3 {
			return math.Min(math.Max(n(args[0]), n(args[1])),
				n(args[2])), true, nil
		}
	case "min_number":
		if argc == 2 {
			return math.Min(n(args[0]), n(args[1])), true, nil
		}
	case "max_number":
		if argc == 2 {
			return math.Max(n(args[0]), n(args[1])), true, nil
		}
	case "keys":
		if argc == 1 {
			keys, ok := objectKeys(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			return stringList(keys, len(keys)), true, nil
		}
	case "values", "dict_values":
		if argc == 1 {
			keys, ok := objectKeys(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			out := &listValue{items: []interface{}{}}
			for _, key := range keys {
				value, _ := objectGet(args[0], key)
				out.items = append(out.items, value)
			}
			return out, true, nil
		}
	case "entries", "dict_entries":
		if argc == 1 {
			keys, ok := objectKeys(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			out := &listValue{items: []interface{}{}}
			for _, key := range keys {
				value, _ := objectGet(args[0], key)
				out.items = append(out.items, newOrdered(
					"key", key, "value", value))
			}
			return out, true, nil
		}
	case "dict_get", "get_value":
		if argc >= 2 && argc <= 3 {
			value, exists := objectGet(args[0], t(args[1]))
			if !exists || value == nil {
				if argc > 2 {
					return args[2], true, nil
				}
				return nil, true, nil
			}
			return value, true, nil
		}
	case "dict_set", "set_value":
		if argc == 3 {
			if !objectSet(args[0], t(args[1]), args[2]) {
				return nil, true, builtinArgError(name)
			}
			return args[0], true, nil
		}
	case "dict_remove", "remove_key", "delete_key":
		if argc == 2 {
			value, _ := objectDelete(args[0], t(args[1]))
			return value, true, nil
		}
	case "dict_has", "has_key":
		if argc == 2 {
			_, exists := objectGet(args[0], t(args[1]))
			return exists, true, nil
		}
	case "dict_merge", "merge_records", "merge":
		if argc == 2 {
			out := newOrdered()
			for _, src := range args {
				keys, ok := objectKeys(src)
				if !ok {
					continue
				}
				for _, key := range keys {
					value, _ := objectGet(src, key)
					out.set(key, value)
				}
			}
			return out, true, nil
		}
	case "dict_from_entries":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			out := newOrdered()
			for _, item := range items {
				if obj(item) != nil {
					if key, exists := objectGet(item, "key"); exists {
						value, _ := objectGet(item, "value")
						out.set(toText(key), value)
						continue
					}
				}
				if pair, ok := listItems(item); ok &&
					len(pair) == 2 {
					out.set(toText(pair[0]), pair[1])
					continue
				}
				return nil, true, fmt.Errorf(
					"dict_from_entries には key と value を持つ" +
						"レコードのリストが必要です。")
			}
			return out, true, nil
		}
	case "range":
		if argc >= 1 && argc <= 3 {
			nums := make([]int, argc)
			for i, arg := range args {
				nums[i] = truncInt(n(arg))
			}
			start, end, step := 0, 0, 1
			if argc == 1 {
				end = nums[0]
			} else if argc == 2 {
				start, end = nums[0], nums[1]
			} else {
				start, end, step = nums[0], nums[1], nums[2]
			}
			if step == 0 {
				return nil, true, fmt.Errorf(
					"range の刻みは0にできません。")
			}
			out := &listValue{items: []interface{}{}}
			for i := start; (step > 0 && i < end) ||
				(step < 0 && i > end); i += step {
				out.items = append(out.items, float64(i))
				if len(out.items) > 10000 {
					return nil, true, fmt.Errorf(
						"range は10000件までです。")
				}
			}
			return out, true, nil
		}
	case "enumerate":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			out := &listValue{items: []interface{}{}}
			for i, item := range items {
				out.items = append(out.items, newOrdered(
					"index", float64(i), "value", item))
			}
			return out, true, nil
		}
	case "sort_list", "sorted_list":
		if argc >= 1 && argc <= 2 {
			items, ok := listItems(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			sorted := append([]interface{}{}, items...)
			sort.SliceStable(sorted, func(i, j int) bool {
				return compareValues(sorted[i], sorted[j]) < 0
			})
			if argc > 1 && truthy(args[1]) {
				for i, j := 0, len(sorted)-1; i < j; i, j = i+1, j-1 {
					sorted[i], sorted[j] = sorted[j], sorted[i]
				}
			}
			return &listValue{items: sorted}, true, nil
		}
	case "reverse_list", "reversed_list":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			out := &listValue{items: []interface{}{}}
			for i := len(items) - 1; i >= 0; i-- {
				out.items = append(out.items, items[i])
			}
			return out, true, nil
		}
	case "unique_list", "unique":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			out := &listValue{items: []interface{}{}}
			seen := map[string]bool{}
			for _, item := range items {
				encoded, _ := marshalJSONValue(item)
				if !seen[string(encoded)] {
					seen[string(encoded)] = true
					out.items = append(out.items, item)
				}
			}
			return out, true, nil
		}
	case "join":
		if argc >= 1 && argc <= 2 {
			// 💡 欠けた一覧プロパティ（nil）は空として扱う
			// 💡 （他実行系のdry-run出力とそろえる）
			items, ok := listItems(args[0])
			if !ok && args[0] != nil {
				return nil, true, builtinArgError(name)
			}
			parts := make([]string, len(items))
			for i, item := range items {
				parts[i] = toText(item)
			}
			sep := "、"
			if argc > 1 {
				sep = t(args[1])
			}
			return strings.Join(parts, sep), true, nil
		}
	case "first", "last":
		if argc == 1 {
			if items, ok := listItems(args[0]); ok {
				if len(items) == 0 {
					return nil, true, nil
				}
				if name == "first" {
					return items[0], true, nil
				}
				return items[len(items)-1], true, nil
			}
			if text, ok := args[0].(string); ok && text != "" {
				runes := []rune(text)
				if name == "first" {
					return string(runes[0]), true, nil
				}
				return string(runes[len(runes)-1]), true, nil
			}
			return nil, true, nil
		}
	case "sum":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok {
				return nil, true, builtinArgError(name)
			}
			total := 0.0
			for _, item := range items {
				total += n(item)
			}
			if total == math.Trunc(total) {
				return math.Trunc(total), true, nil
			}
			return total, true, nil
		}
	case "random_int":
		if argc == 2 {
			low := math.Ceil(n(args[0]))
			high := math.Floor(n(args[1]))
			if high < low {
				low, high = high, low
			}
			return low + math.Floor(vm.nextRandom()*(high-low+1)), true, nil
		}
	case "random_number":
		if argc == 0 {
			return vm.nextRandom(), true, nil
		}
		if argc == 2 {
			return n(args[0]) + vm.nextRandom()*(n(args[1])-n(args[0])), true, nil
		}
	case "chance":
		if argc == 1 {
			return vm.nextRandom()*100 < n(args[0]), true, nil
		}
	case "choice", "random_choice":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok || len(items) == 0 {
				return nil, true, nil
			}
			return items[int(vm.nextRandom()*float64(len(items)))%len(items)], true, nil
		}
	case "shuffle":
		if argc == 1 {
			items, ok := listItems(args[0])
			if !ok {
				return &listValue{items: []interface{}{}}, true, nil
			}
			out := append([]interface{}{}, items...)
			for i := len(out) - 1; i > 0; i-- {
				j := int(vm.nextRandom() * float64(i+1))
				out[i], out[j] = out[j], out[i]
			}
			return &listValue{items: out}, true, nil
		}
	default:
		return vm.datetimeBuiltin(name, args)
	}
	return nil, false, nil
}

// 💡 文字列の並びをリストへ変換する（上限で切る）
func stringList(parts []string, limit int) *listValue {
	if len(parts) > limit {
		parts = parts[:limit]
	}
	out := &listValue{items: []interface{}{}}
	for _, part := range parts {
		out.items = append(out.items, part)
	}
	return out
}

// 💡 単語の頭文字を大文字にする（Node.jsのtitle_caseにそろえる）
func titleCase(s string) string {
	runes := []rune(strings.ToLower(s))
	for i, r := range runes {
		if r >= 'a' && r <= 'z' &&
			(i == 0 || !(runes[i-1] >= 'A' && runes[i-1] <= 'Z' ||
				runes[i-1] >= 'a' && runes[i-1] <= 'z')) {
			runes[i] = unicode.ToUpper(r)
		}
	}
	return string(runes)
}

// 💡 部分文字列の位置を文字数で返す（無ければ-1）
func textIndex(s, sub string) int {
	at := strings.Index(s, sub)
	if at < 0 {
		return -1
	}
	return textLen(s[:at])
}

// 💡 部分文字列の最後の位置を文字数で返す（無ければ-1）
func textLastIndex(s, sub string) int {
	at := strings.LastIndex(s, sub)
	if at < 0 {
		return -1
	}
	return textLen(s[:at])
}

// 💡 3桁区切りで数値を整える（en-US形式）
func formatNumber(v float64, digits int) string {
	if digits < 0 {
		digits = 0
	}
	if digits > 100 {
		digits = 100
	}
	text := strconv.FormatFloat(
		roundHalf(v, digits), 'f', digits, 64)
	sign := ""
	if strings.HasPrefix(text, "-") {
		sign = "-"
		text = text[1:]
	}
	intPart, fracPart := text, ""
	if at := strings.Index(text, "."); at >= 0 {
		intPart, fracPart = text[:at], text[at:]
	}
	var grouped []string
	for len(intPart) > 3 {
		grouped = append([]string{intPart[len(intPart)-3:]},
			grouped...)
		intPart = intPart[:len(intPart)-3]
	}
	grouped = append([]string{intPart}, grouped...)
	return sign + strings.Join(grouped, ",") + fracPart
}

// 📌 日時レコード（Node.js・Python版と同じ項目とキー順）
func datetimeRecord(moment time.Time,
	zone string) (*ordered, error) {
	loc, err := time.LoadLocation(zone)
	if err != nil {
		return nil, fmt.Errorf(
			"タイムゾーン %s を読み取れませんでした。"+
				"Asia/Tokyo のような名前で指定してください。", zone)
	}
	local := moment.In(loc)
	weekdayNames := map[time.Weekday]string{
		time.Monday: "monday", time.Tuesday: "tuesday",
		time.Wednesday: "wednesday", time.Thursday: "thursday",
		time.Friday: "friday", time.Saturday: "saturday",
		time.Sunday: "sunday",
	}
	weekdayNumber := int(local.Weekday())
	if weekdayNumber == 0 {
		weekdayNumber = 7
	}
	return newOrdered(
		"iso", local.Format("2006-01-02T15:04:05-07:00"),
		"date", local.Format("2006-01-02"),
		"time", local.Format("15:04:05"),
		"year", float64(local.Year()),
		"month", float64(int(local.Month())),
		"day", float64(local.Day()),
		"hour", float64(local.Hour()),
		"minute", float64(local.Minute()),
		"second", float64(local.Second()),
		"weekday", float64(weekdayNumber),
		"weekday_name", weekdayNames[local.Weekday()],
		"timestamp", float64(moment.Unix()),
		"timezone", zone), nil
}

// 💡 日時文字列・epoch秒・レコードを時刻へ変換する
func parseMoment(value interface{}, zone string) (time.Time, error) {
	if obj(value) != nil {
		for _, key := range []string{"timestamp", "iso", "date"} {
			if v, exists := objectGet(value, key); exists && v != nil {
				value = v
				break
			}
		}
	}
	if num, ok := value.(float64); ok {
		if math.IsNaN(num) || math.IsInf(num, 0) {
			return time.Time{}, fmt.Errorf(
				"日時 %s を読み取れませんでした。", toText(value))
		}
		return time.Unix(int64(num),
			int64((num-math.Trunc(num))*1e9)).UTC(), nil
	}
	text := strings.TrimSpace(toText(value))
	// 💡 日付だけの指定はNode.js版と同じく日本時間の0時として読む
	if matched, _ := regexp.MatchString(
		`^\d{4}-\d{2}-\d{2}$`, text); matched {
		parsed, err := time.ParseInLocation("2006-01-02", text,
			time.FixedZone("Asia/Tokyo", 9*60*60))
		if err == nil {
			return parsed, nil
		}
	}
	// 💡 オフセット付きISO形式を先に読む
	for _, layout := range []string{
		time.RFC3339Nano, "2006-01-02T15:04:05-0700",
		"2006-01-02 15:04:05-07:00",
	} {
		if parsed, err := time.Parse(layout, text); err == nil {
			return parsed, nil
		}
	}
	// 💡 オフセットが無い日時はNode.js版と同じく実行環境の時刻で読む
	for _, layout := range []string{
		"2006-01-02T15:04:05.999999999",
		"2006-01-02T15:04:05", "2006-01-02T15:04",
		"2006-01-02 15:04:05", "2006-01-02 15:04",
		"2006/01/02 15:04:05", "2006/01/02 15:04",
		"2006/01/02",
	} {
		if parsed, err := time.ParseInLocation(
			layout, text, time.Local); err == nil {
			return parsed, nil
		}
	}
	_ = zone
	return time.Time{}, fmt.Errorf(
		"日時 %s を読み取れませんでした。",
		textSlice(text, 0, 60))
}

// 📌 日時の組み込みを実行する
func (vm *VM) datetimeBuiltin(name string,
	args []interface{}) (interface{}, bool, error) {
	argc := len(args)
	zoneOf := func(index int) string {
		if argc > index {
			return toText(args[index])
		}
		return "Asia/Tokyo"
	}
	switch name {
	case "now", "now_text", "today", "current_time":
		if argc > 1 {
			return nil, false, nil
		}
		record, err := datetimeRecord(vm.nowTime(), zoneOf(0))
		if err != nil {
			return nil, true, err
		}
		switch name {
		case "now":
			return record, true, nil
		case "now_text":
			return record.get("iso"), true, nil
		case "today":
			return record.get("date"), true, nil
		default:
			return record.get("time"), true, nil
		}
	case "timestamp":
		if argc == 0 {
			return float64(vm.nowTime().Unix()), true, nil
		}
		if argc == 1 {
			moment, err := parseMoment(args[0], "Asia/Tokyo")
			if err != nil {
				return nil, true, err
			}
			return float64(moment.Unix()), true, nil
		}
	case "date_parts", "parse_datetime":
		if argc >= 1 && argc <= 2 {
			zone := zoneOf(1)
			moment, err := parseMoment(args[0], zone)
			if err != nil {
				return nil, true, err
			}
			record, err := datetimeRecord(moment, zone)
			return record, true, err
		}
	case "format_datetime":
		if argc >= 2 && argc <= 3 {
			zone := zoneOf(2)
			moment, err := parseMoment(args[0], zone)
			if err != nil {
				return nil, true, err
			}
			record, err := datetimeRecord(moment, zone)
			if err != nil {
				return nil, true, err
			}
			pad := func(v interface{}, width int) string {
				return fmt.Sprintf("%0*d", width,
					int(toNumber(v)))
			}
			out := toText(args[1])
			out = strings.ReplaceAll(out, "%Y",
				fmt.Sprintf("%d", int(toNumber(record.get("year")))))
			out = strings.ReplaceAll(out, "%y",
				pad(float64(int(toNumber(
					record.get("year")))%100), 2))
			out = strings.ReplaceAll(out, "%m",
				pad(record.get("month"), 2))
			out = strings.ReplaceAll(out, "%d",
				pad(record.get("day"), 2))
			out = strings.ReplaceAll(out, "%H",
				pad(record.get("hour"), 2))
			out = strings.ReplaceAll(out, "%M",
				pad(record.get("minute"), 2))
			out = strings.ReplaceAll(out, "%S",
				pad(record.get("second"), 2))
			out = strings.ReplaceAll(out, "%%", "%")
			return out, true, nil
		}
	case "add_seconds", "add_minutes", "add_hours", "add_days":
		if argc >= 2 && argc <= 3 {
			factors := map[string]float64{
				"add_seconds": 1, "add_minutes": 60,
				"add_hours": 3600, "add_days": 86400}
			zone := zoneOf(2)
			moment, err := parseMoment(args[0], zone)
			if err != nil {
				return nil, true, err
			}
			shifted := moment.Add(time.Duration(
				toNumber(args[1]) * factors[name] *
					float64(time.Second)))
			record, err := datetimeRecord(shifted, zone)
			if err != nil {
				return nil, true, err
			}
			return record.get("iso"), true, nil
		}
	case "seconds_between", "minutes_between",
		"hours_between", "days_between",
		"is_before", "is_after":
		if argc == 2 {
			first, err := parseMoment(args[0], "Asia/Tokyo")
			if err != nil {
				return nil, true, err
			}
			second, err := parseMoment(args[1], "Asia/Tokyo")
			if err != nil {
				return nil, true, err
			}
			if name == "is_before" {
				return first.Before(second), true, nil
			}
			if name == "is_after" {
				return first.After(second), true, nil
			}
			factors := map[string]float64{
				"seconds_between": 1, "minutes_between": 60,
				"hours_between": 3600, "days_between": 86400}
			value := second.Sub(first).Seconds() / factors[name]
			if value == math.Trunc(value) {
				return math.Trunc(value), true, nil
			}
			return value, true, nil
		}
	case "weekday", "weekday_name", "is_today":
		if argc >= 1 && argc <= 2 {
			zone := zoneOf(1)
			moment, err := parseMoment(args[0], zone)
			if err != nil {
				return nil, true, err
			}
			record, err := datetimeRecord(moment, zone)
			if err != nil {
				return nil, true, err
			}
			switch name {
			case "weekday":
				return record.get("weekday"), true, nil
			case "weekday_name":
				return record.get("weekday_name"), true, nil
			default:
				today, err := datetimeRecord(vm.nowTime(), zone)
				if err != nil {
					return nil, true, err
				}
				return record.get("date") == today.get("date"),
					true, nil
			}
		}
	case "time_until":
		if argc == 1 {
			moment, err := parseMoment(args[0], "Asia/Tokyo")
			if err != nil {
				return nil, true, err
			}
			return math.Trunc(
				moment.Sub(vm.nowTime()).Seconds()), true, nil
		}
	case "duration_text":
		if argc == 1 {
			seconds := int64(math.Trunc(toNumber(args[0])))
			sign := ""
			if seconds < 0 {
				sign = "-"
			}
			rest := seconds
			if rest < 0 {
				rest = -rest
			}
			days := rest / 86400
			rest %= 86400
			hours := rest / 3600
			rest %= 3600
			minutes := rest / 60
			secs := rest % 60
			var parts []string
			if days > 0 {
				parts = append(parts, fmt.Sprintf("%d日", days))
			}
			if hours > 0 {
				parts = append(parts,
					fmt.Sprintf("%d時間", hours))
			}
			if minutes > 0 {
				parts = append(parts,
					fmt.Sprintf("%d分", minutes))
			}
			if secs > 0 || len(parts) == 0 {
				parts = append(parts, fmt.Sprintf("%d秒", secs))
			}
			return sign + strings.Join(parts, ""), true, nil
		}
	}
	return nil, false, nil
}
