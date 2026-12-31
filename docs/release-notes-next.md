# 📝 次版リリースノート（下書き）

> 状態: 下書き。次版のバージョン番号・公開日は未確定で、
> タグ付け・GitHub Release公開・PyPI公開・VS Code
> マーケットプレイス公開は行っていません。公開は管理者の
> 明示承認後に行います。
> 現在の公開版は v0.37.1（2026-12-30）です。

本文は Misskey 形式（Note / General / Verification / Assets）で
書いています。公開時は確定した版番号へ置き換え、
[CHANGELOG.md](../CHANGELOG.md) の `[Unreleased]` 節を
その版の節へ移してください。

### Note

- Enhance: 言語本体のリリースです。実Botトークンと
  実サーバーでの目視確認は未実施で、各Botへの反映は
  Bot側で別途行います
- Enhance: ドキュメントは日本語が正本になりました。
  `README.md` が日本語の詳細マニュアルで、英語版は
  `README.en.md` です。`CONTRIBUTING.md`・
  `GETTING_STARTED.md`・`TROUBLESHOOTING.md`・
  `SECURITY.md`・`SUPPORT.md` も日本語正本・英語版
  （`.en.md`）へ統一し、旧 `.ja.md` は廃止しました

### General

- 📦 リリース時にGo実行系の単体バイナリ
  （`saba-vm-go-<os>-<arch>`、静的リンク・Python不要のIR実行系、
  4プラットフォーム）をGitHub Releaseへ添付し、SHA256SUMSへ
  含めるようにしました。`.saba` からIRへのコンパイルは
  引き続きPython版が担います
- 📦 PUBLISHING.mdのVS Codeマーケットプレイス節を、PAT前提から
  Trusted Publishing（OIDC）方式へ整合させました
- 📦 PyPI公開（0.37.1）に伴い、README・GETTING_STARTED（英日）の
  導入案内を `pipx install "sabalang[discord]"` 形式へ
  切り替えました（git URL形式は開発版向けの注記として残置）
- 🔧 依存関係を更新しました: Rust実行系の `ureq` 3.6.0→3.6.1
  （`ureq-proto` 0.7.2→0.7.3）、TypeScript実行系の
  `@types/node` 24.19.5→25.9.13、Python推移的依存の
  `audioop-lts` 0.3.0→0.3.1。CIはNode.js 24へ上げ、
  リリース用 `actions/setup-go` を v7 へ統一し、
  Markdownリンク切れ検査をCIへ追加しました
- 🔧 意図的に固定している依存は理由を明記したうえで
  Dependabotの更新提案を止めました（下記「残件」参照）

### Verification

- Enhance: 全テスト（Python単体テスト、TypeScript実行系テスト、
  examples検査）とMarkdownリンク切れ検査（0件）を
  リリース準備時に実行しています。件数は公開時の
  CI結果で確定させてください
- Enhance: wheel・sdistの中身とSHA256SUMSは、リリース作成時に
  ワークフローが検証します

### Assets

- wheel（`sabalang-<version>-py3-none-any.whl`）
- sdist（`sabalang-<version>.tar.gz`）
- 単体バイナリ（`saba-vm-go-<os>-<arch>`、Python不要のIR実行系）
- `SHA256SUMS`

## 残件（公開前に確認すること）

- 次版のバージョン番号の確定（候補は未確定。機能追加を含むため
  minor上げか、ドキュメント・依存更新中心としてpatch上げかを
  管理者が決める）。確定後に `pyproject.toml`・
  `src/sabalang/__init__.py`・README英日・各実行系の
  User-Agent等のバージョン表記を一括で追随させる
- PyNaCl 1.5.0 の脆弱性2件（PYSEC-2026-1448 / PYSEC-2026-3002、
  moderate相当）は未解消です。修正版1.6.2は
  `discord-ext-voice-recv` 経由の `discord.py[voice]` が要求する
  PyNaCl<1.6 と衝突して解決できません（2026-12-28実測）。
  対象はed25519点検証の特殊用途で、SabaLang本体はPyNaClの
  署名系APIを使わず、音声接続（secretbox）だけに使います。
  CIの依存監査とDependabotでは理由付きで除外しています。
  discord.py側の上限が外れたら最優先で更新してください
- Pillow 13.0.0 の CVE-2026-137940 は修正版が無いため
  CI監査で除外しています（ImageMath未使用。追跡イシュー #87）
- davey は0.2系で discord.py 2.7.1 の鍵遷移が完了しない報告が
  あるため0.1.7へ固定しています。実接続で確認できるまで
  上げないでください
- `@types/node` 26系は discord.js 側の型が無くなり型検査が
  落ちるため25系までに留めています（2026-12-31実測）
- 実Discord接続での目視確認、公式サイト・VS Code拡張側の
  表記追随、GitHubのAbout欄・Topicsの最終確認は未実施です
