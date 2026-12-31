# Safe defaults, CLI, and samples

> Part of the English guide. The Japanese documents under `docs/*.ja.md` are the reference; start from [README.md](../README.md).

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
sample, is [examples/README.en.md](../examples/README.en.md)
([Japanese](../examples/README.md)). Read in this order first:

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
