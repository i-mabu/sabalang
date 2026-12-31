# SabaLang Node.js実行系

> 区分: **正式**（配布済み・実Discord接続確認済み）。区分の定義と共通テストデータは [IR.md](../../IR.md) を参照してください。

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
- 音声操作（`join_voice` / `leave_voice` / `play` / `speak` /
  `pause_playback` / `resume_playback` / `stop_playback` /
  `start_recording` / `stop_recording` / `start_video` /
  `stop_video` の11操作）に対応します（映像送信はRust単体版
  サイドカーだけが実装し、Python／Go版サイドカーでは
  明示エラー503。DAVEはPython版とRust単体版だけが処理し、
  Go版サイドカーでは明示エラー503）。
  dry-runでは実接続せず、既存action記録の正規形
  （`kind` / `name` / `args` / `options`）で記録します。
  `speak` はIRの `speech_max_chars` / `speech_on_exceed` 宣言、
  録音と `join_voice listen` は `voice_recording` 宣言が必須で、
  無い場合は日本語エラーで止まります。実接続では共通音声
  サイドカー（Python／Go／Rust実装。VOICEVOX / whisper連携、
  DAVE・映像の可否は上記のとおり）へ委譲します。
  環境変数 `SABA_VOICE_SIDECAR_URL`（localhostのURLのみ）と
  `SABA_VOICE_SIDECAR_TOKEN`（bearerトークン）の両方が必須で、
  未設定・外部ホスト指定・サイドカーの拒否・接続失敗は
  すべて明示的な日本語エラーになります。委譲はHTTP JSON POSTで、
  本文は `action` / `guild_id` / `channel_id` /
  `voice_channel_id` / `notice_channel_id` / `args` /
  `options` / `bot`（speech・voice_recording宣言）です。
  録音の `consent_notice` はサイドカーが `notice_channel_id`
  へ告知してから録音を始める前提です。オプションの既定値
  （volume / rateは1、loop / listen / transcribe /
  keep_recordingはfalse、max_secondsは60）と、speech宣言の
  on_exceed truncate / split の適用はサイドカー側で行います
  （errorのときの文字数上限だけは実行系でも検査します）。

- Components V2 `layout` の評価と実送信・編集
  （IS_COMPONENTS_V2、content/embeds併用なし）、
  メディア組み込み（`make_image` / `process_image` /
  `overlay_image` / `frame_image` / `image_info`）、
  宣言済み外部コマンド `run_external` に対応します。
  メディア実処理はPNG中心で、他形式の加工・出力は明示エラーです（`image_info` は主要形式のヘッダを判定します）。外部コマンド出力が1MiBを超える場合は切り詰めて返し、終了コードは打ち切り時点の値になる場合があります。
  `run_external` は宣言済みコマンドだけをシェルなし・
  最小環境・入出力上限・timeout付きで実行し、
  dry-run/テストでは実行せず明示エラーにします。
  型付きdry-runダミー、`selected_count` / `selected_items` /
  `selected_ids`、モーダル型別値もPython参照実装に
  そろえています。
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
- 音声接続そのものは実行系では持たず、共通音声サイドカーが
  担当します。サイドカーが無い環境では音声操作はエラーに
  なります（黙って成功にはなりません）。文脈の
  `voice.connected` 等の状態反映は未対応です。

## テスト

```sh
node --test runtimes/node/saba-vm.test.mjs
```
