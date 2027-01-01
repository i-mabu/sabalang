![SabaLang バナー：紺色の波を泳ぐ鯖とチャット吹き出し](assets/sabalang-banner.jpg)

# 🐟 SabaLang

[日本語](README.md) | [English](README.en.md)

Official site: https://sabalang.vercel.app

A small language dedicated to writing Discord bots. Source files use the `.saba` extension and the command is `saba`. Error messages from `saba` itself are in Japanese, with line numbers. Where the English guide differs in detail from the Japanese manual (`docs/*.ja.md`, linked from [README.md](README.md)) and [ARCHITECTURE.md](ARCHITECTURE.md), the Japanese documents take precedence.

| Item | Detail |
|---|---|
| Version | v0.38.1 (latest release) |
| Status | Beta |
| Implementation | Python 3.11+; Go/Rust standalone binaries |
| Distribution | GitHub Releases (standalone binaries + `SHA256SUMS`), PyPI |
| Coverage | 133 of 140 items supported (7 intentionally out of scope) |
| License | MIT |

## Features

| Area | Highlights |
|---|---|
| Commands & events | Events (`on message`, etc.), slash/prefix commands, context menus, autocomplete |
| UI & messages | Buttons, select menus, modals (persistent, double-press locking), embeds, Components V2, polls, threads/forums, reactions |
| Server admin | Members, roles, channels, permission overwrites, AutoMod, audit logs, invites, webhooks, scheduled events |
| Persistence & jobs | SQLite store, shared store between bots, schedules, reminders |
| Voice & media | VC join/playback/TTS, opt-in recording and transcription, image generation/processing/compositing/frames, attachments |
| Safe defaults | Token from environment variable only, mentions disabled by default, permission declarations required for risky actions, explicit HTTP host allowlist ([details](docs/safe-defaults-cli.md)) |
| Offline checks | `saba check`, `saba run --dry-run`, and `saba test` against a fake Discord environment |
| Playground | Browser playground at https://sabalang.vercel.app/playground (never connects to Discord or sends input anywhere) |

Typo suggestions (up to three candidates) cover intents, permissions, option types, events, and declarations. See [Out of scope and unverified areas](docs/runtimes-config.md#out-of-scope-and-unverified-areas) for intentionally omitted features.

## Start here

| Step | Action | Link |
|---|---|---|
| 1 | Install SabaLang and run `saba new`, `saba check`, `saba test`, and `saba doctor` | [Getting started](GETTING_STARTED.en.md) |
| 2 | Prepare Discord and verify `/ping` in a test server | [GETTING_STARTED.en.md](GETTING_STARTED.en.md) |
| 3 | Explore the 25 samples by purpose-based course | [Sample index](examples/README.en.md) |
| 4 | Look up syntax and worked examples | [Syntax](docs/syntax.md) / [Worked examples](docs/worked-examples.md) |
| 5 | Fix common issues or ask for help | [Troubleshooting](TROUBLESHOOTING.en.md) / [Support](SUPPORT.en.md) |

## Installation

### Choose a method

| Method | Requirement | Best for | Update |
|---|---|---|---|
| **One-line installer (standalone binary)** | None (no Python) | Fast setup and Go/Rust switching | `saba self-update` |
| **Manual download (standalone binary)** | None (no Python) | Pinned versions or offline machines | `saba self-update` |
| **Python package (`pipx` / `uv`)** | Python 3.11+ | Using the reference Python implementation | `pipx upgrade sabalang` / `uv tool upgrade sabalang` |
| **Homebrew / Scoop manifests** | None (templates) | Local testing and future tap/bucket publishing | [packaging/README.md](packaging/README.md) |

### One-line installer (recommended, standalone binary)

Downloads the binary from GitHub Releases, verifies `SHA256SUMS`, installs `saba`, and updates `PATH` unless disabled.

macOS (Apple Silicon) / Linux (amd64 / arm64):

```bash
# Go build (default)
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh

# Rust build
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh -s -- --runtime rust
```

Windows (PowerShell, amd64):

```powershell
# Go build (default)
irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex

# Rust build
$env:SABA_RUNTIME = "rust"; irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex
```

| `install.sh` flag | `install.ps1` parameter | Environment variable | Description |
|---|---|---|---|
| `--runtime go\|rust` | `-Runtime go\|rust` | `SABA_RUNTIME` | Select Go (default) or Rust binary |
| `--version <vX.Y.Z\|latest>` | `-Version <vX.Y.Z\|latest>` | `SABA_VERSION` | Pin a release tag (default: `latest`) |
| `--install-dir <dir>` | `-InstallDir <dir>` | `SABA_INSTALL_DIR` | Override installation directory |
| `--no-modify-path` | `-NoModifyPath` | `SABA_NO_MODIFY_PATH=1` | Do not edit shell/user `PATH` |
| `--dry-run` | `-DryRun` | — | Print plan without downloading or writing |

### Standalone binary comparison

| Item | Go (`saba-<os>-<arch>`) | Rust (`saba-rust-<os>-<arch>`) |
|---|---|---|
| Platforms | `linux-amd64`, `linux-arm64`, `windows-amd64.exe`, `darwin-arm64` | Same 4 platforms |
| Runtime dependency | None (static binary, stdlib only) | None (single binary) |
| IR parity | Byte-identical to Python and Rust | Byte-identical to Python and Go |
| SQLite writes | Distributed build (no cgo) supports read and `migrate-store` only; writes return an explicit error | Uses system `libsqlite3` (or `winsqlite3.dll` on Windows) |
| Voice sidecar (DAVE / video) | Localhost-only with bearer auth (video returns an explicit error) | DAVE core (MLS, encryption, op 21-31) and normal VC video (`start_video` / `stop_video`) wired up; unverified against real Discord |
| Media codecs | Basic support | In-tree PNG/BMP/GIF/JPEG/WebP, animated GIF/WebP, embedded CJK/emoji bitmap font |

<details>
<summary>Notes on SQLite writes, DAVE, and media codecs</summary>

- Existing SQLite databases are integrity-checked before writes, backed up (`<db>.bak-YYYYMMDD-HHMMSS`) before schema changes, and updated in transactions. A pure Go/Rust SQLite file-format writer is deliberately omitted to avoid corrupting shared stores. For Go SQLite writes, build with cgo and `libsqlite3` on Linux/macOS, or use the Rust binary or Python.
- Rust DAVE/voice/video transport is verified with RFC test vectors and mock Gateway/UDP tests only; real-Discord interoperability and bot video display remain unverified. Go Live screen sharing is out of scope, and the hand-written P-256 arithmetic is not constant-time (ephemeral per-call keys only).
- JPEG supports baseline, extended sequential, progressive, and lossless predictive modes (2-16 bit; arithmetic/hierarchical return explicit errors). WebP supports VP8L/VP8 decode and encode (alpha kept in ALPH).

</details>

### Manual downloads and package manager scaffolding

You can also download a binary and `SHA256SUMS` from [GitHub Releases](https://github.com/sabalang/sabalang/releases) and rename the binary to `saba` (`saba.exe` on Windows).

Homebrew Formula (`saba.rb`, `saba-rust.rb`) and Scoop manifest (`saba.json`, `saba-rust.json`) templates live under `packaging/` and are generated from `SHA256SUMS` and attached to releases by `.github/workflows/release.yml` (external tap/bucket repositories are not published yet; see [packaging/README.md](packaging/README.md)).

### Updating (`saba self-update`)

SabaLang never silently overwrites itself. Check or apply updates manually:

```bash
# Check only (no files modified)
saba self-update --check

# Verify SHA-256 and replace the standalone binary (atomic rename on Unix, .old backup on Windows)
saba self-update

# Switch between Go and Rust standalone binaries
saba self-update --runtime rust
```

| Build | Behavior of `saba self-update` |
|---|---|
| Go / Rust standalone | Downloads `SHA256SUMS` and the binary from GitHub Releases, verifies SHA-256, and replaces in place (`--version` and `--runtime` supported) |
| Python package | Checks for a newer release and prints the matching upgrade command (`pipx` / `uv` / `pip`) without modifying files |

### Python package

The full Python CLI requires **Python 3.11 or later**.

| Tool | Command | Notes |
|---|---|---|
| `pipx` (recommended) | `pipx install "sabalang[discord]"` | Isolated environment |
| `uv` | `uv tool install "sabalang[discord]"` | Equivalent to `pipx` |
| `pip` (in a venv) | `python -m pip install "sabalang[discord]"` | Create and activate a virtual environment first |
| Git dev build | `pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@main"` | Replace `main` with a tag like `v0.38.1` to pin |

| Local checkout extra | Command | Purpose |
|---|---|---|
| Base | `pip install .` | Checks, dry-run, and tests (no discord.py) |
| Real Discord | `pip install ".[discord]"` | discord.py 2.7+ (Components V2 and modal uploads) |
| Voice receive | `pip install ".[voice-recv]"` | Voice recording over a real connection |
| Extra image codecs | `pip install ".[image]"` | Image processing beyond PNG |

If `pip` is missing, use `python -m pip` (`py -m pip` on Windows). On `externally-managed-environment`, use `pipx`, `uv tool`, or a virtual environment. During development you can also run `PYTHONPATH=src python -m sabalang.cli --version`.

## CLI quick reference

| Command | Purpose | Example |
|---|---|---|
| `check` | Check syntax and definitions offline | `saba check bot.saba` |
| `compile` | Compile to IR JSON | `saba compile bot.saba --out bot.ir.json` |
| `run` | Run bot (`--dry-run` / `--watch`) | `saba run bot.saba --dry-run` |
| `new` | Scaffold a new bot project | `saba new mybot` |
| `test` | Test against fake Discord | `saba test .` |
| `doctor` | Diagnose environment (hides token) | `saba doctor bot.saba` |
| `sync` | Sync slash command registration only | `saba sync bot.saba` |
| `format` | Format `.saba` files (`--check` / `--write`) | `saba format bot.saba --check` |
| `lsp` | Start language server (stdio) | `saba lsp` |
| `recompile` | Recompile to 7 target languages | `saba recompile bot.saba --to go --out mybot-go` |
| `reference` | Search declarations, statements, built-ins, CLI | `saba reference reply` |
| `import-store` | Import JSON / CSV / SQLite into store | `saba import-store bot.saba --from data.json` |
| `migrate-store` | Migrate SQLite store to JSON (standalone) | `saba migrate-store store.db --out store.json` |
| `voice-sidecar` | Run voice sidecar (localhost only) | `saba voice-sidecar` |
| `self-update` | Check releases and update manually | `saba self-update --check` |

## First bot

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

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

Pass the token only through `DISCORD_TOKEN` (never write it in code). See [Getting started](GETTING_STARTED.en.md) for Discord Developer Portal setup.

| Environment | Token and launch command |
|---|---|
| Windows (PowerShell) | `$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput; saba doctor bot.saba; saba run bot.saba` |
| Windows (Command Prompt) | `set /p DISCORD_TOKEN=Discord Bot Token:` then `saba doctor bot.saba` and `saba run bot.saba` |
| macOS / Linux | `read -rsp "Discord Bot Token: " DISCORD_TOKEN && echo && export DISCORD_TOKEN && saba run bot.saba` |

If slash commands do not appear right away, wait a few minutes, restart Discord, verify both `bot` and `applications.commands` scopes, and run `saba sync bot.saba`.

## Documentation

| Category | Document | Contents |
|---|---|---|
| Start | [Getting started](GETTING_STARTED.en.md) / [はじめに](GETTING_STARTED.md) | Installation, Discord setup, first bot |
| Start | [Sample index](examples/README.en.md) / [サンプル索引](examples/README.md) | 25 samples grouped by course |
| Guide (EN) | [Syntax](docs/syntax.md) / [Worked examples](docs/worked-examples.md) | Syntax outline and walkthroughs |
| Guide (EN) | [Safe defaults and CLI](docs/safe-defaults-cli.md) | Safety model, CLI, and samples |
| Guide (EN) | [Runtimes and config](docs/runtimes-config.md) | IR, runtimes, config, out of scope |
| Reference (JA) | [構文とコマンド](docs/syntax.ja.md) / [安全側の既定値・CLI](docs/reference.ja.md) | Canonical Japanese manual |
| Packaging | [packaging/README.md](packaging/README.md) | Homebrew / Scoop templates and generator |
| Design | [IR.md](IR.md) / [ARCHITECTURE.md](ARCHITECTURE.md) | IR format and architecture |
| Project | [CHANGELOG.md](CHANGELOG.md) / [ROADMAP.md](ROADMAP.md) | Changes and plans |
| Help | [SUPPORT.en.md](SUPPORT.en.md) / [SECURITY.en.md](SECURITY.en.md) / [Troubleshooting](TROUBLESHOOTING.en.md) | Support, security policy, and fixes |
| Editor | [VS Code extension](https://github.com/sabalang/vscode-sabalang) | Highlighting, completion, diagnostics |

## Development and tests

```bash
python3 scripts/dev.py setup
python3 scripts/dev.py check
```

Use `py scripts/dev.py check` on Windows. Tests run against the fake Discord environment with no external dependencies. CI (`.github/workflows/ci.yml`) checks Python 3.11-3.14 (Ubuntu), Windows, macOS, lint/type checks, audits, and all runtimes (Go, Node.js, TypeScript, C#, Java, Rust). When `runtimes/rust/` or build definitions change, it also runs the four-platform Rust standalone build/smoke matrix. See [CONTRIBUTING.en.md](CONTRIBUTING.en.md) / [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

MIT License ([LICENSE](LICENSE)).
