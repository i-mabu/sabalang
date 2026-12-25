# 📌 サンプル索引

用途からサンプルを探すための索引です。各ファイルはそのまま
`saba check` と `saba test` で確認できます（Discordへの接続は
不要です）。期待値ファイル（`<名前>.test.json`）があるものは
`saba test examples` で期待文字列も確認されます。

## 確認のしかた

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba test examples
```

## 用途別

| ファイル | 用途・主な機能 |
|---|---|
| `ping.saba` | 最初のBot。ping / echo、bot.ping・bot.uptime |
| `greeting.saba` | メッセージへの挨拶応答 |
| `panel.saba` | ボタン・選択メニュー・モーダルなどの画面部品 |
| `commands.saba` | サブコマンド、コンテキストメニュー、オートコンプリート、クールダウン、プレフィックスコマンド |
| `command-options.saba` | 予約語の名前、オプション順序、integer / text_channel 型 |
| `messages.saba` | メッセージ・Embed・Components V2・モーダル・投票 |
| `moderation.saba` | サーバー管理（メンバー・ロール・チャンネル操作） |
| `community.saba` | イベント・メンバー・ロール・チャンネル・招待・Webhook |
| `threads.saba` | スレッド・フォーラム・ステージ・スケジュールイベント・AutoMod |
| `media.saba` | 添付・画像・リアクション・録音・権限上書き |
| `voice.saba` | ボイス参加・再生・読み上げ |
| `points.saba` | storeへの保存と定時実行 |
| `games.saba` | 乱数・リスト・関数・集計・履歴 |
| `operations.saba` | 保存・定時実行、運用・エラー処理、言語機能（分割ファイル `parts/operations_extra.saba` を import） |
| `settings.saba` | Bot権限だけの宣言、環境変数の読み取り、Botオーナー確認 |
| `shared-points.saba` | 共有storeによるBot間DB共有 |
| `guild-access.saba` | 許可サーバー管理（退出・共有履歴・環境変数上書き） |
| `local-ai.saba` | 同一マシンのAI・文字起こし連携 |
| `phase20.saba` | storeの辞書型、セッション状態、招待追跡、数値整形など |
| `ir-bot.saba` | 中間表現（IR）対応。store・schedule・modal・command_groupをPython／Node.js／Go実行系で共有 |

## 参考にした考え方

- 関数ごとの案内を持つ Bot Designer for Discord
  （https://wiki.botdesignerdiscord.com/guides/ifStatements.html）と、
  関数一覧を持つ aoi.js
  （https://aoi.js.org/guides/client/commands/）の
  「探しやすさ」を参考にしています。文章・コードは転載して
  いません。
