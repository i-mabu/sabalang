# 📌 中間表現（IR）と各言語の実行系

Javaの方式を参考に、`.saba` を一度中間表現（バイトコード相当）へ
コンパイルし、各言語の実行系（VM相当）が同じ中間表現を読む形に
します。初心者は `.saba` を書き、IRを直接編集する使い方は
主たる導線にしません。

```text
bot.saba ── saba compile ──> bot.ir.json ──┬─ Python実行系（参照実装）
                                           ├─ Node.js実行系（discord.js接続）
                                           ├─ TypeScript実行系
                                           ├─ Go実行系（dry-run）
                                           ├─ C#実行系（dry-run）
                                           ├─ Java実行系（dry-run）
                                           └─ Rust実行系（dry-run）
```

## 方式の比較と結論

| 方式 | 実装量 | 保守 | エラー文 | 配布 |
|---|---|---|---|---|
| トランスパイル（各言語コード生成） | 言語ごとに生成器 | 生成コードの読みやすさ維持が要る | 生成コード側で崩れやすい | 生成物が読める利点 |
| ランタイム移植 | 言語ごとに全体 | 二重・三重化が最大 | 言語ごとに再実装 | 単体配布しやすい |
| ブリッジ（Python子プロセス） | 小さい | Python依存が残る | 維持できる | Python同梱が要る |
| 共通中間表現（採用） | IR仕様＋言語ごとの実行系 | 意味論はIRに一本化 | 行番号と日本語文をIRに保持 | IRファイル1つを各実行系で共有 |

## 言語ごとの対応範囲

| 言語 | 実行系 | dry-run | 実Discord接続 | 主な対応 |
|---|---|---|---|---|
| Python | `src/sabalang/ir_vm.py`、本体はdiscord.py | 対応 | 本体で対応 | 参照実装。IRの意味論の正本 |
| Node.js | `runtimes/node/saba-vm.mjs` | 対応 | discord.jsで対応 | slash／context menu／prefix／button／modal／schedule／reminder、Embed・ボタンpayload |
| TypeScript | `runtimes/typescript/` | 対応 | discord.jsで対応 | 型付き入口。依存はpackage-lockで固定 |
| Go | `runtimes/go/main.go` | 対応 | 未対応 | 標準ライブラリのみ。discordgoは依存固定・監査・実接続検証を整えてから追加 |
| C# | `runtimes/csharp/` | 対応 | 未対応 | 外部依存なし。Discord.Netは依存固定と検証を整えてから追加 |
| Java | `runtimes/java/` | 対応 | 未対応 | 外部依存なし。JDAは依存固定と検証を整えてから追加 |
| Rust | `runtimes/rust/` | 対応 | 未対応 | 外部クレートなし。serenityは依存固定と検証を整えてから追加 |

dry-run対応の言語でも、IRの宣言・文・式・store・history・
reminder・Embed／ボタンpayloadは同じ意味で実行します。
実接続が未対応の言語でBotを動かす場合は、Python本体か
Node.js実行系を使ってください。Go／C#／Java／Rustの実接続を
入れない理由は、Discordライブラリの依存を固定し、脆弱性監査と
実接続検証まで含めて安全に配布する形がまだ整っていないためです。
依存を雑に足すと、初心者が古い・危ない版を掴む危険があるため、
dry-runで意味をそろえたうえで段階的に追加します。

## 現在の対応範囲

- IRの版は3。各実行系は版1・2・3を読み、未知の版は
  日本語エラーで拒否する
- bot宣言（intents・プレゼンス・prefix・timezone・
  reminder_restart）、`on ready` / `on message` /
  `on button` / `on modal` 等のハンドラ
- スラッシュコマンドとオプション（選択肢・制限・
  オートコンプリート名を含む）、command_group（サブコマンド）
- context_menu（user／message）、prefix_command（別名・接頭辞）
- 関数、reply / send / update / followup / defer / log、
  if / for / while / break / continue / try / throw、変数と式
  （レコード・メソッド呼び出しを含む）
- Embed・ボタンpayload（content、Embed項目・field、ボタン、
  timeout、owner_only、allow_mentions、allow_targets）
- store（guild / member / global、項目の代入・reset・
  member_store_for / guild_store_for）。保存先ファイルは
  ホストが指定した場合だけ実行系が書き、プログラムからは
  場所が見えない
- history（limit・shared、append_record / recent_records /
  count_records）
- schedule（daily / interval）。Node.js実接続では周期実行し、
  dry-runでは1件ずつ実行できる
- reminder（宣言、remind文、schedule_reminder /
  cancel_reminder / list_reminders / reminder_count）。
  Node.js実接続では遅延実行し、dry-runでは本体を1件ずつ
  実行できる
- modal（宣言・show_modal・送信ハンドラ）。Node.js実接続では
  入力フォームを表示し、送信値を受け取る
- 選択メニュー、ページ送り、Components V2レイアウト、投票、
  添付・ステッカー・メディアURL、返信参照、Discord操作の文は
  IR未対応で、変換時に原因と次の一手を含む日本語エラーになる。
  Python版ではそのまま実行できる

## IR仕様

### 全体

IRはUTF-8のJSONオブジェクトです。

| キー | 型 | 内容 |
|---|---|---|
| `format` | string | 常に `sabalang-ir` |
| `version` | number | 現在は `3`。実行系は未知の版を拒否する |
| `bot` | object | `name`、`intents`、プレゼンス、`prefix`、`timezone`、`reminder_restart` |
| `handlers` | array | `event`、`target_id`、`permissions`、`guild_only`、`body`、`line` |
| `commands` | array | スラッシュコマンド。`path` はサブコマンド経路 |
| `command_groups` | array | グループの入れ子と登録用メタデータ |
| `context_menus` | array | `kind` は `context_user` / `context_message` |
| `prefix_commands` | array | `aliases`、`prefix`、オプションを含む |
| `stores` | array | `scope`、`shared`、`fields` |
| `histories` | array | `name`、`limit`、`shared` |
| `schedules` | array | `kind` は `daily` / `interval` |
| `reminders` | array | `name`、`params`、`param_types`、`body` |
| `modals` | array | `id`、`title`、`fields` |
| `functions` | array | `name`、`params`、`body` |

古いIRには新しいキーが無い場合があります。実行系は欠けた配列を
空として扱い、未知の版だけを拒否してください。未知の命令・式・
組み込みは黙って無視せず、行番号付き日本語エラーにしてください。

### 文（statement）

各文は `op` と `line` を持ちます。

| `op` | 主なキー | 意味 |
|---|---|---|
| `reply` / `update` / `followup` | `value`、`payload`、`ephemeral` | 返信・更新・追加送信 |
| `send` | `channel`、`value`、`payload` | チャンネルへ送信 |
| `log` | `value`、`level` | ログ出力 |
| `if` | `condition`、`then`、`else` | 条件分岐 |
| `let` / `assign` | `name`、`value`、`assign_op` | 変数への代入 |
| `assign_property` | `target`、`name`、`value`、`assign_op` | store項目などへの代入 |
| `reset` | `target` | store項目を既定値へ戻す |
| `show_modal` | `modal`、`defaults` | モーダル表示 |
| `defer` | `ephemeral`、`thinking` | 考え中表示 |
| `disable_components` | なし | 部品を無効化 |
| `remind` | `name`、`args`、`delay_seconds`、`at_text` | リマインダー予約 |
| `for` | `name`、`value_name`、`iterable`、`body` | 繰り返し |
| `while` | `condition`、`body` | 条件繰り返し |
| `break` / `continue` / `stop` | なし | 制御の流れ |
| `return` | `value` | 関数から戻る |
| `try` | `body`、`catch_name`、`catch_body`、`finally_body`、`has_catch` | 例外処理 |
| `throw` | `value` | 例外を投げる |
| `expr` | `value` | 式文 |

`payload` は `null` か、`content`（式またはnull）、`embeds`、
`buttons`、`timeout`、`owner_only`、`allow_mentions`、
`allow_targets` を持つオブジェクトです。Embedは `items`
（`[キー, 式, 行]` の並び）と `fields`（`name` / `value` の式、
`inline`）を持ちます。ボタンは `id`、`label`（式）、`style`、
`url`（式またはnull）、`emoji`（式またはnull）、`disabled`、
`persistent` を持ちます。

dry-runのアクションでは、評価済みpayloadを `payload`、`embeds`、
`buttons` として出し、本文は `text` に入れます。

### 式（expression）

各式は `kind` と `line` を持ちます。

| `kind` | 主なキー | 意味 |
|---|---|---|
| `literal` | `value` | 文字列・数値・真偽値・null |
| `template` | `parts` | 文字列と式の並び |
| `var` | `name` | 変数参照 |
| `property` | `target`、`name` | プロパティ参照 |
| `unary` | `op`、`operand` | `not`、`exists`、単項マイナス |
| `binary` | `op`、`left`、`right` | 比較・算術・`and` / `or` / `contains` / `in` |
| `list` | `items` | リスト |
| `record` | `items` | `[キー, 式]` の並び |
| `index` | `target`、`index` | 添字参照 |
| `call` | `name`、`args` | 組み込みまたはユーザー関数 |
| `method` | `target`、`name`、`args` | 対象のメソッド呼び出し |

組み込みは `append`、`len`、`count`、`text`、`number`、
`integer`、`member_store_for`、`guild_store_for`、
`append_record`、`recent_records`、`count_records`、
`reminder_count`、`schedule_reminder`、`cancel_reminder`、
`list_reminders` です。知らない名前のエラーには、近い名前が
1件だけある場合に「もしかして ○○ ですか」を付けてください。

### dry-runの実行順とアクション

各実行系のdry-runは、同じ入力で同じアクション列を出すため、
次の順で実行します。

1. `ready` ハンドラ
2. `message` ハンドラ（本文は「おはよう」）
3. スラッシュコマンド（必須オプションは「テスト」）
4. context_menu
5. prefix_command（必須オプションは「テスト」）
6. modal送信（入力値は「テスト」）
7. schedule
8. reminder本体（引数は「テスト」）

アクションはJSON配列で、主な `kind` は `reply`、`send`、
`update`、`followup`、`log`、`show_modal`、`defer`、
`disable_components`、`remind` です。標準出力はUTF-8の
JSON1行に固定してください。

### 新しいランタイムを書く手順

1. `format` と `version` を検査し、未知の版を日本語エラーで拒否する
2. 値の型をJSONの値（null・真偽値・数値・文字列・配列・
   オブジェクト）へそろえる
3. 文・式・組み込みを上記の表どおり実装し、命令数上限10000と
   メンション無効化を入れる
4. store・history・reminderの保存先はホスト指定時だけ書き、
   プログラムから場所を見せない
5. `examples/ir-bot.saba` をコンパイルし、dry-runのアクションが
   Python／Node.js実行系と一致することを確かめる
6. 実接続を足す場合は、トークンをランタイムだけが環境変数から
   読み、Discordライブラリの依存を固定して監査する

## 使い方

```bash
saba compile examples/ir-bot.saba --out ir-bot.ir.json
node runtimes/node/saba-vm.mjs ir-bot.ir.json --dry-run
go run runtimes/go/main.go ir-bot.ir.json --dry-run
```

各言語の入口とビルド方法は、それぞれの
`runtimes/<言語>/README.md` を参照してください。実接続は
Python本体、Node.js実行系、TypeScript実行系を使います。Node.js／TypeScript実接続では
トークンを環境変数 `DISCORD_TOKEN` で渡します。

## 安全機構と初心者向けの方針

sabalangは安全機構の上で動作する初心者向け言語であり、
上級者向けの機能はよほどのことがない限り追加しません。
どの言語の実行系でもこの前提は変わりません。

- 逃げ道を用意しない: 任意コード実行、ファイルや
  ネットワークへの無制限アクセス、プロセス起動、
  環境変数やトークンの読み取りは、IRの命令にも実行系の
  機能にも入れない。トークンは実接続ランタイムが環境変数から
  読むだけで、プログラムからは見えない
- 安全側の既定値: メンションは許可宣言がない限り無効化する。
  命令数上限（10000）を全実行系で共通にし、無限ループは
  日本語エラーで止める。Discord API呼び出しはIRの高水準命令の
  範囲に限られ、実行系ごとに安全機構の強さが変わらないように
  する。危険な機能は明示的に有効化するまで無効で、判断できない
  場合は止める（fail-closed）
- 初心者向けの導線: エラー文は日本語で分かりやすく、
  「もしかして」候補とサンプル索引の学ぶ順序を優先する。
  IRや生成コードを直接編集する使い方は主たる導線にせず、
  `.saba` を書いて `saba compile` する形を正とする
