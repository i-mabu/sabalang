// 📌 単体バイナリのCLI（new / format / sync / run dry-run表示）
// 💡 Python版 cli.py・ops.py・formatter.py の表示と文面へ寄せる
// 💡 .saba の dry-run はヘッダ＋[ready:...]形式で表示し、
// 💡 IRファイル指定時のJSON dry-run出力は従来どおり変えない
package main

import (
	"fmt"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"unicode/utf8"
)

// 📌 プロジェクト作成（saba new、ops.py の移植）
var templateNames = []string{"minimal", "greeting", "points"}

// 💡 プロジェクト名の形（ops.py _NAME_RE と同じ）
var projectNameRe = regexp.MustCompile(`^[a-z][a-z0-9_-]{0,31}$`)

// 💡 テンプレート名の候補表示（errors.suggestion_suffix と同じ）
func suggestionSuffix(word string, candidates []string) string {
	items := make([]interface{}, len(candidates))
	for i, name := range candidates {
		items[i] = name
	}
	result, err := compilerCall(func() interface{} {
		return fn_errors_suggestion_suffix(
			pyPosArgs(word, &pyTuple{items: items}))
	})
	if err != nil {
		return ""
	}
	return pyStr(result)
}

// 💡 生成ファイル一式（ops.py _project_files と同じ並び・中身）
// 💡 {name} はプロジェクト名、{version} は sabaVersion へ置き換える
func projectFiles(name, template string) [][2]string {
	replace := func(text string) string {
		text = strings.ReplaceAll(text, "{name}", name)
		return strings.ReplaceAll(text, "{version}", sabaVersion)
	}
	return [][2]string{
		{"bot.saba", replace(projectTemplates[template])},
		{"bot.test.json", projectExpectations[template]},
		{"README.md", replace(projectReadme)},
		{".env.example", projectEnvExample},
		{".gitignore", projectGitignore},
		{"Dockerfile", replace(projectDockerfile)},
		{"docker-compose.yml", replace(projectCompose)},
		{"deploy/sabalang.service", replace(projectService)},
	}
}

// 📌 new サブコマンド（Python版と同じ表示・エラー文面）
func cliNew(args []string) int {
	var name, template string
	template = "minimal"
	force := false
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--template" && i+1 < len(args):
			template = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--template="):
			template = strings.TrimPrefix(args[i], "--template=")
		case args[i] == "--force":
			force = true
		case !strings.HasPrefix(args[i], "-") && name == "":
			name = args[i]
		default:
			fmt.Fprintln(os.Stderr, "エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	if name == "" {
		fmt.Fprintln(os.Stderr,
			"使い方: saba new <name> [--template minimal|greeting|points]"+
				" [--force]")
		return 2
	}
	if !projectNameRe.MatchString(name) {
		return cliError(&pySabaError{message: "プロジェクト名は" +
			"小文字の英字で始まる、小文字・数字・-・_ の" +
			"32文字以内にしてください。"})
	}
	known := false
	for _, candidate := range templateNames {
		if template == candidate {
			known = true
		}
	}
	if !known {
		return cliError(&pySabaError{message: "知らないテンプレート " +
			template + " です。" +
			suggestionSuffix(template, templateNames) +
			"テンプレートは " + strings.Join(templateNames, "、") +
			" のどれかです。"})
	}
	if info, err := os.Stat(name); err == nil && !force {
		empty := false
		if info.IsDir() {
			entries, readErr := os.ReadDir(name)
			empty = readErr == nil && len(entries) == 0
		}
		if !empty {
			return cliError(&pySabaError{message: name +
				" は空ではありません。" +
				"上書きする場合は --force を付けてください。"})
		}
	}
	var created []string
	for _, pair := range projectFiles(name, template) {
		path := filepath.Join(name, filepath.FromSlash(pair[0]))
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			return cliError(err)
		}
		if err := os.WriteFile(path, []byte(pair[1]), 0o644); err != nil {
			return cliError(err)
		}
		created = append(created, path)
	}
	fmt.Printf("%s を作りました（テンプレート: %s）。\n", name, template)
	for _, path := range created {
		fmt.Println(" ", path)
	}
	fmt.Println("次に:")
	fmt.Println("  cd", name)
	fmt.Println("  saba check bot.saba")
	fmt.Println("  saba test .")
	fmt.Println("  saba doctor bot.saba")
	return 0
}

// 📌 整形（formatter.py の移植。意味を変えない範囲だけ整える）

// 💡 行内の括弧の増減を数える（文字列とコメントの外だけ）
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

// 💡 整形本体（インデント・行末空白・空行・末尾改行を整える）
func formatSource(source string, indentSize int) (string, error) {
	if indentSize < 1 {
		return "", &pySabaError{
			message: "indent_size は1以上にしてください。"}
	}
	text := strings.ReplaceAll(source, "\r\n", "\n")
	text = strings.ReplaceAll(text, "\r", "\n")
	var result []string
	depth, parenDepth, blankRun := 0, 0, 0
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
		return "", nil
	}
	return strings.Join(result, "\n") + "\n", nil
}

// 📌 format サブコマンド（Python版と同じ表示・エラー文面）
func cliFormat(args []string) int {
	var file string
	check, write := false, false
	indent := 2
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--check":
			check = true
		case args[i] == "--write":
			write = true
		case args[i] == "--indent" && i+1 < len(args):
			value, err := strconv.Atoi(args[i+1])
			if err != nil {
				fmt.Fprintln(os.Stderr,
					"エラー: --indent は整数で書いてください:", args[i+1])
				return 2
			}
			indent = value
			i++
		case strings.HasPrefix(args[i], "--indent="):
			text := strings.TrimPrefix(args[i], "--indent=")
			value, err := strconv.Atoi(text)
			if err != nil {
				fmt.Fprintln(os.Stderr,
					"エラー: --indent は整数で書いてください:", text)
				return 2
			}
			indent = value
		case !strings.HasPrefix(args[i], "-") && file == "":
			file = args[i]
		default:
			fmt.Fprintln(os.Stderr, "エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	if file == "" {
		fmt.Fprintln(os.Stderr,
			"使い方: saba format <file.saba> [--check] [--write]"+
				" [--indent N]")
		return 2
	}
	info, statErr := os.Stat(expandHome(file))
	if statErr != nil || info.IsDir() {
		return cliError(&pySabaError{
			message: "ファイル " + file + " が見つかりません。"})
	}
	raw, readErr := os.ReadFile(expandHome(file))
	if readErr != nil {
		return cliError(&pySabaError{
			message: "ファイル " + file + " が見つかりません。"})
	}
	// 💡 Python版は utf-8-sig で読む（BOMは落とす）
	source := strings.TrimPrefix(string(raw), "\ufeff")
	if !utf8.ValidString(source) {
		return cliError(&pySabaError{message: "ファイル " +
			filepath.Base(file) + " はUTF-8で書いてください。"})
	}
	formatted, err := formatSource(source, indent)
	if err != nil {
		return cliError(err)
	}
	if check {
		if formatted == source {
			fmt.Println("整形済みです:", file)
			return 0
		}
		fmt.Fprintln(os.Stderr, "整形が必要です:", file)
		return 1
	}
	if write {
		if formatted != source {
			if err := os.WriteFile(expandHome(file),
				[]byte(formatted), 0o644); err != nil {
				return cliError(err)
			}
		}
		fmt.Println("整形しました:", file)
		return 0
	}
	fmt.Print(formatted)
	return 0
}

// 📌 同期計画の表示（commands.sync_plan。run dry-runと共用）
func printSyncPlan(program *pyNode) error {
	result, err := compilerCall(func() interface{} {
		return fn_commands_sync_plan(pyPosArgs(program))
	})
	if err != nil {
		return err
	}
	plan, ok := result.(*pyDict)
	if !ok {
		return fmt.Errorf("同期計画を読めませんでした。")
	}
	mode, _ := plan.get("mode")
	fmt.Println("command_sync:", pyStr(mode))
	if global, ok := plan.get("global"); ok {
		names := pyStringList(global)
		if len(names) > 0 {
			fmt.Println("  global: " + strings.Join(names, ", "))
		}
	}
	if guilds, ok := plan.get("guilds"); ok {
		if dict, ok := guilds.(*pyDict); ok {
			for _, key := range dict.keys {
				namesValue, _ := dict.get(key)
				fmt.Printf("  guild %s: %s\n", pyStr(key),
					strings.Join(pyStringList(namesValue), ", "))
			}
		}
	}
	return nil
}

// 💡 Pythonの文字列リストをGoの並びへ開く
func pyStringList(value interface{}) []string {
	var out []string
	for _, item := range pyIter(value) {
		out = append(out, pyStr(item))
	}
	return out
}

// 💡 トークンが無いときの文面（Python版 cli.py と同じ）
const tokenMissingMessage = "環境変数 DISCORD_TOKEN が" +
	"設定されていません。トークンはコードへ書かず、" +
	"環境変数で渡してください。"

// 📌 sync サブコマンド（計画表示＋同期だけ実行する）
// 🔐 実同期は既存のGo Discord接続経路（REST）で同期だけを行い、
// 🔐 Gatewayへは接続しない。トークンは環境変数からだけ読む
func cliSync(args []string) int {
	var file, sharedStore string
	dryRun := false
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--dry-run":
			dryRun = true
		case args[i] == "--shared-store" && i+1 < len(args):
			sharedStore = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--shared-store="):
			sharedStore = strings.TrimPrefix(args[i], "--shared-store=")
		case !strings.HasPrefix(args[i], "-") && file == "":
			file = args[i]
		default:
			fmt.Fprintln(os.Stderr, "エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	if file == "" {
		fmt.Fprintln(os.Stderr,
			"使い方: saba sync <file.saba> [--dry-run]"+
				" [--shared-store <file>]")
		return 2
	}
	program, err := loadAndCheck(file)
	if err != nil {
		return cliError(err)
	}
	if err := printSyncPlan(program); err != nil {
		return cliError(err)
	}
	if dryRun {
		fmt.Println("dry-run: Discordへ接続しません。")
		return 0
	}
	// 🔐 トークンは環境変数からだけ読む
	token := os.Getenv("DISCORD_TOKEN")
	if token == "" {
		return cliError(&pySabaError{message: tokenMissingMessage})
	}
	text, err := compileToIR(program)
	if err != nil {
		return cliError(err)
	}
	ir, err := parseIR([]byte(text))
	if err != nil {
		return cliError(err)
	}
	if sharedStore != "" {
		_ = os.Setenv("SABA_SHARED_STORE_PATH", sharedStore)
	}
	vm, err := newVM(ir)
	if err != nil {
		return cliError(err)
	}
	if err := syncCommandsOnly(ir, vm, token); err != nil {
		return cliError(err)
	}
	fmt.Println("コマンド同期が終わりました。")
	return 0
}

// 💡 同期だけを実行する（Gatewayへ接続せずRESTで一括登録する）
// 💡 登録先は同期計画に合わせる（guilds方式は全体用を指定サーバーへ、
// 💡 manualでも saba sync のときは同期する）
func syncCommandsOnly(ir *IR, vm *VM, token string) error {
	client := newDiscordClient(ir, vm, strings.TrimSpace(token))
	defer close(client.done)
	if err := client.verifyToken(); err != nil {
		return err
	}
	plan := client.registrationPlan()
	mode := str(ir.Bot, "sync_mode")
	if mode == "guilds" && len(plan.global) > 0 {
		// 💡 全体用コマンドを指定サーバーへ写して即時反映する
		for _, gv := range list(ir.Bot, "sync_guild_ids") {
			guildID := toText(gv)
			plan.guilds[guildID] = append(
				append([]interface{}{}, plan.global...),
				plan.guilds[guildID]...)
		}
		plan.global = []interface{}{}
	}
	if len(plan.global) > 0 {
		path := "/applications/" + url.PathEscape(client.appID) +
			"/commands"
		if _, _, err := client.rest("PUT", path, plan.global); err != nil {
			return err
		}
		client.logf("全体用コマンドを同期しました（%d件）。",
			len(plan.global))
	}
	guildIDs := make([]string, 0, len(plan.guilds))
	for guildID := range plan.guilds {
		guildIDs = append(guildIDs, guildID)
	}
	sort.Strings(guildIDs)
	for _, guildID := range guildIDs {
		commands := plan.guilds[guildID]
		path := "/applications/" + url.PathEscape(client.appID) +
			"/guilds/" + url.PathEscape(guildID) + "/commands"
		if _, _, err := client.rest("PUT", path, commands); err != nil {
			return err
		}
		client.logf("サーバー %s へコマンドを同期しました（%d件）。",
			guildID, len(commands))
	}
	return nil
}

// 📌 new の生成物（ops.py _project_files の中身そのまま）
var projectTemplates = map[string]string{
	"minimal": `# 📌 {name} のBot
bot "{name}" {
  intents guilds
}

on ready {
  log "ログインしました"
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
`,
	"greeting": `# 📌 {name} のBot
bot "{name}" {
  intents guilds, guild_messages, message_content
}

on ready {
  log "挨拶Botが起動しました"
}

on message {
  if message.author.bot {
    stop
  }
  if message.content contains "おはよう" {
    reply "おはようございます、{member.mention} さん"
  }
}

command hello {
  description "挨拶します"
  reply "こんにちは、{member.mention} さん"
}
`,
	"points": `# 📌 {name} のBot
bot "{name}" {
  intents guilds, guild_messages, message_content
}

store member {
  points: number default 0
}

on ready {
  log "ポイントBotが起動しました"
}

on message {
  if message.content contains "おはよう" {
    member_store.points += 1
    reply "おはようございます。ポイントは {member_store.points} です"
  }
}

command points {
  description "自分のポイントを確認します"
  reply ephemeral "ポイント: {member_store.points}"
}
`,
}

var projectExpectations = map[string]string{
	"minimal": `{
  "expect": {
    "command:ping": [
      "pong"
    ]
  }
}
`,
	"greeting": `{
  "expect": {
    "message": [
      "おはようございます"
    ],
    "command:hello": [
      "こんにちは"
    ]
  }
}
`,
	"points": `{
  "expect": {
    "message": [
      "ポイントは 1"
    ],
    "command:points": [
      "ポイント:"
    ]
  }
}
`,
}

// 💡 README.md
const projectReadme = `# {name}

SabaLang で書いた Discordbot です。

## 動作確認（Discordへ接続しません）

` + "`" + `` + "`" + `` + "`" + `bash
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
` + "`" + `` + "`" + `` + "`" + `

テンプレートによっては、dry-runで指定するコマンド名が
` + "`" + `hello` + "`" + ` や ` + "`" + `points` + "`" + ` の場合があります。その場合は
` + "`" + `bot.saba` + "`" + ` の ` + "`" + `command` + "`" + ` 名に合わせてください。


## 実接続

トークンは環境変数 ` + "`" + `DISCORD_TOKEN` + "`" + ` で渡します。コードや
Gitへ書かないでください。Discord側の準備（アプリ作成、Bot追加、
特権intent、招待）は、SabaLangの「はじめに」を参照してください。

Windows（PowerShell）:

` + "`" + `` + "`" + `` + "`" + `powershell
$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput
saba doctor bot.saba
saba run bot.saba
` + "`" + `` + "`" + `` + "`" + `

Windows（コマンドプロンプト）:

` + "`" + `` + "`" + `` + "`" + `bat
set /p DISCORD_TOKEN=Discord Bot Token:
saba doctor bot.saba
saba run bot.saba
` + "`" + `` + "`" + `` + "`" + `

macOS／Linux:

` + "`" + `` + "`" + `` + "`" + `bash
read -rsp "Discord Bot Token: " DISCORD_TOKEN
echo
export DISCORD_TOKEN
saba doctor bot.saba
saba run bot.saba
` + "`" + `` + "`" + `` + "`" + `

任意で、エラー通知先チャンネルのIDを
` + "`" + `SABA_ERROR_CHANNEL_ID` + "`" + ` に設定できます。同じエラーの通知は
60秒に1回までへ抑えます。store の保存先は
` + "`" + `SABA_STORE_PATH` + "`" + ` でも変えられます。複数Botで共有する
store（` + "`" + `shared` + "`" + ` と書いた項目）は、共有するBot全員に同じ
ファイルを ` + "`" + `SABA_SHARED_STORE_PATH` + "`" + ` で指定してください。ログは
` + "`" + `SABA_LOG_LEVEL` + "`" + ` / ` + "`" + `SABA_LOG_FORMAT` + "`" + ` / ` + "`" + `SABA_LOG_FILE` + "`" + ` で
変えられます。実接続中にソースを読み直す場合は
` + "`" + `saba run --watch bot.saba` + "`" + ` を使います。

## Docker

` + "`" + `` + "`" + `` + "`" + `bash
cp .env.example .env  # DISCORD_TOKEN を入れる
docker compose up -d --build
` + "`" + `` + "`" + `` + "`" + `

## systemd

` + "`" + `deploy/sabalang.service` + "`" + ` は配置例です。パスと利用者を
環境に合わせて直してから使ってください。
`

// 💡 .env.example
const projectEnvExample = `# 💡 実接続に必要。値はGitへ入れない
DISCORD_TOKEN=
# 💡 任意。エラー通知先チャンネルのID（数字だけ）
SABA_ERROR_CHANNEL_ID=
# 💡 任意。store の保存先
SABA_STORE_PATH=
# 💡 共有storeを使う場合。共有するBot全員に同じファイル
SABA_SHARED_STORE_PATH=
# 💡 任意。ログのレベル（debug/info/warn/error）
SABA_LOG_LEVEL=
# 💡 任意。ログの形式（text/json）
SABA_LOG_FORMAT=
# 💡 任意。ログファイル（大きさで回ります）
SABA_LOG_FILE=
`

// 💡 .gitignore
const projectGitignore = `.env
.env.*
!.env.example
*.store.db
*.store.db-wal
*.store.db-shm
recordings/
data/
__pycache__/
`

// 💡 Dockerfile
const projectDockerfile = `FROM python:3.12-slim
WORKDIR /app
RUN pip install --no-cache-dir \
    "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v{version}"
COPY bot.saba ./bot.saba
RUN mkdir -p /app/data
VOLUME ["/app/data"]
CMD ["saba", "run", "--store", "/app/data/bot.store.db", "bot.saba"]
`

// 💡 docker-compose.yml
const projectCompose = `services:
  bot:
    build: .
    container_name: {name}
    restart: unless-stopped
    env_file:
      - .env
    volumes:
      - ./data:/app/data
`

// 💡 deploy/sabalang.service
const projectService = `[Unit]
Description={name} (SabaLang Discordbot)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=sabalang
WorkingDirectory=/opt/{name}
EnvironmentFile=/etc/{name}.env
ExecStart=/usr/local/bin/saba run --store /var/lib/{name}/bot.store.db /opt/{name}/bot.saba
Restart=on-failure
RestartSec=10
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ReadWritePaths=/var/lib/{name}

[Install]
WantedBy=multi-user.target
`

// 📌 run の引数（Python版 cli.py の run と同じ範囲）
type runOptions struct {
	file, install, emoji string
	dryRun, dm, watch    bool
	finishPlayback       bool
	seen                 map[string]bool
	message, command     *string
	contextUser          *string
	contextMessage       *string
	autocomplete         *string
	button, selectArg    *string
	modal, event         *string
	schedule             *string
	store, sharedStore   *string
	logLevel, logFormat  *string
	options, fields      []string
}

// 💡 run の引数を読む。読めなければ終了コードを返す
func parseRunArgs(args []string) (*runOptions, int) {
	opts := &runOptions{install: "guild", emoji: "📌",
		seen: map[string]bool{}}
	valueFlags := map[string]**string{
		"--message": &opts.message, "--command": &opts.command,
		"--context-user":    &opts.contextUser,
		"--context-message": &opts.contextMessage,
		"--autocomplete":    &opts.autocomplete,
		"--button":          &opts.button, "--select": &opts.selectArg,
		"--modal": &opts.modal, "--event": &opts.event,
		"--schedule": &opts.schedule, "--store": &opts.store,
		"--shared-store": &opts.sharedStore,
		"--log-level":    &opts.logLevel, "--log-format": &opts.logFormat,
	}
	for i := 0; i < len(args); i++ {
		arg := args[i]
		name, inline, hasInline := arg, "", false
		if strings.HasPrefix(arg, "--") {
			if cut := strings.Index(arg, "="); cut >= 0 {
				name, inline, hasInline = arg[:cut], arg[cut+1:], true
			}
		}
		value := func() (string, bool) {
			if hasInline {
				return inline, true
			}
			if i+1 < len(args) {
				i++
				return args[i], true
			}
			fmt.Fprintln(os.Stderr, "エラー:", name, "には値が必要です。")
			return "", false
		}
		switch {
		case name == "--dry-run" && !hasInline:
			opts.dryRun = true
			opts.seen[name] = true
		case name == "--dm" && !hasInline:
			opts.dm = true
			opts.seen[name] = true
		case name == "--watch" && !hasInline:
			opts.watch = true
			opts.seen[name] = true
		case name == "--finish-playback" && !hasInline:
			opts.finishPlayback = true
			opts.seen[name] = true
		case name == "--option" || name == "--field":
			text, ok := value()
			if !ok {
				return nil, 2
			}
			opts.seen[name] = true
			if name == "--option" {
				opts.options = append(opts.options, text)
			} else {
				opts.fields = append(opts.fields, text)
			}
		case name == "--emoji" || name == "--install":
			text, ok := value()
			if !ok {
				return nil, 2
			}
			opts.seen[name] = true
			if name == "--emoji" {
				opts.emoji = text
			} else {
				opts.install = text
			}
		case valueFlags[name] != nil:
			text, ok := value()
			if !ok {
				return nil, 2
			}
			opts.seen[name] = true
			*valueFlags[name] = &text
		case !strings.HasPrefix(arg, "-") && opts.file == "":
			opts.file = arg
		default:
			fmt.Fprintln(os.Stderr, "エラー: 知らない引数です:", arg)
			return nil, 2
		}
	}
	if opts.install != "guild" && opts.install != "user" {
		fmt.Fprintln(os.Stderr,
			"エラー: --install は guild か user です:", opts.install)
		return nil, 2
	}
	if opts.logLevel != nil {
		switch *opts.logLevel {
		case "debug", "info", "warn", "error":
		default:
			fmt.Fprintln(os.Stderr, "エラー: --log-level は "+
				"debug、info、warn、error のどれかです:", *opts.logLevel)
			return nil, 2
		}
	}
	if opts.logFormat != nil && *opts.logFormat != "text" &&
		*opts.logFormat != "json" {
		fmt.Fprintln(os.Stderr,
			"エラー: --log-format は text か json です:", *opts.logFormat)
		return nil, 2
	}
	return opts, 0
}

// 💡 ノード項目を文字列で読む（無ければ空）
func nodeText(node *pyNode, field string) string {
	if node == nil {
		return ""
	}
	value := node.fields[field]
	if value == nil {
		return ""
	}
	return pyStr(value)
}

// 💡 ノード項目の真偽
func nodeBool(node *pyNode, field string) bool {
	return node != nil && pyTruthy(node.fields[field])
}

// 💡 コマンドの修飾名（pathがあれば空白区切り）
func qualifiedName(node *pyNode) string {
	path := pyStringList(node.fields["path"])
	if len(path) > 0 {
		return strings.Join(path, " ")
	}
	return nodeText(node, "name")
}

// 💡 共有storeを使う宣言があるか（store.has_shared_store と同じ）
func hasSharedStore(program *pyNode) bool {
	for _, entry := range pyIter(program.fields["stores"]) {
		decl := entry.(*pyNode)
		for _, fieldEntry := range pyIter(decl.fields["fields"]) {
			field := fieldEntry.(*pyNode)
			if nodeBool(decl, "shared") || nodeBool(field, "shared") {
				return true
			}
		}
	}
	for _, entry := range pyIter(program.fields["histories"]) {
		if nodeBool(entry.(*pyNode), "shared") {
			return true
		}
	}
	bot := program.fields["bot"].(*pyNode)
	return len(pyIter(bot.fields["env_override"])) > 0
}

// 💡 Bot専用の保存先が要るか（store.needs_private_store の近似）
func needsPrivateStore(program *pyNode) bool {
	if len(pyIter(program.fields["reminders"])) > 0 {
		return true
	}
	for _, entry := range pyIter(program.fields["histories"]) {
		if !nodeBool(entry.(*pyNode), "shared") {
			return true
		}
	}
	for _, entry := range pyIter(program.fields["stores"]) {
		decl := entry.(*pyNode)
		for _, fieldEntry := range pyIter(decl.fields["fields"]) {
			field := fieldEntry.(*pyNode)
			if !nodeBool(decl, "shared") && !nodeBool(field, "shared") {
				return true
			}
		}
	}
	return false
}

// 📌 dry-runヘッダ（Python版 _cmd_run の表示そのまま）
func printDryRunHeader(program *pyNode, opts *runOptions) error {
	bot := program.fields["bot"].(*pyNode)
	fmt.Println("dry-run: Discordへ接続しません。")
	fmt.Println("Bot:", nodeText(bot, "name"))
	intents := strings.Join(pyStringList(bot.fields["intents"]), ", ")
	if intents == "" {
		intents = "なし"
	}
	fmt.Println("intents:", intents)
	slash := pyProgramCommands(program, false).(*pyList)
	for _, entry := range slash.items {
		command := entry.(*pyNode)
		fmt.Printf("command /%s: %s\n", qualifiedName(command),
			nodeText(command, "description"))
	}
	for _, entry := range pyIter(program.fields["context_menus"]) {
		command := entry.(*pyNode)
		kind := "message"
		if nodeText(command, "kind") == "context_user" {
			kind = "user"
		}
		fmt.Printf("context_menu %s %s\n", kind,
			nodeText(command, "name"))
	}
	for _, entry := range pyIter(program.fields["prefix_commands"]) {
		command := entry.(*pyNode)
		prefix := nodeText(command, "prefix")
		if prefix == "" {
			prefix = nodeText(bot, "prefix")
		}
		fmt.Printf("prefix_command %s%s: %s\n", prefix,
			nodeText(command, "name"),
			nodeText(command, "description"))
	}
	if err := printSyncPlan(program); err != nil {
		return err
	}
	for _, entry := range pyIter(program.fields["handlers"]) {
		handler := entry.(*pyNode)
		suffix := ""
		if target := nodeText(handler, "target_id"); target != "" {
			suffix = " " + target
		}
		fmt.Printf("on %s%s\n", nodeText(handler, "event"), suffix)
	}
	for _, entry := range pyIter(program.fields["modals"]) {
		modal := entry.(*pyNode)
		fmt.Printf("modal %s: %s\n", nodeText(modal, "id"),
			nodeText(modal, "title"))
	}
	for _, entry := range pyIter(program.fields["stores"]) {
		decl := entry.(*pyNode)
		var fields []string
		for _, fieldEntry := range pyIter(decl.fields["fields"]) {
			field := fieldEntry.(*pyNode)
			text := nodeText(field, "name") + ": " +
				nodeText(field, "type_name")
			if nodeBool(decl, "shared") || nodeBool(field, "shared") {
				text += " shared"
			}
			fields = append(fields, text)
		}
		fmt.Printf("store %s: %s\n", nodeText(decl, "scope"),
			strings.Join(fields, ", "))
	}
	for _, entry := range pyIter(program.fields["histories"]) {
		decl := entry.(*pyNode)
		suffix := ""
		if nodeBool(decl, "shared") {
			suffix = " shared"
		}
		fmt.Printf("history %s: limit %s%s\n", nodeText(decl, "name"),
			pyStr(decl.fields["limit"]), suffix)
	}
	if hasSharedStore(program) {
		shared := "メモリ内（dry-run）"
		if opts.sharedStore != nil {
			shared = *opts.sharedStore
		}
		fmt.Println("shared store:", shared)
	}
	for _, entry := range pyIter(program.fields["schedules"]) {
		decl := entry.(*pyNode)
		var timing string
		if nodeText(decl, "kind") == "daily" {
			timing = "daily at " + nodeText(decl, "time_text") + " " +
				nodeText(decl, "timezone_name")
		} else {
			timing = "every " + pyStr(decl.fields["interval_seconds"]) +
				" seconds"
		}
		scope := "global"
		if nodeBool(decl, "per_guild") {
			scope = "per guild"
		}
		fmt.Printf("schedule %s: %s (%s)\n", nodeText(decl, "name"),
			timing, scope)
	}
	for _, entry := range pyIter(program.fields["reminders"]) {
		decl := entry.(*pyNode)
		var params []string
		for _, pair := range pyIter(decl.fields["params"]) {
			items := pyIter(pair)
			if len(items) > 0 {
				params = append(params, pyStr(items[0]))
			}
		}
		fmt.Printf("reminder %s(%s)\n", nodeText(decl, "name"),
			strings.Join(params, ", "))
	}
	fmt.Println("timezone:", nodeText(bot, "timezone_name"))
	if mode := nodeText(bot, "shard_mode"); mode != "" {
		count := "None"
		if bot.fields["shard_count"] != nil {
			count = pyStr(bot.fields["shard_count"])
		}
		fmt.Printf("sharding: %s count=%s ids=%s\n", mode, count,
			pyRepr(bot.fields["shard_ids"]))
	}
	logLevel := nodeText(bot, "log_level")
	if opts.logLevel != nil {
		logLevel = *opts.logLevel
	}
	logFormat := nodeText(bot, "log_format")
	if opts.logFormat != nil {
		logFormat = *opts.logFormat
	}
	fmt.Printf("logging: level=%s format=%s\n", logLevel, logFormat)
	allowHosts := pyStringList(bot.fields["http_allow_hosts"])
	allowLocal := pyStringList(bot.fields["http_allow_local"])
	if len(allowHosts) > 0 || len(allowLocal) > 0 {
		text := "http allow: " + strings.Join(allowHosts, ", ")
		if len(allowLocal) > 0 {
			text += " allow_local: " + strings.Join(allowLocal, ", ")
		}
		text += " timeout=" + pyStr(bot.fields["http_timeout"]) +
			" max_bytes=" + pyStr(bot.fields["http_max_bytes"])
		fmt.Println(text)
	}
	if names := pyStringList(bot.fields["env_allow"]); len(names) > 0 {
		// 💡 名前だけ出し、値は出さない
		fmt.Println("env allow:", strings.Join(names, ", "))
	}
	if names := pyStringList(bot.fields["env_override"]); len(names) > 0 {
		fmt.Println("env override:", strings.Join(names, ", "))
	}
	if nodeBool(bot, "guild_leave") {
		fmt.Println("guild_leave: enabled（退出は明示文だけ）")
	}
	if pyStr(bot.fields["speech_max_chars"]) != "200" ||
		nodeText(bot, "speech_on_exceed") != "error" {
		fmt.Printf("speech: max_chars=%s on_exceed=%s\n",
			pyStr(bot.fields["speech_max_chars"]),
			nodeText(bot, "speech_on_exceed"))
	}
	if nodeBool(bot, "execution_log") {
		fmt.Println("execution_log: enabled")
	}
	if entries := pyIter(bot.fields["external_commands"]); len(entries) > 0 {
		var names []string
		for _, entry := range entries {
			names = append(names, nodeText(entry.(*pyNode), "name"))
		}
		fmt.Println("external_commands:", strings.Join(names, ", "))
	}
	if nodeText(bot, "owner_env") != "" ||
		len(pyIter(bot.fields["owner_ids"])) > 0 {
		fmt.Println("bot owner: 設定あり（値は表示しません）")
	}
	if names := pyStringList(program.fields["extensions"]); len(names) > 0 {
		fmt.Println("extensions:", strings.Join(names, ", "))
	}
	if files := pyStringList(program.fields["source_files"]); len(files) > 1 {
		fmt.Println("files:", strings.Join(files, ", "))
	}
	return nil
}

// 📌 dry-runの偽Discord文脈（fake.py の既定値へ寄せる）

// 💡 偽メンバー（FakeMember の既定値）
func fakeMember(name string, permissions []string) *ordered {
	if name == "" {
		name = "tester"
	}
	perms := make([]interface{}, len(permissions))
	for i, name := range permissions {
		perms[i] = name
	}
	return newOrdered(
		"id", "100000000000000001", "name", name,
		"display_name", "テスター", "global_name", "テスター",
		"nickname", "", "mention", "<@100000000000000001>",
		"bot", false, "roles", []interface{}{},
		"role_ids", []interface{}{}, "role_names", []interface{}{},
		"permissions", perms, "voice_channel", nil,
		"avatar_url", "https://cdn.discordapp.com/embed/avatars/0.png",
		"joined_at", "2026-01-01T00:00:00+00:00",
		"created_at", "2025-01-01T00:00:00+00:00",
		"status", "online", "activity", "",
		"color", "#000000", "top_role", nil)
}

// 💡 偽チャンネル（FakeChannel の既定値）
func fakeChannel(id, name, kind string) *ordered {
	if id == "" {
		id = "200000000000000001"
	}
	if name == "" {
		name = "general"
	}
	if kind == "" {
		kind = "text"
	}
	return newOrdered(
		"id", id, "name", name, "type", kind,
		"mention", "<#"+id+">", "topic", "",
		"parent_id", nil, "position", float64(0),
		"voice", kind == "voice" || kind == "stage_voice",
		"slowmode_delay", float64(0), "nsfw", false,
		"members", []interface{}{}, "overwrites", []interface{}{},
		"created_at", "2026-01-01T00:00:00+00:00")
}

// 💡 偽ロール（FakeRole の既定値）
func fakeRole(id, name string) *ordered {
	if id == "" {
		id = "600000000000000001"
	}
	if name == "" {
		name = "member"
	}
	return newOrdered(
		"id", id, "name", name, "mention", "<@&"+id+">",
		"color", "#99AAB5", "position", float64(1),
		"managed", false, "hoist", false, "mentionable", false,
		"permissions", []interface{}{}, "members", []interface{}{},
		"member_count", float64(0),
		"created_at", "2026-01-01T00:00:00+00:00")
}

// 💡 偽サーバー（FakeGuild の既定値）
func fakeGuild(channels, roles []interface{}) *ordered {
	if channels == nil {
		channels = []interface{}{fakeChannel("", "", "")}
	}
	if roles == nil {
		roles = []interface{}{fakeRole("", "")}
	}
	owner := fakeMember("owner", nil)
	owner.set("id", "100000000000000099")
	owner.set("display_name", "オーナー")
	owner.set("mention", "<@100000000000000099>")
	return newOrdered(
		"id", "300000000000000001", "name", "テストサーバー",
		"member_count", float64(10),
		"channels", channels, "roles", roles,
		"members", []interface{}{}, "owner", owner,
		"owner_id", "100000000000000099",
		"description", "", "icon_url", "", "banner_url", "",
		"premium_tier", float64(0), "boost_count", float64(0),
		"afk_timeout", float64(300), "preferred_locale", "ja",
		"created_at", "2025-01-01T00:00:00+00:00")
}

// 💡 DM文脈の空サーバー
func fakeDMGuild() *ordered {
	guild := fakeGuild([]interface{}{}, []interface{}{})
	guild.set("id", "")
	guild.set("name", "")
	guild.set("member_count", float64(0))
	return guild
}

// 💡 偽添付（FakeAttachment の既定値）
func fakeAttachment(filename string) *ordered {
	if filename == "" {
		filename = "file.png"
	}
	return newOrdered(
		"id", "700000000000000001", "filename", filename,
		"name", filename, "size", float64(1024),
		"content_type", "image/png",
		"url", "https://cdn.discordapp.com/attachments/example/file.png",
		"width", float64(0), "height", float64(0), "description", "",
		"spoiler", strings.HasPrefix(filename, "SPOILER_"))
}

// 💡 偽メッセージ
func fakeMessage(content string, author, channel,
	guild interface{}) *ordered {
	return newOrdered(
		"id", "400000000000000001", "content", content,
		"author", author, "channel", channel,
		"channel_id", "200000000000000001",
		"guild", guild, "guild_id", "300000000000000001",
		"attachments", []interface{}{}, "embeds", []interface{}{},
		"attachment_count", float64(0), "embed_count", float64(0),
		"created_at", "2026-01-01T00:00:00+00:00",
		"pinned", false)
}

// 💡 dry-run文脈の土台（既存の決定的文脈へ偽Discordの値を重ねる）
func cliDryContext(program *pyNode) map[string]interface{} {
	bot := program.fields["bot"].(*pyNode)
	ctx := dryRunContext()
	shardCount := float64(1)
	if bot.fields["shard_count"] != nil {
		if value, err := strconv.ParseFloat(
			pyStr(bot.fields["shard_count"]), 64); err == nil {
			shardCount = value
		}
	}
	var shardIDs []interface{}
	for _, entry := range pyIter(bot.fields["shard_ids"]) {
		if value, err := strconv.ParseFloat(pyStr(entry), 64); err == nil {
			shardIDs = append(shardIDs, value)
		}
	}
	if shardIDs == nil {
		shardIDs = []interface{}{}
	}
	status := nodeText(bot, "presence_status")
	if status == "" {
		status = "online"
	}
	activity := ""
	if kind := nodeText(bot, "presence_activity"); kind != "" &&
		kind != "none" {
		activity = nodeText(bot, "presence_text")
	}
	ctx["bot"] = newOrdered(
		"id", "100000000000000000", "name", nodeText(bot, "name"),
		"mention", "<@100000000000000000>",
		"ping", float64(42), "uptime", float64(0),
		"status", status, "activity", activity,
		"timezone", nodeText(bot, "timezone_name"),
		"shard_count", shardCount, "shard_ids", shardIDs,
		"permissions", []interface{}{})
	member := fakeMember("", nil)
	channel := fakeChannel("", "", "")
	guild := fakeGuild(nil, nil)
	ctx["member"] = member
	ctx["author"] = member
	ctx["user"] = member
	ctx["channel"] = channel
	ctx["thread"] = channel
	ctx["guild"] = guild
	ctx["message"] = fakeMessage("", member, channel, guild)
	ctx["messages"] = &listValue{
		items: []interface{}{ctx["message"]}}
	ctx["target"] = fakeMember("target", nil)
	return ctx
}

// 💡 文脈を浅く複製する
func cloneContext(ctx map[string]interface{}) map[string]interface{} {
	out := map[string]interface{}{}
	for key, value := range ctx {
		out[key] = value
	}
	return out
}

// 📌 アクション表示（cli.py _print_actions の移植）

// 💡 アクションの対象名
func actionTargetName(action *ordered) string {
	if target := obj(action.get("target")); target != nil {
		return toText(target["name"])
	}
	if channel := action.get("channel"); channel != nil {
		if record := obj(channel); record != nil {
			return toText(record["name"])
		}
		// 💡 Go実行系はchannelにIDだけを載せるため名前は出さない
		return ""
	}
	if args, ok := listItems(action.get("args")); ok && len(args) > 0 {
		if record := obj(args[0]); record != nil {
			return toText(record["name"])
		}
	}
	return ""
}

// 💡 1段分のアクションを表示する
func printActions(label string, actions []*ordered) {
	for _, action := range actions {
		kind := toText(action.get("kind"))
		text := toText(action.get("text"))
		// 💡 Go実行系のkindをPython版の表示名へ寄せる
		switch kind {
		case "show_modal":
			kind = "modal"
		case "disable_components":
			kind = "disable"
		case "action", "host_call":
			kind = toText(action.get("name"))
		case "remind":
			kind = "reminder_scheduled"
			text = toText(action.get("name"))
		}
		suffix := ""
		if action.get("ephemeral") == true {
			suffix = " (ephemeral)"
		}
		payload := obj(action.get("payload"))
		if payload != nil && payload["silent"] == true {
			suffix += " (silent)"
		}
		reason := ""
		if options := obj(action.get("options")); options != nil {
			if value := toText(options["reason"]); value != "" {
				reason = " reason=" + value
			}
		}
		line := fmt.Sprintf("[%s:%s] %s %s%s%s", label, kind,
			actionTargetName(action), text, suffix, reason)
		fmt.Println(strings.ReplaceAll(line, "  ", " "))
		if embeds, ok := listItems(action.get("embeds")); ok {
			for _, entry := range embeds {
				embed := obj(entry)
				fmt.Println(strings.TrimRight(fmt.Sprintf(
					"[%s:embed] %s %s", label, toText(embed["title"]),
					toText(embed["description"])), " "))
			}
		}
		if payload != nil {
			if entries, ok := listItems(payload["attachments"]); ok {
				for _, entry := range entries {
					fmt.Printf("[%s:attach] %s\n", label,
						toText(obj(entry)["filename"]))
				}
			}
			if entries, ok := listItems(payload["stickers"]); ok {
				for _, entry := range entries {
					name := toText(entry)
					if record := obj(entry); record != nil {
						name = toText(record["name"])
					}
					fmt.Printf("[%s:sticker] %s\n", label, name)
				}
			}
			if entries, ok := listItems(payload["media_urls"]); ok {
				for _, entry := range entries {
					urlText := toText(entry)
					if pair, ok := listItems(entry); ok && len(pair) > 1 {
						urlText = toText(pair[1])
					}
					fmt.Printf("[%s:media] %s\n", label, urlText)
				}
			}
			if poll := obj(payload["poll"]); poll != nil {
				fmt.Printf("[%s:poll] %s\n", label,
					toText(poll["question"]))
			}
			if payload["layout"] != nil {
				fmt.Printf("[%s:layout] Components V2\n", label)
			}
		}
		if buttons, ok := listItems(action.get("buttons")); ok {
			for _, entry := range buttons {
				button := obj(entry)
				fmt.Printf("[%s:button] %s: %s\n", label,
					toText(button["id"]), toText(button["label"]))
			}
		}
		if selects, ok := listItems(action.get("selects")); ok {
			for _, entry := range selects {
				sel := obj(entry)
				var values []string
				if options, ok := listItems(sel["options"]); ok {
					for _, optionEntry := range options {
						values = append(values,
							toText(obj(optionEntry)["value"]))
					}
				}
				fmt.Printf("[%s:select] %s: %s\n", label,
					toText(sel["id"]), strings.Join(values, ", "))
			}
		}
		if toText(action.get("kind")) == "show_modal" {
			fmt.Printf("[%s:modal] %s: %s\n", label,
				toText(action.get("modal")),
				toText(action.get("title")))
		}
	}
	if len(actions) == 0 {
		fmt.Printf("[%s] 返信はありませんでした。\n", label)
	}
}

// 📌 dry-run実行（Python版 _cmd_run の順序で流す）

// 💡 --option key=value の値を軽く型変換する
func parseOptionValue(text string) interface{} {
	if text == "true" || text == "false" {
		return text == "true"
	}
	if value, err := strconv.ParseInt(text, 10, 64); err == nil {
		return float64(value)
	}
	if value, err := strconv.ParseFloat(text, 64); err == nil {
		return value
	}
	return text
}

// 💡 スラッシュコマンドを名前で探す（"/"区切りも受ける）
func findSlashCommand(program *pyNode, name string) *pyNode {
	slash := pyProgramCommands(program, false).(*pyList)
	for _, entry := range slash.items {
		command := entry.(*pyNode)
		if qualifiedName(command) == name {
			return command
		}
	}
	normalized := strings.Join(
		strings.Fields(strings.ReplaceAll(name, "/", " ")), " ")
	for _, entry := range slash.items {
		command := entry.(*pyNode)
		if qualifiedName(command) == normalized {
			return command
		}
	}
	return nil
}

// 💡 ファイル名付きエラー（Python版 SabaError と同じ形）
func fileError(program *pyNode, message string) error {
	filename := pyStr(program.fields["filename"])
	if abs, err := filepath.Abs(filename); err == nil {
		filename = abs
	}
	return &pySabaError{message: message, filename: filename}
}

// 💡 行番号つきファイルエラー
func fileLineError(program *pyNode, message string,
	line interface{}) error {
	filename := pyStr(program.fields["filename"])
	if abs, err := filepath.Abs(filename); err == nil {
		filename = abs
	}
	return &pySabaError{message: message, line: line,
		filename: filename}
}

// 💡 コマンド実行時のメンバー権限（cli.py と同じ並び）
var dryRunPermissions = []string{
	"kick_members", "ban_members", "moderate_members",
	"manage_roles", "manage_channels", "manage_messages",
	"manage_guild", "connect", "speak", "read_message_history",
	"send_polls", "manage_nicknames", "create_instant_invite",
	"manage_webhooks", "view_audit_log", "manage_threads",
	"create_public_threads", "create_private_threads",
	"send_messages_in_threads", "manage_events",
	"create_expressions", "manage_expressions", "use_soundboard",
	"mute_members", "deafen_members", "move_members",
	"attach_files", "embed_links", "use_external_stickers",
	"use_external_emojis", "send_messages", "view_channel",
	"add_reactions",
}

// 💡 コマンド・イベント実行用の文脈（cli.py の偽オブジェクト構成）
func commandContext(base map[string]interface{},
	opts *runOptions) map[string]interface{} {
	ctx := cloneContext(base)
	member := fakeMember("", dryRunPermissions)
	voice := fakeChannel("200000000000000003", "vc", "voice")
	member.set("voice_channel", voice)
	channels := []interface{}{
		fakeChannel("", "ようこそ", ""),
		fakeChannel("200000000000000002", "general", ""),
		voice,
	}
	roles := []interface{}{
		fakeRole("", "member"),
		fakeRole("600000000000000002", "運営"),
	}
	guild := fakeGuild(channels, roles)
	if opts.dm {
		guild = fakeDMGuild()
	}
	ctx["member"] = member
	ctx["author"] = member
	ctx["user"] = member
	ctx["guild"] = guild
	ctx["channel"] = channels[1]
	ctx["voice_channel"] = voice
	return ctx
}

// 💡 オプション値を型に合わせて偽オブジェクトへ替える
func convertOptionValue(typeName string, value interface{}) interface{} {
	text := fmt.Sprintf("%v", value)
	if textValue, ok := value.(string); ok {
		text = textValue
	}
	switch typeName {
	case "member", "user":
		return fakeMember(text, nil)
	case "channel", "text_channel":
		return fakeChannel("", text, "")
	case "voice_channel":
		return fakeChannel("", text, "voice")
	case "role":
		return fakeRole("", text)
	case "mentionable":
		member := fakeMember(text, nil)
		return newOrdered(
			"id", "100000000000000001", "name", text,
			"mention", "<@100000000000000001>", "kind", "member",
			"target", member)
	case "attachment":
		return fakeAttachment(text)
	}
	return value
}

// 💡 プレフィックスコマンドの引数を分ける（引用符を尊重する）
func splitPrefixArgs(text string) ([]string, bool) {
	var tokens []string
	var current strings.Builder
	inQuote := false
	escaped := false
	hasToken := false
	for _, char := range text {
		switch {
		case escaped:
			current.WriteRune(char)
			escaped = false
		case char == '\\' && inQuote:
			escaped = true
		case char == '"':
			inQuote = !inQuote
			hasToken = true
		case !inQuote && (char == ' ' || char == '\t'):
			if hasToken || current.Len() > 0 {
				tokens = append(tokens, current.String())
				current.Reset()
				hasToken = false
			}
		default:
			current.WriteRune(char)
			hasToken = true
		}
	}
	if inQuote {
		return nil, false
	}
	if hasToken || current.Len() > 0 {
		tokens = append(tokens, current.String())
	}
	return tokens, true
}

// 💡 プレフィックスコマンドの使い方の行
func prefixUsage(command *pyNode, prefix string) string {
	parts := []string{prefix + nodeText(command, "name")}
	for _, entry := range pyIter(command.fields["options"]) {
		option := entry.(*pyNode)
		shown := "<" + nodeText(option, "name") + ">"
		if choices := pyIter(option.fields["choices"]); len(choices) > 0 {
			var values []string
			for _, choice := range choices {
				values = append(values,
					nodeText(choice.(*pyNode), "value"))
			}
			shown = "<" + strings.Join(values, "|") + ">"
		}
		if nodeBool(option, "required") {
			parts = append(parts, shown)
		} else {
			parts = append(parts, "["+shown[1:len(shown)-1]+"]")
		}
	}
	return strings.Join(parts, " ")
}

// 💡 メッセージがプレフィックスコマンドなら実行して true を返す
func runPrefixMessage(vm *VM, program *pyNode, content string,
	ctx map[string]interface{}) (bool, error) {
	bot := program.fields["bot"].(*pyNode)
	var matched *pyNode
	matchedPrefix, argText := "", ""
	for _, entry := range pyIter(program.fields["prefix_commands"]) {
		command := entry.(*pyNode)
		prefix := nodeText(command, "prefix")
		if prefix == "" {
			prefix = nodeText(bot, "prefix")
		}
		if prefix == "" || !strings.HasPrefix(content, prefix) {
			continue
		}
		rest := content[len(prefix):]
		head, tail := rest, ""
		if cut := strings.Index(rest, " "); cut >= 0 {
			head, tail = rest[:cut], strings.TrimSpace(rest[cut+1:])
		}
		names := append([]string{nodeText(command, "name")},
			pyStringList(command.fields["aliases"])...)
		for _, name := range names {
			if strings.EqualFold(strings.TrimSpace(head), name) &&
				len(prefix) > len(matchedPrefix) {
				matched, matchedPrefix, argText = command, prefix, tail
			}
		}
	}
	if matched == nil {
		return false, nil
	}
	usage := prefixUsage(matched, matchedPrefix)
	notice := func(text string) (bool, error) {
		vm.actions = append(vm.actions, newOrdered(
			"kind", "reply", "text", text+"\n使い方: "+usage,
			"ephemeral", false))
		return true, nil
	}
	var tokens []string
	if argText != "" {
		var ok bool
		tokens, ok = splitPrefixArgs(argText)
		if !ok {
			return notice("引数の引用符が閉じていません。")
		}
	}
	values := map[string]interface{}{}
	index := 0
	options := pyIter(matched.fields["options"])
	for position, entry := range options {
		option := entry.(*pyNode)
		name := nodeText(option, "name")
		typeName := nodeText(option, "type_name")
		last := position == len(options)-1
		if typeName == "attachment" {
			if nodeBool(option, "required") {
				return notice("オプション " + name +
					" にはファイルの添付が必要です。")
			}
			continue
		}
		if index >= len(tokens) {
			if nodeBool(option, "required") {
				return notice("オプション " + name + " が必要です。")
			}
			continue
		}
		if typeName == "string" && last {
			values[name] = strings.Join(tokens[index:], " ")
			index = len(tokens)
			continue
		}
		token := tokens[index]
		index++
		converted, valid := convertPrefixValue(typeName, token)
		if !valid {
			return notice("オプション " + name +
				" の値が正しくありません。")
		}
		values[name] = converted
	}
	if index < len(tokens) {
		return notice("引数が多すぎます。")
	}
	for _, entry := range options {
		option := entry.(*pyNode)
		if value, ok := values[nodeText(option, "name")]; ok {
			if err := validateOptionValue(
				program, option, value); err != nil {
				if sabaErr, ok := err.(*pySabaError); ok {
					return notice(sabaErr.message)
				}
				return notice(err.Error())
			}
		}
	}
	return true, vm.runPrefixCommand(
		nodeText(matched, "name"), values, ctx)
}

// 💡 プレフィックス引数の型変換
func convertPrefixValue(typeName, token string) (interface{}, bool) {
	switch typeName {
	case "string":
		return token, true
	case "number":
		value, err := strconv.ParseFloat(token, 64)
		return value, err == nil
	case "integer":
		value, err := strconv.ParseInt(token, 10, 64)
		return float64(value), err == nil
	case "boolean":
		switch strings.ToLower(token) {
		case "true", "yes", "on", "1", "はい":
			return true, true
		case "false", "no", "off", "0", "いいえ":
			return false, true
		}
		return nil, false
	case "member", "user", "mentionable", "role", "channel",
		"text_channel", "voice_channel":
		return convertOptionValue(typeName, token), true
	}
	return nil, false
}

// 💡 既に出た部品IDと永続部品ID（セッション判定用）
func componentSessions(vm *VM) map[string]bool {
	ids := map[string]bool{}
	for _, action := range vm.actions {
		for _, key := range []string{"buttons", "selects"} {
			if entries, ok := listItems(action.get(key)); ok {
				for _, entry := range entries {
					ids[toText(obj(entry)["id"])] = true
				}
			}
		}
		if toText(action.get("kind")) == "show_modal" {
			ids[toText(action.get("modal"))] = true
		}
	}
	return ids
}

// 💡 IR宣言の中の永続部品IDを集める
func persistentComponentIDs(value interface{}, ids map[string]bool) {
	switch typed := value.(type) {
	case map[string]interface{}:
		for _, key := range []string{"buttons", "selects"} {
			for _, entry := range list(typed, key) {
				item := obj(entry)
				if item != nil && item["persistent"] == true {
					ids[str(item, "id")] = true
				}
			}
		}
		for _, child := range typed {
			persistentComponentIDs(child, ids)
		}
	case []interface{}:
		for _, child := range typed {
			persistentComponentIDs(child, ids)
		}
	}
}

// 💡 --event で流せるイベント名（cli.py と同じ並び）
var dryRunEvents = []string{
	"member_join", "member_leave", "message_edit", "message_delete",
	"reaction_add", "reaction_remove", "voice_state",
	"channel_create", "channel_delete", "role_create", "role_delete",
	"guild_join", "guild_leave", "message_bulk_delete",
	"thread_create", "thread_delete", "thread_member_join",
	"thread_member_leave", "invite_create", "invite_delete",
	"emoji_update", "sticker_update", "presence_update",
	"typing_start", "webhook_update", "scheduled_event_create",
	"scheduled_event_delete", "scheduled_event_start",
	"scheduled_event_end", "automod_rule_create",
	"automod_rule_delete", "automod_execution", "audit_log_create",
	"disconnect", "reconnect",
}

// 📌 .saba の dry-run（ヘッダ＋アクション表示）
func runSabaDryRun(program *pyNode, vm *VM, opts *runOptions) error {
	vm.dryRun = true
	vm.rngState = 42
	vm.hostCounter = 0
	vm.messageCounter = 0
	vm.lastMessage = nil
	if err := printDryRunHeader(program, opts); err != nil {
		return err
	}
	base := cliDryContext(program)
	// 💡 1段分を実行してアクションを表示する
	step := func(label string, run func() error) error {
		start := len(vm.actions)
		before := snapshotStores(vm)
		err := run()
		// 💡 エラー時はその段のアクションを表示しない（Python版と同じ）
		if err == nil {
			lines := storeChangeLines(program, vm, label, before)
			for _, line := range lines {
				fmt.Println(line)
			}
			if len(vm.actions[start:]) > 0 || len(lines) == 0 {
				printActions(label, vm.actions[start:])
			}
		}
		return err
	}
	if err := step("ready", func() error {
		return vm.runHandler("ready", base, "")
	}); err != nil {
		return err
	}
	if opts.message != nil {
		ctx := cloneContext(base)
		if opts.dm {
			ctx["guild"] = fakeDMGuild()
		}
		message := fakeMessage(*opts.message, ctx["member"],
			ctx["channel"], ctx["guild"])
		ctx["message"] = message
		ctx["messages"] = &listValue{items: []interface{}{message}}
		if err := step("message", func() error {
			handled, err := runPrefixMessage(
				vm, program, *opts.message, ctx)
			if err != nil || handled {
				return err
			}
			return vm.runHandler("message", ctx, "")
		}); err != nil {
			return err
		}
	}
	if opts.command != nil && opts.autocomplete == nil {
		if err := step("command", func() error {
			options := map[string]interface{}{}
			for _, item := range opts.options {
				cut := strings.Index(item, "=")
				if cut < 0 {
					return &pySabaError{message: "--option は " +
						"key=value の形で書いてください。"}
				}
				options[item[:cut]] = parseOptionValue(item[cut+1:])
			}
			command := findSlashCommand(program, *opts.command)
			if command == nil {
				return fileError(program,
					"コマンド "+*opts.command+" がありません。")
			}
			for _, entry := range pyIter(command.fields["options"]) {
				option := entry.(*pyNode)
				name := nodeText(option, "name")
				if value, ok := options[name]; ok {
					if err := validateOptionValue(
						program, option, value); err != nil {
						return err
					}
					options[name] = convertOptionValue(
						nodeText(option, "type_name"), value)
				} else if nodeBool(option, "required") &&
					!nodeBool(option, "has_default") {
					return fileLineError(program,
						"オプション "+name+" が必要です。",
						option.fields["line"])
				}
			}
			return vm.runCommand(qualifiedName(command), options,
				commandContext(base, opts))
		}); err != nil {
			return err
		}
	}
	for _, spec := range []struct {
		label, kind string
		name        *string
	}{
		{"context_user", "context_user", opts.contextUser},
		{"context_message", "context_message", opts.contextMessage},
	} {
		if spec.name == nil {
			continue
		}
		spec := spec
		if err := step(spec.label, func() error {
			found := false
			for _, entry := range pyIter(
				program.fields["context_menus"]) {
				command := entry.(*pyNode)
				if nodeText(command, "kind") == spec.kind &&
					nodeText(command, "name") == *spec.name {
					found = true
				}
			}
			if !found {
				return fileError(program, "コンテキストメニュー "+
					*spec.name+" がありません。")
			}
			ctx := cloneContext(base)
			if opts.dm {
				ctx["guild"] = fakeDMGuild()
			}
			if spec.kind == "context_user" {
				ctx["target"] = fakeMember("target", nil)
			} else {
				target := fakeMessage("対象メッセージ", ctx["member"],
					ctx["channel"], ctx["guild"])
				ctx["target"] = target
				ctx["message"] = target
			}
			return vm.runContextMenu(*spec.name, spec.kind, ctx)
		}); err != nil {
			return err
		}
	}
	if opts.autocomplete != nil {
		if opts.command == nil ||
			!strings.Contains(*opts.autocomplete, "=") {
			return &pySabaError{message: "--autocomplete は " +
				"--command と一緒に option=入力中 の形で" +
				"書いてください。"}
		}
		cut := strings.Index(*opts.autocomplete, "=")
		optionName := (*opts.autocomplete)[:cut]
		current := (*opts.autocomplete)[cut+1:]
		command := findSlashCommand(program, *opts.command)
		if command == nil {
			return fileError(program,
				"コマンド "+*opts.command+" がありません。")
		}
		var functionName string
		var optionLine interface{}
		for _, entry := range pyIter(command.fields["options"]) {
			option := entry.(*pyNode)
			if nodeText(option, "name") == optionName {
				functionName = nodeText(option, "autocomplete")
				optionLine = option.fields["line"]
			}
		}
		if functionName == "" {
			return fileLineError(program, "オプション "+optionName+
				" に autocomplete がありません。", optionLine)
		}
		choices, err := vm.runAutocomplete(functionName,
			[]interface{}{current}, cloneContext(base))
		if err != nil {
			return err
		}
		shown := 0
		for _, choice := range choices {
			if shown >= 25 {
				break
			}
			name, value := toText(choice), toText(choice)
			if record := obj(choice); record != nil {
				name = toText(record["name"])
				if record["value"] != nil {
					value = toText(record["value"])
				} else {
					value = name
				}
			}
			fmt.Printf("[autocomplete] %s (%s)\n", name, value)
			shown++
		}
		if shown == 0 {
			fmt.Println("[autocomplete] 候補はありませんでした。")
		}
	}
	if opts.button != nil {
		if err := step("button", func() error {
			return runComponent(vm, program, base, "button",
				*opts.button, nil)
		}); err != nil {
			return err
		}
	}
	if opts.selectArg != nil {
		cut := strings.Index(*opts.selectArg, "=")
		if cut < 0 {
			return &pySabaError{
				message: "--select は id=value の形で書いてください。"}
		}
		selectID := (*opts.selectArg)[:cut]
		values := strings.Split((*opts.selectArg)[cut+1:], ",")
		if err := step("select", func() error {
			return runComponent(vm, program, base, "select",
				selectID, values)
		}); err != nil {
			return err
		}
	}
	if opts.modal != nil {
		if err := step("modal", func() error {
			return runModalSubmit(vm, program, base, opts)
		}); err != nil {
			return err
		}
	}
	if opts.event != nil {
		known := false
		for _, name := range dryRunEvents {
			if name == *opts.event {
				known = true
			}
		}
		if !known {
			return &pySabaError{message: "--event は " +
				strings.Join(dryRunEvents, "、") + " のどれかです。"}
		}
		if err := step(*opts.event, func() error {
			ctx := commandContext(base, opts)
			applyEventContext(ctx, *opts.event, opts)
			return vm.runHandler(*opts.event, ctx, "")
		}); err != nil {
			return err
		}
	}
	if opts.finishPlayback {
		if err := step("playback_end", func() error {
			// 💡 再生中が無ければ何も流れない（Python版と同じ）
			for _, queue := range vm.voiceQueues {
				if len(queue) > 0 {
					return vm.runHandler(
						"playback_end", cloneContext(base), "")
				}
			}
			return nil
		}); err != nil {
			return err
		}
	}
	if opts.schedule != nil {
		if err := step("schedule", func() error {
			var decl *pyNode
			for _, entry := range pyIter(program.fields["schedules"]) {
				if nodeText(entry.(*pyNode), "name") == *opts.schedule {
					decl = entry.(*pyNode)
				}
			}
			if decl == nil {
				return fileError(program,
					"schedule "+*opts.schedule+" がありません。")
			}
			ctx := cloneContext(base)
			if nodeBool(decl, "per_guild") {
				channels := []interface{}{
					fakeChannel("", "ようこそ", ""),
					fakeChannel("200000000000000002", "general", ""),
				}
				ctx["guild"] = fakeGuild(channels,
					[]interface{}{fakeRole("", "member")})
				ctx["channel"] = channels[1]
			}
			return vm.runSchedule(*opts.schedule, ctx)
		}); err != nil {
			return err
		}
	}
	return nil
}

// 💡 ボタン・セレクト操作を流す（セッションが無ければ期限切れ表示）
func runComponent(vm *VM, program *pyNode,
	base map[string]interface{}, kind, id string,
	values []string) error {
	sessions := componentSessions(vm)
	persistent := map[string]bool{}
	for _, group := range [][]map[string]interface{}{
		vm.ir.Handlers, vm.ir.Commands, vm.ir.ContextMenus,
		vm.ir.PrefixCommands, vm.ir.Schedules, vm.ir.Functions,
	} {
		for _, entry := range group {
			persistentComponentIDs(entry, persistent)
		}
	}
	if !sessions[id] && !persistent[id] {
		vm.actions = append(vm.actions, newOrdered(
			"kind", "notice",
			"text", "この部品は期限切れか、もう使えません。",
			"ephemeral", false))
		return nil
	}
	ctx := cloneContext(base)
	ctx["component"] = newOrdered("id", id)
	if kind == "select" {
		items := make([]interface{}, len(values))
		for i, value := range values {
			items[i] = value
		}
		ctx["values"] = &listValue{items: items}
		if len(values) > 0 {
			ctx["selected"] = values[0]
		}
	}
	return vm.runHandler(kind, ctx, id)
}

// 💡 モーダル送信を流す
func runModalSubmit(vm *VM, program *pyNode,
	base map[string]interface{}, opts *runOptions) error {
	// 💡 表示されていないモーダルは期限切れ表示（Python版と同じ順序）
	if !componentSessions(vm)[*opts.modal] {
		vm.actions = append(vm.actions, newOrdered(
			"kind", "notice",
			"text", "この部品は期限切れか、もう使えません。",
			"ephemeral", false))
		return nil
	}
	var decl *pyNode
	for _, entry := range pyIter(program.fields["modals"]) {
		if nodeText(entry.(*pyNode), "id") == *opts.modal {
			decl = entry.(*pyNode)
		}
	}
	if decl == nil {
		return fileError(program,
			"モーダル "+*opts.modal+" がありません。")
	}
	kinds := map[string]string{}
	for _, entry := range pyIter(decl.fields["fields"]) {
		field := entry.(*pyNode)
		kinds[nodeText(field, "name")] = nodeText(field, "kind")
	}
	fields := map[string]interface{}{}
	for _, item := range opts.fields {
		cut := strings.Index(item, "=")
		if cut < 0 {
			return &pySabaError{
				message: "--field は key=value の形で書いてください。"}
		}
		key, value := item[:cut], item[cut+1:]
		switch {
		case kinds[key] == "file_upload":
			fields[key] = &listValue{items: []interface{}{
				fakeAttachment(value)}}
		case kinds[key] != "" && kinds[key] != "text":
			var items []interface{}
			if value != "" {
				for _, part := range strings.Split(value, ",") {
					items = append(items, part)
				}
			}
			fields[key] = &listValue{items: items}
		default:
			fields[key] = value
		}
	}
	ctx := cloneContext(base)
	for _, entry := range pyIter(decl.fields["fields"]) {
		field := entry.(*pyNode)
		name := nodeText(field, "name")
		value, ok := fields[name]
		if !ok {
			if nodeText(field, "kind") == "text" {
				value = nodeText(field, "default")
			} else {
				value = &listValue{}
			}
		}
		if nodeText(field, "kind") == "text" {
			text := toText(value)
			label := nodeText(field, "label")
			if nodeBool(field, "required") &&
				strings.TrimSpace(text) == "" {
				return fileLineError(program, label+" が必要です。",
					field.fields["line"])
			}
			ctx[name] = text
		} else {
			ctx[name] = value
			ctx[name+"_values"] = value
		}
	}
	return vm.runHandler("modal", ctx, *opts.modal)
}

// 💡 追加イベントの文脈を整える
func applyEventContext(ctx map[string]interface{}, event string,
	opts *runOptions) {
	member := ctx["member"]
	channel := ctx["channel"]
	guild := ctx["guild"]
	switch event {
	case "message_edit":
		ctx["before"] = fakeMessage("前", member, channel, guild)
		ctx["after"] = fakeMessage("後", member, channel, guild)
		ctx["message"] = ctx["after"]
	case "message_delete":
		ctx["message"] = fakeMessage("消えた", member, channel, guild)
	case "reaction_add", "reaction_remove":
		ctx["emoji"] = newOrdered(
			"id", "", "name", opts.emoji, "mention", opts.emoji)
		ctx["reaction"] = newOrdered(
			"emoji", opts.emoji, "count", float64(1))
	case "voice_state":
		voice := fakeChannel("", "vc", "voice")
		before := newOrdered("channel", nil, "self_mute", false,
			"self_deaf", false, "mute", false, "deaf", false)
		after := newOrdered("channel", voice, "self_mute", false,
			"self_deaf", false, "mute", false, "deaf", false)
		ctx["before"] = before
		ctx["after"] = after
		ctx["voice_channel"] = voice
	case "channel_create", "channel_delete":
		ctx["channel"] = fakeChannel("", "general", "")
	case "thread_create", "thread_delete", "thread_member_join",
		"thread_member_leave":
		thread := fakeChannel("", "general", "public_thread")
		ctx["thread"] = thread
		ctx["channel"] = thread
	case "role_create", "role_delete":
		ctx["role"] = fakeRole("", "member")
	case "invite_create", "invite_delete":
		ctx["invite"] = newOrdered(
			"code", "dry-run", "uses", float64(0),
			"channel", channel, "inviter", member)
	case "presence_update":
		ctx["before"] = fakeMember("", nil)
		ctx["after"] = member
	}
}

// 💡 オプション値の検証（fake.py _validate_option_value と同じ文面）
func validateOptionValue(program *pyNode, option *pyNode,
	value interface{}) error {
	name := nodeText(option, "name")
	typeName := nodeText(option, "type_name")
	line := option.fields["line"]
	_, isText := value.(string)
	number, isNumber := value.(float64)
	_, isBool := value.(bool)
	ok := true
	switch typeName {
	case "string":
		ok = isText
	case "number":
		ok = isNumber
	case "integer":
		ok = isNumber && number == float64(int64(number))
	case "boolean":
		ok = isBool
	case "member", "channel", "text_channel", "voice_channel",
		"role", "user", "mentionable", "attachment":
		ok = true
	}
	if !ok {
		return fileLineError(program,
			"オプション "+name+" の値が型と合っていません。", line)
	}
	if typeName == "number" || typeName == "integer" {
		if minimum := option.fields["minimum"]; minimum != nil {
			if limit, err := strconv.ParseFloat(
				pyStr(minimum), 64); err == nil && number < limit {
				return fileLineError(program, "オプション "+name+
					" は "+pyStr(minimum)+" 以上にしてください。", line)
			}
		}
		if maximum := option.fields["maximum"]; maximum != nil {
			if limit, err := strconv.ParseFloat(
				pyStr(maximum), 64); err == nil && number > limit {
				return fileLineError(program, "オプション "+name+
					" は "+pyStr(maximum)+" 以下にしてください。", line)
			}
		}
	}
	if choices := pyIter(option.fields["choices"]); len(choices) > 0 {
		found := false
		for _, entry := range choices {
			choiceValue := entry.(*pyNode).fields["value"]
			if pyStr(choiceValue) == fmt.Sprintf("%v", value) ||
				(isText && pyStr(choiceValue) == value.(string)) {
				found = true
			}
			if isNumber {
				if parsed, err := strconv.ParseFloat(
					pyStr(choiceValue), 64); err == nil &&
					parsed == number {
					found = true
				}
			}
		}
		if !found {
			return fileLineError(program, "オプション "+name+
				" は選択肢の中から選んでください。", line)
		}
	}
	if typeName == "string" && isText {
		length := utf8.RuneCountInString(value.(string))
		if minimum := option.fields["min_length"]; minimum != nil {
			if limit, err := strconv.Atoi(pyStr(minimum)); err == nil &&
				length < limit {
				return fileLineError(program, "オプション "+name+
					" は "+pyStr(minimum)+" 文字以上にしてください。",
					line)
			}
		}
		if maximum := option.fields["max_length"]; maximum != nil {
			if limit, err := strconv.Atoi(pyStr(maximum)); err == nil &&
				length > limit {
				return fileLineError(program, "オプション "+name+
					" は "+pyStr(maximum)+" 文字以内にしてください。",
					line)
			}
		}
	}
	if typeName == "attachment" {
		if maxSize := option.fields["max_size"]; maxSize != nil {
			if limit, err := strconv.Atoi(pyStr(maxSize)); err == nil &&
				1024 > limit {
				return fileLineError(program, "オプション "+name+
					" のファイルが大きすぎます（"+pyStr(maxSize)+
					"バイトまで）。", line)
			}
		}
	}
	return nil
}

// 💡 storeの中身を写し取る（store_set表示の差分判定用）
func snapshotStores(vm *VM) map[string]map[string]string {
	out := map[string]map[string]string{}
	for _, data := range []map[string]interface{}{
		vm.storeData, vm.sharedData} {
		for key, bucket := range data {
			fields := obj(bucket)
			if fields == nil {
				continue
			}
			if out[key] == nil {
				out[key] = map[string]string{}
			}
			for name, value := range fields {
				raw, err := marshalJSONValue(value)
				if err == nil {
					out[key][name] = string(raw)
				}
			}
		}
	}
	return out
}

// 💡 段の前後で変わったstore項目を store_set / store_reset で示す
// 💡 Go実行系は代入アクションを記録しないため差分から補う
// 💡 （同じ項目への複数回代入は1行にまとまる）
func storeChangeLines(program *pyNode, vm *VM, label string,
	before map[string]map[string]string) []string {
	after := snapshotStores(vm)
	defaults := map[string]string{}
	for _, decl := range vm.ir.Stores {
		for _, entry := range list(decl, "fields") {
			field := obj(entry)
			raw := "null"
			if field["has_default"] == true {
				if encoded, err := marshalJSONValue(
					field["default"]); err == nil {
					raw = string(encoded)
				}
			}
			defaults[str(decl, "scope")+"."+str(field, "name")] = raw
		}
	}
	source := ""
	for _, file := range pyStringList(program.fields["source_files"]) {
		if raw, err := os.ReadFile(file); err == nil {
			source += string(raw) + "\n"
		}
	}
	type change struct {
		line  string
		order int
	}
	var changes []change
	seen := map[string]bool{}
	for key, fields := range after {
		scope := "global"
		if strings.HasPrefix(key, "guild:") {
			scope = "guild"
		} else if strings.HasPrefix(key, "member:") {
			scope = "member"
		} else if key != "global" {
			continue
		}
		for name, value := range fields {
			previous, existed := before[key][name]
			if existed && previous == value {
				continue
			}
			if !existed && defaults[scope+"."+name] == value {
				continue
			}
			shown := scope + "_store." + name
			if seen[shown] {
				continue
			}
			seen[shown] = true
			kind := "store_set"
			if defaults[scope+"."+name] == value &&
				strings.Contains(source, "reset "+shown) {
				kind = "store_reset"
			}
			order := strings.Index(source, shown)
			if order < 0 {
				order = len(source)
			}
			changes = append(changes, change{
				line:  fmt.Sprintf("[%s:%s] %s", label, kind, shown),
				order: order})
		}
	}
	sort.Slice(changes, func(i, j int) bool {
		return changes[i].order < changes[j].order
	})
	lines := make([]string, len(changes))
	for i, entry := range changes {
		lines[i] = entry.line
	}
	return lines
}
