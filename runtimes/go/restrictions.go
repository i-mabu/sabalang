// 📌 コマンド実行制限（安全機構）
// 🔐 Python版commands.pyと同じ意味論で、制限がある場合だけ判定する
// 🔐 制限なしコマンドは従来の高速経路のまま通す
package main

import (
	"math"
	"os"
	"strconv"
	"strings"
	"sync"
	"time"
)

// 💡 Discord権限名からビット位置への変換（公式の並び）
var permissionBits = map[string]uint{
	"create_instant_invite": 0, "kick_members": 1,
	"ban_members": 2, "administrator": 3,
	"manage_channels": 4, "manage_guild": 5,
	"add_reactions": 6, "view_audit_log": 7,
	"priority_speaker": 8, "stream": 9,
	"view_channel": 10, "send_messages": 11,
	"send_tts_messages": 12, "manage_messages": 13,
	"embed_links": 14, "attach_files": 15,
	"read_message_history": 16, "mention_everyone": 17,
	"use_external_emojis": 18, "view_guild_insights": 19,
	"connect": 20, "speak": 21, "mute_members": 22,
	"deafen_members": 23, "move_members": 24,
	"use_voice_activation": 25, "change_nickname": 26,
	"manage_nicknames": 27, "manage_roles": 28,
	"manage_webhooks": 29, "manage_emojis_and_stickers": 30,
	"use_application_commands": 31, "request_to_speak": 32,
	"manage_events": 33, "manage_threads": 34,
	"create_public_threads": 35, "create_private_threads": 36,
	"use_external_stickers": 37, "send_messages_in_threads": 38,
	"use_embedded_activities": 39, "moderate_members": 40,
	"use_soundboard": 42, "create_events": 44,
	"send_voice_messages": 46, "send_polls": 49,
	"use_external_apps": 50, "create_expressions": 43,
	"manage_expressions": 30, "use_external_sounds": 45,
	"pin_messages": 51, "bypass_slowmode": 52,
	"manage_permissions": 28, "set_voice_channel_status": 48,
	"create_polls": 49,
}

var secretEnvParts = map[string]bool{
	"TOKEN": true, "SECRET": true, "PASSWORD": true,
	"PASSWD": true, "PRIVATE": true, "CREDENTIAL": true,
	"CREDENTIALS": true, "KEY": true, "AUTH": true,
	"SESSION": true, "COOKIE": true, "BEARER": true,
	"DSN": true, "OAUTH": true, "JWT": true,
}

var registrationContextNumbers = map[string]int{
	"guild": 0, "bot_dm": 1, "private_channel": 2,
}

var registrationInstallNumbers = map[string]int{
	"guild": 0, "user": 1,
}

// 📌 実行者と文脈（制限判定の入力）
type actorContext struct {
	userID    string
	guildID   string
	channelID string
	// 💡 "guild" / "bot_dm" / "private_channel"
	context       string
	installUser   bool
	permissions   string
	hasPerms      bool
	memberRoleIDs []string
	// 💡 Bot側の実効権限（interactionのapp_permissions等）
	botPermissions string
	hasBotPerms    bool
}

// 💡 文字列リストに値があるか
func containsText(values []interface{}, want string) bool {
	for _, v := range values {
		if toText(v) == want {
			return true
		}
	}
	return false
}

// 💡 環境変数のカンマ区切りリストを読む（値は表示しない）
func envList(name string) []string {
	raw := os.Getenv(name)
	if strings.TrimSpace(raw) == "" {
		return nil
	}
	return strings.FieldsFunc(raw, func(r rune) bool {
		return r == ',' || r == ' ' || r == '\t' ||
			r == '\n' || r == '\r'
	})
}

// 🔐 秘密らしい環境変数名は所有者指定に使わない
func isSecretEnvName(name string) bool {
	switch strings.ToUpper(name) {
	case "DATABASE_URL", "REDIS_URL", "AMQP_URL",
		"MONGODB_URI", "MONGO_URL", "MYSQL_URL",
		"POSTGRES_URL", "POSTGRESQL_URL":
		return true
	}
	for _, part := range strings.Split(
		strings.ToUpper(name), "_") {
		if secretEnvParts[part] {
			return true
		}
	}
	return false
}

// 💡 空でないASCII数字だけの文字列か
func isASCIIDigits(value string) bool {
	if value == "" {
		return false
	}
	for i := 0; i < len(value); i++ {
		if value[i] < '0' || value[i] > '9' {
			return false
		}
	}
	return true
}

// 💡 ユーザーIDらしい形か（17〜20桁の数字、Python版と同じ）
func isUserID(value string) bool {
	if len(value) < 17 || len(value) > 20 {
		return false
	}
	return isASCIIDigits(value)
}

// 💡 ビット集合に指定権限がすべて含まれるか（administratorは全許可）
func hasAllPermissions(bits uint64, groups ...[]interface{}) bool {
	if bits&(1<<3) != 0 {
		return true
	}
	for _, perms := range groups {
		for _, pv := range perms {
			bit, known := permissionBits[toText(pv)]
			if !known || bits&(1<<bit) == 0 {
				return false
			}
		}
	}
	return true
}

// 🔐 Botオーナーかどうか（未設定時は常にfalse、安全側）
func (c *discordClient) isBotOwner(userID string) bool {
	if !isUserID(userID) {
		return false
	}
	if containsText(list(c.ir.Bot, "owner_ids"), userID) {
		return true
	}
	envName := str(c.ir.Bot, "owner_env")
	if envName == "" || isSecretEnvName(envName) {
		return false
	}
	for _, id := range envList(envName) {
		if id == userID {
			return true
		}
	}
	return false
}

// 📌 クールダウン記録（Python版CooldownTrackerと同じ意味論）
type cooldownTracker struct {
	mu   sync.Mutex
	uses map[string][]time.Time
}

// 💡 使える場合は記録して0、待つ場合は残り秒数を返す
func (t *cooldownTracker) check(cmd map[string]interface{},
	actor actorContext, now time.Time) float64 {
	seconds := asFloat(cmd["cooldown_seconds"])
	if seconds <= 0 {
		return 0
	}
	scope := str(cmd, "cooldown_scope")
	scopeID := actor.userID
	switch scope {
	case "guild":
		scopeID = actor.guildID
		if scopeID == "" {
			scopeID = "dm:" + actor.userID
		}
	case "channel":
		scopeID = actor.channelID
		if scopeID == "" {
			scopeID = "dm:" + actor.userID
		}
	case "global":
		scopeID = "global"
	default:
		scope = "user"
	}
	key := str(cmd, "kind") + ":" + commandQualifiedName(cmd) +
		":" + scope + ":" + scopeID
	rate := int(asFloat(cmd["cooldown_rate"]))
	if rate < 1 {
		rate = 1
	}
	window := time.Duration(seconds * float64(time.Second))
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.uses == nil {
		t.uses = map[string][]time.Time{}
	}
	uses := t.uses[key]
	drop := 0
	for drop < len(uses) && now.Sub(uses[drop]) >= window {
		drop++
	}
	uses = uses[drop:]
	if len(uses) >= rate {
		t.uses[key] = uses
		remaining := window - now.Sub(uses[0])
		if remaining < 0 {
			return 0
		}
		return remaining.Seconds()
	}
	t.uses[key] = append(uses, now)
	return 0
}

// 💡 クールダウン案内文（Python版と同じ文面）
func cooldownNotice(remaining float64) string {
	wait := int(math.Max(1, math.Ceil(remaining)))
	var text string
	switch {
	case wait >= 3600:
		text = "約" + strconv.Itoa(int(math.Ceil(
			float64(wait)/3600))) + "時間"
	case wait >= 60:
		text = "約" + strconv.Itoa(int(math.Ceil(
			float64(wait)/60))) + "分"
	default:
		text = "あと" + strconv.Itoa(wait) + "秒"
	}
	return "クールダウン中です。" + text +
		"待ってからもう一度試してください。"
}

// 💡 コマンドの修飾名（経路を空白でつないだ形）
func commandQualifiedName(cmd map[string]interface{}) string {
	var path []string
	for _, pv := range list(cmd, "path") {
		path = append(path, toText(pv))
	}
	if len(path) == 0 {
		return str(cmd, "name")
	}
	return strings.Join(path, " ")
}

// 📌 実行制限の判定（実行できる場合は空文字）
// 🔐 判定順はPython版と同じ: 文脈→チャンネル→権限→所有者→クールダウン
func (c *discordClient) commandNotice(
	cmd map[string]interface{}, actor actorContext) string {
	if cmd == nil {
		return ""
	}
	if cmd["_restricted"] == false && !actor.installUser {
		return ""
	}
	// 💡 文脈・インストール・サーバー指定
	installs, installsKnown := cmd["installs"].([]interface{})
	install := "guild"
	if actor.installUser {
		install = "user"
	}
	if installsKnown {
		if !containsText(installs, install) {
			if actor.installUser {
				return "このコマンドはユーザー" +
					"インストールでは使えません。"
			}
			return "このコマンドはサーバーへの" +
				"インストールでは使えません。"
		}
	} else if actor.installUser {
		return "このコマンドはユーザー" +
			"インストールでは使えません。"
	}
	context := actor.context
	if context == "" {
		context = "bot_dm"
		if actor.guildID != "" {
			context = "guild"
		}
	}
	guildIDs := list(cmd, "guild_ids")
	if len(guildIDs) > 0 {
		if context != "guild" ||
			!containsText(guildIDs, actor.guildID) {
			return "このコマンドはこのサーバーでは使えません。"
		}
	} else if contexts, ok := cmd["contexts"].([]interface{}); ok {
		if !containsText(contexts, context) {
			if context == "guild" {
				return "このコマンドはサーバー内では使えません。"
			}
			return "このコマンドはサーバー内だけで使えます。"
		}
	} else if cmd["guild_only"] == true && context != "guild" {
		return "このコマンドはサーバー内だけで使えます。"
	}
	// 💡 チャンネル制限（env設定時は上書き、未設定で
	// 💡 宣言側IDがあればそちら、無ければ空＝どこでも不可）
	channelIDs := list(cmd, "channel_ids")
	channelEnv := str(cmd, "channel_env")
	if len(channelIDs) > 0 || channelEnv != "" {
		allowed := false
		envOverride := false
		if channelEnv != "" && !isSecretEnvName(channelEnv) {
			sawDigitID := false
			for _, id := range envList(channelEnv) {
				if isASCIIDigits(id) {
					sawDigitID = true
					if id == actor.channelID {
						allowed = true
					}
				}
			}
			if sawDigitID {
				envOverride = true
			} else if strings.TrimSpace(
				os.Getenv(channelEnv)) != "" {
				envOverride = true
				allowed = false
			}
		}
		if !envOverride {
			allowed = containsText(channelIDs, actor.channelID)
		}
		if !allowed {
			return "このコマンドは決められたチャンネルでだけ使えます。"
		}
	}
	// 🔐 権限（administratorは全許可、判定材料が無ければ拒否）
	permissions := list(cmd, "permissions")
	if len(permissions) > 0 {
		if context != "guild" || !actor.hasPerms {
			return "このコマンドを使う権限がありません。"
		}
		bits, err := strconv.ParseUint(
			strings.TrimSpace(actor.permissions), 10, 64)
		if err != nil || !hasAllPermissions(bits, permissions) {
			return "このコマンドを使う権限がありません。"
		}
	}
	// 🔐 Botオーナー限定
	if cmd["bot_owner_only"] == true &&
		!c.isBotOwner(actor.userID) {
		return "この操作はBotのオーナーだけが使えます。"
	}
	// 🔐 Bot側権限（Python版と同じくpermissionsと
	// 🔐 bot_permissionsの両方をBotが持つこと。
	// 🔐 DM・判定材料なしは通す。administratorは全許可）
	botPermissions := list(cmd, "bot_permissions")
	if actor.guildID != "" &&
		(len(permissions) > 0 || len(botPermissions) > 0) &&
		actor.hasBotPerms {
		bits, err := strconv.ParseUint(
			strings.TrimSpace(actor.botPermissions), 10, 64)
		if err != nil || !hasAllPermissions(
			bits, permissions, botPermissions) {
			return "Botに必要な権限がありません。" +
				"Botの権限とロール順位を確認してください。"
		}
	}
	// 💡 クールダウン（最後に数える）
	if remaining := c.cooldowns.check(
		cmd, actor, time.Now()); remaining > 0 {
		return cooldownNotice(remaining)
	}
	return ""
}

// 💡 名前からコマンド宣言を探す（索引経由）
func (vm *VM) findCommand(name string) map[string]interface{} {
	if vm.commandIndex == nil {
		return nil
	}
	return vm.commandIndex[name]
}

// 💡 名前と種別からcontext menu宣言を探す
func (vm *VM) findContextMenu(
	name, kind string) map[string]interface{} {
	for _, cmd := range vm.ir.ContextMenus {
		if str(cmd, "name") == name &&
			(kind == "" || str(cmd, "kind") == kind) {
			return cmd
		}
	}
	return nil
}

// 💡 名前・別名からprefixコマンド宣言を探す
func (vm *VM) findPrefixCommand(
	name string) map[string]interface{} {
	for _, cmd := range vm.ir.PrefixCommands {
		if str(cmd, "name") == name ||
			containsText(list(cmd, "aliases"), name) {
			return cmd
		}
	}
	return nil
}

// 💡 制限の有無を事前に判定する（索引構築時に1回だけ）
func markRestricted(cmd map[string]interface{}) {
	restricted := len(list(cmd, "guild_ids")) > 0 ||
		len(list(cmd, "channel_ids")) > 0 ||
		str(cmd, "channel_env") != "" ||
		len(list(cmd, "permissions")) > 0 ||
		len(list(cmd, "bot_permissions")) > 0 ||
		cmd["bot_owner_only"] == true ||
		cmd["guild_only"] == true ||
		cmd["contexts"] != nil ||
		cmd["installs"] != nil ||
		asFloat(cmd["cooldown_seconds"]) > 0
	cmd["_restricted"] = restricted
}

// 💡 権限名リストをdefault_member_permissionsの文字列にする
// 🔐 bot_permissionsは登録へ出さない（Python版と同じ）
func defaultMemberPermissions(cmd map[string]interface{}) string {
	permissions := list(cmd, "permissions")
	if len(permissions) == 0 {
		return ""
	}
	var bits uint64
	for _, pv := range permissions {
		if bit, known := permissionBits[toText(pv)]; known {
			bits |= 1 << bit
		}
	}
	return strconv.FormatUint(bits, 10)
}

// 💡 contexts・installs・guild_onlyを登録用フィールドへ反映する
func applyRegistrationRestrictions(
	entry, cmd map[string]interface{}) {
	if contexts, ok := cmd["contexts"].([]interface{}); ok {
		values := []interface{}{}
		for _, cv := range contexts {
			if num, known := registrationContextNumbers[toText(cv)]; known {
				values = append(values, num)
			}
		}
		entry["contexts"] = values
	} else if cmd["guild_only"] == true {
		entry["contexts"] = []interface{}{0}
	}
	if installs, ok := cmd["installs"].([]interface{}); ok {
		values := []interface{}{}
		for _, iv := range installs {
			if num, known := registrationInstallNumbers[toText(iv)]; known {
				values = append(values, num)
			}
		}
		entry["integration_types"] = values
	}
	if value := defaultMemberPermissions(cmd); value != "" {
		entry["default_member_permissions"] = value
	}
}
