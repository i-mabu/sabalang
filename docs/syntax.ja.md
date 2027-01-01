# 構文とコマンド

> 日本語マニュアル（正本）の一部です。入口は [README.md](../README.md)、英語版は [README.en.md](../README.en.md) を参照してください。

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
