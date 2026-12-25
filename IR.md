# 📌 中間表現（IR）と各言語の実行系

Javaの方式を参考に、`.saba` を一度中間表現（バイトコード相当）へ
コンパイルし、Python・Node.js・Go の各実行系（VM相当）が
同じ中間表現を読む形にします。

```text
bot.saba ── saba compile ──> bot.ir.json ──┬─ Python実行系（discord.py）
                                           ├─ Node.js実行系（discord.js）
                                           └─ Go実行系（discordgo接続は後から追加）
```

## 方式の比較と結論

| 方式 | 実装量 | 保守 | エラー文 | 配布 |
|---|---|---|---|---|
| トランスパイル（JS/Goコード生成） | 言語ごとに生成器 | 生成コードの読みやすさ維持が要る | 生成コード側で崩れやすい | 生成物が読める利点 |
| ランタイム移植 | 言語ごとに全体（約3.6万行） | 二重・三重化が最大 | 言語ごとに再実装 | 単体配布しやすい |
| ブリッジ（Python子プロセス） | 小さい | Python依存が残る | 維持できる | Python同梱が要る |
| 共通中間表現（採用） | IR仕様＋言語ごとの実行系 | 意味論はIRに一本化 | 行番号と日本語文をIRに保持 | IRファイル1つを各実行系で共有 |

生成コードが読める利点より、実行系を増やしやすく意味論を
一本化できる中間表現を取ります。

## 中間表現の設計

- 形式はJSON。`format: "sabalang-ir"` と `version` を持ち、
  実行系は未知の版を日本語エラーで拒否する。後方互換は
  版を上げて管理し、古い実行系が新しいIRを黙って誤実行しない。
- 命令の粒度は文単位（`reply` / `log` / `if` / `let` /
  `assign` / `for` / `while` / `stop` / `return` / `expr`）。
  Discord API呼び出しは高水準命令として表し、各実行系が
  discord.py / discord.js / discordgo へ接続する。
- 式は木構造（literal / template / var / property / unary /
  binary / list / index / call）。値はJSONの値そのままで受け渡す。
- 全ての命令と式が行番号（`line`）を持ち、日本語エラーへつなげる。
- 未対応の構文は黙って落とさず、変換時に行番号付き
  日本語エラーで知らせる。Python版ではそのまま実行できる。

## 各実行系の責務

- Python実行系（`src/sabalang/ir_vm.py`）: 参照実装。
  既存のPython版（インタプリタ＋discord.py）はそのまま残し、
  IR実行系は意味論の正本としてテストで固定する。
  既存テスト593件はPython版のまま共有し、IR分は追加テストで
  同じサンプル（ping / greeting）の結果一致を確かめる。
- Node.js実行系（`runtimes/node/saba-vm.mjs`）: IRを読み、
  dry-run実行と discord.js 接続（ready / messageCreate /
  interactionCreate、スラッシュコマンド登録）を行う。
- Go実行系（`runtimes/go/main.go`）: 同じIRを読む。
  標準ライブラリのみでdry-run実行（ハンドラ・コマンド・
  store・schedule・modal）までを通し、discordgo接続は
  同じ命令表へ足す形で後から追加する。CIで実実行する。

## 使い方

```bash
saba compile examples/ir-bot.saba --out ir-bot.ir.json
node runtimes/node/saba-vm.mjs ir-bot.ir.json --dry-run
go run runtimes/go/main.go ir-bot.ir.json --dry-run
DISCORD_TOKEN=... node runtimes/node/saba-vm.mjs ping.ir.json
```

## 現在の対応範囲

- IRの版は2。各実行系は版1と版2の両方を読み、未知の版は
  日本語エラーで拒否する。
- bot宣言（intents・プレゼンス）、`on ready` / `on message` /
  `on modal` 等のハンドラ、スラッシュコマンドとオプション
  （選択肢・制限・オートコンプリート名を含む）、
  command_group（サブコマンド）、関数、reply / send /
  update / followup / defer / log、if / for / while /
  break / continue / try / throw、変数と式（レコード・
  メソッド呼び出しを含む）。
- store（guild / member / global、項目の代入・reset・
  member_store_for / guild_store_for）。保存先ファイルは
  ホストが `SABA_IR_STORE_PATH` 等で指定した場合だけ
  実行系が書き、プログラムからは場所が見えない。
- schedule（daily / interval）。Node.js実接続では周期実行し、
  Python・Goはdry-runで1件ずつ実行できる。
- modal（宣言・show_modal・送信ハンドラ）。Node.js実接続では
  入力フォームを表示し、送信値を受け取る。
- context_menu / prefix_command / reminder / history、
  Embed・ボタン等のペイロード、Discord操作の文は未対応で、
  変換時に原因と次の一手を含む日本語エラーになる。
  Python版ではそのまま実行できる。

## 安全機構と初心者向けの方針

sabalangは安全機構の上で動作する初心者向け言語であり、
上級者向けの機能はよほどのことがない限り追加しません。
Node.js・Go経由の実行系でもこの前提は変わりません。

- 逃げ道を用意しない: 任意コード実行、ファイルや
  ネットワークへの無制限アクセス、プロセス起動、
  環境変数やトークンの読み取りは、中間表現の命令にも
  実行系の機能にも入れない。トークンは実行系が環境変数から
  読むだけで、プログラムからは見えない。
- 安全側の既定値: メンションは許可宣言がない限り無効化する。
  命令数上限（10000）を全実行系で共通にし、無限ループは
  日本語エラーで止める。Discord API呼び出しは中間表現の
  高水準命令の範囲に限られ、実行系ごとに安全機構の強さが
  変わらないようにする。危険な機能は明示的に有効化するまで
  無効で、判断できない場合は止める（fail-closed）。
- 初心者向けの導線: エラー文は日本語で分かりやすく、
  「もしかして」候補とサンプル索引の学ぶ順序を優先する。
  中間表現や生成コードを直接編集する使い方は主たる導線に
  せず、`.saba` を書いて `saba compile` する形を正とする。
