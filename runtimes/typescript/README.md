# 📌 SabaLang TypeScript実行系

> 区分: **実験的**（dry-runの意味論は共通テストデータとCIで一致確認済み、実Discord接続は未確認）。区分の定義は [IR.md](../../IR.md) を参照してください。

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
SABA_SHARED_STORE_PATH=/path/to/shared.db \
  node dist/cli.js /tmp/ir-bot.ir.json --dry-run
```

保存先が `.db` / `.sqlite` / `.sqlite3` の場合は
`node:sqlite` でPython版と同じ `sabalang_store` 表へ保存します
（新しいNode.jsが必要です）。それ以外は従来互換のJSON保存です。
共有項目とenv上書きは `SABA_SHARED_STORE_PATH` へ振り分けます。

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

- IRの版1・2・3・4・5。未知の版と違う形式は日本語エラーで
  拒否します。
- dry-runは ready → message → イベント系（guild_join /
  member_join / leave / update、message_edit / delete /
  bulk_delete、voice_state、thread_create、invite_create、
  channel系、role系、reaction系）→ commands（任意オプションは
  null）→ context → prefix → button/select（selectedは
  「テスト」）→ modal（capacity等で終わる項目は「1」）→
  schedule → reminder の順で実行し、UTF-8 JSONを1行で
  出します。`examples/ir-v5-bot.saba`、`examples/ir-bot.saba`、
  `examples/ping.saba` を含む全exampleで、Python参照実装と
  Node.js実行系のdry-runアクション列が一致します
  （Python版が失敗するexampleは同じく失敗します）。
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
  ready / messageCreate / interactionCreateに加え、member・
  message_edit / delete / bulk・voice_state・thread・invite・
  channel・role・reaction等のGatewayイベント、スラッシュ
  コマンドとコンテキストメニューの登録（autocomplete・
  min/max含む）、オートコンプリート関数評価、per_guild
  schedule、モーダル表示、定時実行、リマインダーの遅延実行、
  action / host_call実行、添付送信を含みます。discord.jsは
  実接続時だけ読み込み、dry-runとライブラリ読み込みでは
  読みません。
- IR v5のホスト境界: bot宣言の `env_allow` / `env_override` /
  `http_allow_hosts` / `http_allow_local` / `http_allow_http` /
  `http_timeout` / `http_max_bytes` / `guild_leave` を判定します。
  `env` / `env_list` は許可外と秘密らしい名前を拒否し、
  dry-runでは実環境を読みません。`env_set` 等は共有storeへ
  保存します。`http_*` は許可ホスト検証（https既定、IP直接
  指定拒否、allow_localのループバック例外）をdry-runでも
  行い、決定的な200応答と `host_call` アクションを返します。
  実接続では実際に通信し、`bearer_env` の値は出しません。
- `action` 文（`leave_guild` は `guild_leave` 宣言必須）、
  `message_effect`（dry-runの戻り値は `dry-run-message-N`）、
  payloadの `attachments` / `clear_attachments`、ホスト
  組み込み（find/fetch/list/search/create系、`session_*`、
  `invite_*`、ロール・権限判定、`is_bot_owner`、
  `local_file` / `spoiler_file` / `download_attachment`、
  `store_entries` 等）はPython参照実装と同じdry-run
  戻り値です。
- 音声操作（`join_voice` / `leave_voice` / `play` / `speak` /
  `pause_playback` / `resume_playback` / `stop_playback` /
  `start_recording` / `stop_recording` / `start_video` /
  `stop_video` の11操作）に対応します（映像送信はRust単体版
  サイドカーだけが実装し、Python／Go版サイドカーでは
  明示エラー503。DAVEはPython版とRust単体版だけが処理し、
  Go版サイドカーでは明示エラー503）。
  dry-runでは実接続せず、既存action記録の正規形
  （`kind` / `name` / `args` / `options`）で記録します。
  `speak` はIRの `speech_max_chars` / `speech_on_exceed` 宣言、
  録音と `join_voice listen` は `voice_recording` 宣言が必須で、
  無い場合は日本語エラーで止まります。実接続では共通音声
  サイドカー（Python／Go／Rust実装。VOICEVOX / whisper連携、
  DAVE・映像の可否は上記のとおり）へ委譲します。
  環境変数 `SABA_VOICE_SIDECAR_URL`（localhostのURLのみ）と
  `SABA_VOICE_SIDECAR_TOKEN`（bearerトークン）の両方が必須で、
  未設定・外部ホスト指定・サイドカーの拒否・接続失敗は
  すべて明示的な日本語エラーになります。委譲はHTTP JSON POSTで、
  本文は `action` / `guild_id` / `channel_id` /
  `voice_channel_id` / `notice_channel_id` / `args` /
  `options` / `bot`（speech・voice_recording宣言）です。
  録音の `consent_notice` はサイドカーが `notice_channel_id`
  へ告知してから録音を始める前提です。オプションの既定値
  （volume / rateは1、loop / listen / transcribe /
  keep_recordingはfalse、max_secondsは60）と、speech宣言の
  on_exceed truncate / split の適用はサイドカー側で行います
  （errorのときの文字数上限だけは実行系でも検査します）。

- Components V2 `layout` の評価と実送信・編集
  （IS_COMPONENTS_V2、content/embeds併用なし）、
  メディア組み込み（`make_image` / `process_image` /
  `overlay_image` / `frame_image` / `image_info`）、
  宣言済み外部コマンド `run_external` に対応します。
  メディア実処理はPNG中心で、他形式の加工・出力は明示エラーです（`image_info` は主要形式のヘッダを判定します）。外部コマンド出力が1MiBを超える場合は切り詰めて返し、終了コードは打ち切り時点の値になる場合があります。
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
  コマンドは判定を省略します。登録時はcontexts・
  integrationTypes・defaultMemberPermissions
  （permissionsのみ）を反映し、guild_ids指定は指定
  サーバーへだけ登録します。

## 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
TypeScript実行系でもこの前提は変わりません。

- 逃げ道を用意しません。任意コード実行、ファイルや
  ネットワークへの無制限アクセス、プロセス起動は、IRの
  命令にも実行系の機能にも入れていません。環境変数は
  bot宣言で許可された名前だけを読み、秘密らしい名前は
  拒否します。外部HTTPは許可ホストだけへ、timeoutと
  応答上限付きで通信します。添付はBotフォルダ内の
  相対パスとDiscord CDNだけに限ります。トークンは実接続時にランタイムだけが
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
- VMは同期実行のため、実接続で `create_*` や送信の実IDは
  同じハンドラ内の後続文字列へは反映されず、仮IDのままに
  なります。操作対象としての解決は実行器が行います。
- 音声接続そのものは実行系では持たず、共通音声サイドカーが
  担当します。サイドカーが無い環境では音声操作はエラーに
  なります（黙って成功にはなりません）。文脈の
  `voice.connected` 等の状態反映は未対応です。
- 内部実装（`src/vm.ts` / `src/discord.ts`）はNode.js実行系と
  意味論を同一に保つため、IRのJSON動的値を扱う部分の
  型検査を止めています（`@ts-nocheck`）。公開APIの型は
  `src/types.ts` と各export署名で示します。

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
