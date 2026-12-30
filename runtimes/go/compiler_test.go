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

// 💡 examples全件が検査を通り、IR化できて実行系が読める
// 💡 （layout・外部コマンド・メディアもIR対応済み）
func TestCompileExamples(t *testing.T) {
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

// 🧪 大きい文字列の添字・スライス・長さ（位置表キャッシュ経由）
func TestLargeStringIndexSlice(t *testing.T) {
	text := strings.Repeat("あいうえおabc", 200)
	if got := pyLen(text); got != 1600 {
		t.Errorf("長さが違います: %d", got)
	}
	if got := pyIndex(text, int64(0)); got != "あ" {
		t.Errorf("先頭が違います: %v", got)
	}
	if got := pyIndex(text, int64(-1)); got != "c" {
		t.Errorf("末尾が違います: %v", got)
	}
	if got := pySlice(text, int64(3), int64(8), nil); got != "えおabc" {
		t.Errorf("スライスが違います: %v", got)
	}
	if got := pySlice(text, nil, nil, int64(-1)); got !=
		strings.Repeat("cbaおえういあ", 200) {
		t.Errorf("逆順スライスが違います")
	}
	if got := pySlice(text, int64(5000), nil, nil); got != "" {
		t.Errorf("範囲外スライスは空のはずです: %v", got)
	}
	// 💡 別の大きい文字列へ切り替えても混ざらない
	other := strings.Repeat("xyz", 300)
	if got := pyIndex(other, int64(899)); got != "z" {
		t.Errorf("切り替え後の添字が違います: %v", got)
	}
	if got := pyIndex(text, int64(1)); got != "い" {
		t.Errorf("戻した後の添字が違います: %v", got)
	}
}

// 🧪 小さい辞書・集合からmapへ切り替わっても意味が変わらない
func TestSmallDictSetGrowth(t *testing.T) {
	dict := newPyDict()
	set := &pySet{}
	for i := int64(0); i < 100; i++ {
		dict.set(i, i*2)
		set.add(i)
		set.add(i)
	}
	if got := pyLen(dict); got != 100 {
		t.Errorf("辞書の件数が違います: %d", got)
	}
	if value, ok := dict.get(int64(57)); !ok || value != int64(114) {
		t.Errorf("辞書の値が違います: %v %v", value, ok)
	}
	dict.set(int64(57), "上書き")
	if value, _ := dict.get(int64(57)); value != "上書き" {
		t.Errorf("上書きできていません: %v", value)
	}
	dict.del(int64(57))
	if _, ok := dict.get(int64(57)); ok {
		t.Errorf("削除できていません")
	}
	if value, ok := dict.get(int64(58)); !ok || value != int64(116) {
		t.Errorf("削除後の値が違います: %v %v", value, ok)
	}
	if got := pyLen(set); got != 100 {
		t.Errorf("集合の件数が違います: %d", got)
	}
	if !set.has(int64(99)) || set.has(int64(100)) {
		t.Errorf("集合の判定が違います")
	}
	// 💡 数値と真偽値は同じキーとして扱う
	small := newPyDict()
	small.set(true, "真")
	if value, ok := small.get(int64(1)); !ok || value != "真" {
		t.Errorf("真偽値キーの同一視が違います: %v %v", value, ok)
	}
}

// 🧪 メソッド直接実行の受け手違いは通常経路へ戻る
func TestFastCallFallback(t *testing.T) {
	list := &pyList{}
	pyAppend(list, int64(1))
	pyExtend(list, &pyTuple{items: []interface{}{int64(2)}})
	if got := pyLen(list); got != 2 {
		t.Errorf("リストの件数が違います: %d", got)
	}
	if got := pyDictGet(&pyDict{}, "無い", "既定"); got != "既定" {
		t.Errorf("辞書getの既定値が違います: %v", got)
	}
	if got := pyStrip("  x  ", nil, 0); got != "x" {
		t.Errorf("stripが違います: %v", got)
	}
	if got := pyStrPred("123", 0); got != true {
		t.Errorf("isdigitが違います: %v", got)
	}
	if got := pyPop(list, 0, nil, nil); got != int64(2) {
		t.Errorf("popが違います: %v", got)
	}
}
