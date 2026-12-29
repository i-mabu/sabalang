# 📌 サンプル索引

[English](README.en.md) | [日本語](README.md)

用途からサンプルを探すための索引です（全25件）。各ファイルはそのまま
`saba check` と `saba test` で確認できます。期待値ファイル
（`<名前>.test.json`）があるものは `saba test examples` で
期待文字列も確認されます。

## 確認のしかた

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba test examples
```

## 読み方

- 難易度は「入門」「基本」「応用」「発展」の4段階
- 「必要なintent」は実接続時にコードで宣言するもの。特権intentは
  開発者ポータル側の有効化も必要
- 「主な権限」は実接続で必要になる代表例。正確な不足は
  `saba check` と `saba doctor` の案内で確認する
- トークンは、検査・dry-run・テストでは全サンプル不要。
  実接続では全サンプルで環境変数 `DISCORD_TOKEN` が必要
- 権限は必要なものだけを付け、「Administrator」で済ませない

## 読む順番

まずはこの順番で読み、そのあとは目的別コースへ進んでください。

1. `ping.saba` でコマンドと返信の形をつかむ
2. `greeting.saba` でメッセージイベントと特権intentを知る
3. `welcome.saba` で参加イベントと案内カードを知る
4. `panel.saba` でボタン・選択メニュー・モーダルを知る
5. `points.saba` で保存と定時実行を知る
6. 作りたいものに合わせて、下の目的別コースから選ぶ

## 目的別コース

作りたいものから選んで、各コースの順番どおりに読んでください。
コース同士は重なってよく、気になるものだけ読んでも構いません。

### まず動かす

最初のBotを動かして、コマンドとイベントの形をつかむコースです。

1. `ping.saba`（コマンドと返信）
2. `greeting.saba`（メッセージイベントと特権intent）
3. `command-options.saba`（オプションの型と順序）
4. `welcome.saba`（参加イベントと案内カード）
5. `panel.saba`（ボタン・選択メニュー・モーダル）

### コミュニティ運営

参加者への案内、投票、管理まわりをそろえるコースです。

1. `welcome.saba`（ようこそカードと使い方の案内）
2. `poll.saba`（投票の開始・締め切り・票数確認）
3. `games.saba`（乱数・リスト・集計）
4. `moderation.saba`（メンバー・ロール・チャンネル操作）
5. `community.saba`（イベント・招待・Webhook）
6. `threads.saba`（スレッド・フォーラム・AutoMod）
7. `voice.saba`（ボイス参加・再生・読み上げ）

### 保存と定時実行

データを残すことと、決まった時刻に動かすことを学ぶコースです。

1. `points.saba`（storeへの保存と定時実行）
2. `reminder.saba`（◯分後のリマインダーと毎朝のお知らせ）
3. `shared-points.saba`（共有storeによるBot間DB共有）
4. `phase20.saba`（storeの辞書型とセッション状態）
5. `operations.saba`（保存・定時実行と運用まわり）

### 画面部品

ボタンやEmbedなど、見た目のある返信をそろえるコースです。

1. `panel.saba`（ボタン・選択メニュー・モーダル）
2. `messages.saba`（Embed・Components V2・投票）
3. `commands.saba`（サブコマンドとオートコンプリート）
4. `media.saba`（添付・画像・リアクション）

### 運用と安全

失敗したときの案内と、権限・許可範囲の守り方を学ぶコースです。

1. `error-handling.saba`（入力検証・try / catch・権限不足の案内）
2. `settings.saba`（Bot権限だけの宣言と環境変数）
3. `guild-access.saba`（許可サーバー管理）
4. `operations.saba`（運用・エラー処理と外部HTTPの許可制）
5. `local-ai.saba`（同一マシンのAI連携と許可先明示制）
6. `ir-bot.saba`（中間表現で各言語実行系と共有する形）

## 用途別

| 順番 | ファイル | 難易度 | 用途・主な機能 | 必要なintent | 主な権限 |
|---:|---|---|---|---|---|
| 1 | `ping.saba` | 入門 | 最初のBot。ping / echo、bot.ping・bot.uptime | `guilds` | View Channel、Send Messages |
| 2 | `greeting.saba` | 入門 | メッセージへの挨拶応答 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 3 | `welcome.saba` | 基本 | ようこそカード（参加イベント・Embed）と使い方の案内、送った回数の保存 | `guilds`、`guild_members`（特権） | View Channel、Send Messages、Embed Links |
| 4 | `panel.saba` | 基本 | ボタン・選択メニュー・モーダルなどの画面部品 | `guilds` | View Channel、Send Messages |
| 5 | `points.saba` | 基本 | storeへの保存と定時実行 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 6 | `reminder.saba` | 基本 | リマインダー（◯分後に知らせる）と毎朝の定時お知らせ | `guilds` | View Channel、Send Messages |
| 7 | `poll.saba` | 基本 | 投票の開始・締め切り・票数確認（Discord標準の投票） | `guilds` | Send Polls（投票）、Manage Messages・Read Message History（締め切り） |
| 8 | `error-handling.saba` | 基本 | エラー処理（入力検証・try / catch）と権限不足の案内 | `guilds` | Manage Messages（お知らせ投稿のみ） |
| 9 | `commands.saba` | 基本 | サブコマンド、コンテキストメニュー、オートコンプリート、クールダウン、プレフィックスコマンド | `guilds`、`guild_messages`、`direct_messages`、`message_content`（特権） | Manage Guild（対象コマンドのみ） |
| 10 | `command-options.saba` | 基本 | 予約語の名前、オプション順序、integer / text_channel 型 | `guilds` | View Channel、Send Messages |
| 11 | `messages.saba` | 基本 | メッセージ・Embed・Components V2・モーダル・投票 | `guilds`、`guild_messages`、`message_content`（特権） | Send Messages、Embed Links |
| 12 | `games.saba` | 基本 | 乱数・リスト・関数・集計・履歴 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 13 | `shared-points.saba` | 応用 | 共有storeによるBot間DB共有 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 14 | `settings.saba` | 応用 | Bot権限だけの宣言、環境変数の読み取り、Botオーナー確認 | `guilds`、`guild_members`（特権） | Manage Roles（対象操作のみ） |
| 15 | `moderation.saba` | 応用 | サーバー管理（メンバー・ロール・チャンネル操作） | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_reactions`、`guild_voice_states` | Manage Roles、Manage Messages、Moderate Members、Kick Members、Ban Members |
| 16 | `community.saba` | 応用 | イベント・メンバー・ロール・チャンネル・招待・Webhook | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_invites`、`guild_emojis_and_stickers`、`guild_presences`（特権）、`guild_typing`、`guild_webhooks`、`guild_scheduled_events`、`auto_moderation_configuration`、`auto_moderation_execution`、`guild_moderation` | Manage Nicknames、Manage Roles、Manage Channels、Create Instant Invite、Manage Webhooks |
| 17 | `threads.saba` | 応用 | スレッド・フォーラム・ステージ・スケジュールイベント・AutoMod | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_scheduled_events`、`auto_moderation_configuration`、`auto_moderation_execution`、`guild_moderation`、`guild_emojis_and_stickers` | Create Public Threads、Send Messages in Threads、Manage Threads、Manage Channels、Manage Events、Manage Guild |
| 18 | `media.saba` | 応用 | 添付・画像・リアクション・録音・権限上書き | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_reactions`、`guild_emojis_and_stickers`、`guild_voice_states` | Attach Files、Embed Links、Create Expressions、Use External Stickers |
| 19 | `voice.saba` | 応用 | ボイス参加・再生・読み上げ | `guilds`、`guild_messages`、`message_content`（特権）、`guild_voice_states` | Connect、Speak |
| 20 | `operations.saba` | 発展 | 保存・定時実行、運用・エラー処理、言語機能（分割ファイル `parts/operations_extra.saba` を import） | `guilds` | View Channel、Send Messages。外部HTTPは許可ホスト明示制 |
| 21 | `guild-access.saba` | 発展 | 許可サーバー管理（退出・共有履歴・環境変数上書き） | `guilds` | View Channel、Send Messages。退出は `guild_leave enabled` の明示opt-in |
| 22 | `local-ai.saba` | 発展 | 同一マシンのAI・文字起こし連携 | `guilds`、`guild_voice_states` | Connect。ローカルHTTPは許可先明示制 |
| 23 | `phase20.saba` | 発展 | storeの辞書型、セッション状態、招待追跡、数値整形など | `guilds`、`guild_messages`、`message_content`（特権）、`guild_members`（特権） | Manage Guild（対象操作のみ） |
| 24 | `ir-bot.saba` | 発展 | 中間表現（IR）対応。store・schedule・modal・command_group・context_menu・prefix_command・reminder・history・Embed／ボタンを各言語実行系で共有 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 25 | `ir-v5-bot.saba` | 発展 | IR v5ホスト境界。env・http・leave_guild・操作文・session・添付・send戻り値を各言語実行系で共有 | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_invites` | View Channel、Send Messages、Attach Files |

## 参考にした考え方

- 関数ごとの案内を持つ Bot Designer for Discord
  （https://wiki.botdesignerdiscord.com/guides/ifStatements.html）と、
  関数一覧を持つ aoi.js
  （https://aoi.js.org/guides/client/commands/）の
  「探しやすさ」を参考にしています。文章・コードは転載して
  いません。
