# Syntax at a glance

> Part of the English guide. The Japanese documents under `docs/*.ja.md` are the reference; start from [README.md](../README.md).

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
