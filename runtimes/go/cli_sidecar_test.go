// 📌 音声サイドカー（単体バイナリ版）のテスト
package main

import (
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
	"time"
)

// 💡 テスト用バックエンド（正常系モック）
type mockSidecarBackend struct {
	isReady bool
	result  *ordered
	err     error
	sink    func(event *ordered)
	last    *sidecarRequest
}

func (mock *mockSidecarBackend) execute(
	request *sidecarRequest) (*ordered, error) {
	mock.last = request
	if mock.err != nil {
		return nil, mock.err
	}
	if mock.result != nil {
		return mock.result, nil
	}
	return newOrdered(
		"name", request.name, "guild_id", request.guildID,
		"status", sidecarInitialStatus()), nil
}

func (mock *mockSidecarBackend) ready() bool { return mock.isReady }

func (mock *mockSidecarBackend) setEventSink(
	sink func(event *ordered)) {
	mock.sink = sink
}

// 💡 JSON文字列を検証済み要求へ通す
func validateSidecarJSON(t *testing.T, text string,
	recording bool, allowed []string) (*sidecarRequest, error) {
	t.Helper()
	payload, err := decodeSidecarJSON([]byte(text))
	if err != nil {
		t.Fatal(err)
	}
	return validateSidecarRequest(payload, recording, allowed)
}

// 🧪 トークン必須とbearer照合
func TestSidecarTokenRequired(t *testing.T) {
	if _, err := newVoiceSidecarService(
		&mockSidecarBackend{}, "", false, nil); err == nil ||
		!strings.Contains(err.Error(),
			"SABA_VOICE_SIDECAR_TOKEN") {
		t.Fatalf("tokenなし: %v", err)
	}
	service, err := newVoiceSidecarService(
		&mockSidecarBackend{isReady: true},
		"dummy-token", false, nil)
	if err != nil {
		t.Fatal(err)
	}
	if !service.authorized("Bearer dummy-token") {
		t.Fatal("正しいトークンが通りません")
	}
	for _, header := range []string{
		"", "dummy-token", "Bearer wrong",
		"bearer dummy-token", "Bearer dummy-token ",
	} {
		if service.authorized(header) {
			t.Fatalf("通ってはいけない認証: %q", header)
		}
	}
	if got := sidecarJSONText(service.health()); got !=
		`{"ok": true, "name": "health", "status": "ready"}` {
		t.Fatalf("health: %s", got)
	}
}

// 🧪 要求検証（ホワイトリスト・ID・値域・録音opt-in）
func TestSidecarRequestValidation(t *testing.T) {
	// 💡 正常系は正規形へそろう
	request, err := validateSidecarJSON(t,
		`{"name":"speak","guild_id":"123","channel_id":null,`+
			`"args":["こんにちは"],"options":{}}`, false, nil)
	if err != nil {
		t.Fatal(err)
	}
	options := obj(request.options)
	if options["speaker"] != nil ||
		options["rate"] != 1.0 || options["volume"] != 1.0 {
		t.Fatalf("speak options: %v", options)
	}
	cases := []struct {
		name      string
		payload   string
		recording bool
		allowed   []string
		want      string
	}{
		{"未知項目", `{"name":"voice_status","guild_id":"123",` +
			`"extra":1}`, false, nil, "extra は書けません"},
		{"未知操作", `{"name":"explode","guild_id":"123"}`,
			false, nil, "使えない操作です"},
		{"guild_id不正", `{"name":"voice_status",` +
			`"guild_id":"abc"}`, false, nil, "guild_id"},
		{"許可外サーバー", `{"name":"voice_status",` +
			`"guild_id":"999"}`, false, []string{"123"},
			"このサーバーでは音声サイドカーを使えません"},
		{"話者一覧にargs", `{"name":"tts_speakers",` +
			`"args":[1]}`, false, nil, "付けないでください"},
		{"join args不一致", `{"name":"join_voice",` +
			`"guild_id":"123","channel_id":"456",` +
			`"args":["789"],"options":{}}`, false, nil,
			"args は [channel_id]"},
		{"join listen録音未有効", `{"name":"join_voice",` +
			`"guild_id":"123","channel_id":"456",` +
			`"args":["456"],"options":{"listen":true}}`,
			false, nil, "有効化されていません"},
		{"録音開始未有効", `{"name":"start_recording",` +
			`"guild_id":"123","channel_id":null,"args":[],` +
			`"options":{"consent_notice":"録音します",` +
			`"notice_channel_id":"456"}}`, false, nil,
			"有効化されていません"},
		{"告知先の旧名", `{"name":"start_recording",` +
			`"guild_id":"123","channel_id":null,"args":[],` +
			`"options":{"consent_notice":"録音します",` +
			`"notice_channel":"456"}}`, true, nil,
			"notice_channel は書けません"},
		{"channel_id非null", `{"name":"leave_voice",` +
			`"guild_id":"123","channel_id":"456","args":[],` +
			`"options":{}}`, false, nil, "null にしてください"},
		{"play URL", `{"name":"play","guild_id":"123",` +
			`"channel_id":null,` +
			`"args":["https://example.com/a.mp3"],` +
			`"options":{}}`, false, nil, "URLを再生できません"},
		{"volume範囲外", `{"name":"play","guild_id":"123",` +
			`"channel_id":null,"args":["audio/a.mp3"],` +
			`"options":{"volume":3}}`, false, nil,
			"volume は0〜2"},
		{"削除未有効", `{"name":"delete_recording",` +
			`"guild_id":"123","channel_id":null,` +
			`"args":["recordings/a.wav"],"options":{}}`,
			false, nil, "有効化されていません"},
		{"args型不正", `{"name":"voice_status",` +
			`"guild_id":"123","args":{}}`, false, nil,
			"args は配列"},
	}
	for _, testCase := range cases {
		_, err := validateSidecarJSON(t, testCase.payload,
			testCase.recording, testCase.allowed)
		if err == nil ||
			!strings.Contains(err.Error(), testCase.want) {
			t.Fatalf("%s: err=%v want %q",
				testCase.name, err, testCase.want)
		}
	}
	// 💡 speak の絶対上限2000文字
	long := strings.Repeat("あ", 2001)
	payload := fmt.Sprintf(
		`{"name":"speak","guild_id":"123","channel_id":null,`+
			`"args":[%q],"options":{}}`, long)
	if _, err := validateSidecarJSON(
		t, payload, false, nil); err == nil ||
		!strings.Contains(err.Error(), "2000文字以内") {
		t.Fatalf("speak上限: %v", err)
	}
	// 💡 オブジェクトでない要求
	if _, err := validateSidecarRequest(
		[]interface{}{}, false, nil); err == nil {
		t.Fatal("配列の要求が通っています")
	}
}

// 🧪 イベント保持・gap・長ポーリング
func TestSidecarEvents(t *testing.T) {
	mock := &mockSidecarBackend{isReady: true}
	service, err := newVoiceSidecarService(
		mock, "dummy-token", false, nil)
	if err != nil {
		t.Fatal(err)
	}
	empty := service.eventsSince(0, 0)
	if empty.get("next_seq") != int64(0) ||
		empty.get("gap") != false {
		t.Fatalf("empty events: %s", sidecarJSONText(empty))
	}
	mock.sink(newOrdered(
		"event", "playback_end", "guild_id", "123"))
	events := service.eventsSince(0, 0)
	if events.get("next_seq") != int64(1) {
		t.Fatalf("events: %s", sidecarJSONText(events))
	}
	// 💡 保持上限を超えると gap が立つ
	for i := 0; i < sidecarMaxEvents+5; i++ {
		mock.sink(newOrdered("event", "playback_end"))
	}
	if service.eventsSince(1, 0).get("gap") != true {
		t.Fatal("gap が立っていません")
	}
	// 💡 長ポーリングは新着で起きる
	latest := service.eventsSince(0, 0).get("next_seq").(int64)
	go func() {
		time.Sleep(50 * time.Millisecond)
		mock.sink(newOrdered("event", "recording_end"))
	}()
	started := time.Now()
	got := service.eventsSince(latest, 5)
	if len(got.get("events").([]interface{})) != 1 ||
		time.Since(started) > 2*time.Second {
		t.Fatalf("long poll: %s", sidecarJSONText(got))
	}
}

// 🧪 HTTP経路・認証・本文上限・正常系
func TestSidecarHTTP(t *testing.T) {
	mock := &mockSidecarBackend{isReady: true}
	service, err := newVoiceSidecarService(
		mock, "dummy-token", false, nil)
	if err != nil {
		t.Fatal(err)
	}
	server := httptest.NewServer(
		sidecarHTTPHandler{service: service})
	defer server.Close()
	call := func(method, path, body, token string) (int, string) {
		var reader io.Reader
		if body != "" {
			reader = strings.NewReader(body)
		}
		request, err := http.NewRequest(
			method, server.URL+path, reader)
		if err != nil {
			t.Fatal(err)
		}
		if token != "" {
			request.Header.Set("Authorization", "Bearer "+token)
		}
		response, err := http.DefaultClient.Do(request)
		if err != nil {
			t.Fatal(err)
		}
		defer response.Body.Close()
		raw, _ := io.ReadAll(response.Body)
		return response.StatusCode, string(raw)
	}
	if status, _ := call("GET", "/v1/voice/health",
		"", ""); status != 401 {
		t.Fatalf("認証なし health: %d", status)
	}
	if status, body := call("GET", "/v1/voice/health",
		"", "dummy-token"); status != 200 ||
		!strings.Contains(body, `"status": "ready"`) {
		t.Fatalf("health: %d %s", status, body)
	}
	if status, _ := call("GET", "/unknown",
		"", "dummy-token"); status != 404 {
		t.Fatalf("unknown: %d", status)
	}
	if status, _ := call("PUT", "/v1/voice",
		"", "dummy-token"); status != 405 {
		t.Fatalf("PUT: %d", status)
	}
	if status, body := call("POST", "/v1/voice",
		`{"name":"voice_status","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{}}`,
		"dummy-token"); status != 200 ||
		!strings.Contains(body, `"ok": true`) ||
		!strings.Contains(body, `"queue_count": 0`) {
		t.Fatalf("voice_status: %d %s", status, body)
	}
	if status, _ := call("POST", "/v1/voice",
		"not json", "dummy-token"); status != 400 {
		t.Fatalf("bad json: %d", status)
	}
	big := strings.Repeat("x", sidecarMaxBodyBytes+1)
	if status, _ := call("POST", "/v1/voice",
		big, "dummy-token"); status != 413 {
		t.Fatalf("big body: %d", status)
	}
	if status, _ := call("GET",
		"/v1/voice/events?since=abc", "",
		"dummy-token"); status != 400 {
		t.Fatalf("bad since: %d", status)
	}
	// 💡 localhost以外では待ち受けない
	if _, _, err := makeSidecarServer(
		"0.0.0.0", 8791, service); err == nil ||
		!strings.Contains(err.Error(), "localhost限定") {
		t.Fatalf("non-loopback bind: %v", err)
	}
}

// 💡 Discord RESTモック付きバックエンド
func sidecarTestBackend(t *testing.T,
	environ map[string]string) *discordSidecarBackend {
	t.Helper()
	discord := httptest.NewServer(http.HandlerFunc(
		func(writer http.ResponseWriter,
			request *http.Request) {
			writer.Header().Set("Content-Type",
				"application/json")
			switch request.URL.Path {
			case "/guilds/123":
				fmt.Fprint(writer,
					`{"id":"123","name":"テスト鯖"}`)
			case "/channels/456":
				fmt.Fprint(writer,
					`{"id":"456","guild_id":"123","type":2,`+
						`"name":"通話"}`)
			case "/channels/789":
				fmt.Fprint(writer,
					`{"id":"789","guild_id":"123","type":0,`+
						`"name":"告知"}`)
			case "/channels/999":
				fmt.Fprint(writer,
					`{"id":"999","guild_id":"555","type":2}`)
			default:
				writer.WriteHeader(404)
				fmt.Fprint(writer,
					`{"code":10008,"message":"Unknown"}`)
			}
		}))
	t.Cleanup(discord.Close)
	if environ == nil {
		environ = map[string]string{}
	}
	backend, err := newDiscordSidecarBackend(
		"dummy-discord-token", environ)
	if err != nil {
		t.Fatal(err)
	}
	backend.client.base = discord.URL
	backend.readyFlag.Store(true)
	return backend
}

// 💡 検証済み要求をバックエンドへ渡す
func executeSidecarJSON(t *testing.T,
	backend *discordSidecarBackend, payload string,
	recording bool) (*ordered, error) {
	t.Helper()
	request, err := validateSidecarJSON(
		t, payload, recording, nil)
	if err != nil {
		t.Fatal(err)
	}
	return backend.execute(request)
}

// 🧪 バックエンドの状態取得・未対応案内・状態競合
func TestSidecarBackendStates(t *testing.T) {
	backend := sidecarTestBackend(t, nil)
	result, err := executeSidecarJSON(t, backend,
		`{"name":"voice_status","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{}}`, false)
	if err != nil {
		t.Fatal(err)
	}
	status := result.get("status").(*ordered)
	if status.get("connected") != false ||
		status.get("queue_count") != 0 {
		t.Fatalf("status: %s", sidecarJSONText(result))
	}
	// 💡 join はチャンネル確認のうえで明示エラー（503）
	_, err = executeSidecarJSON(t, backend,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],"options":{}}`,
		false)
	if err == nil ||
		!strings.Contains(err.Error(), "単体バイナリ版") ||
		sidecarErrorStatus(err.Error()) != 503 {
		t.Fatalf("join: %v", err)
	}
	// 💡 他サーバーのチャンネルは拒否
	_, err = executeSidecarJSON(t, backend,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"999","args":["999"],"options":{}}`,
		false)
	if err == nil ||
		!strings.Contains(err.Error(), "ボイスチャンネルでは") {
		t.Fatalf("join other guild: %v", err)
	}
	// 💡 未参加の退出・一時停止は成功する
	for _, name := range []string{
		"leave_voice", "pause_playback",
		"resume_playback", "stop_playback",
	} {
		if _, err := executeSidecarJSON(t, backend,
			fmt.Sprintf(`{"name":%q,"guild_id":"123",`+
				`"channel_id":null,"args":[],"options":{}}`,
				name), false); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
	}
	// 💡 録音中でない停止は409
	_, err = executeSidecarJSON(t, backend,
		`{"name":"stop_recording","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{}}`, true)
	if err == nil || sidecarErrorStatus(err.Error()) != 409 {
		t.Fatalf("stop_recording: %v", err)
	}
	// 💡 見つからないサーバー
	_, err = executeSidecarJSON(t, backend,
		`{"name":"voice_status","guild_id":"424242",`+
			`"channel_id":null,"args":[],"options":{}}`, false)
	if err == nil ||
		!strings.Contains(err.Error(), "サーバーが見つかりません") {
		t.Fatalf("unknown guild: %v", err)
	}
	// 💡 speak はffmpegがあれば未参加409、無ければ案内エラー
	_, err = executeSidecarJSON(t, backend,
		`{"name":"speak","guild_id":"123","channel_id":null,`+
			`"args":["こんにちは"],"options":{}}`, false)
	if _, lookErr := exec.LookPath("ffmpeg"); lookErr == nil {
		if err == nil ||
			sidecarErrorStatus(err.Error()) != 409 {
			t.Fatalf("speak: %v", err)
		}
	} else if err == nil ||
		!strings.Contains(err.Error(), "ffmpeg") {
		t.Fatalf("speak without ffmpeg: %v", err)
	}
	// 💡 未接続（ready前）は503
	backend.readyFlag.Store(false)
	_, err = executeSidecarJSON(t, backend,
		`{"name":"voice_status","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{}}`, false)
	if err == nil || sidecarErrorStatus(err.Error()) != 503 {
		t.Fatalf("not ready: %v", err)
	}
}

// 🧪 話者一覧・文字起こし・録音削除（エンジンはモック）
func TestSidecarBackendEngines(t *testing.T) {
	voicevox := httptest.NewServer(http.HandlerFunc(
		func(writer http.ResponseWriter,
			request *http.Request) {
			if request.URL.Path != "/speakers" {
				writer.WriteHeader(404)
				return
			}
			fmt.Fprint(writer, `[{"name":"ずんだもん",`+
				`"speaker_uuid":"uuid-1","styles":[`+
				`{"name":"ノーマル","id":3},`+
				`{"name":"あまあま","id":1}]}]`)
		}))
	defer voicevox.Close()
	audioDir := t.TempDir()
	recordings := filepath.Join(audioDir, "recordings")
	if err := os.MkdirAll(recordings, 0o755); err != nil {
		t.Fatal(err)
	}
	audioPath := filepath.Join(recordings, "a.wav")
	if err := os.WriteFile(audioPath,
		[]byte("RIFF dummy"), 0o644); err != nil {
		t.Fatal(err)
	}
	environ := map[string]string{
		"SABA_TTS_URL":   voicevox.URL,
		"SABA_AUDIO_DIR": audioDir,
	}
	if runtime.GOOS != "windows" {
		script := filepath.Join(audioDir, "stt.sh")
		if err := os.WriteFile(script,
			[]byte("#!/bin/sh\necho '文字起こし結果'\n"),
			0o755); err != nil {
			t.Fatal(err)
		}
		environ["SABA_STT_COMMAND"] = script + " {input}"
	}
	backend := sidecarTestBackend(t, environ)
	result, err := executeSidecarJSON(t, backend,
		`{"name":"tts_speakers","guild_id":null,`+
			`"channel_id":null,"args":[],"options":{}}`, false)
	if err != nil {
		t.Fatal(err)
	}
	speakers := result.get("speakers").([]interface{})
	if len(speakers) != 2 ||
		speakers[0].(*ordered).get("id") != 3 {
		t.Fatalf("speakers: %s", sidecarJSONText(result))
	}
	if runtime.GOOS != "windows" {
		result, err = executeSidecarJSON(t, backend,
			`{"name":"transcribe_file","guild_id":"123",`+
				`"channel_id":null,`+
				`"args":["recordings/a.wav",`+
				`{"language":"ja","prompt":""}],`+
				`"options":{}}`, false)
		if err != nil {
			t.Fatal(err)
		}
		transcript := result.get("transcript").(*ordered)
		if transcript.get("text") != "文字起こし結果" ||
			transcript.get("language") != "ja" {
			t.Fatalf("transcript: %s",
				sidecarJSONText(result))
		}
	}
	result, err = executeSidecarJSON(t, backend,
		`{"name":"delete_recording","guild_id":"123",`+
			`"channel_id":null,`+
			`"args":["recordings/a.wav"],"options":{}}`, true)
	if err != nil {
		t.Fatal(err)
	}
	if result.get("deleted") != true {
		t.Fatalf("deleted: %s", sidecarJSONText(result))
	}
	if _, err := os.Stat(audioPath); !os.IsNotExist(err) {
		t.Fatal("録音ファイルが残っています")
	}
}

// 🧪 起動時の環境変数まわり（トークン・ポート・host）
func TestSidecarRunFromEnvErrors(t *testing.T) {
	if code := runSidecarFromEnv(
		map[string]string{}, "", nil); code != 1 {
		t.Fatalf("sidecar tokenなし: %d", code)
	}
	if code := runSidecarFromEnv(map[string]string{
		"SABA_VOICE_SIDECAR_TOKEN": "dummy",
	}, "", nil); code != 1 {
		t.Fatalf("discord tokenなし: %d", code)
	}
	if code := runSidecarFromEnv(map[string]string{
		"SABA_VOICE_SIDECAR_TOKEN": "dummy",
		"DISCORD_TOKEN":            "dummy",
		"SABA_VOICE_SIDECAR_PORT":  "abc",
	}, "", nil); code != 1 {
		t.Fatalf("port不正: %d", code)
	}
	port := 70000
	if code := runSidecarFromEnv(map[string]string{
		"SABA_VOICE_SIDECAR_TOKEN": "dummy",
		"DISCORD_TOKEN":            "dummy",
	}, "", &port); code != 1 {
		t.Fatalf("port範囲外: %d", code)
	}
	if code := runSidecarFromEnv(map[string]string{
		"SABA_VOICE_SIDECAR_TOKEN": "dummy",
		"DISCORD_TOKEN":            "dummy",
	}, "0.0.0.0", nil); code != 1 {
		t.Fatalf("non-loopback host: %d", code)
	}
}

// 🧪 コマンド分割（shlex相当）
func TestSplitCommand(t *testing.T) {
	parts, err := splitCommand(
		`my-tts --text {text} --out "{output}" 'a b' c\ d`)
	if err != nil {
		t.Fatal(err)
	}
	want := []string{
		"my-tts", "--text", "{text}", "--out", "{output}",
		"a b", "c d",
	}
	if runtime.GOOS == "windows" {
		want = []string{
			"my-tts", "--text", "{text}", "--out", "{output}",
			"a b", `c\`, "d",
		}
	}
	if strings.Join(parts, "|") != strings.Join(want, "|") {
		t.Fatalf("split: %q", parts)
	}
	if _, err := splitCommand(`my-tts "open`); err == nil {
		t.Fatal("閉じていない引用符が通っています")
	}
}

// 🧪 STTのHTTP送信（OpenAI互換モック）とメタデータ拒否
func TestSpeechToTextHTTP(t *testing.T) {
	var receivedBody string
	var receivedAuth string
	engine := httptest.NewServer(http.HandlerFunc(
		func(writer http.ResponseWriter,
			request *http.Request) {
			raw, _ := io.ReadAll(request.Body)
			receivedBody = string(raw)
			receivedAuth = request.Header.Get("Authorization")
			if request.URL.Path !=
				"/v1/audio/transcriptions" {
				writer.WriteHeader(404)
				return
			}
			fmt.Fprint(writer,
				`{"text":"こんにちは","language":"ja",`+
					`"duration":1.5}`)
		}))
	defer engine.Close()
	dir := t.TempDir()
	audioPath := filepath.Join(dir, "a.wav")
	if err := os.WriteFile(audioPath,
		[]byte("RIFF dummy"), 0o644); err != nil {
		t.Fatal(err)
	}
	stt := speechToTextFromEnv(map[string]string{
		"SABA_STT_URL":     engine.URL,
		"SABA_STT_API_KEY": "dummy-key",
	})
	transcript, err := stt.transcribe(audioPath, "ja", "")
	if err != nil {
		t.Fatal(err)
	}
	if transcript.text != "こんにちは" ||
		transcript.durationSeconds != 1.5 {
		t.Fatalf("transcript: %+v", transcript)
	}
	if !strings.Contains(receivedBody, `name="model"`) ||
		!strings.Contains(receivedBody, "whisper-1") ||
		!strings.Contains(receivedBody, `filename="a.wav"`) {
		t.Fatalf("multipart: %s", receivedBody)
	}
	if receivedAuth != "Bearer dummy-key" {
		t.Fatalf("auth: %q", receivedAuth)
	}
	// 💡 メタデータ宛先は送らない（接続自体しない）
	blocked := speechToTextFromEnv(map[string]string{
		"SABA_STT_URL": "http://169.254.169.254:9000",
	})
	if _, err := blocked.transcribe(
		audioPath, "", ""); err == nil ||
		!strings.Contains(err.Error(), "許可されていません") {
		t.Fatalf("metadata: %v", err)
	}
	// 💡 未設定は案内エラー
	unset := speechToTextFromEnv(map[string]string{})
	if _, err := unset.transcribe(audioPath, "", ""); err == nil ||
		!strings.Contains(err.Error(), "設定されていません") {
		t.Fatalf("unset: %v", err)
	}
}

// 🧪 TTSのVOICEVOX互換合成（モック）と未設定案内
func TestTextToSpeechVoicevox(t *testing.T) {
	engine := httptest.NewServer(http.HandlerFunc(
		func(writer http.ResponseWriter,
			request *http.Request) {
			switch request.URL.Path {
			case "/audio_query":
				fmt.Fprint(writer, `{"accent_phrases":[],`+
					`"speedScale":1.0}`)
			case "/synthesis":
				raw, _ := io.ReadAll(request.Body)
				var query map[string]interface{}
				if err := json.Unmarshal(
					raw, &query); err != nil ||
					query["speedScale"] != 1.2 {
					writer.WriteHeader(400)
					return
				}
				writer.Write([]byte("RIFF synthesized"))
			default:
				writer.WriteHeader(404)
			}
		}))
	defer engine.Close()
	tts := textToSpeechFromEnv(map[string]string{
		"SABA_TTS_URL": engine.URL,
	})
	path, err := tts.synthesize("こんにちは", nil, 1.2)
	if err != nil {
		t.Fatal(err)
	}
	defer os.Remove(path)
	raw, err := os.ReadFile(path)
	if err != nil || string(raw) != "RIFF synthesized" {
		t.Fatalf("audio: %q %v", raw, err)
	}
	unset := textToSpeechFromEnv(map[string]string{})
	if _, err := unset.synthesize(
		"こんにちは", nil, 1.0); err == nil ||
		!strings.Contains(err.Error(), "設定されていません") {
		t.Fatalf("unset: %v", err)
	}
	if _, err := unset.listSpeakers(); err == nil ||
		!strings.Contains(err.Error(), "設定されていません") {
		t.Fatalf("speakers unset: %v", err)
	}
}
