# 言語機能・設定とオーナー・状態と連携

> 日本語マニュアル（正本）の一部です。入口は [README.ja.md](../README.ja.md)、英語版は [README.md](../README.md) を参照してください。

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
