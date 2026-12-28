# 📌 SabaLang Java実行系

`.saba` を一度中間表現（IR、形式 `sabalang-ir`、対応版 1・2・3・4）へ
コンパイルし、`SabaVm.java` が同じIRを読む実行系です。
未知の版は日本語エラーで拒否します。

外部依存はありません。JSONの読み書きも自前で、JDK標準ライブラリのみを
使います。`javac`／`java` だけで動きます（JDK 11以降。
単一ファイル実行 `java SabaVm.java` もJDK 11以降です）。

## 📌 使い方

リポジトリのルートで、サンプルをIRへコンパイルしてから実行します。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json
javac -encoding UTF-8 -d /tmp/saba-java runtimes/java/SabaVm.java
java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json --dry-run
```

JDK 11以降では、コンパイルせず単一ファイルのまま実行もできます
（文字コードがUTF-8の環境向け）。

```bash
java runtimes/java/SabaVm.java /tmp/ir-bot.ir.json --dry-run
```

dry-runはDiscordへ接続せず、ready／messageハンドラ、commands、
context_menus、prefix_commands、modals、schedules、reminders の順に
実行し、結果のアクション列をUTF-8のJSON 1行で標準出力へ出します。
アクション形式（`kind`／`text`／`ephemeral`／`payload`／`embeds`／
`buttons`／`selects`／`poll`／`pages` 等）と、評価済みpayloadの
キー順はNode.js実行系とそろえています。

### 🌐 実接続

`--dry-run` なしで実行するとDiscordへ実接続します。トークンは
環境変数 `DISCORD_TOKEN` をランタイムだけが読みます
（プログラムからは見えません）。未設定の場合は日本語エラーで止まります。

```bash
DISCORD_TOKEN=... java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json
```

store／history／未実行reminderを残したい場合は、ホスト側だけが
保存先を指定できます。プログラムからは場所が見えません。
reminderの送信先（チャンネル・ギルド・実行者）と発火時刻も同じ
ファイルへ残すため、再起動後も元のチャンネルへ送れます。

```bash
SABA_IR_STORE_PATH=/tmp/saba-store.json \
  DISCORD_TOKEN=... java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json
```

## 📌 対応範囲

- 文: reply／send／update／followup／log／show_modal／defer／
  disable_components／remind／edit_message／typing、if／for／while／
  break／continue／try／throw／stop／return、let／assign（複合代入
  含む）／assign_property／assign_index／reset、式文
- 式: リテラル、テンプレート、変数、レコード、メソッド呼び出し
  （dry-runでは名前を保持）、プロパティ、単項（not／exists／負数）、
  リスト、インデックス、二項演算（比較・算術・contains／in・
  and／orの短絡）
- 組み込み: `append`／`push`（リスト自体を返します）／`len`／
  `count`／`text`／`number`／`integer`／`member_store_for`／
  `guild_store_for`／`append_record`／`recent_records`／
  `count_records`／`reminder_count`／`schedule_reminder`／
  `cancel_reminder`／`list_reminders` とユーザー関数
- 純粋組み込み70件（文字列・数値・レコード・リスト）と日時組み込み
  （`now`／`today`／`timestamp`／`date_parts`／`format_datetime`／
  `add_days` 等、`duration_text` まで）。意味論はNode.js実行系の
  `pureBuiltin` と `datetimeRecord`／`parseMoment` にそろえています
- payload: Embed、ボタン、選択メニュー（string／user／role／
  channel／mentionable）、投票、返信参照（reference）、
  ステッカー、メディアURL、pages（実接続では最初のページを表示）
- store（global／guild／member、初期値・reset・
  member_store_for／guild_store_for）、history（上限で切り詰め）、
  reminder（予約・取消・一覧・遅延実行）、モーダル表示

実接続で対応するもの:

- Gateway接続（Hello／Identify／Resume、ハートビートと応答途切れの
  再接続、切断コード別の日本語エラー、指数バックオフの再接続）
- ready／messageCreate／interactionCreate（スラッシュコマンド、
  command_groupの入れ子、context menu、ボタン、選択メニュー、
  モーダル送信）
- スラッシュコマンドとcontext menuの登録（全体用と
  サーバー限定用を分け、オプション型・選択肢・最小／最大・
  文字数制限・channel_types・contexts・integration_types・
  default_member_permissions・ローカライズ名を含む。
  guild_ids指定は指定サーバーへだけ登録）
- コマンド実行制限（guild_ids・contexts・guild_only・
  installs・channel_ids/channel_env・permissions・
  bot_permissions・bot_owner_only・クールダウン）を
  Python版と同じ意味論・案内文で判定。制限なしコマンドは
  判定を省略
- reply／followup／update／send／edit_message／typing／defer／
  show_modal／disable_components、Embed・ボタン・選択メニュー・
  投票・返信参照・メディアURL・ステッカーの送信
- owner_onlyの部品の実行者確認と、timeout経過後の部品の無効化
  （どちらもプロセス内の記録によるため、再起動後は効きません）
- scheduleの周期実行（intervalとdaily。dailyは宣言のタイムゾーン、
  per_guildは参加ギルドごと）、reminderの遅延実行
- prefixコマンド（名前・別名、最後のオプションは残り全部を受ける）
- store保存（`SABA_IR_STORE_PATH`）

## 🔐 安全機構

他実行系と共通です。

- 命令数上限 10000（ループの反復も数えます）。実接続では1回の
  呼び出しごとに数え直し、超えたら日本語エラーで止めます。
  関数呼び出しの深さとJSONの入れ子にも上限があります。
- メンションは許可宣言（allow_mentions／allow_targets）がない限り
  無効化します（本文の `@everyone`／`@here` をそのまま出さず、
  送信時も `allowed_mentions` の `parse` は空が既定です）。
- 任意コード実行、無制限のファイル／ネットワークアクセス、プロセス
  起動、環境変数読み取りの逃げ道は、中間表現の命令にも実行系の
  機能にも入れていません。
- 読む環境変数は、実接続時の `DISCORD_TOKEN`、ホストがstore
  保存先を指定する `SABA_IR_STORE_PATH`、制限判定で
  owner_env・channel_envに指定されたものだけです。
  秘密らしい名前は制限判定に使わず、値は表示しません。
  トークンはログやエラーへ出しません。
- 接続先は固定です。REST APIは `discord.com` のみ、Gatewayは
  Discord APIが返した `discord.com`／`discord.gg` 系ホストの
  `wss` だけへ接続します。プログラムから接続先は変えられません。

## 📌 JDAを使わない判断

実接続にJDA（Java Discord API）は使わず、JDK標準ライブラリのみ
（`java.net.http.HttpClient` とWebSocket）でGatewayとREST APIへ
直接接続します。理由は、JDAの依存バージョン固定と、その依存
ツリーの検証（取得元・脆弱性・ライセンス確認）をこの実行系の
配布範囲では行えないためです。検証できない依存を入れるより、
標準ライブラリだけで安全に配布できる形を優先しました。
その代わり、Gatewayの再接続・Resume・ハートビート、RESTの
レート制限（429の `retry_after` を待って再試行）も自前で実装して
います。

## 📌 残件

- 実Discord接続での目視確認（この追加時点では未実施。dry-runの
  Node.js実行系との出力一致と、トークンなし時の日本語エラーまで
  確認済みです）
- pagesのページ送り（実接続では最初のページの表示まで）
- ready／message／button／select／modal以外のハンドライベント
  （presence_update等）は受け付けません
- オートコンプリートの候補返却（空の候補を返します）
- owner_only／timeoutの記録はプロセス内のみ（再起動後は効きません）
- botのpresence（ステータス・アクティビティ）表示

## 🧪 CIコマンド

CIの `java-runtime` ジョブで次を実行します（javac、制限判定
テスト、dry-run出力のNode.js実行系との一致、トークンなし時の
日本語エラー確認）。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json
javac -encoding UTF-8 -d /tmp/saba-java runtimes/java/SabaVm.java runtimes/java/SabaVmRestrictionsTest.java
java -cp /tmp/saba-java SabaVmRestrictionsTest
java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json --dry-run
env -u DISCORD_TOKEN java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json
```
