// 📌 Discord音声接続（単体バイナリ版サイドカー）
// 💡 本体Gateway（op4 Voice State Update）と音声Gateway
// 💡 （v8、Identify / Ready / Select Protocol / Session
// 💡 Description / Heartbeat / Speaking）、UDP IP discovery、
// 💡 RTP＋転送暗号化（aead_aes256_gcm_rtpsize 優先、
// 💡 aead_xchacha20_poly1305_rtpsize 必須対応）をGo標準
// 💡 ライブラリだけで実装する。XChaCha20-Poly1305は標準に
// 💡 無いため、RFC 8439とXChaChaドラフトの仕様どおりに
// 💡 自前実装し、公式テストベクタで単体テストする。
// 💡 DAVE（MLSによるE2EE）は未実装。2026-03-01以降の
// 💡 DiscordはE2EE必須で、DAVE未対応の接続は音声Gatewayに
// 💡 拒否される（close 4017等）。その場合は黙って成功に
// 💡 せず、Rust単体版 saba-rust voice-sidecar または
// 💡 Python版サイドカー（discord.py＋davey）への案内付き
// 💡 明示エラーにする。到達範囲はREADME参照
package main

import (
	"bytes"
	"context"
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"math/bits"
	"net"
	"os"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

// 💡 音声Gatewayの版（公式推奨は8）
const voiceGatewayVersion = 8

// 💡 転送暗号化モード（廃止済みxsalsa系は選ばない）
const (
	voiceModeAES256GCM = "aead_aes256_gcm_rtpsize"
	voiceModeXChaCha   = "aead_xchacha20_poly1305_rtpsize"
)

// 💡 Opusフレーム長（20ms・48kHz）と無音フレーム
const (
	voiceFrameSamples = 960
	voiceFrameMillis  = 20
)

var voiceSilenceFrame = []byte{0xF8, 0xFF, 0xFE}

// 💡 参加待ちの上限（VOICE_STATE/SERVER_UPDATEと音声接続）
var voiceJoinTimeout = 30 * time.Second

// 📌 本体Gatewayの音声用セッション
// 💡 サイドカー専用のGateway接続を1本持ち、音声参加の
// 💡 op4送信と VOICE_STATE_UPDATE / VOICE_SERVER_UPDATE の
// 💡 受信だけを担う。intentsは guilds＋guild_voice_states
type sidecarGateway struct {
	backend *discordSidecarBackend
	token   string

	mu        sync.Mutex
	ws        *wsConn
	botID     string
	connected bool
	// 💡 本体Gateway resume用のセッション情報
	sessionID string
	resumeURL string
	seq       int64
	hasSeq    bool
	// 💡 参加待ち（guild_id→結果チャンネル）
	waiters map[string]chan voiceServerInfo
	// 💡 受信済みの参加情報（guild_idごと、片方ずつ届く）
	pending map[string]*voiceServerInfo
	// 💡 参加中チャンネル（guild_id→channel_id、メンバー一覧用）
	voiceStates map[string]map[string]map[string]interface{}

	done      chan struct{}
	closeOnce sync.Once
}

// 📌 音声サーバー情報（2イベントの合流結果）
type voiceServerInfo struct {
	sessionID string
	token     string
	endpoint  string
	channelID string
	err       error
}

// 💡 Gatewayセッションを作る
func newSidecarGateway(backend *discordSidecarBackend,
	token string) *sidecarGateway {
	return &sidecarGateway{
		backend:     backend,
		token:       token,
		waiters:     map[string]chan voiceServerInfo{},
		pending:     map[string]*voiceServerInfo{},
		voiceStates: map[string]map[string]map[string]interface{}{},
		done:        make(chan struct{}),
	}
}

// 💡 接続状態
func (gateway *sidecarGateway) isConnected() bool {
	gateway.mu.Lock()
	defer gateway.mu.Unlock()
	return gateway.connected && gateway.ws != nil
}

// 💡 Bot自身のユーザーID（READYで確定）
func (gateway *sidecarGateway) selfID() string {
	gateway.mu.Lock()
	defer gateway.mu.Unlock()
	if gateway.botID != "" {
		return gateway.botID
	}
	return gateway.backend.client.botID
}

// 💡 接続ループ（切断時は指数バックオフで再接続する）
func (gateway *sidecarGateway) run() {
	backoff := time.Second
	for {
		select {
		case <-gateway.done:
			return
		default:
		}
		connected, fatal, err := gateway.once()
		select {
		case <-gateway.done:
			return
		default:
		}
		if fatal {
			fmt.Fprintf(os.Stderr,
				"音声サイドカーのGateway接続に失敗しました: %s\n",
				err)
			gateway.backend.readyFlag.Store(false)
			return
		}
		if connected {
			backoff = time.Second
		}
		if err != nil {
			fmt.Fprintf(os.Stderr,
				"音声サイドカーのGatewayから切断されました: %v。"+
					"%s後に再接続します。\n", err, backoff)
		}
		// 💡 同時再接続を避けるため最大250msずらす
		jitter := time.Duration(
			time.Now().UnixNano()%251) * time.Millisecond
		select {
		case <-gateway.done:
			return
		case <-time.After(backoff + jitter):
		}
		backoff *= 2
		if backoff > 60*time.Second {
			backoff = 60 * time.Second
		}
	}
}

// 💡 終了する
func (gateway *sidecarGateway) close() {
	gateway.closeOnce.Do(func() {
		close(gateway.done)
		gateway.mu.Lock()
		ws := gateway.ws
		gateway.ws = nil
		gateway.connected = false
		gateway.mu.Unlock()
		if ws != nil {
			ws.close(1000)
		}
	})
}

// 💡 Gatewayへ1回接続し、切断までイベントを受ける
func (gateway *sidecarGateway) once() (bool, bool, error) {
	gateway.mu.Lock()
	resumeURL := gateway.resumeURL
	resuming := gateway.sessionID != "" && gateway.hasSeq &&
		resumeURL != ""
	gateway.mu.Unlock()
	if resuming {
		if err := validateGatewayURL(resumeURL); err == nil {
			return gateway.onceURL(resumeURL)
		}
		gateway.clearSession()
	}
	rawURL, err := gateway.backend.client.gatewayURL()
	if err != nil {
		// 💡 RESTでGateway URLが取れない場合は再試行する
		return false, false, err
	}
	return gateway.onceURL(rawURL)
}

// 💡 指定URLのGatewayへ1回接続する（テストでも使う）
func (gateway *sidecarGateway) onceURL(
	rawURL string) (bool, bool, error) {
	ws, err := dialWebSocket(gatewayDialURL(rawURL))
	if err != nil {
		return false, false, err
	}
	defer ws.close(1000)
	gateway.mu.Lock()
	gateway.ws = ws
	gateway.mu.Unlock()
	defer func() {
		gateway.mu.Lock()
		if gateway.ws == ws {
			gateway.ws = nil
			gateway.connected = false
		}
		gateway.mu.Unlock()
		gateway.backend.readyFlag.Store(false)
	}()
	go func() {
		<-gateway.done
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
	gateway.mu.Lock()
	var seq atomic.Int64
	seq.Store(gateway.seq)
	var hasSeq atomic.Bool
	hasSeq.Store(gateway.hasSeq)
	sessionID := gateway.sessionID
	gateway.mu.Unlock()
	var lastAck atomic.Int64
	lastAck.Store(time.Now().UnixNano())
	var awaitingAck atomic.Bool
	stopHeartbeat := make(chan struct{})
	defer close(stopHeartbeat)
	sendHeartbeat := func() {
		var value interface{}
		if hasSeq.Load() {
			value = seq.Load()
		}
		payload, _ := marshalJSONValue(
			map[string]interface{}{"op": 1, "d": value})
		if ws.writeText(payload) == nil {
			awaitingAck.Store(true)
		}
	}
	go func() {
		timer := time.NewTimer(interval / 2)
		defer timer.Stop()
		for {
			select {
			case <-stopHeartbeat:
				return
			case <-gateway.done:
				return
			case <-timer.C:
				if awaitingAck.Load() ||
					time.Since(time.Unix(0, lastAck.Load())) >
						interval*2+10*time.Second {
					ws.close(1000)
					return
				}
				sendHeartbeat()
				timer.Reset(interval)
			}
		}
	}()
	var auth map[string]interface{}
	if sessionID != "" && hasSeq.Load() {
		auth = map[string]interface{}{
			"op": 6,
			"d": map[string]interface{}{
				"token":      gateway.token,
				"session_id": sessionID,
				"seq":        seq.Load(),
			},
		}
	} else {
		// 💡 新規Identifyでは古い参加者・参加待ちを捨てる
		gateway.clearSession()
		seq.Store(0)
		hasSeq.Store(false)
		auth = map[string]interface{}{
			"op": 2,
			"d": map[string]interface{}{
				"token": gateway.token,
				// 💡 guilds(1)＋guild_voice_states(128)
				"intents": 1<<0 | 1<<7,
				"properties": map[string]interface{}{
					"os": runtime.GOOS, "browser": "sabalang-go",
					"device": "sabalang-go",
				},
			},
		}
	}
	encoded, _ := marshalJSONValue(auth)
	if err := ws.writeText(encoded); err != nil {
		return false, false, err
	}
	connected := false
	for {
		ws.setReadDeadline(
			time.Now().Add(interval*2 + 20*time.Second))
		raw, err := ws.readMessage()
		if err != nil {
			select {
			case <-gateway.done:
				return connected, false, nil
			default:
			}
			if closeErr, ok := err.(*wsCloseError); ok {
				if closeErr.code == 4007 ||
					closeErr.code == 4009 {
					gateway.clearSession()
				}
				if msg, fatal := gatewayCloseMessage(
					closeErr.code); fatal {
					return connected, true, fmt.Errorf("%s", msg)
				}
			}
			return connected, false, err
		}
		var packet map[string]interface{}
		if json.Unmarshal(raw, &packet) != nil {
			continue
		}
		if packet["s"] != nil {
			value := int64(asFloat(packet["s"]))
			if !hasSeq.Load() || value > seq.Load() {
				seq.Store(value)
			}
			hasSeq.Store(true)
			gateway.mu.Lock()
			gateway.seq = seq.Load()
			gateway.hasSeq = true
			gateway.mu.Unlock()
		}
		switch int(asFloat(packet["op"])) {
		case 11:
			lastAck.Store(time.Now().UnixNano())
			awaitingAck.Store(false)
		case 1:
			sendHeartbeat()
		case 7:
			return connected, false, fmt.Errorf(
				"Discordから再接続の指示がありました")
		case 9:
			if packet["d"] != true {
				gateway.clearSession()
			}
			return connected, false, fmt.Errorf(
				"Gatewayのセッションが無効になりました")
		case 0:
			event := str(packet, "t")
			data := obj(packet["d"])
			switch event {
			case "READY":
				connected = true
				gateway.mu.Lock()
				gateway.connected = true
				gateway.sessionID = str(data, "session_id")
				resumeURL := str(data, "resume_gateway_url")
				if validateGatewayURL(resumeURL) == nil {
					gateway.resumeURL = resumeURL
				} else {
					gateway.resumeURL = ""
				}
				if user := obj(data["user"]); user != nil {
					gateway.botID = str(user, "id")
				}
				gateway.mu.Unlock()
				gateway.backend.readyFlag.Store(true)
			case "RESUMED":
				connected = true
				gateway.mu.Lock()
				gateway.connected = true
				gateway.mu.Unlock()
				gateway.backend.readyFlag.Store(true)
			case "VOICE_STATE_UPDATE":
				gateway.onVoiceState(data)
			case "VOICE_SERVER_UPDATE":
				gateway.onVoiceServer(data)
			case "GUILD_CREATE":
				gateway.onGuildCreate(data)
			}
		}
	}
}

// 💡 resumeできないセッションと古い参加状態を捨てる
func (gateway *sidecarGateway) clearSession() {
	gateway.mu.Lock()
	gateway.sessionID = ""
	gateway.resumeURL = ""
	gateway.seq = 0
	gateway.hasSeq = false
	gateway.pending = map[string]*voiceServerInfo{}
	gateway.voiceStates =
		map[string]map[string]map[string]interface{}{}
	waiters := gateway.waiters
	gateway.waiters = map[string]chan voiceServerInfo{}
	gateway.mu.Unlock()
	for _, waiter := range waiters {
		select {
		case waiter <- voiceServerInfo{
			err: sidecarGatewayUnavailableError()}:
		default:
		}
	}
}

// 💡 GUILD_CREATEの初期voice_statesを取り込む
func (gateway *sidecarGateway) onGuildCreate(
	data map[string]interface{}) {
	guildID := str(data, "id")
	if guildID == "" {
		return
	}
	gateway.mu.Lock()
	defer gateway.mu.Unlock()
	states := map[string]map[string]interface{}{}
	for _, item := range listOf(data["voice_states"]) {
		state := obj(item)
		if state != nil && str(state, "user_id") != "" {
			states[str(state, "user_id")] = state
		}
	}
	gateway.voiceStates[guildID] = states
}

// 💡 VOICE_STATE_UPDATE（自分のは参加情報、他人は一覧用）
func (gateway *sidecarGateway) onVoiceState(
	data map[string]interface{}) {
	guildID := str(data, "guild_id")
	userID := str(data, "user_id")
	if guildID == "" || userID == "" {
		return
	}
	gateway.mu.Lock()
	states := gateway.voiceStates[guildID]
	if states == nil {
		states = map[string]map[string]interface{}{}
		gateway.voiceStates[guildID] = states
	}
	if data["channel_id"] == nil {
		delete(states, userID)
	} else {
		states[userID] = data
	}
	self := gateway.botID
	if self == "" {
		self = gateway.backend.client.botID
	}
	gateway.mu.Unlock()
	if userID != self {
		return
	}
	channelID := str(data, "channel_id")
	if channelID == "" {
		// 💡 退出（channel_id=null）。待ちがあれば失敗にする
		gateway.deliver(guildID, voiceServerInfo{
			err: fmt.Errorf("ボイスチャンネルへ参加できませんでした。" +
				"Botの接続権限と、チャンネルの定員を" +
				"確認してください。")})
		return
	}
	gateway.mu.Lock()
	pending := gateway.pending[guildID]
	if pending == nil {
		pending = &voiceServerInfo{}
		gateway.pending[guildID] = pending
	}
	pending.sessionID = str(data, "session_id")
	pending.channelID = channelID
	complete := *pending
	gateway.mu.Unlock()
	if complete.token != "" && complete.endpoint != "" {
		gateway.deliver(guildID, complete)
	}
}

// 💡 VOICE_SERVER_UPDATE（tokenとendpoint）
func (gateway *sidecarGateway) onVoiceServer(
	data map[string]interface{}) {
	guildID := str(data, "guild_id")
	if guildID == "" {
		return
	}
	gateway.mu.Lock()
	pending := gateway.pending[guildID]
	if pending == nil {
		pending = &voiceServerInfo{}
		gateway.pending[guildID] = pending
	}
	pending.token = str(data, "token")
	pending.endpoint = str(data, "endpoint")
	complete := *pending
	gateway.mu.Unlock()
	if complete.sessionID != "" {
		gateway.deliver(guildID, complete)
	}
}

// 💡 参加待ちへ結果を渡す（待ちが無ければ捨てる）
func (gateway *sidecarGateway) deliver(guildID string,
	info voiceServerInfo) {
	gateway.mu.Lock()
	waiter := gateway.waiters[guildID]
	delete(gateway.waiters, guildID)
	delete(gateway.pending, guildID)
	gateway.mu.Unlock()
	if waiter != nil {
		select {
		case waiter <- info:
		default:
		}
	}
}

// 💡 op4 Voice State Updateを送る（channelID空で退出）
func (gateway *sidecarGateway) sendVoiceState(guildID,
	channelID string, selfDeaf bool) error {
	gateway.mu.Lock()
	ws := gateway.ws
	connected := gateway.connected
	gateway.mu.Unlock()
	if ws == nil || !connected {
		return sidecarGatewayUnavailableError()
	}
	var channel interface{}
	if channelID != "" {
		channel = channelID
	}
	payload, err := marshalJSONValue(map[string]interface{}{
		"op": 4,
		"d": map[string]interface{}{
			"guild_id": guildID, "channel_id": channel,
			"self_mute": false, "self_deaf": selfDeaf,
		},
	})
	if err != nil {
		return err
	}
	return ws.writeText(payload)
}

// 💡 VC参加を要求し、2イベントがそろうまで待つ
func (gateway *sidecarGateway) requestVoice(guildID,
	channelID string, selfDeaf bool) (voiceServerInfo, error) {
	waiter := make(chan voiceServerInfo, 1)
	gateway.mu.Lock()
	gateway.waiters[guildID] = waiter
	delete(gateway.pending, guildID)
	gateway.mu.Unlock()
	defer func() {
		gateway.mu.Lock()
		if gateway.waiters[guildID] == waiter {
			delete(gateway.waiters, guildID)
		}
		gateway.mu.Unlock()
	}()
	if err := gateway.sendVoiceState(
		guildID, channelID, selfDeaf); err != nil {
		return voiceServerInfo{}, err
	}
	select {
	case info := <-waiter:
		if info.err != nil {
			return voiceServerInfo{}, info.err
		}
		if info.sessionID == "" || info.token == "" ||
			info.endpoint == "" {
			return voiceServerInfo{}, fmt.Errorf(
				"ボイスチャンネルへ参加できませんでした。" +
					"Botの接続権限と、チャンネルの定員を" +
					"確認してください。")
		}
		return info, nil
	case <-time.After(voiceJoinTimeout):
		return voiceServerInfo{}, fmt.Errorf(
			"ボイスチャンネルへの参加が時間内に" +
				"終わりませんでした。Botの接続権限と、" +
				"チャンネルの定員を確認してください。")
	case <-gateway.done:
		return voiceServerInfo{}, sidecarGatewayUnavailableError()
	}
}

// 💡 チャンネル参加者一覧（状態表示用、Bot自身を含む）
func (gateway *sidecarGateway) channelMembers(guildID,
	channelID string) []interface{} {
	gateway.mu.Lock()
	defer gateway.mu.Unlock()
	members := []interface{}{}
	for userID, state := range gateway.voiceStates[guildID] {
		if str(state, "channel_id") != channelID {
			continue
		}
		name := ""
		bot := false
		if member := obj(state["member"]); member != nil {
			if user := obj(member["user"]); user != nil {
				name = str(user, "global_name")
				if name == "" {
					name = str(user, "username")
				}
				bot = user["bot"] == true
			}
			if nick := str(member, "nick"); nick != "" {
				name = nick
			}
		}
		if userID == gateway.botID {
			bot = true
		}
		members = append(members, newOrdered(
			"id", userID, "name", name, "bot", bot))
	}
	return members
}

// 📌 音声Gateway接続1件（ギルドごと）
type voiceConnection struct {
	guildID   string
	channelID string
	ssrc      uint32
	mode      string
	secretKey []byte

	wsMu sync.Mutex
	ws   *wsConn
	udp  *net.UDPConn
	// 💡 音声Gateway resume用の情報
	endpoint      string
	sessionID     string
	voiceToken    string
	allowLoopback bool

	mu       sync.Mutex
	seq      uint16
	ts       uint32
	nonce    uint32
	speaking bool
	closed   bool
	// 💡 SSRC→user_id（Speakingイベントで対応付ける）
	users map[uint32]string

	// 💡 DAVE必須で参加できなかった場合の理由
	daveRequired bool
	// 💡 音声Gatewayの受信連番（heartbeatのseq_ack用）
	lastSeq atomic.Int64
	// 💡 切断通知（1回だけ閉じる）
	done      chan struct{}
	closeOnce sync.Once
	// 💡 受信フレームの受け口（録音中だけ設定）
	onFrame func(userID string, opus []byte)
	// 💡 予期しない切断時の通知
	onDisconnect func()
}

// 💡 現在の音声Gateway接続を取る（resumeで差し替わる）
func (conn *voiceConnection) currentWS() *wsConn {
	conn.wsMu.Lock()
	defer conn.wsMu.Unlock()
	return conn.ws
}

// 💡 音声Gatewayの接続先URLを作る（endpointはホスト名のみ）
// 🔐 Discordのホスト以外は受け付けない（テスト用の
// 🔐 ループバック許可は backend.voiceEndpointAllowLoopback）
func voiceGatewayURL(endpoint string,
	allowLoopback bool) (string, error) {
	host := strings.TrimSpace(endpoint)
	host = strings.TrimPrefix(host, "wss://")
	host = strings.TrimPrefix(host, "ws://")
	host = strings.TrimSuffix(host, "/")
	if host == "" || strings.ContainsAny(host, "/?#@") {
		return "", fmt.Errorf(
			"音声サーバーの接続先が正しくありません。")
	}
	hostname := host
	if name, _, err := net.SplitHostPort(host); err == nil {
		hostname = name
	}
	lower := strings.ToLower(hostname)
	isDiscord := lower == "discord.gg" ||
		strings.HasSuffix(lower, ".discord.gg") ||
		lower == "discord.com" ||
		strings.HasSuffix(lower, ".discord.com") ||
		lower == "discord.media" ||
		strings.HasSuffix(lower, ".discord.media")
	if isDiscord {
		return "wss://" + host + "/?v=" +
			strconv.Itoa(voiceGatewayVersion), nil
	}
	if allowLoopback && sidecarLoopbackHosts[lower] {
		return "ws://" + host + "/?v=" +
			strconv.Itoa(voiceGatewayVersion), nil
	}
	return "", fmt.Errorf(
		"音声サーバーの接続先がDiscordではないため止めました: %s",
		hostname)
}

// 💡 転送暗号化モードを選ぶ（AES256-GCM優先、XChaCha必須）
func chooseVoiceMode(modes []interface{}) (string, error) {
	available := map[string]bool{}
	for _, mode := range modes {
		available[toText(mode)] = true
	}
	if available[voiceModeAES256GCM] {
		return voiceModeAES256GCM, nil
	}
	if available[voiceModeXChaCha] {
		return voiceModeXChaCha, nil
	}
	return "", fmt.Errorf(
		"音声サーバーの暗号化方式に対応していません。" +
			"Rust単体版の saba-rust voice-sidecar、または" +
			"Python版の saba voice-sidecar を起動してください。")
}

// 📌 音声Gatewayへ接続し、UDPまで確立する
// 💡 Identifyは max_dave_protocol_version を付けない
// 💡 （DAVE未対応の申告）。DAVE必須の通話では音声Gatewayに
// 💡 拒否されるため、その場合は案内付き明示エラーにする
func dialVoiceConnection(backend *discordSidecarBackend,
	guildID, channelID string,
	info voiceServerInfo) (*voiceConnection, error) {
	urlText, err := voiceGatewayURL(
		info.endpoint, backend.voiceEndpointAllowLoopback)
	if err != nil {
		return nil, err
	}
	ws, err := dialWebSocket(urlText)
	if err != nil {
		return nil, fmt.Errorf(
			"音声サーバーへ接続できませんでした。" +
				"少し待ってから再試行してください。")
	}
	conn := &voiceConnection{
		guildID: guildID, channelID: channelID, ws: ws,
		users: map[uint32]string{}, done: make(chan struct{}),
		endpoint: info.endpoint, sessionID: info.sessionID,
		voiceToken:    info.token,
		allowLoopback: backend.voiceEndpointAllowLoopback,
	}
	conn.lastSeq.Store(-1)
	// 💡 乱数でRTPの初期値を散らす（仕様上の推奨）
	var seed [6]byte
	if _, err := rand.Read(seed[:]); err == nil {
		conn.seq = binary.BigEndian.Uint16(seed[0:2])
		conn.ts = binary.BigEndian.Uint32(seed[2:6])
	}
	if err := conn.handshake(backend, info); err != nil {
		ws.close(1000)
		if conn.udp != nil {
			conn.udp.Close()
		}
		return nil, err
	}
	go conn.readLoop()
	go conn.udpReadLoop()
	return conn, nil
}

// 💡 Identify→Ready→IP discovery→Select Protocol→
// 💡 Session Description までを進める
func (conn *voiceConnection) handshake(
	backend *discordSidecarBackend,
	info voiceServerInfo) error {
	identify, _ := marshalJSONValue(map[string]interface{}{
		"op": 0,
		"d": map[string]interface{}{
			"server_id":  conn.guildID,
			"user_id":    backend.gateway.selfID(),
			"session_id": info.sessionID,
			"token":      info.token,
			// 💡 max_dave_protocol_version は付けない
			// 💡 （0・省略＝DAVE未対応の申告）
		},
	})
	if err := conn.currentWS().writeText(identify); err != nil {
		return voiceConnectFailedError()
	}
	deadline := time.Now().Add(voiceJoinTimeout)
	var udpIP string
	var udpPort int
	var modes []interface{}
	helloSeen := false
	for {
		conn.currentWS().setReadDeadline(deadline)
		op, data, binaryPayload, err := conn.readPacket()
		if err != nil {
			return conn.handshakeError(err)
		}
		if binaryPayload != nil {
			// 💡 DAVE系バイナリが来たらE2EE必須の通話
			if op >= 21 && op <= 31 {
				conn.daveRequired = true
				return sidecarDaveRequiredError()
			}
			continue
		}
		switch op {
		case 8: // 💡 Hello
			helloSeen = true
			interval := time.Duration(
				asFloat(data["heartbeat_interval"])) *
				time.Millisecond
			if interval <= 0 {
				interval = 5 * time.Second
			}
			go conn.heartbeatLoop(interval)
		case 2: // 💡 Ready
			conn.ssrc = uint32(asFloat(data["ssrc"]))
			udpIP = str(data, "ip")
			udpPort = int(asFloat(data["port"]))
			modes = listOf(data["modes"])
			if conn.ssrc == 0 || udpIP == "" || udpPort == 0 {
				return voiceConnectFailedError()
			}
			mode, err := chooseVoiceMode(modes)
			if err != nil {
				return err
			}
			conn.mode = mode
			address, port, err := conn.discoverUDP(udpIP, udpPort)
			if err != nil {
				return err
			}
			selectProtocol, _ := marshalJSONValue(
				map[string]interface{}{
					"op": 1,
					"d": map[string]interface{}{
						"protocol": "udp",
						"data": map[string]interface{}{
							"address": address,
							"port":    port,
							"mode":    mode,
						},
					},
				})
			if err := conn.currentWS().writeText(
				selectProtocol); err != nil {
				return voiceConnectFailedError()
			}
		case 4: // 💡 Session Description
			if version := int(asFloat(
				data["dave_protocol_version"])); version > 0 {
				conn.daveRequired = true
				return sidecarDaveRequiredError()
			}
			if mode := str(data, "mode"); mode != "" {
				conn.mode = mode
			}
			key := listOf(data["secret_key"])
			if len(key) != 32 {
				return voiceConnectFailedError()
			}
			conn.secretKey = make([]byte, 32)
			for i, value := range key {
				conn.secretKey[i] = byte(asFloat(value))
			}
			_ = helloSeen
			conn.currentWS().setReadDeadline(time.Time{})
			return nil
		case 21, 22, 24, 25: // 💡 DAVE系（JSONで来る分）
			conn.daveRequired = true
			return sidecarDaveRequiredError()
		}
		if time.Now().After(deadline) {
			return voiceConnectFailedError()
		}
	}
}

// 💡 ハンドシェイク失敗の理由付け（DAVE拒否を案内へ寄せる）
func (conn *voiceConnection) handshakeError(err error) error {
	if closeErr, ok := err.(*wsCloseError); ok {
		// 💡 4017はDAVE未対応の拒否として知られている。
		// 💡 4006（セッション無効）等も参加失敗として案内する
		if closeErr.code == 4017 {
			conn.daveRequired = true
			return sidecarDaveRequiredError()
		}
	}
	return voiceConnectFailedError()
}

// 💡 参加失敗の共通文面（Python版の案内へ寄せる）
func voiceConnectFailedError() error {
	return fmt.Errorf(
		"ボイスチャンネルへ参加できませんでした。" +
			"Botの接続権限と、チャンネルの定員を確認してください。")
}

// 💡 DAVE必須で参加できない場合の案内（503）
func sidecarDaveRequiredError() error {
	return fmt.Errorf(
		"Go単体版の音声サイドカーはDAVE" +
			"（Discordの音声E2EE、MLS）に対応していないため、" +
			"E2EE必須のこの通話へ参加できません。" +
			"音声を使う場合はRust単体版の saba-rust " +
			"voice-sidecar、またはPython版の saba " +
			"voice-sidecar（discord.py＋davey）を起動してください。" +
			"話者一覧・文字起こし・録音削除はこのまま使えます。")
}

// 💡 Gateway未接続の案内（503）
func sidecarGatewayUnavailableError() error {
	return fmt.Errorf(
		"単体バイナリ版の音声サイドカーがDiscordのGatewayへ" +
			"接続できていません。少し待ってから再試行してください。")
}

// 💡 音声Gatewayの1パケットを読む
// 💡 JSONは {op,d,seq}、バイナリは [seq(2)|op(1)|payload]
func (conn *voiceConnection) readPacket() (int,
	map[string]interface{}, []byte, error) {
	raw, err := conn.currentWS().readMessage()
	if err != nil {
		return 0, nil, nil, err
	}
	if len(raw) > 0 && raw[0] == '{' {
		var packet map[string]interface{}
		if json.Unmarshal(raw, &packet) != nil {
			return 0, nil, nil, fmt.Errorf("invalid packet")
		}
		if packet["seq"] != nil {
			conn.lastSeq.Store(int64(asFloat(packet["seq"])))
		}
		return int(asFloat(packet["op"])), obj(packet["d"]),
			nil, nil
	}
	if len(raw) >= 3 {
		// 💡 サーバー→クライアントのバイナリは連番付き
		conn.lastSeq.Store(int64(
			binary.BigEndian.Uint16(raw[0:2])))
		return int(raw[2]), nil, raw[3:], nil
	}
	return 0, nil, nil, fmt.Errorf("invalid packet")
}

// 💡 UDP接続とIP discovery（自分の外部IP/ポート取得）
func (conn *voiceConnection) discoverUDP(ip string,
	port int) (string, int, error) {
	remote := &net.UDPAddr{IP: net.ParseIP(ip), Port: port}
	if remote.IP == nil {
		resolved, err := net.ResolveUDPAddr("udp",
			net.JoinHostPort(ip, strconv.Itoa(port)))
		if err != nil {
			return "", 0, voiceConnectFailedError()
		}
		remote = resolved
	}
	udp, err := net.DialUDP("udp", nil, remote)
	if err != nil {
		return "", 0, voiceConnectFailedError()
	}
	conn.udp = udp
	// 💡 discovery要求: type(2)=1、length(2)=70、SSRC(4)、
	// 💡 address(64)、port(2) の74バイト
	request := make([]byte, 74)
	binary.BigEndian.PutUint16(request[0:2], 1)
	binary.BigEndian.PutUint16(request[2:4], 70)
	binary.BigEndian.PutUint32(request[4:8], conn.ssrc)
	_ = udp.SetDeadline(time.Now().Add(5 * time.Second))
	if _, err := udp.Write(request); err != nil {
		return "", 0, voiceConnectFailedError()
	}
	response := make([]byte, 74)
	count, err := udp.Read(response)
	_ = udp.SetDeadline(time.Time{})
	if err != nil || count < 74 ||
		binary.BigEndian.Uint16(response[0:2]) != 2 {
		// 💡 discoveryに失敗したらローカルアドレスで続ける
		// 💡 （NAT越しでは届かないことがある）
		local, ok := udp.LocalAddr().(*net.UDPAddr)
		if !ok {
			return "", 0, voiceConnectFailedError()
		}
		return local.IP.String(), local.Port, nil
	}
	address := strings.TrimRight(
		string(response[8:72]), "\x00")
	discoveredPort := int(
		binary.BigEndian.Uint16(response[72:74]))
	if address == "" || discoveredPort == 0 {
		return "", 0, voiceConnectFailedError()
	}
	return address, discoveredPort, nil
}

// 💡 音声Gatewayのheartbeat（v8はseq_ack付き）
func (conn *voiceConnection) heartbeatLoop(
	interval time.Duration) {
	ticker := time.NewTicker(interval)
	defer ticker.Stop()
	for {
		select {
		case <-conn.done:
			return
		case <-ticker.C:
			payload, _ := marshalJSONValue(
				map[string]interface{}{
					"op": 3,
					"d": map[string]interface{}{
						"t":       time.Now().UnixMilli(),
						"seq_ack": conn.lastSeq.Load(),
					},
				})
			// 💡 resume中の一時的な失敗では止めない
			_ = conn.currentWS().writeText(payload)
		}
	}
}

// 💡 接続後の受信ループ（Speaking対応付け・DAVE検出・resume）
func (conn *voiceConnection) readLoop() {
	resumeAttempts := 0
	for {
		op, data, binaryPayload, err := conn.readPacket()
		if err != nil {
			select {
			case <-conn.done:
				return
			default:
			}
			resumeAttempts++
			if resumeAttempts > 3 || !conn.tryResume() {
				conn.markClosed()
				return
			}
			continue
		}
		resumeAttempts = 0
		if binaryPayload != nil {
			if op >= 21 && op <= 31 {
				// 💡 参加後にE2EE化された場合は切断扱いにする
				conn.daveRequired = true
				conn.markClosed()
				return
			}
			continue
		}
		switch op {
		case 5: // 💡 Speaking（他参加者のSSRC対応付け）
			ssrc := uint32(asFloat(data["ssrc"]))
			userID := str(data, "user_id")
			if ssrc != 0 && userID != "" {
				conn.mu.Lock()
				conn.users[ssrc] = userID
				conn.mu.Unlock()
			}
		case 21, 22, 24, 25:
			conn.daveRequired = true
			conn.markClosed()
			return
		}
	}
}

// 💡 音声Gatewayへresume（op 7）で再接続を試みる
func (conn *voiceConnection) tryResume() bool {
	urlText, err := voiceGatewayURL(
		conn.endpoint, conn.allowLoopback)
	if err != nil {
		return false
	}
	select {
	case <-conn.done:
		return false
	case <-time.After(time.Second):
	}
	ws, err := dialWebSocket(urlText)
	if err != nil {
		return false
	}
	conn.wsMu.Lock()
	old := conn.ws
	conn.ws = ws
	conn.wsMu.Unlock()
	if old != nil {
		old.close(1000)
	}
	resume, _ := marshalJSONValue(map[string]interface{}{
		"op": 7,
		"d": map[string]interface{}{
			"server_id":  conn.guildID,
			"session_id": conn.sessionID,
			"token":      conn.voiceToken,
			"seq_ack":    conn.lastSeq.Load(),
		},
	})
	if ws.writeText(resume) != nil {
		return false
	}
	deadline := time.Now().Add(10 * time.Second)
	for time.Now().Before(deadline) {
		ws.setReadDeadline(deadline)
		op, data, binaryPayload, err := conn.readPacket()
		if err != nil {
			return false
		}
		if binaryPayload != nil {
			if op >= 21 && op <= 31 {
				conn.daveRequired = true
				return false
			}
			continue
		}
		switch op {
		case 9: // 💡 Resumed
			ws.setReadDeadline(time.Time{})
			return true
		case 8: // 💡 Hello
			continue
		case 5:
			ssrc := uint32(asFloat(data["ssrc"]))
			userID := str(data, "user_id")
			if ssrc != 0 && userID != "" {
				conn.mu.Lock()
				conn.users[ssrc] = userID
				conn.mu.Unlock()
			}
		case 21, 22, 24, 25:
			conn.daveRequired = true
			return false
		}
	}
	return false
}

// 💡 切断を記録し、通知する
func (conn *voiceConnection) markClosed() {
	conn.closeOnce.Do(func() {
		conn.mu.Lock()
		conn.closed = true
		notify := conn.onDisconnect
		conn.mu.Unlock()
		close(conn.done)
		if conn.udp != nil {
			conn.udp.Close()
		}
		if notify != nil {
			go notify()
		}
	})
}

// 💡 接続を閉じる（退出時）
func (conn *voiceConnection) close() {
	conn.mu.Lock()
	conn.onDisconnect = nil
	conn.mu.Unlock()
	conn.markClosed()
	conn.currentWS().close(1000)
}

// 💡 接続中かどうか
func (conn *voiceConnection) isConnected() bool {
	conn.mu.Lock()
	defer conn.mu.Unlock()
	return !conn.closed && conn.secretKey != nil
}

// 💡 Speaking通知（再生開始前に必須）
func (conn *voiceConnection) setSpeaking(speaking bool) error {
	value := 0
	if speaking {
		value = 1
	}
	payload, _ := marshalJSONValue(map[string]interface{}{
		"op": 5,
		"d": map[string]interface{}{
			"speaking": value, "delay": 0, "ssrc": conn.ssrc,
		},
	})
	if err := conn.currentWS().writeText(payload); err != nil {
		return err
	}
	conn.mu.Lock()
	conn.speaking = speaking
	conn.mu.Unlock()
	return nil
}

// 📌 RTPパケットの組み立てと転送暗号化
// 💡 ヘッダ12バイトは平文（AEADの追加認証データ）、
// 💡 本文は暗号化し、末尾に32bit nonceを付ける
func (conn *voiceConnection) encryptPacket(
	opus []byte) ([]byte, error) {
	conn.mu.Lock()
	seq := conn.seq
	ts := conn.ts
	nonce := conn.nonce
	conn.seq++
	conn.ts += voiceFrameSamples
	conn.nonce++
	mode := conn.mode
	key := conn.secretKey
	conn.mu.Unlock()
	header := make([]byte, 12)
	header[0] = 0x80
	header[1] = 0x78
	binary.BigEndian.PutUint16(header[2:4], seq)
	binary.BigEndian.PutUint32(header[4:8], ts)
	binary.BigEndian.PutUint32(header[8:12], conn.ssrc)
	ciphertext, err := voiceTransportEncrypt(
		mode, key, nonce, header, opus)
	if err != nil {
		return nil, err
	}
	packet := make([]byte, 0, 12+len(ciphertext)+4)
	packet = append(packet, header...)
	packet = append(packet, ciphertext...)
	var nonceBytes [4]byte
	binary.BigEndian.PutUint32(nonceBytes[:], nonce)
	packet = append(packet, nonceBytes[:]...)
	return packet, nil
}

// 💡 Opusフレームを1件送る
func (conn *voiceConnection) sendOpus(opus []byte) error {
	packet, err := conn.encryptPacket(opus)
	if err != nil {
		return err
	}
	_, err = conn.udp.Write(packet)
	return err
}

// 💡 UDP受信ループ（録音中だけフレームを渡す）
func (conn *voiceConnection) udpReadLoop() {
	buffer := make([]byte, 4096)
	for {
		count, err := conn.udp.Read(buffer)
		if err != nil {
			return
		}
		packet := append([]byte{}, buffer[:count]...)
		conn.mu.Lock()
		handler := conn.onFrame
		conn.mu.Unlock()
		if handler == nil {
			continue
		}
		userID, opus, err := conn.decryptPacket(packet)
		if err != nil || len(opus) == 0 {
			continue
		}
		// 💡 DAVEフレーム（末尾0xFAFA）は復号できないため
		// 💡 録音へ混ぜない
		if isDaveFrame(opus) {
			continue
		}
		handler(userID, opus)
	}
}

// 💡 DAVEフレームかどうか（末尾マジック0xFAFA）
func isDaveFrame(opus []byte) bool {
	return len(opus) >= 2 &&
		opus[len(opus)-2] == 0xFA && opus[len(opus)-1] == 0xFA
}

// 📌 RTPパケットの復号（転送暗号化を外す）
func (conn *voiceConnection) decryptPacket(
	packet []byte) (string, []byte, error) {
	headerSize, err := rtpHeaderSize(packet)
	if err != nil {
		return "", nil, err
	}
	if len(packet) < headerSize+4 {
		return "", nil, fmt.Errorf("short packet")
	}
	ssrc := binary.BigEndian.Uint32(packet[8:12])
	nonce := binary.BigEndian.Uint32(
		packet[len(packet)-4:])
	ciphertext := packet[headerSize : len(packet)-4]
	conn.mu.Lock()
	mode := conn.mode
	key := conn.secretKey
	userID := conn.users[ssrc]
	conn.mu.Unlock()
	opus, err := voiceTransportDecrypt(
		mode, key, nonce, packet[:headerSize], ciphertext)
	if err != nil {
		return "", nil, err
	}
	if userID == "" {
		userID = strconv.FormatUint(uint64(ssrc), 10)
	}
	return userID, opus, nil
}

// 💡 RTPヘッダ長（CSRCと拡張ヘッダを数える、rtpsize方式）
func rtpHeaderSize(packet []byte) (int, error) {
	if len(packet) < 12 {
		return 0, fmt.Errorf("short packet")
	}
	if packet[0]>>6 != 2 {
		return 0, fmt.Errorf("not rtp")
	}
	size := 12 + 4*int(packet[0]&0x0f)
	if packet[0]&0x10 != 0 {
		// 💡 拡張ヘッダ: profile(2)+length(2)+length*4
		if len(packet) < size+4 {
			return 0, fmt.Errorf("short packet")
		}
		words := int(binary.BigEndian.Uint16(
			packet[size+2 : size+4]))
		size += 4 + 4*words
	}
	if size > len(packet) {
		return 0, fmt.Errorf("short packet")
	}
	return size, nil
}

// 📌 転送暗号化（モード別）
// 💡 nonceは32bitカウンタ。AES256-GCMは12バイトnonceの
// 💡 先頭4バイトへ、XChaCha20-Poly1305は24バイトnonceの
// 💡 先頭4バイトへ置く（discord.py / @discordjs/voice互換）
func voiceTransportEncrypt(mode string, key []byte,
	nonce uint32, header, opus []byte) ([]byte, error) {
	switch mode {
	case voiceModeAES256GCM:
		block, err := aes.NewCipher(key)
		if err != nil {
			return nil, err
		}
		gcm, err := cipher.NewGCM(block)
		if err != nil {
			return nil, err
		}
		fullNonce := make([]byte, 12)
		binary.BigEndian.PutUint32(fullNonce[0:4], nonce)
		return gcm.Seal(nil, fullNonce, opus, header), nil
	case voiceModeXChaCha:
		fullNonce := make([]byte, 24)
		binary.BigEndian.PutUint32(fullNonce[0:4], nonce)
		return xchacha20Poly1305Seal(key, fullNonce, opus, header)
	default:
		return nil, fmt.Errorf("unknown voice mode: %s", mode)
	}
}

func voiceTransportDecrypt(mode string, key []byte,
	nonce uint32, header, ciphertext []byte) ([]byte, error) {
	switch mode {
	case voiceModeAES256GCM:
		block, err := aes.NewCipher(key)
		if err != nil {
			return nil, err
		}
		gcm, err := cipher.NewGCM(block)
		if err != nil {
			return nil, err
		}
		fullNonce := make([]byte, 12)
		binary.BigEndian.PutUint32(fullNonce[0:4], nonce)
		return gcm.Open(nil, fullNonce, ciphertext, header)
	case voiceModeXChaCha:
		fullNonce := make([]byte, 24)
		binary.BigEndian.PutUint32(fullNonce[0:4], nonce)
		return xchacha20Poly1305Open(
			key, fullNonce, ciphertext, header)
	default:
		return nil, fmt.Errorf("unknown voice mode: %s", mode)
	}
}

// 📌 XChaCha20-Poly1305（RFC 8439＋XChaChaドラフト）
// 💡 Go標準ライブラリに無いため自前実装する。公式
// 💡 テストベクタ（RFC 8439 A.5、XChaChaドラフトA.1等）で
// 💡 単体テストし、改変しないこと

// 💡 ChaCha20ブロック関数（64バイトのキーストリーム）
func chacha20Block(key []byte, counter uint32,
	nonce []byte) [64]byte {
	constants := "expand 32-byte k"
	var state [16]uint32
	for i := 0; i < 4; i++ {
		state[i] = binary.LittleEndian.Uint32(
			[]byte(constants[i*4 : i*4+4]))
	}
	for i := 0; i < 8; i++ {
		state[4+i] = binary.LittleEndian.Uint32(
			key[i*4 : i*4+4])
	}
	state[12] = counter
	for i := 0; i < 3; i++ {
		state[13+i] = binary.LittleEndian.Uint32(
			nonce[i*4 : i*4+4])
	}
	working := state
	quarter := func(a, b, c, d int) {
		working[a] += working[b]
		working[d] ^= working[a]
		working[d] = bits.RotateLeft32(working[d], 16)
		working[c] += working[d]
		working[b] ^= working[c]
		working[b] = bits.RotateLeft32(working[b], 12)
		working[a] += working[b]
		working[d] ^= working[a]
		working[d] = bits.RotateLeft32(working[d], 8)
		working[c] += working[d]
		working[b] ^= working[c]
		working[b] = bits.RotateLeft32(working[b], 7)
	}
	for round := 0; round < 10; round++ {
		quarter(0, 4, 8, 12)
		quarter(1, 5, 9, 13)
		quarter(2, 6, 10, 14)
		quarter(3, 7, 11, 15)
		quarter(0, 5, 10, 15)
		quarter(1, 6, 11, 12)
		quarter(2, 7, 8, 13)
		quarter(3, 4, 9, 14)
	}
	var out [64]byte
	for i := 0; i < 16; i++ {
		binary.LittleEndian.PutUint32(out[i*4:i*4+4],
			working[i]+state[i])
	}
	return out
}

// 💡 ChaCha20暗号化・復号（同じ処理）
func chacha20XOR(key []byte, counter uint32, nonce,
	input []byte) []byte {
	out := make([]byte, len(input))
	for offset := 0; offset < len(input); offset += 64 {
		block := chacha20Block(key, counter, nonce)
		counter++
		end := offset + 64
		if end > len(input) {
			end = len(input)
		}
		for i := offset; i < end; i++ {
			out[i] = input[i] ^ block[i-offset]
		}
	}
	return out
}

// 💡 HChaCha20（XChaChaのサブキー導出）
func hchacha20(key, nonce16 []byte) []byte {
	constants := "expand 32-byte k"
	var state [16]uint32
	for i := 0; i < 4; i++ {
		state[i] = binary.LittleEndian.Uint32(
			[]byte(constants[i*4 : i*4+4]))
	}
	for i := 0; i < 8; i++ {
		state[4+i] = binary.LittleEndian.Uint32(
			key[i*4 : i*4+4])
	}
	for i := 0; i < 4; i++ {
		state[12+i] = binary.LittleEndian.Uint32(
			nonce16[i*4 : i*4+4])
	}
	quarter := func(a, b, c, d int) {
		state[a] += state[b]
		state[d] ^= state[a]
		state[d] = bits.RotateLeft32(state[d], 16)
		state[c] += state[d]
		state[b] ^= state[c]
		state[b] = bits.RotateLeft32(state[b], 12)
		state[a] += state[b]
		state[d] ^= state[a]
		state[d] = bits.RotateLeft32(state[d], 8)
		state[c] += state[d]
		state[b] ^= state[c]
		state[b] = bits.RotateLeft32(state[b], 7)
	}
	for round := 0; round < 10; round++ {
		quarter(0, 4, 8, 12)
		quarter(1, 5, 9, 13)
		quarter(2, 6, 10, 14)
		quarter(3, 7, 11, 15)
		quarter(0, 5, 10, 15)
		quarter(1, 6, 11, 12)
		quarter(2, 7, 8, 13)
		quarter(3, 4, 9, 14)
	}
	out := make([]byte, 32)
	for i, index := range []int{0, 1, 2, 3, 12, 13, 14, 15} {
		binary.LittleEndian.PutUint32(
			out[i*4:i*4+4], state[index])
	}
	return out
}

// 💡 Poly1305 MAC（RFC 8439、26bitリムの素朴実装）
// 💡 入力は音声パケット程度の大きさに限る
func poly1305MAC(message, key []byte) []byte {
	// 💡 r はクランプする
	rBytes := append([]byte{}, key[:16]...)
	rBytes[3] &= 15
	rBytes[7] &= 15
	rBytes[11] &= 15
	rBytes[15] &= 15
	rBytes[4] &= 252
	rBytes[8] &= 252
	rBytes[12] &= 252
	// 💡 26bitリムへ分解する
	load26 := func(data []byte, offset int) uint64 {
		var value uint64
		for i := 0; i < 8 && offset+i < len(data); i++ {
			value |= uint64(data[offset+i]) << (8 * i)
		}
		return value
	}
	var r [5]uint64
	r[0] = load26(rBytes, 0) & ((1 << 26) - 1)
	r[1] = (load26(rBytes, 3) >> 2) & ((1 << 26) - 1)
	r[2] = (load26(rBytes, 6) >> 4) & ((1 << 26) - 1)
	r[3] = (load26(rBytes, 9) >> 6) & ((1 << 26) - 1)
	r[4] = (load26(rBytes, 12) >> 8) & ((1 << 26) - 1)
	var s [5]uint64
	for i := 1; i < 5; i++ {
		s[i] = r[i] * 5
	}
	var h [5]uint64
	for offset := 0; offset < len(message); offset += 16 {
		end := offset + 16
		if end > len(message) {
			end = len(message)
		}
		block := make([]byte, 17)
		copy(block, message[offset:end])
		block[end-offset] = 1
		h[0] += load26(block, 0) & ((1 << 26) - 1)
		h[1] += (load26(block, 3) >> 2) & ((1 << 26) - 1)
		h[2] += (load26(block, 6) >> 4) & ((1 << 26) - 1)
		h[3] += (load26(block, 9) >> 6) & ((1 << 26) - 1)
		h[4] += (load26(block, 12) >> 8) & ((1 << 26) - 1)
		// 💡 h = h * r mod (2^130 - 5)
		var d [5]uint64
		d[0] = h[0]*r[0] + h[1]*s[4] + h[2]*s[3] +
			h[3]*s[2] + h[4]*s[1]
		d[1] = h[0]*r[1] + h[1]*r[0] + h[2]*s[4] +
			h[3]*s[3] + h[4]*s[2]
		d[2] = h[0]*r[2] + h[1]*r[1] + h[2]*r[0] +
			h[3]*s[4] + h[4]*s[3]
		d[3] = h[0]*r[3] + h[1]*r[2] + h[2]*r[1] +
			h[3]*r[0] + h[4]*s[4]
		d[4] = h[0]*r[4] + h[1]*r[3] + h[2]*r[2] +
			h[3]*r[1] + h[4]*r[0]
		// 💡 桁上がりを伝播する
		carry := d[0] >> 26
		h[0] = d[0] & ((1 << 26) - 1)
		d[1] += carry
		carry = d[1] >> 26
		h[1] = d[1] & ((1 << 26) - 1)
		d[2] += carry
		carry = d[2] >> 26
		h[2] = d[2] & ((1 << 26) - 1)
		d[3] += carry
		carry = d[3] >> 26
		h[3] = d[3] & ((1 << 26) - 1)
		d[4] += carry
		carry = d[4] >> 26
		h[4] = d[4] & ((1 << 26) - 1)
		h[0] += carry * 5
		carry = h[0] >> 26
		h[0] &= (1 << 26) - 1
		h[1] += carry
	}
	// 💡 完全な桁上がり伝播
	for i := 0; i < 4; i++ {
		carry := h[i] >> 26
		h[i] &= (1 << 26) - 1
		h[i+1] += carry
	}
	carry := h[4] >> 26
	h[4] &= (1 << 26) - 1
	h[0] += carry * 5
	carry = h[0] >> 26
	h[0] &= (1 << 26) - 1
	h[1] += carry
	// 💡 h + -p を計算し、h >= p ならそちらを選ぶ
	var g [5]uint64
	g[0] = h[0] + 5
	carry = g[0] >> 26
	g[0] &= (1 << 26) - 1
	g[1] = h[1] + carry
	carry = g[1] >> 26
	g[1] &= (1 << 26) - 1
	g[2] = h[2] + carry
	carry = g[2] >> 26
	g[2] &= (1 << 26) - 1
	g[3] = h[3] + carry
	carry = g[3] >> 26
	g[3] &= (1 << 26) - 1
	g[4] = h[4] + carry - (1 << 26)
	// 💡 g[4]の符号で選択する（借りがあればhのまま）
	negative := int64(g[4]) >> 63
	mask := uint64(negative) // 💡 h<p なら全ビット1
	notMask := ^mask
	for i := 0; i < 5; i++ {
		h[i] = (h[i] & mask) | (g[i] & notMask)
	}
	// 💡 26bitリムを16バイトへ詰め、sを足す
	// 💡 リムが26bitを超える場合があるためORでなく加算で詰める
	var f [4]uint64
	f[0] = h[0] + (h[1] << 26)
	f[1] = (h[1] >> 6) + (h[2] << 20)
	f[2] = (h[2] >> 12) + (h[3] << 14)
	f[3] = (h[3] >> 18) + (h[4] << 8)
	out := make([]byte, 16)
	carryAdd := uint64(0)
	for i := 0; i < 4; i++ {
		// 💡 f[i]の32bit超え分は次のワードへ既に入っている
		// 💡 ため、ここでは32bitへ落としてからsを足す
		value := (f[i] & 0xffffffff) +
			uint64(binary.LittleEndian.Uint32(
				key[16+i*4:20+i*4])) + carryAdd
		binary.LittleEndian.PutUint32(out[i*4:i*4+4],
			uint32(value))
		carryAdd = value >> 32
	}
	return out
}

// 💡 AEADのMAC入力（RFC 8439 2.8）
func aeadMACData(additional, ciphertext []byte) []byte {
	var buffer bytes.Buffer
	buffer.Write(additional)
	for i := 0; i < (16-len(additional)%16)%16; i++ {
		buffer.WriteByte(0)
	}
	buffer.Write(ciphertext)
	for i := 0; i < (16-len(ciphertext)%16)%16; i++ {
		buffer.WriteByte(0)
	}
	var lengths [16]byte
	binary.LittleEndian.PutUint64(lengths[0:8],
		uint64(len(additional)))
	binary.LittleEndian.PutUint64(lengths[8:16],
		uint64(len(ciphertext)))
	buffer.Write(lengths[:])
	return buffer.Bytes()
}

// 💡 XChaCha20-Poly1305暗号化（タグ16バイトを末尾へ）
func xchacha20Poly1305Seal(key, nonce24, plaintext,
	additional []byte) ([]byte, error) {
	if len(key) != 32 || len(nonce24) != 24 {
		return nil, fmt.Errorf("invalid key or nonce")
	}
	subkey := hchacha20(key, nonce24[:16])
	nonce := append([]byte{0, 0, 0, 0}, nonce24[16:]...)
	oneTimeKey := chacha20Block(subkey, 0, nonce)
	ciphertext := chacha20XOR(subkey, 1, nonce, plaintext)
	tag := poly1305MAC(
		aeadMACData(additional, ciphertext), oneTimeKey[:32])
	return append(ciphertext, tag...), nil
}

// 💡 XChaCha20-Poly1305復号（タグ照合は定数時間）
func xchacha20Poly1305Open(key, nonce24, sealed,
	additional []byte) ([]byte, error) {
	if len(key) != 32 || len(nonce24) != 24 ||
		len(sealed) < 16 {
		return nil, errors.New("invalid ciphertext")
	}
	ciphertext := sealed[:len(sealed)-16]
	tag := sealed[len(sealed)-16:]
	subkey := hchacha20(key, nonce24[:16])
	nonce := append([]byte{0, 0, 0, 0}, nonce24[16:]...)
	oneTimeKey := chacha20Block(subkey, 0, nonce)
	expected := poly1305MAC(
		aeadMACData(additional, ciphertext), oneTimeKey[:32])
	diff := byte(0)
	for i := 0; i < 16; i++ {
		diff |= expected[i] ^ tag[i]
	}
	if diff != 0 {
		return nil, errors.New("authentication failed")
	}
	return chacha20XOR(subkey, 1, nonce, ciphertext), nil
}

// 💡 文脈付きで待つ（再生ペーシング用）
func sleepContext(ctx context.Context,
	duration time.Duration) bool {
	if duration <= 0 {
		select {
		case <-ctx.Done():
			return false
		default:
			return true
		}
	}
	timer := time.NewTimer(duration)
	defer timer.Stop()
	select {
	case <-ctx.Done():
		return false
	case <-timer.C:
		return true
	}
}
