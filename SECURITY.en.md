# 📌 Security policy

![SabaLang illustration: mackerel with a speech bubble, audio waveform, and shield](assets/sabalang-docs.jpg)

[日本語](SECURITY.md) | [English](SECURITY.en.md)

## Supported versions

Only the latest release is supported. Please update to the latest
release before reporting a problem, and include the version shown by
`saba --version` in your report.

## Reporting a vulnerability

Do not open a public issue for a vulnerability, and never include a
real Discord token, password, or personal information in a report.

Use GitHub's private vulnerability reporting for this repository
(the **Security** tab, then **Report a vulnerability**) when it is
available. Describe the affected version, the smallest `.saba`
program that reproduces the problem, what you expected, and what
happened instead. Replace tokens and IDs with dummy values.

If you leaked a Discord bot token, reset it immediately in the
Discord Developer Portal under **Bot** → **Reset Token**. Removing
the token from Git history alone is not enough.

## Safe defaults

SabaLang is a beginner-friendly language that runs inside a safety
mechanism. In particular:

- The bot token is read only from the `DISCORD_TOKEN` environment
  variable and is never visible to `.saba` programs.
- Mentions are disabled unless a program explicitly allows them.
- Arbitrary code execution and unrestricted file, network, process,
  and environment access are not provided.
- Dangerous features are opt-in and stay off by default.

A report that shows a way around these defaults is treated as a
security issue.
