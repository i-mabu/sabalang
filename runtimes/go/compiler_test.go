// 📌 コンパイラ移植の単体テスト
// 💡 Python版コンパイラ関連テストのうち、check / compile の
// 💡 振る舞いをGo側でも固定する。examples全件のIR一致は
// 💡 CIでPython版出力とdiffして確かめる
package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 💡 テスト用ソースを一時ファイルへ書いて読み込む
func loadTestSource(t *testing.T, source string) (*pyNode, error) {
	t.Helper()
	path := filepath.Join(t.TempDir(), "bot.saba")
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	return loadAndCheck(path)
}

// 💡 examples全件が検査を通り、IR化できるものは実行系が読める
func TestCompileExamples(t *testing.T) {
	// 💡 IR未対応の2件はPython版と同じエラーで止まる
	irUnsupported := map[string]bool{
		"messages.saba": true,
		"phase20.saba":  true,
	}
	paths, err := filepath.Glob("../../examples/*.saba")
	if err != nil || len(paths) == 0 {
		t.Fatalf("examplesが見つかりません: %v", err)
	}
	for _, path := range paths {
		name := filepath.Base(path)
		program, err := loadAndCheck(path)
		if err != nil {
			t.Errorf("%s: 検査エラー: %v", name, err)
			continue
		}
		text, err := compileToIR(program)
		if irUnsupported[name] {
			if err == nil {
				t.Errorf("%s: IR未対応エラーになるはずです", name)
			}
			continue
		}
		if err != nil {
			t.Errorf("%s: コンパイルエラー: %v", name, err)
			continue
		}
		if _, err := parseIR([]byte(text)); err != nil {
			t.Errorf("%s: 生成IRを実行系が読めません: %v", name, err)
		}
	}
}

// 💡 pingサンプルのIRの中身
func TestCompilePing(t *testing.T) {
	program, err := loadAndCheck("../../examples/ping.saba")
	if err != nil {
		t.Fatal(err)
	}
	text, err := compileToIR(program)
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`"format": "sabalang-ir"`,
		`"name": "pingbot"`,
		`"name": "ping"`,
		`"name": "echo"`,
	} {
		if !strings.Contains(text, want) {
			t.Errorf("IRに %s がありません", want)
		}
	}
	// 💡 Python版 json.dumps(indent=2) と同じ字下げ
	if !strings.HasPrefix(text, "{\n  \"format\":") {
		t.Errorf("IRの字下げがPython版と違います: %.40s", text)
	}
}

// 💡 不正プログラムはPython版と同じ日本語エラーで止まる
func TestCheckErrors(t *testing.T) {
	cases := []struct {
		name   string
		source string
		want   string
	}{
		{"botなし", `command ping { description "x" reply "y" }`,
			"bot 宣言が必要です"},
		{"intent打ち間違い",
			`bot "a" { intents guild_messagess }`,
			"もしかして guild_messages ですか"},
		{"コマンド重複",
			"bot \"a\" { intents guilds }\n" +
				"command ping { description \"x\" reply \"y\" }\n" +
				"command ping { description \"x\" reply \"y\" }",
			"重なっています"},
		{"知らない変数",
			"bot \"a\" { intents guilds }\n" +
				"command ping { description \"x\" reply unknown_var }",
			"unknown_var"},
		{"予約語",
			"bot \"a\" { intents guilds }\n" +
				"command ping { description \"x\" let reply = 1 }",
			"予約語"},
		{"文字列未閉じ", `bot "a { intents guilds }`,
			"文字列が閉じていません"},
		{"知らないtimezone",
			`bot "a" { intents guilds timezone "Asia/Tokio" }`,
			"もしかして Asia/Tokyo ですか"},
	}
	for _, tc := range cases {
		_, err := loadTestSource(t, tc.source)
		if err == nil {
			t.Errorf("%s: エラーになるはずです", tc.name)
			continue
		}
		if !strings.Contains(err.Error(), tc.want) {
			t.Errorf("%s: エラー %q に %q がありません",
				tc.name, err.Error(), tc.want)
		}
	}
}

// 💡 import で別ファイルの宣言を取り込める
func TestImportMerge(t *testing.T) {
	dir := t.TempDir()
	if err := os.MkdirAll(filepath.Join(dir, "parts"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "parts", "extra.saba"),
		[]byte("command extra { description \"追加\" reply \"extra\" }\n"),
		0o644); err != nil {
		t.Fatal(err)
	}
	entry := filepath.Join(dir, "bot.saba")
	source := "bot \"a\" { intents guilds }\n" +
		"import \"parts/extra.saba\"\n" +
		"command ping { description \"x\" reply \"y\" }\n"
	if err := os.WriteFile(entry, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	program, err := loadAndCheck(entry)
	if err != nil {
		t.Fatal(err)
	}
	commands := pyProgramCommands(program, true).(*pyList)
	if len(commands.items) != 2 {
		t.Errorf("コマンドは2件のはずです: %d", len(commands.items))
	}
	if got := len(pyIter(program.fields["source_files"])); got != 2 {
		t.Errorf("ファイルは2件のはずです: %d", got)
	}
}

// 💡 フォルダ外への import は拒否する
func TestImportEscapeRejected(t *testing.T) {
	_, err := loadTestSource(t,
		"bot \"a\" { intents guilds }\nimport \"../outside.saba\"")
	if err == nil || !strings.Contains(err.Error(), "フォルダ配下") {
		t.Errorf("フォルダ外importは拒否されるはずです: %v", err)
	}
}
