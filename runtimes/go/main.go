// 📌 中間表現のGo実行系（最小形）
// Java方式: .sabaを一度IR（JSON）へコンパイルし、
// この実行系が同じIRを読む。現時点は標準ライブラリのみで
// IRの読み取りとdry-run実行までを通す最小形で、
// discordgoへの接続は同じ命令表へ足す形で後から追加する。
package main

import (
	"encoding/json"
	"fmt"
	"os"
)

type IR struct {
	Format   string `json:"format"`
	Version  int    `json:"version"`
	Bot      Bot    `json:"bot"`
	Handlers []struct {
		Event string                   `json:"event"`
		Body  []map[string]interface{} `json:"body"`
	} `json:"handlers"`
	Commands []struct {
		Name string                   `json:"name"`
		Body []map[string]interface{} `json:"body"`
	} `json:"commands"`
}

type Bot struct {
	Name    string   `json:"name"`
	Intents []string `json:"intents"`
}

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, "使い方: saba-vm bot.ir.json --dry-run")
		os.Exit(2)
	}
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		fmt.Fprintln(os.Stderr, "エラー:", err)
		os.Exit(1)
	}
	var ir IR
	if err := json.Unmarshal(data, &ir); err != nil {
		fmt.Fprintln(os.Stderr, "エラー: 中間表現を読めません:", err)
		os.Exit(1)
	}
	if ir.Format != "sabalang-ir" {
		fmt.Fprintln(os.Stderr, "エラー: 中間表現の形式が違います:", ir.Format)
		os.Exit(1)
	}
	if ir.Version != 1 {
		fmt.Fprintln(os.Stderr, "エラー: 中間表現の版に対応していません:", ir.Version)
		os.Exit(1)
	}
	fmt.Printf("bot: %s（ハンドラ %d 件、コマンド %d 件）\n",
		ir.Bot.Name, len(ir.Handlers), len(ir.Commands))
}
