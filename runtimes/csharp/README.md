# 📌 中間表現（IR）のC#実行系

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

dry-runは `ready` / `message` ハンドラ、コマンド、
コンテキストメニュー、プレフィックスコマンド、モーダル送信、
スケジュール、リマインダー本体の順に1件ずつ実行し、
アクションをUTF-8のJSON1行で標準出力へ出します。
必須オプションとモーダル入力、リマインダー引数には
「テスト」が渡ります。出力はNode.js実行系と一致します。

storeをファイルへ残したい場合は、ホスト側で
`SABA_IR_STORE_PATH` に保存先を指定してください。
指定がない場合はメモリ内だけで保持します。保存先は
プログラムからは見えません。未実行リマインダーと履歴も
同じファイルへ残り、再起動後にリマインダーを仕掛け直します
（期限切れ分は `reminder_restart` の指定どおり、
`fire` なら即実行、`skip` なら片付けます）。

## 対応範囲

- IRの版1・2・3・4（現在のコンパイラは版4を出す）。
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
  （実接続では最初のページ表示まで）。
- 実接続: Gateway（Identify / Resume / ハートビート /
  再接続、特権intent不足時の日本語案内）、コマンド登録
  （全体・サーバー別、サブコマンド、コンテキストメニュー、
  権限・contexts・installs・ローカライズ）、
  ready / messageCreate / interactionCreate
  （スラッシュ・コンテキストメニュー・ボタン・選択メニュー・
  モーダル送信）、reply / followup / update / send /
  edit_message / typing / defer / show_modal /
  disable_components、presence表示、429レート制限の再試行。

## 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
C#実行系でもこの前提は変わりません。

- 逃げ道なし: 任意コード実行、無制限のファイル／
  ネットワークアクセス、プロセス起動、環境変数の読み取りは、
  IRの命令にも実行系の機能にもありません。読む環境変数は
  ホスト指定の `SABA_IR_STORE_PATH`、実接続時のみ
  ランタイムだけが読む `DISCORD_TOKEN`、制限判定で
  owner_env・channel_envに指定されたものだけです。
  秘密らしい名前は制限判定に使わず、値は表示しません。
  接続先はRESTが `discord.com` 固定、GatewayはDiscordが
  返した `wss://*.discord.gg` 系だけを許可します。
- 安全側の既定値: メンションは許可宣言がない限り
  `@everyone` / `@here` を無効化し、実接続でも
  `allowed_mentions` の `parse=[]` で無効化します
  （個別許可の対象だけ明示します）。命令数上限10000
  （空のループの反復も数え、実接続ではイベントごとに
  数え直します）とユーザー関数の再帰の深さ上限256で、
  無限ループや深すぎる再帰を日本語エラーで止めます。
  純粋組み込みの結果の大きさにも上限があります。
- コマンド実行制限（guild_ids・contexts・guild_only・
  installs・channel_ids/channel_env・permissions・
  bot_permissions・bot_owner_only・クールダウン）は
  Python版と同じ意味論・案内文で判定します。制限なし
  コマンドは判定を省略します。登録時はcontexts・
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
  部品のtimeout・owner_only、オートコンプリート候補の
  生成、モーダル内のテキスト以外の部品。
- ready / message / interaction以外のイベント
  （presence_update等）の実接続ハンドラ。
- シャーディング（大規模Bot向けの分割接続）。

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
