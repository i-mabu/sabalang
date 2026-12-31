# 🗺️ ロードマップ

## ✅ 第1段階: 最小Bot（v0.1.0）

- 字句解析・構文解析・検査（行番号付き日本語エラー）
- `bot` 宣言（名前、intents）
- `on ready` / `on message`
- スラッシュコマンド（string / number / boolean / member / channel
  オプション、required / default / min / max）
- `let`、代入、`if` / `else`、`reply`、`send`、`log`、`stop`
- 文字列補間、プロパティ参照、比較、論理、contains、算術
- `reply ephemeral`
- CLI: `saba check`、`saba run --dry-run`、`saba run`、
  `saba --version`、`saba --help`
- 偽Discord環境のテスト用API
- 安全側既定値（Bot自身のメッセージ除外、メンション無効化、
  トークン警告、message_content intent 必須）

## ✅ 第2段階: 画面部品（v0.2.0）

- Embed（title / description / color / field / footer など）
- ボタン（style、link、emoji、disabled、persistent）
- 選択メニュー（option、min_values / max_values）
- モーダル（field、required、min_length / max_length）
- ページ送り（pages / page、前へ・次へ自動付与）
- 永続部品（再起動後も使えるボタン・選択メニュー）
- owner_only と timeout、期限切れ案内
- update / disable buttons / show_modal

## ✅ 第3段階: サーバー管理（v0.3.0）

- メンバー参加・退出・更新、メッセージ編集・削除、
  リアクション追加・削除、VC状態、チャンネル・ロール・
  サーバーの作成・削除・更新イベント
- ロール・チャンネル操作（作成、削除、名前変更、トピック、
  付け外し、検索）
- kick / ban / unban / timeout / remove_timeout
- メッセージ操作（pin、削除、リアクション、DM送信）
- 権限宣言（permission）と guild_only の検査強化、
  実行者・Bot双方の権限ゲート

## ✅ 第4段階: 保存と定時実行（v0.4.0）

- store（サーバー・メンバー・全体の保存領域、型付き宣言、
  default 必須、reset、member_store_for / guild_store_for）
- SQLite への永続化（既定は .saba ファイルの隣、
  `--store` / `SABA_STORE_PATH` で変更、dry-run はメモリ内）
- 定時実行（daily at + timezone、every 間隔、
  サーバーごと / global、取りこぼしは再実行しない）
- 代入の拡張（store 項目への代入、`+=` / `-=`）

## ✅ 第5段階: 運用（v0.5.0）

- `saba new`（minimal / greeting / points テンプレート、
  Docker / docker compose / systemd 例、.env.example）
- `saba test`（偽Discordで ready・message・全コマンド・
  全scheduleを流し、`.test.json` の期待文字列も確認）
- `saba doctor`（接続せずに環境・トークン有無・特権intent・
  store保存先を診断。トークンの値は表示しない）
- エラー通知（標準エラー＋任意の通知先チャンネル、
  同じ通知は60秒に1回まで、メンション無効）
- 再接続の案内（切断・再開・再接続回数、ログイン失敗と
  特権intent未有効化の対処案内）

## ✅ 第6段階: 音声（v0.6.0）

- VC参加・退出・移動（join_voice / leave_voice、self_deaf）
- 音声再生（Botフォルダ内のファイルだけ、volume、loop、
  サーバーごとのキュー20件、一時停止・再開・停止）
- 読み上げ連携（speak。VOICEVOX互換HTTPの SABA_TTS_URL と、
  外部コマンドの SABA_TTS_COMMAND。speaker / rate / volume）
- voice 状態、member.voice_channel、voice_channel オプション型、
  on playback_end
- 権限宣言（connect / speak）と guild_voice_states intent の検査、
  saba doctor の ffmpeg / PyNaCl / 読み上げエンジン診断

## ✅ 第7段階: 乱数・リスト・関数・集計・履歴（v0.7.0）

- 乱数（random_int / random_number / chance / choice / shuffle。
  偽Discordでは seed で再現可能）
- リスト・レコードリテラル、添字、count / append / join /
  first / last / sum / keys、for / break / continue
- 関数（fn / return、型付き引数、再帰上限、権限宣言の伝播）
- store列挙・集計（store_entries / store_count / store_sum /
  top_members でランキング）
- 履歴（history 宣言、append_record / recent_records /
  count_records、保持上限、SQLite永続化）
- ハイフン付きコマンド名（game-logs 等）

## ✅ 第8段階: コマンド拡張（v0.8.0）

対応範囲表「1. コマンド」の未対応・一部対応への対応。
ハイブリッドコマンドは意図的に対応しない。

- サブコマンド／グループ（`command_group`、2階層まで。
  グループ設定は配下へ伝播）
- コンテキストメニュー（`context_menu user` / `message`、`target`）
- オートコンプリート（`autocomplete 関数名`）、固定選択肢
  （`choices`）、文字列長制限（`min_length` / `max_length`）
- オプション型 `mentionable` / `attachment`
  （添付は受け取りの土台まで。`max_size` / `extensions` で制限）
- 実行文脈（`contexts guild, bot_dm, private_channel`）と
  ユーザーインストール（`installs guild, user`）
- コマンド名・説明・オプション・選択肢の多言語化
  （`name_localization` / `description_localization`）
- クールダウン（`cooldown 数値 単位 per 範囲 rate 回数`）
- プレフィックスコマンド専用構文（`prefix_command`、別名、
  型付きオプション、使い方の返信）
- コマンド同期・ギルド単位の出し分け（`guilds "ID"`、
  bot宣言の `command_sync global / guilds / manual`、`saba sync`）
- サンプル `examples/commands.saba`

## ✅ 第9段階: メッセージ・Embed・部品・モーダル（v0.9.0）

対応範囲表「2. メッセージ」「3. Embed」「4. 部品」
「5. モーダル」の未対応・一部対応への対応。

- defer / followup、typing、メッセージ編集・削除の一般化
  （`edit_message`、`delete_message delay`）
- 履歴取得（`fetch_message` / `fetch_messages` /
  `search_messages`、`read_message_history` 権限必須）と
  一括削除（`purge_messages`、上限必須・ピン留め保持）
- メンション個別許可（`allow_mention` / `allow_mentions`）と
  返信参照（`reply_to`）、メッセージのプロパティ拡充
- 投票（`poll`、`send_polls` 権限必須、`end_poll`）
- Embed の author / thumbnail / image / timestamp / url と
  複数Embed
- ユーザー／ロール／チャンネル／mentionable 選択メニュー
  （初期選択、`selected_items` / `selected_ids`）
- Components V2（`layout`。discord.py 2.6 以上で可能な範囲）
- モーダルの動的初期値（宣言側 `default` と
  `show_modal ... with {...}`）、モーダル内選択メニュー、
  モーダル内ファイルアップロード（discord.py 2.7 以上で
  可能な範囲。件数・サイズ・拡張子で制限）
- discord.py の任意依存を `>=2.7` へ引き上げ
- サンプル `examples/messages.saba`

## ✅ 第10段階: イベント・メンバー・ロール・チャンネル（v0.10.0）

対応範囲表「6. イベント」「7. メンバー・ユーザー」
「8. ロール」「9. チャンネル」の未対応・一部対応への対応。
生Gatewayイベントは意図的に対応しない。

- イベント: 一括削除、スレッド（作成・削除・更新・
  メンバー参加/退出）、招待作成・削除、絵文字・
  ステッカー更新、プレゼンス更新、タイピング開始、
  Webhook更新、スケジュールイベント（作成・更新・削除・
  開始・終了）、AutoMod（ルール作成・更新・削除、実行）、
  監査ログ作成、切断・再接続ハンドラ（必須intent検査つき）
- メンバー: プロパティ拡充（アバター、参加日、ロール一覧、
  ニックネーム、色など）、ニックネーム変更、検索・一覧・
  取得（件数上限と特権intent必須）、DMチャンネル作成、
  プレゼンス参照（特権intent必須）、Bot自身のプレゼンス
  設定（bot宣言の `presence` と `set_presence` 文）
- ロール: `edit_role`（名前・色・権限・位置・hoist・
  mentionable）、プロパティ拡充、ロールメンバー一覧、
  検索・一覧、作成時オプション
- チャンネル: カテゴリ指定作成（news / stage / forum 含む）、
  `edit_channel`（カテゴリ・位置・スローモード・NSFW）、
  権限上書き、招待リンク作成・一覧・削除、Webhook
  作成・一覧・編集・削除・送信（URL・トークンは非公開）、
  検索・一覧拡充
- 権限名の拡充（manage_nicknames、create_instant_invite、
  manage_webhooks など）と `administrator` 付与のガード
- サンプル `examples/community.saba`

## ✅ 第11段階: スレッド・フォーラム・ステージ、スケジュールイベント・監査ログ・AutoMod（v0.11.0）

対応範囲表「10. スレッド・フォーラム・ステージ」
「11. スケジュールイベント・監査ログ・AutoMod」の
未対応・一部対応への対応。

- スレッド: `create_thread`（公開／非公開、メッセージ起点、
  自動アーカイブ、スローモード）、参加・退出、メンバー
  追加・削除、アーカイブ・ロック・編集・削除、一覧・検索。
  非公開スレッドは専用権限宣言が必須で、`private` が式の
  場合は公開・非公開の両宣言を要する
- フォーラム: `create_forum_post`（タグ付き投稿、本文必須）、
  `create_forum_tag` / `list_forum_tags`、タグの
  追加・削除・設定（最大5件）
- ステージ: `start_stage` / `stage_instance` / `edit_stage` /
  `end_stage`、スピーカー招待・聴衆へ移動
- アナウンス公開: `crosspost`（別名 `publish_message`）
- スケジュールイベント: 作成・編集・削除・開始・終了・
  キャンセル、一覧・検索。日時はタイムゾーン付き
  ISO 8601 必須、`external` は場所と終了日時が必須
- 監査ログ: `fetch_audit_logs`（件数必須・上限100、
  action・user・before・after・oldest_first で絞り込み）
- AutoMod: ルール作成・編集・削除・一覧。既定では無効で
  作成し、明示的に有効化する。トリガー種別ごとの必須項目と
  アクションごとの必須項目を検査する
- サーバー設定: `edit_guild`（名前・説明・アイコン・
  バナー・AFK・システムチャンネル・ロケール・認証レベル等）。
  owner譲渡・vanity・コミュニティ化・発見可能化は
  意図的に露出しない
- 絵文字・ステッカー・サウンドボード: 作成・編集・削除・
  一覧・検索とサウンドボード再生（discord.py 2.7 で可能な
  範囲）。素材は Botフォルダ内の相対パスだけで、実接続では
  サイズ上限も確認する
- 新しい型（`forum_tag` / `stage_instance` /
  `soundboard_sound`）と権限名の拡充
  （`create_expressions`、`manage_expressions` など）
- サンプル `examples/threads.saba`


## ✅ 第12段階: 添付・メディア、リアクション、VC・録音・文字起こし、権限（v0.12.0）

対応範囲表「12. ファイル・メディア」「13. リアクション・
絵文字」「14. ボイス・音声」「15. 権限・intent」の
未対応・一部対応への対応。URL再生と Go Live は対象外。

- 添付送信: `attach`（単文修飾とペイロード、最大10件、
  `permission attach_files`）、`local_file` /
  `spoiler_file`、編集時の差し替えと `clear_attachments`。
  Botフォルダ内相対パスだけ、拡張子限定、1件
  25,000,000バイトまで
- ステッカー送信: `sticker`（最大3件）と `send_sticker`
  （`permission use_external_stickers`）。Webhook・編集では不可
- 埋め込み動画・GIF: `video` / `gif`（合わせて最大5件、
  `permission embed_links`、`https://` と拡張子で制限）
- 添付受け取り: `message.attachments` /
  `first_attachment`、プロパティ拡充、
  `download_attachment`（既定上限10,000,000バイト、
  既定で上書きしない）
- 画像生成・加工: `make_image` / `process_image` /
  `overlay_image` / `image_info`。PNGは標準ライブラリだけで
  処理し、PNG以外は Pillow（任意依存 `image`）がある場合だけ
- リアクション: `reaction_users`（別名
  `list_reaction_users`、最大100件、
  `permission read_message_history`）、
  `clear_reaction` / `remove_user_reaction`、
  `guild_emoji` / `emoji_mention`、絵文字オブジェクト指定、
  `reaction` / `message.stickers` プロパティ拡充
- VCメンバー管理: `mute_member` / `unmute_member` /
  `deafen_member` / `undeafen_member` / `move_member` /
  `disconnect_member`（権限宣言と intent 必須）
- 音声受信・録音・文字起こし: bot宣言の
  `voice_recording enabled` 明示opt-in、
  `join_voice ... listen`、`consent_notice` 告知必須、
  `max_seconds` 1〜600、`on recording_end` /
  `on transcription`、`transcribe_file`、文字起こし
  エンジン連携（`SABA_STT_URL` / `SABA_STT_MODEL` /
  `SABA_STT_COMMAND`）。録音ファイルは既定で削除する。
  実接続の受信は対応クライアントがある場合だけ開始でき、
  discord.py 本体だけでは日本語エラーで案内する
- 権限上書き・権限チェック: `edit_channel_overwrite`
  （allow / deny / neutral の部分編集）、
  `sync_channel_permissions`、`lock_channel` /
  `unlock_channel`（解除は中立へ戻す）、
  `list_channel_overwrites` / `channel_overwrite`、
  `has_permission` / `has_any_permission` /
  `has_all_permissions` / `member_permissions` /
  `bot_permissions` / `has_role` / `has_any_role` /
  `has_all_roles` / `is_owner` / `is_administrator` と
  メソッド形式。`administrator` は全権限として扱い、
  チャンネル指定で上書きを反映する
- 新しい型 `file` / `recording` / `transcript`、偽Discordの
  仮想ファイル・リアクション保持・録音イベント、
  `saba doctor` の録音・文字起こし・Pillow診断
- サンプル `examples/media.saba`

## ✅ 第13段階: 保存・定時実行、運用、言語機能（v0.13.0）

対応範囲表「16. 保存・定時実行」「17. 運用・エラー処理」
「18. 言語機能」の未対応・一部対応への対応。
任意ファイル読み書き、非同期の直接記述、クラスは対象外。

- リマインダー: `reminder` 宣言と `remind ... in/after/at`、
  SQLite永続化、再起動時の `reminder_restart fire|skip`、
  実行済み先行確定による二重実行防止、`schedule_reminder` /
  `cancel_reminder` / `list_reminders` / `reminder_count`、
  件数・遅延・引数の上限
- シャーディング: `sharding auto` /
  `sharding manual count N ids ...`、環境変数上書き、
  `bot.shard_count` / `bot.shard_ids`
- ロギング: `log debug|info|warn|error`、bot宣言の
  `logging { level ... format text|json }`、CLI・環境変数
  上書き、ファイルローテーション、秘密情報の伏せ字
- ファイル分割: 入口配下限定の `import`、`extension`、
  `saba run --watch` のホットリロード（検査通過版だけ採用、
  intents・シャーディング・録音設定は再起動必須）
- 文字列操作拡充、辞書（要素代入・key/value反復・合流・
  組み込みとメソッド）、リスト補助、日付・時刻
  （bot宣言の `timezone` 基準）、`try` / `catch` / `finally` /
  `throw`、`while`（最大10,000回）
- 外部HTTP: 許可ホスト明示・HTTPS既定・SSRF検査・
  タイムアウト・応答サイズ上限・リダイレクト制御・
  環境変数経由の認証情報。偽Discordではスタブ応答で検証
- サンプル `examples/operations.saba` と
  `examples/parts/operations_extra.saba`

## ✅ 最終段階: 対応範囲表の残件と CI 修正（v0.14.0）

対応範囲表140件の棚卸しで残っていた細部への対応（#7）。
意図的に対応しない7件は対象外のまま。

- スケジュールイベントのカバー画像: 作成時の
  `image: "assets/cover.png"`、`edit_scheduled_event` の
  `image` / `clear_image`（Botフォルダ内相対パスだけ）
- サーバー設定の残り: `edit_guild` の `splash` /
  `discovery_splash` / `clear_splash` /
  `clear_discovery_splash` / `system_channel_flags` と
  `guild.splash_url` / `guild.discovery_splash_url` /
  `guild.system_channel_flags`。owner譲渡・vanity・
  コミュニティ化・発見可能化は引き続き露出しない
- フォーラム細部: `edit_forum_tag` / `delete_forum_tag`、
  作成・編集時の `default_sort_order` / `default_layout` /
  `require_tag` / `default_thread_slowmode` /
  `default_reaction_emoji`、`media` チャンネル種類
- 音声受信の実接続: 任意依存 `sabalang[voice-recv]`
  （discord-ext-voice-recv）がある場合に
  `join_voice ... listen` で受信対応クライアントへ接続し、
  WaveSink で録音する。無い場合は従来どおり日本語エラー。
  実接続での受信は未検証
- CI修正: v0.12.0 / v0.13.0 の CI が
  `media_permissions` の必須 `role` オプション未指定で
  失敗していたため、CI の dry-run 実行へ
  `--option role=運営` を追加した

## ✅ 第15段階: Bot権限だけの宣言・環境変数・オーナー確認（v0.15.0）

nightcalm 試作で挙がったP0不足機能の第1段階（#8）。

- `bot_permission`: 実行者には要求せずBot側の権限だけを
  必須にする宣言。コマンド／グループ（継承）／
  プレフィックス／コンテキスト／イベント／部品ハンドラ／
  `schedule` / `reminder` / 関数に対応し、checker・
  偽Discord・実接続の全経路で判定する。既存 `permission`
  （実行者＋Bot、default_permissions 反映）は後方互換。
  危険な操作はどちらかの宣言で守られ、無宣言は検査エラー。
  `administrator` 付与は実行者側宣言が引き続き必要
- 環境変数: bot 宣言の `env allow` に明示した名前だけ
  `env("名前"[, "既定値"])` / `env_list("名前")` で読める。
  名前は固定文字列のみ、トークン・鍵・接続文字列らしい
  名前は許可しても読めない。dry-run / テスト / 偽Discordは
  実環境を読まず、偽Discordは `environ=` で注入できる。
  doctor は設定有無だけ表示し、値は出さない
- Botオーナー: `owner_env "SABA_OWNER_ID"` /
  `owner_id "..."` で指定し、`bot_owner_only` 宣言と
  `is_bot_owner(member)` / `bot_owner_ids()` で判定する。
  未設定・形式不正時は誰もオーナーでない（安全側）。
  既存 `is_owner`（サーバーオーナー）と部品 `owner_only`
  （出した人だけ操作可）は意味を変えない
- サンプル `examples/settings.saba`（期待値JSON付き）と
  CI の check / dry-run 対象へ追加

## ✅ 第16段階: Bot間DB共有（共有store）（v0.16.0）

nightcalm 試作で挙がったP0不足機能の第2段階（#8）。
現行版は5体で単一SQLiteを共有するのに、試作はBotごとに
store が分かれてポイントが連動しなかった問題への対応。

- `shared` 修飾: 項目単位（`points: number default 0 shared`）と
  宣言全体（`store shared member`）の両方。明示opt-inで、
  共有でない項目・履歴・リマインダーはBot専用の保存先のまま。
  既存 `.saba` と既定の保存先は後方互換
- 保存先は `--shared-store` / `SABA_SHARED_STORE_PATH`。
  共有項目があるのに未指定なら起動エラー（doctor でも診断）
- 同じ名前（範囲と項目名）の共有項目は同じデータを指す。
  片方にしか無い項目は可。型・default の食い違いは
  登録済み定義と突き合わせて起動時に行番号付きで弾く
- WAL＋busy_timeout＋`BEGIN IMMEDIATE`＋再試行。
  `+=` / `-=` は取引内で完結する原子的な加減になり、
  複数Botの同時加減でも値が消えない。権限は `600`
- dry-run / テスト / 偽Discordは既定でメモリ内共有。
  偽Discordは同じ `shared_store=` / `shared_store_path=` の
  注入で複数Bot連携を再現できる
- サンプル `examples/shared-points.saba` を追加

## ✅ 第17段階: localhost HTTP・文字起こし実接続（v0.17.0）

nightcalm 試作で挙がったP0不足機能の第3段階（#8）。
localhostのllamaへ接続できず `/ai` が書けないことと、
whisper実接続が無く `/transcribe` が未実装案内のみだった
ことへの対応。

- `allow_local "127.0.0.1:11434"`: ループバックの
  ホスト:ポート完全一致だけを明示opt-inで許可。
  ワイルドカード不可、その宛先だけ平文HTTP可。
  許可外ポート・プライベートLAN・メタデータ宛先は
  opt-in しても拒否。リダイレクト先も再検査し、
  `localhost` の解決先がループバック以外なら接続しない
- 文字起こし: `SABA_STT_URL` 設定時だけ Whisper互換
  エンジンへ実接続。OpenAI互換
  `/v1/audio/transcriptions` と whisper.cpp `/inference`
  （`SABA_STT_FORMAT=whisper`、URL末尾で自動判定）の
  両形式、`SABA_STT_API_KEY` / `SABA_STT_TIMEOUT`、
  `transcribe_file` の `prompt` に対応。リダイレクト
  不追従、メタデータ宛先拒否、サイズ・タイムアウト上限、
  エラーは日本語で status のみ案内
- サンプル `examples/local-ai.saba` を追加し CI 対象へ。
  検証はモックサーバーまでで、実whisper・実Discordは未実施

## ✅ 第18段階: 許可サーバー管理（v0.18.0）

nightcalm 試作の残件実装（#9）の第1段階。許可サーバー以外へ
入ったBotが退出できず、履歴がBotごとに分かれ、環境変数の
初期リストを実行中に変えられなかった問題への対応。

- ギルド退出: bot宣言 `guild_leave enabled` の明示opt-in
  （既定無効）と、対象・理由必須の `leave_guild` 明示文が
  そろった場合だけ、いま処理しているサーバーから退出できる。
  関数・reminder・`on guild_leave` の中には書けず、退出で
  そのハンドラは終わる。偽Discordは `left` / `leave_reason`
  と `guild_leaves` へ記録し、dry-run は実退出しない。
  切替はホットリロード不可で再起動必須、doctor でも警告
- 共有履歴: `history shared 名前 { limit 件数 }` で、その履歴
  だけが共有storeへ入る。同じ名前は同じ履歴を指し、limit の
  食い違いは登録済み定義と突き合わせて起動時に弾く。
  追加・間引きは共有側の即時取引で原子的に行う
- 環境変数上書き: `env { allow "名前" override "名前" }` と
  明示した非秘密の設定だけ、`env_list_add` /
  `env_list_remove`（削除印で初期項目を無効化）/
  `env_list_reset` / `env_set` / `env_clear` で共有store側へ
  上書きできる。環境変数そのものは書き換えず、`owner_env` は
  上書き不可。値は記録・表示しない。共有先未指定の実接続は
  起動エラー
- サンプル `examples/guild-access.saba` を追加。
  実Discordでの退出確認は未実施（偽Discordまでの検証）

## ✅ 第19段階: 予約語の名前・オプション順序・型・ping（v0.19.0）

nightcalm 試作の残件実装（#9）の第2段階。現行版の
コマンド名・オプション名・順序・型をそのまま書けず、
`disable`→`off` のような改名や型の代用が必要だった
問題への対応。

- 予約語の名前: コマンド名・グループ名・サブコマンド名・
  プレフィックスコマンド名と別名・オプション名に予約語を
  使える（`command disable`、`option title: string`）。
  引用符表記（`command "stop"`、`option "title": string`）も
  可。文の先頭では従来どおり文として読むため、`stop` 文・
  `disable buttons`・`reset store項目` は変わらない。
  演算子・固定値の語（`and` / `true` / `none` 等）は式で
  参照できないためオプション名には使えない
- オプション順序: スラッシュコマンドは宣言順自由。
  Discord の登録では required を前に並べる決まりのため、
  登録時に required 優先で安定に並べ替える（表示順も
  登録順。任意→必須の表示は Discord 側制約で不可）。
  プレフィックスコマンドは位置で受け取るため従来どおり
  required 先行を要求する
- 型: `integer`（整数だけ。min / max / default / choices /
  autocomplete 対応）と `text_channel`（テキストだけ。
  アナウンス含む）を追加。`channel` は全ギルドチャンネル
  へそろえた
- `bot.ping`（Gateway遅延・ミリ秒、未接続時は -1）と
  `bot.uptime`（稼働秒数、ホットリロードで戻らない）を
  追加。偽Discordは決定的な既定値と advance_time で再現
- サンプル `examples/command-options.saba` を追加し、
  `examples/ping.saba` へ ping / uptime 表示を入れた。
  実Discordでの登録・表示順確認は未実施（偽Discordと
  登録順の単体確認まで）


## ✅ 第20段階: 状態・招待・連携（v0.20.0）

nightcalm 試作の残件と水無瀬組試作の言語側不足（#9）の
第3段階。文字列詰めの近似や、状態・集計・連携の
手作業を言語側で受け持つ対応。

- store の辞書型、send / reply の戻り値、
  セッション状態（複数保持・期限・破棄）
- 招待追跡の実績集計（invite_join / invite_leave /
  invite_stats）
- 話者一覧の実取得（設定時のみ）と辞書置換の高度化
  （最長一致・二重置換防止）、読み上げ上限の設定可能化
- コマンド単位のチャンネル制限と環境変数上書き、
  実行ログの自動出力（opt-in）
- 数値整形の組み込み、ブロックスコープ／再宣言
  （後方互換の範囲）
- 安全な外部コマンド連携（明示opt-in・許可リスト・
  シェル不使用・入出力上限）と、既存 SQLite / JSON /
  CSV から store へ取り込む移行支援 CLI
- サンプル `examples/phase20.saba` を追加。
  実Discord・実エンジンでの確認は未実施

## ✅ 第21段階: 実接続の堅牢化（v0.22.0）

実Discord接続（水無瀬組試作）で見つかった不具合の修正
（v0.20.1〜v0.21.0）に続く残件対応。

- 永続部品の登録漏れ（try/catch・for/while・ページ内）と
  容量分割（5行単位で複数Viewへ）、登録失敗時の起動継続
- チャンネル種別不一致の事前判定、Bot権限ゲートの
  チャンネル上書き対応
- ボタン・選択の連打に対する実行中ロック
- 画像処理のスレッド化（make/process/overlay/frame）と
  展開爆弾対策（PNG展開の打ち切り・Pillowの事前寸法検査）
- 音声まわりの競合対策（サーバー単位ロック、退出時の
  待機キュー後始末、未参加時のキュー投入拒否）
- コマンド同期失敗時の起動継続（`saba sync` は失敗を返す）
- 録音ファイル削除 `delete_recording`（recordings/ 配下のみ）
- examples 全件を最新版で check / test し、`media.saba` へ
  `delete_recording` の使い方を反映
- 実接続確認済み: 水無瀬組試作の omikuji / game / profile /
  ranking / quiz / frame 等。未確認: nightcalm試作の実接続、
  VC再生・録音の実接続、永続部品の再起動後動作

## 🚧 Unreleased（単体バイナリ・Rust DAVE／映像／メディア）

- Go／Rust単体バイナリ（コンパイラ＋実行系、全CLI）、
  Rust単体版サイドカーのDAVEコア＋音声トランスポート配線と
  通常VC映像、メディア（JPEGロスレス・精度2〜16bit、
  WebPロッシー符号化、複合絵文字）、SQLite書き込みの
  安全化（integrity_check・退避コピー・取引、Rust版Windowsの
  winsqlite3.dll、Go版macOS cgo）はUnreleasedで、
  v0.37.1には含まれず次回リリースで配布予定
- 未対応は明示エラー: Go版サイドカーのDAVE・映像、
  Python版サイドカーの映像、算術符号・階層型JPEG、
  純Go/RustのSQLiteファイル形式writer（意図的に未実装）、
  Go Live専用の画面共有ストリーム（対象外）。配布する
  Go単体バイナリはcgo無効のためSQLite書き込みも明示エラー
  （読み取り・JSON移行は可）
- 実Discord未確認: Rust版DAVE必須通話・通常VC映像・
  メディア実ファイル・Components V2送信。検証はRFCテスト
  ベクタとモックGateway/UDP/HTTP・生成ファイル確認まで
