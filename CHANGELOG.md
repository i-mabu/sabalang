# 📝 更新履歴

## v0.4.0 - 2026-12-23

第4段階（保存と定時実行）。

- store 宣言（guild / member / global の3範囲、型付き項目、
  default 必須）と `guild_store` / `member_store` / `global_store`
- store 項目への代入（`=` / `+=` / `-=`）、`reset`、
  `member_store_for(member)` / `guild_store_for(guild)`
- SQLite への永続化。実接続の既定は `.saba` ファイルの隣
  （例: `bot.store.db`）、`--store` と環境変数 `SABA_STORE_PATH`
  で変更可能。dry-run は既定でメモリ内のみ
- schedule 宣言（`daily at "HH:MM"` + `timezone`、
  `every 数値 単位`）。既定はサーバーごとに実行、`global` で
  全体1回。間隔は1分〜7日、取りこぼしは再実行しない
- 偽Discordの定時実行API（`dispatch_schedule`、`set_clock`、
  `advance_time` の定時発火、`next_schedule_time`）と
  store の永続化再現（`store_path`）
- CLI dry-run の `--schedule` / `--store`
- サンプル `examples/points.saba`

## v0.3.0 - 2026-12-23

第3段階（サーバー管理）。

- 追加イベント: member_join / member_leave / member_update、
  message_edit / message_delete、reaction_add / reaction_remove、
  voice_state、channel_create / channel_delete / channel_update、
  role_create / role_delete / role_update、guild_join / guild_leave
  （必須intentを実行前に検査）
- 権限宣言 `permission` と `guild_only`。危険な操作は対応する
  権限宣言が無いと検査エラー。コマンドは実行者とBot双方の
  権限を確認し、実接続では default_permissions にも反映
- 管理操作: kick / ban / unban / timeout / remove_timeout、
  add_role / remove_role / delete_role、delete_channel /
  rename_channel / set_topic、pin / unpin / delete_message /
  add_reaction / remove_reaction / clear_reactions、send_dm
- 組み込み呼び出し: guild.channel / guild.role / guild.member、
  find_channel / find_role、create_role / create_channel、
  member.has_role。`none` と `exists` で「無い」場合を扱える
- オプション型に role / user を追加。member / channel オプションは
  文脈変数を対象として上書きできる
- 偽Discordの追加イベント投入APIと管理操作の状態反映、
  CLI dry-run の `--event` / `--emoji`
- サンプル `examples/moderation.saba`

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
