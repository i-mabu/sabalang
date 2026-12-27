// 📌 Discord接続の単体テスト（ペイロード組み立てとREST・Gateway）
package main

import (
	"bufio"
	"crypto/sha1"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"
)

// 💡 記録用RESTサーバー
type recordedRequest struct {
	method string
	path   string
	auth   string
	body   map[string]interface{}
	raw    string
}

// 💡 テスト用Discordクライアントと記録用サーバーを作る
func testDiscord(t *testing.T, irJSON string) (
	*discordClient, *[]recordedRequest) {
	t.Helper()
	requests := &[]recordedRequest{}
	server := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			raw, _ := io.ReadAll(r.Body)
			record := recordedRequest{method: r.Method,
				path: r.URL.Path, auth: r.Header.Get("Authorization"),
				raw: string(raw)}
			_ = json.Unmarshal(raw, &record.body)
			*requests = append(*requests, record)
			w.Header().Set("Content-Type", "application/json")
			switch {
			case strings.Contains(r.URL.Path, "/callback"):
				fmt.Fprint(w, `{"resource":{"message":`+
					`{"id":"555","channel_id":"111"}}}`)
			case strings.HasSuffix(r.URL.Path, "/messages"):
				fmt.Fprint(w, `{"id":"555","channel_id":"111"}`)
			case strings.Contains(r.URL.Path, "@original"):
				fmt.Fprint(w, `{"id":"555","channel_id":"111",`+
					`"components":[]}`)
			default:
				fmt.Fprint(w, `{}`)
			}
		}))
	t.Cleanup(server.Close)
	ir, err := parseIR([]byte(irJSON))
	if err != nil {
		t.Fatal(err)
	}
	vm, err := newVM(ir)
	if err != nil {
		t.Fatal(err)
	}
	client := newDiscordClient(ir, vm, "test-token")
	client.base = server.URL
	client.appID = "999"
	client.botID = "888"
	client.logf = func(string, ...interface{}) {}
	return client, requests
}

// 💡 最小のIR JSON
const testIRJSON = `{"format":"sabalang-ir","version":4,` +
	`"bot":{"name":"t","intents":["guilds","guild_messages",` +
	`"message_content"],"prefix":"!"},` +
	`"handlers":[` +
	`{"event":"button","target_id":"yes","body":[` +
	`{"op":"reply","value":{"kind":"literal","value":"はい"},` +
	`"payload":null,"ephemeral":true}]},` +
	`{"event":"select","target_id":"fruit","body":[` +
	`{"op":"reply","value":{"kind":"template","parts":["選択:",` +
	`{"kind":"var","name":"selected"}]},"payload":null,` +
	`"ephemeral":true}]},` +
	`{"event":"modal","target_id":"feedback","body":[` +
	`{"op":"reply","value":{"kind":"template","parts":["感想:",` +
	`{"kind":"var","name":"message"}]},"payload":null,` +
	`"ephemeral":true}]}],` +
	`"commands":[` +
	`{"name":"ping","path":["ping"],"description":"応答",` +
	`"options":[],"body":[{"op":"reply",` +
	`"value":{"kind":"literal","value":"pong"},"payload":null,` +
	`"ephemeral":false}]},` +
	`{"name":"guide","path":["guide"],"description":"案内",` +
	`"options":[],"body":[{"op":"reply","value":null,` +
	`"ephemeral":false,"payload":{"content":null,"embeds":[],` +
	`"buttons":[],"selects":[],"poll":null,"reference":null,` +
	`"stickers":[],"media_urls":[],"pages":[` +
	`{"content":{"kind":"literal","value":"1ページ"},"embeds":[]},` +
	`{"content":{"kind":"literal","value":"2ページ"},"embeds":[]}],` +
	`"timeout":null,"owner_only":false,"allow_mentions":[],` +
	`"allow_targets":[]}}]}],` +
	`"command_groups":[],"stores":[],"schedules":[],` +
	`"modals":[{"id":"feedback","title":"感想","fields":[` +
	`{"name":"message","label":"感想","style":"paragraph",` +
	`"required":true,"placeholder":null,"default":null,` +
	`"min_length":null,"max_length":500,"kind":"text",` +
	`"description":null}]}],` +
	`"context_menus":[{"name":"プロフィール",` +
	`"kind":"context_user","options":[],"body":[{"op":"reply",` +
	`"value":{"kind":"template","parts":[` +
	`{"kind":"property","target":{"kind":"var","name":"target"},` +
	`"name":"display_name"}]},"payload":null,"ephemeral":true}]}],` +
	`"prefix_commands":[{"name":"echo","aliases":["e"],` +
	`"prefix":"!","options":[{"name":"text","type":"string",` +
	`"required":true}],"body":[{"op":"reply",` +
	`"value":{"kind":"template","parts":["echo:",` +
	`{"kind":"var","name":"text"}]},"payload":null,` +
	`"ephemeral":false}]}],` +
	`"reminders":[],"histories":[],"functions":[]}`

// 🧪 トークンなし・不正トークンは日本語エラーで止まる
func TestTokenErrors(t *testing.T) {
	ir, err := parseIR([]byte(testIRJSON))
	if err != nil {
		t.Fatal(err)
	}
	vm, err := newVM(ir)
	if err != nil {
		t.Fatal(err)
	}
	err = runDiscord(ir, vm, "")
	if err == nil ||
		!strings.Contains(err.Error(), "DISCORD_TOKENが設定されていません") {
		t.Errorf("トークンなしで止まっていません: %v", err)
	}
	server := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			w.WriteHeader(http.StatusUnauthorized)
			fmt.Fprint(w, `{"message":"401: Unauthorized","code":0}`)
		}))
	defer server.Close()
	client := newDiscordClient(ir, vm, "bad-token")
	client.base = server.URL
	err = client.verifyToken()
	if err == nil ||
		!strings.Contains(err.Error(), "DISCORD_TOKENが正しくありません") {
		t.Errorf("不正トークンで止まっていません: %v", err)
	}
	if strings.Contains(err.Error(), "bad-token") {
		t.Error("エラーにトークンが含まれています")
	}
}

// 🧪 intents変換とGateway URLの固定
func TestIntentsAndGatewayURL(t *testing.T) {
	bits, err := intentBits(map[string]interface{}{
		"intents": []interface{}{"guilds", "message_content"}})
	if err != nil || bits != (1<<0)|(1<<15) {
		t.Errorf("intents変換が違います: %d %v", bits, err)
	}
	if _, err := intentBits(map[string]interface{}{
		"intents": []interface{}{"no_such"}}); err == nil {
		t.Error("知らないintentsを受け付けています")
	}
	for _, raw := range []string{
		"wss://gateway.discord.gg", "wss://gateway.discord.com",
	} {
		if err := validateGatewayURL(raw); err != nil {
			t.Errorf("%s を拒否しています: %v", raw, err)
		}
	}
	for _, raw := range []string{
		"wss://example.com", "https://gateway.discord.gg",
		"wss://discord.gg.example.com",
	} {
		if err := validateGatewayURL(raw); err == nil {
			t.Errorf("%s を受け付けています", raw)
		}
	}
}

// 🧪 コマンド登録JSON（入れ子・context menu・オプション制限）
func TestCommandJSON(t *testing.T) {
	irJSON := `{"format":"sabalang-ir","version":4,` +
		`"bot":{"name":"t","intents":["guilds"]},"handlers":[],` +
		`"commands":[` +
		`{"name":"show","path":["point","show"],` +
		`"description":"確認","options":[{"name":"count",` +
		`"type":"integer","description":"件数","required":true,` +
		`"minimum":1,"maximum":10,"choices":[],` +
		`"autocomplete":"suggest"}],"body":[]},` +
		`{"name":"ping","path":["ping"],"description":"応答",` +
		`"guild_only":true,"options":[],"body":[]}],` +
		`"command_groups":[{"name":"point","path":["point"],` +
		`"description":"ポイント","commands":["show"],` +
		`"groups":[]}],"stores":[],"schedules":[],"modals":[],` +
		`"context_menus":[{"name":"引用","kind":"context_message",` +
		`"options":[],"body":[]}],"prefix_commands":[],` +
		`"reminders":[],"histories":[],"functions":[]}`
	client, requests := testDiscord(t, irJSON)
	commands := client.commandJSON()
	encoded, _ := marshalJSONValue(commands)
	for _, want := range []string{
		`"description":"ポイント","name":"point"`,
		`"name":"show"`, `"type":1`, `"type":4`,
		`"min_value":1`, `"max_value":10`, `"autocomplete":true`,
		`"contexts":[0]`, `"name":"引用","type":3`,
	} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("登録JSONに %s がありません: %s", want, encoded)
		}
	}
	client.registerCommands()
	if len(*requests) != 1 ||
		(*requests)[0].method != "PUT" ||
		(*requests)[0].path != "/applications/999/commands" ||
		(*requests)[0].auth != "Bot test-token" {
		t.Errorf("コマンド登録の宛先が違います: %+v", *requests)
	}
}

// 🧪 Discord向けpayload（メンション無効化・部品・投票・ページ）
func TestDiscordMessagePayload(t *testing.T) {
	action := newOrdered("kind", "reply", "text", "こんにちは",
		"embeds", []interface{}{newOrdered(
			"title", "題", "color", "#5865F2",
			"fields", []interface{}{})},
		"buttons", []interface{}{newOrdered(
			"id", "yes", "label", "はい", "style", "success",
			"url", nil, "emoji", nil, "disabled", false)},
		"selects", []interface{}{newOrdered(
			"id", "fruit", "kind", "string",
			"placeholder", "果物",
			"options", []interface{}{newOrdered(
				"value", "apple", "label", "りんご",
				"description", nil, "emoji", "🍎",
				"default", true)},
			"min_values", float64(1), "max_values", float64(2),
			"disabled", false, "channel_types", []interface{}{},
			"default", nil)},
		"poll", newOrdered("question", "どちら",
			"answers", []interface{}{newOrdered(
				"text", "A", "emoji", nil)},
			"duration_hours", float64(48), "multiple", true),
		"pages", []interface{}{},
		"payload", newOrdered(
			"reference", "123",
			"stickers", []interface{}{"456"},
			"media_urls", []interface{}{[]interface{}{
				"image", "https://example.com/a.png"}},
			"allow_mentions", []interface{}{},
			"allow_targets", []interface{}{}))
	data, err := discordMessagePayload(action, false)
	if err != nil {
		t.Fatal(err)
	}
	encoded, _ := marshalJSONValue(data)
	for _, want := range []string{
		`"allowed_mentions":{"parse":[]}`,
		`"color":5793266`, `"custom_id":"yes"`, `"style":3`,
		`"custom_id":"fruit"`, `"type":3`,
		`"poll_media":{"text":"A"}`, `"duration":48`,
		`"allow_multiselect":true`,
		`"message_reference":{"fail_if_not_exists":false,` +
			`"message_id":"123"}`,
		`"sticker_ids":["456"]`,
		`https://example.com/a.png`,
	} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("payloadに %s がありません: %s", want, encoded)
		}
	}
	// 🔐 許可宣言がある場合だけメンションを通す
	mentions := allowedMentions(map[string]interface{}{
		"allow_mentions": []interface{}{"everyone", "replied_user"},
		"allow_targets": []interface{}{
			map[string]interface{}{"id": "42"}}})
	if fmt.Sprint(mentions["parse"]) != "[everyone]" ||
		mentions["replied_user"] != true ||
		fmt.Sprint(mentions["users"]) != "[42]" {
		t.Errorf("allowed_mentionsが違います: %v", mentions)
	}
	// 💡 ページ付きは最初のページとページ送りボタン
	pageAction := newOrdered("kind", "reply", "text", "",
		"embeds", []interface{}{}, "buttons", []interface{}{},
		"selects", []interface{}{}, "poll", nil,
		"pages", []interface{}{
			newOrdered("content", "1ページ", "embeds",
				[]interface{}{}),
			newOrdered("content", "2ページ", "embeds",
				[]interface{}{})},
		"payload", newOrdered("allow_mentions", []interface{}{},
			"allow_targets", []interface{}{}))
	pageData, err := discordMessagePayload(pageAction, false)
	if err != nil {
		t.Fatal(err)
	}
	pageEncoded, _ := marshalJSONValue(pageData)
	for _, want := range []string{
		`"content":"1ページ"`, `"custom_id":"page_prev"`,
		`"label":"1 / 2"`, `"custom_id":"page_next"`,
	} {
		if !strings.Contains(string(pageEncoded), want) {
			t.Errorf("ページpayloadに %s がありません: %s",
				want, pageEncoded)
		}
	}
}

// 🧪 silent送信は通知抑制flags（4096）になり、既定と編集では立たない
func TestSilentSendFlags(t *testing.T) {
	makeAction := func(silent interface{}) *ordered {
		payload := newOrdered(
			"allow_mentions", []interface{}{},
			"allow_targets", []interface{}{})
		if silent != nil {
			payload.set("silent", silent)
		}
		return newOrdered("kind", "send", "text", "静かに送る",
			"embeds", []interface{}{}, "buttons", []interface{}{},
			"selects", []interface{}{}, "poll", nil,
			"pages", []interface{}{}, "payload", payload)
	}
	// 🔕 silent=trueだけflags 4096が立つ
	data, err := discordMessagePayload(makeAction(true), false)
	if err != nil {
		t.Fatal(err)
	}
	if data["flags"] != 4096 {
		t.Errorf("silentのflagsが違います: %v", data["flags"])
	}
	// 💡 ephemeral（64）とはビットORで合成する
	addMessageFlag(data, 64)
	if data["flags"] != 4096|64 {
		t.Errorf("flagsの合成が違います: %v", data["flags"])
	}
	// 💡 既定（欠落・false）と編集ではflagsを付けない
	for _, action := range []*ordered{
		makeAction(nil), makeAction(false),
	} {
		plain, err := discordMessagePayload(action, false)
		if err != nil {
			t.Fatal(err)
		}
		if _, exists := plain["flags"]; exists {
			t.Errorf("既定でflagsが付いています: %v", plain)
		}
	}
	edited, err := discordMessagePayload(makeAction(true), true)
	if err != nil {
		t.Fatal(err)
	}
	if _, exists := edited["flags"]; exists {
		t.Errorf("編集でflagsが付いています: %v", edited)
	}
}

// 🧪 モーダルJSON（テキスト・選択・ファイル）
func TestModalJSON(t *testing.T) {
	action := newOrdered("kind", "show_modal", "modal", "form",
		"title", "申請",
		"fields", []interface{}{
			newOrdered("name", "memo", "label", "メモ",
				"style", "paragraph", "required", true,
				"kind", "text", "max_length", float64(100)),
			newOrdered("name", "who", "label", "担当",
				"required", true, "kind", "user_select"),
			newOrdered("name", "shot", "label", "画像",
				"required", false, "kind", "file_upload"),
		}, "defaults", nil)
	encoded, _ := marshalJSONValue(modalJSON(action))
	for _, want := range []string{
		`"custom_id":"form"`, `"type":4`, `"style":2`,
		`"type":18`, `"type":5`, `"type":19`,
	} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("モーダルJSONに %s がありません: %s",
				want, encoded)
		}
	}
}

// 💡 インタラクションの土台データ
func interactionData(typ float64,
	inner map[string]interface{}) map[string]interface{} {
	return map[string]interface{}{
		"id": "777", "token": "interaction-token",
		"type": typ, "data": inner,
		"channel_id": "111", "guild_id": "222",
		"member": map[string]interface{}{
			"user": map[string]interface{}{
				"id": "333", "username": "tester"}},
		"message": map[string]interface{}{
			"id": "555", "channel_id": "111",
			"content": "元メッセージ"},
	}
}

// 🧪 スラッシュ・ボタン・選択・モーダル・context menuの応答
func TestInteractionDispatch(t *testing.T) {
	client, requests := testDiscord(t, testIRJSON)
	client.handleInteraction(interactionData(2,
		map[string]interface{}{"name": "ping", "type": float64(1)}))
	client.handleInteraction(interactionData(3,
		map[string]interface{}{"custom_id": "yes",
			"component_type": float64(2)}))
	client.handleInteraction(interactionData(3,
		map[string]interface{}{"custom_id": "fruit",
			"component_type": float64(3),
			"values":         []interface{}{"apple"}}))
	client.handleInteraction(interactionData(5,
		map[string]interface{}{"custom_id": "feedback",
			"components": []interface{}{map[string]interface{}{
				"type": float64(1),
				"components": []interface{}{
					map[string]interface{}{
						"type":      float64(4),
						"custom_id": "message",
						"value":     "よかった"}}}}}))
	client.handleInteraction(interactionData(2,
		map[string]interface{}{"name": "プロフィール",
			"type": float64(2), "target_id": "444",
			"resolved": map[string]interface{}{
				"users": map[string]interface{}{
					"444": map[string]interface{}{
						"id": "444", "username": "target",
						"global_name": "対象さん"}}}}))
	if len(*requests) != 5 {
		t.Fatalf("応答数が違います: %d %+v",
			len(*requests), *requests)
	}
	wants := []string{"pong", "はい", "選択:apple", "感想:よかった",
		"対象さん"}
	for i, want := range wants {
		record := (*requests)[i]
		if !strings.Contains(record.path, "/callback") ||
			!strings.Contains(record.raw, want) {
			t.Errorf("%d件目の応答が違います: %s %s",
				i, record.path, record.raw)
		}
	}
	// 💡 ephemeralはflags 64になる
	if !strings.Contains((*requests)[1].raw, `"flags":64`) {
		t.Errorf("ephemeralが付いていません: %s",
			(*requests)[1].raw)
	}
}

// 🧪 ページ送りボタンで2ページ目へ更新する
func TestPageTurn(t *testing.T) {
	client, requests := testDiscord(t, testIRJSON)
	client.handleInteraction(interactionData(2,
		map[string]interface{}{"name": "guide", "type": float64(1)}))
	client.handleInteraction(interactionData(3,
		map[string]interface{}{"custom_id": "page_next",
			"component_type": float64(2)}))
	if len(*requests) != 2 {
		t.Fatalf("応答数が違います: %+v", *requests)
	}
	if !strings.Contains((*requests)[0].raw, "1ページ") ||
		!strings.Contains((*requests)[1].raw, "2ページ") ||
		!strings.Contains((*requests)[1].raw, `"type":7`) {
		t.Errorf("ページ送りが違います: %s / %s",
			(*requests)[0].raw, (*requests)[1].raw)
	}
}

// 🧪 prefixコマンドと通常メッセージ
func TestPrefixCommand(t *testing.T) {
	client, requests := testDiscord(t, testIRJSON)
	client.handleMessage(map[string]interface{}{
		"id": "600", "channel_id": "111", "guild_id": "222",
		"content": "!echo こんにちは 世界",
		"author": map[string]interface{}{
			"id": "333", "username": "tester", "bot": false},
	})
	if len(*requests) != 1 ||
		(*requests)[0].path != "/channels/111/messages" ||
		!strings.Contains((*requests)[0].raw,
			"echo:こんにちは 世界") ||
		!strings.Contains((*requests)[0].raw,
			`"message_id":"600"`) {
		t.Errorf("prefixコマンドの応答が違います: %+v", *requests)
	}
	// 💡 Botのメッセージには反応しない
	client.handleMessage(map[string]interface{}{
		"id": "601", "channel_id": "111", "content": "!echo x",
		"author": map[string]interface{}{
			"id": "888", "username": "bot", "bot": true},
	})
	if len(*requests) != 1 {
		t.Errorf("Botメッセージへ反応しています: %+v", *requests)
	}
}

// 🧪 scheduleの次回時刻とreminderの期限
func TestScheduleAndReminderTimes(t *testing.T) {
	now := time.Date(2026, 12, 25, 8, 0, 0, 0, time.UTC)
	next, err := nextDaily("07:00", "Asia/Tokyo", now)
	if err != nil {
		t.Fatal(err)
	}
	// 💡 日本時間7時はUTC前日22時。8時UTC時点では翌日分
	want := time.Date(2026, 12, 25, 22, 0, 0, 0, time.UTC)
	if !next.Equal(want) {
		t.Errorf("daily次回が違います: %v want %v", next, want)
	}
	due := reminderDue(map[string]interface{}{
		"delay_seconds": float64(60)}, nil, now)
	if !due.Equal(now.Add(time.Minute)) {
		t.Errorf("reminder期限が違います: %v", due)
	}
	saved := map[string]interface{}{
		"due_at": float64(now.Add(time.Hour).Unix())}
	due = reminderDue(map[string]interface{}{
		"delay_seconds": float64(60)}, saved, now)
	if !due.Equal(now.Add(time.Hour)) {
		t.Errorf("保存済みreminder期限が違います: %v", due)
	}
}

// 🧪 WebSocketの握手・分割フレーム・ping/pong・送信マスク
func TestWebSocketClient(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			hijacker, ok := w.(http.Hijacker)
			if !ok {
				return
			}
			conn, bufrw, err := hijacker.Hijack()
			if err != nil {
				return
			}
			defer conn.Close()
			key := r.Header.Get("Sec-WebSocket-Key")
			sum := sha1.Sum([]byte(key +
				"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"))
			accept := base64.StdEncoding.EncodeToString(sum[:])
			fmt.Fprintf(bufrw,
				"HTTP/1.1 101 Switching Protocols\r\n"+
					"Upgrade: websocket\r\n"+
					"Connection: Upgrade\r\n"+
					"Sec-WebSocket-Accept: %s\r\n\r\n", accept)
			_ = bufrw.Flush()
			reader := bufrw.Reader
			// 💡 pingと分割テキストを送る
			writeServerFrame(conn, 0x9, []byte("pi"), true)
			writeServerFrame(conn, 0x1, []byte("hel"), false)
			writeServerFrame(conn, 0x0, []byte("lo"), true)
			// 💡 pongとクライアントのテキストを読む
			for i := 0; i < 2; i++ {
				opcode, payload := readClientFrame(t, reader)
				if opcode == 0x1 {
					writeServerFrame(conn, 0x1,
						append([]byte("echo:"), payload...), true)
				}
			}
			writeServerFrame(conn, 0x8,
				[]byte{0x03, 0xe8}, true)
		}))
	defer server.Close()
	wsURL := "ws" + strings.TrimPrefix(server.URL, "http") + "/"
	ws, err := dialWebSocket(wsURL)
	if err != nil {
		t.Fatal(err)
	}
	message, err := ws.readMessage()
	if err != nil || string(message) != "hello" {
		t.Fatalf("分割フレームを読めていません: %q %v",
			message, err)
	}
	if err := ws.writeText([]byte("saba")); err != nil {
		t.Fatal(err)
	}
	message, err = ws.readMessage()
	if err != nil || string(message) != "echo:saba" {
		t.Fatalf("エコーが違います: %q %v", message, err)
	}
	_, err = ws.readMessage()
	closeErr, ok := err.(*wsCloseError)
	if !ok || closeErr.code != 1000 {
		t.Errorf("終了コードが違います: %v", err)
	}
}

// 💡 テスト用サーバーフレームを書く
func writeServerFrame(w io.Writer, opcode byte,
	payload []byte, fin bool) {
	head := opcode
	if fin {
		head |= 0x80
	}
	frame := []byte{head}
	if len(payload) < 126 {
		frame = append(frame, byte(len(payload)))
	} else {
		frame = append(frame, 126,
			byte(len(payload)>>8), byte(len(payload)))
	}
	frame = append(frame, payload...)
	_, _ = w.Write(frame)
}

// 💡 テスト用にクライアントフレームを読む（マスク必須）
func readClientFrame(t *testing.T,
	reader *bufio.Reader) (byte, []byte) {
	t.Helper()
	head := make([]byte, 2)
	if _, err := io.ReadFull(reader, head); err != nil {
		t.Errorf("フレームを読めません: %v", err)
		return 0, nil
	}
	if head[1]&0x80 == 0 {
		t.Error("クライアントフレームがマスクされていません")
	}
	length := int(head[1] & 0x7f)
	if length == 126 {
		buf := make([]byte, 2)
		_, _ = io.ReadFull(reader, buf)
		length = int(binary.BigEndian.Uint16(buf))
	}
	mask := make([]byte, 4)
	_, _ = io.ReadFull(reader, mask)
	payload := make([]byte, length)
	_, _ = io.ReadFull(reader, payload)
	for i := range payload {
		payload[i] ^= mask[i%4]
	}
	return head[0] & 0x0f, payload
}
