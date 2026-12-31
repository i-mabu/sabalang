![SabaLang バナー：紺色の波を泳ぐ鯖とチャット吹き出し](assets/sabalang-banner.jpg)

# 🐟 SabaLang

[日本語](README.md) | [English](README.en.md)

公式サイト: https://sabalang.vercel.app

Discordbot専用言語。拡張子は `.saba`、コマンドは `saba` です。
この日本語版が詳細マニュアルの正本で、英語版
（[README.en.md](README.en.md)）は構文・例・安全機構・CLI・サンプル案内を
まとめた英語ガイドです。細部で食い違う場合は
この日本語版と [ARCHITECTURE.md](ARCHITECTURE.md) を優先してください。

> 下記の単体バイナリとRust版のDAVE・映像・メディア対応は
> **v0.38.0** で配布しています。GitHub Releaseの単体バイナリ
> （Go版 `saba-<os>-<arch>`・Rust版 `saba-rust-<os>-<arch>`）か、
> PyPIのPython版（`pipx install "sabalang[discord]"`）を
> 導入してください。変更点は
> [CHANGELOG.md](CHANGELOG.md) の0.38.0節を参照してください。

| 項目 | 内容 |
|---|---|
| バージョン | v0.38.0（最新リリース） |
| 状態 | ベータ版 |
| 実装 | Python 3.11+、Go／Rust単体バイナリ |
| ライセンス | MIT |

## 概要

SabaLang は、Discordbotを書くためだけの小さな言語です。
汎用プログラミング言語は目指さず、イベント、スラッシュコマンド、
返信、権限まわりの安全な既定値を中心に置きます。
利用者は `async` / `await`、Gateway、再接続、レート制限を
意識しません。内部では discord.py を使います。
構文は英語、エラーメッセージは日本語（行番号付き）です。
intent・権限・オプション型・イベント名・宣言名などの
打ち間違いでは、近い名前があれば「もしかして ○○ ですか」と
候補も出します。大文字小文字やハイフン／アンダースコアの
違い（`Guilds`、`guild-messages`）、単数形／複数形の違い、
途中まで書いた名前も拾い、近い候補が複数あれば最大3件まで
並べます。遠い名前では候補を出しません。サンプルは全25件で、
[examples/README.md](examples/README.md) の目的別コース
（まず動かす／コミュニティ運営／保存と定時実行／画面部品／
運用と安全）と用途別索引から探せます。

## 機能

- イベント（`on message` 等）とスラッシュコマンド、プレフィックス
  コマンド、コンテキストメニュー、オートコンプリート
- ボタン・選択メニュー・モーダル等の画面部品（永続部品、連打ロック）
- メッセージ・Embed・Components V2 レイアウト、投票、スレッド・
  フォーラム、リアクション
- サーバー管理（メンバー・ロール・チャンネル・権限上書き、AutoMod、
  監査ログ、招待、Webhook、スケジュールイベント）
- 保存（SQLite store、Bot間共有store）と定時実行、リマインダー
- 音声（VC参加・再生・読み上げ、明示opt-inの録音・文字起こし）
- 画像生成・加工・合成・額縁生成、添付ファイルの送受信
- 安全側の既定値（トークンは環境変数のみ、メンション無効が既定、
  危険な操作は権限宣言必須、外部HTTPは許可ホスト明示制など。
  詳細は「安全側の既定値」節）
- 接続なしで検証できる検査・dry-run・偽Discordテスト
  （`saba check` / `saba run --dry-run` / `saba test`）

対応範囲表140件のうち、意図的に対応しない7件を除く133件が
対応済みです（詳細は「未実装範囲」節）。

## まずここから

初めての人は、この順番で読むと迷いにくくなります。

1. [はじめに（最短手順）](GETTING_STARTED.md) で導入し、
   `saba new`、`saba check`、`saba test`、`saba doctor` を通す
2. Discord側の準備をして、テスト用サーバーで `/ping` を確認する
3. [サンプル索引](examples/README.md) の読む順番でサンプルを読み、
   そのあとは目的別コースから作りたいものに合わせて選ぶ
4. このマニュアルの「構文」から、使いたい機能だけ読む
5. 動かないときは [つまずき対処](TROUBLESHOOTING.md) を見る

## インストール

### 単体バイナリ（おすすめ）

次回リリースからは、[GitHub Releases](https://github.com/sabalang/sabalang/releases)
から使っている環境向けの単体バイナリ
（`saba-linux-amd64`、`saba-linux-arm64`、
`saba-windows-amd64.exe`、`saba-darwin-arm64`）をダウンロードし、
`saba`（Windowsでは `saba.exe`）へ名前を変えてください。
Pythonなどの実行環境は要りません。同じバイナリ1つで
`.saba` の検査・コンパイル・実行ができます。

```bash
saba --version
saba check bot.saba
saba compile bot.saba --out bot.ir.json
saba run bot.saba --dry-run
DISCORD_TOKEN=... saba run bot.saba
```

単体バイナリは `check` / `compile` / `run`
（dry-runとDiscord実接続）、プロジェクト作成（`new`）、
偽Discordでのテスト（`test`）、`doctor`、`sync`、`format`、
`lsp`、`recompile`、`reference`、`import-store`、
`--watch` ホットリロード、音声サイドカー（`voice-sidecar`、
localhost限定・bearer必須。Rust版はDAVEコア（MLS・フレーム
暗号化・セッション状態機械）と音声トランスポートを配線済みで、
DAVE必須の通話へも参加できます。実Discord未検証です）を
担います。
SQLite storeは単体バイナリでも読み取りと
`saba migrate-store` でのJSON store移行ができます。
書き込みは実行時にシステムのlibsqlite3を読み込みます
（Rust単体バイナリはLinux/macOSでlibsqlite3、Windowsで
winsqlite3.dll）。配布するGo単体バイナリはcgo無効ビルドのため、
SQLiteの読み取りと移行はできますが書き込みは明示エラーに
なります（JSON storeは使えます）。Go版でSQLiteへ書く場合は
Linux/macOS・cgo有効・libsqlite3ありで自前ビルドするか、
Rust単体バイナリかPython版を使ってください。
既存DBは書き込む前に整合性検査（integrity_check）を行い、
壊れていれば上書きせず止めます。表・列・索引を足すなど
形を変える場合だけ先に退避コピー
（`<DB>.bak-YYYYMMDD-HHMMSS`）を取り、表の用意と保存は
取引で行います。純Go/RustのSQLiteファイル形式writerは、
B-tree・freelist・WAL/journal・libsqlite3互換ロックまで
再現しないと共有storeを他プロセスと同時に書くときに
既存DBを壊す恐れがあるため、意図的に実装していません。

Rust単体バイナリも同じ4プラットフォーム分
（`saba-rust-linux-amd64`、`saba-rust-linux-arm64`、
`saba-rust-windows-amd64.exe`、`saba-rust-darwin-arm64`）あります。
コンパイラとRust実行系（dry-run＋Discord実接続）を1バイナリに
まとめたもので、`sync` / `lsp` / `recompile` /
`voice-sidecar` / `migrate-store` / `reference` /
`import-store` / `--watch` を含むCLIに対応します。生成IRは
Python版・Go版とバイト一致します。Rust版音声サイドカーは
転送層・話者一覧・文字起こし・録音削除・状態確認に加え、
VC参加・退出・移動、再生（キュー・一時停止・ループ・音量）、
読み上げ、録音、ステージVCに対応します。DAVEコア（MLS
ciphersuite 2・TreeKEM・Welcome/Commit処理・フレーム暗号化・
音声ゲートウェイのセッション状態機械）と音声トランスポート
（本体Gateway・音声ゲートウェイWebSocket v8・UDP/RTP・Opus・
転送暗号化 `aead_aes256_gcm_rtpsize` 優先 /
`aead_xchacha20_poly1305_rtpsize`・DAVE op 21〜31・切断時
resume）は配線済みで、RFCテストベクタとモックGateway/UDPの
統合テストで検証しています。実Discordとの相互運用は未確認です。
通常VCの映像は `start_video "video/clip.mp4"` /
`stop_video` でRust版サイドカーから送れます（音声Gateway
Identifyの映像申告、Readyの映像SSRC/RTX SSRC、Select
ProtocolのH264申告、op 12、本体Gateway op 4の
`self_video`、ffmpeg変換したH264 Annex BのRTP送信まで。
DAVE必須時はフレーム暗号化も通します）。検証はモック
Gateway/UDPまでで、実Discordでの表示は未確認です。
Discord側でBot映像が制限される可能性があります。
Go Live専用の別ストリーム接続（画面共有）は対象外です。
Python版・Go版サイドカーでは映像操作は明示エラーです。
サイドカー本体Gatewayは切断時にresume（op 6）します。自前実装のP-256演算は定数時間では
なく、通話ごとの使い捨て鍵前提です。
実接続ではメディア実ファイル生成・加工（PNG・BMP・GIF・JPEG・
WebPの読み書きを自前コーデックで対応。JPEGはベースライン・
拡張逐次・プログレッシブ・ロスレス予測（ハフマン、スペクトル
選択・逐次近似・リスタートマーカー・予測子1〜7・ポイント変換
含む、精度2〜16bitで12bitも8bitへ換算して復号）、WebPは
ロスレス（VP8L）とロッシー（VP8キーフレーム、ループフィルタ・
ALPH付き含む）の復号と、ロスレス・ロッシー両符号化（小さい方を
自動選択、alphaはALPHで保持）に対応し、算術符号・階層型JPEGは
明示エラー。GIF・WebPのアニメーションはフレーム・遅延・ループを
加工後も保持し、make_image・frame_imageの文字はASCII・JIS
第二水準までの漢字・カラー絵文字・複合絵文字（ZWJ連結・国旗・
肌色・キーキャップ等）を収めた埋め込みビットマップフォントで
描画）、許可リスト制run_externalの
シェルなし実行、
Components V2送信にも対応します。

### Python版

全コマンドを使う場合はPython 3.11以上が必要です。
まず版を確認します。

Windows（PowerShell／コマンドプロンプト）:

```powershell
py --version
py -m pip --version
```

macOS／Linux:

```bash
python3 --version
python3 -m pip --version
```

実Discordへ接続できる形で入れるおすすめは `pipx` です。

```bash
pipx install "sabalang[discord]"
saba --version
```

`uv` を使っている場合は次でも同じです。

```bash
uv tool install "sabalang[discord]"
```

`pip` で入れる場合はこちらです。

```bash
python -m pip install "sabalang[discord]"
```

> PyPIではなく開発版をgitから入れたい場合は
> `pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@main"`
> を使ってください（`main` を `v0.38.0` のようなタグに変えると版を固定できます）。

リポジトリを手元に置いて開発する場合は、仮想環境の中で次を使います。

```bash
pip install .
# 実Discordへ接続する場合（discord.py 2.7 以上）
pip install ".[discord]"
# 音声受信・録音を実接続で使う場合
pip install ".[voice-recv]"
# PNG以外の画像加工も使う場合
pip install ".[image]"
```

`pip` が見つからない場合は `python -m pip`（Windowsでは
`py -m pip`）を使ってください。`externally-managed-environment`
と出る場合は、OS全体へ無理に入れず、`pipx`、`uv tool`、仮想環境の
どれかを使ってください。詳しくは
[はじめに（最短手順）](GETTING_STARTED.md) と
[つまずき対処](TROUBLESHOOTING.md) を参照してください。

実接続の任意依存は discord.py 2.7 以上です。Components V2
（`layout`）は 2.6、モーダル内のファイルアップロードは 2.7 で
追加されたためです。検査・dry-run・テストには discord.py は
要りません。

開発中は、リポジトリ直下で次でも動きます。

```bash
PYTHONPATH=src python -m sabalang.cli --version
```

## 最初のBot

```saba
bot "pingbot" {
  intents guilds
}

on ready {
  log "ログインしました"
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
```

新しいBotは `saba new` で作れます。

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

サンプルで検査と dry-run を試す場合（Discordへ接続しません）:

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/greeting.saba --message "おはよう"
```

実接続の前に、Discord Developer PortalでアプリとBotを作り、
必要な特権intentだけを有効にし、OAuth2 URL Generatorで
`bot` と `applications.commands` の両方を選んで、テスト用
サーバーへ招待してください。手順の全体は
[はじめに（最短手順）](GETTING_STARTED.md) にまとめています。

トークンは環境変数で渡します。Windows（PowerShell）:

```powershell
$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput
saba doctor bot.saba
saba run bot.saba
```

Windows（コマンドプロンプト）:

```bat
set /p DISCORD_TOKEN=Discord Bot Token:
saba doctor bot.saba
saba run bot.saba
```

macOS／Linux:

```bash
read -rsp "Discord Bot Token: " DISCORD_TOKEN
echo
export DISCORD_TOKEN
saba doctor bot.saba
saba run bot.saba
```

スラッシュコマンドは登録直後に反映まで少し時間がかかる場合が
あります。表示されないときは数分待ち、Discordクライアントを
再起動し、招待URLのScopeを確認してください。コマンド登録だけを
やり直す場合は `saba sync bot.saba` を使います。

トークンは環境変数 `DISCORD_TOKEN` だけで受け取ります。
コードへ書かないでください。トークンらしき文字列がコードにあると、
検査時に警告します。

## 構文

### bot 宣言

```saba
bot "名前" {
  intents guilds, guild_messages, message_content
  owner_env "SABA_OWNER_ID"
  env {
    allow "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID"
  }
}
```

`intents` は discord.py の intent 名をそのまま書きます。
メッセージ本文 `message.content` を読むには、
`message_content` の明示が必要です（無いと検査エラー）。
`owner_env` / `owner_id` と `env allow` は
「設定とオーナー（第15段階）」を、`guild_leave enabled` と
`env override` は「許可サーバー管理（第18段階）」を
参照してください。

### イベント

```saba
on ready {
  log "起動しました"
}

on message {
  if message.author.bot {
    stop
  }
  if message.content contains "おはよう" {
    reply "おはようございます、{member.mention} さん"
  }
}
```

使えるイベントは `ready`、`message`、`button`、`select`、`modal` に加え、
第3段階で `member_join`、`member_leave`、`member_update`、
`message_edit`、`message_delete`、`reaction_add`、`reaction_remove`、
`voice_state`、`playback_end`、`channel_create`、`channel_delete`、
`channel_update`、
`role_create`、`role_delete`、`role_update`、`guild_join`、
`guild_leave` が使えます。第10段階で一括削除・スレッド・招待・
絵文字・ステッカー・プレゼンス・タイピング・Webhook・
スケジュールイベント・AutoMod・監査ログ・切断・再接続の
イベントも追加しました（後述）。生Gatewayイベントは
意図的に対応しません。イベントごとに必須の intent があり、
足りないと検査エラーになります（例: `member_join` には
`guild_members`、`reaction_add` には `guild_reactions`、
`voice_state` には `guild_voice_states`）。
Bot自身のメッセージは、既定で `on message` の対象になりません。

文脈変数:

| 場所 | 変数 |
|---|---|
| `on ready` | `bot` |
| `on message` | `message`, `author`, `member`, `channel`, `guild`, `bot` |
| `command` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, オプション名 |
| `on button ID` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, `message`, `component` |
| `on select ID` | 上記に加え `selected`, `selected_count` |
| `on modal ID` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, フィールド名 |
| `on member_join` など | `member`, `guild`, `bot`（更新系は `before`, `after` も） |
| `on reaction_add` など | `reaction`, `message`, `member`, `channel`, `guild`, `bot` |
| `on voice_state` | `member`, `before`, `after`, `channel`, `guild`, `bot` |
| `on channel_create` など | `channel`, `guild`, `bot`（更新系は `before`, `after` も） |
| `on role_create` など | `role`, `guild`, `bot`（更新系は `before`, `after` も） |
| `on guild_join` など | `guild`, `bot` |
| `on playback_end` | `guild`, `bot`, `voice`, `track` |
| `on message_bulk_delete` | `messages`, `message_count`, `channel`, `guild`, `bot` |
| `on thread_create` など | `thread`, `channel`, `guild`, `bot`（更新系は `before`, `after`、メンバー系は `member` も） |
| `on invite_create` など | `invite`, `channel`, `guild`, `bot` |
| `on emoji_update` / `sticker_update` | `guild`, `before`, `after`, `emojis` / `stickers`, `bot` |
| `on presence_update` | `member`, `before`, `after`, `presence`, `guild`, `bot` |
| `on typing_start` | `member`, `author`, `channel`, `guild`, `bot`, `started_at` |
| `on webhook_update` | `channel`, `guild`, `bot` |
| `on scheduled_event_create` など | `event`, `scheduled_event`, `channel`, `guild`, `bot`（更新は `before`, `after` も） |
| `on automod_rule_create` など | `rule`, `guild`, `bot`（更新は `before`, `after` も） |
| `on automod_execution` | `execution`, `rule`, `member`, `channel`, `guild`, `bot` |
| `on audit_log_create` | `entry`, `member`, `guild`, `bot` |
| `on disconnect` / `reconnect` | `bot`, `disconnect_count` / `reconnect_count` |

主なプロパティ:

- `message.content` / `message.author` / `message.channel` / `message.guild` / `message.id`
- `member.name` / `member.display_name` / `member.mention` / `member.bot` / `member.id`
- `channel.name` / `channel.mention` / `channel.type` / `channel.id`
- `guild.name` / `guild.member_count` / `guild.owner` /
  `guild.role_count` / `guild.channel_count` / `guild.id`
- `role.name` / `role.mention` / `role.color` / `role.position` / `role.id`
- `reaction.emoji` / `reaction.count` / `reaction.message`
- `before.channel` / `after.channel` / `after.self_mute`（VC状態）
- `member.voice_channel`（参加中のVC。いなければ `none`）
- `voice.connected` / `voice.playing` / `voice.paused` /
  `voice.channel` / `voice.queue_count` / `voice.current`
- `track.title` / `track.kind`（`on playback_end` の中）
- `bot.name` / `bot.id` / `bot.mention` / `bot.avatar_url` /
  `bot.status` / `bot.activity` / `bot.ping`（Gateway遅延・
  ミリ秒、未接続時は -1）/ `bot.uptime`（稼働秒数）
- メンバー・ロール・チャンネルの拡充プロパティは
  第10段階の節を参照してください

存在しないプロパティは、実行前に日本語エラーになります。

### スラッシュコマンド

```saba
command echo {
  description "入力をそのまま返します"

  option text: string {
    description "返す文章"
    required
  }

  option count: number {
    description "繰り返し回数"
    min 1
    max 10
    default 1
  }

  reply text
}
```

- オプション型: `string` / `number` / `integer` / `boolean` /
  `member` / `channel` / `text_channel` / `voice_channel` /
  `role` / `user` / `mentionable` / `attachment`
  （`integer` は整数だけ、`text_channel` はテキストチャンネル
  だけ、`voice_channel` はVCだけ選べます。`channel` は
  全ギルドチャンネルです）
- `member` / `channel` オプションは、文脈変数を対象として上書きできます。実行者は `author` で取れます。
- オプションの宣言順は自由です。Discord の登録では
  `required` を任意より前に並べる決まりのため、登録時に
  `required` 優先で並べ替えます（表示順も登録順になります）。
  プレフィックスコマンドは位置で受け取るため、従来どおり
  `required` を前に書きます。
- コマンド名・サブコマンド名・オプション名には予約語も
  使えます（例: `command disable`、`option title: string`。
  引用符表記 `command "stop"` / `option "title": string` も
  可）。演算子・固定値の語（`and` / `true` / `none` 等）は
  オプション名には使えません。
- `default` は固定値だけ書けます。`required` とは併用できません。
- `min` / `max` は `number` 型と `integer` 型だけに書けます。
- コマンド名は小文字の英数字、`-`、`_` の1〜32文字です。
- `description` はコマンドとオプションの両方に必要です（100文字以内）。

## コマンド拡張（第8段階）

サンプルは `examples/commands.saba` です。対応範囲表の
「1. コマンド」の未対応・一部対応をまとめて実装しました。
ハイブリッドコマンドは意図的に対応しません。

### サブコマンド／グループ

```saba
command_group config {
  description "Settings"
  name_localization ja "設定"
  contexts guild

  command set {
    description "Set your favorite fruit"
    reply ephemeral "設定しました"
  }

  command_group admin {
    description "Admin settings"
    permission manage_guild

    command clear {
      description "Clear settings"
      reply ephemeral "消しました"
    }
  }
}
```

- `/config set`、`/config admin clear` の形になります。
  グループは2階層まで、中身は25件までです。
- グループへ書いた `permission`、`guild_only`、`contexts`、
  `installs`、`guilds`、`cooldown` は配下へ伝わります。
  `contexts`、`installs`、`guilds` はグループ内コマンドへは
  書けません（Discord の登録単位が最上位のため）。
- グループ自身は実行できないので、`description` が必須です。

### コンテキストメニュー

```saba
context_menu user "プロフィール" {
  reply ephemeral "{target.display_name} さんです"
}

context_menu message "引用する" {
  guild_only
  reply ephemeral "引用: {target.content}"
}
```

- 右クリック（長押し）→ アプリ から実行します。名前は
  日本語や空白を含めて1〜32文字です。種類ごとに15件までです。
- 対象は `target` で取れます。ユーザー用はユーザー型
  （`target.name` など）、メッセージ用はメッセージ型で、
  `message` でも取れます。
- `description` と `option` は書けません（Discord の仕様）。
  `permission`、`contexts`、`installs`、`guilds`、`cooldown`、
  多言語化は書けます。

### 固定選択肢・文字列長・オートコンプリート

```saba
fn search_fruit(current: string) {
  let found = []
  for fruit in ["apple", "banana", "orange"] {
    if fruit contains current {
      append(found, fruit)
    }
  }
  return found
}

command pick {
  description "果物を選びます"

  option fruit: string {
    description "果物"
    required
    min_length 1
    max_length 10
    choices {
      choice "りんご" "apple"
      choice "バナナ" "banana"
    }
  }

  option query: string {
    description "検索"
    autocomplete search_fruit
  }

  reply fruit
}
```

- `choices` は `string` / `number` 型だけ、25件までです。
  表示名と値は重なれません。`default` は選択肢の中から選びます。
- `min_length` / `max_length` は `string` 型だけ、0〜6000です。
- `autocomplete 関数名` は `string` / `number` 型だけです。
  関数は入力中の値（string 型は文字列、number 型は数値）を
  1つ受け取り、候補のリストを返します。
  `{name: "りんご", value: "apple"}` のレコードでも返せます。
  候補は25件で打ち切ります。`choices` とは併用できません。

### mentionable / attachment オプション

```saba
command upload {
  description "ファイルを受け取ります"
  guild_only

  option file: attachment {
    description "画像ファイル"
    required
    max_size 1048576
    extensions png, jpg
  }

  option target: mentionable {
    description "メンバーかロール"
  }

  reply ephemeral "{file.filename}（{file.size}バイト）"
}
```

- `mentionable` はメンバーかロールを選べます。
  `target.kind`（`member` / `role`）、`target.name`、
  `target.mention`、`target.id` が読めます。
- `attachment` は添付ファイルを受け取ります。
  `file.filename`、`file.size`、`file.content_type`、
  `file.url`、`file.proxy_url`、`file.width`、`file.height`、
  `file.extension`、`file.spoiler`、`file.is_image` などが
  読めます。保存は `download_attachment`、送信は
  `attach` で行います（第12段階）。
- `max_size`（バイト）と `extensions`（拡張子）で受け取りを
  絞れます。制限に反すると、本文を実行せず案内を返します。

### 実行文脈とユーザーインストール

```saba
command hello {
  description "どこでも挨拶します"
  contexts guild, private_channel
  installs guild, user
  reply ephemeral "こんにちは"
}
```

- `contexts` は実行できる場所です。`guild`（サーバー内）、
  `bot_dm`（BotとのDM）、`private_channel`（グループDMなど）。
  未指定は Discord の既定です。`guild_only` は
  `contexts guild` と同じ意味の従来表記として残ります。
- `installs` はインストール種別です。`guild`（サーバー用）、
  `user`（ユーザー用）。未指定はサーバー用だけです。
- `private_channel` で使うには `installs` に `user` が必要です。
  ユーザーインストールは、開発者ポータル側でも User Install の
  有効化とインストールリンクの設定が必要です
  （`saba doctor` でも案内します）。
- `permission` 宣言のあるコマンドは、DMなどサーバー外では
  実行できません（権限の確認ができないため）。

### 多言語化

```saba
command hello {
  description "Say hello"
  name_localization ja "こんにちは"
  description_localization ja "挨拶します"

  option name: string {
    description "Name"
    name_localization ja "なまえ"
    description_localization ja "名前"
  }

  reply "hello"
}
```

- コマンド名・説明、グループ名・説明、オプション名・説明、
  選択肢の表示名、コンテキストメニュー名を多言語化できます。
  選択肢は `choice "Apple" "apple" { name_localization ja "りんご" }`
  の形です。
- ロケールは Discord の対応一覧（`ja`、`en-US`、`zh-CN` など）
  だけ受け付けます。コマンド名の多言語化に空白は使えず、
  小文字にしてください。

### クールダウン

```saba
command daily {
  description "毎日引けます"
  cooldown 1 hours per user
  reply "ok"
}

command shared {
  description "サーバーで共有"
  cooldown 10 seconds per guild rate 3
  reply "ok"
}
```

- `cooldown 数値 単位`。単位は `seconds` / `minutes` / `hours`、
  合計1秒〜7日です。
- `per` は数える範囲です。`user`（既定）、`guild`、`channel`、
  `global`。`rate` は窓あたりの回数（既定1、最大100）です。
- クールダウン中は、残り時間の案内を本人だけへ返します
  （プレフィックスコマンドでは通常の返信です）。
  権限不足や文脈違いで弾かれた実行は数えません。

### プレフィックスコマンド

```saba
bot "mybot" {
  intents guilds, guild_messages, direct_messages, message_content
  prefix "!"
}

prefix_command echo {
  description "入力をそのまま返します"
  aliases e
  cooldown 3 seconds per user

  option text: string {
    description "返す文章"
    required
  }

  reply "echo: {text}"
}
```

- `!echo 文章` の形で実行します。接頭辞は bot 宣言の
  `prefix` が既定で、コマンドごとに `prefix "?"` で上書き
  できます。`aliases` で別名も付けられます。
- オプションはスラッシュコマンドと同じ宣言で、空白区切りで
  受け取ります。引用符で囲めます。最後の `string` オプションは
  残り全部を受け取ります。`member` / `role` / `channel` /
  `mentionable` はメンションか名前で、`attachment` は
  メッセージの添付ファイルで受け取ります。
- 引数が足りない・多すぎる・制限に反する場合は、使い方を
  返信します。一致したメッセージでは `on message` は
  実行しません。
- `message_content` intent が必須です。サーバー内では
  `guild_messages`、DMでは `direct_messages` も必要です。
- `reply ephemeral` と `show_modal` は使えません。
  `installs`、`guilds`、多言語化も書けません。

### コマンド同期とサーバー単位の出し分け

```saba
bot "mybot" {
  intents guilds
  command_sync global
}

command server-info {
  description "このサーバー専用です"
  guilds "300000000000000001"
  reply ephemeral "{guild.name}"
}
```

- 既定は起動時に全体用コマンドを同期し、`guilds` で指定した
  コマンドはそのサーバーだけへ登録します。サーバーIDは
  17〜20桁の数字です。`guilds` 指定コマンドは
  ユーザーインストールでは使えません。
- `command_sync guilds "ID", ...` と書くと、全体用コマンドも
  指定サーバーへ写して同期します（開発中の即時反映用。
  全体への反映はしません）。
- `command_sync manual` と書くと、起動時に同期しません。
  `saba sync bot.saba` で登録だけを同期できます。
  `saba sync --dry-run bot.saba` は接続せず計画だけ表示します。

### 文

```saba
let x = 1 + 2
x = x * 3
if x >= 9 and not false {
  log "大きい"
} else {
  log "小さい"
}
reply "返信"
reply ephemeral "自分だけに見える返信"
send channel "チャンネルへ送信"
log "ログ"
stop
```

- 文末のセミコロンは省略できます（書いても構いません）。
- `reply ephemeral` は `command`、`on button`、`on select`、`on modal` の中で使えます。
- `stop` は現在のイベント・コマンド処理だけを終了します。

### 式

- 文字列: `"こんにちは"`、補間 `"{member.mention} さん"`、
  エスケープ `\n` `\t` `\"` `\\` `\{` `\}`
- 数値: `1`, `2.5`
- 真偽値: `true`, `false`
- 比較: `==` `!=` `<` `<=` `>` `>=`
- 論理: `and` `or` `not`（短絡評価）
- 文字列包含: `message.content contains "おはよう"`
- 算術: `+` `-` `*` `/` `%`、単項 `-`
- `+` は文字列連結にも使えます: `"a" + 1` は `"a1"`

## 画面部品（第2段階）

`reply`、`send`、`update` には、本文だけでなく Embed、ボタン、
選択メニュー、ページ送りをまとめたブロックを書けます。
サンプルは `examples/panel.saba` です。

```saba
command panel {
  description "操作パネルを表示します"

  reply {
    content "選んでください"
    owner_only
    timeout 180
    embed {
      title "操作パネル"
      description "ボタンか選択メニューを使ってください"
      color "#5865F2"
      field "状態" "稼働中" inline
      footer "SabaLang"
    }
    buttons {
      button yes "はい" style success
      button docs "資料" style link url "https://example.com"
    }
    select fruit "好きな果物を選んでください" {
      option "apple" "りんご" "赤い果物"
      option "banana" "バナナ" "黄色い果物"
    }
  }
}

on button yes {
  update "はいが選ばれました"
  disable buttons
}

on select fruit {
  reply ephemeral "選んだ果物: {selected}"
}
```

- ボタンの `style` は `primary` / `secondary` / `success` /
  `danger` / `link`。`link` には `url` が必要で、ハンドラは不要です。
  それ以外のボタンと選択メニューには、対応する
  `on button ID` / `on select ID` が必要です（検査エラー）。
- `owner_only` を書くと、実行した人だけが操作できます。
  他の人が押すと、本人だけに見える案内を返します。
- 一時部品の期限は既定180秒、`timeout 秒数` で変えられます。
  期限切れの部品を押すと、期限切れの案内を返します。
- `persistent` を付けたボタン・選択メニューは、Bot再起動後も
  使えます。再起動後に復元するため、ラベルや選択肢は
  固定の文字列にしてください。
- `update` は元のメッセージを書き換えます。`disable buttons` は
  部品を無効化します。どちらも `on button` / `on select` の中だけです。
- Embed の `color` は `#RRGGBB` 形式。件数や文字数の上限は
  実行前に検査します。

### モーダル

```saba
modal feedback {
  title "感想を聞かせてください"
  field message {
    label "感想"
    style paragraph
    required
    max_length 500
  }
}

command feedback {
  description "感想を書きます"
  show_modal feedback
}

on modal feedback {
  reply ephemeral "ありがとうございます: {message}"
}
```

`show_modal` は `command`、`on button`、`on select` の中だけで
使えます。フィールドは1〜5件、`style` は `short` / `paragraph` です。

### ページ送り

```saba
command guide {
  description "案内を表示します"

  reply {
    owner_only
    pages {
      page { content "1ページ目" }
      page {
        embed {
          title "2ページ目"
        }
      }
    }
  }
}
```

前へ・次へボタンとページ番号が自動で付きます。
`pages` と `content` / `embed` / `buttons` / `select` は
同じ返信に混ぜられません。

## サーバー管理（第3段階）

サンプルは `examples/moderation.saba` です。

```saba
on member_join {
  permission manage_roles
  let channel = guild.channel("ようこそ")
  if channel exists {
    send channel "ようこそ、{member.mention} さん"
  }
  let role = guild.role("member")
  if role exists {
    add_role member role
  }
}

command timeout {
  description "メンバーをタイムアウトします"
  permission moderate_members
  guild_only

  option member: member {
    description "対象メンバー"
    required
  }

  option minutes: number {
    description "分数"
    min 1
    max 40320
    required
  }

  timeout member minutes minutes reason "規約違反"
  reply ephemeral "タイムアウトしました"
}
```

### 権限宣言

危険な操作は、対応する `permission` 宣言が無いと検査エラーに
なります。サーバー内だけの操作には `guild_only` も必要です
（メンバー参加などのサーバー内イベントでは不要です）。

| 操作 | 必要な宣言 |
|---|---|
| `kick` | `permission kick_members` |
| `ban` / `unban` | `permission ban_members` |
| `timeout` / `remove_timeout` | `permission moderate_members` |
| `add_role` / `remove_role` / `delete_role` / `create_role` | `permission manage_roles` |
| `delete_channel` / `create_channel` / `rename_channel` / `set_topic` | `permission manage_channels` |
| `pin` / `unpin` / `delete_message` / `clear_reactions` | `permission manage_messages` |
| `set_nickname` / `clear_nickname` | `permission manage_nicknames` |
| `edit_role` | `permission manage_roles` |
| `edit_channel` | `permission manage_channels` |
| `set_channel_overwrite` / `clear_channel_overwrite` | `permission manage_roles` |
| `create_invite` | `permission create_instant_invite` |
| `delete_invite` | `permission manage_guild` |
| `create_webhook` / `list_webhooks` / `edit_webhook` / `delete_webhook` | `permission manage_webhooks` |

- コマンドの `permission` は、実行者の必須権限にもなります。
  実接続では Discord の default_permissions に反映され、
  権限の無い人にはコマンドが見えません。Bot自身の権限も
  実行時に確認し、足りなければ案内を返します。
- 実行者には要求せずBot側の権限だけを必須にしたい場合は
  `bot_permission` を使います（第15段階）。コマンドは全員に
  見え、Botに権限が無ければ案内を返して実行しません。
  危険な操作は `permission` / `bot_permission` のどちらかの
  宣言が無いと従来どおり検査エラーです。
- `permission administrator` は全部入りですが、強すぎるため
  警告します。必要な権限だけを宣言してください。
- `guild_only` のコマンドは DM では使えません。

### 管理操作

```saba
kick member reason "規約違反"
ban member delete_days 1 reason "規約違反"
unban user reason "反省"
timeout member minutes 10 reason "荒らし"
timeout member hours 2
timeout member days 1
remove_timeout member
add_role member role
remove_role member role
delete_role role reason "整理"
delete_channel channel reason "整理"
rename_channel channel "新しい名前"
set_topic channel "話題"
pin message
unpin message
delete_message message
add_reaction message "👍"
remove_reaction message "👍"
clear_reactions message
send_dm member "秘密の連絡"
```

- `timeout` は1分〜28日。`minutes` / `hours` / `days` の
  どれか1つを書きます。
- `ban` の `delete_days` は0〜7の整数です。
- `reason` は512文字以内で、監査ログに残ります。

### 検索と作成

```saba
let channel = guild.channel("ようこそ")
let role = guild.role("member")
let member = guild.member("100000000000000001")
let found = find_channel(guild, "雑談")
if channel exists {
  send channel "こんにちは"
}
if member.has_role(role) {
  log "すでに付いています"
}
let created_role = create_role("新しい役職", "#5865F2")
let created_channel = create_channel("雑談2")
let voice = create_channel("通話", "voice")
```

- 見つからない対象は `none` になります。`exists` と
  `== none` で分岐してください。`none` のプロパティを
  読むと日本語エラーになります。
- `create_role` / `create_channel` にも権限宣言が必要です。

## 保存と定時実行（第4段階）

サンプルは `examples/points.saba` です。

### store（保存領域）

再起動しても残る値を、範囲ごとに宣言します。

```saba
store member {
  points: number default 0
  rank: string default "見習い"
}

store guild {
  greetings: number default 0
}

store global {
  runs: number default 0
}

on message {
  if message.content contains "おはよう" {
    guild_store.greetings += 1
    member_store.points += 1
    reply "ポイントは {member_store.points} です"
  }
}

command reset_points {
  description "自分のポイントを初期化します"
  reset member_store.points
  reply ephemeral "初期化しました"
}
```

- 範囲は3つです。
  - `member_store`: メンバーごと。サーバーが違えば別の値になります。
    対象は実行している人です（参加イベントでは参加者）。
  - `guild_store`: サーバーごと。DMでは使えません（エラーになります）。
  - `global_store`: Bot全体で1つ。`on ready` でも使えます。
- 項目の型は `string` / `number` / `boolean` で、`default` が必須です。
  まだ保存されていない項目は `default` の値を返します。
  `reset 項目` で `default` の状態へ戻ります。
- 代入は `=`、`+=`、`-=` が使えます。型が合わない代入や、
  宣言していない項目の読み書きは検査エラーになります。
- 他のメンバーの保存領域は `member_store_for(member)` で取れます。
  サーバー指定は `guild_store_for(guild)` です。

```saba
let target = member_store_for(member)
target.points += 5
```

- 保存先は SQLite ファイルです。実接続では既定で `.saba` ファイルの隣
  （例: `bot.saba` なら `bot.store.db`）に作ります。
  `--store パス` か環境変数 `SABA_STORE_PATH` で変えられます。
- dry-run では既定でメモリ内だけに保存し、ファイルを作りません。
  `--store パス` を付けたときだけ永続化します。
- 文字列は4000文字までです。トークンなどの秘密情報は
  store へ保存しないでください。

#### 共有store（複数Botで同じ値を指す）

複数のBot（複数プロセス）でポイントなどを共有する場合は、
項目に `shared` と書きます。宣言全体を共有する場合は
`store shared member` のように書きます。サンプルは
`examples/shared-points.saba` です。

```saba
# 💡 points だけ他Botと共有し、memo はこのBot専用のまま
store member {
  points: number default 0 shared
  memo: string default ""
}

# 💡 宣言全体を共有する形
store shared guild {
  total_earned: number default 0
}
```

- 共有は明示opt-inです。`shared` と書いた項目だけが共有用の
  SQLite ファイルへ入り、それ以外（リマインダーを含む）は
  従来どおりBot専用の保存先へ入ります。履歴は
  `history shared 名前` と書いた場合だけ共有側へ入ります
  （後述）。既存の `.saba` の意味と既定の保存先は変わりません。
- 共有するBot全員に、同じファイルを渡してください。
  `saba run --shared-store /var/lib/sabalang/shared.db bot.saba`
  か、環境変数 `SABA_SHARED_STORE_PATH` で指定します。
  `shared` の項目があるのに保存先が未指定だと、黙ってBot専用
  ファイルへ入れることはせず、起動エラーになります。
  `saba doctor` でも指定漏れを確認できます。
- 同じ名前（範囲と項目名）の共有項目は、どのBotから見ても
  同じデータを指します。片方のBotにしか無い共有項目があっても
  構いませんが、同じ項目の型と `default` がBot同士で違うと
  起動時にエラーになります（定義をそろえてください）。
- 競合対策として、共有ファイルは WAL モード＋
  `busy_timeout` で開き、書き込みは `BEGIN IMMEDIATE` の
  取引で行います。`+=` / `-=` は現在値の読み取りから保存までを
  取引内で完結させるので、複数Botが同時にポイントを加減しても
  値が消えたり壊れたりしません。競合が続く場合は少し待って
  再試行し、それでも書けなければ日本語エラーになります。
- 共有ファイルの権限は可能な範囲で `600` にします。共有する
  Bot同士は同じOS利用者で動かす前提です。秘密情報は共有store
  へも保存しないでください。
- dry-run / `saba test` では既定でメモリ内共有です。
  `--shared-store パス` を付けたときだけ実際のファイルへ
  永続化します。偽Discordでは、同じ `shared_store=MemoryStore()`
  か同じ `shared_store_path="..."` を複数の `FakeDiscord` へ
  渡すと、Bot間連携を再現できます。

### schedule（定時実行）

```saba
schedule morning {
  daily at "07:00" timezone "Asia/Tokyo"
  let channel = guild.channel("general")
  if channel exists {
    send channel "おはようございます"
  }
}

schedule heartbeat {
  every 30 minutes
  global
  global_store.runs += 1
  log "稼働確認 {global_store.runs} 回目"
}
```

- `daily at "HH:MM"` は毎日その時刻に実行します。
  `timezone` の既定は `"Asia/Tokyo"` です。
- `every 数値 単位` は間隔実行です。単位は `minutes` / `hours` /
  `days`（`seconds` も書けますが、間隔は1分〜7日に限ります）。
- 既定では、参加中のサーバーごとに1回ずつ実行され、
  `guild` と `guild_store` が使えます。`global` と書くと
  全体で1回だけ実行され、`guild` は使えません。
  `per guild` と明示することもできます。
- `reply` は使えません。`send` でチャンネルへ送ってください。
  危険な操作には `permission` 宣言が必要です（サーバーごとの
  実行では `guild_only` は不要です）。
- Botが止まっていた間に過ぎた分は、再実行しません。
  起動後の次回から数えます。

## 運用まわり（第5段階）

### saba new（プロジェクト作成）

```bash
saba new mybot
saba new mybot --template greeting
saba run --dry-run examples/commands.saba --command "config set" --option fruit=banana
saba run --dry-run examples/commands.saba --command "config find" --autocomplete query=ap
saba run --dry-run examples/commands.saba --context-user プロフィール
saba run --dry-run examples/commands.saba --message "!echo こんにちは"
saba run --dry-run examples/messages.saba --command vote
saba run --dry-run examples/messages.saba --command pick --select target_user=100000000000000009
saba run --dry-run examples/messages.saba --command apply --modal application --field assignee=100000000000000009 --field screenshot=a.png
saba sync --dry-run examples/commands.saba
saba sync bot.saba
saba new mybot --template points
```

`mybot/` の中に `bot.saba`、`bot.test.json`、README、
`.env.example`、`.gitignore`、`Dockerfile`、
`docker-compose.yml`、`deploy/sabalang.service`（systemd例）を
作ります。テンプレートは `minimal`（既定）/ `greeting` /
`points` です。空でないフォルダへは、既定では書きません。
生成ファイルを上書きする場合だけ `--force` を付けます。
トークンの値は生成しません。

Docker では `.env.example` を `.env` へコピーして
`DISCORD_TOKEN` を入れ、`docker compose up -d --build` で
起動します（`restart: unless-stopped`、store は `./data` へ
保存）。systemd 例は `Restart=on-failure` で、パスと利用者を
環境に合わせて直してから使ってください。

### saba test（動作確認）

```bash
saba test .
saba test examples/ping.saba
saba test examples
```

実Discordへ接続せず、偽Discordで各 `.saba` の検査、
`ready`、`message`（「おはよう」）、全コマンド（サブコマンド、
コンテキストメニュー、プレフィックス、オートコンプリート含む。
型に合った仮のオプション付き）、全 schedule を流します。
ケース名は `command:config set`、`context_user:プロフィール`、
`prefix:echo`、`autocomplete:config find:query` の形です。1件でも失敗
すると終了コードは1です。隣に `<名前>.test.json` があると、
ケース名ごとの期待文字列（部分一致）も確認します。

```json
{
  "expect": {
    "command:ping": ["pong"],
    "message": ["おはようございます"]
  }
}
```

### saba doctor（環境診断）

```bash
saba doctor bot.saba
saba run --dry-run examples/voice.saba --command join
saba run --dry-run examples/voice.saba --command join --finish-playback
```

接続せずに、Python と discord.py の有無、Botファイルの検査、
`DISCORD_TOKEN` の有無（値は表示しません）、特権intentの
ポータル有効化、store 保存先の書き込み可否と権限、`.env` の
取り扱いを確認します。エラーがあると終了コードは1、警告だけ
なら0です。

### エラー通知と再接続

実接続で実行時エラーが起きると、標準エラーへ
`エラー（場所）: 内容` の形で出し、コマンドや部品の利用者には
詳細を出さず「エラーが発生しました。」だけを返します。
環境変数 `SABA_ERROR_CHANNEL_ID` にチャンネルID（数字だけ）を
設定すると、そのチャンネルへも通知します。メンションは無効で、
同じエラーの通知は60秒に1回までへ抑えます。通知先へ送れない
場合は、その旨と権限の確認方法を標準エラーへ出します。

接続が切れたときは、discord.py が自動で再接続を試みることと、
長時間戻らない場合の確認先（ネットワーク、トークン、
ポータルのintent設定）を案内します。再接続できたら回数を
知らせ、定時実行の取りこぼしは再実行せず次回から数えます。
ログイン失敗や特権intent未有効化で起動できない場合も、
日本語で対処方法を出して終了します。

## 音声（第6段階）

サンプルは `examples/voice.saba` です。VCへ参加して、
音声ファイルの再生と読み上げができます。再生はサーバーごとに
キューで順番に流れます。

```saba
command join {
  description "あなたのいるVCへ参加します"
  permission connect
  guild_only
  if author.voice_channel exists {
    join_voice author.voice_channel
    reply ephemeral "{voice.channel.name} に参加しました"
  } else {
    reply ephemeral "先にVCへ入ってから実行してください"
  }
}

command chime {
  description "チャイムを再生します"
  permission speak
  guild_only
  play "audio/chime.mp3" volume 0.8
  reply ephemeral "再生します"
}

command say {
  description "文章を読み上げます"
  permission speak
  guild_only
  option text: string {
    description "読み上げる文章"
    required
  }
  speak text rate 1.0
  reply ephemeral "読み上げます"
}
```

### 音声操作

```saba
join_voice author.voice_channel
leave_voice
play "audio/chime.mp3"
play "audio/loop.ogg" loop volume 0.5
speak "こんにちは"
speak text speaker 3 rate 1.1 volume 1
pause_playback
resume_playback
stop_playback
start_video "video/clip.mp4"
start_video "video/loop.mp4" loop
stop_video
```

- `join_voice` / `leave_voice` には `permission connect`、
  `play` / `speak` には `permission speak`、
  `start_video` には `permission stream` の宣言が必要です。
  どれもサーバー内だけの操作なので `guild_only` も必要です
  （サーバー内イベントでは不要です）。bot 宣言の intents には
  `guild_voice_states` が必要です。
- 参加先は `member.voice_channel`（その人が今いるVC）か、
  `voice_channel` 型のオプションで指定します。別のVCを指定すると
  移動します。参加時は音声を受け取らない `self_deaf` で入ります。
- `play` / `speak` は、参加していないと日本語エラーになります。
  再生中に実行するとキューへ入り、順番に流れます
  （キューは20件まで）。`pause_playback` / `resume_playback` /
  `stop_playback` は、再生していないときは何もしません。
  `stop_playback` はキューも空にします。`leave_voice` は
  再生とキューを止めて退出します。
- `volume` は0〜2（既定1）。`loop` を付けた `play` は
  繰り返し再生します（`stop_playback` / `leave_voice` で止まります）。
- 状態は `voice.connected`、`voice.playing`、`voice.paused`、
  `voice.channel`、`voice.queue_count`、`voice.current`、
  `voice.streaming`、`voice.stream` で読めます。
- `start_video` はBotフォルダ内の動画ファイル
  （mp4、mov、webm、mkv）だけを通常VCのカメラ映像として
  送ります。URL・絶対パス・`..` はエラーです。映像送信は
  Rust単体版サイドカー（`saba-rust voice-sidecar`）だけが
  実装し、Python版・Go版では明示エラーになります。
  Go Live専用の画面共有ストリームは対象外です。
- 1件の再生が終わると `on playback_end` が呼ばれ、
  `track.title` と `track.kind`（`play` / `speak`）が使えます。
  `stop_playback` / `leave_voice` で止めた分では呼ばれません。

### 再生ファイル

`play` は、Botフォルダ（`.saba` ファイルの隣）の中の
音声ファイルだけを再生します。相対パスで指定してください
（例: `audio/chime.mp3`）。URL、絶対パス、`..` を含むパスは
検査・実行時にエラーになります。使える拡張子は mp3、wav、ogg、
opus、m4a、flac、webm です。置き場所は環境変数
`SABA_AUDIO_DIR` でも変えられます。実接続には `ffmpeg` と
PyNaCl と davey（どちらも `pip install 'sabalang[discord]'`
に含まれます）が必要です。discord.py 2.7.1 では davey が無いと
VCへ参加できません。
足りない場合は日本語で案内します。`saba doctor` でも確認できます。

### 読み上げ連携（speak）

`speak` は、外部の読み上げエンジンで合成してから再生します。
エンジンは環境変数で選びます（値は表示しません）。

VOICEVOX互換エンジン:

```bash
SABA_TTS_URL="http://127.0.0.1:50021" DISCORD_TOKEN="..." saba run bot.saba
saba run --watch bot.saba
saba run --log-level warn --log-format json bot.saba
saba check examples/operations.saba
saba test examples/operations.saba
```

- 話者は `speak text speaker 3` のように指定でき、省略時は
  環境変数 `SABA_TTS_SPEAKER`（既定1）を使います。
- `rate` は0.5〜2（既定1）で、エンジンの速度へ反映します。

外部コマンド:

```bash
SABA_TTS_COMMAND="my-tts --text {text} --out {output} --speaker {speaker}" saba run bot.saba
```

- `{text}`、`{output}`、`{speaker}`、`{rate}` を置き換えます。
  `{output}` は必須です。シェルは使わず、文章は1つの引数として
  渡すため、文章の中身でコマンドが変わることはありません。

どちらも未設定のまま `speak` を実行すると、設定方法を
日本語エラーで案内します。読み上げる文章は200文字までで、
長い文章は省略して読みます。メンションやURLはそのまま読まず、
「メンション」「リンク」と読み替えます。

メッセージの読み上げは、参加中だけ行う形がおすすめです。

```saba
on message {
  permission speak
  guild_only
  if message.author.bot {
    stop
  }
  if voice.connected {
    speak message.content
  }
}
```


### 他言語実行系と音声サイドカー

音声操作は全7言語実行系（Python・Node.js・TypeScript・Go・
C#・Java・Rust）で同じ意味論です。dry-runでは正規アクション
（フィールド順・既定値・エラー文を `VOICE_SIDECAR.md` で固定）を
記録し、voice状態の遷移もそろいます。実接続では、Python実行系は
ネイティブに処理し、他言語実行系は共通の音声サイドカーへ委譲します。
サイドカー実装はPython版（DAVEはdiscord.py＋davey）・
Go単体版（DAVE・映像は未実装で明示エラー503。Rust単体版か
Python版への案内付き）・Rust単体版（DAVEコア＋音声
トランスポート配線済み、通常VC映像も対応。実Discordとの
相互運用・表示は未確認）の3つで、同じHTTP JSON仕様です。

```bash
# 💡 サイドカーはBot1体につき1プロセス。トークンは環境変数だけから読む
SABA_VOICE_SIDECAR_TOKEN="..." DISCORD_TOKEN="..." saba voice-sidecar
# 💡 実行系側にも同じトークンを渡す（接続先の既定は http://127.0.0.1:8791）
SABA_VOICE_SIDECAR_TOKEN="..." node runtimes/node/saba-vm.mjs bot.ir.json
```

サイドカーはlocalhost限定・bearerトークン必須で、操作名
ホワイトリスト、サーバー/チャンネル検証、録音の二重opt-in
（bot宣言と `SABA_VOICE_RECORDING_ENABLED=1`）を再検査します。
再生・録音ファイルは `SABA_AUDIO_DIR` の共有フォルダ基準の
相対パスです。仕様の正本は `VOICE_SIDECAR.md` です。
実Discord接続での目視確認は未実施です。

## 乱数・リスト・関数・集計・履歴（第7段階）

ゲーム系Botで必要になる共通処理を言語側へ入れました。
サンプルは `examples/games.saba` です。

### 乱数とリスト

```saba
let roll = random_int(1, 6)
let result = choice(["大吉", "吉", "凶"])
if chance(0.05) {
  reply "激レアです"
}
let items = [3, 1, 2]
append(items, 4)
for item in items {
  log "{item}"
}
reply "{count(items)}件、合計{sum(items)}、{join(items, \"-\")}"
```

- 乱数: `random_int(min, max)`（両端含む）、
  `random_number()` / `random_number(min, max)`、
  `chance(割合)`（0〜1）、`choice(list)`（別名 `random_choice`）、
  `shuffle(list)`（元のリストは変えない）
- リスト: `[1, 2, 3]`、添字 `items[0]`（負の添字は後ろから）、
  `count`、`append` / `push`、`join(list, 区切り)`、
  `first` / `last`（空なら `none`）、`sum`
- レコード: `{game: "dice", delta: 10}`、`record.game`、
  `keys(record)`。文字列補間の中でも使えます
- 繰り返し: `for item in list { ... }`（文字列も1文字ずつ）、
  `break` / `continue`。上限は10000件です

### 関数

```saba
fn record(game: string, delta: number) {
  member_store.points += delta
  append_record("game_logs", member, {game: game, delta: delta})
  return member_store.points
}
```

- `fn 名前(引数: 型) { ... }` と `return 値`。再帰も使えます
  （呼び出しの深さに上限があります）
- 関数は文脈変数（member、guild、channel など）と store だけを見て、
  呼び出し元の局所変数は見ません
- 危険な操作を関数内で使う場合は、関数にも `permission` 宣言が
  必要で、呼び出し側にも同じ宣言が求められます
- 組み込みと同じ名前の関数は作れません

### store の列挙・集計とランキング

```saba
for row in top_members("points", 10) {
  log "{row.rank}位 {row.name}: {row.value}pt"
}
```

- `top_members(項目名, 件数)`: 同じサーバーの member store を
  数値の大きい順に返します（同点はID順、1〜100件）。
  各行は `rank` / `member_id` / `name` / `mention` / `value` /
  `member` を持ちます。サーバー内だけで使えます
- `store_entries(範囲, 項目名)`、`store_count(範囲, 項目名)`、
  `store_sum(範囲, 項目名)`: 範囲は `"guild"` / `"member"` /
  `"global"`。member は同じサーバーの分だけを数えます

### 履歴

```saba
history game_logs {
  limit 10000
}

append_record("game_logs", member, {game: "dice", delta: 10})
for entry in recent_records("game_logs", 20, member) {
  log "{entry.game}: {entry.delta}pt"
}
log "全{count_records(\"game_logs\", member)}件"
```

- `history 名前 { limit 件数 }` で宣言します。保持上限を超えた
  古いレコードは自動で消えます
- `append_record(履歴名, メンバー, レコード)` で追加します。
  `id` / `guild_id` / `member_id` / `created_at` は自動で付きます。
  メンバーに `none` を渡すとサーバー全体の記録になります
- `recent_records(履歴名, 件数, メンバー)` は新しい順に返します
  （メンバー省略時はサーバー全体）。`count_records` は件数です
- 履歴は store と同じ保存先（メモリ / SQLite）へ入ります。
  サーバーをまたいで漏れません
- `history shared 名前 { limit 件数 }` と書くと、その履歴だけが
  共有storeへ入り、複数Botで同じ履歴を指します（第18段階）。
  `history 名前 shared { ... }` や中へ `shared` と書く形も
  使えます。`limit` は共有するBot同士でそろえてください
  （違うと起動時にエラーになります）。共有先の指定は
  共有storeと同じ `--shared-store` /
  `SABA_SHARED_STORE_PATH` で、未指定のまま実接続すると
  起動エラーになります

コマンド名にはハイフンも使えます（例: `command game-logs { ... }`）。

## メッセージ・Embed・部品・モーダル（第9段階）

対応範囲表の「2. メッセージ」「3. Embed」「4. 部品」
「5. モーダル」への対応です。サンプルは
`examples/messages.saba` です。

### defer / followup / typing

時間のかかるコマンドでは、まず `defer` で応答を保留し、
終わってから `followup` で送れます。`defer` は最初の応答として
1回だけ、`followup` は `defer` か `reply` の後だけ使えます
（`command`、`on button`、`on select`、`on modal`、関数の中）。

```saba
command slow {
  description "遅い処理"
  defer thinking
  typing channel
  followup "完了しました"
  followup ephemeral "補足です"
}
```

- `defer ephemeral` / `defer thinking` / `defer ephemeral thinking`
- `typing`（文脈のチャンネル）/ `typing channel` で
  タイピング表示を出します。
- モーダルは最初の応答として開く必要があるため、`defer` や
  `reply` の後に `show_modal` は書けません（実行時エラー）。

### メッセージの編集・削除・履歴・一括削除

```saba
edit_message message "新しい本文"
delete_message message delay 5
purge_messages channel limit 50 from member contains "spam" reason "掃除"
```

- `edit_message 対象 "本文"` とブロック形式
  （`edit_message 対象 { ... }`）が使えます。
- `delete_message` の `delay` は0〜3600秒です。
- 一括削除は上限 `limit` が必須で、1〜100です。`limit` は
  走査件数の上限でもあります（新しい順に最大 `limit` 件を見て、
  条件に合うものを消します）。ピン留めは安全側として残します。
  修飾は `from`（メンバー）、`contains`（本文の部分一致、
  `message_content` intent 必須）、`reason`、`before` / `after`
  （メッセージ）です。`permission manage_messages` が必要です。
- 履歴取得は組み込み関数です。いずれも
  `permission read_message_history` が必要で、件数は1〜100です。

```saba
let one = fetch_message(channel, "123456789012345678")
let recent = fetch_messages(channel, 5)
let filtered = fetch_messages(channel, 5, {from: member, before: one})
let found = search_messages(channel, "キーワード", 10)
let deleted = purge_messages(channel, 10, {contains: "spam"})
```

`fetch_messages` / `search_messages` は新しい順に返します。
`from` / `contains` で絞る場合は、新しい順に最大200件を
走査してから絞ります。`search_messages` には
`message_content` intent も必要です。見つからない
`fetch_message` は `none` になります。

メッセージのプロパティも増えました: `id`、`content`、
`clean_content`、`author`、`channel`、`guild`、`pinned`、
`jump_url`、`created_at`、`edited_at`、`edited`、`reference`、
`reference_id`、`attachments` / `attachment_count`、`embeds` /
`embed_count`、`reactions` / `reaction_count`、`mentions` /
`mention_count`、`role_mentions`、`channel_mentions`、
`mention_everyone`、`type`、`system`、`tts`、`webhook_id`、
`poll`。`content` と `clean_content` には `message_content`
intent が必要です。

`message.embeds` の各件は、送信時の `embed` と同じ名前で読める
レコードです。`dict_get(emb, "title", "")` の形で、`title`、
`description`、`url`、`type`、`color`（`#RRGGBB`）、`timestamp`、
`footer` / `footer_icon`、`author` / `author_url` / `author_icon`、
`thumbnail` / `image`（大きさは `thumbnail_width` 等）、`video`、
`provider` / `provider_url`、`fields` / `field_count` が読めます。
`fields` の各件は `name` / `value` / `inline` のレコードです。
無い項目は空文字・0・空リストで返るため、存在確認は要りません。
削除・編集・一括削除のログや、埋め込みの中身を確かめる用途に
使えます。全7言語の実行系で同じ名前・同じ形です（ただし
Python以外は現時点でメッセージ受信とコンテキストメニュー対象
での取得が中心で、削除・編集イベント自体の対応範囲は
実行系ごとに異なります）。

### メンション個別許可と返信参照

既定では `@everyone`、`@here`、ロールメンションは無効化され、
実接続でもメンションは通知されません。必要なときだけ、
送信ごとに明示的に許可します。

```saba
reply "{member.mention} さんへ" allow_mention member
send channel "@everyone お知らせ" allow_mentions everyone
reply "返しました" reply_to message allow_mentions replied_user
```

- `allow_mentions users, roles` のように種別で許可できます。
  種別は `users` / `roles` / `everyone` / `replied_user` です。
- `allow_mention 対象` は、そのメンバー／ロールだけを許可します。
- ブロック形式の中にも `allow_mentions`、`allow_mention`、
  `reply_to`、`silent` を書けます。
- `silent` を付けると通知なしで送れます（Discordの
  サイレント送信）。メンションは表示されますが、通知音や
  プッシュ通知は届きません。単文の後ろにもブロック形式の
  中にも書けます。既定は従来どおり通知ありです。
  `edit_message` / `update` には書けません。

```saba
send channel "{role.mention} 担当のみなさんへ" allow_mention role silent
reply {
  content "静かなお知らせです"
  silent
}
```

- `reply_to メッセージ` は返信参照を付けます。`send` と、
  メッセージ文脈の `reply` / `send_dm` でだけ使えます。
  コマンドや部品の `reply`、`followup`、`update`、
  `edit_message` には書けません。

### 投票

```saba
command vote {
  description "投票"
  permission send_polls
  guild_only
  reply {
    content "投票です"
    poll {
      question "どちらがよいですか"
      answer "A案" emoji "🅰️"
      answer "B案"
      duration 2 days
      multiple
    }
  }
}
```

- `permission send_polls` が必要です。質問は1〜300文字、
  回答は2〜10件で各1〜55文字、期間は1〜768時間
  （`duration 数値 hours|days` か `duration_hours 数値`）です。
- `poll` は `reply` / `followup` / `send` / `send_dm` でだけ
  使え、Embed・ページ送り・ボタン・選択メニューとは
  併用できません。ephemeral な返信にも付けられません。
- 終了は管理操作 `end_poll message`
  （`permission manage_messages` 必須）です。
- `message.poll` から `question`、`answers`、`answer_count`、
  `total_votes`、`multiple`、`expires_at`、`finalized`、
  `victor` を読めます。

### Embed の拡張と複数Embed

`embed` ブロックを複数書くと、複数Embedとして送れます
（合計6000文字まで）。`url`、`author`（`url` / `icon` 修飾）、
`thumbnail`、`image`、`footer` の `icon`、`timestamp`
（`now` か ISO 8601 文字列）も書けます。URL は `https://`、
`http://`、`attachment://` で始まるものだけ受け付けます。

```saba
reply {
  content "お知らせ"
  embed {
    title "題名"
    url "https://example.com"
    author "作者" url "https://example.com" icon "https://example.com/icon.png"
    thumbnail "https://example.com/thumb.png"
    image "https://example.com/image.png"
    footer "脚注" icon "https://example.com/footer.png"
    timestamp now
  }
  embed {
    title "補足"
  }
}
```

### 対象選択メニュー

文字列選択に加えて、ユーザー／ロール／チャンネル／
mentionable の選択メニューが書けます。placeholder は
文字列で書きます。

```saba
select user target "対象を選んでください" {
  min_values 1
  max_values 3
  default member
}
select channel destination "送信先" {
  channel_types text, news
}
```

- 種類は `user` / `role` / `channel` / `mentionable` です。
  `channel_types` はチャンネル選択だけで、`text`、`voice`、
  `category`、`news`、`stage_voice`、`forum`、`media`、
  `public_thread`、`private_thread`、`news_thread` から選びます。
- `default 対象` で初期選択を付けられます（永続部品には
  付けられません）。文字列選択では `option ... default` か
  ブロック内の `default "値"` / `default ["値", ...]` です。
- ハンドラでは従来の `selected`（文字列）に加えて、
  `selected_count`、`selected_items`（対象のリスト）、
  `selected_ids`（IDのリスト）が使えます。

### Components V2 レイアウト

`layout` ブロックで、コンテナ・テキスト・区切り・セクション・
ギャラリー・アクション行を組み立てられます。

```saba
reply {
  layout {
    container color "#5865F2" spoiler {
      text "# 見出し"
      separator large
      section {
        text "説明"
        thumbnail "https://example.com/thumb.png" description "画像"
      }
      gallery {
        image "https://example.com/a.png" description "A"
      }
      action_row {
        buttons {
          button yes "はい" style success
        }
      }
      action_row {
        select user target "対象" {
        }
      }
    }
  }
}
```

- Discord の仕様どおり、`layout` は本文・Embed・ページ送り・
  投票とは併用できません。ボタンと選択メニューは
  `action_row` の中へ書きます。
- `separator` は `hidden` / `small` / `large`、`section` の
  テキストは1〜3件でアクセサリ（`thumbnail` か単独 `button`）
  が必須、`gallery` の画像は1〜10件です。部品は合計40件、
  固定テキストは合計4000文字までです。
- 永続部品を含む `layout` は、再起動後に復元するため、
  テキスト・画像URL・色を固定の文字列／値にしてください。

### モーダルの拡張

フィールドに `type` を書くと、選択メニューや
ファイルアップロードも置けます。`description`（100文字以内）
も書けます。

```saba
modal application {
  title "申請"
  field name {
    label "名前"
    description "表示名を書いてください"
    default "{member.display_name}"
  }
  field category {
    label "分類"
    type select
    required
    option "bug" "不具合"
    option "feature" "要望" default
  }
  field assignee {
    label "担当"
    type user_select
    required
  }
  field screenshot {
    label "画像"
    type file_upload
    required
    max_size 1048576
    extensions png, jpg
  }
}

command apply {
  description "申請"
  show_modal application with {name: member.display_name}
}
```

- `type` は `text`（既定）/ `select` / `user_select` /
  `role_select` / `channel_select` / `mentionable_select` /
  `file_upload` です。選択系は `min_values` / `max_values`、
  `channel_select` は `channel_types` も書けます。
- 初期値は、宣言側の `default`（固定文字列、補間入り文字列、
  式のいずれも可）で動的に決められます。表示時に
  `show_modal ID with {フィールド名: 値}` と書くと、
  そちらが優先されます。コマンドオプションの値で初期値を
  決めたい場合は `with` 側で渡してください。
- 送信値の型は、`text` が文字列、選択系・ファイルは
  `max_values` が1なら単体、それ以外はリストです。
  テキスト以外は常に `{フィールド名}_values` というリストも
  使えます。未選択の単体は、選択系では空文字列、
  `file_upload` では `none` です。
- `file_upload` は1〜10件まで、`max_size` は
  1〜25,000,000バイト、`extensions` で拡張子を絞れます。
  保存する場合は `download_attachment` を使います。
  実行はしません。初期値は付けられません。

## イベント・メンバー・ロール・チャンネル（第10段階）

対応範囲表の「6. イベント」「7. メンバー・ユーザー」
「8. ロール」「9. チャンネル」への対応です。
サンプルは `examples/community.saba` です。
生Gatewayイベントは抽象化を壊すため意図的に対応しません。

### 追加イベントと必須intent

| イベント | 必須intent |
|---|---|
| `message_bulk_delete` | `guild_messages` |
| `thread_create` / `thread_delete` / `thread_update` | `guilds` |
| `thread_member_join` / `thread_member_leave` | `guild_members` |
| `invite_create` / `invite_delete` | `guild_invites` |
| `emoji_update` / `sticker_update` | `guild_emojis_and_stickers` |
| `presence_update` | `guild_presences`（特権） |
| `typing_start` | `guild_typing` |
| `webhook_update` | `guild_webhooks` |
| `scheduled_event_create` / `update` / `delete` / `start` / `end` | `guild_scheduled_events` |
| `automod_rule_create` / `update` / `delete` | `auto_moderation_configuration` |
| `automod_execution` | `auto_moderation_execution` |
| `audit_log_create` | `guild_moderation` |
| `disconnect` / `reconnect` | なし |

```saba
on message_bulk_delete {
  log "{channel.name} で {message_count} 件が一括削除されました"
}

on presence_update {
  log "{member.display_name} さん: {before.status} → {after.status}"
}

on scheduled_event_start {
  log "イベント {event.name} が始まりました"
}

on disconnect {
  log "切断されました（{disconnect_count}回目）"
}
```

- スケジュールイベントの `start` / `end` は、更新で状態が
  `active` / `completed`・`canceled` へ変わったときに
  `update` とあわせて流れます。
- `on disconnect` の中では送信できません（接続が切れているため）。
  `log` と store への記録だけにしてください。検査で止めます。
- 対象のプロパティ: `thread.parent` / `thread.archived` /
  `thread.locked` / `thread.member_count`、`invite.code` /
  `invite.url` / `invite.inviter` / `invite.uses`、
  `emoji.mention` / `emoji.url`、`sticker.format` / `sticker.url`、
  `event.start_at` / `event.status` / `event.user_count`、
  `rule.trigger_type` / `rule.actions`、
  `execution.matched_keyword` / `execution.action_type`、
  `entry.action` / `entry.target_id` / `entry.reason` など。

### メンバー

```saba
command profile {
  description "プロフィールを表示します"
  guild_only
  reply ephemeral "{member.display_name} / 参加日 {member.joined_at} / ロール {join(member.role_names, \", \")} / {member.avatar_url}"
}

command nickname {
  description "ニックネームを変更します"
  permission manage_nicknames
  guild_only
  set_nickname member "新しい名前" reason "変更"
  reply ephemeral "変更しました"
}
```

- プロパティ拡充: `avatar_url`、`created_at`、`joined_at`、
  `nickname` / `nick`、`global_name`、`roles` / `role_count` /
  `role_names`、`color`、`guild`、`pending`、`premium_since`、
  `timed_out_until`。プレゼンス参照 `status` / `activity` /
  `activities` / `presence` / `is_on_mobile` には特権intent
  `guild_presences` が必要です（無いと検査エラー）。
- ニックネームは32文字以内、空文字（`clear_nickname`）で
  元に戻ります。`permission manage_nicknames` が必須です。
- 検索・一覧: `find_member(guild, 名前かID)`（キャッシュ内）、
  `fetch_member(guild, ID)`、`search_members(guild, キーワード, 件数)`
  （1〜100）、`list_members(guild, 件数)`（1〜1000）。
  fetch / search / list には特権intent `guild_members` が必要です。
  件数は必須で、上限を超えると検査エラーになります。
- DMチャンネル: `let dm = create_dm(member)` の後、
  `send dm "..."` で送れます（`open_dm` も同じ）。
  既存の `send_dm` もそのまま使えます。

### Bot自身のプレゼンス

bot宣言で初期値を書くか、`set_presence` 文で変更します。

```saba
bot "mybot" {
  intents guilds
  presence online playing "SabaLang"
}

command status {
  description "プレゼンスを変更します"
  set_presence idle watching "サーバー"
  reply ephemeral "{bot.status} / {bot.activity}"
}
```

- 状態は `online` / `idle` / `dnd` / `invisible` / `offline`。
- アクティビティは `playing` / `streaming` / `listening` /
  `watching` / `competing` / `custom` / `none`。
  文章は128文字以内、`streaming` には https の
  `url "..."` が必要です。
- 定時実行（schedule）と組み合わせれば、定期的な切り替えも
  できます。現在の値は `bot.status` / `bot.activity` で読めます。

### ロール

```saba
edit_role role name "メンバー" color "#5865F2" position 5 hoist true mentionable true permissions view_channel, send_messages reason "整理"
rename_role role "新しい名前"
set_role_color role "#57F287"
set_role_position role 3
let holders = role_members(role)
```

- `edit_role` は名前・色・位置・hoist・mentionable・権限を
  まとめて変更します。変更項目が1つ以上必要です。
  `permission manage_roles` と `guild_only` が必須です。
- 権限名は Discord の権限名をそのまま書きます
  （リスト式でも可）。`administrator` を与えるには
  `permission administrator` の宣言も必要です。
- プロパティ拡充: `hoist`、`mentionable`、`created_at`、
  `member_count`、`members`、`permissions`（権限名のリスト）、
  `icon_url`、`unicode_emoji`、`is_default`。
  `role.has_member(member)` も使えます。
- 作成時のオプション: `create_role("名前", "#5865F2", {permissions: ["view_channel"], hoist: true, mentionable: true, position: 3, reason: "理由"})`。
- 検索・一覧: `find_role(guild, 名前かID)`、
  `search_roles(guild, キーワード, 件数)`、`list_roles(guild)`。

### チャンネル

```saba
let category = create_channel("お知らせカテゴリ", "category")
let created = create_channel("お知らせ", "text", {category: category, topic: "話題", slowmode: 5, nsfw: false})
edit_channel created category category position 1 slowmode 10 nsfw true reason "調整"
set_slowmode created 30
set_channel_overwrite created role allow view_channel, send_messages deny mention_everyone reason "権限調整"
clear_channel_overwrite created role
```

- `create_channel` の種類は `text` / `voice` / `category` /
  `news` / `stage_voice` / `forum`。オプションでカテゴリ
  （対象・名前・ID）、トピック、位置、スローモード、NSFW、
  理由を指定できます。
- `edit_channel` は名前・トピック・カテゴリ（`none` で解除）・
  位置・スローモード（0〜21600秒）・NSFWを変更します。
  別名として `set_slowmode` / `set_nsfw` /
  `set_channel_category` / `set_channel_position` も使えます。
- 権限上書きは対象（ロール・メンバー）ごとに
  `allow` / `deny` の権限名を書きます。同じ権限を両方に
  書くとエラーです。現在の上書きは `channel.overwrites`
  （レコードのリスト）で読めます。
- プロパティ拡充: `position`、`category` / `category_id` /
  `parent`、`slowmode_delay`、`nsfw`、`created_at`、`jump_url`、
  `member_count`、`members`、`overwrites`。
  サーバー側も `guild.members` / `roles` / `channels` /
  `categories` / `text_channels` / `voice_channels` / `threads` /
  `emojis` / `stickers` と各種カウントが使えます。
- 検索・一覧: `find_channel(guild, 名前かID)`、
  `guild.category("名前")`、`search_channels(guild, キーワード, 件数)`、
  `list_channels(guild)` / `list_channels(guild, "text")`、
  `list_categories(guild)`。

### 招待リンクとWebhook

```saba
command invite {
  description "招待リンクを作ります"
  permission create_instant_invite
  guild_only
  let invite = create_invite(channel, {max_age: 86400, max_uses: 10, reason: "招待作成"})
  reply ephemeral "招待リンクです: {invite.url}"
}

command notify {
  description "Webhookで通知します"
  permission manage_webhooks
  guild_only
  let webhook = create_webhook(channel, "お知らせ", {reason: "通知用"})
  send_webhook webhook "お知らせです" username "運営"
  reply ephemeral "送信しました"
}
```

- 招待の既定は有効期限1日（`max_age` 86400秒）です。
  `max_age` は0〜604800秒（0は無期限）、`max_uses` は
  0〜100（0は無制限）、`temporary` / `unique` も指定できます。
  `list_invites(guild)` / `list_invites(channel)` と
  `delete_invite invite`（コード文字列でも可）も使えます。
- Webhookは `create_webhook` / `list_webhooks` /
  `edit_webhook webhook name "..."` / `delete_webhook` と、
  `send_webhook`（単文・ブロック形式、`username` /
  `avatar_url` の上書き可）です。メンションは既定で無効です。
- **WebhookのURLとトークンは秘密情報のため、プロパティでも
  ログでも公開しません。** `webhook.name` / `webhook.channel` /
  `webhook.guild` / `webhook.avatar_url` だけ読めます。
  名前に `discord` / `clyde` は含められません。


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

## 保存・定時実行、運用、言語機能（第13段階）

サンプルは `examples/operations.saba`（import 先は
`examples/parts/operations_extra.saba`）です。

### リマインダー（遅延実行）

`reminder` で実行内容を宣言し、`remind` で予約します。
予約は store と同じ SQLite へ永続化され、再起動後も残ります。
期限切れは既定（`reminder_restart fire`）で起動直後に1回だけ
実行し、`reminder_restart skip` では破棄します。実行済みは
先に確定させるため、複数プロセス・シャードで共有しても
二重実行しません。

```saba
bot "reminderbot" {
  intents guilds
  reminder_restart fire
}

reminder water(text: string) {
  send channel "{member.mention} {text}"
}

command remind_demo {
  description "10分後に知らせます"
  remind water("水分補給の時間です") in 10 minutes
  reply "予約しました（未実行 {reminder_count()} 件）"
}
```

- `remind 名前(引数) in 10 minutes` / `after 30 seconds` /
  `at "2026-12-24T09:00:00+09:00"`（1秒〜365日）
- 組み込み: `schedule_reminder(名前, 秒数, 辞書)`、
  `cancel_reminder(ID)`、`list_reminders(件数)`、
  `reminder_count()`
- 引数は永続化できる値だけ（文字列・数値・真偽値・リスト・
  辞書）。上限は全体10,000件、メンバー100件、サーバー1,000件
- 実行文脈は予約時の `guild` / `channel` / `member` を復元します

### シャーディング

```saba
bot "bigbot" {
  intents guilds
  sharding auto
}
```

`sharding auto` は discord.py の自動シャーディング、
`sharding manual count 4 ids 0, 1` は担当シャードの明示です。
環境変数 `SABA_SHARD_COUNT` / `SABA_SHARD_IDS` で上書きできます。
`bot.shard_count` / `bot.shard_ids` で参照できます。
シャード間で共有する store・リマインダーは同じ SQLite を
指してください。intents・シャーディングの変更は再起動が必要です。

### ロギング

`log` にレベルを付けられます。既定は標準エラーへ
`時刻 [レベル] 本文` で出し、トークンらしき値は伏せます。

```saba
bot "logbot" {
  intents guilds
  logging {
    level info
    format text
  }
}

command demo {
  description "demo"
  log "通常"
  log warn "注意"
  log error "失敗"
  reply "ok"
}
```

レベルは `debug` / `info` / `warn` / `error`、形式は
`text` / `json` です。`saba run --log-level warn --log-format json`
と環境変数 `SABA_LOG_LEVEL` / `SABA_LOG_FORMAT` で上書きでき、
`SABA_LOG_FILE` を指定するとローテーション付き
（5MB・3世代）ファイルへも書きます。

### ファイル分割・import・extension・ホットリロード

```saba
import "parts/commands.saba"

bot "splitbot" {
  intents guilds
}
```

- `import` は入口ファイル配下の相対パス・`.saba` だけです。
  URL・絶対パス・フォルダ外・循環はエラーです（最大50ファイル）
- import 先に `bot` 宣言は書けません。宣言は1つの
  プログラムへ合流し、エラーは元のファイル名で出ます
- `extension 名前 { ... }` でコマンド・ハンドラ・関数・
  リマインダーをまとめられます（入れ子は不可）
- `saba run --watch bot.saba` で変更を監視し、検査を通った
  版だけを採用します。壊れた版では前の版で動き続け、
  intents・シャーディング・録音設定の変更は再起動を案内します

### 文字列・辞書・リスト・while

```saba
command demo {
  description "demo"
  let data = {a: 1}
  data["b"] = 2
  data.c = 3
  let total = 0
  for key, value in data {
    total += value
  }
  let i = 0
  while i < 3 {
    i += 1
  }
  let greeting = upper(trim(" hi "))
  reply "{total} {i} {greeting}"
}
```

- 文字列: `trim` / `lower` / `upper` / `title_case` /
  `capitalize` / `reverse_text` / `lines` / `words` /
  `is_blank` / `starts_with` / `ends_with` / `index_of` /
  `last_index_of` / `remove_prefix` / `remove_suffix` /
  `matches`（ワイルドカード）/ `count_text` / `replace` /
  `split` / `substring` / `repeat_text` / `pad_left` /
  `pad_right` / `truncate_text` / `parse_number` /
  `to_text` / `format_number`。メソッド形式
  （`text.trim()` など）も使えます。`"ab" * 3` の繰り返しも可
- 辞書: 要素代入、`for key, value in 辞書`、`keys` /
  `values` / `entries` / `dict_get` / `dict_set` /
  `dict_remove` / `dict_has` / `dict_merge` /
  `dict_from_entries`、`{a: 1} + {b: 2}` の合流、
  `data.count`。型名は `dict`（`record` と同じ）
- リスト: 要素代入、`range` / `enumerate` / `sort_list` /
  `reverse_list` / `unique_list` とメソッド形式
- `while 条件 { ... }` は真偽値条件で最大10,000回まで。
  `break` / `continue` が使えます

### 日付・時刻

bot宣言の `timezone "Asia/Tokyo"`（既定）が基準です。
`bot.timezone` で参照できます。

```saba
command demo {
  description "demo"
  let current = now()
  reply "{today()} {current_time()} {current.weekday_name}"
}
```

`now` / `now_text` / `today` / `current_time` / `timestamp` /
`date_parts` / `parse_datetime` / `format_datetime` /
`add_seconds` / `add_minutes` / `add_hours` / `add_days` /
`seconds_between` / `minutes_between` / `hours_between` /
`days_between` / `is_before` / `is_after` / `weekday` /
`weekday_name` / `is_today` / `time_until` / `duration_text`
が使えます。入力は ISO 8601、`YYYY-MM-DD`、`HH:MM`、
epoch秒を受け付け、書式指定は安全な範囲だけ許可します。

### 例外処理

```saba
command demo {
  description "demo"
  try {
    throw "だめでした"
  } catch error {
    reply "捕まえた: {error.message}"
  } finally {
    log "後片付け"
  }
}
```

実行時エラーは `catch` で捕まえられ、`error.message` /
`error.line` / `error.filename` が読めます。`finally` は
`return` / `stop` / `break` / `continue` でも実行されます。
これらの制御はエラーとして捕まえません。

### 外部HTTP通信

許可先を bot宣言で明示した場合だけ通信できます。
既定は HTTPS のみ、リダイレクト無効です。

```saba
bot "apibot" {
  intents guilds
  http {
    allow "api.example.com", "*.example.org"
    timeout 5
    max_bytes 65536
  }
}

command demo {
  description "demo"
  let response = http_get("https://api.example.com/status")
  if response.ok {
    reply response.json.message
  } else {
    reply "取得できませんでした（{response.status}）"
  }
}
```

- `http_get` / `http_post` / `http_put` / `http_patch` /
  `http_delete` / `http_head` / `http_request`。
  応答は `status` / `ok` / `headers` / `text` / `json` /
  `url` / `bytes`
- SSRF対策: 許可ホスト以外・IP直書き・localhost・
  URL内認証情報・非標準ポートを拒否し、DNS解決先が
  内部アドレスなら接続しません。解決済みIPへ直接つなぎ、
  TLSのホスト名検証は元の名前で行います
- 同一マシンのサービス（llama / Ollama等）へは
  `allow_local "127.0.0.1:11434"` の明示opt-inでつなげます
  （サンプルは `examples/local-ai.saba`）。書けるのは
  ループバックのホスト:ポート完全一致だけ
  （`localhost:8080`、`[::1]:9000` も可）で、
  ワイルドカードは不可です。その宛先に限って平文HTTPも
  使え（`allow_http` 不要）、許可していないポート・
  プライベートLAN・クラウドメタデータ宛先は
  opt-in しても拒否します。リダイレクト先も同じ検査を
  通し、`localhost` がループバック以外へ解決された
  場合は接続しません
- タイムアウトは既定5秒（0.1〜30秒）、応答は既定
  262,144バイト（1,024〜1,048,576バイト）まで。
  リクエスト本文は65,536バイトまで
- リダイレクトは `{follow_redirects: true}` の明示時だけ
  最大3回まで追い、各転送先も許可・SSRF検査を通します。
  認証ヘッダは転送時に落とします
- 平文HTTPは bot宣言の `allow_http` 明示時だけです
- 認証情報はソースへ書かず、`{bearer_env: "ENV_NAME"}` /
  `{header_env: {X-Api-Key: "ENV_NAME"}}` で環境変数から
  読みます。値はログ・記録へ出しません
- オプション: `headers` / `body` / `json` / `query` /
  `timeout` / `max_bytes` / `follow_redirects`

任意ファイル読み書き、非同期の直接記述、クラスは
意図的に対象外です。

## 設定とオーナー（第15段階）

サンプルは `examples/settings.saba` です。Bot権限だけの宣言、
環境変数の読み取り、Botオーナー確認をまとめて追加しました（#8）。

### bot_permission（Bot権限だけの宣言）

役職購入パネルやチケット開設のように「一般メンバーにも見えて
押せるが、操作自体はBotの権限で判定したい」場合に使います。

```saba
command buy_role {
  description "ロールを買います"
  bot_permission manage_roles
  guild_only
  option role: role {
    description "買うロール"
    required
  }
  add_role author role
  reply ephemeral "付けました"
}
```

- `permission` は従来どおり実行者＋Bot双方の必須権限です。
  コマンドでは Discord の default_permissions に反映され、
  権限の無い人には見えません。
- `bot_permission` はBot側だけの必須権限です。実行者には
  要求せず、default_permissions にも入れないため、コマンドは
  全員に見えます。Botに権限が無いサーバーでは案内を返して
  実行しません。
- コマンド／グループ（配下へ継承）／プレフィックス／
  コンテキスト／イベント／ボタン・選択・モーダルの
  ハンドラ／`schedule`／`reminder`／関数に書けます。
- 危険な操作は `permission` / `bot_permission` のどちらかの
  宣言で守られます。無宣言は従来どおり検査エラーです。
- 関数が `bot_permission X` を宣言した場合、呼び出し側は
  `permission X` か `bot_permission X` のどちらかで満たせます。
  関数が `permission X` の場合は呼び出し側にも
  `permission X` が必要です（`bot_permission` では代替不可）。
- ロールや権限上書きで `administrator` を与える操作は、
  権限昇格を防ぐため `bot_permission administrator` では
  代替できず、実行者側の `permission administrator` が
  引き続き必要です。
- 同じ権限を `permission` と `bot_permission` の両方へ書くと
  重複として警告します。`bot_permission administrator` も
  強すぎるため警告します。

### 環境変数の読み取り（env / env_list）

許可サーバー一覧、通知先チャンネルID、接続先URLのような
非秘密の設定を、コードへ直書きせず環境変数から読めます。
読める名前は bot 宣言の `env allow` に明示したものだけです。

```saba
bot "settingsbot" {
  intents guilds, guild_members
  owner_env "SABA_OWNER_ID"
  env {
    allow "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID", "SITE_API_URL"
  }
}

on guild_join {
  if env_list("ALLOWED_GUILD_IDS") contains guild.id {
    log "許可サーバーです"
  }
}

command settings {
  description "設定の有無を確認します"
  let notify = env("NOTIFY_CHANNEL_ID", "未設定")
  reply ephemeral "通知先チャンネル: {notify}"
}
```

- `env("名前")` は文字列を返し、未設定時は `""` です。
  `env("名前", "既定値")` は未設定時に既定値を返します。
- `env_list("名前")` はカンマ・空白区切りの値をリストに
  します（未設定時は空リスト）。2番目に既定値の文字列も
  書けます。
- 名前は固定文字列だけ書けます（変数で名前を組み立てる
  ことはできません）。許可リストに無い名前は検査エラーです。
- トークン・鍵・パスワード・接続文字列らしい名前
  （`DISCORD_TOKEN`、`MY_API_KEY`、`DATABASE_URL` など）は、
  許可リストへ書いても検査エラーになり、読めません。
  秘密情報は従来どおり `DISCORD_TOKEN` や外部HTTPの認証
  ヘッダーなど、値をコードへ渡さない経路だけを使ってください。
- 値は自動ではログ・返信へ出ませんが、コードで返信・ログ・
  store へ書けばそのまま残ります。非秘密の設定だけを
  許可リストへ入れ、値の表示は有無の確認程度に留めてください。
- 文字列補間の中では文字列リテラルを書けないため、
  `let` に受けてから補間してください（上の例）。
- dry-run / `saba test` / 偽Discordは実環境を読まず、
  未設定として動きます。偽Discordでは
  `FakeDiscord.from_source(source, environ={...})` で
  テスト用の値を注入できます。
- `saba doctor` は許可リストの名前ごとに設定有無だけを
  表示し、値は表示しません。
- 初期リストを実行中に変えたい場合は、第18段階の
  `env override`（共有store側の上書き）を使ってください。
  宣言していない名前は従来どおり読み取り専用です。

### Botオーナー確認（bot_owner_only / is_bot_owner）

Botの所有者本人だけが使えるコマンドを書けます。オーナーは
bot 宣言の `owner_env`（環境変数名）か `owner_id`（直書き）で
指定します。両方書いた場合は合算します。

```saba
bot "settingsbot" {
  intents guilds
  owner_env "SABA_OWNER_ID"
  # owner_id "123456789012345678"  # 直書きも可（複数可）
}

command owner {
  description "オーナー専用コマンド"
  bot_owner_only
  reply ephemeral "オーナーです"
}

command whoami {
  description "自分の立場を確認します"
  reply ephemeral "Botオーナー: {is_bot_owner(author)}"
}
```

- `owner_env` の値はユーザーID（17〜20桁）で、カンマ・空白
  区切りで複数指定できます。`env allow` へ書く必要は
  ありません（内部で照合だけに使います）。
- 未設定・形式不正の場合は誰もオーナーになりません
  （安全側）。`bot_owner_only` のコマンドは全員に案内を
  返して実行しません。オーナー未指定のまま使うと警告します。
- `bot_owner_only` はコマンド／グループ（配下へ継承）／
  プレフィックス／コンテキスト／実行者のいるイベント・
  部品ハンドラ／関数に書けます。`schedule` / `reminder` /
  `on ready` のような実行者のいない場所には書けません。
  関数が宣言した場合は呼び出し側にも宣言が必要です。
  オートコンプリートは非オーナーへ候補を返しません。
- `is_bot_owner(member)` はメンバーまたはユーザーID文字列を
  受け取り、真偽を返します。`bot_owner_ids()` は設定済みの
  オーナーID一覧を返します。
- 既存の `is_owner(member)` はサーバーオーナーの判定、
  部品の `owner_only` は「その部品を出した人だけ操作可」の
  意味で、どちらも従来どおりです。Botオーナーとは別物です。

## ローカル連携（第17段階）

サンプルは `examples/local-ai.saba` です。nightcalm 試作で
挙がったP0不足機能の第3段階として、同一マシンのHTTP
サービスと文字起こしエンジンへの実接続を追加しました（#8）。
どちらも明示opt-inで、既定の拒否・未設定時の案内は
従来どおりです。

### localhostへのHTTP（allow_local）

```saba
bot "localaibot" {
  intents guilds
  http {
    allow_local "127.0.0.1:11434"
    timeout 30
  }
}

command ai {
  description "同一マシンのAIへ聞きます"
  option text: string {
    description "質問"
    required
  }
  let response = http_post("http://127.0.0.1:11434/api/chat", {model: "local-model", stream: false, messages: [{role: "user", content: text}]})
  reply response.json.message.content
}
```

- `allow_local` はループバックのホスト:ポート完全一致
  だけを許可します。許可外ポート、プライベートLAN、
  クラウドメタデータ宛先は拒否したままです。
- 公開ホスト向けの `allow` と併用でき、タイムアウト・
  応答サイズ・リダイレクト検査は従来どおり効きます。
- dry-run / `saba test` / 偽Discordは実通信せず、
  `fake.add_http_response` のスタブで検証できます。

### 文字起こしの実接続

`SABA_STT_URL` を設定すると、`transcribe_file` と録音後の
文字起こしが Whisper互換エンジンへ実際に送ります。
OpenAI互換（`/v1/audio/transcriptions`）と whisper.cpp
（`/inference`、`SABA_STT_FORMAT=whisper`）の両形式に
対応し、詳細は「VCメンバー管理・音声受信・録音・
文字起こし」の節を参照してください。実whisper・実Discord
での確認は未実施で、検証はモックサーバーまでです。

## 許可サーバー管理（第18段階）

サンプルは `examples/guild-access.saba` です。nightcalm 試作の
残件実装（#9）の第1段階として、Bot自身のギルド退出、履歴の
共有store対応、環境変数の初期リストの上書きを追加しました。
どれも明示opt-inで、既存の `.saba` の意味と既定値は
変わりません。

### Bot自身のギルド退出（guild_leave / leave_guild）

許可サーバー以外へ招待されたBotが、自分で退出できます。
誤退出は取り消しにくいため、安全条件を重ねています。

```saba
bot "guildaccessbot" {
  intents guilds
  guild_leave enabled
  env {
    allow "ALLOWED_GUILD_IDS"
    override "ALLOWED_GUILD_IDS"
  }
}

on guild_join {
  if env_list("ALLOWED_GUILD_IDS") contains guild.id {
    log "許可サーバーです"
  } else {
    log "許可リストに無いため退出します"
    leave_guild guild reason "許可サーバーではありません"
  }
}
```

- bot宣言の `guild_leave enabled` が無いと `leave_guild` は
  検査エラーです（既定は無効）。`guild_leave disabled` と
  明示しても使えません。切替はホットリロードではできず、
  再起動が必要です。
- 退出は `leave_guild サーバー reason "理由"` の明示文だけで
  できます。理由（1〜512文字）は必須で、記録と実接続の
  ログに残ります（Discord側に理由欄はありません）。
- 退出できるのは、いま処理しているサーバーだけです。
  別のサーバーを対象にすると実行時エラーになり、退出しません。
- 関数・`reminder` の中、`on guild_leave` の中、サーバーが
  決まっていない場所には書けません。コマンド等では
  `guild_only` が必要です。手動退出コマンドには
  `bot_owner_only` の併用を勧めます。
- 退出したらそのハンドラの実行はそこで終わります。
  確認の返信やログは退出前に書いてください。
- dry-run / 偽Discordでは実退出せず、偽サーバーの
  `left` / `leave_reason` と結果の `guild_leaves` に記録されます。

### 共有履歴（history shared）

```saba
history shared access_logs {
  limit 1000
}
```

- `shared` と書いた履歴だけが共有storeへ入り、どのBotが
  `append_record` しても同じ履歴へ記録されます。
  `recent_records` / `count_records` も共有側を読みます。
- サーバーごとの分離と保持上限の間引きは従来どおりです。
  間引きは共有側の即時取引の中で行うため、複数Botが同時に
  記録しても上限を超えて残ったり壊れたりしません。
- 同じ名前の共有履歴は同じ履歴を指します。`limit` が
  Bot同士で違うと、間引きで他Botの記録を消しかねないため
  起動時にエラーになります。共有先が未指定のまま実接続すると
  起動エラーです（黙ってBot専用側へ入れません）。

### 環境変数の上書き（env override）

環境変数は初期値として読み、実行中の変更は共有store側の
上書きに保存します。環境変数そのものは書き換えません。

```saba
bot "guildaccessbot" {
  intents guilds
  owner_env "SABA_OWNER_ID"
  env {
    allow "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID"
    override "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID"
  }
}

command allow_current {
  description "このサーバーを許可リストへ追加します"
  bot_owner_only
  guild_only
  let updated = env_list_add("ALLOWED_GUILD_IDS", guild.id)
  reply ephemeral "許可しました（現在 {count(updated)} 件）"
}
```

- 上書きできるのは、`env allow` と `env override` の両方に
  明示した非秘密の設定だけです。秘密情報らしい名前と
  `owner_env` の名前は上書きできません。Botオーナーの判定や
  外部HTTPの認証など、エンジン側の設定は上書きの影響を
  受けません（効くのは `env()` / `env_list()` の読み取りだけ）。
- `env_list_add("名前", 項目)` / `env_list_remove("名前", 項目)`
  は実効リストを返します。追加は他Botの `env_list()` にも
  即座に効きます。環境変数の初期リストにある項目も、
  削除印で無効化できます（再度追加すると削除印が消えます）。
  `env_list_reset("名前")` で追加と削除印を全部消し、
  初期リストへ戻ります。
- `env_set("名前", 値)` は値を差し替え、空文字列への
  差し替えで初期値を無効化できます。`env_clear("名前")` で
  初期値へ戻ります。リストの追加・削除印は、差し替え後の
  値を初期リストとしてその上へ当たります。
- 上書きは共有storeへ原子的に保存します。実接続では
  `--shared-store` / `SABA_SHARED_STORE_PATH` が必須で、
  未指定だと起動エラーです。dry-run / `saba test` /
  偽Discordは既定でメモリ内共有です。
- 上書きを変更するコマンドには `bot_owner_only` の併用を
  勧めます（誰でも許可リストを変えられないようにするため）。
- 項目は空白・カンマを含まない200文字まで、追加と削除印は
  各1000件まで、差し替え値は4000文字までです。
  実行結果の `env_overrides` には名前と操作と件数だけが入り、
  値は記録・表示されません。

## コマンド名・オプション（第19段階）

サンプルは `examples/command-options.saba` です。
nightcalm 試作の残件実装（#9）の第2段階で、現行版の
コマンド名・オプション名・順序・型をそのまま書けるように
しました。既存の `.saba` はそのまま動きます。

### 予約語の名前

名前の位置は文脈が確定するため、予約語をそのまま使えます。
引用符表記も同じ名前として読みます。

```saba
command_group welcome {
  description "ようこそ設定"

  command disable {
    description "ようこそメッセージを無効化します"
    reply ephemeral "無効化しました"
  }

  command "reset" {
    description "ようこそ設定を初期化します"
    reply ephemeral "初期化しました"
  }
}

command role-panel {
  description "ロールパネルを出します"

  option title: string {
    description "パネルの題名"
    required
  }

  reply ephemeral "パネル「{title}」を出しました"
}
```

- 対象はコマンド名、グループ名、サブコマンド名、
  プレフィックスコマンド名と別名、オプション名です。
- オプション名は本文でもそのまま参照でき、代入
  （`title = title + "!"`）も書けます。
- 文の先頭では従来どおり文として読みます。`stop` 文、
  `disable buttons`、`reset member_store.points` は
  これまでどおり動きます。
- 演算子・固定値の語（`true` / `false` / `none` / `and` /
  `or` / `not` / `contains` / `exists` / `in` / `else`）は
  式の中で参照できないため、オプション名には使えません
  （行番号付き日本語エラーになります）。コマンド名には
  使えます。
- 引用符で書くオプション名は、本文で参照するため英字か
  `_` で始まる英数字と `_` だけにしてください。

### オプションの宣言順

スラッシュコマンドでは、任意のオプションを必須より前に
書けます。

```saba
command dictionary {
  description "辞書を引く"

  option target: member {
    description "対象メンバー（任意）"
  }

  option word: string {
    description "調べる単語"
    required
  }

  reply ephemeral "「{word}」を調べます"
}
```

- Discord の登録では `required` を任意より前に並べる
  決まりがあるため、登録時に `required` 優先で安定に
  並べ替えます（各グループ内は宣言順のまま）。
  Discord クライアントでの表示順も登録順になり、
  任意→必須の表示順そのものは Discord 側の制約で
  実現できません。
- 偽Discordでは
  `fake.registered_option_names("dictionary")` で登録順を
  確認できます。
- プレフィックスコマンドは位置で引数を受け取るため、
  任意の後ろの `required` は省略できず、従来どおり
  検査エラーになります。

### integer / text_channel 型

```saba
command_group transcribe {
  description "文字起こし"

  command stop {
    description "文字起こしを停止します"

    option destination: text_channel {
      description "結果の投稿先"
    }

    option speaker: integer {
      description "話者番号"
      min 0
      max 100
      default 1
    }

    reply ephemeral "停止しました（話者 {speaker}）"
  }
}
```

- `integer` は整数だけを受けます（Discord の INTEGER）。
  `min` / `max`（整数のみ）、`default`、`choices`、
  `autocomplete` に対応し、小数や真偽値は弾きます。
  本文では `number` として扱います。
- `text_channel` はテキストチャンネルだけを選べます
  （アナウンスチャンネル含む）。`voice_channel` はVCだけ、
  `channel` は全ギルドチャンネルです。本文では
  `channel` として扱います。
- プレフィックスコマンドでも同じ判定をします
  （`integer` は `3` のような整数表記だけ）。

### bot.ping / bot.uptime

```saba
command ping {
  description "応答速度と稼働時間を確認します"
  reply ephemeral "pong（{bot.ping}ms、稼働 {bot.uptime} 秒）"
}
```

- `bot.ping` は Gateway 遅延（ミリ秒）です。未接続・
  未計測時は `-1` を返します。
- `bot.uptime` は起動からの経過秒数です。ホットリロード
  では戻りません。
- 偽Discordでは `bot.ping` は決定的な既定値 `42` で、
  `fake.bot_info.ping` への代入で変えられます。
  `bot.uptime` は `advance_time(秒数)` で進みます。

## 状態・招待・連携（第20段階）

nightcalm 試作の残件と水無瀬組試作の言語側不足（#9）の
第3段階です。既存の `.saba` はそのまま動き、危険機能は
明示opt-inのときだけ有効です。サンプルは
`examples/phase20.saba` です。

- store の辞書型: `data: dict default {}` と書けます。
  入れ子・リストも含めてそのまま保存でき、`+=` の
  マージも使えます。項目1000件・入れ子8段・JSON化
  65536文字までの上限があり、型検査も通ります。
  共有store（`store shared`）でも同じです
- send の戻り値: `let sent = send channel "本文"`、
  `let sent = reply "本文"` のように送信メッセージを
  受け取れます（`sent.id` 等。編集・削除・固定の対象に
  そのまま使えます）
- セッション状態: `session_set(キー, 値, {ttl_seconds: 秒})` /
  `session_get(キー, 既定値)` / `session_exists(キー)` /
  `session_delete(キー)` / `session_keys(接頭辞)`。
  キーを `"panel:" + sent.id` のように分ければ、
  ロールパネル・募集・ゲームを複数保持できます。
  期限の既定は1日、`0` で期限なし、最大30日です
- 招待追跡: `on member_join` で `invite_join()`、
  `on member_leave` で `invite_leave()` を呼ぶと、
  招待一覧の差分から招待者を特定して記録します
  （特定できない場合は `known: false`）。
  `invite_stats()` が招待者ごとの参加・退出・現在数を、
  `invite_stats_for(member)` が1人分を返します。
  `bot_permission manage_guild` の宣言が必要です
- 話者一覧と辞書置換: `tts_speakers()` は
  `SABA_TTS_URL` 設定時だけ VOICEVOX互換APIの
  `GET /speakers` を実取得します（未設定はエラー）。
  `replace_dict(text, {旧: 新, ...})` は最長一致で
  置換し、置換結果は再置換しません
- 読み上げ上限: bot宣言 `speech { max_chars 500
  on_exceed split }` で設定できます（1〜2000、既定200。
  `on_exceed` は `error` / `truncate` / `split`）。
  環境変数 `SABA_TTS_MAX_CHARS` が優先します
- チャンネル制限: コマンド／グループに
  `only_in_channels "ID", ...` と
  `only_in_channel_env "ENV名"` を書けます。環境変数が
  設定されていればその一覧で上書きします（env名は
  `env allow` への明示が必須。未設定なら安全側として
  どこでも使えません）
- 実行ログ: bot宣言 `execution_log enabled` のときだけ、
  開始・終了・エラー（ID・経過・件数のみ。本文や値は
  出しません）を自動で記録します
- 数値整形: `round_number(x, 桁)`（四捨五入）、
  `floor_number` / `ceil_number` / `abs_number` /
  `clamp_number(x, 下限, 上限)` / `min_number` /
  `max_number`、`percent(0.123)` は `"12.3%"` です。
  カンマ区切りは既存の `format_number` です
- ブロックスコープ: ブロック内で `let` し直した名前は
  外側の同名変数を隠し、抜けると戻ります。同じ場所での
  `let` 再宣言もできます。後方互換のため、ブロックで
  初めて `let` した名前は従来どおり外でも使えます
- 外部コマンド連携: bot宣言
  `external_commands { allow "frame" command "/path/frame"
  timeout 10 }` で許可したものだけ、
  `run_external("frame", [引数], {input: "..."})` で
  実行できます。シェルは使わず、引数はリスト渡し、
  環境変数は最小限だけ渡し、入出力と時間に上限が
  あります。command は空白なしの実行ファイル1つです。
  dry-run / 偽Discordでは実実行せず、偽Discordでは
  `fake.set_external_stub(...)` の結果だけ返します
- 移行支援: `saba import-store bot.saba --from data.json`
  （`.csv` / `.db` / `.sqlite` も可）で、既存データを
  store 宣言で型検査して取り込みます。`--dry-run` は
  検査と件数だけ、既存値は既定で見送り `--overwrite`
  で上書き、shared 項目は `--shared-store` へ入れます。
  SQLite は読み取り専用で開きます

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
対応しています。対応範囲と安全機構は[IR.md](IR.md)を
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
v0.38.0のRust単体バイナリ側も実Discord未確認で、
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

今後の計画は [ROADMAP.md](ROADMAP.md)、構成は
[ARCHITECTURE.md](ARCHITECTURE.md) を参照してください。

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
  [CONTRIBUTING.md](CONTRIBUTING.md) を参照してください
- 更新履歴は [CHANGELOG.md](CHANGELOG.md) です

## ライセンス

MIT License（[LICENSE](LICENSE)）です。
