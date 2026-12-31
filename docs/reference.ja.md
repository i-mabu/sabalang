# 安全側の既定値・CLI・IRと実行系

> 日本語マニュアル（正本）の一部です。入口は [README.md](../README.md)、英語版は [README.en.md](../README.en.md) を参照してください。

## 安全側の既定値

- トークンは環境変数 `DISCORD_TOKEN` のみ。値は表示しません。
- Bot自身のメッセージは `on message` で処理しません。
- `@everyone`、`@here`、ロールメンションは、送信時に
  ゼロ幅スペースを入れて無効化します。実接続でも既定は
  メンション無効で、`allow_mention` / `allow_mentions` を
  書いた送信だけ、指定した対象・種別に限って許可します。
- 一括削除は上限必須（1〜100、走査件数の上限でもある）で、
  ピン留めは残します。履歴取得には
  `read_message_history`、投票には `send_polls` の
  権限宣言が必要です。
- モーダルのファイルアップロードは件数・サイズ・拡張子で
  絞れます。保存は `download_attachment` で明示します。
- `message.content` は `message_content` intent の明示が必要です。
- トークンらしき文字列は検査時に警告します。
- `owner_only` の部品は実行した人だけが操作でき、一時部品には
  期限があります。期限切れはエラーではなく案内表示になります。
- 危険な操作は権限宣言が必須です。`permission` は実行者と
  Bot双方、`bot_permission` はBot側だけの権限を確認します。
  権限不足は日本語の案内・エラーを返します。
- 環境変数は `env allow` に明示した非秘密の設定だけ読めます。
  トークン・鍵・接続文字列らしい名前は許可しても読めず、
  dry-run / テストは実環境を読みません。Botオーナーは
  未設定・形式不正なら誰も該当しません（安全側）。
- store の保存先ファイルは、可能な範囲で所有者だけが
  読める権限にします。dry-run は既定でファイルへ書きません。
- 定時実行は最短1分間隔で、止まっていた間の取りこぼしは
  再実行しません。
- エラーは行番号付き日本語で表示します。
- エラー通知はメンション無効で、同じ通知は60秒に1回までです。
- 音声は既定で `self_deaf` で参加し、再生はBotフォルダ内の
  音声ファイルだけです。URL再生はできません。音声受信・
  録音は `voice_recording enabled` の明示opt-inと
  `join_voice ... listen`、`consent_notice` の告知が
  そろった場合だけ有効で、録音ファイルは既定で削除します。
- 読み上げエンジンの設定値は表示せず、外部コマンドは
  シェルを使わずに実行します。
- `saba new` はトークンを生成せず、`.env` を `.gitignore` へ入れます。
- 添付ファイルは Botフォルダ内の相対パスだけを扱い、
  URL・絶対パス・`..`・実行形式の拡張子を弾きます。
  送信は拡張子を限定し1件25,000,000バイトまで、
  ダウンロードは既定10,000,000バイトまでで、既定では
  上書きしません。受け取ったファイルを実行することは
  ありません。
- `permission` 宣言のあるコマンドは、サーバー外では実行できません。
  クールダウンは権限・文脈の確認を通った実行だけを数えます。
- メンバー検索・一覧は件数必須で上限があり、特権intent
  `guild_members` が必要です。プレゼンス参照には特権intent
  `guild_presences` が必要です。
- ロールや権限上書きで `administrator` を与えるには
  `permission administrator` の宣言も必要です。
- 招待リンクの既定の有効期限は1日です。WebhookのURLと
  トークンは表示・記録しません。
- `on disconnect` の中では送信できません。
- AutoModルールは既定で無効（`enabled: false`）で作成し、
  明示的に有効化するまで働きません。
- 監査ログ取得は件数必須で上限100件です。
- 絵文字・ステッカー・サウンドボード・サーバー画像の素材は
  Botフォルダ内の相対パスだけで、URL・絶対パス・`..` は
  受け付けません。実接続ではサイズ上限も確認します。
- 動画・GIFの埋め込みURLは `https://` だけを受け付け、
  拡張子（または Tenor / GIPHY）で絞ります。
- 文字起こしエンジンの設定値は表示せず、外部コマンドは
  シェルを使わずに実行します。
- サーバー設定では owner譲渡・vanity URL・コミュニティ化・
  発見可能化など波及の大きい項目を露出していません。
- リマインダーは永続化し、実行済みを先に確定させて
  二重実行を防ぎます。件数・遅延・引数サイズに上限があります。
- 外部HTTPは許可ホスト明示・HTTPS既定・SSRF検査・
  タイムアウト・応答サイズ上限が必須で、認証情報は
  環境変数経由だけです。リダイレクトは既定で追いません。
  localhost宛ては `allow_local` のホスト:ポート完全一致
  opt-in の場合だけで、LAN・メタデータ宛先は開きません。
- 文字起こしは `SABA_STT_URL` / `SABA_STT_COMMAND` の
  明示設定時だけエンジンへつなぎ、リダイレクトを追わず、
  メタデータ宛先を拒否します。APIキーは表示しません。
- `import` は入口配下の `.saba` だけを読み、ホットリロードは
  検査を通った版だけを採用します。
- ログはトークンらしき値を伏せます。`while` は10,000回までです。
- Bot自身のギルド退出は既定で無効です。`guild_leave enabled`
  の明示opt-inと、対象・理由を書いた `leave_guild` 明示文が
  そろった場合だけ、いま処理しているサーバーから退出でき、
  退出でそのハンドラは終わります。
- 共有履歴は `history shared` と書いた履歴だけが共有storeへ
  入り、`limit` の食い違いと共有先未指定は起動時に弾きます。
- 環境変数の上書きは `env override` と明示した非秘密の設定
  だけに限ります。初期値は削除印・空文字列への差し替えで
  無効化でき、値は記録・表示されません。`owner_env` は
  上書きできません。

## CLI

```bash
saba --version
saba --help
saba check bot.saba
saba run --dry-run bot.saba
saba run --dry-run bot.saba --message "おはよう"
saba run --dry-run bot.saba --command echo --option text=hello
saba run --dry-run examples/panel.saba --command panel --button yes
saba run --dry-run examples/panel.saba --command panel --select fruit=apple
saba run --dry-run examples/panel.saba --command panel --modal feedback --field message=よい
saba run --dry-run examples/moderation.saba --event member_join
saba run --dry-run examples/moderation.saba --event reaction_add --emoji 📌
saba run --dry-run examples/community.saba --event presence_update
saba run --dry-run examples/community.saba --command webhook_demo
saba run --dry-run examples/threads.saba --command thread_demo
saba run --dry-run examples/media.saba --command media_card
saba test examples/media.saba
saba test examples/threads.saba
saba run --dry-run examples/settings.saba --command settings
saba run --dry-run examples/local-ai.saba --command ai --option text=こんにちは
saba run --dry-run examples/guild-access.saba --command allowed
saba run --dry-run examples/moderation.saba --command timeout --option member=bad --option minutes=10
saba run --dry-run examples/points.saba --message "おはよう" --command points --schedule morning
saba run --dry-run examples/points.saba --store /tmp/points.db --command points
saba run bot.saba
saba run --store /var/lib/sabalang/bot.db bot.saba
saba run --shared-store /var/lib/sabalang/shared.db bot.saba
saba new mybot --template points
saba test .
saba doctor bot.saba
saba reference reply
saba format bot.saba --check
saba lsp
```

名前を調べたいときは `saba reference` で、宣言・文・組み込み・
イベント・intent・オプション型・権限・予約語・CLIを検索できます。
引数なしでは分類の一覧が出ます。`saba format` は意味を変えない
範囲でインデント・行末空白・空行・末尾改行を整え、`--check` は
整形が必要な場合に終了コード1で知らせ、`--write` は書き戻します。
`saba lsp` はエディタ向け言語サーバー（stdio）です。

## エディタ支援（VS Code）

VS Code拡張を [sabalang/vscode-sabalang](https://github.com/sabalang/vscode-sabalang) に
用意しています。シンタックスハイライト、スニペット、補完、ホバー、
診断、フォーマッタ、ドキュメントシンボルが使えます。補完・診断・
整形は本体の言語サーバー（`saba lsp`）を使い、Discordへは
接続せず、トークンなどの秘密値は読みも表示もしません。

現時点ではマーケットプレイスへ公開していないため、拡張リポジトリから
VSIXを作って導入します。先にSabaLang本体を導入し、
`saba --version` が実行できる状態にしてください。

```bash
git clone https://github.com/sabalang/vscode-sabalang.git
cd vscode-sabalang && python3 scripts/package_vscode.py
code --install-extension dist/sabalang-vscode-0.3.0.vsix
```

## プレイグラウンド（ブラウザ）

公式サイトに、インストール前に基本形を試せるプレイグラウンドを
用意しています（https://sabalang.vercel.app/playground ）。
短いサンプル（ping・greeting・points）を書き換えて、簡易検査と
dry-run相当をブラウザ内だけで実行できます。Discordへは接続せず、
入力したコードは外部へ送信しません。トークンなどの秘密値は読みも
表示もせず、トークンらしき文字列があると実行を止めます。
対応範囲外の構文は「プレイグラウンド未対応。本体では `saba check`
で確認」と表示し、検査できたことにはしません。全体の確認は
導入後に `saba check` と `saba run --dry-run` で行ってください。

## 中間表現（IR）と各言語の実行系

`saba compile` で `.saba` を中間表現（IR版5、JSON）へ
コンパイルし、Python・Node.js・TypeScript・Go・C#・Java・
Rustの各実行系が同じIRを読みます。全言語でdry-runと
実Discord接続に対応し、store・schedule・modal・
command_group（サブコマンド）・context_menu・prefix_command・
reminder・history、Embed／ボタン／選択メニュー／投票／
ページ送りpayload、edit_message・typing、添字代入、
純粋な文字列・数値・レコード・リスト・日時組み込みまで
対応しています。対応範囲と安全機構は[IR.md](../IR.md)を
参照してください。数値の表記は全実行系で正準表記
（JavaScriptの `String(number)` /
`JSON.stringify(number)` と同じ形）にそろえます。整数値は
小数点を付けず（`1.0` は `1`）、`-0` は `0`、指数表記は
絶対値が `1e21` 以上か `1e-6` 未満のときだけ使います
（例: `1e+21`、`1.5e-7`。`0.00001` は固定表記）。
対象は `to_text`、dry-runアクションのJSON（辞書のキー順も
含む）、store・履歴・セッション・reminderの保存値、HTTPの
`json` 本文と数値のヘッダー・クエリ値、Discordへのpayload、
音声サイドカーHTTP、LSP、JSONログで、Python・Node.js・
TypeScript・Go・C#・Java・Rustの全実行系に適用します。
Sabaの数値は全実行系でIEEE 754倍精度です。
`9007199254740991`（`2^53 - 1`）を超える整数は、実行値に
なるときに最も近い倍精度へ丸めます（例:
`9007199254740993` は `9007199254740992`）。DiscordのID等の
大きな整数は文字列で持ってください。IRファイル自体は
従来表記（`1.0` は `1.0` のまま）を保ち、生成IRの
バイト一致を壊しません。import-store／migrate-storeは
ファイル移行の間だけ保存済み整数の表記を保ちます（Sabaの
数値として読むと上記のとおり丸めます）。LSPのリクエストIDも
正確な値を保ちます。

```bash
saba compile examples/ir-bot.saba --out ir-bot.ir.json
node runtimes/node/saba-vm.mjs ir-bot.ir.json --dry-run
go run runtimes/go/main.go ir-bot.ir.json --dry-run
```

## 主要言語への再コンパイル

`saba recompile` で、`.saba` から主要言語のプロジェクトを
生成できます。対象は Python・Node.js・TypeScript・Go・C#・
Java・Rust です。生成物の入口ソースには、元の `.saba` の
宣言（コマンド・ハンドラ・store 等）の見出しと、コンパイル
した中間表現（IR）が埋め込まれ、実行系（ランタイム）が
同梱されます。意味論と安全機構（トークンは環境変数だけ、
メンション既定無効、命令数上限10000、任意コード実行・
無制限ファイル／ネットワーク／プロセス起動の禁止）は
生成物でも維持されます。

```bash
saba recompile bot.saba --to go --out mybot-go
cd mybot-go
go run . --dry-run
DISCORD_TOKEN=<トークン> go run .
```

変換できない構文（添付ファイル、Components V2レイアウト、
モデレーション・スレッド・ボイス等のDiscord操作文など
IR未対応の範囲）は、原因と次の手順を含む日本語エラーで
止まります。黙って落とすことはありません。その範囲は
Python版ではそのまま実行できます。生成物の実行手順は
生成先の `README.md` にも書かれます。

## テスト用API（偽Discord環境）

実Discordへ接続せず、イベントを流して返信を検証できます。

```python
from sabalang import FakeDiscord

fake = FakeDiscord.from_file("examples/greeting.saba")
result = fake.dispatch_message("おはよう")
assert result.replies
result = fake.run_command("hello")
assert result.replies
```

`dispatch_ready()`、`dispatch_message(...)`、`run_command(...)` に加え、
部品操作の `dispatch_button(ID)`、`dispatch_select(ID, 値)`、
`submit_modal(ID, {フィールド名: 値})`、`advance_time(秒数)`
（期限切れ確認用）が使えます。
第3段階では `dispatch_member_join(...)`、`dispatch_member_leave(...)`、
`dispatch_message_edit(...)`、`dispatch_reaction_add(...)`、
`dispatch_voice_state(...)`、`dispatch_channel_create(...)`、
`dispatch_role_create(...)`、`dispatch_guild_join(...)` なども使えます。
管理操作は偽オブジェクトの状態（`member.kicked`、`member.roles`、
`channel.name` など）へ反映され、`fake.bot_permissions` で
Botの権限不足も再現できます。
第4段階では、store は既定でメモリ内に保存されます。
`FakeDiscord.from_file(path, store_path="...")` で SQLite への
永続化も再現でき、`fake.close()` で閉じます。
共有storeも既定はメモリ内で、同じ
`shared_store=MemoryStore()` か同じ `shared_store_path="..."` を
複数の `FakeDiscord` へ渡すとBot間連携を再現できます
（注入した共有側は `fake.close()` で閉じません）。
音声は `fake.voice_status(guild)` で状態を確認でき、
`fake.finish_playback(guild)` で再生終了を再現できます。
乱数は `FakeDiscord.from_file(path, seed=42)` のように種を指定すると
結果を再現できます。履歴の追加は結果の `history_appends` でも確認できます。
コマンド拡張では、`fake.run_command("config set", {...})` のように
サブコマンドを空白区切りで実行でき、`run_context_menu("user", 名前)`、
`fake.autocomplete("config find", "query", "ap")`、
`fake.command_sync_plan()`、`fake.registered_commands(サーバーID)` が
使えます。プレフィックスコマンドは `dispatch_message("!echo 文章")` で
流れ、クールダウンは `advance_time(秒数)` で進められます。
実行文脈は `run_command(..., context="private_channel", install="user")`
のように指定できます。
イベント・メンバーまわりでは、`dispatch_message_bulk_delete(...)`、
`dispatch_thread_create(...)`、`dispatch_invite_create(...)`、
`dispatch_emoji_update(...)`、`dispatch_presence_update(...)`、
`dispatch_typing_start(...)`、`dispatch_webhook_update(...)`、
`dispatch_scheduled_event_start(...)`、
`dispatch_automod_execution(...)`、
`dispatch_audit_log_create(...)`、`dispatch_disconnect()` /
`dispatch_reconnect()` などで新イベントを流せます。
偽オブジェクトは `FakeThread` / `FakeInvite` / `FakeEmoji` /
`FakeSticker` / `FakePresence` / `FakeScheduledEvent` /
`FakeAutoModRule` / `FakeAutoModExecution` /
`FakeAuditLogEntry` / `FakeWebhook` も公開しています。
ニックネーム・ロール・チャンネル・上書き・招待・Webhook・
プレゼンスの変更は偽オブジェクトと `fake.bot_info` /
`fake.adapter.presence` へ反映されます。
メッセージまわりでは、`fake.add_message("本文", channel=...)` で
履歴へ種まきし、`fake.messages(channel)` で履歴（古い順）を
確認できます。投票は `fake.vote_poll(message, "A案")` で
1票入れられます。対象選択メニューは、オブジェクト、ID文字列、
メンション文字列のいずれでも `dispatch_select` へ渡せ、
モーダルの選択系・ファイル欄も `submit_modal` で再現できます
（ファイルは `FakeAttachment` のリスト）。結果の `followups` /
`polls` / `layouts` でも内容を確認できます。
定時実行は `fake.dispatch_schedule(名前)` で手動実行でき、
`fake.set_clock(日時)` と `fake.advance_time(秒数)` で
時刻を進めて発火を確認できます。`advance_time` は
定時実行の結果も返します。
メディアまわりでは、送信添付が `result.attachments`、
ステッカーが `result.stickers` に記録され、送信メッセージの
`attachments` / `stickers` へも反映されます。仮想ファイルは
`fake.add_file(パス, bytes)` で用意し、
`fake.file_bytes(パス)` で中身を確認できます。ダウンロード・
画像生成/加工・合成・録音ファイルも仮想ファイルとして
再現します。リアクションしたユーザーは
`dispatch_reaction_add` で記録され、`reaction_users` で
読めます。録音は `stop_recording` の後に
`fake.finish_recording(guild)` を呼ぶと
`on recording_end`（文字起こし指定時は
`on transcription` も）が流れます。VCメンバー管理と
権限上書き・ロックは偽オブジェクトの状態へ反映されます。
リマインダーは `fake.list_reminders()` /
`fake.cancel_reminder(ID)` / `fake.dispatch_due_reminders()` で
確認でき、`advance_time` でも発火します。外部HTTPは実通信せず、
`fake.add_http_response(URL, json_data={...})` で応答を用意し、
`fake.http_requests` で送信内容（認証情報は伏せ字）を確認できます。
ギルド退出は偽サーバーの `left` / `leave_reason` と結果の
`guild_leaves`、環境変数の上書きは結果の `env_overrides`
（名前・操作・件数のみ）で確認できます。
登録順のオプション名は `fake.registered_option_names(名前)`、
`bot.ping` は `fake.bot_info.ping` への代入、
`bot.uptime` は `advance_time(秒数)` で再現できます。
`FakeDiscord.from_file` は import を解決し、`fake.reload()` で
ホットリロードを再現できます。シャード数は
`fake.bot_info.shard_count`、サーバーの担当は
`fake.guild_shard_id(guild)` で確認できます。
結果の `replies` / `sends` / `logs` / `updates` / `notices` /
`embeds` / `components` / `modals` / `moderations` / `voice_actions` /
`store_writes` /
`actions` で
内容を確認できます。

テスト実行:

```bash
python -m unittest discover -s tests -v
```

外部依存なしでテストが通ります。discord.py は実接続時だけ必要な
任意依存です。

## 実接続の堅牢化（第21段階）

実Discord接続で見つかった不具合（v0.20.1〜v0.21.0で修正）と
残件への対応です。

- 永続部品: `try` / `catch` / `for` / `while` / ページ内など
  どこに書かれた永続ボタン・選択も起動時に登録します。
  容量（1つのViewは5行まで、ボタンは1行5個・選択は1行占有）を
  超える分は複数のViewへ分けて登録し、一部の登録失敗で
  起動全体は止まりません
- ボタン・選択の連打: 同じ部品・同じメッセージ・同じ人の
  処理が実行中の間は、再押下へ「処理中です」と返して
  二重実行を防ぎます
- 権限チェック: コマンド・部品のBot権限ゲートは、対象
  チャンネルの権限上書きを反映した実効権限で判定します
- チャンネル種別の事前判定: `send` / `typing` /
  `purge_messages` をボイス・カテゴリ・フォーラムへ、
  `set_topic` / `create_thread` をボイスへ、といった
  種別不一致はAPIを叩く前に日本語エラーで弾きます
- 画像処理: `make_image` / `process_image` / `overlay_image` /
  `frame_image` は実接続では別スレッドで実行します。
  PNGの展開は期待サイズで打ち切り、Pillow経路も展開前に
  ヘッダの寸法で上限（1600万ピクセル）を検査します
  （展開爆弾対策）
- 音声まわり: 参加・退出・再生開始・キュー投入をサーバー
  単位で直列化し、退出時は待機中の読み上げ一時ファイルも
  消します。VC未参加のままの再生・読み上げはキューへ
  積まずにエラーにします
- コマンド同期: 同期に失敗してもBotの起動は続けます
  （全体用・サーバー単位とも、失敗した分だけログへ出して
  残りを続けます）。`saba sync` だけは失敗をエラーとして
  返します
- 録音ファイルの削除: `keep_recording` で保持した録音は
  `delete_recording(recording)`（または
  `delete_recording("recordings/…")`）で明示的に消せます。
  `recordings/` 配下の音声だけが対象で、
  `voice_recording enabled` が必要です。消せたら `true` を
  返し、`recording.deleted` が `true` になります

### 実接続で確認済みの範囲・未確認の範囲

確認済み: 水無瀬組試作（minasebot試作）で `omikuji` /
`game` / `profile` / `ranking` / `quiz` / `frame` 等が
実Discordで動作しています。v0.20.1〜v0.21.0では実接続で
見つかった不具合（チャンネル表示生成、部品なし送信、
応答期限、書き込み失敗の捕捉、intent対応表、部品容量の
検査、`frame_image` 追加など）を複数修正しました。

未確認: nightcalm試作の実接続、VC再生・読み上げ・録音の
実接続、永続部品の再起動後動作、Components V2と
モーダル内ファイルアップロードの実接続です。これらは
偽Discord・dry-run・単体テストまでの検証です。
UnreleasedのRust単体バイナリ側も実Discord未確認で、
DAVE必須の通話・通常VC映像・メディア実ファイル生成／加工・
run_external・Components V2送信は、RFCテストベクタと
モックGateway/UDP/HTTP・生成ファイル確認までの検証です。
明示エラーで未対応なのは、Go版サイドカーのDAVEと映像
（Rust単体版かPython版サイドカーを使ってください）、
Python版サイドカーの映像、Rust版メディアの算術符号・
階層型JPEG、純Go/RustのSQLiteファイル形式writer
（意図的に未実装。単体バイナリ節参照）です。

## 未実装範囲

第1〜13段階、最終段階（v0.14.0）、第15段階（v0.15.0:
Bot権限だけの宣言・環境変数・Botオーナー確認、#8）、
第16段階（v0.16.0: Bot間DB共有・共有store、#8）、
第17段階（v0.17.0: localhost HTTP・文字起こし実接続、#8）、
第18段階（v0.18.0: ギルド退出・共有履歴・環境変数上書き、
#9）、第19段階（v0.19.0: 予約語の名前・オプション順序・
integer / text_channel 型・bot.ping / bot.uptime、#9）、
第20段階（v0.20.0: store辞書型・セッション状態・
sendの戻り値・招待追跡・話者一覧・辞書置換・読み上げ上限・
チャンネル制限・実行ログ・数値整形・ブロックスコープ・
外部コマンド連携・移行支援、#9）、第21段階（v0.22.0:
実接続の堅牢化と `delete_recording`）の範囲は実装済みです。
対応範囲表140件のうち、意図的に対応しない7件を除く
133件が対応済みです。
任意ファイル読み書き、非同期の直接記述、クラスは
意図的に対象外です。
URL再生と Go Live専用の画面共有ストリームは意図的に
対象外です。通常VCの映像は `start_video` / `stop_video`
（Rust版サイドカー、モック検証まで）で対応します。
実接続の音声受信は任意依存 `sabalang[voice-recv]` が
ある場合に開始でき、discord.py 本体だけでは参加前に
日本語エラーで案内します。
Components V2 とモーダル内ファイルアップロードは
discord.py 2.7 以上で可能な範囲を実装済みです。

今後の計画は [ROADMAP.md](../ROADMAP.md)、構成は
[ARCHITECTURE.md](../ARCHITECTURE.md) を参照してください。

## 開発・テスト

```bash
pip install -e ".[discord,image]"
python -m unittest discover -s tests
saba test examples
```

- テストは偽Discord環境で回り、実Discordへは接続しません
- CI（`.github/workflows/ci.yml`）は Python 3.11〜3.14（Ubuntu）、
  Windows（3.12）、macOS（3.12）でテストと examples 全件の検査を
  回し、auditとGo／TypeScript／C#／Java／Rust各実行系の検査も
  行います。`runtimes/rust/` 配下かビルド定義が変わったときは、
  Releaseと共通のreusable workflowでRust単体バイナリの
  4プラットフォーム（linux/amd64・linux/arm64・windows/amd64・
  darwin/arm64）ビルドと実機smokeも確認します
- 変更の進め方（イシュー・PR・コミット規約・バージョン管理）は
  [CONTRIBUTING.ja.md](../CONTRIBUTING.ja.md) を参照してください
- 更新履歴は [CHANGELOG.md](../CHANGELOG.md) です
