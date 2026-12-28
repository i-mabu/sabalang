// 🧪 コマンド実行制限のテスト
package main

import (
	"testing"
	"time"
)

// 💡 テスト用のクライアントを作る
func restrictionClient() *discordClient {
	ir := &IR{Bot: map[string]interface{}{
		"name":      "test",
		"owner_ids": []interface{}{"111"},
		"owner_env": "SABA_TEST_OWNER_IDS",
	}}
	vm, err := newVM(ir)
	if err != nil {
		panic(err)
	}
	return newDiscordClient(ir, vm, "dummy")
}

// 🧪 制限なしは通る
func TestNoticeUnrestricted(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{"name": "ping", "kind": "slash"}
	if notice := c.commandNotice(cmd, actorContext{}); notice != "" {
		t.Fatalf("制限なしで拒否された: %s", notice)
	}
}

// 🧪 サーバー指定とguild_only
func TestNoticeGuild(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{
		"name": "x", "kind": "slash",
		"guild_ids": []interface{}{"222"}}
	if c.commandNotice(cmd, actorContext{guildID: "333"}) == "" {
		t.Fatal("指定外サーバーで通った")
	}
	if c.commandNotice(cmd, actorContext{guildID: "222"}) != "" {
		t.Fatal("指定サーバーで拒否された")
	}
	only := map[string]interface{}{
		"name": "y", "kind": "slash", "guild_only": true}
	if c.commandNotice(only, actorContext{}) == "" {
		t.Fatal("DMでguild_onlyが通った")
	}
}

// 🧪 チャンネル制限とenv上書き（未設定は安全側）
func TestNoticeChannel(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{
		"name": "omikuji", "kind": "slash",
		"channel_ids": []interface{}{"444"}}
	if c.commandNotice(cmd,
		actorContext{channelID: "555"}) == "" {
		t.Fatal("指定外チャンネルで通った")
	}
	if c.commandNotice(cmd,
		actorContext{channelID: "444"}) != "" {
		t.Fatal("指定チャンネルで拒否された")
	}
	envCmd := map[string]interface{}{
		"name": "z", "kind": "slash",
		"channel_env": "SABA_TEST_CHANNEL_IDS"}
	t.Setenv("SABA_TEST_CHANNEL_IDS", "")
	if c.commandNotice(envCmd,
		actorContext{channelID: "444"}) == "" {
		t.Fatal("env未設定で通った（安全側でない）")
	}
	t.Setenv("SABA_TEST_CHANNEL_IDS", "444, 555")
	if c.commandNotice(envCmd,
		actorContext{channelID: "555"}) != "" {
		t.Fatal("env指定チャンネルで拒否された")
	}
}

// 🧪 権限（administratorは全許可、材料なしは拒否）
func TestNoticePermissions(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{
		"name": "mod", "kind": "slash",
		"permissions": []interface{}{"manage_messages"}}
	actor := actorContext{guildID: "222",
		permissions: "8192", hasPerms: true}
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("権限ありで拒否された")
	}
	actor.permissions = "0"
	if c.commandNotice(cmd, actor) == "" {
		t.Fatal("権限なしで通った")
	}
	actor.permissions = "8"
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("administratorで拒否された")
	}
	actor.hasPerms = false
	actor.permissions = "8192"
	if c.commandNotice(cmd, actor) == "" {
		t.Fatal("判定材料なしで通った")
	}
}

// 🧪 Botオーナー限定
func TestNoticeOwner(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{
		"name": "own", "kind": "slash",
		"bot_owner_only": true}
	if c.commandNotice(cmd, actorContext{userID: "999"}) == "" {
		t.Fatal("オーナー以外で通った")
	}
	if c.commandNotice(cmd, actorContext{userID: "111"}) != "" {
		t.Fatal("オーナーで拒否された")
	}
	t.Setenv("SABA_TEST_OWNER_IDS", "777")
	if c.commandNotice(cmd, actorContext{userID: "777"}) != "" {
		t.Fatal("env指定オーナーで拒否された")
	}
}

// 🧪 クールダウン（scopeとrate）
func TestCooldown(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{
		"name": "slow", "kind": "slash",
		"cooldown_seconds": float64(60),
		"cooldown_scope":   "user",
		"cooldown_rate":    float64(1)}
	actor := actorContext{userID: "111"}
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("初回で拒否された")
	}
	if c.commandNotice(cmd, actor) == "" {
		t.Fatal("クールダウン中なのに通った")
	}
	other := actorContext{userID: "222"}
	if c.commandNotice(cmd, other) != "" {
		t.Fatal("別ユーザーが巻き込まれた")
	}
	// 💡 期限切れ後は通る
	now := time.Now()
	key := "slash:slow:user:111"
	c.cooldowns.mu.Lock()
	c.cooldowns.uses[key] = []time.Time{
		now.Add(-61 * time.Second)}
	c.cooldowns.mu.Unlock()
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("期限切れ後に拒否された")
	}
}
