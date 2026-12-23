# 📝 更新履歴

## v0.2.0 - 2026-12-23

第2段階（画面部品）。

- Embed、ボタン、選択メニュー、モーダル、ページ送り、永続部品
- `on button ID` / `on select ID` / `on modal ID` ハンドラ
- `update`、`disable buttons`、`show_modal`
- `owner_only` と `timeout`、期限切れ・他人操作の案内表示
- 偽Discordの部品操作API（dispatch_button / dispatch_select /
  submit_modal / advance_time）
- CLI dry-run の `--button` / `--select` / `--modal` / `--field`
- サンプル `examples/panel.saba`

## v0.1.0 - 2026-12-23

第1段階（最小Bot）の初版。

- 字句解析・構文解析・検査（行番号付き日本語エラー）
- `bot` 宣言、`on ready`、`on message`、スラッシュコマンド
- オプション型 string / number / boolean / member / channel、
  required / default / min / max
- `let`、代入、`if` / `else`、`reply`、`send`、`log`、`stop`
- 文字列補間、プロパティ参照、比較、論理、contains、算術
- `reply ephemeral`
- CLI: `saba check`、`saba run --dry-run`、`saba run`、
  `saba --version`、`saba --help`
- 偽Discord環境のテスト用API（`FakeDiscord`）
- 安全側既定値: Bot自身のメッセージ除外、メンション無効化、
  トークンらしき文字列の警告、message_content intent 必須
- サンプル `examples/ping.saba`、`examples/greeting.saba`
- discord.py は任意依存として分離
