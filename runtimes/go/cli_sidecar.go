// 📌 音声サイドカー（voice_sidecar.py / voice_spec.py の移植）
// 💡 方式: localhost限定・bearerトークン必須のHTTP JSON。
// 💡 正規形・エラー文・イベント取得の仕様は VOICE_SIDECAR.md
// 💡 が正本。トークン（DISCORD_TOKEN と
// 💡 SABA_VOICE_SIDECAR_TOKEN）は環境変数からだけ読み、
// 💡 ログ・応答・エラーへ出さない
// 💡 読み上げは VOICEVOX互換エンジン、文字起こしは whisper
// 💡 互換エンジンへ接続する（cli_sidecar_engines.go）
// 💡 Discordの音声接続（VC参加・再生・録音）は
// 💡 cli_sidecar_voice*.go が担う。ただしDAVE（MLSによる
// 💡 E2EE）は未実装で、E2EE必須の通話ではjoin_voiceの
// 💡 時点でPython版サイドカーへの案内付き明示エラーになる
package main

import (
	"bytes"
	"context"
	"crypto/subtle"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/url"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"syscall"
	"time"
)

// 📌 既定の接続先（localhost限定）
const (
	sidecarDefaultHost    = "127.0.0.1"
	sidecarDefaultPort    = 8791
	sidecarMaxBodyBytes   = 65536
	sidecarMaxEvents      = 100
	sidecarExecuteTimeout = 660 * time.Second
)

var sidecarLoopbackHosts = map[string]bool{
	"127.0.0.1": true, "::1": true, "localhost": true,
}

// 💡 サイドカーが受け付ける操作名のホワイトリスト
var sidecarOperations = append(
	append(append([]string{}, voiceActions...),
		voiceBuiltins...),
	"voice_status")

var sidecarSnowflakePattern = regexp.MustCompile(
	`^[0-9]{1,25}$`)

// 💡 状態の競合は409、未設定・未接続は503へ寄せる
func sidecarErrorStatus(message string) int {
	if strings.Contains(message,
		"このサーバーでは音声サイドカーを使えません") {
		return 403
	}
	for _, text := range []string{
		"まだVCに参加していません", "すでに録音中です",
		"録音中ではありません", "録音中は音声の受け取り",
		"再生キューがいっぱいです",
		"音声を受け取る参加になっていません",
	} {
		if strings.Contains(message, text) {
			return 409
		}
	}
	for _, text := range []string{
		"設定されていません", "接続できていません",
		"入っていません", "有効化されていません",
		// 💡 単体バイナリ版で音声接続が未対応な場合も503
		"単体バイナリ版の音声サイドカーは",
		"Go単体版の音声サイドカーはDAVE",
		"映像配信はこの音声サイドカーでは",
	} {
		if strings.Contains(message, text) {
			return 503
		}
	}
	return 400
}

// 📌 検証済みのサイドカー要求（正規形）
type sidecarRequest struct {
	name      string
	guildID   string
	channelID interface{}
	args      []interface{}
	options   *ordered
}

// 💡 JSON本文をキー順付きで読む（未知項目の案内順のため）
func decodeSidecarJSON(raw []byte) (interface{}, error) {
	decoder := json.NewDecoder(bytes.NewReader(raw))
	value, err := readOrderedJSONValue(decoder)
	if err != nil {
		return nil, err
	}
	// 💡 後ろに余分な内容があればJSONとして受け付けない
	var extra interface{}
	if err := decoder.Decode(&extra); err != io.EOF {
		return nil, fmt.Errorf("JSONの後ろに余分な内容があります")
	}
	return value, nil
}

// 💡 Pythonの真偽として読む（0・空文字・空配列等は偽）
func jsonTruthy(value interface{}) bool {
	switch v := value.(type) {
	case nil:
		return false
	case bool:
		return v
	case float64:
		return v != 0
	case string:
		return v != ""
	case []interface{}:
		return len(v) > 0
	case *ordered:
		return len(v.keys) > 0
	default:
		return true
	}
}

// 💡 エラー文へ出す値の表示（Pythonの str と同じ寄せ方）
func sidecarValueText(value interface{}) string {
	switch v := value.(type) {
	case nil:
		return "None"
	case bool:
		if v {
			return "True"
		}
		return "False"
	case float64:
		return jsNumberText(v)
	case string:
		return v
	default:
		return toText(value)
	}
}

// 💡 サーバーIDと許可サーバー制限の検査
func checkSidecarGuildID(guildID interface{},
	allowedGuildIDs []string) (string, error) {
	text, ok := guildID.(string)
	if !ok || !sidecarSnowflakePattern.MatchString(text) {
		return "", fmt.Errorf(
			"guild_id はDiscordのサーバーID（数字）に" +
				"してください。")
	}
	if len(allowedGuildIDs) > 0 {
		allowed := false
		for _, candidate := range allowedGuildIDs {
			if candidate == text {
				allowed = true
			}
		}
		if !allowed {
			return "", fmt.Errorf(
				"このサーバーでは音声サイドカーを使えません。")
		}
	}
	return text, nil
}

// 📌 サイドカー要求の検証（実接続側の最終防衛線）
// 💡 実行系が正規化済みでも、操作名・ID・値域を必ず再検査する。
// 💡 未知のフィールドは黙って落とさず拒否する
func validateSidecarRequest(payload interface{},
	recordingEnabled bool,
	allowedGuildIDs []string) (*sidecarRequest, error) {
	record, ok := payload.(*ordered)
	if !ok {
		return nil, fmt.Errorf(
			"音声サイドカーへの要求はJSONオブジェクトに" +
				"してください。")
	}
	for _, key := range record.keys {
		switch key {
		case "name", "guild_id", "channel_id", "args", "options":
		default:
			return nil, fmt.Errorf(
				"音声サイドカーの要求に %s は書けません。"+
					"使えるのは name、guild_id、channel_id、"+
					"args、options です。", key)
		}
	}
	nameValue := record.get("name")
	name, nameOK := nameValue.(string)
	known := false
	if nameOK {
		for _, operation := range sidecarOperations {
			if operation == name {
				known = true
			}
		}
	}
	if !known {
		return nil, fmt.Errorf(
			"音声サイドカーで使えない操作です: %s。"+
				"使えるのは %s です。",
			sidecarValueText(nameValue),
			strings.Join(sidecarOperations, "、"))
	}
	guildIDValue := record.get("guild_id")
	channelID := record.get("channel_id")
	args := []interface{}{}
	if rawArgs := record.get("args"); rawArgs != nil {
		list, ok := rawArgs.([]interface{})
		if !ok {
			return nil, fmt.Errorf(
				"音声サイドカーの args は配列にしてください。")
		}
		args = list
	} else if _, exists := record.vals["args"]; exists {
		return nil, fmt.Errorf(
			"音声サイドカーの args は配列にしてください。")
	}
	options := newOrdered()
	if rawOptions := record.get("options"); rawOptions != nil {
		parsed, ok := rawOptions.(*ordered)
		if !ok {
			return nil, fmt.Errorf(
				"音声サイドカーの options はオブジェクトに" +
					"してください。")
		}
		options = parsed
	} else if _, exists := record.vals["options"]; exists {
		return nil, fmt.Errorf(
			"音声サイドカーの options はオブジェクトに" +
				"してください。")
	}

	// 💡 話者一覧はサーバーに紐づかない
	if name == "tts_speakers" {
		if len(args) > 0 || len(options.keys) > 0 {
			return nil, fmt.Errorf(
				"tts_speakers には args と options を" +
					"付けないでください。")
		}
		return &sidecarRequest{
			name: name, args: []interface{}{},
			options: newOrdered()}, nil
	}
	if name == "transcribe_file" || name == "delete_recording" {
		// 💡 ファイル操作もサーバー必須にし、許可制限を効かせる
		guildID, err := checkSidecarGuildID(
			guildIDValue, allowedGuildIDs)
		if err != nil {
			return nil, err
		}
		if name == "delete_recording" && !recordingEnabled {
			return nil, sidecarRecordingDisabledError()
		}
		normalized, err := normalizeVoiceBuiltin(name, args,
			map[string]interface{}{
				"voice_recording": recordingEnabled ||
					name == "transcribe_file",
			})
		if err != nil {
			return nil, err
		}
		return &sidecarRequest{
			name: name, guildID: guildID, args: normalized,
			options: newOrdered()}, nil
	}
	if name == "voice_status" {
		guildID, err := checkSidecarGuildID(
			guildIDValue, allowedGuildIDs)
		if err != nil {
			return nil, err
		}
		if len(args) > 0 || len(options.keys) > 0 {
			return nil, fmt.Errorf(
				"voice_status には args と options を" +
					"付けないでください。")
		}
		return &sidecarRequest{
			name: name, guildID: guildID,
			args: []interface{}{}, options: newOrdered()}, nil
	}

	guildID, err := checkSidecarGuildID(
		guildIDValue, allowedGuildIDs)
	if err != nil {
		return nil, err
	}
	// 💡 正規化を再実行して値域・宣言相当の検査を効かせる。
	// 💡 speech上限は宣言が分からないため絶対上限2000で検査する
	bot := map[string]interface{}{
		"intents":          []interface{}{"guild_voice_states"},
		"voice_recording":  recordingEnabled,
		"speech_max_chars": float64(2000),
		"speech_on_exceed": "error",
	}
	optionMap := map[string]interface{}{}
	for _, key := range options.keys {
		optionMap[key] = options.vals[key]
	}
	// 💡 真偽オプションはPythonの bool() と同じ寄せ方にする
	for _, key := range []string{
		"listen", "loop", "transcribe", "keep_recording",
	} {
		if value, exists := optionMap[key]; exists {
			optionMap[key] = jsonTruthy(value)
		}
	}
	var actions []voiceActionResult
	switch name {
	case "join_voice":
		channelText, ok := channelID.(string)
		if !ok ||
			!sidecarSnowflakePattern.MatchString(channelText) {
			return nil, fmt.Errorf(
				"channel_id はDiscordのチャンネルID（数字）に" +
					"してください。")
		}
		if jsonTruthy(optionMap["listen"]) && !recordingEnabled {
			return nil, sidecarRecordingDisabledError()
		}
		channel := map[string]interface{}{
			"id": channelText, "name": "", "type": "voice",
			"members": []interface{}{},
		}
		actions, err = normalizeVoiceAction(name, guildID,
			[]interface{}{channel}, optionMap, bot, nil, nil, 0)
		if err != nil {
			return nil, err
		}
		if len(args) != 1 || args[0] != channelText {
			return nil, fmt.Errorf(
				"join_voice の args は [channel_id] に" +
					"してください。")
		}
	case "start_recording":
		if !recordingEnabled {
			return nil, sidecarRecordingDisabledError()
		}
		if _, exists := optionMap["notice_channel"]; exists {
			return nil, fmt.Errorf(
				"start_recording に notice_channel は" +
					"書けません。使えるのは consent_notice、" +
					"notice_channel_id、max_seconds、language、" +
					"transcribe、keep_recording です。")
		}
		actions, err = normalizeVoiceAction(name, guildID,
			[]interface{}{}, optionMap, bot, nil, nil, 0)
		if err != nil {
			return nil, err
		}
		// 💡 告知送信（send）を除いた本体だけが要求になる
		filtered := []voiceActionResult{}
		for _, action := range actions {
			if action.record.get("kind") == "action" {
				filtered = append(filtered, action)
			}
		}
		actions = filtered
		noticeID := toText(obj(
			actions[0].record.get("options"))["notice_channel_id"])
		if !sidecarSnowflakePattern.MatchString(noticeID) {
			return nil, fmt.Errorf(
				"notice_channel_id はDiscordのチャンネルID" +
					"（数字）にしてください。")
		}
		if len(args) > 0 {
			return nil, fmt.Errorf(
				"start_recording の args は空にしてください。")
		}
	default:
		actions, err = normalizeVoiceAction(name, guildID,
			args, optionMap, bot, nil, nil, 0)
		if err != nil {
			return nil, err
		}
		if channelID != nil {
			return nil, fmt.Errorf(
				"%s の channel_id は null にしてください。", name)
		}
	}
	result := actions[0].record
	normalizedOptions, _ := result.get("options").(*ordered)
	if normalizedOptions == nil {
		normalizedOptions = newOrdered()
	}
	normalizedArgs, _ := result.get("args").([]interface{})
	return &sidecarRequest{
		name:      toText(result.get("name")),
		guildID:   toText(result.get("guild_id")),
		channelID: result.get("channel_id"),
		args:      normalizedArgs,
		options:   normalizedOptions,
	}, nil
}

// 💡 録音未有効化のエラー（サイドカー側opt-in）
func sidecarRecordingDisabledError() error {
	return fmt.Errorf(
		"録音は音声サイドカー側で有効化されていません。" +
			"SABA_VOICE_RECORDING_ENABLED=1 を" +
			"設定してください。")
}

// 📌 サイドカーのバックエンド（実接続側）
type sidecarBackend interface {
	execute(request *sidecarRequest) (*ordered, error)
	ready() bool
	setEventSink(sink func(event *ordered))
}

// 📌 サイドカーの共通処理（HTTPから分離してテスト可能にする）
type voiceSidecarService struct {
	backend          sidecarBackend
	token            string
	recordingEnabled bool
	allowedGuildIDs  []string
	executeTimeout   time.Duration

	mu      sync.Mutex
	cond    *sync.Cond
	events  []*ordered
	nextSeq int64
}

// 💡 サービスを作る。トークンなしでは起動しない
func newVoiceSidecarService(backend sidecarBackend,
	token string, recordingEnabled bool,
	allowedGuildIDs []string) (*voiceSidecarService, error) {
	if token == "" {
		return nil, &pySabaError{message: "環境変数 " +
			"SABA_VOICE_SIDECAR_TOKEN が設定されていません。" +
			"音声サイドカーはトークンなしでは起動しません。"}
	}
	service := &voiceSidecarService{
		backend: backend, token: token,
		recordingEnabled: recordingEnabled,
		allowedGuildIDs:  allowedGuildIDs,
		executeTimeout:   sidecarExecuteTimeout,
		nextSeq:          1,
	}
	service.cond = sync.NewCond(&service.mu)
	backend.setEventSink(service.publishEvent)
	return service, nil
}

// 🔐 bearerトークンの照合（定数時間比較）
func (service *voiceSidecarService) authorized(
	header string) bool {
	if !strings.HasPrefix(header, "Bearer ") {
		return false
	}
	given := header[len("Bearer "):]
	return subtle.ConstantTimeCompare(
		[]byte(given), []byte(service.token)) == 1
}

// 💡 再生終了・録音終了などのイベントを連番付きで保持する
func (service *voiceSidecarService) publishEvent(
	event *ordered) {
	service.mu.Lock()
	defer service.mu.Unlock()
	record := newOrdered("seq", service.nextSeq)
	service.nextSeq++
	for _, key := range event.keys {
		record.set(key, event.vals[key])
	}
	service.events = append(service.events, record)
	if len(service.events) > sidecarMaxEvents {
		service.events = append([]*ordered{},
			service.events[len(service.events)-sidecarMaxEvents:]...)
	}
	service.cond.Broadcast()
}

// 💡 イベント取得。waitSeconds の間だけ新着を待つ（長ポーリング）
func (service *voiceSidecarService) eventsSince(since int64,
	waitSeconds float64) *ordered {
	if waitSeconds < 0 {
		waitSeconds = 0
	}
	if waitSeconds > 25 {
		waitSeconds = 25
	}
	deadline := time.Now().Add(
		time.Duration(waitSeconds * float64(time.Second)))
	service.mu.Lock()
	defer service.mu.Unlock()
	// 💡 条件変数には期限付き待ちが無いため、起床用に
	// 💡 タイマーで Broadcast する
	if waitSeconds > 0 {
		timer := time.AfterFunc(time.Until(deadline), func() {
			service.mu.Lock()
			service.cond.Broadcast()
			service.mu.Unlock()
		})
		defer timer.Stop()
	}
	for {
		rows := []interface{}{}
		var lastSeq int64
		for _, event := range service.events {
			seq, _ := event.get("seq").(int64)
			if seq > since {
				rows = append(rows, event)
				lastSeq = seq
			}
		}
		if len(rows) > 0 || !time.Now().Before(deadline) {
			oldest := service.nextSeq
			if len(service.events) > 0 {
				oldest, _ = service.events[0].get("seq").(int64)
			}
			nextSeq := since
			if len(rows) > 0 {
				nextSeq = lastSeq
			}
			return newOrdered(
				"ok", true,
				"events", rows,
				"next_seq", nextSeq,
				// 💡 保持上限で落ちた分がある場合は知らせる
				"gap", since != 0 && oldest > since+1)
		}
		service.cond.Wait()
	}
}

// 💡 接続状態の報告
func (service *voiceSidecarService) health() *ordered {
	status := "starting"
	if service.backend.ready() {
		status = "ready"
	}
	return newOrdered(
		"ok", true, "name", "health", "status", status)
}

// 📌 要求1件の実行
func (service *voiceSidecarService) handle(
	payload interface{}) (int, *ordered) {
	request, err := validateSidecarRequest(payload,
		service.recordingEnabled, service.allowedGuildIDs)
	if err != nil {
		return sidecarErrorStatus(err.Error()), newOrdered(
			"ok", false, "error", err.Error())
	}
	type outcome struct {
		result *ordered
		err    error
		panic  interface{}
	}
	done := make(chan outcome, 1)
	go func() {
		defer func() {
			if recovered := recover(); recovered != nil {
				done <- outcome{panic: recovered}
			}
		}()
		result, err := service.backend.execute(request)
		done <- outcome{result: result, err: err}
	}()
	timeout := service.executeTimeout
	if timeout <= 0 {
		timeout = sidecarExecuteTimeout
	}
	select {
	case result := <-done:
		if result.panic != nil {
			// 💡 詳細はログだけへ出す
			fmt.Fprintf(os.Stderr,
				"音声サイドカーでエラーが発生しました: %v\n",
				result.panic)
			return 500, newOrdered("ok", false, "error",
				"音声サイドカーでエラーが発生しました。"+
					"サイドカーのログを確認してください。")
		}
		if result.err != nil {
			message := result.err.Error()
			return sidecarErrorStatus(message), newOrdered(
				"ok", false, "error", message)
		}
		if result.result == nil {
			return 400, newOrdered("ok", false, "error",
				"音声サイドカーの内部応答が正しくありません。")
		}
		response := newOrdered("ok", true)
		for _, key := range result.result.keys {
			response.set(key, result.result.vals[key])
		}
		return 200, response
	case <-time.After(timeout):
		return 503, newOrdered("ok", false, "error",
			"音声サイドカーの処理が時間内に"+
				"終わりませんでした。")
	}
}

// 📌 HTTPサーバー（localhost限定）
func makeSidecarServer(host string, port int,
	service *voiceSidecarService) (*http.Server, net.Listener,
	error) {
	if !sidecarLoopbackHosts[host] {
		return nil, nil, &pySabaError{message: "音声サイドカーは" +
			"localhost限定です。--host は 127.0.0.1、::1、" +
			"localhost のどれかにしてください。"}
	}
	bindHost := host
	if host == "localhost" {
		bindHost = "127.0.0.1"
	}
	listener, err := net.Listen("tcp",
		net.JoinHostPort(bindHost, strconv.Itoa(port)))
	if err != nil {
		return nil, nil, err
	}
	server := &http.Server{
		Handler:           sidecarHTTPHandler{service: service},
		ReadHeaderTimeout: 30 * time.Second,
	}
	return server, listener, nil
}

// 💡 HTTPの振り分け（経路・認証・本文上限はPython版と同じ）
type sidecarHTTPHandler struct {
	service *voiceSidecarService
}

func (handler sidecarHTTPHandler) ServeHTTP(
	writer http.ResponseWriter, request *http.Request) {
	// 💡 アクセスログへトークンや本文を出さない（ログ自体なし）
	switch request.Method {
	case http.MethodPut, http.MethodPatch, http.MethodDelete:
		handler.send(writer, 405, newOrdered("ok", false,
			"error", "音声サイドカーではそのメソッドを"+
				"使えません。"))
		return
	case http.MethodGet:
		handler.serveGet(writer, request)
	case http.MethodPost:
		handler.servePost(writer, request)
	default:
		handler.send(writer, 405, newOrdered("ok", false,
			"error", "音声サイドカーではそのメソッドを"+
				"使えません。"))
	}
}

// 💡 JSON応答を返す（Python版json.dumpsと同じ区切り）
func (handler sidecarHTTPHandler) send(
	writer http.ResponseWriter, status int, payload *ordered) {
	body := []byte(sidecarJSONText(payload))
	writer.Header().Set("Content-Type",
		"application/json; charset=utf-8")
	writer.Header().Set("Content-Length",
		strconv.Itoa(len(body)))
	writer.WriteHeader(status)
	writer.Write(body)
}

// 🔐 認証確認。失敗したら401を返して false
func (handler sidecarHTTPHandler) authorized(
	writer http.ResponseWriter, request *http.Request) bool {
	if handler.service.authorized(
		request.Header.Get("Authorization")) {
		return true
	}
	handler.send(writer, 401, newOrdered("ok", false,
		"error", "音声サイドカーの認証に失敗しました。"))
	return false
}

func (handler sidecarHTTPHandler) serveGet(
	writer http.ResponseWriter, request *http.Request) {
	if request.URL.Path != "/v1/voice/health" &&
		request.URL.Path != "/v1/voice/events" {
		handler.send(writer, 404, newOrdered("ok", false,
			"error", "音声サイドカーにその経路は"+
				"ありません。"))
		return
	}
	if !handler.authorized(writer, request) {
		return
	}
	if request.URL.Path == "/v1/voice/health" {
		handler.send(writer, 200, handler.service.health())
		return
	}
	query, _ := url.ParseQuery(request.URL.RawQuery)
	sinceText := query.Get("since")
	if sinceText == "" {
		sinceText = "0"
	}
	waitText := query.Get("wait_seconds")
	if waitText == "" {
		waitText = "0"
	}
	since, sinceErr := strconv.ParseInt(
		strings.TrimSpace(sinceText), 10, 64)
	wait, waitErr := strconv.ParseFloat(
		strings.TrimSpace(waitText), 64)
	if sinceErr != nil || waitErr != nil {
		handler.send(writer, 400, newOrdered("ok", false,
			"error", "since と wait_seconds は数値に"+
				"してください。"))
		return
	}
	handler.send(writer, 200,
		handler.service.eventsSince(since, wait))
}

func (handler sidecarHTTPHandler) servePost(
	writer http.ResponseWriter, request *http.Request) {
	if request.URL.Path != "/v1/voice" {
		handler.send(writer, 404, newOrdered("ok", false,
			"error", "音声サイドカーにその経路は"+
				"ありません。"))
		return
	}
	if !handler.authorized(writer, request) {
		return
	}
	if request.ContentLength > sidecarMaxBodyBytes {
		handler.send(writer, 413, newOrdered("ok", false,
			"error", "音声サイドカーへの要求が"+
				"大きすぎます。"))
		return
	}
	raw, err := io.ReadAll(io.LimitReader(
		request.Body, sidecarMaxBodyBytes+1))
	if err != nil {
		handler.send(writer, 400, newOrdered("ok", false,
			"error", "音声サイドカーへの要求が"+
				"正しくありません。"))
		return
	}
	if len(raw) > sidecarMaxBodyBytes {
		handler.send(writer, 413, newOrdered("ok", false,
			"error", "音声サイドカーへの要求が"+
				"大きすぎます。"))
		return
	}
	payload, err := decodeSidecarJSON(raw)
	if err != nil {
		handler.send(writer, 400, newOrdered("ok", false,
			"error", "音声サイドカーへの要求はJSONに"+
				"してください。"))
		return
	}
	status, response := handler.service.handle(payload)
	handler.send(writer, status, response)
}

// 📌 実接続バックエンド
// 💡 Discord RESTでトークンとサーバー・チャンネルを確かめ、
// 💡 本体Gateway＋音声GatewayでVC参加・再生・録音を担う。
// 💡 DAVE（E2EE）必須の通話では明示エラーにする
// 💡 （黙って成功にしない）
type discordSidecarBackend struct {
	environ   map[string]string
	audioBase string
	client    *discordClient
	token     string
	gateway   *sidecarGateway
	readyFlag atomic.Bool
	// 🔐 テスト専用: 音声endpointのループバック許可。
	// 🔐 本番では常にfalseで、Discordのホストだけへ繋ぐ
	voiceEndpointAllowLoopback bool

	mu          sync.Mutex
	voiceStates map[string]*guildVoiceState
	sink        func(event *ordered)
}

// 💡 バックエンドを作る。Botトークンなしでは起動しない
func newDiscordSidecarBackend(token string,
	environ map[string]string) (*discordSidecarBackend, error) {
	if token == "" {
		return nil, &pySabaError{message: "環境変数 " +
			"DISCORD_TOKEN が設定されていません。" +
			"音声サイドカーはBotトークンなしでは" +
			"起動しません。"}
	}
	base := environ["SABA_AUDIO_DIR"]
	if base == "" {
		base = "."
	}
	audioBase := resolveSidecarPath(expandHome(base))
	backend := &discordSidecarBackend{
		environ:     environ,
		audioBase:   audioBase,
		client:      newDiscordClient(nil, nil, token),
		token:       token,
		voiceStates: map[string]*guildVoiceState{},
	}
	backend.gateway = newSidecarGateway(backend, token)
	return backend, nil
}

// 💡 パスを絶対化し、実在する部分のシンボリックリンクを解く
func resolveSidecarPath(path string) string {
	absolute, err := filepath.Abs(path)
	if err != nil {
		absolute = path
	}
	if resolved, err := filepath.EvalSymlinks(
		absolute); err == nil {
		return resolved
	}
	return absolute
}

func (backend *discordSidecarBackend) ready() bool {
	return backend.readyFlag.Load()
}

func (backend *discordSidecarBackend) setEventSink(
	sink func(event *ordered)) {
	backend.mu.Lock()
	defer backend.mu.Unlock()
	backend.sink = sink
}

// 💡 Discord接続（トークン確認＋Gateway）を別ゴルーチンで始める
// 💡 readyはGatewayのREADY受信で立つ（Python版と同じ）
func (backend *discordSidecarBackend) start() {
	go func() {
		if err := backend.client.verifyToken(); err != nil {
			fmt.Fprintf(os.Stderr,
				"音声サイドカーのDiscord接続に失敗しました: %s\n",
				err)
			backend.readyFlag.Store(false)
			return
		}
		backend.gateway.run()
	}()
}

func (backend *discordSidecarBackend) stop() {
	backend.readyFlag.Store(false)
	backend.mu.Lock()
	guildIDs := make([]string, 0, len(backend.voiceStates))
	for guildID := range backend.voiceStates {
		guildIDs = append(guildIDs, guildID)
	}
	backend.mu.Unlock()
	for _, guildID := range guildIDs {
		backend.leaveVoice(guildID)
	}
	if backend.gateway != nil {
		backend.gateway.close()
	}
}

// 💡 サーバーの解決と参加確認
func (backend *discordSidecarBackend) guild(
	guildID string) (map[string]interface{}, error) {
	guild, err := backend.client.restJSON(
		"GET", "/guilds/"+guildID, nil)
	if err != nil || str(guild, "id") == "" {
		return nil, fmt.Errorf(
			"サーバーが見つかりません。Botがそのサーバーに" +
				"参加しているか確認してください。")
	}
	return guild, nil
}

// 💡 チャンネルの解決と所属・種類の確認
func (backend *discordSidecarBackend) channel(
	guildID, channelID string,
	voice bool) (map[string]interface{}, error) {
	notFound := "録音の告知先チャンネルが見つかりません。"
	if voice {
		notFound = "ボイスチャンネルが見つかりません。" +
			"Botがそのサーバーに参加しているか確認してください。"
	}
	channel, err := backend.client.restJSON(
		"GET", "/channels/"+channelID, nil)
	if err != nil || str(channel, "id") == "" {
		return nil, fmt.Errorf("%s", notFound)
	}
	if str(channel, "guild_id") != guildID {
		if voice {
			return nil, fmt.Errorf(
				"指定されたチャンネルはこのサーバーの" +
					"ボイスチャンネルではありません。")
		}
		return nil, fmt.Errorf("%s", notFound)
	}
	channelType := int(asFloat(channel["type"]))
	if voice && channelType != 2 && channelType != 13 {
		return nil, fmt.Errorf(
			"指定されたチャンネルはこのサーバーの" +
				"ボイスチャンネルではありません。")
	}
	// 💡 告知先は送信可能チャンネルだけ（voice/stage/category/
	// 💡 forum/media は除く）
	if !voice {
		switch channelType {
		case 2, 13, 4, 15, 16:
			return nil, fmt.Errorf("%s", notFound)
		}
	}
	return channel, nil
}

// 💡 音声状態の初期値（queue_count は整数で出す）
func sidecarInitialStatus() *ordered {
	return newOrdered(
		"connected", false, "playing", false, "paused", false,
		"channel", nil, "queue_count", 0,
		"current", "", "recording", false,
		"transcribing", false, "listening", false,
		"streaming", false, "stream", "")
}

// 💡 サーバーごとの音声状態
func (backend *discordSidecarBackend) status(
	guildID string) *ordered {
	return backend.voiceStatus(guildID)
}

// 💡 チャンネル要約（member_count 付きの正規形）
func sidecarChannelSummary(value interface{}) interface{} {
	if value == nil {
		return nil
	}
	record := obj(value)
	id, name, channelType := "", "", "voice"
	members := []interface{}{}
	memberCount := 0
	if record != nil {
		id = toText(record["id"])
		name = toText(record["name"])
		if text := toText(record["type"]); text != "" {
			channelType = text
		}
		for _, member := range listOf(record["members"]) {
			members = append(members, memberSummary(member))
		}
		if count, ok := voiceNumber(
			record["member_count"]); ok {
			memberCount = int(count)
		}
	}
	if len(members) > memberCount {
		memberCount = len(members)
	}
	return newOrdered(
		"id", id, "name", name, "type", channelType,
		"members", members, "member_count", memberCount)
}

// 💡 文字起こしレコード（正規形のフィールド順）
func sidecarTranscriptRecord(text, language string,
	durationSeconds float64, guildID,
	guildName string) *ordered {
	var guild interface{}
	if guildID != "" {
		guild = newOrdered("id", guildID, "name", guildName)
	}
	return newOrdered(
		"text", text,
		"language", language,
		"duration_seconds", durationSeconds,
		"member", nil,
		"channel", nil,
		"guild", guild,
		"recording", nil)
}

// 💡 音声ファイルの実パスを解決する（基準フォルダ配下だけ）
func (backend *discordSidecarBackend) audioPath(
	relative string) (string, error) {
	joined := filepath.Join(backend.audioBase,
		filepath.FromSlash(relative))
	resolved := resolveSidecarPath(joined)
	rel, err := filepath.Rel(backend.audioBase, resolved)
	if err != nil || rel == ".." ||
		strings.HasPrefix(rel, ".."+string(filepath.Separator)) {
		return "", fmt.Errorf(
			"transcribe_file のパスはBotフォルダ内の" +
				"相対パスにしてください。")
	}
	return resolved, nil
}

// 📌 検証済み要求の実行
func (backend *discordSidecarBackend) execute(
	request *sidecarRequest) (*ordered, error) {
	if !backend.ready() {
		return nil, fmt.Errorf(
			"音声サイドカーがDiscordへ接続できていません。" +
				"少し待ってから再試行してください。")
	}
	name := request.name
	if name == "tts_speakers" {
		speakers, err := textToSpeechFromEnv(
			backend.environ).listSpeakers()
		if err != nil {
			return nil, err
		}
		return newOrdered("name", name, "speakers", speakers), nil
	}
	guild, err := backend.guild(request.guildID)
	if err != nil {
		return nil, err
	}
	guildName := str(guild, "name")
	switch name {
	case "voice_status":
		return newOrdered(
			"name", name, "guild_id", request.guildID,
			"status", backend.status(request.guildID)), nil
	case "transcribe_file":
		pathText := toText(request.args[0])
		fileOptions := obj(request.args[1])
		relative, err := validateRelativePath(
			pathText, "transcribe_file")
		if err != nil {
			return nil, err
		}
		path, err := backend.audioPath(relative)
		if err != nil {
			return nil, err
		}
		if info, err := os.Stat(path); err != nil ||
			info.IsDir() {
			return nil, fmt.Errorf(
				"ファイル %s が見つかりません。", relative)
		}
		transcript, err := speechToTextFromEnv(
			backend.environ).transcribe(path,
			toText(fileOptions["language"]),
			toText(fileOptions["prompt"]))
		if err != nil {
			return nil, err
		}
		return newOrdered(
			"name", name, "guild_id", request.guildID,
			"transcript", sidecarTranscriptRecord(
				transcript.text, transcript.language,
				transcript.durationSeconds,
				request.guildID, guildName)), nil
	case "delete_recording":
		relative, err := validateRelativePath(
			toText(request.args[0]), "delete_recording")
		if err != nil {
			return nil, err
		}
		if !strings.HasPrefix(relative, "recordings/") {
			return nil, fmt.Errorf(
				"delete_recording できるのは recordings/ " +
					"配下の録音だけです。")
		}
		path, err := backend.audioPath(relative)
		if err != nil {
			// 💡 削除側の文面へ寄せる
			return nil, fmt.Errorf(
				"delete_recording のパスはBotフォルダ内の" +
					"相対パスにしてください。")
		}
		_, statErr := os.Stat(path)
		existed := statErr == nil
		if err := os.Remove(path); err != nil &&
			!os.IsNotExist(err) {
			return nil, fmt.Errorf(
				"録音ファイルを削除できませんでした。")
		}
		return newOrdered(
			"name", name, "guild_id", request.guildID,
			"deleted", existed), nil
	case "join_voice":
		channelID := toText(request.channelID)
		channel, err := backend.channel(
			request.guildID, channelID, true)
		if err != nil {
			return nil, err
		}
		if err := backend.joinVoice(request, channel); err != nil {
			return nil, err
		}
		return backend.voiceResult(request), nil
	case "leave_voice":
		backend.leaveVoice(request.guildID)
		return backend.voiceResult(request), nil
	case "play":
		// 💡 Python版と同じ順序（ffmpeg→ファイル→参加確認）
		if err := requireFFmpeg(); err != nil {
			return nil, err
		}
		source := toText(request.args[0])
		path, err := backend.resolveAudio(source)
		if err != nil {
			return nil, err
		}
		options := obj(request.options)
		volume, _ := voiceNumber(options["volume"])
		if err := backend.enqueueTrack(request.guildID,
			&voiceTrack{
				kind: "play", title: source, path: path,
				volume: volume, loop: options["loop"] == true,
			}); err != nil {
			return nil, err
		}
		return backend.voiceResult(request), nil
	case "speak":
		if err := requireFFmpeg(); err != nil {
			return nil, err
		}
		text := toText(request.args[0])
		options := obj(request.options)
		// 💡 未接続・キュー満杯では合成を走らせない
		state := backend.voiceState(request.guildID)
		state.mu.Lock()
		connected := state.conn != nil &&
			state.conn.isConnected()
		queueFull := len(state.queue) >= voiceQueueLimit
		state.mu.Unlock()
		if !connected {
			return nil, sidecarNotJoinedError()
		}
		if queueFull {
			return nil, fmt.Errorf(
				"再生キューがいっぱいです（%d件まで）。",
				voiceQueueLimit)
		}
		var speaker *int
		if value, ok := voiceNumber(options["speaker"]); ok {
			chosen := int(value)
			speaker = &chosen
		}
		rate, _ := voiceNumber(options["rate"])
		if rate == 0 {
			rate = 1
		}
		volume, _ := voiceNumber(options["volume"])
		path, err := textToSpeechFromEnv(
			backend.environ).synthesize(text, speaker, rate)
		if err != nil {
			return nil, err
		}
		if err := backend.enqueueTrack(request.guildID,
			&voiceTrack{
				kind: "speak", title: text, path: path,
				volume: volume, cleanup: true,
			}); err != nil {
			os.Remove(path)
			return nil, err
		}
		return backend.voiceResult(request), nil
	case "pause_playback":
		backend.pausePlayback(request.guildID)
		return backend.voiceResult(request), nil
	case "resume_playback":
		backend.resumePlayback(request.guildID)
		return backend.voiceResult(request), nil
	case "stop_playback":
		backend.stopPlayback(request.guildID)
		return backend.voiceResult(request), nil
	case "start_video", "stop_video":
		// 💡 Go版は映像送信を持たないため明示エラーにする
		return nil, fmt.Errorf("%s", videoUnsupportedError)
	case "start_recording":
		noticeID := toText(
			obj(request.options)["notice_channel_id"])
		if _, err := backend.channel(
			request.guildID, noticeID, false); err != nil {
			return nil, err
		}
		if err := backend.startRecording(
			request, guildName); err != nil {
			return nil, err
		}
		return backend.voiceResult(request), nil
	case "stop_recording":
		record, err := backend.stopRecording(
			request.guildID, guildName, obj(request.options))
		if record == nil {
			return nil, err
		}
		result := backend.voiceResult(request)
		result.set("recording", record)
		if err != nil {
			return nil, err
		}
		return result, nil
	}
	return nil, fmt.Errorf(
		"音声サイドカーで使えない操作です: %s。", name)
}

// 💡 VC未参加のエラー
func sidecarNotJoinedError() error {
	return fmt.Errorf(
		"まだVCに参加していません。" +
			"先に join_voice で参加してください。")
}

// 💡 ffmpeg の有無（再生に必要）
func requireFFmpeg() error {
	if _, err := exec.LookPath("ffmpeg"); err != nil {
		return fmt.Errorf(
			"音声再生に必要な ffmpeg が見つかりません。" +
				"ffmpeg を入れてから再起動してください。" +
				"saba doctor でも確認できます。")
	}
	return nil
}

// 💡 再生ファイルの解決（基準フォルダ配下・実在確認）
func (backend *discordSidecarBackend) resolveAudio(
	source string) (string, error) {
	joined := filepath.Join(backend.audioBase,
		filepath.FromSlash(source))
	resolved := resolveSidecarPath(joined)
	rel, err := filepath.Rel(backend.audioBase, resolved)
	if err != nil || rel == ".." ||
		strings.HasPrefix(rel, ".."+string(filepath.Separator)) {
		return "", fmt.Errorf(
			"play のパスはBotフォルダ内の相対パスに" +
				"してください。")
	}
	if info, err := os.Stat(resolved); err != nil ||
		info.IsDir() {
		return "", fmt.Errorf(
			"音声ファイル %s が見つかりません。"+
				"Botフォルダからの相対パスを確認してください。",
			source)
	}
	return resolved, nil
}

// 📌 環境変数からサイドカーを起動する
func runSidecarFromEnv(environ map[string]string,
	host string, port *int) int {
	token := environ["SABA_VOICE_SIDECAR_TOKEN"]
	if token == "" {
		return cliError(&pySabaError{message: "環境変数 " +
			"SABA_VOICE_SIDECAR_TOKEN が設定されていません。" +
			"音声サイドカーはトークンなしでは起動しません。"})
	}
	bindHost := host
	if bindHost == "" {
		bindHost = environ["SABA_VOICE_SIDECAR_HOST"]
	}
	if bindHost == "" {
		bindHost = sidecarDefaultHost
	}
	bindPort := sidecarDefaultPort
	if port != nil {
		bindPort = *port
	} else if raw := strings.TrimSpace(
		environ["SABA_VOICE_SIDECAR_PORT"]); raw != "" {
		value, err := strconv.Atoi(raw)
		if err != nil {
			return cliError(&pySabaError{message: "SABA_VOICE_" +
				"SIDECAR_PORT は整数にしてください。"})
		}
		bindPort = value
	}
	if bindPort < 1 || bindPort > 65535 {
		return cliError(&pySabaError{message: "SABA_VOICE_" +
			"SIDECAR_PORT は1〜65535にしてください。"})
	}
	allowed := []string{}
	for _, part := range strings.Split(
		environ["SABA_VOICE_SIDECAR_ALLOWED_GUILD_IDS"], ",") {
		if trimmed := strings.TrimSpace(part); trimmed != "" {
			allowed = append(allowed, trimmed)
		}
	}
	backend, err := newDiscordSidecarBackend(
		environ["DISCORD_TOKEN"], environ)
	if err != nil {
		return cliError(err)
	}
	recordingEnabled := false
	switch strings.TrimSpace(
		environ["SABA_VOICE_RECORDING_ENABLED"]) {
	case "1", "true", "yes":
		recordingEnabled = true
	}
	service, err := newVoiceSidecarService(
		backend, token, recordingEnabled, allowed)
	if err != nil {
		return cliError(err)
	}
	server, listener, err := makeSidecarServer(
		bindHost, bindPort, service)
	if err != nil {
		return cliError(err)
	}
	backend.start()
	fmt.Printf("音声サイドカーを http://%s:%d で"+
		"待ち受けます（localhost限定）。\n", bindHost, bindPort)
	ctx, stop := signal.NotifyContext(context.Background(),
		os.Interrupt, syscall.SIGTERM)
	defer stop()
	go func() {
		<-ctx.Done()
		server.Shutdown(context.Background())
	}()
	serveErr := server.Serve(listener)
	backend.stop()
	if serveErr != nil && serveErr != http.ErrServerClosed {
		return cliError(serveErr)
	}
	return 0
}

// 📌 voice-sidecar サブコマンド
func cliVoiceSidecar(args []string) int {
	host := ""
	var port *int
	for i := 0; i < len(args); i++ {
		switch {
		case args[i] == "--host" && i+1 < len(args):
			host = args[i+1]
			i++
		case strings.HasPrefix(args[i], "--host="):
			host = strings.TrimPrefix(args[i], "--host=")
		case args[i] == "--port" && i+1 < len(args):
			value, err := strconv.Atoi(args[i+1])
			if err != nil {
				fmt.Fprintln(os.Stderr,
					"エラー: --port は整数にしてください:",
					args[i+1])
				return 2
			}
			port = &value
			i++
		case strings.HasPrefix(args[i], "--port="):
			raw := strings.TrimPrefix(args[i], "--port=")
			value, err := strconv.Atoi(raw)
			if err != nil {
				fmt.Fprintln(os.Stderr,
					"エラー: --port は整数にしてください:", raw)
				return 2
			}
			port = &value
		default:
			fmt.Fprintln(os.Stderr,
				"エラー: 知らない引数です:", args[i])
			return 2
		}
	}
	environ := map[string]string{}
	for _, entry := range os.Environ() {
		if key, value, ok := strings.Cut(entry, "="); ok {
			environ[key] = value
		}
	}
	return runSidecarFromEnv(environ, host, port)
}
