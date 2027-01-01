// 📌 単体バイナリの自己更新（saba self-update）
// 💡 自動でのサイレント上書きはせず、明示実行時だけ差し替える
// 💡 SHA256SUMSで検証し、Unixは原子的rename・Windowsは.old退避を行う
package main

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"time"
)

const (
	selfUpdateDefaultAPIBase      = "https://api.github.com/repos/sabalang/sabalang/releases"
	selfUpdateDefaultDownloadBase = "https://github.com/sabalang/sabalang/releases/download"
	selfUpdateMaxAPIBytes         = 2 * 1024 * 1024
	selfUpdateMaxSumsBytes        = 1 * 1024 * 1024
	selfUpdateMaxBinaryBytes      = 200 * 1024 * 1024
)

var (
	selfUpdateVersionRE = regexp.MustCompile(`^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$`)
	selfUpdateHex64RE   = regexp.MustCompile(`^[0-9a-f]{64}$`)
)

// 💡 SemVer の解析結果
type selfUpdateSemVer struct {
	major int
	minor int
	patch int
	pre   []string
}

func (v selfUpdateSemVer) text() string {
	base := fmt.Sprintf("%d.%d.%d", v.major, v.minor, v.patch)
	if len(v.pre) > 0 {
		return base + "-" + strings.Join(v.pre, ".")
	}
	return base
}

// 💡 版番号を解析・検証する
func parseSelfUpdateVersion(raw string) (selfUpdateSemVer, error) {
	m := selfUpdateVersionRE.FindStringSubmatch(strings.TrimSpace(raw))
	if m == nil {
		return selfUpdateSemVer{}, fmt.Errorf(
			"版番号の形式が不正です: %s（例: v0.1.0）", raw)
	}
	major, err1 := strconv.Atoi(m[1])
	minor, err2 := strconv.Atoi(m[2])
	patch, err3 := strconv.Atoi(m[3])
	if err1 != nil || err2 != nil || err3 != nil {
		return selfUpdateSemVer{}, fmt.Errorf("版番号が範囲外です: %s", raw)
	}
	var pre []string
	if m[4] != "" {
		pre = strings.Split(m[4], ".")
	}
	return selfUpdateSemVer{
		major: major, minor: minor, patch: patch, pre: pre,
	}, nil
}

// 💡 SemVer の大小比較（a < b なら -1、等しければ 0、a > b なら 1）
func compareSelfUpdateVersions(left, right string) (int, error) {
	a, err := parseSelfUpdateVersion(left)
	if err != nil {
		return 0, err
	}
	b, err := parseSelfUpdateVersion(right)
	if err != nil {
		return 0, err
	}
	for _, pair := range [][2]int{
		{a.major, b.major}, {a.minor, b.minor}, {a.patch, b.patch},
	} {
		if pair[0] != pair[1] {
			if pair[0] < pair[1] {
				return -1, nil
			}
			return 1, nil
		}
	}
	if len(a.pre) == 0 && len(b.pre) == 0 {
		return 0, nil
	}
	if len(a.pre) == 0 {
		return 1, nil
	}
	if len(b.pre) == 0 {
		return -1, nil
	}
	limit := len(a.pre)
	if len(b.pre) < limit {
		limit = len(b.pre)
	}
	for i := 0; i < limit; i++ {
		pa, pb := a.pre[i], b.pre[i]
		if pa == pb {
			continue
		}
		na, erra := strconv.Atoi(pa)
		nb, errb := strconv.Atoi(pb)
		if erra == nil && errb == nil {
			if na < nb {
				return -1, nil
			}
			return 1, nil
		}
		if (erra == nil) != (errb == nil) {
			if erra == nil {
				return -1, nil
			}
			return 1, nil
		}
		if pa < pb {
			return -1, nil
		}
		return 1, nil
	}
	if len(a.pre) == len(b.pre) {
		return 0, nil
	}
	if len(a.pre) < len(b.pre) {
		return -1, nil
	}
	return 1, nil
}

// 💡 OS/ARCHと実行系から配布アセット名を返す
func selfUpdateAssetName(goos, goarch, kind string) (string, error) {
	if kind != "go" && kind != "rust" {
		return "", fmt.Errorf("--runtime は go または rust を指定してください。")
	}
	ext := ""
	switch goos {
	case "linux":
		if goarch != "amd64" && goarch != "arm64" {
			return "", fmt.Errorf(
				"このCPU（%s/%s）向けの単体バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。",
				goos, goarch)
		}
	case "darwin":
		if goarch != "arm64" {
			return "", fmt.Errorf(
				"この環境（%s/%s）向けの配布バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。",
				goos, goarch)
		}
	case "windows":
		if goarch != "amd64" {
			return "", fmt.Errorf(
				"この環境（%s/%s）向けの配布バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。",
				goos, goarch)
		}
		ext = ".exe"
	default:
		return "", fmt.Errorf(
			"このOS（%s/%s）向けの配布バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。",
			goos, goarch)
	}
	prefix := "saba-"
	if kind == "rust" {
		prefix = "saba-rust-"
	}
	return prefix + goos + "-" + goarch + ext, nil
}

// 💡 更新用URLのスキーム安全確認（通常は HTTPS 必須）
func validateSelfUpdateBaseURL(raw, envName string) (string, error) {
	cleaned := strings.TrimRight(strings.TrimSpace(raw), "/")
	parsed, err := url.Parse(cleaned)
	if err != nil || parsed.Host == "" {
		return "", fmt.Errorf("%s のURLが不正です。", envName)
	}
	host := strings.ToLower(parsed.Hostname())
	allowHTTP := os.Getenv("SABA_UPDATE_ALLOW_HTTP") == "1"
	isLoopback := host == "127.0.0.1" || host == "localhost" || host == "::1"
	if parsed.Scheme == "https" {
		return cleaned, nil
	}
	if parsed.Scheme == "http" && allowHTTP && isLoopback {
		return cleaned, nil
	}
	return "", fmt.Errorf("%s には HTTPS URL を指定してください。", envName)
}

// 💡 リダイレクト先も含めて HTTPS を確認する HTTP クライアント
func newSelfUpdateHTTPClient(timeout time.Duration) *http.Client {
	allowHTTP := os.Getenv("SABA_UPDATE_ALLOW_HTTP") == "1"
	return &http.Client{
		Timeout: timeout,
		CheckRedirect: func(req *http.Request, via []*http.Request) error {
			if len(via) >= 5 {
				return errors.New("リダイレクト回数が上限を超えました。")
			}
			host := strings.ToLower(req.URL.Hostname())
			isLoopback := host == "127.0.0.1" || host == "localhost" || host == "::1"
			if req.URL.Scheme == "https" {
				return nil
			}
			if req.URL.Scheme == "http" && allowHTTP && isLoopback {
				return nil
			}
			return errors.New("HTTPS 以外へのリダイレクトは拒否しました。")
		},
	}
}

// 💡 上限付きで URL の内容を取得する
func selfUpdateHTTPGet(client *http.Client, targetURL string, accept string, maxBytes int64) ([]byte, error) {
	req, err := http.NewRequest(http.MethodGet, targetURL, nil)
	if err != nil {
		return nil, fmt.Errorf("リクエストの作成に失敗しました: %w", err)
	}
	req.Header.Set("User-Agent", "sabalang/"+sabaVersion+" self-update")
	if accept != "" {
		req.Header.Set("Accept", accept)
	}
	resp, err := client.Do(req)
	if err != nil {
		return nil, fmt.Errorf("取得先へ接続できませんでした: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode == http.StatusForbidden || resp.StatusCode == http.StatusTooManyRequests {
		return nil, errors.New("取得先の回数制限に達しました。少し時間を置いてから再実行してください。")
	}
	if resp.StatusCode == http.StatusNotFound {
		return nil, fmt.Errorf("対象ファイルまたはリリースが見つかりませんでした: %s", targetURL)
	}
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return nil, fmt.Errorf("取得に失敗しました（HTTP %d）。", resp.StatusCode)
	}
	body, err := io.ReadAll(io.LimitReader(resp.Body, maxBytes+1))
	if err != nil {
		return nil, fmt.Errorf("応答の読み込みに失敗しました: %w", err)
	}
	if int64(len(body)) > maxBytes {
		return nil, fmt.Errorf("取得ファイルのサイズが上限（%d バイト）を超えています。", maxBytes)
	}
	return body, nil
}

// 💡 GitHub Releases API のレスポンス抜粋
type selfUpdateReleaseInfo struct {
	TagName string `json:"tag_name"`
	HTMLURL string `json:"html_url"`
}

// 💡 リリース情報（タグとURL）を取得する
func fetchSelfUpdateRelease(client *http.Client, apiBase, targetVersion string) (selfUpdateReleaseInfo, error) {
	endpoint := apiBase + "/latest"
	if targetVersion != "" {
		parsed, err := parseSelfUpdateVersion(targetVersion)
		if err != nil {
			return selfUpdateReleaseInfo{}, err
		}
		endpoint = apiBase + "/tags/v" + parsed.text()
	}
	raw, err := selfUpdateHTTPGet(client, endpoint, "application/vnd.github+json", selfUpdateMaxAPIBytes)
	if err != nil {
		return selfUpdateReleaseInfo{}, err
	}
	var info selfUpdateReleaseInfo
	if err := json.Unmarshal(raw, &info); err != nil {
		return selfUpdateReleaseInfo{}, errors.New("リリース情報のJSONを解釈できませんでした。")
	}
	if strings.TrimSpace(info.TagName) == "" {
		return selfUpdateReleaseInfo{}, errors.New("リリース情報に tag_name がありません。")
	}
	if _, err := parseSelfUpdateVersion(info.TagName); err != nil {
		return selfUpdateReleaseInfo{}, err
	}
	return info, nil
}

// 💡 SHA256SUMS からアセット名と完全一致するハッシュを取り出す
func lookupSHA256Sum(sumsText, asset string) (string, error) {
	scanner := bufio.NewScanner(strings.NewReader(sumsText))
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if line == "" {
			continue
		}
		fields := strings.Fields(line)
		if len(fields) < 2 {
			continue
		}
		hash := strings.ToLower(fields[0])
		name := strings.TrimPrefix(fields[1], "*")
		if name != asset {
			continue
		}
		if !selfUpdateHex64RE.MatchString(hash) {
			return "", fmt.Errorf("SHA256SUMS のハッシュ形式が不正です: %s", asset)
		}
		return hash, nil
	}
	return "", fmt.Errorf("SHA256SUMS に %s の記載がありません。", asset)
}

// 💡 SHA-256 ダイジェストを小文字hexで返す
func sha256Hex(data []byte) string {
	sum := sha256.Sum256(data)
	return hex.EncodeToString(sum[:])
}

// 💡 バイナリを差し替える（Unix: 原子的rename、Windows: .old退避＋ロールバック）
func replaceBinaryFileForOS(destPath, stagePath, goos string) (backupPath string, err error) {
	if goos == "windows" {
		oldPath := destPath + ".old"
		// 💡 前回更新時の古い .old が残っていれば先に削除を試みる
		_ = os.Remove(oldPath)
		if _, statErr := os.Stat(destPath); statErr == nil {
			if renameErr := os.Rename(destPath, oldPath); renameErr != nil {
				return "", fmt.Errorf("旧バイナリの退避に失敗しました（%s）: %w", oldPath, renameErr)
			}
			if renameErr := os.Rename(stagePath, destPath); renameErr != nil {
				// 💡 差し替え失敗時は旧バイナリを元に戻す
				_ = os.Rename(oldPath, destPath)
				return "", fmt.Errorf("新バイナリの配置に失敗しました（旧バイナリへ復元済み）: %w", renameErr)
			}
			return oldPath, nil
		}
		if renameErr := os.Rename(stagePath, destPath); renameErr != nil {
			return "", fmt.Errorf("新バイナリの配置に失敗しました: %w", renameErr)
		}
		return "", nil
	}
	if renameErr := os.Rename(stagePath, destPath); renameErr != nil {
		return "", fmt.Errorf("新バイナリの配置に失敗しました: %w", renameErr)
	}
	return "", nil
}

// 💡 self-update の引数解析結果
type selfUpdateOptions struct {
	checkOnly     bool
	targetVersion string
	runtimeKind   string
}

func parseSelfUpdateArgs(args []string) (selfUpdateOptions, error) {
	opts := selfUpdateOptions{runtimeKind: "go"}
	for i := 0; i < len(args); i++ {
		arg := args[i]
		switch {
		case arg == "--check":
			opts.checkOnly = true
		case arg == "--version" && i+1 < len(args):
			opts.targetVersion = args[i+1]
			i++
		case strings.HasPrefix(arg, "--version="):
			opts.targetVersion = strings.TrimPrefix(arg, "--version=")
		case arg == "--runtime" && i+1 < len(args):
			opts.runtimeKind = args[i+1]
			i++
		case strings.HasPrefix(arg, "--runtime="):
			opts.runtimeKind = strings.TrimPrefix(arg, "--runtime=")
		case arg == "--help" || arg == "-h":
			return opts, errors.New("help")
		default:
			return opts, fmt.Errorf("知らない引数です: %s", arg)
		}
	}
	if opts.runtimeKind != "go" && opts.runtimeKind != "rust" {
		return opts, errors.New("--runtime は go または rust を指定してください。")
	}
	if opts.targetVersion != "" {
		if _, err := parseSelfUpdateVersion(opts.targetVersion); err != nil {
			return opts, err
		}
	}
	return opts, nil
}

// 📌 self-update サブコマンドの入口
func cliSelfUpdate(args []string) int {
	opts, err := parseSelfUpdateArgs(args)
	if err != nil {
		if err.Error() == "help" {
			fmt.Println("使い方: saba self-update [--check] [--version <vX.Y.Z>] [--runtime go|rust]")
			fmt.Println()
			fmt.Println("GitHub Releases の SHA256SUMS を検証して単体バイナリを更新します。")
			fmt.Println("自動でのサイレント上書きは行いません。")
			return 0
		}
		fmt.Fprintln(os.Stderr, "エラー:", err)
		fmt.Fprintln(os.Stderr, "使い方: saba self-update [--check] [--version <vX.Y.Z>] [--runtime go|rust]")
		return 2
	}

	asset, err := selfUpdateAssetName(runtime.GOOS, runtime.GOARCH, opts.runtimeKind)
	if err != nil {
		return cliError(err)
	}

	apiRaw := os.Getenv("SABA_UPDATE_API_URL")
	if apiRaw == "" {
		apiRaw = selfUpdateDefaultAPIBase
	}
	apiBase, err := validateSelfUpdateBaseURL(apiRaw, "SABA_UPDATE_API_URL")
	if err != nil {
		return cliError(err)
	}
	dlRaw := os.Getenv("SABA_UPDATE_DOWNLOAD_URL")
	if dlRaw == "" {
		dlRaw = selfUpdateDefaultDownloadBase
	}
	downloadBase, err := validateSelfUpdateBaseURL(dlRaw, "SABA_UPDATE_DOWNLOAD_URL")
	if err != nil {
		return cliError(err)
	}

	client := newSelfUpdateHTTPClient(60 * time.Second)
	release, err := fetchSelfUpdateRelease(client, apiBase, opts.targetVersion)
	if err != nil {
		return cliError(err)
	}
	parsedTarget, _ := parseSelfUpdateVersion(release.TagName)
	targetTag := "v" + parsedTarget.text()
	order, err := compareSelfUpdateVersions(sabaVersion, targetTag)
	if err != nil {
		return cliError(err)
	}

	fmt.Printf("現在の版: v%s（Go単体バイナリ）\n", sabaVersion)
	fmt.Printf("対象の版: %s（実行系: %s / アセット: %s）\n", targetTag, opts.runtimeKind, asset)
	if release.HTMLURL != "" {
		fmt.Printf("リリース: %s\n", release.HTMLURL)
	}

	switchingRuntime := opts.runtimeKind != "go"
	if order == 0 && !switchingRuntime {
		fmt.Println("最新です。更新の必要はありません。")
		return 0
	}
	if order > 0 && opts.targetVersion == "" && !switchingRuntime {
		fmt.Println("現在の版はリリース版より新しい状態です。更新の必要はありません。")
		return 0
	}
	if opts.checkOnly {
		if switchingRuntime {
			fmt.Printf("%s版 %s へ切り替えるには次を実行してください:\n", opts.runtimeKind, targetTag)
			fmt.Printf("  saba self-update --runtime %s --version %s\n", opts.runtimeKind, targetTag)
		} else if order < 0 {
			fmt.Printf("新しい版（%s）があります。更新するには次を実行してください:\n", targetTag)
			fmt.Println("  saba self-update")
		} else {
			fmt.Printf("指定した版（%s）へ変更するには次を実行してください:\n", targetTag)
			fmt.Printf("  saba self-update --version %s\n", targetTag)
		}
		return 0
	}

	exePath, err := os.Executable()
	if err != nil {
		return cliError(fmt.Errorf("実行ファイルの場所を取得できませんでした: %w", err))
	}
	if resolved, evalErr := filepath.EvalSymlinks(exePath); evalErr == nil {
		exePath = resolved
	}
	exeDir := filepath.Dir(exePath)

	// 💡 更新前にSHA256SUMSを取得して検証ハッシュを確定する
	releaseDownloadPrefix := downloadBase + "/" + targetTag
	sumsBytes, err := selfUpdateHTTPGet(client, releaseDownloadPrefix+"/SHA256SUMS", "text/plain", selfUpdateMaxSumsBytes)
	if err != nil {
		return cliError(err)
	}
	expectedHash, err := lookupSHA256Sum(string(sumsBytes), asset)
	if err != nil {
		return cliError(err)
	}

	fmt.Printf("ダウンロード中: %s\n", asset)
	binaryBytes, err := selfUpdateHTTPGet(client, releaseDownloadPrefix+"/"+asset, "application/octet-stream", selfUpdateMaxBinaryBytes)
	if err != nil {
		return cliError(err)
	}
	actualHash := sha256Hex(binaryBytes)
	if actualHash != expectedHash {
		return cliError(fmt.Errorf(
			"SHA-256 が一致しません（期待: %s / 実際: %s）。更新を中止しました。",
			expectedHash, actualHash))
	}
	fmt.Printf("SHA-256 検証OK: %s\n", asset)

	// 💡 同一ディレクトリへ一時ファイルを作成し、原子的差し替えに備える
	stageFile, err := os.CreateTemp(exeDir, ".saba-update-*")
	if err != nil {
		return cliError(fmt.Errorf(
			"更新先フォルダへ書き込めません（%s）。権限を確認するか、install.sh / install.ps1 で導入し直してください: %w",
			exeDir, err))
	}
	stagePath := stageFile.Name()
	cleanupStage := true
	defer func() {
		if cleanupStage {
			_ = os.Remove(stagePath)
		}
	}()

	if _, err := stageFile.Write(binaryBytes); err != nil {
		_ = stageFile.Close()
		return cliError(fmt.Errorf("一時ファイルへの書き込みに失敗しました: %w", err))
	}
	if err := stageFile.Close(); err != nil {
		return cliError(fmt.Errorf("一時ファイルを閉じられませんでした: %w", err))
	}
	if runtime.GOOS != "windows" {
		if err := os.Chmod(stagePath, 0o755); err != nil {
			return cliError(fmt.Errorf("実行権限の付与に失敗しました: %w", err))
		}
	}

	backupPath, err := replaceBinaryFileForOS(exePath, stagePath, runtime.GOOS)
	if err != nil {
		return cliError(err)
	}
	cleanupStage = false

	fmt.Printf("更新しました: %s（%s / %s版）\n", exePath, targetTag, opts.runtimeKind)
	if backupPath != "" {
		fmt.Printf("旧バイナリを %s へ退避しました（不要になったら削除できます）。\n", backupPath)
	}
	fmt.Println("再接続の前に saba check bot.saba と saba test . を通してください。")
	return 0
}
