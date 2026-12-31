# 📌 つまずき対処

![SabaLang 説明画像：鯖と吹き出し・音声波形・盾](assets/sabalang-docs.jpg)

[日本語](TROUBLESHOOTING.md) | [English](TROUBLESHOOTING.en.md)

[はじめに](GETTING_STARTED.md) | [日本語マニュアル](README.md) | [サポート](SUPPORT.md)

まず、接続せずに次を確認してください。`saba doctor` はトークンの
値を表示しません。

```bash
saba check bot.saba
saba test .
saba doctor bot.saba
```

## 症状別

| 症状 | よくある原因 | 直し方 |
|---|---|---|
| `python` / `python3` / `py` が見つからない | Python未導入、またはPATH未設定 | Python 3.11以上を入れる。Windowsでは `py --version` を試し、必要なら再インストール時に「Add python.exe to PATH」を有効にする |
| Pythonの版が古い | 3.10以下を使っている | Python 3.11以上を入れ、Windowsでは `py -3.11 --version` のように版を指定して確認する |
| `pip` が見つからない | pipだけPATHに入っていない | `python -m pip`（Windowsでは `py -m pip`）を使う |
| `No module named pip` | pipが入っていない | Pythonを入れ直すか、`python -m ensurepip --upgrade` を試す |
| `externally-managed-environment` | OS全体への導入が制限されている | 無理に入れず、`pipx`、`uv tool`、仮想環境のどれかを使う |
| `saba` が見つからない | 導入先がPATHに入っていない、仮想環境が無効 | 仮想環境を有効化する。`pipx` の場合は `pipx ensurepath` のあとターミナルを開き直す |
| discord.py未導入と言われる | 接続用依存なしで導入した | `sabalang[discord]` 付きで入れ直す。検査・dry-run・テストだけなら不要 |
| トークンが設定されていないと言われる | `DISCORD_TOKEN` が同じターミナルへ渡っていない | [はじめに](GETTING_STARTED.md) のOS別手順で、同じターミナルから設定して起動する |
| トークン不正・ログインできない | トークンのコピー漏れ、再発行後の古い値、別アプリの値 | 開発者ポータルの「Bot」→「Reset Token」で再発行し、新しい値を環境変数へ渡し直す |
| 特権intentが有効でないと言われる | コードの宣言と開発者ポータルの設定が合っていない | `message_content`、`guild_members`、`guild_presences` のうち使うものだけ、ポータルの「Privileged Gateway Intents」で有効にする。使わないintentはコードから外す |
| メッセージ本文が空になる | `message_content` の宣言またはポータル側の有効化が不足 | `bot` 宣言へ `message_content` を足し、ポータルでも「Message Content Intent」を有効にする |
| スラッシュコマンドが表示されない | Scope不足、同期直後、クライアント側の古い表示 | 招待URLに `bot` と `applications.commands` の両方があるか確認し、数分待ってDiscordを再起動する。必要なら `saba sync bot.saba` を実行する |
| コマンドは出るが返信できない | チャンネル権限不足 | Botのロールとチャンネルの権限上書きで「View Channel」「Send Messages」を確認する。Embedを使う場合は「Embed Links」も確認する |
| 権限不足と言われる | 実行者またはBot側の権限宣言・ロールが不足 | エラーの権限名を確認し、必要なロールだけへ付ける。「Administrator」で済ませない |
| Botがオフラインのまま | プロセス停止、トークン不正、intent不一致 | ターミナルのエラーを読み、`saba doctor bot.saba` で設定を確認する。起動中はターミナルを閉じない |
| 文字化けする | ターミナルの文字コード | `.saba` ファイルはUTF-8で保存する。Windowsでは新しいターミナルで開き直す |

## トークンを漏らした場合

1. すぐに開発者ポータルの「Bot」→「Reset Token」で再発行する
2. 古い値を環境変数、`.env`、CIやサーバーの秘密情報から外す
3. 新しい値を、コードやGitへ入れずに環境変数で渡し直す
4. Gitへ入れてしまった場合は、履歴から消すだけでは不十分なため、
   まず再発行を済ませる

## それでも直らない場合

- `saba --version` の結果
- OSとPythonの版
- `saba check bot.saba` と `saba doctor bot.saba` の結果
- エラーメッセージの全文（トークンは伏せる）
- 実行したコマンドと、期待した動作

をそろえて、GitHubのイシューで相談してください。トークンや
個人情報は貼らないでください。
