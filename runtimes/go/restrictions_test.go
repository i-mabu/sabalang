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
		"owner_ids": []interface{}{"111111111111111111"},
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
		t.Fatal("envだけ指定で未設定なのに通った")
	}
	// 💡 宣言側IDがありenv未設定なら宣言側を使う
	declared := map[string]interface{}{
		"name": "z2", "kind": "slash",
		"channel_ids": []interface{}{"444"},
		"channel_env": "SABA_TEST_CHANNEL_IDS"}
	if c.commandNotice(declared,
		actorContext{channelID: "444"}) != "" {
		t.Fatal("env未設定で宣言側チャンネルが拒否された")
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
	if c.commandNotice(cmd, actorContext{userID: "999999999999999999"}) == "" {
		t.Fatal("オーナー以外で通った")
	}
	if c.commandNotice(cmd, actorContext{userID: "111111111111111111"}) != "" {
		t.Fatal("オーナーで拒否された")
	}
	t.Setenv("SABA_TEST_OWNER_IDS", "777777777777777777")
	if c.commandNotice(cmd, actorContext{userID: "777777777777777777"}) != "" {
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
	actor := actorContext{userID: "111111111111111111"}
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
	key := "slash:slow:user:111111111111111111"
	c.cooldowns.mu.Lock()
	c.cooldowns.uses[key] = []time.Time{
		now.Add(-61 * time.Second)}
	c.cooldowns.mu.Unlock()
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("期限切れ後に拒否された")
	}
}

// 🧪 Bot側権限（bot_permissionsとpermissionsの両方をBotが持つこと）
func TestNoticeBotPermissions(t *testing.T) {
	c := restrictionClient()
	cmd := map[string]interface{}{
		"name": "mod", "kind": "slash",
		"permissions":     []interface{}{"manage_messages"},
		"bot_permissions": []interface{}{"ban_members"}}
	actor := actorContext{guildID: "222",
		permissions: "8192", hasPerms: true,
		botPermissions: "8192", hasBotPerms: true}
	// 🔐 Botにban_membersが無ければ案内文で拒否する
	notice := c.commandNotice(cmd, actor)
	if notice != "Botに必要な権限がありません。"+
		"Botの権限とロール順位を確認してください。" {
		t.Fatalf("Bot権限不足の案内が違う: %s", notice)
	}
	actor.botPermissions = "8196"
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("Bot権限ありで拒否された")
	}
	actor.botPermissions = "8"
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("Botがadministratorで拒否された")
	}
	// 💡 判定材料なし・DMは通す（Python版と同じ）
	actor.hasBotPerms = false
	actor.botPermissions = "0"
	if c.commandNotice(cmd, actor) != "" {
		t.Fatal("Bot権限不明で拒否された")
	}
	only := map[string]interface{}{
		"name": "only", "kind": "slash",
		"bot_permissions": []interface{}{"ban_members"}}
	dm := actorContext{botPermissions: "0", hasBotPerms: true}
	if c.commandNotice(only, dm) != "" {
		t.Fatal("DMでBot権限判定が働いた")
	}
	guild := actorContext{guildID: "222",
		botPermissions: "0", hasBotPerms: true}
	if c.commandNotice(only, guild) == "" {
		t.Fatal("bot_permissionsだけの制限が効いていない")
	}
}

// 🧪 登録反映（表示制御とサーバー限定登録）
func TestRegistrationRestrictions(t *testing.T) {
	c := restrictionClient()
	c.ir.Commands = []map[string]interface{}{
		{"name": "mod", "path": []interface{}{"mod"},
			"description":     "mod",
			"permissions":     []interface{}{"manage_messages"},
			"bot_permissions": []interface{}{"ban_members"},
			"contexts":        []interface{}{"guild"},
			"installs":        []interface{}{"guild", "user"},
			"options":         []interface{}{}},
		{"name": "local", "path": []interface{}{"local"},
			"description": "local",
			"guild_ids":   []interface{}{"222"},
			"options":     []interface{}{}},
		{"name": "show", "path": []interface{}{"point", "show"},
			"description": "show", "options": []interface{}{}},
	}
	c.ir.CommandGroups = []map[string]interface{}{
		{"name": "point", "description": "point",
			"permissions": []interface{}{"manage_guild"},
			"contexts":    []interface{}{"guild", "bot_dm"},
			"guild_ids":   []interface{}{"333"},
			"groups":      []interface{}{}},
	}
	plan := c.registrationPlan()
	if len(plan.global) != 1 {
		t.Fatalf("全体登録が違う: %v", plan.global)
	}
	mod := obj(plan.global[0])
	// 🔐 default_member_permissionsはpermissionsだけ
	if mod["default_member_permissions"] != "8192" {
		t.Fatalf("default_member_permissionsが違う: %v", mod)
	}
	if len(listOf(mod["contexts"])) != 1 ||
		len(listOf(mod["integration_types"])) != 2 {
		t.Fatalf("contexts/integration_typesが違う: %v", mod)
	}
	if len(plan.guilds["222"]) != 1 ||
		len(plan.guilds["333"]) != 1 {
		t.Fatalf("サーバー限定登録が違う: %v", plan.guilds)
	}
	point := obj(plan.guilds["333"][0])
	if point["default_member_permissions"] != "32" {
		t.Fatalf("グループの権限反映が違う: %v", point)
	}
}
