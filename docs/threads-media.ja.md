# スレッド・添付とメディア・VCと権限

> 日本語マニュアル（正本）の一部です。入口は [README.md](../README.md)、英語版は [README.en.md](../README.en.md) を参照してください。

## スレッド・フォーラム・ステージ、イベント・監査ログ・AutoMod（第11段階）

対応範囲表の「10. スレッド・フォーラム・ステージ」
「11. スケジュールイベント・監査ログ・AutoMod」への対応です。
サンプルは `examples/threads.saba` です。
作成系は値を返す組み込み関数、変更系は操作文という
既存の慣習に合わせています。危険な操作はすべて
`permission` 宣言が必須です。

### スレッド・フォーラム

- `create_thread(channel, 名前, {message, private,
  auto_archive_minutes, slowmode, invitable, reason})` で
  スレッドを作ります。公開スレッドには
  `permission create_public_threads`、`private: true` には
  `permission create_private_threads` が必要です。
  `private` が式の場合は安全側として両方の宣言が必要です。
  `auto_archive_minutes` は 60 / 1440 / 4320 / 10080 の
  どれかです。フォーラムへは `create_forum_post` を使います。
- `create_forum_post(channel, 名前, 本文, {tags,
  auto_archive_minutes, slowmode, reason})` でフォーラム投稿を
  作ります。本文は必須で2000文字以内、`tags` はタグ名・ID・
  タグオブジェクトのリストで最大5件です。
- `create_forum_tag(channel, 名前, {emoji, moderated, reason})`
  （`permission manage_channels`）と
  `list_forum_tags(channel)`、操作文
  `edit_forum_tag tag name "相談" emoji "📌" moderated true` /
  `delete_forum_tag tag` でタグを管理します。
  フォーラム／メディアチャンネルの作成・編集では
  `default_sort_order`（`latest_activity` / `creation_date`）、
  `default_layout`（`not_set` / `list_view` / `gallery_view`）、
  `require_tag`、`default_thread_slowmode`（0〜21600秒）、
  `default_reaction_emoji` も指定できます。チャンネル種類には
  `media` もあります（実接続は discord.py 2.7 以上）。
  チャンネルの同名プロパティで現在値も読めます。
  スレッドの `applied_tags` / `tag_names`、
  チャンネルの `available_tags` も参照できます。
- `list_threads(guild)` / `list_threads(channel, 件数)`（1〜100）と
  `find_thread(guild, 名前かID)` で一覧・検索できます。
- 操作文: `join_thread` / `leave_thread`
  （`permission send_messages_in_threads`）、
  `add_thread_member` / `remove_thread_member`、
  `archive_thread` / `unarchive_thread`、
  `lock_thread` / `unlock_thread`、
  `edit_thread thread name "..." archived true locked true
  invitable true pinned true slowmode 秒数
  auto_archive_minutes 分 tags [...] reason "..."`、
  `delete_thread`、`add_thread_tags` / `remove_thread_tags` /
  `set_thread_tags`（いずれも `permission manage_threads`）。
- `crosspost message`（別名 `publish_message`、
  `permission manage_messages`）でアナウンスチャンネルの
  メッセージをフォロー先へ公開します。アナウンス以外の
  メッセージでは日本語エラーになります。

### ステージ

- `start_stage(channel, トピック, {privacy,
  send_start_notification, scheduled_event, reason})`
  （`permission manage_channels`）でステージを開始し、
  `stage_instance(channel)` で現在のステージを取得します
  （始まっていなければ `none`）。
- `edit_stage stage topic "..." privacy "guild_only"` と
  `end_stage stage` で編集・終了します。対象には
  ステージでもステージチャンネルでも書けます。
- `invite_speaker member` / `move_to_audience member`
  （`permission mute_members`）でスピーカーと聴衆を
  切り替えます。

### スケジュールイベント・監査ログ・AutoMod

- `create_scheduled_event(名前, {start_at, end_at, channel,
  location, description, entity_type, privacy, image, reason})`
  （`permission manage_events`）でイベントを作ります。
  日時はタイムゾーン付き ISO 8601
  （例: `"2027-01-01T19:00:00+09:00"`）が必須です。
  `entity_type` は `voice` / `stage_instance` / `external` で、
  省略時はチャンネルの種類から推定します。`external` には
  `location` と `end_at` が必要で、`end_at` は `start_at`
  より後でなければなりません。
- `list_scheduled_events(guild)` /
  `find_scheduled_event(guild, 名前かID)` と、操作文
  `edit_scheduled_event` / `delete_scheduled_event` /
  `start_scheduled_event` / `end_scheduled_event` /
  `cancel_scheduled_event` が使えます。カバー画像は作成時の
  `image: "assets/cover.png"`（Botフォルダ内相対パス、
  png/jpg/jpeg/gif/webp）と
  `edit_scheduled_event event image "assets/cover.png"` /
  `clear_image` で設定・解除でき、`event.cover_url` で
  読めます。`image` と `clear_image` は同時指定できません。
- `fetch_audit_logs(guild, 件数, {action, user, before, after,
  oldest_first})`（`permission view_audit_log`）で監査ログを
  取得します。件数は必須で1〜100、`action` は discord.py の
  `AuditLogAction` 名（`ban`、`channel_create` など）です。
- `create_automod_rule(名前, {trigger_type, event_type,
  keywords, regex_patterns, presets, allow_list, mention_limit,
  mention_raid_protection, actions, alert_channel,
  timeout_minutes, custom_message, enabled, exempt_roles,
  exempt_channels, reason})`（`permission manage_guild`）で
  AutoModルールを作ります。安全側の既定値として、既定では
  `enabled: false`（無効）で作成し、`edit_automod_rule rule
  enabled true` で有効化します。既定の `trigger_type` は
  `keyword`、`event_type` は `message_send`、`actions` は
  `["block_message"]` です。`keyword` / `member_profile` には
  `keywords` か `regex_patterns`、`keyword_preset` には
  `presets`、`mention_spam` には `mention_limit` が必要です。
  `send_alert_message` には `alert_channel`、`timeout` には
  `timeout_minutes` が必要です。
- `list_automod_rules(guild)`（`permission manage_guild`）が
  正規の取得方法です。`guild.automod_rules` プロパティは
  実接続ではキャッシュを持たないため空になります。
  `edit_automod_rule` / `delete_automod_rule` も使えます。
  トリガーの種類自体は変更できません。

### サーバー設定・絵文字・ステッカー・サウンドボード

- `edit_guild guild name "..." description "..."
  icon "assets/icon.png" banner "assets/banner.png"
  splash "assets/splash.png"
  discovery_splash "assets/discovery.png"
  clear_icon clear_banner clear_splash clear_discovery_splash
  system_channel_flags ["join_notifications"]
  afk_channel channel afk_timeout 秒数
  system_channel channel rules_channel channel
  public_updates_channel channel preferred_locale "ja"
  verification_level "low" default_notifications "only_mentions"
  explicit_content_filter "all_members"
  premium_progress_bar true reason "..."`
  （`permission manage_guild`）でサーバー設定を変更します。
  `icon` と `clear_icon` のように、画像と対応する
  `clear_*` は同時指定できません。
  `system_channel_flags` は抑制するシステム通知の名前
  （`join_notifications`、`premium_subscriptions`、
  `guild_reminder_notifications`、
  `join_notification_replies`、
  `role_subscription_purchase_notifications`、
  `role_subscription_purchase_notification_replies`）の
  リストです。`guild.splash_url` /
  `guild.discovery_splash_url` /
  `guild.system_channel_flags` でも読めます。
  owner譲渡、vanity URL、コミュニティ化、
  発見可能化など波及の大きい項目は意図的に露出していません。
- `create_emoji(名前, パス, {roles, reason})` /
  `list_emojis(guild)` / `find_emoji(guild, 名前かID)` /
  `edit_emoji` / `delete_emoji` で絵文字を管理します。
  名前は英数字と `_` で2〜32文字、作成には
  `permission create_expressions`、編集・削除には
  `permission manage_expressions` が必要です。
- `create_sticker(名前, パス, {description, emoji, reason})` /
  `list_stickers(guild)` / `find_sticker(guild, 名前かID)` /
  `edit_sticker` / `delete_sticker` でステッカーを管理します。
  `emoji` は必須です。
- `create_soundboard_sound(名前, パス, {volume, emoji, reason})` /
  `list_soundboard_sounds(guild)` /
  `find_soundboard_sound(guild, 名前かID)` /
  `edit_soundboard_sound` / `delete_soundboard_sound` と、
  `play_soundboard_sound channel sound`（別名
  `send_soundboard_sound`）でサウンドボードを管理・再生します。
  再生には `permission use_soundboard` と
  `permission speak` の両宣言が必要です。discord.py 2.7 で
  可能な範囲を実装しています。
- 素材ファイル（絵文字・ステッカー・サウンドボード・
  サーバーアイコン／バナー）は Botフォルダ内の相対パスだけを
  受け付けます。URL・絶対パス・`..` を含むパスは検査で
  弾きます。拡張子は絵文字が png/jpg/jpeg/gif、ステッカーが
  png/apng/gif/json、サウンドボードが mp3/ogg です。
  実接続ではサイズ上限（絵文字256KB、ステッカー・
  サウンドボード512KB）も確認します。偽Discordでは
  実ファイルを読まず、名前・拡張子などを検証して記録します。
- 新しい型 `forum_tag` / `stage_instance` /
  `soundboard_sound` と、`guild.scheduled_events` /
  `guild.soundboard_sounds` / `guild.stage_instances` /
  `guild.forums` / `guild.stage_channels` などの
  プロパティが使えます。権限名には `create_expressions`、
  `manage_expressions`、`use_external_sounds`、
  `pin_messages` なども追加しました。
- 最終段階（v0.14.0）で、カバー画像、サーバー設定の
  残り（splash / discovery_splash / system_channel_flags）、
  フォーラム細部（タグ編集・削除、並び順・レイアウト・
  タグ必須・既定スローモード・既定リアクション、
  media チャンネル）を追加しました。

## 添付・メディア、リアクション、VC・録音、権限（第12段階）

サンプルは `examples/media.saba` です。

### ファイル添付・ステッカー・動画/GIF

```saba
command card {
  description "カードを送ります"
  permission attach_files, embed_links, use_external_stickers
  guild_only
  reply {
    content "カードです"
    attach "assets/card.png"
    sticker "saba"
    video "https://example.com/movie.mp4"
    gif "https://example.com/cat.gif"
  }
}
```

- `attach` は `reply` / `send` / `followup` / `send_dm` /
  `send_webhook` の単文修飾とペイロードブロックで使えます。
  最大10件、`permission attach_files` が必要です。対象は
  Botフォルダ内の相対パス、`local_file(...)` /
  `spoiler_file(...)` の戻り値（`file` 型）、受け取った
  `attachment`、それらのリストです。URL・絶対パス・`..`・
  実行形式の拡張子は弾き、送信できる拡張子は画像・動画・
  音声・PDF・テキスト系・zip・log に限ります。1件の上限は
  25,000,000バイトです。
- `sticker` は最大3件、`permission use_external_stickers`
  が必要です。ステッカーオブジェクト、名前、ID文字列で
  指定します。単独送信は `send_sticker channel sticker`
  でもできます。Webhook とメッセージ編集ではステッカーを
  送れません。
- `video` / `gif` は合わせて最大5件、
  `permission embed_links` が必要です。URLは `https://`
  だけを受け付け、本文へ足して Discord に埋め込ませます。
  `video` は mp4 / webm / mov / m4v で終わるURL、`gif` は
  `.gif` で終わるか Tenor / GIPHY のURLに限ります。
- `pages` とメディア、`poll` とメディア、`layout` と
  `sticker` / `video` / `gif` は併用できません
  （`layout` と `attach` は併用できます）。
- `edit_message` / `update` では `attach` で添付を
  差し替え、`clear_attachments` で全部外せます。

### 添付受け取り・ダウンロード・画像生成/加工

- メッセージの添付は `message.attachments` /
  `message.attachment_count` / `first_attachment(message)`
  で読めます。オプションの `attachment` とモーダルの
  `file_upload` も同じ形です。
- `download_attachment(file, "downloads/in.png",
  {max_size, extensions, overwrite})` で Botフォルダ内へ
  保存します。既定の上限は10,000,000バイト、既定では
  上書きしません。戻り値は `file` 型です。
- `make_image("generated/card.png", {width, height, color,
  accent, text, description, spoiler, overwrite})` で
  カード風PNGを生成します。幅・高さは16〜4000、
  ピクセル上限は16,000,000です。
- `process_image(file, "generated/small.png", {width,
  height, crop_x, crop_y, crop_width, crop_height,
  grayscale, flip, rotate, overwrite, max_size})` で
  拡大縮小・切り抜き・白黒・反転・回転（0/90/180/270）が
  できます。`flip` は `"horizontal"` / `"vertical"` です。
- `overlay_image(file, "assets/frame.png",
  "generated/framed.png", {x, y, width, height, overwrite})`
  で額縁のような重ね合わせができます。
- `frame_image(file, "generated/framed.png", {style, shadow,
  title, author, width, frame_width, overwrite})` で、素材
  ファイルなしに額縁そのものを生成して付けられます。`style` は
  `gold`（金）/ `wood`（木）/ `black`（黒）/ `white`（白）/
  `silver`（銀）、`shadow` は既定で有効（壁と影付き）、
  `title` / `author` を書くと下辺のプレートへ刻みます
  （文字入れには Pillow が必要です）。
- `make_quote_image(avatar_url, "generated/quote.png",
  {text, author, username, overwrite})` で名言画像を生成します。
  左に大きなアバターを白黒化して黒へ溶かし、右の黒地に大きな
  引用文と表示名・@ユーザー名を描く 1200x675 画像です。
  アバターは Discord CDN の画像URL・添付・Botフォルダ内の
  画像を受け付けます。本文は300文字までです。実描画は
  Python版と Rust単体版で、他実行系は dry-run 記述子までです。
- `image_info(file)` は `filename` / `extension` /
  `format` / `size` / `width` / `height` / `content_type`
  のレコードを返します。
- PNGの生成・加工・合成は標準ライブラリだけで動きます。
  PNG以外は Pillow（`pip install ".[image]"`）がある
  場合だけ対応し、無い場合は日本語エラーで案内します。
  保存先は Botフォルダ内の相対パスだけ、既定では
  上書きしません。

### リアクションとカスタム絵文字

- `reaction_users(message, "👍", 100)`（別名
  `list_reaction_users`）でリアクションしたユーザーを
  最大100件まで読めます。`reaction` オブジェクトだけを
  渡す形も使えます。`permission read_message_history`
  が必要です。
- `guild_emoji("saba")` でサーバーのカスタム絵文字を
  取得し（無ければ `none`）、`emoji_mention("saba")` で
  メンション文字列を返します。見つからない `:saba:` 形式は
  日本語エラーになります。
- `add_reaction` / `remove_reaction` / `clear_reaction` /
  `remove_user_reaction` では、Unicode絵文字、`:名前:`、
  絵文字オブジェクトのどれでも指定できます。
  `clear_reaction message "👍"` はその絵文字だけ、
  `remove_user_reaction message "👍" member` はその
  ユーザーの分だけ外します。どちらも
  `permission manage_messages` が必要です。
- `reaction.emoji_id` / `emoji_name` / `animated` /
  `custom` / `me`、`message.stickers` /
  `message.sticker_count` が読めます。

### VCメンバー管理・音声受信・録音・文字起こし

```saba
bot "voicebot" {
  intents guilds, guild_voice_states
  voice_recording enabled
}

command record {
  description "録音します"
  permission connect, speak
  guild_only
  join_voice author.voice_channel listen
  start_recording consent_notice "録音を開始します" max_seconds 60 language "ja" transcribe
  stop_recording
  leave_voice
  reply ephemeral "録音が終わりました"
}

on recording_end {
  log "録音: {recording.filename}"
}

on transcription {
  log "文字起こし: {transcript.text}"
}
```

- メンバー管理は `mute_member` / `unmute_member`
  （`permission mute_members`）、`deafen_member` /
  `undeafen_member`（`permission deafen_members`）、
  `move_member member channel` / `disconnect_member member`
  （`permission move_members`）です。`reason "..."` を
  付けられます。`guild_voice_states` intent とサーバー内
  文脈が必要です。`member.voice_mute` /
  `member.voice_deaf` が読めます。
- 音声受信・録音は既定で無効です。bot宣言で
  `voice_recording enabled` と明示し（
  `guild_voice_states` intent 必須）、
  `join_voice ... listen` で参加した場合だけ音声を
  受け取ります。通常の `join_voice` は従来どおり
  `self_deaf` です。
- `start_recording` には `consent_notice "告知文"`
  （1〜500文字）が必須で、告知を送ってから録音を
  始めます。`notice_channel channel` で告知先を
  指定でき、省略時は実行チャンネルへ送ります。
  `max_seconds` は1〜600（既定60）で、到達すると
  自動で止まります。`language "ja"`、`transcribe`、
  `keep_recording` を付けられます。`stop_recording`
  にも `transcribe` / `keep_recording` を付けられます。
- 録音ファイルは Botフォルダの `recordings/` へ置き、
  `keep_recording` が無い場合は文字起こし後（または
  停止後）に削除します。`recording.path` / `filename` /
  `size` / `duration_seconds` / `channel` / `guild` /
  `member_count` / `transcribed` / `deleted` が読めます。
- `on recording_end`（`recording` / `channel` / `guild` /
  `voice`）と `on transcription`（`transcript` /
  `member` / `channel` / `guild` / `voice`）が使えます。
  `voice.recording` / `voice.transcribing` /
  `voice.listening` も読めます。
- 文字起こしは読み上げ連携と対になる環境変数で
  差し替えます。環境変数を設定した場合だけエンジンへ
  つなぐ明示opt-inで、設定値は表示しません。
  - `SABA_STT_URL`: Whisper互換HTTPエンジン
    （例: `http://127.0.0.1:9000`）。既定はOpenAI互換の
    `/v1/audio/transcriptions` へ multipart で送ります。
  - `SABA_STT_FORMAT`: `openai`（既定）か `whisper`。
    `whisper` は whisper.cpp サーバーの `/inference` へ
    送ります。URL自体がどちらの末尾でも自動判定します。
  - `SABA_STT_MODEL`: モデル名（既定 `whisper-1`、
    OpenAI互換のみ）。`SABA_STT_API_KEY`: 認証が要る
    エンジン向けの Bearer キー（表示しません）。
    `SABA_STT_TIMEOUT`: 秒数（既定120、1〜600）。
  - `SABA_STT_COMMAND`: 外部コマンド。`{input}` が必須で
    `{language}` も置換します。シェルは使わず、標準出力の
    文章を受け取ります。URLと両方設定時はコマンド優先です。
  - 未設定の場合は日本語エラーで案内し、どこへも送りません。
  - リダイレクトは追わず、URLへの認証情報埋め込みと
    クラウドメタデータ・リンクローカル宛先は拒否します。
    音声は25,000,000バイトまで、応答にも上限があります。
    エンジンがエラーを返した場合は status だけを案内し、
    応答本文やキーは出しません。
- `transcribe_file("recordings/voice.wav", {language:
  "ja", prompt: "会議の録音です"})` で音声ファイル
  （mp3 / wav / ogg / opus / m4a / flac / webm）を
  文字起こしできます。`prompt` は任意で、固有名詞などの
  ヒントを渡せます。戻り値は `transcript` 型で `text` /
  `language` / `duration_seconds` が読めます
  （エンジンが返した言語・秒数を反映します）。
- 実接続の音声受信は、discord.py 本体に受信 sink が
  無いため、任意依存 `pip install ".[voice-recv]"`
  （discord-ext-voice-recv）が入っている場合に
  `join_voice ... listen` で受信対応クライアントへ接続し、
  `start_recording` / `stop_recording` で録音できます。
  入っていない場合は参加前に日本語エラーで案内します。
  DAVEで暗号化された受信音声は、discord.py のDAVE
  セッションで話者ごとに復号してから処理します。
  構文・告知・イベントの流れは偽Discord
  （`saba test` / dry-run）で検証できます。
  URL再生と Go Live専用の画面共有ストリームは
  対象外のままです（通常VC映像は `start_video` で対応）。

### チャンネル権限上書きと権限チェック

- `edit_channel_overwrite channel role allow send_messages
  deny attach_files neutral embed_links reason "..."` で
  既存の上書きを部分編集できます。`neutral` は継承へ
  戻す指定です。`allow` / `deny` / `neutral` のどれかが
  必要で、同じ権限の重複指定は検査で弾きます。
  `permission manage_roles` が必要です。対象はロール・
  メンバー・mentionable です。
- `sync_channel_permissions channel` でカテゴリの
  権限へ同期します。`lock_channel channel` は
  `@everyone` の送信（ボイス系では接続）を拒否し、
  `unlock_channel channel` は許可ではなく中立へ戻します。
- `list_channel_overwrites(channel)` と
  `channel_overwrite(channel, role)` で上書きを読めます。
  各要素は `target_id` / `target_type` / `target_name` /
  `allow` / `deny` のレコードです。`channel.overwrites`
  でも読めます。
- 権限チェックは次の組み込みとメソッドが使えます。
  `administrator` は全権限を含むものとして扱い、
  チャンネルを指定すると上書きを反映します。
  - `has_permission(member, "manage_messages")` /
    `has_permission(member, "send_messages", channel)`
  - `has_any_permission(member, ["manage_messages",
    "administrator"])`
  - `has_all_permissions(member, ["send_messages",
    "attach_files"])`
  - `member_permissions(member)` /
    `member_permissions(member, channel)` /
    `bot_permissions()` / `bot_permissions(channel)`
  - `has_role(member, role)` / `has_role(member, "運営")` /
    `has_any_role(member, ["運営", "モデレーター"])` /
    `has_all_roles(member, [...])`
  - `is_owner(member)` / `is_administrator(member)`
  - メソッド形式: `member.has_role(...)` /
    `member.has_any_role(...)` / `member.has_all_roles(...)` /
    `member.has_permission(...)` /
    `member.has_any_permission(...)` /
    `member.has_all_permissions(...)` /
    `member.permissions()` / `member.permissions(channel)` /
    `role.has_permission(...)` /
    `channel.permissions_for(member)`
  - `member.permissions` プロパティでも権限名リストが
    読めます。知らない権限名は検査・実行の両方で
    日本語エラーになります。
