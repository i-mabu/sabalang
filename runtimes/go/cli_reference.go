// 📌 reference サブコマンド（cli.py _cmd_reference の移植）
// 💡 目録そのものは cli_lsp.go（reference.py の移植）を共用する
// 🔐 名前と短い説明だけを出し、秘密値は扱わない
package main

import (
	"fmt"
	"io"
	"os"
	"sort"
	"strings"
)

// 💡 分類と件数を分類名順で返す（reference_kinds と同じ）
func referenceKinds() [][2]interface{} {
	counts := map[string]int{}
	for _, entry := range allReferenceEntries() {
		counts[entry.kind]++
	}
	kinds := make([]string, 0, len(counts))
	for kind := range counts {
		kinds = append(kinds, kind)
	}
	sort.Strings(kinds)
	result := make([][2]interface{}, 0, len(kinds))
	for _, kind := range kinds {
		result = append(result, [2]interface{}{kind, counts[kind]})
	}
	return result
}

// 💡 見つからない場合の案内（not_found_message と同じ）
func referenceNotFound(query string) string {
	names := make([]string, 0, len(allReferenceEntries()))
	for _, entry := range allReferenceEntries() {
		names = append(names, entry.name)
	}
	base := "「" + query + "」に合う項目が見つかりませんでした。"
	hint := "saba reference だけを実行すると分類の一覧が出ます。"
	return base + suggestionSuffix(query, names) + hint
}

// 📌 reference の実行本体（表示と終了コードはPython版と同じ）
func runReference(args []string, stdout, stderr io.Writer) int {
	var query, kind string
	querySet := false
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--kind":
			if i+1 >= len(args) {
				fmt.Fprintln(stderr,
					"エラー: --kind には値が必要です。")
				return 2
			}
			kind = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--kind="):
			kind = strings.TrimPrefix(args[i], "--kind=")
		case !strings.HasPrefix(args[i], "-") && !querySet:
			query = args[i]
			querySet = true
		default:
			fmt.Fprintln(stderr,
				"エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	// 💡 名前から使い方を引く。引数なしでは分類の一覧を出す
	if query == "" && kind == "" {
		fmt.Fprintln(stdout, "分類（--kind で絞れます）:")
		for _, pair := range referenceKinds() {
			fmt.Fprintf(stdout, "  %s: %d 件\n", pair[0], pair[1])
		}
		fmt.Fprintln(stdout,
			"例: saba reference reply / saba reference --kind 組み込み")
		return 0
	}
	var kinds []string
	for _, pair := range referenceKinds() {
		kinds = append(kinds, pair[0].(string))
	}
	if kind != "" {
		known := false
		for _, candidate := range kinds {
			if candidate == kind {
				known = true
			}
		}
		if !known {
			fmt.Fprintln(stderr,
				"知らない分類 "+kind+" です。"+
					suggestionSuffix(kind, kinds)+
					"使える分類は "+strings.Join(kinds, "、")+
					" です。")
			return 1
		}
	}
	entries := searchReference(query, kind)
	if len(entries) == 0 {
		fmt.Fprintln(stderr, referenceNotFound(query))
		return 1
	}
	for index, entry := range entries {
		if index > 0 {
			fmt.Fprintln(stdout)
		}
		fmt.Fprintln(stdout, formatReferenceEntry(entry))
	}
	return 0
}

// 💡 reference サブコマンド（標準出力・標準エラーへ書く）
func cliReference(args []string) int {
	return runReference(args, os.Stdout, os.Stderr)
}
