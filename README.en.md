![SabaLang バナー：紺色の波を泳ぐ鯖とチャット吹き出し](assets/sabalang-banner.jpg)

# 🐟 SabaLang

[日本語](README.md) | [English](README.en.md)

Official site: https://sabalang.vercel.app

A small language dedicated to writing Discord bots. Source files use
the `.saba` extension and the command is `saba`.

| Item | Detail |
|---|---|
| Version | v0.38.0 (latest release) |
| Status | Beta |
| Implementation | Python 3.11+; Go/Rust standalone binaries |
| License | MIT |

The Japanese documents under `docs/*.ja.md` (linked from
[README.md](README.md)) are the full manual and the
reference. This page is the English entry point: installation, a
minimal example, and links to the English guide under `docs/`
(syntax outline, worked examples, safe defaults, the CLI, the
sample index, target languages, and editor support). Where the
two differ in detail, the Japanese manual and
[ARCHITECTURE.md](ARCHITECTURE.md) take precedence. Error messages
from `saba` itself are in Japanese, with line numbers.

> The standalone binaries and the Rust DAVE/video/media work
> described below ship in **v0.38.0**: download a standalone
> binary (Go `saba-<os>-<arch>` or Rust `saba-rust-<os>-<arch>`)
> from the GitHub Release, or install the Python package from
> PyPI (`pipx install "sabalang[discord]"`). See the 0.38.0
> section of [CHANGELOG.md](CHANGELOG.md).

## Overview

SabaLang is a small language for writing Discord bots only. It does
not aim to be a general-purpose programming language; it centers on
events, slash commands, replies, and safe defaults around
permissions. You never deal with `async` / `await`, the Gateway,
reconnection, or rate limits directly. Internally it uses discord.py.
The syntax is English; error messages are in Japanese with line
numbers. When a name looks like a typo of a known intent,
permission, option type, event, or declaration, the error also
suggests close candidates (up to three), covering case and
hyphen/underscore differences (`Guilds`, `guild-messages`),
singular/plural forms, and prefixes. Distant names get no
suggestion.

The design premise is a beginner-friendly language that runs on top
of safety mechanisms: dangerous operations need explicit permission
declarations, mentions are disabled unless explicitly allowed, the
token comes only from an environment variable, and there is no
arbitrary code execution or unrestricted file, network, or process
access. Advanced general-purpose features are intentionally not
added unless there is a strong reason.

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
  requires an explicit host allowlist (see
  [Safe defaults](docs/safe-defaults-cli.md))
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
the dedicated Go Live screen-sharing stream connection; normal
voice-channel video via `start_video` / `stop_video` is supported
in the Rust sidecar). See
[Out of scope and unverified areas](docs/runtimes-config.md#out-of-scope-and-unverified-areas).

## Start here

New users should read in this order:

1. [Getting started](GETTING_STARTED.en.md) to install SabaLang and
   run `saba new`, `saba check`, `saba test`, and `saba doctor`
2. Prepare Discord and confirm `/ping` in a test server
3. Read samples in the order shown in the
   [sample index](examples/README.en.md) (25 samples, grouped into
   purpose-based courses: first steps, community, storage and
   scheduling, UI parts, and operations and safety)
4. Use the [syntax outline](docs/syntax.md) and
   [worked examples](docs/worked-examples.md), then read only
   the feature sections you need in the Japanese manual
5. Check [Troubleshooting](TROUBLESHOOTING.en.md) when something
   does not work, and [Support](SUPPORT.en.md) before asking for help

## Usage

### Standalone binary (recommended)

Download the single binary for your platform
(`saba-linux-amd64`, `saba-linux-arm64`, `saba-windows-amd64.exe`,
or `saba-darwin-arm64`) from the
[GitHub Releases](https://github.com/sabalang/sabalang/releases)
and rename it to `saba` (`saba.exe` on Windows). No Python or other
runtime is needed: the same binary checks, compiles, and runs
`.saba` files.

```bash
saba --version
saba check bot.saba
saba compile bot.saba --out bot.ir.json
saba run bot.saba --dry-run
DISCORD_TOKEN=... saba run bot.saba
```

The standalone binary covers `check` / `compile` / `run`
(dry-run and real Discord connection), project scaffolding (`new`),
fake-Discord tests (`test`), `doctor`, `sync`, `format`, `lsp`,
`recompile`, `reference`, `import-store`, `--watch` hot reload,
and the voice sidecar (`voice-sidecar`, localhost-only with bearer
authentication required; the Rust build wires its DAVE core (MLS,
frame encryption, and the session state machine) to a voice
transport, so it can join DAVE-required calls, but it is not yet
verified against real Discord). The SQLite store can be read and
migrated to the JSON store with `saba migrate-store` in the
standalone binary;
writing to SQLite uses the system libsqlite3 loaded at
runtime: the Rust binary loads it on Linux/macOS and
winsqlite3.dll on Windows. The distributed Go binary is built
with cgo disabled, so it can read and migrate SQLite but
writing returns an explicit error (the JSON store works);
SQLite writing with Go needs a self-built Linux/macOS cgo
build with libsqlite3, or use the Rust binary or Python.
Existing databases are integrity-checked before any write, a backup copy
(`<db>.bak-YYYYMMDD-HHMMSS`) is taken before any schema
change, and schema setup and saves run in transactions.
A pure Go/Rust SQLite file-format writer is deliberately
not implemented: without reimplementing B-tree/freelist
maintenance, WAL/journal handling, and libsqlite3-
compatible locking, it could corrupt a shared store
written concurrently by other processes.

A Rust standalone binary is also available for the same four
platforms (`saba-rust-linux-amd64`, `saba-rust-linux-arm64`,
`saba-rust-windows-amd64.exe`, and `saba-rust-darwin-arm64`).
It combines the compiler and the Rust runtime
(dry-run plus real Discord connection) in one binary and covers
the same CLI commands, including `sync` / `lsp` / `recompile` /
`voice-sidecar` / `migrate-store` / `reference` /
`import-store` / `--watch`. The generated IR is byte-identical
to the Python and Go builds. The Rust voice sidecar provides
the transfer layer, speaker list, transcription, recording
deletion, and status checks, plus voice-channel join/leave/move,
playback (queue, pause, loop, and volume), text-to-speech,
recording, and stage voice channels. Its DAVE core (MLS
ciphersuite 2, TreeKEM, Welcome/commit handling, frame
encryption, and the voice-gateway session state machine) and
voice transport (main Gateway, voice gateway WebSocket v8,
UDP/RTP, Opus, transport encryption preferring
`aead_aes256_gcm_rtpsize` with `aead_xchacha20_poly1305_rtpsize`
also supported, DAVE op 21-31, and resume on disconnect) are
wired up and covered by RFC test vectors and mock Gateway/UDP
integration tests; real-Discord interoperability is unverified.
Normal voice-channel video is available through
`start_video "video/clip.mp4"` / `stop_video` in the Rust
sidecar: it declares video in the voice-gateway Identify, uses
the Ready video/RTX SSRCs, declares H264 in Select Protocol,
sends op 12 and main-gateway op 4 `self_video`, and streams
ffmpeg-converted H264 Annex B over RTP (single-NAL/FU-A, with
DAVE frame encryption when required), verified against mock
Gateway/UDP only. The dedicated Go Live screen-sharing stream
connection remains out of scope, Discord may restrict bot
video, and real-Discord display is unverified. Python/Go
sidecars return an explicit error for video operations. The
sidecar main Gateway also resumes (op 6) after disconnects. The hand-written P-256 arithmetic is
not constant-time and is meant for per-call ephemeral keys only.
On a real connection it also generates/processes media files
(PNG/BMP/GIF/JPEG/WebP read/write with in-tree codecs;
baseline, extended sequential, progressive, and lossless
predictive JPEG (Huffman, including spectral selection,
successive approximation, restart markers, predictors 1-7,
and point transform; 2-16 bit precision including 12-bit,
converted to 8-bit) and both lossless (VP8L) and lossy (VP8
keyframe, including loop filtering and ALPH) WebP decoding
and encoding (the smaller of lossless/lossy is chosen, alpha
is kept in ALPH) are supported, while arithmetic-coded and
hierarchical JPEG return explicit errors. GIF/WebP animation
frames, delays, and loop counts are kept through processing,
and `make_image` / `frame_image` draw text with an embedded
bitmap font covering ASCII, kanji up to JIS level 2, color
emoji, and composite emoji (ZWJ sequences, flags, skin tones,
keycaps, and more)), runs
allowlisted `run_external` commands without a shell, and sends
Components V2 layouts.

### Python package

The full CLI requires Python 3.11 or later. Check it first:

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
pipx install "sabalang[discord]"
saba --version
```

With `uv`, the equivalent is:

```bash
uv tool install "sabalang[discord]"
```

With `pip` instead:

```bash
python -m pip install "sabalang[discord]"
```

> To install a development build from git instead of PyPI, use
> `pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@main"`
> (replace `main` with a tag such as `v0.38.0` to pin a version).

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
an OS-wide install. See [Getting started](GETTING_STARTED.en.md) for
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
  log "logged in"
}

command ping {
  description "Check the response time"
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
procedure is in [Getting started](GETTING_STARTED.en.md).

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

## First bot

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

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

The token comes only from the `DISCORD_TOKEN` environment
variable; never write it in code. See
[Getting started](GETTING_STARTED.en.md) for the full setup,
including Discord-side preparation.

## Documentation

The detailed specification lives under `docs/`. The Japanese
documents (`docs/*.ja.md`) are the reference; the English
guide is split as follows.

- [Syntax at a glance](docs/syntax.md) — bot declaration,
  events, slash commands, statements and expressions,
  components, store and schedules, permission declarations
- [Worked examples](docs/worked-examples.md) — ping,
  greeting, panel, and points
- [Safe defaults, CLI, and samples](docs/safe-defaults-cli.md)
- [Target languages, configuration, and pitfalls](docs/runtimes-config.md)
  — the IR and runtimes, configuration, editor support,
  common pitfalls, out of scope, and the playground
- Japanese manual (reference):
  [構文とコマンド](docs/syntax.ja.md) /
  [安全側の既定値・CLI・IRと実行系](docs/reference.ja.md)
  and the other `docs/*.ja.md` files linked from
  [README.md](README.md)
- [Getting started](GETTING_STARTED.en.md) /
  [Troubleshooting](TROUBLESHOOTING.en.md) /
  [Sample index](examples/README.en.md)
- [IR format and runtime tiers](IR.md) /
  [Architecture](ARCHITECTURE.md) /
  [Changelog](CHANGELOG.md) / [Roadmap](ROADMAP.md)

## Development and tests

```bash
python3 scripts/dev.py setup
python3 scripts/dev.py check
```

`scripts/dev.py` provides the same entry points on Windows, macOS,
and Linux (`setup`, `test`, `examples`, `vscode`, `check`). On
Windows, use `py scripts/dev.py check` instead of `python3`.

- Tests run against the fake Discord environment and never connect
  to real Discord. They need no external dependencies; discord.py
  is an optional dependency for real connections only.
- CI (`.github/workflows/ci.yml`) runs the tests and checks every
  example on Python 3.11–3.14 (Ubuntu), Windows (3.12), and macOS
  (3.12), plus the audit and the Go / TypeScript / C# / Java /
  Rust runtime checks. When `runtimes/rust/` or the build
  definitions change, it also builds and smoke-tests the Rust
  standalone binary on four platforms (linux/amd64, linux/arm64,
  windows/amd64, darwin/arm64) through the reusable workflow
  shared with releases.
- The fake-Discord test API (`FakeDiscord`) can dispatch messages,
  commands, component presses, and events, advance time, and
  inspect replies, store writes, and moderation actions without a
  connection; see the Japanese manual for the full surface.
- See [CONTRIBUTING.md](CONTRIBUTING.md) for how changes are made
  (issues, pull requests, commit conventions, versioning).
- The changelog is [CHANGELOG.md](CHANGELOG.md); plans are in
  [ROADMAP.md](ROADMAP.md).

## Support and security

- [Support](SUPPORT.en.md) — where to look first and what to include
  when asking for help
- [Security policy](SECURITY.en.md) — how to report a vulnerability
  without exposing a token
- [Troubleshooting](TROUBLESHOOTING.en.md) — symptom-by-symptom fixes

## Links

- Official site: https://sabalang.vercel.app
- [Getting started](GETTING_STARTED.en.md) /
  [はじめに](GETTING_STARTED.md)
- [Japanese manual (reference)](README.md) /
  [English guide](docs/syntax.md)
- [Sample index](examples/README.en.md) /
  [サンプル索引](examples/README.md)
- [Troubleshooting](TROUBLESHOOTING.en.md) /
  [トラブルシューティング](TROUBLESHOOTING.md)
- [IR format and runtimes](IR.md)
- [Architecture](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.en.md) /
  [コントリビューション](CONTRIBUTING.md)
- [VS Code extension](https://github.com/sabalang/vscode-sabalang)
- [Support](SUPPORT.en.md) / [Security policy](SECURITY.en.md)

## License

MIT License ([LICENSE](LICENSE)).
