// 📌 IR v5実接続ホスト（Discord REST・添付・action文）
package main

import (
	"encoding/base64"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"time"
)

// 💡 権限ビット文字列を権限名リストにする
func permissionNames(bitsText string) []interface{} {
	bits, err := strconv.ParseUint(bitsText, 10, 64)
	if err != nil {
		return []interface{}{}
	}
	type entry struct {
		name string
		bit  uint
	}
	var entries []entry
	seen := map[uint]bool{}
	for name, bit := range permissionBits {
		if seen[bit] {
			continue
		}
		seen[bit] = true
		entries = append(entries, entry{name, bit})
	}
	sort.Slice(entries, func(i, j int) bool {
		return entries[i].bit < entries[j].bit
	})
	out := []interface{}{}
	for _, e := range entries {
		if bits&(1<<e.bit) != 0 {
			out = append(out, e.name)
		}
	}
	return out
}

// 💡 Botの実効権限名をギルドのロール表から出す
func (c *discordClient) botPermissionNames(
	guildID string) []interface{} {
	c.cacheMu.RLock()
	roles, rolesKnown := c.guildRoles[guildID]
	botRoleIDs, botKnown := c.botRoles[guildID]
	bits := uint64(0)
	if rolesKnown && botKnown {
		bits = roles[guildID]
		for _, roleID := range botRoleIDs {
			bits |= roles[roleID]
		}
	}
	c.cacheMu.RUnlock()
	if !rolesKnown || !botKnown {
		return []interface{}{}
	}
	return permissionNames(strconv.FormatUint(bits, 10))
}

// 💡 チャンネル種別番号を名前へ変換する
func channelTypeName(raw interface{}) string {
	switch int(asFloat(raw)) {
	case 0:
		return "text"
	case 1:
		return "dm"
	case 2:
		return "voice"
	case 3:
		return "group_dm"
	case 4:
		return "category"
	case 5:
		return "announcement"
	case 10:
		return "announcement_thread"
	case 11:
		return "public_thread"
	case 12:
		return "private_thread"
	case 13:
		return "stage"
	case 15:
		return "forum"
	case 16:
		return "media"
	default:
		if text, ok := raw.(string); ok && text != "" {
			return text
		}
		return "text"
	}
}

// 💡 DiscordチャンネルをSabaLangレコードにする
func channelRecord(raw map[string]interface{}) map[string]interface{} {
	if raw == nil {
		return nil
	}
	overwrites := []interface{}{}
	for _, ov := range list(raw, "permission_overwrites") {
		o := obj(ov)
		overwrites = append(overwrites, map[string]interface{}{
			"id": str(o, "id"), "type": o["type"],
			"allow": str(o, "allow"), "deny": str(o, "deny")})
	}
	var parent interface{}
	if str(raw, "parent_id") != "" {
		parent = str(raw, "parent_id")
	}
	return map[string]interface{}{
		"id": str(raw, "id"), "name": str(raw, "name"),
		"type":       channelTypeName(raw["type"]),
		"parent_id":  parent,
		"mention":    "<#" + str(raw, "id") + ">",
		"position":   asFloat(raw["position"]),
		"topic":      str(raw, "topic"),
		"guild_id":   str(raw, "guild_id"),
		"overwrites": overwrites,
		"nsfw":       raw["nsfw"] == true,
		"slowmode":   asFloat(raw["rate_limit_per_user"]),
	}
}

// 💡 DiscordロールをSabaLangレコードにする
func roleRecord(raw map[string]interface{}) map[string]interface{} {
	if raw == nil {
		return nil
	}
	color := "#000000"
	if value, ok := raw["color"].(float64); ok {
		color = fmt.Sprintf("#%06X", int(value)&0xffffff)
	}
	return map[string]interface{}{
		"id": str(raw, "id"), "name": str(raw, "name"),
		"mention":     "<@&" + str(raw, "id") + ">",
		"position":    asFloat(raw["position"]),
		"color":       color,
		"permissions": permissionNames(str(raw, "permissions")),
		"hoist":       raw["hoist"] == true,
		"mentionable": raw["mentionable"] == true,
		"managed":     raw["managed"] == true,
		"kind":        "role",
	}
}

// 💡 Discord絵文字をSabaLangレコードにする
func emojiRecord(raw map[string]interface{}) map[string]interface{} {
	if raw == nil {
		return nil
	}
	mention := str(raw, "name")
	if str(raw, "id") != "" {
		prefix := "<:"
		if raw["animated"] == true {
			prefix = "<a:"
		}
		mention = prefix + str(raw, "name") + ":" +
			str(raw, "id") + ">"
	}
	return map[string]interface{}{
		"id": str(raw, "id"), "name": str(raw, "name"),
		"mention": mention, "animated": raw["animated"] == true,
	}
}

// 💡 Discord添付をSabaLangレコードにする
func attachmentRecord(raw map[string]interface{}) map[string]interface{} {
	if raw == nil {
		return nil
	}
	filename := str(raw, "filename")
	if filename == "" {
		filename = str(raw, "name")
	}
	return map[string]interface{}{
		"id": str(raw, "id"), "name": filename,
		"filename": filename, "url": str(raw, "url"),
		"size":         asFloat(raw["size"]),
		"spoiler":      strings.HasPrefix(filename, "SPOILER_"),
		"description":  str(raw, "description"),
		"content_type": str(raw, "content_type"),
		"kind":         "attachment",
	}
}

// 💡 Discord招待をSabaLangレコードにする
func inviteRecord(raw map[string]interface{},
	c *discordClient) map[string]interface{} {
	if raw == nil {
		return nil
	}
	out := map[string]interface{}{
		"code": str(raw, "code"), "uses": asFloat(raw["uses"]),
		"max_uses":  asFloat(raw["max_uses"]),
		"max_age":   asFloat(raw["max_age"]),
		"temporary": raw["temporary"] == true,
		"url":       "https://discord.gg/" + str(raw, "code"),
	}
	if channel := obj(raw["channel"]); channel != nil {
		out["channel"] = channelRecord(channel)
	} else if str(raw, "channel_id") != "" && c != nil {
		out["channel"] = c.channelObject(str(raw, "channel_id"))
	}
	if inviter := obj(raw["inviter"]); inviter != nil {
		out["inviter"] = userObject(inviter)
	}
	if guild := obj(raw["guild"]); guild != nil {
		out["guild_id"] = str(guild, "id")
	}
	return out
}

// 💡 GUILD_CREATE全体をSabaLangギルドレコードにする
func (c *discordClient) guildRecord(
	raw map[string]interface{}) map[string]interface{} {
	guildID := str(raw, "id")
	channels := []interface{}{}
	for _, cv := range list(raw, "channels") {
		channel := obj(cv)
		copied := map[string]interface{}{}
		for k, v := range channel {
			copied[k] = v
		}
		copied["guild_id"] = guildID
		channels = append(channels, channelRecord(copied))
	}
	roles := []interface{}{}
	for _, rv := range list(raw, "roles") {
		roles = append(roles, roleRecord(obj(rv)))
	}
	members := []interface{}{}
	for _, mv := range list(raw, "members") {
		member := obj(mv)
		members = append(members, c.memberObjectInGuild(
			member, obj(member["user"]), guildID))
	}
	var owner interface{}
	if str(raw, "owner_id") != "" {
		owner = str(raw, "owner_id")
	}
	return map[string]interface{}{
		"id": guildID, "name": str(raw, "name"),
		"channels": channels, "roles": roles,
		"members": members, "owner_id": owner,
		"member_count": asFloat(raw["member_count"]),
	}
}

// 💡 溜まったアクションを順に送る
func (c *discordClient) flushActions() error {
	actions := c.vm.actions
	c.vm.actions = nil
	exec := c.currentExec
	if exec == nil {
		exec = &execContext{}
	}
	for _, action := range actions {
		if err := c.executeAction(action, exec); err != nil {
			return err
		}
	}
	return nil
}

// 💡 メッセージ系を即時送信し、実IDレコードを返す
func (c *discordClient) executeMessage(
	action *ordered) (interface{}, error) {
	if err := c.flushActions(); err != nil {
		return nil, err
	}
	exec := c.currentExec
	if exec == nil {
		exec = &execContext{}
	}
	kind := toText(action.get("kind"))
	channelID, messageID, err :=
		c.executeMessageAction(action, exec, kind)
	if err != nil {
		return nil, err
	}
	var embeds interface{} = []interface{}{}
	if v := action.get("embeds"); v != nil {
		embeds = v
	}
	var attachments interface{} = []interface{}{}
	if payload := obj(action.get("payload")); payload != nil {
		if v := payload["attachments"]; v != nil {
			attachments = v
		}
	}
	var channelValue interface{}
	if channelID != "" {
		channelValue = channelID
	} else if v, exists := objectGet(action, "channel"); exists {
		channelValue = v
	}
	return newOrdered(
		"id", messageID, "content", action.get("text"),
		"channel_id", channelValue,
		"embeds", embeds, "attachments", attachments), nil
}

// 💡 実HTTP通信へ委ねる
func (c *discordClient) httpCall(method, rawURL string,
	options map[string]interface{}) (interface{}, error) {
	if err := c.flushActions(); err != nil {
		return nil, err
	}
	return c.vm.liveHTTP(method, rawURL, options)
}

// 💡 文脈からギルドIDを取る
func contextGuildID(context map[string]interface{},
	exec *execContext) string {
	if context != nil {
		if guild := obj(context["guild"]); guild != nil &&
			str(guild, "id") != "" && str(guild, "id") != "dm" {
			return str(guild, "id")
		}
	}
	if exec != nil {
		return exec.guildID
	}
	return ""
}

// 💡 文脈からチャンネルIDを取る
func contextChannelID(context map[string]interface{},
	exec *execContext) string {
	if context != nil {
		if channel := obj(context["channel"]); channel != nil &&
			str(channel, "id") != "" {
			return str(channel, "id")
		}
	}
	if exec != nil {
		return exec.channelID
	}
	return ""
}

// 💡 引数からIDを取り出す（レコード・メンション・文字列）
func argID(v interface{}) string {
	if m := obj(v); m != nil {
		if str(m, "id") != "" {
			return str(m, "id")
		}
		if str(m, "code") != "" {
			return str(m, "code")
		}
		return str(m, "name")
	}
	text := strings.TrimSpace(toText(v))
	text = strings.TrimSuffix(strings.TrimPrefix(text, "<@&"), ">")
	text = strings.TrimSuffix(strings.TrimPrefix(text, "<@!"), ">")
	text = strings.TrimSuffix(strings.TrimPrefix(text, "<@"), ">")
	text = strings.TrimSuffix(strings.TrimPrefix(text, "<#"), ">")
	return text
}

// 💡 オプション値を文字列で取る
func optionText(options map[string]interface{},
	keys ...string) string {
	for _, key := range keys {
		if v, exists := options[key]; exists && v != nil {
			return toText(v)
		}
	}
	return ""
}

// 💡 オプション値を数値で取る
func optionNumber(options map[string]interface{},
	fallback float64, keys ...string) float64 {
	for _, key := range keys {
		if v, exists := options[key]; exists && v != nil {
			return toNumber(v)
		}
	}
	return fallback
}

// 💡 汎用レコードへid・name・urlを補う
func genericRecord(raw map[string]interface{},
	name string) map[string]interface{} {
	if raw == nil {
		raw = map[string]interface{}{}
	}
	out := map[string]interface{}{}
	for k, v := range raw {
		out[k] = wrapLists(v)
	}
	if out["name"] == nil {
		out["name"] = name
	}
	if str(out, "code") != "" && out["url"] == nil {
		out["url"] = "https://discord.gg/" + str(out, "code")
	}
	return out
}

// 📌 添付ファイル1件（送信時だけ読む）
type attachmentFile struct {
	filename string
	data     []byte
}

// 💡 添付記述子からファイル名を取る
func attachmentFilename(a map[string]interface{}) string {
	if a == nil {
		return "file"
	}
	for _, key := range []string{"filename", "name", "url"} {
		if str(a, key) != "" {
			name := filepath.Base(
				strings.ReplaceAll(str(a, key), "\\", "/"))
			if name != "." && name != "/" && name != "" {
				if a["spoiler"] == true &&
					!strings.HasPrefix(name, "SPOILER_") {
					name = "SPOILER_" + name
				}
				return name
			}
		}
	}
	return "file"
}

var sendExtensions = map[string]bool{
	".png": true, ".jpg": true, ".jpeg": true, ".gif": true,
	".webp": true, ".bmp": true, ".mp4": true, ".webm": true,
	".mov": true, ".m4v": true, ".mp3": true, ".wav": true,
	".ogg": true, ".opus": true, ".m4a": true, ".flac": true,
	".pdf": true, ".txt": true, ".md": true, ".csv": true,
	".json": true, ".zip": true, ".log": true,
}

// 🔐 相対パスを作業ディレクトリ配下へ限定する
func safeLocalPath(raw string) (string, string, error) {
	if raw == "" || strings.Contains(raw, "://") ||
		filepath.IsAbs(raw) || strings.HasPrefix(raw, "~") {
		return "", "", fmt.Errorf(
			"ファイルは作業ディレクトリ配下の相対パスで指定してください: %s", raw)
	}
	clean := filepath.Clean(raw)
	if clean == ".." || strings.HasPrefix(clean, ".."+string(filepath.Separator)) {
		return "", "", fmt.Errorf(
			"作業ディレクトリの外のファイルは使えません: %s", raw)
	}
	ext := strings.ToLower(filepath.Ext(clean))
	if !sendExtensions[ext] {
		return "", "", fmt.Errorf(
			"この拡張子のファイルは送信できません: %s", raw)
	}
	cwd, err := os.Getwd()
	if err != nil {
		return "", "", err
	}
	full := filepath.Join(cwd, clean)
	rel, err := filepath.Rel(cwd, full)
	if err != nil || strings.HasPrefix(rel, "..") {
		return "", "", fmt.Errorf(
			"作業ディレクトリの外のファイルは使えません: %s", raw)
	}
	return full, clean, nil
}

// 💡 local_file・spoiler_fileの実接続記述子を作る
func localFileRecord(name string,
	args []interface{}) (interface{}, error) {
	if len(args) == 0 {
		return nil, fmt.Errorf("%s にはパスが必要です。", name)
	}
	raw := attachmentLabel(args[0])
	full, clean, err := safeLocalPath(raw)
	if err != nil {
		return nil, err
	}
	info, err := os.Stat(full)
	if err != nil || info.IsDir() {
		return nil, fmt.Errorf("ファイルが見つかりません: %s", raw)
	}
	maxSize := int64(25000000)
	options := map[string]interface{}{}
	if len(args) > 1 {
		options = obj(args[1])
	}
	if options != nil && options["max_size"] != nil {
		maxSize = int64(toNumber(options["max_size"]))
	}
	if info.Size() > maxSize {
		return nil, fmt.Errorf(
			"ファイルが大きすぎます: %s（上限 %d バイト）", raw, maxSize)
	}
	filename := filepath.Base(clean)
	spoiler := name == "spoiler_file"
	if options != nil {
		if str(options, "filename") != "" {
			filename = filepath.Base(str(options, "filename"))
		}
		if options["spoiler"] == true {
			spoiler = true
		}
	}
	if spoiler && !strings.HasPrefix(filename, "SPOILER_") {
		filename = "SPOILER_" + filename
	}
	record := newOrdered(
		"id", clean, "name", filename, "filename", filename,
		"url", clean, "size", float64(info.Size()),
		"spoiler", spoiler, "kind", "local_file",
		"path", clean)
	if options != nil && str(options, "description") != "" {
		record.set("description", str(options, "description"))
	}
	return record, nil
}

// 💡 payload添付を実ファイルとして読む
func (c *discordClient) attachmentFiles(
	action *ordered) ([]attachmentFile, error) {
	payload := obj(action.get("payload"))
	if payload == nil {
		return nil, nil
	}
	var files []attachmentFile
	for _, av := range listOf(payload["attachments"]) {
		a := obj(av)
		if a == nil {
			return nil, fmt.Errorf(
				"添付は local_file(...) で指定してください。")
		}
		rawPath := str(a, "path")
		if rawPath == "" {
			rawPath = str(a, "url")
		}
		full, _, err := safeLocalPath(rawPath)
		if err != nil {
			return nil, err
		}
		info, err := os.Stat(full)
		if err != nil || info.IsDir() {
			return nil, fmt.Errorf("添付ファイルが見つかりません: %s", rawPath)
		}
		if info.Size() > 25000000 {
			return nil, fmt.Errorf("添付ファイルが大きすぎます: %s", rawPath)
		}
		data, err := os.ReadFile(full)
		if err != nil {
			return nil, err
		}
		files = append(files, attachmentFile{
			filename: attachmentFilename(a), data: data})
	}
	return files, nil
}

// 🔐 Discord CDN添付だけをダウンロードする
func downloadAttachmentRecord(
	args []interface{}) (interface{}, error) {
	if len(args) < 2 {
		return nil, fmt.Errorf(
			"download_attachment には添付と保存先が必要です。")
	}
	source := obj(args[0])
	sourceURL := ""
	if source != nil {
		sourceURL = str(source, "url")
	} else {
		sourceURL = toText(args[0])
	}
	parsed, err := url.Parse(sourceURL)
	if err != nil || parsed.Scheme != "https" ||
		(parsed.Hostname() != "cdn.discordapp.com" &&
			parsed.Hostname() != "media.discordapp.net") {
		return nil, fmt.Errorf(
			"download_attachment はDiscord添付URLだけ保存できます。")
	}
	destRaw := toText(args[1])
	full, clean, err := safeLocalPath(destRaw)
	if err != nil {
		return nil, err
	}
	options := map[string]interface{}{}
	if len(args) > 2 {
		options = obj(args[2])
	}
	maxSize := int64(10000000)
	overwrite := false
	if options != nil {
		if options["max_size"] != nil {
			maxSize = int64(toNumber(options["max_size"]))
		}
		overwrite = options["overwrite"] == true
	}
	if _, err := os.Stat(full); err == nil && !overwrite {
		return nil, fmt.Errorf(
			"保存先が既にあります: %s（overwrite指定で上書きできます）", destRaw)
	}
	client := &http.Client{Timeout: 30 * time.Second}
	resp, err := client.Get(sourceURL)
	if err != nil {
		return nil, fmt.Errorf("添付をダウンロードできませんでした。")
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return nil, fmt.Errorf(
			"添付をダウンロードできませんでした（HTTP %d）。", resp.StatusCode)
	}
	data, err := io.ReadAll(io.LimitReader(resp.Body, maxSize+1))
	if err != nil {
		return nil, err
	}
	if int64(len(data)) > maxSize {
		return nil, fmt.Errorf("添付が大きすぎます（上限 %d バイト）。", maxSize)
	}
	if err := os.MkdirAll(filepath.Dir(full), 0o700); err != nil {
		return nil, err
	}
	if err := os.WriteFile(full, data, 0o600); err != nil {
		return nil, err
	}
	return localFileRecord("local_file", []interface{}{clean})
}

// 💡 画像等をdata URIにする（emoji・sticker・soundboard用）
func imageDataURI(arg interface{}) (string, error) {
	raw := attachmentLabel(arg)
	full, _, err := safeLocalPath(raw)
	if err != nil {
		return "", err
	}
	data, err := os.ReadFile(full)
	if err != nil {
		return "", fmt.Errorf("ファイルが見つかりません: %s", raw)
	}
	if len(data) > 1048576 {
		return "", fmt.Errorf("画像ファイルが大きすぎます: %s", raw)
	}
	mime := "application/octet-stream"
	switch strings.ToLower(filepath.Ext(full)) {
	case ".png":
		mime = "image/png"
	case ".jpg", ".jpeg":
		mime = "image/jpeg"
	case ".gif":
		mime = "image/gif"
	case ".webp":
		mime = "image/webp"
	case ".mp3":
		mime = "audio/mpeg"
	case ".ogg":
		mime = "audio/ogg"
	case ".wav":
		mime = "audio/wav"
	}
	return "data:" + mime + ";base64," +
		base64.StdEncoding.EncodeToString(data), nil
}

// 💡 JSON値をそのまま返す補助
func jsonValue(raw []byte) interface{} {
	var value interface{}
	if json.Unmarshal(raw, &value) == nil {
		return wrapLists(value)
	}
	return nil
}

// 💡 REST一覧をレコード変換して返す
func (c *discordClient) restRecords(path string,
	convert func(map[string]interface{}) interface{}) (interface{}, error) {
	rows, err := c.restList("GET", path, nil)
	if err != nil {
		return nil, err
	}
	out := []interface{}{}
	for _, row := range rows {
		out = append(out, convert(obj(row)))
	}
	return &listValue{items: out}, nil
}

// 💡 名前・IDで一覧から探す
func findRecord(rows []interface{}, wanted string) interface{} {
	for _, row := range rows {
		if m := obj(row); m != nil &&
			(str(m, "id") == wanted || str(m, "name") == wanted) {
			return row
		}
	}
	return nil
}

// 📌 ホスト組み込みの実接続実装（find/list/fetch/create系）
func (c *discordClient) hostCall(name string, args []interface{},
	context map[string]interface{}) (interface{}, bool, error) {
	exec := c.currentExec
	guildID := contextGuildID(context, exec)
	channelID := contextChannelID(context, exec)
	// 💡 第1引数がギルドレコードならそのIDを優先する
	if len(args) > 0 {
		if g := obj(args[0]); g != nil && str(g, "id") != "" &&
			(strings.HasPrefix(name, "find_") ||
				strings.HasPrefix(name, "list_") ||
				strings.HasPrefix(name, "search_") ||
				strings.HasPrefix(name, "create_")) {
			// 💡 チャンネル・メンバー等と紛れる場合は文脈を優先する
			if g["channels"] != nil || g["roles"] != nil ||
				g["owner_id"] != nil {
				guildID = str(g, "id")
			}
		}
	}
	guildPath := "/guilds/" + url.PathEscape(guildID)
	channelPath := "/channels/" + url.PathEscape(channelID)
	opt := map[string]interface{}{}
	for _, arg := range args {
		if m := obj(arg); m != nil {
			// 💡 最後のレコード引数をオプションとして読む
			opt = m
		}
	}
	switch name {
	case "local_file", "spoiler_file":
		value, err := localFileRecord(name, args)
		return value, true, err
	case "download_attachment":
		value, err := downloadAttachmentRecord(args)
		return value, true, err
	case "make_image", "process_image", "overlay_image",
		"frame_image", "image_info":
		value, err := mediaLive(name, args)
		return value, true, err
	case "find_channel", "list_channels", "search_channels",
		"list_categories":
		rows, err := c.restList("GET", guildPath+"/channels", nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range rows {
			raw := obj(row)
			raw["guild_id"] = guildID
			record := channelRecord(raw)
			if name == "list_categories" &&
				record["type"] != "category" {
				continue
			}
			records = append(records, record)
		}
		if name == "find_channel" {
			wanted := ""
			if len(args) > 0 {
				wanted = argID(args[len(args)-1])
			}
			return findRecord(records, wanted), true, nil
		}
		if name == "search_channels" && len(args) > 0 {
			query := strings.ToLower(toText(args[len(args)-1]))
			filtered := []interface{}{}
			for _, record := range records {
				if strings.Contains(strings.ToLower(
					str(obj(record), "name")), query) {
					filtered = append(filtered, record)
				}
			}
			records = filtered
		}
		return &listValue{items: records}, true, nil
	case "find_role", "list_roles", "search_roles":
		rows, err := c.restList("GET", guildPath+"/roles", nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range rows {
			records = append(records, roleRecord(obj(row)))
		}
		if name == "find_role" {
			return findRecord(records,
				argID(args[len(args)-1])), true, nil
		}
		if name == "search_roles" && len(args) > 0 {
			query := strings.ToLower(toText(args[len(args)-1]))
			filtered := []interface{}{}
			for _, record := range records {
				if strings.Contains(strings.ToLower(
					str(obj(record), "name")), query) {
					filtered = append(filtered, record)
				}
			}
			records = filtered
		}
		return &listValue{items: records}, true, nil
	case "find_member", "fetch_member":
		wanted := argID(args[len(args)-1])
		if isSnowflake(wanted) {
			raw, err := c.restJSON("GET",
				guildPath+"/members/"+url.PathEscape(wanted), nil)
			if err != nil {
				return nil, true, err
			}
			return c.memberObjectInGuild(raw, obj(raw["user"]),
				guildID), true, nil
		}
		rows, err := c.restList("GET",
			guildPath+"/members/search?query="+
				url.QueryEscape(wanted)+"&limit=10", nil)
		if err != nil {
			return nil, true, err
		}
		for _, row := range rows {
			raw := obj(row)
			member := c.memberObjectInGuild(raw, obj(raw["user"]),
				guildID)
			if str(member, "name") == wanted ||
				str(member, "display_name") == wanted {
				return member, true, nil
			}
		}
		return nil, true, nil
	case "list_members", "search_members":
		path := guildPath + "/members?limit=1000"
		if name == "search_members" && len(args) > 0 {
			path = guildPath + "/members/search?query=" +
				url.QueryEscape(toText(args[len(args)-1])) +
				"&limit=100"
		}
		rows, err := c.restList("GET", path, nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range rows {
			raw := obj(row)
			records = append(records, c.memberObjectInGuild(
				raw, obj(raw["user"]), guildID))
		}
		return &listValue{items: records}, true, nil
	case "role_members":
		roleID := argID(args[len(args)-1])
		rows, err := c.restList("GET",
			guildPath+"/members?limit=1000", nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range rows {
			raw := obj(row)
			for _, rv := range list(raw, "roles") {
				if toText(rv) == roleID {
					records = append(records,
						c.memberObjectInGuild(raw,
							obj(raw["user"]), guildID))
				}
			}
		}
		return &listValue{items: records}, true, nil
	case "fetch_message":
		messageID := argID(args[len(args)-1])
		targetChannel := channelID
		if len(args) >= 2 {
			if id := argID(args[0]); isSnowflake(id) {
				targetChannel = id
			}
		}
		raw, err := c.restJSON("GET",
			"/channels/"+url.PathEscape(targetChannel)+
				"/messages/"+url.PathEscape(messageID), nil)
		if err != nil {
			return nil, true, err
		}
		raw["guild_id"] = guildID
		return messageObject(raw), true, nil
	case "fetch_messages", "search_messages":
		limit := 50
		if len(args) > 0 {
			if n := int(toNumber(args[len(args)-1])); n > 0 {
				limit = n
			}
		}
		if limit > 100 {
			limit = 100
		}
		rows, err := c.restList("GET",
			channelPath+"/messages?limit="+strconv.Itoa(limit), nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		query := ""
		if name == "search_messages" && len(args) > 0 {
			query = strings.ToLower(toText(args[0]))
		}
		for _, row := range rows {
			raw := obj(row)
			raw["guild_id"] = guildID
			record := messageObject(raw)
			if query == "" || strings.Contains(
				strings.ToLower(str(record, "content")), query) {
				records = append(records, record)
			}
		}
		return &listValue{items: records}, true, nil
	case "purge_messages":
		limit := 50
		if len(args) > 0 {
			if n := int(toNumber(args[0])); n > 0 {
				limit = n
			}
		}
		err := c.purgeMessages(channelID, limit, opt)
		return nil, true, err
	case "list_invites":
		value, err := c.restRecords(guildPath+"/invites",
			func(raw map[string]interface{}) interface{} {
				return inviteRecord(raw, c)
			})
		return value, true, err
	case "create_invite":
		targetChannel := channelID
		if len(args) > 0 {
			if id := argID(args[0]); isSnowflake(id) {
				targetChannel = id
			}
		}
		body := map[string]interface{}{}
		if opt["max_age"] != nil {
			body["max_age"] = int(toNumber(opt["max_age"]))
		}
		if opt["max_uses"] != nil {
			body["max_uses"] = int(toNumber(opt["max_uses"]))
		}
		if opt["temporary"] != nil {
			body["temporary"] = opt["temporary"] == true
		}
		if opt["unique"] != nil {
			body["unique"] = opt["unique"] == true
		}
		raw, err := c.restJSON("POST",
			"/channels/"+url.PathEscape(targetChannel)+"/invites", body)
		if err != nil {
			return nil, true, err
		}
		return inviteRecord(raw, c), true, nil
	case "list_webhooks":
		value, err := c.restRecords(channelPath+"/webhooks",
			func(raw map[string]interface{}) interface{} {
				return genericRecord(raw, str(raw, "name"))
			})
		return value, true, err
	case "create_webhook":
		webhookName := "SabaLang"
		if len(args) > 0 && obj(args[0]) == nil {
			webhookName = toText(args[0])
		}
		body := map[string]interface{}{"name": webhookName}
		raw, err := c.restJSON("POST", channelPath+"/webhooks", body)
		if err != nil {
			return nil, true, err
		}
		return genericRecord(raw, webhookName), true, nil
	case "create_channel":
		channelName := "new-channel"
		if len(args) > 0 && obj(args[0]) == nil {
			channelName = toText(args[0])
		}
		body := map[string]interface{}{"name": channelName}
		if opt["type"] != nil {
			body["type"] = int(toNumber(opt["type"]))
		}
		if opt["topic"] != nil {
			body["topic"] = toText(opt["topic"])
		}
		if opt["parent_id"] != nil {
			body["parent_id"] = argID(opt["parent_id"])
		}
		if opt["category"] != nil {
			body["parent_id"] = argID(opt["category"])
		}
		raw, err := c.restJSON("POST", guildPath+"/channels", body)
		if err != nil {
			return nil, true, err
		}
		raw["guild_id"] = guildID
		return channelRecord(raw), true, nil
	case "create_role":
		roleName := "new-role"
		if len(args) > 0 && obj(args[0]) == nil {
			roleName = toText(args[0])
		}
		body := map[string]interface{}{"name": roleName}
		if opt["color"] != nil {
			body["color"] = parseColor(opt["color"])
		}
		if opt["hoist"] != nil {
			body["hoist"] = opt["hoist"] == true
		}
		if opt["mentionable"] != nil {
			body["mentionable"] = opt["mentionable"] == true
		}
		if opt["permissions"] != nil {
			body["permissions"] = permissionBitsText(opt["permissions"])
		}
		raw, err := c.restJSON("POST", guildPath+"/roles", body)
		if err != nil {
			return nil, true, err
		}
		return roleRecord(raw), true, nil
	case "create_dm", "open_dm":
		userID := argID(args[len(args)-1])
		raw, err := c.restJSON("POST", "/users/@me/channels",
			map[string]interface{}{"recipient_id": userID})
		if err != nil {
			return nil, true, err
		}
		return channelRecord(raw), true, nil
	case "create_thread", "create_forum_post":
		threadName := "thread"
		if len(args) > 0 && obj(args[0]) == nil {
			threadName = toText(args[0])
		}
		body := map[string]interface{}{"name": threadName}
		if opt["auto_archive_minutes"] != nil {
			body["auto_archive_duration"] =
				int(toNumber(opt["auto_archive_minutes"]))
		}
		if name == "create_forum_post" {
			content := optionText(opt, "content", "message")
			if content == "" {
				content = threadName
			}
			body["message"] = map[string]interface{}{
				"content": content,
				"allowed_mentions": map[string]interface{}{
					"parse": []interface{}{}}}
			if tags := listOf(opt["tags"]); len(tags) > 0 {
				ids := []interface{}{}
				for _, tag := range tags {
					ids = append(ids, argID(tag))
				}
				body["applied_tags"] = ids
			}
		}
		raw, err := c.restJSON("POST", channelPath+"/threads", body)
		if err != nil {
			return nil, true, err
		}
		raw["guild_id"] = guildID
		return channelRecord(raw), true, nil
	case "list_threads", "find_thread":
		raw, err := c.restJSON("GET",
			guildPath+"/threads/active", nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range list(raw, "threads") {
			thread := obj(row)
			thread["guild_id"] = guildID
			records = append(records, channelRecord(thread))
		}
		if name == "find_thread" {
			return findRecord(records,
				argID(args[len(args)-1])), true, nil
		}
		return &listValue{items: records}, true, nil
	case "list_forum_tags", "create_forum_tag":
		if name == "list_forum_tags" {
			raw, err := c.restJSON("GET", channelPath, nil)
			if err != nil {
				return nil, true, err
			}
			records := []interface{}{}
			for _, row := range list(raw, "available_tags") {
				records = append(records,
					genericRecord(obj(row), str(obj(row), "name")))
			}
			return &listValue{items: records}, true, nil
		}
		tagName := toText(args[len(args)-1])
		raw, err := c.restJSON("GET", channelPath, nil)
		if err != nil {
			return nil, true, err
		}
		tags := list(raw, "available_tags")
		tags = append(tags, map[string]interface{}{
			"name": tagName, "moderated": false})
		updated, err := c.restJSON("PATCH", channelPath,
			map[string]interface{}{"available_tags": tags})
		if err != nil {
			return nil, true, err
		}
		for _, row := range list(updated, "available_tags") {
			if str(obj(row), "name") == tagName {
				return genericRecord(obj(row), tagName), true, nil
			}
		}
		return genericRecord(nil, tagName), true, nil
	case "start_stage":
		topic := "stage"
		if len(args) > 0 && obj(args[0]) == nil {
			topic = toText(args[0])
		}
		raw, err := c.restJSON("POST", "/stage-instances",
			map[string]interface{}{
				"channel_id": channelID, "topic": topic})
		if err != nil {
			return nil, true, err
		}
		return genericRecord(raw, topic), true, nil
	case "stage_instance":
		raw, err := c.restJSON("GET",
			"/stage-instances/"+url.PathEscape(channelID), nil)
		if err != nil {
			return nil, true, err
		}
		return genericRecord(raw, str(raw, "topic")), true, nil
	case "list_scheduled_events", "find_scheduled_event",
		"create_scheduled_event":
		if name == "create_scheduled_event" {
			eventName := "event"
			if len(args) > 0 && obj(args[0]) == nil {
				eventName = toText(args[0])
			}
			body := map[string]interface{}{
				"name": eventName, "privacy_level": 2,
				"entity_type": 2, "channel_id": channelID,
				"scheduled_start_time": optionText(opt,
					"start_at", "scheduled_start_time"),
			}
			if opt["description"] != nil {
				body["description"] = toText(opt["description"])
			}
			if opt["end_at"] != nil {
				body["scheduled_end_time"] = toText(opt["end_at"])
			}
			if opt["location"] != nil {
				body["entity_type"] = 3
				body["entity_metadata"] = map[string]interface{}{
					"location": toText(opt["location"])}
				delete(body, "channel_id")
			}
			raw, err := c.restJSON("POST",
				guildPath+"/scheduled-events", body)
			if err != nil {
				return nil, true, err
			}
			return genericRecord(raw, eventName), true, nil
		}
		value, err := c.restRecords(guildPath+"/scheduled-events",
			func(raw map[string]interface{}) interface{} {
				return genericRecord(raw, str(raw, "name"))
			})
		if err != nil || name == "list_scheduled_events" {
			return value, true, err
		}
		return findRecord(listOf(value),
			argID(args[len(args)-1])), true, nil
	case "fetch_audit_logs":
		limit := 50
		if len(args) > 0 {
			if n := int(toNumber(args[0])); n > 0 {
				limit = n
			}
		}
		raw, err := c.restJSON("GET",
			guildPath+"/audit-logs?limit="+strconv.Itoa(limit), nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range list(raw, "audit_log_entries") {
			records = append(records,
				genericRecord(obj(row), ""))
		}
		return &listValue{items: records}, true, nil
	case "list_automod_rules", "create_automod_rule":
		if name == "list_automod_rules" {
			value, err := c.restRecords(
				guildPath+"/auto-moderation/rules",
				func(raw map[string]interface{}) interface{} {
					return genericRecord(raw, str(raw, "name"))
				})
			return value, true, err
		}
		ruleName := "rule"
		if len(args) > 0 && obj(args[0]) == nil {
			ruleName = toText(args[0])
		}
		keywords := []interface{}{}
		for _, keyword := range listOf(opt["keywords"]) {
			keywords = append(keywords, toText(keyword))
		}
		body := map[string]interface{}{
			"name": ruleName, "event_type": 1,
			"trigger_type": 1,
			"trigger_metadata": map[string]interface{}{
				"keyword_filter": keywords},
			"actions": []interface{}{map[string]interface{}{
				"type": 1}},
			"enabled": true,
		}
		raw, err := c.restJSON("POST",
			guildPath+"/auto-moderation/rules", body)
		if err != nil {
			return nil, true, err
		}
		return genericRecord(raw, ruleName), true, nil
	case "list_emojis", "find_emoji", "create_emoji",
		"guild_emoji", "emoji_mention":
		if name == "create_emoji" {
			emojiName := toText(args[0])
			image, err := imageDataURI(args[1])
			if err != nil {
				return nil, true, err
			}
			raw, err := c.restJSON("POST", guildPath+"/emojis",
				map[string]interface{}{
					"name": emojiName, "image": image})
			if err != nil {
				return nil, true, err
			}
			return emojiRecord(raw), true, nil
		}
		rows, err := c.restList("GET", guildPath+"/emojis", nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range rows {
			records = append(records, emojiRecord(obj(row)))
		}
		if name == "list_emojis" {
			return &listValue{items: records}, true, nil
		}
		found := findRecord(records, argID(args[len(args)-1]))
		if name == "emoji_mention" && found != nil {
			return str(obj(found), "mention"), true, nil
		}
		return found, true, nil
	case "list_stickers", "find_sticker", "create_sticker":
		if name == "create_sticker" {
			stickerName := toText(args[0])
			tags := "sticker"
			if len(args) > 2 {
				tags = toText(args[2])
			}
			file, err := localFileRecord("local_file",
				[]interface{}{args[1]})
			if err != nil {
				return nil, true, err
			}
			record := obj(file)
			full, _, err := safeLocalPath(str(record, "path"))
			if err != nil {
				return nil, true, err
			}
			data, err := os.ReadFile(full)
			if err != nil {
				return nil, true, err
			}
			raw, err := c.restMultipart("POST",
				guildPath+"/stickers",
				map[string]interface{}{
					"name": stickerName, "tags": tags,
					"description": stickerName},
				[]attachmentFile{{
					filename: attachmentFilename(record),
					data:     data}})
			if err != nil {
				return nil, true, err
			}
			return genericRecord(raw, stickerName), true, nil
		}
		value, err := c.restRecords(guildPath+"/stickers",
			func(raw map[string]interface{}) interface{} {
				return genericRecord(raw, str(raw, "name"))
			})
		if err != nil || name == "list_stickers" {
			return value, true, err
		}
		return findRecord(listOf(value),
			argID(args[len(args)-1])), true, nil
	case "list_soundboard_sounds", "find_soundboard_sound",
		"create_soundboard_sound":
		if name == "create_soundboard_sound" {
			soundName := toText(args[0])
			sound, err := imageDataURI(args[1])
			if err != nil {
				return nil, true, err
			}
			body := map[string]interface{}{
				"name": soundName, "sound": sound}
			if opt["volume"] != nil {
				body["volume"] = toNumber(opt["volume"])
			}
			raw, err := c.restJSON("POST",
				guildPath+"/soundboard-sounds", body)
			if err != nil {
				return nil, true, err
			}
			return genericRecord(raw, soundName), true, nil
		}
		raw, err := c.restJSON("GET",
			guildPath+"/soundboard-sounds", nil)
		if err != nil {
			return nil, true, err
		}
		records := []interface{}{}
		for _, row := range list(raw, "items") {
			records = append(records,
				genericRecord(obj(row), str(obj(row), "name")))
		}
		if name == "list_soundboard_sounds" {
			return &listValue{items: records}, true, nil
		}
		return findRecord(records, argID(args[len(args)-1])), true, nil
	case "reaction_users", "list_reaction_users":
		messageID := ""
		emoji := ""
		if len(args) > 0 {
			messageID = argID(args[0])
		}
		if len(args) > 1 {
			emoji = toText(args[1])
			if m := obj(args[1]); m != nil {
				if str(m, "id") != "" {
					emoji = str(m, "name") + ":" + str(m, "id")
				} else {
					emoji = str(m, "name")
				}
			}
		}
		if exec != nil && messageID == "" {
			messageID = exec.messageID
		}
		value, err := c.restRecords(
			channelPath+"/messages/"+url.PathEscape(messageID)+
				"/reactions/"+url.PathEscape(emoji)+"?limit=100",
			func(raw map[string]interface{}) interface{} {
				return userObject(raw)
			})
		return value, true, err
	}
	return nil, false, nil
}

// 💡 色指定をDiscordの数値へ変換する
func parseColor(v interface{}) int {
	if n, ok := v.(float64); ok {
		return int(n) & 0xffffff
	}
	text := strings.TrimPrefix(toText(v), "#")
	parsed, err := strconv.ParseInt(text, 16, 64)
	if err != nil {
		return 0
	}
	return int(parsed) & 0xffffff
}

// 💡 権限名リストをビット文字列へ変換する
func permissionBitsText(v interface{}) string {
	if text, ok := v.(string); ok {
		if _, err := strconv.ParseUint(text, 10, 64); err == nil {
			return text
		}
	}
	var bits uint64
	for _, item := range listOf(v) {
		if bit, ok := permissionBits[toText(item)]; ok {
			bits |= 1 << bit
		}
	}
	return strconv.FormatUint(bits, 10)
}

// 💡 メッセージをまとめて削除する（14日制限は個別削除へ）
func (c *discordClient) purgeMessages(channelID string,
	limit int, opt map[string]interface{}) error {
	if limit <= 0 {
		limit = 50
	}
	if limit > 100 {
		limit = 100
	}
	rows, err := c.restList("GET",
		"/channels/"+url.PathEscape(channelID)+
			"/messages?limit="+strconv.Itoa(limit), nil)
	if err != nil {
		return err
	}
	ids := []interface{}{}
	cutoff := time.Now().Add(-14 * 24 * time.Hour)
	for _, row := range rows {
		raw := obj(row)
		if opt["user"] != nil &&
			str(obj(raw["author"]), "id") != argID(opt["user"]) {
			continue
		}
		if opt["contains"] != nil && !strings.Contains(
			str(raw, "content"), toText(opt["contains"])) {
			continue
		}
		created, _ := time.Parse(time.RFC3339, str(raw, "timestamp"))
		if !created.IsZero() && created.Before(cutoff) {
			_, _, err := c.rest("DELETE",
				"/channels/"+url.PathEscape(channelID)+
					"/messages/"+url.PathEscape(str(raw, "id")), nil)
			if err != nil {
				return err
			}
			continue
		}
		ids = append(ids, str(raw, "id"))
	}
	if len(ids) == 1 {
		_, _, err := c.rest("DELETE",
			"/channels/"+url.PathEscape(channelID)+
				"/messages/"+url.PathEscape(toText(ids[0])), nil)
		return err
	}
	if len(ids) > 1 {
		_, _, err := c.rest("POST",
			"/channels/"+url.PathEscape(channelID)+
				"/messages/bulk-delete",
			map[string]interface{}{"messages": ids})
		return err
	}
	return nil
}

// 📌 action文の実接続実装（Discord RESTへ反映する）
func (c *discordClient) actionCall(name string, args []interface{},
	options map[string]interface{}, payload *ordered,
	context map[string]interface{}) error {
	exec := c.currentExec
	if exec == nil {
		exec = &execContext{}
	}
	guildID := contextGuildID(context, exec)
	channelID := contextChannelID(context, exec)
	reason := optionText(options, "reason")
	arg := func(index int) interface{} {
		if index < len(args) {
			return args[index]
		}
		return nil
	}
	id := func(index int) string { return argID(arg(index)) }
	guildPath := "/guilds/" + url.PathEscape(guildID)
	memberPath := func(userID string) string {
		return guildPath + "/members/" + url.PathEscape(userID)
	}
	channelPath := func(target string) string {
		if target == "" {
			target = channelID
		}
		return "/channels/" + url.PathEscape(target)
	}
	messagePath := func(targetChannel, messageID string) string {
		return channelPath(targetChannel) + "/messages/" +
			url.PathEscape(messageID)
	}
	do := func(method, path string, body interface{}) error {
		_, _, err := c.restReason(method, path, body, reason)
		return err
	}
	switch name {
	case "leave_guild":
		target := id(0)
		if target == "" {
			target = guildID
		}
		return do("DELETE", "/users/@me/guilds/"+
			url.PathEscape(target), nil)
	case "kick":
		return do("DELETE", memberPath(id(0)), nil)
	case "ban":
		body := map[string]interface{}{}
		if options["delete_days"] != nil {
			body["delete_message_seconds"] =
				int(toNumber(options["delete_days"]) * 86400)
		}
		return do("PUT", guildPath+"/bans/"+
			url.PathEscape(id(0)), body)
	case "unban":
		return do("DELETE", guildPath+"/bans/"+
			url.PathEscape(id(0)), nil)
	case "timeout":
		minutes := optionNumber(options, 10, "minutes")
		if options["hours"] != nil {
			minutes = toNumber(options["hours"]) * 60
		}
		if options["days"] != nil {
			minutes = toNumber(options["days"]) * 1440
		}
		until := time.Now().Add(
			time.Duration(minutes * float64(time.Minute)))
		return do("PATCH", memberPath(id(0)),
			map[string]interface{}{
				"communication_disabled_until": until.Format(time.RFC3339)})
	case "remove_timeout":
		return do("PATCH", memberPath(id(0)),
			map[string]interface{}{
				"communication_disabled_until": nil})
	case "add_role":
		return do("PUT", memberPath(id(0))+"/roles/"+
			url.PathEscape(id(1)), nil)
	case "remove_role":
		return do("DELETE", memberPath(id(0))+"/roles/"+
			url.PathEscape(id(1)), nil)
	case "set_nickname", "clear_nickname":
		nick := optionText(options, "name", "nickname")
		if len(args) > 1 {
			nick = toText(arg(1))
		}
		if name == "clear_nickname" {
			nick = ""
		}
		var value interface{} = nick
		if nick == "" {
			value = nil
		}
		return do("PATCH", memberPath(id(0)),
			map[string]interface{}{"nick": value})
	case "delete_role":
		return do("DELETE", guildPath+"/roles/"+
			url.PathEscape(id(0)), nil)
	case "edit_role":
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["color"] != nil {
			body["color"] = parseColor(options["color"])
		}
		if options["hoist"] != nil {
			body["hoist"] = options["hoist"] == true
		}
		if options["mentionable"] != nil {
			body["mentionable"] = options["mentionable"] == true
		}
		if options["permissions"] != nil {
			body["permissions"] =
				permissionBitsText(options["permissions"])
		}
		if options["position"] != nil {
			_, _, err := c.restReason("PATCH", guildPath+"/roles",
				[]interface{}{map[string]interface{}{
					"id":       id(0),
					"position": int(toNumber(options["position"]))}},
				reason)
			if err != nil {
				return err
			}
		}
		if len(body) == 0 {
			return nil
		}
		return do("PATCH", guildPath+"/roles/"+
			url.PathEscape(id(0)), body)
	case "delete_channel", "delete_thread":
		return do("DELETE", channelPath(id(0)), nil)
	case "rename_channel":
		return do("PATCH", channelPath(id(0)),
			map[string]interface{}{"name": toText(arg(1))})
	case "set_topic":
		return do("PATCH", channelPath(id(0)),
			map[string]interface{}{"topic": toText(arg(1))})
	case "edit_channel":
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["topic"] != nil {
			body["topic"] = toText(options["topic"])
		}
		if options["slowmode"] != nil {
			body["rate_limit_per_user"] =
				int(toNumber(options["slowmode"]))
		}
		if options["nsfw"] != nil {
			body["nsfw"] = options["nsfw"] == true
		}
		if options["category"] != nil {
			body["parent_id"] = argID(options["category"])
		}
		if options["position"] != nil {
			body["position"] = int(toNumber(options["position"]))
		}
		return do("PATCH", channelPath(id(0)), body)
	case "set_channel_overwrite", "edit_channel_overwrite":
		targetChannel := channelID
		targetID := id(0)
		if len(args) >= 2 {
			targetChannel = id(0)
			targetID = id(1)
		}
		body := map[string]interface{}{
			"type":  int(optionNumber(options, 0, "type")),
			"allow": permissionBitsText(options["allow"]),
			"deny":  permissionBitsText(options["deny"]),
		}
		return do("PUT", channelPath(targetChannel)+
			"/permissions/"+url.PathEscape(targetID), body)
	case "clear_channel_overwrite":
		targetChannel := channelID
		targetID := id(0)
		if len(args) >= 2 {
			targetChannel = id(0)
			targetID = id(1)
		}
		return do("DELETE", channelPath(targetChannel)+
			"/permissions/"+url.PathEscape(targetID), nil)
	case "sync_channel_permissions", "lock_channel", "unlock_channel":
		targetChannel := id(0)
		if targetChannel == "" {
			targetChannel = channelID
		}
		raw, err := c.restJSON("GET", channelPath(targetChannel), nil)
		if err != nil {
			return err
		}
		if name == "sync_channel_permissions" {
			parentID := str(raw, "parent_id")
			if parentID == "" {
				return fmt.Errorf("親カテゴリがありません。")
			}
			parent, err := c.restJSON("GET",
				channelPath(parentID), nil)
			if err != nil {
				return err
			}
			return do("PATCH", channelPath(targetChannel),
				map[string]interface{}{
					"permission_overwrites": parent["permission_overwrites"]})
		}
		overwrites := list(raw, "permission_overwrites")
		found := false
		for _, ov := range overwrites {
			o := obj(ov)
			if str(o, "id") == guildID {
				found = true
				allow, _ := strconv.ParseUint(str(o, "allow"), 10, 64)
				deny, _ := strconv.ParseUint(str(o, "deny"), 10, 64)
				bit := uint64(1) << permissionBits["send_messages"]
				if name == "lock_channel" {
					deny |= bit
					allow &^= bit
				} else {
					deny &^= bit
				}
				o["allow"] = strconv.FormatUint(allow, 10)
				o["deny"] = strconv.FormatUint(deny, 10)
				o["type"] = float64(0)
			}
		}
		if !found {
			deny := uint64(0)
			if name == "lock_channel" {
				deny = 1 << permissionBits["send_messages"]
			}
			overwrites = append(overwrites, map[string]interface{}{
				"id": guildID, "type": 0, "allow": "0",
				"deny": strconv.FormatUint(deny, 10)})
		}
		return do("PATCH", channelPath(targetChannel),
			map[string]interface{}{
				"permission_overwrites": overwrites})
	case "pin":
		return do("PUT", channelPath(channelID)+"/pins/"+
			url.PathEscape(id(0)), nil)
	case "unpin":
		return do("DELETE", channelPath(channelID)+"/pins/"+
			url.PathEscape(id(0)), nil)
	case "delete_message":
		return do("DELETE", messagePath(channelID, id(0)), nil)
	case "end_poll":
		_, err := c.restJSON("POST",
			messagePath(channelID, id(0))+"/polls/expire", nil)
		return err
	case "add_reaction":
		emoji := reactionEmoji(arg(1))
		return do("PUT", messagePath(channelID, id(0))+
			"/reactions/"+url.PathEscape(emoji)+"/@me", nil)
	case "remove_reaction":
		emoji := reactionEmoji(arg(1))
		return do("DELETE", messagePath(channelID, id(0))+
			"/reactions/"+url.PathEscape(emoji)+"/@me", nil)
	case "remove_user_reaction":
		emoji := reactionEmoji(arg(2))
		return do("DELETE", messagePath(channelID, id(0))+
			"/reactions/"+url.PathEscape(emoji)+"/"+
			url.PathEscape(id(1)), nil)
	case "clear_reaction":
		emoji := reactionEmoji(arg(1))
		return do("DELETE", messagePath(channelID, id(0))+
			"/reactions/"+url.PathEscape(emoji), nil)
	case "clear_reactions":
		return do("DELETE", messagePath(channelID, id(0))+
			"/reactions", nil)
	case "crosspost":
		_, err := c.restJSON("POST",
			messagePath(channelID, id(0))+"/crosspost", nil)
		return err
	case "send_dm":
		raw, err := c.restJSON("POST", "/users/@me/channels",
			map[string]interface{}{"recipient_id": id(0)})
		if err != nil {
			return err
		}
		action := newOrdered("kind", "send",
			"text", payloadText(payload), "payload", payload,
			"embeds", payloadField(payload, "embeds"),
			"buttons", payloadField(payload, "buttons"),
			"selects", payloadField(payload, "selects"),
			"poll", payloadField(payload, "poll"),
			"pages", payloadField(payload, "pages"),
			"channel", str(raw, "id"))
		_, _, err = c.executeMessageAction(action, exec, "send")
		return err
	case "send_sticker":
		body := map[string]interface{}{
			"sticker_ids": []interface{}{id(0)},
			"allowed_mentions": map[string]interface{}{
				"parse": []interface{}{}}}
		if payload != nil && payload.get("content") != nil {
			body["content"] = toText(payload.get("content"))
		}
		_, err := c.restJSON("POST",
			channelPath(channelID)+"/messages", body)
		return err
	case "set_presence":
		if c.presenceSender == nil {
			return fmt.Errorf(
				"Gatewayへ接続していないためpresenceを変更できません。")
		}
		status := "online"
		activity := ""
		text := ""
		if len(args) > 0 {
			status = toText(arg(0))
		}
		if len(args) > 1 {
			activity = toText(arg(1))
		}
		if len(args) > 2 {
			text = toText(arg(2))
		}
		types := map[string]int{"playing": 0, "streaming": 1,
			"listening": 2, "watching": 3, "competing": 5,
			"custom": 4}
		activities := []interface{}{}
		if text != "" && activity != "none" {
			item := map[string]interface{}{
				"name": text, "type": types[activity]}
			if activity == "custom" {
				item["name"] = "Custom Status"
				item["state"] = text
			}
			if options["url"] != nil {
				item["url"] = toText(options["url"])
			}
			activities = append(activities, item)
		}
		return c.presenceSender(map[string]interface{}{
			"op": 3,
			"d": map[string]interface{}{
				"since": nil, "status": status,
				"activities": activities, "afk": false}})
	case "delete_invite":
		return do("DELETE", "/invites/"+url.PathEscape(id(0)), nil)
	case "delete_webhook":
		return do("DELETE", "/webhooks/"+url.PathEscape(id(0)), nil)
	case "edit_webhook":
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["channel"] != nil {
			body["channel_id"] = argID(options["channel"])
		}
		return do("PATCH", "/webhooks/"+url.PathEscape(id(0)), body)
	case "send_webhook":
		webhookID := id(0)
		token := optionText(options, "token")
		if m := obj(arg(0)); m != nil {
			token = str(m, "token")
		}
		if token == "" {
			return fmt.Errorf(
				"send_webhook にはWebhookトークンが必要です。")
		}
		body := map[string]interface{}{
			"content": payloadText(payload),
			"allowed_mentions": map[string]interface{}{
				"parse": []interface{}{}}}
		if options["username"] != nil {
			body["username"] = toText(options["username"])
		}
		if options["avatar_url"] != nil {
			body["avatar_url"] = toText(options["avatar_url"])
		}
		_, _, err := c.rest("POST",
			"/webhooks/"+url.PathEscape(webhookID)+"/"+
				url.PathEscape(token)+"?wait=true", body)
		return err
	case "join_thread":
		return do("PUT", channelPath(id(0))+"/thread-members/@me", nil)
	case "leave_thread":
		return do("DELETE", channelPath(id(0))+"/thread-members/@me", nil)
	case "add_thread_member":
		return do("PUT", channelPath(id(0))+"/thread-members/"+
			url.PathEscape(id(1)), nil)
	case "remove_thread_member":
		return do("DELETE", channelPath(id(0))+"/thread-members/"+
			url.PathEscape(id(1)), nil)
	case "archive_thread", "unarchive_thread", "lock_thread",
		"unlock_thread", "edit_thread":
		body := map[string]interface{}{}
		switch name {
		case "archive_thread":
			body["archived"] = true
		case "unarchive_thread":
			body["archived"] = false
		case "lock_thread":
			body["locked"] = true
		case "unlock_thread":
			body["locked"] = false
		}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["archived"] != nil {
			body["archived"] = options["archived"] == true
		}
		if options["locked"] != nil {
			body["locked"] = options["locked"] == true
		}
		if options["invitable"] != nil {
			body["invitable"] = options["invitable"] == true
		}
		if options["auto_archive_minutes"] != nil {
			body["auto_archive_duration"] =
				int(toNumber(options["auto_archive_minutes"]))
		}
		return do("PATCH", channelPath(id(0)), body)
	case "add_thread_tags", "remove_thread_tags", "set_thread_tags":
		threadID := id(0)
		raw, err := c.restJSON("GET", channelPath(threadID), nil)
		if err != nil {
			return err
		}
		current := map[string]bool{}
		for _, tag := range list(raw, "applied_tags") {
			current[toText(tag)] = true
		}
		var wanted []interface{}
		if len(args) > 1 {
			wanted = listOf(arg(1))
			if len(wanted) == 0 && arg(1) != nil {
				wanted = []interface{}{arg(1)}
			}
		}
		if name == "set_thread_tags" {
			current = map[string]bool{}
		}
		for _, tag := range wanted {
			if name == "remove_thread_tags" {
				delete(current, argID(tag))
			} else {
				current[argID(tag)] = true
			}
		}
		tags := []interface{}{}
		for tag := range current {
			tags = append(tags, tag)
		}
		sort.Slice(tags, func(i, j int) bool {
			return toText(tags[i]) < toText(tags[j])
		})
		return do("PATCH", channelPath(threadID),
			map[string]interface{}{"applied_tags": tags})
	case "edit_stage", "end_stage":
		if name == "end_stage" {
			return do("DELETE", "/stage-instances/"+
				url.PathEscape(channelID), nil)
		}
		body := map[string]interface{}{}
		if options["topic"] != nil {
			body["topic"] = toText(options["topic"])
		}
		if len(args) > 0 {
			body["topic"] = toText(arg(0))
		}
		return do("PATCH", "/stage-instances/"+
			url.PathEscape(channelID), body)
	case "invite_speaker", "move_to_audience":
		body := map[string]interface{}{"channel_id": channelID}
		if name == "invite_speaker" {
			body["suppress"] = false
		} else {
			body["suppress"] = true
		}
		return do("PATCH", memberPath(id(0))+"/voice", body)
	case "edit_scheduled_event", "delete_scheduled_event",
		"start_scheduled_event", "end_scheduled_event",
		"cancel_scheduled_event":
		path := guildPath + "/scheduled-events/" +
			url.PathEscape(id(0))
		if name == "delete_scheduled_event" ||
			name == "cancel_scheduled_event" {
			return do("DELETE", path, nil)
		}
		body := map[string]interface{}{}
		switch name {
		case "start_scheduled_event":
			body["status"] = 2
		case "end_scheduled_event":
			body["status"] = 3
		default:
			if options["name"] != nil {
				body["name"] = toText(options["name"])
			}
			if options["description"] != nil {
				body["description"] = toText(options["description"])
			}
			if options["start_at"] != nil {
				body["scheduled_start_time"] =
					toText(options["start_at"])
			}
			if options["end_at"] != nil {
				body["scheduled_end_time"] = toText(options["end_at"])
			}
			if options["location"] != nil {
				body["entity_metadata"] = map[string]interface{}{
					"location": toText(options["location"])}
			}
		}
		return do("PATCH", path, body)
	case "edit_automod_rule", "delete_automod_rule":
		path := guildPath + "/auto-moderation/rules/" +
			url.PathEscape(id(0))
		if name == "delete_automod_rule" {
			return do("DELETE", path, nil)
		}
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["enabled"] != nil {
			body["enabled"] = options["enabled"] == true
		}
		if options["keywords"] != nil {
			keywords := []interface{}{}
			for _, keyword := range listOf(options["keywords"]) {
				keywords = append(keywords, toText(keyword))
			}
			body["trigger_metadata"] = map[string]interface{}{
				"keyword_filter": keywords}
		}
		return do("PATCH", path, body)
	case "edit_guild":
		body := map[string]interface{}{}
		for _, key := range []string{
			"name", "description", "preferred_locale"} {
			if options[key] != nil {
				body[key] = toText(options[key])
			}
		}
		return do("PATCH", guildPath, body)
	case "edit_emoji", "delete_emoji":
		path := guildPath + "/emojis/" + url.PathEscape(id(0))
		if name == "delete_emoji" {
			return do("DELETE", path, nil)
		}
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		return do("PATCH", path, body)
	case "edit_forum_tag", "delete_forum_tag":
		raw, err := c.restJSON("GET", channelPath(channelID), nil)
		if err != nil {
			return err
		}
		tags := []interface{}{}
		for _, row := range list(raw, "available_tags") {
			tag := obj(row)
			if str(tag, "id") == id(0) {
				if name == "delete_forum_tag" {
					continue
				}
				if options["name"] != nil {
					tag["name"] = toText(options["name"])
				}
			}
			tags = append(tags, tag)
		}
		return do("PATCH", channelPath(channelID),
			map[string]interface{}{"available_tags": tags})
	case "edit_sticker", "delete_sticker":
		path := guildPath + "/stickers/" + url.PathEscape(id(0))
		if name == "delete_sticker" {
			return do("DELETE", path, nil)
		}
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["description"] != nil {
			body["description"] = toText(options["description"])
		}
		if options["tags"] != nil {
			body["tags"] = toText(options["tags"])
		}
		return do("PATCH", path, body)
	case "edit_soundboard_sound", "delete_soundboard_sound",
		"play_soundboard_sound":
		if name == "play_soundboard_sound" {
			body := map[string]interface{}{
				"sound_id": id(0)}
			if guildID != "" {
				body["source_guild_id"] = guildID
			}
			return do("POST", channelPath(channelID)+
				"/send-soundboard-sound", body)
		}
		path := guildPath + "/soundboard-sounds/" +
			url.PathEscape(id(0))
		if name == "delete_soundboard_sound" {
			return do("DELETE", path, nil)
		}
		body := map[string]interface{}{}
		if options["name"] != nil {
			body["name"] = toText(options["name"])
		}
		if options["volume"] != nil {
			body["volume"] = toNumber(options["volume"])
		}
		return do("PATCH", path, body)
	case "mute_member", "unmute_member", "deafen_member",
		"undeafen_member", "move_member", "disconnect_member":
		body := map[string]interface{}{}
		switch name {
		case "mute_member":
			body["mute"] = true
		case "unmute_member":
			body["mute"] = false
		case "deafen_member":
			body["deaf"] = true
		case "undeafen_member":
			body["deaf"] = false
		case "move_member":
			body["channel_id"] = id(1)
		case "disconnect_member":
			body["channel_id"] = nil
		}
		return do("PATCH", memberPath(id(0)), body)
	case "purge_messages":
		limit := 50
		if len(args) > 0 {
			if n := int(toNumber(arg(0))); n > 0 {
				limit = n
			}
		}
		return c.purgeMessages(channelID, limit, options)
	case "join_voice", "leave_voice", "play", "speak",
		"pause_playback", "resume_playback", "stop_playback",
		"start_recording", "stop_recording":
		// 💡 音声操作はVMが正規形へそろえて委譲する。
		// 💡 ここへ来た場合は正規化してから委譲する
		var bot map[string]interface{}
		if c.ir != nil {
			bot = c.ir.Bot
		}
		results, err := normalizeVoiceAction(
			name, guildID, args, options, bot,
			map[string]string{"SABA_TTS_MAX_CHARS": os.Getenv(
				"SABA_TTS_MAX_CHARS")},
			map[string]interface{}{"id": channelID}, 0)
		if err != nil {
			return err
		}
		for _, result := range results {
			if toText(result.record.get("kind")) == "send" {
				if _, err := c.executeMessage(
					result.record); err != nil {
					return err
				}
				continue
			}
			data, err := delegateVoiceAction(
				result.record, nil, nil)
			if err != nil {
				return err
			}
			c.vm.updateVoiceStatus(guildID, data["status"])
		}
		return nil
	}
	return fmt.Errorf(
		"action %s はこの実行系の実接続では未対応です。"+
			"Python版ではそのまま実行できます。", name)
}

// 💡 payload本文を取り出す
func payloadText(payload *ordered) string {
	if payload == nil {
		return ""
	}
	return toText(payload.get("content"))
}

// 💡 payload項目を取り出す
func payloadField(payload *ordered, key string) interface{} {
	if payload == nil {
		return []interface{}{}
	}
	if value := payload.get(key); value != nil {
		return value
	}
	return []interface{}{}
}

// 💡 リアクション絵文字をAPI形式にする
func reactionEmoji(v interface{}) string {
	if m := obj(v); m != nil {
		if str(m, "id") != "" {
			return str(m, "name") + ":" + str(m, "id")
		}
		return str(m, "name")
	}
	return toText(v)
}
