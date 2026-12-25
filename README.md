# 🐟 SabaLang

[English](README.md) | [日本語](README.ja.md)

A small language dedicated to writing Discord bots. Source files use
the `.saba` extension and the command is `saba`.

| Item | Detail |
|---|---|
| Version | v0.25.0 |
| Status | Phase 21 (real-connection hardening) |
| Implementation | Python 3.11+ |
| License | MIT |

The Japanese README ([README.ja.md](README.ja.md)) is the full
manual and the reference. This page is the English overview; where
the two differ in detail, the Japanese manual and
[ARCHITECTURE.md](ARCHITECTURE.md) take precedence.

## Overview

SabaLang is a small language for writing Discord bots only. It does
not aim to be a general-purpose programming language; it centers on
events, slash commands, replies, and safe defaults around
permissions. You never deal with `async` / `await`, the Gateway,
reconnection, or rate limits directly. Internally it uses discord.py.
The syntax is English; error messages are in Japanese with line
numbers.

## Features

- Events (`on message`, etc.), slash commands, prefix commands,
  context menus, and autocomplete
- UI components: buttons, select menus, and modals (persistent
  components, double-press locking)
- Messages, embeds, Components V2 layouts, polls, threads and
  forums, reactions
- Server administration: members, roles, channels, permission
  overwrites, AutoMod, audit logs, invites, webhooks, scheduled
  events
- Persistence (SQLite store, shared store between bots), scheduled
  execution, and reminders
- Voice: joining voice channels, playback, text-to-speech, and
  opt-in recording and transcription
- Image generation, processing, compositing, and picture-frame
  generation; attachment sending and receiving
- Safe defaults: the token comes only from an environment variable,
  mentions are disabled unless explicitly allowed, dangerous
  operations require permission declarations, and external HTTP
  requires an explicit host allowlist (see the Japanese manual for
  details)
- Offline verification without connecting to Discord:
  `saba check`, `saba run --dry-run`, and `saba test` against a fake
  Discord environment

Of the 140 items in the coverage table, 133 are supported; the
remaining 7 are intentionally out of scope (for example arbitrary
file read/write, direct async syntax, classes, URL playback, and
Go Live screen sharing).

## Usage

Install:

```bash
pip install .
# To connect to real Discord (discord.py 2.7+)
pip install ".[discord]"
# For voice receiving / recording over a real connection
pip install ".[voice-recv]"
# For image processing beyond PNG
pip install ".[image]"
```

Checking, dry-run, and tests do not need discord.py. During
development you can also run from the repository root:

```bash
PYTHONPATH=src python -m sabalang.cli --version
```

A first bot:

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

Check and dry-run it (no Discord connection):

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/greeting.saba --message "おはよう"
saba test examples
```

Connect for real:

```bash
DISCORD_TOKEN=... saba run bot.saba
```

Main CLI commands: `check` (static checks), `new` (scaffold a bot
project), `test` (fake-Discord tests), `doctor` (environment and
configuration diagnosis), `sync` (sync command registration only),
`import-store` (import JSON / CSV / SQLite into the store), and
`run` (run the bot, with `--dry-run` for offline simulation). See
`saba --help` and the `examples/` directory for runnable samples.

## Configuration

- The bot token is accepted only via the `DISCORD_TOKEN`
  environment variable. Never write it in code; token-like strings
  in source produce a warning at check time.
- `intents` in the `bot` declaration uses discord.py intent names
  as-is. Reading `message.content` requires explicitly declaring
  `message_content`.
- Non-secret settings can be read from the environment only when
  listed in `env allow`; secret-looking names are refused even if
  allowed. The bot owner is identified via `owner_env` / `owner_id`.
- The store database defaults to a local file; pass `--store` /
  `--shared-store` to `saba run` to choose paths.
- Dangerous features are opt-in: for example voice recording needs
  `voice_recording enabled`, and leaving a guild needs
  `guild_leave enabled`.

## Development and tests

```bash
pip install -e ".[discord,image]"
python -m unittest discover -s tests
saba test examples
```

- Tests run against the fake Discord environment and never connect
  to real Discord.
- CI (`.github/workflows/ci.yml`) runs the tests and checks every
  example on Python 3.11–3.14 (Ubuntu) and Windows (3.12).
- See [CONTRIBUTING.md](CONTRIBUTING.md) for how changes are made
  (issues, pull requests, commit conventions, versioning).
- The changelog is [CHANGELOG.md](CHANGELOG.md); plans are in
  [ROADMAP.md](ROADMAP.md).

## License

MIT License ([LICENSE](LICENSE)).

- Intermediate representation: `saba compile` emits IR JSON (version 2, including store / schedule / modal / command_group) read by Python / Node.js / Go runtimes (see [IR.md](IR.md))
