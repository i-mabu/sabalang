// 📌 new テンプレート（Go版・ops.py と同じ中身）

const TEMPLATE_MINIMAL: &str = r#"# 📌 {name} のBot
bot "{name}" {
  intents guilds
}

on ready {
  log "ログインしました"
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
"#;

const TEMPLATE_GREETING: &str = r#"# 📌 {name} のBot
bot "{name}" {
  intents guilds, guild_messages, message_content
}

on ready {
  log "挨拶Botが起動しました"
}

on message {
  if message.author.bot {
    stop
  }
  if message.content contains "おはよう" {
    reply "おはようございます、{member.mention} さん"
  }
}

command hello {
  description "挨拶します"
  reply "こんにちは、{member.mention} さん"
}
"#;

const TEMPLATE_POINTS: &str = r#"# 📌 {name} のBot
bot "{name}" {
  intents guilds, guild_messages, message_content
}

store member {
  points: number default 0
}

on ready {
  log "ポイントBotが起動しました"
}

on message {
  if message.content contains "おはよう" {
    member_store.points += 1
    reply "おはようございます。ポイントは {member_store.points} です"
  }
}

command points {
  description "自分のポイントを確認します"
  reply ephemeral "ポイント: {member_store.points}"
}
"#;

const EXPECT_MINIMAL: &str = r#"{
  "expect": {
    "command:ping": [
      "pong"
    ]
  }
}
"#;

const EXPECT_GREETING: &str = r#"{
  "expect": {
    "message": [
      "おはようございます"
    ],
    "command:hello": [
      "こんにちは"
    ]
  }
}
"#;

const EXPECT_POINTS: &str = r#"{
  "expect": {
    "message": [
      "ポイントは 1"
    ],
    "command:points": [
      "ポイント:"
    ]
  }
}
"#;

// 💡 README.md
const PROJECT_README: &str = r#"# {name}

SabaLang で書いた Discordbot です。

## 動作確認（Discordへ接続しません）

```bash
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba
```

## 実接続

トークンは環境変数 `DISCORD_TOKEN` で渡します。コードや
Gitへ書かないでください。Discord側の準備（アプリ作成、Bot追加、
特権intent、招待）は、SabaLangの「はじめに」を参照してください。

```bash
read -rsp "Discord Bot Token: " DISCORD_TOKEN
echo
export DISCORD_TOKEN
saba doctor bot.saba
saba run bot.saba
```

## Docker

```bash
cp .env.example .env  # DISCORD_TOKEN を入れる
docker compose up -d --build
```

## systemd

`deploy/sabalang.service` は配置例です。パスと利用者を
環境に合わせて直してから使ってください。
"#;

// 💡 .env.example
const PROJECT_ENV_EXAMPLE: &str = r#"# 💡 実接続に必要。値はGitへ入れない
DISCORD_TOKEN=
# 💡 任意。エラー通知先チャンネルのID（数字だけ）
SABA_ERROR_CHANNEL_ID=
# 💡 任意。store の保存先
SABA_STORE_PATH=
# 💡 共有storeを使う場合。共有するBot全員に同じファイル
SABA_SHARED_STORE_PATH=
# 💡 任意。ログのレベル（debug/info/warn/error）
SABA_LOG_LEVEL=
# 💡 任意。ログの形式（text/json）
SABA_LOG_FORMAT=
# 💡 任意。ログファイル（大きさで回ります）
SABA_LOG_FILE=
"#;

// 💡 .gitignore
const PROJECT_GITIGNORE: &str = r#".env
.env.*
!.env.example
*.store.db
*.store.db-wal
*.store.db-shm
recordings/
data/
__pycache__/
"#;

// 💡 Dockerfile
const PROJECT_DOCKERFILE: &str = r#"FROM python:3.12-slim
WORKDIR /app
RUN pip install --no-cache-dir \
    "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v{version}"
COPY bot.saba ./bot.saba
RUN mkdir -p /app/data
VOLUME ["/app/data"]
CMD ["saba", "run", "--store", "/app/data/bot.store.db", "bot.saba"]
"#;

// 💡 docker-compose.yml
const PROJECT_COMPOSE: &str = r#"services:
  bot:
    build: .
    container_name: {name}
    restart: unless-stopped
    env_file:
      - .env
    volumes:
      - ./data:/app/data
"#;

// 💡 deploy/sabalang.service
const PROJECT_SERVICE: &str = r#"[Unit]
Description={name} (SabaLang Discordbot)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=sabalang
WorkingDirectory=/opt/{name}
EnvironmentFile=/etc/{name}.env
ExecStart=/usr/local/bin/saba run --store /var/lib/{name}/bot.store.db /opt/{name}/bot.saba
Restart=on-failure
RestartSec=10
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ReadWritePaths=/var/lib/{name}

[Install]
WantedBy=multi-user.target
"#;
