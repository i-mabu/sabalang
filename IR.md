# 📌 中間表現（IR）と各言語の実行系

Javaの方式を参考に、`.saba` を一度中間表現（バイトコード相当）へ
コンパイルし、各言語の実行系（VM相当）が同じ中間表現を読む形に
します。初心者は `.saba` を書き、IRを直接編集する使い方は
主たる導線にしません。

```text
bot.saba ── saba compile ──> bot.ir.json ──┬─ Python実行系（参照実装）
                                           ├─ Node.js実行系（discord.js接続）
                                           ├─ TypeScript実行系
                                           ├─ Go実行系（標準ライブラリ接続）
                                           ├─ C#実行系（標準ライブラリ接続）
                                           ├─ Java実行系（標準ライブラリ接続）
                                           └─ Rust実行系（Cargo接続）
```

## 方式の比較と結論

| 方式 | 実装量 | 保守 | エラー文 | 配布 |
|---|---|---|---|---|
| トランスパイル（各言語コード生成） | 言語ごとに生成器 | 生成コードの読みやすさ維持が要る | 生成コード側で崩れやすい | 生成物が読める利点 |
| ランタイム移植 | 言語ごとに全体 | 二重・三重化が最大 | 言語ごとに再実装 | 単体配布しやすい |
| ブリッジ（Python子プロセス） | 小さい | Python依存が残る | 維持できる | Python同梱が要る |
| 共通中間表現（採用） | IR仕様＋言語ごとの実行系 | 意味論はIRに一本化 | 行番号と日本語文をIRに保持 | IRファイル1つを各実行系で共有 |

## 言語ごとの対応範囲

実行系は次の2区分で扱います。区分は対応範囲の広さではなく、
配布と実Discord確認の有無で決めます。

- **正式**: 配布済み（PyPI／リリース資産）で、実Discord接続を
  確認済みの実行系。互換性を壊す変更はCHANGELOGへ明記します
- **実験的**: dry-runの意味論は共通テストデータ
  （`runtimes/testdata/`）とCIでPython参照実装との一致を
  確認していますが、実Discordでの目視確認が未実施か、
  まだ配布されていない（Unreleased）実行系。実接続の
  細部（表示・再接続・レート制限まわり）は変わる場合が
  あります。実Discord確認と配布がそろった時点で正式へ
  移します

| 言語 | 区分 | 実行系 | dry-run | 実Discord接続 | 主な対応 |
|---|---|---|---|---|---|
| Python | 正式 | `src/sabalang/ir_vm.py`、本体はdiscord.py | 対応 | 本体で対応 | 参照実装。IRの意味論の正本 |
| Node.js | 正式 | `runtimes/node/saba-vm.mjs` | 対応 | discord.jsで対応 | slash／context menu／prefix／button／modal／schedule／reminder、Embed・ボタンpayload |
| TypeScript | 実験的 | `runtimes/typescript/` | 対応 | discord.jsで対応（実Discord未確認） | 型付き入口。依存はpackage-lockで固定 |
| Go | 実験的 | `runtimes/go/` | 対応 | 標準ライブラリで対応（Unreleased、実Discord目視未実施） | 外部依存なし。Gateway WebSocketとRESTを標準ライブラリで実装 |
| C# | 実験的 | `runtimes/csharp/` | 対応 | 標準ライブラリで対応（実Discord未確認） | 外部依存なし。ClientWebSocketとHttpClientで実装 |
| Java | 実験的 | `runtimes/java/` | 対応 | 標準ライブラリで対応（実Discord未確認） | 外部依存なし。java.net.httpで実装（JDK 11以降） |
| Rust | 実験的 | `runtimes/rust/` | 対応 | Cargoプロジェクトで対応（単体バイナリはUnreleased、実Discord目視未実施） | dry-run単体は外部クレートなし。実接続は`runtimes/rust/discord/`、依存はCargo.lockで固定 |

## 共通テストデータ

全実行系で同じ入力・同じ期待値を使う共通テストデータを
`runtimes/testdata/` に置きます。ケースごとに `.saba`
（原稿）、`.ir.json`（コンパイル済みIR）、`.actions.json`
（dry-runアクション列の期待値、正準JSON 1行）の3点が
そろいます。基本コマンド／式と数値表記／storeと
定時実行／画面部品／制御構文の5ケースです。

- Python参照実装との一致（原稿からIRの再生成と
  アクション列）は `tests/test_runtime_testdata.py` で
  確認します
- Node.js／TypeScript／Go／C#／Java／Rustの各実行系は
  CIの各ジョブで全ケースのdry-run出力を
  `.actions.json` とdiffします
- ケースの追加・更新手順は
  [runtimes/testdata/README.md](runtimes/testdata/README.md)
  を参照してください。意味論を変える変更では、期待値の
  更新理由をCHANGELOGへ書きます

全言語で、IRの宣言・文・式・store・history・reminder・
Embed／ボタン／選択メニュー／投票payloadは同じ意味で実行します。
実接続のトークンは、どの言語でもランタイムだけが環境変数
`DISCORD_TOKEN` から読み、プログラムからは見えません。
Go／C#／JavaはDiscordライブラリへ依存せず標準ライブラリだけで
接続するため、依存固定と脆弱性監査の対象は言語自体の更新だけです。
Rust実接続は最小依存（tungstenite／serde_json／ureq）を
Cargo.lockで固定し、CIで`cargo build --locked`と監査を行います。
実Discord接続の検証は、テスト用Botとテスト用サーバーで
コマンド登録・返信・ボタン／選択メニュー操作を一度ずつ行う手順を
各ランタイムREADMEに置いています。未検証の言語は、その旨を
READMEとリリース文に明記します。

## 現在の対応範囲

- IRの版は5。各実行系は版1・2・3・4・5を読み、未知の版は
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
- Embed・ボタン・選択メニュー（string／user／role／channel／
  mentionable）・投票・ページ送りpayload（content、Embed項目・
  field、ボタン、選択肢、投票の質問と回答、timeout、owner_only、
  allow_mentions、allow_targets、silent（通知なし送信）、
  返信参照、ステッカー、
  メディアURL）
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
- edit_message文、typing文、レコード／リストへの添字代入
- 純粋な組み込み（文字列・数値・レコード・リスト・日時の
  変換と整形）
- IR v5のホスト境界: bot宣言のenv allow/override、http
  allow/allow_local/allow_http/timeout/max_bytes、guild_leave、
  speech、voice_recording、sync、shard、log等の宣言を保持し、
  安全機構を黙って落とさない。env/env_listと上書き、許可
  ホスト検証付きhttp_*、find/fetch/list/create系、session、
  招待追跡、has_role/has_permission、添付記述子、Discord
  操作文（leave_guild、チャンネル・ロール・メッセージ操作等）、
  send/reply等の戻り値、per_guild schedule、autocomplete
  関数評価を全実行系で同じ意味論にする。秘密らしいenv名は
  読めず、bearer_envの値はIR・アクション・ログへ出さない
- storeはJSON保存先に加え、`.db` / `.sqlite` / `.sqlite3`
  指定時はPython版と同じSQLite表（sabalang_store等）を使う。
  shared項目とenv overrideは `SABA_SHARED_STORE_PATH` の
  共有先へ振り分け、未指定の実接続では黙って分断せず止める
- 音声操作（join_voice・leave_voice・play・speak・
  pause_playback・resume_playback・stop_playback・
  start_recording・stop_recording・start_video・
  stop_video の11操作）は action としてIRへ保持し、
  speech・voice_recording等の宣言も保持する。dry-runでは
  正規アクションを記録し、実接続では各実行系が共通の
  音声サイドカー（localhost限定・bearerトークン必須のHTTP JSON）へ
  委譲する。音声系組み込み tts_speakers・transcribe_file・
  delete_recording もホスト境界で扱う。正規形・エラー文・
  委譲手順の正本は VOICE_SIDECAR.md
- Components V2レイアウトは payload の `layout` としてIRへ
  保持し、外部コマンド宣言は `bot.external_commands`
  （許可リストと上限のみ）へ保持する。メディア組み込み
  （make_image・process_image・overlay_image・frame_image・
  image_info）と run_external はホスト境界で扱う。
  Python版IR VM、Go/Rust単体バイナリ、Node/TypeScript/
  C#/Java実行系は対応済み。Components V2は実送信・編集で
  IS_COMPONENTS_V2（32768）を付け、content/embedsと併用
  しない。メディアはdry-run記述子を全実行系でそろえ、
  実処理はNode/TypeScript/C#がPNG中心（他形式は明示
  エラー、image_infoは主要形式のヘッダ判定）、Javaが
  ImageIO対応形式（WebP出力は明示エラー）で簡易描画する。
  run_externalは宣言済みコマンドだけをシェルなし・最小
  環境・入出力上限・timeout付きで実行し、dry-run/テスト
  では実行せず明示エラーにする。型付きdry-runダミー、
  selected_count/items/ids、モーダル型別値も全実行系で
  そろえる。
  Rust版メディアの算術符号・階層型JPEGは明示エラー

## IR仕様

### 全体

IRはUTF-8のJSONオブジェクトです。

| キー | 型 | 内容 |
|---|---|---|
| `format` | string | 常に `sabalang-ir` |
| `version` | number | 現在は `5`。実行系は未知の版を拒否する |
| `bot` | object | `name`、`intents`、プレゼンス、`prefix`、`timezone`、`reminder_restart`、`owner_ids`、`owner_env`、env/http/guild_leave/speech/voice_recording/sync/shard/log宣言（許可リストと上限のみ。秘密値そのものは含まない） |
| `handlers` | array | `event`、`target_id`、`permissions`、`bot_permissions`、`bot_owner_only`、`guild_only`、`body`、`line` |
| `commands` | array | スラッシュコマンド。`path` はサブコマンド経路 |
| `command_groups` | array | グループの入れ子と登録用メタデータ（`permissions`、`bot_permissions`、`bot_owner_only`、`guild_only`、`contexts`、`installs`、`guild_ids`、`channel_ids`、`channel_env` を含む。旧IRでは欠ける場合があり、実行系は配下コマンドの共通制限から補う） |
| `context_menus` | array | `kind` は `context_user` / `context_message` |
| `prefix_commands` | array | `aliases`、`prefix`、オプションを含む |
| `stores` | array | `scope`、`shared`、`fields` |
| `histories` | array | `name`、`limit`、`shared` |
| `schedules` | array | `kind` は `daily` / `interval`。`per_guild` と権限制限を含む |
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
| `assign_index` | `target`、`index`、`value`、`assign_op` | レコード／リストへの添字代入 |
| `edit_message` | `target`、`value`、`payload` | 既存メッセージの編集 |
| `typing` | `channel` | 入力中表示 |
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
| `action` | `name`、`args`、`options`、`payload` | Discord操作文（leave_guild、音声操作等） |

`payload` は `null` か、`content`（式またはnull）、`embeds`、
`buttons`、`selects`、`poll`、`reference`、`stickers`、
`media_urls`、`pages`、`timeout`、`owner_only`、
`allow_mentions`、`allow_targets`、`silent`（真のときだけ
通知なしで送る）を持つオブジェクトです。
Embedは `items`（`[キー, 式, 行]` の並び）と `fields`
（`name` / `value` の式、`inline`）を持ちます。ボタンは `id`、
`label`（式）、`style`、`url`（式またはnull）、`emoji`
（式またはnull）、`disabled`、`persistent` を持ちます。
選択メニューは `id`、`kind`、`placeholder`（式）、`options`
（`value` / `label` / `description` / `emoji` / `default`）、
`min_values`、`max_values`、`disabled`、`persistent`、
`channel_types`、`default`（式またはnull）を持ちます。投票は
`question`（式）、`answers`（`text` / `emoji`）、
`duration_hours`（式）、`multiple` を持ちます。ページは
`content`（式またはnull）と `embeds` の並びです。

dry-runのアクションでは、評価済みpayloadを `payload`、`embeds`、
`buttons`、`selects`、`poll`、`pages` として出し、本文は
`text` に入れます。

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
| `method` | `target`、`name`、`args` | 対象のメソッド呼び出し（has_role等は実判定） |
| `message_effect` | `stmt` | send/reply等の文を実行し、メッセージ記録を返す |

組み込みはホスト境界（env/http/find/fetch/list/create/session/
invite/添付/権限判定、音声系の tts_speakers・transcribe_file・
delete_recording 等）に加え、`append`、`len`、`count`、`text`、`number`、
`integer`、`member_store_for`、`guild_store_for`、
`append_record`、`recent_records`、`count_records`、
`reminder_count`、`schedule_reminder`、`cancel_reminder`、
`list_reminders` に加え、純粋な文字列・数値・レコード・
リスト・日時・乱数組み込み（`trim`、`upper`、`join`、
`sort_list`、`round_number`、`percent`、`keys`、`range`、`now`、
`format_datetime`、`duration_text`、`random_int`、`choice` など）
です。正確な一覧と
意味論はPython参照実装 `src/sabalang/ir_vm.py` とNode.js実行系
`runtimes/node/saba-vm.mjs` の純粋組み込み実装を正本とします。
知らない名前のエラーには、近い名前が1件だけある場合に
「もしかして ○○ ですか」を付けてください。

### dry-runの実行順とアクション

各実行系のdry-runは、同じ入力で同じアクション列を出すため、
次の順で実行します。乱数の種と現在時刻はdry-runでは固定し、
実行環境や実行時刻でアクション列がぶれないようにします
（実接続時は従来どおり乱数と現在時刻を使います）。

1. `ready` ハンドラ
2. `message` ハンドラ（本文は「おはよう」）
3. イベント系ハンドラ（guild_join、member_join/leave/update、
   message_edit/delete/bulk_delete、voice_state、thread_create、
   invite_create、channel/role系、reaction系、
   playback_end、recording_end、transcriptionの順）
4. スラッシュコマンド（必須オプションは「テスト」、任意はnull）
5. context_menu
6. prefix_command（必須オプションは「テスト」）
7. button/selectハンドラ（selectedは「テスト」）
8. modal送信（入力値は「テスト」、capacity/count/number/amount
   で終わる項目は「1」）
9. schedule
10. reminder本体（引数は「テスト」）

dry-runのenvは空、httpは許可ホスト検証だけ行って決定的な
200応答を返し、ホスト効果は `host_call` / `action`
アクションとして記録します。実環境・実通信はdry-runでは
読みません。音声操作は実接続せず正規アクションを記録し、
安全機構（speech上限、voice_recording宣言、consent_notice、
パス制限、キュー上限）は検査します。接続状態の前提は
dry-runでは検査せず、実接続では音声サイドカーが判定します。
固定文脈にはボイスチャンネル `dry-run-voice-channel` があり、
実行者は参加済み、Botは未参加から始めます。必須の
`voice_channel` 型オプションにはこのチャンネルを渡します。
音声アクションの正規形は
`{"kind": "action", "name": ..., "guild_id": ...,
"channel_id": ..., "args": [...], "options": {...}}` で、
フィールド順・既定値・エラー文は VOICE_SIDECAR.md が正本です。

アクションはJSON配列で、主な `kind` は `reply`、`send`、
`update`、`followup`、`log`、`show_modal`、`defer`、
`disable_components`、`remind`、`edit_message`、`typing`、
`action`、`host_call` です。標準出力はUTF-8の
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
Python本体と全ランタイムで使えます。どの言語でもトークンは
環境変数 `DISCORD_TOKEN` で渡し、プログラムからは見えません。

## 主要言語への再コンパイル

`saba recompile bot.saba --to <言語> --out <フォルダ>` で、
対象言語（python・node・typescript・go・csharp・java・rust）の
プロジェクトを生成します。方式は、`.saba` をIRへコンパイルし、
そのIRを対象言語の入口ソースへ埋め込んだうえで、実行系を
同梱する形です。生成コードの冒頭には元の宣言の見出しを並べ、
構造が追えるようにします。意味論と安全機構は実行系側に
一本化されているため、生成物でも命令数上限・メンション
無効化・トークンの環境変数読み取りだけが維持されます。

対応範囲はIRの対応範囲と同じです。変換できない構文は、
原因と次の手順を含む日本語エラーで止め、黙って落としません。
生成物の dry-run 出力は、元のIRを各実行系で実行した場合と
一致することをCIで確認します。実Botトークンと実サーバーでの
目視確認は、生成物についても未実施の場合はその旨を明記します。

## 音声サイドカー

音声は各言語のネイティブライブラリでは実装せず、共通仕様の
音声サイドカーへ委譲します。性能・低負担・安全機構を
サイドカー側へ集約するためです。比較と結論、正規形、
HTTPプロトコル、環境変数、制限は VOICE_SIDECAR.md にまとめています。
サイドカー実装はPython版（`saba voice-sidecar`、DAVEは
discord.py と davey）・Go単体版（DAVE・映像は未実装で
明示エラー503）・Rust単体版（`saba-rust voice-sidecar`、
DAVEコア＋音声トランスポート配線済み、通常VC映像も対応。
実Discordとの相互運用・表示は未確認）の3つで、いずれも
localhost限定・bearerトークン必須、操作名ホワイトリストと
サーバー・チャンネル検証を行います。Go／Rust単体バイナリと
そのサイドカーはUnreleasedで、v0.37.1には含まれません。

## 安全機構と初心者向けの方針

sabalangは安全機構の上で動作する初心者向け言語であり、
上級者向けの機能はよほどのことがない限り追加しません。
どの言語の実行系でもこの前提は変わりません。

- 逃げ道を用意しない: 任意コード実行、ファイルや
  ネットワークへの無制限アクセス、プロセス起動、トークンの
  読み取りは入れない。envはbot宣言のallowにある非秘密名だけ、
  httpはallow/allow_localの許可先だけ、添付はホスト境界の
  記述子だけを扱う。トークンは実接続ランタイムが環境変数から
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
