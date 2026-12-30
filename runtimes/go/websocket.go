// 📌 RFC6455 WebSocketクライアント（標準ライブラリのみ）
// 🔐 接続先は呼び出し側がDiscordのホストだけに固定する
package main

import (
	"bufio"
	"bytes"
	"crypto/rand"
	"crypto/sha1"
	"crypto/tls"
	"encoding/base64"
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/url"
	"strings"
	"sync"
	"time"
)

// 💡 受信メッセージの上限（異常な巨大フレームで止める）
const wsMaxMessage = 16 << 20

// 📌 WebSocket接続1件
type wsConn struct {
	conn    net.Conn
	reader  *bufio.Reader
	writeMu sync.Mutex
	closed  bool
}

// 💡 Discord GatewayへTLSで接続しWebSocketへ切り替える
func dialWebSocket(rawURL string) (*wsConn, error) {
	u, err := url.Parse(rawURL)
	if err != nil || u.Host == "" {
		return nil, fmt.Errorf("GatewayのURLが正しくありません。")
	}
	if u.Scheme != "wss" && u.Scheme != "ws" {
		return nil, fmt.Errorf(
			"GatewayのURLの方式に対応していません: %s", u.Scheme)
	}
	host := u.Host
	if u.Port() == "" {
		if u.Scheme == "wss" {
			host = net.JoinHostPort(u.Hostname(), "443")
		} else {
			host = net.JoinHostPort(u.Hostname(), "80")
		}
	}
	dialer := &net.Dialer{Timeout: 15 * time.Second}
	var conn net.Conn
	if u.Scheme == "wss" {
		// 🔐 証明書検証は標準のまま行い、無効化しない
		conn, err = tls.DialWithDialer(dialer, "tcp", host,
			&tls.Config{ServerName: u.Hostname(),
				MinVersion: tls.VersionTLS12})
	} else {
		conn, err = dialer.Dial("tcp", host)
	}
	if err != nil {
		return nil, fmt.Errorf(
			"Gatewayへ接続できませんでした。ネットワークを確認してください。")
	}
	ws := &wsConn{conn: conn, reader: bufio.NewReader(conn)}
	if err := ws.handshake(u); err != nil {
		_ = conn.Close()
		return nil, err
	}
	return ws, nil
}

// 💡 HTTP Upgradeの要求を送り、101とAccept値を確かめる
func (ws *wsConn) handshake(u *url.URL) error {
	keyBytes := make([]byte, 16)
	if _, err := rand.Read(keyBytes); err != nil {
		return fmt.Errorf("接続用の乱数を作れませんでした。")
	}
	key := base64.StdEncoding.EncodeToString(keyBytes)
	path := u.RequestURI()
	if path == "" {
		path = "/"
	}
	var b strings.Builder
	fmt.Fprintf(&b, "GET %s HTTP/1.1\r\n", path)
	fmt.Fprintf(&b, "Host: %s\r\n", u.Host)
	b.WriteString("Upgrade: websocket\r\n")
	b.WriteString("Connection: Upgrade\r\n")
	fmt.Fprintf(&b, "Sec-WebSocket-Key: %s\r\n", key)
	b.WriteString("Sec-WebSocket-Version: 13\r\n")
	b.WriteString("User-Agent: DiscordBot " +
		"(https://github.com/sabalang/sabalang, go-runtime)\r\n")
	b.WriteString("\r\n")
	_ = ws.conn.SetWriteDeadline(time.Now().Add(15 * time.Second))
	if _, err := io.WriteString(ws.conn, b.String()); err != nil {
		return fmt.Errorf("Gatewayへの接続要求を送れませんでした。")
	}
	_ = ws.conn.SetReadDeadline(time.Now().Add(15 * time.Second))
	resp, err := http.ReadResponse(ws.reader, nil)
	if err != nil {
		return fmt.Errorf("Gatewayの応答を読めませんでした。")
	}
	if resp.StatusCode != http.StatusSwitchingProtocols {
		return fmt.Errorf(
			"Gatewayへの接続が拒否されました（HTTP %d）。",
			resp.StatusCode)
	}
	// 💡 Accept値は鍵と固定文字列のSHA-1をBase64化したもの
	sum := sha1.Sum([]byte(key +
		"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"))
	want := base64.StdEncoding.EncodeToString(sum[:])
	if resp.Header.Get("Sec-WebSocket-Accept") != want {
		return fmt.Errorf(
			"Gatewayの応答がWebSocketの約束と合いませんでした。")
	}
	_ = ws.conn.SetReadDeadline(time.Time{})
	_ = ws.conn.SetWriteDeadline(time.Time{})
	return nil
}

// 💡 クライアントフレームは必ずマスクして送る
func (ws *wsConn) writeFrame(opcode byte, payload []byte) error {
	ws.writeMu.Lock()
	defer ws.writeMu.Unlock()
	if ws.closed {
		return errors.New("websocket closed")
	}
	var header bytes.Buffer
	header.WriteByte(0x80 | opcode)
	mask := make([]byte, 4)
	if _, err := rand.Read(mask); err != nil {
		return err
	}
	switch {
	case len(payload) < 126:
		header.WriteByte(0x80 | byte(len(payload)))
	case len(payload) <= 0xffff:
		header.WriteByte(0x80 | 126)
		_ = binary.Write(&header, binary.BigEndian,
			uint16(len(payload)))
	default:
		header.WriteByte(0x80 | 127)
		_ = binary.Write(&header, binary.BigEndian,
			uint64(len(payload)))
	}
	header.Write(mask)
	masked := make([]byte, len(payload))
	for i, c := range payload {
		masked[i] = c ^ mask[i%4]
	}
	_ = ws.conn.SetWriteDeadline(time.Now().Add(15 * time.Second))
	if _, err := ws.conn.Write(header.Bytes()); err != nil {
		return err
	}
	if _, err := ws.conn.Write(masked); err != nil {
		return err
	}
	_ = ws.conn.SetWriteDeadline(time.Time{})
	return nil
}

// 💡 テキストメッセージを1件送る
func (ws *wsConn) writeText(payload []byte) error {
	return ws.writeFrame(0x1, payload)
}

// 💡 フレーム1件を読む（マスクがあれば外す）
func (ws *wsConn) readFrame() (bool, byte, []byte, error) {
	head := make([]byte, 2)
	if _, err := io.ReadFull(ws.reader, head); err != nil {
		return false, 0, nil, err
	}
	fin := head[0]&0x80 != 0
	opcode := head[0] & 0x0f
	masked := head[1]&0x80 != 0
	length := uint64(head[1] & 0x7f)
	switch length {
	case 126:
		var buf [2]byte
		if _, err := io.ReadFull(ws.reader, buf[:]); err != nil {
			return false, 0, nil, err
		}
		length = uint64(binary.BigEndian.Uint16(buf[:]))
	case 127:
		var buf [8]byte
		if _, err := io.ReadFull(ws.reader, buf[:]); err != nil {
			return false, 0, nil, err
		}
		length = binary.BigEndian.Uint64(buf[:])
	}
	if length > wsMaxMessage {
		return false, 0, nil, fmt.Errorf(
			"Gatewayから大きすぎるメッセージが来たため止めました。")
	}
	var mask [4]byte
	if masked {
		if _, err := io.ReadFull(ws.reader, mask[:]); err != nil {
			return false, 0, nil, err
		}
	}
	payload := make([]byte, length)
	if _, err := io.ReadFull(ws.reader, payload); err != nil {
		return false, 0, nil, err
	}
	if masked {
		for i := range payload {
			payload[i] ^= mask[i%4]
		}
	}
	return fin, opcode, payload, nil
}

// 💡 接続が閉じたことを表すエラー（理由コード付き）
type wsCloseError struct {
	code   int
	reason string
}

// 💡 閉じた理由を文字列にする
func (e *wsCloseError) Error() string {
	return fmt.Sprintf("websocket closed: %d %s", e.code, e.reason)
}

// 💡 分割フレームを組み立て、pingにはpongを返して本文を返す
func (ws *wsConn) readMessage() ([]byte, error) {
	var message []byte
	for {
		fin, opcode, payload, err := ws.readFrame()
		if err != nil {
			return nil, err
		}
		switch opcode {
		case 0x8:
			code := 1005
			reason := ""
			if len(payload) >= 2 {
				code = int(binary.BigEndian.Uint16(payload[:2]))
				reason = string(payload[2:])
			}
			return nil, &wsCloseError{code: code, reason: reason}
		case 0x9:
			// 💡 pingへのpongは制御フレームとしてすぐ返す
			_ = ws.writeFrame(0xA, payload)
		case 0xA:
			// 💡 pongは読み飛ばす
		case 0x0, 0x1, 0x2:
			message = append(message, payload...)
			if len(message) > wsMaxMessage {
				return nil, fmt.Errorf(
					"Gatewayから大きすぎるメッセージが来たため止めました。")
			}
			if fin {
				return message, nil
			}
		default:
			return nil, fmt.Errorf(
				"Gatewayから知らない形式のフレームが来ました。")
		}
	}
}

// 💡 読み取りの期限を設定する
func (ws *wsConn) setReadDeadline(t time.Time) {
	_ = ws.conn.SetReadDeadline(t)
}

// 💡 終了フレームを送ってから接続を閉じる
func (ws *wsConn) close(code int) {
	payload := make([]byte, 2)
	binary.BigEndian.PutUint16(payload, uint16(code))
	_ = ws.writeFrame(0x8, payload)
	ws.writeMu.Lock()
	ws.closed = true
	ws.writeMu.Unlock()
	_ = ws.conn.Close()
}
