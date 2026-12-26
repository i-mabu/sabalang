# 🐟 SabaLang

[English](README.md) | [日本語](README.ja.md)

Official site: https://sabalang.vercel.app

A small language dedicated to writing Discord bots. Source files use
the `.saba` extension and the command is `saba`.

| Item | Detail |
|---|---|
| Version | v0.29.0 |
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
- A browser playground on the official site
  (https://sabalang.vercel.app/playground) to try the basic syntax
  before installing: it never connects to Discord and never sends
  your input anywhere

Of the 140 items in the coverage table, 133 are supported; the
remaining 7 are intentionally out of scope (for example arbitrary
file read/write, direct async syntax, classes, URL playback, and
Go Live screen sharing).

## Start here

New users should read in this order:

1. [Getting started](GETTING_STARTED.md) to install SabaLang and
   run `saba new`, `saba check`, `saba test`, and `saba doctor`
2. Prepare Discord and confirm `/ping` in a test server
3. Read samples in the order shown in the
   [sample index](examples/README.md)
4. Read only the feature sections you need in the Japanese manual
5. Check [Troubleshooting](TROUBLESHOOTING.md) when something
   does not work, and [Support](SUPPORT.md) before asking for help

## Usage

SabaLang requires Python 3.11 or later. Check it first:

Windows (PowerShell or Command Prompt):

```powershell
py --version
py -m pip --version
```

macOS / Linux:

```bash
python3 --version
python3 -m pip --version
```

For a real Discord connection, `pipx` is recommended:

```bash
pipx install "sabalang[discord] @ git+https://github.com/i-mabu/sabalang.git@v0.29.0"
saba --version
```

With `uv`, the equivalent is:

```bash
uv tool install "sabalang[discord] @ git+https://github.com/i-mabu/sabalang.git@v0.29.0"
```

When developing from a local checkout, install inside a virtual
environment:

```bash
pip install .
# To connect to real Discord (discord.py 2.7+)
pip install ".[discord]"
# For voice receiving / recording over a real connection
pip install ".[voice-recv]"
# For image processing beyond PNG
pip install ".[image]"
```

If `pip` is missing, use `python -m pip` (`py -m pip` on Windows).
If installation is refused with `externally-managed-environment`,
use `pipx`, `uv tool`, or a virtual environment instead of forcing
an OS-wide install. See [Getting started](GETTING_STARTED.md) for
details.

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

Create a new bot with `saba new`, then check it offline:

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

Or check and dry-run the samples (no Discord connection):

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/greeting.saba --message "おはよう"
saba test examples
```

Before connecting for real, create the application and bot in the
Discord Developer Portal, enable only the privileged intents you
use, select both `bot` and `applications.commands` in the OAuth2
URL Generator, and invite the bot to a test server. The full
procedure is in [Getting started](GETTING_STARTED.md).

Pass the token only through the environment. Windows (PowerShell):

```powershell
$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput
saba doctor bot.saba
saba run bot.saba
```

Windows (Command Prompt):

```bat
set /p DISCORD_TOKEN=Discord Bot Token:
saba doctor bot.saba
saba run bot.saba
```

macOS / Linux:

```bash
read -rsp "Discord Bot Token: " DISCORD_TOKEN
echo
export DISCORD_TOKEN
saba doctor bot.saba
saba run bot.saba
```

Slash commands can take a little while to appear after
registration. If a command is missing, wait a few minutes, restart
the Discord client, and check the invite scopes. Use
`saba sync bot.saba` to sync command registration only.

Main CLI commands: `check` (static checks), `new` (scaffold a bot
project), `test` (fake-Discord tests), `doctor` (environment and
configuration diagnosis), `sync` (sync command registration only),
`import-store` (import JSON / CSV / SQLite into the store),
`compile` (emit IR JSON), `recompile` (generate a project in a
major language), `reference` (look up names), `format` (format a
`.saba` file), `lsp` (editor language server), and `run` (run the
bot, with `--dry-run` for
offline simulation). See `saba --help` and the `examples/`
directory for runnable samples.

Recompiling and the intermediate representation:

- Recompile: `saba recompile bot.saba --to go --out mybot-go`
  generates a runnable project in Python / Node.js / TypeScript /
  Go / C# / Java / Rust, with the program embedded in the
  target-language source and the runtime bundled, keeping the same
  safety mechanisms (token only from the environment, mentions
  disabled by default, instruction limit)
- Intermediate representation: `saba compile` emits IR JSON
  (version 4, including store / schedule / modal / command_group /
  context_menu / prefix_command / reminder / history,
  Embed/button/select-menu/poll/page payloads, edit_message/typing,
  index assignment, and pure string/number/record/list/datetime
  builtins) read by Python / Node.js / TypeScript / Go / C# / Java /
  Rust runtimes, all with real Discord connection support (see
  [IR.md](IR.md))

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

## Editor support

A VS Code extension lives in
[`editors/vscode/`](editors/vscode/README.md): syntax highlighting,
snippets, completion, hover, diagnostics, formatting, and document
symbols. Completion, diagnostics, and formatting use the language
server built into SabaLang (`saba lsp`); it never connects to
Discord and never reads or shows secrets. The extension is not on
the VS Code Marketplace yet, so build a VSIX from this repository:

```bash
python3 scripts/package_vscode.py
code --install-extension dist/sabalang-vscode-0.1.0.vsix
```

Look up a name from the terminal with `saba reference reply`, and
format a file with `saba format bot.saba --check` (or `--write`).

## Playground (browser)

The official site has a playground at
https://sabalang.vercel.app/playground where you can edit short
samples (ping, greeting, points) and run a simplified check and a
dry-run equivalent entirely in the browser. It never connects to
Discord, never sends your input to a server, and never reads or
shows secrets; token-looking text stops execution. Syntax outside
its scope is reported as unsupported instead of being silently
accepted, so confirm the full program with `saba check` and
`saba run --dry-run` after installing.

## Development and tests

```bash
python3 scripts/dev.py setup
python3 scripts/dev.py check
```

`scripts/dev.py` provides the same entry points on Windows, macOS,
and Linux (`setup`, `test`, `examples`, `vscode`, `check`). On
Windows, use `py scripts/dev.py check` instead of `python3`.

- Tests run against the fake Discord environment and never connect
  to real Discord.
- CI (`.github/workflows/ci.yml`) runs the tests and checks every
  example on Python 3.11–3.14 (Ubuntu), Windows (3.12), and macOS
  (3.12), plus the VS Code extension and VSIX build.
- See [CONTRIBUTING.md](CONTRIBUTING.md) for how changes are made
  (issues, pull requests, commit conventions, versioning).
- The changelog is [CHANGELOG.md](CHANGELOG.md); plans are in
  [ROADMAP.md](ROADMAP.md).

## Support and security

- [Support](SUPPORT.md) — where to look first and what to include
  when asking for help
- [Security policy](SECURITY.md) — how to report a vulnerability
  without exposing a token

## License

MIT License ([LICENSE](LICENSE)).
