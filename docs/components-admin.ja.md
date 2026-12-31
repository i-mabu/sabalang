# 画面部品・サーバー管理・保存と定時実行

> 日本語マニュアル（正本）の一部です。入口は [README.md](../README.md)、英語版は [README.en.md](../README.en.md) を参照してください。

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
