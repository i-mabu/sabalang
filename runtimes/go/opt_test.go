// 🧪 最適化経路の意味論一致テスト
package main

import (
	"bytes"
	"encoding/json"
	"math"
	"testing"
	"unicode/utf8"
)

func TestWriteJSONStringMatchesEncodingJSON(t *testing.T) {
	samples := []string{
		"",
		"hello",
		"日本語テスト🚀",
		`<script>&"test"\line1` + "\nline2\r\ntab\there",
		"sep\u2028and\u2029end",
		string([]byte{0x00, 0x01, 0x0b, 0x1f, 0x20, 0x7f}),
		"no-escape-<tag>-&-value",
	}
	for b := 0; b < 128; b++ {
		if b == '\b' || b == '\f' {
			continue
		}
		samples = append(samples, string([]byte{byte(b)}))
	}
	// 💡 \b・\f は Node.js の JSON.stringify（およびGo 1.25+のencoding/json）と一致させる
	var bf bytes.Buffer
	if err := writeJSONString(&bf, "\b\f"); err != nil {
		t.Fatalf("writeJSONString(\\b\\f) error: %v", err)
	}
	if got := bf.String(); got != `"\b\f"` {
		t.Fatalf("writeJSONString(\\b\\f) = %q, want %q", got, `"\b\f"`)
	}
	for _, s := range samples {
		var got bytes.Buffer
		if err := writeJSONString(&got, s); err != nil {
			t.Fatalf("writeJSONString(%q) error: %v", s, err)
		}
		var want bytes.Buffer
		enc := json.NewEncoder(&want)
		enc.SetEscapeHTML(false)
		if err := enc.Encode(s); err != nil {
			t.Fatalf("json.Encode(%q) error: %v", s, err)
		}
		wantBytes := bytes.TrimRight(want.Bytes(), "\n")
		if !bytes.Equal(got.Bytes(), wantBytes) {
			t.Fatalf("writeJSONString(%q) = %q, want %q",
				s, got.Bytes(), wantBytes)
		}
	}
	// 💡 不正なUTF-8はGoの版により \ufffd 表記と生の置換文字が分かれるため復号結果で一致を確認
	invalid := string([]byte{'a', 0xff, 'b', 0xc3, 0x28, 'c', 0xe2, 0x80})
	var gotInvalid bytes.Buffer
	if err := writeJSONString(&gotInvalid, invalid); err != nil {
		t.Fatalf("writeJSONString(invalid) error: %v", err)
	}
	var decodedGot, decodedWant string
	if err := json.Unmarshal(gotInvalid.Bytes(), &decodedGot); err != nil {
		t.Fatalf("unmarshal gotInvalid error: %v", err)
	}
	var wantInvalid bytes.Buffer
	enc := json.NewEncoder(&wantInvalid)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(invalid); err != nil {
		t.Fatalf("json.Encode(invalid) error: %v", err)
	}
	if err := json.Unmarshal(bytes.TrimRight(wantInvalid.Bytes(), "\n"), &decodedWant); err != nil {
		t.Fatalf("unmarshal wantInvalid error: %v", err)
	}
	if decodedGot != decodedWant || !utf8.ValidString(decodedGot) {
		t.Fatalf("decoded invalid UTF-8 = %q, want %q", decodedGot, decodedWant)
	}
}

func TestJSNumberTextEdgeCases(t *testing.T) {
	cases := []struct {
		in   float64
		want string
	}{
		{0, "0"},
		{math.Copysign(0, -1), "0"},
		{1, "1"},
		{-1, "-1"},
		{42.0, "42"},
		{9007199254740992, "9007199254740992"},
		{-9007199254740992, "-9007199254740992"},
		{1.5, "1.5"},
		{-0.25, "-0.25"},
		{1e-6, "0.000001"},
		{1e-7, "1e-7"},
		{1e20, "100000000000000000000"},
		{1e21, "1e+21"},
		{math.NaN(), "NaN"},
		{math.Inf(1), "Infinity"},
		{math.Inf(-1), "-Infinity"},
	}
	for _, tc := range cases {
		if got := jsNumberText(tc.in); got != tc.want {
			t.Fatalf("jsNumberText(%v) = %q, want %q",
				tc.in, got, tc.want)
		}
	}
}

func TestNeutralize(t *testing.T) {
	cases := []struct {
		text  string
		allow []interface{}
		want  string
	}{
		{"plain text", nil, "plain text"},
		{"hi @everyone and @here", nil, "hi @ everyone and @ here"},
		{"hi @everyone and @here", []interface{}{"here"}, "hi @ everyone and @here"},
		{"hi @everyone and @here", []interface{}{"everyone"}, "hi @everyone and @here"},
		{"user@example.com", nil, "user@example.com"},
	}
	for _, tc := range cases {
		var got string
		if tc.allow == nil {
			got = neutralize(tc.text)
		} else {
			got = neutralize(tc.text, tc.allow)
		}
		if got != tc.want {
			t.Fatalf("neutralize(%q, %v) = %q, want %q",
				tc.text, tc.allow, got, tc.want)
		}
	}
}

func TestOrderedAndSliceMarshalJSON(t *testing.T) {
	o := newOrdered(
		"z", 1,
		"a", []string{"x", "<y>", "line\n"},
		"nested", []*ordered{newOrdered("k", int64(42), "u", uint64(99))},
		"empty_ordered", []*ordered(nil),
		"empty_str", []string(nil),
		"flag", true,
		"num", float64(3.0),
	)
	got, err := o.MarshalJSON()
	if err != nil {
		t.Fatalf("MarshalJSON error: %v", err)
	}
	want := `{"z":1,"a":["x","<y>","line\n"],"nested":[{"k":42,"u":99}],"empty_ordered":[],"empty_str":[],"flag":true,"num":3}`
	if string(got) != want {
		t.Fatalf("MarshalJSON() = %s, want %s", got, want)
	}
}

func TestMentionID(t *testing.T) {
	cases := []struct {
		token string
		kind  string
		id    string
		ok    bool
	}{
		{"<@12345>", "", "12345", true},
		{"<@!12345>", "", "12345", true},
		{"<@&67890>", "&", "67890", true},
		{"<#112233>", "#", "112233", true},
		{"<@>", "", "", false},
		{"<@!>", "", "", false},
		{"<@&>", "&", "", false},
		{"<#>", "#", "", false},
		{"<@12a45>", "", "", false},
		{"<@&12345>", "", "", false},
		{"<#12345>", "&", "", false},
		{"12345", "", "", false},
		{">", "", "", false},
		{"", "#", "", false},
	}
	for _, tc := range cases {
		id, ok := mentionID(tc.token, tc.kind)
		if id != tc.id || ok != tc.ok {
			t.Fatalf("mentionID(%q, %q) = (%q, %v), want (%q, %v)",
				tc.token, tc.kind, id, ok, tc.id, tc.ok)
		}
	}
}

func TestCommandNoticeDoesNotMutatePermissionsBackingArray(t *testing.T) {
	backing := make([]interface{}, 1, 4)
	backing[0] = "send_messages"
	backing[1:4][0] = "SENTINEL"
	cmd := map[string]interface{}{
		"name":            "mod",
		"path":            []interface{}{"mod"},
		"kind":            "slash",
		"permissions":     backing,
		"bot_permissions": []interface{}{"manage_messages"},
		"_restricted":     true,
	}
	ir := &IR{
		Format: "sabalang-ir", Version: 4,
		Bot:      map[string]interface{}{"name": "test"},
		Commands: []map[string]interface{}{cmd},
	}
	vm, err := newVM(ir)
	if err != nil {
		t.Fatal(err)
	}
	client := newDiscordClient(ir, vm, "dummy")
	actor := actorContext{
		userID:         "2",
		guildID:        "1",
		channelID:      "3",
		context:        "guild",
		permissions:    "2048", // 💡 send_messages
		hasPerms:       true,
		botPermissions: "10240", // 💡 send_messages | manage_messages
		hasBotPerms:    true,
	}
	if notice := client.commandNotice(cmd, actor); notice != "" {
		t.Fatalf("unexpected notice: %q", notice)
	}
	if backing[:4][1] != "SENTINEL" {
		t.Fatalf("permissions backing array was mutated: %v", backing[:4])
	}
}
