# 📌 はじめに（最短手順）

![SabaLang の流れ図：書く、確かめる、変換する、動かす](assets/sabalang-flow.jpg)

[日本語](GETTING_STARTED.md) | [English](GETTING_STARTED.en.md)

SabaLangは、安全機構の上でDiscordbotを書くための初心者向け言語です。任意のコード実行や無制限のファイル・ネットワーク操作はできません。まずは接続なしで動かし、次に自分のテスト用サーバーへ1体だけ招待して確認する順番がおすすめです。

困ったときは [つまずき対処](TROUBLESHOOTING.md) を見てください。詳しい文法は `docs/*.ja.md` の日本語マニュアル（[README.md](README.md) からリンク）が正本です。

## 1. 導入方法を選ぶ

最新リリースは **v0.38.0** です。Python不要の単体バイナリ（Go版・Rust版）か、Python 3.11以上のPython版を選べます。

| 方法 | 前提条件 | こんな人におすすめ |
|---|---|---|
| 単体バイナリ（1行インストーラー） | なし | 最短で導入したい・Go/Rust版を使いたい |
| Python版（`pipx` / `uv` / `venv`） | Python 3.11以上 | 正式実装のPython版を使いたい |

## 2. インストール

### A. 単体バイナリ（1行インストーラー）

`SHA256SUMS` の検証と PATH 設定を自動で行います。

```bash
# macOS (Apple Silicon) / Linux — Go版（既定）
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh

# Rust版を入れる場合
curl -fsSL https://raw.githubusercontent.com/sabalang/sabalang/main/install.sh | sh -s -- --runtime rust
```

```powershell
# Windows (PowerShell) — Go版（既定）
irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex

# Rust版を入れる場合
$env:SABA_RUNTIME = "rust"; irm https://raw.githubusercontent.com/sabalang/sabalang/main/install.ps1 | iex
```

### B. Python版

先にPythonの版を確認します。`Python 3.11` 以上が表示されなければ [python.org](https://www.python.org/downloads/) から導入してください（Windowsでは「Add python.exe to PATH」を有効にします）。

| 環境 | 版確認コマンド |
|---|---|
| Windows（PowerShell／コマンドプロンプト） | `py --version` / `py -m pip --version` |
| macOS／Linux | `python3 --version` / `python3 -m pip --version` |

実Discordへ接続できる形で入れるおすすめは `pipx` です。

```powershell
# Windows（pipx）
py -m pip install --user pipx
py -m pipx ensurepath
pipx install "sabalang[discord]"
```

```bash
# macOS / Linux（pipx）
python3 -m pip install --user pipx
python3 -m pipx ensurepath
pipx install "sabalang[discord]"
```

`uv` や仮想環境を使う場合:

| ツール | コマンド |
|---|---|
| `uv` | `uv tool install "sabalang[discord]"` |
| 仮想環境（Windows） | `py -m venv .venv` → `.venv\Scripts\Activate.ps1` → `python -m pip install "sabalang[discord]"` |
| 仮想環境（macOS／Linux） | `python3 -m venv .venv` → `. .venv/bin/activate` → `python -m pip install "sabalang[discord]"` |
| wheelファイル直接 | `python -m pip install "./sabalang-0.38.0-py3-none-any.whl[discord]"` |

接続なしの検査・dry-run・テストだけなら `discord.py` は不要です（`[discord]` を外して導入できます）。導入できたら版を確認します。

```bash
saba --version
```

### 更新・確認・削除

更新後に `saba --version` を確認し、再接続の前に `saba check bot.saba` と `saba test .` を通してください。

| 作業 | 単体バイナリ | Python版 |
|---|---|---|
| 更新確認（変更しない） | `saba self-update --check` | `saba self-update --check` |
| 更新 | `saba self-update`（自動上書きなし・SHA-256検証） | `pipx upgrade sabalang` / `uv tool upgrade sabalang` |
| Go／Rust切替 | `saba self-update --runtime rust` | `install.sh` / `install.ps1` を使用 |
| 手動検証（macOS／Linux） | `sha256sum -c SHA256SUMS` | `sha256sum -c SHA256SUMS` |
| 手動検証（Windows） | `Get-FileHash .\saba-windows-amd64.exe -Algorithm SHA256` | `Get-FileHash .\sabalang-0.38.0-py3-none-any.whl -Algorithm SHA256` |
| 削除 | 配置した `saba`（`saba.exe`）を削除 | `pipx uninstall sabalang` / `uv tool uninstall sabalang` / `python -m pip uninstall sabalang` |

削除しても、Botのプロジェクト、storeのデータベース、環境変数 `DISCORD_TOKEN` は消えません。

### pipが使えない・入らない場合

| 症状 | 対処 |
|---|---|
| `pip` だけが見つからない | `python -m pip`（Windowsは `py -m pip`）を使う |
| `No module named pip` | Pythonを入れ直すか `python -m ensurepip --upgrade` を試す |
| `externally-managed-environment` | OS全体へ無理に入れず、`pipx`、`uv tool`、仮想環境を使う |
| 会社PCなどで制限されている | 管理者のルールを優先する |

## 3. 最初のBotを作る

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

| コマンド | 役割 |
|---|---|
| `saba new mybot` | `bot.saba` と動作確認用の期待値などを作成 |
| `saba check bot.saba` | Discordへ接続せず、構文と定義を検査 |
| `saba test .` | 偽Discordで動作確認 |
| `saba doctor bot.saba` | 環境と設定を診断（トークンの値は非表示） |
| `saba run --dry-run bot.saba --command ping` | 接続せずにコマンドの返信を確認 |
| `saba recompile bot.saba --to go --out mybot-go` | 主要7言語のプロジェクトへ再コンパイル |
| `saba reference reply` | 宣言・文・組み込み・CLIの名前を検索 |
| `saba format bot.saba --check` | 書き換えずに整形を確認 |

VS Code拡張は [sabalang/vscode-sabalang](https://github.com/sabalang/vscode-sabalang) にあります（VSIXを作って `code --install-extension` で導入）。

## 4. Discord側を準備する

最初は自分だけが入っているテスト用サーバーで試してください。

1. [Discord Developer Portal](https://discord.com/developers/applications) で「New Application」からアプリを作る
2. 左側の「Bot」でBotを追加する
3. 「Reset Token」でトークンを取得する（パスワード同等。コード・Git・チャット・スクショへ入れない）
4. `bot.saba` に特権intentがある場合だけ「Privileged Gateway Intents」を有効にする

| `bot.saba` の指定 | Developer Portal の項目 | 最初の `saba new mybot` |
|---|---|---|
| `message_content` | Message Content Intent | 不要 |
| `guild_members` | Server Members Intent | 不要 |
| `guild_presences` | Presence Intent | 不要 |
| `guilds` | （特権intentではない） | 有効（既定） |

5. 「OAuth2」→「URL Generator」で Scope に `bot` と `applications.commands` の両方を選ぶ
6. Bot Permissions は必要なものだけ（最初は「View Channel」「Send Messages」など。「Administrator」は付けない）
7. 生成されたURLを開き、テスト用サーバーへ招待する

トークンが漏れた可能性がある場合は、すぐに「Bot」→「Reset Token」で再発行してください。

## 5. トークンを渡して実接続する

トークンは環境変数 `DISCORD_TOKEN` だけで渡します。

| 環境 | コマンド |
|---|---|
| Windows（PowerShell） | `$env:DISCORD_TOKEN = Read-Host "Discord Bot Token" -MaskInput` → `saba doctor bot.saba` → `saba run bot.saba` |
| Windows（コマンドプロンプト） | `set /p DISCORD_TOKEN=Discord Bot Token:` → `saba doctor bot.saba` → `saba run bot.saba` |
| macOS／Linux | `read -rsp "Discord Bot Token: " DISCORD_TOKEN; echo; export DISCORD_TOKEN` → `saba doctor bot.saba` → `saba run bot.saba` |

テスト用サーバーで `/ping` を実行し、`pong` と返れば成功です。停止は `Ctrl+C` です。

スラッシュコマンドが表示されないときは、数分待つ・Discordクライアントを再起動する・招待URLのScopeに `applications.commands` があるか確認する、の順に見てください。コマンド登録だけをやり直す場合は次を実行します。

```bash
saba sync bot.saba
```

## 6. 次に読むもの

| 順番 | 読むもの |
|---|---|
| 1 | [サンプル索引](examples/README.md) の「読む順番」（`ping.saba` → `greeting.saba` → `panel.saba`） |
| 2 | [README.md](README.md) から使いたい機能のマニュアルだけ読む |
| 3 | 動かないときは [つまずき対処](TROUBLESHOOTING.md) と `saba doctor bot.saba` を見る |

公開サーバーへ入れる前に、intentと権限が最小限か、トークンがコードやGitへ入っていないか、テスト用サーバーで動作確認済みかを見直してください。
