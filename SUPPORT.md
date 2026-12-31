# 📌 Support / サポート

[English](#english) | [日本語](#日本語)

## English

Start with these pages, in order:

1. [Getting started](GETTING_STARTED.md) — install SabaLang, create
   a first bot, and connect it to a test server.
2. [Troubleshooting](TROUBLESHOOTING.md) — common symptoms and fixes.
3. [Sample index](examples/README.en.md) — runnable samples in
   reading order, with difficulty, intents, and permissions.
4. The Japanese manual under `docs/*.ja.md` (linked from
   [README.ja.md](README.ja.md)) is the full reference and
   takes precedence where details differ from the English guide
   ([README.md](README.md) and `docs/*.md`).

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

For a possible vulnerability, follow [SECURITY.md](SECURITY.md)
instead of opening a public issue.

## 日本語

まず次の順番で確認してください。

1. [はじめに](GETTING_STARTED.ja.md) — 導入、最初のBot作成、
   テスト用サーバーへの接続。
2. [つまずき対処](TROUBLESHOOTING.ja.md) — よくある症状と直し方。
3. [サンプル索引](examples/README.md) — 読む順番つきの実行できる
   サンプル。
4. `docs/` の日本語マニュアル（入口は
   [README.ja.md](README.ja.md)）が詳しい文法の正本です。

相談の前に、接続なしで次を確認してください。`saba doctor` は
トークンの値を表示しません。

```bash
saba --version
saba check bot.saba
saba test .
saba doctor bot.saba
```

それでも直らない場合は、小さい話題ごとにGitHubイシューを1件作り、
バージョン、OSとPythonの版、実行したコマンド、エラーメッセージの
全文、再現する最小の `.saba` プログラムを添えてください。本物の
トークンや個人情報は貼らず、ダミー値へ置き換えてください。

脆弱性の可能性がある場合は、公開イシューではなく
[SECURITY.md](SECURITY.md) の手順を使ってください。
