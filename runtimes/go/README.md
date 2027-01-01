# 📌 SabaLang単体バイナリ（Go）

> 区分: **実験的**（Unreleasedで未配布、実Discordでの目視確認は未実施。dry-runの意味論は共通テストデータとCIで一致確認済み）。区分の定義は [IR.md](../../IR.md) を参照してください。

`.saba` の検査（check）・IRへのコンパイル（compile）・
実行（run: dry-runとDiscord実接続）を1つのバイナリで担う
Go実装です。Pythonなどの実行環境は要りません。リリースでは
`saba-<os>-<arch>`（linux/amd64・linux/arm64・windows/amd64・
darwin/arm64、静的リンク）として配布します。

コンパイラ部品（lexer・parser・checker・IR生成）はPython版
（`src/sabalang/`）から移植したもので、生成コード
（`compiler_gen_*.go`）は `gen/compiler_gen.py` で再生成します。
examples全件でPython版とIRがバイト一致すること、エラー文面が
一致することをCIで確認しています。実行系は中間表現（IR、形式
`sabalang-ir`、対応版1・2・3・4・5）を読み、未知の版・形式は
日本語エラーで拒否します。

Goモジュール依存は追加しません（`go.mod` に依存なし）。
Discord Gateway（WebSocket over TLS、RFC6455クライアントを
自前実装）とREST APIは標準ライブラリで完結します。
SQLite storeへの書き込みだけは、Linux/macOS・cgo有効時に
システムのlibsqlite3（Linuxはlibsqlite3.so.0、macOSは
libsqlite3.dylib）をcgo経由でdlopenして使います（新規
モジュール依存なし）。単体バイナリ（cgo無効）・Windows等では、既存の
SQLite storeは純Goの読み取り専用パーサ（ヘッダ・表B-tree・
overflowページ・レコード解析）で読めますが、書き込みは
明示エラーとなり、JSONへ黙って切り替えません。既存DBを
単体バイナリで使い続ける場合は、下記の `migrate-store` で
JSON storeへ移行してください。純Goの書き込み互換は実装して
いません。WAL（-wal / -shm）・B-tree再配置・overflow・
主キーと履歴／reminder用索引の維持、共有storeを複数Botで
同時に書く場合のlibsqlite3互換ロックと取引まで再現しない
と、同じファイルにある履歴・reminder・共有スキーマを壊す
恐れがあるためです。SQLiteへ書き込み続けたい場合は、
Linux/macOSでcgo有効・libsqlite3ありのビルド（下記）、
Rust単体バイナリ（Windowsではwinsqlite3.dllを使う）か
Python版を使ってください。書き込み経路では、既存DBを開く
ときに `PRAGMA integrity_check` で整合性を確かめ、壊れて
いれば上書きせず明示エラーで止めます。表・列・索引を足す
など既存DBの形を変える場合だけ、先に `VACUUM INTO` で
`<DB>.bak-YYYYMMDD-HHMMSS` へ退避コピーを取り、表の用意と
保存は取引（BEGIN IMMEDIATE〜COMMIT）で行います。

## 💡 使い方

```bash
# 検査・コンパイル・dry-run（Python不要）
saba check examples/ping.saba
saba compile examples/ping.saba --out /tmp/ping.ir.json
saba run examples/ping.saba --dry-run

# 実接続（トークンは環境変数で渡す。終了はCtrl+C）
DISCORD_TOKEN=... saba run examples/ping.saba

# IRファイルの実行（従来形式も使える）
saba run /tmp/ping.ir.json --dry-run
saba /tmp/ping.ir.json --dry-run

# 手元で単体バイナリにする場合
cd runtimes/go
CGO_ENABLED=0 go build -trimpath -ldflags='-s -w' -o saba .
```

`new`・`test`・`doctor`・`sync`・`format`・`lsp`・
`reference`・`import-store` も単体バイナリで使えます
（表示・終了コードはPython版にそろえています。
`doctor` のPython/discord.py項目は単体バイナリ向けに
読み替えています）。全サブコマンドが単体バイナリで
完結します。

`reference [名前] [--kind <分類>]` は組み込み・宣言・
文・イベント・権限などの目録を検索します（引数なしでは
分類の一覧）。`import-store <file.saba> --from <移行元>`
は既存JSON / CSV / SQLiteからstoreへ取り込みます
（`--store` / `--shared-store` / `--table` / `--scope` /
`--field` / `--id-column` / `--value-column` /
`--overwrite` / `--dry-run` 対応、移行元SQLiteは
読み取り専用で開きます）。保存先はSQLiteのため、
書き込みにはLinux/macOS・cgo有効・libsqlite3ありのビルドが
必要です（`--dry-run` の検査と件数表示はJSON / CSV
移行元ならどのビルドでも使えます）。

実接続時の `saba run <file.saba> --watch` は
ホットリロードです。入口とimport先の `.saba` を
1秒ごとに確かめ、検査を通った版だけを採用して
コマンド登録・schedule・reminderを張り直します
（storeの状態は引き継ぎます）。壊れた版は採用せず
前の版で動き続けます。intents・sharding・
voice_recording・guild_leave の変更は採用せず、
再起動を案内します。dry-runとIRファイルでは
使えません。

## 💡 SQLite storeの移行とcgoビルド

既存のSQLite store（`.db` / `.sqlite` / `.sqlite3`）は、
元DBを変更せずにJSON storeへ移行できます。

```bash
# Botを停止してから移行する（元DBは読み取り専用で開く）
saba migrate-store store.db --out store.json
# 共有storeも使っている場合は同じように移行する
saba migrate-store shared.db --out shared.json
# 保存先をJSONへ切り替えて起動する
SABA_IR_STORE_PATH=store.json SABA_SHARED_STORE_PATH=shared.json \
  saba run bot.saba
```

- 移行対象は `sabalang_store` 表の全行です。global /
  guild / member / env_override をJSON storeの区分へ
  変換し、値はJSONとして精度を落とさずに移します。
  未知のscopeやJSONでない値は、黙って落とさず明示
  エラーになります。
- 同じファイルにある履歴（`sabalang_history`）・
  reminder（`sabalang_reminders`）・共有スキーマ
  （`sabalang_shared_schema`）は移行されません。件数が
  ある場合は警告を出すので、必要な場合は元DBを残して
  ください。
- `-wal` / `-journal` に未反映分がある間は、古い内容で
  移行・読み取りしないよう明示エラーになります。Botを
  停止してcheckpoint（WALを本体へ反映）してから再実行
  してください。
- 移行先が既にある場合は `--force` なしでは上書き
  しません。移行先は権限0600で原子的に書きます。
- 読み取り専用パーサはUTF-8・rowid表だけに対応します。
  UTF-16やWITHOUT ROWIDのDB、壊れたDBは明示エラーに
  なります。

SQLiteへ書き込み続ける場合は、Linux/macOSでcgo有効の
ビルドを使います。libsqlite3はdlopenで読むため、開発
パッケージ（libsqlite3-dev等）は不要で、実行環境に
libsqlite3.so.0（macOSはlibsqlite3.dylib）があれば
動きます。ビルドにはgcc（macOSはXcode Command Line
Tools）が必要です。

```bash
cd runtimes/go
make build          # cgo無効の単体バイナリ（saba）
make build-sqlite   # cgo有効・SQLite書き込み可（saba-sqlite）
make test           # cgo無効でvet相当＋テスト
make test-sqlite    # cgo有効でテスト（SQLite往復含む）
```

CIへ足す場合は、既存のgo-runtimeジョブへ次のような
ステップを追加してください（cgo有効テストとSQLite
ビルドの確認。libsqlite3.so.0はubuntuランナーに標準で
入っています）。

```yaml
      - name: go test with cgo (SQLite store)
        working-directory: runtimes/go
        run: |
          CGO_ENABLED=1 go vet ./...
          CGO_ENABLED=1 go test ./...
          CGO_ENABLED=1 go build -trimpath -o /tmp/saba-sqlite .
```

再コンパイル（`saba recompile <file.saba> --to <言語>
--out <フォルダ> [--force]`）は単体バイナリでも使えます。
対象は python / node / typescript / go / csharp / java /
rust（別名可）で、生成物はPython版と一致します。
他言語実行系のテンプレートはバイナリへ埋め込み済み
（`gen/recompile_templates.py` で再生成）で、Go対象は
バイナリ自身のソースを写します。環境変数
`SABA_RUNTIMES_DIR` が有効な場合は、そのフォルダの
テンプレートを優先します。

音声サイドカー（`saba voice-sidecar [--host <host>]
[--port <port>]`）も単体バイナリで起動できます。
localhost限定・bearerトークン必須のHTTP JSONで、
仕様は `VOICE_SIDECAR.md` と同じです。話者一覧
（VOICEVOX互換 `SABA_TTS_URL`）・文字起こし（whisper互換
`SABA_STT_URL` / `SABA_STT_COMMAND`）・録音削除・状態取得に
加え、Discordの音声接続そのもの（VC参加・再生・録音）も
Go標準ライブラリだけで実装しています。本体Gatewayの
Voice State Update、音声Gateway v8（Identify / Ready /
Select Protocol / Session Description / Heartbeat /
Speaking）、UDP IP discovery、RTP＋転送暗号化
（`aead_aes256_gcm_rtpsize` 優先、
`aead_xchacha20_poly1305_rtpsize` 必須対応。XChaCha20-
Poly1305は標準ライブラリに無いためRFC 8439とXChaCha
ドラフトの仕様どおりに自前実装し、公式テストベクタで
検証しています）、ffmpegによるOpus変換再生
（20msフレーム送信・キュー・一時停止・ループ）と
受信OpusのWAV録音までが到達範囲です。

ただしDAVE（MLSによる音声E2EE）は未実装です。Discordは
2026-03-01以降E2EE必須で、DAVE未対応の接続は音声
Gatewayに拒否されます。その場合は `join_voice` の時点で、
Rust単体版 `saba-rust voice-sidecar`、またはPython版
サイドカー（discord.py＋davey）への案内付き明示エラー
（503）になります。話者一覧・文字起こし・録音削除・
状態取得はその場合も使えます。E2EE必須の通話で音声を
使う場合はRust単体版かPython版のサイドカーを
起動してください。本体Gatewayと音声Gatewayは切断時に
resumeを試みます。映像操作（`start_video` /
`stop_video`）はGo版では明示エラーです。DAVEを単体バイナリへ入れるには、
MLS（RFC 9420）グループ鍵合意・TreeKEM・HPKE・
外部送信者提案・epoch遷移と送信者ラチェットまでを
自前実装するか、libdave（C++）へのcgo依存を入れる
必要があり、どちらも現時点では入れていません。

dry-runはPython版run_dry_runと同じ順序（ready、message、
イベント系、commands、context、prefix、button/select、
modal、schedule、reminder）で実行し、
アクション（reply / log / send / show_modal / remind /
edit_message / typing 等）のJSON配列を1行で出します。
キー順も含めてPython版run_dry_runとそろえています。

storeの保存先ファイルは、ホストが環境変数
`SABA_IR_STORE_PATH` で指定した場合だけ読み書きします。
プログラムからは場所が見えません。未実行reminderと履歴も
同じファイルへ残り、再起動後に続きを実行します
（`reminder_restart skip` の場合は期限切れ分を実行しません）。

## 💡 実接続の対応範囲

- Gateway接続: Identify / Resume、heartbeat、再接続
  （指数バックオフ）、プレゼンス宣言、intents宣言。
  認証失敗・特権intents不足など再接続しても直らない切断は
  日本語エラーで止まります。
- イベント: ready、messageCreate（prefixコマンド含む）、
  interactionCreate（スラッシュコマンド、command_groupの
  サブコマンド、context menu、ボタン、選択メニュー、
  モーダル送信、オートコンプリート）、member_join等の
  その他ハンドラ（同名ハンドラがある場合）。
- コマンド登録: 起動時に全体用とサーバー限定用を分けて
  登録します。オプションの選択肢・最小最大・文字数制限・
  オートコンプリートに加え、contexts・integration_types・
  default_member_permissions（permissionsのみ）を反映し、
  guild_ids指定は指定サーバーへだけ出します。
- アクション: reply / followup / update / send /
  edit_message / typing / defer / show_modal / log /
  disable_components / remind。ephemeral、Embed、ボタン、
  選択メニュー（string・user・role・channel・mentionable、
  channel_types・初期値含む）、投票、返信参照、メディアURL
  （本文へURLを添付）、ステッカー、ページ送り
  （page_prev / page_next ボタンで更新）、owner_only、
  timeout（時間経過で部品を無効化）に対応します。
- schedule: intervalの周期実行とdaily（タイムゾーン指定、
  per_guildはギルドごと）。reminder: 遅延実行と再起動後の
  継続（送信先と期限をstore保存先へ記録）。

## 💡 IRの対応範囲

- IR版1・2・3・4・5。payloadの selects / poll / reference /
  stickers / media_urls / pages、文の edit_message /
  typing / assign_index を含みます。
- ハンドラ、スラッシュコマンド、context_menu、
  prefix_command（別名を含む）、modal、schedule、reminder、
  store（guild / member / global）、history、ユーザー関数。
- 純粋な組み込み（文字列・数値・レコード・リスト）と
  日時組み込み（now / date_parts / format_datetime /
  add_days / weekday / duration_text 等）。append / push は
  リスト自体を返し、元のリストも更新されます。
- Components V2レイアウト・外部コマンド実行・メディア
  組み込みは対応済みです（実Discordでの表示・送信の目視確認は
  残件）。IRへ変換できない構文（Discord操作の文など）は
  コンパイル時に日本語エラーになります。Python版では
  そのまま実行できます。

## 💡 IR v5ホスト境界

- bot宣言の env_allow / env_override / http_allow_hosts /
  http_allow_local / http_allow_http / http_timeout /
  http_max_bytes / guild_leave を保持・判定します。
  env / env_list は許可名だけ読み、TOKEN・SECRET・KEY等の
  秘密らしい名前と許可外はエラーです。dry-runでは実環境を
  読まず、env overrideは共有store状態へ入ります。
- http_* はdry-runでも許可ホストを検証し、決定的200応答と
  host_callアクションを出します。実接続では実通信し、
  bearer_envの値は出しません。timeout・max_bytes・
  プライベートIP拒否（SSRF対策）を効かせます。https既定で、
  IP直接指定は拒否します（allow_localの正確な
  host:portだけ例外）。
- action文（leave_guildはguild_leave必須、その他は実接続で
  RESTへ）、message_effect（send戻り値はdry-runでは
  dry-run-message-N）、payloadのattachments /
  clear_attachmentsに対応します。
- 音声操作（join_voice / leave_voice / play / speak /
  pause_playback / resume_playback / stop_playback /
  start_recording / stop_recording / start_video /
  stop_video）に対応します（映像送信はRust版サイドカー
  だけ。Go版サイドカーでは明示エラー）。
  dry-runでは実接続せず、既存action記録の正規形
  （kind / name / args / options）で記録します。speakはIRの
  speech_max_chars / speech_on_exceed宣言、録音と
  join_voice listenはvoice_recording宣言が必須で、無い場合は
  日本語エラーで止まります。実接続では共通仕様の音声
  サイドカー（Python／Go／Rust実装。DAVEはPython版と
  Rust単体版だけ、映像はRust単体版だけ）へ委譲します。環境変数
  SABA_VOICE_SIDECAR_URL（localhostのURLのみ）と
  SABA_VOICE_SIDECAR_TOKEN（bearerトークン）の両方が必須で、
  未設定・外部ホスト指定・サイドカーの拒否・接続失敗は
  すべて明示的な日本語エラーになります。委譲はHTTP JSON POSTで、
  本文は action / guild_id / channel_id / voice_channel_id /
  notice_channel_id / args / options / bot（speech・
  voice_recording宣言）です。録音のconsent_noticeは
  サイドカーがnotice_channel_idへ告知してから録音を始める
  前提です。オプションの既定値（volume / rateは1、loop /
  listen / transcribe / keep_recordingはfalse、
  max_secondsは60）と、speech宣言のon_exceed truncate /
  splitの適用はサイドカー側で行います（errorのときの
  文字数上限だけは実行系でも検査します）。
- ホスト組み込み（find / fetch / list / search / create系、
  session_*、invite_*、has_role / has_permission
  （メソッド含む実判定）、is_bot_owner / bot_owner_ids、
  local_file / spoiler_file / download_attachment、
  store_entries等）はPython版HOST_BUILTINSとdry-run
  戻り値をそろえます。local_fileは実行時の作業フォルダ
  配下の相対パスだけ受けます。
- per_guild schedule、autocomplete関数評価、Gateway
  イベント（member / message_edit / delete / bulk_delete /
  voice_state / thread / invite / channel系 / role系 /
  reaction系）を実接続側へ配線しています。guild_joinは
  初期GUILD_CREATEと新規参加を区別します。
- store保存先が .db / .sqlite / .sqlite3 のときはPython版と
  同じSQLite表 sabalang_store（scope / scope_id / field /
  value JSON）へ保存します。shared項目とenv overrideは
  SABA_SHARED_STORE_PATHへ分けます。JSON保存先は従来互換
  です。SQLiteが使えない環境では黙ってJSONへ切り替えず
  明示エラーにします。

## 🔐 安全機構

sabalangは安全機構の上で動作する初心者向け言語であり、
Go実行系でもこの前提は変わりません。

- 逃げ道なし: 任意コード実行、ファイルやネットワークへの
  無制限アクセス、プロセス起動、環境変数やトークンの
  読み取りは、IRの命令にも実行系の機能にも入れていません。
  読み書きするのは、引数で渡されたIRファイルと、ホストが
  `SABA_IR_STORE_PATH` で指定した保存先ファイルだけです。
- 接続先固定: RESTは `discord.com`、Gatewayは
  `discord.gg` / `discord.com` 系ホストだけに固定し、
  IRやプログラムから接続先を変えられません。TLS証明書の
  検証も無効化しません。
- トークンはランタイムだけが環境変数 `DISCORD_TOKEN` から
  読み、プログラムからは見えません。エラー文にも
  トークンを出しません。トークンが無い・不正な場合は
  日本語エラーで止まります。
- メンションは許可宣言（allow_mentions / allow_targets）が
  ない限り、本文の無効化に加えて `allowed_mentions` の
  `parse: []` でDiscord側でも無効化します。
- 命令数上限は10000です。dry-runでは全体、実接続では
  イベント1件ごとに数え、無限ループは日本語エラーで
  止めます。Gatewayの受信メッセージにも大きさの上限が
  あります。
- エラー文は日本語で、近い名前が1件だけある場合は
  「もしかして」候補を出します。
- コマンド実行制限（guild_ids・contexts・guild_only・
  installs・channel_ids/channel_env・permissions・
  bot_permissions・bot_owner_only・クールダウン）は
  Python版と同じ意味論・案内文で判定します。制限なし
  コマンドは判定を省略します。owner_env・channel_envで
  指定された環境変数だけを制限判定に読み、秘密らしい名前は
  使わず、値は表示しません。

## 💡 残件

- 実Discordでの目視確認（実Botトークンでの接続、コマンド
  登録、ページ送り、投票・ステッカー送信）は未実施です。
  接続・応答の組み立ては単体テスト（記録用RESTサーバーと
  WebSocketサーバー）で確認しています。
- シャーディングは未対応です。大規模Botでは
  Python版かNode.js実行系を使ってください。
- モーダルのselect / file_upload項目はIR v5のoptions等を
  反映します。実Discord表示の目視確認は残件です。
- Components V2レイアウト・外部コマンド実行・メディア
  組み込みは対応済みです（実Discordでのレイアウト表示と
  画像送信の目視確認は残件）。音声接続そのものは
  実行系では持たず、共通音声サイドカーが担当します。
  サイドカーが無い環境では音声操作はエラーになります
  （黙って成功にはなりません）。文脈のvoice.connected等の
  状態反映は未対応です。
- SQLiteへの書き込みはLinux/macOS・cgo・システムの
  libsqlite3が必要です。読み取りとJSON storeへの移行は純Goで担います
  （書き込み互換を入れない理由は冒頭の説明を見てください）。
  履歴・reminder・共有スキーマの移行は未対応です。
- 音声サイドカーのDAVE（MLSによるE2EE）は未実装です。
  E2EE必須の通話では `join_voice` が明示エラー（503）に
  なり、Rust単体版 `saba-rust voice-sidecar`、または
  Python版サイドカー（discord.py＋davey）が必要です。
  VC参加・再生・録音の転送層（音声Gateway v8・UDP・RTP・
  転送暗号化、本体Gateway・音声Gatewayのresume含む）と
  話者一覧・文字起こし・録音削除・状態取得は実装済みで、
  モックGateway/UDPの単体テストで確認しています。
  実Discordでの目視確認は未実施です。映像送信は未対応で
  明示エラーにします。
- prefixコマンドで実行者権限の判定材料が取れない場合は
  安全側に倒して拒否します。Bot側権限の判定材料が不明な
  場合はPython版と同じく通します。
- owner_onlyとページ状態はメモリ保持のため、再起動を
  またいだ部品操作では効きません（ボタン・選択メニュー
  自体のハンドラは再起動後も動きます）。

## 🧪 テストとCIコマンド

```bash
cd runtimes/go
go vet ./...
go test ./...
go run . /tmp/ir-bot.ir.json --dry-run > /tmp/go.json
cd ../..
node runtimes/node/saba-vm.mjs /tmp/ir-bot.ir.json --dry-run \
  > /tmp/node.json
diff /tmp/node.json /tmp/go.json
```

単体テストは、IR v4 payloadとキー順、純粋な組み込みと
日時、命令数上限、store保存、Discord向けpayload
（allowed_mentions・部品・投票・ページ）、コマンド登録JSON、
モーダルJSON、トークンなし・不正トークンの日本語エラー、
スラッシュ・ボタン・選択・モーダル・context menu・
prefixコマンド・ページ送りの応答、WebSocketの握手と
分割フレームを確認します。
