// 🧪 性能測定（go test -bench . -benchmem）
package main

import "testing"

// 💡 /ping相当の最小IR
func benchIR() *IR {
	return &IR{
		Format: "sabalang-ir", Version: 4,
		Bot: map[string]interface{}{"name": "bench"},
		Commands: []map[string]interface{}{{
			"name": "ping", "path": []interface{}{"ping"},
			"kind": "slash", "options": []interface{}{},
			"body": []interface{}{map[string]interface{}{
				"op": "reply",
				"value": map[string]interface{}{
					"kind": "literal", "value": "pong"}}},
		}},
	}
}

// 🧪 コマンド実行（索引・判定なし高速経路）
func BenchmarkRunCommandPing(b *testing.B) {
	vm, err := newVM(benchIR())
	if err != nil {
		b.Fatal(err)
	}
	ctx := map[string]interface{}{
		"guild":  map[string]interface{}{"id": "1"},
		"member": map[string]interface{}{"id": "2"},
		"author": map[string]interface{}{"id": "2"},
	}
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		vm.actions = nil
		vm.steps = 0
		if err := vm.runCommand(
			"ping", nil, ctx); err != nil {
			b.Fatal(err)
		}
	}
}

// 🧪 制限判定（制限なし）
func BenchmarkCommandNoticeUnrestricted(b *testing.B) {
	ir := benchIR()
	vm, err := newVM(ir)
	if err != nil {
		b.Fatal(err)
	}
	client := newDiscordClient(ir, vm, "dummy")
	cmd := vm.findCommand("ping")
	actor := actorContext{userID: "2", guildID: "1",
		channelID: "3"}
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if notice := client.commandNotice(
			cmd, actor); notice != "" {
			b.Fatal(notice)
		}
	}
}
