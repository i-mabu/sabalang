# 🐟 SabaLang

Discordbot専用言語。拡張子は `.saba`、コマンドは `saba` です。

| 項目 | 内容 |
|---|---|
| バージョン | v0.3.0 |
| 状態 | 第3段階（サーバー管理） |
| 実装 | Python 3.11+ |
| ライセンス | MIT |

## 概要

SabaLang は、Discordbotを書くためだけの小さな言語です。
汎用プログラミング言語は目指さず、イベント、スラッシュコマンド、
返信、権限まわりの安全な既定値を中心に置きます。
利用者は `async` / `await`、Gateway、再接続、レート制限を
意識しません。内部では discord.py を使います。

## インストール

```bash
pip install .
# 実Discordへ接続する場合
pip install ".[discord]"
```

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

検査と dry-run（Discordへ接続しません）:

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/greeting.saba --message "おはよう"
```

実接続:

```bash
DISCORD_TOKEN="..." saba run examples/ping.saba
```

トークンは環境変数 `DISCORD_TOKEN` だけで受け取ります。
コードへ書かないでください。トークンらしき文字列がコードにあると、
検査時に警告します。

## 構文

### bot 宣言

```saba
bot "名前" {
  intents guilds, guild_messages, message_content
}
```

`intents` は discord.py の intent 名をそのまま書きます。
メッセージ本文 `message.content` を読むには、
`message_content` の明示が必要です（無いと検査エラー）。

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
`voice_state`、`channel_create`、`channel_delete`、`channel_update`、
`role_create`、`role_delete`、`role_update`、`guild_join`、
`guild_leave` が使えます。イベントごとに必須の intent があり、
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

主なプロパティ:

- `message.content` / `message.author` / `message.channel` / `message.guild` / `message.id`
- `member.name` / `member.display_name` / `member.mention` / `member.bot` / `member.id`
- `channel.name` / `channel.mention` / `channel.type` / `channel.id`
- `guild.name` / `guild.member_count` / `guild.owner` /
  `guild.role_count` / `guild.channel_count` / `guild.id`
- `role.name` / `role.mention` / `role.color` / `role.position` / `role.id`
- `reaction.emoji` / `reaction.count` / `reaction.message`
- `before.channel` / `after.channel` / `after.self_mute`（VC状態）
- `bot.name`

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

- オプション型: `string` / `number` / `boolean` / `member` / `channel` / `role` / `user`
- `member` / `channel` オプションは、文脈変数を対象として上書きできます。実行者は `author` で取れます。
- `required` のオプションは、任意のオプションより前に書きます。
- `default` は固定値だけ書けます。`required` とは併用できません。
- `min` / `max` は `number` 型だけに書けます。
- コマンド名は小文字の英数字、`-`、`_` の1〜32文字です。
- `description` はコマンドとオプションの両方に必要です（100文字以内）。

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

- コマンドの `permission` は、実行者の必須権限にもなります。
  実接続では Discord の default_permissions に反映され、
  権限の無い人にはコマンドが見えません。Bot自身の権限も
  実行時に確認し、足りなければ案内を返します。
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

## 安全側の既定値

- トークンは環境変数 `DISCORD_TOKEN` のみ。値は表示しません。
- Bot自身のメッセージは `on message` で処理しません。
- `@everyone`、`@here`、ロールメンションは、送信時に
  ゼロ幅スペースを入れて無効化します。実接続でも
  `AllowedMentions.none()` を使います。
- `message.content` は `message_content` intent の明示が必要です。
- トークンらしき文字列は検査時に警告します。
- `owner_only` の部品は実行した人だけが操作でき、一時部品には
  期限があります。期限切れはエラーではなく案内表示になります。
- 危険な操作は権限宣言が必須で、実行者とBot双方の権限を
  確認します。権限不足は日本語の案内・エラーを返します。
- エラーは行番号付き日本語で表示します。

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
saba run --dry-run examples/moderation.saba --command timeout --option member=bad --option minutes=10
saba run bot.saba
```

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
結果の `replies` / `sends` / `logs` / `updates` / `notices` /
`embeds` / `components` / `modals` / `moderations` / `actions` で
内容を確認できます。

テスト実行:

```bash
python -m unittest discover -s tests -v
```

外部依存なしでテストが通ります。discord.py は実接続時だけ必要な
任意依存です。

## 未実装範囲

次は未実装です。

- 保存（Store）、定期実行
- 音声（VC）
- `saba new` / `saba test` / `saba doctor` などの補助コマンド

今後の計画は [ROADMAP.md](ROADMAP.md)、構成は
[ARCHITECTURE.md](ARCHITECTURE.md) を参照してください。
