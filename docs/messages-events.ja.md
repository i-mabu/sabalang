# メッセージ・イベント・メンバーとロール

> 日本語マニュアル（正本）の一部です。入口は [README.ja.md](../README.ja.md)、英語版は [README.md](../README.md) を参照してください。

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
