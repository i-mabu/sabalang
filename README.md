# 🐟 SabaLang

Discordbot専用言語。拡張子は `.saba`、コマンドは `saba` です。

| 項目 | 内容 |
|---|---|
| バージョン | v0.1.0 |
| 状態 | 第1段階（最小Bot） |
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

## 構文（第1段階）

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

第1段階で使えるイベントは `ready` と `message` です。
Bot自身のメッセージは、既定で `on message` の対象になりません。

文脈変数:

| 場所 | 変数 |
|---|---|
| `on ready` | `bot` |
| `on message` | `message`, `author`, `member`, `channel`, `guild`, `bot` |
| `command` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, オプション名 |

主なプロパティ:

- `message.content` / `message.author` / `message.channel` / `message.guild` / `message.id`
- `member.name` / `member.display_name` / `member.mention` / `member.bot` / `member.id`
- `channel.name` / `channel.mention` / `channel.type` / `channel.id`
- `guild.name` / `guild.member_count` / `guild.id`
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

- オプション型: `string` / `number` / `boolean` / `member` / `channel`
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
- `reply ephemeral` は `command` の中だけで使えます。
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

## 安全側の既定値

- トークンは環境変数 `DISCORD_TOKEN` のみ。値は表示しません。
- Bot自身のメッセージは `on message` で処理しません。
- `@everyone`、`@here`、ロールメンションは、送信時に
  ゼロ幅スペースを入れて無効化します。実接続でも
  `AllowedMentions.none()` を使います。
- `message.content` は `message_content` intent の明示が必要です。
- トークンらしき文字列は検査時に警告します。
- エラーは行番号付き日本語で表示します。

## CLI

```bash
saba --version
saba --help
saba check bot.saba
saba run --dry-run bot.saba
saba run --dry-run bot.saba --message "おはよう"
saba run --dry-run bot.saba --command echo --option text=hello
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

`dispatch_ready()`、`dispatch_message(...)`、`run_command(...)` が使えます。
結果の `replies` / `sends` / `logs` / `actions` で送信内容を確認できます。

テスト実行:

```bash
python -m unittest discover -s tests -v
```

外部依存なしでテストが通ります。discord.py は実接続時だけ必要な
任意依存です。

## 未実装範囲

第1段階では次は未実装です。

- Embed、ボタン、選択メニュー、モーダル
- `member_join` などの追加イベント
- ロール・チャンネル操作、kick / ban / timeout
- 保存（Store）、定期実行
- 音声（VC）
- `saba new` / `saba test` / `saba doctor` などの補助コマンド

今後の計画は [ROADMAP.md](ROADMAP.md)、構成は
[ARCHITECTURE.md](ARCHITECTURE.md) を参照してください。
