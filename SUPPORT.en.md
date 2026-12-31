# 📌 Support

[日本語](SUPPORT.md) | [English](SUPPORT.en.md)

Start with these pages, in order:

1. [Getting started](GETTING_STARTED.en.md) — install SabaLang, create
   a first bot, and connect it to a test server.
2. [Troubleshooting](TROUBLESHOOTING.en.md) — common symptoms and fixes.
3. [Sample index](examples/README.en.md) — runnable samples in
   reading order, with difficulty, intents, and permissions.
4. The [Japanese manual](README.md) is the full reference and
   takes precedence where details differ from the English guide
   ([README.md](README.md)).

Before asking for help, run these offline checks. `saba doctor`
never prints the token value.

```bash
saba --version
saba check bot.saba
saba test .
saba doctor bot.saba
```

If the problem remains, open one GitHub issue per small topic and
include the version, your OS and Python version, the command you
ran, the full error message, and the smallest `.saba` program that
reproduces it. Never paste a real token or personal information;
replace them with dummy values first.

For a possible vulnerability, follow [SECURITY.en.md](SECURITY.en.md)
instead of opening a public issue.
