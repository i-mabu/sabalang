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

// 🧪 制限判定（チャンネル・権限あり）
func BenchmarkCommandNoticeRestricted(b *testing.B) {
	ir := &IR{
		Format: "sabalang-ir", Version: 4,
		Bot: map[string]interface{}{"name": "bench"},
		Commands: []map[string]interface{}{{
			"name":            "mod",
			"path":            []interface{}{"mod"},
			"kind":            "slash",
			"guild_only":      true,
			"channel_ids":     []interface{}{"100", "200", "300"},
			"permissions":     []interface{}{"manage_messages"},
			"bot_permissions": []interface{}{"send_messages"},
		}},
	}
	vm, err := newVM(ir)
	if err != nil {
		b.Fatal(err)
	}
	client := newDiscordClient(ir, vm, "dummy")
	cmd := vm.findCommand("mod")
	actor := actorContext{
		userID: "2", guildID: "1", channelID: "300",
		context:        "guild",
		permissions:    "8192",
		hasPerms:       true,
		botPermissions: "10240",
		hasBotPerms:    true,
	}
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if notice := client.commandNotice(
			cmd, actor); notice != "" {
			b.Fatal(notice)
		}
	}
}

// 🧪 ordered.MarshalJSON（JSONシリアライズ経路）
func BenchmarkOrderedMarshalJSON(b *testing.B) {
	action := newOrdered(
		"kind", "reply",
		"text", "こんにちは <@12345> & \"test\"\n次の行",
		"ephemeral", false,
		"count", float64(42),
		"tags", []string{"alpha", "beta", "gamma"},
		"nested", []*ordered{
			newOrdered("id", "1", "name", "first", "ok", true),
			newOrdered("id", "2", "name", "second", "ok", false),
		},
	)
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		data, err := action.MarshalJSON()
		if err != nil || len(data) == 0 {
			b.Fatal(err)
		}
	}
}

// 🧪 メンション無効化（@なし高速経路）
func BenchmarkNeutralizePlain(b *testing.B) {
	text := "これは通常のメッセージ本文です。"
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if got := neutralize(text); got != text {
			b.Fatal(got)
		}
	}
}

// 🧪 emitMessage（メッセージ記録のホットパス）
func BenchmarkEmitMessage(b *testing.B) {
	vm, err := newVM(benchIR())
	if err != nil {
		b.Fatal(err)
	}
	action := newOrdered(
		"kind", "reply",
		"text", "pong",
		"ephemeral", false,
	)
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		vm.actions = nil
		if err := vm.emitMessage(action); err != nil {
			b.Fatal(err)
		}
	}
}

// 🧪 メンションID抽出（regexp不使用経路）
func BenchmarkMentionID(b *testing.B) {
	token := "<@!123456789012345678>"
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		id, ok := mentionID(token, "")
		if !ok || id == "" {
			b.Fatal("unexpected mismatch")
		}
	}
}
