// 📌 new / format / sync / run dry-run表示の単体テスト
// 💡 Python版 cli.py・ops.py・formatter.py の文面と生成物を固定する
package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 💡 テンプレート3種の生成ファイル一式と版の埋め込み
func TestProjectFiles(t *testing.T) {
	for _, template := range templateNames {
		files := projectFiles("my-bot", template)
		if len(files) != 8 {
			t.Fatalf("%s: 生成ファイルは8件のはずです: %d",
				template, len(files))
		}
		byName := map[string]string{}
		for _, pair := range files {
			byName[pair[0]] = pair[1]
			if strings.Contains(pair[1], "{name}") ||
				strings.Contains(pair[1], "{version}") {
				t.Errorf("%s %s: 置き換え残りがあります",
					template, pair[0])
			}
		}
		if !strings.Contains(byName["bot.saba"], `bot "my-bot"`) {
			t.Errorf("%s: bot.sabaに名前が入っていません", template)
		}
		if !strings.Contains(byName["Dockerfile"], "@v"+sabaVersion) {
			t.Errorf("%s: Dockerfileの版が sabaVersion と違います",
				template)
		}
		if !strings.HasSuffix(byName["bot.test.json"], "\n") {
			t.Errorf("%s: bot.test.jsonは改行で終わるはずです", template)
		}
	}
}

// 💡 整形はformatter.pyと同じ結果になる
func TestFormatSource(t *testing.T) {
	source := "bot \"x\" {\r\nintents guilds\r\n}\r\n\r\n\r\n" +
		"on ready {\nlog \"hi\"   \nif true {\nlog \"a {b}\"\n}\n}\n"
	formatted, err := formatSource(source, 2)
	if err != nil {
		t.Fatal(err)
	}
	want := "bot \"x\" {\n  intents guilds\n}\n\non ready {\n" +
		"  log \"hi\"\n  if true {\n    log \"a {b}\"\n  }\n}\n"
	if formatted != want {
		t.Errorf("整形結果が違います:\n%q\n%q", formatted, want)
	}
	if _, err := formatSource(source, 0); err == nil ||
		!strings.Contains(err.Error(), "indent_size は1以上") {
		t.Errorf("indent 0 はエラーのはずです: %v", err)
	}
	empty, err := formatSource("\n\n", 2)
	if err != nil || empty != "" {
		t.Errorf("空ソースは空のはずです: %q %v", empty, err)
	}
}

// 💡 run引数の読み取り（値付き・=形式・複数option）
func TestParseRunArgs(t *testing.T) {
	opts, code := parseRunArgs([]string{
		"--dry-run", "bot.saba", "--message=おはよう",
		"--command", "echo", "--option", "text=やあ",
		"--option=quiet=true", "--dm"})
	if opts == nil {
		t.Fatalf("引数を読めませんでした: %d", code)
	}
	if !opts.dryRun || !opts.dm || opts.file != "bot.saba" ||
		*opts.message != "おはよう" || *opts.command != "echo" ||
		len(opts.options) != 2 {
		t.Errorf("引数の読み取りが違います: %+v", opts)
	}
	if bad, _ := parseRunArgs([]string{
		"bot.saba", "--bogus"}); bad != nil {
		t.Error("知らない引数はエラーのはずです")
	}
	if bad, _ := parseRunArgs([]string{
		"bot.saba", "--install", "bogus"}); bad != nil {
		t.Error("--install の不正値はエラーのはずです")
	}
}

// 💡 newは空でないフォルダを上書きしない（--forceで上書きする）
func TestCliNewExisting(t *testing.T) {
	dir := t.TempDir()
	previous, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = os.Chdir(previous) }()
	if err := os.Chdir(dir); err != nil {
		t.Fatal(err)
	}
	if err := os.MkdirAll("my-bot", 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join("my-bot", "keep.txt"),
		[]byte("keep"), 0o644); err != nil {
		t.Fatal(err)
	}
	if code := cliNew([]string{"my-bot"}); code != 1 {
		t.Errorf("空でないフォルダは終了コード1のはずです: %d", code)
	}
	if code := cliNew([]string{"my-bot", "--force"}); code != 0 {
		t.Errorf("--force は成功するはずです: %d", code)
	}
	if _, err := os.Stat(filepath.Join(
		"my-bot", "bot.saba")); err != nil {
		t.Errorf("bot.sabaが生成されていません: %v", err)
	}
	if code := cliNew([]string{"BadName"}); code != 1 {
		t.Errorf("不正な名前は終了コード1のはずです: %d", code)
	}
	if code := cliNew([]string{
		"ok-bot", "--template", "bogus"}); code != 1 {
		t.Errorf("知らないテンプレートは終了コード1のはずです: %d", code)
	}
}
