// 📌 test / doctor / lsp コマンドの単体テスト
// 💡 Python版（ops.py / lsp.py）と同じ表示・結果になることを固定する
// 🔐 秘密値はダミー文字列だけを使い、表示されないことを確かめる
package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 💡 テスト用Botを一時フォルダへ書く
func writeOpsBot(t *testing.T, source string,
	expectations string) string {
	t.Helper()
	dir := t.TempDir()
	path := filepath.Join(dir, "bot.saba")
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	if expectations != "" {
		expectPath := filepath.Join(dir, "bot.test.json")
		if err := os.WriteFile(expectPath,
			[]byte(expectations), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	return path
}

const opsPingSource = "bot \"pingbot\" {\n  intents guilds\n}\n" +
	"command ping {\n  description \"応答\"\n  reply \"pong\"\n}\n"

// 💡 ping相当は全ケース成功し、期待値も照合される
func TestRunTestsPing(t *testing.T) {
	path := writeOpsBot(t, opsPingSource,
		`{"expect":{"command:ping":["pong"]}}`)
	results := runTestsForFile(path)
	if len(results) != 4 {
		t.Fatalf("ケース数が違います: %d (%v)", len(results), results)
	}
	for _, result := range results {
		if !result.ok {
			t.Errorf("%s が失敗しました: %s",
				result.name, result.detail)
		}
	}
}

// 💡 期待値の不一致と未知キーは失敗になる
func TestRunTestsExpectations(t *testing.T) {
	path := writeOpsBot(t, opsPingSource,
		`{"expect":{"command:ping":["missing"],`+
			`"command:nope":["x"]}}`)
	results := runTestsForFile(path)
	failed := map[string]string{}
	for _, result := range results {
		if !result.ok {
			failed[result.name] = result.detail
		}
	}
	if len(failed) != 2 {
		t.Fatalf("失敗が2件のはずです: %v", results)
	}
	for name, detail := range failed {
		if strings.HasSuffix(name, ":command:ping") &&
			!strings.Contains(detail, "期待した文字列がありません") {
			t.Errorf("不一致の文面が違います: %s", detail)
		}
		if strings.Contains(name, ":expect:command:nope") &&
			!strings.Contains(detail, "対応するテストケース") {
			t.Errorf("未知キーの文面が違います: %s", detail)
		}
	}
}

// 💡 IR未対応プログラムは check 成功・実行ケース失敗になる
// 💡 （Python版との既知差異）
func TestRunTestsIRUnsupported(t *testing.T) {
	results := runTestsForFile("../../examples/messages.saba")
	if len(results) == 0 || !results[0].ok ||
		!strings.HasSuffix(results[0].name, ":check") {
		t.Fatalf("check は成功のはずです: %v", results)
	}
	for _, result := range results[1:] {
		if result.ok ||
			!strings.Contains(result.detail, "中間表現") {
			t.Errorf("IR未対応として失敗するはずです: %v", result)
		}
	}
}

// 💡 doctor は単体バイナリ項目を出し、トークン値を出さない
func TestDoctorSample(t *testing.T) {
	path := writeOpsBot(t, opsPingSource, "")
	checks := runDoctor(path, map[string]string{
		"DISCORD_TOKEN": "dummy-secret-value",
	})
	if len(checks) == 0 || checks[0].name != "単体バイナリ" ||
		checks[0].status != "ok" {
		t.Fatalf("先頭は単体バイナリ項目のはずです: %v", checks)
	}
	for _, check := range checks {
		if strings.Contains(check.message, "dummy-secret-value") {
			t.Errorf("トークン値が表示されています: %v", check)
		}
		if check.name == "Python" || check.name == "discord.py" {
			t.Errorf("Python向け項目が残っています: %v", check)
		}
	}
}

// 💡 doctor はファイルが無ければエラーにする
func TestDoctorMissingFile(t *testing.T) {
	checks := runDoctor(
		filepath.Join(t.TempDir(), "nope.saba"),
		map[string]string{})
	found := false
	for _, check := range checks {
		if check.name == "Botファイル" && check.status == "error" {
			found = true
		}
	}
	if !found {
		t.Errorf("Botファイルのエラーがありません: %v", checks)
	}
}

// 💡 音声Botではサイドカー未設定を警告する
func TestDoctorVoiceSidecar(t *testing.T) {
	checks := runDoctor("../../examples/voice.saba",
		map[string]string{})
	found := false
	for _, check := range checks {
		if check.name == "音声サイドカー" &&
			check.status == "warn" {
			found = true
		}
		if check.name == "PyNaCl" || check.name == "davey" {
			t.Errorf("Python向け項目が残っています: %v", check)
		}
	}
	if !found {
		t.Errorf("音声サイドカーの警告がありません: %v", checks)
	}
}

// 💡 共有storeは保存先未設定をエラーにする
func TestDoctorSharedStore(t *testing.T) {
	checks := runDoctor("../../examples/shared-points.saba",
		map[string]string{})
	found := false
	for _, check := range checks {
		if check.name == "共有store" && check.status == "error" {
			found = true
		}
	}
	if !found {
		t.Errorf("共有storeのエラーがありません: %v", checks)
	}
}

// 💡 LSPフレームを組み立てる
func lspFrame(t *testing.T, message map[string]interface{}) []byte {
	t.Helper()
	body, err := json.Marshal(message)
	if err != nil {
		t.Fatal(err)
	}
	return []byte(fmt.Sprintf(
		"Content-Length: %d\r\n\r\n%s", len(body), body))
}

// 💡 LSPの往復（initialize〜shutdown/exit）
func TestLanguageServerRoundTrip(t *testing.T) {
	source := "bot \"x\" {\n  intents guilds\n}\n" +
		"command ping {\n  description \"応答\"\n" +
		"  reply \"pong\"\n}\n"
	messages := []map[string]interface{}{
		{"jsonrpc": "2.0", "id": 1, "method": "initialize",
			"params": map[string]interface{}{}},
		{"jsonrpc": "2.0", "method": "textDocument/didOpen",
			"params": map[string]interface{}{
				"textDocument": map[string]interface{}{
					"uri":  "file:///tmp/bot.saba",
					"text": source}}},
		{"jsonrpc": "2.0", "id": 2,
			"method": "textDocument/hover",
			"params": map[string]interface{}{
				"textDocument": map[string]interface{}{
					"uri": "file:///tmp/bot.saba"},
				"position": map[string]interface{}{
					"line": 5, "character": 3}}},
		{"jsonrpc": "2.0", "id": 3,
			"method": "textDocument/documentSymbol",
			"params": map[string]interface{}{
				"textDocument": map[string]interface{}{
					"uri": "file:///tmp/bot.saba"}}},
		{"jsonrpc": "2.0", "id": 4, "method": "shutdown",
			"params": map[string]interface{}{}},
		{"jsonrpc": "2.0", "method": "exit"},
	}
	var input bytes.Buffer
	for _, message := range messages {
		input.Write(lspFrame(t, message))
	}
	var output bytes.Buffer
	server := &languageServer{
		reader:    bufio.NewReader(&input),
		writer:    &output,
		documents: map[string]string{},
	}
	if code := server.run(); code != 0 {
		t.Fatalf("終了コードが違います: %d", code)
	}
	text := output.String()
	for _, want := range []string{
		"sabalang-lsp", "publishDiagnostics",
		"reply（文）", "command ping",
	} {
		if !strings.Contains(text, want) {
			t.Errorf("応答に %q がありません: %s", want, text)
		}
	}
}

// 💡 診断はエラー行を0始まりで返す
func TestLSPDiagnostics(t *testing.T) {
	diagnostics := lspDiagnostics(
		"command ping {\n  reply \n}\n", "bot.saba")
	if len(diagnostics) != 1 {
		t.Fatalf("診断が1件のはずです: %v", diagnostics)
	}
	body, err := marshalJSONValue(diagnostics[0])
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(body), `"severity":1`) ||
		!strings.Contains(string(body), `"source":"sabalang"`) {
		t.Errorf("診断の形が違います: %s", body)
	}
}

// 💡 整形とリファレンス検索
func TestFormatAndReference(t *testing.T) {
	formatted := formatSabaSource(
		"command ping{\ndescription \"x\"\nreply \"pong\"\n}\n\n\n",
		2)
	want := "command ping{\n  description \"x\"\n" +
		"  reply \"pong\"\n}\n"
	if formatted != want {
		t.Errorf("整形結果が違います:\n%q\nwant:\n%q",
			formatted, want)
	}
	entries := searchReference("reply", "")
	if len(entries) == 0 || entries[0].name != "reply" {
		t.Errorf("完全一致が先頭に来ていません: %v", entries)
	}
	items := lspCompletionItems("desc")
	found := false
	for _, item := range items {
		body, _ := marshalJSONValue(item)
		if strings.Contains(string(body),
			`"label":"description"`) {
			found = true
		}
	}
	if !found {
		t.Errorf("補完に description がありません: %v", items)
	}
}
