# Target languages, configuration, and pitfalls

> Part of the English guide. The Japanese documents under `docs/*.ja.md` are the reference; start from [README.md](../README.md).

SabaLang compiles to a shared intermediate representation (IR
version 5, JSON), and each language runtime reads the same IR.
`saba recompile` generates a runnable project in a major language,
with the program embedded in the target-language source and the
runtime bundled, keeping the same safety mechanisms (token only
from the environment, mentions disabled by default, instruction
limit of 10,000, no arbitrary code execution or unrestricted file /
network / process access).

| Target | `saba recompile --to` | IR runtime | Real Discord connection |
|---|---|---|---|
| Python | `python` | reference implementation | Yes |
| Node.js | `node` | `runtimes/node/` | Yes |
| TypeScript | `typescript` | `runtimes/typescript/` | Yes |
| Go | `go` | `runtimes/go/` | Yes |
| C# | `csharp` | `runtimes/csharp/` | Yes |
| Java | `java` | `runtimes/java/` | Yes |
| Rust | `rust` | `runtimes/rust/` | Yes |

The IR covers store, schedule, modal, command groups, context
menus, prefix commands, reminders, and history; embed, button,
select-menu, poll, and paging payloads; `edit_message` and
`typing`; index assignment; and pure string, number, record, list,
and datetime builtins. Voice statements are part of the IR too: every runtime records
the same canonical dry-run actions and voice-state transitions,
and on a real connection the non-Python runtimes delegate voice
operations to a shared localhost sidecar (`saba voice-sidecar`,
bearer token required, operation allowlist, guild/channel
re-validation; see VOICE_SIDECAR.md). Syntax outside the IR
subset (attachments, Components V2 layouts, moderation, thread,
and similar Discord operations) stops recompilation with a
Japanese error explaining the cause and the next step; it is never
silently dropped, and the Python version runs that code as-is. The
generated project's own `README.md` explains how to run it. See
[IR.md](../IR.md) for the format and coverage. Numbers use one
canonical notation in every runtime (the same shape as
JavaScript's `String(number)` / `JSON.stringify(number)`):
integral values have no decimal point (`1.0` is written `1`),
`-0` is `0`, and exponent notation is used only for magnitudes
of `1e21` or more, or below `1e-6` (for example `1e+21` and
`1.5e-7`, while `0.00001` stays in fixed notation). This applies
to `to_text`, dry-run action JSON (including dictionary key
order), store/history/session/reminder saved values, HTTP `json`
bodies and numeric header/query values, Discord payloads, the
voice sidecar HTTP protocol, LSP messages, and JSON logs, in
every runtime (Python, Node.js, TypeScript, Go, C#, Java, and
Rust). Saba numbers are IEEE 754 binary64 in every runtime:
integers beyond `9007199254740991` (`2^53 - 1`) round to the
nearest binary64 value when they become execution values (for
example `9007199254740993` becomes `9007199254740992`), so keep
Discord IDs and similar large integers as strings. The IR file
itself keeps its existing notation (`1.0` stays `1.0`) so
generated IR remains byte-identical across compilers, and
import-store/migrate-store keep the saved integer text while
transferring files (reading such a value as a Saba number rounds
it as above). LSP request IDs are also kept exact.

```bash
saba compile examples/ir-bot.saba --out ir-bot.ir.json
node runtimes/node/saba-vm.mjs ir-bot.ir.json --dry-run
go run runtimes/go/main.go ir-bot.ir.json --dry-run
saba recompile bot.saba --to go --out mybot-go
```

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
- The store database defaults to a local file next to the `.saba`
  file; pass `--store` / `--shared-store` to `saba run` to choose
  paths.
- Dangerous features are opt-in: for example voice recording needs
  `voice_recording enabled`, and leaving a guild needs
  `guild_leave enabled`.

## Editor support

A VS Code extension lives in the separate repository
[sabalang/vscode-sabalang](https://github.com/sabalang/vscode-sabalang): syntax highlighting,
snippets, completion, hover, diagnostics, formatting, and document
symbols, plus commands to check the current file (`saba check`) and
restart the language server. Completion, hover, diagnostics, and
formatting use the language server built into SabaLang (`saba lsp`,
stdio, standard library only); it never connects to Discord and
never reads or shows secrets such as the token. The extension is
not on the VS Code Marketplace yet, so build a VSIX in the
extension repository, after installing SabaLang itself so that
`saba --version` works:

```bash
git clone https://github.com/sabalang/vscode-sabalang.git
cd vscode-sabalang && python3 scripts/package_vscode.py
code --install-extension dist/sabalang-vscode-0.3.0.vsix
```

Extension settings: `sabalang.enableLanguageServer` (default
`true`; highlighting and snippets work even when disabled),
`sabalang.serverCommand` (default `saba`), and
`sabalang.serverArgs` (default `["lsp"]`). If `saba` is not on your
`PATH`, point `sabalang.serverCommand` at the executable.

From the terminal, look up a name with `saba reference reply`
(declarations, statements, builtins, events, intents, option types,
permissions, reserved words, and CLI commands; the editor's
completion and hover use the same catalog), and format a file with
`saba format bot.saba --check` (or `--write`).

## Common pitfalls

The full table is in [Troubleshooting](../TROUBLESHOOTING.md). The
ones new users hit most:

- **`message.content` is empty.** Declare `message_content` in the
  `bot` declaration and enable "Message Content Intent" in the
  Developer Portal; both sides must agree. The same applies to the
  other privileged intents, `guild_members` and `guild_presences`:
  enable only what you use, or remove unused intents from the code.
- **Slash commands do not appear.** The invite URL needs both the
  `bot` and `applications.commands` scopes. Registration can take
  a few minutes; wait, restart the Discord client, and run
  `saba sync bot.saba` if needed.
- **The command appears but cannot reply.** Check "View Channel"
  and "Send Messages" for the bot role and channel overwrites, and
  add "Embed Links" when using embeds. Read the permission name in
  the error and grant only what is needed; do not fall back to
  "Administrator".
- **`saba` is not found, or discord.py is reported missing.**
  Activate the virtual environment, or run `pipx ensurepath` and
  reopen the terminal. A real connection needs the
  `sabalang[discord]` extra; checks, dry-runs, and tests do not.
- **The token is reported unset, or login fails.** Set
  `DISCORD_TOKEN` in the same terminal that starts the bot. If it
  may have leaked or been copied wrong, reset it under **Bot** →
  **Reset Token** in the Developer Portal and pass the new value
  through the environment only.
- **Installation is refused** with `externally-managed-environment`.
  Do not force an OS-wide install; use `pipx`, `uv tool`, or a
  virtual environment. If `pip` is missing, use `python -m pip`
  (`py -m pip` on Windows).
- **Text is garbled.** Save `.saba` files as UTF-8; on Windows,
  reopen in a new terminal.
- **A component press does nothing.** Temporary components expire
  (180 seconds by default), and `owner_only` components answer only
  to the person who ran the command; both cases show a notice
  rather than an error. Use `persistent` for components that must
  survive a restart, with fixed labels and options.

Before asking for help, run the offline checks; `saba doctor`
never prints the token value:

```bash
saba check bot.saba
saba test .
saba doctor bot.saba
```

## Out of scope and unverified areas

Intentionally out of scope: arbitrary file read/write, direct
async syntax, classes, URL playback, and the dedicated Go Live
screen-sharing stream connection (normal voice-channel video via
`start_video` / `stop_video` in the Rust sidecar is supported,
mock-verified only),
along with raw Gateway events and hybrid commands. These are the
7 unsupported items of the 140-item coverage table; the other 133
are supported.

Real-connection voice receiving can start only with the optional
`sabalang[voice-recv]` dependency; with discord.py alone, joining
to listen explains this in Japanese instead. DAVE-encrypted
received audio is decrypted per speaker through discord.py's
DAVE session before processing. Components V2 and modal file
uploads are implemented as far as discord.py 2.7+ allows.

Verified on a real connection so far: a prototype bot running
commands such as `omikuji`, `game`, `profile`, `ranking`, `quiz`,
and `frame` on real Discord, plus the fixes in v0.20.1-v0.21.0 for
issues found there. Not yet verified on a real connection: another
prototype's connection, voice playback / text-to-speech /
recording, persistent components after a restart, Components V2,
and modal file uploads. Those are verified up to the fake Discord
environment, dry-run, and unit tests. The Unreleased Rust
standalone work is likewise unverified against real Discord:
DAVE-required calls, normal voice-channel video, media file
generation/processing, `run_external`, and Components V2
sending are covered by RFC test vectors, mock Gateway/UDP/HTTP
tests, and generated-file checks only. Unsupported with
explicit errors: DAVE and video in the Go sidecar (use the
Rust or Python sidecar), video in the Python sidecar,
arithmetic-coded and hierarchical JPEG in the Rust media
codecs, and a pure Go/Rust SQLite file-format writer
(deliberately not implemented; see the standalone section).

Plans are in [ROADMAP.md](../ROADMAP.md) and the design in
[ARCHITECTURE.md](../ARCHITECTURE.md).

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
