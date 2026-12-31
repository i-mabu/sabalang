# 運用・音声・乱数と履歴

> 日本語マニュアル（正本）の一部です。入口は [README.md](../README.md)、英語版は [README.en.md](../README.en.md) を参照してください。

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
