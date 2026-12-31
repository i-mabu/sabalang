// 📌 Go実行系IR v5ホスト境界のテスト
package main

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

// 💡 IR v5のBot宣言付きテストVMを作る
func hostVM(t *testing.T, bot string, body string,
	stores string) *VM {
	t.Helper()
	botJSON := `"name":"t","intents":["guilds"]`
	if bot != "" {
		botJSON += "," + bot
	}
	irJSON := `{"format":"sabalang-ir","version":5,` +
		`"bot":{` + botJSON + `},` +
		`"handlers":[],"commands":[{"name":"test",` +
		`"path":["test"],"options":[],"body":` + body + `}],` +
		`"stores":` + stores + `,"command_groups":[],` +
		`"schedules":[],"modals":[],"context_menus":[],` +
		`"prefix_commands":[],"reminders":[],"histories":[],` +
		`"functions":[]}`
	ir, err := parseIR([]byte(irJSON))
	if err != nil {
		t.Fatal(err)
	}
	vm, err := newVM(ir)
	if err != nil {
		t.Fatal(err)
	}
	return vm
}

// 💡 文字列リテラルの呼び出し式JSON
func callJSON(name string, args string) string {
	return `{"kind":"call","name":"` + name +
		`","args":[` + args + `]}`
}

// 💡 文字列リテラルJSON
func litJSON(value string) string {
	return `{"kind":"literal","value":` +
		strconv.Quote(value) + `}`
}

// 🧪 envは許可名だけ、秘密名と許可外はエラー、dry-runは実環境を読まない
func TestEnvAllowAndSecret(t *testing.T) {
	t.Setenv("SABA_ALLOWED_GUILD_IDS", "real-value")
	t.Setenv("OTHER_NAME", "real-other")
	bot := `"env_allow":["SABA_ALLOWED_GUILD_IDS"],` +
		`"env_override":["SABA_ALLOWED_GUILD_IDS"]`
	body := `[{"op":"log","value":` +
		callJSON("env", litJSON("SABA_ALLOWED_GUILD_IDS")) +
		`}]`
	vm := hostVM(t, bot, body, `[]`)
	if err := runDryRun(vm); err != nil {
		t.Fatal(err)
	}
	out, _ := marshalJSONValue(vm.actions)
	if strings.Contains(string(out), "real-value") {
		t.Errorf("dry-runが実環境を読んでいます: %s", out)
	}
	for _, name := range []string{
		"DISCORD_TOKEN", "OTHER_NAME", "MY_API_KEY",
	} {
		bad := `[{"op":"log","value":` +
			callJSON("env", litJSON(name)) + `}]`
		vm = hostVM(t, bot, bad, `[]`)
		if err := vm.runCommand("test",
			map[string]interface{}{}, testContext()); err == nil {
			t.Errorf("%sを拒否できていません", name)
		}
	}
}

// 🧪 env overrideは共有storeへ入り、env_listへ反映される
func TestEnvOverrideList(t *testing.T) {
	shared := filepath.Join(t.TempDir(), "shared.json")
	t.Setenv("SABA_SHARED_STORE_PATH", shared)
	bot := `"env_allow":["SABA_IDS"],` +
		`"env_override":["SABA_IDS"]`
	body := `[{"op":"expr","value":` +
		callJSON("env_list_add",
			litJSON("SABA_IDS")+`,`+litJSON("123")) + `},` +
		`{"op":"log","value":{"kind":"template","parts":[` +
		callJSON("env_list", litJSON("SABA_IDS")) + `]}}]`
	vm := hostVM(t, bot, body, `[]`)
	out := runTestCommand(t, vm)
	if !strings.Contains(out, `"text":"123"`) {
		t.Errorf("env overrideが反映されていません: %s", out)
	}
	raw, err := os.ReadFile(shared)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(raw), "__env_override__") {
		t.Errorf("共有storeへ保存されていません: %s", raw)
	}
}

// 🧪 httpはdry-runでも許可ホストを検証し決定的200を返す
func TestHTTPDryRunValidation(t *testing.T) {
	bot := `"http_allow_hosts":["api.example.com"],` +
		`"http_timeout":5,"http_max_bytes":262144`
	body := `[{"op":"log","value":{"kind":"template","parts":[` +
		`{"kind":"property","name":"status","target":` +
		callJSON("http_get",
			litJSON("https://api.example.com/status")) +
		`}]}}]`
	vm := hostVM(t, bot, body, `[]`)
	if err := runDryRun(vm); err != nil {
		t.Fatal(err)
	}
	out, _ := marshalJSONValue(vm.actions)
	if !strings.Contains(string(out), `"kind":"host_call"`) ||
		!strings.Contains(string(out), `"text":"200"`) {
		t.Errorf("dry-run httpが違います: %s", out)
	}
	for _, url := range []string{
		"https://evil.example.net/x",
		"http://api.example.com/x",
		"https://127.0.0.1/x",
		"https://api.example.com:8443/x",
	} {
		bad := `[{"op":"expr","value":` +
			callJSON("http_get", litJSON(url)) + `}]`
		vm = hostVM(t, bot, bad, `[]`)
		vm.dryRun = true
		if err := vm.runCommand("test",
			map[string]interface{}{}, testContext()); err == nil {
			t.Errorf("%sを拒否できていません", url)
		}
	}
}

// 🧪 leave_guildはguild_leave宣言がなければエラー
func TestLeaveGuildGate(t *testing.T) {
	body := `[{"op":"action","name":"leave_guild",` +
		`"args":[{"kind":"var","name":"guild"}],` +
		`"options":{}}]`
	vm := hostVM(t, ``, body, `[]`)
	if err := vm.runCommand("test",
		map[string]interface{}{}, testContext()); err == nil {
		t.Fatal("guild_leaveなしで通っています")
	}
	vm = hostVM(t, `"guild_leave":true`, body, `[]`)
	if err := runDryRun(vm); err != nil {
		t.Fatal(err)
	}
	out, _ := marshalJSONValue(vm.actions)
	if !strings.Contains(string(out),
		`"kind":"action","name":"leave_guild"`) {
		t.Errorf("actionが記録されていません: %s", out)
	}
}

// 🧪 has_role/has_permissionは関数・メソッドとも実判定
func TestRolePermissionChecks(t *testing.T) {
	body := `[{"op":"log","value":{"kind":"template","parts":[` +
		callJSON("has_role",
			`{"kind":"var","name":"member"},`+litJSON("r1")) +
		`, "/",` +
		`{"kind":"method","name":"has_permission",` +
		`"target":{"kind":"var","name":"member"},` +
		`"args":[` + litJSON("ban_members") + `]}]}}]`
	vm := hostVM(t, ``, body, `[]`)
	ctx := testContext()
	ctx["member"] = map[string]interface{}{
		"id": "member1", "role_ids": []interface{}{"r1"},
		"permissions": []interface{}{"send_messages"},
	}
	if err := vm.runCommand("test",
		map[string]interface{}{}, ctx); err != nil {
		t.Fatal(err)
	}
	out, _ := marshalJSONValue(vm.actions)
	if !strings.Contains(string(out), `"text":"true/false"`) {
		t.Errorf("ロール/権限判定が違います: %s", out)
	}
}

// 🧪 message_effectのsend戻り値はdry-run-message-N
func TestMessageEffectID(t *testing.T) {
	body := `[{"op":"let","name":"sent","value":` +
		`{"kind":"message_effect","stmt":{"op":"send",` +
		`"channel":{"kind":"var","name":"channel"},` +
		`"value":` + litJSON("hi") + `}}},` +
		`{"op":"log","value":{"kind":"template","parts":[` +
		`{"kind":"property","name":"id","target":` +
		`{"kind":"var","name":"sent"}}]}}]`
	vm := hostVM(t, ``, body, `[]`)
	if err := runDryRun(vm); err != nil {
		t.Fatal(err)
	}
	out, _ := marshalJSONValue(vm.actions)
	if !strings.Contains(string(out),
		`"text":"dry-run-message-1"`) {
		t.Errorf("message_effectのIDが違います: %s", out)
	}
}

// 🧪 sessionとstore_entriesのdry-run戻り値
func TestSessionAndStoreEntries(t *testing.T) {
	body := `[{"op":"expr","value":` +
		callJSON("session_set",
			litJSON("k")+`,`+litJSON("v")) + `},` +
		`{"op":"log","value":{"kind":"template","parts":[` +
		callJSON("session_get", litJSON("k")) + `]}}]`
	vm := hostVM(t, ``, body, `[]`)
	out := runTestCommand(t, vm)
	if !strings.Contains(out, `"text":"v"`) {
		t.Errorf("sessionが違います: %s", out)
	}
}

// 🧪 SQLite storeはPython版と同じ表へ保存し再読込できる
func TestSQLiteStoreRoundTrip(t *testing.T) {
	if !sqliteWritable {
		t.Skip("SQLite書き込みはLinux/macOS・cgo・libsqlite3ありの" +
			"ビルドだけ（読み取りと移行は別テストで確認）")
	}
	dir := t.TempDir()
	main := filepath.Join(dir, "store.db")
	shared := filepath.Join(dir, "shared.db")
	t.Setenv("SABA_IR_STORE_PATH", main)
	t.Setenv("SABA_SHARED_STORE_PATH", shared)
	stores := `[{"scope":"guild","fields":[` +
		`{"name":"counter","has_default":true,"default":0},` +
		`{"name":"shared_note","has_default":true,` +
		`"default":"","shared":true}]}]`
	body := `[{"op":"assign_property",` +
		`"target":{"kind":"var","name":"guild_store"},` +
		`"name":"counter","assign_op":"+=",` +
		`"value":{"kind":"literal","value":1}},` +
		`{"op":"assign_property",` +
		`"target":{"kind":"var","name":"guild_store"},` +
		`"name":"shared_note","assign_op":"=",` +
		`"value":` + litJSON("note") + `},` +
		`{"op":"log","value":{"kind":"template","parts":[` +
		`{"kind":"property","name":"counter","target":` +
		`{"kind":"var","name":"guild_store"}}]}}]`
	for i, want := range []string{
		`"text":"1"`, `"text":"2"`,
	} {
		vm := hostVM(t, ``, body, stores)
		out := runTestCommand(t, vm)
		if !strings.Contains(out, want) {
			t.Errorf("%d回目のSQLite読込が違います: %s",
				i+1, out)
		}
	}
	for _, path := range []string{main, shared} {
		raw, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), "SQLite format 3") {
			t.Errorf("SQLiteファイルではありません: %s", path)
		}
	}
}

// 🧪 実HTTPはallow_localで通信し、bearer値は応答へ出さない
func TestLiveHTTPLocal(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Authorization") == "" {
				t.Error("Authorizationが付いていません")
			}
			w.Header().Set("Content-Type", "application/json")
			_, _ = w.Write([]byte(`{"ok":true}`))
		}))
	defer server.Close()
	host := strings.TrimPrefix(server.URL, "http://")
	t.Setenv("SABA_TEST_BEARER", "test-bearer-value")
	bot := `"http_allow_local":[` + strconv.Quote(host) +
		`],"http_timeout":5,"http_max_bytes":262144`
	body := `[{"op":"log","value":{"kind":"template","parts":[` +
		`{"kind":"property","name":"status","target":` +
		callJSON("http_get", litJSON(server.URL+"/x")+
			`,{"kind":"record","items":[["bearer_env",`+
			litJSON("SABA_TEST_BEARER")+`]]}`) +
		`}]}}]`
	vm := hostVM(t, bot, body, `[]`)
	vm.host = &httpOnlyHost{vm: vm}
	out := runTestCommand(t, vm)
	if !strings.Contains(out, `"text":"200"`) {
		t.Errorf("実HTTPが違います: %s", out)
	}
	if strings.Contains(out, "test-bearer-value") {
		t.Errorf("bearer値が漏れています: %s", out)
	}
}

// 💡 テスト用にhttpだけ実接続するホスト
type httpOnlyHost struct{ vm *VM }

func (h *httpOnlyHost) flushActions() error { return nil }
func (h *httpOnlyHost) executeMessage(
	action *ordered) (interface{}, error) {
	return nil, nil
}
func (h *httpOnlyHost) hostCall(name string,
	args []interface{}, context map[string]interface{},
) (interface{}, bool, error) {
	return nil, false, nil
}
func (h *httpOnlyHost) actionCall(name string,
	args []interface{}, options map[string]interface{},
	payload *ordered,
	context map[string]interface{}) error {
	return nil
}
func (h *httpOnlyHost) httpCall(method string, url string,
	options map[string]interface{}) (interface{}, error) {
	return h.vm.liveHTTP(method, url, options)
}
