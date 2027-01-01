![SabaLang バナー：紺色の波を泳ぐ鯖とチャット吹き出し](assets/sabalang-banner.jpg)

# 🐟 SabaLang

[日本語](README.md) | [English](README.en.md)

公式サイト: https://sabalang.vercel.app

Discordbot専用言語。拡張子は `.saba`、コマンドは `saba` です。
詳しい仕様は `docs/` の日本語マニュアル（正本）へ分け、このページは導入と最小例の入口にしています。英語版（[README.en.md](README.en.md)）と細部で食い違う場合は、日本語マニュアルと [ARCHITECTURE.md](ARCHITECTURE.md) を優先してください。

| 項目 | 内容 |
|---|---|
| バージョン | v0.38.0（最新リリース） |
| 状態 | ベータ版 |
| 実装 | Python 3.11+、Go／Rust単体バイナリ |
| 配布 | GitHub Releases（単体バイナリ・`SHA256SUMS`）、PyPI |
| 対応範囲 | 140件中 133件対応（意図的非対応 7件） |
| ライセンス | MIT |

## 主な機能

| 分野 | できること |
|---|---|
| コマンド・イベント | `on message` 等のイベント、スラッシュ／プレフィックスコマンド、コンテキストメニュー、オートコンプリート |
| 画面部品・メッセージ | ボタン・選択メニュー・モーダル（永続・連打ロック）、Embed、Components V2、投票、スレッド・フォーラム、リアクション |
| サーバー管理 | メンバー・ロール・チャンネル・権限上書き、AutoMod、監査ログ、招待、Webhook、スケジュールイベント |
| 保存・定期実行 | SQLite store、Bot間共有store、定時実行（`schedule`）、リマインダー |
| 音声・メディア | VC参加・再生・読み上げ、明示opt-inの録音・文字起こし、画像生成・加工・合成・額縁生成、添付送受信 |
| 安全側の既定値 | トークンは環境変数のみ、メンション無効が既定、危険操作は権限宣言必須、外部HTTPは許可ホスト明示制（[詳細](docs/reference.ja.md#安全側の既定値)） |
| オフライン検証 | `saba check` / `saba run --dry-run` / `saba test`（接続なし・偽Discord） |

構文は英語、エラーメッセージは日本語（行番号付き）です。intent・権限・オプション型・イベント名・宣言名などの打ち間違いでは、近い候補を最大3件まで「もしかして ○○ ですか」と提示します。サンプルは全25件で、[examples/README.md](examples/README.md) の目的別コースと用途別索引から探せます。

## まずここから

| 順番 | やること | リンク |
|---|---|---|
| 1 | 導入し、`saba new`・`saba check`・`saba test`・`saba doctor` を通す | [はじめに（最短手順）](GETTING_STARTED.md) |
| 2 | Discord側を準備し、テスト用サーバーで `/ping` を確認する | [GETTING_STARTED.md](GETTING_STARTED.md) |
| 3 | 読む順番に沿ってサンプルを選び、作りたいものに合わせて読む | [サンプル索引](examples/README.md) |
| 4 | 使いたい構文やコマンドだけ拾い読みする | [構文とコマンド](docs/syntax.ja.md) |
| 5 | 動かないときの原因別対処を見る | [つまずき対処](TROUBLESHOOTING.md) |

## インストール

### どの方法を選ぶか

| 方法 | 必要なもの | おすすめの用途 | 更新方法 |
|---|---|---|---|
| **1行インストーラー（単体バイナリ）** | なし（Python不要） | すぐ試したい・Go/Rust版を手軽に入れたい | `saba self-update` |
| **手動ダウンロード（単体バイナリ）** | なし（Python不要） | 固定版やオフライン環境へ配置したい | `saba self-update` |
| **Python版（`pipx` / `uv`）** | Python 3.11+ | 正式実装のPython版を使いたい | `pipx upgrade sabalang` / `uv tool upgrade sabalang` |
| **Homebrew / Scoop 定義** | なし（テンプレート生成） | 将来のtap/bucket公開やローカル検証 | [packaging/README.md](packaging/README.md) |

### 1行インストーラー（おすすめ・単体バイナリ）

GitHub Releases から `SHA256SUMS` を検証したうえで、`saba` を配置して PATH 設定を行います（既定は Go版）。

macOS（Apple Silicon）／Linux（amd64 / arm64）:

```bash
# Go版（既定）
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh

# Rust版へ切り替え・新規導入
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh -s -- --runtime rust
```

Windows（PowerShell、amd64）:

```powershell
# Go版（既定）
irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex

# Rust版へ切り替え・新規導入
$env:SABA_RUNTIME = "rust"; irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex
```

| オプション（`install.sh`） | オプション（`install.ps1`） | 環境変数 | 内容 |
|---|---|---|---|
| `--runtime go\|rust` | `-Runtime go\|rust` | `SABA_RUNTIME` | Go版（既定）またはRust版を選択 |
| `--version <vX.Y.Z\|latest>` | `-Version <vX.Y.Z\|latest>` | `SABA_VERSION` | 導入する版を指定（既定: `latest`） |
| `--install-dir <dir>` | `-InstallDir <dir>` | `SABA_INSTALL_DIR` | 配置先ディレクトリを変更 |
| `--no-modify-path` | `-NoModifyPath` | `SABA_NO_MODIFY_PATH=1` | PATH設定の自動追記をスキップ |
| `--dry-run` | `-DryRun` | — | ダウンロードや配置をせず予定のみ表示 |

### 単体バイナリの対応環境・特徴

| 項目 | Go版（`saba-<os>-<arch>`） | Rust版（`saba-rust-<os>-<arch>`） |
|---|---|---|
| 配布環境 | `linux-amd64` / `linux-arm64` / `windows-amd64.exe` / `darwin-arm64` | 同左（4環境） |
| 実行に必要な環境 | なし（静的リンク・標準ライブラリのみ） | なし（単一バイナリ） |
| IR一致 | Python版・Rust版とバイト一致 | Python版・Go版とバイト一致 |
| SQLite書き込み | 配布版（cgo無効）は読み取りと `migrate-store` 移行のみ（書き込みは明示エラー） | システムの `libsqlite3`（Windowsは `winsqlite3.dll`）経由で対応 |
| 音声サイドカー（VC・DAVE） | localhost限定・bearer必須（映像操作は明示エラー） | DAVEコア（MLS・暗号化・op 21〜31）と映像送信（`start_video` / `stop_video`）を配線済み（実Discord未確認） |
| メディア実処理 | 基本対応 | PNG/BMP/GIF/JPEG/WebP自前コーデック、アニメーション保持、漢字・絵文字埋め込みフォント |

<details>
<summary>SQLite・Rust版音声／映像の補足</summary>

- 既存SQLite DBは書き込み前に整合性検査（`integrity_check`）を行い、壊れていれば上書きせず止めます。スキーマ変更時は `<DB>.bak-YYYYMMDD-HHMMSS` を退避し、取引で更新します。純Go/Rustの独自SQLite writerは共有store破損の恐れがあるため意図的に実装していません。Go版でSQLite書き込みを行う場合はLinux/macOS・cgo有効・`libsqlite3` ありで自前ビルドするか、Rust単体バイナリかPython版を使ってください。
- Rust版音声サイドカーはRFCテストベクタとモックGateway/UDPで検証していますが、実Discordとの相互運用・映像表示は未確認です。Go Live専用の別ストリーム接続（画面共有）は対象外で、自前実装のP-256演算は定数時間ではないため通話ごとの使い捨て鍵前提です。
- JPEGはベースライン・拡張逐次・プログレッシブ・ロスレス予測（2〜16bit、算術符号・階層型は明示エラー）、WebPはVP8L/VP8両復号・両符号化（alphaはALPH保持）に対応します。

</details>

### 手動ダウンロード・パッケージマネージャ用土台

[GitHub Releases](https://github.com/sabalang/sabalang/releases) から対象アセットと `SHA256SUMS` を取得し、検証のうえ `saba`（Windowsは `saba.exe`）へリネームして配置できます。

また、`packaging/` に Homebrew Formula（`saba.rb` / `saba-rust.rb`）と Scoop manifest（`saba.json` / `saba-rust.json`）のテンプレートを同梱しています。リリース時に `.github/workflows/release.yml` が `SHA256SUMS` から自動生成してリリース資産へ添付します（外部の Homebrew Tap・Scoop Bucket への登録・公開はまだ行っていません。詳細は [packaging/README.md](packaging/README.md)）。

### 更新（`saba self-update`）

サイレント自動上書きは行いません。手動で更新確認または更新を実行します。

```bash
# 更新があるか確認するだけ（ファイルは変更しない）
saba self-update --check

# SHA-256を検証して単体バイナリを更新する（Unixは原子的差し替え、Windowsは .old 退避）
saba self-update

# Go版／Rust版を切り替えて更新する
saba self-update --runtime rust
```

| 実行系 | `saba self-update` の動作 |
|---|---|
| Go／Rust単体バイナリ | GitHub Releases から `SHA256SUMS` とバイナリを取得・検証し差し替え（`--version` 指定・`--runtime` 切替可） |
| Python版 | 最新版の有無を確認し、導入形態に応じた更新コマンド（`pipx` / `uv` / `pip`）を案内（自動上書きしない） |

### Python版

全コマンドをPython版で使う場合は **Python 3.11以上** が必要です。

| 導入ツール | コマンド | 備考 |
|---|---|---|
| `pipx`（おすすめ） | `pipx install "sabalang[discord]"` | 専用環境へ分離して導入 |
| `uv` | `uv tool install "sabalang[discord]"` | `pipx` と同等 |
| `pip`（仮想環境内） | `python -m pip install "sabalang[discord]"` | 仮想環境を作ってから実行 |
| Git開発版 | `pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@main"` | `main` を `v0.38.0` 等のタグにすると版固定 |

| 開発時の追加extra | コマンド | 用途 |
|---|---|---|
| 基本 | `pip install .` | 検査・dry-run・テスト（discord.py不要） |
| Discord実接続 | `pip install ".[discord]"` | discord.py 2.7 以上（Components V2・モーダル添付対応） |
| 音声受信・録音 | `pip install ".[voice-recv]"` | 実接続でのVC録音 |
| 画像処理拡張 | `pip install ".[image]"` | PNG以外の画像加工 |

`pip` が見つからない場合は `python -m pip`（Windowsでは `py -m pip`）を使ってください。`externally-managed-environment` と出る場合は、`pipx`・`uv tool`・仮想環境のいずれかを使ってください（詳細は [はじめに（最短手順）](GETTING_STARTED.md) と [つまずき対処](TROUBLESHOOTING.md)）。開発中はリポジトリ直下で `PYTHONPATH=src python -m sabalang.cli --version` でも動きます。

## 主なCLIコマンド

| コマンド | 役割 | 例 |
|---|---|---|
| `check` | 接続せずに構文と定義を検査 | `saba check bot.saba` |
| `compile` | 中間表現（IR JSON）へコンパイル | `saba compile bot.saba --out bot.ir.json` |
| `run` | Bot実行（`--dry-run` / `--watch` 対応） | `saba run bot.saba --dry-run` |
| `new` | 新規Botプロジェクト作成 | `saba new mybot` |
| `test` | 偽Discordで動作確認 | `saba test .` |
| `doctor` | 環境と設定を診断（トークン非表示） | `saba doctor bot.saba` |
| `sync` | スラッシュコマンド登録のみ同期 | `saba sync bot.saba` |
| `format` | `.saba` ファイルを整形（`--check` / `--write`） | `saba format bot.saba --check` |
| `lsp` | エディタ向け言語サーバー（stdio） | `saba lsp` |
| `recompile` | 主要7言語のプロジェクトへ再コンパイル | `saba recompile bot.saba --to go --out mybot-go` |
| `reference` | 組み込み・宣言・文・CLIを検索 | `saba reference reply` |
| `import-store` | JSON / CSV / SQLite から store へ取り込み | `saba import-store bot.saba --from data.json` |
| `migrate-store` | SQLite store を JSON store へ移行（単体版） | `saba migrate-store store.db --out store.json` |
| `voice-sidecar` | 音声サイドカー起動（localhost限定） | `saba voice-sidecar` |
| `self-update` | 最新リリース確認・検証付き更新 | `saba self-update --check` |

## 最初のBot

```saba
bot "pingbot" {
  intents guilds
}

on ready {
  log "ログインしました"
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
```

プロジェクト作成とオフライン確認:

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

サンプルでの確認（Discordへ接続しません）:

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/greeting.saba --message "おはよう"
```

トークンは環境変数 `DISCORD_TOKEN` だけで受け取ります（コードへ書くと検査時に警告します）。実接続前のDiscord Developer Portal準備は [はじめに（最短手順）](GETTING_STARTED.md) を参照してください。

| 環境 | トークン設定・起動例 |
|---|---|
| Windows（PowerShell） | `$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput; saba doctor bot.saba; saba run bot.saba` |
| Windows（コマンドプロンプト） | `set /p DISCORD_TOKEN=Discord Bot Token:` のあと `saba doctor bot.saba` → `saba run bot.saba` |
| macOS／Linux | `read -rsp "Discord Bot Token: " DISCORD_TOKEN && echo && export DISCORD_TOKEN && saba run bot.saba` |

スラッシュコマンドが表示されないときは数分待ち、Discordクライアントを再起動し、招待URLのScope（`bot` と `applications.commands`）を確認したうえで `saba sync bot.saba` を試してください。

## ドキュメント

| カテゴリ | ドキュメント | 内容 |
|---|---|---|
| 入口 | [はじめに（最短手順）](GETTING_STARTED.md) | 導入、Discord準備、最初のBot起動 |
| 入口 | [サンプル索引](examples/README.md) | 全25サンプルの目的別コースと読む順番 |
| 入口 | [つまずき対処](TROUBLESHOOTING.md) | 症状別の原因と直し方 |
| 言語仕様（正本） | [構文とコマンド](docs/syntax.ja.md) | bot宣言、イベント、スラッシュコマンド |
| 言語仕様（正本） | [画面部品・サーバー管理・保存と定時実行](docs/components-admin.ja.md) | ボタン・モーダル、管理操作、store、schedule |
| 言語仕様（正本） | [運用・音声・乱数と履歴](docs/operations-voice.ja.md) | new/test/doctor、音声、関数と履歴 |
| 言語仕様（正本） | [メッセージ・イベント・メンバーとロール](docs/messages-events.ja.md) | Embed、投票、Components V2、ロール・チャンネル |
| 言語仕様（正本） | [スレッド・添付とメディア・VCと権限](docs/threads-media.ja.md) | スレッド・フォーラム、メディア、録音・文字起こし |
| 言語仕様（正本） | [言語機能・設定とオーナー・状態と連携](docs/language-config.ja.md) | リマインダー、外部HTTP、env、招待追跡 |
| 言語仕様（正本） | [安全側の既定値・CLI・IRと実行系](docs/reference.ja.md) | 安全機構、CLI、エディタ支援、未実装範囲 |
| 配布・設計 | [packaging/README.md](packaging/README.md) | Homebrew / Scoop テンプレートと生成手順 |
| 配布・設計 | [IR.md](IR.md) / [ARCHITECTURE.md](ARCHITECTURE.md) | 中間表現形式とシステム構成 |
| 変更・計画 | [CHANGELOG.md](CHANGELOG.md) / [ROADMAP.md](ROADMAP.md) | 更新履歴と今後の計画 |
| 相談・安全 | [SUPPORT.md](SUPPORT.md) / [SECURITY.md](SECURITY.md) | 相談先と脆弱性報告 |

## ライセンス

MIT License（[LICENSE](LICENSE)）です。
