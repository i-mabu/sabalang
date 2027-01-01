// 📌 Go実行系の単体テスト（IR v5・組み込み・安全機構）
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 💡 テスト用IRをJSON文字列から作る
func testVM(t *testing.T, body string) *VM {
	t.Helper()
	irJSON := `{"format":"sabalang-ir","version":4,` +
		`"bot":{"name":"testbot","intents":["guilds"],` +
		`"prefix":"!","timezone":"Asia/Tokyo"},` +
		`"handlers":[],"commands":[{"name":"test",` +
		`"path":["test"],"description":"t","options":[],` +
		`"body":` + body + `}],"command_groups":[],` +
		`"stores":[],"schedules":[],"modals":[],` +
		`"context_menus":[],"prefix_commands":[],` +
		`"reminders":[],"histories":[],"functions":[]}`
	ir, err := parseIR([]byte(irJSON))
	if err != nil {
		t.Fatalf("IRを読めません: %v", err)
	}
	vm, err := newVM(ir)
	if err != nil {
		t.Fatalf("VMを作れません: %v", err)
	}
	return vm
}

// 💡 テスト用コンテキスト
func testContext() map[string]interface{} {
	return map[string]interface{}{
		"bot":    map[string]interface{}{"ping": float64(0)},
		"guild":  map[string]interface{}{"id": "guild1"},
		"member": map[string]interface{}{"id": "member1"},
		"author": map[string]interface{}{"id": "member1"},
		"channel": map[string]interface{}{
			"id": "channel1"},
		"message": map[string]interface{}{
			"content": "おはよう",
			"author":  map[string]interface{}{"bot": false}},
	}
}

// 💡 コマンドを実行してアクションJSONを返す
func runTestCommand(t *testing.T, vm *VM) string {
	t.Helper()
	if err := vm.runCommand("test",
		map[string]interface{}{}, testContext()); err != nil {
		t.Fatalf("実行エラー: %v", err)
	}
	out, err := marshalJSONValue(vm.actions)
	if err != nil {
		t.Fatalf("JSON化エラー: %v", err)
	}
	return string(out)
}

// 🧪 対応版1〜5だけを受け付け、未知の版は日本語エラー
func TestParseIRVersions(t *testing.T) {
	for _, version := range []string{"1", "2", "3", "4", "5"} {
		_, err := parseIR([]byte(
			`{"format":"sabalang-ir","version":` + version + `}`))
		if err != nil {
			t.Errorf("版%sでエラー: %v", version, err)
		}
	}
	_, err := parseIR([]byte(
		`{"format":"sabalang-ir","version":6}`))
	if err == nil ||
		!strings.Contains(err.Error(), "対応していません") {
		t.Errorf("未知の版を拒否できていません: %v", err)
	}
	_, err = parseIR([]byte(`{"format":"other","version":4}`))
	if err == nil ||
		!strings.Contains(err.Error(), "形式が違います") {
		t.Errorf("形式違いを拒否できていません: %v", err)
	}
}

// 🧪 payload v4（selects・poll・pages等）とキー順
func TestPayloadV4(t *testing.T) {
	vm := testVM(t, `[
		{"op":"typing","channel":{"kind":"var","name":"channel"}},
		{"op":"typing","channel":null},
		{"op":"reply","value":null,"ephemeral":false,"payload":{
			"content":{"kind":"literal","value":"選んで @everyone"},
			"embeds":[],"buttons":[],
			"selects":[{"id":"fruit","kind":"string",
				"placeholder":{"kind":"literal","value":"果物"},
				"options":[{"value":{"kind":"literal","value":"apple"},
					"label":{"kind":"literal","value":"りんご"},
					"description":null,"emoji":null,"default":true}],
				"min_values":1,"max_values":2,"disabled":false,
				"persistent":true,"channel_types":[],"default":null}],
			"poll":{"question":{"kind":"literal","value":"どちら"},
				"answers":[{"text":{"kind":"literal","value":"A"},
					"emoji":null}],
				"duration_hours":{"kind":"literal","value":48},
				"multiple":true},
			"reference":{"kind":"literal","value":"123"},
			"stickers":[{"kind":"literal","value":"456"}],
			"media_urls":[["image",
				{"kind":"literal","value":"https://example.com/a.png"}]],
			"pages":[{"content":{"kind":"literal","value":"1ページ"},
				"embeds":[]}],
			"timeout":60,"owner_only":true,
			"allow_mentions":[],"allow_targets":[]}},
		{"op":"edit_message",
			"target":{"kind":"literal","value":"999"},
			"value":{"kind":"literal","value":"編集後"},
			"payload":null}
	]`)
	out := runTestCommand(t, vm)
	for _, want := range []string{
		`"kind":"typing","channel":"channel1"`,
		`"kind":"typing","channel":null`,
		`"content":"選んで @ everyone"`,
		`"selects":[{"id":"fruit","kind":"string"`,
		`"poll":{"question":"どちら"`,
		`"reference":"123"`, `"stickers":["456"]`,
		`"media_urls":[["image","https://example.com/a.png"]]`,
		`"pages":[{"content":"1ページ","embeds":[]}]`,
		`"kind":"edit_message","text":"編集後"`,
		`"target":"999"`,
	} {
		if !strings.Contains(out, want) {
			t.Errorf("出力に %s がありません: %s", want, out)
		}
	}
	// 💡 payloadのキー順はNode.js実行系と同じ並び
	keys := []string{`"content"`, `"embeds"`, `"buttons"`,
		`"selects"`, `"poll"`, `"reference"`, `"stickers"`,
		`"media_urls"`, `"pages"`, `"timeout"`, `"owner_only"`,
		`"silent"`, `"allow_mentions"`, `"allow_targets"`}
	last := -1
	for _, key := range keys {
		at := strings.Index(out, key)
		if at < 0 || at < last {
			t.Errorf("キー順が違います: %s の位置 %d", key, at)
		}
		last = at
	}
}

// 🧪 append・push・assign_indexが元のリスト・レコードへ効く
func TestAppendAndAssignIndex(t *testing.T) {
	vm := testVM(t, `[
		{"op":"let","name":"xs","value":{"kind":"list","items":[
			{"kind":"literal","value":1}]}},
		{"op":"expr","value":{"kind":"call","name":"append","args":[
			{"kind":"var","name":"xs"},
			{"kind":"literal","value":2}]}},
		{"op":"expr","value":{"kind":"call","name":"push","args":[
			{"kind":"var","name":"xs"},
			{"kind":"literal","value":3}]}},
		{"op":"assign_index","target":{"kind":"var","name":"xs"},
			"index":{"kind":"literal","value":0},"assign_op":"=",
			"value":{"kind":"literal","value":9}},
		{"op":"let","name":"rec","value":{"kind":"record","items":[
			["a",{"kind":"literal","value":1}]]}},
		{"op":"assign_index","target":{"kind":"var","name":"rec"},
			"index":{"kind":"literal","value":"b"},
			"assign_op":"+=", "value":{"kind":"literal","value":2}},
		{"op":"log","value":{"kind":"template","parts":[
			{"kind":"var","name":"xs"},"/",
			{"kind":"call","name":"keys","args":[
				{"kind":"var","name":"rec"}]},"/",
			{"kind":"index","target":{"kind":"var","name":"rec"},
				"index":{"kind":"literal","value":"b"}}]}}
	]`)
	out := runTestCommand(t, vm)
	if !strings.Contains(out, `"text":"9,2,3/a,b/2"`) {
		t.Errorf("append・assign_indexの結果が違います: %s", out)
	}
}

// 🧪 純粋な組み込みと日時の代表例
func TestPureBuiltins(t *testing.T) {
	cases := []struct {
		name string
		args []interface{}
		want interface{}
	}{
		{"trim", []interface{}{"  hi "}, "hi"},
		{"title_case", []interface{}{"hello world"}, "Hello World"},
		{"replace", []interface{}{"aaa", "a", "b"}, "bbb"},
		{"substring", []interface{}{"abcdef", float64(-2)}, "ef"},
		{"pad_left", []interface{}{"7", float64(3), "0"}, "007"},
		{"parse_number", []interface{}{"1,234.5"}, 1234.5},
		{"format_number", []interface{}{1234567.891, float64(2)},
			"1,234,567.89"},
		{"round_number", []interface{}{2.5}, float64(3)},
		{"round_number", []interface{}{-2.5}, float64(-3)},
		{"percent", []interface{}{0.1234}, "12.3%"},
		{"join", []interface{}{
			&listValue{items: []interface{}{"a", "b"}}}, "a、b"},
		{"sum", []interface{}{&listValue{items: []interface{}{
			float64(1), float64(2)}}}, float64(3)},
		{"duration_text", []interface{}{float64(90061)},
			"1日1時間1分1秒"},
		{"weekday_name", []interface{}{"2026-12-25"}, "friday"},
		{"add_days", []interface{}{"2026-12-25", float64(1)},
			"2026-12-26T00:00:00+09:00"},
		{"format_datetime", []interface{}{
			"2026-12-25T10:30:05+09:00", "%Y/%m/%d %H:%M"},
			"2026/12/25 10:30"},
	}
	for _, tc := range cases {
		got, handled, err := pureBuiltin(tc.name, tc.args)
		if !handled || err != nil {
			t.Errorf("%s: handled=%v err=%v", tc.name, handled, err)
			continue
		}
		if got != tc.want {
			t.Errorf("%s: got %v want %v", tc.name, got, tc.want)
		}
	}
	// 💡 日時レコードの項目とキー順
	got, handled, err := pureBuiltin("date_parts",
		[]interface{}{"2026-12-25T10:30:00+09:00"})
	if !handled || err != nil {
		t.Fatalf("date_parts: %v", err)
	}
	encoded, _ := marshalJSONValue(got)
	if !strings.HasPrefix(string(encoded),
		`{"iso":"2026-12-25T10:30:00+09:00","date":"2026-12-25"`) {
		t.Errorf("日時レコードが違います: %s", encoded)
	}
	// 💡 知らない名前と引数不足は未対応として返す
	if _, handled, _ := pureBuiltin("no_such", nil); handled {
		t.Error("知らない組み込みを処理してしまいました")
	}
	if _, handled, _ := pureBuiltin("trim", nil); handled {
		t.Error("引数不足を処理してしまいました")
	}
	// 💡 空の区切りは日本語エラー
	if _, _, err := pureBuiltin("split",
		[]interface{}{"abc", ""}); err == nil ||
		!strings.Contains(err.Error(), "区切りが空") {
		t.Errorf("splitの空区切りを拒否できていません: %v", err)
	}
}

// 🧪 命令数上限で無限ループを止める
func TestStepLimit(t *testing.T) {
	vm := testVM(t, `[
		{"op":"while","condition":{"kind":"literal","value":true},
			"body":[{"op":"let","name":"x",
				"value":{"kind":"literal","value":1}}]}
	]`)
	err := vm.runCommand("test",
		map[string]interface{}{}, testContext())
	if err == nil ||
		!strings.Contains(err.Error(), "命令数上限 10000") {
		t.Errorf("命令数上限で止まっていません: %v", err)
	}
}

// 🧪 store保存先はホスト指定時だけ読み書きする
func TestStorePersistence(t *testing.T) {
	path := filepath.Join(t.TempDir(), "store.json")
	t.Setenv("SABA_IR_STORE_PATH", path)
	body := `[{"op":"assign_property",
		"target":{"kind":"var","name":"member_store"},
		"name":"points","assign_op":"+=", 
		"value":{"kind":"literal","value":1}},
		{"op":"log","value":{"kind":"template","parts":[
			{"kind":"property",
				"target":{"kind":"var","name":"member_store"},
				"name":"points"}]}}]`
	irJSON := `{"format":"sabalang-ir","version":4,` +
		`"bot":{"name":"t","intents":["guilds"]},` +
		`"handlers":[],"commands":[{"name":"test","path":["test"],` +
		`"options":[],"body":` + body + `}],` +
		`"stores":[{"scope":"member","fields":[{"name":"points",` +
		`"has_default":true,"default":0}]}],` +
		`"command_groups":[],"schedules":[],"modals":[],` +
		`"context_menus":[],"prefix_commands":[],"reminders":[],` +
		`"histories":[],"functions":[]}`
	for i, want := range []string{`"text":"1"`, `"text":"2"`} {
		ir, err := parseIR([]byte(irJSON))
		if err != nil {
			t.Fatal(err)
		}
		vm, err := newVM(ir)
		if err != nil {
			t.Fatal(err)
		}
		out := runTestCommand(t, vm)
		if !strings.Contains(out, want) {
			t.Errorf("%d回目のstoreが違います: %s", i+1, out)
		}
	}
	raw, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	var saved map[string]interface{}
	if json.Unmarshal(raw, &saved) != nil {
		t.Errorf("保存ファイルがJSONではありません: %s", raw)
	}
}

// 🧪 添字とcatchの意味論（本体・Python参照実装とそろえる）
func TestIndexAndCatch(t *testing.T) {
	caught := func(body string) string {
		return `{"op":"try","line":1,"has_catch":true,` +
			`"catch_name":"error","body":[` + body + `],` +
			`"catch_body":[{"op":"log","value":` +
			`{"kind":"template","parts":[` +
			`{"kind":"property","name":"message","target":` +
			`{"kind":"var","name":"error"}},"/",` +
			`{"kind":"property","name":"line","target":` +
			`{"kind":"var","name":"error"}}]}}],` +
			`"finally_body":[]}`
	}
	expr := func(value string, line string) string {
		return `{"op":"expr","line":` + line +
			`,"value":` + value + `}`
	}
	idx := func(target, index, line string) string {
		return `{"kind":"index","line":` + line +
			`,"target":` + target + `,"index":` + index + `}`
	}
	lit := func(value string) string {
		return `{"kind":"literal","value":` + value + `}`
	}
	list := `{"kind":"list","items":[` + lit("10") + `,` +
		lit("20") + `]}`
	record := `{"kind":"record","items":[["a",` + lit("1") + `]]}`
	body := `[` + strings.Join([]string{
		// 💡 範囲外・欠けたキー・null対象は日本語エラーで受けられる
		caught(expr(idx(list, lit("5"), "11"), "11")),
		caught(expr(idx(record, lit(`"b"`), "12"), "12")),
		caught(expr(idx(lit("null"), lit("0"), "13"), "13")),
		// 💡 throw文字列・throwレコードはerror.messageへ入る
		caught(`{"op":"throw","line":14,"value":` +
			lit(`"やばい"`) + `}`),
		caught(`{"op":"throw","line":15,"value":` +
			`{"kind":"record","items":[["message",` +
			lit(`"内側"`) + `]]}}`),
		caught(expr(idx(list, lit("0.5"), "16"), "16")),
		caught(expr(idx(record, lit("0"), "17"), "17")),
		caught(expr(idx(lit(`"あい"`), lit("-3"), "18"), "18")),
		// 💡 負の添字は巻き戻し、文字列はコードポイント単位
		`{"op":"log","value":` + idx(list, lit("-1"), "1") + `}`,
		`{"op":"log","value":` +
			idx(lit(`"あ𐮷い"`), lit("1"), "1") + `}`,
	}, ",") + `]`
	out := runTestCommand(t, testVM(t, body))
	for _, want := range []string{
		`"text":"添字 5 は範囲外です（2件）。/11"`,
		`"text":"レコードにキー b がありません。/12"`,
		`"text":"添字を使えるのはリスト・文字列・レコードです。/13"`,
		`"text":"やばい/14"`,
		`"text":"内側/15"`,
		`"text":"添字は整数にしてください。/16"`,
		`"text":"レコードのキーは文字列にしてください。/17"`,
		`"text":"添字 -3 は範囲外です（2件）。/18"`,
		`"text":"20"`,
		`"text":"𐮷"`,
	} {
		if !strings.Contains(out, want) {
			t.Errorf("添字とcatchの結果に %s がありません: %s",
				want, out)
		}
	}
}

// 🧪 dry-runの型付きdummy options・モーダル値・join欠落
func TestDryRunTypedDummyValues(t *testing.T) {
	ctx := dryRunContext()
	command := map[string]interface{}{"options": []interface{}{
		map[string]interface{}{"name": "amount", "type": "number",
			"required": true},
		map[string]interface{}{"name": "fruit", "type": "string",
			"required": true, "choices": []interface{}{
				map[string]interface{}{"value": "apple"}}},
		map[string]interface{}{"name": "target", "type": "member",
			"required": true},
		map[string]interface{}{"name": "file",
			"type": "attachment", "required": true},
		map[string]interface{}{"name": "skip", "type": "number",
			"required": false},
	}}
	options := dryRunOptions(command, ctx)
	if options["amount"] != float64(1) ||
		options["fruit"] != "apple" {
		t.Errorf("型付きdummyが違います: %v", options)
	}
	if obj(options["target"])["mention"] != "@テスト" {
		t.Errorf("member dummyが違います: %v", options["target"])
	}
	if obj(options["file"])["filename"] != "test.png" {
		t.Errorf("attachment dummyが違います: %v", options["file"])
	}
	if _, exists := options["skip"]; exists {
		t.Errorf("任意オプションへdummyを入れています: %v", options)
	}
	modal := map[string]interface{}{"fields": []interface{}{
		map[string]interface{}{"name": "category",
			"kind": "select", "max_values": float64(1),
			"options": []interface{}{map[string]interface{}{
				"value": map[string]interface{}{
					"value": "bug"}}}},
		map[string]interface{}{"name": "assignee",
			"kind": "user_select", "max_values": float64(1)},
	}}
	values := dryRunModalValues(modal, ctx)
	if values["category"] != "bug" {
		t.Errorf("モーダル選択値が違います: %v", values)
	}
	items, ok := listItems(values["category_values"])
	if !ok || len(items) != 1 || items[0] != "bug" {
		t.Errorf("モーダル一覧値が違います: %v", values)
	}
	if obj(values["assignee"])["mention"] != "@テスト" {
		t.Errorf("モーダル担当値が違います: %v", values)
	}
	// 💡 欠けた一覧プロパティのjoinは空、レコード文字列化はJS形
	vm := testVM(t, `[]`)
	joined, handled, err := vm.pureBuiltin(
		"join", []interface{}{nil, ","})
	if !handled || err != nil || joined != "" {
		t.Errorf("join(nil)が違います: %v %v", joined, err)
	}
	if toText(newOrdered("a", float64(1))) != "[object Object]" {
		t.Errorf("レコード文字列化が違います")
	}
}

// 💡 実フィールド size/length/count を優先し、無い場合だけ要素数を返すこと
func TestPropertySizePrecedence(t *testing.T) {
	vm := testVM(t, `[]`)
	att := map[string]interface{}{"size": float64(123456)}
	for i := 0; i < 18; i++ {
		att[fmt.Sprintf("k%d", i)] = float64(i)
	}
	scope := map[string]interface{}{
		"att":         att,
		"with_null":   map[string]interface{}{"size": nil, "a": float64(1)},
		"with_length": map[string]interface{}{"length": float64(42), "a": float64(1)},
		"with_count":  map[string]interface{}{"count": float64(0), "a": float64(1)},
		"plain":       map[string]interface{}{"a": float64(1), "b": float64(2), "c": float64(3)},
		"items":       []interface{}{float64(10), float64(20), float64(30), float64(40)},
		"text":        "あ\U00010b77い",
	}
	prop := func(target, name string) interface{} {
		val, err := vm.expr(map[string]interface{}{
			"kind":   "property",
			"target": map[string]interface{}{"kind": "var", "name": target},
			"name":   name,
		}, scope)
		if err != nil {
			t.Fatalf("%s.%s failed: %v", target, name, err)
		}
		return val
	}
	if got := prop("att", "size"); got != float64(123456) {
		t.Fatalf("att.size = %v, want 123456", got)
	}
	if got := prop("with_null", "size"); got != nil {
		t.Fatalf("with_null.size = %v, want nil", got)
	}
	if got := prop("with_length", "length"); got != float64(42) {
		t.Fatalf("with_length.length = %v, want 42", got)
	}
	if got := prop("with_count", "count"); got != float64(0) {
		t.Fatalf("with_count.count = %v, want 0", got)
	}
	for _, field := range []string{"size", "length", "count"} {
		if got := prop("plain", field); got != float64(3) {
			t.Fatalf("plain.%s = %v, want 3", field, got)
		}
		if got := prop("items", field); got != float64(4) {
			t.Fatalf("items.%s = %v, want 4", field, got)
		}
		if got := prop("text", field); got != float64(3) {
			t.Fatalf("text.%s = %v, want 3", field, got)
		}
	}
}
