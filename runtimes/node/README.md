# SabaLang Node.js実行系

中間表現（IR）version 1〜5を実行するNode.js向けランタイムです。
`discord.js`が読み込める環境で実接続し、`--dry-run`では
決定的なアクション列をJSONで標準出力へ出します。

```sh
node saba-vm.mjs bot.ir.json --dry-run
DISCORD_TOKEN=... node saba-vm.mjs bot.ir.json
```

## IR v5対応範囲

- bot宣言の `env_allow` / `env_override` /
  `http_allow_hosts` / `http_allow_local` / `http_allow_http` /
  `http_timeout` / `http_max_bytes` / `guild_leave` を判定します。
- `env` / `env_list` は許可外と秘密らしい名前を拒否し、
  dry-runでは実環境を読みません。
  `env_set` 等の上書きは共有storeへ保存します。
- `http_*` は許可ホスト検証（https既定、IP直接指定拒否、
  `allow_local` のループバック例外）をdry-runでも行い、
  dry-runでは決定的な200応答と `host_call` アクションを返します。
  実接続では実際に通信し、`bearer_env` の値は出しません。
  timeoutと応答上限、リダイレクト先の再検査も行います。
- `action` 文（`leave_guild` は `guild_leave` 宣言必須）、
  `message_effect`（dry-runの戻り値は `dry-run-message-N`）、
  payloadの `attachments` / `clear_attachments` に対応します。
- ホスト組み込み（find/fetch/list/search/create系、`session_*`、
  `invite_*`、ロール・権限判定、`is_bot_owner`、
  `local_file` / `spoiler_file` / `download_attachment`、
  `store_entries` 等）はPython参照実装と同じdry-run戻り値です。
- dry-run順序は ready → message → イベント系 → commands
  （任意オプションはnull）→ context → prefix → button/select →
  modal → schedule → reminder です。
- 実接続ではGatewayイベント、オートコンプリート関数評価、
  per_guild schedule、添付送信、action/host_call実行を配線します。

## store

- `SABA_IR_STORE_PATH` がBot専用、`SABA_SHARED_STORE_PATH` が
  共有項目とenv上書きの保存先です。
- `.db` / `.sqlite` / `.sqlite3` 指定時は `node:sqlite` で
  Python版と同じ `sabalang_store` 表へ保存します
  （新しいNode.jsが必要です）。
- それ以外は従来互換のJSON保存です。

## 制約

- VMは同期実行のため、実接続で `create_*` や送信の実IDは
  同じハンドラ内の後続文字列へは反映されず、仮IDのままに
  なります。操作対象としての解決は実行器が行います。
- 音声操作（join_voice / play等）は `@discordjs/voice` が
  要るため未対応で、実行時にその旨をログへ出します。

## テスト

```sh
node --test runtimes/node/saba-vm.test.mjs
```
