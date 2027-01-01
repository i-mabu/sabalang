// 📌 単体バイナリのCLI（check / compile / run）
// 💡 .saba の読み込み（import解決）はPython版 loader.py と同じ
// 💡 安全側の既定値で、検査とIR生成は移植したコンパイラが担う
// 💡 実行は既存のGo実行系（dry-run＋Discord実接続）へ渡す
package main

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime/debug"
	"strings"
	"sync/atomic"
	"unicode/utf8"
)

// 💡 版番号。リリース時はタグから -ldflags で上書きする
var sabaVersion = "0.39.2"

// 📌 import の上限（loader.py と同じ）
const (
	maxImportFiles = 50
	maxSourceBytes = 2_000_000
)

// 📌 コンパイル中のGC間隔
// 💡 コンパイラは短命な値を大量に作るため、既定のGC間隔では
// 💡 回収自体が支配的になる。コンパイルの間だけ間隔を広げ、
// 💡 終わったら戻す（常駐するBot実行には影響しない）。
// 💡 GOGCを明示した環境ではそちらを優先する
var compilerGCDepth atomic.Int32
var compilerGCPrev atomic.Int32

func compilerGCEnter() {
	if os.Getenv("GOGC") != "" {
		return
	}
	if compilerGCDepth.Add(1) == 1 {
		compilerGCPrev.Store(int32(debug.SetGCPercent(400)))
	}
}

func compilerGCLeave() {
	if os.Getenv("GOGC") != "" {
		return
	}
	if compilerGCDepth.Add(-1) == 0 {
		debug.SetGCPercent(int(compilerGCPrev.Load()))
	}
}

// 💡 コンパイラのエラーを error へ変換して返す
func compilerCall(fn func() interface{}) (result interface{},
	err error) {
	compilerGCEnter()
	defer compilerGCLeave()
	defer func() {
		if recovered := recover(); recovered != nil {
			switch e := recovered.(type) {
			case *pySabaError:
				err = e
			case *pyExc:
				err = e
			default:
				panic(recovered)
			}
		}
	}()
	return fn(), nil
}

// 📌 ファイル読み込みと import 解決（loader.py の移植）
func loadProgram(pathText string) (*pyNode, error) {
	entry := expandHome(pathText)
	info, statErr := os.Stat(entry)
	if statErr != nil || info.IsDir() {
		return nil, &pySabaError{message: "ファイル " + pathText +
			" が見つかりません。"}
	}
	resolved, err := filepath.EvalSymlinks(entry)
	if err != nil {
		resolved, _ = filepath.Abs(entry)
	}
	root := filepath.Dir(resolved)
	loaded := map[string]*pyNode{}
	order := []string{}
	totalBytes := 0

	var loadOne func(path string, stack []string, importer string,
		line interface{}) (*pyNode, error)
	loadOne = func(path string, stack []string, importer string,
		line interface{}) (*pyNode, error) {
		for _, inStack := range stack {
			if inStack == path {
				names := []string{}
				for _, item := range append(
					append([]string{}, stack...), path) {
					names = append(names, filepath.Base(item))
				}
				return nil, &pySabaError{
					message: "import が循環しています（" +
						strings.Join(names, " → ") + "）。",
					line: line, filename: importerOr(importer, path)}
			}
		}
		if program, ok := loaded[path]; ok {
			return program, nil
		}
		if len(loaded) >= maxImportFiles {
			return nil, &pySabaError{
				message: fmt.Sprintf("import できるファイルは%d件までです。",
					maxImportFiles),
				line: line, filename: importerOr(importer, path)}
		}
		raw, readErr := os.ReadFile(path)
		if readErr != nil {
			return nil, &pySabaError{
				message: "ファイル " + path + " を読めませんでした。",
				line:    line, filename: importerOr(importer, path)}
		}
		totalBytes += len(raw)
		if totalBytes > maxSourceBytes {
			return nil, &pySabaError{
				message: fmt.Sprintf(
					"ソースの合計が大きすぎます（%dバイトまで）。",
					maxSourceBytes),
				line: line, filename: importerOr(importer, path)}
		}
		source := strings.TrimPrefix(string(raw), "\ufeff")
		if !utf8.ValidString(source) {
			return nil, &pySabaError{
				message: "ファイル " + filepath.Base(path) +
					" はUTF-8で書いてください。",
				line: line, filename: importerOr(importer, path)}
		}
		parsed, callErr := compilerCall(func() interface{} {
			return fn_parser_parse_source(nil, []interface{}{source, path}, nil)
		})
		if callErr != nil {
			return nil, callErr
		}
		program := parsed.(*pyNode)
		loaded[path] = program
		order = append(order, path)
		merged := newProgramNode(program.fields["bot"], path)
		mergeProgram(merged, program)
		merged.fields["extensions"] = &pyList{items: append(
			[]interface{}{}, pyIter(program.fields["extensions"])...)}
		for _, entry := range pyIter(program.fields["imports"]) {
			pair := pyIter(entry)
			relative := pyStr(pair[0])
			importLine := pair[1]
			child, resolveErr := resolveImport(relative, path, root,
				importLine)
			if resolveErr != nil {
				return nil, resolveErr
			}
			childProgram, childErr := loadOne(child,
				append(append([]string{}, stack...), path), path,
				importLine)
			if childErr != nil {
				return nil, childErr
			}
			if childProgram.fields["bot"] != nil {
				return nil, &pySabaError{
					message: "import 先に bot 宣言は書けません。" +
						"bot 宣言は入口ファイルに1つだけ書いてください。",
					line: importLine, filename: path}
			}
			mergeProgram(merged, childProgram)
		}
		loaded[path] = merged
		return merged, nil
	}

	program, err := loadOne(resolved, nil, "", nil)
	if err != nil {
		return nil, err
	}
	program.filename = resolved
	program.fields["filename"] = resolved
	program.fields["entry_file"] = resolved
	sourceFiles := &pyList{}
	for _, path := range order {
		sourceFiles.items = append(sourceFiles.items, path)
	}
	program.fields["source_files"] = sourceFiles
	return program, nil
}

// 💡 エラー表示用のファイル名
func importerOr(importer, path string) string {
	if importer != "" {
		return importer
	}
	return path
}

// 💡 ~ をホームへ開く
func expandHome(path string) string {
	if path == "~" || strings.HasPrefix(path, "~/") {
		if home, err := os.UserHomeDir(); err == nil {
			return filepath.Join(home, strings.TrimPrefix(path, "~"))
		}
	}
	return path
}

// 💡 空のProgramノードを作る
func newProgramNode(bot interface{}, filename string) *pyNode {
	node := &pyNode{kind: "Program", fields: map[string]interface{}{},
		filename: filename}
	for _, field := range astNodeFields["Program"] {
		if def, ok := astNodeDefaults["Program"][field]; ok {
			switch def.(type) {
			case *pyList:
				node.fields[field] = &pyList{}
			default:
				node.fields[field] = def
			}
		}
	}
	node.fields["bot"] = bot
	node.fields["filename"] = filename
	return node
}

// 💡 import先の宣言を入口へまとめる
func mergeProgram(target, source *pyNode) {
	for _, field := range []string{
		"handlers", "commands", "command_groups", "context_menus",
		"prefix_commands", "modals", "stores", "schedules",
		"functions", "histories", "reminders",
	} {
		list := target.fields[field].(*pyList)
		list.items = append(list.items,
			pyIter(source.fields[field])...)
	}
	extensions := target.fields["extensions"].(*pyList)
	for _, name := range pyIter(source.fields["extensions"]) {
		found := false
		for _, existing := range extensions.items {
			if pyEq(existing, name) {
				found = true
			}
		}
		if !found {
			extensions.items = append(extensions.items, name)
		}
	}
}

// 💡 import の相対パスを検査して解決する
func resolveImport(relative, importer, root string,
	line interface{}) (string, error) {
	fail := func(message string) (string, error) {
		return "", &pySabaError{message: message, line: line,
			filename: importer}
	}
	text := strings.TrimSpace(relative)
	if text == "" || strings.Contains(text, "://") ||
		strings.HasPrefix(text, "/") || strings.HasPrefix(text, "\\") ||
		strings.HasPrefix(text, "~") {
		return fail("import には入口ファイルのあるフォルダ配下の" +
			"相対パスを書いてください" +
			"（例: import \"parts/commands.saba\"）。")
	}
	if !strings.HasSuffix(text, ".saba") {
		return fail("import できるのは .saba ファイルだけです。")
	}
	candidate := filepath.Join(filepath.Dir(importer),
		filepath.FromSlash(text))
	if resolved, err := filepath.EvalSymlinks(candidate); err == nil {
		candidate = resolved
	} else {
		candidate, _ = filepath.Abs(candidate)
	}
	rel, err := filepath.Rel(root, candidate)
	if err != nil || rel == ".." ||
		strings.HasPrefix(rel, ".."+string(filepath.Separator)) {
		return fail("import は入口ファイルのあるフォルダ配下だけに" +
			"してください。フォルダ外のファイルは読めません。")
	}
	if info, statErr := os.Stat(candidate); statErr != nil ||
		info.IsDir() {
		return fail("import 先 " + text + " が見つかりません。")
	}
	return candidate, nil
}

// 📌 読み込み＋検査（警告は標準エラーへ）
func loadAndCheck(path string) (*pyNode, error) {
	program, err := loadProgram(path)
	if err != nil {
		return nil, err
	}
	result, callErr := compilerCall(func() interface{} {
		return fn_checker_check_program(nil, []interface{}{program}, nil)
	})
	if callErr != nil {
		return nil, callErr
	}
	if node, ok := result.(*pyNode); ok {
		for _, warning := range pyIter(node.fields["warnings"]) {
			fmt.Fprintln(os.Stderr, "警告:", pyStr(warning))
		}
	}
	return program, nil
}

// 💡 プログラムをIR（JSON文字列）へコンパイルする
func compileToIR(program *pyNode) (string, error) {
	result, err := compilerCall(func() interface{} {
		return fn_ir_compile_program(nil, []interface{}{program}, nil)
	})
	if err != nil {
		return "", err
	}
	return pyJSONIndent(result), nil
}

// 📌 サブコマンドの振り分け。扱ったら終了コードを返す
func runCompilerCLI(args []string) (int, bool) {
	if len(args) == 0 {
		return 0, false
	}
	switch args[0] {
	case "--version", "-V", "version":
		fmt.Println("saba", sabaVersion)
		return 0, true
	case "--help", "-h", "help":
		printCompilerHelp()
		return 0, true
	case "check":
		return cliCheck(args[1:]), true
	case "compile":
		return cliCompile(args[1:]), true
	case "run":
		return cliRun(args[1:]), true
	case "new":
		return cliNew(args[1:]), true
	case "format":
		return cliFormat(args[1:]), true
	case "sync":
		return cliSync(args[1:]), true
	case "test":
		return cliTest(args[1:]), true
	case "doctor":
		return cliDoctor(args[1:]), true
	case "lsp":
		return cliLSP(args[1:]), true
	case "recompile":
		return cliRecompile(args[1:]), true
	case "voice-sidecar":
		return cliVoiceSidecar(args[1:]), true
	case "migrate-store":
		return cliMigrateStore(args[1:]), true
	case "reference":
		return cliReference(args[1:]), true
	case "import-store":
		return cliImportStore(args[1:]), true
	case "self-update":
		return cliSelfUpdate(args[1:]), true
	}
	// 💡 パスらしくない裸の単語は、打ち間違いとして案内する
	// 💡 （IRファイルの従来形式は拡張子やパス区切りを含む）
	if !strings.ContainsAny(args[0], "/\\.") &&
		!strings.HasPrefix(args[0], "-") {
		candidates := &pyTuple{items: []interface{}{
			"check", "compile", "recompile", "new", "test",
			"doctor", "sync", "import-store", "reference",
			"format", "lsp", "run", "voice-sidecar",
			"migrate-store", "self-update"}}
		suggestion, _ := compilerCall(func() interface{} {
			return fn_errors_suggestion_suffix(
				nil, []interface{}{args[0], candidates}, nil)
		})
		fmt.Fprintf(os.Stderr,
			"知らないコマンド %s です。%s"+
				"使えるコマンドは check、compile、recompile、new、"+
				"test、doctor、sync、import-store、reference、"+
				"format、lsp、run、voice-sidecar、migrate-store、"+
				"self-update です。"+
				"saba --help で使い方を見られます。\n",
			args[0], pyStr(suggestion))
		return 2, true
	}
	return 0, false
}

// 💡 使い方の表示
func printCompilerHelp() {
	fmt.Println("使い方: saba <コマンド> [引数]")
	fmt.Println()
	fmt.Println("SabaLang: Discordbot専用言語（単体バイナリ版）")
	fmt.Println()
	fmt.Println("コマンド:")
	fmt.Println("  check <file.saba>            " +
		"接続せずに構文と定義を検査する")
	fmt.Println("  compile <file.saba> [--out <file.json>]")
	fmt.Println("                               " +
		"中間表現（IR）へコンパイルする")
	fmt.Println("  run <file.saba> [--dry-run]  Botを実行する")
	fmt.Println("  run <file.ir.json> [--dry-run]")
	fmt.Println("                               IRを実行する")
	fmt.Println("  new <name> [--template minimal|greeting|points]")
	fmt.Println("                               " +
		"新しいBotプロジェクトを作る")
	fmt.Println("  format <file.saba> [--check] [--write] [--indent N]")
	fmt.Println("                               " +
		".saba ファイルを整形する")
	fmt.Println("  sync <file.saba> [--dry-run]")
	fmt.Println("                               " +
		"コマンド登録だけを同期する")
	fmt.Println("  test [file.saba|フォルダ]    " +
		"偽Discordで動作確認する（接続しない）")
	fmt.Println("  doctor [file.saba]           " +
		"環境と設定を診断する（接続しない）")
	fmt.Println("  lsp                          " +
		"エディタ向け言語サーバーを起動する（stdio）")
	fmt.Println("  recompile <file.saba> --to <言語> --out <フォルダ>")
	fmt.Println("                               " +
		"主要言語のプロジェクトへ再コンパイルする")
	fmt.Println("  migrate-store <store.db> --out <store.json> [--force]")
	fmt.Println("                               " +
		"SQLite storeをJSON storeへ移行する（元DBは変更しない）")
	fmt.Println("  voice-sidecar [--host <host>] [--port <port>]")
	fmt.Println("                               " +
		"音声サイドカーを起動する（localhost限定）")
	fmt.Println("  reference [名前] [--kind <分類>]")
	fmt.Println("                               " +
		"組み込み・宣言・文の名前を検索する")
	fmt.Println("  import-store <file.saba> --from <移行元>")
	fmt.Println("                               " +
		"既存JSON / CSV / SQLiteからstoreへ取り込む")
	fmt.Println("  self-update [--check] [--version <vX.Y.Z>] [--runtime go|rust]")
	fmt.Println("                               " +
		"新しいリリースを確認・検証して更新する")
	fmt.Println("  run <file.saba> --watch       " +
		"実接続中にソースの変更を読み直す")
	fmt.Println("  --version                    版番号を表示する")
	fmt.Println()
	fmt.Println("実接続では環境変数DISCORD_TOKENにBotトークンを" +
		"設定してください。")
	fmt.Println("全サブコマンドを単体バイナリで使えます" +
		"（Pythonは不要です）。")
}

// 💡 エラーを表示して終了コードにする
func cliError(err error) int {
	fmt.Fprintln(os.Stderr, "エラー:", err)
	return 1
}

// 📌 check サブコマンド（Python版と同じ表示）
func cliCheck(args []string) int {
	if len(args) != 1 {
		fmt.Fprintln(os.Stderr, "使い方: saba check <file.saba>")
		return 2
	}
	program, err := loadAndCheck(args[0])
	if err != nil {
		return cliError(err)
	}
	bot := program.fields["bot"].(*pyNode)
	count := func(field string) int {
		return len(pyIter(program.fields[field]))
	}
	commands := pyProgramCommands(program, true).(*pyList)
	fmt.Printf("OK: %s（コマンド %d 件、ハンドラ %d 件、"+
		"モーダル %d 件、store %d 件、schedule %d 件、"+
		"reminder %d 件、extension %d 件、ファイル %d 件）\n",
		pyStr(bot.fields["name"]), len(commands.items),
		count("handlers"), count("modals"), count("stores"),
		count("schedules"), count("reminders"), count("extensions"),
		count("source_files"))
	return 0
}

// 📌 compile サブコマンド（Python版と同じ出力）
func cliCompile(args []string) int {
	var file, out string
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--out" && i+1 < len(args):
			out = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--out="):
			out = strings.TrimPrefix(args[i], "--out=")
		case !strings.HasPrefix(args[i], "-") && file == "":
			file = args[i]
		default:
			fmt.Fprintln(os.Stderr, "エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	if file == "" {
		fmt.Fprintln(os.Stderr,
			"使い方: saba compile <file.saba> [--out <file.json>]")
		return 2
	}
	program, err := loadAndCheck(file)
	if err != nil {
		return cliError(err)
	}
	text, err := compileToIR(program)
	if err != nil {
		return cliError(err)
	}
	if out != "" {
		if writeErr := os.WriteFile(out, []byte(text+"\n"),
			0o644); writeErr != nil {
			return cliError(writeErr)
		}
		fmt.Println("中間表現を書き出しました:", out)
	} else {
		fmt.Println(text)
	}
	return 0
}

// 📌 run サブコマンド（.saba はその場でコンパイルして実行）
// 💡 .saba の dry-run はPython版の表示（ヘッダ＋アクション）へ寄せ、
// 💡 IRファイルの dry-run は従来のJSON出力のままにする
func cliRun(args []string) int {
	opts, code := parseRunArgs(args)
	if opts == nil {
		return code
	}
	if opts.watch && opts.dryRun {
		return cliError(&pySabaError{message: "--watch は" +
			"実接続のときだけ使えます。dry-run では使えません。"})
	}
	if opts.file == "" {
		fmt.Fprintln(os.Stderr,
			"使い方: saba run <file.saba> [--dry-run]")
		return 2
	}
	if !strings.HasSuffix(opts.file, ".saba") {
		if opts.watch {
			return cliError(&pySabaError{message: "--watch は " +
				".saba ファイルの実接続のときだけ使えます。" +
				"IRファイルでは使えません。"})
		}
		// 💡 IRファイルでは従来どおり --dry-run だけ受け付ける
		for name := range opts.seen {
			if name != "--dry-run" {
				fmt.Fprintln(os.Stderr,
					"エラー: IRファイルでは使えない引数です:", name,
					"（使えるのは --dry-run だけです）")
				return 2
			}
		}
		ir, err := loadIR(opts.file)
		if err != nil {
			return cliError(err)
		}
		vm, err := newVM(ir)
		if err != nil {
			return cliError(err)
		}
		if opts.dryRun {
			err = runDryRun(vm)
		} else {
			// 🔐 トークンはランタイムだけが環境変数から読む
			err = runDiscord(ir, vm, os.Getenv("DISCORD_TOKEN"))
		}
		if err != nil {
			return cliError(err)
		}
		return 0
	}
	program, err := loadAndCheck(opts.file)
	if err != nil {
		return cliError(err)
	}
	text, err := compileToIR(program)
	if err != nil {
		return cliError(err)
	}
	ir, err := parseIR([]byte(text))
	if err != nil {
		return cliError(err)
	}
	// 💡 storeの保存先は指定時だけ永続化する（dry-runは既定メモリ内）
	if opts.store != nil {
		_ = os.Setenv("SABA_IR_STORE_PATH", *opts.store)
	} else if opts.dryRun {
		_ = os.Setenv("SABA_IR_STORE_PATH", "")
	} else if needsPrivateStore(program) {
		_ = os.Setenv("SABA_IR_STORE_PATH",
			strings.TrimSuffix(opts.file, ".saba")+".store.db")
	}
	if opts.sharedStore != nil {
		_ = os.Setenv("SABA_SHARED_STORE_PATH", *opts.sharedStore)
	} else if opts.dryRun {
		_ = os.Setenv("SABA_SHARED_STORE_PATH", "")
	}
	vm, err := newVM(ir)
	if err != nil {
		return cliError(err)
	}
	if opts.dryRun {
		err = runSabaDryRun(program, vm, opts)
	} else {
		// 🔐 トークンは環境変数からだけ読む
		token := os.Getenv("DISCORD_TOKEN")
		if token == "" {
			return cliError(&pySabaError{message: tokenMissingMessage})
		}
		if opts.watch {
			err = runDiscordWatch(ir, vm, token, &watchConfig{
				entry:   opts.file,
				program: program,
				defaultStorePath: watchDefaultStorePath(
					opts.file)})
		} else {
			err = runDiscord(ir, vm, token)
		}
	}
	if err != nil {
		return cliError(err)
	}
	return 0
}
