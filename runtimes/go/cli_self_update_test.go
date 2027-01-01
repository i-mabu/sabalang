// 📌 単体バイナリ self-update のテスト
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// 🧪 SemVer 解析と大小比較
func TestSelfUpdateVersionCompare(t *testing.T) {
	cases := []struct {
		a, b string
		want int
	}{
		{"0.38.0", "v0.38.0", 0},
		{"0.38.0", "v0.39.0", -1},
		{"1.0.0", "v0.99.9", 1},
		{"1.0.0-alpha.1", "1.0.0-alpha.2", -1},
		{"1.0.0-alpha.1", "1.0.0", -1},
		{"1.0.0-beta.1", "1.0.0-alpha.9", 1},
	}
	for _, tc := range cases {
		got, err := compareSelfUpdateVersions(tc.a, tc.b)
		if err != nil {
			t.Fatalf("%s vs %s: err=%v", tc.a, tc.b, err)
		}
		if got != tc.want {
			t.Fatalf("%s vs %s: got %d want %d", tc.a, tc.b, got, tc.want)
		}
	}
	if _, err := parseSelfUpdateVersion("not-a-version"); err == nil {
		t.Fatal("不正な版番号が通りました")
	}
}

// 🧪 アセット名判定
func TestSelfUpdateAssetName(t *testing.T) {
	got, err := selfUpdateAssetName("linux", "amd64", "go")
	if err != nil || got != "saba-linux-amd64" {
		t.Fatalf("got=%q err=%v", got, err)
	}
	got, err = selfUpdateAssetName("windows", "amd64", "rust")
	if err != nil || got != "saba-rust-windows-amd64.exe" {
		t.Fatalf("got=%q err=%v", got, err)
	}
	if _, err := selfUpdateAssetName("darwin", "amd64", "go"); err == nil {
		t.Fatal("未対応 darwin/amd64 が通りました")
	}
}

// 🧪 SHA256SUMS の完全一致パース
func TestSelfUpdateLookupSHA256(t *testing.T) {
	valid := strings.Repeat("a", 64)
	other := strings.Repeat("b", 64)
	sums := other + "  saba-linux-amd64.bak\n" +
		valid + " *saba-linux-amd64\n"
	got, err := lookupSHA256Sum(sums, "saba-linux-amd64")
	if err != nil || got != valid {
		t.Fatalf("got=%q err=%v", got, err)
	}
	if _, err := lookupSHA256Sum(sums, "saba-darwin-arm64"); err == nil {
		t.Fatal("存在しないアセットが一致しました")
	}
	if _, err := lookupSHA256Sum("zzz  saba-linux-amd64\n", "saba-linux-amd64"); err == nil {
		t.Fatal("不正ハッシュが通りました")
	}
}

// 🧪 HTTPS強制とループバック許可
func TestSelfUpdateValidateBaseURL(t *testing.T) {
	t.Setenv("SABA_UPDATE_ALLOW_HTTP", "")
	if _, err := validateSelfUpdateBaseURL("http://example.com/api", "TEST"); err == nil {
		t.Fatal("http が許可されました")
	}
	if _, err := validateSelfUpdateBaseURL("https://api.github.com/repos/a/b", "TEST"); err != nil {
		t.Fatalf("https が拒否されました: %v", err)
	}
	if _, err := validateSelfUpdateBaseURL("http://127.0.0.1:8080/api", "TEST"); err == nil {
		t.Fatal("明示フラグなしで loopback http が許可されました")
	}
	t.Setenv("SABA_UPDATE_ALLOW_HTTP", "1")
	if _, err := validateSelfUpdateBaseURL("http://127.0.0.1:8080/api", "TEST"); err != nil {
		t.Fatalf("テスト許可後の loopback http が拒否されました: %v", err)
	}
	if _, err := validateSelfUpdateBaseURL("http://example.com/api", "TEST"); err == nil {
		t.Fatal("外部ホストの http が許可されました")
	}
}

// 🧪 Unix原子的差し替えとWindows .old退避
func TestSelfUpdateReplaceBinary(t *testing.T) {
	dir := t.TempDir()
	dest := filepath.Join(dir, "saba")
	stage := filepath.Join(dir, "stage")
	if err := os.WriteFile(dest, []byte("old"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(stage, []byte("new"), 0o755); err != nil {
		t.Fatal(err)
	}
	backup, err := replaceBinaryFileForOS(dest, stage, "linux")
	if err != nil || backup != "" {
		t.Fatalf("linux: backup=%q err=%v", backup, err)
	}
	got, _ := os.ReadFile(dest)
	if string(got) != "new" {
		t.Fatalf("linux dest=%q", got)
	}

	// 💡 Windows退避ロジックの検証
	winDest := filepath.Join(dir, "saba.exe")
	winStage := filepath.Join(dir, "stage.exe")
	if err := os.WriteFile(winDest, []byte("win-old"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(winStage, []byte("win-new"), 0o644); err != nil {
		t.Fatal(err)
	}
	backup, err = replaceBinaryFileForOS(winDest, winStage, "windows")
	if err != nil || backup != winDest+".old" {
		t.Fatalf("windows: backup=%q err=%v", backup, err)
	}
	gotNew, _ := os.ReadFile(winDest)
	gotOld, _ := os.ReadFile(backup)
	if string(gotNew) != "win-new" || string(gotOld) != "win-old" {
		t.Fatalf("windows new=%q old=%q", gotNew, gotOld)
	}
}

// 🧪 モックHTTPサーバーでリリース取得・検証フローを確認
func TestSelfUpdateFetchAndVerify(t *testing.T) {
	payload := []byte("fake-saba-binary")
	sum := sha256.Sum256(payload)
	hexSum := hex.EncodeToString(sum[:])

	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/releases/latest":
			_ = json.NewEncoder(w).Encode(map[string]string{
				"tag_name": "v99.0.0",
				"html_url": "https://example.invalid/releases/v99.0.0",
			})
		case "/download/v99.0.0/SHA256SUMS":
			_, _ = w.Write([]byte(hexSum + "  saba-linux-amd64\n"))
		case "/download/v99.0.0/saba-linux-amd64":
			_, _ = w.Write(payload)
		default:
			http.NotFound(w, r)
		}
	}))
	defer srv.Close()

	t.Setenv("SABA_UPDATE_ALLOW_HTTP", "1")
	t.Setenv("SABA_UPDATE_API_URL", srv.URL+"/releases")
	t.Setenv("SABA_UPDATE_DOWNLOAD_URL", srv.URL+"/download")

	code := cliSelfUpdate([]string{"--check"})
	if code != 0 {
		t.Fatalf("--check exit=%d", code)
	}
	client := newSelfUpdateHTTPClient(srv.Client().Timeout)
	sumsRaw, err := selfUpdateHTTPGet(client, srv.URL+"/download/v99.0.0/SHA256SUMS", "text/plain", selfUpdateMaxSumsBytes)
	if err != nil {
		t.Fatal(err)
	}
	gotHash, err := lookupSHA256Sum(string(sumsRaw), "saba-linux-amd64")
	if err != nil || gotHash != hexSum {
		t.Fatalf("hash=%q err=%v", gotHash, err)
	}
}
