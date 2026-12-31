# 📌 SabaLang Rust単体バイナリ

コンパイラ（`.saba` → IR）とRust実行系（dry-run＋Discord実接続）を
1バイナリにまとめた単体版です。Pythonは要りません。
Unreleasedで、v0.37.1のリリース資産には含まれません
（次回リリースで配布予定）。
リリース時はGo単体版と同じ4プラットフォーム
（linux/amd64・linux/arm64・windows/amd64・darwin/arm64）分を
各OSランナーでネイティブビルドし、`saba-rust-<os>-<arch>`
としてGitHub Releaseへ添付します。同じ4プラットフォームの
テスト・releaseビルド・実機smokeは、CI（push/PR）でも
`runtimes/rust/` 配下かビルド定義が変わったときに回ります
（定義は `.github/workflows/rust-binaries.yml` でReleaseと共通、
手動実行でも確認できます）。

## 💡 使い方

```bash
cd runtimes/rust/standalone
cargo build --locked --release
./target/release/saba --version
./target/release/saba check bot.saba
./target/release/saba compile bot.saba --out bot.ir.json
./target/release/saba run bot.saba --dry-run
DISCORD_TOKEN=<redacted>
```

対応コマンドは `check` / `compile` / `run`（dry-run＋実接続）/
`new` / `format` / `test` / `doctor` / `sync` / `lsp` /
`recompile` / `voice-sidecar` / `migrate-store` / `reference` /
`import-store` / `--watch` です。生成IRはPython版・
Go単体版とバイト一致します。音声サイドカーは転送層・話者一覧・
文字起こし・録音削除・状態確認に加え、VC参加・退出・移動、
再生（キュー・一時停止・ループ・音量）、読み上げ、録音、
ステージVCまで担います。DAVEコア（MLS・フレーム暗号化・
セッション状態機械、`src/dave/`）と音声トランスポート
（本体Gateway・音声Gateway v8・UDP/RTP・転送暗号化・DAVE
op 21〜31・切断時resume）は配線済みで、RFCテストベクタと
モックGateway/UDPの統合テストで検証しています。実Discordとの
相互運用は未確認です。通常VCの映像は
`start_video` / `stop_video` で送れます（H264 RTP送信、
DAVE必須時はフレーム暗号化、モック検証まで。実Discord
表示は未確認）。Go Live専用の画面共有ストリームは
対象外です。本体Gatewayは切断時にresumeします。自前実装のP-256
演算は定数時間ではなく通話ごとの使い捨て鍵前提です。`test` はGo版・
Python版と同じ偽Discordの
ケース単位テスト（check・ready・message・各コマンド等）で、
`.test.json` の期待文字列もケースごとに確認します
（examples全208件成功）。実接続ではメディア実ファイル
生成・加工、run_external実実行、Components V2送信にも
対応します（形式の制限は `../README.md` の残件参照）。

## 💡 構成

- `src/main.rs`: 入口。実接続側（`../discord/src/main.rs`、VM本体
  `../main.rs` を含む）を取り込み、コンパイラとCLIを足す
- `src/compiler_runtime.rs` / `src/compiler_builtins.rs`:
  Python版コンパイラ移植の動的値基盤（Go版
  `compiler_runtime.go` 等の移植、正規表現も自前実装）
- `src/compiler_gen_*.rs`: Python版コンパイラ
  （errors・lexer・env_config・commands・parser・checker・ir）の
  生成変換。手で直さず `gen/compiler_gen.py` で再生成する
- `src/cli.rs`: loader（import解決）とサブコマンド入口
- `src/cli_*.rs`: sync・watch、reference・LSP、SQLite移行・
  import、recompile、音声サイドカー等の追加CLI
- `src/dave/`: DAVEコア（暗号基盤・MLS・フレーム暗号化・
  セッション状態機械）
- `src/cli_sidecar_voice.rs`: 音声トランスポート（本体
  Gateway・音声Gateway v8・UDP/RTP・転送暗号化・DAVE配線）
- `src/cli_sidecar_voice_manager.rs`: 音声状態・再生キュー・
  録音（ffmpegでOpus再生・WAV録音）
- 依存は実接続側と同じ最小構成（tungstenite・ureq・serde_json・
  rustls ring）で、`Cargo.lock` で固定する。ringはrustls経由で
  既に依存グラフにあるものを直接依存化し、DAVEコアの
  SHA-256/HMAC/AES-GCM/乱数に使う（新規クレートは増やさない）

Python版コンパイラを変更したら再生成して差分を確認します。

```bash
python3 runtimes/rust/standalone/gen/compiler_gen.py
```

## 🔐 安全機構

- トークンは環境変数 `DISCORD_TOKEN` を実接続ランタイムだけが
  読み、check/compile/dry-runでは読みません
- importは入口ファイルのあるフォルダ配下の相対パスだけです
- 命令数上限・メンション無効化などは他実行系と共通です
