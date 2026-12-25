# 📌 中間表現（IR）と各言語の実行系

Javaの方式を参考に、`.saba` を一度中間表現（バイトコード相当）へ
コンパイルし、Python・Node.js・Go の各実行系（VM相当）が
同じ中間表現を読む形にします。

```text
bot.saba ── saba compile ──> bot.ir.json ──┬─ Python実行系（discord.py）
                                           ├─ Node.js実行系（discord.js）
                                           └─ Go実行系（discordgo、後から追加）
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
- Go実行系（`runtimes/go/main.go`）: 同じIRを読む最小形。
  標準ライブラリのみでIRの読み取りと検証までを通し、
  discordgo接続は同じ命令表へ足す形で後から追加する。

## 使い方

```bash
saba compile examples/ping.saba --out ping.ir.json
node runtimes/node/saba-vm.mjs ping.ir.json --dry-run
DISCORD_TOKEN=... node runtimes/node/saba-vm.mjs ping.ir.json
```

## 現在の対応範囲

- bot宣言（intents）、`on ready` / `on message` 等のハンドラ、
  スラッシュコマンドとオプション（string / boolean / integer /
  number 等）、関数、reply / log、if / for / while、変数と式。
- modal / store / schedule / command_group / context_menu /
  prefix_command / reminder / history、Embed等のペイロードは
  未対応で、変換時に日本語エラーになる。IRの版を上げながら
  命令を足して広げる。
