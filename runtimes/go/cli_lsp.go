// 📌 言語サーバー（lsp.py / reference.py / formatter.py の移植）
// 💡 補完・ホバー・診断・整形・ドキュメントシンボルを提供する
// 🔐 Discordへは接続せず、トークンなどの秘密値は読みも表示もしない
package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"net/url"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"sync"
	"unicode/utf8"
)

// 📌 リファレンス目録（reference.py の移植）

// 💡 目録の1件
type referenceEntry struct {
	name    string
	kind    string
	summary string
	example string
}

// 💡 宣言の説明（reference.py _DECLARATIONS と同じ）
var referenceDeclarations = []referenceEntry{
	{"bot", "宣言", "Botの名前とintentなどを宣言します。",
		"bot \"pingbot\" {\n  intents guilds\n}"},
	{"command", "宣言", "スラッシュコマンドを宣言します。",
		"command ping {\n  description \"応答速度を確認します\"\n" +
			"  reply \"pong\"\n}"},
	{"command_group", "宣言",
		"サブコマンドをまとめるグループを宣言します。",
		"command_group config {\n  command set {\n" +
			"    description \"設定します\"\n  }\n}"},
	{"context_menu", "宣言",
		"ユーザー／メッセージ用コンテキストメニューを宣言します。",
		"context_menu user \"プロフィール\" {\n" +
			"  reply \"こんにちは\"\n}"},
	{"prefix_command", "宣言",
		"プレフィックスコマンドを宣言します。",
		"prefix_command echo {\n  description \"そのまま返します\"\n}"},
	{"on", "宣言",
		"イベントハンドラを宣言します（例: on ready、on message）。",
		"on message {\n  reply \"こんにちは\"\n}"},
	{"store", "宣言",
		"保存する項目を宣言します（guild / member / global）。",
		"store member {\n  points: number default 0\n}"},
	{"schedule", "宣言", "定時実行を宣言します。",
		"schedule morning daily at \"09:00\" {\n" +
			"  log \"おはようございます\"\n}"},
	{"reminder", "宣言", "あとで実行する処理を宣言します。",
		"reminder greet(name: string) {\n" +
			"  log \"こんにちは\"\n}"},
	{"history", "宣言", "履歴を残す項目を宣言します。",
		"history games {\n  limit 100\n}"},
	{"modal", "宣言", "モーダル（入力フォーム）を宣言します。",
		"modal application {\n  title \"申請\"\n}"},
	{"fn", "宣言", "関数を宣言します。引数は10個までです。",
		"fn double(value: number) -> number {\n" +
			"  return value * 2\n}"},
	{"import", "宣言",
		"同じフォルダ配下の .saba ファイルを取り込みます。",
		"import \"parts/commands.saba\""},
	{"extension", "宣言", "拡張機能の利用を宣言します。",
		"extension voice"},
}

// 💡 文の説明（reference.py _STATEMENTS と同じ）
var referenceStatements = []referenceEntry{
	{"let", "文", "変数を宣言します。", "let total = 1 + 2"},
	{"if", "文", "条件で分岐します。else も使えます。",
		"if message.content contains \"おはよう\" {\n" +
			"  reply \"おはようございます\"\n}"},
	{"else", "文", "if の条件に合わない場合の処理を書きます。", ""},
	{"for", "文", "リストなどを繰り返します。",
		"for item in items {\n  log item\n}"},
	{"while", "文", "条件が成り立つ間、繰り返します（上限あり）。", ""},
	{"break", "文", "繰り返しを抜けます。", ""},
	{"continue", "文", "次の繰り返しへ進みます。", ""},
	{"return", "文", "関数から値を返します。", "return value"},
	{"reply", "文", "コマンドやメッセージへ返信します。",
		"reply \"pong\""},
	{"send", "文", "チャンネルへメッセージを送ります。",
		"send channel \"お知らせ\""},
	{"log", "文", "ログへ出力します。", "log \"起動しました\""},
	{"stop", "文", "現在の処理を止めます。", "stop"},
	{"defer", "文", "応答を遅らせることをDiscordへ伝えます。", "defer"},
	{"followup", "文", "defer のあとに追加の応答を送ります。", ""},
	{"edit_message", "文", "送信済みメッセージを編集します。", ""},
	{"show_modal", "文", "モーダルを表示します。", ""},
	{"try", "文",
		"エラーを受け止める処理を書きます。catch と組み合わせます。",
		"try {\n  reply \"ok\"\n} catch error {\n" +
			"  log error\n}"},
	{"catch", "文", "try で起きたエラーを受け止めます。", ""},
	{"finally", "文", "成功・失敗にかかわらず最後に実行します。", ""},
	{"throw", "文", "エラーを発生させます。",
		"throw \"失敗しました\""},
	{"remind", "文", "reminder の実行を予約します。", ""},
	{"description", "文", "コマンドの説明を書きます。",
		"description \"応答速度を確認します\""},
	{"option", "文", "コマンドのオプションを宣言します。",
		"option fruit: string required"},
	{"permission", "文", "実行者に必要な権限を宣言します。",
		"permission manage_guild"},
	{"bot_permission", "文", "Botに必要な権限を宣言します。",
		"bot_permission send_messages"},
	{"guild_only", "文", "サーバー内だけで使えるようにします。",
		"guild_only"},
	{"owner_only", "文", "Botオーナーだけが使えるようにします。",
		"owner_only"},
	{"ephemeral", "文", "本人だけに見える返信にします。",
		"reply ephemeral \"本人だけに見えます\""},
	{"silent", "文",
		"通知なしで送信します（メンションしても通知されません）。" +
			"単文送信の後ろか、返信ブロックの中に書きます。",
		"send channel \"お知らせ\" silent"},
	{"embed", "文", "Embed（埋め込みメッセージ）を作ります。", ""},
	{"buttons", "文", "ボタンの並びを作ります。", ""},
	{"button", "文", "ボタンを1つ作ります。", ""},
	{"select", "文", "選択メニューを作ります。", ""},
	{"pages", "文", "ページ送りのメッセージを作ります。", ""},
	{"components", "文", "Components V2 のレイアウトを作ります。", ""},
}

// 💡 CLIコマンドの説明（reference.py _CLI と同じ）
var referenceCLI = []referenceEntry{
	{"check", "CLI", "接続せずに構文と定義を検査します。",
		"saba check bot.saba"},
	{"new", "CLI", "新しいBotプロジェクトを作ります。",
		"saba new mybot"},
	{"test", "CLI", "偽Discordで動作確認します（接続しません）。",
		"saba test ."},
	{"doctor", "CLI",
		"接続せずに環境と設定を診断します（トークンは出しません）。",
		"saba doctor bot.saba"},
	{"run", "CLI", "Botを実行します。--dry-run は接続しません。",
		"saba run --dry-run bot.saba --command ping"},
	{"sync", "CLI", "コマンド登録だけを同期します。",
		"saba sync bot.saba"},
	{"compile", "CLI", "中間表現（IR）へコンパイルします。",
		"saba compile bot.saba --out bot.ir.json"},
	{"recompile", "CLI",
		"主要言語のプロジェクトへ再コンパイルします。",
		"saba recompile bot.saba --to go --out mybot-go"},
	{"import-store", "CLI",
		"既存JSON / CSV / SQLiteからstoreへ取り込みます。",
		"saba import-store bot.saba --from data.json"},
	{"reference", "CLI", "組み込み・宣言・文の名前を検索します。",
		"saba reference reply"},
	{"format", "CLI", ".saba ファイルを整形します（--check / --write）。",
		"saba format bot.saba --check"},
	{"lsp", "CLI", "エディタ向け言語サーバーを起動します（stdio）。",
		"saba lsp"},
	{"voice-sidecar", "CLI",
		"音声サイドカーを起動します（localhost限定）。" +
			"各言語の実行系は音声操作をここへ委譲します。",
		"saba voice-sidecar"},
}

// 💡 目録は初回利用時に組み立てる（生成コードの初期化順に依存しない）
var (
	referenceOnce    sync.Once
	referenceEntries []referenceEntry
)

// 💡 生成コードの集合・辞書から名前を並べ替えて取り出す
func sortedPyNames(value interface{}) []string {
	var names []string
	for _, item := range pyIter(value) {
		names = append(names, pyStr(item))
	}
	sort.Strings(names)
	return names
}

// 💡 全分類の目録を返す（reference.py reference_entries と同じ）
func allReferenceEntries() []referenceEntry {
	referenceOnce.Do(func() {
		entries := []referenceEntry{}
		entries = append(entries, referenceDeclarations...)
		entries = append(entries, referenceStatements...)
		entries = append(entries, referenceCLI...)
		for _, name := range sortedPyNames(
			g_checker_BUILTIN_NAMES) {
			entries = append(entries, referenceEntry{
				name, "組み込み",
				"組み込み関数です。詳しい引数は日本語マニュアルと" +
					"サンプル索引を見てください。",
				name + "(...)"})
		}
		eventIntents, _ := g_checker_EVENT_INTENTS.(*pyDict)
		for _, name := range sortedPyNames(g_checker_EVENT_INTENTS) {
			intent := ""
			if eventIntents != nil {
				if value, ok := eventIntents.get(name); ok {
					intent = pyStr(value)
				}
			}
			entries = append(entries, referenceEntry{
				name, "イベント",
				"on " + name + " で受け取るイベントです。" +
					"必要なintentは " + intent + " です。",
				"on " + name + " {\n}"})
		}
		entries = append(entries, referenceEntry{
			"ready", "イベント",
			"Botが起動して接続できたときに呼ばれます。",
			"on ready {\n  log \"ログインしました\"\n}"})
		for _, name := range sortedPyNames(
			g_checker_KNOWN_INTENTS) {
			note := ""
			if privilegedIntents[name] {
				note = "（特権intent。開発者ポータル側の" +
					"有効化も必要です）"
			}
			entries = append(entries, referenceEntry{
				name, "intent",
				"bot宣言の intents に書く名前です" + note + "。",
				"intents " + name})
		}
		for _, name := range sortedPyNames(
			g_checker_OPTION_TYPES) {
			entries = append(entries, referenceEntry{
				name, "オプション型",
				"コマンドオプションの型です。",
				"option value: " + name})
		}
		for _, name := range sortedPyNames(g_checker_PERMISSIONS) {
			entries = append(entries, referenceEntry{
				name, "権限",
				"permission / bot_permission に書く権限名です。" +
					"必要なものだけを付けてください。",
				"permission " + name})
		}
		known := map[string]bool{}
		for _, entry := range entries {
			known[entry.name] = true
		}
		for _, name := range sortedPyNames(g_parser_RESERVED) {
			if !known[name] {
				entries = append(entries, referenceEntry{
					name, "予約語",
					"SabaLangの予約語です。名前には使えません。",
					""})
			}
		}
		referenceEntries = entries
	})
	return referenceEntries
}

// 💡 名前・分類・説明に含まれる語で目録を絞る
func searchReference(query, kind string) []referenceEntry {
	needle := strings.ToLower(strings.TrimSpace(query))
	var result []referenceEntry
	for _, entry := range allReferenceEntries() {
		if kind != "" && entry.kind != kind {
			continue
		}
		if needle != "" &&
			!strings.Contains(strings.ToLower(entry.name),
				needle) &&
			!strings.Contains(strings.ToLower(entry.kind),
				needle) &&
			!strings.Contains(strings.ToLower(entry.summary),
				needle) {
			continue
		}
		result = append(result, entry)
	}
	// 💡 完全一致を先頭へ寄せる
	sort.SliceStable(result, func(i, j int) bool {
		leftExact := strings.ToLower(result[i].name) == needle
		rightExact := strings.ToLower(result[j].name) == needle
		if leftExact != rightExact {
			return leftExact
		}
		if result[i].kind != result[j].kind {
			return result[i].kind < result[j].kind
		}
		return result[i].name < result[j].name
	})
	return result
}

// 💡 CLIとホバーで使う表示文を返す
func formatReferenceEntry(entry referenceEntry) string {
	lines := []string{
		entry.name + "（" + entry.kind + "）", entry.summary}
	if entry.example != "" {
		lines = append(lines, "例:")
		for _, line := range strings.Split(entry.example, "\n") {
			lines = append(lines, "  "+line)
		}
	}
	return strings.Join(lines, "\n")
}

// 📌 フォーマッタ（formatter.py の移植）

// 💡 文字列とコメントの外にある括弧だけを数える
func braceDelta(line, opening, closing string) int {
	delta := 0
	inString := false
	escaped := false
	for _, char := range line {
		if inString {
			if escaped {
				escaped = false
			} else if char == '\\' {
				escaped = true
			} else if char == '"' {
				inString = false
			}
			continue
		}
		switch {
		case char == '"':
			inString = true
		case char == '#':
			return delta
		case string(char) == opening:
			delta++
		case string(char) == closing:
			delta--
		}
	}
	return delta
}

// 💡 インデント・行末空白・空行・末尾改行を整える
func formatSabaSource(source string, indentSize int) string {
	if indentSize < 1 {
		indentSize = 1
	}
	text := strings.ReplaceAll(source, "\r\n", "\n")
	text = strings.ReplaceAll(text, "\r", "\n")
	var result []string
	depth := 0
	parenDepth := 0
	blankRun := 0
	for _, rawLine := range strings.Split(text, "\n") {
		line := strings.TrimSpace(rawLine)
		if line == "" {
			blankRun++
			if len(result) > 0 && blankRun == 1 {
				result = append(result, "")
			}
			continue
		}
		blankRun = 0
		// 💡 閉じ括弧で始まる行は1段浅くする
		lineDepth := depth
		if strings.HasPrefix(line, "}") {
			lineDepth = depth - 1
		}
		// 💡 丸括弧の途中で折れた継続行は1段深くする
		if parenDepth > 0 && !strings.HasPrefix(line, ")") &&
			!strings.HasPrefix(line, "]") {
			lineDepth++
		}
		if lineDepth < 0 {
			lineDepth = 0
		}
		result = append(result,
			strings.Repeat(" ", indentSize*lineDepth)+line)
		depth += braceDelta(line, "{", "}")
		if depth < 0 {
			depth = 0
		}
		parenDepth += braceDelta(line, "(", ")") +
			braceDelta(line, "[", "]")
		if parenDepth < 0 {
			parenDepth = 0
		}
	}
	for len(result) > 0 && result[len(result)-1] == "" {
		result = result[:len(result)-1]
	}
	if len(result) == 0 {
		return ""
	}
	return strings.Join(result, "\n") + "\n"
}

// 📌 言語サーバー本体（lsp.py の移植）

var (
	lspWordPattern = regexp.MustCompile(`[A-Za-z_][A-Za-z0-9_]*`)
	lspDeclPattern = regexp.MustCompile(
		`^\s*(bot|command|command_group|context_menu|` +
			`prefix_command|on|store|schedule|reminder|history|` +
			`modal|fn)\s+"?([A-Za-z0-9_\- ]+?)"?\s*(\{|$)`)
)

// 💡 Python str.splitlines 相当の行分割
func splitLinesPy(text string) []string {
	if text == "" {
		return nil
	}
	normalized := strings.ReplaceAll(text, "\r\n", "\n")
	normalized = strings.ReplaceAll(normalized, "\r", "\n")
	lines := strings.Split(normalized, "\n")
	if lines[len(lines)-1] == "" {
		lines = lines[:len(lines)-1]
	}
	return lines
}

// 💡 構文と定義の検査結果をLSPの診断へ変える
func lspDiagnostics(source, filename string) []interface{} {
	lines := splitLinesPy(source)
	if len(lines) == 0 {
		lines = []string{""}
	}
	parsed, parseErr := compilerCall(func() interface{} {
		return fn_parser_parse_source(
			pyPosArgs(source, filename))
	})
	var program *pyNode
	var warnings []string
	err := parseErr
	if err == nil {
		program, _ = parsed.(*pyNode)
		program.filename = filename
		program.fields["filename"] = filename
		warnings, err = checkProgramSilent(program)
	}
	if err != nil {
		line := 0
		message := err.Error()
		if sabaErr, ok := err.(*pySabaError); ok {
			message = sabaErr.message
			if number, isNumber := pyNumber(
				sabaErr.line); isNumber {
				line = int(number) - 1
			}
		}
		if line < 0 {
			line = 0
		}
		text := ""
		if line < len(lines) {
			text = lines[line]
		}
		end := utf8.RuneCountInString(text)
		if end < 1 {
			end = 1
		}
		return []interface{}{newOrdered(
			"range", newOrdered(
				"start", newOrdered(
					"line", line, "character", 0),
				"end", newOrdered(
					"line", line, "character", end)),
			"severity", 1,
			"source", "sabalang",
			"message", message)}
	}
	diagnostics := []interface{}{}
	for _, warning := range warnings {
		diagnostics = append(diagnostics, newOrdered(
			"range", newOrdered(
				"start", newOrdered(
					"line", 0, "character", 0),
				"end", newOrdered(
					"line", 0, "character", 1)),
			"severity", 2,
			"source", "sabalang",
			"message", warning))
	}
	return diagnostics
}

// 💡 入力中の語に合う補完候補を返す
func lspCompletionItems(prefix string) []interface{} {
	kinds := map[string]int{
		"宣言": 7, "文": 14, "組み込み": 3, "イベント": 23,
		"intent": 20, "オプション型": 25, "権限": 20,
		"予約語": 14, "CLI": 14}
	items := []interface{}{}
	for _, entry := range searchReference(prefix, "") {
		if prefix != "" && !strings.HasPrefix(
			strings.ToLower(entry.name),
			strings.ToLower(prefix)) {
			continue
		}
		kind, ok := kinds[entry.kind]
		if !ok {
			kind = 1
		}
		items = append(items, newOrdered(
			"label", entry.name,
			"kind", kind,
			"detail", entry.kind,
			"documentation", newOrdered(
				"kind", "markdown",
				"value", formatReferenceEntry(entry))))
		if len(items) >= 200 {
			break
		}
	}
	return items
}

// 💡 語に合う説明を返す（無ければnil）
func lspHover(word string) interface{} {
	for _, entry := range allReferenceEntries() {
		if entry.name == word {
			return newOrdered("contents", newOrdered(
				"kind", "markdown",
				"value", formatReferenceEntry(entry)))
		}
	}
	return nil
}

// 💡 バイト位置を文字数へ変換する
func runeOffset(text string, byteOffset int) int {
	if byteOffset > len(text) {
		byteOffset = len(text)
	}
	return utf8.RuneCountInString(text[:byteOffset])
}

// 💡 宣言の一覧を返す
func lspDocumentSymbols(source string) []interface{} {
	symbols := []interface{}{}
	for index, line := range splitLinesPy(source) {
		match := lspDeclPattern.FindStringSubmatchIndex(line)
		if match == nil {
			continue
		}
		declKind := line[match[2]:match[3]]
		name := strings.TrimSpace(line[match[4]:match[5]])
		label := declKind
		if name != "" {
			label = declKind + " " + name
		}
		symbols = append(symbols, newOrdered(
			"name", label,
			"kind", 5,
			"range", newOrdered(
				"start", newOrdered(
					"line", index, "character", 0),
				"end", newOrdered(
					"line", index,
					"character", utf8.RuneCountInString(line))),
			"selectionRange", newOrdered(
				"start", newOrdered(
					"line", index,
					"character", runeOffset(line, match[2])),
				"end", newOrdered(
					"line", index,
					"character", runeOffset(line, match[5])))))
	}
	return symbols
}

// 💡 URIからファイル名を作る
func filenameFromURI(uri string) string {
	parsed, err := url.Parse(uri)
	if err != nil || parsed.Scheme != "file" {
		return uri
	}
	if unescaped, err := url.PathUnescape(
		parsed.EscapedPath()); err == nil {
		return unescaped
	}
	return parsed.Path
}

// 📌 stdioでJSON-RPCを受け付ける最小の言語サーバー
type languageServer struct {
	reader    *bufio.Reader
	writer    io.Writer
	documents map[string]string
	shutdown  bool
}

// 💡 1件送る
func (server *languageServer) send(payload *ordered) {
	body, err := marshalJSONValue(payload)
	if err != nil {
		return
	}
	fmt.Fprintf(server.writer, "Content-Length: %d\r\n\r\n",
		len(body))
	server.writer.Write(body)
	if flusher, ok := server.writer.(interface{ Flush() error }); ok {
		flusher.Flush()
	}
}

// 💡 1件読む（終わりなら nil）
func (server *languageServer) read() map[string]interface{} {
	length := -1
	for {
		line, err := server.reader.ReadString('\n')
		if err != nil && line == "" {
			return nil
		}
		trimmed := strings.TrimRight(line, "\r\n")
		if trimmed == "" {
			break
		}
		if strings.HasPrefix(strings.ToLower(trimmed),
			"content-length:") {
			value := strings.TrimSpace(
				strings.SplitN(trimmed, ":", 2)[1])
			parsed, parseErr := strconv.Atoi(value)
			if parseErr != nil {
				return nil
			}
			length = parsed
		}
		if err != nil {
			return nil
		}
	}
	if length < 0 {
		return nil
	}
	body := make([]byte, length)
	if _, err := io.ReadFull(server.reader, body); err != nil {
		return nil
	}
	decoder := json.NewDecoder(bytes.NewReader(body))
	decoder.UseNumber()
	var message map[string]interface{}
	if err := decoder.Decode(&message); err != nil {
		return nil
	}
	return message
}

// 💡 診断を通知する
func (server *languageServer) publish(uri string) {
	server.send(newOrdered(
		"jsonrpc", "2.0",
		"method", "textDocument/publishDiagnostics",
		"params", newOrdered(
			"uri", uri,
			"diagnostics", lspDiagnostics(
				server.documents[uri], filenameFromURI(uri)))))
}

// 💡 JSONの数値を取り出す
func lspNumber(value interface{}) float64 {
	switch typed := value.(type) {
	case json.Number:
		number, _ := typed.Float64()
		return number
	case float64:
		return typed
	default:
		return 0
	}
}

// 💡 位置の語を取り出す
func (server *languageServer) wordAt(uri string,
	position map[string]interface{}) string {
	lines := splitLinesPy(server.documents[uri])
	lineNo := int(lspNumber(position["line"]))
	if lineNo < 0 {
		lineNo += len(lines)
	}
	if lineNo < 0 || lineNo >= len(lines) {
		return ""
	}
	line := lines[lineNo]
	character := int(lspNumber(position["character"]))
	if runeCount := utf8.RuneCountInString(line); character >
		runeCount {
		character = runeCount
	}
	for _, match := range lspWordPattern.
		FindAllStringIndex(line, -1) {
		start := runeOffset(line, match[0])
		end := runeOffset(line, match[1])
		if start <= character && character <= end {
			return line[match[0]:match[1]]
		}
	}
	return ""
}

// 💡 params の入れ子を取り出す補助
func lspParamsObject(params map[string]interface{},
	key string) map[string]interface{} {
	if object, ok := params[key].(map[string]interface{}); ok {
		return object
	}
	return map[string]interface{}{}
}

// 💡 要求を処理する。終了なら false を返す
func (server *languageServer) handle(
	message map[string]interface{}) bool {
	method, _ := message["method"].(string)
	params, _ := message["params"].(map[string]interface{})
	if params == nil {
		params = map[string]interface{}{}
	}
	requestID, hasID := message["id"]
	reply := func(result interface{}) {
		if hasID && requestID != nil {
			server.send(newOrdered(
				"jsonrpc", "2.0", "id", requestID,
				"result", result))
		}
	}
	switch method {
	case "initialize":
		reply(newOrdered(
			"capabilities", newOrdered(
				"textDocumentSync", 1,
				"completionProvider", newOrdered(
					"triggerCharacters",
					[]interface{}{".", " "}),
				"hoverProvider", true,
				"documentFormattingProvider", true,
				"documentSymbolProvider", true),
			"serverInfo", newOrdered(
				"name", "sabalang-lsp",
				"version", sabaVersion)))
	case "initialized", "$/cancelRequest":
		// 💡 何もしない
	case "shutdown":
		server.shutdown = true
		reply(nil)
	case "exit":
		return false
	case "textDocument/didOpen":
		document := lspParamsObject(params, "textDocument")
		uri, _ := document["uri"].(string)
		text, _ := document["text"].(string)
		server.documents[uri] = text
		server.publish(uri)
	case "textDocument/didChange":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		if changes, ok := params["contentChanges"].([]interface{}); ok && len(changes) > 0 {
			if last, ok := changes[len(changes)-1].(map[string]interface{}); ok {
				text, _ := last["text"].(string)
				server.documents[uri] = text
			}
		}
		server.publish(uri)
	case "textDocument/didSave":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		if text, ok := params["text"].(string); ok {
			server.documents[uri] = text
		}
		server.publish(uri)
	case "textDocument/didClose":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		delete(server.documents, uri)
		server.send(newOrdered(
			"jsonrpc", "2.0",
			"method", "textDocument/publishDiagnostics",
			"params", newOrdered(
				"uri", uri,
				"diagnostics", []interface{}{})))
	case "textDocument/completion":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		word := server.wordAt(uri,
			lspParamsObject(params, "position"))
		reply(newOrdered(
			"isIncomplete", false,
			"items", lspCompletionItems(word)))
	case "textDocument/hover":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		word := server.wordAt(uri,
			lspParamsObject(params, "position"))
		reply(lspHover(word))
	case "textDocument/formatting":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		source := server.documents[uri]
		options := lspParamsObject(params, "options")
		tabSize := 2
		if value, ok := options["tabSize"].(json.Number); ok {
			if parsed, err := value.Int64(); err == nil {
				tabSize = int(parsed)
			}
		}
		formatted := formatSabaSource(source, tabSize)
		if formatted == source {
			reply([]interface{}{})
		} else {
			lines := splitLinesPy(source)
			endCharacter := 0
			if len(lines) > 0 {
				endCharacter = utf8.RuneCountInString(
					lines[len(lines)-1])
			}
			reply([]interface{}{newOrdered(
				"range", newOrdered(
					"start", newOrdered(
						"line", 0, "character", 0),
					"end", newOrdered(
						"line", len(lines),
						"character", endCharacter)),
				"newText", formatted)})
		}
	case "textDocument/documentSymbol":
		uri, _ := lspParamsObject(params,
			"textDocument")["uri"].(string)
		reply(lspDocumentSymbols(server.documents[uri]))
	default:
		if hasID && requestID != nil {
			server.send(newOrdered(
				"jsonrpc", "2.0", "id", requestID,
				"error", newOrdered(
					"code", -32601,
					"message", "未対応の要求です: "+method)))
		}
	}
	return true
}

// 💡 実行する
func (server *languageServer) run() int {
	for {
		message := server.read()
		if message == nil {
			if server.shutdown {
				return 0
			}
			return 1
		}
		if !server.handle(message) {
			if server.shutdown {
				return 0
			}
			return 1
		}
	}
}

// 💡 lsp サブコマンド（標準入出力で言語サーバーを起動する）
func cliLSP(args []string) int {
	if len(args) > 0 {
		fmt.Fprintln(os.Stderr, "使い方: saba lsp")
		return 2
	}
	writer := bufio.NewWriter(os.Stdout)
	server := &languageServer{
		reader:    bufio.NewReader(os.Stdin),
		writer:    writer,
		documents: map[string]string{},
	}
	code := server.run()
	writer.Flush()
	return code
}
