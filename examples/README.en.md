# 📌 Sample index

[English](README.en.md) | [日本語](README.md)

An index for finding samples by purpose. Every file can be checked
as-is with `saba check` and `saba test`. Samples with an expectation
file (`<name>.test.json`) also have their expected output verified
by `saba test examples`. The Japanese index
([README.md](README.md)) is the reference; where the two differ,
the Japanese index and the Japanese manual under
`../docs/*.ja.md` (linked from
[../README.ja.md](../README.ja.md)) take precedence.

## How to check

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba test examples
```

## How to read this index

- Difficulty has four levels: Beginner, Basic, Intermediate, and
  Advanced
- "Required intents" are what the code declares for a real
  connection. Privileged intents must also be enabled in the
  Developer Portal
- "Main permissions" are the representative permissions needed on
  a real connection. Check the exact shortage with the guidance
  from `saba check` and `saba doctor`
- No sample needs a token for checking, dry-run, or tests. A real
  connection needs the `DISCORD_TOKEN` environment variable for
  every sample
- Grant only the permissions that are needed; do not paper over a
  shortage with "Administrator"

## Reading order

1. `ping.saba` — the shape of commands and replies
2. `greeting.saba` — message events and privileged intents
3. `panel.saba` — buttons, select menus, and modals
4. `points.saba` — persistence and schedules
5. Then choose from the remaining samples by the feature you want

## By purpose

| Order | File | Difficulty | Purpose / main features | Required intents | Main permissions |
|---:|---|---|---|---|---|
| 1 | `ping.saba` | Beginner | Your first bot. ping / echo, `bot.ping`, `bot.uptime` | `guilds` | View Channel, Send Messages |
| 2 | `greeting.saba` | Beginner | Greeting replies to messages | `guilds`, `guild_messages`, `message_content` (privileged) | View Channel, Send Messages |
| 3 | `panel.saba` | Basic | UI components: buttons, select menus, modals | `guilds` | View Channel, Send Messages |
| 4 | `points.saba` | Basic | Saving to the store and scheduled execution | `guilds`, `guild_messages`, `message_content` (privileged) | View Channel, Send Messages |
| 5 | `commands.saba` | Basic | Subcommands, context menus, autocomplete, cooldowns, prefix commands | `guilds`, `guild_messages`, `direct_messages`, `message_content` (privileged) | Manage Guild (only for the relevant commands) |
| 6 | `command-options.saba` | Basic | Reserved-word names, option order, `integer` / `text_channel` types | `guilds` | View Channel, Send Messages |
| 7 | `messages.saba` | Basic | Messages, embeds, Components V2, modals, polls | `guilds`, `guild_messages`, `message_content` (privileged) | Send Messages, Embed Links |
| 8 | `games.saba` | Basic | Random numbers, lists, functions, aggregation, history | `guilds`, `guild_messages`, `message_content` (privileged) | View Channel, Send Messages |
| 9 | `shared-points.saba` | Intermediate | Sharing a database between bots with the shared store | `guilds`, `guild_messages`, `message_content` (privileged) | View Channel, Send Messages |
| 10 | `settings.saba` | Intermediate | Bot-only permission declarations, reading environment variables, bot-owner checks | `guilds`, `guild_members` (privileged) | Manage Roles (only for the relevant operations) |
| 11 | `moderation.saba` | Intermediate | Server administration (member, role, and channel operations) | `guilds`, `guild_members` (privileged), `guild_messages`, `message_content` (privileged), `guild_reactions`, `guild_voice_states` | Manage Roles, Manage Messages, Moderate Members, Kick Members, Ban Members |
| 12 | `community.saba` | Intermediate | Events, members, roles, channels, invites, webhooks | `guilds`, `guild_members` (privileged), `guild_messages`, `message_content` (privileged), `guild_invites`, `guild_emojis_and_stickers`, `guild_presences` (privileged), `guild_typing`, `guild_webhooks`, `guild_scheduled_events`, `auto_moderation_configuration`, `auto_moderation_execution`, `guild_moderation` | Manage Nicknames, Manage Roles, Manage Channels, Create Instant Invite, Manage Webhooks |
| 13 | `threads.saba` | Intermediate | Threads, forums, stages, scheduled events, AutoMod | `guilds`, `guild_members` (privileged), `guild_messages`, `message_content` (privileged), `guild_scheduled_events`, `auto_moderation_configuration`, `auto_moderation_execution`, `guild_moderation`, `guild_emojis_and_stickers` | Create Public Threads, Send Messages in Threads, Manage Threads, Manage Channels, Manage Events, Manage Guild |
| 14 | `media.saba` | Intermediate | Attachments, images, reactions, recording, permission overwrites | `guilds`, `guild_members` (privileged), `guild_messages`, `message_content` (privileged), `guild_reactions`, `guild_emojis_and_stickers`, `guild_voice_states` | Attach Files, Embed Links, Create Expressions, Use External Stickers |
| 15 | `voice.saba` | Intermediate | Voice join, playback, text-to-speech | `guilds`, `guild_messages`, `message_content` (privileged), `guild_voice_states` | Connect, Speak |
| 16 | `operations.saba` | Advanced | Store and schedules, operations and error handling, language features (imports the split file `parts/operations_extra.saba`) | `guilds` | View Channel, Send Messages. External HTTP needs an explicit host allowlist |
| 17 | `guild-access.saba` | Advanced | Allowed-guild management (leaving, shared history, environment-variable overrides) | `guilds` | View Channel, Send Messages. Leaving needs the explicit `guild_leave enabled` opt-in |
| 18 | `local-ai.saba` | Advanced | Same-machine AI and transcription integration | `guilds`, `guild_voice_states` | Connect. Local HTTP needs an explicit allowlist |
| 19 | `phase20.saba` | Advanced | Dictionary store values, session state, invite tracking, number formatting | `guilds`, `guild_messages`, `message_content` (privileged), `guild_members` (privileged) | Manage Guild (only for the relevant operations) |
| 20 | `ir-bot.saba` | Advanced | Intermediate representation (IR) support: store, schedule, modal, command groups, context menus, prefix commands, reminders, history, and embed/button payloads shared by every language runtime | `guilds`, `guild_messages`, `message_content` (privileged) | View Channel, Send Messages |
| 21 | `ir-v5-bot.saba` | Advanced | IR v5 host boundary: env, http, leave_guild, actions, sessions, attachments, and send return values shared by every runtime | `guilds`, `guild_members` (privileged), `guild_messages`, `message_content` (privileged), `guild_invites` | View Channel, Send Messages, Attach Files |

| 21 | `welcome.saba` | Basic | Welcome card (join event, embed, saved count) and `/help` guidance | `guilds`, `guild_members` (privileged) | View Channel, Send Messages, Embed Links |
| 22 | `reminder.saba` | Basic | Reminders after N minutes and a daily 9:00 announcement | `guilds` | View Channel, Send Messages |
| 23 | `poll.saba` | Basic | Starting, closing, and checking native Discord polls | `guilds` | Send Polls, Manage Messages |
| 24 | `error-handling.saba` | Basic | Input validation, try/catch, and permission-shortage guidance | `guilds` | View Channel, Send Messages |

## Reading paths by goal

- **First bot**: `ping.saba` → `greeting.saba` → `panel.saba` →
  `points.saba`, checking and dry-running each one offline
- **Richer commands**: `commands.saba` → `command-options.saba` →
  `messages.saba`
- **Games and state**: `games.saba` → `points.saba` →
  `shared-points.saba` → `phase20.saba`
- **Server administration**: `settings.saba` → `moderation.saba` →
  `community.saba` → `threads.saba`
- **Media and voice**: `media.saba` → `voice.saba` →
  `local-ai.saba`
- **Operations and portability**: `operations.saba` →
  `guild-access.saba` → `ir-bot.saba`, then
  [IR.md](../IR.md) for recompiling to other languages

## Design references

- The "findability" of Bot Designer for Discord
  (https://wiki.botdesignerdiscord.com/guides/ifStatements.html),
  which guides per function, and aoi.js
  (https://aoi.js.org/guides/client/commands/), which lists its
  functions, informed this index. No text or code is copied from
  either.
