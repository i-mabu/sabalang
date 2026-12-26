# 📌 サンプル索引

[English](README.en.md) | [日本語](README.md)

用途からサンプルを探すための索引です。各ファイルはそのまま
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

1. `ping.saba` でコマンドと返信の形をつかむ
2. `greeting.saba` でメッセージイベントと特権intentを知る
3. `panel.saba` でボタン・選択メニュー・モーダルを知る
4. `points.saba` で保存と定時実行を知る
5. 使いたい機能に合わせて、残りのサンプルから選ぶ

## 用途別

| 順番 | ファイル | 難易度 | 用途・主な機能 | 必要なintent | 主な権限 |
|---:|---|---|---|---|---|
| 1 | `ping.saba` | 入門 | 最初のBot。ping / echo、bot.ping・bot.uptime | `guilds` | View Channel、Send Messages |
| 2 | `greeting.saba` | 入門 | メッセージへの挨拶応答 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 3 | `panel.saba` | 基本 | ボタン・選択メニュー・モーダルなどの画面部品 | `guilds` | View Channel、Send Messages |
| 4 | `points.saba` | 基本 | storeへの保存と定時実行 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 5 | `commands.saba` | 基本 | サブコマンド、コンテキストメニュー、オートコンプリート、クールダウン、プレフィックスコマンド | `guilds`、`guild_messages`、`direct_messages`、`message_content`（特権） | Manage Guild（対象コマンドのみ） |
| 6 | `command-options.saba` | 基本 | 予約語の名前、オプション順序、integer / text_channel 型 | `guilds` | View Channel、Send Messages |
| 7 | `messages.saba` | 基本 | メッセージ・Embed・Components V2・モーダル・投票 | `guilds`、`guild_messages`、`message_content`（特権） | Send Messages、Embed Links |
| 8 | `games.saba` | 基本 | 乱数・リスト・関数・集計・履歴 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 9 | `shared-points.saba` | 応用 | 共有storeによるBot間DB共有 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |
| 10 | `settings.saba` | 応用 | Bot権限だけの宣言、環境変数の読み取り、Botオーナー確認 | `guilds`、`guild_members`（特権） | Manage Roles（対象操作のみ） |
| 11 | `moderation.saba` | 応用 | サーバー管理（メンバー・ロール・チャンネル操作） | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_reactions`、`guild_voice_states` | Manage Roles、Manage Messages、Moderate Members、Kick Members、Ban Members |
| 12 | `community.saba` | 応用 | イベント・メンバー・ロール・チャンネル・招待・Webhook | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_invites`、`guild_emojis_and_stickers`、`guild_presences`（特権）、`guild_typing`、`guild_webhooks`、`guild_scheduled_events`、`auto_moderation_configuration`、`auto_moderation_execution`、`guild_moderation` | Manage Nicknames、Manage Roles、Manage Channels、Create Instant Invite、Manage Webhooks |
| 13 | `threads.saba` | 応用 | スレッド・フォーラム・ステージ・スケジュールイベント・AutoMod | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_scheduled_events`、`auto_moderation_configuration`、`auto_moderation_execution`、`guild_moderation`、`guild_emojis_and_stickers` | Create Public Threads、Send Messages in Threads、Manage Threads、Manage Channels、Manage Events、Manage Guild |
| 14 | `media.saba` | 応用 | 添付・画像・リアクション・録音・権限上書き | `guilds`、`guild_members`（特権）、`guild_messages`、`message_content`（特権）、`guild_reactions`、`guild_emojis_and_stickers`、`guild_voice_states` | Attach Files、Embed Links、Create Expressions、Use External Stickers |
| 15 | `voice.saba` | 応用 | ボイス参加・再生・読み上げ | `guilds`、`guild_messages`、`message_content`（特権）、`guild_voice_states` | Connect、Speak |
| 16 | `operations.saba` | 発展 | 保存・定時実行、運用・エラー処理、言語機能（分割ファイル `parts/operations_extra.saba` を import） | `guilds` | View Channel、Send Messages。外部HTTPは許可ホスト明示制 |
| 17 | `guild-access.saba` | 発展 | 許可サーバー管理（退出・共有履歴・環境変数上書き） | `guilds` | View Channel、Send Messages。退出は `guild_leave enabled` の明示opt-in |
| 18 | `local-ai.saba` | 発展 | 同一マシンのAI・文字起こし連携 | `guilds`、`guild_voice_states` | Connect。ローカルHTTPは許可先明示制 |
| 19 | `phase20.saba` | 発展 | storeの辞書型、セッション状態、招待追跡、数値整形など | `guilds`、`guild_messages`、`message_content`（特権）、`guild_members`（特権） | Manage Guild（対象操作のみ） |
| 20 | `ir-bot.saba` | 発展 | 中間表現（IR）対応。store・schedule・modal・command_group・context_menu・prefix_command・reminder・history・Embed／ボタンを各言語実行系で共有 | `guilds`、`guild_messages`、`message_content`（特権） | View Channel、Send Messages |

## 参考にした考え方

- 関数ごとの案内を持つ Bot Designer for Discord
  （https://wiki.botdesignerdiscord.com/guides/ifStatements.html）と、
  関数一覧を持つ aoi.js
  （https://aoi.js.org/guides/client/commands/）の
  「探しやすさ」を参考にしています。文章・コードは転載して
  いません。
