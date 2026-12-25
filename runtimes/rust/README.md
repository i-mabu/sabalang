# 📌 SabaLang Rust実行系

`.saba` をコンパイルした中間表現（IR、形式 `sabalang-ir`、対応版
1・2・3）を読み、dry-run実行するRust実行系です。未知の版は
日本語エラーで拒否します。

外部クレートは使いません。JSONの読み書きも含めて `main.rs`
1ファイルで完結し、`rustc` だけでビルドできます。

## 💡 serenity実接続について

Discordへの実接続（serenity）は未実装で、この実行系はdry-run
専用です。依存クレートのバージョン固定（`Cargo.lock` 等）と
実接続の検証が整っていない状態で接続コードを入れると、
安全機構（メンション無効化・命令数上限など）の強さが
実行系ごとに変わってしまうため、検証できる形になるまで
入れていません。

実接続したい場合は、Node.js実行系
（`runtimes/node/saba-vm.mjs`、discord.js接続）かPython版を
使ってください。`--dry-run` を付けずに実行すると、その旨を
表示して終了します。トークンは読みません。

## 💡 使い方

```bash
# IRへコンパイルする
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba \
  --out /tmp/ir-bot.ir.json

# rustcだけでビルドする（外部クレートなし）
rustc --edition=2021 -D warnings -O \
  -o /tmp/saba-vm-rust runtimes/rust/main.rs

# dry-run実行（標準出力はUTF-8のJSON1行）
/tmp/saba-vm-rust /tmp/ir-bot.ir.json --dry-run
```

dry-runは ready / message ハンドラ、commands、context_menus、
prefix_commands、modals、schedules、reminders の順に実行し、
アクション（reply / log / send / show_modal / remind 等）の
JSON配列を1行で出します。順序とアクション形式はNode.js・Go
実行系とそろえています。

storeの保存先ファイルは、ホストが環境変数
`SABA_IR_STORE_PATH` で指定した場合だけ読み書きします。
プログラムからは場所が見えません。

## 💡 対応範囲

- IR版1・2・3（形式 `sabalang-ir`）。未知の版・形式は拒否。
- ハンドラ（ready / message / modal / button等）、
  スラッシュコマンド（command_groupのサブコマンドを含む）、
  context_menu、prefix_command（別名を含む）、modal
  （show_modalと送信ハンドラ）、schedule、reminder。
- 文: reply / send / update / followup / defer / log /
  show_modal / remind / disable_components、let / assign /
  assign_property / reset、if / for / while / break /
  continue / try / throw / stop / return / expr。
- 式: literal / template / var / property / method / unary /
  binary / list / record / index / call。
- 組み込み: append / len / count / text / number / integer /
  member_store_for / guild_store_for、append_record /
  recent_records / count_records、reminder_count /
  schedule_reminder / cancel_reminder / list_reminders。
  ユーザー関数にも対応します。
- store（guild / member / global、項目の代入・reset）、
  history（上限で古い記録を落とす）、reminderの予約・取消・
  一覧、Embed・ボタン等のペイロード。

## 🔐 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
Rust実行系でもこの前提は変わりません。

- 逃げ道なし: 任意コード実行、ファイルやネットワークへの
  無制限アクセス、プロセス起動、環境変数やトークンの
  読み取りは、IRの命令にも実行系の機能にも入れていません。
  読み書きするのは、引数で渡されたIRファイルと、ホストが
  `SABA_IR_STORE_PATH` で指定した保存先ファイルだけです。
  実接続しないためトークンは読みません。
- メンションは許可宣言（allow_mentions）がない限り
  `@everyone` / `@here` を無効化します。
- 命令数上限は10000で、無限ループは日本語エラーで止めます。
  式・呼び出し・JSONの入れ子にも上限があります。
- エラー文は日本語で、近い名前が1件だけある場合は
  「もしかして」候補を出します。

## 💡 残件

- serenityによる実接続（依存の固定と監査、実接続での検証を
  整えたうえで、同じ命令表へ足す形で追加する）。
- scheduleの周期実行とreminderの遅延実行は、dry-runでは
  1件ずつの実行と予約の記録までです。実接続側の責務として
  Node.js実行系・Python版にあります。
- IRへ変換できない構文（Discord操作の文など）は
  コンパイル時に日本語エラーになります。Python版では
  そのまま実行できます。

## 🧪 CIコマンド

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba \
  --out /tmp/ir-bot.ir.json
rustc --edition=2021 -D warnings -O \
  -o /tmp/saba-vm-rust runtimes/rust/main.rs
/tmp/saba-vm-rust /tmp/ir-bot.ir.json --dry-run
```

Node.js実行系と結果が一致するかは、次で確かめられます。

```bash
node runtimes/node/saba-vm.mjs /tmp/ir-bot.ir.json --dry-run \
  > /tmp/node-actions.json
/tmp/saba-vm-rust /tmp/ir-bot.ir.json --dry-run \
  > /tmp/rust-actions.json
python3 -c "import json; \
  assert json.load(open('/tmp/node-actions.json')) == \
  json.load(open('/tmp/rust-actions.json'))"
```
