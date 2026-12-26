# 📌 Security policy / セキュリティポリシー

[English](#english) | [日本語](#日本語)

## English

### Supported versions

Only the latest release is supported. Please update to the latest
release before reporting a problem, and include the version shown by
`saba --version` in your report.

### Reporting a vulnerability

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

### Safe defaults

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

## 日本語

### 対象バージョン

サポート対象は最新リリースだけです。報告の前に最新版へ更新し、
`saba --version` の結果を添えてください。

### 脆弱性の報告

脆弱性は公開イシューへ書かず、本物のDiscordトークン、パスワード、
個人情報を報告へ含めないでください。

このリポジトリのGitHubの非公開脆弱性報告（**Security**タブの
**Report a vulnerability**）が使える場合は、そちらを使ってください。
対象バージョン、再現する最小の `.saba` プログラム、期待した動作と
実際の動作を書き、トークンやIDはダミー値へ置き換えてください。

DiscordのBotトークンを漏らした場合は、すぐに開発者ポータルの
**Bot** → **Reset Token** で再発行してください。Git履歴から消す
だけでは不十分です。

### 安全な既定値

SabaLangは、安全機構の上で動く初心者向け言語です。特に次を
守ります。

- Botトークンは環境変数 `DISCORD_TOKEN` からだけ読み、
  `.saba` プログラムからは見えません。
- メンションは、プログラムが明示的に許可しない限り無効です。
- 任意コード実行や、無制限のファイル・ネットワーク・プロセス・
  環境変数へのアクセスは提供しません。
- 危険な機能は明示的に有効化するまで無効です。

これらの既定値を迂回できる報告は、セキュリティの問題として
扱います。
