# 📌 SabaLang TypeScript実行系

`.saba` をコンパイルした中間表現（IR、形式 `sabalang-ir`）を
TypeScriptで実行する実行系です。意味論とdry-runのアクション形式は
Node.js実行系（`runtimes/node/saba-vm.mjs`）とそろえています。

## 使い方

前提は Node.js 18 以上です。依存は `package.json` と
`package-lock.json` で固定しています
（discord.js 14.29.0、TypeScript 7.1.2、@types/node 24.19.5）。

```bash
# 📌 IRを作る（リポジトリのルートで）
PYTHONPATH=src python3 -m sabalang.cli compile \
  examples/ir-bot.saba --out /tmp/ir-bot.ir.json

# 📌 TypeScript実行系を入れてビルドする
cd runtimes/typescript
npm ci
npm run build

# 📌 dry-run（Discordへ接続せず、UTF-8 JSONを1行で出す）
node dist/cli.js /tmp/ir-bot.ir.json --dry-run

# 📌 実接続（トークンは環境変数からランタイムだけが読む）
DISCORD_TOKEN=... node dist/cli.js /tmp/ir-bot.ir.json
```

store・history・未実行リマインダーをファイルへ残す場合は、
ホストが保存先を指定します。プログラムからは場所が見えません。

```bash
SABA_IR_STORE_PATH=/path/to/store.json \
  node dist/cli.js /tmp/ir-bot.ir.json --dry-run
```

### ライブラリとして使う

型のある入口は `src/index.ts`（ビルド後は `dist/index.js` と
`dist/index.d.ts`）です。

```ts
import {parseIr, runDryRun, runDiscord, IrVm} from './dist/index.js';
import type {IrProgram, Action} from './dist/index.js';

const ir: IrProgram = parseIr(JSON.parse(jsonText));
const actions: Action[] = runDryRun(ir);

// 💡 個別に実行する場合はIrVmを使う
const vm = new IrVm(ir, {storePath: '/path/to/store.json'});
vm.runCommand('point show', {}, {member: {id: '...'}});

// 💡 実接続。トークンは環境変数DISCORD_TOKENからのみ読む
await runDiscord(ir);
```

## 対応範囲

- IRの版1・2・3・4。未知の版と違う形式は日本語エラーで
  拒否します。
- dry-runは ready / message、commands、context_menus、
  prefix_commands、modals、schedules、reminders の順で実行し、
  UTF-8 JSONを1行で出します。`examples/ir-bot.saba` と
  `examples/ping.saba` ではNode.js実行系と出力が一致します。
- bot宣言（intents）、`on ready` / `on message` / `on modal` /
  `on button` 等のハンドラ、スラッシュコマンドとオプション、
  command_group（サブコマンド）、関数、reply / send / update /
  followup / defer / log、if / for / while / break / continue /
  try / throw、変数と式（レコード・メソッド呼び出しを含む）。
- store（guild / member / global、項目の代入・reset・
  member_store_for / guild_store_for）、history
  （append_record / recent_records / count_records）、
  reminder（remind・schedule_reminder・cancel_reminder・
  list_reminders・reminder_count）。
- Embed・ボタン付きpayload、modal（宣言・show_modal・送信）、
  context_menu、prefix_command、schedule（daily / interval）。
- discord.js実接続の入口（`runDiscord`）を用意しています。
  ready / messageCreate / interactionCreate、スラッシュコマンドと
  コンテキストメニューの登録、モーダル表示、定時実行、
  リマインダーの遅延実行を含みます。discord.jsは実接続時
  だけ読み込み、dry-runとライブラリ読み込みでは読みません。
- コマンド実行制限（guild_ids・contexts・guild_only・
  installs・channel_ids/channel_env・permissions・
  bot_permissions・bot_owner_only・クールダウン）は
  Python版と同じ意味論・案内文で判定します。制限なし
  コマンドは判定を省略します。登録時はcontexts・
  integrationTypes・defaultMemberPermissions
  （permissionsのみ）を反映し、guild_ids指定は指定
  サーバーへだけ登録します。

## 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
TypeScript実行系でもこの前提は変わりません。

- 逃げ道を用意しません。任意コード実行、ファイルや
  ネットワークへの無制限アクセス、プロセス起動、環境変数や
  トークンの読み取りは、IRの命令にも実行系の機能にも
  入れていません。トークンは実接続時にランタイムだけが
  環境変数 `DISCORD_TOKEN` から読み、プログラムからは
  見えません。storeの保存先もホスト指定時のみで、
  プログラムからは場所が見えません。制限判定では
  owner_env・channel_envで指定された環境変数だけを読み、
  秘密らしい名前は使わず、値は表示しません。
- メンションは許可宣言（allow_mentions）がない限り無効化し、
  実接続でも `allowedMentions` の既定は空にします。
- 命令数上限は10000で全実行系と共通です。ループの周回も
  数えるため、空の `while` でも日本語エラーで止まります。
- `__proto__` / `constructor` / `prototype` 経由の
  プロトタイプ汚染と逃げ道を塞ぎ、メソッド呼び出しは
  ホストが明示的に渡した自前の関数だけに限ります。
- Discord API呼び出しはIRの高水準命令の範囲に限られます。

## 残件・未確認

- discord.js実接続は、型検査とdry-runでは確認済みですが、
  実Discord（実トークン・実ギルド）での接続確認は未実施です。
  実接続をすぐ使う場合は、確認済みのNode.js実行系
  （`node runtimes/node/saba-vm.mjs bot.ir.json`）が代替です。
- scheduleのdailyは実行系のローカル時刻で判定します
  （IRのtimezoneは未使用。Node.js実行系と同じ扱いです）。
- 依存の脆弱性監査（`npm audit`）は、作業環境の
  レジストリ制限で実行できませんでした。CIへ入れる場合は
  監査ジョブの追加を検討してください。
- IRへ変換できない構文（セレクト・投票・添付等を含む
  payload、Discord操作の文など）は変換時に日本語エラーに
  なります。Python版ではそのまま実行できます。

## 開発

```bash
npm ci
npm run typecheck   # tsc --noEmit（strict）
npm test            # ビルドして node --test test/vm.test.mjs
npm run build       # dist/ へ出力（型定義付き）
```

CIでは次を想定します（Node.js 18以上、リポジトリのルートから）。

```bash
PYTHONPATH=src python3 -m sabalang.cli compile \
  examples/ir-bot.saba --out /tmp/ir-bot.ir.json
cd runtimes/typescript
npm ci
npm run typecheck
npm test
node dist/cli.js /tmp/ir-bot.ir.json --dry-run
```
