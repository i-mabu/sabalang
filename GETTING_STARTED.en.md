# 📌 Getting started

![SabaLang illustration: mackerel with a speech bubble, audio waveform, and shield](assets/sabalang-docs.jpg)

[日本語](GETTING_STARTED.md) | [English](GETTING_STARTED.en.md)

SabaLang is a beginner-friendly language for writing Discord bots inside a safety mechanism. It does not provide arbitrary code execution or unrestricted file and network access. Start offline, then invite one bot to your own test server.

If something does not work, see [Troubleshooting](TROUBLESHOOTING.en.md). The full manual is [README.md](README.md), which takes precedence where details differ.

## 1. Choose an installation method

The latest release is **v0.38.0**. You can install either a standalone binary (Go/Rust, no Python required) or the Python package (Python 3.11 or later).

| Method | Requirement | Best for |
|---|---|---|
| Standalone binary (one-line installer) | None | Fastest setup or Go/Rust switching |
| Python package (`pipx` / `uv` / `venv`) | Python 3.11+ | Using the reference Python implementation |

## 2. Install

### A. Standalone binary (one-line installer)

Verifies `SHA256SUMS`, places `saba`, and updates `PATH` automatically unless opted out.

```bash
# macOS (Apple Silicon) / Linux — Go build (default)
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh

# Rust build
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh -s -- --runtime rust
```

```powershell
# Windows (PowerShell) — Go build (default)
irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex

# Rust build
$env:SABA_RUNTIME = "rust"; irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex
```

### B. Python package

Check Python first. If missing or older than `Python 3.11`, install it from [python.org](https://www.python.org/downloads/) (on Windows, enable "Add python.exe to PATH").

| Environment | Version check |
|---|---|
| Windows (PowerShell or Command Prompt) | `py --version` / `py -m pip --version` |
| macOS / Linux | `python3 --version` / `python3 -m pip --version` |

For a real Discord connection, `pipx` is recommended:

```powershell
# Windows (pipx)
py -m pip install --user pipx
py -m pipx ensurepath
pipx install "sabalang[discord]"
```

```bash
# macOS / Linux (pipx)
python3 -m pip install --user pipx
python3 -m pipx ensurepath
pipx install "sabalang[discord]"
```

With `uv`, a virtual environment, or a downloaded wheel:

| Tool | Command |
|---|---|
| `uv` | `uv tool install "sabalang[discord]"` |
| venv (Windows) | `py -m venv .venv` → `.venv\Scripts\Activate.ps1` → `python -m pip install "sabalang[discord]"` |
| venv (macOS / Linux) | `python3 -m venv .venv` → `. .venv/bin/activate` → `python -m pip install "sabalang[discord]"` |
| Local wheel | `python -m pip install "./sabalang-0.38.0-py3-none-any.whl[discord]"` |

Checks, dry-runs, and tests do not need discord.py (omit `[discord]` for offline use). Verify the install:

```bash
saba --version
```

### Updating, verifying, and uninstalling

After updating, check `saba --version` and run `saba check bot.saba` and `saba test .` before reconnecting.

| Action | Standalone binary | Python package |
|---|---|---|
| Check for updates | `saba self-update --check` | `saba self-update --check` |
| Update | `saba self-update` (manual, SHA-256 verified) | `pipx upgrade sabalang` / `uv tool upgrade sabalang` |
| Switch Go / Rust | `saba self-update --runtime rust` | Use `install.sh` / `install.ps1` |
| Verify checksum (macOS / Linux) | `sha256sum -c SHA256SUMS` | `sha256sum -c SHA256SUMS` |
| Verify checksum (Windows) | `Get-FileHash .\saba-windows-amd64.exe -Algorithm SHA256` | `Get-FileHash .\sabalang-0.38.0-py3-none-any.whl -Algorithm SHA256` |
| Uninstall | Delete the installed `saba` (`saba.exe`) | `pipx uninstall sabalang` / `uv tool uninstall sabalang` / `python -m pip uninstall sabalang` |

Uninstalling does not delete your bot project, its store database, or the `DISCORD_TOKEN` environment variable.

### If pip is unavailable or installation is refused

| Symptom | Fix |
|---|---|
| `pip` missing | Use `python -m pip` (`py -m pip` on Windows) |
| `No module named pip` | Reinstall Python or try `python -m ensurepip --upgrade` |
| `externally-managed-environment` | Use `pipx`, `uv tool`, or a virtual environment instead of forcing OS-wide install |
| Managed computer | Follow your administrator's rules first |

## 3. Create your first bot

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

| Command | Purpose |
|---|---|
| `saba new mybot` | Create `bot.saba` and test expectations |
| `saba check bot.saba` | Check syntax and definitions offline |
| `saba test .` | Run against a fake Discord environment |
| `saba doctor bot.saba` | Diagnose environment and settings (hides token) |
| `saba run --dry-run bot.saba --command ping` | Preview command reply offline |
| `saba recompile bot.saba --to go --out mybot-go` | Recompile to a project in 7 major languages |
| `saba reference reply` | Look up declarations, statements, built-ins, or CLI commands |
| `saba format bot.saba --check` | Check formatting without modifying files |

The VS Code extension lives in [sabalang/vscode-sabalang](https://github.com/sabalang/vscode-sabalang) (build a VSIX and install via `code --install-extension`).

## 4. Prepare Discord

Use a test server where only you are present for the first run.

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) and click "New Application"
2. Open "Bot" and add a bot
3. Use "Reset Token" to copy the token (treat it like a password; never put it in code, Git, chat, or screenshots)
4. Enable only the privileged intents declared in `bot.saba` under "Privileged Gateway Intents"

| Declaration in `bot.saba` | Developer Portal toggle | Needed for `saba new mybot` |
|---|---|---|
| `message_content` | Message Content Intent | No |
| `guild_members` | Server Members Intent | No |
| `guild_presences` | Presence Intent | No |
| `guilds` | (not privileged) | Yes (default) |

5. Open "OAuth2" → "URL Generator" and select both `bot` and `applications.commands` scopes
6. Select minimal bot permissions (for example "View Channel" and "Send Messages"; do not grant "Administrator")
7. Open the generated URL and invite the bot to your test server

If the token leaks or is committed to Git, reset it immediately under "Bot" → "Reset Token".

## 5. Pass the token and connect

Pass the token only through the `DISCORD_TOKEN` environment variable.

| Environment | Commands |
|---|---|
| Windows (PowerShell) | `$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput` → `saba doctor bot.saba` → `saba run bot.saba` |
| Windows (Command Prompt) | `set /p DISCORD_TOKEN=Discord Bot Token:` → `saba doctor bot.saba` → `saba run bot.saba` |
| macOS / Linux | `read -rsp "Discord Bot Token: " DISCORD_TOKEN; echo; export DISCORD_TOKEN` → `saba doctor bot.saba` → `saba run bot.saba` |

Run `/ping` in your test server; a `pong` reply means it works. Press `Ctrl+C` to stop.

If `/ping` does not appear immediately, wait a few minutes, restart Discord, and verify the `applications.commands` scope. To sync command registration only:

```bash
saba sync bot.saba
```

## 6. What to read next

| Step | Document |
|---|---|
| 1 | Read `ping.saba`, `greeting.saba`, and `panel.saba` in the [sample index](examples/README.en.md) |
| 2 | Browse [README.md](README.md) and the feature guides you need |
| 3 | Check [Troubleshooting](TROUBLESHOOTING.en.md) and `saba doctor bot.saba` when something fails |

Before inviting the bot to a public server, verify that intents and permissions are minimal, the token is not in code or Git, and the bot works in your test server.
