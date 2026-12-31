// 📌 再コンパイル（単体バイナリ版）のテスト
package main

import (
	"bytes"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"testing"
)

// 💡 テスト用 .saba を書いて読み込む
func recompileTestProgram(t *testing.T) (*pyNode, string) {
	t.Helper()
	dir := t.TempDir()
	path := filepath.Join(dir, "bot.saba")
	source := "bot \"testbot\" {\n  intents guilds\n}\n\n" +
		"command ping {\n" +
		"  description \"応答速度を確認します\"\n" +
		"  reply \"pong\"\n}\n"
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	program, err := loadAndCheck(path)
	if err != nil {
		t.Fatal(err)
	}
	return program, dir
}

// 🧪 別名と未知ターゲットの案内
func TestRecompileNormalizeTarget(t *testing.T) {
	for text, want := range map[string]string{
		"ts": "typescript", "C#": "csharp", "py": "python",
		"Go": "go", "rs": "rust", "js": "node",
	} {
		got, err := normalizeRecompileTarget(text)
		if err != nil || got != want {
			t.Fatalf("%s: got %q err %v", text, got, err)
		}
	}
	_, err := normalizeRecompileTarget("ruby")
	if err == nil ||
		!strings.Contains(err.Error(), "対応していません") ||
		!strings.Contains(err.Error(), "--to") {
		t.Fatalf("ruby: %v", err)
	}
	_, err = normalizeRecompileTarget("pythn")
	if err == nil ||
		!strings.Contains(err.Error(), "もしかして python") {
		t.Fatalf("pythn: %v", err)
	}
}

// 🧪 7言語すべてで生成でき、宣言の見出しが入る
func TestRecompileAllTargets(t *testing.T) {
	program, _ := recompileTestProgram(t)
	for _, target := range recompileTargets {
		out := filepath.Join(t.TempDir(), target)
		written, err := recompileProgram(
			program, "bot.saba", target, out, false)
		if err != nil {
			t.Fatalf("%s: %v", target, err)
		}
		if written[len(written)-1] != "README.md" {
			t.Fatalf("%s: written %v", target, written)
		}
		readme, err := os.ReadFile(
			filepath.Join(out, "README.md"))
		if err != nil {
			t.Fatal(err)
		}
		for _, want := range []string{
			"DISCORD_TOKEN", "command /ping", "安全機構",
			"Bot: testbot",
		} {
			if !strings.Contains(string(readme), want) {
				t.Fatalf("%s READMEに %q がありません:\n%s",
					target, want, readme)
			}
		}
		for _, rel := range written {
			info, err := os.Stat(filepath.Join(
				out, filepath.FromSlash(rel)))
			if err != nil || info.Size() == 0 {
				t.Fatalf("%s: %s が生成されていません",
					target, rel)
			}
		}
	}
}

// 🧪 生成物の入口にIRと安全機構の見出しが入る
func TestRecompileGeneratedEntries(t *testing.T) {
	program, _ := recompileTestProgram(t)
	cases := map[string]struct {
		file string
		want []string
	}{
		"python": {"bot.py", []string{
			"SOURCE_FILES", "PROGRAM_IR_JSON", "testbot"}},
		"node": {"bot.mjs", []string{
			"programIr", "saba-vm.mjs"}},
		"typescript": {"src/bot.ts", []string{
			"programIrJson", "parseIr"}},
		"go": {"program.go", []string{
			"const embeddedIR", "testbot"}},
		"csharp": {"Embedded.cs", []string{
			"EmbeddedIr", "testbot"}},
		"java": {"Bot.java", []string{
			"PROGRAM_IR", "SabaVm.runEmbedded"}},
		"rust": {"src/program.rs", []string{
			"PROGRAM_IR", "testbot"}},
	}
	for target, testCase := range cases {
		out := filepath.Join(t.TempDir(), target)
		if _, err := recompileProgram(
			program, "bot.saba", target, out, false); err != nil {
			t.Fatalf("%s: %v", target, err)
		}
		body, err := os.ReadFile(filepath.Join(
			out, filepath.FromSlash(testCase.file)))
		if err != nil {
			t.Fatal(err)
		}
		for _, want := range testCase.want {
			if !strings.Contains(string(body), want) {
				t.Fatalf("%s %s に %q がありません",
					target, testCase.file, want)
			}
		}
		if !strings.Contains(string(body), "命令数上限10000") {
			t.Fatalf("%s: 安全機構の見出しがありません", target)
		}
	}
	// 💡 Rust生成物では include 先が1つ上の階層になる
	out := filepath.Join(t.TempDir(), "rust")
	if _, err := recompileProgram(
		program, "bot.saba", "rust", out, false); err != nil {
		t.Fatal(err)
	}
	mainRS, err := os.ReadFile(
		filepath.Join(out, "src", "main.rs"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(mainRS),
		`include!("../main.rs");`) {
		t.Fatal("rust src/main.rs の include 先が直っていません")
	}
}

// 🧪 空でない出力先は拒否し、--force で上書きできる
func TestRecompileNonemptyOutDir(t *testing.T) {
	program, _ := recompileTestProgram(t)
	out := filepath.Join(t.TempDir(), "out")
	if err := os.MkdirAll(out, 0o755); err != nil {
		t.Fatal(err)
	}
	keep := filepath.Join(out, "keep.txt")
	if err := os.WriteFile(keep, []byte("x"), 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := recompileProgram(
		program, "bot.saba", "node", out, false)
	if err == nil ||
		!strings.Contains(err.Error(), "--force") {
		t.Fatalf("nonempty: %v", err)
	}
	if _, err := os.Stat(keep); err != nil {
		t.Fatal("元のファイルが消えています")
	}
	if _, err := recompileProgram(
		program, "bot.saba", "node", out, true); err != nil {
		t.Fatalf("force: %v", err)
	}
}

// 🧪 埋め込みテンプレートがリポジトリの実ファイルと一致する
// 💡 （再生成忘れの検出。生成物の中では実ファイルが無いため飛ばす）
func TestRecompileTemplatesMatchRepository(t *testing.T) {
	source := recompileTemplatesSource{}
	checked := 0
	for rel := range recompileTemplates {
		raw, err := os.ReadFile(filepath.Join(
			"..", filepath.FromSlash(rel)))
		if err != nil {
			continue
		}
		embedded, err := source.read(rel)
		if err != nil {
			t.Fatalf("%s: %v", rel, err)
		}
		if !bytes.Equal(raw, embedded) {
			t.Fatalf("%s: 埋め込みが古いです。"+
				"python3 runtimes/go/gen/recompile_templates.py "+
				"で再生成してください", rel)
		}
		checked++
	}
	if checked == 0 {
		t.Skip("リポジトリ配置ではないため照合を飛ばします")
	}
	if checked != len(recompileTemplates) {
		t.Fatalf("照合できたのは %d/%d 件です",
			checked, len(recompileTemplates))
	}
}

// 🧪 Go対象は自身のソース全部（テストとembedded.goを除く）を写す
func TestRecompileGoSourcesEmbedded(t *testing.T) {
	entries, err := recompileGoSources.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	embedded := []string{}
	for _, entry := range entries {
		embedded = append(embedded, entry.Name())
	}
	sort.Strings(embedded)
	// 💡 リポジトリ配置では実ファイル一覧と一致するはず
	paths, err := filepath.Glob("*.go")
	if err != nil || len(paths) == 0 {
		t.Skip("リポジトリ配置ではないため照合を飛ばします")
	}
	want := append(append([]string{}, paths...), "go.mod")
	sort.Strings(want)
	if strings.Join(embedded, ",") != strings.Join(want, ",") {
		t.Fatalf("埋め込み %v != 実ファイル %v", embedded, want)
	}
}
