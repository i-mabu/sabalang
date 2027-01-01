# 📝 v0.39.4 リリースノート（下書き）

> 状態: 未公開の次回リリース用下書きです。リリース日とタグは
> 未確定です。公開前に [CHANGELOG.md](../CHANGELOG.md) の
> Unreleased 節を確定した版番号の節へ移し、そこから公開ノートを
> 生成してください。タグを push するまでは GitHub Release や PyPI
> への公開は行われません。

本文は Misskey 形式（Note / General / Verification / Assets）です。

### Note

- Enhance: SabaLang本体の次回リリース候補です。実Botトークンと
  実サーバーでの目視確認は未実施で、各Botへの反映はBot側で
  別途行います
- Enhance: 公開後のPython版は `pipx install "sabalang[discord]"`、
  単体版は `install.sh`（macOS/Linux）または `install.ps1`
  （Windows）から導入できます。VS Code拡張はMarketplace
  （i-mabu.sabalang）または sabalang/vscode-sabalang のReleaseに
  あるVSIXから入手してください
- Enhance: ドキュメントは日本語が正本です。`README.md` が日本語の
  詳細マニュアルで、英語版は `README.en.md` です。
  `CONTRIBUTING.md`・`GETTING_STARTED.md`・`TROUBLESHOOTING.md`・
  `SECURITY.md`・`SUPPORT.md` も日本語正本と英語版（`.en.md`）を
  用意しています

### General

- 📦 `install.sh` / `install.ps1` によるGo／Rust単体バイナリの
  インストーラーを追加しました。SHA-256SUMSを検証してから配置し、
  PATH設定、実行系選択、版指定に対応します。`--dry-run` /
  `-DryRun` はダウンロード・配置・PATH変更を行いません
- 🔁 Go／Rust単体バイナリとPython版に `saba self-update` を追加し、
  更新確認、対象版・実行系指定とSHA-256検証に対応しました。
  サイレント自動上書きは行わず、Python版は導入元に応じた更新手順を
  案内します。WindowsのGo／Rustバイナリは必要時に `.old` へ退避します
- 🍺 Homebrew FormulaとScoop manifestのテンプレートを追加し、
  リリース時にチェックサムから生成してGitHub Releaseへ添付します。
  外部tap/bucketへの公開は行っていません
- ⚡ Goコンパイラ／実行系の頻出経路で一時割当てと正規表現処理を
  減らしました。埋め込み実行系テンプレートを各言語の正本へ同期し、
  Pythonの実接続処理を部品へ分割、SQLite storeを専用スレッドで実行し、
  限定できる例外処理とログを整理しました
- 🧩 実行系の区分と共通IRテストデータを明記し、複数言語間の
  dry-run・パス検査・数値JSON表記の一貫性を確認します。READMEと
  導入ガイドも導入・CLI情報を表形式中心に整理しました
- 🔐 CIでNode.jsの複数版、Go・Rustのテスト、Markdownリンク・依存監査を
  実行します。Windows/macOSではインストーラーのnative dry-run、
  Python/Go/Rustのself-updateテスト、生成したHomebrew Ruby Formulaと
  Scoop JSONの構文検証も行うようにしました
- 🔊 Rust 単体版音声サイドカーを堅牢化しました。複数話者の同時録音を
  話者別独立 Ogg/Opus デコーダ＋PCM ミックス（WAV 出力）へ分離し、
  `SIGTERM` / `SIGINT` でのグレースフル終了、起動時 `verify_token` の
  指数バックオフ有限リトライと失敗時の非ゼロ終了、デュアルトークン
  （`SABA_VOICE_SIDECAR_TOKEN_PREVIOUS`）の定数時間認証、
  `/v1/voice/health` 拡張、HTTP 同時接続上限・`chunked` の明示 `411`、
  `ffmpeg` 終了待ちタイムアウト＋強制 kill、`TextToSpeech` の
  メタデータ／リンクローカル IP 遮断を追加しました
- 🐞 全 7 IR VM の `property` 評価を修正し、オブジェクトが実フィールド
  `size` / `length` / `count` を持つ場合はキー数より先に実フィールド値を
  返すようにしました（`attachment.size` がフィールド数になる不具合を解消）。
  共通テストデータ `property-size` を追加し、全 7 実行系で検証します
- 🔢 リリース候補の版は v0.39.4 です。Python・Go・Rust・Node.js・
  TypeScript・Java・C#の実行系とRust／TypeScriptのpackage metadata、
  lockfileで版をそろえます

### Verification

- Enhance: この変更を含むPull Requestでは、Python標準ライブラリの
  全760テスト、Goテスト・vet・build、Node.jsとTypeScriptの単体テスト、
  Rust単体版のテスト・警告なしrelease buildをローカルで確認しました
- Enhance: Windows/macOSの実機でのinstaller dry-run、PowerShell、Rubyの
  Formula構文検査はGitHub Actions上で確認予定です。実機OSのCIが完了する
  までは未検証です
- Enhance: 実Discord接続・音声／映像の目視確認は未実施です

### Assets（公開時の予定）

- wheel（`sabalang-0.39.4-py3-none-any.whl`）
- sdist（`sabalang-0.39.4.tar.gz`）
- Go単体バイナリ（`saba-<os>-<arch>`、4プラットフォーム）
- Rust単体バイナリ（`saba-rust-<os>-<arch>`、4プラットフォーム）
- `SHA256SUMS` と Homebrew / Scoop の生成定義

## 残件

- PyNaCl 1.5.0 の脆弱性2件（PYSEC-2026-1448 /
  PYSEC-2026-3002、moderate相当）は未解消です。修正版1.6.2は
  `discord.py[voice]` のPyNaCl<1.6制約と衝突します。対象は
  ed25519点検証の特殊用途で、本体はPyNaClの署名系APIを使わず、
  音声接続（secretbox）だけに使います。CI監査とDependabotでは
  理由付きで除外し、discord.py側の上限が外れたら更新します
- Pillow 13.0.0のCVE-2026-137940は、2027-01-01時点でPyPIに
  13.1.0が未公開のため依存版を変更せず、CI監査で除外しています
  （ImageMath未使用。追跡Issue #87）
- `davey` は0.2系で `discord.py` 2.7.1 の鍵遷移が完了しない報告が
  あるため0.1.7へ固定しています。実接続で確認できるまで上げません
- `@types/node` 26系はdiscord.js側の型が無くなり型検査が落ちるため、
  25系までに留めています
- 実Discord接続での目視確認、Windows/macOSの本Pull Request CI完了、
  公式サイト・VS Code拡張側の表記追随は未実施です
