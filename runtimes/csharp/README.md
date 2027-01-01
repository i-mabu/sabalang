# 📌 中間表現（IR）のC#実行系

> 区分: **実験的**（dry-runの意味論は共通テストデータとCIで一致確認済み、実Discord接続は未確認）。区分の定義は [IR.md](../../IR.md) を参照してください。

`.saba` を `saba compile` で中間表現（IR、形式 `sabalang-ir`）へ
変換し、この実行系が同じIRを読む形です。Python・Node.js・Go の
各実行系と意味論とdry-runアクション形式をそろえています。

dry-runに加えて、**Discordへの実接続**（Gateway＋REST API）も
実装しています。外部依存はなく、.NET標準ライブラリ
（`ClientWebSocket`＋`HttpClient`＋`System.Text.Json`）だけで
動きます。

## Discord.Netを使わない理由

Discord.Netは外部依存になるため、バージョンの固定（ロック）と
脆弱性の監査を継続的に回す必要があります。C#実行系ではその
負担を避け、標準ライブラリだけでGatewayとREST APIへ接続する
判断にしました。依存がゼロなので、配布と監査が単純なまま
実接続できます。

## 使い方

前提は .NET 8 SDK です。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json

# 💡 dry-run（接続せずアクションをJSONで出す）
dotnet run --project runtimes/csharp -- /tmp/ir-bot.ir.json --dry-run

# 💡 実接続（トークンは環境変数で渡す）
DISCORD_TOKEN=... dotnet run --project runtimes/csharp -- /tmp/ir-bot.ir.json
```

ビルドだけする場合は次のとおりです。

```bash
dotnet build runtimes/csharp -c Release
dotnet runtimes/csharp/bin/Release/net8.0/saba-vm.dll /tmp/ir-bot.ir.json --dry-run
DISCORD_TOKEN=... dotnet runtimes/csharp/bin/Release/net8.0/saba-vm.dll /tmp/ir-bot.ir.json
```

`--dry-run` を付けずに `DISCORD_TOKEN` が未設定の場合は、
日本語エラーで止まります。トークンはランタイムだけが環境変数
から読み、プログラム（IR）からは見えず、ログにも出しません。

dry-runは `ready`、`message`、イベント系（guild_join /
member_join / member_leave / member_update / message_edit /
message_delete / message_bulk_delete / voice_state /
thread_create / invite_create / channel系 / role系 /
reaction系）、コマンド（任意オプションはdefaultかnull）、
コンテキストメニュー、プレフィックスコマンド、button / select
ハンドラ（selectedは「テスト」）、モーダル送信（capacity等で
終わる項目は"1"、他は「テスト」）、スケジュール、
リマインダー本体の順に1件ずつ実行し、アクションをUTF-8の
JSON1行で標準出力へ出します。Python版 `run_dry_run` と同じ
文脈・順序で、乱数の種と現在時刻も固定します。

storeをファイルへ残したい場合は、ホスト側で
`SABA_IR_STORE_PATH` に保存先を指定してください。
指定がない場合はメモリ内だけで保持します。保存先は
プログラムからは見えません。未実行リマインダーと履歴も
同じファイルへ残り、再起動後にリマインダーを仕掛け直します
（期限切れ分は `reminder_restart` の指定どおり、
`fire` なら即実行、`skip` なら片付けます）。
保存先が `.db` / `.sqlite` / `.sqlite3` の場合は、Python版と
同じSQLite表（`sabalang_store` 等）へ保存します。shared
store項目とenv overrideは `SABA_SHARED_STORE_PATH` の共有先へ
振り分けます。共有状態があるのに共有先が未指定の実接続では、
黙って分断せず起動時にエラーにします。SQLiteは依存追加なしで
システムのlibsqlite3へP/Invokeします（見つからない場合はJSONへ
自動で切り替えず明示エラーにします）。

## 対応範囲

- IRの版1・2・3・4・5（現在のコンパイラは版5を出す）。
  未知の版と違う形式は日本語エラーで拒否します。
- ハンドラ（ready / message / modal / button / select等）、
  スラッシュコマンド（command_groupのサブコマンド含む）、
  コンテキストメニュー、プレフィックスコマンド（別名含む）、
  モーダル（宣言・show_modal・送信）、スケジュール
  （interval周期・daily定時、タイムゾーン・per_guild含む）、
  リマインダー（remind文と本体、遅延実行・再起動後の再開）。
- 文: reply / send / update / followup / defer / log /
  show_modal / remind / disable_components / edit_message /
  typing、if / for / while / break / continue /
  try・catch・finally / throw / stop / return、
  let / assign（`+=` 等）/ assign_property / assign_index /
  reset / expr。
- 式: リテラル、テンプレート、変数、レコード、メソッド
  （dry-runでは名前を保持）、プロパティ、単項・二項演算
  （比較・算術・contains / in・and / or）、リスト、添字、
  呼び出し。
- 組み込み: `append` / `push`（リスト自体を返す）/ `len` /
  `count` / `text` / `number` / `integer` /
  `member_store_for` / `guild_store_for` / `append_record` /
  `recent_records` / `count_records` / `reminder_count` /
  `schedule_reminder` / `cancel_reminder` / `list_reminders`、
  純粋組み込み（文字列・数値・レコード・リスト操作70件）と
  日時組み込み（`now` / `today` / `timestamp` /
  `format_datetime` / `add_days` 等）、ユーザー関数。
- store（guild / member / global、既定値・reset）、
  history（上限で古い順に落とす）、未実行リマインダーの保持。
- payload: Embed、ボタン、選択メニュー
  （string / user / role / channel / mentionable）、投票、
  返信参照、ステッカー、メディアURL、pages
  （実接続では最初のページ表示まで）、attachments /
  clear_attachments（実接続ではmultipart送信）。
- IR v5ホスト境界: bot宣言のenv_allow / env_override /
  http_allow_hosts / http_allow_local / http_allow_http /
  http_timeout / http_max_bytes / guild_leave、env系・http系・
  action文・message_effect、ホスト組み込み（find / fetch /
  list / search / create系、session_*、invite_*、has_role /
  has_permission、is_bot_owner / bot_owner_ids、local_file /
  spoiler_file / download_attachment、store_entries等）。
- 実接続: Gateway（Identify / Resume / ハートビート /
  再接続、特権intent不足時の日本語案内）、コマンド登録
  （全体・サーバー別、サブコマンド、コンテキストメニュー、
  権限・contexts・installs・ローカライズ）、
  ready / messageCreate / interactionCreate
  （スラッシュ・コンテキストメニュー・ボタン・選択メニュー・
  モーダル送信・autocomplete関数評価）とGatewayイベント
  （member / message編集・削除 / voice / thread / invite /
  channel / role / reaction / emoji / sticker / presence /
  typing / webhook / scheduled event / AutoMod / audit log /
  ban等）、reply / followup / update / send / edit_message /
  typing / defer / show_modal / disable_components、action文の
  REST実行（leave_guildはguild_leave宣言と現在サーバー・
  reason必須）、presence表示、429レート制限の再試行。
- 音声操作（join_voice / leave_voice / play / speak /
  pause_playback / resume_playback / stop_playback /
  start_recording / stop_recording / start_video /
  stop_video の11操作）は、dry-runでは実接続せず
  action記録に残し、実接続では共通音声サイドカーへ委譲します。
  映像送信はRust単体版サイドカーだけが実装し、Python／Go版では
  明示エラー（503）です。DAVEはPython版とRust単体版だけが
  処理し、Go版では明示エラー（503）です。
  接続先は環境変数 `SABA_VOICE_SIDECAR_URL`（localhostの
  http URLだけ）と `SABA_VOICE_SIDECAR_TOKEN`（bearerトークン）
  で指定し、未設定・localhost以外は明示エラーです。speakは
  bot宣言の speech、録音と join_voice listen は
  voice_recording enabled がIRに無いとエラーです。

## 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
C#実行系でもこの前提は変わりません。

- 逃げ道なし: 任意コード実行、無制限のファイル／
  ネットワークアクセス、プロセス起動、環境変数の読み取りは、
  IRの命令にも実行系の機能にもありません。読む環境変数は
  ホスト指定の `SABA_IR_STORE_PATH` /
  `SABA_SHARED_STORE_PATH`、実接続時のみランタイムだけが読む
  `DISCORD_TOKEN`、制限判定でowner_env・channel_envに指定
  されたもの、bot宣言env_allowで許可されたもの、音声操作の
  実接続時にだけ読む `SABA_VOICE_SIDECAR_URL` /
  `SABA_VOICE_SIDECAR_TOKEN` だけです。
  秘密らしい名前（TOKEN / SECRET / KEY等やDATABASE_URL等）は
  envでも制限判定でも読めず、値は表示しません。dry-runでは
  実環境を読まず空にします。接続先はRESTが `discord.com`
  固定、GatewayはDiscordが返した `wss://*.discord.gg` 系だけを
  許可します。http組み込みはbot宣言で許可したホストだけへ
  httpsで接続し（allow_localのホスト:ポート完全一致だけ平文可、
  IP直接指定は拒否）、解決済みIPが公開アドレスでない場合は
  送りません（SSRF対策）。bearer_env等の値はアクション・
  ログ・エラーへ出しません。
- 安全側の既定値: メンションは許可宣言がない限り
  `@everyone` / `@here` を無効化し、実接続でも
  `allowed_mentions` の `parse=[]` で無効化します
  （個別許可の対象だけ明示します）。命令数上限10000
  （空のループの反復も数え、実接続ではイベントごとに
  数え直します）とユーザー関数の再帰の深さ上限256で、
  無限ループや深すぎる再帰を日本語エラーで止めます。
  純粋組み込みの結果の大きさにも上限があります。

- Components V2 `layout` の評価と実送信・編集
  （IS_COMPONENTS_V2、content/embeds併用なし）、
  メディア組み込み（`make_image` / `process_image` /
  `overlay_image` / `frame_image` / `image_info`）、
  宣言済み外部コマンド `run_external` に対応します。
  メディア実処理はPNG中心で、他形式の加工・出力は明示エラーです（`image_info` は主要形式のヘッダを判定します）。
  `run_external` は宣言済みコマンドだけをシェルなし・
  最小環境・入出力上限・timeout付きで実行し、
  dry-run/テストでは実行せず明示エラーにします。
  型付きdry-runダミー、`selected_count` / `selected_items` /
  `selected_ids`、モーダル型別値もPython参照実装に
  そろえています。
- コマンド実行制限（guild_ids・contexts・guild_only・
  installs・channel_ids/channel_env・permissions・
  bot_permissions・bot_owner_only・クールダウン）は
  Python版と同じ意味論・案内文で判定します。制限なし
  コマンドは判定を省略します。ハンドラ・schedule
  （per_guild）・reminder・modalにもguild_only /
  bot_owner_only / Bot権限を判定し、autocompleteは
  クールダウンを消費せずに全制限を判定します。登録時はcontexts・
  integration_types・default_member_permissions
  （permissionsのみ）を反映し、guild_ids指定は指定
  サーバーへだけ登録します。
- fail-closed: 未知のIR版・形式、未知の命令・式・演算子・
  組み込み、壊れたstore保存ファイル、トークン未設定、
  認証失敗・特権intent不足は、黙って進めず日本語エラーで
  止めるか案内します。打ち間違いには近い名前の
  「もしかして」候補を付けます。

## 残件

- 実Discord（実トークン・実サーバー）での接続検証。
  Gateway／RESTの実装は入っていますが、実機確認は
  まだです。
- pagesのページ送り操作（実接続は最初のページ表示まで）、
  部品のtimeout・owner_only、モーダル内のテキスト以外の部品。
- シャーディング（大規模Bot向けの分割接続）。
- SQLite利用時はシステムのlibsqlite3が必要。

## CIコマンド

Node.js実行系と出力が一致することと、トークンなし時の
日本語エラーまで確かめる形です（GitHub Actionsの
`csharp-runtime` ジョブで実行します）。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json
dotnet run --project runtimes/csharp-tests -c Release
dotnet build runtimes/csharp -c Release
dotnet run --project runtimes/csharp -c Release --no-build -- /tmp/ir-bot.ir.json --dry-run > /tmp/csharp.json
node runtimes/node/saba-vm.mjs /tmp/ir-bot.ir.json --dry-run > /tmp/node.json
diff /tmp/node.json /tmp/csharp.json
env -u DISCORD_TOKEN dotnet run --project runtimes/csharp -c Release --no-build -- /tmp/ir-bot.ir.json
# 💡 最後は日本語エラーで非ゼロ終了するのが正しい
```

GitHub Actionsでは `actions/setup-dotnet` で `8.0.x` を
入れてから上記を実行してください。
