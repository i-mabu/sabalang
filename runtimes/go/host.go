// 📌 IR v5ホスト境界（env・http・Discord参照・session等）
package main

import (
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
)

// 💡 実接続側が実装するホスト境界（dry-runでは未設定）
type hostBoundary interface {
	flushActions() error
	executeMessage(action *ordered) (interface{}, error)
	hostCall(name string, args []interface{},
		context map[string]interface{}) (interface{}, bool, error)
	actionCall(name string, args []interface{},
		options map[string]interface{}, payload *ordered,
		context map[string]interface{}) error
	httpCall(method, url string, options map[string]interface{}) (interface{}, error)
}

// 💡 shared項目と通常項目を分けて持つstoreバケット
type storeBucket struct {
	*ordered
	targets map[string]map[string]interface{}
}

// 💡 storeバケットのJSON化は通常レコードと同じ
func (b *storeBucket) MarshalJSON() ([]byte, error) {
	return b.ordered.MarshalJSON()
}

// 💡 Python版HOST_BUILTINSと同じ名前一覧
var hostBuiltinNames = []string{
	"env", "env_list", "env_set", "env_clear", "env_list_add",
	"env_list_remove", "env_list_reset",
	"http_get", "http_post", "http_put", "http_patch",
	"http_delete", "http_head", "http_request",
	"find_channel", "find_role", "find_member", "fetch_member",
	"search_members", "list_members", "role_members",
	"list_roles", "search_roles", "list_channels",
	"search_channels", "list_categories", "fetch_message",
	"fetch_messages", "search_messages", "purge_messages",
	"create_channel", "create_role", "create_dm", "open_dm",
	"create_invite", "list_invites", "create_webhook",
	"list_webhooks", "create_thread", "create_forum_post",
	"list_threads", "find_thread", "create_forum_tag",
	"list_forum_tags", "start_stage", "stage_instance",
	"create_scheduled_event", "list_scheduled_events",
	"find_scheduled_event", "fetch_audit_logs",
	"create_automod_rule", "list_automod_rules",
	"create_emoji", "list_emojis", "find_emoji",
	"create_sticker", "list_stickers", "find_sticker",
	"create_soundboard_sound", "list_soundboard_sounds",
	"find_soundboard_sound", "local_file", "spoiler_file",
	"download_attachment", "first_attachment",
	"reaction_users", "list_reaction_users", "guild_emoji",
	"emoji_mention", "has_permission", "has_any_permission",
	"has_all_permissions", "member_permissions",
	"bot_permissions", "has_role", "has_any_role",
	"has_all_roles", "is_owner", "is_administrator",
	"is_bot_owner", "bot_owner_ids", "list_channel_overwrites",
	"channel_overwrite", "session_set", "session_get",
	"session_exists", "session_delete", "session_keys",
	"invite_join", "invite_leave", "invite_snapshot",
	"invite_stats", "invite_stats_for", "store_entries",
	"store_sum", "store_count", "top_members",
	"tts_speakers", "transcribe_file", "delete_recording",
	"make_image", "process_image", "overlay_image", "frame_image", "make_quote_image",
	"image_info", "run_external",
}

// 💡 ホスト組み込みかどうかを判定する
func isHostBuiltin(name string) bool {
	for _, known := range hostBuiltinNames {
		if known == name {
			return true
		}
	}
	return false
}

// 💡 秘密らしいキー名を落として複製する（Python版_host_summary）
func hostSummary(v interface{}) interface{} {
	if items, ok := listItems(v); ok {
		out := make([]interface{}, len(items))
		for i, item := range items {
			out[i] = hostSummary(item)
		}
		return out
	}
	if keys, ok := objectKeys(v); ok && obj(v) != nil {
		out := newOrdered()
		for _, key := range keys {
			switch key {
			case "token", "authorization", "bearer", "secret":
				continue
			}
			value, _ := objectGet(v, key)
			out.set(key, hostSummary(value))
		}
		return out
	}
	return v
}

// 💡 dry-run文脈（Python版run_dry_runと同等・キー順もそろえる）
func dryRunContext() map[string]interface{} {
	channel := newOrdered(
		"id", "dry-run-channel", "name", "テスト", "type", "text",
		"parent_id", nil, "mention", "#テスト",
		"position", float64(0), "topic", "",
		"overwrites", []interface{}{})
	role := newOrdered(
		"id", "dry-run-role", "name", "テスト",
		"mention", "@テスト", "position", float64(0),
		"color", "#000000")
	// 💡 音声の決定的文脈。実行者はVC参加済み、Botは未参加から始める
	voiceChannel := newOrdered(
		"id", "dry-run-voice-channel", "name", "テスト",
		"type", "voice", "voice", true, "parent_id", nil,
		"mention", "#テスト", "position", float64(1),
		"topic", "", "overwrites", []interface{}{},
		"members", []interface{}{newOrdered(
			"id", "dry-run-member", "name", "テスト",
			"display_name", "テスト", "mention", "@テスト",
			"bot", false, "roles", []interface{}{},
			"role_ids", []interface{}{},
			"permissions", []interface{}{})})
	member := newOrdered(
		"id", "dry-run-member", "name", "テスト",
		"display_name", "テスト", "mention", "@テスト",
		"bot", false, "roles", []interface{}{},
		"role_ids", []interface{}{},
		"permissions", []interface{}{},
		"voice_channel", voiceChannel, "content", "おはよう")
	guild := newOrdered(
		"id", "dry-run-guild", "name", "テスト",
		"channels", []interface{}{channel, voiceChannel},
		"roles", []interface{}{role},
		"members", []interface{}{member},
		"owner_id", "dry-run-member")
	message := newOrdered(
		"id", "dry-run-message", "content", "おはよう",
		"author", member, "channel", channel,
		"channel_id", "dry-run-channel",
		"guild_id", "dry-run-guild",
		"attachments", []interface{}{},
		"embeds", []interface{}{},
		"roles", []interface{}{}, "role_ids", []interface{}{},
		"permissions", []interface{}{},
		"display_name", "テスト", "name", "テスト",
		"mention", "@テスト", "embed_count", float64(0),
		"attachment_count", float64(0), "position", float64(0),
		"created_at", "2026-01-01")
	return map[string]interface{}{
		"bot": newOrdered("id", "dry-run-bot",
			"ping", float64(0), "uptime", float64(0),
			"permissions", []interface{}{}),
		"guild": guild, "member": member, "author": member,
		"user": member, "message": message,
		"messages":      &listValue{items: []interface{}{message}},
		"selected":      "テスト",
		"values":        &listValue{items: []interface{}{"テスト"}},
		"message_count": float64(1),
		"emoji": newOrdered("id", "dry-run-emoji",
			"name", "テスト"),
		"reaction": newOrdered("emoji", "テスト",
			"count", float64(1)),
		"before": message, "after": message,
		"channel": channel, "thread": channel,
		"invite": newOrdered("code", "dry-run",
			"uses", float64(0), "channel", channel,
			"inviter", member),
		"voice":         initialVoiceStatus(),
		"voice_channel": voiceChannel,
		"track": newOrdered(
			"title", "テスト", "kind", "speak"),
		"recording": recordingRecord(
			"recordings/recording-1.wav", voiceChannel,
			"dry-run-guild", "テスト"),
		"transcript": transcriptRecord(
			"（偽Discordの文字起こし）", "ja", 1, channel,
			"dry-run-guild", "テスト"),
		"target": newOrdered("id", "dry-run-target",
			"name", "テスト", "display_name", "テスト",
			"content", "引用元"),
	}
}

// 💡 メッセージ系アクションを記録し、戻り値レコードを作る
func (vm *VM) emitMessage(action *ordered) error {
	vm.messageCounter++
	channelID := action.vals["channel"]
	var embeds interface{} = []interface{}{}
	if v := action.vals["embeds"]; v != nil {
		embeds = v
	}
	var attachments interface{} = []interface{}{}
	if payload := obj(action.vals["payload"]); payload != nil {
		if v := payload["attachments"]; v != nil {
			attachments = v
		}
	}
	capSize := 5
	if vm.testFake {
		capSize = 11
	}
	record := newOrderedCap(capSize)
	record.set("id", "dry-run-message-"+strconv.Itoa(vm.messageCounter))
	record.set("content", action.vals["text"])
	record.set("channel_id", channelID)
	record.set("embeds", embeds)
	record.set("attachments", attachments)
	if vm.testFake {
		// 💡 偽Discordの履歴へ載せる形にそろえる（fake.py
		// 💡 _sent_message。ephemeralは履歴へ入れない）
		if channelID == nil {
			channelID = vm.fakeChannelID
			record.set("channel_id", channelID)
		}
		record.set("author", vm.fakeBot)
		record.set("deleted", false)
		record.set("reactions", []interface{}{})
		record.set("reaction_count", float64(0))
		record.set("layout", action.get("layout"))
		var poll interface{}
		if rawPoll := obj(action.get("poll")); rawPoll != nil {
			rawAnswers := listOf(rawPoll["answers"])
			answers := []interface{}{}
			if len(rawAnswers) > 0 {
				answers = make([]interface{}, 0, len(rawAnswers))
			}
			for i, av := range rawAnswers {
				answer := obj(av)
				answers = append(answers, newOrdered(
					"text", answer["text"],
					"emoji", answer["emoji"],
					"votes", float64(0),
					"id", float64(i+1)))
			}
			duration := asFloat(rawPoll["duration_hours"])
			if duration == 0 {
				duration = 24
			}
			poll = newOrdered(
				"question", rawPoll["question"],
				"answers", answers,
				"multiple", rawPoll["multiple"] == true,
				"duration_hours", duration,
				"expires_at", "", "finalized", false,
				"total_votes", float64(0),
				"answer_count", float64(len(answers)),
				"victor", "")
		}
		record.set("poll", poll)
		if toText(action.get("kind")) != "update" &&
			action.get("ephemeral") != true {
			vm.fakeHistory = append(vm.fakeHistory, record)
		}
	}
	if vm.host != nil {
		sent, err := vm.host.executeMessage(action)
		if err != nil {
			return err
		}
		if sent != nil {
			record = sent.(*ordered)
		}
		vm.lastMessage = record
		return nil
	}
	vm.actions = append(vm.actions, action)
	vm.lastMessage = record
	return nil
}

// 💡 action文を実行する（leave_guildは宣言必須）
func (vm *VM) runActionStatement(stmt map[string]interface{},
	scope map[string]interface{}) error {
	name := str(stmt, "name")
	if name == "leave_guild" && vm.ir.Bot["guild_leave"] != true {
		return fmt.Errorf(
			"leave_guild には bot 宣言の guild_leave enabled が必要です。")
	}
	var args []interface{}
	for _, av := range list(stmt, "args") {
		v, err := vm.expr(obj(av), scope)
		if err != nil {
			return err
		}
		args = append(args, v)
	}
	if args == nil {
		args = []interface{}{}
	}
	options := newOrdered()
	if raw := obj(stmt["options"]); raw != nil {
		keys, _ := objectKeys(stmt["options"])
		if keys == nil {
			for key := range raw {
				keys = append(keys, key)
			}
			sort.Strings(keys)
		}
		for _, key := range keys {
			v, err := vm.expr(obj(raw[key]), scope)
			if err != nil {
				return err
			}
			options.set(key, v)
		}
	}
	if isVoiceAction(name) {
		return vm.runVoiceAction(name, args, options.vals, scope)
	}
	var payload *ordered
	if stmt["payload"] != nil {
		var err error
		payload, err = vm.payload(stmt["payload"], scope)
		if err != nil {
			return err
		}
	}
	if vm.host != nil {
		if err := vm.host.flushActions(); err != nil {
			return err
		}
		context := obj(scope["__context__"])
		return vm.host.actionCall(name, args,
			options.vals, payload, context)
	}
	if vm.testFake {
		vm.applyFakeAction(name, args, options.vals)
	}
	vm.actions = append(vm.actions, newOrdered(
		"kind", "action", "name", name,
		"args", hostSummary(args),
		"options", hostSummary(options)))
	return nil
}

// 💡 絵文字引数を偽Discordのキー文字列にする
func fakeEmojiKey(value interface{}) string {
	if record := obj(value); record != nil {
		if mention := toText(record["mention"]); mention != "" {
			return mention
		}
		return toText(record["name"])
	}
	return toText(value)
}

// 💡 saba test の偽状態へ操作文を反映する（fake.py と同じ範囲）
func (vm *VM) applyFakeAction(name string, args []interface{},
	options map[string]interface{}) {
	target := func(index int) *ordered {
		if index < len(args) {
			if record, ok := args[index].(*ordered); ok {
				return record
			}
		}
		return nil
	}
	switch name {
	case "add_reaction", "remove_reaction", "clear_reaction":
		message := target(0)
		if message == nil || len(args) < 2 {
			return
		}
		emoji := fakeEmojiKey(args[1])
		users, _ := message.get("reaction_users").(map[string][]interface{})
		if users == nil {
			users = map[string][]interface{}{}
			message.set("reaction_users", users)
		}
		reactions := listOf(message.get("reactions"))
		if name == "add_reaction" {
			found := false
			for _, item := range reactions {
				if toText(item) == emoji {
					found = true
				}
			}
			if !found {
				reactions = append(reactions, emoji)
			}
			botID := ""
			if bot := obj(vm.fakeBot); bot != nil {
				botID = toText(bot["id"])
			}
			present := false
			for _, user := range users[emoji] {
				if record := obj(user); record != nil &&
					toText(record["id"]) == botID {
					present = true
				}
			}
			if !present {
				users[emoji] = append(users[emoji], vm.fakeBot)
			}
		} else {
			// 💡 remove / clear はBot分を取り除く
			var kept []interface{}
			botID := ""
			if bot := obj(vm.fakeBot); bot != nil {
				botID = toText(bot["id"])
			}
			for _, user := range users[emoji] {
				if record := obj(user); record == nil ||
					toText(record["id"]) != botID {
					kept = append(kept, user)
				}
			}
			users[emoji] = kept
			if len(kept) == 0 {
				var rest []interface{}
				for _, item := range reactions {
					if toText(item) != emoji {
						rest = append(rest, item)
					}
				}
				reactions = rest
			}
		}
		if reactions == nil {
			reactions = []interface{}{}
		}
		message.set("reactions", reactions)
		total := 0
		for _, list := range users {
			total += len(list)
		}
		message.set("reaction_count", float64(total))
	case "clear_reactions":
		if message := target(0); message != nil {
			message.set("reactions", []interface{}{})
			message.set("reaction_users",
				map[string][]interface{}{})
			message.set("reaction_count", float64(0))
		}
	case "end_poll":
		if message := target(0); message != nil {
			if poll, ok := message.get("poll").(*ordered); ok {
				poll.set("finalized", true)
			}
		}
	case "edit_channel_overwrite":
		channel := target(0)
		if channel == nil || len(args) < 2 {
			return
		}
		subject := obj(args[1])
		targetID, targetName := "", ""
		if subject != nil {
			targetID = toText(subject["id"])
			targetName = toText(subject["name"])
		}
		overwrites := listOf(channel.get("overwrites"))
		var entry *ordered
		for _, item := range overwrites {
			if record, ok := item.(*ordered); ok &&
				toText(record.get("target_id")) == targetID {
				entry = record
			}
		}
		if entry == nil {
			entry = newOrdered(
				"id", targetID, "target_id", targetID,
				"target_name", targetName,
				"allow", []interface{}{},
				"deny", []interface{}{})
			overwrites = append(overwrites, entry)
		}
		allow := map[string]bool{}
		deny := map[string]bool{}
		for _, item := range listOf(entry.get("allow")) {
			allow[toText(item)] = true
		}
		for _, item := range listOf(entry.get("deny")) {
			deny[toText(item)] = true
		}
		for _, item := range listOf(options["allow"]) {
			allow[toText(item)] = true
			delete(deny, toText(item))
		}
		for _, item := range listOf(options["deny"]) {
			deny[toText(item)] = true
			delete(allow, toText(item))
		}
		for _, item := range listOf(options["neutral"]) {
			delete(allow, toText(item))
			delete(deny, toText(item))
		}
		sorted := func(set map[string]bool) []interface{} {
			var names []string
			for item := range set {
				names = append(names, item)
			}
			sort.Strings(names)
			out := []interface{}{}
			for _, item := range names {
				out = append(out, item)
			}
			return out
		}
		entry.set("allow", sorted(allow))
		entry.set("deny", sorted(deny))
		channel.set("overwrites", overwrites)
	case "sync_channel_permissions":
		channel := target(0)
		if channel == nil {
			return
		}
		category, _ := channel.get("category").(*ordered)
		if category == nil {
			category, _ = channel.get("parent").(*ordered)
		}
		if category != nil {
			channel.set("overwrites",
				cloneValue(category.get("overwrites")))
		}
	case "edit_forum_tag", "edit_channel", "edit_role":
		record := target(0)
		if record == nil {
			return
		}
		for key, value := range options {
			if key != "reason" {
				record.set(key, value)
			}
		}
	case "set_thread_tags", "add_thread_tags",
		"remove_thread_tags":
		thread := target(0)
		if thread == nil || len(args) < 2 {
			return
		}
		var names []interface{}
		if name != "set_thread_tags" {
			names = listOf(thread.get("tag_names"))
		}
		for _, item := range listOf(args[1]) {
			tagName := toText(item)
			if record := obj(item); record != nil {
				tagName = toText(record["name"])
			}
			if name == "remove_thread_tags" {
				var kept []interface{}
				for _, existing := range names {
					if toText(existing) != tagName {
						kept = append(kept, existing)
					}
				}
				names = kept
				continue
			}
			found := false
			for _, existing := range names {
				if toText(existing) == tagName {
					found = true
				}
			}
			if !found {
				names = append(names, tagName)
			}
		}
		if names == nil {
			names = []interface{}{}
		}
		thread.set("tag_names", names)
		thread.set("applied_tags", names)
	}
}

// 💡 音声操作文。正規形へそろえ、実接続はサイドカーへ委譲し、
// 💡 dry-runはアクション記録だけにする
func (vm *VM) runVoiceAction(name string, args []interface{},
	options map[string]interface{},
	scope map[string]interface{}) error {
	context := obj(scope["__context__"])
	guildID := ""
	if guild := obj(scope["guild"]); guild != nil {
		guildID = toText(guild["id"])
	} else if context != nil {
		if guild := obj(context["guild"]); guild != nil {
			guildID = toText(guild["id"])
		}
	}
	var provided interface{}
	var noticeChannel interface{}
	if context != nil {
		provided = context["voice"]
		noticeChannel = context["channel"]
	}
	if scope["channel"] != nil {
		noticeChannel = scope["channel"]
	}
	status := vm.voiceStatusFor(guildID, provided)
	queue := vm.voiceQueues[guildID]
	// 🔐 dry-runでは実環境を読まない
	var environ map[string]string
	if !vm.dryRun && vm.host != nil {
		environ = map[string]string{
			"SABA_TTS_MAX_CHARS": os.Getenv(
				"SABA_TTS_MAX_CHARS")}
	}
	results, err := normalizeVoiceAction(
		name, guildID, args, options, vm.ir.Bot, environ,
		noticeChannel, len(queue))
	if err != nil {
		return err
	}
	for _, result := range results {
		if toText(result.record.get("kind")) == "send" {
			// 💡 録音告知は通常送信。メンションは無効化済み
			if vm.host != nil {
				if _, err := vm.host.executeMessage(
					result.record); err != nil {
					return err
				}
			} else {
				vm.actions = append(vm.actions, result.record)
			}
			continue
		}
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return err
			}
			data, err := delegateVoiceAction(
				result.record, nil, nil)
			if err != nil {
				return err
			}
			applyVoiceAction(status, &queue,
				result.record, result.channel)
			vm.updateVoiceStatus(guildID, data["status"])
			queue = vm.voiceQueues[guildID]
		} else {
			vm.actions = append(vm.actions, result.record)
			applyVoiceAction(status, &queue,
				result.record, result.channel)
		}
	}
	vm.voiceQueues[guildID] = queue
	return nil
}

// 💡 bot宣言の文字列リストを読む
func (vm *VM) botStringList(key string) []string {
	var out []string
	for _, v := range list(vm.ir.Bot, key) {
		out = append(out, toText(v))
	}
	return out
}

// 💡 env組み込みの引数名を検査する
func (vm *VM) envName(args []interface{}) (string, error) {
	if len(args) == 0 {
		return "", fmt.Errorf("env の1番目は環境変数名にしてください。")
	}
	name, ok := args[0].(string)
	if !ok || name == "" {
		return "", fmt.Errorf("env の1番目は環境変数名にしてください。")
	}
	if isSecretEnvName(name) {
		return "", fmt.Errorf(
			"環境変数 %s は秘密情報らしい名前のため読めません。", name)
	}
	for _, allowed := range vm.botStringList("env_allow") {
		if allowed == name {
			return name, nil
		}
	}
	return "", fmt.Errorf(
		"環境変数 %s は bot 宣言の env allow にありません。", name)
}

// 💡 env上書き状態の正規化（上限・重複除去）
func normalizeEnvState(raw interface{}) *ordered {
	m := obj(raw)
	state := newOrdered("has_set", false, "set", "",
		"add", []interface{}{}, "remove", []interface{}{})
	if m == nil {
		return state
	}
	if m["has_set"] == true {
		state.set("has_set", true)
		text := toText(m["set"])
		if len([]rune(text)) > 4000 {
			text = string([]rune(text)[:4000])
		}
		state.set("set", text)
	}
	clean := func(v interface{}) []interface{} {
		var out []interface{}
		seen := map[string]bool{}
		for _, item := range listOf(v) {
			text := toText(item)
			if text == "" || len([]rune(text)) > 200 || seen[text] {
				continue
			}
			seen[text] = true
			out = append(out, text)
			if len(out) >= 1000 {
				break
			}
		}
		if out == nil {
			out = []interface{}{}
		}
		return out
	}
	add := clean(m["add"])
	remove := clean(m["remove"])
	addSet := map[string]bool{}
	for _, v := range add {
		addSet[toText(v)] = true
	}
	var kept []interface{}
	for _, v := range remove {
		if !addSet[toText(v)] {
			kept = append(kept, v)
		}
	}
	if kept == nil {
		kept = []interface{}{}
	}
	state.set("add", add)
	state.set("remove", kept)
	return state
}

// 💡 env上書き状態を読む（無ければ空状態）
func (vm *VM) envState(name string) *ordered {
	overrides := obj(vm.sharedData["__env_override__"])
	if overrides == nil {
		return normalizeEnvState(nil)
	}
	return normalizeEnvState(overrides[name])
}

// 💡 env上書き状態を共有storeへ書く
func (vm *VM) setEnvState(name string, state *ordered) error {
	allowed := false
	for _, candidate := range vm.botStringList("env_override") {
		if candidate == name {
			allowed = true
		}
	}
	if !allowed {
		return fmt.Errorf(
			"環境変数 %s は上書きが許可されていません。", name)
	}
	if vm.host != nil && vm.sharedStorePath == "" {
		return fmt.Errorf(
			"環境変数の上書きには SABA_SHARED_STORE_PATH の指定が必要です。")
	}
	overrides := obj(vm.sharedData["__env_override__"])
	if overrides == nil {
		overrides = map[string]interface{}{}
		vm.sharedData["__env_override__"] = overrides
		vm.trackStoreKey(true, "__env_override__")
	}
	overrides[name] = normalizeEnvState(state)
	return nil
}

// 💡 envの実効値を読む（dry-runでは実環境を読まない）
func (vm *VM) envValue(name, fallback string) string {
	state := vm.envState(name)
	if state.get("has_set") == true {
		return toText(state.get("set"))
	}
	if vm.dryRun {
		return fallback
	}
	if value, exists := os.LookupEnv(name); exists {
		return value
	}
	return fallback
}

// 💡 カンマ・空白区切りのリストを重複なしで読む
func parseEnvList(text string) []string {
	var out []string
	seen := map[string]bool{}
	for _, part := range strings.FieldsFunc(text,
		func(r rune) bool {
			return r == ',' || r == ' ' || r == '\t' ||
				r == '\n' || r == '\r'
		}) {
		if part != "" && !seen[part] {
			seen[part] = true
			out = append(out, part)
		}
	}
	return out
}

// 💡 env_listの実効リスト（上書きの追加・除外を反映）
func (vm *VM) envListValue(name string) []interface{} {
	state := vm.envState(name)
	var base []string
	if state.get("has_set") == true {
		base = parseEnvList(toText(state.get("set")))
	} else if !vm.dryRun {
		base = parseEnvList(os.Getenv(name))
	}
	remove := map[string]bool{}
	for _, v := range listOf(state.get("remove")) {
		remove[toText(v)] = true
	}
	var out []interface{}
	seen := map[string]bool{}
	for _, item := range base {
		if !remove[item] && !seen[item] {
			seen[item] = true
			out = append(out, item)
		}
	}
	for _, v := range listOf(state.get("add")) {
		item := toText(v)
		if !seen[item] {
			seen[item] = true
			out = append(out, item)
		}
	}
	if out == nil {
		out = []interface{}{}
	}
	return out
}

// 💡 env系組み込みを実行する
func (vm *VM) envBuiltin(name string,
	args []interface{}) (interface{}, error) {
	envName, err := vm.envName(args)
	if err != nil {
		return nil, err
	}
	switch name {
	case "env":
		fallback := ""
		if len(args) > 1 {
			fallback = toText(args[1])
		}
		return vm.envValue(envName, fallback), nil
	case "env_list":
		return &listValue{items: vm.envListValue(envName)}, nil
	}
	state := vm.envState(envName)
	switch name {
	case "env_set":
		if len(args) < 2 {
			return nil, fmt.Errorf("env_set の2番目は値にしてください。")
		}
		state.set("has_set", true)
		state.set("set", toText(args[1]))
	case "env_clear", "env_list_reset":
		state = normalizeEnvState(nil)
	case "env_list_add", "env_list_remove":
		if len(args) < 2 {
			return nil, fmt.Errorf("%s の2番目は値にしてください。", name)
		}
		value := toText(args[1])
		addKey, removeKey := "add", "remove"
		if name == "env_list_remove" {
			addKey, removeKey = "remove", "add"
		}
		var kept []interface{}
		for _, v := range listOf(state.get(removeKey)) {
			if toText(v) != value {
				kept = append(kept, v)
			}
		}
		state.set(removeKey, kept)
		found := false
		for _, v := range listOf(state.get(addKey)) {
			if toText(v) == value {
				found = true
			}
		}
		if !found {
			state.set(addKey,
				append(listOf(state.get(addKey)), value))
		}
	}
	if err := vm.setEnvState(envName, state); err != nil {
		return nil, err
	}
	return nil, nil
}

// 💡 session入れ物を読む
func (vm *VM) sessions() map[string]interface{} {
	sessions := obj(vm.storeData["__sessions__"])
	if sessions == nil {
		sessions = map[string]interface{}{}
		vm.storeData["__sessions__"] = sessions
		vm.trackStoreKey(false, "__sessions__")
	}
	return sessions
}

// 💡 invite記録入れ物を読む
func (vm *VM) invites() map[string]interface{} {
	invites := obj(vm.storeData["__invites__"])
	if invites == nil {
		invites = map[string]interface{}{}
		vm.storeData["__invites__"] = invites
		vm.trackStoreKey(false, "__invites__")
	}
	return invites
}

// 💡 権限・ロールの保有判定（Python版と同等）
func (vm *VM) rolePermissionBuiltin(name string,
	args []interface{},
	context map[string]interface{}) (interface{}, error) {
	if len(args) == 0 || obj(args[0]) == nil {
		return false, nil
	}
	target := obj(args[0])
	if strings.Contains(name, "permission") {
		var held []string
		for _, v := range listOf(target["permissions"]) {
			held = append(held, toText(v))
		}
		check := func(want string) bool {
			for _, have := range held {
				if have == "administrator" || have == want {
					return true
				}
			}
			return false
		}
		if name == "has_permission" || name == "has_any_permission" {
			for _, want := range args[1:] {
				if check(toText(want)) {
					return true, nil
				}
			}
			return false, nil
		}
		for _, want := range args[1:] {
			if !check(toText(want)) {
				return false, nil
			}
		}
		return true, nil
	}
	held := map[string]bool{}
	for _, v := range listOf(target["roles"]) {
		if m := obj(v); m != nil {
			held[toText(m["id"])] = true
		} else {
			held[toText(v)] = true
		}
	}
	for _, v := range listOf(target["role_ids"]) {
		held[toText(v)] = true
	}
	check := func(want interface{}) bool {
		if m := obj(want); m != nil {
			return held[toText(m["id"])]
		}
		return held[toText(want)]
	}
	if name == "has_role" || name == "has_any_role" {
		for _, want := range args[1:] {
			if check(want) {
				return true, nil
			}
		}
		return false, nil
	}
	for _, want := range args[1:] {
		if !check(want) {
			return false, nil
		}
	}
	return true, nil
}

// 💡 Bot所有者ID一覧（宣言＋owner_env、dry-runでは実環境を読まない）
func (vm *VM) botOwnerIDs() []interface{} {
	var out []interface{}
	for _, v := range list(vm.ir.Bot, "owner_ids") {
		out = append(out, toText(v))
	}
	ownerEnv := str(vm.ir.Bot, "owner_env")
	if ownerEnv != "" && !isSecretEnvName(ownerEnv) && !vm.dryRun {
		for _, item := range parseEnvList(os.Getenv(ownerEnv)) {
			out = append(out, item)
		}
	}
	if out == nil {
		out = []interface{}{}
	}
	return out
}

// 💡 store列挙・集計。Python実接続と同じ意味論で、範囲・項目・
// 💡 shared振り分け・現在サーバー絞り込みを行う
func (vm *VM) storeAggregate(name string, args []interface{},
	context map[string]interface{}) (interface{}, error) {
	scopeName := ""
	fieldName := ""
	limit := 0
	if name == "top_members" {
		scopeName = "member"
		if len(args) > 0 {
			fieldName = toText(args[0])
		}
		rawLimit := 0.0
		isNumber := false
		if len(args) > 1 {
			rawLimit, isNumber = args[1].(float64)
		}
		if !isNumber || rawLimit != float64(int(rawLimit)) ||
			rawLimit < 1 || rawLimit > 100 {
			return nil, fmt.Errorf(
				"top_members の件数は1〜100にしてください。")
		}
		limit = int(rawLimit)
	} else {
		if len(args) > 0 {
			scopeName = toText(args[0])
		}
		if len(args) > 1 {
			fieldName = toText(args[1])
		}
	}
	if scopeName != "guild" && scopeName != "member" &&
		scopeName != "global" {
		return nil, fmt.Errorf(
			"store の範囲は guild、member、global の" +
				"どれかです。")
	}
	var decl map[string]interface{}
	for _, st := range vm.ir.Stores {
		if str(st, "scope") == scopeName {
			decl = st
			break
		}
	}
	if decl == nil {
		return nil, fmt.Errorf(
			"store %s の宣言が必要です。", scopeName)
	}
	var fieldDecl map[string]interface{}
	var fieldNames []string
	for _, fv := range list(decl, "fields") {
		field := obj(fv)
		fieldNames = append(fieldNames, str(field, "name"))
		if str(field, "name") == fieldName {
			fieldDecl = field
		}
	}
	if fieldDecl == nil {
		return nil, fmt.Errorf(
			"%s_store に項目 %s がありません。使えるのは %s です。",
			scopeName, fieldName, strings.Join(fieldNames, "、"))
	}
	data := vm.storeData
	if truthy(fieldDecl["shared"]) {
		data = vm.sharedData
	}
	guild := obj(context["guild"])
	guildID := ""
	if guild != nil {
		guildID = toText(guild["id"])
	}
	type row struct {
		id       string
		guildID  string
		memberID string
		value    interface{}
	}
	var rows []row
	for key, rawBucket := range data {
		bucket := obj(rawBucket)
		if bucket == nil {
			continue
		}
		value, exists := bucket[fieldName]
		if !exists {
			continue
		}
		switch scopeName {
		case "member":
			if !strings.HasPrefix(key, "member:") {
				continue
			}
			scopeID := strings.TrimPrefix(key, "member:")
			savedGuild, memberID, _ := strings.Cut(scopeID, ":")
			if guildID != "" && savedGuild != guildID {
				continue
			}
			rows = append(rows, row{scopeID, savedGuild,
				memberID, cloneValue(value)})
		case "guild":
			if !strings.HasPrefix(key, "guild:") {
				continue
			}
			scopeID := strings.TrimPrefix(key, "guild:")
			rows = append(rows, row{scopeID, scopeID, "",
				cloneValue(value)})
		default:
			if key != "global" {
				continue
			}
			rows = append(rows, row{"global", "", "",
				cloneValue(value)})
		}
	}
	if name == "store_count" {
		return float64(len(rows)), nil
	}
	if name == "store_sum" {
		total := 0.0
		for _, r := range rows {
			total += toNumber(r.value)
		}
		return total, nil
	}
	if name == "store_entries" {
		sort.Slice(rows, func(i, j int) bool {
			return rows[i].id < rows[j].id
		})
		items := []interface{}{}
		for _, r := range rows {
			record := newOrdered("id", r.id)
			if scopeName == "member" {
				record.set("guild_id", r.guildID)
				record.set("member_id", r.memberID)
			} else if scopeName == "guild" {
				record.set("guild_id", r.guildID)
			}
			record.set("value", wrapLists(r.value))
			items = append(items, record)
		}
		return &listValue{items: items}, nil
	}
	// 💡 top_members: 数値の大きい順、同点はメンバーID順
	if str(fieldDecl, "type") != "number" {
		return nil, fmt.Errorf(
			"top_members は数値の項目だけに使えます。")
	}
	if guildID == "" {
		return nil, fmt.Errorf(
			"top_members はサーバー内だけで使えます。")
	}
	sort.Slice(rows, func(i, j int) bool {
		left := toNumber(rows[i].value)
		right := toNumber(rows[j].value)
		if left != right {
			return left > right
		}
		return rows[i].memberID < rows[j].memberID
	})
	if len(rows) > limit {
		rows = rows[:limit]
	}
	items := []interface{}{}
	for index, r := range rows {
		var member map[string]interface{}
		if guild != nil {
			for _, mv := range list(guild, "members") {
				candidate := obj(mv)
				if candidate != nil &&
					toText(candidate["id"]) == r.memberID {
					member = candidate
					break
				}
			}
		}
		if member == nil {
			for _, key := range []string{"member", "author"} {
				candidate := obj(context[key])
				if candidate != nil &&
					toText(candidate["id"]) == r.memberID {
					member = candidate
					break
				}
			}
		}
		display := ""
		mention := ""
		var memberValue interface{}
		if member != nil {
			display = toText(member["display_name"])
			if display == "" {
				display = toText(member["name"])
			}
			mention = toText(member["mention"])
			memberValue = wrapLists(cloneValue(member))
		}
		if display == "" {
			display = r.memberID
		}
		if mention == "" {
			mention = "<@" + r.memberID + ">"
		}
		items = append(items, newOrdered(
			"rank", float64(index+1),
			"member_id", r.memberID,
			"name", display,
			"mention", mention,
			"value", wrapLists(r.value),
			"member", memberValue))
	}
	return &listValue{items: items}, nil
}

// 💡 添付ファイル名を取り出す（dry-run記述子用）
func attachmentLabel(arg interface{}) string {
	if m := obj(arg); m != nil {
		for _, key := range []string{"name", "filename", "url"} {
			if m[key] != nil && toText(m[key]) != "" {
				return toText(m[key])
			}
		}
		return ""
	}
	return toText(arg)
}

// 💡 dry-run添付記述子（Python版と同等）
func dryAttachment(name string, arg interface{}) *ordered {
	label := attachmentLabel(arg)
	filename := filepath.Base(
		strings.TrimRight(strings.ReplaceAll(label, "\\", "/"), "/"))
	if filename == "." || filename == "/" || filename == "" {
		filename = "file"
	}
	return newOrdered(
		"id", "dry-run-attachment", "name", filename,
		"filename", filename, "url", label,
		"size", float64(0), "spoiler", name == "spoiler_file")
}

// 📌 ホスト組み込みを実行する（Python版HOST_BUILTINSと同等）
func (vm *VM) hostBuiltin(name string, args []interface{},
	context map[string]interface{}) (interface{}, error) {
	if isVoiceBuiltin(name) {
		normalized, err := normalizeVoiceBuiltin(
			name, args, vm.ir.Bot)
		if err != nil {
			return nil, err
		}
		if vm.host != nil {
			// 💡 実接続はサイドカーへ委譲し、応答を戻り値にする
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			var guildID interface{}
			if name != "tts_speakers" {
				guildID = ""
				if guild := obj(context["guild"]); guild != nil {
					guildID = toText(guild["id"])
				}
			}
			data, err := delegateVoiceAction(newOrdered(
				"name", name, "guild_id", guildID,
				"channel_id", nil, "args", normalized,
				"options", newOrdered()), nil, nil)
			if err != nil {
				return nil, err
			}
			switch name {
			case "tts_speakers":
				return &listValue{
					items: listOf(wrapLists(data["speakers"]))}, nil
			case "delete_recording":
				return data["deleted"] == true, nil
			default:
				return wrapLists(data["transcript"]), nil
			}
		}
		vm.actions = append(vm.actions, newOrdered(
			"kind", "host_call", "name", name,
			"args", normalized))
		// 💡 dry-runの決定的な戻り値（偽Discordとそろえる）
		switch name {
		case "tts_speakers":
			return &listValue{items: []interface{}{}}, nil
		case "delete_recording":
			return true, nil
		default:
			guildID, guildName := "", ""
			if guild := obj(context["guild"]); guild != nil {
				guildID = toText(guild["id"])
				guildName = toText(guild["name"])
			}
			language := ""
			if opts := obj(normalized[1]); opts != nil {
				language = toText(opts["language"])
			}
			return transcriptRecord(
				"（偽Discordの文字起こし）", language, 0,
				context["channel"], guildID, guildName), nil
		}
	}
	// 💡 メディア生成・加工は実接続ではファイルへ書き、
	// 💡 dry-run / テストでは決定的な記述子を返す
	if isMediaBuiltin(name) {
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			value, handled, err := vm.host.hostCall(
				name, args, context)
			if err != nil || handled {
				return value, err
			}
			return nil, fmt.Errorf(
				"%s はこの実行系の実接続では未対応です。"+
					"Python版ではそのまま実行できます。", name)
		}
		return mediaDescriptor(name, args)
	}
	if name == "run_external" {
		return vm.runExternal(args)
	}
	if name == "emoji_mention" {
		if len(args) == 0 {
			return "", nil
		}
		if record := obj(args[0]); record != nil {
			if mention := toText(record["mention"]); mention != "" {
				return mention, nil
			}
			animated := ""
			if record["animated"] == true {
				animated = "a"
			}
			return fmt.Sprintf("<%s:%s:%s>", animated,
				toText(record["name"]),
				toText(record["id"])), nil
		}
		return toText(args[0]), nil
	}
	// 💡 env系は宣言判定を先に行う
	if strings.HasPrefix(name, "env") {
		return vm.envBuiltin(name, args)
	}
	// 💡 http系は許可ホスト検証をdry-runでも行う
	if strings.HasPrefix(name, "http_") {
		return vm.httpBuiltin(name, args)
	}
	switch name {
	case "session_set":
		if len(args) < 2 {
			return nil, fmt.Errorf("session_set にはキーと値が必要です。")
		}
		vm.sessions()[toText(args[0])] = cloneValue(args[1])
		return nil, nil
	case "session_get":
		if len(args) < 1 {
			return nil, fmt.Errorf("session_get にはキーが必要です。")
		}
		if value, exists := vm.sessions()[toText(args[0])]; exists {
			return cloneValue(value), nil
		}
		if len(args) > 1 {
			return cloneValue(args[1]), nil
		}
		return nil, nil
	case "session_exists":
		if len(args) < 1 {
			return false, nil
		}
		_, exists := vm.sessions()[toText(args[0])]
		return exists, nil
	case "session_delete":
		if len(args) < 1 {
			return false, nil
		}
		_, exists := vm.sessions()[toText(args[0])]
		delete(vm.sessions(), toText(args[0]))
		return exists, nil
	case "session_keys":
		var keys []string
		for key := range vm.sessions() {
			keys = append(keys, key)
		}
		sort.Strings(keys)
		out := []interface{}{}
		for _, key := range keys {
			out = append(out, key)
		}
		return &listValue{items: out}, nil
	case "invite_snapshot":
		guild := obj(context["guild"])
		if len(args) > 0 && obj(args[0]) != nil {
			guild = obj(args[0])
		}
		rows := []interface{}{}
		if guild != nil {
			rows = listOf(guild["invites"])
		}
		guildID := ""
		if guild != nil {
			guildID = toText(guild["id"])
		}
		vm.invites()[guildID] = cloneValue(rows)
		return &listValue{items: rows}, nil
	case "invite_join", "invite_leave":
		var member, invite interface{}
		if len(args) > 0 {
			member = args[0]
		}
		if len(args) > 1 {
			invite = args[1]
		}
		record := newOrdered(
			"member", hostSummary(member),
			"invite", hostSummary(invite))
		records, _ := vm.invites()[name].([]interface{})
		vm.invites()[name] = append(records, record)
		return record, nil
	case "invite_stats", "invite_stats_for":
		joins, _ := vm.invites()["invite_join"].([]interface{})
		leaves, _ := vm.invites()["invite_leave"].([]interface{})
		if joins == nil {
			joins = []interface{}{}
		}
		return newOrdered(
			"joins", float64(len(joins)),
			"leaves", float64(len(leaves)),
			"records", joins), nil
	case "has_permission", "has_any_permission",
		"has_all_permissions", "has_role", "has_any_role",
		"has_all_roles":
		return vm.rolePermissionBuiltin(name, args, context)
	case "member_permissions":
		if len(args) > 0 && obj(args[0]) != nil {
			return &listValue{
				items: listOf(obj(args[0])["permissions"])}, nil
		}
		return &listValue{items: []interface{}{}}, nil
	case "bot_permissions":
		bot := obj(context["bot"])
		if bot != nil {
			return &listValue{items: listOf(bot["permissions"])}, nil
		}
		return &listValue{items: []interface{}{}}, nil
	case "is_owner", "is_administrator", "is_bot_owner":
		var target interface{} = context["author"]
		if len(args) > 0 {
			target = args[0]
		}
		if name == "is_administrator" {
			return vm.rolePermissionBuiltin("has_permission",
				[]interface{}{target, "administrator"}, context)
		}
		targetID := ""
		if m := obj(target); m != nil {
			targetID = toText(m["id"])
		} else {
			targetID = toText(target)
		}
		if name == "is_owner" {
			guild := obj(context["guild"])
			return guild != nil &&
				toText(guild["owner_id"]) == targetID, nil
		}
		for _, ownerID := range vm.botOwnerIDs() {
			if toText(ownerID) == targetID {
				return true, nil
			}
		}
		return false, nil
	case "bot_owner_ids":
		return &listValue{items: vm.botOwnerIDs()}, nil
	case "store_entries", "top_members", "store_count",
		"store_sum":
		return vm.storeAggregate(name, args, context)
	case "local_file", "spoiler_file", "download_attachment":
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			value, handled, err := vm.host.hostCall(name, args, context)
			if err != nil || handled {
				return value, err
			}
		}
		var arg interface{}
		if len(args) > 0 {
			arg = args[0]
		}
		if vm.testFake && name == "download_attachment" &&
			len(args) > 1 {
			// 💡 偽Discordでは保存先の名前で返る（fake.py
			// 💡 download_attachment の LocalFile）
			record := dryAttachment(name, args[1])
			record.set("path", toText(args[1]))
			if source := obj(args[0]); source != nil {
				record.set("size", source["size"])
			}
			return record, nil
		}
		return dryAttachment(name, arg), nil
	case "first_attachment":
		message := obj(context["message"])
		if message != nil {
			if items := listOf(message["attachments"]); len(items) > 0 {
				return items[0], nil
			}
		}
		return nil, nil
	case "list_channel_overwrites":
		if len(args) > 0 && obj(args[0]) != nil {
			return &listValue{
				items: listOf(obj(args[0])["overwrites"])}, nil
		}
		return &listValue{items: []interface{}{}}, nil
	case "channel_overwrite":
		if len(args) >= 2 && obj(args[0]) != nil {
			for _, item := range listOf(obj(args[0])["overwrites"]) {
				if m := obj(item); m != nil &&
					toText(m["id"]) == toText(args[1]) {
					return item, nil
				}
			}
		}
		return nil, nil
	}
	// 💡 find系は文脈から探し、無ければ実接続へ委ねる
	if strings.HasPrefix(name, "find_") || name == "fetch_member" {
		if found := vm.findInContext(name, args, context); found != nil {
			return found, nil
		}
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			value, handled, err := vm.host.hostCall(name, args, context)
			if err != nil || handled {
				return value, err
			}
		}
		return nil, nil
	}
	if vm.testFake && name == "list_forum_tags" {
		if len(args) > 0 && obj(args[0]) != nil {
			return &listValue{items: listOf(
				obj(args[0])["available_tags"])}, nil
		}
		return &listValue{items: []interface{}{}}, nil
	}
	if vm.testFake &&
		(name == "reaction_users" ||
			name == "list_reaction_users") {
		if len(args) >= 2 {
			if message, ok := args[0].(*ordered); ok {
				users, _ := message.get(
					"reaction_users").(map[string][]interface{})
				rows := users[fakeEmojiKey(args[1])]
				if len(args) > 2 {
					limit := int(toNumber(args[2]))
					if limit >= 0 && limit < len(rows) {
						rows = rows[:limit]
					}
				}
				if rows == nil {
					rows = []interface{}{}
				}
				return &listValue{items: rows}, nil
			}
		}
		return &listValue{items: []interface{}{}}, nil
	}
	// 💡 list/search系は実接続を優先し、dry-runでは文脈から返す
	if strings.HasPrefix(name, "list_") ||
		strings.HasPrefix(name, "search_") ||
		name == "role_members" || name == "reaction_users" {
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			value, handled, err := vm.host.hostCall(name, args, context)
			if err != nil || handled {
				return value, err
			}
		}
		return &listValue{
			items: vm.listFromContext(name, context)}, nil
	}
	if name == "fetch_message" {
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			value, handled, err := vm.host.hostCall(name, args, context)
			if err != nil || handled {
				return value, err
			}
		}
		return context["message"], nil
	}
	if vm.testFake && name == "purge_messages" {
		// 💡 偽Discordの履歴から条件に合う分を消して件数を返す
		channelID := vm.fakeChannelID
		limit := 100
		var contains string
		if len(args) > 0 {
			if channel := obj(args[0]); channel != nil {
				channelID = toText(channel["id"])
			}
		}
		if len(args) > 1 {
			if options := obj(args[1]); options != nil &&
				options["limit"] != nil {
				limit = int(toNumber(options["limit"]))
			} else if _, isRecord := args[1].(*ordered); !isRecord {
				limit = int(toNumber(args[1]))
			}
		}
		if len(args) > 2 {
			if options := obj(args[2]); options != nil {
				contains = toText(options["contains"])
				if options["limit"] != nil {
					limit = int(toNumber(options["limit"]))
				}
			}
		}
		deleted := 0
		scanned := 0
		for i := len(vm.fakeHistory) - 1; i >= 0 &&
			scanned < limit; i-- {
			message := vm.fakeHistory[i]
			if toText(message.get("channel_id")) != channelID ||
				message.get("deleted") == true {
				continue
			}
			scanned++
			if contains != "" && !strings.Contains(
				toText(message.get("content")), contains) {
				continue
			}
			message.set("deleted", true)
			deleted++
		}
		return float64(deleted), nil
	}
	if name == "fetch_messages" || name == "search_messages" {
		if vm.testFake {
			// 💡 偽Discordの履歴を新しい順に返す（fake.py
			// 💡 fetch_messages）。履歴が無ければ文脈の
			// 💡 メッセージ1件（従来のdry-run形）
			channelID := vm.fakeChannelID
			limit := 100
			if len(args) > 0 {
				if channel := obj(args[0]); channel != nil {
					channelID = toText(channel["id"])
				}
			}
			if len(args) > 1 {
				limit = int(toNumber(args[1]))
			}
			var rows []interface{}
			for i := len(vm.fakeHistory) - 1; i >= 0; i-- {
				message := vm.fakeHistory[i]
				if toText(message.get("channel_id")) !=
					channelID ||
					message.get("deleted") == true {
					continue
				}
				rows = append(rows, message)
				if limit > 0 && len(rows) >= limit {
					break
				}
			}
			if len(rows) == 0 {
				rows = []interface{}{context["message"]}
			}
			return &listValue{items: rows}, nil
		}
		if vm.host != nil {
			if err := vm.host.flushActions(); err != nil {
				return nil, err
			}
			value, handled, err := vm.host.hostCall(name, args, context)
			if err != nil || handled {
				return value, err
			}
		}
		return &listValue{
			items: []interface{}{context["message"]}}, nil
	}
	// 💡 create系等は実接続へ委ね、dry-runでは決定的レコードを返す
	if vm.host != nil {
		if err := vm.host.flushActions(); err != nil {
			return nil, err
		}
		value, handled, err := vm.host.hostCall(name, args, context)
		if err != nil {
			return nil, err
		}
		if handled {
			return value, nil
		}
		return nil, fmt.Errorf(
			"%s はこの実行系の実接続では未対応です。"+
				"Python版ではそのまま実行できます。", name)
	}
	vm.hostCounter++
	if vm.testFake {
		if record := vm.fakeHostRecord(name, args); record != nil {
			vm.actions = append(vm.actions, newOrdered(
				"kind", "host_call", "name", name,
				"args", hostSummary(args)))
			return record, nil
		}
	}
	label := name
	if len(args) > 0 {
		label = toText(args[len(args)-1])
	}
	vm.actions = append(vm.actions, newOrdered(
		"kind", "host_call", "name", name,
		"args", hostSummary(args)))
	return newOrdered(
		"id", fmt.Sprintf("dry-run-%s-%d", name, vm.hostCounter),
		"name", label,
		"code", fmt.Sprintf("dry-run-%d", vm.hostCounter),
		"url", "https://discord.com/dry-run/"+name), nil
}

// 💡 saba test の偽レコード（fake.py の create系戻り値にそろえる）
// 💡 対応しない名前はnilで、汎用の決定的レコードへ落とす
func (vm *VM) fakeHostRecord(name string,
	args []interface{}) *ordered {
	id := fmt.Sprintf("dry-run-%s-%d", name, vm.hostCounter)
	text := func(index int) string {
		if index < len(args) {
			if value, ok := args[index].(string); ok {
				return value
			}
		}
		return ""
	}
	options := func() map[string]interface{} {
		for i := len(args) - 1; i >= 0; i-- {
			if record := obj(args[i]); record != nil {
				return record
			}
		}
		return nil
	}
	switch name {
	case "create_channel":
		record := newOrdered(
			"id", id, "name", text(0), "type", text(1),
			"topic", "", "mention", "<#"+id+">",
			"overwrites", []interface{}{},
			"available_tags", []interface{}{},
			"applied_tags", []interface{}{},
			"threads", []interface{}{},
			"messages", []interface{}{},
			"category", nil, "parent", nil,
			"category_id", "", "guild", nil)
		if opts := options(); opts != nil {
			for key, value := range opts {
				if key == "category" {
					record.set("category", value)
					record.set("parent", value)
					if category := obj(value); category != nil {
						record.set("category_id",
							toText(category["id"]))
					}
					continue
				}
				record.set(key, value)
			}
		}
		return record
	case "create_forum_tag":
		opts := options()
		tag := newOrdered(
			"id", id, "name", text(1),
			"emoji", "", "moderated", false, "deleted", false)
		if opts != nil {
			if opts["emoji"] != nil {
				tag.set("emoji", toText(opts["emoji"]))
			}
			tag.set("moderated", opts["moderated"] == true)
		}
		if len(args) > 0 {
			if forum, ok := args[0].(*ordered); ok {
				tags := append(
					listOf(forum.get("available_tags")), tag)
				forum.set("available_tags", tags)
			}
		}
		return tag
	case "create_forum_post":
		var tagNames []interface{}
		if opts := options(); opts != nil {
			for _, item := range listOf(opts["tags"]) {
				if record := obj(item); record != nil {
					tagNames = append(tagNames,
						toText(record["name"]))
				} else {
					tagNames = append(tagNames, toText(item))
				}
			}
		}
		if tagNames == nil {
			tagNames = []interface{}{}
		}
		parentID := ""
		if len(args) > 0 {
			if forum := obj(args[0]); forum != nil {
				parentID = toText(forum["id"])
			}
		}
		return newOrdered(
			"id", id, "name", text(1), "type", "public_thread",
			"mention", "<#"+id+">", "parent_id", parentID,
			"tag_names", tagNames, "applied_tags", tagNames,
			"message_count", float64(1),
			"content", text(2))
	case "create_thread":
		threadName := text(1)
		if threadName == "" {
			threadName = text(0)
		}
		return newOrdered(
			"id", id, "name", threadName,
			"type", "public_thread", "mention", "<#"+id+">",
			"tag_names", []interface{}{},
			"applied_tags", []interface{}{})
	case "create_emoji":
		return newOrdered(
			"id", id, "name", text(0),
			"mention", "<:"+text(0)+":"+id+">",
			"animated", false,
			"url", "https://cdn.discordapp.com/emojis/"+
				id+".png")
	case "create_sticker":
		record := newOrdered(
			"id", id, "name", text(0), "description", "",
			"emoji", "",
			"url", "https://cdn.discordapp.com/stickers/"+
				id+".png")
		if opts := options(); opts != nil {
			if opts["description"] != nil {
				record.set("description",
					toText(opts["description"]))
			}
			if opts["emoji"] != nil {
				record.set("emoji", toText(opts["emoji"]))
			}
		}
		return record
	case "create_role":
		return newOrdered(
			"id", id, "name", text(0),
			"mention", "<@&"+id+">",
			"color", "#99AAB5", "position", float64(1),
			"permissions", []interface{}{},
			"members", []interface{}{})
	case "create_invite":
		code := fmt.Sprintf("dry-run-%d", vm.hostCounter)
		return newOrdered(
			"id", id, "code", code,
			"url", "https://discord.gg/"+code)
	case "start_stage":
		channelID := ""
		if len(args) > 0 {
			if channel := obj(args[0]); channel != nil {
				channelID = toText(channel["id"])
			}
		}
		return newOrdered(
			"id", id, "topic", text(1),
			"channel_id", channelID)
	}
	return nil
}

// 💡 find系を文脈のギルド情報から探す
func (vm *VM) findInContext(name string, args []interface{},
	context map[string]interface{}) interface{} {
	guild := obj(context["guild"])
	wantedIndex := 0
	if len(args) > 0 && obj(args[0]) != nil {
		guild = obj(args[0])
		wantedIndex = 1
	}
	if guild == nil || len(args) <= wantedIndex {
		return nil
	}
	wanted := toText(args[wantedIndex])
	if wanted == "" {
		return nil
	}
	key := "channels"
	switch name {
	case "find_role":
		key = "roles"
	case "find_member", "fetch_member":
		key = "members"
	case "find_thread":
		key = "threads"
	}
	for _, item := range listOf(guild[key]) {
		if m := obj(item); m != nil &&
			(toText(m["id"]) == wanted ||
				toText(m["name"]) == wanted) {
			return item
		}
	}
	return nil
}

// 💡 list/search系のdry-run戻り値を文脈から作る
func (vm *VM) listFromContext(name string,
	context map[string]interface{}) []interface{} {
	guild := obj(context["guild"])
	if guild == nil {
		return []interface{}{}
	}
	switch name {
	case "list_channels", "search_channels", "list_categories":
		return listOf(guild["channels"])
	case "list_roles", "search_roles":
		return listOf(guild["roles"])
	case "list_members", "search_members":
		return listOf(guild["members"])
	case "list_invites":
		return listOf(guild["invites"])
	case "list_threads":
		return listOf(guild["threads"])
	}
	return []interface{}{}
}
