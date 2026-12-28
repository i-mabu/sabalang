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

// 📌 実行者と文脈（制限判定の入力）
type actorContext struct {
	userID      string
	guildID     string
	channelID   string
	permissions string
	hasPerms    bool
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
	var out []string
	for _, part := range strings.Split(raw, ",") {
		part = strings.TrimSpace(part)
		if part != "" {
			out = append(out, part)
		}
	}
	return out
}

// 🔐 秘密らしい環境変数名は所有者指定に使わない
func isSecretEnvName(name string) bool {
	upper := strings.ToUpper(name)
	for _, word := range []string{
		"TOKEN", "SECRET", "PASSWORD", "PASSWD",
		"API_KEY", "PRIVATE", "CREDENTIAL"} {
		if strings.Contains(upper, word) {
			return true
		}
	}
	return false
}

// 🔐 Botオーナーかどうか（未設定時は常にfalse、安全側）
func (c *discordClient) isBotOwner(userID string) bool {
	if userID == "" {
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
	if cmd == nil || cmd["_restricted"] == false {
		return ""
	}
	// 💡 文脈・サーバー指定
	guildIDs := list(cmd, "guild_ids")
	if len(guildIDs) > 0 {
		if actor.guildID == "" ||
			!containsText(guildIDs, actor.guildID) {
			return "このコマンドはこのサーバーでは使えません。"
		}
	} else if contexts, ok := cmd["contexts"].([]interface{}); ok {
		context := "bot_dm"
		if actor.guildID != "" {
			context = "guild"
		}
		if !containsText(contexts, context) {
			if context == "guild" {
				return "このコマンドはサーバー内では使えません。"
			}
			return "このコマンドはサーバー内だけで使えます。"
		}
	} else if cmd["guild_only"] == true && actor.guildID == "" {
		return "このコマンドはサーバー内だけで使えます。"
	}
	// 💡 チャンネル制限（env指定時は環境変数で上書き、
	// 💡 未設定なら空リスト＝どこでも使えない安全側）
	channelIDs := list(cmd, "channel_ids")
	channelEnv := str(cmd, "channel_env")
	if len(channelIDs) > 0 || channelEnv != "" {
		allowed := map[string]bool{}
		if channelEnv != "" {
			for _, id := range envList(channelEnv) {
				allowed[id] = true
			}
		} else {
			for _, v := range channelIDs {
				allowed[toText(v)] = true
			}
		}
		if !allowed[actor.channelID] {
			return "このコマンドは決められたチャンネルでだけ使えます。"
		}
	}
	// 🔐 権限（administratorは全許可、判定材料が無ければ拒否）
	permissions := list(cmd, "permissions")
	if len(permissions) > 0 {
		if actor.guildID == "" || !actor.hasPerms {
			return "このコマンドを使う権限がありません。"
		}
		bits, err := strconv.ParseUint(
			strings.TrimSpace(actor.permissions), 10, 64)
		if err != nil {
			return "このコマンドを使う権限がありません。"
		}
		if bits&(1<<3) == 0 {
			for _, pv := range permissions {
				bit, known := permissionBits[toText(pv)]
				if !known || bits&(1<<bit) == 0 {
					return "このコマンドを使う権限がありません。"
				}
			}
		}
	}
	// 🔐 Botオーナー限定
	if cmd["bot_owner_only"] == true &&
		!c.isBotOwner(actor.userID) {
		return "この操作はBotのオーナーだけが使えます。"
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
		cmd["bot_owner_only"] == true ||
		cmd["guild_only"] == true ||
		cmd["contexts"] != nil ||
		asFloat(cmd["cooldown_seconds"]) > 0
	cmd["_restricted"] = restricted
}
