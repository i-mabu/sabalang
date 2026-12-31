// 📌 Go実行系の音声操作テスト
package main

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

// 💡 音声宣言付きbot宣言JSON
const voiceBotJSON = `"intents":["guilds","guild_voice_states"],` +
	`"speech_max_chars":200,` +
	`"speech_on_exceed":"error","voice_recording":true`

// 💡 音声action文JSONを作る
func voiceStmtJSON(name, args, options string) string {
	return `{"op":"action","name":"` + name +
		`","args":[` + args + `],"options":{` + options +
		`},"payload":null}`
}

// 🧪 音声操作のdry-run記録は正規形（既定値補完・告知前置き）
func TestVoiceDryRunRecords(t *testing.T) {
	vc := `{"kind":"record","items":[` +
		`["id",` + litJSON("vc1") + `],` +
		`["name",` + litJSON("通話") + `],` +
		`["type",` + litJSON("voice") + `]]}`
	body := `[` + strings.Join([]string{
		voiceStmtJSON("join_voice", vc,
			`"listen":{"kind":"literal","value":true}`),
		voiceStmtJSON("speak", litJSON("こんにちは"),
			`"rate":{"kind":"literal","value":1}`),
		voiceStmtJSON("play", litJSON("audio/chime.mp3"),
			`"volume":{"kind":"literal","value":0.8}`),
		voiceStmtJSON("pause_playback", "", ""),
		voiceStmtJSON("resume_playback", "", ""),
		voiceStmtJSON("stop_playback", "", ""),
		voiceStmtJSON("start_recording", "",
			`"consent_notice":`+litJSON("録音を開始します")+
				`,"max_seconds":{"kind":"literal","value":60}`+
				`,"transcribe":{"kind":"literal","value":true}`),
		voiceStmtJSON("stop_recording", "",
			`"transcribe":{"kind":"literal","value":true}`),
		voiceStmtJSON("leave_voice", "", ""),
	}, ",") + `]`
	vm := hostVM(t, voiceBotJSON, body, `[]`)
	if err := runDryRun(vm); err != nil {
		t.Fatal(err)
	}
	out, err := marshalJSONValue(vm.actions)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"kind":"action","name":"join_voice",` +
		`"guild_id":"dry-run-guild","channel_id":"vc1",` +
		`"args":["vc1"],"options":{"listen":true,"reason":""}},` +
		`{"kind":"action","name":"speak",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":["こんにちは"],` +
		`"options":{"speaker":null,"rate":1,"volume":1}},` +
		`{"kind":"action","name":"play",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":["audio/chime.mp3"],` +
		`"options":{"volume":0.8,"loop":false}},` +
		`{"kind":"action","name":"pause_playback",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":[],"options":{}},` +
		`{"kind":"action","name":"resume_playback",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":[],"options":{}},` +
		`{"kind":"action","name":"stop_playback",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":[],"options":{}},` +
		`{"kind":"send","text":"録音を開始します",` +
		`"channel":"dry-run-channel"},` +
		`{"kind":"action","name":"start_recording",` +
		`"guild_id":"dry-run-guild","channel_id":null,"args":[],` +
		`"options":{"consent_notice":"録音を開始します",` +
		`"notice_channel_id":"dry-run-channel",` +
		`"max_seconds":60,"language":"",` +
		`"transcribe":true,"keep_recording":false}},` +
		`{"kind":"action","name":"stop_recording",` +
		`"guild_id":"dry-run-guild","channel_id":null,"args":[],` +
		`"options":{"transcribe":true,` +
		`"keep_recording":false}},` +
		`{"kind":"action","name":"leave_voice",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":[],"options":{}}]`
	if string(out) != want {
		t.Errorf("dry-run記録が違います:\n got: %s\nwant: %s",
			out, want)
	}
}

// 🧪 宣言ゲートと引数検証（安全機構を落とさない）
func TestVoiceDeclarationGates(t *testing.T) {
	cases := []struct {
		bot  string
		body string
		want string
	}{
		// 🔐 voice_recording未宣言では録音開始不可
		{`"intents":["guild_voice_states"],` +
			`"speech_max_chars":200,` +
			`"speech_on_exceed":"error"`,
			`[` + voiceStmtJSON("start_recording", "",
				`"consent_notice":`+litJSON("録音します")) +
				`]`,
			"voice_recording"},
		// 🔐 intentsにguild_voice_statesが無ければ止める
		{`"speech_max_chars":200,"voice_recording":true`,
			`[` + voiceStmtJSON("leave_voice", "", "") + `]`,
			"guild_voice_states"},
		// 🔐 文字数上限（error）
		{voiceBotJSON,
			`[` + voiceStmtJSON("speak",
				litJSON(strings.Repeat("あ", 201)), "") + `]`,
			"200文字"},
		// 🔐 playのURL・上位パス
		{voiceBotJSON,
			`[` + voiceStmtJSON("play",
				litJSON("https://example.com/a.mp3"), "") +
				`]`,
			"URL"},
		{voiceBotJSON,
			`[` + voiceStmtJSON("play",
				litJSON("../secret.mp3"), "") + `]`,
			"相対パス"},
		// 🔐 空のspeak・範囲外・未知オプション
		{voiceBotJSON,
			`[` + voiceStmtJSON("speak", litJSON("  "), "") +
				`]`,
			"空"},
		{voiceBotJSON,
			`[` + voiceStmtJSON("play",
				litJSON("audio/a.mp3"),
				`"volume":{"kind":"literal","value":3}`) +
				`]`,
			"volume は0〜2"},
		{voiceBotJSON,
			`[` + voiceStmtJSON("speak", litJSON("x"),
				`"url":`+litJSON("https://x")) + `]`,
			"書けません。使えるのは rate、speaker、volume です"},
		// 🔐 consent_noticeなしの録音は不可
		{voiceBotJSON,
			`[` + voiceStmtJSON("start_recording", "", "") +
				`]`,
			"consent_notice"},
	}
	for _, tc := range cases {
		vm := hostVM(t, tc.bot, tc.body, `[]`)
		err := vm.runCommand("test",
			map[string]interface{}{}, testContext())
		if err == nil {
			t.Errorf("%s: エラーになっていません", tc.want)
		} else if !strings.Contains(err.Error(), tc.want) {
			t.Errorf("エラー文が違います: %v（want %s）",
				err, tc.want)
		}
	}
	// 💡 speech宣言が無ければ既定200文字で進み、
	// 💡 stop_recordingは宣言なしでも止められる
	vm := hostVM(t,
		`"intents":["guild_voice_states"]`,
		`[`+voiceStmtJSON("speak", litJSON("こんにちは"), "")+
			`,`+voiceStmtJSON("stop_recording", "", "")+`]`,
		`[]`)
	out := runTestCommand(t, vm)
	if !strings.Contains(out, `"speaker":null`) ||
		!strings.Contains(out, `"stop_recording"`) {
		t.Errorf("既定値で進んでいません: %s", out)
	}
	// 💡 truncateは上限で切り、splitは分割して記録する
	vm = hostVM(t,
		`"intents":["guild_voice_states"],`+
			`"speech_max_chars":200,`+
			`"speech_on_exceed":"truncate",`+
			`"voice_recording":true`,
		`[`+voiceStmtJSON("speak",
			litJSON(strings.Repeat("あ", 201)), "")+`]`,
		`[]`)
	out = runTestCommand(t, vm)
	if strings.Contains(out, strings.Repeat("あ", 201)) ||
		!strings.Contains(out, strings.Repeat("あ", 200)) {
		t.Errorf("truncateされていません: %s", out)
	}
	vm = hostVM(t,
		`"intents":["guild_voice_states"],`+
			`"speech_max_chars":6,`+
			`"speech_on_exceed":"split",`+
			`"voice_recording":true`,
		`[`+voiceStmtJSON("speak",
			litJSON("こんにちは。世界です"), "")+`]`,
		`[]`)
	out = runTestCommand(t, vm)
	if !strings.Contains(out, `"こんにちは。"`) ||
		!strings.Contains(out, `"世界です"`) {
		t.Errorf("splitされていません: %s", out)
	}
}

// 🧪 音声サイドカー設定の検証
func TestVoiceSidecarConfig(t *testing.T) {
	// 🔐 トークン未設定は明示エラー（黙って成功にしない）
	if _, _, err := voiceSidecarConfig(
		map[string]string{}); err == nil ||
		!strings.Contains(err.Error(),
			"SABA_VOICE_SIDECAR_TOKEN") {
		t.Errorf("トークン未設定を拒否できていません: %v", err)
	}
	// 💡 接続先の既定は http://127.0.0.1:8791
	target, _, err := voiceSidecarConfig(map[string]string{
		"SABA_VOICE_SIDECAR_TOKEN": "dummy-token"})
	if err != nil || target != "http://127.0.0.1:8791" {
		t.Errorf("既定の接続先が違います: %s %v", target, err)
	}
	// 🔐 外部ホスト・経路付きは拒否し、トークンの値は出さない
	for _, rawURL := range []string{
		"https://example.com",
		"http://127.0.0.1:8791/voice",
		"http://user:pass@127.0.0.1:8791",
	} {
		if _, _, err := voiceSidecarConfig(map[string]string{
			"SABA_VOICE_SIDECAR_URL":   rawURL,
			"SABA_VOICE_SIDECAR_TOKEN": "dummy-token",
		}); err == nil ||
			!strings.Contains(err.Error(), "localhost") ||
			strings.Contains(err.Error(), "dummy-token") {
			t.Errorf("不正な接続先を拒否できていません: %s %v",
				rawURL, err)
		}
	}
}

// 🧪 音声サイドカーへの委譲（実HTTP・localhost）
func TestVoiceSidecarDelegate(t *testing.T) {
	var gotPath, gotAuth string
	var gotPayload map[string]interface{}
	server := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			gotPath = r.URL.Path
			gotAuth = r.Header.Get("Authorization")
			raw, _ := io.ReadAll(r.Body)
			_ = json.Unmarshal(raw, &gotPayload)
			w.Header().Set("Content-Type", "application/json")
			_, _ = w.Write([]byte(`{"ok":true}`))
		}))
	defer server.Close()
	environ := map[string]string{
		"SABA_VOICE_SIDECAR_URL":   server.URL,
		"SABA_VOICE_SIDECAR_TOKEN": "dummy-token",
	}
	_, err := delegateVoiceAction(newOrdered(
		"kind", "action", "name", "join_voice",
		"guild_id", "g1", "channel_id", "vc1",
		"args", []interface{}{"vc1"},
		"options", newOrdered(
			"listen", true, "reason", "")), environ, nil)
	if err != nil {
		t.Fatal(err)
	}
	if gotPath != "/v1/voice" ||
		gotAuth != "Bearer dummy-token" {
		t.Errorf("委譲先が違います: %s %s", gotPath, gotAuth)
	}
	// 💡 本文は正規形からkindを除いた形
	if _, exists := gotPayload["kind"]; exists ||
		gotPayload["name"] != "join_voice" ||
		gotPayload["guild_id"] != "g1" ||
		gotPayload["channel_id"] != "vc1" {
		t.Errorf("委譲本文が違います: %v", gotPayload)
	}
	options := obj(gotPayload["options"])
	if options["listen"] != true || options["reason"] != "" {
		t.Errorf("optionsが違います: %v", options)
	}
	// 💡 実接続ホスト（actionCall）からも委譲できる
	bot := map[string]interface{}{
		"intents":          []interface{}{"guild_voice_states"},
		"speech_max_chars": float64(200),
		"speech_on_exceed": "error",
		"voice_recording":  true,
	}
	t.Setenv("SABA_VOICE_SIDECAR_URL", server.URL)
	t.Setenv("SABA_VOICE_SIDECAR_TOKEN", "dummy-token")
	vm, err := newVM(&IR{Bot: bot})
	if err != nil {
		t.Fatal(err)
	}
	client := &discordClient{ir: &IR{Bot: bot}, vm: vm}
	context := map[string]interface{}{
		"guild":   map[string]interface{}{"id": "g1"},
		"channel": map[string]interface{}{"id": "c1"},
	}
	err = client.actionCall("leave_voice",
		[]interface{}{}, map[string]interface{}{}, nil,
		context)
	if err != nil {
		t.Fatal(err)
	}
	if gotPayload["name"] != "leave_voice" ||
		gotPayload["channel_id"] != nil {
		t.Errorf("actionCall委譲が違います: %v", gotPayload)
	}
}

// 🧪 サイドカーの拒否・接続失敗・未設定は明示エラー
func TestVoiceSidecarFailures(t *testing.T) {
	action := newOrdered(
		"kind", "action", "name", "play",
		"guild_id", "g1", "channel_id", nil,
		"args", []interface{}{"audio/a.mp3"},
		"options", newOrdered("volume", float64(1),
			"loop", false))
	refused := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			w.Header().Set("Content-Type", "application/json")
			w.WriteHeader(http.StatusConflict)
			_, _ = w.Write([]byte(
				`{"ok":false,"error":` +
					`"まだVCに参加していません。"}`))
		}))
	defer refused.Close()
	_, err := delegateVoiceAction(action, map[string]string{
		"SABA_VOICE_SIDECAR_URL":   refused.URL,
		"SABA_VOICE_SIDECAR_TOKEN": "dummy-token",
	}, nil)
	if err == nil ||
		!strings.Contains(err.Error(),
			"まだVCに参加していません。") {
		t.Errorf("拒否をそのまま出せていません: %v", err)
	}
	// 🔐 接続失敗（閉じたポート）
	down := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {}))
	downURL := down.URL
	down.Close()
	_, err = delegateVoiceAction(action, map[string]string{
		"SABA_VOICE_SIDECAR_URL":   downURL,
		"SABA_VOICE_SIDECAR_TOKEN": "dummy-token",
	}, nil)
	if err == nil ||
		!strings.Contains(err.Error(),
			"音声サイドカーへ接続できませんでした") {
		t.Errorf("接続失敗を明示できていません: %v", err)
	}
	// 🔐 未設定
	_, err = delegateVoiceAction(action,
		map[string]string{}, nil)
	if err == nil ||
		!strings.Contains(err.Error(),
			"SABA_VOICE_SIDECAR_TOKEN") {
		t.Errorf("未設定を明示できていません: %v", err)
	}
}

// 🧪 映像操作の正規化・パス検査・Goサイドカー明示エラー
func TestVideoVoiceActions(t *testing.T) {
	body := `[` + strings.Join([]string{
		voiceStmtJSON("start_video", litJSON("video/clip.mp4"),
			`"loop":{"kind":"literal","value":true}`),
		voiceStmtJSON("stop_video", "", ""),
	}, ",") + `]`
	vm := hostVM(t, voiceBotJSON, body, `[]`)
	if err := runDryRun(vm); err != nil {
		t.Fatal(err)
	}
	out, err := marshalJSONValue(vm.actions)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"kind":"action","name":"start_video",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":["video/clip.mp4"],"options":{"loop":true}},` +
		`{"kind":"action","name":"stop_video",` +
		`"guild_id":"dry-run-guild","channel_id":null,` +
		`"args":[],"options":{}}]`
	if string(out) != want {
		t.Fatalf("映像dry-runが正規形ではありません:\n%s\n%s", out, want)
	}
	for _, bad := range []string{
		"https://example.com/a.mp4", "/tmp/a.mp4",
		"../a.mp4", "video/a.txt",
	} {
		if err := checkVideoPath(bad); err == nil {
			t.Errorf("不正な動画パスを通しました: %s", bad)
		}
	}
	if sidecarErrorStatus(videoUnsupportedError) != 503 {
		t.Errorf("映像未対応は503にしてください")
	}
	if !strings.Contains(sidecarDaveRequiredError().Error(),
		"saba-rust voice-sidecar") {
		t.Errorf("DAVE案内にRust単体版がありません")
	}
	status := sidecarInitialStatus()
	if status.get("streaming") != false ||
		status.get("stream") != "" {
		t.Errorf("初期状態に映像項目がありません: %v", status)
	}
}
