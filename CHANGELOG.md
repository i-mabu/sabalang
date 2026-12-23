# 📝 更新履歴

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
