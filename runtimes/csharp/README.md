# 📌 中間表現（IR）のC#実行系

`.saba` を `saba compile` で中間表現（IR、形式 `sabalang-ir`）へ
変換し、この実行系が同じIRを読む形です。Python・Node.js・Go の
各実行系と意味論とdry-runアクション形式をそろえています。

現在は **dry-runのみ** です。Discord.Netへの実接続は入れていません。

## 実接続を入れていない理由と代替

Discord.Netは外部依存になるため、バージョンの固定（ロック）と
脆弱性の監査、さらに実Discord（トークン・実サーバー）での
接続検証を整える必要があります。いずれも現時点では用意できて
いないため、検証できない実接続を入れる代わりにdry-runで
意味論を通す形にしています（Go実行系のdiscordgoと同じ方針）。

実接続する場合は、次のどちらかを使ってください。

- Node.js実行系（`runtimes/node/saba-vm.mjs`、discord.js接続）
- Python版（discord.py接続）

## 使い方

前提は .NET 8 SDK です。外部依存はなく、標準ライブラリの
`System.Text.Json` だけでビルドできます。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json
dotnet run --project runtimes/csharp -- /tmp/ir-bot.ir.json --dry-run
```

ビルドだけする場合は次のとおりです。

```bash
dotnet build runtimes/csharp -c Release
dotnet runtimes/csharp/bin/Release/net8.0/saba-vm.dll /tmp/ir-bot.ir.json --dry-run
```

`--dry-run` を付けない場合も実接続はせず、未実装であることと
代替（Node.js実行系・Python版）を日本語で知らせて終わります。
このときもトークンは読みません。

dry-runは `ready` / `message` ハンドラ、コマンド、
コンテキストメニュー、プレフィックスコマンド、モーダル送信、
スケジュール、リマインダー本体の順に1件ずつ実行し、
アクションをUTF-8のJSON1行で標準出力へ出します。
必須オプションとモーダル入力、リマインダー引数には
「テスト」が渡ります。

storeをファイルへ残したい場合は、ホスト側で
`SABA_IR_STORE_PATH` に保存先を指定してください。
指定がない場合はメモリ内だけで保持します。保存先は
プログラムからは見えません。

## 対応範囲

- IRの版1・2・3（現在のコンパイラは版3を出す）。
  未知の版と違う形式は日本語エラーで拒否します。
- ハンドラ（ready / message / modal / button等）、
  スラッシュコマンド（command_groupのサブコマンド含む）、
  コンテキストメニュー、プレフィックスコマンド（別名含む）、
  モーダル（宣言・show_modal・送信）、スケジュール、
  リマインダー（remind文と本体）。
- 文: reply / send / update / followup / defer / log /
  show_modal / remind / disable_components、if / for / while /
  break / continue / try・catch・finally / throw / stop /
  return、let / assign（`+=` 等）/ assign_property / reset /
  expr。
- 式: リテラル、テンプレート、変数、レコード、メソッド
  （dry-runでは名前を保持）、プロパティ、単項・二項演算
  （比較・算術・contains / in・and / or）、リスト、添字、
  呼び出し。
- 組み込み: `append` / `len` / `count` / `text` / `number` /
  `integer` / `member_store_for` / `guild_store_for` /
  `append_record` / `recent_records` / `count_records` /
  `reminder_count` / `schedule_reminder` / `cancel_reminder` /
  `list_reminders` とユーザー関数。
- store（guild / member / global、既定値・reset）、
  history（上限で古い順に落とす）、未実行リマインダーの保持。
  履歴とリマインダーはstoreの保存ファイルにも残ります。
- Embed・ボタンのpayload（許可宣言がない限り
  `@everyone` / `@here` を無効化）。

## 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
C#実行系でもこの前提は変わりません。

- 逃げ道なし: 任意コード実行、無制限のファイル／
  ネットワークアクセス、プロセス起動、環境変数やトークンの
  読み取りは、IRの命令にも実行系の機能にもありません。
  読む環境変数はホスト指定の `SABA_IR_STORE_PATH` だけで、
  トークンは実接続しないため読みません。
- 安全側の既定値: メンションは許可宣言がない限り無効化
  します。命令数上限10000（空のループの反復も数えます）と
  ユーザー関数の再帰の深さ上限256で、無限ループや
  深すぎる再帰を日本語エラーで止めます。
- fail-closed: 未知のIR版・形式、未知の命令・式・演算子・
  組み込み、壊れたstore保存ファイルは、黙って進めず
  日本語エラーで止めます。打ち間違いには近い名前の
  「もしかして」候補を付けます。

## 残件

- Discord.Net実接続（依存の固定と監査、コマンド登録、
  interaction・ボタン・モーダル応答、実Discordでの検証）。
  それまではNode.js実行系かPython版で実接続してください。
- スケジュールの周期実行とリマインダーの遅延実行
  （dry-runでは記録と本体の1回実行のみ）。
- CIへの組み込み（下記コマンドをそのまま使えます）。

## CIコマンド

Node.js実行系と出力が一致することまで確かめる形です。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba --out /tmp/ir-bot.ir.json
dotnet build runtimes/csharp -c Release
dotnet run --project runtimes/csharp -c Release --no-build -- /tmp/ir-bot.ir.json --dry-run > /tmp/csharp.json
node runtimes/node/saba-vm.mjs /tmp/ir-bot.ir.json --dry-run > /tmp/node.json
diff /tmp/node.json /tmp/csharp.json
```

GitHub Actionsでは `actions/setup-dotnet` で `8.0.x` を
入れてから上記を実行してください。
