# 📌 はじめに（最短手順）

[English](GETTING_STARTED.md) | [日本語](GETTING_STARTED.ja.md)

SabaLangは、安全機構の上でDiscordbotを書くための初心者向け言語です。
任意のコード実行や無制限のファイル・ネットワーク操作はできません。
まずは接続なしで動かし、次に自分のテスト用サーバーへ1体だけ
招待して確認する順番がおすすめです。

困ったときは [つまずき対処](TROUBLESHOOTING.ja.md) を見てください。
詳しい文法は [README.ja.md](README.ja.md) が正本です。

## 1. Pythonを確認する

SabaLangにはPython 3.11以上が必要です。まず版を確認します。

Windows（PowerShell／コマンドプロンプト）:

```powershell
py --version
py -m pip --version
```

macOS／Linux:

```bash
python3 --version
python3 -m pip --version
```

`Python 3.11` 以上と表示されれば使えます。見つからない、または
古い場合は [python.org](https://www.python.org/downloads/) から
新しいPythonを入れてください。Windowsではインストール画面の
「Add python.exe to PATH」も有効にすると `python` コマンドを
使いやすくなります。

## 2. 1コマンドで導入する

実Discordへ接続できる形で入れる場合のおすすめは、専用の場所へ
コマンドを入れる `pipx` です。Pythonと一緒に入っていない環境では、
先に `pipx` 自体を入れてください。

Windows:

```powershell
py -m pip install --user pipx
py -m pipx ensurepath
pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.0"
```

macOS／Linux:

```bash
python3 -m pip install --user pipx
python3 -m pipx ensurepath
pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.0"
```

`uv` を使っている場合は次でも同じです。

```bash
uv tool install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.0"
```

`pipx` や `uv` を使わない場合は、仮想環境へ入れる形が安全です。

Windows:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.0"
```

macOS／Linux:

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.0"
```

GitHub Releaseからwheel（`.whl`）をダウンロードした場合は、
ダウンロードしたフォルダで次を実行しても導入できます。

```bash
python -m pip install "./sabalang-0.37.0-py3-none-any.whl[discord]"
```

導入できたか確認します。

```bash
saba --version
```

### 更新・確認・削除

更新は、導入したときと同じ方法で新しいタグの版を入れ直します。
そのあと `saba --version` を確認し、再接続の前に
`saba check bot.saba` と `saba test .` を通してください。
`pipx` の場合は次の形です。

```bash
pipx install --force "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@v0.37.0"
```

GitHub Releaseからwheelと `SHA256SUMS` をダウンロードした場合は、
導入の前にダウンロード内容を確認してください。macOS／Linux:

```bash
sha256sum -c SHA256SUMS
```

Windows（PowerShell）では、表示されたハッシュと `SHA256SUMS` の
wheelの行を見比べてください。

```powershell
Get-FileHash .\sabalang-0.37.0-py3-none-any.whl -Algorithm SHA256
```

削除は、導入に使った道具で行います。`pipx uninstall sabalang`、
`uv tool uninstall sabalang`、または仮想環境の中で
`python -m pip uninstall sabalang` です。削除しても、Botの
プロジェクト、storeのデータベース、環境変数 `DISCORD_TOKEN` は
消えません。

### pipが使えない・入らない場合

- `pip` だけが見つからない場合は、`pip` の代わりに
  `python -m pip`（Windowsでは `py -m pip`）を使ってください
- `No module named pip` と出る場合は、Pythonを入れ直すか、
  `python -m ensurepip --upgrade` を試してください
- `externally-managed-environment` と出る場合は、OS全体へ
  無理に入れず、上記の `pipx`、`uv tool`、仮想環境の
  どれかを使ってください
- 会社のPCなどで導入が制限されている場合は、管理者の決まりを
  優先してください

接続なしの検査・dry-run・テストだけなら、discord.pyは不要です。
その場合は `[discord]` を外して導入できます。

## 3. 最初のBotを作る

新しいフォルダを作る場所で、次を実行します。

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

- `saba new` は `bot.saba` と動作確認用の期待値などを作ります
- `saba check` はDiscordへ接続せず、構文と定義を検査します
- `saba test .` は偽Discordで動作確認します
- `saba recompile bot.saba --to go --out mybot-go` は、主要言語（Python・Node.js・TypeScript・Go・C#・Java・Rust）のプロジェクトへ再コンパイルします。生成物の実行手順は生成先の `README.md` を見てください
- `saba doctor bot.saba` は環境と設定を診断します。トークンの
  値は表示しません
- `saba run --dry-run ...` は接続せずにコマンドの返信を確認します
- `saba reference reply` は宣言・文・組み込みの名前を検索します
- `saba format bot.saba --check` は書き換えずに整形を確認します

VS Codeを使う場合は、ハイライト・スニペット・補完・ホバー・診断・
フォーマッタ付きの拡張が [sabalang/vscode-sabalang](https://github.com/sabalang/vscode-sabalang)
にあります。マーケットプレイスへは未公開のため、リポジトリから
VSIXを作って `code --install-extension` で導入してください。

ここまで通れば、Botのコード自体は動く形になっています。

## 4. Discord側を準備する

実接続には、Discordの開発者ポータルでBot用アプリを作る必要が
あります。最初は、自分だけが入っているテスト用サーバーで
試してください。

1. [Discord Developer Portal](https://discord.com/developers/applications)
   を開き、「New Application」でアプリを作ります
2. 左側の「Bot」を開き、Botを追加します
3. 「Reset Token」からトークンを取得します。トークンはBotの
   パスワードと同じです。コード、Git、チャット、スクリーン
   ショットへ入れないでください
4. `bot.saba` の `intents` に特権intentがある場合だけ、
   「Privileged Gateway Intents」で同じ項目を有効にします
   - `message_content` は「Message Content Intent」
   - `guild_members` は「Server Members Intent」
   - `guild_presences` は「Presence Intent」
   - 最初の `saba new mybot` は `guilds` だけなので、
     特権intentの有効化は不要です
5. 左側の「OAuth2」→「URL Generator」を開きます
6. Scopeで `bot` と `applications.commands` の両方を選びます
7. Bot Permissionsは必要なものだけを選びます。最初のBotなら
   「View Channel」と「Send Messages」から始めてください。
   「Administrator」は付けないでください
8. 生成されたURLを開き、テスト用サーバーへ招待します

トークンを誰かに見せてしまった、Gitへ入れてしまった、画面共有に
映った場合は、すぐに開発者ポータルの「Bot」→「Reset Token」で
再発行してください。古いトークンは使えなくなります。

## 5. トークンを渡して実接続する

トークンは環境変数 `DISCORD_TOKEN` でだけ渡します。コードへは
書きません。下の例では、画面へ直接表示しにくい入力方法を
使っています。

Windows（PowerShell）:

```powershell
$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput
saba doctor bot.saba
saba run bot.saba
```

Windows（コマンドプロンプト）:

```bat
set /p DISCORD_TOKEN=Discord Bot Token:
saba doctor bot.saba
saba run bot.saba
```

macOS／Linux:

```bash
read -rsp "Discord Bot Token: " DISCORD_TOKEN
echo
export DISCORD_TOKEN
saba doctor bot.saba
saba run bot.saba
```

起動したら、Discordのテスト用サーバーで `/ping` を実行します。
`pong` と返れば成功です。止めるときは、実行中のターミナルで
`Ctrl+C` を押します。

スラッシュコマンドは、登録直後にDiscord側へ反映されるまで
少し時間がかかる場合があります。表示されないときは数分待つ、
Discordクライアントを再起動する、招待URLのScopeに
`applications.commands` が入っているか確認する、の順で
見てください。コマンド登録だけをやり直す場合は次を使います。

```bash
saba sync bot.saba
```

## 6. 次に読むもの

1. [サンプル索引](examples/README.md) の「読む順番」で
   `ping.saba`、`greeting.saba`、`panel.saba` の順に読む
2. [README.ja.md](README.ja.md) の「構文」から、使いたい機能だけ読む
3. 動かないときは [つまずき対処](TROUBLESHOOTING.ja.md) と
   `saba doctor bot.saba` の結果を見る

公開サーバーへ入れる前に、必要なintentと権限が最小限か、
トークンがコードやGitへ入っていないか、テスト用サーバーで
動作確認できているかを見直してください。
