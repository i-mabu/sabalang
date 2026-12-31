// 📌 単体バイナリの test / doctor（ops.py の移植）
// 💡 test は偽Discordの代わりにGo VM（IR実行）で同じケースを流す
// 💡 doctor はPython版の診断項目を単体バイナリ向けに読み替える
// 🔐 トークンなどの秘密値は表示しない。実Discordへは接続しない
package main

import (
	"encoding/json"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"sort"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// 📌 ASTノードのフィールド読み取り補助

// 💡 フィールド値をそのまま返す（無ければnil）
func nodeField(node *pyNode, name string) interface{} {
	if node == nil {
		return nil
	}
	return node.fields[name]
}

// 💡 文字列フィールドを読む
func nodeStr(node *pyNode, name string) string {
	if text, ok := nodeField(node, name).(string); ok {
		return text
	}
	return ""
}

// 💡 真偽値フィールドを読む
func nodeBool(node *pyNode, name string) bool {
	return pyTruthy(nodeField(node, name))
}

// 💡 リストフィールドを要素の並びで返す（無ければ空）
func nodeList(node *pyNode, name string) []interface{} {
	value := nodeField(node, name)
	if value == nil {
		return nil
	}
	return pyIter(value)
}

// 💡 文字列リストフィールドを読む
func nodeStrList(node *pyNode, name string) []string {
	var out []string
	for _, item := range nodeList(node, name) {
		out = append(out, pyStr(item))
	}
	return out
}

// 💡 数値フィールドを読む（無ければ ok が false）
func nodeNumber(node *pyNode, name string) (float64, bool) {
	value := nodeField(node, name)
	if value == nil {
		return 0, false
	}
	return pyNumber(value)
}

// 💡 コマンドの修飾名（ast_nodes.py の qualified_name と同じ）
func nodeQualifiedName(node *pyNode) string {
	if node == nil {
		return ""
	}
	return pyStr(pyNodeMethod(node, "qualified_name"))
}

// 💡 検査だけを行い、警告の一覧を返す（表示はしない）
func checkProgramSilent(program *pyNode) ([]string, error) {
	result, err := compilerCall(func() interface{} {
		return fn_checker_check_program(nil, []interface{}{program}, nil)
	})
	if err != nil {
		return nil, err
	}
	var warnings []string
	if node, ok := result.(*pyNode); ok {
		for _, warning := range pyIter(node.fields["warnings"]) {
			warnings = append(warnings, pyStr(warning))
		}
	}
	return warnings, nil
}

// 📌 動作確認（saba test）

// 💡 テストケース1件の結果（ops.py TestCaseResult と同じ）
type testCaseResult struct {
	name   string
	ok     bool
	detail string
}

// 💡 import 文を探す正規表現（ops.py と同じ）
var testImportPattern = regexp.MustCompile(
	`(?m)^\s*import\s+"([^"]+)"`)

// 💡 .saba ファイルを探索する（ops.py _discover_saba_files と同じ）
// 💡 import 先は入口経由で検査されるため単独では流さない
func discoverSabaFiles(path string) ([]string, error) {
	info, err := os.Stat(path)
	if err == nil && !info.IsDir() {
		return []string{path}, nil
	}
	if err == nil && info.IsDir() {
		var files []string
		walkErr := filepath.WalkDir(path,
			func(current string, entry os.DirEntry,
				err error) error {
				if err != nil {
					return nil
				}
				if current == path {
					return nil
				}
				relative, relErr := filepath.Rel(path, current)
				if relErr != nil {
					return nil
				}
				parts := strings.Split(relative,
					string(filepath.Separator))
				for _, part := range parts {
					if strings.HasPrefix(part, ".") ||
						part == "build" {
						if entry.IsDir() {
							return filepath.SkipDir
						}
						return nil
					}
				}
				if !entry.IsDir() &&
					strings.HasSuffix(entry.Name(), ".saba") {
					files = append(files, current)
				}
				return nil
			})
		if walkErr != nil {
			return nil, walkErr
		}
		sort.Strings(files)
		imported := map[string]bool{}
		for _, candidate := range files {
			raw, readErr := os.ReadFile(candidate)
			if readErr != nil {
				continue
			}
			source := strings.TrimPrefix(string(raw), "\ufeff")
			for _, match := range testImportPattern.
				FindAllStringSubmatch(source, -1) {
				target := filepath.Join(
					filepath.Dir(candidate),
					filepath.FromSlash(match[1]))
				imported[resolvePathText(target)] = true
			}
		}
		var entries []string
		for _, candidate := range files {
			if !imported[resolvePathText(candidate)] {
				entries = append(entries, candidate)
			}
		}
		if len(entries) > 0 {
			return entries, nil
		}
		return files, nil
	}
	return nil, &pySabaError{
		message: fmt.Sprintf("%s が見つかりません。", path)}
}

// 💡 シンボリックリンクを解決した絶対パスにする
func resolvePathText(path string) string {
	if resolved, err := filepath.EvalSymlinks(path); err == nil {
		return resolved
	}
	absolute, err := filepath.Abs(path)
	if err != nil {
		return filepath.Clean(path)
	}
	return absolute
}

// 💡 期待値ファイル（<名前>.test.json）を読む
// 💡 ops.py _load_expectations と同じ検査・文面にする
func loadTestExpectations(
	sabaPath string) (map[string][]string, error) {
	sidecar := strings.TrimSuffix(sabaPath,
		filepath.Ext(sabaPath)) + ".test.json"
	raw, err := os.ReadFile(sidecar)
	if err != nil {
		if os.IsNotExist(err) {
			return map[string][]string{}, nil
		}
		return nil, &pySabaError{message: fmt.Sprintf(
			"%s を読めません: %v", filepath.Base(sidecar), err)}
	}
	text := strings.TrimPrefix(string(raw), "\ufeff")
	var data interface{}
	if jsonErr := json.Unmarshal([]byte(text), &data); jsonErr != nil {
		return nil, &pySabaError{message: fmt.Sprintf(
			"%s を読めません: %v", filepath.Base(sidecar), jsonErr)}
	}
	object, ok := data.(map[string]interface{})
	if !ok {
		return nil, &pySabaError{message: fmt.Sprintf(
			"%s はオブジェクトで書いてください。",
			filepath.Base(sidecar))}
	}
	var unknown []string
	for key := range object {
		if key != "expect" {
			unknown = append(unknown, key)
		}
	}
	if len(unknown) > 0 {
		sort.Strings(unknown)
		return nil, &pySabaError{message: fmt.Sprintf(
			"%s に知らない項目があります: %s",
			filepath.Base(sidecar), strings.Join(unknown, "、"))}
	}
	result := map[string][]string{}
	expectRaw, exists := object["expect"]
	if !exists {
		return result, nil
	}
	expect, ok := expectRaw.(map[string]interface{})
	if !ok {
		return nil, &pySabaError{message: fmt.Sprintf(
			"%s の expect はオブジェクトです。",
			filepath.Base(sidecar))}
	}
	for key, value := range expect {
		switch typed := value.(type) {
		case string:
			result[key] = []string{typed}
		case []interface{}:
			var items []string
			valid := true
			for _, item := range typed {
				text, isText := item.(string)
				if !isText {
					valid = false
					break
				}
				items = append(items, text)
			}
			if !valid {
				return nil, &pySabaError{message: fmt.Sprintf(
					"%s の expect.%s は文字列か配列です。",
					filepath.Base(sidecar), key)}
			}
			result[key] = items
		default:
			return nil, &pySabaError{message: fmt.Sprintf(
				"%s の expect.%s は文字列か配列です。",
				filepath.Base(sidecar), key)}
		}
	}
	return result, nil
}

// 📌 偽Discord相当の文脈（ops.py run_tests の member / guild）

// 💡 実行者の権限（ops.py で FakeMember へ渡す集合と同じ）
var testMemberPermissions = []string{
	"kick_members", "ban_members", "moderate_members",
	"manage_roles", "manage_channels", "manage_messages",
	"manage_guild", "connect", "speak",
	"read_message_history", "send_polls", "manage_nicknames",
	"create_instant_invite", "manage_webhooks",
	"view_audit_log", "manage_threads",
	"create_public_threads", "create_private_threads",
	"send_messages_in_threads", "manage_events",
	"create_expressions", "manage_expressions",
	"use_soundboard", "mute_members", "deafen_members",
	"move_members", "attach_files", "embed_links",
	"use_external_stickers", "use_external_emojis",
	"send_messages", "view_channel", "add_reactions",
}

// 💡 文字列リストをVMの値の並びにする
func textList(values []string) []interface{} {
	out := make([]interface{}, len(values))
	for i, value := range values {
		out[i] = value
	}
	return out
}

// 💡 逆参照用の浅い複製。循環参照を作らないためのもの
// 💡 （Go実行系の要約処理が循環で止まらないよう、
// 💡  2段目以降のレコード参照は落とす）
func shallowFakeValue(value interface{}) interface{} {
	switch typed := value.(type) {
	case *ordered:
		out := newOrdered()
		for _, key := range typed.keys {
			item := typed.get(key)
			switch item.(type) {
			case *ordered:
				out.set(key, nil)
			case []interface{}:
				out.set(key, shallowFakeValue(item))
			default:
				out.set(key, item)
			}
		}
		return out
	case []interface{}:
		out := make([]interface{}, len(typed))
		for i, item := range typed {
			if record, ok := item.(*ordered); ok {
				out[i] = shallowFakeValue(record)
			} else {
				out[i] = item
			}
		}
		return out
	default:
		return value
	}
}

// 💡 レコードの浅い複製を返す
func shallowFakeRecord(record *ordered) *ordered {
	if record == nil {
		return nil
	}
	copied, _ := shallowFakeValue(record).(*ordered)
	return copied
}

// 💡 偽ロールを作る（fake.py FakeRole の既定値）
func fakeRoleRecord(id, name string) *ordered {
	return newOrdered(
		"id", id, "name", name, "color", "#99AAB5",
		"position", float64(1), "managed", false,
		"mention", "<@&"+id+">", "member_count", float64(0),
		"hoist", false, "mentionable", false,
		"created_at", "2026-01-01T00:00:00+00:00",
		"permissions", []interface{}{},
		"icon_url", "", "unicode_emoji", "",
		"is_default", false, "members", []interface{}{},
		"guild", nil)
}

// 💡 偽チャンネルを作る（fake.py FakeChannel の既定値）
func fakeChannelRecord(id, name, channelType string) *ordered {
	return newOrdered(
		"id", id, "name", name, "type", channelType,
		"topic", "", "mention", "<#"+id+">",
		"voice", channelType == "voice" ||
			channelType == "stage_voice",
		"position", float64(0), "category", nil, "parent", nil,
		"category_id", "", "slowmode_delay", float64(0),
		"nsfw", false, "created_at", "2026-01-01T00:00:00+00:00",
		"member_count", float64(0),
		"members", []interface{}{},
		"overwrites", []interface{}{},
		"invites", []interface{}{},
		"webhooks", []interface{}{},
		"available_tags", []interface{}{},
		"applied_tags", []interface{}{},
		"default_sort_order", "latest_activity",
		"default_layout", "not_set",
		"require_tag", false,
		"default_thread_slowmode", float64(0),
		"default_reaction_emoji", "",
		"stage_instance", nil, "threads", []interface{}{},
		"messages", []interface{}{},
		"jump_url", "https://discord.com/channels/"+
			"300000000000000001/"+id,
		"guild", nil)
}

// 💡 偽メンバーを作る（fake.py FakeMember の既定値）
func fakeMemberRecord(id, name, displayName string,
	permissions []string, voiceChannel interface{}) *ordered {
	member := newOrdered(
		"id", id, "name", name, "username", name,
		"display_name", displayName, "global_name", displayName,
		"nickname", "", "nick", "",
		"mention", "<@"+id+">", "bot", false,
		"roles", []interface{}{}, "role_ids", []interface{}{},
		"role_count", float64(0), "role_names", []interface{}{},
		"top_role", nil, "color", "#000000",
		"permissions", textList(permissions),
		"joined_at", "2026-01-01T00:00:00+00:00",
		"created_at", "2025-01-01T00:00:00+00:00",
		"kicked", false, "banned", false,
		"timeout_minutes", nil,
		"voice_channel", voiceChannel,
		"avatar_url",
		"https://cdn.discordapp.com/embed/avatars/0.png",
		"status", "online", "activity", "",
		"activities", []interface{}{},
		"pending", false, "premium_since", "",
		"timed_out_until", "", "is_on_mobile", false,
		"suppress", true, "speaker", false,
		"voice_mute", false, "voice_deaf", false,
		"guild", nil, "dm_channel", nil)
	member.set("presence", newOrdered(
		"status", "online", "activity", "",
		"activities", []interface{}{},
		"member", shallowFakeRecord(member), "guild", nil,
		"mobile_status", "offline",
		"desktop_status", "online", "web_status", "offline"))
	return member
}

// 💡 偽サーバーを作る（fake.py FakeGuild の既定値）
func fakeGuildRecord(id, name string,
	channels, roles, members []interface{}) *ordered {
	owner := fakeMemberRecord("100000000000000099", "owner",
		"オーナー", nil, nil)
	var textChannels, voiceChannels []interface{}
	for _, channel := range channels {
		record := obj(channel)
		switch toText(record["type"]) {
		case "text", "news":
			textChannels = append(textChannels, channel)
		case "voice", "stage_voice":
			voiceChannels = append(voiceChannels, channel)
		}
	}
	if textChannels == nil {
		textChannels = []interface{}{}
	}
	if voiceChannels == nil {
		voiceChannels = []interface{}{}
	}
	guild := newOrdered(
		"id", id, "name", name, "member_count", float64(10),
		"channels", channels, "roles", roles,
		"members", members, "owner", owner,
		"owner_id", "100000000000000099",
		"description", "", "icon_url", "", "banner_url", "",
		"splash_url", "", "discovery_splash_url", "",
		"system_channel_flags", []interface{}{},
		"created_at", "2025-01-01T00:00:00+00:00",
		"premium_tier", float64(0), "boost_count", float64(0),
		"role_count", float64(len(roles)),
		"channel_count", float64(len(channels)),
		"emoji_count", float64(0), "sticker_count", float64(0),
		"emojis", []interface{}{}, "stickers", []interface{}{},
		"threads", []interface{}{}, "invites", []interface{}{},
		"webhooks", []interface{}{},
		"scheduled_events", []interface{}{},
		"automod_rules", []interface{}{},
		"audit_log_entries", []interface{}{},
		"soundboard_sounds", []interface{}{},
		"stage_instances", []interface{}{},
		"categories", []interface{}{},
		"text_channels", textChannels,
		"voice_channels", voiceChannels,
		"forums", []interface{}{},
		"stage_channels", []interface{}{},
		"afk_channel", nil, "afk_timeout", float64(300),
		"system_channel", nil, "rules_channel", nil,
		"public_updates_channel", nil,
		"verification_level", "none",
		"default_notifications", "all_messages",
		"explicit_content_filter", "disabled",
		"preferred_locale", "ja",
		"premium_progress_bar_enabled", false,
		"features", []interface{}{},
		"left", false, "leave_reason", "")
	// 💡 配下オブジェクトへサーバー参照をそろえる（FakeGuild.sync）
	for _, channel := range channels {
		if record, ok := channel.(*ordered); ok {
			record.set("guild", shallowFakeRecord(guild))
		}
	}
	for _, role := range roles {
		if record, ok := role.(*ordered); ok {
			record.set("guild", shallowFakeRecord(guild))
		}
	}
	for _, member := range members {
		if record, ok := member.(*ordered); ok {
			record.set("guild", shallowFakeRecord(guild))
			if presence, ok := record.get("presence").(*ordered); ok {
				presence.set("guild", shallowFakeRecord(guild))
			}
		}
	}
	return guild
}

// 💡 偽添付ファイルを作る（fake.py FakeAttachment の既定値）
func fakeAttachmentRecord(filename string, size float64) *ordered {
	extension := ""
	if dot := strings.LastIndex(filename, "."); dot >= 0 {
		extension = strings.ToLower(filename[dot+1:])
	}
	image := map[string]bool{
		"png": true, "jpg": true, "jpeg": true, "gif": true,
		"webp": true, "bmp": true}[extension]
	video := map[string]bool{
		"mp4": true, "mov": true, "webm": true, "mkv": true,
	}[extension]
	audio := map[string]bool{
		"mp3": true, "wav": true, "ogg": true, "opus": true,
		"m4a": true, "flac": true}[extension]
	url := "https://cdn.discordapp.com/attachments/example/" +
		"file.png"
	return newOrdered(
		"id", "700000000000000001", "filename", filename,
		"size", size, "content_type", "image/png",
		"url", url, "proxy_url", url,
		"width", float64(0), "height", float64(0),
		"description", "", "extension", extension,
		"spoiler", strings.HasPrefix(filename, "SPOILER_"),
		"ephemeral", false, "duration_seconds", float64(0),
		"is_image", image, "is_video", video,
		"is_audio", audio, "is_gif", extension == "gif",
		"path", filename)
}

// 💡 偽メッセージを作る（fake.py FakeMessage の既定値）
func fakeMessageRecord(content string, author, channel,
	guild interface{}, attachments []interface{}) *ordered {
	if attachments == nil {
		attachments = []interface{}{}
	}
	guildID := ""
	if record := obj(guild); record != nil {
		guildID = toText(record["id"])
	}
	channelID := ""
	if record := obj(channel); record != nil {
		channelID = toText(record["id"])
	}
	jumpGuild := guildID
	if jumpGuild == "" {
		jumpGuild = "@me"
	}
	return newOrdered(
		"id", "400000000000000001", "content", content,
		"clean_content", content, "author", author,
		"channel", channel, "guild", guild,
		"channel_id", channelID, "guild_id", guildID,
		"is_self", false, "pinned", false, "deleted", false,
		"reactions", []interface{}{},
		"reaction_count", float64(0),
		"attachments", attachments,
		"attachment_count", float64(len(attachments)),
		"created_at", "2026-01-01T00:00:00+00:00",
		"edited_at", "", "edited", false,
		"reference", nil, "reference_id", "",
		"mentions", []interface{}{}, "mention_count", float64(0),
		"role_mentions", []interface{}{},
		"channel_mentions", []interface{}{},
		"mention_everyone", false, "type", "default",
		"system", false, "tts", false, "webhook_id", "",
		"embeds", []interface{}{}, "embed_count", float64(0),
		"poll", nil, "layout", nil,
		"components", []interface{}{},
		"crossposted", false, "silent", false,
		"stickers", []interface{}{}, "sticker_count", float64(0),
		"jump_url", "https://discord.com/channels/"+
			jumpGuild+"/"+channelID+"/400000000000000001")
}

// 📌 テスト実行の文脈一式
type testFakeEnv struct {
	vm       *VM
	program  *pyNode
	filename string
	bot      *ordered
	member   *ordered
	guild    *ordered
	channels []*ordered
	roles    []*ordered
	// 💡 クールダウン記録（偽の時計は0で固定）
	cooldowns map[string]int
}

// 💡 ops.py run_tests と同じ member / guild を組み立てる
func newTestFakeEnv(vm *VM, program *pyNode,
	filename string) *testFakeEnv {
	memberVoice := fakeChannelRecord(
		"200000000000000003", "vc", "voice")
	member := fakeMemberRecord("100000000000000001", "tester",
		"テスター", testMemberPermissions, memberVoice)
	channels := []*ordered{
		fakeChannelRecord("200000000000000001", "ようこそ", "text"),
		fakeChannelRecord("200000000000000002", "general", "text"),
		fakeChannelRecord("200000000000000003", "vc", "voice"),
	}
	roles := []*ordered{
		fakeRoleRecord("600000000000000001", "member"),
		fakeRoleRecord("600000000000000002", "運営"),
	}
	channelValues := make([]interface{}, len(channels))
	for i, channel := range channels {
		channelValues[i] = channel
	}
	roleValues := make([]interface{}, len(roles))
	for i, role := range roles {
		roleValues[i] = role
	}
	guild := fakeGuildRecord("300000000000000001",
		"テストサーバー", channelValues, roleValues,
		[]interface{}{member})
	botDecl, _ := nodeField(program, "bot").(*pyNode)
	bot := newOrdered(
		"name", nodeStr(botDecl, "name"),
		"id", "100000000000000000",
		"mention", "<@100000000000000000>",
		"avatar_url", "", "status", "online", "activity", "",
		"shard_count", float64(1), "shard_ids", []interface{}{},
		"timezone", "Asia/Tokyo",
		"ping", float64(42), "uptime", float64(0),
		"permissions", []interface{}{})
	if botDecl != nil {
		if timezone := nodeStr(botDecl, "timezone_name"); timezone != "" {
			bot.set("timezone", timezone)
		}
		if count, ok := nodeNumber(botDecl, "shard_count"); ok &&
			count != 0 {
			bot.set("shard_count", count)
		}
		var shardIDs []interface{}
		for _, item := range nodeList(botDecl, "shard_ids") {
			if number, ok := pyNumber(item); ok {
				shardIDs = append(shardIDs, number)
			}
		}
		if shardIDs != nil {
			bot.set("shard_ids", shardIDs)
		}
		if status := nodeStr(botDecl, "presence_status"); status != "" {
			bot.set("status", status)
			bot.set("activity",
				nodeStr(botDecl, "presence_activity"))
		}
	}
	return &testFakeEnv{
		vm: vm, program: program, filename: filename, bot: bot,
		member: member, guild: guild, channels: channels,
		roles: roles, cooldowns: map[string]int{}}
}

// 💡 既定チャンネル（FakeChannel() と同じ）
func (env *testFakeEnv) defaultChannel() *ordered {
	channel := fakeChannelRecord(
		"200000000000000001", "general", "text")
	channel.set("guild", shallowFakeRecord(env.guild))
	return channel
}

// 💡 空のサーバー（DM文脈。fake.py と同じ）
func (env *testFakeEnv) emptyGuild() *ordered {
	return fakeGuildRecord("", "", []interface{}{},
		[]interface{}{}, []interface{}{})
}

// 💡 実行文脈の土台。storeの範囲キーがケース間でそろうよう
// 💡 guild / member / channel は常に入れる（Python版との既知差異）
func (env *testFakeEnv) baseContext(guild interface{}) map[string]interface{} {
	if guild == nil {
		guild = env.guild
	}
	return map[string]interface{}{
		"bot": env.bot, "guild": guild,
		"member": env.member, "author": env.member,
		"channel": env.defaultChannel(),
	}
}

// 💡 案内アクションを記録する
func (env *testFakeEnv) notice(text string, ephemeral bool) {
	env.vm.actions = append(env.vm.actions, newOrdered(
		"kind", "notice", "text", text, "ephemeral", ephemeral))
}

// 🔐 Botオーナーかどうか（環境変数は読まない。fake.py と同じ）
func (env *testFakeEnv) isBotOwner(userID string) bool {
	if !isUserID(userID) {
		return false
	}
	botDecl, _ := nodeField(env.program, "bot").(*pyNode)
	for _, ownerID := range nodeStrList(botDecl, "owner_ids") {
		if ownerID == userID && isUserID(ownerID) {
			return true
		}
	}
	return false
}

// 📌 コマンド実行の制限判定（fake.py _execute_command と同じ順序）

// 💡 文脈・インストール・サーバー指定の案内（commands.py context_notice）
func (env *testFakeEnv) contextNotice(command *pyNode,
	contextName, install, guildID string) string {
	installs := nodeStrList(command, "installs")
	if nodeField(command, "installs") == nil {
		installs = []string{"guild"}
	}
	found := false
	for _, item := range installs {
		if item == install {
			found = true
		}
	}
	if !found {
		if install == "user" {
			return "このコマンドはユーザーインストールでは使えません。"
		}
		return "このコマンドはサーバーへのインストールでは使えません。"
	}
	guildIDs := nodeStrList(command, "guild_ids")
	if len(guildIDs) > 0 {
		allowed := false
		for _, item := range guildIDs {
			if item == guildID {
				allowed = true
			}
		}
		if contextName != "guild" || !allowed {
			return "このコマンドはこのサーバーでは使えません。"
		}
		return ""
	}
	if nodeField(command, "contexts") != nil {
		contexts := nodeStrList(command, "contexts")
		allowed := false
		for _, item := range contexts {
			if item == contextName {
				allowed = true
			}
		}
		if !allowed {
			if contextName == "guild" {
				return "このコマンドはサーバー内では使えません。"
			}
			return "このコマンドはサーバー内だけで使えます。"
		}
	} else if nodeBool(command, "guild_only") &&
		contextName != "guild" {
		return "このコマンドはサーバー内だけで使えます。"
	}
	return ""
}

// 💡 チャンネル制限の案内（環境変数は空として判定する）
func (env *testFakeEnv) channelNotice(command *pyNode,
	channelID string) string {
	channelIDs := nodeStrList(command, "channel_ids")
	channelEnv := nodeStr(command, "channel_env")
	if len(channelIDs) == 0 && channelEnv == "" {
		return ""
	}
	// 💡 env未設定のため、宣言側IDが無ければどこでも使えない
	for _, item := range channelIDs {
		if item == channelID {
			return ""
		}
	}
	return "このコマンドは決められたチャンネルでだけ使えます。"
}

// 💡 権限・Botオーナーの案内（fake.py _permission_notice）
// 💡 Bot側権限は偽Discordの既定（全部あり）として通す
func (env *testFakeEnv) permissionNotice(command *pyNode,
	checkActor bool) string {
	if checkActor {
		permissions := nodeStrList(command, "permissions")
		if len(permissions) > 0 {
			held := map[string]bool{}
			for _, name := range testMemberPermissions {
				held[name] = true
			}
			if !held["administrator"] {
				for _, name := range permissions {
					if !held[name] {
						return "このコマンドを使う権限がありません。"
					}
				}
			}
		}
	}
	if nodeBool(command, "bot_owner_only") &&
		!env.isBotOwner(toText(env.member.get("id"))) {
		return "この操作はBotのオーナーだけが使えます。"
	}
	return ""
}

// 💡 クールダウン判定（偽の時計は進まないため2回目から案内）
func (env *testFakeEnv) cooldownNotice(command *pyNode,
	guildID, channelID string) string {
	seconds, ok := nodeNumber(command, "cooldown_seconds")
	if !ok || seconds == 0 {
		return ""
	}
	scope := nodeStr(command, "cooldown_scope")
	userID := toText(env.member.get("id"))
	scopeID := userID
	switch scope {
	case "guild":
		scopeID = guildID
		if scopeID == "" {
			scopeID = "dm:" + userID
		}
	case "channel":
		scopeID = channelID
		if scopeID == "" {
			scopeID = "dm:" + userID
		}
	case "global":
		scopeID = "global"
	default:
		scope = "user"
	}
	key := nodeStr(command, "kind") + ":" +
		nodeQualifiedName(command) + ":" + scope + ":" + scopeID
	rate := 1
	if value, ok := nodeNumber(command, "cooldown_rate"); ok &&
		int(value) > rate {
		rate = int(value)
	}
	if env.cooldowns[key] >= rate {
		return cooldownNotice(seconds)
	}
	env.cooldowns[key]++
	return ""
}

// 💡 オプション値の制限検査。問題があれば文面を返す
// 💡 （fake.py _validate_option_value の制限部分）
func validateTestOption(option *pyNode, value interface{}) string {
	name := nodeStr(option, "name")
	typeName := nodeStr(option, "type_name")
	if typeName == "number" || typeName == "integer" {
		number := toNumber(value)
		if minimum, ok := nodeNumber(option, "minimum"); ok &&
			number < minimum {
			return fmt.Sprintf("オプション %s は %s 以上にしてください。",
				name, pyStr(nodeField(option, "minimum")))
		}
		if maximum, ok := nodeNumber(option, "maximum"); ok &&
			number > maximum {
			return fmt.Sprintf("オプション %s は %s 以下にしてください。",
				name, pyStr(nodeField(option, "maximum")))
		}
	}
	choices := nodeList(option, "choices")
	if len(choices) > 0 {
		found := false
		for _, choice := range choices {
			choiceNode, _ := choice.(*pyNode)
			if pyEq(vmValueOf(nodeField(choiceNode, "value")),
				value) || toText(vmValueOf(
				nodeField(choiceNode, "value"))) == toText(value) {
				found = true
			}
		}
		if !found {
			return fmt.Sprintf(
				"オプション %s は選択肢の中から選んでください。", name)
		}
	}
	if typeName == "string" {
		text, _ := value.(string)
		length := utf8.RuneCountInString(text)
		if minimum, ok := nodeNumber(option, "min_length"); ok &&
			length < int(minimum) {
			return fmt.Sprintf("オプション %s は %d 文字以上にしてください。",
				name, int(minimum))
		}
		if maximum, ok := nodeNumber(option, "max_length"); ok &&
			length > int(maximum) {
			return fmt.Sprintf("オプション %s は %d 文字以内にしてください。",
				name, int(maximum))
		}
	}
	if typeName == "attachment" {
		record := obj(value)
		if maximum, ok := nodeNumber(option, "max_size"); ok &&
			record != nil && toNumber(record["size"]) > maximum {
			return fmt.Sprintf(
				"オプション %s のファイルが大きすぎます。", name)
		}
		extensions := nodeStrList(option, "extensions")
		if len(extensions) > 0 && record != nil {
			found := false
			for _, extension := range extensions {
				if extension == toText(record["extension"]) {
					found = true
				}
			}
			if !found {
				return fmt.Sprintf(
					"オプション %s に使えるのは %s ファイルです。",
					name, strings.Join(extensions, "、"))
			}
		}
	}
	return ""
}

// 💡 Python側の値をVMの値へそろえる（数値はfloat64）
func vmValueOf(value interface{}) interface{} {
	switch typed := value.(type) {
	case int64:
		return float64(typed)
	case int:
		return float64(typed)
	default:
		return value
	}
}

// 💡 仮のオプション値（ops.py _dummy_options と同じ）
func (env *testFakeEnv) dummyOptions(
	command *pyNode) map[string]interface{} {
	options := map[string]interface{}{}
	for _, optionValue := range nodeList(command, "options") {
		option, _ := optionValue.(*pyNode)
		name := nodeStr(option, "name")
		choices := nodeList(option, "choices")
		if len(choices) > 0 {
			choice, _ := choices[0].(*pyNode)
			options[name] = vmValueOf(nodeField(choice, "value"))
			continue
		}
		switch nodeStr(option, "type_name") {
		case "string":
			value := "テスト"
			if minimum, ok := nodeNumber(option, "min_length"); ok &&
				utf8.RuneCountInString(value) < int(minimum) {
				value += strings.Repeat("あ",
					int(minimum)-utf8.RuneCountInString(value))
			}
			if maximum, ok := nodeNumber(option, "max_length"); ok &&
				utf8.RuneCountInString(value) > int(maximum) {
				runes := []rune(value)
				value = string(runes[:int(maximum)])
			}
			options[name] = value
		case "number", "integer":
			value := float64(1)
			if minimum, ok := nodeNumber(option, "minimum"); ok {
				value = minimum
			}
			if maximum, ok := nodeNumber(option, "maximum"); ok &&
				value > maximum {
				value = maximum
			}
			if nodeStr(option, "type_name") == "integer" {
				value = math.Trunc(value)
			}
			options[name] = value
		case "boolean":
			options[name] = false
		case "channel", "text_channel":
			channel := fakeChannelRecord(
				"200000000000000001", "general", "text")
			channel.set("guild", shallowFakeRecord(env.guild))
			options[name] = channel
		case "voice_channel":
			channel := fakeChannelRecord(
				"200000000000000001", "vc", "voice")
			channel.set("guild", shallowFakeRecord(env.guild))
			options[name] = channel
		case "role":
			role := fakeRoleRecord("600000000000000001", "member")
			role.set("guild", shallowFakeRecord(env.guild))
			options[name] = role
		case "mentionable":
			target := fakeMemberRecord("100000000000000001",
				"target", "テスター", nil, nil)
			options[name] = newOrdered(
				"id", target.get("id"), "name", "target",
				"mention", target.get("mention"),
				"kind", "member", "target", target)
		case "attachment":
			extensions := nodeStrList(option, "extensions")
			extension := "png"
			if len(extensions) > 0 {
				extension = extensions[0]
			}
			size := float64(1024)
			if maximum, ok := nodeNumber(option, "max_size"); ok &&
				size > maximum {
				size = maximum
			}
			options[name] = fakeAttachmentRecord(
				"test."+extension, size)
		default: // 💡 member / user
			options[name] = fakeMemberRecord(
				"100000000000000001", "target", "テスター",
				nil, nil)
		}
	}
	return options
}

// 📌 ケース実行

// 💡 コマンド共通の制限判定を通してから本体を流す
// 💡 run は制限を通った場合だけ呼ばれる
func (env *testFakeEnv) executeCommand(command *pyNode,
	context map[string]interface{}, contextName, install string,
	run func() error) error {
	guildID := ""
	if contextName == "guild" {
		if record := obj(context["guild"]); record != nil {
			guildID = toText(record["id"])
		}
	}
	channelID := ""
	if record := obj(context["channel"]); record != nil {
		channelID = toText(record["id"])
	}
	if text := env.contextNotice(command, contextName, install,
		guildID); text != "" {
		env.notice(text, true)
		return nil
	}
	if text := env.channelNotice(command, channelID); text != "" {
		env.notice(text, true)
		return nil
	}
	if len(nodeList(command, "permissions")) > 0 &&
		contextName != "guild" {
		env.notice("このコマンドを使う権限がありません。", true)
		return nil
	}
	if text := env.permissionNotice(command, true); text != "" {
		env.notice(text, false)
		return nil
	}
	if text := env.cooldownNotice(command, guildID,
		channelID); text != "" {
		env.notice(text, true)
		return nil
	}
	return run()
}

// 💡 ハンドラを流す（Botオーナー制限だけ判定する）
func (env *testFakeEnv) runHandlers(event string,
	context map[string]interface{}) error {
	for _, handler := range env.vm.ir.Handlers {
		if str(handler, "event") != event {
			continue
		}
		if handler["bot_owner_only"] == true &&
			!env.isBotOwner(toText(env.member.get("id"))) {
			env.notice("この操作はBotのオーナーだけが使えます。",
				false)
			continue
		}
		scope, err := env.vm.scope(context)
		if err != nil {
			return err
		}
		if err := env.vm.runBody(list(handler, "body"),
			scope); err != nil {
			return err
		}
	}
	return env.vm.saveStore()
}

// 💡 ready ケース
func (env *testFakeEnv) runReady() error {
	return env.runHandlers("ready", env.baseContext(nil))
}

// 💡 message ケース（「おはよう」を流す）
func (env *testFakeEnv) runMessage() error {
	context := env.baseContext(nil)
	context["message"] = fakeMessageRecord("おはよう", env.member,
		context["channel"], env.guild, nil)
	return env.runHandlers("message", context)
}

// 💡 スラッシュコマンドのケース
func (env *testFakeEnv) runSlash(command *pyNode) error {
	guild := env.guild
	if guildIDs := nodeStrList(command, "guild_ids"); len(
		guildIDs) > 0 {
		channelValues := make([]interface{}, len(env.channels))
		for i, channel := range env.channels {
			channelValues[i] = channel
		}
		roleValues := make([]interface{}, len(env.roles))
		for i, role := range env.roles {
			roleValues[i] = role
		}
		guild = fakeGuildRecord(guildIDs[0], "テストサーバー",
			channelValues, roleValues,
			[]interface{}{env.member})
	}
	contextName := "guild"
	contexts := nodeStrList(command, "contexts")
	if len(contexts) > 0 {
		found := false
		for _, item := range contexts {
			if item == "guild" {
				found = true
			}
		}
		if !found {
			contextName = contexts[0]
		}
	}
	install := "guild"
	installs := nodeStrList(command, "installs")
	if len(installs) > 0 {
		found := false
		for _, item := range installs {
			if item == "guild" {
				found = true
			}
		}
		if !found {
			install = "user"
		}
	} else if contextName == "private_channel" {
		install = "user"
	}
	guildValue := interface{}(guild)
	if contextName != "guild" {
		guildValue = env.emptyGuild()
	}
	context := env.baseContext(guildValue)
	context["interaction"] = newOrdered(
		"id", "500000000000000001", "member", env.member,
		"author", env.member, "channel", context["channel"],
		"guild", guildValue)
	options := env.dummyOptions(command)
	// 💡 オプション制限に反したらPython版と同じくエラーにする
	for _, optionValue := range nodeList(command, "options") {
		option, _ := optionValue.(*pyNode)
		if value, exists := options[nodeStr(option,
			"name")]; exists {
			if text := validateTestOption(option, value); text != "" {
				line, _ := nodeNumber(option, "line")
				return fmt.Errorf("%s:%d: %s", env.filename,
					int(line), text)
			}
		}
	}
	return env.executeCommand(command, context, contextName,
		install, func() error {
			return env.vm.runCommand(nodeQualifiedName(command),
				options, context)
		})
}

// 💡 オートコンプリートのケース
func (env *testFakeEnv) runAutocomplete(command,
	option *pyNode) ([]interface{}, error) {
	// 💡 Botオーナー・チャンネル制限では候補を出さない
	if nodeBool(command, "bot_owner_only") &&
		!env.isBotOwner(toText(env.member.get("id"))) {
		return nil, nil
	}
	if env.channelNotice(command,
		"200000000000000001") != "" {
		return nil, nil
	}
	context := env.baseContext(nil)
	context["interaction"] = newOrdered(
		"id", "500000000000000001", "member", env.member,
		"author", env.member, "channel", context["channel"],
		"guild", env.guild)
	items, err := env.vm.runAutocomplete(
		nodeStr(option, "autocomplete"),
		[]interface{}{""}, context)
	if err != nil {
		return nil, err
	}
	return normalizeAutocomplete(items, option)
}

// 💡 オートコンプリート候補を整える（commands.py と同じ）
func normalizeAutocomplete(items []interface{},
	option *pyNode) ([]interface{}, error) {
	line, _ := nodeNumber(option, "line")
	fail := func(message string) ([]interface{}, error) {
		return nil, fmt.Errorf("%d行目: %s", int(line), message)
	}
	typeName := nodeStr(option, "type_name")
	var choices []interface{}
	for index, item := range items {
		if index >= 25 {
			break
		}
		var name, value interface{}
		if record := obj(item); record != nil {
			name = record["name"]
			if raw, exists := record["value"]; exists {
				value = raw
			} else {
				value = name
			}
		} else {
			name = item
			value = item
		}
		var shown string
		if typeName == "number" || typeName == "integer" {
			number, isNumber := value.(float64)
			if !isNumber {
				return fail(
					"autocomplete の候補は数値にしてください。")
			}
			if typeName == "integer" {
				if number != math.Trunc(number) {
					return fail(
						"autocomplete の候補は整数にしてください。")
				}
				value = math.Trunc(number)
			}
			shown = toText(name)
		} else {
			text, isText := value.(string)
			if !isText {
				return fail(
					"autocomplete の候補は文字列にしてください。")
			}
			if utf8.RuneCountInString(text) > 100 {
				return fail(
					"autocomplete の候補は100文字以内にしてください。")
			}
			shown = toText(name)
		}
		if strings.TrimSpace(shown) == "" {
			return fail("autocomplete の候補名が空です。")
		}
		if runes := []rune(shown); len(runes) > 100 {
			shown = string(runes[:100])
		}
		choices = append(choices, newOrdered(
			"name", shown, "value", value))
	}
	return choices, nil
}

// 💡 コンテキストメニューのケース
func (env *testFakeEnv) runContextMenu(command *pyNode) error {
	kind := nodeStr(command, "kind")
	contextName := "guild"
	contexts := nodeStrList(command, "contexts")
	if len(contexts) > 0 {
		found := false
		for _, item := range contexts {
			if item == "guild" {
				found = true
			}
		}
		if !found {
			contextName = contexts[0]
		}
	}
	install := "guild"
	installs := nodeStrList(command, "installs")
	if len(installs) > 0 {
		found := false
		for _, item := range installs {
			if item == "guild" {
				found = true
			}
		}
		if !found {
			install = "user"
		}
	}
	guildValue := interface{}(env.guild)
	if contextName != "guild" {
		guildValue = env.emptyGuild()
	}
	context := env.baseContext(guildValue)
	context["interaction"] = newOrdered(
		"id", "500000000000000001", "member", env.member,
		"author", env.member, "channel", context["channel"],
		"guild", guildValue)
	if kind == "context_user" {
		context["target"] = fakeMemberRecord(
			"100000000000000001", "target", "テスター", nil, nil)
	} else {
		target := fakeMessageRecord("対象メッセージ", env.member,
			context["channel"], guildValue, nil)
		context["target"] = target
		context["message"] = target
	}
	return env.executeCommand(command, context, contextName,
		install, func() error {
			return env.vm.runContextMenu(nodeStr(command, "name"),
				kind, context)
		})
}

// 💡 schedule のケース
func (env *testFakeEnv) runSchedule(decl *pyNode) error {
	return env.vm.runSchedule(nodeStr(decl, "name"),
		env.baseContext(nil))
}

// 💡 reminder のケース（期限切れとして1件発火させる）
func (env *testFakeEnv) runReminder(decl *pyNode) error {
	var args []interface{}
	for _, paramValue := range nodeList(decl, "params") {
		pair := pyIter(paramValue)
		typeName := ""
		if len(pair) > 1 {
			typeName = pyStr(pair[1])
		}
		switch typeName {
		case "string":
			args = append(args, "テスト")
		case "number":
			args = append(args, float64(1))
		case "boolean":
			args = append(args, false)
		case "list":
			args = append(args, &listValue{
				items: []interface{}{}})
		case "record", "dict":
			args = append(args, newOrdered())
		case "datetime":
			args = append(args, "2026-01-01")
		default:
			args = append(args, "テスト")
		}
	}
	env.vm.actions = append(env.vm.actions, newOrdered(
		"kind", "reminder_fired", "text", nodeStr(decl, "name")))
	context := env.baseContext(nil)
	context["channel"] = env.channels[1]
	return env.vm.runReminder(nodeStr(decl, "name"), args, context)
}

// 📌 プレフィックスコマンド（ops.py _run_prefix_case + fake.py の解析）

// 💡 使い方の行（commands.py usage_text と同じ）
func prefixUsageText(command *pyNode, prefix string) string {
	parts := []string{prefix + nodeStr(command, "name")}
	for _, optionValue := range nodeList(command, "options") {
		option, _ := optionValue.(*pyNode)
		shown := "<" + nodeStr(option, "name") + ">"
		choices := nodeList(option, "choices")
		if len(choices) > 0 {
			var values []string
			for _, choiceValue := range choices {
				choice, _ := choiceValue.(*pyNode)
				values = append(values,
					pyStr(nodeField(choice, "value")))
			}
			shown = "<" + strings.Join(values, "|") + ">"
		}
		if nodeBool(option, "required") {
			parts = append(parts, shown)
		} else {
			parts = append(parts,
				"["+shown[1:len(shown)-1]+"]")
		}
	}
	return strings.Join(parts, " ")
}

// 💡 引用符を尊重して引数を分ける（shlex.split 相当）
func splitPrefixArgs(text string) ([]string, bool) {
	var tokens []string
	var current strings.Builder
	inToken := false
	runes := []rune(text)
	for i := 0; i < len(runes); i++ {
		char := runes[i]
		switch {
		case char == ' ' || char == '\t' || char == '\n' ||
			char == '\r':
			if inToken {
				tokens = append(tokens, current.String())
				current.Reset()
				inToken = false
			}
		case char == '\'':
			inToken = true
			closed := false
			for i++; i < len(runes); i++ {
				if runes[i] == '\'' {
					closed = true
					break
				}
				current.WriteRune(runes[i])
			}
			if !closed {
				return nil, false
			}
		case char == '"':
			inToken = true
			closed := false
			for i++; i < len(runes); i++ {
				if runes[i] == '"' {
					closed = true
					break
				}
				if runes[i] == '\\' && i+1 < len(runes) &&
					(runes[i+1] == '"' || runes[i+1] == '\\') {
					i++
				}
				current.WriteRune(runes[i])
			}
			if !closed {
				return nil, false
			}
		case char == '\\':
			inToken = true
			if i+1 >= len(runes) {
				return nil, false
			}
			i++
			current.WriteRune(runes[i])
		default:
			inToken = true
			current.WriteRune(char)
		}
	}
	if inToken {
		tokens = append(tokens, current.String())
	}
	return tokens, true
}

// 💡 プレフィックス引数を型へ変換する。失敗したら ok が false
func (env *testFakeEnv) convertPrefixValue(option *pyNode,
	token string) (interface{}, bool) {
	switch nodeStr(option, "type_name") {
	case "string":
		return token, true
	case "number":
		value, err := strconv.ParseFloat(token, 64)
		if err != nil {
			return nil, false
		}
		return value, true
	case "integer":
		value, err := strconv.ParseInt(token, 10, 64)
		if err != nil {
			return nil, false
		}
		return float64(value), true
	case "boolean":
		switch strings.ToLower(token) {
		case "true", "yes", "on", "1", "はい":
			return true, true
		case "false", "no", "off", "0", "いいえ":
			return false, true
		}
		return nil, false
	case "member", "user":
		if id, ok := mentionID(token, ""); ok {
			if id == toText(env.member.get("id")) {
				return env.member, true
			}
			return fakeMemberRecord(id, "tester", "テスター",
				nil, nil), true
		}
		if token == "tester" || token == "テスター" {
			return env.member, true
		}
		return nil, false
	case "role":
		if id, ok := mentionID(token, "&"); ok {
			for _, role := range env.roles {
				if toText(role.get("id")) == id {
					return role, true
				}
			}
			return fakeRoleRecord(id, "member"), true
		}
		for _, role := range env.roles {
			if toText(role.get("name")) == token {
				return role, true
			}
		}
		return nil, false
	case "channel", "text_channel", "voice_channel":
		typeName := nodeStr(option, "type_name")
		var channel *ordered
		if id, ok := mentionID(token, "#"); ok {
			for _, candidate := range env.channels {
				if toText(candidate.get("id")) == id {
					channel = candidate
				}
			}
			if channel == nil {
				channelType := "text"
				if typeName == "voice_channel" {
					channelType = "voice"
				}
				channel = fakeChannelRecord(id, "general",
					channelType)
			}
		} else {
			for _, candidate := range env.channels {
				if toText(candidate.get("name")) == token {
					channel = candidate
				}
			}
			if channel == nil {
				return nil, false
			}
		}
		if typeName == "voice_channel" &&
			channel.get("voice") != true {
			return nil, false
		}
		if typeName == "text_channel" {
			channelType := toText(channel.get("type"))
			if channelType != "text" && channelType != "news" {
				return nil, false
			}
		}
		return channel, true
	case "mentionable":
		if id, ok := mentionID(token, "&"); ok {
			roleValue, ok := env.convertPrefixValue(
				&pyNode{kind: "Option", fields: map[string]interface{}{
					"type_name": "role"}}, token)
			if !ok {
				return nil, false
			}
			role := obj(roleValue)
			return newOrdered(
				"id", id, "name", role["name"],
				"mention", "<@&"+id+">", "kind", "role",
				"target", roleValue), true
		}
		memberValue, ok := env.convertPrefixValue(
			&pyNode{kind: "Option", fields: map[string]interface{}{
				"type_name": "member"}}, token)
		if ok {
			member := obj(memberValue)
			return newOrdered(
				"id", member["id"], "name", member["name"],
				"mention", member["mention"], "kind", "member",
				"target", memberValue), true
		}
		roleValue, ok := env.convertPrefixValue(
			&pyNode{kind: "Option", fields: map[string]interface{}{
				"type_name": "role"}}, token)
		if ok {
			role := obj(roleValue)
			return newOrdered(
				"id", role["id"], "name", role["name"],
				"mention", role["mention"], "kind", "role",
				"target", roleValue), true
		}
		return nil, false
	}
	return nil, false
}

// 💡 メンション形式からIDを取り出す（kind は "" / "&" / "#"）
func mentionID(token, kind string) (string, bool) {
	if !strings.HasSuffix(token, ">") {
		return "", false
	}
	var inner string
	switch kind {
	case "&":
		if !strings.HasPrefix(token, "<@&") {
			return "", false
		}
		inner = token[3 : len(token)-1]
	case "#":
		if !strings.HasPrefix(token, "<#") {
			return "", false
		}
		inner = token[2 : len(token)-1]
	default:
		if strings.HasPrefix(token, "<@!") {
			inner = token[3 : len(token)-1]
		} else if strings.HasPrefix(token, "<@") {
			inner = token[2 : len(token)-1]
		} else {
			return "", false
		}
	}
	if !isASCIIDigits(inner) {
		return "", false
	}
	return inner, true
}

// 💡 プレフィックスコマンドのケース
// 💡 ops.py が組み立てた本文を fake.py と同じ手順で解析する
func (env *testFakeEnv) runPrefix(command *pyNode) error {
	botDecl, _ := nodeField(env.program, "bot").(*pyNode)
	prefix := nodeStr(command, "prefix")
	if prefix == "" && botDecl != nil {
		prefix = nodeStr(botDecl, "prefix")
	}
	if prefix == "" {
		prefix = "!"
	}
	dummy := env.dummyOptions(command)
	var tokens []string
	var attachments []interface{}
	for _, optionValue := range nodeList(command, "options") {
		option, _ := optionValue.(*pyNode)
		value := dummy[nodeStr(option, "name")]
		switch nodeStr(option, "type_name") {
		case "attachment":
			attachments = append(attachments, value)
		case "member", "user", "mentionable":
			tokens = append(tokens,
				"<@"+toText(env.member.get("id"))+">")
		case "role":
			tokens = append(tokens,
				"<@&"+toText(env.roles[0].get("id"))+">")
		case "channel", "text_channel", "voice_channel":
			typeName := nodeStr(option, "type_name")
			channel := env.channels[0]
			for _, candidate := range env.channels {
				if typeName == "voice_channel" &&
					candidate.get("voice") != true {
					continue
				}
				if typeName == "text_channel" {
					channelType := toText(candidate.get("type"))
					if channelType != "text" &&
						channelType != "news" {
						continue
					}
				}
				channel = candidate
				break
			}
			tokens = append(tokens,
				"<#"+toText(channel.get("id"))+">")
		case "boolean":
			if value == true {
				tokens = append(tokens, "true")
			} else {
				tokens = append(tokens, "false")
			}
		default:
			tokens = append(tokens, pyStr(value))
		}
	}
	content := prefix + nodeStr(command, "name")
	if len(tokens) > 0 {
		content += " " + strings.Join(tokens, " ")
	}
	contexts := nodeStrList(command, "contexts")
	dm := len(contexts) > 0
	for _, item := range contexts {
		if item == "guild" {
			dm = false
		}
	}
	guildValue := interface{}(env.guild)
	if dm {
		guildValue = env.emptyGuild()
	}
	// 💡 一致するプレフィックスコマンドを探す（長い接頭辞を優先）
	var matched *pyNode
	matchedPrefix := ""
	matchedTail := ""
	for _, candidateValue := range nodeList(env.program,
		"prefix_commands") {
		candidate, _ := candidateValue.(*pyNode)
		candidatePrefix := nodeStr(candidate, "prefix")
		if candidatePrefix == "" && botDecl != nil {
			candidatePrefix = nodeStr(botDecl, "prefix")
		}
		if candidatePrefix == "" ||
			!strings.HasPrefix(content, candidatePrefix) {
			continue
		}
		rest := content[len(candidatePrefix):]
		head, tail := rest, ""
		if index := strings.Index(rest, " "); index >= 0 {
			head, tail = rest[:index],
				strings.TrimSpace(rest[index+1:])
		}
		head = strings.TrimSpace(head)
		names := append([]string{nodeStr(candidate, "name")},
			nodeStrList(candidate, "aliases")...)
		found := false
		for _, name := range names {
			if strings.EqualFold(head, name) {
				found = true
			}
		}
		if found && (matched == nil ||
			len(candidatePrefix) > len(matchedPrefix)) {
			matched = candidate
			matchedPrefix = candidatePrefix
			matchedTail = tail
		}
	}
	context := env.baseContext(guildValue)
	context["message"] = fakeMessageRecord(content, env.member,
		context["channel"], guildValue, attachments)
	if matched == nil {
		// 💡 一致しなければ通常のmessageハンドラへ流れる
		return env.runHandlers("message", context)
	}
	usage := prefixUsageText(matched, matchedPrefix)
	replyNotice := func(text string) error {
		env.vm.actions = append(env.vm.actions, newOrdered(
			"kind", "reply",
			"text", text+"\n使い方: "+usage,
			"ephemeral", false))
		return nil
	}
	var argTokens []string
	if matchedTail != "" {
		split, ok := splitPrefixArgs(matchedTail)
		if !ok {
			return replyNotice("引数の引用符が閉じていません。")
		}
		argTokens = split
	}
	values := map[string]interface{}{}
	remainingAttachments := append([]interface{}{}, attachments...)
	index := 0
	options := nodeList(matched, "options")
	for position, optionValue := range options {
		option, _ := optionValue.(*pyNode)
		name := nodeStr(option, "name")
		last := position == len(options)-1
		if nodeStr(option, "type_name") == "attachment" {
			if len(remainingAttachments) > 0 {
				values[name] = remainingAttachments[0]
				remainingAttachments = remainingAttachments[1:]
			} else if nodeBool(option, "required") {
				return replyNotice(fmt.Sprintf(
					"オプション %s にはファイルの添付が必要です。",
					name))
			}
			continue
		}
		if index >= len(argTokens) {
			if nodeBool(option, "required") {
				return replyNotice(fmt.Sprintf(
					"オプション %s が必要です。", name))
			}
			continue
		}
		if nodeStr(option, "type_name") == "string" && last {
			values[name] = strings.Join(argTokens[index:], " ")
			index = len(argTokens)
			continue
		}
		token := argTokens[index]
		index++
		converted, ok := env.convertPrefixValue(option, token)
		if !ok {
			return replyNotice(fmt.Sprintf(
				"オプション %s の値が正しくありません。", name))
		}
		values[name] = converted
	}
	if index < len(argTokens) {
		return replyNotice("引数が多すぎます。")
	}
	for _, optionValue := range options {
		option, _ := optionValue.(*pyNode)
		if value, exists := values[nodeStr(option,
			"name")]; exists {
			if text := validateTestOption(option,
				value); text != "" {
				return replyNotice(text)
			}
		}
	}
	contextName := "guild"
	if dm {
		contextName = "bot_dm"
	}
	context["interaction"] = newOrdered(
		"id", "500000000000000001", "member", env.member,
		"author", env.member, "channel", context["channel"],
		"guild", guildValue)
	start := len(env.vm.actions)
	err := env.executeCommand(matched, context, contextName,
		"guild", func() error {
			return env.vm.runPrefixCommand(
				nodeStr(matched, "name"), values, context)
		})
	// 💡 プレフィックスでは案内も通常の返信として見せる
	for _, action := range env.vm.actions[start:] {
		if action.get("kind") == "notice" {
			action.set("kind", "reply")
			text := toText(action.get("text"))
			if !strings.Contains(text, "使い方:") {
				action.set("text", text+"\n使い方: "+usage)
			}
		}
	}
	return err
}

// 📌 結果テキスト（ops.py _result_text と同じ範囲）

// 💡 アクション群と候補から期待文字列確認用のテキストを作る
func testResultText(actions []*ordered,
	choices []interface{}) string {
	var parts []string
	for _, choice := range choices {
		record := obj(choice)
		parts = append(parts, toText(record["name"]))
		parts = append(parts, toText(record["value"]))
	}
	for _, action := range actions {
		if text := toText(action.get("text")); text != "" {
			parts = append(parts, text)
		}
		if poll := obj(action.get("poll")); poll != nil {
			parts = append(parts, toText(poll["question"]))
			for _, answer := range listOf(poll["answers"]) {
				parts = append(parts,
					toText(obj(answer)["text"]))
			}
		}
		// 💡 Components V2 layout のテキストも拾う
		collectLayoutText(action.get("layout"), &parts)
		if payload := obj(action.get("payload")); payload != nil {
			collectLayoutText(payload["layout"], &parts)
		}
		for _, embed := range listOf(action.get("embeds")) {
			record := obj(embed)
			parts = append(parts, toText(record["title"]))
			parts = append(parts, toText(record["description"]))
		}
		payload := obj(action.get("payload"))
		if payload == nil {
			continue
		}
		for _, entry := range listOf(payload["attachments"]) {
			record := obj(entry)
			parts = append(parts, toText(record["filename"]))
			parts = append(parts, toText(record["path"]))
		}
		for _, sticker := range listOf(payload["stickers"]) {
			if record := obj(sticker); record != nil {
				parts = append(parts, toText(record["name"]))
			} else {
				parts = append(parts, toText(sticker))
			}
		}
		for _, media := range listOf(payload["media_urls"]) {
			if pair, ok := media.([]interface{}); ok &&
				len(pair) > 1 {
				parts = append(parts, toText(pair[1]))
			} else {
				parts = append(parts, toText(media))
			}
		}
	}
	return strings.Join(parts, "\n")
}

// 💡 layout の text / content を再帰的に集める
func collectLayoutText(value interface{}, parts *[]string) {
	if value == nil {
		return
	}
	if items, ok := listItems(value); ok {
		for _, item := range items {
			collectLayoutText(item, parts)
		}
		return
	}
	if record := obj(value); record != nil {
		for _, key := range []string{"text", "content"} {
			if text, ok := record[key].(string); ok {
				*parts = append(*parts, text)
			}
		}
		keys, _ := objectKeys(value)
		for _, key := range keys {
			child, _ := objectGet(value, key)
			collectLayoutText(child, parts)
		}
	}
}

// 📌 test 本体

// 💡 ケース1件の定義
type testCaseDef struct {
	name string
	run  func(env *testFakeEnv) ([]interface{}, error)
}

// 💡 ops.py run_tests と同じ並びでケースを列挙する
func enumerateTestCases(program *pyNode) []testCaseDef {
	cases := []testCaseDef{
		{"ready", func(env *testFakeEnv) ([]interface{}, error) {
			return nil, env.runReady()
		}},
		{"message", func(env *testFakeEnv) ([]interface{}, error) {
			return nil, env.runMessage()
		}},
	}
	slash := pyProgramCommands(program, false).(*pyList)
	for _, commandValue := range slash.items {
		command, _ := commandValue.(*pyNode)
		cases = append(cases, testCaseDef{
			"command:" + nodeQualifiedName(command),
			func(env *testFakeEnv) ([]interface{}, error) {
				return nil, env.runSlash(command)
			}})
		for _, optionValue := range nodeList(command, "options") {
			option, _ := optionValue.(*pyNode)
			if nodeField(option, "autocomplete") == nil {
				continue
			}
			cases = append(cases, testCaseDef{
				"autocomplete:" + nodeQualifiedName(command) +
					":" + nodeStr(option, "name"),
				func(env *testFakeEnv) ([]interface{}, error) {
					return env.runAutocomplete(command, option)
				}})
		}
	}
	for _, commandValue := range nodeList(program,
		"context_menus") {
		command, _ := commandValue.(*pyNode)
		cases = append(cases, testCaseDef{
			nodeStr(command, "kind") + ":" +
				nodeStr(command, "name"),
			func(env *testFakeEnv) ([]interface{}, error) {
				return nil, env.runContextMenu(command)
			}})
	}
	for _, commandValue := range nodeList(program,
		"prefix_commands") {
		command, _ := commandValue.(*pyNode)
		cases = append(cases, testCaseDef{
			"prefix:" + nodeStr(command, "name"),
			func(env *testFakeEnv) ([]interface{}, error) {
				return nil, env.runPrefix(command)
			}})
	}
	for _, declValue := range nodeList(program, "schedules") {
		decl, _ := declValue.(*pyNode)
		cases = append(cases, testCaseDef{
			"schedule:" + nodeStr(decl, "name"),
			func(env *testFakeEnv) ([]interface{}, error) {
				return nil, env.runSchedule(decl)
			}})
	}
	for _, declValue := range nodeList(program, "reminders") {
		decl, _ := declValue.(*pyNode)
		cases = append(cases, testCaseDef{
			"reminder:" + nodeStr(decl, "name"),
			func(env *testFakeEnv) ([]interface{}, error) {
				return nil, env.runReminder(decl)
			}})
	}
	return cases
}

// 💡 ケースを実行し、panic も1件の失敗として受ける
func runTestCase(env *testFakeEnv,
	def testCaseDef) (choices []interface{}, err error) {
	defer func() {
		if recovered := recover(); recovered != nil {
			choices = nil
			switch typed := recovered.(type) {
			case *pySabaError:
				err = typed
			case *pyExc:
				err = fmt.Errorf("%s: %s", typed.typeName,
					typed.Error())
			case error:
				err = typed
			default:
				err = fmt.Errorf("%v", recovered)
			}
		}
	}()
	env.vm.steps = 0
	return def.run(env)
}

// 💡 1ファイル分のテストを流す
func runTestsForFile(label string) []testCaseResult {
	var results []testCaseResult
	expectations, expectErr := loadTestExpectations(label)
	var program *pyNode
	var loadErr error
	if expectErr == nil {
		program, loadErr = loadProgram(label)
		if loadErr == nil {
			_, loadErr = checkProgramSilent(program)
		}
	} else {
		loadErr = expectErr
	}
	if loadErr != nil {
		return append(results, testCaseResult{
			label + ":check", false, loadErr.Error()})
	}
	results = append(results,
		testCaseResult{label + ":check", true, ""})
	cases := enumerateTestCases(program)
	// 💡 IRへ変換できないプログラムは全ケース失敗として知らせる
	text, compileErr := compileToIR(program)
	var env *testFakeEnv
	if compileErr == nil {
		var ir *IR
		ir, compileErr = parseIR([]byte(text))
		if compileErr == nil {
			// 🔐 store保存先の環境変数は読まず、メモリ内だけで流す
			savedStore, hadStore := os.LookupEnv(
				"SABA_IR_STORE_PATH")
			savedShared, hadShared := os.LookupEnv(
				"SABA_SHARED_STORE_PATH")
			os.Unsetenv("SABA_IR_STORE_PATH")
			os.Unsetenv("SABA_SHARED_STORE_PATH")
			var vm *VM
			vm, compileErr = newVM(ir)
			if hadStore {
				os.Setenv("SABA_IR_STORE_PATH", savedStore)
			}
			if hadShared {
				os.Setenv("SABA_SHARED_STORE_PATH", savedShared)
			}
			if compileErr == nil {
				vm.dryRun = true
				vm.testFake = true
				vm.rngState = 42
				vm.hostCounter = 0
				vm.messageCounter = 0
				vm.lastMessage = nil
				filename := pyStr(program.fields["filename"])
				env = newTestFakeEnv(vm, program, filename)
			}
		}
	}
	for _, def := range cases {
		name := label + ":" + def.name
		if compileErr != nil {
			results = append(results, testCaseResult{
				name, false, compileErr.Error()})
			continue
		}
		start := len(env.vm.actions)
		choices, err := runTestCase(env, def)
		if err != nil {
			results = append(results, testCaseResult{
				name, false, err.Error()})
			continue
		}
		resultText := testResultText(
			env.vm.actions[start:], choices)
		var missing []string
		for _, expected := range expectations[def.name] {
			if !strings.Contains(resultText, expected) {
				missing = append(missing, expected)
			}
		}
		if len(missing) > 0 {
			results = append(results, testCaseResult{
				name, false,
				"期待した文字列がありません: " +
					strings.Join(missing, "、")})
		} else {
			results = append(results,
				testCaseResult{name, true, ""})
		}
	}
	// 💡 対応するケースが無い期待値はタイプミスとして失敗にする
	known := map[string]bool{"check": true}
	for _, def := range cases {
		known[def.name] = true
	}
	var unknown []string
	for key := range expectations {
		if !known[key] {
			unknown = append(unknown, key)
		}
	}
	sort.Strings(unknown)
	for _, key := range unknown {
		results = append(results, testCaseResult{
			label + ":expect:" + key, false,
			"対応するテストケースがありません" +
				"（期待値のキー名を確認してください）"})
	}
	return results
}

// 💡 test サブコマンド（Python版と同じ表示・終了コード）
func cliTest(args []string) int {
	if len(args) > 1 {
		fmt.Fprintln(os.Stderr, "使い方: saba test [path]")
		return 2
	}
	path := "."
	if len(args) == 1 {
		path = args[0]
	}
	files, err := discoverSabaFiles(path)
	if err != nil {
		return cliError(err)
	}
	if len(files) == 0 {
		return cliError(&pySabaError{message: fmt.Sprintf(
			"%s の中に .saba ファイルがありません。", path)})
	}
	var results []testCaseResult
	for _, file := range files {
		results = append(results, runTestsForFile(file)...)
	}
	passed := 0
	for _, result := range results {
		if result.ok {
			passed++
			fmt.Printf("OK   %s\n", result.name)
		} else {
			fmt.Printf("失敗 %s: %s\n", result.name, result.detail)
		}
	}
	fmt.Printf("%d 件成功、%d 件失敗（全 %d 件）\n",
		passed, len(results)-passed, len(results))
	if passed == len(results) {
		return 0
	}
	return 1
}

// 📌 環境診断（saba doctor）

// 💡 診断項目1件（ops.py DoctorCheck と同じ）
type doctorCheck struct {
	name    string
	status  string // 💡 ok / warn / error
	message string
}

// 💡 特権intent（開発者ポータル側の有効化も必要）
var privilegedIntents = map[string]bool{
	"message_content": true, "guild_members": true,
	"guild_presences": true,
}

// 💡 数字だけかどうか（Python str.isdigit 相当）
func isDigitText(text string) bool {
	if text == "" {
		return false
	}
	for _, char := range text {
		if !unicode.IsDigit(char) {
			return false
		}
	}
	return true
}

// 💡 フォルダへ書けるかどうか
func dirWritable(path string) bool {
	info, err := os.Stat(path)
	if err != nil || !info.IsDir() {
		return false
	}
	return info.Mode().Perm()&0o222 != 0
}

// 💡 所有者以外にも読める権限かどうか（POSIXのみ）
func worldReadable(path string) bool {
	if runtime.GOOS == "windows" {
		return false
	}
	info, err := os.Stat(path)
	if err != nil || info.IsDir() {
		return false
	}
	return info.Mode().Perm()&0o077 != 0
}

// 💡 拡張子を差し替える（Path.with_suffix 相当）
func withSuffix(path, suffix string) string {
	return strings.TrimSuffix(path, filepath.Ext(path)) + suffix
}

// 💡 共有storeを使うものの表示名（store.py shared_store_items）
func sharedStoreItems(program *pyNode) []string {
	var items []string
	for _, declValue := range nodeList(program, "stores") {
		decl, _ := declValue.(*pyNode)
		for _, fieldValue := range nodeList(decl, "fields") {
			field, _ := fieldValue.(*pyNode)
			if nodeBool(decl, "shared") ||
				nodeBool(field, "shared") {
				items = append(items, nodeStr(decl, "scope")+
					"."+nodeStr(field, "name"))
			}
		}
	}
	for _, declValue := range nodeList(program, "histories") {
		decl, _ := declValue.(*pyNode)
		if nodeBool(decl, "shared") {
			items = append(items, "history "+nodeStr(decl, "name"))
		}
	}
	botDecl, _ := nodeField(program, "bot").(*pyNode)
	for _, name := range nodeStrList(botDecl, "env_override") {
		items = append(items, "env override "+name)
	}
	return items
}

// 💡 Bot専用storeの内部領域を使う組み込み
var privateStoreBuiltins = map[string]bool{
	"session_set": true, "session_get": true,
	"session_exists": true, "session_delete": true,
	"session_keys": true, "invite_join": true,
	"invite_leave": true, "invite_snapshot": true,
	"invite_stats": true, "invite_stats_for": true,
}

// 💡 ASTのどこかで指定の組み込み呼び出しを使っているか
func astUsesBuiltin(value interface{}, names map[string]bool,
	seen map[interface{}]bool) bool {
	switch typed := value.(type) {
	case *pyNode:
		if seen[typed] {
			return false
		}
		seen[typed] = true
		if typed.kind == "Call" {
			if fn, ok := typed.fields["func"].(*pyNode); ok &&
				fn.kind == "Var" &&
				names[nodeStr(fn, "name")] {
				return true
			}
		}
		for _, field := range typed.fields {
			if astUsesBuiltin(field, names, seen) {
				return true
			}
		}
	case *pyList:
		for _, item := range typed.items {
			if astUsesBuiltin(item, names, seen) {
				return true
			}
		}
	case *pyTuple:
		for _, item := range typed.items {
			if astUsesBuiltin(item, names, seen) {
				return true
			}
		}
	case *pyDict:
		for _, key := range typed.keys {
			item, _ := typed.get(key)
			if astUsesBuiltin(item, names, seen) {
				return true
			}
		}
	case *pySet:
		for _, item := range typed.items {
			if astUsesBuiltin(item, names, seen) {
				return true
			}
		}
	}
	return false
}

// 💡 Bot専用の保存先が要るかどうか（store.py needs_private_store）
func needsPrivateStore(program *pyNode) bool {
	if len(nodeList(program, "reminders")) > 0 {
		return true
	}
	for _, declValue := range nodeList(program, "histories") {
		decl, _ := declValue.(*pyNode)
		if !nodeBool(decl, "shared") {
			return true
		}
	}
	for _, declValue := range nodeList(program, "stores") {
		decl, _ := declValue.(*pyNode)
		for _, fieldValue := range nodeList(decl, "fields") {
			field, _ := fieldValue.(*pyNode)
			if !nodeBool(decl, "shared") &&
				!nodeBool(field, "shared") {
				return true
			}
		}
	}
	return astUsesBuiltin(program, privateStoreBuiltins,
		map[interface{}]bool{})
}

// 💡 プログラム中の管理・音声操作の種類を集める
// 💡 （ops.py _program_action_kinds と同じ範囲）
func programActionKinds(program *pyNode) map[string]bool {
	var bodies []interface{}
	for _, handler := range nodeList(program, "handlers") {
		if node, ok := handler.(*pyNode); ok {
			bodies = append(bodies, node.fields["body"])
		}
	}
	commands := pyProgramCommands(program, true).(*pyList)
	for _, command := range commands.items {
		if node, ok := command.(*pyNode); ok {
			bodies = append(bodies, node.fields["body"])
		}
	}
	for _, field := range []string{"schedules", "functions",
		"reminders"} {
		for _, decl := range nodeList(program, field) {
			if node, ok := decl.(*pyNode); ok {
				bodies = append(bodies, node.fields["body"])
			}
		}
	}
	kinds := map[string]bool{}
	seen := map[interface{}]bool{}
	var walk func(value interface{})
	walk = func(value interface{}) {
		switch typed := value.(type) {
		case *pyNode:
			if seen[typed] {
				return
			}
			seen[typed] = true
			if kind, ok := typed.fields["kind"].(string); ok {
				kinds[kind] = true
			}
			if fn, ok := typed.fields["func"].(*pyNode); ok {
				if name := nodeStr(fn, "name"); name != "" {
					kinds[name] = true
				}
			}
			for _, field := range typed.fields {
				walk(field)
			}
		case *pyList:
			for _, item := range typed.items {
				walk(item)
			}
		case *pyTuple:
			for _, item := range typed.items {
				walk(item)
			}
		case *pyDict:
			for _, key := range typed.keys {
				item, _ := typed.get(key)
				walk(item)
			}
		case *pySet:
			for _, item := range typed.items {
				walk(item)
			}
		}
	}
	for _, body := range bodies {
		walk(body)
	}
	return kinds
}

// 💡 タイムゾーン名が読み込めるかどうか
func timezoneKnown(name string) bool {
	for _, known := range pyTimezoneNames {
		if known == name {
			return true
		}
	}
	return false
}

// 💡 接続せずに、実接続で詰まりやすい点を確認する
// 🔐 トークンの値は表示しない
func runDoctor(path string,
	environ map[string]string) []doctorCheck {
	var checks []doctorCheck
	add := func(name, status, message string) {
		checks = append(checks, doctorCheck{name, status, message})
	}
	// 💡 Python / discord.py の項目は単体バイナリ項目へ置き換える
	add("単体バイナリ", "ok", "saba "+sabaVersion+
		"（Python・discord.pyは不要です）")

	var program *pyNode
	info, statErr := os.Stat(expandHome(path))
	if statErr != nil || info.IsDir() {
		add("Botファイル", "error", path+
			" がありません。saba new で作るか、"+
			"パスを指定してください")
	} else {
		loaded, loadErr := loadProgram(path)
		if loadErr != nil {
			add("Botファイル", "error", loadErr.Error())
		} else {
			program = loaded
			warnings, checkErr := checkProgramSilent(program)
			if checkErr != nil {
				add("Botファイル", "error", checkErr.Error())
			} else {
				commands := pyProgramCommands(program,
					true).(*pyList)
				add("Botファイル", "ok", fmt.Sprintf(
					"%s は検査を通りました（コマンド %d 件、"+
						"ハンドラ %d 件）", path,
					len(commands.items),
					len(nodeList(program, "handlers"))))
				for _, warning := range warnings {
					add("検査の警告", "warn", warning)
				}
			}
		}
	}

	if environ["DISCORD_TOKEN"] != "" {
		add("DISCORD_TOKEN", "ok",
			"設定されています（値は表示しません）")
	} else {
		add("DISCORD_TOKEN", "warn",
			"未設定です。実接続のときだけ環境変数で渡してください。"+
				"コードやGitへ書かないでください")
	}

	errorChannel := environ["SABA_ERROR_CHANNEL_ID"]
	switch {
	case errorChannel == "":
		add("エラー通知", "warn",
			"SABA_ERROR_CHANNEL_ID が未設定です。設定すると、"+
				"実行時エラーをそのチャンネルへ通知します")
	case isDigitText(errorChannel):
		add("エラー通知", "ok", "通知先チャンネルが設定されています")
	default:
		add("エラー通知", "error",
			"SABA_ERROR_CHANNEL_ID は数字だけのチャンネルIDに"+
				"してください")
	}

	botDecl, _ := nodeField(program, "bot").(*pyNode)
	if program != nil && botDecl != nil {
		var privileged []string
		for _, name := range nodeStrList(botDecl, "intents") {
			if privilegedIntents[name] {
				privileged = append(privileged, name)
			}
		}
		if len(privileged) > 0 {
			add("特権intent", "warn",
				strings.Join(privileged, "、")+
					" を使います。Discord開発者ポータル側でも"+
					"有効化してください。無効だと接続時に弾かれます")
		}
		commands := pyProgramCommands(program, true).(*pyList)
		userInstall := false
		for _, commandValue := range commands.items {
			command, _ := commandValue.(*pyNode)
			for _, install := range nodeStrList(command,
				"installs") {
				if install == "user" {
					userInstall = true
				}
			}
		}
		if userInstall {
			add("ユーザーインストール", "warn",
				"installs に user を含むコマンドがあります。"+
					"Discord開発者ポータルで User Install を有効化し、"+
					"インストールリンクの設定を確認してください")
		}
		switch nodeStr(botDecl, "sync_mode") {
		case "manual":
			add("コマンド同期", "warn",
				"command_sync manual のため起動時に同期しません。"+
					"変更後は saba sync で同期してください")
		case "guilds":
			add("コマンド同期", "ok",
				"指定サーバーへ同期します（全体への反映は"+
					"しません）")
		}
		for _, declValue := range nodeList(program, "schedules") {
			decl, _ := declValue.(*pyNode)
			if nodeStr(decl, "kind") == "daily" &&
				!timezoneKnown(nodeStr(decl, "timezone_name")) {
				add("タイムゾーン", "error", fmt.Sprintf(
					"schedule %s の %s を読み込めません",
					nodeStr(decl, "name"),
					nodeStr(decl, "timezone_name")))
			}
		}
		if sourceFiles := nodeList(program,
			"source_files"); len(sourceFiles) > 1 {
			add("import", "ok", fmt.Sprintf(
				"%d ファイルを読み込みました（入口フォルダ配下だけ）",
				len(sourceFiles)))
		}
		if extensions := nodeStrList(program,
			"extensions"); len(extensions) > 0 {
			add("extension", "ok", strings.Join(extensions, "、"))
		}
		if shardMode := nodeStr(botDecl, "shard_mode"); shardMode != "" {
			message := shardMode
			if count := nodeField(botDecl,
				"shard_count"); count != nil {
				message += " count=" + pyStr(count)
			}
			if ids := nodeList(botDecl, "shard_ids"); len(ids) > 0 {
				message += " ids=" +
					pyStr(nodeField(botDecl, "shard_ids"))
			}
			add("シャーディング", "ok", message+
				"。分割配置では各プロセスへ ids の部分集合を"+
				"割り当て、store は共有DBにしてください")
		}
		if shardEnv := strings.TrimSpace(
			environ["SABA_SHARD_COUNT"]); shardEnv != "" &&
			!isDigitText(shardEnv) {
			add("SABA_SHARD_COUNT", "error", "整数にしてください")
		}
		if logLevel := strings.TrimSpace(
			environ["SABA_LOG_LEVEL"]); logLevel != "" &&
			pyNormalizeLevel(logLevel) == nil {
			add("SABA_LOG_LEVEL", "error",
				"debug、info、warn、error のどれかにしてください")
		}
		if logFormat := strings.TrimSpace(
			environ["SABA_LOG_FORMAT"]); logFormat != "" &&
			strings.ToLower(logFormat) != "text" &&
			strings.ToLower(logFormat) != "json" {
			add("SABA_LOG_FORMAT", "error",
				"text か json にしてください")
		}
		allowHosts := nodeStrList(botDecl, "http_allow_hosts")
		allowLocal := nodeStrList(botDecl, "http_allow_local")
		if len(allowHosts) > 0 || len(allowLocal) > 0 {
			localText := ""
			if len(allowLocal) > 0 {
				localText = "、ローカル許可: " +
					strings.Join(allowLocal, "、")
			}
			hostsText := strings.Join(allowHosts, "、")
			if hostsText == "" {
				hostsText = "（公開ホストなし）"
			}
			schemeText := "httpsのみ（allow_local宛てはhttp可）"
			if nodeBool(botDecl, "http_allow_http") {
				schemeText = "http可"
			}
			add("外部HTTP", "ok", fmt.Sprintf(
				"許可先: %s%s（timeout %s秒、応答上限 %sバイト、%s）",
				hostsText, localText,
				pyStr(nodeField(botDecl, "http_timeout")),
				pyStr(nodeField(botDecl, "http_max_bytes")),
				schemeText))
		}
		// 🔐 環境変数とBotオーナーは名前と設定有無だけ出す
		envOverride := map[string]bool{}
		for _, name := range nodeStrList(botDecl, "env_override") {
			envOverride[name] = true
		}
		for _, envName := range nodeStrList(botDecl, "env_allow") {
			overrideNote := ""
			if envOverride[envName] {
				overrideNote = "。共有store側の上書きが有効です"
			}
			if environ[envName] != "" {
				add("env "+envName, "ok",
					"設定されています（値は表示しません）"+
						overrideNote)
			} else {
				add("env "+envName, "warn",
					"未設定です。env() は未設定時の値を返します"+
						overrideNote)
			}
		}
		if nodeBool(botDecl, "guild_leave") {
			add("guild_leave", "warn",
				"guild_leave enabled です。leave_guild の明示文で"+
					"Bot自身がサーバーから退出できます")
		}
		if nodeStr(botDecl, "owner_env") != "" ||
			len(nodeList(botDecl, "owner_ids")) > 0 {
			environDict := newPyDict()
			for key, value := range environ {
				environDict.set(key, value)
			}
			ownerCount := int64(0)
			if resolved, err := compilerCall(
				func() interface{} {
					return fn_env_config_resolve_owner_ids(
						nil, []interface{}{program, environDict}, nil)
				}); err == nil {
				ownerCount = pyLen(resolved)
			}
			if ownerCount > 0 {
				add("Botオーナー", "ok", fmt.Sprintf(
					"%d 件のユーザーIDが有効です（値は表示しません）",
					ownerCount))
			} else {
				add("Botオーナー", "warn",
					"有効なユーザーIDがありません。"+
						"owner_env の環境変数を確認してください"+
						"（未設定の間は誰もオーナーになれません）")
			}
		}
		if reminders := nodeList(program,
			"reminders"); len(reminders) > 0 {
			add("リマインダー", "ok", fmt.Sprintf(
				"%d 件。再起動時に期限切れだった分は %s として扱います",
				len(reminders),
				nodeStr(botDecl, "reminder_restart")))
		}
		if needsPrivateStore(program) {
			storePath := environ["SABA_STORE_PATH"]
			if storePath == "" {
				storePath = withSuffix(path, ".store.db")
			}
			if dirWritable(filepath.Dir(storePath)) {
				add("store保存先", "ok", storePath+" へ書けます")
			} else {
				add("store保存先", "error", storePath+
					" の置き場所へ書けません。"+
					"フォルダと権限を確認してください")
			}
			if worldReadable(storePath) {
				add("store権限", "warn", storePath+
					" が所有者以外にも読める権限です。"+
					"chmod 600 を勧めます")
			}
		}
		sharedFields := sharedStoreItems(program)
		if len(sharedFields) > 0 {
			sharedPath := strings.TrimSpace(
				environ["SABA_SHARED_STORE_PATH"])
			if sharedPath == "" {
				add("共有store", "error",
					"共有対象（"+strings.Join(sharedFields, "、")+
						"）がありますが SABA_SHARED_STORE_PATH が"+
						"未設定です。実接続では --shared-store か"+
						"環境変数で、共有するBot全員に同じSQLite"+
						"ファイルを指定してください")
			} else {
				if dirWritable(filepath.Dir(sharedPath)) {
					add("共有store", "ok", fmt.Sprintf(
						"%s へ書けます（共有対象: %s）",
						sharedPath,
						strings.Join(sharedFields, "、")))
				} else {
					add("共有store", "error", sharedPath+
						" の置き場所へ書けません。"+
						"フォルダと権限を確認してください")
				}
				if worldReadable(sharedPath) {
					add("共有store権限", "warn", sharedPath+
						" が所有者以外にも読める権限です。"+
						"chmod 600 を勧めます")
				}
			}
		}
	}

	if program != nil {
		kinds := programActionKinds(program)
		voiceKinds := []string{
			"join_voice", "leave_voice", "play", "speak",
			"pause_playback", "resume_playback", "stop_playback"}
		usesVoice := false
		for _, kind := range voiceKinds {
			if kinds[kind] {
				usesVoice = true
			}
		}
		if usesVoice {
			if _, err := lookPathFFmpeg(); err == nil {
				add("ffmpeg", "ok",
					"入っています（音声再生に必要です）")
			} else {
				add("ffmpeg", "warn",
					"見つかりません。play / speak の実接続には "+
						"ffmpeg が必要です")
			}
			// 💡 PyNaCl / davey の項目は音声サイドカー項目へ置き換える
			if environ["SABA_VOICE_SIDECAR_TOKEN"] != "" {
				add("音声サイドカー", "ok",
					"設定されています（値は表示しません）。"+
						"単体バイナリではVC接続を音声サイドカーへ"+
						"委譲します（PyNaCl・daveyは不要です）")
			} else {
				add("音声サイドカー", "warn",
					"SABA_VOICE_SIDECAR_TOKEN が未設定です。"+
						"単体バイナリではVC接続を音声サイドカーへ"+
						"委譲するため、実接続には saba voice-sidecar "+
						"の起動とトークンの設定が必要です"+
						"（PyNaCl・daveyは不要です）")
			}
		}
		if botDecl != nil && nodeBool(botDecl, "voice_recording") {
			add("音声録音", "warn",
				"voice_recording enabled です。録音は参加者への"+
					"告知（consent_notice）なしでは開始できません。"+
					"実接続の受信には対応クライアントが必要です")
			// 💡 discord-ext-voice-recv の項目もサイドカーへ読み替える
			if environ["SABA_VOICE_SIDECAR_TOKEN"] != "" {
				add("音声受信", "ok",
					"音声サイドカーが設定されています"+
						"（値は表示しません）。単体バイナリでは"+
						"音声受信を音声サイドカーへ委譲します"+
						"（discord-ext-voice-recvは不要です）")
			} else {
				add("音声受信", "warn",
					"SABA_VOICE_SIDECAR_TOKEN が未設定です。"+
						"単体バイナリでは音声受信を音声サイドカーへ"+
						"委譲するため、実接続には saba voice-sidecar "+
						"の起動とトークンの設定が必要です"+
						"（discord-ext-voice-recvは不要です）")
			}
		}
		if kinds["transcribe_file"] || kinds["start_recording"] {
			sttFormat := strings.TrimSpace(
				environ["SABA_STT_FORMAT"])
			sttTimeout := strings.TrimSpace(
				environ["SABA_STT_TIMEOUT"])
			timeoutOK := true
			if sttTimeout != "" {
				value, err := strconv.ParseFloat(sttTimeout, 64)
				timeoutOK = err == nil && value >= 1 && value <= 600
			}
			switch {
			case sttFormat != "" &&
				strings.ToLower(sttFormat) != "openai" &&
				strings.ToLower(sttFormat) != "whisper":
				add("文字起こしエンジン", "error",
					"SABA_STT_FORMAT は openai か whisper に"+
						"してください")
			case !timeoutOK:
				add("文字起こしエンジン", "error",
					"SABA_STT_TIMEOUT は1〜600秒の数値に"+
						"してください")
			case environ["SABA_STT_COMMAND"] != "" ||
				environ["SABA_STT_URL"] != "":
				add("文字起こしエンジン", "ok",
					"設定されています（値は表示しません）")
			default:
				add("文字起こしエンジン", "warn",
					"文字起こしを使いますが未設定です。"+
						"Whisper互換エンジンなら SABA_STT_URL、"+
						"外部コマンドなら SABA_STT_COMMAND を"+
						"設定してください")
			}
		}
		if kinds["process_image"] || kinds["overlay_image"] ||
			kinds["make_image"] || kinds["frame_image"] {
			// 💡 Pillow の項目は単体バイナリの対応状況へ読み替える
			add("画像処理", "warn",
				"画像生成・加工の組み込みは単体バイナリでは"+
					"未対応です（Pillowの導入では使えません。"+
					"Python版ではそのまま実行できます）")
		}
		if kinds["speak"] {
			if environ["SABA_TTS_COMMAND"] != "" ||
				environ["SABA_TTS_URL"] != "" {
				add("読み上げエンジン", "ok",
					"設定されています（値は表示しません）")
			} else {
				add("読み上げエンジン", "warn",
					"speak を使いますが未設定です。"+
						"VOICEVOX互換エンジンなら SABA_TTS_URL"+
						"（例: http://127.0.0.1:50021）、外部コマンドなら"+
						"SABA_TTS_COMMAND を設定してください")
			}
		}
	}

	envFile := filepath.Join(filepath.Dir(path), ".env")
	if info, err := os.Stat(envFile); err == nil && !info.IsDir() {
		message := ".env があります。Gitへ入れないでください" +
			"（.gitignore へ入れてください）"
		if worldReadable(envFile) {
			message += "。所有者以外にも読める権限なので " +
				"chmod 600 を勧めます"
		}
		add(".env", "warn", message)
	}
	return checks
}

// 💡 ffmpeg の場所を探す（shutil.which 相当）
func lookPathFFmpeg() (string, error) {
	for _, dir := range filepath.SplitList(os.Getenv("PATH")) {
		if dir == "" {
			dir = "."
		}
		for _, name := range []string{"ffmpeg", "ffmpeg.exe"} {
			candidate := filepath.Join(dir, name)
			if info, err := os.Stat(candidate); err == nil &&
				!info.IsDir() &&
				(runtime.GOOS == "windows" ||
					info.Mode().Perm()&0o111 != 0) {
				return candidate, nil
			}
		}
	}
	return "", fmt.Errorf("ffmpeg が見つかりません")
}

// 💡 doctor サブコマンド（Python版と同じ表示・終了コード）
func cliDoctor(args []string) int {
	if len(args) > 1 {
		fmt.Fprintln(os.Stderr, "使い方: saba doctor [file.saba]")
		return 2
	}
	path := "bot.saba"
	if len(args) == 1 {
		path = args[0]
	}
	environ := map[string]string{}
	for _, entry := range os.Environ() {
		if index := strings.Index(entry, "="); index >= 0 {
			environ[entry[:index]] = entry[index+1:]
		}
	}
	checks := runDoctor(path, environ)
	marks := map[string]string{
		"ok": "OK  ", "warn": "警告", "error": "失敗"}
	errors := 0
	warnings := 0
	for _, check := range checks {
		fmt.Printf("[%s] %s: %s\n", marks[check.status],
			check.name, check.message)
		if check.status == "error" {
			errors++
		}
		if check.status == "warn" {
			warnings++
		}
	}
	fmt.Printf("エラー %d 件、警告 %d 件\n", errors, warnings)
	if errors > 0 {
		return 1
	}
	return 0
}
