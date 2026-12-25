# 📌 SabaLang Java実行系（dry-run）

`.saba` を一度中間表現（IR、形式 `sabalang-ir`、対応版 1・2・3）へ
コンパイルし、`SabaVm.java` が同じIRを読む実行系です。
未知の版は日本語エラーで拒否します。

外部依存はありません。JSONパーサ／出力も自前で、標準ライブラリのみを
使います。`javac`／`java` だけで動きます（JDK 8以降。
単一ファイル実行 `java SabaVm.java` はJDK 11以降）。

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
`buttons` 等）はNode.js実行系・Go実行系とそろえています。

store／history／未実行reminderを残したい場合は、ホスト側だけが
保存先を指定できます。プログラムからは場所が見えません。

```bash
SABA_IR_STORE_PATH=/tmp/saba-store.json \
  java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json --dry-run
```

## 📌 対応範囲

- 文: reply／send／update／followup／log／show_modal／defer／
  disable_components／remind、if／for／while／break／continue／
  try／throw／stop／return、let／assign（複合代入含む）／
  assign_property／reset、式文
- 式: リテラル、テンプレート、変数、レコード、メソッド呼び出し
  （dry-runでは名前を保持）、プロパティ、単項（not／exists／負数）、
  リスト、インデックス、二項演算（比較・算術・contains／in・
  and／orの短絡）
- 組み込み: `append`／`len`／`count`／`text`／`number`／`integer`／
  `member_store_for`／`guild_store_for`／`append_record`／
  `recent_records`／`count_records`／`reminder_count`／
  `schedule_reminder`／`cancel_reminder`／`list_reminders` と
  ユーザー関数
- store（global／guild／member、初期値・reset・
  member_store_for／guild_store_for）、history（上限で切り詰め）、
  reminder（予約・取消・一覧。dry-runでは発火せず記録だけ）、
  Embed／ボタンpayload、モーダル表示アクション

## 🔐 安全機構

他実行系と共通です。

- 命令数上限 10000（ループの反復も数えます）。超えたら日本語エラーで
  止めます。関数呼び出しの深さとJSONの入れ子にも上限があります。
- メンションは許可宣言（allow_mentions）がない限り無効化します
  （`@everyone`／`@here` をそのまま出さない）。
- 任意コード実行、無制限のファイル／ネットワークアクセス、プロセス
  起動、環境変数／トークン読み取りの逃げ道は、中間表現の命令にも
  実行系の機能にも入れていません。
- 実接続しないためトークンは読みません。読む環境変数は、ホストが
  store保存先を指定する `SABA_IR_STORE_PATH` だけで、dry-run時のみ
  使います。

## 📌 JDA実接続について（残件）

JDA（Java Discord API）への実接続は入れていません。理由は、JDAの
依存バージョン固定と、その依存ツリーの検証（取得元・脆弱性・
ライセンス確認と実接続テスト）をこの実行系の追加範囲では
行えないためです。検証できない依存を入れて実接続するより、
dry-runで意味論をそろえる形を先に固定します。

実接続したい場合は代替として、Node.js実行系（discord.js接続あり）か
Python版（discord.py）を使ってください。

```bash
node runtimes/node/saba-vm.mjs /tmp/ir-bot.ir.json --dry-run
# 実接続はNode.js実行系かPython版で（トークンは環境変数から）
```

`--dry-run` なしで実行した場合は、その旨を日本語で案内して終了します
（トークンは読みません）。

残件:

- JDA実接続（依存固定・監査・実接続テストが前提。ready／message／
  interaction、スラッシュコマンド登録、scheduleの周期実行、
  reminderの発火、ボタン／モーダル送信の受付）
- CIへの組み込み（下記コマンドをCIジョブへ足す。現時点では未追加）

## 🧪 CIコマンド

Go実行系のCIジョブと同じ形で、JDKを用意したうえで次を実行します。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json
PYTHONPATH=src python3 -m sabalang.cli compile examples/ping.saba --out /tmp/ping.ir.json
javac -encoding UTF-8 -d /tmp/saba-java runtimes/java/SabaVm.java
java -cp /tmp/saba-java SabaVm /tmp/ir-bot.ir.json --dry-run
java -cp /tmp/saba-java SabaVm /tmp/ping.ir.json --dry-run
```
