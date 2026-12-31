// 📌 Discord実接続（GatewayとREST API、標準ライブラリのみ）
// 🔐 接続先はdiscord.comとDiscordのGatewayホストだけに固定する
// 🔐 トークンはランタイムだけが環境変数から読み、IRからは見えない
package main

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"mime/multipart"
	"net/http"
	"net/url"
	"os"
	"os/signal"
	"runtime"
	"sort"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"syscall"
	"time"
)

// 💡 REST APIの接続先はここに固定する（IRからは変えられない）
const discordAPIBase = "https://discord.com/api/v10"

// 📌 Discord接続の状態
type discordClient struct {
	token      string
	base       string
	httpClient *http.Client
	ir         *IR
	vm         *VM
	logf       func(format string, args ...interface{})

	// 💡 VM実行とアクション送信は直列化してstoreの競合を防ぐ
	mu      sync.Mutex
	appID   string
	botID   string
	started time.Time
	pingMs  atomic.Int64
	done    chan struct{}

	cacheMu     sync.RWMutex
	guildNames  map[string]string
	knownGuilds map[string]bool
	channels    map[string]map[string]interface{}
	// 💡 prefix判定用: サーバー→ロールID→権限ビット列とBotのロール
	guildRoles map[string]map[string]uint64
	botRoles   map[string][]string
	// 💡 IR v5実接続の文脈・ギルド全体・VC状態・presence送信
	currentExec    *execContext
	guildCache     map[string]map[string]interface{}
	voiceStates    map[string]map[string]interface{}
	presenceSender func(map[string]interface{}) error

	readyDone    bool
	voiceUsed    *bool
	voicePolling bool
	schedulesOn  bool
	scheduleStop chan struct{}
	// 💡 登録済みのサーバー限定コマンド先（watchで消えた分を掃除する）
	registeredGuilds map[string]bool
	// 💡 ホットリロード（--watch）の設定。nilなら監視しない
	watch          *watchConfig
	watchStarted   bool
	reminderTimers map[string]*time.Timer
	ownerOnly      map[string]string
	pageStates     map[string]*pageState
	cooldowns      cooldownTracker
}

// 💡 ページ送りの状態（メッセージごと）
type pageState struct {
	pages   []interface{}
	current int
	ownerID string
	payload map[string]interface{}
}

// 💡 実行中アクションの送信先
type execContext struct {
	channelID   string
	guildID     string
	messageID   string
	interaction *interactionState
	base        map[string]interface{}
}

// 💡 インタラクションへの応答状態
type interactionState struct {
	id        string
	token     string
	responded bool
	deferred  bool
}

// 💡 Discord接続の入れ物を作る
func newDiscordClient(ir *IR, vm *VM, token string) *discordClient {
	client := &discordClient{
		token: token, base: discordAPIBase,
		httpClient: &http.Client{Timeout: 30 * time.Second},
		ir:         ir, vm: vm, started: time.Now(),
		done:             make(chan struct{}),
		guildNames:       map[string]string{},
		knownGuilds:      map[string]bool{},
		channels:         map[string]map[string]interface{}{},
		guildRoles:       map[string]map[string]uint64{},
		botRoles:         map[string][]string{},
		guildCache:       map[string]map[string]interface{}{},
		voiceStates:      map[string]map[string]interface{}{},
		reminderTimers:   map[string]*time.Timer{},
		registeredGuilds: map[string]bool{},
		ownerOnly:        map[string]string{},
		pageStates:       map[string]*pageState{},
		logf: func(format string, args ...interface{}) {
			fmt.Fprintf(os.Stderr, format+"\n", args...)
		},
	}
	if vm != nil {
		vm.host = client
	}
	return client
}

// 📌 実接続の入口（トークンが無い・不正なら日本語エラーで止まる）
func runDiscord(ir *IR, vm *VM, token string) error {
	return runDiscordWatch(ir, vm, token, nil)
}

// 💡 ホットリロード付きの実接続（watch が nil なら通常接続）
func runDiscordWatch(ir *IR, vm *VM, token string,
	watch *watchConfig) error {
	if strings.TrimSpace(token) == "" {
		return fmt.Errorf(
			"DISCORD_TOKENが設定されていません。" +
				"環境変数DISCORD_TOKENにBotトークンを設定するか、" +
				"--dry-runで動作確認してください。")
	}
	intents, err := intentBits(ir.Bot)
	if err != nil {
		return err
	}
	client := newDiscordClient(ir, vm, strings.TrimSpace(token))
	client.watch = watch
	defer close(client.done)
	// 💡 まずRESTでトークンを確かめ、不正なら接続前に止める
	if err := client.verifyToken(); err != nil {
		return err
	}
	ctx, stop := signal.NotifyContext(context.Background(),
		os.Interrupt, syscall.SIGTERM)
	defer stop()
	client.logf("Discordへ接続します（bot: %s）。終了はCtrl+Cです。",
		str(ir.Bot, "name"))
	return client.gatewayLoop(ctx, intents)
}

// 💡 intents名をGatewayのビットへ変換する（知らない名前は止める）
func intentBits(bot map[string]interface{}) (int, error) {
	bits := map[string]int{
		"guilds": 1 << 0, "guild_members": 1 << 1,
		"guild_moderation": 1 << 2, "guild_bans": 1 << 2,
		"guild_emojis_and_stickers":     1 << 3,
		"guild_integrations":            1 << 4,
		"guild_webhooks":                1 << 5,
		"guild_invites":                 1 << 6,
		"guild_voice_states":            1 << 7,
		"guild_presences":               1 << 8,
		"guild_messages":                1 << 9,
		"guild_reactions":               1 << 10,
		"guild_typing":                  1 << 11,
		"direct_messages":               1 << 12,
		"direct_reactions":              1 << 13,
		"direct_typing":                 1 << 14,
		"message_content":               1 << 15,
		"guild_scheduled_events":        1 << 16,
		"auto_moderation_configuration": 1 << 20,
		"auto_moderation_execution":     1 << 21,
	}
	total := 0
	for _, name := range list(bot, "intents") {
		bit, ok := bits[toText(name)]
		if !ok {
			return 0, fmt.Errorf(
				"知らないintentsです: %s。bot宣言のintentsを確認してください。",
				toText(name))
		}
		total |= bit
	}
	if total == 0 {
		// 💡 宣言が無い場合は最低限のguildsだけで接続する
		total = bits["guilds"]
	}
	return total, nil
}

// 📌 Discord APIのエラー（日本語で伝える）
type discordAPIError struct {
	status  int
	code    float64
	message string
}

// 💡 状況に合わせた日本語の説明と次の一手を付ける
func (e *discordAPIError) Error() string {
	switch e.status {
	case http.StatusUnauthorized:
		return "DISCORD_TOKENが正しくありません。" +
			"Discord Developer PortalでBotトークンを確認し、" +
			"環境変数DISCORD_TOKENへ設定し直してください。"
	case http.StatusForbidden:
		return fmt.Sprintf(
			"Discordに権限が足りません（HTTP 403）: %s。"+
				"Botのロール権限と招待時の権限を確認してください。",
			e.message)
	case http.StatusNotFound:
		return fmt.Sprintf(
			"Discordの対象が見つかりません（HTTP 404）: %s。"+
				"チャンネルやメッセージが消えていないか確認してください。",
			e.message)
	default:
		return fmt.Sprintf(
			"Discord APIがエラーを返しました（HTTP %d）: %s",
			e.status, e.message)
	}
}

// 💡 REST APIを1件呼ぶ（429だけ待って再試行し、他は繰り返さない）
func (c *discordClient) rest(method, path string,
	body interface{}) (int, []byte, error) {
	if !strings.HasPrefix(path, "/") || strings.Contains(path, "://") {
		return 0, nil, fmt.Errorf("Discord APIの宛先が正しくありません。")
	}
	var payload []byte
	if body != nil {
		var err error
		payload, err = marshalJSONValue(body)
		if err != nil {
			return 0, nil, err
		}
	}
	for attempt := 0; ; attempt++ {
		var reader io.Reader
		if payload != nil {
			reader = strings.NewReader(string(payload))
		}
		req, err := http.NewRequest(method, c.base+path, reader)
		if err != nil {
			return 0, nil, err
		}
		req.Header.Set("Authorization", "Bot "+c.token)
		req.Header.Set("User-Agent", "DiscordBot "+
			"(https://github.com/sabalang/sabalang, go-runtime)")
		if payload != nil {
			req.Header.Set("Content-Type", "application/json")
		}
		resp, err := c.httpClient.Do(req)
		if err != nil {
			return 0, nil, fmt.Errorf(
				"Discordへ接続できませんでした。" +
					"ネットワークを確認してください。")
		}
		data, _ := io.ReadAll(io.LimitReader(resp.Body, 4<<20))
		_ = resp.Body.Close()
		if resp.StatusCode == http.StatusTooManyRequests &&
			attempt < 3 {
			wait := retryAfterSeconds(data)
			if wait > 30 {
				wait = 30
			}
			c.logf("Discordのレート制限のため %.1f 秒待ちます。", wait)
			time.Sleep(time.Duration(wait * float64(time.Second)))
			continue
		}
		if resp.StatusCode >= 400 {
			apiErr := &discordAPIError{status: resp.StatusCode}
			var parsed map[string]interface{}
			if json.Unmarshal(data, &parsed) == nil {
				apiErr.code = asFloat(parsed["code"])
				apiErr.message = str(parsed, "message")
			}
			if apiErr.message == "" {
				apiErr.message = "理由は返ってきませんでした"
			}
			return resp.StatusCode, data, apiErr
		}
		return resp.StatusCode, data, nil
	}
}

// 💡 レート制限の待ち秒数を読む
func retryAfterSeconds(data []byte) float64 {
	var parsed map[string]interface{}
	if json.Unmarshal(data, &parsed) == nil {
		if v := asFloat(parsed["retry_after"]); v > 0 {
			return v
		}
	}
	return 1
}

// 💡 理由付きREST（監査ログ理由ヘッダーを付ける）
func (c *discordClient) restReason(method, path string,
	body interface{}, reason string) (int, []byte, error) {
	if reason == "" {
		return c.rest(method, path, body)
	}
	// 💡 理由はクエリではなくヘッダーで送るため専用経路を使う
	return c.restWithHeaders(method, path, body,
		map[string]string{
			"X-Audit-Log-Reason": url.QueryEscape(
				truncateRunes(reason, 512))})
}

// 💡 追加ヘッダー付きREST
func (c *discordClient) restWithHeaders(method, path string,
	body interface{},
	extra map[string]string) (int, []byte, error) {
	if !strings.HasPrefix(path, "/") || strings.Contains(path, "://") {
		return 0, nil, fmt.Errorf("Discord APIの宛先が正しくありません。")
	}
	var payload []byte
	if body != nil {
		var err error
		payload, err = marshalJSONValue(body)
		if err != nil {
			return 0, nil, err
		}
	}
	for attempt := 0; ; attempt++ {
		var reader io.Reader
		if payload != nil {
			reader = strings.NewReader(string(payload))
		}
		req, err := http.NewRequest(method, c.base+path, reader)
		if err != nil {
			return 0, nil, err
		}
		req.Header.Set("Authorization", "Bot "+c.token)
		req.Header.Set("User-Agent", "DiscordBot "+
			"(https://github.com/sabalang/sabalang, go-runtime)")
		if payload != nil {
			req.Header.Set("Content-Type", "application/json")
		}
		for name, value := range extra {
			req.Header.Set(name, value)
		}
		resp, err := c.httpClient.Do(req)
		if err != nil {
			return 0, nil, fmt.Errorf(
				"Discordへ接続できませんでした。" +
					"ネットワークを確認してください。")
		}
		data, _ := io.ReadAll(io.LimitReader(resp.Body, 4<<20))
		_ = resp.Body.Close()
		if resp.StatusCode == http.StatusTooManyRequests &&
			attempt < 3 {
			wait := retryAfterSeconds(data)
			if wait > 30 {
				wait = 30
			}
			time.Sleep(time.Duration(wait * float64(time.Second)))
			continue
		}
		if resp.StatusCode >= 400 {
			apiErr := &discordAPIError{status: resp.StatusCode}
			var parsed map[string]interface{}
			if json.Unmarshal(data, &parsed) == nil {
				apiErr.code = asFloat(parsed["code"])
				apiErr.message = str(parsed, "message")
			}
			if apiErr.message == "" {
				apiErr.message = "理由は返ってきませんでした"
			}
			return resp.StatusCode, data, apiErr
		}
		return resp.StatusCode, data, nil
	}
}

// 💡 添付ファイル付きmultipart REST
func (c *discordClient) restMultipart(method, path string,
	payload map[string]interface{},
	files []attachmentFile) (map[string]interface{}, error) {
	var buffer bytes.Buffer
	writer := multipart.NewWriter(&buffer)
	encoded, err := marshalJSONValue(payload)
	if err != nil {
		return nil, err
	}
	if err := writer.WriteField("payload_json",
		string(encoded)); err != nil {
		return nil, err
	}
	for i, file := range files {
		part, err := writer.CreateFormFile(
			fmt.Sprintf("files[%d]", i), file.filename)
		if err != nil {
			return nil, err
		}
		if _, err := part.Write(file.data); err != nil {
			return nil, err
		}
	}
	if err := writer.Close(); err != nil {
		return nil, err
	}
	for attempt := 0; ; attempt++ {
		req, err := http.NewRequest(method, c.base+path,
			bytes.NewReader(buffer.Bytes()))
		if err != nil {
			return nil, err
		}
		req.Header.Set("Authorization", "Bot "+c.token)
		req.Header.Set("User-Agent", "DiscordBot "+
			"(https://github.com/sabalang/sabalang, go-runtime)")
		req.Header.Set("Content-Type", writer.FormDataContentType())
		resp, err := c.httpClient.Do(req)
		if err != nil {
			return nil, fmt.Errorf(
				"Discordへ接続できませんでした。" +
					"ネットワークを確認してください。")
		}
		data, _ := io.ReadAll(io.LimitReader(resp.Body, 4<<20))
		_ = resp.Body.Close()
		if resp.StatusCode == http.StatusTooManyRequests &&
			attempt < 3 {
			wait := retryAfterSeconds(data)
			if wait > 30 {
				wait = 30
			}
			time.Sleep(time.Duration(wait * float64(time.Second)))
			continue
		}
		if resp.StatusCode >= 400 {
			apiErr := &discordAPIError{status: resp.StatusCode}
			var parsed map[string]interface{}
			if json.Unmarshal(data, &parsed) == nil {
				apiErr.code = asFloat(parsed["code"])
				apiErr.message = str(parsed, "message")
			}
			if apiErr.message == "" {
				apiErr.message = "理由は返ってきませんでした"
			}
			return nil, apiErr
		}
		out := map[string]interface{}{}
		if len(data) > 0 {
			_ = json.Unmarshal(data, &out)
		}
		return out, nil
	}
}

// 💡 RESTの応答をJSON配列として読む
func (c *discordClient) restList(method, path string,
	body interface{}) ([]interface{}, error) {
	_, data, err := c.rest(method, path, body)
	if err != nil {
		return nil, err
	}
	out := []interface{}{}
	if len(data) > 0 {
		_ = json.Unmarshal(data, &out)
	}
	return out, nil
}

// 💡 RESTの応答をJSONオブジェクトとして読む
func (c *discordClient) restJSON(method, path string,
	body interface{}) (map[string]interface{}, error) {
	_, data, err := c.rest(method, path, body)
	if err != nil {
		return nil, err
	}
	out := map[string]interface{}{}
	if len(data) > 0 {
		_ = json.Unmarshal(data, &out)
	}
	return out, nil
}

// 💡 トークンを確かめ、BotとアプリケーションのIDを取る
func (c *discordClient) verifyToken() error {
	me, err := c.restJSON("GET", "/users/@me", nil)
	if err != nil {
		return err
	}
	c.botID = str(me, "id")
	c.appID = c.botID
	if app, err := c.restJSON(
		"GET", "/applications/@me", nil); err == nil {
		if id := str(app, "id"); id != "" {
			c.appID = id
		}
	}
	return nil
}

// 💡 GatewayのURLはDiscordのホストだけ受け付ける
func validateGatewayURL(raw string) error {
	u, err := url.Parse(raw)
	if err != nil || u.Scheme != "wss" {
		return fmt.Errorf("GatewayのURLが正しくありません。")
	}
	host := strings.ToLower(u.Hostname())
	if host == "discord.gg" || strings.HasSuffix(host, ".discord.gg") ||
		host == "discord.com" ||
		strings.HasSuffix(host, ".discord.com") {
		return nil
	}
	return fmt.Errorf(
		"Gatewayの接続先がDiscordではないため止めました: %s", host)
}

// 💡 Gatewayの接続先をRESTで取る
func (c *discordClient) gatewayURL() (string, error) {
	info, err := c.restJSON("GET", "/gateway/bot", nil)
	if err != nil {
		return "", err
	}
	raw := str(info, "url")
	if err := validateGatewayURL(raw); err != nil {
		return "", err
	}
	return raw, nil
}

// 💡 Gateway URLへ版と符号化を付ける
func gatewayDialURL(raw string) string {
	if strings.Contains(raw, "?") {
		return raw
	}
	return strings.TrimSuffix(raw, "/") + "/?v=10&encoding=json"
}

// 📌 Gatewayセッション（再開用）
type gatewaySession struct {
	id        string
	resumeURL string
	seq       int64
	hasSeq    bool
}

// 💡 切断されても待って再接続する（認証・intents系の失敗は止める）
func (c *discordClient) gatewayLoop(
	ctx context.Context, intents int) error {
	session := &gatewaySession{}
	backoff := time.Second
	for {
		connected, fatal, err := c.gatewayOnce(ctx, session, intents)
		if ctx.Err() != nil {
			return nil
		}
		if fatal {
			return err
		}
		if connected {
			backoff = time.Second
		}
		if err != nil {
			c.logf("Gatewayから切断されました: %v。%s後に再接続します。",
				err, backoff)
		}
		select {
		case <-ctx.Done():
			return nil
		case <-time.After(backoff):
		}
		if backoff < 60*time.Second {
			backoff *= 2
		}
	}
}

// 💡 Identifyの本文を組み立てる（プレゼンス宣言があれば含める）
func (c *discordClient) identifyPayload(intents int) map[string]interface{} {
	d := map[string]interface{}{
		"token": c.token, "intents": intents,
		"properties": map[string]interface{}{
			"os": runtime.GOOS, "browser": "sabalang-go",
			"device": "sabalang-go",
		},
	}
	status := str(c.ir.Bot, "presence_status")
	activity := str(c.ir.Bot, "presence_activity")
	text := str(c.ir.Bot, "presence_text")
	if status != "" || text != "" {
		if status == "" {
			status = "online"
		}
		activities := []interface{}{}
		if text != "" {
			types := map[string]int{"playing": 0, "streaming": 1,
				"listening": 2, "watching": 3, "competing": 5}
			activities = append(activities, map[string]interface{}{
				"name": text, "type": types[activity]})
		}
		d["presence"] = map[string]interface{}{
			"since": nil, "status": status,
			"activities": activities, "afk": false}
	}
	return map[string]interface{}{"op": 2, "d": d}
}

// 💡 Gatewayへ1回接続し、切断までイベントを受ける
func (c *discordClient) gatewayOnce(ctx context.Context,
	session *gatewaySession, intents int) (bool, bool, error) {
	rawURL := session.resumeURL
	resuming := session.id != "" && rawURL != ""
	if !resuming {
		var err error
		rawURL, err = c.gatewayURL()
		if err != nil {
			return false, false, err
		}
	} else if err := validateGatewayURL(rawURL); err != nil {
		return false, true, err
	}
	ws, err := dialWebSocket(gatewayDialURL(rawURL))
	if err != nil {
		return false, false, err
	}
	defer ws.close(1000)
	c.presenceSender = func(payload map[string]interface{}) error {
		encoded, err := marshalJSONValue(payload)
		if err != nil {
			return err
		}
		return ws.writeText(encoded)
	}
	defer func() { c.presenceSender = nil }()
	// 💡 終了指示で読み取り待ちも解けるようにする
	go func() {
		<-ctx.Done()
		ws.close(1000)
	}()
	ws.setReadDeadline(time.Now().Add(30 * time.Second))
	helloRaw, err := ws.readMessage()
	if err != nil {
		return false, false, err
	}
	var hello map[string]interface{}
	if json.Unmarshal(helloRaw, &hello) != nil ||
		int(asFloat(hello["op"])) != 10 {
		return false, false, fmt.Errorf(
			"Gatewayの最初の応答が想定と違いました。")
	}
	interval := time.Duration(
		asFloat(obj(hello["d"])["heartbeat_interval"])) *
		time.Millisecond
	if interval <= 0 {
		interval = 41 * time.Second
	}
	var lastAck atomic.Int64
	lastAck.Store(time.Now().UnixNano())
	var lastSent atomic.Int64
	stopHeartbeat := make(chan struct{})
	defer close(stopHeartbeat)
	sendHeartbeat := func() {
		var seq interface{}
		if session.hasSeq {
			seq = session.seq
		}
		payload, _ := marshalJSONValue(
			map[string]interface{}{"op": 1, "d": seq})
		lastSent.Store(time.Now().UnixNano())
		_ = ws.writeText(payload)
	}
	go func() {
		// 💡 最初のheartbeatは間隔の中でずらして送る
		timer := time.NewTimer(interval / 2)
		defer timer.Stop()
		for {
			select {
			case <-stopHeartbeat:
				return
			case <-ctx.Done():
				return
			case <-timer.C:
				if time.Since(time.Unix(0, lastAck.Load())) >
					interval*2+10*time.Second {
					c.logf("Gatewayの応答が無いため再接続します。")
					ws.close(1000)
					return
				}
				sendHeartbeat()
				timer.Reset(interval)
			}
		}
	}()
	var authPayload map[string]interface{}
	if resuming {
		authPayload = map[string]interface{}{"op": 6,
			"d": map[string]interface{}{
				"token": c.token, "session_id": session.id,
				"seq": session.seq}}
	} else {
		authPayload = c.identifyPayload(intents)
	}
	encoded, _ := marshalJSONValue(authPayload)
	if err := ws.writeText(encoded); err != nil {
		return false, false, err
	}
	connected := false
	for {
		ws.setReadDeadline(time.Now().Add(interval*2 + 20*time.Second))
		raw, err := ws.readMessage()
		if err != nil {
			if ctx.Err() != nil {
				return connected, false, nil
			}
			if closeErr, ok := err.(*wsCloseError); ok {
				if msg, fatal := gatewayCloseMessage(
					closeErr.code); fatal {
					return connected, true, fmt.Errorf("%s", msg)
				}
				// 💡 再開できない切断ではセッションを捨てる
				if closeErr.code == 4007 || closeErr.code == 4009 {
					session.id = ""
					session.resumeURL = ""
					session.hasSeq = false
				}
			}
			return connected, false, err
		}
		var packet map[string]interface{}
		if json.Unmarshal(raw, &packet) != nil {
			continue
		}
		if packet["s"] != nil {
			session.seq = int64(asFloat(packet["s"]))
			session.hasSeq = true
		}
		switch int(asFloat(packet["op"])) {
		case 11:
			now := time.Now()
			lastAck.Store(now.UnixNano())
			if sent := lastSent.Load(); sent > 0 {
				c.pingMs.Store(
					now.Sub(time.Unix(0, sent)).Milliseconds())
			}
		case 1:
			sendHeartbeat()
		case 7:
			return connected, false, fmt.Errorf(
				"Discordから再接続の指示がありました")
		case 9:
			if packet["d"] != true {
				session.id = ""
				session.resumeURL = ""
				session.hasSeq = false
			}
			// 💡 無効セッションの直後は少し待ってから繋ぎ直す
			time.Sleep(2 * time.Second)
			return connected, false, fmt.Errorf(
				"Gatewayのセッションが無効になりました")
		case 0:
			event := str(packet, "t")
			data := obj(packet["d"])
			if event == "READY" {
				connected = true
				session.id = str(data, "session_id")
				session.resumeURL = str(data, "resume_gateway_url")
				c.onReady(data)
			} else if event == "RESUMED" {
				connected = true
				c.logf("Gatewayへ再接続しました。")
				c.runSimpleHandler("reconnect", c.baseContext(nil),
					&execContext{})
			} else {
				c.dispatchEvent(event, data)
			}
		}
	}
}

// 💡 再接続しても直らない切断理由を日本語にする
func gatewayCloseMessage(code int) (string, bool) {
	switch code {
	case 4004:
		return "DISCORD_TOKENが正しくありません。" +
			"Discord Developer PortalでBotトークンを確認してください。", true
	case 4010, 4011:
		return "Gatewayのシャード設定が合いません。" +
			"Botの規模に対してシャーディングが必要です。", true
	case 4012:
		return "GatewayのAPI版が合いません。" +
			"実行系を更新してください。", true
	case 4013:
		return "intentsの指定が正しくありません。" +
			"bot宣言のintentsを確認してください。", true
	case 4014:
		return "許可されていないintentsが含まれています。" +
			"Discord Developer Portalで特権intents" +
			"（message_content等）を有効化してください。", true
	}
	return "", false
}

// 💡 READY時の初期化（コマンド登録・schedule・reminder・readyハンドラ）
func (c *discordClient) onReady(data map[string]interface{}) {
	if user := obj(data["user"]); user != nil {
		c.botID = str(user, "id")
	}
	if app := obj(data["application"]); app != nil &&
		str(app, "id") != "" {
		c.appID = str(app, "id")
	}
	c.cacheMu.Lock()
	for _, gv := range list(data, "guilds") {
		if g := obj(gv); g != nil {
			c.knownGuilds[str(g, "id")] = true
		}
	}
	c.cacheMu.Unlock()
	if c.readyDone {
		c.runSimpleHandler("reconnect", c.baseContext(nil),
			&execContext{})
		return
	}
	c.readyDone = true
	c.logf("Discordへ接続しました（bot: %s）。", str(c.ir.Bot, "name"))
	c.registerCommands()
	c.startVoiceEventPolling()
	c.startSchedules()
	c.armPersistedReminders()
	c.startWatch()
	c.runSimpleHandler("ready", c.baseContext(nil), &execContext{})
}

// 💡 全イベント共通のbot情報を含むコンテキストを作る
func (c *discordClient) baseContext(
	extra map[string]interface{}) map[string]interface{} {
	ctx := map[string]interface{}{
		"bot": map[string]interface{}{
			"id": c.botID, "name": str(c.ir.Bot, "name"),
			"ping":        float64(c.pingMs.Load()),
			"uptime":      float64(int(time.Since(c.started).Seconds())),
			"permissions": []interface{}{},
		},
		"guild":   map[string]interface{}{"id": "dm"},
		"voice":   initialVoiceStatus(),
		"member":  nil,
		"author":  nil,
		"channel": nil,
		"message": nil,
	}
	for k, v := range extra {
		ctx[k] = v
	}
	if guild := obj(ctx["guild"]); guild != nil {
		if bot := obj(ctx["bot"]); bot != nil {
			bot["permissions"] = c.botPermissionNames(str(guild, "id"))
		}
	}
	return ctx
}

// 💡 ユーザーオブジェクトをSabaLangから読める形にする
func userObject(user map[string]interface{}) map[string]interface{} {
	if user == nil {
		return nil
	}
	name := str(user, "username")
	display := str(user, "global_name")
	if display == "" {
		display = name
	}
	return map[string]interface{}{
		"id": str(user, "id"), "name": name, "username": name,
		"display_name":  display,
		"mention":       "<@" + str(user, "id") + ">",
		"bot":           user["bot"] == true,
		"roles":         []interface{}{},
		"role_ids":      []interface{}{},
		"permissions":   []interface{}{},
		"voice_channel": nil,
	}
}

// 💡 メンバーオブジェクトをSabaLangから読める形にする
func memberObject(member, user map[string]interface{},
) map[string]interface{} {
	out := userObject(user)
	if out == nil {
		out = map[string]interface{}{}
	}
	if member != nil {
		if nick := str(member, "nick"); nick != "" {
			out["display_name"] = nick
			out["nick"] = nick
		}
		roles := list(member, "roles")
		if roles == nil {
			roles = []interface{}{}
		}
		out["roles"] = roles
		out["role_ids"] = roles
		if perms := str(member, "permissions"); perms != "" {
			out["permissions"] = permissionNames(perms)
		}
		if member["user"] != nil && out["id"] == "" {
			return memberObject(member, obj(member["user"]))
		}
	}
	return out
}

// 💡 ギルドのロール表からメンバー権限名を補う
func (c *discordClient) memberObjectInGuild(
	member, user map[string]interface{},
	guildID string) map[string]interface{} {
	out := memberObject(member, user)
	if out == nil {
		return nil
	}
	if perms, ok := out["permissions"].([]interface{}); ok &&
		len(perms) > 0 {
		return out
	}
	c.cacheMu.RLock()
	roles, known := c.guildRoles[guildID]
	bits := uint64(0)
	if known {
		bits = roles[guildID]
		for _, rv := range listOf(out["role_ids"]) {
			bits |= roles[toText(rv)]
		}
	}
	c.cacheMu.RUnlock()
	if known {
		out["permissions"] = permissionNames(
			strconv.FormatUint(bits, 10))
	}
	// 💡 VC状態が分かればvoice_channelへ入れる
	c.cacheMu.RLock()
	if state := c.voiceStates[guildID+"/"+str(out, "id")]; state != nil &&
		str(state, "channel_id") != "" {
		out["voice_channel"] = c.channelObjectLocked(
			str(state, "channel_id"))
	}
	c.cacheMu.RUnlock()
	return out
}

// 💡 チャンネルオブジェクトをSabaLangから読める形にする
func (c *discordClient) channelObject(
	channelID string) map[string]interface{} {
	c.cacheMu.RLock()
	defer c.cacheMu.RUnlock()
	return c.channelObjectLocked(channelID)
}

// 💡 ロック済み前提でチャンネルレコードを作る
func (c *discordClient) channelObjectLocked(
	channelID string) map[string]interface{} {
	if info := c.channels[channelID]; info != nil {
		return channelRecord(info)
	}
	return map[string]interface{}{
		"id": channelID, "name": "", "type": "text",
		"parent_id": nil, "mention": "<#" + channelID + ">",
		"position": float64(0), "topic": "",
		"overwrites": []interface{}{}}
}

// 💡 ギルドオブジェクトをSabaLangから読める形にする
func (c *discordClient) guildObject(
	guildID string) map[string]interface{} {
	if guildID == "" {
		guildID = "dm"
	}
	c.cacheMu.RLock()
	raw := c.guildCache[guildID]
	name := c.guildNames[guildID]
	c.cacheMu.RUnlock()
	if raw != nil {
		return c.guildRecord(raw)
	}
	return map[string]interface{}{
		"id": guildID, "name": name,
		"channels": []interface{}{}, "roles": []interface{}{},
		"members": []interface{}{}, "owner_id": nil}
}

// 💡 受信した埋め込みを送信時と同じ名前の平らなレコードにする
func embedRecord(embed map[string]interface{},
) map[string]interface{} {
	color := ""
	if raw, ok := embed["color"].(float64); ok {
		color = fmt.Sprintf("#%06X", int(raw)&0xffffff)
	}
	fields := []interface{}{}
	for _, fv := range list(embed, "fields") {
		f := obj(fv)
		fields = append(fields, map[string]interface{}{
			"name": str(f, "name"), "value": str(f, "value"),
			"inline": f["inline"] == true})
	}
	footer := obj(embed["footer"])
	author := obj(embed["author"])
	thumbnail := obj(embed["thumbnail"])
	image := obj(embed["image"])
	video := obj(embed["video"])
	provider := obj(embed["provider"])
	return map[string]interface{}{
		"title":       str(embed, "title"),
		"description": str(embed, "description"),
		"url":         str(embed, "url"), "type": str(embed, "type"),
		"color": color, "timestamp": str(embed, "timestamp"),
		"footer":           str(footer, "text"),
		"footer_icon":      str(footer, "icon_url"),
		"author":           str(author, "name"),
		"author_url":       str(author, "url"),
		"author_icon":      str(author, "icon_url"),
		"thumbnail":        str(thumbnail, "url"),
		"thumbnail_width":  asFloat(thumbnail["width"]),
		"thumbnail_height": asFloat(thumbnail["height"]),
		"image":            str(image, "url"),
		"image_width":      asFloat(image["width"]),
		"image_height":     asFloat(image["height"]),
		"video":            str(video, "url"),
		"provider":         str(provider, "name"),
		"provider_url":     str(provider, "url"),
		"fields":           fields, "field_count": float64(len(fields)),
	}
}

// 💡 メッセージオブジェクトをSabaLangから読める形にする
func messageObject(msg map[string]interface{},
) map[string]interface{} {
	if msg == nil {
		return nil
	}
	guildID := str(msg, "guild_id")
	guildPart := guildID
	if guildPart == "" {
		guildPart = "@me"
	}
	embeds := []interface{}{}
	for _, ev := range list(msg, "embeds") {
		embeds = append(embeds, embedRecord(obj(ev)))
	}
	attachments := []interface{}{}
	for _, av := range list(msg, "attachments") {
		attachments = append(attachments,
			attachmentRecord(obj(av)))
	}
	author := memberObject(obj(msg["member"]), obj(msg["author"]))
	return map[string]interface{}{
		"id": str(msg, "id"), "content": str(msg, "content"),
		"author":     author,
		"channel_id": str(msg, "channel_id"),
		"guild_id":   guildID,
		"embeds":     embeds, "embed_count": float64(len(embeds)),
		"attachments":      attachments,
		"attachment_count": float64(len(attachments)),
		"created_at":       str(msg, "timestamp"),
		"url": "https://discord.com/channels/" + guildPart +
			"/" + str(msg, "channel_id") + "/" + str(msg, "id"),
	}
}

// 💡 そのイベントのハンドラがあるか確かめる
func (c *discordClient) hasHandler(event string) bool {
	for _, h := range c.ir.Handlers {
		if str(h, "event") == event {
			return true
		}
	}
	return false
}

// 💡 音声を使うBotかどうか（IR全体を一度だけ走査する）
func (c *discordClient) usesVoice() bool {
	if c.voiceUsed != nil {
		return *c.voiceUsed
	}
	used := false
	if raw, err := json.Marshal(c.ir); err == nil {
		text := string(raw)
		for _, name := range append(
			append([]string{}, voiceActions...),
			append(voiceBuiltins,
				"playback_end", "recording_end",
				"transcription")...) {
			if strings.Contains(text, "\""+name+"\"") {
				used = true
			}
		}
	}
	c.voiceUsed = &used
	return used
}

// 💡 イベント開始時に音声状態を取り直す（取得できない場合は
// 💡 写しを保ち、音声操作の時点でエラーとして明示する）
func (c *discordClient) refreshVoiceStatus(guildID string) {
	if !c.usesVoice() || guildID == "" {
		return
	}
	for _, r := range guildID {
		if r < '0' || r > '9' {
			return
		}
	}
	data, err := delegateVoiceAction(newOrdered(
		"name", "voice_status", "guild_id", guildID,
		"channel_id", nil, "args", []interface{}{},
		"options", newOrdered()), nil, nil)
	if err == nil {
		c.vm.updateVoiceStatus(guildID, data["status"])
	}
}

// 💡 音声イベント取得。再生・録音・文字起こしの完了で
// 💡 ハンドラを起動する（stop_recording応答では起動しない）
func (c *discordClient) startVoiceEventPolling() {
	if c.voicePolling {
		return
	}
	if !c.hasHandler("playback_end") &&
		!c.hasHandler("recording_end") &&
		!c.hasHandler("transcription") {
		return
	}
	c.voicePolling = true
	go func() {
		since := 0
		for {
			select {
			case <-c.done:
				return
			default:
			}
			data, err := fetchVoiceEvents(since, 20, nil, nil)
			if err != nil {
				c.logf("音声イベント取得エラー: %v", err)
				select {
				case <-c.done:
					return
				case <-time.After(5 * time.Second):
				}
				continue
			}
			if next, ok := voiceNumber(data["next_seq"]); ok {
				since = int(next)
			}
			for _, raw := range listOf(data["events"]) {
				event := obj(raw)
				name := str(event, "event")
				if !c.hasHandler(name) {
					continue
				}
				guildID := str(event, "guild_id")
				channelID := str(event, "channel_id")
				extra := map[string]interface{}{
					"guild":   c.guildObject(guildID),
					"channel": c.channelObject(channelID),
				}
				if event["track"] != nil {
					extra["track"] = wrapLists(event["track"])
				}
				if event["recording"] != nil {
					extra["recording"] = wrapLists(
						event["recording"])
				}
				if event["transcript"] != nil {
					extra["transcript"] = wrapLists(
						event["transcript"])
				}
				ctx := c.baseContext(extra)
				c.runSimpleHandler(name, ctx, &execContext{
					channelID: channelID, guildID: guildID,
					base: ctx})
			}
		}
	}()
}

// 📌 VM実行とアクション送信を直列化して行う
// 💡 命令数上限10000はイベント1件ごとの上限として数え直す
func (c *discordClient) execute(run func() error, exec *execContext) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if exec == nil {
		exec = &execContext{}
	}
	c.currentExec = exec
	c.refreshVoiceStatus(exec.guildID)
	c.vm.host = c
	c.vm.actions = nil
	c.vm.steps = 0
	if err := run(); err != nil {
		c.logf("実行エラー: %v", err)
	}
	if err := c.flushActions(); err != nil {
		c.logf("送信エラー: %v", err)
	}
	c.currentExec = nil
	c.armRemindersLocked(exec.base)
}

// 💡 ハンドラ1種を実行してアクションを送る
func (c *discordClient) runSimpleHandler(event string,
	ctx map[string]interface{}, exec *execContext) {
	if exec.base == nil {
		exec.base = ctx
	}
	c.execute(func() error {
		return c.vm.runHandler(event, ctx, "")
	}, exec)
}

// 💡 コマンドオプション1件を登録用JSONにする
func optionJSON(o map[string]interface{}) map[string]interface{} {
	types := map[string]int{"string": 3, "integer": 4,
		"boolean": 5, "user": 6, "channel": 7, "role": 8,
		"mentionable": 9, "number": 10, "attachment": 11}
	typ, ok := types[str(o, "type")]
	if !ok {
		typ = 3
	}
	description := str(o, "description")
	if description == "" {
		description = str(o, "name")
	}
	out := map[string]interface{}{
		"name": str(o, "name"), "description": description,
		"type": typ, "required": o["required"] == true,
	}
	if choices := list(o, "choices"); len(choices) > 0 {
		items := []interface{}{}
		for _, cv := range choices {
			c := obj(cv)
			items = append(items, map[string]interface{}{
				"name": str(c, "name"), "value": c["value"]})
		}
		out["choices"] = items
	}
	if o["minimum"] != nil {
		out["min_value"] = o["minimum"]
	}
	if o["maximum"] != nil {
		out["max_value"] = o["maximum"]
	}
	if o["min_length"] != nil {
		out["min_length"] = o["min_length"]
	}
	if o["max_length"] != nil {
		out["max_length"] = o["max_length"]
	}
	if str(o, "autocomplete") != "" {
		out["autocomplete"] = true
	}
	return out
}

// 💡 コマンドグループの説明を経路から探す
func (c *discordClient) groupDescription(path []string) string {
	var walk func(groups []map[string]interface{},
		depth int) string
	walk = func(groups []map[string]interface{}, depth int) string {
		for _, g := range groups {
			if str(g, "name") != path[depth] {
				continue
			}
			if depth == len(path)-1 {
				return str(g, "description")
			}
			var subs []map[string]interface{}
			for _, sv := range list(g, "groups") {
				subs = append(subs, obj(sv))
			}
			if found := walk(subs, depth+1); found != "" {
				return found
			}
			return str(g, "description")
		}
		return ""
	}
	if found := walk(c.ir.CommandGroups, 0); found != "" {
		return found
	}
	return path[len(path)-1]
}

// 💡 最上位グループ宣言を探す（登録時の制限反映用）
func (c *discordClient) topGroup(
	name string) map[string]interface{} {
	for _, group := range c.ir.CommandGroups {
		if str(group, "name") == name {
			return group
		}
	}
	return nil
}

// 💡 旧IR（グループに制限情報なし）向けに配下コマンドから
// 💡 共通の制限を導く。全件で一致する場合だけ使う
func (c *discordClient) derivedGroupRestrictions(
	name string) map[string]interface{} {
	var cmds []map[string]interface{}
	for _, cmd := range c.ir.Commands {
		path := list(cmd, "path")
		if len(path) > 1 && toText(path[0]) == name {
			cmds = append(cmds, cmd)
		}
	}
	out := map[string]interface{}{}
	if len(cmds) == 0 {
		return out
	}
	for _, key := range []string{
		"guild_ids", "contexts", "installs"} {
		first := fmt.Sprintf("%v", cmds[0][key])
		same := true
		for _, cmd := range cmds[1:] {
			if fmt.Sprintf("%v", cmd[key]) != first {
				same = false
			}
		}
		if same && cmds[0][key] != nil {
			out[key] = cmds[0][key]
		}
	}
	if cmds[0]["guild_only"] == true {
		same := true
		for _, cmd := range cmds[1:] {
			if cmd["guild_only"] != true {
				same = false
			}
		}
		if same {
			out["guild_only"] = true
		}
	}
	return out
}

// 📌 登録計画（全体用とサーバー限定用に分ける）
// 💡 guild_ids指定はそのサーバーへだけ登録し、全体には出さない
type registrationPlan struct {
	global []interface{}
	guilds map[string][]interface{}
}

// 📌 スラッシュ・context menuコマンドの登録用JSONを組み立てる
func (c *discordClient) commandJSON() []interface{} {
	return c.registrationPlan().global
}

// 💡 登録計画を組み立てる
func (c *discordClient) registrationPlan() registrationPlan {
	plan := registrationPlan{
		global: []interface{}{},
		guilds: map[string][]interface{}{}}
	// 💡 最上位エントリの登録先を決めて振り分ける
	place := func(entry, decl map[string]interface{}) {
		guildIDs := list(decl, "guild_ids")
		if len(guildIDs) == 0 {
			plan.global = append(plan.global, entry)
			return
		}
		for _, gv := range guildIDs {
			guildID := toText(gv)
			plan.guilds[guildID] = append(
				plan.guilds[guildID], entry)
		}
	}
	byPath := map[string]map[string]interface{}{}
	for _, cmd := range c.ir.Commands {
		var path []string
		for _, pv := range list(cmd, "path") {
			path = append(path, toText(pv))
		}
		if len(path) == 0 {
			path = []string{str(cmd, "name")}
		}
		options := []interface{}{}
		for _, ov := range list(cmd, "options") {
			options = append(options, optionJSON(obj(ov)))
		}
		description := str(cmd, "description")
		if description == "" {
			description = str(cmd, "name")
		}
		if len(path) == 1 {
			entry := map[string]interface{}{
				"name":        str(cmd, "name"),
				"description": description, "options": options}
			applyRegistrationRestrictions(entry, cmd)
			place(entry, cmd)
			continue
		}
		parent, exists := byPath[path[0]]
		if !exists {
			parent = map[string]interface{}{
				"name":        path[0],
				"description": c.groupDescription(path[:1]),
				"options":     []interface{}{}}
			decl := c.topGroup(path[0])
			if decl == nil {
				decl = c.derivedGroupRestrictions(path[0])
			} else if decl["guild_ids"] == nil &&
				decl["contexts"] == nil {
				// 💡 旧IRのグループは配下から共通制限を補う
				derived := c.derivedGroupRestrictions(path[0])
				merged := map[string]interface{}{}
				for k, v := range decl {
					merged[k] = v
				}
				for k, v := range derived {
					if merged[k] == nil {
						merged[k] = v
					}
				}
				decl = merged
			}
			applyRegistrationRestrictions(parent, decl)
			byPath[path[0]] = parent
			place(parent, decl)
		}
		leaf := map[string]interface{}{
			"name": path[len(path)-1], "type": 1,
			"description": description, "options": options}
		if len(path) == 2 {
			parent["options"] = append(
				listOf(parent["options"]), leaf)
			continue
		}
		var sub map[string]interface{}
		for _, ov := range listOf(parent["options"]) {
			o := obj(ov)
			if int(asFloat(o["type"])) == 2 &&
				str(o, "name") == path[1] {
				sub = o
			}
		}
		if sub == nil {
			sub = map[string]interface{}{
				"name": path[1], "type": 2,
				"description": c.groupDescription(path[:2]),
				"options":     []interface{}{}}
			parent["options"] = append(
				listOf(parent["options"]), sub)
		}
		sub["options"] = append(listOf(sub["options"]), leaf)
	}
	for _, cmd := range c.ir.ContextMenus {
		typ := 2
		if str(cmd, "kind") == "context_message" {
			typ = 3
		}
		entry := map[string]interface{}{
			"name": str(cmd, "name"), "type": typ}
		applyRegistrationRestrictions(entry, cmd)
		place(entry, cmd)
	}
	return plan
}

// 💡 コマンドを一括登録する（失敗してもBot自体は止めない）
func (c *discordClient) registerCommands() {
	if c.registeredGuilds == nil {
		c.registeredGuilds = map[string]bool{}
	}
	plan := c.registrationPlan()
	path := "/applications/" + url.PathEscape(c.appID) + "/commands"
	if _, _, err := c.rest("PUT", path, plan.global); err != nil {
		c.logf("コマンド登録に失敗しました: %v", err)
	} else {
		c.logf("コマンドを %d 件登録しました。", len(plan.global))
	}
	// 💡 前回登録したサーバーのうち今回は対象でない分は消す
	// 💡 （watchでguild_idsが外れた場合に古いコマンドを残さない）
	for guildID := range c.registeredGuilds {
		if _, exists := plan.guilds[guildID]; exists {
			continue
		}
		guildPath := "/applications/" +
			url.PathEscape(c.appID) + "/guilds/" +
			url.PathEscape(guildID) + "/commands"
		if _, _, err := c.rest("PUT", guildPath,
			[]interface{}{}); err != nil {
			c.logf("サーバー %s のコマンド削除に"+
				"失敗しました: %v", guildID, err)
			continue
		}
		delete(c.registeredGuilds, guildID)
	}
	// 💡 サーバー限定コマンドは指定サーバーへだけ登録する
	for guildID, commands := range plan.guilds {
		guildPath := "/applications/" +
			url.PathEscape(c.appID) + "/guilds/" +
			url.PathEscape(guildID) + "/commands"
		if _, _, err := c.rest(
			"PUT", guildPath, commands); err != nil {
			c.logf("サーバー %s へのコマンド登録に"+
				"失敗しました: %v", guildID, err)
			continue
		}
		c.logf("サーバー %s へコマンドを %d 件"+
			"登録しました。", guildID, len(commands))
		c.registeredGuilds[guildID] = true
	}
}

// 💡 絵文字指定をDiscordのemojiオブジェクトにする
func emojiObject(v interface{}) interface{} {
	if v == nil {
		return nil
	}
	if m := obj(v); m != nil {
		out := map[string]interface{}{"name": str(m, "name")}
		if str(m, "id") != "" {
			out["id"] = str(m, "id")
		}
		if m["animated"] == true {
			out["animated"] = true
		}
		return out
	}
	text := toText(v)
	// 💡 <:名前:id> と <a:名前:id> の形を読む
	if strings.HasPrefix(text, "<") && strings.HasSuffix(text, ">") {
		parts := strings.Split(text[1:len(text)-1], ":")
		if len(parts) == 3 {
			return map[string]interface{}{
				"name": parts[1], "id": parts[2],
				"animated": parts[0] == "a"}
		}
	}
	return map[string]interface{}{"name": text}
}

// 💡 Embedの色指定を数値にする
func embedColor(v interface{}) interface{} {
	if v == nil {
		return nil
	}
	if num, ok := v.(float64); ok {
		return int(num)
	}
	text := strings.TrimPrefix(toText(v), "#")
	if parsed, err := strconv.ParseInt(text, 16, 64); err == nil {
		return int(parsed)
	}
	return nil
}

// 💡 評価済みEmbedをDiscord形式にする
func discordEmbed(embed map[string]interface{},
) map[string]interface{} {
	out := map[string]interface{}{}
	for _, key := range []string{"title", "description", "url"} {
		if embed[key] != nil && toText(embed[key]) != "" {
			out[key] = toText(embed[key])
		}
	}
	if color := embedColor(embed["color"]); color != nil {
		out["color"] = color
	}
	if embed["author"] != nil {
		author := map[string]interface{}{
			"name": toText(embed["author"])}
		if embed["author_url"] != nil {
			author["url"] = toText(embed["author_url"])
		}
		if embed["author_icon"] != nil {
			author["icon_url"] = toText(embed["author_icon"])
		}
		out["author"] = author
	}
	if embed["thumbnail"] != nil {
		out["thumbnail"] = map[string]interface{}{
			"url": toText(embed["thumbnail"])}
	}
	if embed["image"] != nil {
		out["image"] = map[string]interface{}{
			"url": toText(embed["image"])}
	}
	if embed["footer"] != nil {
		footer := map[string]interface{}{
			"text": toText(embed["footer"])}
		if embed["footer_icon"] != nil {
			footer["icon_url"] = toText(embed["footer_icon"])
		}
		out["footer"] = footer
	}
	if embed["timestamp"] != nil {
		if text, ok := embed["timestamp"].(string); ok &&
			text != "" && text != "now" {
			out["timestamp"] = text
		} else {
			out["timestamp"] = time.Now().UTC().
				Format(time.RFC3339)
		}
	}
	fields := []interface{}{}
	for _, fv := range listOf(embed["fields"]) {
		f := obj(fv)
		fields = append(fields, map[string]interface{}{
			"name": toText(f["name"]), "value": toText(f["value"]),
			"inline": f["inline"] == true})
	}
	if len(fields) > 0 {
		out["fields"] = fields
	}
	return out
}

// 💡 チャンネル種別名をDiscordの数値にする
func channelTypeNumbers(names []interface{}) []interface{} {
	types := map[string]int{"text": 0, "dm": 1, "voice": 2,
		"group_dm": 3, "category": 4, "news": 5,
		"announcement": 5, "thread": 11, "public_thread": 11,
		"private_thread": 12, "stage": 13, "directory": 14,
		"forum": 15, "media": 16}
	out := []interface{}{}
	for _, name := range names {
		if typ, ok := types[toText(name)]; ok {
			out = append(out, typ)
		}
	}
	return out
}

// 💡 ボタンと選択メニューをコンポーネント行にする
func discordComponents(action *ordered) ([]interface{}, error) {
	rows := []interface{}{}
	buttons := listOf(action.get("buttons"))
	styles := map[string]int{"primary": 1, "secondary": 2,
		"success": 3, "danger": 4, "link": 5}
	for i := 0; i < len(buttons); i += 5 {
		row := []interface{}{}
		end := min(i+5, len(buttons))
		for _, bv := range buttons[i:end] {
			b := obj(bv)
			style, ok := styles[str(b, "style")]
			if !ok {
				style = 1
			}
			button := map[string]interface{}{
				"type": 2, "style": style,
				"label":    truncateRunes(toText(b["label"]), 80),
				"disabled": b["disabled"] == true}
			if str(b, "style") == "link" && b["url"] != nil {
				button["url"] = toText(b["url"])
			} else {
				button["custom_id"] = truncateRunes(
					str(b, "id"), 100)
			}
			if emoji := emojiObject(b["emoji"]); emoji != nil {
				button["emoji"] = emoji
			}
			row = append(row, button)
		}
		rows = append(rows, map[string]interface{}{
			"type": 1, "components": row})
	}
	selectTypes := map[string]int{"string": 3, "user": 5,
		"role": 6, "mentionable": 7, "channel": 8}
	for _, sv := range listOf(action.get("selects")) {
		sel := obj(sv)
		typ, ok := selectTypes[str(sel, "kind")]
		if !ok {
			typ = 3
		}
		component := map[string]interface{}{
			"type":       typ,
			"custom_id":  truncateRunes(str(sel, "id"), 100),
			"min_values": int(asFloat(sel["min_values"])),
			"max_values": int(asFloat(sel["max_values"])),
			"disabled":   sel["disabled"] == true}
		if component["min_values"] == 0 &&
			sel["min_values"] == nil {
			component["min_values"] = 1
		}
		if component["max_values"] == 0 {
			component["max_values"] = 1
		}
		if sel["placeholder"] != nil {
			component["placeholder"] = truncateRunes(
				toText(sel["placeholder"]), 150)
		}
		if str(sel, "kind") == "string" {
			options := []interface{}{}
			for _, ov := range listOf(sel["options"]) {
				o := obj(ov)
				option := map[string]interface{}{
					"label": truncateRunes(
						toText(o["label"]), 100),
					"value": truncateRunes(
						toText(o["value"]), 100),
					"default": o["default"] == true}
				if o["description"] != nil {
					option["description"] = truncateRunes(
						toText(o["description"]), 100)
				}
				if emoji := emojiObject(o["emoji"]); emoji != nil {
					option["emoji"] = emoji
				}
				options = append(options, option)
			}
			component["options"] = options
		}
		if str(sel, "kind") == "channel" {
			if types := channelTypeNumbers(
				listOf(sel["channel_types"])); len(types) > 0 {
				component["channel_types"] = types
			}
		}
		if sel["default"] != nil && typ != 3 {
			component["default_values"] = defaultValues(
				sel["default"], str(sel, "kind"))
		}
		rows = append(rows, map[string]interface{}{
			"type": 1, "components": []interface{}{component}})
	}
	if len(rows) > 5 {
		return nil, fmt.Errorf(
			"ボタンと選択メニューの行が多すぎます（5行までです）。" +
				"部品を減らしてください。")
	}
	return rows, nil
}

// 💡 選択メニューの初期値をDiscord形式にする
func defaultValues(value interface{}, kind string) []interface{} {
	typ := map[string]string{"user": "user", "role": "role",
		"channel": "channel", "mentionable": "user"}[kind]
	if typ == "" {
		typ = "user"
	}
	var values []interface{}
	if items, ok := listItems(value); ok {
		values = items
	} else {
		values = []interface{}{value}
	}
	out := []interface{}{}
	for _, v := range values {
		id := toText(targetLabel(v))
		if id != "" {
			out = append(out, map[string]interface{}{
				"id": id, "type": typ})
		}
	}
	return out
}

// 💡 文字数を上限で切る
func truncateRunes(s string, limit int) string {
	runes := []rune(s)
	if len(runes) <= limit {
		return s
	}
	return string(runes[:limit])
}

// 🔕 flagsへビットを足す（silentとephemeralはビットORで合成する）
func addMessageFlag(data map[string]interface{}, flag int) {
	current := 0
	if value, ok := data["flags"].(int); ok {
		current = value
	}
	data["flags"] = current | flag
}

// 💡 Components V2レイアウトをDiscordのcomponents JSONにする
// 💡 種別番号: section 9 / text 10 / thumbnail 11 / gallery 12 /
// 💡 separator 14 / container 17（discord.py LayoutView と同じ）
func layoutComponents(layout map[string]interface{}) (
	[]interface{}, error) {
	buttonComponent := func(button interface{}) (
		interface{}, error) {
		rows, err := discordComponents(newOrdered(
			"buttons", []interface{}{button},
			"selects", []interface{}{}))
		if err != nil || len(rows) == 0 {
			return nil, err
		}
		row := obj(rows[0])
		components := listOf(row["components"])
		if len(components) == 0 {
			return nil, fmt.Errorf("ボタンが作れませんでした。")
		}
		return components[0], nil
	}
	selectComponent := func(sel map[string]interface{}) (
		interface{}, error) {
		adapted := newOrdered(
			"id", sel["id"], "kind", sel["select_kind"],
			"placeholder", sel["placeholder"],
			"options", sel["options"],
			"min_values", sel["min_values"],
			"max_values", sel["max_values"],
			"disabled", sel["disabled"],
			"channel_types", sel["channel_types"],
			"default", sel["default_values"])
		rows, err := discordComponents(newOrdered(
			"buttons", []interface{}{},
			"selects", []interface{}{adapted}))
		if err != nil || len(rows) == 0 {
			return nil, err
		}
		row := obj(rows[0])
		components := listOf(row["components"])
		if len(components) == 0 {
			return nil, fmt.Errorf(
				"選択メニューが作れませんでした。")
		}
		return components[0], nil
	}
	var walk func(item map[string]interface{}) (
		interface{}, error)
	walk = func(item map[string]interface{}) (
		interface{}, error) {
		switch str(item, "kind") {
		case "container":
			children := []interface{}{}
			for _, child := range listOf(item["children"]) {
				converted, err := walk(obj(child))
				if err != nil {
					return nil, err
				}
				children = append(children, converted)
			}
			out := map[string]interface{}{
				"type": 17, "components": children,
				"spoiler": item["spoiler"] == true}
			if item["color"] != nil {
				out["accent_color"] = int(asFloat(item["color"]))
			}
			return out, nil
		case "text":
			return map[string]interface{}{
				"type":    10,
				"content": toText(item["content"])}, nil
		case "separator":
			spacing := 1
			if toText(item["spacing"]) == "large" {
				spacing = 2
			}
			return map[string]interface{}{
				"type":    14,
				"divider": item["visible"] != false,
				"spacing": spacing}, nil
		case "section":
			children := []interface{}{}
			for _, child := range listOf(item["children"]) {
				converted, err := walk(obj(child))
				if err != nil {
					return nil, err
				}
				children = append(children, converted)
			}
			accessory := obj(item["accessory"])
			var accessoryData interface{}
			var err error
			if accessory != nil &&
				str(accessory, "kind") == "button" {
				accessoryData, err = buttonComponent(
					item["accessory"])
			} else {
				accessoryData, err = walk(accessory)
			}
			if err != nil {
				return nil, err
			}
			return map[string]interface{}{
				"type": 9, "components": children,
				"accessory": accessoryData}, nil
		case "thumbnail":
			media := map[string]interface{}{
				"url": toText(item["url"])}
			out := map[string]interface{}{
				"type": 11, "media": media,
				"spoiler": item["spoiler"] == true}
			if item["description"] != nil {
				out["description"] = toText(item["description"])
			}
			return out, nil
		case "gallery":
			items := []interface{}{}
			for _, child := range listOf(item["children"]) {
				image := obj(child)
				entry := map[string]interface{}{
					"media": map[string]interface{}{
						"url": toText(image["url"])},
					"spoiler": image["spoiler"] == true}
				if image["description"] != nil {
					entry["description"] = toText(
						image["description"])
				}
				items = append(items, entry)
			}
			return map[string]interface{}{
				"type": 12, "items": items}, nil
		case "action_row":
			children := []interface{}{}
			for _, button := range listOf(item["buttons"]) {
				converted, err := buttonComponent(button)
				if err != nil {
					return nil, err
				}
				children = append(children, converted)
			}
			for _, sel := range listOf(item["selects"]) {
				converted, err := selectComponent(obj(sel))
				if err != nil {
					return nil, err
				}
				children = append(children, converted)
			}
			return map[string]interface{}{
				"type": 1, "components": children}, nil
		}
		return nil, fmt.Errorf(
			"知らない layout 部品 %s です。", str(item, "kind"))
	}
	components := []interface{}{}
	for _, item := range listOf(layout["items"]) {
		converted, err := walk(obj(item))
		if err != nil {
			return nil, err
		}
		components = append(components, converted)
	}
	return components, nil
}

// 📌 評価済みpayloadをDiscordのメッセージJSONにする
// 🔐 メンションは許可宣言が無い限りallowed_mentionsで無効化する
func discordMessagePayload(action *ordered,
	forEdit bool) (map[string]interface{}, error) {
	payload := obj(action.get("payload"))
	content := toText(action.get("text"))
	// 💡 ページ付きは最初のページだけを表示する
	pages := listOf(action.get("pages"))
	var pageEmbeds []interface{}
	if len(pages) > 0 {
		page := obj(pages[0])
		content = toText(page["content"])
		pageEmbeds = listOf(page["embeds"])
	}
	if payload != nil {
		for _, mv := range listOf(payload["media_urls"]) {
			pair, _ := mv.([]interface{})
			if len(pair) == 2 && toText(pair[1]) != "" {
				if content != "" {
					content += "\n"
				}
				content += toText(pair[1])
			}
		}
	}
	out := map[string]interface{}{}
	// 💡 Components V2 は content / embeds と併用できない
	var layout map[string]interface{}
	if payload != nil {
		layout = obj(payload["layout"])
	}
	if layout == nil && (content != "" || forEdit) {
		out["content"] = content
	}
	if layout != nil && forEdit {
		out["content"] = nil
	}
	embeds := []interface{}{}
	if layout == nil {
		if len(pages) > 0 {
			for _, ev := range pageEmbeds {
				embeds = append(embeds, discordEmbed(obj(ev)))
			}
		} else {
			for _, ev := range listOf(action.get("embeds")) {
				embeds = append(embeds, discordEmbed(obj(ev)))
			}
		}
	}
	if len(embeds) > 0 || forEdit {
		out["embeds"] = embeds
	}
	var components []interface{}
	if layout != nil {
		var err error
		components, err = layoutComponents(layout)
		if err != nil {
			return nil, err
		}
		// 💡 IS_COMPONENTS_V2
		addMessageFlag(out, 32768)
	} else if len(pages) > 0 {
		// 💡 ページ付きではページ送りボタンだけを表示する
		components = []interface{}{pageButtons(0, len(pages))}
	} else {
		var err error
		components, err = discordComponents(action)
		if err != nil {
			return nil, err
		}
	}
	if len(components) > 0 || forEdit {
		out["components"] = components
	}
	if !forEdit && payload != nil {
		if poll := obj(action.get("poll")); poll != nil {
			answers := []interface{}{}
			for _, av := range listOf(poll["answers"]) {
				a := obj(av)
				media := map[string]interface{}{
					"text": truncateRunes(toText(a["text"]), 55)}
				if emoji := emojiObject(a["emoji"]); emoji != nil {
					media["emoji"] = emoji
				}
				answers = append(answers, map[string]interface{}{
					"poll_media": media})
			}
			duration := int(asFloat(poll["duration_hours"]))
			if duration <= 0 {
				duration = 24
			}
			out["poll"] = map[string]interface{}{
				"question": map[string]interface{}{
					"text": truncateRunes(
						toText(poll["question"]), 300)},
				"answers": answers, "duration": duration,
				"allow_multiselect": poll["multiple"] == true,
				"layout_type":       1}
		}
		if payload["reference"] != nil {
			reference := payload["reference"]
			ref := map[string]interface{}{
				"message_id":         toText(targetLabel(reference)),
				"fail_if_not_exists": false}
			if m := obj(reference); m != nil {
				if str(m, "channel_id") != "" {
					ref["channel_id"] = str(m, "channel_id")
				}
				if str(m, "guild_id") != "" {
					ref["guild_id"] = str(m, "guild_id")
				}
			}
			if ref["message_id"] != "" {
				out["message_reference"] = ref
			}
		}
		stickers := []interface{}{}
		for _, sv := range listOf(payload["stickers"]) {
			if id := toText(targetLabel(sv)); id != "" {
				stickers = append(stickers, id)
			}
		}
		if len(stickers) > 3 {
			stickers = stickers[:3]
		}
		if len(stickers) > 0 {
			out["sticker_ids"] = stickers
		}
	}
	if payload != nil {
		if payload["clear_attachments"] == true {
			out["attachments"] = []interface{}{}
		} else if attachments := listOf(payload["attachments"]); len(attachments) > 0 {
			meta := []interface{}{}
			for i, av := range attachments {
				a := obj(av)
				item := map[string]interface{}{
					"id":       float64(i),
					"filename": attachmentFilename(a),
				}
				if a != nil && str(a, "description") != "" {
					item["description"] = str(a, "description")
				}
				meta = append(meta, item)
			}
			out["attachments"] = meta
		}
	}
	out["allowed_mentions"] = allowedMentions(payload)
	// 🔕 silent送信だけ通知抑制flags（4096）を付ける。編集では付けない
	if !forEdit && payload != nil && payload["silent"] == true {
		addMessageFlag(out, 4096)
	}
	if content == "" && len(embeds) == 0 && len(components) == 0 &&
		out["poll"] == nil && out["sticker_ids"] == nil &&
		out["attachments"] == nil && !forEdit {
		return nil, fmt.Errorf(
			"送る内容が空です。contentやembedを書いてください。")
	}
	return out, nil
}

// 💡 ページ送りボタンの行を作る
func pageButtons(page, total int) map[string]interface{} {
	return map[string]interface{}{
		"type": 1,
		"components": []interface{}{
			map[string]interface{}{
				"type": 2, "style": 2, "label": "前へ",
				"custom_id": "page_prev",
				"disabled":  page <= 0},
			map[string]interface{}{
				"type": 2, "style": 2,
				"label":     fmt.Sprintf("%d / %d", page+1, total),
				"custom_id": "page_info", "disabled": true},
			map[string]interface{}{
				"type": 2, "style": 2, "label": "次へ",
				"custom_id": "page_next",
				"disabled":  page >= total-1},
		}}
}

// 🔐 許可宣言からallowed_mentionsを組み立てる（既定は全て無効）
func allowedMentions(
	payload map[string]interface{}) map[string]interface{} {
	out := map[string]interface{}{"parse": []interface{}{}}
	if payload == nil {
		return out
	}
	allow := map[string]bool{}
	for _, v := range listOf(payload["allow_mentions"]) {
		allow[toText(v)] = true
	}
	targets := listOf(payload["allow_targets"])
	parse := []interface{}{}
	if allow["everyone"] || allow["here"] {
		parse = append(parse, "everyone")
	}
	if len(targets) == 0 {
		if allow["users"] {
			parse = append(parse, "users")
		}
		if allow["roles"] {
			parse = append(parse, "roles")
		}
	} else {
		// 💡 対象指定がある場合はその相手だけに絞る
		users := []interface{}{}
		roles := []interface{}{}
		for _, target := range targets {
			id := toText(targetLabel(target))
			if id == "" {
				continue
			}
			if m := obj(target); m != nil &&
				str(m, "kind") == "role" {
				roles = append(roles, id)
			} else {
				users = append(users, id)
			}
		}
		if len(users) > 0 {
			out["users"] = users
		}
		if len(roles) > 0 {
			out["roles"] = roles
		}
	}
	out["parse"] = parse
	if allow["replied_user"] {
		out["replied_user"] = true
	}
	return out
}

// 📌 show_modalアクションをDiscordのモーダルJSONにする
func modalJSON(action *ordered) map[string]interface{} {
	defaults := obj(action.get("defaults"))
	components := []interface{}{}
	for _, fv := range listOf(action.get("fields")) {
		f := obj(fv)
		name := str(f, "name")
		label := str(f, "label")
		if label == "" {
			label = name
		}
		kind := str(f, "kind")
		preset := f["default"]
		if defaults != nil && defaults[name] != nil {
			preset = defaults[name]
		}
		switch kind {
		case "select", "user_select", "role_select",
			"channel_select", "mentionable_select", "file_upload":
			component := modalSelectComponent(f, kind)
			if component == nil {
				// 💡 選択肢がIRに無い場合はテキスト入力で受ける
				components = append(components,
					modalTextRow(f, name, label, preset))
				continue
			}
			wrapper := map[string]interface{}{
				"type": 18, "label": truncateRunes(label, 45),
				"component": component}
			if str(f, "description") != "" {
				wrapper["description"] = truncateRunes(
					str(f, "description"), 100)
			}
			components = append(components, wrapper)
		default:
			components = append(components,
				modalTextRow(f, name, label, preset))
		}
	}
	title := toText(action.get("title"))
	if title == "" {
		title = toText(action.get("modal"))
	}
	return map[string]interface{}{
		"custom_id":  truncateRunes(toText(action.get("modal")), 100),
		"title":      truncateRunes(title, 45),
		"components": components}
}

// 💡 モーダルのテキスト入力行を作る
func modalTextRow(f map[string]interface{}, name, label string,
	preset interface{}) map[string]interface{} {
	style := 1
	if str(f, "style") == "paragraph" {
		style = 2
	}
	input := map[string]interface{}{
		"type": 4, "custom_id": truncateRunes(name, 100),
		"label": truncateRunes(label, 45), "style": style,
		"required": f["required"] == true}
	if str(f, "placeholder") != "" {
		input["placeholder"] = truncateRunes(
			str(f, "placeholder"), 100)
	}
	if preset != nil && toText(preset) != "" {
		input["value"] = truncateRunes(toText(preset), 4000)
	}
	if f["min_length"] != nil {
		input["min_length"] = int(asFloat(f["min_length"]))
	}
	if f["max_length"] != nil {
		input["max_length"] = int(asFloat(f["max_length"]))
	}
	return map[string]interface{}{
		"type": 1, "components": []interface{}{input}}
}

// 💡 モーダルの選択系部品を作る（選択肢が無ければnil）
func modalSelectComponent(f map[string]interface{},
	kind string) map[string]interface{} {
	types := map[string]int{"select": 3, "user_select": 5,
		"role_select": 6, "mentionable_select": 7,
		"channel_select": 8, "file_upload": 19}
	component := map[string]interface{}{
		"type":      types[kind],
		"custom_id": truncateRunes(str(f, "name"), 100),
		"required":  f["required"] == true}
	if str(f, "placeholder") != "" && kind != "file_upload" {
		component["placeholder"] = truncateRunes(
			str(f, "placeholder"), 150)
	}
	if kind == "select" {
		options := []interface{}{}
		for _, ov := range listOf(f["options"]) {
			o := obj(ov)
			if o == nil {
				continue
			}
			option := map[string]interface{}{
				"label":   truncateRunes(toText(o["label"]), 100),
				"value":   truncateRunes(toText(o["value"]), 100),
				"default": o["default"] == true}
			if o["description"] != nil {
				option["description"] = truncateRunes(
					toText(o["description"]), 100)
			}
			options = append(options, option)
		}
		if len(options) == 0 {
			return nil
		}
		component["options"] = options
	}
	if kind == "channel_select" {
		if types := channelTypeNumbers(
			listOf(f["channel_types"])); len(types) > 0 {
			component["channel_types"] = types
		}
	}
	return component
}

// 💡 チャンネル指定をIDへ解決する（名前はキャッシュから探す）
func (c *discordClient) resolveChannelID(label string,
	exec *execContext) (string, error) {
	label = strings.TrimSpace(label)
	label = strings.TrimSuffix(strings.TrimPrefix(label, "<#"), ">")
	if label == "" || label == "channel" {
		if exec != nil && exec.channelID != "" {
			return exec.channelID, nil
		}
		return "", fmt.Errorf(
			"送信先のチャンネルが分かりません。" +
				"send channel のように宛先を指定してください。")
	}
	if isSnowflake(label) {
		return label, nil
	}
	c.cacheMu.RLock()
	defer c.cacheMu.RUnlock()
	var found string
	for id, info := range c.channels {
		if str(info, "name") != label {
			continue
		}
		if exec != nil && exec.guildID != "" &&
			str(info, "guild_id") == exec.guildID {
			return id, nil
		}
		if found != "" && found != id {
			return "", fmt.Errorf(
				"チャンネル名 %s が複数あります。"+
					"チャンネルIDで指定してください。", label)
		}
		found = id
	}
	if found != "" {
		return found, nil
	}
	if exec != nil && exec.channelID != "" {
		if info := c.channels[exec.channelID]; info != nil &&
			str(info, "name") == label {
			return exec.channelID, nil
		}
	}
	return "", fmt.Errorf(
		"チャンネル %s が見つかりません。"+
			"名前かIDを確認してください。", label)
}

// 💡 DiscordのIDらしい数字列かどうか
func isSnowflake(s string) bool {
	if len(s) < 5 || len(s) > 20 {
		return false
	}
	for _, r := range s {
		if r < '0' || r > '9' {
			return false
		}
	}
	return true
}

// 💡 インタラクションへ応答し、送ったメッセージの場所を返す
func (c *discordClient) interactionCallback(
	exec *execContext, typ int,
	data map[string]interface{}) (string, string, error) {
	return c.interactionCallbackFiles(exec, typ, data, nil)
}

// 💡 添付付きインタラクション応答
func (c *discordClient) interactionCallbackFiles(
	exec *execContext, typ int,
	data map[string]interface{},
	files []attachmentFile) (string, string, error) {
	interaction := exec.interaction
	path := "/interactions/" + url.PathEscape(interaction.id) +
		"/" + url.PathEscape(interaction.token) +
		"/callback?with_response=true"
	body := map[string]interface{}{"type": typ}
	if data != nil {
		body["data"] = data
	}
	var resp map[string]interface{}
	var err error
	if len(files) > 0 {
		resp, err = c.restMultipart("POST", path, body, files)
	} else {
		resp, err = c.restJSON("POST", path, body)
	}
	if err != nil {
		return "", "", err
	}
	interaction.responded = true
	if resource := obj(resp["resource"]); resource != nil {
		if msg := obj(resource["message"]); msg != nil {
			return str(msg, "channel_id"), str(msg, "id"), nil
		}
	}
	return exec.channelID, "", nil
}

// 💡 インタラクションへの追加送信（followup）
func (c *discordClient) interactionFollowup(
	exec *execContext,
	data map[string]interface{}) (string, string, error) {
	return c.interactionFollowupFiles(exec, data, nil)
}

// 💡 添付付きfollowup
func (c *discordClient) interactionFollowupFiles(
	exec *execContext, data map[string]interface{},
	files []attachmentFile) (string, string, error) {
	path := "/webhooks/" + url.PathEscape(c.appID) + "/" +
		url.PathEscape(exec.interaction.token)
	var msg map[string]interface{}
	var err error
	if len(files) > 0 {
		msg, err = c.restMultipart("POST", path, data, files)
	} else {
		msg, err = c.restJSON("POST", path, data)
	}
	if err != nil {
		return "", "", err
	}
	exec.interaction.responded = true
	return str(msg, "channel_id"), str(msg, "id"), nil
}

// 💡 チャンネルへメッセージを送る
func (c *discordClient) sendToChannel(channelID string,
	data map[string]interface{}) (string, string, error) {
	return c.sendToChannelFiles(channelID, data, nil)
}

// 💡 添付付きチャンネル送信
func (c *discordClient) sendToChannelFiles(channelID string,
	data map[string]interface{},
	files []attachmentFile) (string, string, error) {
	path := "/channels/" + url.PathEscape(channelID) + "/messages"
	var msg map[string]interface{}
	var err error
	if len(files) > 0 {
		msg, err = c.restMultipart("POST", path, data, files)
	} else {
		msg, err = c.restJSON("POST", path, data)
	}
	if err != nil {
		return "", "", err
	}
	return str(msg, "channel_id"), str(msg, "id"), nil
}

// 💡 送信後の後始末（owner_only・timeout・ページ状態の記録）
func (c *discordClient) afterSend(action *ordered,
	payload map[string]interface{},
	channelID, messageID, ownerID string) {
	if messageID == "" {
		return
	}
	raw := obj(action.get("payload"))
	if raw != nil && raw["owner_only"] == true && ownerID != "" {
		for _, bv := range listOf(action.get("buttons")) {
			c.ownerOnly[messageID+"/"+str(obj(bv), "id")] = ownerID
		}
		for _, sv := range listOf(action.get("selects")) {
			c.ownerOnly[messageID+"/"+str(obj(sv), "id")] = ownerID
		}
		for _, id := range []string{
			"page_prev", "page_next", "page_info"} {
			c.ownerOnly[messageID+"/"+id] = ownerID
		}
	}
	if pages := listOf(action.get("pages")); len(pages) > 0 {
		c.pageStates[messageID] = &pageState{
			pages: pages, current: 0, ownerID: ownerID,
			payload: payload}
	}
	if raw != nil && raw["timeout"] != nil {
		seconds := asFloat(raw["timeout"])
		if seconds > 0 && channelID != "" {
			go func() {
				select {
				case <-c.done:
					return
				case <-time.After(time.Duration(
					seconds * float64(time.Second))):
				}
				if err := c.disableComponents(
					channelID, messageID); err != nil {
					c.logf("部品の無効化に失敗しました: %v", err)
				}
			}()
		}
	}
}

// 💡 メッセージの部品を全て無効化する
func (c *discordClient) disableComponents(
	channelID, messageID string) error {
	path := "/channels/" + url.PathEscape(channelID) +
		"/messages/" + url.PathEscape(messageID)
	msg, err := c.restJSON("GET", path, nil)
	if err != nil {
		return err
	}
	components := disableComponentRows(listOf(msg["components"]))
	_, _, err = c.rest("PATCH", path, map[string]interface{}{
		"components": components})
	return err
}

// 💡 コンポーネント行の部品を無効化した複製を作る
func disableComponentRows(rows []interface{}) []interface{} {
	out := []interface{}{}
	for _, rv := range rows {
		row := obj(rv)
		components := []interface{}{}
		for _, cv := range listOf(row["components"]) {
			component := obj(cv)
			copied := map[string]interface{}{}
			for k, v := range component {
				copied[k] = v
			}
			typ := int(asFloat(component["type"]))
			if typ == 2 || typ == 3 || typ == 5 || typ == 6 ||
				typ == 7 || typ == 8 {
				copied["disabled"] = true
			}
			if nested := listOf(component["components"]); len(nested) > 0 {
				copied["components"] =
					disableComponentRows(nested)
			}
			if inner := obj(component["component"]); inner != nil {
				copiedInner := map[string]interface{}{}
				for k, v := range inner {
					copiedInner[k] = v
				}
				copiedInner["disabled"] = true
				copied["component"] = copiedInner
			}
			components = append(components, copied)
		}
		copiedRow := map[string]interface{}{}
		for k, v := range row {
			copiedRow[k] = v
		}
		copiedRow["components"] = components
		out = append(out, copiedRow)
	}
	return out
}

// 💡 実行したユーザーのIDをコンテキストから取る
func ownerIDOf(exec *execContext) string {
	if exec == nil || exec.base == nil {
		return ""
	}
	if member := obj(exec.base["member"]); member != nil {
		return str(member, "id")
	}
	if author := obj(exec.base["author"]); author != nil {
		return str(author, "id")
	}
	return ""
}

// 📌 アクション1件をDiscordへ反映する
func (c *discordClient) executeAction(action *ordered,
	exec *execContext) error {
	kind := toText(action.get("kind"))
	switch kind {
	case "log":
		c.logf("[%s] %s", toText(action.get("level")),
			toText(action.get("text")))
		return nil
	case "remind":
		// 💡 予約の記録はVM側で済んでおり、後でタイマーを張る
		return nil
	case "defer":
		if exec.interaction != nil &&
			!exec.interaction.responded {
			data := map[string]interface{}{}
			if action.get("ephemeral") == true {
				data["flags"] = 64
			}
			_, _, err := c.interactionCallback(exec, 5, data)
			if err == nil {
				exec.interaction.deferred = true
			}
			return err
		}
		if exec.channelID != "" {
			return c.sendTyping(exec.channelID)
		}
		return nil
	case "show_modal":
		if exec.interaction == nil {
			return fmt.Errorf(
				"モーダルはコマンドやボタンからだけ表示できます。")
		}
		if exec.interaction.responded {
			return fmt.Errorf(
				"既に応答したためモーダルを表示できません。" +
					"show_modalは最初の応答にしてください。")
		}
		_, _, err := c.interactionCallback(
			exec, 9, modalJSON(action))
		return err
	case "typing":
		channelID := exec.channelID
		if action.get("channel") != nil {
			resolved, err := c.resolveChannelID(
				toText(action.get("channel")), exec)
			if err != nil {
				return err
			}
			channelID = resolved
		}
		if channelID == "" {
			return fmt.Errorf(
				"入力中表示の宛先チャンネルが分かりません。")
		}
		return c.sendTyping(channelID)
	case "disable_components":
		if exec.interaction != nil &&
			exec.interaction.responded {
			return c.disableOriginal(exec)
		}
		if exec.channelID != "" && exec.messageID != "" {
			return c.disableComponents(
				exec.channelID, exec.messageID)
		}
		return nil
	case "edit_message":
		data, err := discordMessagePayload(action, true)
		if err != nil {
			return err
		}
		target := toText(action.get("target"))
		if target == "" {
			return fmt.Errorf("編集するメッセージが分かりません。")
		}
		channelID := exec.channelID
		if channelID == "" {
			return fmt.Errorf(
				"編集するメッセージのチャンネルが分かりません。")
		}
		files, fileErr := c.attachmentFiles(action)
		if fileErr != nil {
			return fileErr
		}
		if len(files) > 0 {
			_, err = c.restMultipart("PATCH",
				"/channels/"+url.PathEscape(channelID)+
					"/messages/"+url.PathEscape(target), data, files)
		} else {
			_, _, err = c.rest("PATCH",
				"/channels/"+url.PathEscape(channelID)+
					"/messages/"+url.PathEscape(target), data)
		}
		if err == nil {
			c.afterSend(action, data, channelID, target,
				ownerIDOf(exec))
		}
		return err
	case "reply", "followup", "update", "send":
		_, _, err := c.executeMessageAction(action, exec, kind)
		return err
	default:
		c.logf("知らないアクションを読み飛ばしました: %s", kind)
		return nil
	}
}

// 💡 入力中表示を送る
func (c *discordClient) sendTyping(channelID string) error {
	_, _, err := c.rest("POST",
		"/channels/"+url.PathEscape(channelID)+"/typing", nil)
	return err
}

// 💡 インタラクションの元メッセージの部品を無効化する
func (c *discordClient) disableOriginal(exec *execContext) error {
	base := "/webhooks/" + url.PathEscape(c.appID) + "/" +
		url.PathEscape(exec.interaction.token) +
		"/messages/@original"
	msg, err := c.restJSON("GET", base, nil)
	if err != nil {
		// 💡 元メッセージが取れない場合はチャンネル側で試す
		if exec.channelID != "" && exec.messageID != "" {
			return c.disableComponents(
				exec.channelID, exec.messageID)
		}
		return err
	}
	components := disableComponentRows(listOf(msg["components"]))
	_, _, err = c.rest("PATCH", base, map[string]interface{}{
		"components": components})
	return err
}

// 📌 メッセージ系アクション（reply・followup・update・send）を送る
func (c *discordClient) executeMessageAction(action *ordered,
	exec *execContext, kind string) (string, string, error) {
	forEdit := kind == "update"
	data, err := discordMessagePayload(action, forEdit)
	if err != nil {
		return "", "", err
	}
	files, err := c.attachmentFiles(action)
	if err != nil {
		return "", "", err
	}
	ephemeral := action.get("ephemeral") == true
	var channelID, messageID string
	switch {
	case kind == "send":
		resolved, err := c.resolveChannelID(
			toText(action.get("channel")), exec)
		if err != nil {
			return "", "", err
		}
		channelID, messageID, err =
			c.sendToChannelFiles(resolved, data, files)
		if err != nil {
			return "", "", err
		}
	case exec.interaction != nil && kind == "update" &&
		!exec.interaction.responded:
		channelID, messageID, err =
			c.interactionCallbackFiles(exec, 7, data, files)
		if err != nil {
			return "", "", err
		}
		if messageID == "" {
			messageID = exec.messageID
			channelID = exec.channelID
		}
	case exec.interaction != nil && kind == "update":
		path := "/webhooks/" + url.PathEscape(c.appID) + "/" +
			url.PathEscape(exec.interaction.token) +
			"/messages/@original"
		var msg map[string]interface{}
		if len(files) > 0 {
			msg, err = c.restMultipart("PATCH", path, data, files)
		} else {
			msg, err = c.restJSON("PATCH", path, data)
		}
		if err != nil {
			return "", "", err
		}
		channelID, messageID = str(msg, "channel_id"), str(msg, "id")
	case exec.interaction != nil &&
		!exec.interaction.responded && !exec.interaction.deferred:
		if ephemeral {
			addMessageFlag(data, 64)
		}
		channelID, messageID, err =
			c.interactionCallbackFiles(exec, 4, data, files)
		if err != nil {
			return "", "", err
		}
	case exec.interaction != nil:
		if ephemeral {
			addMessageFlag(data, 64)
		}
		channelID, messageID, err =
			c.interactionFollowupFiles(exec, data, files)
		if err != nil {
			return "", "", err
		}
	case kind == "update" && exec.channelID != "" &&
		exec.messageID != "":
		path := "/channels/" + url.PathEscape(exec.channelID) +
			"/messages/" + url.PathEscape(exec.messageID)
		if len(files) > 0 {
			_, err = c.restMultipart("PATCH", path, data, files)
		} else {
			_, _, err = c.rest("PATCH", path, data)
		}
		if err != nil {
			return "", "", err
		}
		channelID, messageID = exec.channelID, exec.messageID
	case exec.channelID != "":
		if kind == "reply" && exec.messageID != "" &&
			data["message_reference"] == nil {
			data["message_reference"] = map[string]interface{}{
				"message_id":         exec.messageID,
				"fail_if_not_exists": false}
			if mentions, ok := data["allowed_mentions"].(map[string]interface{}); ok {
				if raw := obj(action.get("payload")); raw != nil {
					for _, v := range listOf(raw["allow_mentions"]) {
						if toText(v) == "replied_user" {
							mentions["replied_user"] = true
						}
					}
				}
			}
		}
		channelID, messageID, err =
			c.sendToChannelFiles(exec.channelID, data, files)
		if err != nil {
			return "", "", err
		}
	default:
		if text := toText(action.get("text")); text != "" {
			c.logf("%s", text)
		}
		return "", "", nil
	}
	if channelID == "" {
		channelID = exec.channelID
	}
	c.afterSend(action, data, channelID, messageID, ownerIDOf(exec))
	return channelID, messageID, nil
}

// 💡 Gatewayイベント名からSabaLangのハンドラ名への対応
var gatewayEventNames = map[string]string{
	"GUILD_MEMBER_ADD":                 "member_join",
	"GUILD_MEMBER_REMOVE":              "member_leave",
	"GUILD_MEMBER_UPDATE":              "member_update",
	"MESSAGE_REACTION_ADD":             "reaction_add",
	"MESSAGE_REACTION_REMOVE":          "reaction_remove",
	"MESSAGE_UPDATE":                   "message_edit",
	"MESSAGE_DELETE":                   "message_delete",
	"MESSAGE_DELETE_BULK":              "message_bulk_delete",
	"TYPING_START":                     "typing_start",
	"PRESENCE_UPDATE":                  "presence_update",
	"VOICE_STATE_UPDATE":               "voice_state",
	"THREAD_CREATE":                    "thread_create",
	"THREAD_UPDATE":                    "thread_update",
	"THREAD_DELETE":                    "thread_delete",
	"THREAD_MEMBER_UPDATE":             "thread_member_join",
	"INVITE_CREATE":                    "invite_create",
	"INVITE_DELETE":                    "invite_delete",
	"GUILD_EMOJIS_UPDATE":              "emoji_update",
	"GUILD_STICKERS_UPDATE":            "sticker_update",
	"WEBHOOKS_UPDATE":                  "webhook_update",
	"CHANNEL_CREATE":                   "channel_create",
	"CHANNEL_UPDATE":                   "channel_update",
	"CHANNEL_DELETE":                   "channel_delete",
	"GUILD_ROLE_CREATE":                "role_create",
	"GUILD_ROLE_UPDATE":                "role_update",
	"GUILD_ROLE_DELETE":                "role_delete",
	"GUILD_SCHEDULED_EVENT_CREATE":     "scheduled_event_create",
	"GUILD_SCHEDULED_EVENT_UPDATE":     "scheduled_event_update",
	"GUILD_SCHEDULED_EVENT_DELETE":     "scheduled_event_delete",
	"AUTO_MODERATION_RULE_CREATE":      "automod_rule_create",
	"AUTO_MODERATION_RULE_UPDATE":      "automod_rule_update",
	"AUTO_MODERATION_RULE_DELETE":      "automod_rule_delete",
	"AUTO_MODERATION_ACTION_EXECUTION": "automod_execution",
	"GUILD_AUDIT_LOG_ENTRY_CREATE":     "audit_log_create",
}

// 📌 Gatewayイベントを振り分ける
func (c *discordClient) dispatchEvent(event string,
	data map[string]interface{}) {
	switch event {
	case "MESSAGE_CREATE":
		c.handleMessage(data)
	case "INTERACTION_CREATE":
		c.handleInteraction(data)
	case "GUILD_CREATE":
		c.cacheGuild(data)
		guildID := str(data, "id")
		c.cacheMu.Lock()
		known := c.knownGuilds[guildID]
		c.knownGuilds[guildID] = true
		c.cacheMu.Unlock()
		if c.readyDone && !known && c.hasHandler("guild_join") {
			ctx := c.baseContext(map[string]interface{}{
				"guild": c.guildObject(guildID)})
			c.runSimpleHandler("guild_join", ctx, &execContext{
				guildID: guildID, base: ctx})
		}
	case "GUILD_DELETE":
		guildID := str(data, "id")
		c.cacheMu.Lock()
		delete(c.knownGuilds, guildID)
		delete(c.guildNames, guildID)
		delete(c.guildRoles, guildID)
		delete(c.botRoles, guildID)
		delete(c.guildCache, guildID)
		c.cacheMu.Unlock()
		if c.hasHandler("guild_leave") {
			ctx := c.baseContext(map[string]interface{}{
				"guild": c.guildObject(guildID)})
			c.runSimpleHandler("guild_leave", ctx, &execContext{
				guildID: guildID, base: ctx})
		}
	case "GUILD_ROLE_CREATE", "GUILD_ROLE_UPDATE",
		"GUILD_ROLE_DELETE", "GUILD_MEMBER_UPDATE":
		c.cacheRoleEvent(event, data)
		c.dispatchGeneric(event, data)
	case "CHANNEL_CREATE", "CHANNEL_UPDATE":
		c.cacheChannel(data)
		c.dispatchGeneric(event, data)
	case "VOICE_STATE_UPDATE":
		guildID := str(data, "guild_id")
		c.cacheMu.Lock()
		key := guildID + "/" + str(data, "user_id")
		before := c.voiceStates[key]
		c.voiceStates[key] = data
		c.cacheMu.Unlock()
		c.dispatchGenericVoice(data, before)
	case "CHANNEL_DELETE":
		c.cacheMu.Lock()
		delete(c.channels, str(data, "id"))
		c.cacheMu.Unlock()
		c.dispatchGeneric(event, data)
	default:
		c.dispatchGeneric(event, data)
	}
}

// 💡 ギルドと配下チャンネルをキャッシュする
func (c *discordClient) cacheGuild(data map[string]interface{}) {
	c.cacheMu.Lock()
	defer c.cacheMu.Unlock()
	guildID := str(data, "id")
	if guildID != "" {
		c.guildCache[guildID] = data
	}
	if str(data, "name") != "" {
		c.guildNames[guildID] = str(data, "name")
	}
	for _, cv := range list(data, "channels") {
		channel := obj(cv)
		copied := map[string]interface{}{}
		for k, v := range channel {
			copied[k] = v
		}
		copied["guild_id"] = guildID
		c.channels[str(channel, "id")] = copied
	}
	for _, tv := range list(data, "threads") {
		thread := obj(tv)
		copied := map[string]interface{}{}
		for k, v := range thread {
			copied[k] = v
		}
		copied["guild_id"] = guildID
		c.channels[str(thread, "id")] = copied
	}
	for _, vv := range list(data, "voice_states") {
		state := obj(vv)
		c.voiceStates[guildID+"/"+str(state, "user_id")] = state
	}
	if guildID != "" {
		roles := map[string]uint64{}
		for _, rv := range list(data, "roles") {
			role := obj(rv)
			bits, err := strconv.ParseUint(
				str(role, "permissions"), 10, 64)
			if err == nil && str(role, "id") != "" {
				roles[str(role, "id")] = bits
			}
		}
		if len(roles) > 0 {
			c.guildRoles[guildID] = roles
		}
		for _, mv := range list(data, "members") {
			member := obj(mv)
			user := obj(member["user"])
			if user == nil || str(user, "id") != c.botID {
				continue
			}
			roleIDs := []string{}
			for _, rv := range list(member, "roles") {
				roleIDs = append(roleIDs, toText(rv))
			}
			c.botRoles[guildID] = roleIDs
		}
	}
}

// 💡 ロールとBotメンバーの変更を権限キャッシュへ反映する
func (c *discordClient) cacheRoleEvent(
	event string, data map[string]interface{}) {
	guildID := str(data, "guild_id")
	if guildID == "" {
		return
	}
	c.cacheMu.Lock()
	defer c.cacheMu.Unlock()
	switch event {
	case "GUILD_ROLE_CREATE", "GUILD_ROLE_UPDATE":
		role := obj(data["role"])
		bits, err := strconv.ParseUint(
			str(role, "permissions"), 10, 64)
		if err == nil && str(role, "id") != "" {
			if c.guildRoles[guildID] == nil {
				c.guildRoles[guildID] = map[string]uint64{}
			}
			c.guildRoles[guildID][str(role, "id")] = bits
		}
	case "GUILD_ROLE_DELETE":
		delete(c.guildRoles[guildID], str(data, "role_id"))
	case "GUILD_MEMBER_UPDATE":
		user := obj(data["user"])
		if user != nil && str(user, "id") == c.botID {
			roleIDs := []string{}
			for _, rv := range list(data, "roles") {
				roleIDs = append(roleIDs, toText(rv))
			}
			c.botRoles[guildID] = roleIDs
		}
	}
}

// 💡 チャンネル1件をキャッシュする
func (c *discordClient) cacheChannel(data map[string]interface{}) {
	c.cacheMu.Lock()
	defer c.cacheMu.Unlock()
	copied := map[string]interface{}{}
	for k, v := range data {
		copied[k] = v
	}
	c.channels[str(data, "id")] = copied
}

// 💡 VC状態イベントをbefore・after付きで実行する
func (c *discordClient) dispatchGenericVoice(
	data, before map[string]interface{}) {
	if !c.hasHandler("voice_state") {
		return
	}
	guildID := str(data, "guild_id")
	member := c.memberObjectInGuild(
		obj(data["member"]), obj(obj(data["member"])["user"]), guildID)
	stateOf := func(state map[string]interface{}) *ordered {
		var channel interface{}
		if state != nil && str(state, "channel_id") != "" {
			channel = c.channelObject(str(state, "channel_id"))
		}
		requested := ""
		if state != nil {
			requested = str(state, "request_to_speak_timestamp")
		}
		return newOrdered(
			"channel", channel,
			"self_mute", state != nil && state["self_mute"] == true,
			"self_deaf", state != nil && state["self_deaf"] == true,
			"mute", state != nil && state["mute"] == true,
			"deaf", state != nil && state["deaf"] == true,
			"streaming",
			state != nil && state["self_stream"] == true,
			"video", state != nil && state["self_video"] == true,
			"suppress",
			state != nil && state["suppress"] == true,
			"requested_to_speak_at", requested)
	}
	after := stateOf(data)
	extra := map[string]interface{}{
		"guild":   c.guildObject(guildID),
		"channel": after.get("channel"),
		"member":  member, "author": member, "user": member,
		"before": stateOf(before),
		"after":  after,
		"event":  data,
	}
	ctx := c.baseContext(extra)
	c.runSimpleHandler("voice_state", ctx, &execContext{
		channelID: str(data, "channel_id"), guildID: guildID,
		base: ctx})
}

// 💡 その他のイベントは同名ハンドラがあれば汎用コンテキストで実行する
func (c *discordClient) dispatchGeneric(event string,
	data map[string]interface{}) {
	name, ok := gatewayEventNames[event]
	if !ok || !c.hasHandler(name) {
		return
	}
	guildID := str(data, "guild_id")
	channelID := str(data, "channel_id")
	user := obj(data["user"])
	memberRaw := obj(data["member"])
	if memberRaw != nil && user == nil {
		user = obj(memberRaw["user"])
	}
	if event == "GUILD_MEMBER_ADD" || event == "GUILD_MEMBER_UPDATE" {
		memberRaw = data
		if user == nil {
			user = obj(data["user"])
		}
	}
	if event == "GUILD_MEMBER_REMOVE" {
		user = obj(data["user"])
	}
	member := c.memberObjectInGuild(memberRaw, user, guildID)
	extra := map[string]interface{}{
		"guild":   c.guildObject(guildID),
		"channel": c.channelObject(channelID),
		"member":  member,
		"author":  member,
		"user":    member,
		"event":   data,
	}
	switch event {
	case "MESSAGE_UPDATE", "MESSAGE_DELETE":
		message := messageObject(data)
		if str(data, "id") != "" {
			message["id"] = str(data, "id")
		}
		extra["message"] = message
		extra["before"] = message
		extra["after"] = message
		if author := obj(data["author"]); author != nil {
			extra["author"] = c.memberObjectInGuild(
				obj(data["member"]), author, guildID)
			extra["member"] = extra["author"]
		}
	case "MESSAGE_DELETE_BULK":
		ids := list(data, "ids")
		messages := []interface{}{}
		for _, id := range ids {
			messages = append(messages, map[string]interface{}{
				"id": toText(id), "channel_id": channelID,
				"guild_id": guildID})
		}
		extra["messages"] = messages
		extra["message_ids"] = ids
		extra["message_count"] = float64(len(ids))
	case "THREAD_CREATE", "THREAD_UPDATE", "THREAD_DELETE":
		thread := channelRecord(data)
		extra["thread"] = thread
		extra["channel"] = thread
		if guildID == "" {
			guildID = str(data, "guild_id")
		}
	case "INVITE_CREATE", "INVITE_DELETE":
		extra["invite"] = inviteRecord(data, c)
	case "CHANNEL_CREATE", "CHANNEL_UPDATE", "CHANNEL_DELETE":
		extra["channel"] = channelRecord(data)
		if guildID == "" {
			guildID = str(data, "guild_id")
		}
	case "GUILD_ROLE_CREATE", "GUILD_ROLE_UPDATE":
		extra["role"] = roleRecord(obj(data["role"]))
	case "GUILD_ROLE_DELETE":
		extra["role"] = map[string]interface{}{
			"id": str(data, "role_id")}
	}
	if data["message_id"] != nil && extra["message"] == nil {
		extra["message"] = map[string]interface{}{
			"id":         str(data, "message_id"),
			"channel_id": channelID, "guild_id": guildID}
	}
	if emoji := obj(data["emoji"]); emoji != nil {
		extra["emoji"] = emojiRecord(emoji)
		extra["reaction"] = map[string]interface{}{
			"emoji":      emojiRecord(emoji),
			"message_id": str(data, "message_id"),
			"count":      float64(1)}
	}
	ctx := c.baseContext(extra)
	c.runSimpleHandler(name, ctx, &execContext{
		channelID: channelID, guildID: guildID,
		messageID: str(data, "message_id"), base: ctx})
}

// 📌 メッセージ受信（messageハンドラとprefixコマンド）
func (c *discordClient) handleMessage(data map[string]interface{}) {
	author := obj(data["author"])
	if author == nil || author["bot"] == true {
		return
	}
	channelID := str(data, "channel_id")
	guildID := str(data, "guild_id")
	member := c.memberObjectInGuild(obj(data["member"]), author, guildID)
	ctx := c.baseContext(map[string]interface{}{
		"message": messageObject(data),
		"content": str(data, "content"),
		"channel": c.channelObject(channelID),
		"guild":   c.guildObject(guildID),
		"member":  member,
		"author":  member,
		"user":    member,
	})
	if message := obj(ctx["message"]); message != nil {
		message["channel"] = ctx["channel"]
		message["guild"] = ctx["guild"]
		message["author"] = member
	}
	exec := &execContext{channelID: channelID, guildID: guildID,
		messageID: str(data, "id"), base: ctx}
	content := str(data, "content")
	c.execute(func() error {
		if err := c.vm.runHandler("message", ctx, ""); err != nil {
			return err
		}
		// 💡 プレフィックスコマンドは宣言した接頭辞と名前・別名だけ受ける
		for _, cmd := range c.ir.PrefixCommands {
			prefix := str(cmd, "prefix")
			if prefix == "" {
				prefix = str(c.ir.Bot, "prefix")
			}
			if prefix == "" ||
				!strings.HasPrefix(content, prefix) {
				continue
			}
			rest := strings.TrimSpace(
				strings.TrimPrefix(content, prefix))
			parts := strings.Fields(rest)
			if len(parts) == 0 {
				continue
			}
			name := parts[0]
			matched := str(cmd, "name") == name
			for _, av := range list(cmd, "aliases") {
				if toText(av) == name {
					matched = true
				}
			}
			if !matched {
				continue
			}
			options := map[string]interface{}{}
			decls := list(cmd, "options")
			for i, ov := range decls {
				o := obj(ov)
				if i == len(decls)-1 {
					if i+1 < len(parts) {
						options[str(o, "name")] =
							strings.Join(parts[i+1:], " ")
					}
				} else if i+1 < len(parts) {
					options[str(o, "name")] = parts[i+1]
				}
			}
			if notice := c.commandNotice(
				c.vm.findPrefixCommand(name),
				c.actorFromMessage(data)); notice != "" {
				c.sendNotice(exec, notice)
				return nil
			}
			return c.vm.runPrefixCommand(name, options, ctx)
		}
		return nil
	}, exec)
}

// 💡 解決済みオブジェクト（user・role・channel等）を読みやすい形にする
func resolvedObject(kind string,
	raw map[string]interface{}) map[string]interface{} {
	if raw == nil {
		return nil
	}
	switch kind {
	case "user", "member":
		return userObject(raw)
	case "role":
		return map[string]interface{}{
			"id": str(raw, "id"), "name": str(raw, "name"),
			"mention": "<@&" + str(raw, "id") + ">",
			"kind":    "role"}
	case "channel":
		return map[string]interface{}{
			"id": str(raw, "id"), "name": str(raw, "name"),
			"mention": "<#" + str(raw, "id") + ">",
			"type":    raw["type"], "kind": "channel"}
	case "attachment":
		return map[string]interface{}{
			"id": str(raw, "id"), "name": str(raw, "filename"),
			"url": str(raw, "url"), "size": raw["size"],
			"kind": "attachment"}
	default:
		return raw
	}
}

// 💡 オプション値を解決済みオブジェクトへ差し替える
func optionValue(option map[string]interface{},
	resolved map[string]interface{}) interface{} {
	value := option["value"]
	typ := int(asFloat(option["type"]))
	kinds := map[int]string{6: "users", 7: "channels",
		8: "roles", 11: "attachments"}
	if typ == 9 {
		// 💡 mentionableはuserとroleのどちらか
		for _, group := range []string{"users", "roles"} {
			if found := obj(obj(resolved[group])[toText(value)]); found != nil {
				kind := "user"
				if group == "roles" {
					kind = "role"
				}
				return resolvedObject(kind, found)
			}
		}
		return value
	}
	group, ok := kinds[typ]
	if !ok {
		return value
	}
	if found := obj(obj(resolved[group])[toText(value)]); found != nil {
		kind := map[string]string{"users": "user",
			"channels": "channel", "roles": "role",
			"attachments": "attachment"}[group]
		out := resolvedObject(kind, found)
		if group == "users" {
			if member := obj(obj(resolved["members"])[toText(value)]); member != nil {
				out = memberObject(member, found)
			}
		}
		return out
	}
	return value
}

// 💡 入れ子オプションから経路と値・フォーカス中項目を集める
func collectOptions(options []interface{},
	resolved map[string]interface{}, path []string,
	values map[string]interface{}) (map[string]interface{},
	[]string) {
	var focused map[string]interface{}
	for _, ov := range options {
		o := obj(ov)
		typ := int(asFloat(o["type"]))
		if typ == 1 || typ == 2 {
			sub, subPath := collectOptions(
				list(o, "options"), resolved,
				append(path, str(o, "name")), values)
			if sub != nil {
				focused = sub
				path = subPath
			} else {
				path = subPath
			}
			continue
		}
		if o["focused"] == true {
			focused = o
		}
		if _, exists := o["value"]; exists {
			values[str(o, "name")] = optionValue(o, resolved)
		}
	}
	return focused, path
}

// 🔐 インタラクションから実行者を取り出す（制限判定用）
func actorFromInteraction(data map[string]interface{}) actorContext {
	actor := actorContext{
		guildID:   str(data, "guild_id"),
		channelID: str(data, "channel_id"),
	}
	// 💡 app_permissionsはそのチャンネルでのBotの実効権限
	if perms, ok := data["app_permissions"]; ok {
		actor.botPermissions = toText(perms)
		actor.hasBotPerms = true
	}
	switch int(asFloat(data["context"])) {
	case 0:
		if data["context"] != nil {
			actor.context = "guild"
		}
	case 1:
		actor.context = "bot_dm"
	case 2:
		actor.context = "private_channel"
	}
	if actor.context == "" {
		actor.context = "bot_dm"
		if actor.guildID != "" {
			actor.context = "guild"
		} else if channel := obj(data["channel"]); channel != nil &&
			int(asFloat(channel["type"])) == 3 {
			actor.context = "private_channel"
		}
	}
	if owners := obj(data["authorizing_integration_owners"]); owners != nil {
		_, hasUser := owners["1"]
		_, hasGuild := owners["0"]
		actor.installUser = hasUser && !hasGuild
	}
	member := obj(data["member"])
	if member != nil {
		if perms, ok := member["permissions"]; ok {
			actor.permissions = toText(perms)
			actor.hasPerms = true
		}
		if user := obj(member["user"]); user != nil {
			actor.userID = str(user, "id")
		}
		for _, rv := range list(member, "roles") {
			actor.memberRoleIDs = append(
				actor.memberRoleIDs, toText(rv))
		}
	}
	if actor.userID == "" {
		if user := obj(data["user"]); user != nil {
			actor.userID = str(user, "id")
		}
	}
	return actor
}

// 🔐 メッセージから実行者を取り出す（制限判定用）
func (c *discordClient) actorFromMessage(
	data map[string]interface{}) actorContext {
	actor := actorContext{
		guildID:   str(data, "guild_id"),
		channelID: str(data, "channel_id"),
	}
	if author := obj(data["author"]); author != nil {
		actor.userID = str(author, "id")
	}
	if member := obj(data["member"]); member != nil {
		if perms, ok := member["permissions"]; ok {
			actor.permissions = toText(perms)
			actor.hasPerms = true
		}
		for _, rv := range list(member, "roles") {
			actor.memberRoleIDs = append(
				actor.memberRoleIDs, toText(rv))
		}
	}
	actor.context = "bot_dm"
	if actor.guildID != "" {
		actor.context = "guild"
	}
	// 💡 実行者権限が無い場合はロール表で解決する
	// 💡 （MESSAGE_CREATEのmemberには通常含まれない）
	if !actor.hasPerms && actor.guildID != "" {
		c.cacheMu.RLock()
		if roles, known := c.guildRoles[actor.guildID]; known {
			bits := roles[actor.guildID]
			for _, roleID := range actor.memberRoleIDs {
				bits |= roles[roleID]
			}
			actor.permissions = strconv.FormatUint(bits, 10)
			actor.hasPerms = true
		}
		c.cacheMu.RUnlock()
	}
	// 💡 Bot側権限はGUILD_CREATEで覚えたロール表から出す。
	// 💡 覚えていない場合は不明として通す（Python版と同じ）
	if actor.guildID != "" {
		c.cacheMu.RLock()
		roles, rolesKnown := c.guildRoles[actor.guildID]
		botRoleIDs, botKnown := c.botRoles[actor.guildID]
		if rolesKnown && botKnown {
			bits := roles[actor.guildID]
			for _, roleID := range botRoleIDs {
				bits |= roles[roleID]
			}
			actor.botPermissions = strconv.FormatUint(bits, 10)
			actor.hasBotPerms = true
		}
		c.cacheMu.RUnlock()
	}
	return actor
}

// 💡 制限で実行できない場合の案内（本人だけに見える形）
func (c *discordClient) sendNotice(
	exec *execContext, text string) {
	data := map[string]interface{}{
		"content": text, "flags": 64,
		"allowed_mentions": map[string]interface{}{
			"parse": []interface{}{}}}
	if exec.interaction != nil {
		_, _, _ = c.interactionCallback(exec, 4, data)
		return
	}
	delete(data, "flags")
	_, _, _ = c.sendToChannel(exec.channelID, data)
}

// 📌 インタラクション受信（スラッシュ・context menu・部品・モーダル）
func (c *discordClient) handleInteraction(
	data map[string]interface{}) {
	typ := int(asFloat(data["type"]))
	inner := obj(data["data"])
	channelID := str(data, "channel_id")
	guildID := str(data, "guild_id")
	user := obj(data["user"])
	memberRaw := obj(data["member"])
	if user == nil && memberRaw != nil {
		user = obj(memberRaw["user"])
	}
	member := c.memberObjectInGuild(memberRaw, user, guildID)
	interaction := &interactionState{
		id: str(data, "id"), token: str(data, "token")}
	exec := &execContext{channelID: channelID, guildID: guildID,
		interaction: interaction}
	if msg := obj(data["message"]); msg != nil {
		exec.messageID = str(msg, "id")
	}
	baseExtra := func() map[string]interface{} {
		return map[string]interface{}{
			"channel": c.channelObject(channelID),
			"guild":   c.guildObject(guildID),
			"member":  member,
			"author":  member,
			"user":    member,
			"message": messageObject(obj(data["message"])),
			"interaction": map[string]interface{}{
				"id": interaction.id, "type": float64(typ)},
		}
	}
	switch typ {
	case 1:
		// 💡 PingにはPongを返す
		_, _, _ = c.interactionCallback(exec, 1, nil)
	case 4:
		c.handleAutocomplete(data, inner, exec, baseExtra())
	case 2:
		c.handleCommandInteraction(data, inner, exec, baseExtra())
	case 3:
		c.handleComponentInteraction(data, inner, exec, baseExtra())
	case 5:
		c.handleModalSubmit(data, inner, exec, baseExtra())
	default:
		c.logf("知らないインタラクションを読み飛ばしました: %d", typ)
	}
}

// 💡 スラッシュコマンドとcontext menuを実行する
func (c *discordClient) handleCommandInteraction(
	data, inner map[string]interface{}, exec *execContext,
	extra map[string]interface{}) {
	resolved := obj(inner["resolved"])
	dataType := int(asFloat(inner["type"]))
	if dataType == 2 || dataType == 3 {
		// 💡 context menu（user・message）
		kind := "context_user"
		targetID := str(inner, "target_id")
		var target map[string]interface{}
		if dataType == 2 {
			rawUser := obj(obj(resolved["users"])[targetID])
			target = userObject(rawUser)
			if rawMember := obj(
				obj(resolved["members"])[targetID]); rawMember != nil {
				target = memberObject(rawMember, rawUser)
			}
		} else {
			kind = "context_message"
			target = messageObject(
				obj(obj(resolved["messages"])[targetID]))
		}
		if target == nil {
			target = map[string]interface{}{"id": targetID}
		}
		extra["target"] = target
		if notice := c.commandNotice(
			c.vm.findContextMenu(str(inner, "name"), kind),
			actorFromInteraction(data)); notice != "" {
			c.sendNotice(exec, notice)
			return
		}
		ctx := c.baseContext(extra)
		exec.base = ctx
		name := str(inner, "name")
		c.execute(func() error {
			return c.vm.runContextMenu(name, kind, ctx)
		}, exec)
		return
	}
	values := map[string]interface{}{}
	_, path := collectOptions(list(inner, "options"), resolved,
		[]string{str(inner, "name")}, values)
	name := strings.Join(path, " ")
	if notice := c.commandNotice(c.vm.findCommand(name),
		actorFromInteraction(data)); notice != "" {
		c.sendNotice(exec, notice)
		return
	}
	ctx := c.baseContext(extra)
	exec.base = ctx
	c.execute(func() error {
		return c.vm.runCommand(name, values, ctx)
	}, exec)
}

// 💡 ボタンと選択メニューを実行する
func (c *discordClient) handleComponentInteraction(
	data, inner map[string]interface{}, exec *execContext,
	extra map[string]interface{}) {
	customID := str(inner, "custom_id")
	componentType := int(asFloat(inner["component_type"]))
	userID := ""
	if member := obj(extra["member"]); member != nil {
		userID = str(member, "id")
	}
	// 🔐 owner_onlyの部品は実行した人だけが使える
	if owner, exists := c.ownerOnly[exec.messageID+"/"+customID]; exists && owner != "" && owner != userID {
		_, _, _ = c.interactionCallback(exec, 4,
			map[string]interface{}{
				"content": "この操作は実行した人だけが使えます。",
				"flags":   64,
				"allowed_mentions": map[string]interface{}{
					"parse": []interface{}{}}})
		return
	}
	// 💡 ページ送りは実行系が受け持つ
	if customID == "page_next" || customID == "page_prev" ||
		customID == "page_info" {
		c.turnPage(exec, customID)
		return
	}
	if componentType == 2 {
		ctx := c.baseContext(extra)
		exec.base = ctx
		c.execute(func() error {
			return c.vm.runHandler("button", ctx, customID)
		}, exec)
		c.ackComponent(exec)
		return
	}
	// 💡 選択メニュー（string・user・role・mentionable・channel）
	values := list(inner, "values")
	selected := &listValue{items: []interface{}{}}
	for _, v := range values {
		selected.items = append(selected.items, v)
	}
	extra["selected"] = selected
	extra["selected_count"] = float64(len(values))
	if len(values) > 0 {
		extra["value"] = values[0]
	} else {
		extra["value"] = nil
	}
	if resolved := obj(inner["resolved"]); resolved != nil {
		objects := &listValue{items: []interface{}{}}
		for _, v := range values {
			objects.items = append(objects.items,
				resolvedSelectObject(resolved, toText(v)))
		}
		extra["selected_objects"] = objects
	}
	ctx := c.baseContext(extra)
	exec.base = ctx
	c.execute(func() error {
		return c.vm.runHandler("select", ctx, customID)
	}, exec)
	c.ackComponent(exec)
}

// 💡 選択結果の解決済みオブジェクトを探す
func resolvedSelectObject(resolved map[string]interface{},
	id string) interface{} {
	for group, kind := range map[string]string{
		"users": "user", "roles": "role", "channels": "channel",
		"attachments": "attachment"} {
		if found := obj(obj(resolved[group])[id]); found != nil {
			if group == "users" {
				if member := obj(
					obj(resolved["members"])[id]); member != nil {
					return memberObject(member, found)
				}
			}
			return resolvedObject(kind, found)
		}
	}
	return map[string]interface{}{"id": id}
}

// 💡 応答が無い部品操作は静かに受け付ける
func (c *discordClient) ackComponent(exec *execContext) {
	if exec.interaction != nil && !exec.interaction.responded {
		_, _, _ = c.interactionCallback(exec, 6, nil)
	}
}

// 💡 ページをめくって元メッセージを更新する
func (c *discordClient) turnPage(exec *execContext, customID string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	state := c.pageStates[exec.messageID]
	if state == nil {
		_, _, _ = c.interactionCallback(exec, 4,
			map[string]interface{}{
				"content": "ページがありません。" +
					"もう一度コマンドを実行してください。",
				"flags": 64,
				"allowed_mentions": map[string]interface{}{
					"parse": []interface{}{}}})
		return
	}
	if customID == "page_prev" && state.current > 0 {
		state.current--
	}
	if customID == "page_next" &&
		state.current < len(state.pages)-1 {
		state.current++
	}
	page := obj(state.pages[state.current])
	embeds := []interface{}{}
	for _, ev := range listOf(page["embeds"]) {
		embeds = append(embeds, discordEmbed(obj(ev)))
	}
	data := map[string]interface{}{}
	for k, v := range state.payload {
		data[k] = v
	}
	data["content"] = toText(page["content"])
	data["embeds"] = embeds
	data["components"] = []interface{}{
		pageButtons(state.current, len(state.pages))}
	delete(data, "flags")
	delete(data, "message_reference")
	delete(data, "poll")
	delete(data, "sticker_ids")
	if _, _, err := c.interactionCallback(exec, 7, data); err != nil {
		c.logf("ページ送りに失敗しました: %v", err)
	}
}

// 💡 モーダル送信値を集めてハンドラを実行する
func (c *discordClient) handleModalSubmit(
	data, inner map[string]interface{}, exec *execContext,
	extra map[string]interface{}) {
	modalID := str(inner, "custom_id")
	resolved := obj(inner["resolved"])
	values := map[string]interface{}{}
	var collect func(components []interface{})
	collect = func(components []interface{}) {
		for _, cv := range components {
			component := obj(cv)
			if nested := list(component, "components"); len(nested) > 0 {
				collect(nested)
			}
			if innerComponent := obj(component["component"]); innerComponent != nil {
				collect([]interface{}{innerComponent})
			}
			customID := str(component, "custom_id")
			if customID == "" {
				continue
			}
			if _, exists := component["value"]; exists {
				values[customID] = component["value"]
			}
			if selected := list(component, "values"); len(selected) > 0 {
				items := &listValue{items: []interface{}{}}
				for _, v := range selected {
					items.items = append(items.items, v)
				}
				values[customID+"_values"] = items
				if resolved != nil {
					values[customID] = resolvedSelectObject(
						resolved, toText(selected[0]))
				} else {
					values[customID] = selected[0]
				}
			}
		}
	}
	collect(list(inner, "components"))
	for k, v := range values {
		extra[k] = v
	}
	ctx := c.baseContext(extra)
	exec.base = ctx
	c.execute(func() error {
		return c.vm.runHandler("modal", ctx, modalID)
	}, exec)
}

// 💡 オートコンプリート候補をユーザー関数から作る
func (c *discordClient) handleAutocomplete(
	data, inner map[string]interface{}, exec *execContext,
	extra map[string]interface{}) {
	respond := func(choices []interface{}) {
		_, _, _ = c.interactionCallback(exec, 8,
			map[string]interface{}{"choices": choices})
	}
	values := map[string]interface{}{}
	focused, path := collectOptions(list(inner, "options"),
		obj(inner["resolved"]),
		[]string{str(inner, "name")}, values)
	if focused == nil {
		respond([]interface{}{})
		return
	}
	// 💡 対象コマンドとオプション宣言から関数名を引く
	var fnName string
	for _, cmd := range c.ir.Commands {
		var cmdPath []string
		for _, pv := range list(cmd, "path") {
			cmdPath = append(cmdPath, toText(pv))
		}
		if len(cmdPath) == 0 {
			cmdPath = []string{str(cmd, "name")}
		}
		if strings.Join(cmdPath, " ") != strings.Join(path, " ") {
			continue
		}
		for _, ov := range list(cmd, "options") {
			o := obj(ov)
			if str(o, "name") == str(focused, "name") {
				fnName = str(o, "autocomplete")
			}
		}
	}
	if fnName == "" {
		respond([]interface{}{})
		return
	}
	ctx := c.baseContext(extra)
	c.mu.Lock()
	c.currentExec = exec
	c.vm.host = c
	c.vm.actions = nil
	c.vm.steps = 0
	items, err := c.vm.runAutocomplete(fnName,
		[]interface{}{focused["value"]}, ctx)
	var result interface{} = &listValue{items: items}
	if err == nil {
		err = c.flushActions()
	}
	c.currentExec = nil
	c.mu.Unlock()
	if err != nil {
		c.logf("オートコンプリートでエラーになりました: %v", err)
		respond([]interface{}{})
		return
	}
	choices := []interface{}{}
	if items, ok := listItems(result); ok {
		for _, item := range items {
			if len(choices) >= 25 {
				break
			}
			if m := obj(item); m != nil {
				name := toText(m["name"])
				if name == "" {
					name = toText(m["label"])
				}
				value := m["value"]
				if value == nil {
					value = name
				}
				choices = append(choices, map[string]interface{}{
					"name":  truncateRunes(name, 100),
					"value": value})
			} else {
				choices = append(choices, map[string]interface{}{
					"name":  truncateRunes(toText(item), 100),
					"value": item})
			}
		}
	}
	respond(choices)
}

// 📌 scheduleの周期実行を始める
func (c *discordClient) startSchedules() {
	if c.schedulesOn {
		return
	}
	c.schedulesOn = true
	c.scheduleStop = make(chan struct{})
	for _, sc := range c.ir.Schedules {
		schedule := sc
		go c.runScheduleLoop(schedule, c.scheduleStop)
	}
}

// 💡 scheduleを止めて張り直す（ホットリロード用）
func (c *discordClient) restartSchedules() {
	if c.scheduleStop != nil {
		close(c.scheduleStop)
		c.scheduleStop = nil
	}
	c.schedulesOn = false
	if c.readyDone {
		c.startSchedules()
	}
}

// 💡 schedule1件の待ち合わせ（intervalは周期、dailyは毎日その時刻）
func (c *discordClient) runScheduleLoop(
	schedule map[string]interface{}, stop chan struct{}) {
	kind := str(schedule, "kind")
	for {
		var wait time.Duration
		if kind == "interval" {
			seconds := asFloat(schedule["interval_seconds"])
			if seconds <= 0 {
				return
			}
			wait = time.Duration(seconds * float64(time.Second))
		} else if kind == "daily" {
			zone := str(schedule, "timezone")
			if zone == "" {
				zone = str(c.ir.Bot, "timezone")
			}
			if zone == "" {
				zone = "Asia/Tokyo"
			}
			next, err := nextDaily(
				str(schedule, "time"), zone, time.Now())
			if err != nil {
				c.logf("schedule %s の時刻を読めません: %v",
					str(schedule, "name"), err)
				return
			}
			wait = time.Until(next)
		} else {
			return
		}
		select {
		case <-c.done:
			return
		case <-stop:
			return
		case <-time.After(wait):
		}
		// 💡 張り直しと競合した場合は旧scheduleを実行しない
		select {
		case <-stop:
			return
		default:
		}
		c.fireSchedule(schedule)
	}
}

// 💡 次のdaily実行時刻を求める
func nextDaily(clock, zone string,
	now time.Time) (time.Time, error) {
	loc, err := time.LoadLocation(zone)
	if err != nil {
		return time.Time{}, fmt.Errorf(
			"タイムゾーン %s を読み取れませんでした。", zone)
	}
	parts := strings.Split(clock, ":")
	if len(parts) < 2 {
		return time.Time{}, fmt.Errorf(
			"時刻 %s は HH:MM の形で指定してください。", clock)
	}
	hour, err1 := strconv.Atoi(parts[0])
	minute, err2 := strconv.Atoi(parts[1])
	if err1 != nil || err2 != nil || hour < 0 || hour > 23 ||
		minute < 0 || minute > 59 {
		return time.Time{}, fmt.Errorf(
			"時刻 %s が正しくありません。", clock)
	}
	local := now.In(loc)
	next := time.Date(local.Year(), local.Month(), local.Day(),
		hour, minute, 0, 0, loc)
	if !next.After(now) {
		next = next.AddDate(0, 0, 1)
	}
	return next, nil
}

// 💡 schedule本体を実行する（per_guildはギルドごとに）
func (c *discordClient) fireSchedule(
	schedule map[string]interface{}) {
	name := str(schedule, "name")
	if schedule["per_guild"] == true {
		c.cacheMu.RLock()
		guildIDs := make([]string, 0, len(c.knownGuilds))
		for id := range c.knownGuilds {
			guildIDs = append(guildIDs, id)
		}
		c.cacheMu.RUnlock()
		sort.Strings(guildIDs)
		if len(guildIDs) > 0 {
			for _, guildID := range guildIDs {
				ctx := c.baseContext(map[string]interface{}{
					"guild": c.guildObject(guildID)})
				exec := &execContext{
					guildID: guildID, base: ctx}
				c.execute(func() error {
					return c.vm.runSchedule(name, ctx)
				}, exec)
			}
			return
		}
	}
	ctx := c.baseContext(nil)
	exec := &execContext{base: ctx}
	c.execute(func() error {
		return c.vm.runSchedule(name, ctx)
	}, exec)
}

// 💡 reminderの送信先などを保存する入れ物
func (c *discordClient) reminderContexts() map[string]interface{} {
	contexts := obj(c.vm.storeData["__reminder_contexts__"])
	if contexts == nil {
		contexts = map[string]interface{}{}
		c.vm.storeData["__reminder_contexts__"] = contexts
	}
	return contexts
}

// 💡 reminderの実行時刻を求める
func reminderDue(record map[string]interface{},
	saved map[string]interface{}, now time.Time) time.Time {
	if saved != nil && saved["due_at"] != nil {
		return time.Unix(int64(asFloat(saved["due_at"])), 0)
	}
	if atText := toText(record["at_text"]); atText != "" {
		if moment, err := parseMoment(atText, "Asia/Tokyo"); err == nil {
			return moment
		}
	}
	delay := asFloat(record["delay_seconds"])
	if delay < 0 {
		delay = 0
	}
	return now.Add(time.Duration(delay * float64(time.Second)))
}

// 📌 未実行reminderへタイマーを張る（VM実行の直後に呼ぶ）
func (c *discordClient) armRemindersLocked(
	base map[string]interface{}) {
	c.armReminders(base)
}

// 💡 起動時に保存済みreminderへタイマーを張る
func (c *discordClient) armPersistedReminders() {
	c.mu.Lock()
	defer c.mu.Unlock()
	// 💡 reminder_restart skipでは期限切れ分を実行しない
	if str(c.ir.Bot, "reminder_restart") == "skip" {
		now := time.Now()
		contexts := c.reminderContexts()
		kept := []interface{}{}
		dropped := 0
		for _, rv := range c.vm.pendingReminders() {
			record := obj(rv)
			saved := obj(contexts[str(record, "id")])
			due := reminderDue(record, saved, now)
			if saved != nil && saved["due_at"] != nil &&
				due.Before(now) {
				dropped++
				delete(contexts, str(record, "id"))
				continue
			}
			kept = append(kept, rv)
		}
		c.vm.setPendingReminders(kept)
		if dropped > 0 {
			c.logf("期限切れリマインダー %d 件を"+
				"reminder_restart skipのため実行しませんでした。",
				dropped)
		}
		c.vm.saveStore()
	}
	c.armReminders(nil)
}

// 💡 タイマーが無いreminderへ張り、消えた分は止める
func (c *discordClient) armReminders(
	base map[string]interface{}) {
	pending := c.vm.pendingReminders()
	present := map[string]bool{}
	contexts := c.reminderContexts()
	now := time.Now()
	for _, rv := range pending {
		record := obj(rv)
		key := fmt.Sprintf("%p", record)
		present[key] = true
		if _, exists := c.reminderTimers[key]; exists {
			continue
		}
		id := str(record, "id")
		saved := obj(contexts[id])
		due := reminderDue(record, saved, now)
		if saved == nil {
			saved = map[string]interface{}{}
			if base != nil {
				if channel := obj(base["channel"]); channel != nil {
					saved["channel_id"] = str(channel, "id")
				}
				if guild := obj(base["guild"]); guild != nil {
					saved["guild_id"] = str(guild, "id")
				}
				if member := obj(base["member"]); member != nil {
					saved["member_id"] = str(member, "id")
				}
			}
			saved["due_at"] = float64(due.Unix())
			contexts[id] = saved
		}
		wait := time.Until(due)
		if wait < 0 {
			wait = 0
		}
		captured := record
		capturedSaved := saved
		c.reminderTimers[key] = time.AfterFunc(wait, func() {
			c.fireReminder(captured, capturedSaved)
		})
	}
	for key, timer := range c.reminderTimers {
		if !present[key] {
			timer.Stop()
			delete(c.reminderTimers, key)
		}
	}
	c.vm.saveStore()
}

// 💡 reminder本体を実行し、予約を取り除く
func (c *discordClient) fireReminder(
	record, saved map[string]interface{}) {
	channelID := str(saved, "channel_id")
	guildID := str(saved, "guild_id")
	memberID := str(saved, "member_id")
	var member map[string]interface{}
	if memberID != "" {
		member = map[string]interface{}{
			"id": memberID, "mention": "<@" + memberID + ">"}
	}
	ctx := c.baseContext(map[string]interface{}{
		"channel": c.channelObject(channelID),
		"guild":   c.guildObject(guildID),
		"member":  member,
		"author":  member,
	})
	exec := &execContext{channelID: channelID,
		guildID: guildID, base: ctx}
	c.execute(func() error {
		// 💡 取り消されていたら実行しない
		found := false
		kept := []interface{}{}
		for _, rv := range c.vm.pendingReminders() {
			if fmt.Sprintf("%p", obj(rv)) == fmt.Sprintf("%p", record) {
				found = true
				continue
			}
			kept = append(kept, rv)
		}
		if !found {
			return nil
		}
		c.vm.setPendingReminders(kept)
		delete(c.reminderContexts(), str(record, "id"))
		c.vm.saveStore()
		args := list(record, "args")
		cloned := make([]interface{}, len(args))
		for i, arg := range args {
			cloned[i] = cloneValue(arg)
		}
		return c.vm.runReminder(str(record, "name"), cloned, ctx)
	}, exec)
}
