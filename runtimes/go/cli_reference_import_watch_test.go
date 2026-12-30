// 📌 reference / import-store / --watch の単体テスト
// 💡 Python版（cli.py / migrate.py / loader.py）と同じ表示・
// 💡 件数・エラー文面になることを固定する
// 🔐 実Discordへは接続せず、記録用RESTサーバーだけを使う
package main

import (
	"bytes"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// 💡 reference の分類一覧・検索・エラーがPython版と同じ
func TestReferenceCLI(t *testing.T) {
	var stdout, stderr bytes.Buffer
	if code := runReference(nil, &stdout, &stderr); code != 0 {
		t.Fatalf("分類一覧の終了コードが違います: %d", code)
	}
	for _, want := range []string{
		"分類（--kind で絞れます）:\n  CLI: 13 件\n",
		"  組み込み: 220 件\n",
		"例: saba reference reply / saba reference --kind 組み込み\n",
	} {
		if !strings.Contains(stdout.String(), want) {
			t.Errorf("分類一覧に %q がありません:\n%s",
				want, stdout.String())
		}
	}
	stdout.Reset()
	stderr.Reset()
	if code := runReference([]string{"reply"},
		&stdout, &stderr); code != 0 {
		t.Fatalf("reply検索の終了コードが違います: %d", code)
	}
	want := "reply（文）\nコマンドやメッセージへ返信します。\n" +
		"例:\n  reply \"pong\"\n"
	if stdout.String() != want {
		t.Errorf("reply検索の表示が違います:\n%s", stdout.String())
	}
	stdout.Reset()
	stderr.Reset()
	if code := runReference([]string{"--kind", "存在しない"},
		&stdout, &stderr); code != 1 {
		t.Fatalf("知らない分類の終了コードが違います: %d", code)
	}
	if !strings.HasPrefix(stderr.String(),
		"知らない分類 存在しない です。使える分類は CLI、intent、") {
		t.Errorf("知らない分類の文面が違います: %s", stderr.String())
	}
	stdout.Reset()
	stderr.Reset()
	if code := runReference([]string{"zzzqqq"},
		&stdout, &stderr); code != 1 {
		t.Fatalf("見つからない場合の終了コードが違います: %d", code)
	}
	wantErr := "「zzzqqq」に合う項目が見つかりませんでした。" +
		"saba reference だけを実行すると分類の一覧が出ます。\n"
	if stderr.String() != wantErr {
		t.Errorf("見つからない場合の文面が違います: %s",
			stderr.String())
	}
}

// 💡 import-store 用のBotと移行元を一時フォルダへ書く
func writeImportBot(t *testing.T) string {
	t.Helper()
	dir := t.TempDir()
	path := filepath.Join(dir, "bot.saba")
	source := "bot \"impbot\" {\n  intents guilds\n}\n" +
		"store member {\n" +
		"  points: number default 0\n" +
		"  memo: string default \"\"\n" +
		"  vip: boolean default false\n" +
		"  data: dict default {}\n" +
		"  shared_pts: number default 0 shared\n}\n" +
		"store global {\n  total: number default 0\n}\n" +
		"command ping {\n  description \"確認\"\n" +
		"  reply \"pong\"\n}\n"
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

// 💡 移行元ファイルを書く
func writeImportSource(t *testing.T, dir, name, content string) string {
	t.Helper()
	path := filepath.Join(dir, name)
	if err := os.WriteFile(path, []byte(content), 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

// 💡 JSON / CSV の取り込み件数と型寄せがPython版と同じ
func TestImportStoreDryRun(t *testing.T) {
	bot := writeImportBot(t)
	dir := filepath.Dir(bot)
	jsonPath := writeImportSource(t, dir, "data.json",
		`{"member": {"111:222": {"points": 10, "memo": "hi",`+
			` "vip": true}}, "global": {"global": {"total": 5}}}`)
	report, _, err := runImportStore(&importStoreOptions{
		file: bot, source: jsonPath, dryRun: true})
	if err != nil {
		t.Fatal(err)
	}
	if report.total != 4 || report.imported != 4 ||
		report.skippedExisting != 0 ||
		report.fields["member.points"] != 1 {
		t.Errorf("JSON取り込みの件数が違います: %+v", report)
	}
	// 💡 dry-runでは保存先ファイルを作らない
	if _, err := os.Stat(filepath.Join(dir,
		"bot.store.db")); !os.IsNotExist(err) {
		t.Errorf("dry-runで保存先が作られています")
	}
	csvPath := writeImportSource(t, dir, "rows.csv",
		"scope,scope_id,field,value\n"+
			"member,111:333,points,7\n"+
			"member,111:333,vip,yes\n"+
			"member,111:333,data,\"{\"\"a\"\": 1}\"\n")
	report, _, err = runImportStore(&importStoreOptions{
		file: bot, source: csvPath, dryRun: true})
	if err != nil {
		t.Fatal(err)
	}
	if report.total != 3 || report.imported != 3 {
		t.Errorf("CSV取り込みの件数が違います: %+v", report)
	}
	legacyPath := writeImportSource(t, dir, "legacy.csv",
		"user_id,score\n111:444,42\n")
	report, _, err = runImportStore(&importStoreOptions{
		file: bot, source: legacyPath, dryRun: true,
		scope: "member", field: "points",
		idColumn: "user_id", valueColumn: "score"})
	if err != nil {
		t.Fatal(err)
	}
	if report.imported != 1 {
		t.Errorf("既存表CSVの件数が違います: %+v", report)
	}
}

// 💡 取り込みのエラー文面がPython版と同じ
func TestImportStoreErrors(t *testing.T) {
	bot := writeImportBot(t)
	dir := filepath.Dir(bot)
	cases := []struct {
		name, source, want string
	}{
		{"badfield.json",
			`{"member":{"1:2":{"nope":1}}}`,
			"移行元の1件目: member_store に項目 nope がありません。"},
		{"badscope.json",
			`{"guild":{"1":{"points":1}}}`,
			"移行元の1件目: store guild の宣言がありません。"},
		{"badid.json",
			`{"member":{"":{"points":1}}}`,
			"移行元の1件目: scope_id が空です。"},
		{"badtype.json",
			`{"member":{"1:2":{"points":"abc"}}}`,
			"移行元の1件目: store の項目 points は数値に" +
				"してください。"},
		{"shared.json",
			`{"member":{"1:2":{"shared_pts":9}}}`,
			"member.shared_pts は shared の項目です。"},
		{"broken.json", "not json", "を JSON として読めませんでした。"},
	}
	for _, testCase := range cases {
		path := writeImportSource(t, dir, testCase.name,
			testCase.source)
		_, _, err := runImportStore(&importStoreOptions{
			file: bot, source: path, dryRun: true})
		if err == nil ||
			!strings.Contains(err.Error(), testCase.want) {
			t.Errorf("%s のエラーが違います: %v",
				testCase.name, err)
		}
	}
	_, _, err := runImportStore(&importStoreOptions{
		file: bot, source: filepath.Join(dir, "missing.json"),
		dryRun: true})
	if err == nil || !strings.Contains(err.Error(), "がありません。") {
		t.Errorf("移行元なしのエラーが違います: %v", err)
	}
}

// 💡 SQLite保存先への取り込み・既存見送り・上書き・移行元再利用
func TestImportStoreSQLite(t *testing.T) {
	bot := writeImportBot(t)
	dir := filepath.Dir(bot)
	source := writeImportSource(t, dir, "data.json",
		`{"member": {"111:222": {"points": 10}}}`)
	storePath := filepath.Join(dir, "out.db")
	opts := &importStoreOptions{
		file: bot, source: source, store: storePath}
	report, _, err := runImportStore(opts)
	if errors.Is(err, errSQLiteUnavailable) {
		t.Skip("SQLiteが使えないビルドのため飛ばします")
	}
	if err != nil {
		t.Fatal(err)
	}
	if report.imported != 1 {
		t.Fatalf("取り込み件数が違います: %+v", report)
	}
	rows, err := sqliteLoadRows(storePath)
	if err != nil {
		t.Fatal(err)
	}
	if len(rows) != 1 || rows[0].scope != "member" ||
		rows[0].scopeID != "111:222" || rows[0].value != "10" {
		t.Errorf("保存された行が違います: %+v", rows)
	}
	report, _, err = runImportStore(opts)
	if err != nil {
		t.Fatal(err)
	}
	if report.imported != 0 || report.skippedExisting != 1 {
		t.Errorf("既存見送りの件数が違います: %+v", report)
	}
	opts.overwrite = true
	report, _, err = runImportStore(opts)
	if err != nil {
		t.Fatal(err)
	}
	if report.imported != 1 {
		t.Errorf("上書きの件数が違います: %+v", report)
	}
	// 💡 保存先DB自体を移行元として読み直せる（sabalang_store表）
	report, _, err = runImportStore(&importStoreOptions{
		file: bot, source: storePath, dryRun: true})
	if err != nil {
		t.Fatal(err)
	}
	if report.total != 1 || report.imported != 1 {
		t.Errorf("SQLite移行元の件数が違います: %+v", report)
	}
}

// 💡 ファイルを書き換えて更新時刻を進める
func rewriteSource(t *testing.T, path, content string) {
	t.Helper()
	if err := os.WriteFile(path, []byte(content), 0o644); err != nil {
		t.Fatal(err)
	}
	future := time.Now().Add(2 * time.Second)
	if err := os.Chtimes(path, future, future); err != nil {
		t.Fatal(err)
	}
}

// 💡 watch: import先の変更検知・壊れた版の不採用・intents変更の拒否
func TestProgramReloader(t *testing.T) {
	dir := t.TempDir()
	parts := filepath.Join(dir, "parts.saba")
	entry := filepath.Join(dir, "bot.saba")
	rewriteSource(t, parts,
		"command ping {\n  description \"応答\"\n"+
			"  reply \"pong\"\n}\n")
	rewriteSource(t, entry,
		"bot \"watchbot\" {\n  intents guilds\n}\n"+
			"import \"parts.saba\"\n")
	program, err := loadAndCheck(entry)
	if err != nil {
		t.Fatal(err)
	}
	reloader := newProgramReloader(entry, program)
	candidate, err := reloader.checkChanged()
	if err != nil || candidate != nil {
		t.Fatalf("変更なしで候補が返りました: %v %v", candidate, err)
	}
	// 💡 import先だけの変更も検知する
	rewriteSource(t, parts,
		"command ping {\n  description \"応答\"\n"+
			"  reply \"pong2\"\n}\n")
	candidate, err = reloader.checkChanged()
	if err != nil || candidate == nil {
		t.Fatalf("import先の変更を検知できません: %v", err)
	}
	// 💡 壊れた版はエラーになり、既読後は繰り返さない
	rewriteSource(t, parts, "command ping {\n")
	if _, err := reloader.checkChanged(); err == nil {
		t.Fatal("壊れた版が採用されました")
	}
	reloader.markSeen()
	candidate, err = reloader.checkChanged()
	if err != nil || candidate != nil {
		t.Fatalf("壊れた版のエラーが繰り返されています: %v", err)
	}
	// 💡 直せば再び検知する
	rewriteSource(t, parts,
		"command ping {\n  description \"応答\"\n"+
			"  reply \"pong3\"\n}\n")
	candidate, err = reloader.checkChanged()
	if err != nil || candidate == nil {
		t.Fatalf("修正後の変更を検知できません: %v", err)
	}
	// 💡 intents の変更はホットリロードできない
	rewriteSource(t, entry,
		"bot \"watchbot\" {\n  intents guilds, guild_messages\n}\n"+
			"import \"parts.saba\"\n")
	if _, err := reloader.checkChanged(); err == nil ||
		!strings.Contains(err.Error(),
			"ホットリロードできません") {
		t.Fatalf("intents変更が拒否されませんでした: %v", err)
	}
}

// 💡 watch採用: 新コマンド登録とstore状態の引き継ぎ
func TestAdoptReloaded(t *testing.T) {
	t.Setenv("SABA_IR_STORE_PATH", "")
	t.Setenv("SABA_SHARED_STORE_PATH", "")
	client, requests := testDiscord(t, testIRJSON)
	client.readyDone = true
	client.watch = &watchConfig{entry: "bot.saba"}
	client.vm.storeData["global"] = map[string]interface{}{
		"total": float64(7)}
	dir := t.TempDir()
	entry := filepath.Join(dir, "bot.saba")
	rewriteSource(t, entry,
		"bot \"watchbot\" {\n  intents guilds\n}\n"+
			"store global {\n  total: number default 0\n}\n"+
			"command hello {\n  description \"挨拶\"\n"+
			"  reply \"こんにちは\"\n}\n"+
			"schedule tick {\n  every 1 hours\n  global\n"+
			"  log \"tick\"\n}\n")
	candidate, err := loadAndCheck(entry)
	if err != nil {
		t.Fatal(err)
	}
	if err := client.adoptReloaded(candidate); err != nil {
		t.Fatal(err)
	}
	defer client.restartSchedules()
	if len(client.ir.Commands) != 1 ||
		str(client.ir.Commands[0], "name") != "hello" {
		t.Errorf("新版のコマンドへ切り替わっていません: %+v",
			client.ir.Commands)
	}
	bucket := obj(client.vm.storeData["global"])
	if bucket == nil || bucket["total"] != float64(7) {
		t.Errorf("store状態が引き継がれていません: %v",
			client.vm.storeData)
	}
	registered := false
	for _, request := range *requests {
		if request.method == "PUT" &&
			strings.HasSuffix(request.path, "/commands") &&
			strings.Contains(request.raw, "hello") {
			registered = true
		}
	}
	if !registered {
		t.Errorf("新コマンドが登録されていません: %+v", *requests)
	}
	if !client.schedulesOn {
		t.Errorf("scheduleが張り直されていません")
	}
}
