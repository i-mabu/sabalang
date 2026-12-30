// 📌 外部コマンド実行（run_external）
// 🔐 bot宣言のexternal_commands許可リストだけを、シェルなし・
// 🔐 入出力上限・タイムアウト・最小環境変数で実行する
// 💡 Python版 extras.run_external_command と同じ範囲
package main

import (
	"bytes"
	"context"
	"fmt"
	"os"
	"os/exec"
	"strings"
	"time"
	"unicode/utf8"
)

// 💡 上限付きバッファ（超えた分は捨てて印を付ける）
type cappedBuffer struct {
	buffer    bytes.Buffer
	limit     int
	truncated bool
}

func (c *cappedBuffer) Write(p []byte) (int, error) {
	remaining := c.limit - c.buffer.Len()
	if remaining > 0 {
		if len(p) > remaining {
			c.buffer.Write(p[:remaining])
			c.truncated = true
		} else {
			c.buffer.Write(p)
		}
	} else if len(p) > 0 {
		c.truncated = true
	}
	return len(p), nil
}

// 💡 run_externalを実行する（dry-run / テストでは実実行しない）
func (vm *VM) runExternal(args []interface{}) (interface{}, error) {
	name := ""
	if len(args) > 0 {
		name = toText(args[0])
	}
	var decl map[string]interface{}
	for _, item := range listOf(vm.ir.Bot["external_commands"]) {
		if record := obj(item); record != nil &&
			toText(record["name"]) == name {
			decl = record
		}
	}
	if decl == nil {
		return nil, fmt.Errorf(
			"外部コマンド %s は bot 宣言の "+
				"external_commands で許可されていません。"+
				"明示opt-inが必要です。", name)
	}
	var argv []string
	if len(args) > 1 && args[1] != nil {
		items, ok := listItems(args[1])
		if !ok {
			return nil, fmt.Errorf(
				"run_external の2番目は引数のリストに" +
					"してください。")
		}
		if len(items) > 32 {
			return nil, fmt.Errorf(
				"run_external の引数は32件までです。")
		}
		for _, item := range items {
			switch item.(type) {
			case string, float64, int, int64:
			default:
				return nil, fmt.Errorf(
					"run_external の引数は文字列か数値の" +
						"リストにしてください。")
			}
			text := toText(item)
			if utf8.RuneCountInString(text) > 4000 ||
				strings.ContainsRune(text, 0) {
				return nil, fmt.Errorf(
					"run_external の引数が長すぎるか、" +
						"使えない文字が入っています。")
			}
			argv = append(argv, text)
		}
	}
	options := mediaOptions(args, 2)
	inputText := toText(options["input"])
	maxInput := int(toNumber(decl["max_input_bytes"]))
	if maxInput == 0 {
		maxInput = 65536
	}
	if len(inputText) > maxInput {
		return nil, fmt.Errorf(
			"run_external の入力は%dバイト以内にしてください。",
			maxInput)
	}
	if vm.host == nil {
		// 💡 偽Discordと同じくdry-run / テストでは実実行しない
		return nil, fmt.Errorf(
			"外部コマンド %s は dry-run / テストでは"+
				"実行しません。偽Discordの external_stubs へ"+
				"結果を用意してください。", name)
	}
	timeout := toNumber(decl["timeout_seconds"])
	if timeout == 0 {
		timeout = 10
	}
	if options["timeout_seconds"] != nil {
		if requested := toNumber(
			options["timeout_seconds"]); requested < timeout {
			timeout = requested
		}
	}
	if timeout <= 0 {
		return nil, fmt.Errorf(
			"run_external の timeout が正しくありません。")
	}
	maxOutput := int(toNumber(decl["max_output_bytes"]))
	if maxOutput == 0 {
		maxOutput = 65536
	}
	ctx, cancel := context.WithTimeout(
		context.Background(),
		time.Duration(timeout*float64(time.Second)))
	defer cancel()
	command := exec.CommandContext(
		ctx, toText(decl["command"]), argv...)
	// 🔐 環境変数は最小限だけ渡す（トークン・鍵は渡さない）
	command.Env = []string{}
	for _, key := range []string{
		"PATH", "LANG", "LC_ALL", "TZ", "SYSTEMROOT",
		"WINDIR", "TEMP", "TMP"} {
		if value, exists := os.LookupEnv(key); exists {
			command.Env = append(
				command.Env, key+"="+value)
		}
	}
	command.Stdin = strings.NewReader(inputText)
	stdout := &cappedBuffer{limit: maxOutput}
	stderr := &cappedBuffer{limit: maxOutput}
	command.Stdout = stdout
	command.Stderr = stderr
	err := command.Run()
	if ctx.Err() == context.DeadlineExceeded {
		return nil, fmt.Errorf(
			"外部コマンド %s が時間内に終わりませんでした。",
			name)
	}
	exitCode := 0
	if err != nil {
		if exitErr, ok := err.(*exec.ExitError); ok {
			exitCode = exitErr.ExitCode()
		} else if os.IsNotExist(err) {
			return nil, fmt.Errorf(
				"外部コマンド %s の実行ファイルが"+
					"見つかりません。bot 宣言の command の"+
					"場所を確認してください。", name)
		} else {
			return nil, fmt.Errorf(
				"外部コマンド %s を実行できませんでした。",
				name)
		}
	}
	return newOrdered(
		"exit_code", float64(exitCode),
		"stdout", strings.ToValidUTF8(
			stdout.buffer.String(), "�"),
		"stderr", strings.ToValidUTF8(
			stderr.buffer.String(), "�"),
		"truncated", stdout.truncated || stderr.truncated), nil
}
