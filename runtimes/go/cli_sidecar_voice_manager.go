// 📌 音声状態と再生・録音（サーバーごと、単体バイナリ版）
// 💡 Python版 VoiceManager と同じ状態遷移・エラー文・
// 💡 イベント（playback_end / recording_end /
// 💡 transcription）にそろえる。再生はffmpegでOpus
// 💡 （48kHzステレオ・20ms）へ変換してRTP送信し、録音は
// 💡 受信OpusフレームをffmpegでWAVへ復号して保存する
package main

import (
	"bufio"
	"bytes"
	"context"
	"crypto/rand"
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"io"
	"math"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"
)

// 📌 再生トラック1件
type voiceTrack struct {
	kind    string // 💡 play / speak
	title   string
	path    string
	volume  float64
	loop    bool
	cleanup bool
}

// 📌 録音セッション1件
type voiceRecording struct {
	path        string // 💡 絶対パス
	relative    string // 💡 audioBaseからの相対パス
	channelID   string
	channelName string
	startedAt   time.Time
	options     map[string]interface{}
	timer       *time.Timer

	mu      sync.Mutex
	frames  map[string]int // 💡 user_id→フレーム数
	members map[string]bool
	decoder *exec.Cmd
	stdin   io.WriteCloser
	done    chan error
}

// 📌 サーバーごとの音声状態
type guildVoiceState struct {
	mu         sync.Mutex
	conn       *voiceConnection
	channelID  string
	channel    map[string]interface{}
	listening  bool
	queue      []*voiceTrack
	current    *voiceTrack
	paused     bool
	playing    bool
	recording  *voiceRecording
	transcribe bool // 💡 文字起こし中
	// 💡 再生ループの取消（pause/stop/leave/切断）
	playCancel context.CancelFunc
	playDone   chan struct{}
}

// 💡 状態を取る（無ければ作る）
func (backend *discordSidecarBackend) voiceState(
	guildID string) *guildVoiceState {
	backend.mu.Lock()
	defer backend.mu.Unlock()
	if backend.voiceStates == nil {
		backend.voiceStates = map[string]*guildVoiceState{}
	}
	state := backend.voiceStates[guildID]
	if state == nil {
		state = &guildVoiceState{}
		backend.voiceStates[guildID] = state
	}
	return state
}

// 💡 イベントを発行する
func (backend *discordSidecarBackend) publish(
	event *ordered) {
	backend.mu.Lock()
	sink := backend.sink
	backend.mu.Unlock()
	if sink != nil {
		sink(event)
	}
}

// 📌 音声状態の要約（status正規形）
func (backend *discordSidecarBackend) voiceStatus(
	guildID string) *ordered {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	defer state.mu.Unlock()
	connected := state.conn != nil && state.conn.isConnected()
	var channel interface{}
	if connected && state.channel != nil {
		summary := map[string]interface{}{
			"id":   state.channelID,
			"name": str(state.channel, "name"),
			"type": "voice",
		}
		if int(asFloat(state.channel["type"])) == 13 {
			summary["type"] = "stage_voice"
		}
		if backend.gateway != nil {
			summary["members"] = backend.gateway.
				channelMembers(guildID, state.channelID)
		} else {
			summary["members"] = []interface{}{}
		}
		channel = sidecarChannelSummary(summary)
	}
	current := ""
	if state.current != nil {
		current = state.current.title
	}
	return newOrdered(
		"connected", connected,
		"playing", connected && state.playing && !state.paused,
		"paused", connected && state.paused,
		"channel", channel,
		"queue_count", len(state.queue),
		"current", current,
		"recording", state.recording != nil,
		"transcribing", state.transcribe,
		"listening", connected && state.listening,
		"streaming", false,
		"stream", "")
}

// 💡 音声操作の成功応答（{name,guild_id,channel_id,status}）
func (backend *discordSidecarBackend) voiceResult(
	request *sidecarRequest) *ordered {
	return newOrdered(
		"name", request.name, "guild_id", request.guildID,
		"channel_id", request.channelID,
		"status", backend.voiceStatus(request.guildID))
}

// 📌 VC参加
func (backend *discordSidecarBackend) joinVoice(
	request *sidecarRequest,
	channel map[string]interface{}) error {
	guildID := request.guildID
	channelID := toText(request.channelID)
	options := obj(request.options)
	listen := options["listen"] == true
	if backend.gateway == nil ||
		!backend.gateway.isConnected() {
		return sidecarGatewayUnavailableError()
	}
	state := backend.voiceState(guildID)
	state.mu.Lock()
	existing := state.conn
	sameChannel := state.channelID == channelID
	sameListen := state.listening == listen
	recording := state.recording != nil
	state.mu.Unlock()
	if existing != nil && existing.isConnected() &&
		sameChannel && sameListen {
		return nil
	}
	if recording && existing != nil &&
		existing.isConnected() && !sameListen {
		return fmt.Errorf(
			"録音中は音声の受け取り有無を変更できません。" +
				"stop_recording してから参加し直してください。")
	}
	if existing != nil && existing.isConnected() &&
		sameChannel && !sameListen {
		// 💡 同じVCの受信有無切替はself_deafだけ変える
		if err := backend.gateway.sendVoiceState(
			guildID, channelID, !listen); err != nil {
			return err
		}
		state.mu.Lock()
		state.listening = listen
		state.mu.Unlock()
		return nil
	}
	// 💡 移動・入り直し・新規参加は接続を作り直す。
	// 💡 受信有無が変わる場合は再生キューを破棄する
	if existing != nil {
		backend.teardownVoice(guildID, !sameListen)
	}
	info, err := backend.gateway.requestVoice(
		guildID, channelID, !listen)
	if err != nil {
		return err
	}
	conn, err := dialVoiceConnection(
		backend, guildID, channelID, info)
	if err != nil {
		// 💡 参加失敗時はVCからも抜ける
		_ = backend.gateway.sendVoiceState(guildID, "", true)
		return err
	}
	state.mu.Lock()
	state.conn = conn
	state.channelID = channelID
	state.channel = channel
	state.listening = listen
	state.mu.Unlock()
	conn.mu.Lock()
	conn.onDisconnect = func() {
		backend.onVoiceDisconnect(guildID, conn)
	}
	conn.mu.Unlock()
	return nil
}

// 💡 予期しない切断時の後片付け
func (backend *discordSidecarBackend) onVoiceDisconnect(
	guildID string, conn *voiceConnection) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	if state.conn != conn {
		state.mu.Unlock()
		return
	}
	state.mu.Unlock()
	backend.teardownVoice(guildID, true)
	if backend.gateway != nil {
		_ = backend.gateway.sendVoiceState(guildID, "", true)
	}
}

// 💡 接続と再生・録音を破棄する（録音ファイルは残さない）
func (backend *discordSidecarBackend) teardownVoice(
	guildID string, clearQueue bool) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	conn := state.conn
	state.conn = nil
	state.channelID = ""
	state.channel = nil
	state.listening = false
	current := state.current
	state.current = nil
	state.playing = false
	state.paused = false
	cancel := state.playCancel
	state.playCancel = nil
	var queued []*voiceTrack
	if clearQueue {
		queued = state.queue
		state.queue = nil
	}
	recording := state.recording
	state.recording = nil
	state.mu.Unlock()
	if cancel != nil {
		cancel()
	}
	if current != nil && current.cleanup {
		os.Remove(current.path)
	}
	for _, track := range queued {
		if track.cleanup {
			os.Remove(track.path)
		}
	}
	if recording != nil {
		if recording.timer != nil {
			recording.timer.Stop()
		}
		recording.abort()
		os.Remove(recording.path)
	}
	if conn != nil {
		conn.close()
	}
}

// 📌 VC退出（未参加でも成功する）
func (backend *discordSidecarBackend) leaveVoice(
	guildID string) {
	backend.teardownVoice(guildID, true)
	if backend.gateway != nil {
		_ = backend.gateway.sendVoiceState(guildID, "", true)
	}
}

// 💡 再生キューへ積む（未参加・満杯はエラー）
func (backend *discordSidecarBackend) enqueueTrack(
	guildID string, track *voiceTrack) error {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	if state.conn == nil || !state.conn.isConnected() {
		state.mu.Unlock()
		return sidecarNotJoinedError()
	}
	if len(state.queue) >= voiceQueueLimit {
		state.mu.Unlock()
		return fmt.Errorf(
			"再生キューがいっぱいです（%d件まで）。",
			voiceQueueLimit)
	}
	if state.current == nil {
		state.current = track
		state.mu.Unlock()
		backend.startTrack(guildID, track)
		return nil
	}
	state.queue = append(state.queue, track)
	state.mu.Unlock()
	return nil
}

// 💡 再生を開始する（ffmpegでOpus化して送る）
func (backend *discordSidecarBackend) startTrack(
	guildID string, track *voiceTrack) {
	state := backend.voiceState(guildID)
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan struct{})
	state.mu.Lock()
	state.playCancel = cancel
	state.playDone = done
	state.playing = true
	state.paused = false
	conn := state.conn
	state.mu.Unlock()
	go func() {
		defer close(done)
		err := backend.streamTrackOpus(ctx, guildID, conn, track)
		backend.trackFinished(guildID, track, err)
	}()
}

// 💡 ffmpegで音声ファイルをOpusフレーム列へ変換して送る
// 💡 出力はOgg Opus（48kHzステレオ・20msフレーム）
func (backend *discordSidecarBackend) streamTrackOpus(
	ctx context.Context, guildID string,
	conn *voiceConnection, track *voiceTrack) error {
	if conn == nil {
		return sidecarNotJoinedError()
	}
	args := []string{
		"-v", "error", "-i", track.path,
		"-f", "ogg", "-c:a", "libopus",
		"-ar", "48000", "-ac", "2",
		"-frame_duration", "20",
		"-application", "audio",
	}
	if track.volume != 1 {
		args = append(args, "-af",
			"volume="+strconv.FormatFloat(
				track.volume, 'f', -1, 64))
	}
	args = append(args, "pipe:1")
	cmd := exec.CommandContext(ctx, "ffmpeg", args...)
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		return err
	}
	if err := cmd.Start(); err != nil {
		return err
	}
	defer cmd.Wait()
	if err := conn.setSpeaking(true); err != nil {
		return err
	}
	defer conn.setSpeaking(false)
	reader := &oggPacketReader{reader: bufio.NewReader(stdout)}
	start := time.Now()
	frameIndex := 0
	for {
		frame, err := reader.readOpus()
		if err != nil {
			if err == io.EOF && frameIndex > 0 {
				break
			}
			if err == io.EOF {
				return fmt.Errorf(
					"音声の再生中にエラーが発生しました。" +
						"ffmpeg と音声ファイルを確認してください。")
			}
			return err
		}
		if len(frame) == 0 {
			continue
		}
		// 💡 一時停止中は送信を止め、再開分だけ開始時刻をずらす
		pausedAt := time.Now()
		for backend.isPaused(guildID) {
			if !sleepContext(ctx, 50*time.Millisecond) {
				return ctx.Err()
			}
		}
		start = start.Add(time.Since(pausedAt))
		// 💡 20ms刻みで送る（遅れたら追いつく）
		target := start.Add(time.Duration(frameIndex) *
			voiceFrameMillis * time.Millisecond)
		if !sleepContext(ctx, time.Until(target)) {
			return ctx.Err()
		}
		if err := conn.sendOpus(frame); err != nil {
			return err
		}
		frameIndex++
	}
	// 💡 終端は無音5フレームで補間を避ける
	for i := 0; i < 5; i++ {
		target := start.Add(time.Duration(frameIndex) *
			voiceFrameMillis * time.Millisecond)
		if !sleepContext(ctx, time.Until(target)) {
			return ctx.Err()
		}
		if err := conn.sendOpus(voiceSilenceFrame); err != nil {
			return err
		}
		frameIndex++
	}
	return nil
}

// 📌 Oggパケット読み取り（1ページ複数パケット対応）
// 💡 ffmpegのOgg出力は1ページに複数Opusパケットを含む
type oggPacketReader struct {
	reader  *bufio.Reader
	queue   [][]byte
	partial []byte
}

// 💡 Opusパケットを1件読む（ヘッダは読み飛ばす）
func (ogg *oggPacketReader) readOpus() ([]byte, error) {
	for {
		packet, err := ogg.readPacket()
		if err != nil {
			return nil, err
		}
		if bytes.HasPrefix(packet, []byte("OpusHead")) ||
			bytes.HasPrefix(packet, []byte("OpusTags")) {
			continue
		}
		return packet, nil
	}
}

// 💡 Oggパケットを1件読む（ページをまたぐ分はつなぐ）
func (ogg *oggPacketReader) readPacket() ([]byte, error) {
	for len(ogg.queue) == 0 {
		if err := ogg.readPage(); err != nil {
			if err == io.EOF && len(ogg.partial) > 0 {
				packet := ogg.partial
				ogg.partial = nil
				return packet, nil
			}
			return nil, err
		}
	}
	packet := ogg.queue[0]
	ogg.queue = ogg.queue[1:]
	return packet, nil
}

// 💡 Oggページ1件を読み、パケットへ分ける
func (ogg *oggPacketReader) readPage() error {
	header := make([]byte, 27)
	if _, err := io.ReadFull(ogg.reader, header); err != nil {
		return err
	}
	if string(header[0:4]) != "OggS" {
		return fmt.Errorf("invalid ogg page")
	}
	segments := int(header[26])
	table := make([]byte, segments)
	if _, err := io.ReadFull(ogg.reader, table); err != nil {
		return err
	}
	for _, size := range table {
		data := make([]byte, int(size))
		if _, err := io.ReadFull(ogg.reader, data); err != nil {
			return err
		}
		ogg.partial = append(ogg.partial, data...)
		if size < 255 {
			ogg.queue = append(ogg.queue, ogg.partial)
			ogg.partial = nil
		}
	}
	return nil
}

// 💡 再生終了（次を開始し、playback_endを出す）
func (backend *discordSidecarBackend) trackFinished(
	guildID string, track *voiceTrack, err error) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	if state.current != track {
		// 💡 stop / leave で止めた分は終了イベントを出さない
		state.mu.Unlock()
		if track.cleanup {
			os.Remove(track.path)
		}
		return
	}
	state.current = nil
	state.playing = false
	state.paused = false
	state.playCancel = nil
	if err != nil && err != context.Canceled {
		fmt.Fprintf(os.Stderr,
			"音声サイドカー: 音声再生: %v\n", err)
	}
	if track.loop && err == nil {
		state.queue = append(
			[]*voiceTrack{track}, state.queue...)
	} else if track.cleanup {
		os.Remove(track.path)
	}
	var next *voiceTrack
	if len(state.queue) > 0 &&
		state.conn != nil && state.conn.isConnected() {
		next = state.queue[0]
		state.queue = state.queue[1:]
		state.current = next
	}
	state.mu.Unlock()
	if next != nil {
		backend.startTrack(guildID, next)
	}
	backend.publish(newOrdered(
		"event", "playback_end",
		"guild_id", guildID,
		"track", newOrdered(
			"title", track.title, "kind", track.kind)))
}

// 💡 一時停止中かどうか
func (backend *discordSidecarBackend) isPaused(
	guildID string) bool {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	defer state.mu.Unlock()
	return state.paused
}

// 📌 一時停止・再開・停止（未参加でも成功する）
// 💡 一時停止中は送信ペーシングを止め、再開で続きから送る
func (backend *discordSidecarBackend) pausePlayback(
	guildID string) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	if state.current != nil && state.playing {
		state.paused = true
	}
	state.mu.Unlock()
}

func (backend *discordSidecarBackend) resumePlayback(
	guildID string) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	state.paused = false
	state.mu.Unlock()
}

func (backend *discordSidecarBackend) stopPlayback(
	guildID string) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	current := state.current
	state.current = nil
	queued := state.queue
	state.queue = nil
	state.playing = false
	state.paused = false
	cancel := state.playCancel
	state.playCancel = nil
	state.mu.Unlock()
	if cancel != nil {
		cancel()
	}
	if current != nil && current.cleanup {
		os.Remove(current.path)
	}
	for _, track := range queued {
		if track.cleanup {
			os.Remove(track.path)
		}
	}
}

// 📌 録音開始
func (backend *discordSidecarBackend) startRecording(
	request *sidecarRequest, guildName string) error {
	guildID := request.guildID
	options := obj(request.options)
	state := backend.voiceState(guildID)
	state.mu.Lock()
	conn := state.conn
	listening := state.listening
	channelID := state.channelID
	channelName := ""
	if state.channel != nil {
		channelName = str(state.channel, "name")
	}
	already := state.recording != nil
	state.mu.Unlock()
	if conn == nil || !conn.isConnected() {
		return fmt.Errorf(
			"まだVCに参加していません。先に join_voice " +
				"listen で参加してください。")
	}
	if !listening {
		return fmt.Errorf(
			"音声を受け取る参加になっていません。" +
				"join_voice listen で参加してください。")
	}
	if already {
		return fmt.Errorf("すでに録音中です。")
	}
	recordings := filepath.Join(backend.audioBase, "recordings")
	if err := os.MkdirAll(recordings, 0o755); err != nil {
		return fmt.Errorf(
			"録音の保存先 recordings を作れませんでした。" +
				"Botフォルダの書き込み権限を確認してください。")
	}
	stamp := time.Now().UTC().Format("20060102150405.000000")
	stamp = strings.ReplaceAll(stamp, ".", "")
	suffix := make([]byte, 4)
	_, _ = rand.Read(suffix)
	filename := fmt.Sprintf("recording-%s-%s-%s.wav",
		guildID, stamp, hex.EncodeToString(suffix))
	path := filepath.Join(recordings, filename)
	recording := &voiceRecording{
		path:        path,
		relative:    "recordings/" + filename,
		channelID:   channelID,
		channelName: channelName,
		startedAt:   time.Now(),
		options:     options,
		frames:      map[string]int{},
		members:     map[string]bool{},
		done:        make(chan error, 1),
	}
	if err := recording.startDecoder(); err != nil {
		return err
	}
	state.mu.Lock()
	if state.recording != nil {
		state.mu.Unlock()
		recording.abort()
		os.Remove(path)
		return fmt.Errorf("すでに録音中です。")
	}
	state.recording = recording
	state.mu.Unlock()
	conn.mu.Lock()
	conn.onFrame = func(userID string, opus []byte) {
		recording.writeFrame(userID, opus)
	}
	conn.mu.Unlock()
	maxSeconds := int(asFloat(options["max_seconds"]))
	if maxSeconds <= 0 {
		maxSeconds = 60
	}
	recording.timer = time.AfterFunc(
		time.Duration(maxSeconds)*time.Second, func() {
			_, _ = backend.stopRecording(
				guildID, guildName, map[string]interface{}{})
		})
	return nil
}

// 💡 ffmpeg復号器（Ogg Opus→WAV）を起動する
func (recording *voiceRecording) startDecoder() error {
	cmd := exec.Command("ffmpeg",
		"-v", "error", "-f", "ogg", "-i", "pipe:0",
		"-ar", "48000", "-ac", "2", "-y", recording.path)
	stdin, err := cmd.StdinPipe()
	if err != nil {
		return err
	}
	if err := cmd.Start(); err != nil {
		return fmt.Errorf(
			"録音を開始できませんでした。ffmpeg を" +
				"確認してください。")
	}
	recording.decoder = cmd
	recording.stdin = stdin
	go func() {
		recording.done <- cmd.Wait()
	}()
	// 💡 Ogg Opusヘッダを先に書く
	header := oggOpusHeaderPage()
	if _, err := stdin.Write(header); err != nil {
		return err
	}
	return nil
}

// 💡 受信フレームをOggページとして復号器へ渡す
func (recording *voiceRecording) writeFrame(
	userID string, opus []byte) {
	recording.mu.Lock()
	defer recording.mu.Unlock()
	if recording.stdin == nil {
		return
	}
	recording.frames[userID]++
	recording.members[userID] = true
	page := oggPage(opus, 1,
		uint64(recording.totalFramesLocked())*voiceFrameSamples,
		uint32(recording.totalFramesLocked())+1, 0)
	_, _ = recording.stdin.Write(page)
}

// 💡 合計フレーム数（ロック保持中）
func (recording *voiceRecording) totalFramesLocked() int {
	total := 0
	for _, count := range recording.frames {
		total += count
	}
	return total
}

// 💡 復号器を止める（ファイルは呼び出し側で扱う）
func (recording *voiceRecording) abort() {
	recording.mu.Lock()
	stdin := recording.stdin
	recording.stdin = nil
	recording.mu.Unlock()
	if stdin != nil {
		stdin.Close()
		<-recording.done
	}
}

// 💡 Ogg Opusヘッダページ（OpusHead＋OpusTags）
func oggOpusHeaderPage() []byte {
	head := []byte("OpusHead")
	head = append(head, 1, 2)                   // 💡 版・チャンネル数
	head = append(head, 0x38, 0x01)             // 💡 pre-skip 312
	head = append(head, 0x80, 0xBB, 0x00, 0x00) // 💡 48000
	head = append(head, 0, 0, 0)                // 💡 gain・mapping
	tags := []byte("OpusTags")
	tags = append(tags, 0, 0, 0, 0, 0, 0, 0, 0)
	page := oggPage(head, 1, 0, 0, 0x02)
	page = append(page, oggPage(tags, 1, 0, 1, 0)...)
	return page
}

// 💡 Oggページ1件を組み立てる（CRC付き）
func oggPage(packet []byte, serial uint32,
	granule uint64, sequence uint32, flags byte) []byte {
	segments := []byte{}
	remaining := len(packet)
	for remaining >= 255 {
		segments = append(segments, 255)
		remaining -= 255
	}
	segments = append(segments, byte(remaining))
	page := make([]byte, 0, 27+len(segments)+len(packet))
	page = append(page, []byte("OggS")...)
	page = append(page, 0, flags)
	var granuleBytes [8]byte
	binary.LittleEndian.PutUint64(granuleBytes[:], granule)
	page = append(page, granuleBytes[:]...)
	var word [4]byte
	binary.LittleEndian.PutUint32(word[:], serial)
	page = append(page, word[:]...)
	binary.LittleEndian.PutUint32(word[:], sequence)
	page = append(page, word[:]...)
	page = append(page, 0, 0, 0, 0) // 💡 CRCは後で入れる
	page = append(page, byte(len(segments)))
	page = append(page, segments...)
	page = append(page, packet...)
	crc := oggCRC(page)
	binary.LittleEndian.PutUint32(page[22:26], crc)
	return page
}

// 💡 Ogg CRC32（多項式0x04C11DB7、初期値0）
var oggCRCTable = func() [256]uint32 {
	var table [256]uint32
	for i := 0; i < 256; i++ {
		value := uint32(i) << 24
		for bit := 0; bit < 8; bit++ {
			if value&0x80000000 != 0 {
				value = (value << 1) ^ 0x04C11DB7
			} else {
				value <<= 1
			}
		}
		table[i] = value
	}
	return table
}()

func oggCRC(data []byte) uint32 {
	crc := uint32(0)
	for _, value := range data {
		crc = (crc << 8) ^ oggCRCTable[byte(crc>>24)^value]
	}
	return crc
}

// 📌 録音停止（recordingレコードと文字起こしを返す）
func (backend *discordSidecarBackend) stopRecording(
	guildID, guildName string,
	stopOptions map[string]interface{}) (*ordered, error) {
	state := backend.voiceState(guildID)
	state.mu.Lock()
	recording := state.recording
	if recording == nil {
		state.mu.Unlock()
		return nil, fmt.Errorf("録音中ではありません。")
	}
	state.recording = nil
	conn := state.conn
	state.mu.Unlock()
	if recording.timer != nil {
		recording.timer.Stop()
	}
	if conn != nil {
		conn.mu.Lock()
		conn.onFrame = nil
		conn.mu.Unlock()
	}
	recording.abort()
	// 💡 録音後は通常参加（self_deaf=true）へ戻す
	if conn != nil && conn.isConnected() &&
		backend.gateway != nil {
		if err := backend.gateway.sendVoiceState(
			guildID, recording.channelID, true); err == nil {
			state.mu.Lock()
			state.listening = false
			state.mu.Unlock()
		}
	}
	transcribe := stopOptions["transcribe"] == true ||
		recording.options["transcribe"] == true
	keep := stopOptions["keep_recording"] == true ||
		recording.options["keep_recording"] == true
	var size int64
	if info, err := os.Stat(recording.path); err == nil {
		size = info.Size()
	}
	duration := time.Since(recording.startedAt).Seconds()
	recording.mu.Lock()
	memberCount := len(recording.members)
	frameCount := recording.totalFramesLocked()
	recording.mu.Unlock()
	if frameCount > 0 {
		// 💡 実フレーム数から長さを出す（20ms刻み）
		duration = float64(frameCount) *
			voiceFrameMillis / 1000
	}
	channel := map[string]interface{}{
		"id": recording.channelID, "name": recording.channelName,
		"type": "voice", "members": []interface{}{},
	}
	record := sidecarRecordingRecord(
		recording.relative, size, duration, channel,
		guildID, guildName, memberCount, transcribe, !keep)
	var transcript *sidecarTranscript
	var failure error
	if transcribe {
		if _, err := os.Stat(recording.path); err != nil {
			failure = fmt.Errorf(
				"録音ファイルが見つかりませんでした。")
		} else {
			state.mu.Lock()
			state.transcribe = true
			state.mu.Unlock()
			result, err := speechToTextFromEnv(
				backend.environ).transcribe(recording.path,
				toText(recording.options["language"]), "")
			state.mu.Lock()
			state.transcribe = false
			state.mu.Unlock()
			if err != nil {
				failure = err
			} else {
				transcript = result
			}
		}
	}
	if !keep {
		os.Remove(recording.path)
	}
	// 💡 recording_end / transcription イベント
	backend.publish(newOrdered(
		"event", "recording_end",
		"guild_id", guildID,
		"channel_id", recording.channelID,
		"recording", record))
	if transcript != nil {
		transcriptRecord := sidecarTranscriptRecord(
			transcript.text, transcript.language,
			transcript.durationSeconds, guildID, guildName)
		transcriptRecord.set("channel",
			sidecarChannelSummary(channel))
		transcriptRecord.set("recording", record)
		backend.publish(newOrdered(
			"event", "transcription",
			"guild_id", guildID,
			"channel_id", recording.channelID,
			"transcript", transcriptRecord))
	}
	if failure != nil {
		return record, failure
	}
	return record, nil
}

// 💡 録音レコード（正規形のフィールド順）
func sidecarRecordingRecord(path string, size int64,
	duration float64, channel interface{},
	guildID, guildName string, memberCount int,
	transcribed, deleted bool) *ordered {
	parts := strings.Split(
		strings.ReplaceAll(path, "\\", "/"), "/")
	var guild interface{}
	if guildID != "" {
		guild = newOrdered("id", guildID, "name", guildName)
	}
	if math.IsNaN(duration) || math.IsInf(duration, 0) {
		duration = 0
	}
	return newOrdered(
		"path", path,
		"filename", parts[len(parts)-1],
		"size", size,
		"duration_seconds", duration,
		"channel", sidecarChannelSummary(channel),
		"guild", guild,
		"member_count", memberCount,
		"transcribed", transcribed,
		"deleted", deleted)
}
