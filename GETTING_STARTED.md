# 📌 Getting started

[English](GETTING_STARTED.md) | [日本語](GETTING_STARTED.ja.md)

SabaLang is a beginner-friendly language for writing Discord bots
inside a safety mechanism. It does not provide arbitrary code
execution or unrestricted file and network access. Start offline,
then invite one bot to your own test server.

If something does not work, see
[Troubleshooting](TROUBLESHOOTING.md). The full
manual is [README.ja.md](README.ja.md), which takes precedence
where details differ.

## 1. Check Python

SabaLang requires Python 3.11 or later.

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

If Python is missing or too old, install a current version from
[python.org](https://www.python.org/downloads/). On Windows,
enabling "Add python.exe to PATH" makes the `python` command
easier to use.

## 2. Install with one command

For a real Discord connection, `pipx` is recommended because it
installs the command in its own environment.

Windows:

```powershell
py -m pip install --user pipx
py -m pipx ensurepath
pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.1"
```

macOS / Linux:

```bash
python3 -m pip install --user pipx
python3 -m pipx ensurepath
pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.1"
```

With `uv`, the equivalent is:

```bash
uv tool install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.1"
```

Without `pipx` or `uv`, use a virtual environment.

Windows:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.1"
```

macOS / Linux:

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.1"
```

If you downloaded the wheel (`.whl`) from a GitHub Release, you can
also install it from the download folder:

```bash
python -m pip install "./sabalang-0.37.1-py3-none-any.whl[discord]"
```

Check the installation:

```bash
saba --version
```

### Updating, verifying, and uninstalling

To update, install the newer tagged version the same way you
installed the current one, then check `saba --version` again and
run `saba check bot.saba` and `saba test .` before reconnecting.
With `pipx`, the equivalent of the install command above is:

```bash
pipx install --force "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.1"
```

When you download a wheel and `SHA256SUMS` from a GitHub Release,
verify the download before installing it. On macOS / Linux:

```bash
sha256sum -c SHA256SUMS
```

On Windows (PowerShell), compare the printed hash with the line
for the wheel in `SHA256SUMS`:

```powershell
Get-FileHash .\sabalang-0.37.1-py3-none-any.whl -Algorithm SHA256
```

To uninstall, use the tool you installed with:
`pipx uninstall sabalang`, `uv tool uninstall sabalang`, or
`python -m pip uninstall sabalang` inside the virtual environment.
Uninstalling does not delete your bot project, its store database,
or the `DISCORD_TOKEN` environment variable.

### If pip is unavailable or installation is refused

- If only `pip` is missing, use `python -m pip` instead
  (`py -m pip` on Windows)
- If you see `No module named pip`, reinstall Python or try
  `python -m ensurepip --upgrade`
- If you see `externally-managed-environment`, do not force an
  OS-wide install; use `pipx`, `uv tool`, or a virtual environment
- On a managed computer, follow the administrator's rules first

Checks, dry-runs, and tests do not need discord.py. For offline
use only, install without `[discord]`.

## 3. Create your first bot

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

- `saba new` creates `bot.saba` and test expectations
- `saba check` checks syntax and definitions without connecting
- `saba test .` runs against a fake Discord environment
- `saba recompile bot.saba --to go --out mybot-go` recompiles to a project in a major language (Python / Node.js / TypeScript / Go / C# / Java / Rust); see the generated `README.md` for how to run it
- `saba doctor bot.saba` diagnoses the environment and settings
  without printing the token value
- `saba run --dry-run ...` shows the command reply offline
- `saba reference reply` looks up a declaration, statement, or
  built-in by name
- `saba format bot.saba --check` checks formatting without
  rewriting the file

If you use VS Code, an extension with highlighting, snippets,
completion, hover, diagnostics, and formatting is in
[sabalang/vscode-sabalang](https://github.com/sabalang/vscode-sabalang). It is not on the
Marketplace yet; build a VSIX from the repository and install it
with `code --install-extension`.

## 4. Prepare Discord

Use a test server where only you are present for the first run.

1. Open the
   [Discord Developer Portal](https://discord.com/developers/applications)
   and create an application with "New Application"
2. Open "Bot" and add a bot
3. Use "Reset Token" to get the token. Treat it like a password:
   never put it in code, Git, chat, or screenshots
4. Only if `bot.saba` declares a privileged intent, enable the
   matching item under "Privileged Gateway Intents"
   - `message_content` is "Message Content Intent"
   - `guild_members` is "Server Members Intent"
   - `guild_presences` is "Presence Intent"
   - The default `saba new mybot` uses only `guilds`, so no
     privileged intent is needed
5. Open "OAuth2" → "URL Generator"
6. Select both `bot` and `applications.commands` scopes
7. Select only the bot permissions you need. For the first bot,
   start with "View Channel" and "Send Messages". Do not grant
   "Administrator"
8. Open the generated URL and invite the bot to your test server

If the token was shown to someone, committed to Git, or visible in
a screen share, reset it immediately under "Bot" → "Reset Token".
The old token stops working.

## 5. Pass the token and connect

Pass the token only through the `DISCORD_TOKEN` environment
variable. Never write it in code. These examples avoid echoing it
where the shell supports that.

Windows (PowerShell):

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

Run `/ping` in your test server. A `pong` reply means it works.
Press `Ctrl+C` in the terminal to stop the bot.

Slash commands can take a little while to appear after
registration. If `/ping` is missing, wait a few minutes, restart
the Discord client, and check that the invite URL included the
`applications.commands` scope. To sync command registration only:

```bash
saba sync bot.saba
```

## 6. What to read next

1. Read `ping.saba`, `greeting.saba`, and `panel.saba` in the
   order shown in the [sample index](examples/README.en.md)
2. Use the syntax outline and examples in [README.md](README.md),
   then read only the feature sections you need in
   [README.ja.md](README.ja.md), the full Japanese manual
3. When something fails, check
   [Troubleshooting](TROUBLESHOOTING.md) and the output of
   `saba doctor bot.saba`

Before inviting the bot to a public server, check that intents and
permissions are minimal, the token is not in code or Git, and the
bot works in your test server.
