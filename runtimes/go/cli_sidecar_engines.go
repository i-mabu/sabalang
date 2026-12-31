// 📌 読み上げ・文字起こしエンジン（tts.py / stt.py の移植）
// 💡 エンジンは環境変数で差し替える。未設定なら日本語エラーで
// 💡 案内し、どこへも送らない。設定値・APIキーはログや
// 💡 エラーへ出さない
package main

import (
	"bytes"
	"context"
	"crypto/rand"
	"crypto/tls"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"net"
	"net/http"
	"net/url"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"sort"
	"strconv"
	"strings"
	"time"
)

// 💡 合成結果・応答の上限。暴走したエンジンから守る
const (
	ttsMaxAudioBytes   = 20 * 1024 * 1024
	ttsTimeoutSeconds  = 120
	sttMaxTextBytes    = 1024 * 1024
	sttMaxAudioBytes   = 25_000_000
	sttTimeoutSeconds  = 120.0
	sttMaxTimeoutSecs  = 600.0
	engineUserAgent    = "SabaLang/0.37.1"
	sidecarDialTimeout = 30 * time.Second
)

var sttLanguagePattern = regexp.MustCompile(
	`^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})?$`)

// 💡 メタデータ宛先は運用者が書いても送らない
var sttMetadataHosts = map[string]bool{
	"metadata.google.internal": true, "metadata": true,
}
var sttMetadataIPs = map[string]bool{
	"169.254.169.254": true, "fd00:ec2::254": true,
	"100.100.100.200": true,
}
var sttAudioTypes = map[string]string{
	".wav": "audio/wav", ".mp3": "audio/mpeg",
	".ogg": "audio/ogg", ".opus": "audio/opus",
	".m4a": "audio/mp4", ".flac": "audio/flac",
	".webm": "audio/webm",
}

// 📌 外部コマンド文字列を引数へ分ける（extras.split_command）
// 💡 WindowsではPOSIX形式の分割がパスの区切りを消してしまう
// 💡 ため、非POSIX形式で分けて前後の引用符だけ外す
func splitCommand(command string) ([]string, error) {
	if runtime.GOOS != "windows" {
		return splitCommandPOSIX(command)
	}
	parts, err := splitCommandNonPOSIX(command)
	if err != nil {
		return nil, err
	}
	for i, part := range parts {
		if len(part) >= 2 && part[0] == part[len(part)-1] &&
			(part[0] == '"' || part[0] == '\'') {
			parts[i] = part[1 : len(part)-1]
		}
	}
	return parts, nil
}

// 💡 POSIX形式（shlex.split）の分割
func splitCommandPOSIX(command string) ([]string, error) {
	var parts []string
	var current strings.Builder
	hasCurrent := false
	runes := []rune(command)
	for i := 0; i < len(runes); i++ {
		r := runes[i]
		switch {
		case r == ' ' || r == '\t' || r == '\n' || r == '\r':
			if hasCurrent {
				parts = append(parts, current.String())
				current.Reset()
				hasCurrent = false
			}
		case r == '\'':
			hasCurrent = true
			closed := false
			for i++; i < len(runes); i++ {
				if runes[i] == '\'' {
					closed = true
					break
				}
				current.WriteRune(runes[i])
			}
			if !closed {
				return nil, fmt.Errorf("引用符が閉じていません")
			}
		case r == '"':
			hasCurrent = true
			closed := false
			for i++; i < len(runes); i++ {
				if runes[i] == '"' {
					closed = true
					break
				}
				if runes[i] == '\\' && i+1 < len(runes) &&
					strings.ContainsRune("$`\"\\\n", runes[i+1]) {
					i++
					if runes[i] != '\n' {
						current.WriteRune(runes[i])
					}
					continue
				}
				current.WriteRune(runes[i])
			}
			if !closed {
				return nil, fmt.Errorf("引用符が閉じていません")
			}
		case r == '\\':
			hasCurrent = true
			if i+1 >= len(runes) {
				return nil, fmt.Errorf("引用符が閉じていません")
			}
			i++
			if runes[i] != '\n' {
				current.WriteRune(runes[i])
			}
		default:
			hasCurrent = true
			current.WriteRune(r)
		}
	}
	if hasCurrent {
		parts = append(parts, current.String())
	}
	return parts, nil
}

// 💡 非POSIX形式（引用符を残したまま空白で分ける）
func splitCommandNonPOSIX(command string) ([]string, error) {
	var parts []string
	var current strings.Builder
	hasCurrent := false
	var quote rune
	for _, r := range command {
		switch {
		case quote != 0:
			current.WriteRune(r)
			if r == quote {
				quote = 0
			}
		case r == '\'' || r == '"':
			quote = r
			hasCurrent = true
			current.WriteRune(r)
		case r == ' ' || r == '\t' || r == '\n' || r == '\r':
			if hasCurrent {
				parts = append(parts, current.String())
				current.Reset()
				hasCurrent = false
			}
		default:
			hasCurrent = true
			current.WriteRune(r)
		}
	}
	if quote != 0 {
		return nil, fmt.Errorf("引用符が閉じていません")
	}
	if hasCurrent {
		parts = append(parts, current.String())
	}
	return parts, nil
}

// 💡 数値を保ったままJSONを読む（audio_query の再送用）
func decodeOrderedJSONNumbers(raw []byte) (interface{}, error) {
	decoder := json.NewDecoder(bytes.NewReader(raw))
	decoder.UseNumber()
	value, err := readOrderedJSONValue(decoder)
	if err != nil {
		return nil, err
	}
	if decoder.More() {
		return nil, fmt.Errorf("JSONの後ろに余分な内容があります")
	}
	return value, nil
}

// 💡 JSON値をキー順付きで1件読む
func readOrderedJSONValue(
	decoder *json.Decoder) (interface{}, error) {
	token, err := decoder.Token()
	if err != nil {
		return nil, err
	}
	delim, isDelim := token.(json.Delim)
	if !isDelim {
		return token, nil
	}
	switch delim {
	case '{':
		record := newOrdered()
		for decoder.More() {
			keyToken, err := decoder.Token()
			if err != nil {
				return nil, err
			}
			key, _ := keyToken.(string)
			value, err := readOrderedJSONValue(decoder)
			if err != nil {
				return nil, err
			}
			record.set(key, value)
		}
		if _, err := decoder.Token(); err != nil {
			return nil, err
		}
		return record, nil
	case '[':
		items := []interface{}{}
		for decoder.More() {
			value, err := readOrderedJSONValue(decoder)
			if err != nil {
				return nil, err
			}
			items = append(items, value)
		}
		if _, err := decoder.Token(); err != nil {
			return nil, err
		}
		return items, nil
	}
	return nil, fmt.Errorf("JSONの形が正しくありません")
}

// 💡 順序付き値をPython版json.dumpsの区切りで書き出す
// 💡 数値だけ正準表記（1.0は1、指数はJSと同じ形）にする
// 💡 整数トークン（json.Number）は原文のまま保つ
func sidecarJSONText(value interface{}) string {
	var out strings.Builder
	writeCanonicalPyJSON(&out, value)
	return out.String()
}

// 💡 正準表記の数値でJSONを書き出す（区切りは ", " と ": "）
func writeCanonicalPyJSON(out *strings.Builder, value interface{}) {
	switch v := value.(type) {
	case nil:
		out.WriteString("null")
	case bool:
		if v {
			out.WriteString("true")
		} else {
			out.WriteString("false")
		}
	case int:
		out.WriteString(strconv.Itoa(v))
	case int64:
		out.WriteString(strconv.FormatInt(v, 10))
	case uint64:
		out.WriteString(strconv.FormatUint(v, 10))
	case float64:
		out.WriteString(jsJSONNumberText(v))
	case json.Number:
		out.WriteString(canonicalJSONNumberText(string(v)))
	case string:
		out.WriteString(pyJSONString(v))
	case *ordered:
		out.WriteByte('{')
		for i, key := range v.keys {
			if i > 0 {
				out.WriteString(", ")
			}
			out.WriteString(pyJSONString(key))
			out.WriteString(": ")
			writeCanonicalPyJSON(out, v.vals[key])
		}
		out.WriteByte('}')
	case map[string]interface{}:
		keys := make([]string, 0, len(v))
		for key := range v {
			keys = append(keys, key)
		}
		sort.Strings(keys)
		out.WriteByte('{')
		for i, key := range keys {
			if i > 0 {
				out.WriteString(", ")
			}
			out.WriteString(pyJSONString(key))
			out.WriteString(": ")
			writeCanonicalPyJSON(out, v[key])
		}
		out.WriteByte('}')
	case []interface{}:
		out.WriteByte('[')
		for i, item := range v {
			if i > 0 {
				out.WriteString(", ")
			}
			writeCanonicalPyJSON(out, item)
		}
		out.WriteByte(']')
	case *listValue:
		writeCanonicalPyJSON(out, v.items)
	default:
		out.WriteString(pyJSONString(toText(value)))
	}
}

// 📌 読み上げエンジン（環境変数で選ぶ）
type textToSpeech struct {
	url            string
	command        string
	defaultSpeaker int
	client         *http.Client
}

// 💡 環境変数から読み上げエンジンを作る
func textToSpeechFromEnv(environ map[string]string) *textToSpeech {
	speaker := 1
	if text := strings.TrimSpace(
		environ["SABA_TTS_SPEAKER"]); text != "" {
		if value, err := strconv.Atoi(text); err == nil {
			speaker = value
		}
	}
	return &textToSpeech{
		url: strings.TrimRight(strings.TrimSpace(
			environ["SABA_TTS_URL"]), "/"),
		command:        strings.TrimSpace(environ["SABA_TTS_COMMAND"]),
		defaultSpeaker: speaker,
	}
}

// 💡 HTTPクライアント（テストで差し替え可能）
func (tts *textToSpeech) httpClient() *http.Client {
	if tts.client != nil {
		return tts.client
	}
	return &http.Client{
		Timeout: ttsTimeoutSeconds * time.Second}
}

// 💡 エンジンURLの検査（認証情報の埋め込みは受け付けない）
func (tts *textToSpeech) checkURL() error {
	parsed, err := url.Parse(tts.url)
	if err != nil ||
		(parsed.Scheme != "http" && parsed.Scheme != "https") ||
		parsed.Hostname() == "" {
		return fmt.Errorf(
			"SABA_TTS_URL は http:// か https:// で始まる" +
				"エンジンの場所にしてください。")
	}
	if parsed.User != nil {
		return fmt.Errorf(
			"SABA_TTS_URL へ認証情報を埋め込まないでください。")
	}
	return nil
}

// 💡 エンジン通信の失敗を日本語エラーへ寄せる
func ttsRequestError(err error) error {
	var netErr net.Error
	if errors.Is(err, context.DeadlineExceeded) ||
		(errors.As(err, &netErr) && netErr.Timeout()) {
		return fmt.Errorf(
			"読み上げエンジンの応答が時間内に返りませんでした。" +
				"文章を短くするか、時間をおいて再度お試しください。")
	}
	return fmt.Errorf(
		"読み上げエンジンへ接続できませんでした。" +
			"エンジンが起動しているか、SABA_TTS_URL が" +
			"正しいか確認してください。")
}

// 💡 エンジンへPOSTして本文を読む（上限付き）
func (tts *textToSpeech) requestBytes(
	endpoint string, data []byte,
	contentType string) ([]byte, error) {
	request, err := http.NewRequest(
		http.MethodPost, endpoint, bytes.NewReader(data))
	if err != nil {
		return nil, ttsRequestError(err)
	}
	request.Header.Set("Accept", "application/json, audio/wav")
	if contentType != "" {
		request.Header.Set("Content-Type", contentType)
	}
	response, err := tts.httpClient().Do(request)
	if err != nil {
		return nil, ttsRequestError(err)
	}
	defer response.Body.Close()
	body, err := io.ReadAll(
		io.LimitReader(response.Body, ttsMaxAudioBytes+1))
	if err != nil {
		return nil, ttsRequestError(err)
	}
	if response.StatusCode < 200 || response.StatusCode >= 300 {
		return nil, fmt.Errorf(
			"読み上げエンジンがエラーを返しました（HTTP %d）。"+
				"話者IDと文章、SABA_TTS_URL を確認してください。",
			response.StatusCode)
	}
	if len(body) > ttsMaxAudioBytes {
		return nil, fmt.Errorf("読み上げ音声が大きすぎます。")
	}
	if len(body) == 0 {
		return nil, fmt.Errorf(
			"読み上げエンジンから音声が返りませんでした。")
	}
	return body, nil
}

// 📌 話者一覧（VOICEVOX互換API）
func (tts *textToSpeech) listSpeakers() ([]interface{}, error) {
	if tts.command != "" && tts.url == "" {
		return nil, fmt.Errorf(
			"話者一覧は VOICEVOX互換エンジン" +
				"（SABA_TTS_URL）設定時だけ取得できます。" +
				"外部コマンド方式では取得できません。")
	}
	if tts.url == "" {
		return nil, fmt.Errorf(
			"読み上げエンジンが設定されていません。" +
				"話者一覧を取得するには環境変数 SABA_TTS_URL" +
				"（例: http://127.0.0.1:50021）を" +
				"設定してください。")
	}
	if err := tts.checkURL(); err != nil {
		return nil, err
	}
	request, err := http.NewRequest(
		http.MethodGet, tts.url+"/speakers", nil)
	if err != nil {
		return nil, ttsRequestError(err)
	}
	request.Header.Set("Accept", "application/json")
	response, err := tts.httpClient().Do(request)
	if err != nil {
		return nil, ttsRequestError(err)
	}
	defer response.Body.Close()
	body, err := io.ReadAll(
		io.LimitReader(response.Body, ttsMaxAudioBytes+1))
	if err != nil {
		return nil, ttsRequestError(err)
	}
	if response.StatusCode < 200 || response.StatusCode >= 300 {
		return nil, fmt.Errorf(
			"読み上げエンジンがエラーを返しました（HTTP %d）。"+
				"話者IDと文章、SABA_TTS_URL を確認してください。",
			response.StatusCode)
	}
	if len(body) > ttsMaxAudioBytes {
		return nil, fmt.Errorf("話者一覧の応答が大きすぎます。")
	}
	data, err := decodeOrderedJSONNumbers(body)
	if err != nil {
		return nil, fmt.Errorf(
			"読み上げエンジンの応答が正しくありません。")
	}
	return normalizeSpeakers(data)
}

// 💡 VOICEVOX互換 /speakers の応答を平らなリストへそろえる
func normalizeSpeakers(data interface{}) ([]interface{}, error) {
	speakers, ok := data.([]interface{})
	if !ok {
		return nil, fmt.Errorf(
			"読み上げエンジンの応答が正しくありません。")
	}
	result := []interface{}{}
	for index, item := range speakers {
		if index >= 200 {
			break
		}
		speaker, ok := item.(*ordered)
		if !ok {
			continue
		}
		name := engineText(speaker.get("name"))
		uuid := engineText(speaker.get("speaker_uuid"))
		styles, _ := speaker.get("styles").([]interface{})
		if len(styles) == 0 {
			result = append(result, newOrdered(
				"name", name, "id", -1, "style", "",
				"speaker_uuid", uuid))
			continue
		}
		for styleIndex, styleItem := range styles {
			if styleIndex >= 100 {
				break
			}
			style, ok := styleItem.(*ordered)
			if !ok {
				continue
			}
			styleID := -1
			if number, ok := voiceNumber(
				style.get("id")); ok {
				styleID = int(number)
			}
			result = append(result, newOrdered(
				"name", name, "id", styleID,
				"style", engineText(style.get("name")),
				"speaker_uuid", uuid))
		}
	}
	return result, nil
}

// 💡 エンジン応答の値を文字列として読む
func engineText(value interface{}) string {
	if value == nil {
		return ""
	}
	if text, ok := value.(string); ok {
		return text
	}
	return toText(value)
}

// 📌 文章を音声ファイルへ合成し、そのパスを返す
// 💡 呼び出し側が再生後にファイルを消すこと
func (tts *textToSpeech) synthesize(text string,
	speaker *int, rate float64) (string, error) {
	chosen := tts.defaultSpeaker
	if speaker != nil {
		chosen = *speaker
	}
	if tts.command != "" {
		return tts.synthesizeCommand(text, chosen, rate)
	}
	if tts.url != "" {
		return tts.synthesizeVoicevox(text, chosen, rate)
	}
	return "", fmt.Errorf(
		"読み上げエンジンが設定されていません。" +
			"VOICEVOX互換エンジンなら環境変数 SABA_TTS_URL" +
			"（例: http://127.0.0.1:50021）、外部コマンドなら" +
			"SABA_TTS_COMMAND を設定してください。")
}

// 💡 VOICEVOX互換HTTPで合成する
func (tts *textToSpeech) synthesizeVoicevox(text string,
	speaker int, rate float64) (string, error) {
	if err := tts.checkURL(); err != nil {
		return "", err
	}
	query := url.Values{
		"text":    {text},
		"speaker": {strconv.Itoa(speaker)},
	}
	body, err := tts.requestBytes(
		tts.url+"/audio_query?"+query.Encode(), []byte{}, "")
	if err != nil {
		return "", err
	}
	decoded, err := decodeOrderedJSONNumbers(body)
	if err != nil {
		return "", fmt.Errorf(
			"読み上げエンジンの応答が正しくありません。")
	}
	audioQuery, ok := decoded.(*ordered)
	if !ok {
		return "", fmt.Errorf(
			"読み上げエンジンの応答が正しくありません。")
	}
	audioQuery.set("speedScale", rate)
	synthesisQuery := url.Values{
		"speaker": {strconv.Itoa(speaker)}}
	audio, err := tts.requestBytes(
		tts.url+"/synthesis?"+synthesisQuery.Encode(),
		[]byte(sidecarJSONText(audioQuery)),
		"application/json")
	if err != nil {
		return "", err
	}
	return writeTTSTemp(audio)
}

// 💡 合成音声を一時ファイルへ書く
func writeTTSTemp(audio []byte) (string, error) {
	file, err := os.CreateTemp("", "sabalang-tts-*.wav")
	if err != nil {
		return "", err
	}
	if _, err := file.Write(audio); err != nil {
		file.Close()
		os.Remove(file.Name())
		return "", err
	}
	if err := file.Close(); err != nil {
		os.Remove(file.Name())
		return "", err
	}
	return file.Name(), nil
}

// 💡 外部コマンドで合成する（シェルを使わない）
func (tts *textToSpeech) synthesizeCommand(text string,
	speaker int, rate float64) (string, error) {
	argv, err := splitCommand(tts.command)
	if err != nil {
		return "", fmt.Errorf(
			"SABA_TTS_COMMAND の書き方が正しくありません。" +
				"引用符の対応を確認してください。")
	}
	hasOutput := false
	for _, part := range argv {
		if strings.Contains(part, "{output}") {
			hasOutput = true
		}
	}
	if len(argv) == 0 || !hasOutput {
		return "", fmt.Errorf(
			"SABA_TTS_COMMAND には出力先の {output} が必要です" +
				"（例: my-tts --text {text} --out {output}）。")
	}
	file, err := os.CreateTemp("", "sabalang-tts-*.wav")
	if err != nil {
		return "", err
	}
	output := file.Name()
	file.Close()
	replacements := []struct{ placeholder, value string }{
		{"{text}", text},
		{"{output}", output},
		{"{speaker}", strconv.Itoa(speaker)},
		{"{rate}", jsNumberText(rate)},
	}
	command := make([]string, len(argv))
	for i, part := range argv {
		for _, replacement := range replacements {
			part = strings.ReplaceAll(part,
				replacement.placeholder, replacement.value)
		}
		command[i] = part
	}
	ctx, cancel := context.WithTimeout(context.Background(),
		ttsTimeoutSeconds*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, command[0], command[1:]...)
	runErr := cmd.Run()
	if errors.Is(ctx.Err(), context.DeadlineExceeded) {
		os.Remove(output)
		return "", fmt.Errorf(
			"読み上げコマンドが時間内に終わりませんでした。")
	}
	if errors.Is(runErr, exec.ErrNotFound) ||
		errors.Is(runErr, os.ErrNotExist) {
		os.Remove(output)
		return "", fmt.Errorf(
			"SABA_TTS_COMMAND のコマンドが見つかりません。" +
				"パスを確認してください。")
	}
	info, statErr := os.Stat(output)
	if runErr != nil || statErr != nil || info.Size() == 0 {
		os.Remove(output)
		return "", fmt.Errorf(
			"読み上げコマンドが失敗しました。終了コード: %d",
			exitCodeOf(cmd, runErr))
	}
	if info.Size() > ttsMaxAudioBytes {
		os.Remove(output)
		return "", fmt.Errorf("読み上げ音声が大きすぎます。")
	}
	return output, nil
}

// 💡 コマンドの終了コード（シグナル終了は -1）
func exitCodeOf(cmd *exec.Cmd, runErr error) int {
	if cmd.ProcessState != nil {
		return cmd.ProcessState.ExitCode()
	}
	var exitErr *exec.ExitError
	if errors.As(runErr, &exitErr) {
		return exitErr.ExitCode()
	}
	return -1
}

// 📌 文字起こし結果
type sidecarTranscript struct {
	text            string
	language        string
	durationSeconds float64
}

// 📌 文字起こしエンジン（環境変数で選ぶ）
type speechToText struct {
	url     string
	command string
	model   string
	apiKey  string
	format  string
	timeout float64
	// 💡 テスト用の差し替え口（通常はnil）
	resolver func(host string) ([]net.IP, error)
}

// 💡 環境変数から文字起こしエンジンを作る
func speechToTextFromEnv(environ map[string]string) *speechToText {
	timeout := sttTimeoutSeconds
	if raw := strings.TrimSpace(
		environ["SABA_STT_TIMEOUT"]); raw != "" {
		value, err := strconv.ParseFloat(raw, 64)
		if err != nil {
			// 💡 不正値は transcribe 側で日本語エラーにする
			timeout = -1
		} else {
			timeout = value
		}
	}
	model := strings.TrimSpace(environ["SABA_STT_MODEL"])
	if model == "" {
		model = "whisper-1"
	}
	return &speechToText{
		url: strings.TrimRight(strings.TrimSpace(
			environ["SABA_STT_URL"]), "/"),
		command: strings.TrimSpace(environ["SABA_STT_COMMAND"]),
		model:   model,
		apiKey:  strings.TrimSpace(environ["SABA_STT_API_KEY"]),
		format: strings.ToLower(strings.TrimSpace(
			environ["SABA_STT_FORMAT"])),
		timeout: timeout,
	}
}

// 📌 音声ファイルを文字起こしする
func (stt *speechToText) transcribe(path, language,
	prompt string) (*sidecarTranscript, error) {
	info, err := os.Stat(path)
	if err != nil || info.IsDir() {
		return nil, fmt.Errorf(
			"文字起こしする音声ファイルが見つかりません。")
	}
	if info.Size() == 0 {
		return nil, fmt.Errorf(
			"文字起こしする音声ファイルが空です。")
	}
	if info.Size() > sttMaxAudioBytes {
		return nil, fmt.Errorf(
			"文字起こしする音声ファイルが大きすぎます"+
				"（%dバイトまで）。", sttMaxAudioBytes)
	}
	language = strings.TrimSpace(language)
	if language != "" &&
		!sttLanguagePattern.MatchString(language) {
		return nil, fmt.Errorf(
			"文字起こしの language は \"ja\" のような" +
				"言語コードにしてください。")
	}
	if charLength(prompt) > 2000 {
		return nil, fmt.Errorf(
			"文字起こしの prompt は2000文字までにしてください。")
	}
	if math.IsNaN(stt.timeout) || stt.timeout < 1 ||
		stt.timeout > sttMaxTimeoutSecs {
		return nil, fmt.Errorf(
			"SABA_STT_TIMEOUT は1〜600秒の数値にしてください。")
	}
	if stt.command != "" {
		text, err := stt.transcribeCommand(path, language)
		if err != nil {
			return nil, err
		}
		return &sidecarTranscript{
			text:     truncateRunes(strings.TrimSpace(text), 8000),
			language: language}, nil
	}
	if stt.url != "" {
		text, foundLanguage, duration, err :=
			stt.transcribeHTTP(path, language, prompt)
		if err != nil {
			return nil, err
		}
		if foundLanguage == "" {
			foundLanguage = language
		}
		return &sidecarTranscript{
			text:            truncateRunes(strings.TrimSpace(text), 8000),
			language:        foundLanguage,
			durationSeconds: duration}, nil
	}
	return nil, fmt.Errorf(
		"文字起こしエンジンが設定されていません。" +
			"Whisper互換エンジンなら環境変数 SABA_STT_URL" +
			"（例: http://127.0.0.1:9000）、外部コマンドなら" +
			"SABA_STT_COMMAND を設定してください。")
}

// 💡 外部コマンドで文字起こしする（シェルを使わない）
func (stt *speechToText) transcribeCommand(path,
	language string) (string, error) {
	argv, err := splitCommand(stt.command)
	if err != nil {
		return "", fmt.Errorf(
			"SABA_STT_COMMAND の書き方が正しくありません。" +
				"引用符の対応を確認してください。")
	}
	hasInput := false
	for _, part := range argv {
		if strings.Contains(part, "{input}") {
			hasInput = true
		}
	}
	if len(argv) == 0 || !hasInput {
		return "", fmt.Errorf(
			"SABA_STT_COMMAND には入力の {input} が必要です" +
				"（例: my-stt --input {input} " +
				"--language {language}）。")
	}
	command := make([]string, len(argv))
	for i, part := range argv {
		part = strings.ReplaceAll(part, "{input}", path)
		part = strings.ReplaceAll(part, "{language}", language)
		command[i] = part
	}
	ctx, cancel := context.WithTimeout(context.Background(),
		time.Duration(stt.timeout*float64(time.Second)))
	defer cancel()
	cmd := exec.CommandContext(ctx, command[0], command[1:]...)
	var stdout limitedBuffer
	stdout.limit = sttMaxTextBytes + 1
	cmd.Stdout = &stdout
	runErr := cmd.Run()
	if errors.Is(ctx.Err(), context.DeadlineExceeded) {
		return "", fmt.Errorf(
			"文字起こしコマンドが時間内に終わりませんでした。")
	}
	if errors.Is(runErr, exec.ErrNotFound) ||
		errors.Is(runErr, os.ErrNotExist) {
		return "", fmt.Errorf(
			"SABA_STT_COMMAND のコマンドが見つかりません。" +
				"パスを確認してください。")
	}
	if runErr != nil {
		return "", fmt.Errorf(
			"文字起こしコマンドが失敗しました。終了コード: %d",
			exitCodeOf(cmd, runErr))
	}
	if stdout.total > sttMaxTextBytes {
		return "", fmt.Errorf("文字起こしの結果が大きすぎます。")
	}
	return strings.ToValidUTF8(stdout.buffer.String(), "�"), nil
}

// 💡 上限までだけ保持する書き込み先（総量は数える）
type limitedBuffer struct {
	buffer bytes.Buffer
	limit  int
	total  int
}

func (writer *limitedBuffer) Write(data []byte) (int, error) {
	writer.total += len(data)
	if remaining := writer.limit -
		writer.buffer.Len(); remaining > 0 {
		if len(data) > remaining {
			writer.buffer.Write(data[:remaining])
		} else {
			writer.buffer.Write(data)
		}
	}
	return len(data), nil
}

// 💡 送信先URLと形式（openai / whisper）を決める
func (stt *speechToText) endpoint() (string, string, error) {
	if stt.format != "" && stt.format != "openai" &&
		stt.format != "whisper" {
		return "", "", fmt.Errorf(
			"SABA_STT_FORMAT は openai か whisper に" +
				"してください（未指定は openai 互換）。")
	}
	if strings.HasSuffix(stt.url, "/v1/audio/transcriptions") {
		return stt.url, "openai", nil
	}
	if strings.HasSuffix(stt.url, "/inference") {
		return stt.url, "whisper", nil
	}
	if stt.format == "whisper" {
		return stt.url + "/inference", "whisper", nil
	}
	return stt.url + "/v1/audio/transcriptions", "openai", nil
}

// 💡 Whisper互換HTTPで文字起こしする
func (stt *speechToText) transcribeHTTP(path, language,
	prompt string) (string, string, float64, error) {
	endpoint, style, err := stt.endpoint()
	if err != nil {
		return "", "", 0, err
	}
	parsed, err := url.Parse(endpoint)
	scheme := ""
	host := ""
	if err == nil {
		scheme = strings.ToLower(parsed.Scheme)
		host = strings.TrimRight(
			strings.ToLower(parsed.Hostname()), ".")
	}
	if err != nil || (scheme != "http" && scheme != "https") ||
		host == "" {
		return "", "", 0, fmt.Errorf(
			"SABA_STT_URL は http:// か https:// で始まる" +
				"エンジンの場所にしてください。")
	}
	if parsed.User != nil {
		return "", "", 0, fmt.Errorf(
			"SABA_STT_URL へ認証情報を埋め込まないでください。" +
				"認証は SABA_STT_API_KEY で渡してください。")
	}
	if parsed.Fragment != "" {
		return "", "", 0, fmt.Errorf(
			"SABA_STT_URL に # 以降は書けません。")
	}
	if sttMetadataHosts[host] {
		return "", "", 0, fmt.Errorf(
			"SABA_STT_URL の送信先が許可されていません。")
	}
	port := 80
	if scheme == "https" {
		port = 443
	}
	if parsed.Port() != "" {
		value, err := strconv.Atoi(parsed.Port())
		if err != nil || value < 0 || value > 65535 {
			return "", "", 0, fmt.Errorf(
				"SABA_STT_URL のポートが正しくありません。")
		}
		port = value
	}
	if charLength(stt.model) > 200 ||
		hasControlChar(stt.model) {
		return "", "", 0, fmt.Errorf(
			"SABA_STT_MODEL の書き方が正しくありません。")
	}
	if stt.apiKey != "" && hasControlChar(stt.apiKey) {
		return "", "", 0, fmt.Errorf(
			"SABA_STT_API_KEY の書き方が正しくありません。")
	}
	body, contentType, err := stt.multipart(
		path, language, prompt, style)
	if err != nil {
		return "", "", 0, err
	}
	target := parsed.Path
	if target == "" {
		target = "/"
	}
	if parsed.RawQuery != "" {
		target += "?" + parsed.RawQuery
	}
	status, raw, err := stt.send(
		scheme, host, port, target, body, contentType)
	if err != nil {
		return "", "", 0, err
	}
	switch status {
	case 301, 302, 303, 307, 308:
		return "", "", 0, fmt.Errorf(
			"文字起こしエンジンがリダイレクトを返しました。" +
				"SABA_STT_URL を転送先ではなくエンジン自体の" +
				"場所にしてください。")
	}
	if status < 200 || status >= 300 {
		return "", "", 0, fmt.Errorf(
			"文字起こしエンジンがエラーを返しました"+
				"（status %d）。エンジンの状態と "+
				"SABA_STT_URL / SABA_STT_MODEL / "+
				"SABA_STT_FORMAT を確認してください。", status)
	}
	text, foundLanguage, duration := parseSTTResponse(raw)
	return text, foundLanguage, duration, nil
}

// 💡 制御文字を含むかどうか
func hasControlChar(text string) bool {
	for _, r := range text {
		if r < 0x20 {
			return true
		}
	}
	return false
}

// 💡 multipart本文を組み立てる
func (stt *speechToText) multipart(path, language, prompt,
	style string) ([]byte, string, error) {
	random := make([]byte, 16)
	if _, err := rand.Read(random); err != nil {
		return nil, "", err
	}
	boundary := "sabalang-" + hex.EncodeToString(random)
	var body bytes.Buffer
	field := func(name, value string) {
		fmt.Fprintf(&body, "--%s\r\n", boundary)
		fmt.Fprintf(&body,
			"Content-Disposition: form-data; name=\"%s\"\r\n\r\n",
			name)
		body.WriteString(value)
		body.WriteString("\r\n")
	}
	if style == "openai" {
		field("model", stt.model)
	}
	if language != "" {
		field("language", language)
	}
	if prompt != "" {
		field("prompt", prompt)
	}
	field("response_format", "json")
	// 💡 ファイル名はパスと引用符・改行を落として送る
	filename := strings.NewReplacer(
		"\"", "_", "\r", "_", "\n", "_", "\\", "_",
		"/", "_").Replace(filepath.Base(path))
	if filename == "" {
		filename = "audio.wav"
	}
	audioType := sttAudioTypes[strings.ToLower(
		filepath.Ext(path))]
	if audioType == "" {
		audioType = "application/octet-stream"
	}
	audio, err := os.ReadFile(path)
	if err != nil {
		return nil, "", fmt.Errorf(
			"文字起こしする音声ファイルが見つかりません。")
	}
	fmt.Fprintf(&body, "--%s\r\n", boundary)
	fmt.Fprintf(&body,
		"Content-Disposition: form-data; name=\"file\"; "+
			"filename=\"%s\"\r\n", filename)
	fmt.Fprintf(&body, "Content-Type: %s\r\n\r\n", audioType)
	body.Write(audio)
	fmt.Fprintf(&body, "\r\n--%s--\r\n", boundary)
	return body.Bytes(),
		"multipart/form-data; boundary=" + boundary, nil
}

// 💡 送信先を解決する。メタデータ・リンクローカルは止める
func (stt *speechToText) resolve(host string) ([]net.IP, error) {
	var candidates []net.IP
	if literal := net.ParseIP(host); literal != nil {
		candidates = []net.IP{literal}
	} else {
		resolve := stt.resolver
		if resolve == nil {
			resolve = func(name string) ([]net.IP, error) {
				return net.DefaultResolver.LookupIP(
					context.Background(), "ip", name)
			}
		}
		addresses, err := resolve(host)
		if err != nil {
			return nil, fmt.Errorf(
				"文字起こしエンジンの場所を解決できません" +
					"でした。SABA_STT_URL を確認してください。")
		}
		seen := map[string]bool{}
		for _, address := range addresses {
			if key := address.String(); !seen[key] {
				seen[key] = true
				candidates = append(candidates, address)
			}
		}
	}
	if len(candidates) == 0 {
		return nil, fmt.Errorf(
			"文字起こしエンジンの場所を解決できませんでした。" +
				"SABA_STT_URL を確認してください。")
	}
	for _, address := range candidates {
		if address.IsLinkLocalUnicast() ||
			address.IsLinkLocalMulticast() ||
			address.IsUnspecified() || address.IsMulticast() ||
			sttMetadataIPs[address.String()] {
			return nil, fmt.Errorf(
				"SABA_STT_URL の送信先が許可されていません。")
		}
	}
	return candidates, nil
}

// 💡 解決済みIPへ直接つないで送る。リダイレクトは追わない
func (stt *speechToText) send(scheme, host string, port int,
	target string, body []byte,
	contentType string) (int, []byte, error) {
	candidates, err := stt.resolve(host)
	if err != nil {
		return 0, nil, err
	}
	deadline := time.Now().Add(
		time.Duration(stt.timeout * float64(time.Second)))
	var lastErr error
	for _, address := range candidates {
		remaining := time.Until(deadline)
		if remaining <= 0 {
			return 0, nil, fmt.Errorf(
				"文字起こしがタイムアウトしました。" +
					"SABA_STT_TIMEOUT を上げるか、短い音声で" +
					"試してください。")
		}
		status, raw, err := stt.sendTo(scheme, host, address,
			port, target, body, contentType, deadline)
		if err == nil {
			return status, raw, nil
		}
		// 💡 上限超過とタイムアウトは再試行しない
		if strings.Contains(err.Error(), "大きすぎます") ||
			strings.Contains(err.Error(), "タイムアウト") {
			return 0, nil, err
		}
		lastErr = err
	}
	_ = lastErr
	return 0, nil, fmt.Errorf(
		"文字起こしエンジンへ接続できませんでした。" +
			"エンジンが起動しているか、SABA_STT_URL が" +
			"正しいか確認してください。")
}

// 💡 候補IP1件へ送る
func (stt *speechToText) sendTo(scheme, host string,
	address net.IP, port int, target string, body []byte,
	contentType string, deadline time.Time) (int, []byte, error) {
	dialer := &net.Dialer{
		Timeout: minDuration(sidecarDialTimeout,
			time.Until(deadline)),
	}
	transport := &http.Transport{
		DialContext: func(ctx context.Context, network,
			_ string) (net.Conn, error) {
			return dialer.DialContext(ctx, "tcp",
				net.JoinHostPort(address.String(),
					strconv.Itoa(port)))
		},
		TLSClientConfig: &tls.Config{
			ServerName: host, MinVersion: tls.VersionTLS12},
		DisableKeepAlives: true,
	}
	client := &http.Client{
		Transport: transport,
		Timeout:   time.Until(deadline),
		// 🔐 リダイレクトでAPIキーを漏らさない
		CheckRedirect: func(
			_ *http.Request, _ []*http.Request) error {
			return http.ErrUseLastResponse
		},
	}
	hostHeader := host
	if strings.Contains(hostHeader, ":") {
		hostHeader = "[" + hostHeader + "]"
	}
	defaultPort := 80
	if scheme == "https" {
		defaultPort = 443
	}
	if port != defaultPort {
		hostHeader = fmt.Sprintf("%s:%d", hostHeader, port)
	}
	endpoint := fmt.Sprintf("%s://%s%s", scheme, hostHeader, target)
	request, err := http.NewRequest(
		http.MethodPost, endpoint, bytes.NewReader(body))
	if err != nil {
		return 0, nil, err
	}
	request.Host = hostHeader
	request.Header.Set("Connection", "close")
	request.Header.Set("Content-Type", contentType)
	request.Header.Set("Accept", "application/json")
	request.Header.Set("User-Agent", engineUserAgent)
	if stt.apiKey != "" {
		request.Header.Set("Authorization", "Bearer "+stt.apiKey)
	}
	response, err := client.Do(request)
	if err != nil {
		var netErr net.Error
		if errors.Is(err, context.DeadlineExceeded) ||
			(errors.As(err, &netErr) && netErr.Timeout()) {
			return 0, nil, fmt.Errorf(
				"文字起こしがタイムアウトしました。" +
					"SABA_STT_TIMEOUT を上げるか、短い" +
					"音声で試してください。")
		}
		return 0, nil, err
	}
	defer response.Body.Close()
	raw, err := io.ReadAll(
		io.LimitReader(response.Body, sttMaxTextBytes+1))
	if err != nil {
		return 0, nil, err
	}
	if len(raw) > sttMaxTextBytes {
		return 0, nil, fmt.Errorf(
			"文字起こしの結果が大きすぎます。")
	}
	if time.Now().After(deadline) {
		return 0, nil, fmt.Errorf(
			"文字起こしがタイムアウトしました。" +
				"SABA_STT_TIMEOUT を上げるか、短い音声で" +
				"試してください。")
	}
	return response.StatusCode, raw, nil
}

// 💡 短い方の待ち時間
func minDuration(a, b time.Duration) time.Duration {
	if a < b {
		return a
	}
	return b
}

// 💡 応答から (文章, 言語, 秒数) を取り出す
func parseSTTResponse(raw []byte) (string, string, float64) {
	decoded, err := decodeOrderedJSONNumbers(raw)
	if err != nil {
		return strings.ToValidUTF8(string(raw), "�"), "", 0
	}
	payload, ok := decoded.(*ordered)
	if !ok {
		return "", "", 0
	}
	text := engineText(payload.get("text"))
	if strings.TrimSpace(text) == "" {
		if segments, ok := payload.get(
			"segments").([]interface{}); ok {
			var joined strings.Builder
			for _, item := range segments {
				if segment, ok := item.(*ordered); ok {
					joined.WriteString(
						engineText(segment.get("text")))
				}
			}
			text = joined.String()
		}
	}
	language := engineText(payload.get("language"))
	duration := 0.0
	if number, ok := voiceNumber(payload.get("duration")); ok {
		duration = number
	}
	if duration < 0 {
		duration = 0
	}
	return text, language, duration
}
