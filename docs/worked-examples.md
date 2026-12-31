# Worked examples

> Part of the English guide. The Japanese documents under `docs/*.ja.md` are the reference; start from [README.md](../README.md).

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
