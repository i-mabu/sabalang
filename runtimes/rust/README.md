# 📌 SabaLang Rust実行系

> 区分: **実験的**（単体バイナリはUnreleasedで未配布、実Discordでの目視確認は未実施。dry-runの意味論は共通テストデータとCIで一致確認済み）。区分の定義は [IR.md](../../IR.md) を参照してください。

`.saba` をコンパイルした中間表現（IR、形式 `sabalang-ir`、対応版
1・2・3・4・5）を読み、dry-run実行とDiscordへの実接続を行う
Rust実行系です。未知の版は日本語エラーで拒否します。

構成は3つに分かれています。

- `main.rs`: VM本体。外部クレートなしで `rustc` だけでビルド
  できるdry-run専用単体。JSONの読み書きも自前です。
  トークンは読みません。
- `discord/`: 実接続用のCargoプロジェクト。TLS/WebSocketが
  必要なため分け、`../main.rs` を `include!` してVMを
  再利用します（VMの重複はありません）。依存は
  tungstenite（rustls）・ureq・serde_json・rustls（ring）の
  最小構成で、版は `discord/Cargo.lock` で固定します。
  serenityのような大きな依存は使いません。
- `standalone/`: コンパイラ（.saba→IR）と実行系を1つに
  まとめた単体バイナリ `saba`。check / compile / run を
  はじめ全CLIに対応し、生成IRはPython版・Go版と
  バイト一致します。詳細は `standalone/README.md` を
  参照してください。

## 💡 使い方

```bash
# IRへコンパイルする
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba \
  --out /tmp/ir-bot.ir.json

# dry-run単体（外部クレートなし）
rustc --edition=2021 -D warnings -O \
  -o /tmp/saba-vm-rust runtimes/rust/main.rs
/tmp/saba-vm-rust /tmp/ir-bot.ir.json --dry-run

# 実接続（Cargoプロジェクト）
cd runtimes/rust/discord
cargo build --locked --release
DISCORD_TOKEN=（Botトークン） \
  ./target/release/saba-vm-rust-discord /tmp/ir-bot.ir.json

# 実接続バイナリでもdry-runできる（トークン不要）
./target/release/saba-vm-rust-discord /tmp/ir-bot.ir.json --dry-run
```

dry-runはPython版run_dry_runと同じ順序（ready、message、
イベント系、commands、context、prefix、button/select、
modal、schedule、reminder）で実行し、
アクション（reply / log / send / edit_message / typing /
show_modal / remind 等）のJSON配列を1行で出します。順序と
アクション形式・キー順はPython版run_dry_runとそろえています。

storeの保存先ファイルは、ホストが環境変数
`SABA_IR_STORE_PATH` で指定した場合だけ読み書きします。
共有項目は `SABA_SHARED_STORE_PATH` へ分けます。
プログラムからは場所が見えません。実接続でも同じです。
SQLiteは新規クレートを増やさず、システムのlibsqlite3を
動的に読み込んで使います（Linuxはlibsqlite3.so.0、macOSは
libsqlite3.dylibをdlopen、Windowsはwinsqlite3.dllを
LoadLibrary）。純Rustのファイル形式writerは、B-tree・
freelist・WAL/journal・libsqlite3互換ロックまで再現しないと
共有storeを他プロセスと同時に書くときに既存DBを壊す恐れが
あるため実装していません。既存DBは書き込む前に
`PRAGMA integrity_check` で整合性を確かめ、壊れていれば
上書きせず明示エラーで止めます。表・列・索引を足すなど
形を変える場合だけ、先に `VACUUM INTO` で
`<DB>.bak-YYYYMMDD-HHMMSS` へ退避コピーを取り、表の用意・
履歴追記・リマインダー完了・共有スキーマ登録は取引で
行います。ライブラリが無い環境ではSQLite指定時に明示
エラーとなり、JSONへ黙って切り替えません。

## 💡 実接続の対応範囲

- Gateway接続（identify / heartbeat / resume / 再接続）、
  ready、messageCreate、interactionCreate（スラッシュ
  コマンド・サブコマンド・context menu・ボタン・選択
  メニュー・モーダル送信）。
- コマンド登録（全体用とサーバー限定用を分け、contexts・
  integration_types・default_member_permissionsを反映）、
  reply / followup / update /
  send / edit_message / typing / defer / show_modal /
  disable_components。
- Embed・ボタン・選択メニュー（string / user / role /
  channel / mentionable）・投票・返信参照・メディアURL・
  ステッカー。pagesは最初のページ表示までです。
- Components V2レイアウト（container / text / separator /
  section / thumbnail / gallery / action row）のREST送信。
  `IS_COMPONENTS_V2` フラグを付け、content・Embed・投票・
  ステッカーとは併用せず、編集時は旧content・Embedを
  消します。Webhook送信は `with_components=true` を付け、
  添付（`attachment://` 参照含む）はmultipartで送ります。
- メディア実ファイル生成・加工（make_image /
  process_image / overlay_image / frame_image /
  image_info）。Botフォルダ配下の相対パスだけに書き、
  既存ファイルは `overwrite: true` が必要です。依存を
  増やさない自前コーデックでPNG・BMP・GIF・JPEG・WebPを
  読み書きします（JPEGはDCT・ロスレス、WebPはロスレス・
  ロッシー両対応。制限は残件参照）。
- run_externalの実実行。bot宣言 `external_commands` の
  許可リストだけをシェルなしで実行し、引数・入力・出力
  上限、宣言以下のタイムアウト、最小環境変数
  （PATH・LANG・LC_ALL・TZ等だけ）を効かせます。
  非ゼロ終了は例外にせず exit_code で返します。
- scheduleの周期実行（interval / daily、ゾーン指定）、
  reminderの遅延実行（再起動時に残っていた分も仕掛け直し）、
  prefixコマンド、store保存（`SABA_IR_STORE_PATH`）。
- プレゼンス（status / activity）とintent宣言の反映。
  チャンネル名でのsendは、接続中に覚えたチャンネル名だけ
  解決します（ID指定が確実です）。

## 💡 対応範囲（IR）

- IR版1・2・3・4・5（形式 `sabalang-ir`）。未知の版・形式は拒否。
- ハンドラ（ready / message / modal / button / select等）、
  スラッシュコマンド（command_groupのサブコマンドを含む）、
  context_menu、prefix_command（別名を含む）、modal
  （show_modalと送信ハンドラ）、schedule、reminder。
- 文: reply / send / update / followup / edit_message /
  typing / defer / log / show_modal / remind /
  disable_components、let / assign / assign_property /
  assign_index / reset、if / for / while / break / continue /
  try / throw / stop / return / expr。
- 式: literal / template / var / property / method / unary /
  binary / list / record / index / call。
- 組み込み: append / push（リスト自体を返す）/ len / count /
  text / number / integer、member_store_for /
  guild_store_for、append_record / recent_records /
  count_records、reminder_count / schedule_reminder /
  cancel_reminder / list_reminders、純粋組み込み
  （文字列・数値・レコード・リスト）と日時組み込み
  （now / timestamp / date_parts / format_datetime /
  add_days / weekday等）。ユーザー関数にも対応します。
  日時のゾーンは `/usr/share/zoneinfo` があれば読み、
  無ければ主要ゾーンの固定オフセットで代用します。
- store（guild / member / global、項目の代入・reset）、
  history（上限で古い記録を落とす）、reminderの予約・取消・
  一覧、Embed・ボタン・選択メニュー・投票・pages等の
  ペイロード。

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
- 音声操作（join_voice / leave_voice / play / speak /
  pause_playback / resume_playback / stop_playback /
  start_recording / stop_recording / start_video /
  stop_video）は、dry-runでは実接続せず
  action記録に残し、実接続では共通音声サイドカーへ委譲します。
  接続先は環境変数 `SABA_VOICE_SIDECAR_URL`（localhostの
  http URLだけ）と `SABA_VOICE_SIDECAR_TOKEN`（bearerトークン）
  で指定し、未設定・localhost以外は明示エラーです。speakは
  bot宣言の speech、録音と join_voice listen は
  voice_recording enabled がIRに無いとエラーです。
- Rust単体バイナリ（`standalone/`）にはDAVE（Discord音声
  E2EE）のコア（MLS・フレーム暗号化・セッション状態機械、
  `standalone/src/dave/`）と音声トランスポート（本体Gateway・
  音声ゲートウェイWebSocket v8・UDP/RTP・Opus・転送暗号化・
  DAVE op 21〜31・切断時resume）を配線済みで、単体版
  サイドカーの `join_voice` はDAVE必須の通話へも参加できます。
  VC参加・退出・移動、再生キュー・一時停止・ループ・音量、
  読み上げ、録音・文字起こし、ステージVCにも対応します。
  RFCテストベクタとモックGateway/UDPの統合テストで検証して
  いますが、実Discordとの相互運用は未確認です。通常VCの映像は
  `start_video` / `stop_video` で送れます（H264 RTP送信、
  DAVE必須時はフレーム暗号化、モック検証まで。実Discord
  表示は未確認）。Go Live専用の画面共有ストリームは
  対象外です。本体Gatewayは切断時にresumeします。
  自前実装のP-256演算は定数時間ではなく通話ごとの使い捨て
  鍵前提です。
- action文（leave_guildはguild_leave必須、その他は実接続で
  RESTへ）、message_effect（send戻り値はdry-runでは
  dry-run-message-N）、payloadのattachments /
  clear_attachmentsに対応します。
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
Rust実行系でもこの前提は変わりません。

- 逃げ道なし: 任意コード実行、ファイルやネットワークへの
  無制限アクセス、プロセス起動、環境変数やトークンの
  読み取りは、IRの命令にも実行系の機能にも入れていません。
  読み書きするのは、引数で渡されたIRファイルと、ホストが
  `SABA_IR_STORE_PATH` で指定した保存先ファイルだけです。
- トークンは環境変数 `DISCORD_TOKEN` を実接続ランタイム
  だけが読み、プログラムからは見えません。dry-run単体は
  トークンを読みません。
- 接続先は `discord.com` のRESTと、そこが返すGateway
  （`*.discord.gg` / `*.discord.com` のみ検証）へ固定し、
  IRやプログラムから接続先を変える口はありません。
- メンションは許可宣言（allow_mentions）がない限り
  `@everyone` / `@here` を無効化し、送信時は
  `allowed_mentions: {parse: []}` を付けます。
- 命令数上限は10000（実接続ではイベント単位）で、無限
  ループは日本語エラーで止めます。式・呼び出し・JSONの
  入れ子にも上限があります。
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

- 実Discord接続での目視確認（テスト用Botでの接続・
  コマンド登録・各アクションの実送信）は未実施です。
  ビルドとdry-run一致、トークンなし時の日本語エラー
  までは確認済みです。
- pagesのページ送り操作（ボタンでの遷移）は未対応で、
  最初のページだけ表示します。
- メディアの制限: JPEGはベースライン・拡張逐次・
  プログレッシブDCT（ハフマン、スペクトル選択・逐次近似・
  リスタートマーカー含む）とロスレス予測（予測子1〜7・
  ポイント変換・リスタート時の予測リセット、ffmpeg等の
  精度9・可逆色変換RGB形式含む）の復号に対応し、精度は
  2〜16bit（12bit含む、8bitへ換算）です。符号化は品質90・
  4:2:0です。算術符号・階層型は、統計モデルと差分
  フレームの検証用符号化器が手元になく誤復号を避けるため
  明示エラーです。WebPはロスレス（VP8L、変換
  4種・メタハフマン・LZ77・アニメーション含む）と
  ロッシー（VP8キーフレーム、セグメンテーション・
  ループフィルタ・ALPH・アニメーション含む）の復号と、
  ロスレス符号化（予測＋緑差分変換）・ロッシー符号化
  （VP8キーフレーム、16x16/8x8予測のモード選択、alphaは
  ALPHでロスレス保持、ループフィルタなし）に対応し、
  出力時は小さい方を自動で選びます（アニメーションは
  フレームごと）。色差の拡大は双線形
  補間のため、libwebpと画素が数値で少し違う場合が
  あります。GIF・WebPのアニメーションは全
  フレーム・遅延・ループ回数を読み、加工・合成・額縁の
  後もGIF・WebP出力で保持します（他形式は先頭フレーム）。
  GIF書き出しはフレームごとに256色・二値透明へ減色
  します。BMPは無圧縮（1 / 4 / 8 / 24 / 32bit）だけ
  読み、書き出しは24bitで透明度を落とします。
  make_imageのtextとframe_imageのtitle・authorは
  ASCII・半角カナ・JIS第二水準までの漢字・カラー絵文字
  （単一コードポイント約8,500字と、複合絵文字シーケンス
  約4,000件）等を収めた埋め込みビットマップフォント
  （16x16・4階調、Noto Sans CJKとNoto Color Emoji由来、
  SIL Open Font License 1.1、生成は
  scripts/generate_media_font.py）で描画し、収録外の
  文字は豆腐（□）になります。ZWJ結合・国旗（地域表示子
  ペア・タグ国旗）・肌色・キーキャップ等の複合絵文字は
  フォントのGSUB合字表にあるシーケンスを最長一致で
  1セルに合成して描画し、収録外の複合列は要素ごとに
  描画します。異体字セレクタ・結合文字等は幅ゼロです。
- run_externalのタイムアウト時は直接の子プロセスだけ
  止めるため、孫プロセスが残る場合があります。
- オートコンプリートは関数を評価して候補を返します。
  実Discord表示の目視確認は残件です。
- reminderの再起動時挙動は、残っていた分を起動時点から
  遅延し直す形です（期限切れ分の即時実行はしません）。
- IRへ変換できない構文（Discord操作の文など）は
  コンパイル時に日本語エラーになります。Python版では
  そのまま実行できます。

## 🧪 CIコマンド

```bash
PYTHONPATH=src python3 -m sabalang.cli compile examples/ir-bot.saba \
  --out /tmp/ir-bot.ir.json
rustc --edition=2021 -D warnings -O \
  -o /tmp/saba-vm-rust runtimes/rust/main.rs
/tmp/saba-vm-rust /tmp/ir-bot.ir.json --dry-run > /tmp/rust.json
node runtimes/node/saba-vm.mjs /tmp/ir-bot.ir.json --dry-run \
  > /tmp/node.json
diff /tmp/node.json /tmp/rust.json
cd runtimes/rust/discord
cargo build --locked
cargo audit
cd ../standalone
RUSTFLAGS="-D warnings" cargo test --locked --release
```

数値のJSON表記・文字列化はJavaScriptの `String(number)` /
`JSON.stringify(number)` と同じ正準表記にそろえてあります
（整数値は小数点なし、`-0` は `0`、指数表記は絶対値が
`1e21` 以上か `1e-6` 未満のときだけ）。

GitHub Actionsでは、`runtimes/rust/` 配下かビルド定義が
変わったpush/PRと手動実行（workflow_dispatch）で、
Releaseと共通のreusable workflow
（`.github/workflows/rust-binaries.yml`）が4プラットフォーム
（linux/amd64・linux/arm64・windows/amd64・darwin/arm64）の
ネイティブテスト・releaseビルド・実機smokeを行います。
