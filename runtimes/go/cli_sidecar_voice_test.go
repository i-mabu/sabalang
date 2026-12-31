// 📌 Discord音声接続のテスト（モックGateway/UDP）
// 💡 実Discord・実トークンは使わない。偽Gateway、偽音声
// 💡 Gateway、偽UDPサーバーで参加・再生・録音・DAVE拒否を
// 💡 確認する
package main

import (
	"bufio"
	"bytes"
	"crypto/sha1"
	"encoding/base64"
	"encoding/binary"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"
)

// 📌 モックWebSocketサーバー1接続
type mockWSConn struct {
	conn   net.Conn
	reader *bufio.Reader
	mu     sync.Mutex
}

func (mock *mockWSConn) sendJSON(value interface{}) {
	raw, _ := json.Marshal(value)
	mock.mu.Lock()
	defer mock.mu.Unlock()
	writeServerFrame(mock.conn, 0x1, raw, true)
}

func (mock *mockWSConn) sendBinary(payload []byte) {
	mock.mu.Lock()
	defer mock.mu.Unlock()
	writeServerFrame(mock.conn, 0x2, payload, true)
}

func (mock *mockWSConn) sendClose(code int) {
	payload := make([]byte, 2)
	binary.BigEndian.PutUint16(payload, uint16(code))
	mock.mu.Lock()
	defer mock.mu.Unlock()
	writeServerFrame(mock.conn, 0x8, payload, true)
}

// 💡 クライアントフレームを1件読む（マスクを外す）
func (mock *mockWSConn) readFrame() (byte, []byte, error) {
	head := make([]byte, 2)
	if _, err := io.ReadFull(mock.reader, head); err != nil {
		return 0, nil, err
	}
	opcode := head[0] & 0x0f
	masked := head[1]&0x80 != 0
	length := uint64(head[1] & 0x7f)
	switch length {
	case 126:
		buf := make([]byte, 2)
		if _, err := io.ReadFull(mock.reader, buf); err != nil {
			return 0, nil, err
		}
		length = uint64(binary.BigEndian.Uint16(buf))
	case 127:
		buf := make([]byte, 8)
		if _, err := io.ReadFull(mock.reader, buf); err != nil {
			return 0, nil, err
		}
		length = binary.BigEndian.Uint64(buf)
	}
	var mask [4]byte
	if masked {
		if _, err := io.ReadFull(mock.reader, mask[:]); err != nil {
			return 0, nil, err
		}
	}
	payload := make([]byte, length)
	if _, err := io.ReadFull(mock.reader, payload); err != nil {
		return 0, nil, err
	}
	if masked {
		for i := range payload {
			payload[i] ^= mask[i%4]
		}
	}
	return opcode, payload, nil
}

// 💡 JSONパケットを1件読む（heartbeat等は読み飛ばせる）
func (mock *mockWSConn) readJSON() (map[string]interface{},
	error) {
	for {
		opcode, payload, err := mock.readFrame()
		if err != nil {
			return nil, err
		}
		if opcode == 0x8 {
			return nil, fmt.Errorf("closed")
		}
		if opcode != 0x1 {
			continue
		}
		var packet map[string]interface{}
		if json.Unmarshal(payload, &packet) != nil {
			continue
		}
		return packet, nil
	}
}

// 💡 モックWSサーバーを立てる。handlerは接続ごとに走る
func mockWSServer(t *testing.T,
	handler func(mock *mockWSConn)) *httptest.Server {
	t.Helper()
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
			handler(&mockWSConn{conn: conn, reader: bufrw.Reader})
		}))
	t.Cleanup(server.Close)
	return server
}

func mockWSHost(server *httptest.Server) string {
	return strings.TrimPrefix(server.URL, "http://")
}

// 📌 偽UDP音声サーバー（IP discovery応答とRTP受信）
type mockVoiceUDP struct {
	conn    *net.UDPConn
	mu      sync.Mutex
	packets [][]byte
	remote  *net.UDPAddr
}

func startMockVoiceUDP(t *testing.T) *mockVoiceUDP {
	t.Helper()
	conn, err := net.ListenUDP("udp",
		&net.UDPAddr{IP: net.ParseIP("127.0.0.1")})
	if err != nil {
		t.Fatal(err)
	}
	mock := &mockVoiceUDP{conn: conn}
	t.Cleanup(func() { conn.Close() })
	go func() {
		buffer := make([]byte, 4096)
		for {
			count, remote, err := conn.ReadFromUDP(buffer)
			if err != nil {
				return
			}
			packet := append([]byte{}, buffer[:count]...)
			if count == 74 &&
				binary.BigEndian.Uint16(packet[0:2]) == 1 {
				// 💡 IP discovery応答。環境によっては
				// 💡 未接続UDP送信が塞がれるため、接続済み
				// 💡 ソケットへ切り替えてから返す
				_ = connectMockUDP(conn, remote)
				response := make([]byte, 74)
				binary.BigEndian.PutUint16(response[0:2], 2)
				binary.BigEndian.PutUint16(response[2:4], 70)
				copy(response[4:8], packet[4:8])
				copy(response[8:72], []byte("127.0.0.1"))
				binary.BigEndian.PutUint16(response[72:74],
					uint16(remote.Port))
				_, _ = conn.Write(response)
				mock.mu.Lock()
				mock.remote = remote
				mock.mu.Unlock()
				continue
			}
			mock.mu.Lock()
			mock.packets = append(mock.packets, packet)
			mock.remote = remote
			mock.mu.Unlock()
		}
	}()
	return mock
}

func (mock *mockVoiceUDP) port() int {
	return mock.conn.LocalAddr().(*net.UDPAddr).Port
}

func (mock *mockVoiceUDP) received() [][]byte {
	mock.mu.Lock()
	defer mock.mu.Unlock()
	return append([][]byte{}, mock.packets...)
}

// 💡 クライアントへRTPパケットを送る（録音テスト用）
func (mock *mockVoiceUDP) send(packet []byte) error {
	mock.mu.Lock()
	remote := mock.remote
	mock.mu.Unlock()
	if remote == nil {
		return fmt.Errorf("remote unknown")
	}
	_, err := mock.conn.Write(packet)
	return err
}

// 📌 音声テスト環境（REST＋Gateway＋音声Gateway＋UDP）
type voiceTestEnv struct {
	backend *discordSidecarBackend
	udp     *mockVoiceUDP
	// 💡 音声Gatewayの振る舞い切替
	daveVersion int
	closeCode   int
	modes       []string
	secretKey   []byte
	// 💡 観測用
	mu            sync.Mutex
	identify      map[string]interface{}
	selectProto   map[string]interface{}
	voiceIdentify map[string]interface{}
	speaking      []int
	op4           []map[string]interface{}
	events        []*ordered
	voiceWS       *mockWSConn
	gatewayHost   string
}

func newVoiceTestEnv(t *testing.T) *voiceTestEnv {
	t.Helper()
	env := &voiceTestEnv{
		modes: []string{
			voiceModeXChaCha, voiceModeAES256GCM},
		secretKey: make([]byte, 32),
	}
	for i := range env.secretKey {
		env.secretKey[i] = byte(i + 1)
	}
	env.udp = startMockVoiceUDP(t)

	// 💡 偽音声Gateway
	voiceServer := mockWSServer(t, func(mock *mockWSConn) {
		env.mu.Lock()
		env.voiceWS = mock
		env.mu.Unlock()
		mock.sendJSON(map[string]interface{}{
			"op": 8, "d": map[string]interface{}{
				"heartbeat_interval": 5000, "v": 8}})
		for {
			packet, err := mock.readJSON()
			if err != nil {
				return
			}
			op := int(asFloat(packet["op"]))
			data := obj(packet["d"])
			switch op {
			case 0: // 💡 Identify
				env.mu.Lock()
				env.voiceIdentify = data
				closeCode := env.closeCode
				env.mu.Unlock()
				if closeCode != 0 {
					mock.sendClose(closeCode)
					return
				}
				modes := []interface{}{}
				for _, mode := range env.modes {
					modes = append(modes, mode)
				}
				mock.sendJSON(map[string]interface{}{
					"op": 2, "d": map[string]interface{}{
						"ssrc": 4242, "ip": "127.0.0.1",
						"port": env.udp.port(), "modes": modes,
						"heartbeat_interval": 5000}})
			case 1: // 💡 Select Protocol
				env.mu.Lock()
				env.selectProto = data
				env.mu.Unlock()
				key := []interface{}{}
				for _, value := range env.secretKey {
					key = append(key, int(value))
				}
				mock.sendJSON(map[string]interface{}{
					"op": 4, "d": map[string]interface{}{
						"mode":                  obj(data["data"])["mode"],
						"secret_key":            key,
						"dave_protocol_version": env.daveVersion}})
			case 5: // 💡 Speaking
				env.mu.Lock()
				env.speaking = append(env.speaking,
					int(asFloat(data["speaking"])))
				env.mu.Unlock()
			case 3: // 💡 Heartbeat
				mock.sendJSON(map[string]interface{}{
					"op": 6, "d": data["t"]})
			}
		}
	})
	voiceHost := mockWSHost(voiceServer)

	// 💡 偽本体Gateway
	gatewayServer := mockWSServer(t, func(mock *mockWSConn) {
		mock.sendJSON(map[string]interface{}{
			"op": 10, "d": map[string]interface{}{
				"heartbeat_interval": 60000}})
		seq := 0
		sendEvent := func(event string,
			data map[string]interface{}) {
			seq++
			mock.sendJSON(map[string]interface{}{
				"op": 0, "t": event, "s": seq, "d": data})
		}
		for {
			packet, err := mock.readJSON()
			if err != nil {
				return
			}
			op := int(asFloat(packet["op"]))
			data := obj(packet["d"])
			switch op {
			case 2: // 💡 Identify
				env.mu.Lock()
				env.identify = data
				env.mu.Unlock()
				sendEvent("READY", map[string]interface{}{
					"user": map[string]interface{}{
						"id": "777", "username": "saba-bot",
						"bot": true},
					"session_id": "gateway-session"})
				sendEvent("GUILD_CREATE",
					map[string]interface{}{
						"id": "123",
						"voice_states": []interface{}{
							map[string]interface{}{
								"user_id":    "888",
								"channel_id": "456",
								"member": map[string]interface{}{
									"user": map[string]interface{}{
										"id":       "888",
										"username": "listener",
									}},
							},
						}})
			case 1: // 💡 Heartbeat
				mock.sendJSON(map[string]interface{}{
					"op": 11, "d": nil})
			case 4: // 💡 Voice State Update
				env.mu.Lock()
				env.op4 = append(env.op4, data)
				env.mu.Unlock()
				if data["channel_id"] == nil {
					sendEvent("VOICE_STATE_UPDATE",
						map[string]interface{}{
							"guild_id": "123", "user_id": "777",
							"channel_id": nil,
							"session_id": "voice-session"})
					continue
				}
				sendEvent("VOICE_STATE_UPDATE",
					map[string]interface{}{
						"guild_id":   "123",
						"user_id":    "777",
						"channel_id": data["channel_id"],
						"session_id": "voice-session"})
				sendEvent("VOICE_SERVER_UPDATE",
					map[string]interface{}{
						"guild_id": "123",
						"token":    "voice-token",
						"endpoint": voiceHost})
			}
		}
	})

	// 💡 偽REST
	rest := httptest.NewServer(http.HandlerFunc(
		func(writer http.ResponseWriter,
			request *http.Request) {
			writer.Header().Set("Content-Type",
				"application/json")
			switch request.URL.Path {
			case "/users/@me":
				fmt.Fprint(writer,
					`{"id":"777","username":"saba-bot"}`)
			case "/applications/@me":
				fmt.Fprint(writer, `{"id":"777"}`)
			case "/gateway/bot":
				fmt.Fprintf(writer,
					`{"url":"wss://%s"}`, mockWSHost(gatewayServer))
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
			default:
				writer.WriteHeader(404)
				fmt.Fprint(writer,
					`{"code":10008,"message":"Unknown"}`)
			}
		}))
	t.Cleanup(rest.Close)

	backend, err := newDiscordSidecarBackend(
		"dummy-discord-token",
		map[string]string{"SABA_AUDIO_DIR": t.TempDir()})
	if err != nil {
		t.Fatal(err)
	}
	backend.client.base = rest.URL
	backend.voiceEndpointAllowLoopback = true
	env.gatewayHost = mockWSHost(gatewayServer)
	env.backend = backend
	backend.setEventSink(func(event *ordered) {
		env.mu.Lock()
		env.events = append(env.events, event)
		env.mu.Unlock()
	})
	t.Cleanup(backend.stop)
	return env
}

// 💡 Gateway接続を開始し、READYまで待つ
// 🔐 本番のgatewayURL()はdiscordホスト限定のため、
// 🔐 テストではモックURLでonceURLを直接呼ぶ
func (env *voiceTestEnv) startGateway(t *testing.T) {
	t.Helper()
	backend := env.backend
	go func() {
		if err := backend.client.verifyToken(); err != nil {
			t.Errorf("verifyToken: %v", err)
			return
		}
		_, _, _ = backend.gateway.onceURL(
			"ws://" + env.gatewayHost)
	}()
	deadline := time.Now().Add(5 * time.Second)
	for time.Now().Before(deadline) {
		if backend.ready() && backend.gateway.isConnected() {
			return
		}
		time.Sleep(10 * time.Millisecond)
	}
	t.Fatal("Gatewayがreadyになりません")
}

func (env *voiceTestEnv) execute(t *testing.T, payload string,
	recording bool) (*ordered, error) {
	t.Helper()
	request, err := validateSidecarJSON(t, payload, recording, nil)
	if err != nil {
		t.Fatal(err)
	}
	return env.backend.execute(request)
}

func (env *voiceTestEnv) waitEvent(t *testing.T,
	name string) *ordered {
	t.Helper()
	deadline := time.Now().Add(10 * time.Second)
	for time.Now().Before(deadline) {
		env.mu.Lock()
		for _, event := range env.events {
			if event.get("event") == name {
				env.mu.Unlock()
				return event
			}
		}
		env.mu.Unlock()
		time.Sleep(10 * time.Millisecond)
	}
	t.Fatalf("イベント %s が来ません", name)
	return nil
}

// 🧪 転送暗号化の公式テストベクタ（XChaCha20-Poly1305）
func TestXChaCha20Poly1305Vectors(t *testing.T) {
	// 💡 draft-arciszewski-xchacha-03 A.1
	key, _ := hex.DecodeString(
		"808182838485868788898a8b8c8d8e8f" +
			"909192939495969798999a9b9c9d9e9f")
	nonce, _ := hex.DecodeString(
		"404142434445464748494a4b4c4d4e4f" +
			"5051525354555657")
	plaintext := []byte("Ladies and Gentlemen of the class " +
		"of '99: If I could offer you only one tip for " +
		"the future, sunscreen would be it.")
	additional, _ := hex.DecodeString("50515253c0c1c2c3c4c5c6c7")
	want, _ := hex.DecodeString(
		"bd6d179d3e83d43b9576579493c0e939" +
			"572a1700252bfaccbed2902c21396cbb" +
			"731c7f1b0b4aa6440bf3a82f4eda7e39" +
			"ae64c6708c54c216cb96b72e1213b452" +
			"2f8c9ba40db5d945b11b69b982c1bb9e" +
			"3f3fac2bc369488f76b2383565d3fff9" +
			"21f9664c97637da9768812f615c68b13" +
			"b52ec0875924c1c7987947deafd8780a" +
			"cf49")
	sealed, err := xchacha20Poly1305Seal(
		key, nonce, plaintext, additional)
	if err != nil {
		t.Fatal(err)
	}
	if len(sealed) != len(plaintext)+16 {
		t.Fatalf("長さ: %d", len(sealed))
	}
	if !bytes.Equal(sealed, want) {
		t.Fatalf("XChaChaベクタ不一致:\n got %x\nwant %x",
			sealed, want)
	}
	opened, err := xchacha20Poly1305Open(
		key, nonce, sealed, additional)
	if err != nil || !bytes.Equal(opened, plaintext) {
		t.Fatalf("復号: %v", err)
	}
	// 💡 改変は検出する
	sealed[0] ^= 1
	if _, err := xchacha20Poly1305Open(
		key, nonce, sealed, additional); err == nil {
		t.Fatal("改変を通しました")
	}
}

// 🧪 HChaCha20ベクタ（XChaChaドラフト）
func TestHChaCha20Vector(t *testing.T) {
	key, _ := hex.DecodeString(
		"000102030405060708090a0b0c0d0e0f" +
			"101112131415161718191a1b1c1d1e1f")
	nonce, _ := hex.DecodeString(
		"000000090000004a0000000031415927")
	want, _ := hex.DecodeString(
		"82413b4227b27bfed30e42508a877d73" +
			"a0f9e4d58a74a853c12ec41326d3ecdc")
	if got := hchacha20(key, nonce); !bytes.Equal(got, want) {
		t.Fatalf("HChaCha: got %x want %x", got, want)
	}
}

// 🧪 RTPヘッダ長と転送暗号化の往復（両モード）
func TestVoiceTransportRoundTrip(t *testing.T) {
	key := make([]byte, 32)
	for i := range key {
		key[i] = byte(i)
	}
	for _, mode := range []string{
		voiceModeAES256GCM, voiceModeXChaCha} {
		conn := &voiceConnection{
			ssrc: 12345, mode: mode, secretKey: key,
			users: map[uint32]string{999: "888"},
		}
		packet, err := conn.encryptPacket(
			[]byte{0xF8, 0xFF, 0xFE})
		if err != nil {
			t.Fatal(err)
		}
		if packet[0] != 0x80 || packet[1] != 0x78 {
			t.Fatalf("RTPヘッダ: %x", packet[:12])
		}
		// 💡 受信側として復号する（SSRCは送信者へ差し替え）
		binary.BigEndian.PutUint32(packet[8:12], 999)
		// 💡 ヘッダがAADのため、差し替え後は復号できない。
		// 💡 送信者側で作り直して確かめる
		sender := &voiceConnection{
			ssrc: 999, mode: mode, secretKey: key,
			users: map[uint32]string{},
		}
		packet, err = sender.encryptPacket(
			[]byte{1, 2, 3, 4, 5})
		if err != nil {
			t.Fatal(err)
		}
		userID, opus, err := conn.decryptPacket(packet)
		if err != nil || userID != "888" ||
			!bytes.Equal(opus, []byte{1, 2, 3, 4, 5}) {
			t.Fatalf("%s 復号: %s %x %v", mode, userID, opus, err)
		}
	}
	// 💡 CSRC・拡張ヘッダ付きの長さ計算
	packet := make([]byte, 12+8+4+8)
	packet[0] = 0x92 // 💡 V2・拡張あり・CSRC 2件
	binary.BigEndian.PutUint16(packet[22:24], 2)
	size, err := rtpHeaderSize(packet)
	if err != nil || size != 32 {
		t.Fatalf("header size: %d %v", size, err)
	}
	if _, err := rtpHeaderSize([]byte{1, 2}); err == nil {
		t.Fatal("短いパケットを通しました")
	}
	// 💡 モード選択（AES優先、廃止モードは選ばない）
	mode, err := chooseVoiceMode([]interface{}{
		"xsalsa20_poly1305", voiceModeXChaCha})
	if err != nil || mode != voiceModeXChaCha {
		t.Fatalf("mode: %s %v", mode, err)
	}
	if _, err := chooseVoiceMode([]interface{}{
		"xsalsa20_poly1305"}); err == nil {
		t.Fatal("廃止モードを通しました")
	}
	// 💡 音声endpointのホスト制限
	if _, err := voiceGatewayURL(
		"evil.example.com", false); err == nil {
		t.Fatal("外部ホストを通しました")
	}
	urlText, err := voiceGatewayURL(
		"us-east1-a.discord.media", false)
	if err != nil ||
		urlText != "wss://us-east1-a.discord.media/?v=8" {
		t.Fatalf("url: %s %v", urlText, err)
	}
}

// 🧪 OggページとOpusパケット読み取り
func TestOggOpusPackets(t *testing.T) {
	var buffer bytes.Buffer
	buffer.Write(oggOpusHeaderPage())
	buffer.Write(oggPage([]byte{1, 2, 3}, 1, 960, 2, 0))
	buffer.Write(oggPage([]byte{4, 5}, 1, 1920, 3, 0))
	reader := &oggPacketReader{reader: bufio.NewReader(&buffer)}
	first, err := reader.readOpus()
	if err != nil || !bytes.Equal(first, []byte{1, 2, 3}) {
		t.Fatalf("first: %x %v", first, err)
	}
	second, err := reader.readOpus()
	if err != nil || !bytes.Equal(second, []byte{4, 5}) {
		t.Fatalf("second: %x %v", second, err)
	}
	if _, err := reader.readOpus(); err == nil {
		t.Fatal("終端を通しました")
	}
}

// 🧪 参加→状態→退出（モックGateway一式）
func TestVoiceJoinLeaveMock(t *testing.T) {
	env := newVoiceTestEnv(t)
	env.startGateway(t)
	result, err := env.execute(t,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],"options":{}}`,
		false)
	if err != nil {
		t.Fatal(err)
	}
	status := result.get("status").(*ordered)
	if status.get("connected") != true ||
		status.get("listening") != false {
		t.Fatalf("status: %s", sidecarJSONText(result))
	}
	channel := status.get("channel").(*ordered)
	if channel.get("id") != "456" ||
		channel.get("name") != "通話" {
		t.Fatalf("channel: %s", sidecarJSONText(channel))
	}
	// 💡 Identifyのintentsと音声Identifyの形
	env.mu.Lock()
	identify := env.identify
	voiceIdentify := env.voiceIdentify
	selectProto := env.selectProto
	env.mu.Unlock()
	if int(asFloat(identify["intents"])) != (1<<0)|(1<<7) {
		t.Fatalf("intents: %v", identify["intents"])
	}
	if voiceIdentify["server_id"] != "123" ||
		voiceIdentify["user_id"] != "777" ||
		voiceIdentify["session_id"] != "voice-session" {
		t.Fatalf("voice identify: %v", voiceIdentify)
	}
	if _, exists := voiceIdentify["max_dave_protocol_version"]; exists {
		t.Fatal("DAVE対応を申告しています")
	}
	data := obj(selectProto["data"])
	if selectProto["protocol"] != "udp" ||
		data["mode"] != voiceModeAES256GCM ||
		data["address"] != "127.0.0.1" {
		t.Fatalf("select protocol: %v", selectProto)
	}
	// 💡 同じVCへの再参加は成功する（入り直さない）
	if _, err := env.execute(t,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],"options":{}}`,
		false); err != nil {
		t.Fatal(err)
	}
	// 💡 退出で状態が初期値へ戻る
	result, err = env.execute(t,
		`{"name":"leave_voice","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{}}`, false)
	if err != nil {
		t.Fatal(err)
	}
	status = result.get("status").(*ordered)
	if status.get("connected") != false ||
		status.get("channel") != nil {
		t.Fatalf("leave status: %s", sidecarJSONText(result))
	}
}

// 🧪 DAVE必須（dave_protocol_version>0）は明示エラー503
func TestVoiceDaveRequiredMock(t *testing.T) {
	env := newVoiceTestEnv(t)
	env.daveVersion = 1
	env.startGateway(t)
	_, err := env.execute(t,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],"options":{}}`,
		false)
	if err == nil ||
		!strings.Contains(err.Error(), "DAVE") ||
		!strings.Contains(err.Error(), "Python版") ||
		sidecarErrorStatus(err.Error()) != 503 {
		t.Fatalf("dave: %v", err)
	}
	// 💡 状態は未接続のまま
	result, err := env.execute(t,
		`{"name":"voice_status","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{}}`, false)
	if err != nil {
		t.Fatal(err)
	}
	if result.get("status").(*ordered).get("connected") != false {
		t.Fatalf("status: %s", sidecarJSONText(result))
	}
}

// 🧪 DAVE拒否close 4017も明示エラー503
func TestVoiceDaveClose4017Mock(t *testing.T) {
	env := newVoiceTestEnv(t)
	env.closeCode = 4017
	env.startGateway(t)
	_, err := env.execute(t,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],"options":{}}`,
		false)
	if err == nil || !strings.Contains(err.Error(), "DAVE") ||
		sidecarErrorStatus(err.Error()) != 503 {
		t.Fatalf("4017: %v", err)
	}
}

// 🧪 再生（ffmpegでOpus化してRTP送信、playback_end）
func TestVoicePlayMock(t *testing.T) {
	if _, err := exec.LookPath("ffmpeg"); err != nil {
		t.Skip("ffmpegがありません")
	}
	env := newVoiceTestEnv(t)
	env.startGateway(t)
	if _, err := env.execute(t,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],"options":{}}`,
		false); err != nil {
		t.Fatal(err)
	}
	// 💡 0.2秒のWAVを作る
	audioDir := env.backend.audioBase
	wavPath := filepath.Join(audioDir, "tone.wav")
	cmd := exec.Command("ffmpeg", "-v", "error",
		"-f", "lavfi", "-i",
		"sine=frequency=440:duration=0.2",
		"-ar", "48000", "-ac", "2", "-y", wavPath)
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("ffmpeg: %v %s", err, out)
	}
	result, err := env.execute(t,
		`{"name":"play","guild_id":"123","channel_id":null,`+
			`"args":["tone.wav"],"options":{}}`, false)
	if err != nil {
		t.Fatal(err)
	}
	if result.get("status").(*ordered).get("current") !=
		"tone.wav" {
		t.Fatalf("play status: %s", sidecarJSONText(result))
	}
	event := env.waitEvent(t, "playback_end")
	track := event.get("track").(*ordered)
	if track.get("title") != "tone.wav" ||
		track.get("kind") != "play" {
		t.Fatalf("track: %s", sidecarJSONText(event))
	}
	// 💡 UDPへRTPパケットが届き、復号できる
	packets := env.udp.received()
	if len(packets) < 5 {
		t.Fatalf("RTPパケット数: %d", len(packets))
	}
	receiver := &voiceConnection{
		mode: voiceModeAES256GCM, secretKey: env.secretKey,
		users: map[uint32]string{},
	}
	_, opus, err := receiver.decryptPacket(packets[0])
	if err != nil || len(opus) == 0 {
		t.Fatalf("RTP復号: %v", err)
	}
	// 💡 Speaking通知が送られている
	env.mu.Lock()
	speaking := append([]int{}, env.speaking...)
	env.mu.Unlock()
	if len(speaking) < 2 || speaking[0] != 1 {
		t.Fatalf("speaking: %v", speaking)
	}
	if _, err := os.Stat(wavPath); err != nil {
		t.Fatal("playのファイルが消えています")
	}
}

// 🧪 録音（受信フレーム保存→WAV→recording_end）
func TestVoiceRecordingMock(t *testing.T) {
	if _, err := exec.LookPath("ffmpeg"); err != nil {
		t.Skip("ffmpegがありません")
	}
	env := newVoiceTestEnv(t)
	env.startGateway(t)
	if _, err := env.execute(t,
		`{"name":"join_voice","guild_id":"123",`+
			`"channel_id":"456","args":["456"],`+
			`"options":{"listen":true}}`, true); err != nil {
		t.Fatal(err)
	}
	env.mu.Lock()
	voiceWS := env.voiceWS
	env.mu.Unlock()
	voiceWS.sendJSON(map[string]interface{}{
		"op": 5, "d": map[string]interface{}{
			"speaking": 1, "ssrc": 999, "user_id": "888"}})
	time.Sleep(50 * time.Millisecond)
	result, err := env.execute(t,
		`{"name":"start_recording","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{`+
			`"consent_notice":"録音を開始します",`+
			`"notice_channel_id":"789","max_seconds":60}}`,
		true)
	if err != nil {
		t.Fatal(err)
	}
	if result.get("status").(*ordered).get("recording") != true {
		t.Fatalf("recording status: %s", sidecarJSONText(result))
	}
	// 💡 他参加者（SSRC 999）のSpeakingとOpusフレームを送る。
	// 💡 フレームはffmpegで作った実Opusを使う
	opusFrame := makeOpusFrame(t)
	sender := &voiceConnection{
		ssrc: 999, mode: voiceModeAES256GCM,
		secretKey: env.secretKey, users: map[uint32]string{},
	}
	for i := 0; i < 10; i++ {
		packet, err := sender.encryptPacket(opusFrame)
		if err != nil {
			t.Fatal(err)
		}
		if err := env.udp.send(packet); err != nil {
			t.Fatal(err)
		}
		time.Sleep(5 * time.Millisecond)
	}
	// 💡 録音へ届くまで少し待つ
	time.Sleep(200 * time.Millisecond)
	result, err = env.execute(t,
		`{"name":"stop_recording","guild_id":"123",`+
			`"channel_id":null,"args":[],"options":{`+
			`"keep_recording":true}}`, true)
	if err != nil {
		t.Fatal(err)
	}
	record := result.get("recording").(*ordered)
	path := toText(record.get("path"))
	if !strings.HasPrefix(path, "recordings/") ||
		record.get("deleted") != false {
		t.Fatalf("recording: %s", sidecarJSONText(result))
	}
	if size := record.get("size").(int64); size <= 44 {
		t.Fatalf("録音サイズ: %d", size)
	}
	if record.get("member_count") != 1 {
		t.Fatalf("member_count: %s", sidecarJSONText(record))
	}
	fullPath := filepath.Join(env.backend.audioBase, path)
	if _, err := os.Stat(fullPath); err != nil {
		t.Fatal(err)
	}
	event := env.waitEvent(t, "recording_end")
	if event.get("channel_id") != "456" {
		t.Fatalf("event: %s", sidecarJSONText(event))
	}
	// 💡 録音後はlistening=falseへ戻る
	if result.get("status").(*ordered).get("listening") != false {
		t.Fatalf("listening: %s", sidecarJSONText(result))
	}
}

// 💡 実Opusフレームを1件作る（ffmpeg）
func makeOpusFrame(t *testing.T) []byte {
	t.Helper()
	cmd := exec.Command("ffmpeg", "-v", "error",
		"-f", "lavfi", "-i",
		"sine=frequency=440:duration=0.1",
		"-f", "ogg", "-c:a", "libopus",
		"-ar", "48000", "-ac", "2",
		"-frame_duration", "20", "pipe:1")
	out, err := cmd.Output()
	if err != nil {
		t.Fatal(err)
	}
	reader := &oggPacketReader{
		reader: bufio.NewReader(bytes.NewReader(out))}
	frame, err := reader.readOpus()
	if err != nil {
		t.Fatal(err)
	}
	return frame
}

// 🧪 Poly1305ベクタ（RFC 8439 2.5.2）
func TestPoly1305Vector(t *testing.T) {
	key, _ := hex.DecodeString(
		"85d6be7857556d337f4452fe42d506a8" +
			"0103808afb0db2fd4abff6af4149f51b")
	tag := poly1305MAC(
		[]byte("Cryptographic Forum Research Group"), key)
	want, _ := hex.DecodeString("a8061dc1305136c6c22b8baf0c0127a9")
	if !bytes.Equal(tag, want) {
		t.Fatalf("poly1305: got %x want %x", tag, want)
	}
}
