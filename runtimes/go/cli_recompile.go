// 📌 主要言語への再コンパイル（recompile.py の移植）
// 💡 .saba をIRへコンパイルし、対象言語のソースへ埋め込んで
// 💡 同梱する実行系で動かす形にする。生成物はPython版と
// 💡 バイト単位でそろえる（テンプレートは単体バイナリへ
// 💡 埋め込み済みで、リポジトリが無くても生成できる）
// 💡 環境変数 SABA_RUNTIMES_DIR が有効な場合は、Python版と
// 💡 同じくそのフォルダのテンプレートを優先する
package main

import (
	"bytes"
	"compress/gzip"
	"embed"
	"encoding/base64"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

// 💡 Go対象のテンプレートは、このバイナリ自身のソース
// 💡 （生成物でも同じ構成で再コンパイルできるようにする）
//
//go:embed *.go go.mod
var recompileGoSources embed.FS

// 💡 対象言語と別名（recompile.py と同じ並び）
var recompileTargets = []string{
	"python", "node", "typescript", "go", "csharp", "java",
	"rust",
}

var recompileAliases = map[string]string{
	"py": "python", "nodejs": "node", "js": "node",
	"ts": "typescript", "golang": "go", "cs": "csharp",
	"c#": "csharp", "rs": "rust",
}

// 💡 言語ごとの表示名（生成README用）
var recompileLabels = map[string]string{
	"python": "Python", "node": "Node.js",
	"typescript": "TypeScript", "go": "Go", "csharp": "C#",
	"java": "Java", "rust": "Rust",
}

// 💡 言語ごとの実行手順（生成README用）
var recompileRunSteps = map[string]string{
	"python": "pip install -r requirements.txt\n" +
		"python bot.py --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> python bot.py",
	"node": "npm install\n" +
		"node bot.mjs --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> node bot.mjs",
	"typescript": "npm ci\n" +
		"npm run build\n" +
		"node dist/bot.js --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> node dist/bot.js",
	"go": "go run . --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> go run .",
	"csharp": "dotnet run -- --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> dotnet run",
	"java": "javac -encoding UTF-8 Bot.java SabaVm.java\n" +
		"java Bot --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> java Bot",
	"rust": "cargo run --locked -- --dry-run\n" +
		"# 実接続（トークンは環境変数で渡す）\n" +
		"DISCORD_TOKEN=<トークン> cargo run --locked --release",
}

// 💡 別名を正規の対象名へ寄せる（エラー文はPython版と同じ）
func normalizeRecompileTarget(text string) (string, error) {
	lowered := strings.ToLower(text)
	target := lowered
	if alias, ok := recompileAliases[lowered]; ok {
		target = alias
	}
	for _, known := range recompileTargets {
		if target == known {
			return target, nil
		}
	}
	candidates := &pyTuple{}
	for _, known := range recompileTargets {
		candidates.items = append(candidates.items, known)
	}
	suggestion, _ := compilerCall(func() interface{} {
		return fn_errors_suggestion_suffix(
			nil, []interface{}{lowered, candidates}, nil)
	})
	return "", &pySabaError{message: fmt.Sprintf(
		"再コンパイル先 %s は対応していません。%s"+
			"対応言語は %s です。"+
			"--to にこのどれかを指定してください。",
		text, pyStr(suggestion),
		strings.Join(recompileTargets, "、"))}
}

// 📌 IR（pyDict）を読む小さな道具
func irGet(value interface{}, key string) interface{} {
	if dict, ok := value.(*pyDict); ok {
		item, _ := dict.get(key)
		return item
	}
	return nil
}

// 💡 IRの配列項目を読む（無ければ空）
func irList(value interface{}, key string) []interface{} {
	item := irGet(value, key)
	if item == nil {
		return nil
	}
	return pyIter(item)
}

// 💡 IRの文字列項目を読む
func irStr(value interface{}, key string) string {
	return pyStr(irGet(value, key))
}

// 💡 行番号の表示（無ければ ?）
func irLine(value interface{}) string {
	if line := irGet(value, "line"); line != nil {
		return pyStr(line)
	}
	return "?"
}

// 💡 元の .saba の宣言を見出しとして並べる
func recompileOutline(ir interface{}) []string {
	bot := irGet(ir, "bot")
	lines := []string{"Bot: " + irStr(bot, "name")}
	intents := []string{}
	for _, intent := range irList(bot, "intents") {
		intents = append(intents, pyStr(intent))
	}
	if len(intents) > 0 {
		lines = append(lines,
			"intents: "+strings.Join(intents, ", "))
	}
	for _, handler := range irList(ir, "handlers") {
		suffix := ""
		if target := irGet(handler, "target_id"); pyTruthy(target) {
			suffix = " " + pyStr(target)
		}
		lines = append(lines, fmt.Sprintf("on %s%s（%s行目）",
			irStr(handler, "event"), suffix, irLine(handler)))
	}
	for _, command := range irList(ir, "commands") {
		path := irList(command, "path")
		parts := []string{}
		for _, part := range path {
			parts = append(parts, pyStr(part))
		}
		if len(parts) == 0 {
			parts = []string{irStr(command, "name")}
		}
		lines = append(lines, fmt.Sprintf("command /%s: %s（%s行目）",
			strings.Join(parts, " "),
			irStr(command, "description"), irLine(command)))
	}
	for _, command := range irList(ir, "context_menus") {
		lines = append(lines, fmt.Sprintf(
			"context_menu %s（%s行目）",
			irStr(command, "name"), irLine(command)))
	}
	for _, command := range irList(ir, "prefix_commands") {
		lines = append(lines, fmt.Sprintf(
			"prefix_command %s: %s（%s行目）",
			irStr(command, "name"),
			irStr(command, "description"), irLine(command)))
	}
	for _, modal := range irList(ir, "modals") {
		lines = append(lines, fmt.Sprintf("modal %s: %s（%s行目）",
			irStr(modal, "id"), irStr(modal, "title"),
			irLine(modal)))
	}
	for _, store := range irList(ir, "stores") {
		fields := []string{}
		for _, field := range irList(store, "fields") {
			fields = append(fields, irStr(field, "name"))
		}
		lines = append(lines, fmt.Sprintf("store %s: %s（%s行目）",
			irStr(store, "scope"), strings.Join(fields, ", "),
			irLine(store)))
	}
	for _, schedule := range irList(ir, "schedules") {
		lines = append(lines, fmt.Sprintf("schedule %s（%s行目）",
			irStr(schedule, "name"), irLine(schedule)))
	}
	for _, reminder := range irList(ir, "reminders") {
		lines = append(lines, fmt.Sprintf("reminder %s（%s行目）",
			irStr(reminder, "name"), irLine(reminder)))
	}
	for _, history := range irList(ir, "histories") {
		lines = append(lines, fmt.Sprintf(
			"history %s: limit %s（%s行目）",
			irStr(history, "name"),
			pyStr(irGet(history, "limit")), irLine(history)))
	}
	for _, function := range irList(ir, "functions") {
		lines = append(lines, fmt.Sprintf("function %s（%s行目）",
			irStr(function, "name"), irLine(function)))
	}
	return lines
}

// 💡 生成ファイル共通の冒頭コメント
func recompileHeader(comment, sourceName, target string,
	ir interface{}) string {
	lines := []string{
		fmt.Sprintf("%s 📌 %s の再コンパイル生成物（%s）",
			comment, sourceName, recompileLabels[target]),
		fmt.Sprintf("%s saba recompile（SabaLang v%s）で"+
			"生成しました。手で直す場合は元の .saba を直して"+
			"再生成してください。", comment, sabaVersion),
		comment + " 安全機構: トークンは環境変数 DISCORD_TOKEN " +
			"から実行系だけが読み、メンションは既定で無効、",
		comment + " 命令数上限10000、任意コード実行・無制限" +
			"ファイル／ネットワーク／プロセス起動はできません。",
		comment,
		comment + " 元の .saba の宣言:",
	}
	for _, line := range recompileOutline(ir) {
		lines = append(lines, comment+" - "+line)
	}
	return strings.Join(lines, "\n") + "\n"
}

// 💡 生成先README（Python版と同じ文面）
func recompileReadme(sourceName, target string,
	ir interface{}) string {
	outline := []string{}
	for _, line := range recompileOutline(ir) {
		outline = append(outline, "- "+line)
	}
	label := recompileLabels[target]
	return fmt.Sprintf(`# %s（%s再コンパイル生成物）

`+"`%s`"+` を `+"`saba recompile --to %s`"+` で
%s へ再コンパイルしたプロジェクトです
（SabaLang v%s、中間表現 IR 版%s）。

## 実行

`+"```bash"+`
%s
`+"```"+`

`+"`--dry-run`"+` は Discord へ接続せず、送信予定のアクションを
JSON 1行で出します。実接続のトークンは環境変数
`+"`DISCORD_TOKEN`"+` で渡してください。コードへは書きません。

store をファイルへ残す場合は、ホスト側で環境変数
`+"`SABA_IR_STORE_PATH`"+` に保存先を指定してください。
プログラムからは場所が見えません。

## 構成

- 生成された入口ソースに、元の `+"`.saba`"+` をコンパイルした
  中間表現（IR）が埋め込まれています
- 同梱の実行系（ランタイム）が IR を読み、意味論と
  安全機構（命令数上限10000、メンション既定無効、
  任意コード実行・無制限ファイル／ネットワーク／
  プロセス起動の禁止）を維持します
- 直したい場合は元の `+"`.saba`"+` を直して再生成してください

## 元の宣言

%s
`, irStr(irGet(ir, "bot"), "name"), label, sourceName, target,
		label, sabaVersion, pyStr(irGet(ir, "version")),
		recompileRunSteps[target], strings.Join(outline, "\n"))
}

// 📌 テンプレートの読み先（埋め込み or SABA_RUNTIMES_DIR）
type recompileTemplatesSource struct {
	dir string // 💡 空なら埋め込みを使う
}

// 💡 環境変数の指定が有効な場合だけフォルダを優先する。
// 💡 無効・未指定なら埋め込みで単体でも生成できる
func resolveRecompileTemplates() recompileTemplatesSource {
	if env := os.Getenv("SABA_RUNTIMES_DIR"); env != "" {
		if info, err := os.Stat(filepath.Join(
			env, "node", "saba-vm.mjs")); err == nil &&
			!info.IsDir() {
			return recompileTemplatesSource{dir: env}
		}
	}
	return recompileTemplatesSource{}
}

// 💡 テンプレート1件を読む（rel は runtimes/ からの相対パス）
func (source recompileTemplatesSource) read(
	rel string) ([]byte, error) {
	if source.dir != "" {
		return os.ReadFile(filepath.Join(
			source.dir, filepath.FromSlash(rel)))
	}
	encoded, ok := recompileTemplates[rel]
	if !ok {
		return nil, &pySabaError{message: fmt.Sprintf(
			"実行系テンプレート %s が単体バイナリに"+
				"入っていません。SabaLangのリポジトリから"+
				"実行するか、環境変数 SABA_RUNTIMES_DIR に "+
				"runtimes フォルダの場所を指定してください。",
			rel)}
	}
	compressed, err := base64.StdEncoding.DecodeString(encoded)
	if err != nil {
		return nil, err
	}
	reader, err := gzip.NewReader(bytes.NewReader(compressed))
	if err != nil {
		return nil, err
	}
	defer reader.Close()
	return io.ReadAll(reader)
}

// 💡 C#テンプレートの一覧（Embedded.cs を除く名前順）
func (source recompileTemplatesSource) csharpFiles() ([]string,
	error) {
	if source.dir != "" {
		paths, err := filepath.Glob(filepath.Join(
			source.dir, "csharp", "*.cs"))
		if err != nil {
			return nil, err
		}
		names := []string{}
		for _, path := range paths {
			if name := filepath.Base(path); name != "Embedded.cs" {
				names = append(names, name)
			}
		}
		sort.Strings(names)
		return names, nil
	}
	names := []string{}
	for rel := range recompileTemplates {
		if strings.HasPrefix(rel, "csharp/") &&
			strings.HasSuffix(rel, ".cs") {
			names = append(names,
				strings.TrimPrefix(rel, "csharp/"))
		}
	}
	sort.Strings(names)
	return names, nil
}

// 💡 生成先へファイルを書く（親フォルダも作る）
func recompileWrite(out, rel string, data []byte) error {
	dest := filepath.Join(out, filepath.FromSlash(rel))
	if err := os.MkdirAll(filepath.Dir(dest), 0o755); err != nil {
		return err
	}
	return os.WriteFile(dest, data, 0o644)
}

// 💡 テンプレートを生成先へ写す
func recompileCopy(source recompileTemplatesSource,
	out, rel, destRel string) error {
	data, err := source.read(rel)
	if err != nil {
		return err
	}
	return recompileWrite(out, destRel, data)
}

// 💡 大きな文字列リテラルを行単位で分割する（Java / C# 用）
func recompileQuotedChunks(text string) []string {
	lines := strings.Split(text, "\n")
	chunks := make([]string, 0, len(lines))
	for _, line := range lines[:len(lines)-1] {
		chunks = append(chunks, line+"\n")
	}
	return append(chunks, lines[len(lines)-1])
}

// 📌 Python生成（sabalangパッケージ依存・元ソース埋め込み）
func recompileGenPython(out, sourceName string, ir interface{},
	irJSON string, program *pyNode) ([]string, error) {
	sources := newPyDict()
	for _, pathValue := range pyIter(
		program.fields["source_files"]) {
		path := pyStr(pathValue)
		if info, err := os.Stat(path); err == nil &&
			!info.IsDir() {
			raw, err := os.ReadFile(path)
			if err != nil {
				return nil, err
			}
			sources.set(filepath.Base(path), string(raw))
		}
	}
	if len(sources.keys) == 0 {
		return nil, &pySabaError{message: "元の .saba ソースを" +
			"読めませんでした。ファイルの場所と読み取り権限を" +
			"確認してください。"}
	}
	entry := sourceName
	if entryFile := pyStr(
		program.fields["entry_file"]); entryFile != "" {
		entry = filepath.Base(entryFile)
	}
	header := recompileHeader("#", sourceName, "python", ir)
	bot := header +
		"\"\"\"再コンパイル生成物。元の .saba は SOURCE_FILES に入っています。\"\"\"\n" +
		`
import json
import os
import sys
import tempfile
from pathlib import Path

# 💡 元の .saba ソース（import 先を含む）
SOURCE_FILES = ` + pyRepr(sources) + `
ENTRY_FILE = ` + pyReprString(entry) + `

# 💡 中間表現（IR）。dry-run の意味論確認に使う
PROGRAM_IR_JSON = ` + pyReprString(irJSON) + `


def main() -> int:
    if "--dry-run" in sys.argv[1:]:
        from sabalang.ir_vm import IrVm
        from sabalang.numfmt import canonical_json_dumps

        vm = IrVm(json.loads(PROGRAM_IR_JSON),
                  os.environ.get("SABA_IR_STORE_PATH") or None)
        actions = vm.run_dry_run()
        # 💡 Windowsの改行変換を避けてUTF-8のまま出す
        # 💡 数値は正準表記（1.0は1）で他実行系とそろえる
        sys.stdout.buffer.write(
            (canonical_json_dumps(actions,
                                  separators=(",", ":")) + "\n")
            .encode("utf-8"))
        return 0
    # 🔐 トークンは環境変数からだけ読む。コードへは書かない
    token = os.environ.get("DISCORD_TOKEN", "")
    if not token:
        print("エラー: 環境変数 DISCORD_TOKEN が設定されて"
              "いません。Discord開発者ポータルで発行した"
              "Botトークンを DISCORD_TOKEN に設定して"
              "再実行してください（--dry-run では不要です）。",
              file=sys.stderr)
        return 1
    from sabalang.discord_adapter import run_bot
    from sabalang.loader import load_program

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name, text in SOURCE_FILES.items():
            (root / name).write_text(text, encoding="utf-8")
        program = load_program(str(root / ENTRY_FILE))
        store_path = os.environ.get("SABA_IR_STORE_PATH") or str(
            Path(__file__).with_suffix(".store.db"))
        run_bot(program, token, store_path=store_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
`
	if err := recompileWrite(out, "bot.py", []byte(bot)); err != nil {
		return nil, err
	}
	requirements := fmt.Sprintf("sabalang[discord]==%s\n",
		sabaVersion)
	if err := recompileWrite(out, "requirements.txt",
		[]byte(requirements)); err != nil {
		return nil, err
	}
	return []string{"bot.py", "requirements.txt"}, nil
}

// 📌 Node.js生成
func recompileGenNode(source recompileTemplatesSource,
	out, sourceName string, ir interface{},
	irJSON string) ([]string, error) {
	header := recompileHeader("//", sourceName, "node", ir)
	bot := header + `import { runDiscord, runDryRun } from "./saba-vm.mjs";

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
const programIr = ` + irJSON + `;

if (process.argv.includes("--dry-run")) {
  const actions = runDryRun(programIr,
    process.env.SABA_IR_STORE_PATH || null);
  process.stdout.write(` + "`${JSON.stringify(actions)}\\n`" + `, "utf-8");
} else {
  // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む
  await runDiscord(programIr);
}
`
	if err := recompileWrite(out, "bot.mjs", []byte(bot)); err != nil {
		return nil, err
	}
	if err := recompileCopy(source, out,
		"node/saba-vm.mjs", "saba-vm.mjs"); err != nil {
		return nil, err
	}
	packageJSON := pyJSONIndent(pyDictOf(
		"name", irStr(irGet(ir, "bot"), "name")+"-bot",
		"private", true,
		"type", "module",
		"engines", pyDictOf("node", ">=18"),
		"scripts", pyDictOf(
			"start", "node bot.mjs",
			"dry-run", "node bot.mjs --dry-run"),
		"dependencies", pyDictOf("discord.js", "14.29.0"),
	)) + "\n"
	if err := recompileWrite(out, "package.json",
		[]byte(packageJSON)); err != nil {
		return nil, err
	}
	return []string{"bot.mjs", "saba-vm.mjs", "package.json"}, nil
}

// 📌 TypeScript生成
func recompileGenTypeScript(source recompileTemplatesSource,
	out, sourceName string, ir interface{},
	irJSON string) ([]string, error) {
	written := []string{}
	for _, name := range []string{
		"vm.ts", "discord.ts", "dry-run.ts", "types.ts",
		"index.ts", "cli.ts", "restrictions.ts",
	} {
		if err := recompileCopy(source, out,
			"typescript/src/"+name, "src/"+name); err != nil {
			return nil, err
		}
		written = append(written, "src/"+name)
	}
	for _, name := range []string{
		"package.json", "package-lock.json", "tsconfig.json",
	} {
		if err := recompileCopy(source, out,
			"typescript/"+name, name); err != nil {
			return nil, err
		}
		written = append(written, name)
	}
	header := recompileHeader("//", sourceName, "typescript", ir)
	bot := header + `import {runDiscord} from './discord.js';
import {runDryRun} from './dry-run.js';
import {parseIr} from './vm.js';

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
const programIrJson: unknown = ` + irJSON + `;

const ir = parseIr(programIrJson);
const storePath = process.env['SABA_IR_STORE_PATH'] || null;
if (process.argv.includes('--dry-run')) {
  const actions = runDryRun(ir, {storePath});
  process.stdout.write(` + "`${JSON.stringify(actions)}\\n`" + `, 'utf-8');
} else {
  // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む
  await runDiscord(ir, {storePath});
}
`
	if err := recompileWrite(out, "src/bot.ts",
		[]byte(bot)); err != nil {
		return nil, err
	}
	return append(written, "src/bot.ts"), nil
}

// 📌 Go生成（自身のソースを写し、program.go でIRを差し替える）
func recompileGenGo(source recompileTemplatesSource,
	out, sourceName string, ir interface{},
	irJSON string) ([]string, error) {
	written := []string{}
	if source.dir != "" {
		// 💡 フォルダ指定時はPython版と同じくその場の *.go を写す
		paths, err := filepath.Glob(filepath.Join(
			source.dir, "go", "*.go"))
		if err != nil {
			return nil, err
		}
		names := []string{}
		for _, path := range paths {
			names = append(names, filepath.Base(path))
		}
		sort.Strings(names)
		for _, name := range names {
			if strings.HasSuffix(name, "_test.go") ||
				name == "embedded.go" {
				continue
			}
			if err := recompileCopy(source, out,
				"go/"+name, name); err != nil {
				return nil, err
			}
			written = append(written, name)
		}
		if err := recompileCopy(source, out,
			"go/go.mod", "go.mod"); err != nil {
			return nil, err
		}
	} else {
		entries, err := recompileGoSources.ReadDir(".")
		if err != nil {
			return nil, err
		}
		names := []string{}
		for _, entry := range entries {
			names = append(names, entry.Name())
		}
		sort.Strings(names)
		for _, name := range names {
			if name == "go.mod" {
				continue
			}
			if strings.HasSuffix(name, "_test.go") ||
				name == "embedded.go" {
				continue
			}
			data, err := recompileGoSources.ReadFile(name)
			if err != nil {
				return nil, err
			}
			if err := recompileWrite(out, name, data); err != nil {
				return nil, err
			}
			written = append(written, name)
		}
		data, err := recompileGoSources.ReadFile("go.mod")
		if err != nil {
			return nil, err
		}
		if err := recompileWrite(out, "go.mod", data); err != nil {
			return nil, err
		}
	}
	written = append(written, "go.mod")
	header := recompileHeader("//", sourceName, "go", ir)
	program := header + `package main

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
const embeddedIR = ` + pyJSONString(irJSON) + `
`
	if err := recompileWrite(out, "program.go",
		[]byte(program)); err != nil {
		return nil, err
	}
	return append(written, "program.go"), nil
}

// 📌 C#生成
func recompileGenCSharp(source recompileTemplatesSource,
	out, sourceName string, ir interface{},
	irJSON string) ([]string, error) {
	written := []string{}
	names, err := source.csharpFiles()
	if err != nil {
		return nil, err
	}
	for _, name := range names {
		if err := recompileCopy(source, out,
			"csharp/"+name, name); err != nil {
			return nil, err
		}
		written = append(written, name)
	}
	if err := recompileCopy(source, out,
		"csharp/SabaVm.csproj", "SabaVm.csproj"); err != nil {
		return nil, err
	}
	written = append(written, "SabaVm.csproj")
	quoted := []string{}
	for _, chunk := range recompileQuotedChunks(irJSON) {
		quoted = append(quoted, pyJSONString(chunk))
	}
	header := recompileHeader("//", sourceName, "csharp", ir)
	embedded := header + `namespace SabaLang.CSharpRuntime;

// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています
internal static partial class Program
{
    private const string EmbeddedIr =
        ` + strings.Join(quoted, " +\n        ") + `;
}
`
	if err := recompileWrite(out, "Embedded.cs",
		[]byte(embedded)); err != nil {
		return nil, err
	}
	return append(written, "Embedded.cs"), nil
}

// 📌 Java生成
func recompileGenJava(source recompileTemplatesSource,
	out, sourceName string, ir interface{},
	irJSON string) ([]string, error) {
	if err := recompileCopy(source, out,
		"java/SabaVm.java", "SabaVm.java"); err != nil {
		return nil, err
	}
	// 💡 定数プールの上限（64KB）を避けるため実行時に組み立てる
	appends := []string{}
	for _, chunk := range recompileQuotedChunks(irJSON) {
		appends = append(appends,
			"builder.append("+pyJSONString(chunk)+");")
	}
	header := recompileHeader("//", sourceName, "java", ir)
	bot := header + `// 💡 中間表現（IR）は PROGRAM_IR に、元の .saba の
// 💡 宣言順のまま入っています
public class Bot {
    private static final String PROGRAM_IR = buildProgramIr();

    private static String buildProgramIr() {
        StringBuilder builder = new StringBuilder();
        ` + strings.Join(appends, "\n        ") + `
        return builder.toString();
    }

    public static void main(String[] args) {
        // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む
        SabaVm.runEmbedded(PROGRAM_IR, args);
    }
}
`
	if err := recompileWrite(out, "Bot.java",
		[]byte(bot)); err != nil {
		return nil, err
	}
	return []string{"Bot.java", "SabaVm.java"}, nil
}

// 📌 Rust生成
func recompileGenRust(source recompileTemplatesSource,
	out, sourceName string, ir interface{},
	irJSON string) ([]string, error) {
	written := []string{}
	if err := recompileCopy(source, out,
		"rust/main.rs", "main.rs"); err != nil {
		return nil, err
	}
	written = append(written, "main.rs")
	for _, name := range []string{"Cargo.toml", "Cargo.lock"} {
		if err := recompileCopy(source, out,
			"rust/discord/"+name, name); err != nil {
			return nil, err
		}
		written = append(written, name)
	}
	// 💡 生成物では VM 本体が1つ上の階層にある
	mainRS, err := source.read("rust/discord/src/main.rs")
	if err != nil {
		return nil, err
	}
	adjusted := strings.ReplaceAll(string(mainRS),
		`include!("../../main.rs");`, `include!("../main.rs");`)
	if err := recompileWrite(out, "src/main.rs",
		[]byte(adjusted)); err != nil {
		return nil, err
	}
	written = append(written, "src/main.rs")
	// 💡 ホスト境界の実装も生成物へ含める（include!先）
	if err := recompileCopy(source, out,
		"rust/discord/src/host.rs", "src/host.rs"); err != nil {
		return nil, err
	}
	written = append(written, "src/host.rs")
	// 💡 host.rs が include! するメディア実装と埋め込みフォント
	if err := recompileCopy(source, out,
		"rust/discord/src/host_extras.rs",
		"src/host_extras.rs"); err != nil {
		return nil, err
	}
	written = append(written, "src/host_extras.rs")
	if err := recompileCopy(source, out,
		"rust/discord/src/host_font.bin",
		"src/host_font.bin"); err != nil {
		return nil, err
	}
	written = append(written, "src/host_font.bin")
	if err := recompileCopy(source, out,
		"rust/discord/FONT_LICENSE.txt",
		"FONT_LICENSE.txt"); err != nil {
		return nil, err
	}
	written = append(written, "FONT_LICENSE.txt")
	header := recompileHeader("//", sourceName, "rust", ir)
	program := header +
		"// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています\n" +
		"pub const PROGRAM_IR: &str = " + pyJSONString(irJSON) + ";\n"
	if err := recompileWrite(out, "src/program.rs",
		[]byte(program)); err != nil {
		return nil, err
	}
	return append(written, "src/program.rs"), nil
}

// 📌 検査済みプログラムを対象言語のプロジェクトへ生成する
// 💡 戻り値は生成した相対パスの一覧。変換できない構文は
// 💡 IR変換の日本語エラーで止める（recompile.py と同じ順序）
func recompileProgram(program *pyNode, sourceName, targetText,
	outDir string, force bool) ([]string, error) {
	target, err := normalizeRecompileTarget(targetText)
	if err != nil {
		return nil, err
	}
	// 💡 変換できない構文はここで日本語エラーになる
	result, err := compilerCall(func() interface{} {
		return fn_ir_compile_program(nil, []interface{}{program}, nil)
	})
	if err != nil {
		return nil, err
	}
	irJSON := pyJSONIndent(result)
	if info, statErr := os.Stat(outDir); statErr == nil &&
		info.IsDir() && !force {
		entries, readErr := os.ReadDir(outDir)
		if readErr == nil && len(entries) > 0 {
			return nil, &pySabaError{message: fmt.Sprintf(
				"出力先 %s は空ではありません。"+
					"中身を確認して、空のフォルダを指定するか、"+
					"--force を付けて上書きしてください。", outDir)}
		}
	}
	if err := os.MkdirAll(outDir, 0o755); err != nil {
		return nil, err
	}
	var written []string
	if target == "python" {
		written, err = recompileGenPython(outDir, sourceName,
			result, irJSON, program)
	} else {
		source := resolveRecompileTemplates()
		switch target {
		case "node":
			written, err = recompileGenNode(source, outDir,
				sourceName, result, irJSON)
		case "typescript":
			written, err = recompileGenTypeScript(source, outDir,
				sourceName, result, irJSON)
		case "go":
			written, err = recompileGenGo(source, outDir,
				sourceName, result, irJSON)
		case "csharp":
			written, err = recompileGenCSharp(source, outDir,
				sourceName, result, irJSON)
		case "java":
			written, err = recompileGenJava(source, outDir,
				sourceName, result, irJSON)
		case "rust":
			written, err = recompileGenRust(source, outDir,
				sourceName, result, irJSON)
		}
	}
	if err != nil {
		return nil, err
	}
	readme := recompileReadme(sourceName, target, result)
	if err := recompileWrite(outDir, "README.md",
		[]byte(readme)); err != nil {
		return nil, err
	}
	return append(written, "README.md"), nil
}

// 📌 recompile サブコマンド（Python版と同じ表示）
func cliRecompile(args []string) int {
	var file, to, out string
	force := false
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--to" && i+1 < len(args):
			to = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--to="):
			to = strings.TrimPrefix(args[i], "--to=")
		case args[i] == "--out" && i+1 < len(args):
			out = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--out="):
			out = strings.TrimPrefix(args[i], "--out=")
		case args[i] == "--force":
			force = true
		case !strings.HasPrefix(args[i], "-") && file == "":
			file = args[i]
		default:
			fmt.Fprintln(os.Stderr,
				"エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	if file == "" || to == "" || out == "" {
		fmt.Fprintln(os.Stderr, "使い方: saba recompile "+
			"<file.saba> --to <言語> --out <フォルダ> [--force]")
		return 2
	}
	program, err := loadAndCheck(file)
	if err != nil {
		return cliError(err)
	}
	written, err := recompileProgram(program,
		filepath.Base(file), to, out, force)
	if err != nil {
		return cliError(err)
	}
	fmt.Printf("再コンパイルしました: %s（%s）\n", out, to)
	for _, path := range written {
		fmt.Printf("  %s\n", path)
	}
	fmt.Println("実行手順は生成先の README.md を見てください。")
	return 0
}
