# 📝 v0.38.0 リリースノート

> 状態: v0.38.0（2026-12-31）の確定版です。タグ `v0.38.0` の
> pushでGitHub ReleaseとPyPI公開（Trusted Publishing）が
> ワークフローにより実行されます。変更点の正本は
> [CHANGELOG.md](../CHANGELOG.md) の0.38.0節です。

本文は Misskey 形式（Note / General / Verification / Assets）です。

### Note

- Enhance: 言語本体のリリースです。実Botトークンと
  実サーバーでの目視確認は未実施で、各Botへの反映は
  Bot側で別途行います
- Enhance: PyPIへはタグpushで公開します
  （`pipx install "sabalang[discord]"`）。
  VS Code拡張はマーケットプレイス（i-mabu.sabalang）か
  sabalang/vscode-sabalang のReleaseのVSIXから
  入手してください
- Enhance: ドキュメントは日本語が正本になりました。
  `README.md` が日本語の詳細マニュアルで、英語版は
  `README.en.md` です。`CONTRIBUTING.md`・
  `GETTING_STARTED.md`・`TROUBLESHOOTING.md`・
  `SECURITY.md`・`SUPPORT.md` も日本語正本・英語版
  （`.en.md`）へ統一し、旧 `.ja.md` は廃止しました

### General

- 📦 Go／Rust単体バイナリを追加しました。コンパイラ
  （`.saba` → IR）と実行系・全CLIを1バイナリに統合し、
  Pythonなしでcheck/compile/runできます。Go版
  `saba-<os>-<arch>` とRust版 `saba-rust-<os>-<arch>` の
  各4プラットフォーム（linux/amd64・linux/arm64・
  windows/amd64・darwin/arm64）をGitHub Releaseへ添付し、
  SHA256SUMSへ含めます
- 🔊 Rust単体版サイドカーへDAVE（Discord音声E2EE）の
  MLSコアと音声トランスポートを配線し、DAVE必須の通話への
  参加、再生・読み上げ・録音・文字起こし、通常VC映像
  （`start_video` / `stop_video`）に対応しました。
  Go版サイドカーのDAVE・映像とPython版サイドカーの映像は
  明示エラーです。検証はモックGateway/UDPと公式テスト
  ベクタまでで、実Discord確認は未実施です
- 🖼️ Rust単体バイナリのメディア対応を広げました
  （JPEGロスレス・精度2〜16bit復号、WebPロッシー符号化、
  複合絵文字の合成描画など）。算術符号・階層型JPEGは
  明示エラーのままです
- 💾 SQLite storeの書き込みを安全化しました
  （書き込み前のintegrity_check、形を変える場合の
  `VACUUM INTO` 退避コピー、取引での保存。Rust版は
  Windowsの `winsqlite3.dll` にも対応）
- 🔢 数値のJSON表記・文字列化を全実行系でそろえました
  （JavaScriptの `String(number)` と同じ正準表記。
  Sabaの数値はIEEE 754倍精度で、大きなIDは文字列で
  持ってください）
- 🧩 Node/TypeScript/C#/Java実行系の新IR残差
  （Components V2 layout、メディア組み込み、
  `run_external`、型付きdry-runダミーなど）を
  Python参照実装へそろえました
- 🔧 依存関係を更新しました: Rust実行系の `ureq` 3.6.1、
  TypeScript実行系の `@types/node` 25.9.13、
  `audioop-lts` 0.3.1など。CIはNode.js 24へ上げ、
  Markdownリンク切れ検査と依存監査（cargo audit・
  npm audit）を広げました
- 🔧 意図的に固定している依存は理由を明記したうえで
  Dependabotの更新提案を止めました（下記「残件」参照）

### Verification

- Enhance: リリース作成時に全テストとサンプル検査を
  実行しています（Python単体テスト、examples検査、
  Go／Rust単体バイナリの4プラットフォームテスト・
  releaseビルド・実機smoke）
- Enhance: wheel・sdistの中身とSHA256SUMSを
  ワークフローが検証しています

### Assets

- wheel（`sabalang-0.38.0-py3-none-any.whl`）
- sdist（`sabalang-0.38.0.tar.gz`）
- 単体バイナリ（`saba-<os>-<arch>`、Python不要で
  check/compile/run可能）
- Rust単体バイナリ（`saba-rust-<os>-<arch>`、
  linux/amd64・linux/arm64・windows/amd64・darwin/arm64）
- `SHA256SUMS`

## 残件

- PyNaCl 1.5.0 の脆弱性2件（PYSEC-2026-1448 /
  PYSEC-2026-3002、moderate相当）は未解消です。修正版
  1.6.2は `discord.py[voice]` が要求するPyNaCl<1.6と
  衝突して解決できません。対象はed25519点検証の特殊用途で、
  SabaLang本体はPyNaClの署名系APIを使わず、音声接続
  （secretbox）だけに使います。CIの依存監査とDependabotでは
  理由付きで除外しています。discord.py側の上限が外れたら
  最優先で更新してください
- Pillow 13.0.0 の CVE-2026-137940 は修正版が無いため
  CI監査で除外しています（ImageMath未使用。追跡イシュー #87）
- davey は0.2系で discord.py 2.7.1 の鍵遷移が完了しない
  報告があるため0.1.7へ固定しています。実接続で確認できる
  まで上げないでください（Dependabot PR #95 はこのため
  マージしません）
- `@types/node` 26系は discord.js 側の型が無くなり型検査が
  落ちるため25系までに留めています
- 実Discord接続での目視確認、公式サイト・VS Code拡張側の
  表記追随は未実施です
