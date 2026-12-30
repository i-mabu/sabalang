// 📌 IR v5 HTTP（許可ホスト検証・SSRF対策・実通信）
package main

import (
	"context"
	"crypto/tls"
	"encoding/json"
	"fmt"
	"io"
	"math"
	"net"
	"net/http"
	"net/url"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode"
)

// 💡 許可ローカル接続先（host:port完全一致のみ）
type httpLocalTarget struct {
	host string
	port string
}

// 💡 bot宣言のhttp設定
type httpConfig struct {
	allowHosts []string
	allowLocal []httpLocalTarget
	allowHTTP  bool
	timeout    float64
	maxBytes   int
}

// 💡 bot宣言からhttp設定を読む
func (vm *VM) httpConfig() httpConfig {
	cfg := httpConfig{
		allowHosts: vm.botStringList("http_allow_hosts"),
		allowHTTP:  vm.ir.Bot["http_allow_http"] == true,
		timeout:    asFloat(vm.ir.Bot["http_timeout"]),
		maxBytes:   int(asFloat(vm.ir.Bot["http_max_bytes"])),
	}
	if cfg.timeout == 0 {
		cfg.timeout = 5
	}
	if cfg.maxBytes == 0 {
		cfg.maxBytes = 262144
	}
	for _, entry := range vm.botStringList("http_allow_local") {
		host, port, err := net.SplitHostPort(entry)
		if err == nil {
			cfg.allowLocal = append(cfg.allowLocal,
				httpLocalTarget{host: strings.ToLower(host), port: port})
		}
	}
	return cfg
}

// 💡 ローカルホスト名・ループバックIPかどうか
func isLocalHost(host string) bool {
	lower := strings.ToLower(host)
	if lower == "localhost" || strings.HasSuffix(lower, ".localhost") {
		return true
	}
	if ip := net.ParseIP(host); ip != nil {
		return ip.IsLoopback()
	}
	return false
}

// 💡 許可ローカル接続先と完全一致するか
func (cfg httpConfig) localAllowed(host, port string) bool {
	for _, target := range cfg.allowLocal {
		if strings.EqualFold(target.host, host) && target.port == port {
			return true
		}
	}
	return false
}

var httpHostnamePattern = regexp.MustCompile(
	`^[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+$`)

// 🔐 URLを検証する（許可ホスト・https既定・IP直接拒否）
func (cfg httpConfig) validateURL(raw string) (*url.URL, bool, error) {
	if raw == "" || len([]rune(raw)) > 2048 {
		return nil, false, fmt.Errorf(
			"httpのURLが正しくありません。2048文字以内のURLを指定してください。")
	}
	for _, r := range raw {
		if unicode.IsControl(r) {
			return nil, false, fmt.Errorf(
				"httpのURLに制御文字は使えません。")
		}
	}
	parsed, err := url.Parse(raw)
	if err != nil || parsed.Host == "" {
		return nil, false, fmt.Errorf(
			"httpのURLが正しくありません: %s", raw)
	}
	if parsed.Scheme != "https" && parsed.Scheme != "http" {
		return nil, false, fmt.Errorf(
			"httpのURLは https:// で始めてください: %s", raw)
	}
	if parsed.User != nil {
		return nil, false, fmt.Errorf(
			"httpのURLにユーザー名・パスワードは含められません。")
	}
	host := parsed.Hostname()
	port := parsed.Port()
	if port != "" {
		if n, err := strconv.Atoi(port); err != nil ||
			n < 1 || n > 65535 {
			return nil, false, fmt.Errorf(
				"httpのURLのポートが正しくありません: %s", raw)
		}
	}
	effectivePort := port
	if effectivePort == "" {
		if parsed.Scheme == "https" {
			effectivePort = "443"
		} else {
			effectivePort = "80"
		}
	}
	if isLocalHost(host) {
		if !cfg.localAllowed(host, effectivePort) {
			return nil, false, fmt.Errorf(
				"ローカル接続先 %s:%s は bot 宣言の "+
					"http allow_local にありません。", host, effectivePort)
		}
		return parsed, true, nil
	}
	if parsed.Scheme == "http" && !cfg.allowHTTP {
		return nil, false, fmt.Errorf(
			"http:// は bot 宣言の http allow_http が必要です: %s", raw)
	}
	lower := strings.ToLower(host)
	for _, suffix := range []string{".local", ".internal", ".home", ".lan"} {
		if strings.HasSuffix(lower, suffix) {
			return nil, false, fmt.Errorf(
				"内部向けホスト名へは接続できません: %s", host)
		}
	}
	if net.ParseIP(host) != nil {
		return nil, false, fmt.Errorf(
			"IPアドレス直接指定のURLへは接続できません: %s", host)
	}
	if !httpHostnamePattern.MatchString(lower) {
		return nil, false, fmt.Errorf(
			"httpのホスト名が正しくありません: %s", host)
	}
	if port != "" && port != effectivePort {
		return nil, false, fmt.Errorf(
			"httpのURLに標準以外のポートは指定できません: %s", raw)
	}
	if port != "" &&
		!((parsed.Scheme == "https" && port == "443") ||
			(parsed.Scheme == "http" && port == "80")) {
		return nil, false, fmt.Errorf(
			"httpのURLに標準以外のポートは指定できません: %s", raw)
	}
	for _, pattern := range cfg.allowHosts {
		pattern = strings.ToLower(pattern)
		if pattern == lower {
			return parsed, false, nil
		}
		if strings.HasPrefix(pattern, "*.") &&
			strings.HasSuffix(lower, pattern[1:]) &&
			lower != pattern[2:] {
			return parsed, false, nil
		}
	}
	return nil, false, fmt.Errorf(
		"ホスト %s は bot 宣言の http allow にありません。", host)
}

// 💡 http組み込みを実行する（dry-runは決定的200応答）
func (vm *VM) httpBuiltin(name string,
	args []interface{}) (interface{}, error) {
	method := strings.ToUpper(strings.TrimPrefix(name, "http_"))
	urlIndex := 0
	if name == "http_request" {
		if len(args) < 2 {
			return nil, fmt.Errorf(
				"http_request にはメソッドとURLが必要です。")
		}
		method = strings.ToUpper(toText(args[0]))
		urlIndex = 1
	}
	if len(args) <= urlIndex {
		return nil, fmt.Errorf("%s にはURLが必要です。", name)
	}
	rawURL, ok := args[urlIndex].(string)
	if !ok {
		return nil, fmt.Errorf("%s のURLは文字列にしてください。", name)
	}
	options := map[string]interface{}{}
	var optionsValue interface{} = newOrdered()
	if len(args) > urlIndex+1 && args[urlIndex+1] != nil {
		optionsValue = args[urlIndex+1]
		if m := obj(optionsValue); m != nil {
			options = m
		} else {
			return nil, fmt.Errorf("%s のオプションはレコードにしてください。", name)
		}
	}
	cfg := vm.httpConfig()
	if _, _, err := cfg.validateURL(rawURL); err != nil {
		return nil, err
	}
	if vm.testFake {
		// 💡 偽Discordのスタブ未登録応答（fake.py http_request）。
		// 💡 dry-runの決定的200とは分ける
		return newOrdered(
			"status", float64(404), "ok", false,
			"headers", newOrdered(), "text", "",
			"json", nil, "url", rawURL,
			"bytes", float64(0)), nil
	}
	if vm.host == nil {
		vm.actions = append(vm.actions, newOrdered(
			"kind", "host_call", "name", name,
			"args", []interface{}{rawURL, hostSummary(optionsValue)}))
		return newOrdered(
			"ok", true, "status", float64(200),
			"json", newOrdered(), "text", "",
			"headers", newOrdered(), "url", rawURL,
			"bytes", float64(0)), nil
	}
	return vm.host.httpCall(method, rawURL, options)
}

var httpEnvNamePattern = regexp.MustCompile(`^[A-Z][A-Z0-9_]{0,63}$`)
var httpHeaderNamePattern = regexp.MustCompile(
	`^[!#$%&'*+\-.^_` + "`" + `|~0-9A-Za-z]+$`)

// 🔐 公開IPかどうか（プライベート・ループバック等を拒否）
func isPublicIP(ip net.IP) bool {
	return ip.IsGlobalUnicast() && !ip.IsPrivate()
}

// 🔐 解決済みIPへだけ接続するダイヤラ（DNS再バインド対策）
func ssrfDialer(cfg httpConfig, local bool) func(
	ctx context.Context, network, addr string) (net.Conn, error) {
	return func(ctx context.Context, network, addr string) (net.Conn, error) {
		host, port, err := net.SplitHostPort(addr)
		if err != nil {
			return nil, err
		}
		resolver := net.DefaultResolver
		ips, err := resolver.LookupIP(ctx, "ip", host)
		if err != nil {
			return nil, fmt.Errorf("ホスト %s を解決できませんでした。", host)
		}
		if len(ips) == 0 {
			return nil, fmt.Errorf("ホスト %s を解決できませんでした。", host)
		}
		for _, ip := range ips {
			if local {
				if !ip.IsLoopback() {
					return nil, fmt.Errorf(
						"ローカル接続先 %s がループバック以外へ解決されました。", host)
				}
			} else if !isPublicIP(ip) {
				return nil, fmt.Errorf(
					"ホスト %s が公開IP以外へ解決されたため接続を止めました。", host)
			}
		}
		dialer := &net.Dialer{Timeout: 10 * time.Second}
		var lastErr error
		for _, ip := range ips {
			conn, err := dialer.DialContext(ctx, network,
				net.JoinHostPort(ip.String(), port))
			if err == nil {
				return conn, nil
			}
			lastErr = err
		}
		return nil, lastErr
	}
}

// 💡 実HTTP通信を行う（bearer_env値は出さない）
func (vm *VM) liveHTTP(method, rawURL string,
	options map[string]interface{}) (interface{}, error) {
	cfg := vm.httpConfig()
	switch method {
	case "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD":
	default:
		return nil, fmt.Errorf("httpのメソッドに対応していません: %s", method)
	}
	allowedOptions := map[string]bool{
		"headers": true, "body": true, "json": true,
		"timeout": true, "max_bytes": true,
		"follow_redirects": true, "bearer_env": true,
		"header_env": true, "query": true,
	}
	for key := range options {
		if !allowedOptions[key] {
			return nil, fmt.Errorf(
				"httpのオプションに対応していません: %s", key)
		}
	}
	timeout := cfg.timeout
	if v, exists := options["timeout"]; exists {
		timeout = toNumber(v)
	}
	if math.IsNaN(timeout) || timeout < 0.1 || timeout > 30 {
		return nil, fmt.Errorf(
			"httpのtimeoutは0.1〜30秒で指定してください。")
	}
	maxBytes := cfg.maxBytes
	if v, exists := options["max_bytes"]; exists {
		maxBytes = int(toNumber(v))
	}
	if maxBytes < 1024 || maxBytes > 1048576 {
		return nil, fmt.Errorf(
			"httpのmax_bytesは1024〜1048576で指定してください。")
	}
	headers := http.Header{}
	headers.Set("User-Agent", "SabaLang/0.37.1")
	headers.Set("Accept", "application/json, text/plain, */*")
	forbidden := map[string]bool{
		"host": true, "content-length": true, "connection": true,
		"transfer-encoding": true, "proxy-authorization": true,
		"proxy-connection": true, "te": true, "trailer": true,
		"upgrade": true, "expect": true,
	}
	setHeader := func(name, value string) error {
		if !httpHeaderNamePattern.MatchString(name) ||
			forbidden[strings.ToLower(name)] {
			return fmt.Errorf("httpヘッダー名が正しくありません: %s", name)
		}
		if len([]rune(value)) > 4096 {
			return fmt.Errorf("httpヘッダー値が長すぎます: %s", name)
		}
		for _, r := range value {
			if unicode.IsControl(r) {
				return fmt.Errorf(
					"httpヘッダー値に制御文字は使えません: %s", name)
			}
		}
		headers.Set(name, value)
		return nil
	}
	if raw := obj(options["headers"]); raw != nil {
		if len(raw) > 20 {
			return nil, fmt.Errorf("httpヘッダーは20件までです。")
		}
		for name, value := range raw {
			if err := setHeader(name, toText(value)); err != nil {
				return nil, err
			}
		}
	}
	if raw, exists := options["bearer_env"]; exists {
		envName := toText(raw)
		if !httpEnvNamePattern.MatchString(envName) {
			return nil, fmt.Errorf(
				"bearer_env の環境変数名が正しくありません。")
		}
		value := os.Getenv(envName)
		if value == "" {
			return nil, fmt.Errorf(
				"環境変数 %s が設定されていません。", envName)
		}
		if err := setHeader("Authorization", "Bearer "+value); err != nil {
			return nil, err
		}
	}
	if raw := obj(options["header_env"]); raw != nil {
		if len(raw) > 5 {
			return nil, fmt.Errorf("header_env は5件までです。")
		}
		for headerName, envValue := range raw {
			envName := toText(envValue)
			if !httpEnvNamePattern.MatchString(envName) {
				return nil, fmt.Errorf(
					"header_env の環境変数名が正しくありません。")
			}
			value := os.Getenv(envName)
			if value == "" {
				return nil, fmt.Errorf(
					"環境変数 %s が設定されていません。", envName)
			}
			if err := setHeader(headerName, value); err != nil {
				return nil, err
			}
		}
	}
	var body []byte
	_, hasJSON := options["json"]
	_, hasBody := options["body"]
	if hasJSON && hasBody {
		return nil, fmt.Errorf("httpのjsonとbodyは同時に指定できません。")
	}
	if hasJSON {
		encoded, err := marshalJSONValue(options["json"])
		if err != nil {
			return nil, fmt.Errorf("httpのjsonを変換できませんでした。")
		}
		body = encoded
		headers.Set("Content-Type", "application/json")
	}
	if hasBody {
		text, ok := options["body"].(string)
		if !ok {
			return nil, fmt.Errorf("httpのbodyは文字列にしてください。")
		}
		body = []byte(text)
	}
	if len(body) > 65536 {
		return nil, fmt.Errorf("httpのリクエスト本文が大きすぎます。")
	}
	if (method == "GET" || method == "HEAD") && len(body) > 0 {
		return nil, fmt.Errorf("%s に本文は付けられません。", method)
	}
	parsed, local, err := cfg.validateURL(rawURL)
	if err != nil {
		return nil, err
	}
	if raw := obj(options["query"]); raw != nil {
		if len(raw) > 20 {
			return nil, fmt.Errorf("httpのqueryは20件までです。")
		}
		query := parsed.Query()
		var keys []string
		for key := range raw {
			keys = append(keys, key)
		}
		sort.Strings(keys)
		for _, key := range keys {
			if raw[key] != nil {
				query.Set(key, toText(raw[key]))
			}
		}
		parsed.RawQuery = query.Encode()
	}
	follow := options["follow_redirects"] == true
	currentURL := parsed
	currentMethod := method
	currentBody := body
	for redirect := 0; ; redirect++ {
		transport := &http.Transport{
			DialContext: ssrfDialer(cfg, local),
			TLSClientConfig: &tls.Config{
				MinVersion: tls.VersionTLS12,
				ServerName: currentURL.Hostname(),
			},
			DisableKeepAlives: true,
		}
		client := &http.Client{
			Transport: transport,
			Timeout:   time.Duration(timeout * float64(time.Second)),
			CheckRedirect: func(req *http.Request,
				via []*http.Request) error {
				return http.ErrUseLastResponse
			},
		}
		var reader io.Reader
		if len(currentBody) > 0 {
			reader = strings.NewReader(string(currentBody))
		}
		req, err := http.NewRequest(currentMethod,
			currentURL.String(), reader)
		if err != nil {
			return nil, fmt.Errorf("httpリクエストを作れませんでした。")
		}
		req.Header = headers.Clone()
		resp, err := client.Do(req)
		if err != nil {
			return nil, fmt.Errorf(
				"http通信に失敗しました（%s）。接続先と許可設定を確認してください。",
				currentURL.Hostname())
		}
		data, readErr := io.ReadAll(
			io.LimitReader(resp.Body, int64(maxBytes)+1))
		resp.Body.Close()
		if readErr != nil {
			return nil, fmt.Errorf("http応答を読めませんでした。")
		}
		if len(data) > maxBytes {
			return nil, fmt.Errorf(
				"http応答が max_bytes %d を超えました。", maxBytes)
		}
		isRedirect := resp.StatusCode == 301 ||
			resp.StatusCode == 302 || resp.StatusCode == 303 ||
			resp.StatusCode == 307 || resp.StatusCode == 308
		if follow && isRedirect &&
			resp.Header.Get("Location") != "" {
			if redirect >= 3 {
				return nil, fmt.Errorf("httpのリダイレクトが多すぎます。")
			}
			next, err := currentURL.Parse(resp.Header.Get("Location"))
			if err != nil {
				return nil, fmt.Errorf(
					"httpのリダイレクト先が正しくありません。")
			}
			validated, nextLocal, err := cfg.validateURL(next.String())
			if err != nil {
				return nil, err
			}
			currentURL = validated
			local = nextLocal
			headers.Del("Authorization")
			headers.Del("Cookie")
			if resp.StatusCode == 303 ||
				((resp.StatusCode == 301 ||
					resp.StatusCode == 302) &&
					currentMethod != "GET" &&
					currentMethod != "HEAD") {
				currentMethod = "GET"
				currentBody = nil
				headers.Del("Content-Type")
			}
			continue
		}
		text := string(data)
		var jsonValue interface{}
		contentType := resp.Header.Get("Content-Type")
		trimmed := strings.TrimSpace(text)
		if strings.Contains(contentType, "json") ||
			strings.HasPrefix(trimmed, "{") ||
			strings.HasPrefix(trimmed, "[") {
			var decoded interface{}
			if json.Unmarshal(data, &decoded) == nil {
				jsonValue = wrapLists(decoded)
			}
		}
		responseHeaders := newOrdered()
		var headerNames []string
		for name := range resp.Header {
			headerNames = append(headerNames, name)
		}
		sort.Strings(headerNames)
		for _, name := range headerNames {
			responseHeaders.set(strings.ToLower(name),
				strings.Join(resp.Header[name], ", "))
		}
		return newOrdered(
			"status", float64(resp.StatusCode),
			"ok", resp.StatusCode >= 200 && resp.StatusCode < 300,
			"headers", responseHeaders, "text", text,
			"json", jsonValue, "url", currentURL.String(),
			"bytes", float64(len(data))), nil
	}
}
