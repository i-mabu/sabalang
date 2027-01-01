#!/bin/sh
# 📌 SabaLang 単体バイナリ 1行インストーラー（macOS / Linux）
# 💡 SHA256SUMSを検証してから配置し、明示しない限りPATH追記も行う
# 💡 Go版（既定）とRust版を --runtime または SABA_RUNTIME で選べる
set -eu

REPO="sabalang/sabalang"
RUNTIME="${SABA_RUNTIME:-go}"
VERSION="${SABA_VERSION:-latest}"
INSTALL_DIR="${SABA_INSTALL_DIR:-$HOME/.local/bin}"
NO_MODIFY_PATH="${SABA_NO_MODIFY_PATH:-0}"
DRY_RUN=0
BASE_URL="${SABA_RELEASE_BASE_URL:-https://github.com/$REPO/releases}"
ALLOW_HTTP="${SABA_ALLOW_INSECURE_HTTP:-0}"

# 💡 使い方を表示する
usage() {
  cat <<'EOF'
使い方: install.sh [オプション]

SabaLang 単体バイナリ（saba）を GitHub Releases から取得し、
SHA256SUMS を検証してインストールします。

オプション:
  --runtime <go|rust>     導入する実行系（既定: go / 環境変数 SABA_RUNTIME）
  --version <vX.Y.Z|latest>
                          導入する版（既定: latest / 環境変数 SABA_VERSION）
  --install-dir <dir>     配置先ディレクトリ（既定: ~/.local/bin / SABA_INSTALL_DIR）
  --no-modify-path        シェル設定ファイルへ PATH を追記しない
  --dry-run               ダウンロード・配置せず実行予定だけ表示する
  -h, --help              このヘルプを表示する

例:
  curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh
  curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh -s -- --runtime rust
  curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh -s -- --version vX.Y.Z
EOF
}

# 💡 エラー表示して終了する
die() {
  printf 'エラー: %s\n' "$1" >&2
  exit 1
}

# 💡 引数解析
while [ "$#" -gt 0 ]; do
  case "$1" in
    --runtime)
      [ "$#" -ge 2 ] || die "--runtime には go または rust を指定してください。"
      RUNTIME="$2"
      shift 2
      ;;
    --runtime=*)
      RUNTIME="${1#--runtime=}"
      shift
      ;;
    --version)
      [ "$#" -ge 2 ] || die "--version には版番号または latest を指定してください。"
      VERSION="$2"
      shift 2
      ;;
    --version=*)
      VERSION="${1#--version=}"
      shift
      ;;
    --install-dir)
      [ "$#" -ge 2 ] || die "--install-dir にはディレクトリを指定してください。"
      INSTALL_DIR="$2"
      shift 2
      ;;
    --install-dir=*)
      INSTALL_DIR="${1#--install-dir=}"
      shift
      ;;
    --no-modify-path)
      NO_MODIFY_PATH=1
      shift
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      die "知らないオプションです: $1（--help で使い方を確認できます）"
      ;;
  esac
done

# 💡 実行系の妥当性確認
case "$RUNTIME" in
  go|rust) ;;
  *)
    die "--runtime は go または rust を指定してください（指定値: ${RUNTIME}）。"
    ;;
esac

# 💡 ベースURLの安全確認（通常は HTTPS 必須）
case "$BASE_URL" in
  https://*) ;;
  http://127.0.0.1*|http://localhost*|http://\[::1\]*)
    [ "$ALLOW_HTTP" = "1" ] || die "HTTP のリリースURLは許可されていません（HTTPS を使ってください）。"
    ;;
  *)
    die "SABA_RELEASE_BASE_URL には HTTPS URL を指定してください。"
    ;;
esac
BASE_URL="${BASE_URL%/}"

# 💡 版番号の正規化と妥当性確認
if [ "$VERSION" != "latest" ]; then
  case "$VERSION" in
    v*) ;;
    *) VERSION="v$VERSION" ;;
  esac
  case "$VERSION" in
    *[!0-9A-Za-z._-]*)
      die "版番号の形式が不正です: ${VERSION}（例: v0.1.0 または latest）"
      ;;
  esac
  printf '%s\n' "$VERSION" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.]+)?$' || \
    die "版番号の形式が不正です: ${VERSION}（例: v0.1.0 または latest）"
fi

# 💡 OSとCPUアーキテクチャの判定
OS_RAW="$(uname -s)"
ARCH_RAW="$(uname -m)"
case "$OS_RAW" in
  Linux) OS_NAME="linux" ;;
  Darwin) OS_NAME="darwin" ;;
  *)
    die "このOS（${OS_RAW}）は install.sh に対応していません。Windows は install.ps1、その他は pipx install \"sabalang[discord]\" を使ってください。"
    ;;
esac

case "$ARCH_RAW" in
  x86_64|amd64) ARCH_NAME="amd64" ;;
  aarch64|arm64) ARCH_NAME="arm64" ;;
  *)
    die "このCPU（${ARCH_RAW}）向けの単体バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。"
    ;;
esac

if [ "$OS_NAME" = "darwin" ] && [ "$ARCH_NAME" = "amd64" ]; then
  die "Intel Mac（darwin/amd64）向けの配布バイナリはありません。pipx install \"sabalang[discord]\" を使ってください。"
fi

# 💡 アセット名とダウンロードURLの決定
if [ "$RUNTIME" = "rust" ]; then
  ASSET="saba-rust-$OS_NAME-$ARCH_NAME"
else
  ASSET="saba-$OS_NAME-$ARCH_NAME"
fi

if [ "$VERSION" = "latest" ]; then
  RELEASE_PREFIX="$BASE_URL/latest/download"
else
  RELEASE_PREFIX="$BASE_URL/download/$VERSION"
fi
ASSET_URL="$RELEASE_PREFIX/$ASSET"
SUMS_URL="$RELEASE_PREFIX/SHA256SUMS"
DEST="$INSTALL_DIR/saba"

if [ "$DRY_RUN" = "1" ]; then
  printf 'dry-run: ダウンロードや配置は行いません。\n'
  printf '  実行系: %s\n' "$RUNTIME"
  printf '  対象版: %s\n' "$VERSION"
  printf '  アセット: %s\n' "$ASSET"
  printf '  取得元: %s\n' "$ASSET_URL"
  printf '  検証ファイル: %s\n' "$SUMS_URL"
  printf '  配置先: %s\n' "$DEST"
  exit 0
fi

# 💡 ダウンロード道具の検出
fetch_file() {
  src="$1"
  out="$2"
  if command -v curl >/dev/null 2>&1; then
    case "$src" in
      https://*) curl -fsSL --proto '=https' --tlsv1.2 -o "$out" "$src" ;;
      *) curl -fsSL -o "$out" "$src" ;;
    esac
  elif command -v wget >/dev/null 2>&1; then
    case "$src" in
      https://*) wget -q --https-only -O "$out" "$src" ;;
      *) wget -q -O "$out" "$src" ;;
    esac
  else
    die "curl または wget が必要です。"
  fi
}

# 💡 SHA-256 計算道具の検出
calc_sha256() {
  target="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$target" | awk '{print tolower($1)}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$target" | awk '{print tolower($1)}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$target" | awk '{print tolower($NF)}'
  else
    die "SHA-256 検証には sha256sum、shasum、または openssl が必要です。"
  fi
}

TMP_DIR="$(mktemp -d)"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT INT TERM

SUMS_FILE="$TMP_DIR/SHA256SUMS"
BIN_FILE="$TMP_DIR/$ASSET"

printf 'SabaLang（%s版 / %s）を取得しています...\n' "$RUNTIME" "$VERSION"
fetch_file "$SUMS_URL" "$SUMS_FILE" || die "SHA256SUMS を取得できませんでした: $SUMS_URL"

# 💡 対象アセット名と完全一致する行だけを抽出する
EXPECTED_HASH="$(awk -v asset="$ASSET" '
  NF >= 2 {
    name = $2
    sub(/^\*/, "", name)
    if (name == asset) {
      print tolower($1)
      exit
    }
  }
' "$SUMS_FILE")"

[ -n "$EXPECTED_HASH" ] || die "SHA256SUMS に $ASSET の記載がありません。"
printf '%s\n' "$EXPECTED_HASH" | grep -Eq '^[0-9a-f]{64}$' || \
  die "SHA256SUMS のハッシュ形式が不正です。"

fetch_file "$ASSET_URL" "$BIN_FILE" || die "バイナリを取得できませんでした: $ASSET_URL"

ACTUAL_HASH="$(calc_sha256 "$BIN_FILE")"
if [ "$ACTUAL_HASH" != "$EXPECTED_HASH" ]; then
  die "SHA-256 が一致しません（期待: ${EXPECTED_HASH} / 実際: ${ACTUAL_HASH}）。配置を中止しました。"
fi
printf 'SHA-256 検証OK: %s\n' "$ASSET"

# 💡 配置先ディレクトリを作成し、同一ディレクトリ一時ファイルで原子的配置する
mkdir -p "$INSTALL_DIR" || die "配置先ディレクトリを作成できませんでした: $INSTALL_DIR"
STAGE_FILE="$INSTALL_DIR/.saba.install.$$"
cp "$BIN_FILE" "$STAGE_FILE" || die "バイナリのコピーに失敗しました: $STAGE_FILE"
chmod 755 "$STAGE_FILE" || {
  rm -f "$STAGE_FILE"
  die "実行権限の付与に失敗しました: $STAGE_FILE"
}
mv -f "$STAGE_FILE" "$DEST" || {
  rm -f "$STAGE_FILE"
  die "バイナリの配置に失敗しました: $DEST"
}

printf '配置しました: %s\n' "$DEST"

# 💡 動作確認
if VERSION_OUT="$("$DEST" --version 2>&1)"; then
  printf '動作確認: %s\n' "$VERSION_OUT"
else
  printf '警告: 導入後の --version 確認に失敗しました: %s\n' "$VERSION_OUT" >&2
fi

# 💡 PATH設定（既に通っている場合は何もしない）
in_path() {
  case ":$PATH:" in
    *":$1:"*) return 0 ;;
    *) return 1 ;;
  esac
}

if ! in_path "$INSTALL_DIR"; then
  EXPORT_LINE="export PATH=\"$INSTALL_DIR:\$PATH\""
  if [ "$NO_MODIFY_PATH" = "1" ]; then
    printf '\nPATH に %s が含まれていません。\n' "$INSTALL_DIR"
    printf '次の行をシェル設定ファイルへ追加してください:\n  %s\n' "$EXPORT_LINE"
  else
    SHELL_NAME="$(basename "${SHELL:-sh}")"
    RC_FILE=""
    case "$SHELL_NAME" in
      zsh) RC_FILE="$HOME/.zshrc" ;;
      bash)
        if [ "$OS_NAME" = "darwin" ] && [ -f "$HOME/.bash_profile" ]; then
          RC_FILE="$HOME/.bash_profile"
        else
          RC_FILE="$HOME/.bashrc"
        fi
        ;;
      *) RC_FILE="$HOME/.profile" ;;
    esac

    if [ -f "$RC_FILE" ] && grep -F "$INSTALL_DIR" "$RC_FILE" >/dev/null 2>&1; then
      printf '\nPATH 設定は既に %s に含まれています。\n' "$RC_FILE"
    else
      printf '\n# SabaLang\n%s\n' "$EXPORT_LINE" >> "$RC_FILE"
      printf '\n%s に PATH 設定を追記しました。\n' "$RC_FILE"
    fi
    printf '現在のシェルへすぐ反映するには次を実行してください:\n  %s\n' "$EXPORT_LINE"
  fi
fi

printf '\n今後の更新確認は次を実行してください:\n  saba self-update --check\n'
