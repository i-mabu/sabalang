# 📌 サポート

[日本語](SUPPORT.md) | [English](SUPPORT.en.md)

まず次の順番で確認してください。

1. [はじめに](GETTING_STARTED.md) — 導入、最初のBot作成、
   テスト用サーバーへの接続。
2. [つまずき対処](TROUBLESHOOTING.md) — よくある症状と直し方。
3. [サンプル索引](examples/README.md) — 読む順番つきの実行できる
   サンプル。
4. `docs/*.ja.md` の日本語マニュアル（[README.md](README.md) からリンク）が詳しい文法の正本です。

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
