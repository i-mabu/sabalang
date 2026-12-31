# 📌 Troubleshooting

![SabaLang illustration: mackerel with a speech bubble, audio waveform, and shield](assets/sabalang-docs.jpg)

[日本語](TROUBLESHOOTING.md) | [English](TROUBLESHOOTING.en.md)

First, run these offline checks. `saba doctor` never prints the
token value.

```bash
saba check bot.saba
saba test .
saba doctor bot.saba
```

## By symptom

| Symptom | Common cause | Fix |
|---|---|---|
| `python` / `python3` / `py` not found | Python is not installed, or not on `PATH` | Install Python 3.11 or later. On Windows try `py --version`, and enable "Add python.exe to PATH" when reinstalling if needed |
| Python is too old | Python 3.10 or earlier | Install Python 3.11 or later. On Windows, check a specific version with `py -3.11 --version` |
| `pip` not found | Only `pip` is missing from `PATH` | Use `python -m pip` (`py -m pip` on Windows) |
| `No module named pip` | pip itself is not installed | Reinstall Python, or try `python -m ensurepip --upgrade` |
| `externally-managed-environment` | OS-wide installs are restricted | Do not force the install. Use `pipx`, `uv tool`, or a virtual environment |
| `saba` not found | The install location is not on `PATH`, or the virtual environment is inactive | Activate the virtual environment. With `pipx`, run `pipx ensurepath` and reopen the terminal |
| discord.py is reported missing | Installed without the connection extra | Reinstall with `sabalang[discord]`. It is not needed for checks, dry-runs, and tests |
| Token is reported unset | `DISCORD_TOKEN` was not passed to the same terminal | Set it in the same terminal that starts the bot, following [Getting started](GETTING_STARTED.en.md) |
| Invalid token / login fails | Copying mistake, an old value after a reset, or another app's token | Reset the token under **Bot** → **Reset Token** in the Developer Portal and pass the new value through the environment |
| Privileged intent is reported disabled | The code and the Developer Portal disagree | Enable only the intents you use (`message_content`, `guild_members`, `guild_presences`) under "Privileged Gateway Intents", or remove unused intents from the code |
| Message content is empty | `message_content` is missing in code or in the portal | Declare `message_content` in the `bot` declaration and enable "Message Content Intent" in the portal |
| Slash commands do not appear | Missing scope, just synced, or a stale client view | Check that the invite URL has both `bot` and `applications.commands`, wait a few minutes, restart Discord, and run `saba sync bot.saba` if needed |
| The command appears but cannot reply | Missing channel permissions | Check "View Channel" and "Send Messages" for the bot role and channel overwrites. Add "Embed Links" when using embeds |
| Permission error | The caller or the bot lacks a declared permission or role | Read the permission name in the error and grant only what is needed. Do not fall back to "Administrator" |
| The bot stays offline | The process stopped, the token is invalid, or intents disagree | Read the terminal error and check settings with `saba doctor bot.saba`. Keep the terminal open while the bot runs |
| Text is garbled | Terminal encoding | Save `.saba` files as UTF-8. On Windows, reopen in a new terminal |

## If you leaked a token

1. Reset it immediately under **Bot** → **Reset Token** in the
   Developer Portal.
2. Remove the old value from environment variables, `.env` files,
   CI, and server secrets.
3. Pass the new value through the environment only, never through
   code or Git.
4. If it entered Git, resetting comes first; deleting it from
   history alone is not enough.

## Still stuck

Collect the following and open one GitHub issue per small topic.
Never paste a real token or personal information.

- The output of `saba --version`
- Your OS and Python version
- The results of `saba check bot.saba` and `saba doctor bot.saba`
- The full error message, with the token masked
- The command you ran and the behavior you expected
