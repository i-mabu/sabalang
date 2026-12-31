![SabaLang banner: a mackerel swimming through navy digital waves with chat bubbles](assets/sabalang-banner.jpg)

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

The Japanese README ([README.md](README.md)) is the full
manual and the reference. This page is the English guide: it covers
the syntax outline, worked examples, safe defaults, the CLI, the
sample index, target languages, and editor support. Where the two
differ in detail, the Japanese manual and
[ARCHITECTURE.md](ARCHITECTURE.md) take precedence. Error messages
from `saba` itself are in Japanese, with line numbers.

> The standalone binaries and the Rust DAVE/video/media work
> described below ship in **v0.38.0**: use the standalone
> binaries from the GitHub Release (Go `saba-<os>-<arch>` /
> Rust `saba-rust-<os>-<arch>`), or install the Python package
> from PyPI (`pipx install "sabalang[discord]"`). See the
> 0.38.0 section of [CHANGELOG.md](CHANGELOG.md).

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
  [Safe defaults](#safe-defaults) below)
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
[Out of scope and unverified areas](#out-of-scope-and-unverified-areas).

## Start here

New users should read in this order:

1. [Getting started](GETTING_STARTED.en.md) to install SabaLang and
   run `saba new`, `saba check`, `saba test`, and `saba doctor`
2. Prepare Discord and confirm `/ping` in a test server
3. Read samples in the order shown in the
   [sample index](examples/README.en.md) (25 samples, grouped into
   purpose-based courses: first steps, community, storage and
   scheduling, UI parts, and operations and safety)
4. Use the syntax outline and worked examples below, then read only
   the feature sections you need in the Japanese manual
5. Check [Troubleshooting](TROUBLESHOOTING.en.md) when something
   does not work, and [Support](SUPPORT.en.md) before asking for help

## Usage

### Standalone binary (recommended)

From the next release, download the single binary for your platform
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

## Syntax at a glance

A `.saba` file is a set of declarations: one `bot` declaration,
event handlers (`on ...`), commands, modals, stores, and schedules.
There is no `main` function and no `async` / `await`. Statements
run top to bottom inside a handler; `stop` ends only the current
event or command handling. Semicolons are optional.

### Bot declaration and intents

```saba
bot "mybot" {
  intents guilds, guild_messages, message_content
  owner_env "SABA_OWNER_ID"
  env {
    allow "ALLOWED_GUILD_IDS", "NOTIFY_CHANNEL_ID"
  }
}
```

- `intents` uses discord.py intent names as-is. Reading
  `message.content` requires explicitly declaring `message_content`;
  without it, `saba check` reports an error.
- Privileged intents (`message_content`, `guild_members`,
  `guild_presences`) must also be enabled in the Developer Portal.
  Enable only the ones you use.
- `owner_env` / `owner_id` identify the bot owner, and `env allow`
  lists the non-secret environment variables the program may read.
  Secret-looking names are refused even if allowed.
- Dangerous features are opt-in declarations in this block, for
  example `voice_recording enabled` and `guild_leave enabled`.

### Events

```saba
on ready {
  log "started"
}

on message {
  if message.author.bot {
    stop
  }
  if message.content contains "hello" {
    reply "Hello, {member.mention}"
  }
}
```

Common events are `ready`, `message`, `button`, `select`, and
`modal`, plus member, message-edit/delete, reaction, voice-state,
channel, role, and guild join/leave events, and later additions for
bulk delete, threads, invites, emoji and stickers, presence,
typing, webhooks, scheduled events, AutoMod, audit logs, and
disconnect/reconnect. Raw Gateway events are intentionally not
supported. Each event requires specific intents; a missing intent
is a check error (for example `member_join` needs `guild_members`,
`reaction_add` needs `guild_reactions`, and `voice_state` needs
`guild_voice_states`). The bot's own messages are not delivered to
`on message` by default.

Context variables depend on where you are:

| Place | Variables |
|---|---|
| `on ready` | `bot` |
| `on message` | `message`, `author`, `member`, `channel`, `guild`, `bot` |
| `command` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, option names |
| `on button ID` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, `message`, `component` |
| `on select ID` | the above, plus `selected`, `selected_count` |
| `on modal ID` | `interaction`, `member`, `author`, `channel`, `guild`, `bot`, field names |
| `on member_join` etc. | `member`, `guild`, `bot` (update events also `before`, `after`) |
| `on reaction_add` etc. | `reaction`, `message`, `member`, `channel`, `guild`, `bot` |
| `on voice_state` | `member`, `before`, `after`, `channel`, `guild`, `bot` |
| `on channel_create` etc. | `channel`, `guild`, `bot` (update events also `before`, `after`) |
| `on role_create` etc. | `role`, `guild`, `bot` (update events also `before`, `after`) |
| `on guild_join` etc. | `guild`, `bot` |

Useful properties include `message.content`, `member.name`,
`member.display_name`, `member.mention`, `member.bot`,
`channel.name`, `channel.mention`, `guild.name`,
`guild.member_count`, `role.name`, `role.mention`, and on `bot`:
`bot.name`, `bot.id`, `bot.mention`, `bot.ping` (Gateway latency in
milliseconds, `-1` while disconnected), and `bot.uptime` (seconds
since start). A property that does not exist is an error before
execution, reported in Japanese with a line number.

Each entry of `message.embeds` is a record you read with the same
names used when sending an `embed`, via
`dict_get(emb, "title", "")`: `title`, `description`, `url`,
`type`, `color` (`#RRGGBB`), `timestamp`, `footer` /
`footer_icon`, `author` / `author_url` / `author_icon`,
`thumbnail` / `image` (sizes as `thumbnail_width` and friends),
`video`, `provider` / `provider_url`, and `fields` /
`field_count`. Each field is a `name` / `value` / `inline` record.
Missing items come back as empty text, `0`, or an empty list, so no
existence checks are needed. All seven language runtimes use the
same names and shape (outside Python, embeds are currently read on
message receipt and context-menu targets; delete/edit event
coverage itself differs by runtime).

### Slash commands and options

```saba
command echo {
  description "Reply with the input as-is"

  option text: string {
    description "Text to reply with"
    required
  }

  option count: number {
    description "How many times to repeat"
    min 1
    max 10
    default 1
  }

  reply text
}
```

- Option types: `string` / `number` / `integer` / `boolean` /
  `member` / `channel` / `text_channel` / `voice_channel` /
  `role` / `user` / `mentionable` / `attachment`. `integer` accepts
  whole numbers only, `text_channel` only text channels, and
  `voice_channel` only voice channels; `channel` accepts any guild
  channel.
- A `member` / `channel` option can shadow the context variable of
  the same name; the person who ran the command is still available
  as `author`.
- Options may be declared in any order. Discord registration puts
  `required` options first, so SabaLang reorders them at
  registration time (the display order follows registration order).
  Prefix commands take positional arguments, so there `required`
  options are written first, as before.
- Reserved words can be used as command, subcommand, and option
  names (for example `command disable`, `option title: string`);
  quoted forms such as `command "stop"` also work. Operator and
  literal words (`and`, `true`, `none`, ...) cannot be option
  names.
- `default` takes a fixed value only and cannot be combined with
  `required`. `min` / `max` apply to `number` and `integer` only.
- Command names are 1-32 characters of lowercase letters, digits,
  `-`, and `_`. `description` is required for both the command and
  each option (up to 100 characters).
- Beyond plain slash commands there are subcommands and command
  groups, context menus, fixed choices, autocomplete, cooldowns,
  prefix commands, per-guild command sync, execution contexts and
  user installs, and localization. Hybrid commands are intentionally
  not supported. See `examples/commands.saba` and the Japanese
  manual.

### Statements and expressions

```saba
let x = 1 + 2
x = x * 3
if x >= 9 and not false {
  log "big"
} else {
  log "small"
}
reply "a reply"
reply ephemeral "only you can see this"
send channel "send to a channel"
log "a log line"
stop
```

- `reply ephemeral` works inside `command`, `on button`,
  `on select`, and `on modal`.
- Strings support interpolation (`"{member.mention}"`) and the
  escapes `\n`, `\t`, `\"`, `\\`, `\{`, `\}`.
- Values: strings, numbers (`1`, `2.5`), booleans (`true`,
  `false`), and `none`.
- Comparison: `==`, `!=`, `<`, `<=`, `>`, `>=`. Logic: `and`,
  `or`, `not` (short-circuit). Containment:
  `message.content contains "hello"`.
- Arithmetic: `+`, `-`, `*`, `/`, `%`, unary `-`. `+` also
  concatenates strings: `"a" + 1` is `"a1"`.
- Loops, functions, lists, records, string and number builtins,
  date/time handling, and `try` / `catch` are covered in the
  Japanese manual and in `examples/games.saba` and
  `examples/operations.saba`. `while` is capped at 10,000
  iterations, and the overall instruction limit is 10,000.

### Components: buttons, select menus, modals, pages

`reply`, `send`, and `update` can take a block combining content,
an embed, buttons, a select menu, and paging:

```saba
command panel {
  description "Show the control panel"

  reply {
    content "Please choose"
    owner_only
    timeout 180
    embed {
      title "Control panel"
      description "Use a button or the select menu"
      color "#5865F2"
      field "Status" "Running" inline
      footer "SabaLang"
    }
    buttons {
      button yes "Yes" style success
      button docs "Docs" style link url "https://example.com"
    }
    select fruit "Choose a fruit" {
      option "apple" "Apple" "A red fruit"
      option "banana" "Banana" "A yellow fruit"
    }
  }
}

on button yes {
  update "Yes was chosen"
  disable buttons
}

on select fruit {
  reply ephemeral "You chose: {selected}"
}
```

- Button `style` is `primary` / `secondary` / `success` /
  `danger` / `link`. A `link` button needs a `url` and no handler;
  every other button and select menu needs a matching
  `on button ID` / `on select ID`, or checking fails.
- `owner_only` lets only the person who ran the command operate
  the components; anyone else gets a private notice.
- Temporary components expire after 180 seconds by default
  (`timeout seconds` changes it); pressing an expired component
  shows an expiry notice instead of an error.
- `persistent` buttons and select menus keep working after a bot
  restart, so their labels and options must be fixed strings.
  Pressing the same component again while it is still being
  handled returns a "processing" notice instead of running twice.
- `update` rewrites the original message and `disable buttons`
  disables its components; both work only inside `on button` /
  `on select`.
- Embed `color` is `#RRGGBB`. Count and length limits are checked
  before execution.

Modals are declared once and shown from a command or component:

```saba
modal feedback {
  title "Tell us what you think"
  field message {
    label "Feedback"
    style paragraph
    required
    max_length 500
  }
}

command feedback {
  description "Send feedback"
  show_modal feedback
}

on modal feedback {
  reply ephemeral "Thank you: {message}"
}
```

`show_modal` works only inside `command`, `on button`, and
`on select`. A modal has 1-5 fields; field `style` is `short` or
`paragraph`. Paged replies (`pages { page { ... } }`) get previous
/ next buttons and a page number automatically, and cannot be
mixed with `content` / `embed` / `buttons` / `select` in the same
reply. See `examples/panel.saba` and `examples/messages.saba`.

### Store and schedules

Values that survive restarts are declared per scope:

```saba
store member {
  points: number default 0
  rank: string default "beginner"
}

store guild {
  greetings: number default 0
}

store global {
  runs: number default 0
}

on message {
  if message.content contains "hello" {
    guild_store.greetings += 1
    member_store.points += 1
    reply "Points: {member_store.points}"
  }
}

command reset_points {
  description "Reset your points"
  reset member_store.points
  reply ephemeral "Points reset"
}
```

- Three scopes: `member_store` (per member, per guild),
  `guild_store` (per guild; not usable in DMs), and `global_store`
  (one for the whole bot, usable in `on ready`).
- Field types are `string` / `number` / `boolean`, and `default`
  is required. An unset field returns its default; `reset field`
  returns it to the default. Assignment is `=`, `+=`, `-=`; a
  type-mismatched assignment or an undeclared field is a check
  error.
- Another member's store is `member_store_for(member)`; a specific
  guild's is `guild_store_for(guild)`.
- The backing file is SQLite. On a real connection it defaults to
  next to the `.saba` file (for example `bot.store.db`); change it
  with `--store` or the `SABA_STORE_PATH` environment variable.
  In dry-run it stays in memory and creates no file unless
  `--store` is given. Strings are capped at 4,000 characters; never
  store secrets such as tokens.
- Marking a field `shared` (or declaring `store shared member`)
  puts it in the shared store so several bots can share values;
  see `examples/shared-points.saba`.

Schedules run code on a timer:

```saba
schedule morning {
  daily at "07:00" timezone "Asia/Tokyo"
  let channel = guild.channel("general")
  if channel exists {
    send channel "Good morning"
  }
}

schedule heartbeat {
  every 30 minutes
  global
  log "heartbeat"
}
```

The shortest interval is one minute, and runs missed while the bot
was stopped are not replayed. Reminders (delayed one-shot
execution) are also persisted and fire at most once. See
`examples/points.saba`.

### Permission declarations

Dangerous operations are a check error without the matching
`permission` declaration, and guild-only operations also need
`guild_only` (not needed inside guild events such as member join):

| Operation | Required declaration |
|---|---|
| `kick` | `permission kick_members` |
| `ban` / `unban` | `permission ban_members` |
| `timeout` / `remove_timeout` | `permission moderate_members` |
| `add_role` / `remove_role` / `delete_role` / `create_role` / `edit_role` | `permission manage_roles` |
| `delete_channel` / `create_channel` / `rename_channel` / `set_topic` / `edit_channel` | `permission manage_channels` |
| `pin` / `unpin` / `delete_message` / `clear_reactions` | `permission manage_messages` |
| `set_nickname` / `clear_nickname` | `permission manage_nicknames` |
| `set_channel_overwrite` / `clear_channel_overwrite` | `permission manage_roles` |
| `create_invite` | `permission create_instant_invite` |
| `delete_invite` | `permission manage_guild` |
| `create_webhook` / `list_webhooks` / `edit_webhook` / `delete_webhook` | `permission manage_webhooks` |

- A command's `permission` is also required of the person running
  it: on a real connection it becomes Discord's
  `default_permissions`, so people without it do not see the
  command. The bot's own permissions are checked at run time too,
  and a shortage returns a notice instead of failing silently.
- Use `bot_permission` when only the bot needs the permission: the
  command stays visible to everyone, and if the bot lacks the
  permission it replies with a notice and does not run. A dangerous
  operation still needs one of `permission` / `bot_permission`.
- `permission administrator` covers everything but is warned about
  as too strong; declare only what you need. Granting
  `administrator` through a role or overwrite also requires
  `permission administrator`.
- A `guild_only` command cannot be used in DMs, and a command with
  a `permission` declaration cannot run outside a guild.
  Cooldowns count only runs that passed the permission and context
  checks.

## Worked examples

These are shortened from the samples in `examples/`; the sample
files themselves are the runnable versions. Each one can be checked
and dry-run offline, with no token and no Discord connection.

### ping: your first command

From `examples/ping.saba` (intents: `guilds` only):

```saba
bot "pingbot" {
  intents guilds
}

on ready {
  log "logged in"
}

command ping {
  description "Check the response time"
  reply "pong ({bot.ping}ms, up {bot.uptime}s)"
}

command echo {
  description "Reply with the input as-is"

  option text: string {
    description "Text to reply with"
    required
  }

  option quiet: boolean {
    description "Reply so only you can see it"
    default false
  }

  if quiet {
    reply ephemeral text
  } else {
    reply text
  }
}
```

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/ping.saba --command echo --option text=hello
```

### greeting: reacting to messages

From `examples/greeting.saba`. Reading message text needs the
privileged `message_content` intent, declared in code and enabled
in the Developer Portal:

```saba
bot "greetingbot" {
  intents guilds, guild_messages, message_content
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
  description "Say hello"
  reply "Hello, {member.mention}"
}
```

```bash
saba run --dry-run examples/greeting.saba --message "おはよう"
```

### panel: buttons, select menus, and a modal

From `examples/panel.saba` (intents: `guilds` only). The reply
combines an embed, buttons, and a select menu; the handlers below
it receive the presses:

```saba
bot "panelbot" {
  intents guilds
}

modal feedback {
  title "Tell us what you think"
  field message {
    label "Feedback"
    style paragraph
    required
    max_length 500
  }
}

command panel {
  description "Show the control panel"

  reply {
    content "Please choose, {member.mention}"
    owner_only
    timeout 180
    embed {
      title "Control panel"
      description "Use a button or the select menu"
      color "#5865F2"
    }
    buttons {
      button yes "Yes" style success
      button no "No" style danger
      button open_feedback "Feedback" style primary
    }
    select fruit "Choose a fruit" {
      option "apple" "Apple" "A red fruit"
      option "banana" "Banana" "A yellow fruit"
    }
  }
}

on button yes {
  update "Yes was chosen"
  disable buttons
}

on button no {
  update "No was chosen"
  disable buttons
}

on button open_feedback {
  show_modal feedback
}

on select fruit {
  reply ephemeral "You chose: {selected}"
}

on modal feedback {
  reply ephemeral "Thank you: {message}"
}
```

```bash
saba run --dry-run examples/panel.saba --command panel --button yes
saba run --dry-run examples/panel.saba --command panel --select fruit=apple
saba run --dry-run examples/panel.saba --command panel --modal feedback --field message=good
```

### points: persistence and a daily schedule

From `examples/points.saba`. Points are stored per member and
greetings per guild; a schedule posts every morning:

```saba
bot "pointsbot" {
  intents guilds, guild_messages, message_content
}

store member {
  points: number default 0
  rank: string default "beginner"
}

store guild {
  greetings: number default 0
}

on message {
  if message.content contains "おはよう" {
    guild_store.greetings += 1
    member_store.points += 1
    reply "Points: {member_store.points}, greetings here: {guild_store.greetings}"
  }
}

command points {
  description "Check your points"
  reply ephemeral "Points: {member_store.points} ({member_store.rank})"
}

schedule morning {
  daily at "07:00" timezone "Asia/Tokyo"
  let channel = guild.channel("general")
  if channel exists {
    send channel "Good morning. Greetings so far: {guild_store.greetings}"
  }
}
```

```bash
saba run --dry-run examples/points.saba --message "おはよう" --command points --schedule morning
saba run --dry-run examples/points.saba --store /tmp/points.db --command points
```

Dry-run writes no store file unless `--store` is given, so the
first command leaves nothing behind.

## Safe defaults

Safety is the default, not an add-on. The main defaults are:

- The token is accepted only via the `DISCORD_TOKEN` environment
  variable, and its value is never printed. Token-like strings in
  source produce a warning at check time. `saba new` generates no
  token and puts `.env` in `.gitignore`.
- The bot's own messages are not processed by `on message`.
- `@everyone`, `@here`, and role mentions are neutralized on send
  (a zero-width space is inserted). On a real connection mentions
  stay disabled by default; only a send that declares
  `allow_mention` / `allow_mentions` may mention, and only the
  declared targets and kinds. Adding `silent` to a send
  (`send channel "..." silent`, or a `silent` line in a payload
  block) delivers it without a notification sound or push
  notification, while mentions still display. The default is
  unchanged: notifications on.
- Dangerous operations require a `permission` or `bot_permission`
  declaration (see the table above); a shortage returns a Japanese
  notice or error instead of acting. Member search and listing
  require an explicit count with an upper bound and the privileged
  `guild_members` intent; presence access requires
  `guild_presences`.
- Environment variables can be read only when listed in
  `env allow`, and only non-secret settings: token-, key-, and
  connection-string-like names are refused even if allowed, and
  dry-run / tests never read the real environment. If the bot owner
  is unset or malformed, nobody counts as the owner. `env override`
  can replace only declared non-secret settings, values are never
  recorded or shown, and `owner_env` cannot be overridden.
- Bulk delete requires an explicit limit (1-100, which also bounds
  how many messages are scanned) and keeps pinned messages.
  Reading history requires the `read_message_history` declaration
  and polls require `send_polls`. Audit-log fetching requires a
  count, capped at 100.
- Attachments are handled only as relative paths inside the bot
  folder; URLs, absolute paths, `..`, and executable extensions are
  rejected. Sending is limited by extension and to 25,000,000
  bytes per file; downloading defaults to at most 10,000,000 bytes
  and does not overwrite. Received files are never executed. The
  same relative-path rule applies to emoji, sticker, soundboard,
  and guild-image assets, with size limits on a real connection.
  Video/GIF embed URLs must be `https://` and match an allowed
  extension (or Tenor / GIPHY).
- External HTTP requires an explicit host allowlist, HTTPS by
  default, SSRF checks, a timeout, and a response-size limit;
  credentials come only from the environment, and redirects are
  not followed by default. `localhost` is reachable only with an
  exact host:port `allow_local` opt-in; LAN and metadata addresses
  are never opened. Transcription connects to an engine only when
  `SABA_STT_URL` / `SABA_STT_COMMAND` is explicitly set, does not
  follow redirects, refuses metadata destinations, and never shows
  the API key.
- Voice joins with `self_deaf` by default, and playback uses only
  audio files inside the bot folder; URL playback is not possible.
  Voice receiving and recording require the explicit
  `voice_recording enabled` opt-in, `join_voice ... listen`, and a
  `consent_notice`; recording files are deleted by default.
  Text-to-speech and transcription engine settings are never
  shown, and external commands run without a shell.
- Leaving a guild is disabled by default. It needs both the
  `guild_leave enabled` opt-in and an explicit `leave_guild`
  statement naming the target and reason, works only for the guild
  currently being handled, and ends that handler.
- AutoMod rules are created disabled (`enabled: false`) and do
  nothing until explicitly enabled. Invite links default to a
  one-day expiry. Webhook URLs and tokens are never shown or
  recorded. Nothing can be sent from inside `on disconnect`.
- The store file is made owner-readable only where possible, and
  dry-run writes no file by default. Schedules run at most once a
  minute and missed runs are not replayed. Reminders are persisted
  with completion recorded first, so they do not fire twice, and
  count, delay, and argument size are capped.
- `import` reads only `.saba` files under the entry point, and hot
  reload adopts only versions that pass checking. Logs mask
  token-like values. Error notices have mentions disabled and the
  same notice is sent at most once per 60 seconds. Errors are shown
  in Japanese with line numbers.
- Modal file uploads can be limited by count, size, and extension;
  saving one is explicit via `download_attachment`. Shared history
  enters the shared store only where `history shared` is declared,
  and a mismatched `limit` or a missing shared destination is
  rejected at startup.
- Server settings deliberately do not expose high-impact changes
  such as owner transfer, vanity URL, enabling Community, or
  making the guild discoverable.

## CLI

| Command | What it does |
|---|---|
| `saba --version` / `saba --help` | Show the version or help |
| `saba new mybot` | Scaffold a new bot project (`--template` selects a template, for example `points`) |
| `saba check bot.saba` | Static checks without connecting: syntax, definitions, intents, permission declarations |
| `saba run bot.saba` | Run the bot on a real Discord connection (token from `DISCORD_TOKEN`) |
| `saba run --dry-run bot.saba` | Simulate offline against a fake Discord; add `--message`, `--command` with `--option`, `--button`, `--select`, `--modal` with `--field`, `--event`, or `--schedule` to drive it |
| `saba test .` | Run `.test.json` expectations against the fake Discord environment (`saba test examples` runs the samples) |
| `saba doctor bot.saba` | Diagnose environment and configuration without printing the token |
| `saba sync bot.saba` | Sync slash-command registration only, without running the bot |
| `saba import-store bot.saba --from data.json` | Import existing JSON / CSV / SQLite data into the store |
| `saba compile bot.saba --out bot.ir.json` | Emit intermediate-representation (IR) JSON |
| `saba recompile bot.saba --to go --out mybot-go` | Generate a runnable project in a major language |
| `saba reference reply` | Look up a name: declarations, statements, builtins, events, intents, option types, permissions, reserved words, CLI. With no argument it lists the categories |
| `saba format bot.saba --check` | Format indentation, trailing whitespace, blank lines, and the final newline without changing meaning; `--check` exits 1 if formatting is needed, `--write` rewrites the file |
| `saba lsp` | Editor language server over stdio (used by the VS Code extension) |

`--store` and `--shared-store` on `saba run` choose the store and
shared-store file paths. Checking, dry-run, and tests never connect
to Discord and need no token.

## Samples and reading order

The full index, with difficulty, intents, and permissions per
sample, is [examples/README.en.md](examples/README.en.md)
([Japanese](examples/README.md)). Read in this order first:

1. `ping.saba` — commands and replies
2. `greeting.saba` — message events and privileged intents
3. `panel.saba` — buttons, select menus, and modals
4. `points.saba` — store persistence and schedules
5. Then pick by feature:

| File | Difficulty | Covers |
|---|---|---|
| `commands.saba` | Basic | Subcommands, context menus, autocomplete, cooldowns, prefix commands |
| `command-options.saba` | Basic | Reserved-word names, option order, `integer` / `text_channel` types |
| `messages.saba` | Basic | Messages, embeds, Components V2, modals, polls |
| `games.saba` | Basic | Random numbers, lists, functions, aggregation, history |
| `shared-points.saba` | Intermediate | Shared store between bots |
| `settings.saba` | Intermediate | `bot_permission`, environment variables, bot-owner checks |
| `moderation.saba` | Intermediate | Server administration (members, roles, channels) |
| `community.saba` | Intermediate | Events, members, roles, channels, invites, webhooks |
| `threads.saba` | Intermediate | Threads, forums, stages, scheduled events, AutoMod |
| `media.saba` | Intermediate | Attachments, images, reactions, recording, permission overwrites |
| `voice.saba` | Intermediate | Voice join, playback, text-to-speech |
| `operations.saba` | Advanced | Store and schedules, operations and error handling, language features (imports `parts/operations_extra.saba`) |
| `guild-access.saba` | Advanced | Allowed-guild management (leaving, shared history, env overrides) |
| `local-ai.saba` | Advanced | Same-machine AI and transcription integration |
| `phase20.saba` | Advanced | Dictionary store values, session state, invite tracking, number formatting |
| `ir-bot.saba` | Advanced | The IR subset shared by all language runtimes |
| `welcome.saba` | Basic | Welcome card and `/help` guidance |
| `reminder.saba` | Basic | Reminders and a daily announcement |
| `poll.saba` | Basic | Native Discord polls |
| `error-handling.saba` | Basic | Input validation, try/catch, permission guidance |

Every sample passes `saba check`, and samples with a
`<name>.test.json` expectation file are verified by
`saba test examples`. No sample needs a token for checking,
dry-run, or tests; a real connection needs `DISCORD_TOKEN` for
every sample. Grant only the permissions a sample needs; do not
paper over a shortage with "Administrator".

## Target languages and the IR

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
[IR.md](IR.md) for the format and coverage. Numbers use one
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

The full table is in [Troubleshooting](TROUBLESHOOTING.en.md). The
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
environment, dry-run, and unit tests. The v0.38.0 Rust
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

Plans are in [ROADMAP.md](ROADMAP.md) and the design in
[ARCHITECTURE.md](ARCHITECTURE.md).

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
- See [CONTRIBUTING.en.md](CONTRIBUTING.en.md) for how changes are made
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
- [Japanese manual (reference)](README.md)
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
