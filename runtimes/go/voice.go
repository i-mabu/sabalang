// 📌 音声操作（共通音声サイドカーへ委譲する）
// 💡 正規形の正本は VOICE_SIDECAR.md と Python参照実装
// 💡 src/sabalang/voice_spec.py。dry-run記録は
// 💡 {kind,name,guild_id,channel_id,args,options}、実接続の
// 💡 委譲本文は kind を除いた同じ形を POST /v1/voice へ送る
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"math"
	"net/http"
	"net/url"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"
)

// 💡 音声操作の一覧（全実行系で共通）
var voiceActions = []string{
	"join_voice", "leave_voice", "play", "speak",
	"pause_playback", "resume_playback", "stop_playback",
	"start_recording", "stop_recording",
	"start_video", "stop_video",
}

// 💡 音声系の組み込み（式として使う）
var voiceBuiltins = []string{
	"tts_speakers", "transcribe_file", "delete_recording",
}

// 💡 操作ごとの許可オプション（正規形のフィールド順）
var voiceOptionOrder = map[string][]string{
	"join_voice":      {"listen", "reason"},
	"leave_voice":     {},
	"play":            {"volume", "loop"},
	"speak":           {"speaker", "rate", "volume"},
	"pause_playback":  {},
	"resume_playback": {},
	"stop_playback":   {},
	"start_recording": {
		"consent_notice", "notice_channel_id", "max_seconds",
		"language", "transcribe", "keep_recording"},
	"stop_recording": {"transcribe", "keep_recording"},
	"start_video":    {"loop"},
	"stop_video":     {},
}

var audioExtensions = []string{
	".mp3", ".wav", ".ogg", ".opus", ".m4a", ".flac", ".webm"}
var videoExtensions = []string{".mp4", ".mov", ".webm", ".mkv"}

// 💡 映像送信を持たないサイドカーの明示エラー（全実行系共通）
const videoUnsupportedError = "映像配信はこの音声サイドカーでは" +
	"使えません。Rust単体版の saba-rust voice-sidecar を" +
	"起動してください。"

var blockedExtensions = []string{
	".exe", ".dll", ".bat", ".cmd", ".sh", ".ps1", ".msi",
	".com", ".scr", ".jar", ".app", ".dmg", ".vbs", ".js",
	".html", ".htm"}

const voiceQueueLimit = 20

// 💡 音声操作かどうかを判定する
func isVoiceAction(name string) bool {
	for _, known := range voiceActions {
		if known == name {
			return true
		}
	}
	return false
}

// 💡 音声系組み込みかどうかを判定する
func isVoiceBuiltin(name string) bool {
	for _, known := range voiceBuiltins {
		if known == name {
			return true
		}
	}
	return false
}

// 💡 bot宣言のvoice_recordingが有効かどうか
func voiceRecordingEnabled(bot map[string]interface{}) bool {
	if bot["voice_recording"] == true {
		return true
	}
	nested := obj(bot["voice_recording"])
	return nested != nil && nested["enabled"] == true
}

// 💡 チャンネル値からIDを取り出す
func voiceChannelIDOf(value interface{}) string {
	if record := obj(value); record != nil {
		return toText(record["id"])
	}
	if text, ok := value.(string); ok {
		return text
	}
	return ""
}

// 💡 メンバーの要約（VC参加者一覧用）
func memberSummary(value interface{}) *ordered {
	record := obj(value)
	name := ""
	if record != nil {
		name = toText(record["name"])
		if name == "" {
			name = toText(record["display_name"])
		}
	}
	var id interface{} = ""
	var bot interface{} = false
	if record != nil {
		id = toText(record["id"])
		bot = record["bot"] == true
	}
	return newOrdered("id", id, "name", name, "bot", bot)
}

// 💡 チャンネルの要約（状態表示用）
func channelSummary(value interface{}) interface{} {
	if value == nil {
		return nil
	}
	record := obj(value)
	id, name, channelType := "", "", "voice"
	var members []interface{}
	if record != nil {
		id = toText(record["id"])
		name = toText(record["name"])
		if text := toText(record["type"]); text != "" {
			channelType = text
		}
		for _, member := range listOf(record["members"]) {
			members = append(members, memberSummary(member))
		}
	}
	if members == nil {
		members = []interface{}{}
	}
	return newOrdered(
		"id", id, "name", name, "type", channelType,
		"members", members)
}

var voiceStatusKeys = []string{
	"connected", "playing", "paused", "channel", "queue_count",
	"current", "recording", "transcribing", "listening",
	"streaming", "stream",
}

// 📌 音声状態の初期値（voice.connected 等の正規形）
func initialVoiceStatus() *ordered {
	status := newOrderedCap(len(voiceStatusKeys))
	status.set("connected", false)
	status.set("playing", false)
	status.set("paused", false)
	status.set("channel", nil)
	status.set("queue_count", float64(0))
	status.set("current", "")
	status.set("recording", false)
	status.set("transcribing", false)
	status.set("listening", false)
	status.set("streaming", false)
	status.set("stream", "")
	return status
}

// 💡 正規アクション1件を音声状態の写しへ反映する
func applyVoiceAction(status *ordered, queue *[]string,
	action *ordered, channel interface{}) {
	name := toText(action.get("name"))
	options := obj(action.get("options"))
	switch name {
	case "join_voice":
		listen := options["listen"] == true
		if status.get("connected") == true &&
			(status.get("listening") == true) != listen {
			// 💡 受信有無の切替は入り直しになるため再生は破棄する
			*queue = []string{}
			status.set("current", "")
			status.set("paused", false)
		}
		status.set("connected", true)
		status.set("listening", listen)
		if channel != nil {
			status.set("channel", channelSummary(channel))
		} else if status.get("channel") == nil {
			status.set("channel", newOrdered(
				"id", toText(action.get("channel_id")),
				"name", "", "type", "voice",
				"members", []interface{}{}))
		} else if current := obj(status.get("channel")); current != nil {
			if orderedChannel, ok :=
				status.get("channel").(*ordered); ok {
				orderedChannel.set(
					"id", toText(action.get("channel_id")))
			} else {
				current["id"] = toText(action.get("channel_id"))
			}
		}
	case "leave_voice":
		*queue = []string{}
		fresh := initialVoiceStatus()
		for _, key := range fresh.keys {
			status.set(key, fresh.get(key))
		}
	case "play", "speak":
		args := listOf(action.get("args"))
		title := ""
		if len(args) > 0 {
			title = toText(args[0])
		}
		if toText(status.get("current")) == "" {
			status.set("current", title)
		} else {
			*queue = append(*queue, title)
		}
	case "pause_playback":
		if toText(status.get("current")) != "" {
			status.set("paused", true)
		}
	case "resume_playback":
		status.set("paused", false)
	case "stop_playback":
		*queue = []string{}
		status.set("current", "")
		status.set("paused", false)
	case "start_recording":
		status.set("recording", true)
	case "stop_recording":
		status.set("recording", false)
		status.set("transcribing", false)
	case "start_video":
		args := listOf(action.get("args"))
		stream := ""
		if len(args) > 0 {
			stream = toText(args[0])
		}
		status.set("streaming", true)
		status.set("stream", stream)
	case "stop_video":
		status.set("streaming", false)
		status.set("stream", "")
	}
	status.set("queue_count", float64(len(*queue)))
	status.set("playing",
		toText(status.get("current")) != "" &&
			status.get("paused") != true)
}

var (
	customEmojiPattern = regexp.MustCompile(
		`<a?:([A-Za-z0-9_]+):\d+>`)
	mentionPattern = regexp.MustCompile(
		`<@[!&]?\d+>|<#\d+>`)
	urlPattern      = regexp.MustCompile(`https?://\S+`)
	roleMentionPat  = regexp.MustCompile(`<@&(\d+)>`)
	languagePattern = regexp.MustCompile(
		`^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?$`)
)

// 💡 読み上げ用テキスト整形（本体実行系と共通）
func cleanSpeechText(text string) string {
	text = customEmojiPattern.ReplaceAllString(text, "$1")
	text = mentionPattern.ReplaceAllString(text, "メンション")
	text = urlPattern.ReplaceAllString(text, "リンク")
	text = strings.ReplaceAll(text, "@everyone", "全員")
	text = strings.ReplaceAll(text, "@here", "ここにいる人")
	return strings.Join(strings.Fields(text), " ")
}

// 💡 メンション無効化（ゼロ幅文字を挿入する）
func sanitizeMentions(text string) string {
	if !strings.Contains(text, "@") {
		return text
	}
	text = strings.ReplaceAll(
		text, "@everyone", "@\u200beveryone")
	text = strings.ReplaceAll(text, "@here", "@\u200bhere")
	return roleMentionPat.ReplaceAllString(
		text, "<@\u200b&$1>")
}

// 💡 文字数（Pythonのlenと同じコードポイント数）
func charLength(text string) int {
	return utf8.RuneCountInString(text)
}

func charSlice(text string, start, end int) string {
	runes := []rune(text)
	if end < 0 || end > len(runes) {
		end = len(runes)
	}
	if start > end {
		start = end
	}
	return string(runes[start:end])
}

// 💡 読み上げの分割（句読点・空白の位置を優先する）
func splitSpeech(text string, limit int) []string {
	if charLength(text) <= limit {
		if text == "" {
			return []string{}
		}
		return []string{text}
	}
	var chunks []string
	rest := text
	for charLength(rest) > limit {
		window := []rune(charSlice(rest, 0, limit))
		cut := -1
		for _, mark := range []rune{
			'。', '！', '？', '!', '?', '、', ' ', '\n'} {
			for i := len(window) - 1; i >= 0; i-- {
				if window[i] == mark {
					if i > cut {
						cut = i
					}
					break
				}
			}
		}
		if cut < limit/3 {
			cut = limit - 1
		}
		chunks = append(chunks,
			strings.TrimSpace(charSlice(rest, 0, cut+1)))
		rest = strings.TrimSpace(charSlice(rest, cut+1, -1))
	}
	if rest != "" {
		chunks = append(chunks, rest)
	}
	out := []string{}
	for _, chunk := range chunks {
		if chunk != "" {
			out = append(out, chunk)
		}
	}
	return out
}

// 💡 数値として読めるか（真偽値は数値にしない）
func voiceNumber(value interface{}) (float64, bool) {
	switch number := value.(type) {
	case float64:
		return number, !math.IsNaN(number) &&
			!math.IsInf(number, 0)
	case int:
		return float64(number), true
	case int64:
		return float64(number), true
	case json.Number:
		parsed, err := number.Float64()
		return parsed, err == nil
	}
	return 0, false
}

// 💡 play のパス検査（本体実行系と同じエラー文）
func checkAudioPath(text string) error {
	if strings.Contains(text, "://") ||
		strings.HasPrefix(text, "http:") ||
		strings.HasPrefix(text, "https:") {
		return fmt.Errorf(
			"play ではURLを再生できません。Botフォルダへ置いた" +
				"音声ファイルの相対パスを指定してください。")
	}
	hasParent := false
	for _, segment := range strings.Split(
		strings.ReplaceAll(text, "\\", "/"), "/") {
		if segment == ".." {
			hasParent = true
		}
	}
	if text == "" || strings.HasPrefix(text, "/") ||
		strings.HasPrefix(text, "~") || hasParent {
		return fmt.Errorf(
			"play のパスはBotフォルダ内の相対パスにしてください" +
				"（例: audio/chime.mp3）。")
	}
	suffix := ""
	if strings.Contains(text, ".") {
		parts := strings.Split(text, ".")
		suffix = "." + strings.ToLower(parts[len(parts)-1])
	}
	for _, extension := range audioExtensions {
		if extension == suffix {
			return nil
		}
	}
	return fmt.Errorf(
		"play できるのは mp3、wav、ogg、opus、m4a、flac、" +
			"webm ファイルです。")
}

// 💡 start_video のパス検査（playと同じ安全側の決め）
func checkVideoPath(text string) error {
	if strings.Contains(text, "://") ||
		strings.HasPrefix(text, "http:") ||
		strings.HasPrefix(text, "https:") {
		return fmt.Errorf(
			"start_video ではURLを配信できません。Botフォルダへ" +
				"置いた動画ファイルの相対パスを指定してください。")
	}
	hasParent := false
	for _, segment := range strings.Split(
		strings.ReplaceAll(text, "\\", "/"), "/") {
		if segment == ".." {
			hasParent = true
		}
	}
	if text == "" || strings.HasPrefix(text, "/") ||
		strings.HasPrefix(text, "~") || hasParent {
		return fmt.Errorf(
			"start_video のパスはBotフォルダ内の相対パスに" +
				"してください（例: video/clip.mp4）。")
	}
	suffix := ""
	if strings.Contains(text, ".") {
		parts := strings.Split(text, ".")
		suffix = "." + strings.ToLower(parts[len(parts)-1])
	}
	for _, extension := range videoExtensions {
		if extension == suffix {
			return nil
		}
	}
	return fmt.Errorf(
		"start_video できるのは mp4、mov、webm、mkv " +
			"ファイルです。")
}

// 💡 speak の上限（bot宣言 speech と SABA_TTS_MAX_CHARS）
func speechLimit(bot map[string]interface{},
	environ map[string]string) (int, error) {
	limit := 200
	if value, ok := voiceNumber(bot["speech_max_chars"]); ok &&
		1 <= int(value) && int(value) <= 2000 {
		limit = int(value)
	}
	raw := strings.TrimSpace(environ["SABA_TTS_MAX_CHARS"])
	if raw != "" {
		value, err := strconv.Atoi(raw)
		if err != nil {
			return 0, fmt.Errorf(
				"環境変数 SABA_TTS_MAX_CHARS は整数に" +
					"してください。")
		}
		if value < 1 || value > 2000 {
			return 0, fmt.Errorf(
				"環境変数 SABA_TTS_MAX_CHARS は1〜2000に" +
					"してください。")
		}
		limit = value
	}
	return limit, nil
}

// 💡 言語コードの検査
func checkLanguage(language string) error {
	if language != "" && !languagePattern.MatchString(language) {
		return fmt.Errorf(
			"文字起こしの language は \"ja\" のような" +
				"言語コードにしてください。")
	}
	return nil
}

// 💡 正規化結果（join_voiceの参加先レコードを添える）
type voiceActionResult struct {
	record  *ordered
	channel interface{}
}

// 📌 音声操作を正規アクション列へそろえる
// 💡 speak分割と告知送信は複数アクションへ展開する
func normalizeVoiceAction(name, guildID string,
	args []interface{}, options map[string]interface{},
	bot map[string]interface{}, environ map[string]string,
	noticeChannel interface{},
	queueCount int) ([]voiceActionResult, error) {
	if options == nil {
		options = map[string]interface{}{}
	}
	if bot == nil {
		bot = map[string]interface{}{}
	}
	if !isVoiceAction(name) {
		return nil, fmt.Errorf(
			"音声操作に対応していません: %s", name)
	}
	inputAllowed := map[string]bool{}
	for _, key := range voiceOptionOrder[name] {
		inputAllowed[key] = true
	}
	if name == "start_recording" {
		inputAllowed["notice_channel"] = true
	}
	keys := make([]string, 0, len(options))
	for key := range options {
		keys = append(keys, key)
	}
	sort.Strings(keys)
	for _, key := range keys {
		if !inputAllowed[key] {
			allowed := make([]string, 0, len(inputAllowed))
			for known := range inputAllowed {
				allowed = append(allowed, known)
			}
			sort.Strings(allowed)
			joined := "なし"
			if len(allowed) > 0 {
				joined = strings.Join(allowed, "、")
			}
			return nil, fmt.Errorf(
				"%s に %s は書けません。使えるのは %s です。",
				name, key, joined)
		}
	}
	if guildID == "" {
		return nil, fmt.Errorf(
			"%s はサーバー内だけで使えます。", name)
	}
	if intents, exists := bot["intents"]; exists &&
		intents != nil {
		found := false
		for _, intent := range listOf(intents) {
			if toText(intent) == "guild_voice_states" {
				found = true
			}
		}
		if !found {
			return nil, fmt.Errorf(
				"%s には bot 宣言の intents に "+
					"guild_voice_states が必要です。", name)
		}
	}
	action := func(channelID interface{},
		actionArgs []interface{},
		actionOptions *ordered) voiceActionResult {
		return voiceActionResult{record: newOrdered(
			"kind", "action", "name", name,
			"guild_id", guildID, "channel_id", channelID,
			"args", actionArgs, "options", actionOptions)}
	}
	switch name {
	case "join_voice":
		var channel interface{}
		if len(args) > 0 {
			channel = args[0]
		}
		if channel == nil {
			return nil, fmt.Errorf(
				"参加先のボイスチャンネルがありません。" +
					"先にVCへ入ってから実行してください。")
		}
		record := obj(channel)
		channelType := ""
		isVoice := false
		if record != nil {
			channelType = toText(record["type"])
			isVoice = record["voice"] == true ||
				channelType == "voice" ||
				channelType == "stage_voice"
		}
		if !isVoice {
			return nil, fmt.Errorf(
				"join_voice にはボイスチャンネルが必要です。" +
					"member.voice_channel や voice_channel 型の" +
					"オプションを使ってください。")
		}
		listen := options["listen"] == true
		if listen && !voiceRecordingEnabled(bot) {
			return nil, fmt.Errorf(
				"join_voice listen には bot 宣言の " +
					"voice_recording enabled が必要です。" +
					"音声受信は明示opt-inのときだけ" +
					"有効になります。")
		}
		channelID := voiceChannelIDOf(channel)
		result := action(channelID,
			[]interface{}{channelID},
			newOrdered("listen", listen,
				"reason", toText(options["reason"])))
		result.channel = channel
		return []voiceActionResult{result}, nil
	case "leave_voice", "pause_playback", "resume_playback",
		"stop_playback", "stop_video":
		return []voiceActionResult{
			action(nil, []interface{}{}, newOrdered())}, nil
	case "start_video":
		text := ""
		if len(args) > 0 {
			text = strings.TrimSpace(toText(args[0]))
		}
		if err := checkVideoPath(text); err != nil {
			return nil, err
		}
		return []voiceActionResult{action(nil,
			[]interface{}{text},
			newOrdered("loop", options["loop"] == true))}, nil
	case "play", "speak":
		if queueCount >= voiceQueueLimit {
			return nil, fmt.Errorf(
				"再生キューがいっぱいです（%d件まで）。"+
					"stop_playback で止めるか、終わるまで"+
					"待ってください。", voiceQueueLimit)
		}
		volume := 1.0
		if raw, exists := options["volume"]; exists {
			value, ok := voiceNumber(raw)
			if !ok || value < 0 || value > 2 {
				return nil, fmt.Errorf(
					"volume は0〜2にしてください。")
			}
			volume = value
		}
		if name == "play" {
			text := ""
			if len(args) > 0 {
				text = strings.TrimSpace(toText(args[0]))
			}
			if err := checkAudioPath(text); err != nil {
				return nil, err
			}
			return []voiceActionResult{action(nil,
				[]interface{}{text},
				newOrdered("volume", volume,
					"loop", options["loop"] == true))}, nil
		}
		text := ""
		if len(args) > 0 {
			text = sanitizeMentions(
				cleanSpeechText(toText(args[0])))
		}
		if text == "" {
			return nil, fmt.Errorf("speak の文章が空です。")
		}
		rate := 1.0
		if raw, exists := options["rate"]; exists {
			value, ok := voiceNumber(raw)
			if !ok || value < 0.5 || value > 2 {
				return nil, fmt.Errorf(
					"rate は0.5〜2にしてください。")
			}
			rate = value
		}
		var speaker interface{}
		if raw, exists := options["speaker"]; exists &&
			raw != nil {
			value, ok := voiceNumber(raw)
			if !ok || value != math.Trunc(value) ||
				value < 0 || value > 10000 {
				return nil, fmt.Errorf(
					"speaker は0〜10000の整数にしてください。")
			}
			speaker = value
		}
		limit, err := speechLimit(bot, environ)
		if err != nil {
			return nil, err
		}
		onExceed := toText(bot["speech_on_exceed"])
		if onExceed == "" {
			onExceed = "error"
		}
		if charLength(text) > limit && onExceed == "error" {
			return nil, fmt.Errorf(
				"speak の文章は%d文字以内にしてください。"+
					"上限は bot 宣言の speech { max_chars 数値 } か"+
					"環境変数 SABA_TTS_MAX_CHARS で変えられ、"+
					"on_exceed split / truncate も選べます。",
				limit)
		}
		var chunks []string
		switch onExceed {
		case "truncate":
			chunks = []string{charSlice(text, 0, limit)}
		case "split":
			chunks = splitSpeech(text, limit)
		default:
			chunks = []string{text}
		}
		if queueCount+len(chunks) > voiceQueueLimit {
			return nil, fmt.Errorf(
				"再生キューがいっぱいです（%d件まで）。"+
					"stop_playback で止めるか、終わるまで"+
					"待ってください。", voiceQueueLimit)
		}
		results := []voiceActionResult{}
		for _, chunk := range chunks {
			results = append(results, action(nil,
				[]interface{}{chunk},
				newOrdered("speaker", speaker,
					"rate", rate, "volume", volume)))
		}
		return results, nil
	case "start_recording":
		if !voiceRecordingEnabled(bot) {
			return nil, fmt.Errorf(
				"start_recording には bot 宣言の " +
					"voice_recording enabled が必要です。" +
					"録音は既定で無効です。")
		}
		if _, exists := options["consent_notice"]; !exists {
			return nil, fmt.Errorf(
				"start_recording には consent_notice が必要です" +
					"（例: start_recording consent_notice " +
					"\"録音を開始します\" max_seconds 60）。" +
					"参加者への告知なしに録音はできません。")
		}
		notice := sanitizeMentions(strings.TrimSpace(
			toText(options["consent_notice"])))
		if charLength(notice) < 1 || charLength(notice) > 500 {
			return nil, fmt.Errorf(
				"consent_notice は1〜500文字にしてください。")
		}
		maxSeconds := 60.0
		if raw, exists := options["max_seconds"]; exists {
			value, ok := voiceNumber(raw)
			if !ok || value != math.Trunc(value) ||
				value < 1 || value > 600 {
				return nil, fmt.Errorf(
					"max_seconds は1〜600の整数にしてください。")
			}
			maxSeconds = value
		}
		language := strings.TrimSpace(
			toText(options["language"]))
		if err := checkLanguage(language); err != nil {
			return nil, err
		}
		target, hasTarget := options["notice_channel"]
		if !hasTarget {
			target = noticeChannel
		}
		targetID := ""
		if target == nil {
			targetID = toText(options["notice_channel_id"])
		} else {
			targetID = voiceChannelIDOf(target)
		}
		if targetID == "" {
			return nil, fmt.Errorf(
				"録音の告知先チャンネルがありません。" +
					"notice_channel で指定してください。")
		}
		// 💡 告知してから録音を始める。告知は通常送信で送る
		return []voiceActionResult{
			{record: newOrdered(
				"kind", "send", "text", notice,
				"channel", targetID)},
			action(nil, []interface{}{}, newOrdered(
				"consent_notice", notice,
				"notice_channel_id", targetID,
				"max_seconds", maxSeconds,
				"language", language,
				"transcribe", options["transcribe"] == true,
				"keep_recording",
				options["keep_recording"] == true)),
		}, nil
	default:
		// 💡 stop_recording
		return []voiceActionResult{action(nil,
			[]interface{}{}, newOrdered(
				"transcribe", options["transcribe"] == true,
				"keep_recording",
				options["keep_recording"] == true))}, nil
	}
}

// 💡 Botフォルダ内の相対パスだけを受け付ける
func validateRelativePath(text, what string) (string, error) {
	cleaned := strings.ReplaceAll(
		strings.TrimSpace(text), "\\", "/")
	if strings.Contains(cleaned, "://") ||
		strings.HasPrefix(cleaned, "http:") ||
		strings.HasPrefix(cleaned, "https:") {
		return "", fmt.Errorf(
			"%s ではURLを使えません。Botフォルダへ置いた"+
				"ファイルの相対パスを指定してください。", what)
	}
	var parts []string
	for _, part := range strings.Split(cleaned, "/") {
		if part != "" && part != "." {
			parts = append(parts, part)
		}
	}
	hasParent := false
	for _, part := range parts {
		if part == ".." {
			hasParent = true
		}
	}
	if len(parts) == 0 || strings.HasPrefix(cleaned, "/") ||
		strings.HasPrefix(cleaned, "~") || hasParent ||
		strings.Contains(parts[0], ":") {
		return "", fmt.Errorf(
			"%s のパスはBotフォルダ内の相対パスにしてください"+
				"（例: assets/cat.png）。", what)
	}
	normalized := strings.Join(parts, "/")
	base := parts[len(parts)-1]
	suffix := ""
	if strings.Contains(base, ".") {
		segments := strings.Split(base, ".")
		suffix = "." + strings.ToLower(segments[len(segments)-1])
	}
	for _, extension := range blockedExtensions {
		if extension == suffix {
			return "", fmt.Errorf(
				"%s では実行形式のファイル（%s）を"+
					"扱えません。", what, suffix)
		}
	}
	for _, extension := range audioExtensions {
		if extension == suffix {
			return normalized, nil
		}
	}
	sorted := append([]string{}, audioExtensions...)
	sort.Strings(sorted)
	return "", fmt.Errorf(
		"%s に使えるのは %s ファイルです。",
		what, strings.Join(sorted, "、"))
}

// 📌 音声系組み込みの引数を正規形へそろえる
func normalizeVoiceBuiltin(name string, args []interface{},
	bot map[string]interface{}) ([]interface{}, error) {
	if bot == nil {
		bot = map[string]interface{}{}
	}
	switch name {
	case "tts_speakers":
		if len(args) != 0 {
			return nil, fmt.Errorf(
				"tts_speakers の引数の数が正しくありません。")
		}
		return []interface{}{}, nil
	case "transcribe_file":
		if len(args) != 1 && len(args) != 2 {
			return nil, fmt.Errorf(
				"transcribe_file の引数の数が正しくありません。")
		}
		path := ""
		if record := obj(args[0]); record != nil {
			path = toText(record["path"])
			if path == "" {
				path = toText(record["filename"])
			}
		} else if text, ok := args[0].(string); ok {
			path = text
		}
		normalized, err := validateRelativePath(
			path, "transcribe_file")
		if err != nil {
			return nil, err
		}
		options := map[string]interface{}{}
		if len(args) > 1 && args[1] != nil {
			record := obj(args[1])
			if record == nil {
				return nil, fmt.Errorf(
					"transcribe_file のオプションはレコードに" +
						"してください。")
			}
			options = record
		}
		keys := make([]string, 0, len(options))
		for key := range options {
			keys = append(keys, key)
		}
		sort.Strings(keys)
		for _, key := range keys {
			if key != "language" && key != "prompt" {
				return nil, fmt.Errorf(
					"transcribe_file に %s は書けません。"+
						"使えるのは language、prompt です。", key)
			}
		}
		language := strings.TrimSpace(
			toText(options["language"]))
		if err := checkLanguage(language); err != nil {
			return nil, err
		}
		prompt := toText(options["prompt"])
		if charLength(prompt) > 2000 {
			return nil, fmt.Errorf(
				"文字起こしの prompt は2000文字までに" +
					"してください。")
		}
		return []interface{}{normalized, newOrdered(
			"language", language, "prompt", prompt)}, nil
	case "delete_recording":
		if len(args) != 1 {
			return nil, fmt.Errorf(
				"delete_recording の引数の数が正しくありません。")
		}
		if !voiceRecordingEnabled(bot) {
			return nil, fmt.Errorf(
				"delete_recording には bot 宣言の " +
					"voice_recording enabled が必要です。")
		}
		path := ""
		if record := obj(args[0]); record != nil {
			path = toText(record["path"])
		} else if text, ok := args[0].(string); ok {
			path = text
		}
		normalized, err := validateRelativePath(
			path, "delete_recording")
		if err != nil {
			return nil, err
		}
		if !strings.HasPrefix(normalized, "recordings/") {
			return nil, fmt.Errorf(
				"delete_recording できるのは recordings/ 配下の" +
					"録音だけです。")
		}
		return []interface{}{normalized}, nil
	}
	return nil, fmt.Errorf(
		"音声系の組み込みに対応していません: %s", name)
}

// 📌 録音・文字起こし結果の正規レコード
func recordingRecord(path string, channel interface{},
	guildID, guildName string) *ordered {
	parts := strings.Split(
		strings.ReplaceAll(path, "\\", "/"), "/")
	var guild interface{}
	if guildID != "" {
		guild = newOrdered("id", guildID, "name", guildName)
	}
	return newOrdered(
		"path", path,
		"filename", parts[len(parts)-1],
		"size", float64(44),
		"duration_seconds", float64(1),
		"channel", channelSummary(channel),
		"guild", guild,
		"member_count", float64(1),
		"transcribed", false,
		"deleted", false)
}

func transcriptRecord(text, language string,
	durationSeconds float64, channel interface{},
	guildID, guildName string) *ordered {
	var guild interface{}
	if guildID != "" {
		guild = newOrdered("id", guildID, "name", guildName)
	}
	return newOrdered(
		"text", text,
		"language", language,
		"duration_seconds", durationSeconds,
		"member", nil,
		"channel", channelSummary(channel),
		"guild", guild,
		"recording", nil)
}

// 🔐 音声サイドカー設定（localhost限定・トークン必須）
// 💡 接続先の既定は http://127.0.0.1:8791 で、経路は付けない。
// 💡 トークンの値とURLそのものはエラー文へ出さない
func voiceSidecarConfig(
	environ map[string]string) (string, string, error) {
	if environ == nil {
		environ = map[string]string{
			"SABA_VOICE_SIDECAR_URL": os.Getenv(
				"SABA_VOICE_SIDECAR_URL"),
			"SABA_VOICE_SIDECAR_TOKEN": os.Getenv(
				"SABA_VOICE_SIDECAR_TOKEN"),
		}
	}
	urlText := strings.TrimRight(strings.TrimSpace(
		environ["SABA_VOICE_SIDECAR_URL"]), "/")
	if urlText == "" {
		urlText = "http://127.0.0.1:8791"
	}
	token := environ["SABA_VOICE_SIDECAR_TOKEN"]
	parsed, err := url.Parse(urlText)
	hostname := ""
	if err == nil {
		hostname = strings.ToLower(parsed.Hostname())
	}
	if err != nil || parsed.Scheme != "http" ||
		parsed.User != nil || parsed.RawQuery != "" ||
		parsed.Fragment != "" ||
		(parsed.Path != "" && parsed.Path != "/") ||
		(hostname != "127.0.0.1" && hostname != "::1" &&
			hostname != "localhost") {
		return "", "", fmt.Errorf(
			"音声サイドカーの接続先は " +
				"http://127.0.0.1:8791 のようなlocalhostの" +
				"URLにしてください。")
	}
	if token == "" {
		return "", "", fmt.Errorf(
			"環境変数 SABA_VOICE_SIDECAR_TOKEN が" +
				"設定されていません。")
	}
	return urlText, token, nil
}

// 💡 サイドカー応答を読み、エラー文をそのまま返す
func voiceSidecarResponse(response *http.Response,
	token string) (map[string]interface{}, error) {
	defer response.Body.Close()
	raw, _ := io.ReadAll(io.LimitReader(response.Body, 1<<20))
	var data map[string]interface{}
	_ = json.Unmarshal(raw, &data)
	if response.StatusCode < 200 ||
		response.StatusCode >= 300 ||
		data == nil || data["ok"] != true {
		detail := ""
		if data != nil {
			detail = toText(data["error"])
		}
		if detail == "" {
			detail = fmt.Sprintf(
				"音声サイドカーでエラーが発生しました"+
					"（HTTP %d）。", response.StatusCode)
		}
		return nil, fmt.Errorf("%s",
			strings.ReplaceAll(detail, token, "***"))
	}
	return data, nil
}

func voiceHTTPClient(client *http.Client,
	timeout time.Duration) *http.Client {
	if client != nil {
		return client
	}
	return &http.Client{
		Timeout: timeout,
		// 🔐 リダイレクトでトークンを漏らさない
		CheckRedirect: func(
			_ *http.Request, _ []*http.Request) error {
			return http.ErrUseLastResponse
		},
	}
}

var voiceConnectionError = fmt.Errorf(
	"音声サイドカーへ接続できませんでした。" +
		"saba voice-sidecar が起動しているか、" +
		"SABA_VOICE_SIDECAR_URL が正しいか" +
		"確認してください。")

// 📌 正規アクションを共通音声サイドカーへ委譲する（実接続時）
// 💡 本文は正規形から kind を除いた形
func delegateVoiceAction(action *ordered,
	environ map[string]string,
	client *http.Client) (map[string]interface{}, error) {
	target, token, err := voiceSidecarConfig(environ)
	if err != nil {
		return nil, err
	}
	payload := newOrdered(
		"name", action.get("name"),
		"guild_id", action.get("guild_id"),
		"channel_id", action.get("channel_id"),
		"args", action.get("args"),
		"options", action.get("options"))
	body, err := marshalJSONValue(payload)
	if err != nil {
		return nil, voiceConnectionError
	}
	request, err := http.NewRequest(
		http.MethodPost, target+"/v1/voice",
		bytes.NewReader(body))
	if err != nil {
		return nil, voiceConnectionError
	}
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Accept", "application/json")
	request.Header.Set("Authorization", "Bearer "+token)
	request.Header.Set("User-Agent", "SabaLang/0.39.3")
	// 💡 文字起こしは最長録音でも終わるまで待つ
	timeout := 120 * time.Second
	if name := toText(action.get("name")); name ==
		"transcribe_file" || name == "stop_recording" {
		timeout = 660 * time.Second
	}
	response, err := voiceHTTPClient(client, timeout).Do(request)
	if err != nil {
		return nil, voiceConnectionError
	}
	return voiceSidecarResponse(response, token)
}

// 📌 音声イベント取得（playback_end 等のハンドラ起動用）
func fetchVoiceEvents(since int, waitSeconds float64,
	environ map[string]string,
	client *http.Client) (map[string]interface{}, error) {
	target, token, err := voiceSidecarConfig(environ)
	if err != nil {
		return nil, err
	}
	endpoint := fmt.Sprintf(
		"%s/v1/voice/events?since=%d&wait_seconds=%g",
		target, since, waitSeconds)
	request, err := http.NewRequest(
		http.MethodGet, endpoint, nil)
	if err != nil {
		return nil, voiceConnectionError
	}
	request.Header.Set("Accept", "application/json")
	request.Header.Set("Authorization", "Bearer "+token)
	request.Header.Set("User-Agent", "SabaLang/0.39.3")
	response, err := voiceHTTPClient(client,
		time.Duration(waitSeconds+30)*time.Second).Do(request)
	if err != nil {
		return nil, voiceConnectionError
	}
	return voiceSidecarResponse(response, token)
}
