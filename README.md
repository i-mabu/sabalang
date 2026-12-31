![SabaLang バナー：紺色の波を泳ぐ鯖とチャット吹き出し](assets/sabalang-banner.jpg)

# 🐟 SabaLang

[日本語](README.md) | [English](README.en.md)

公式サイト: https://sabalang.vercel.app

Discordbot専用言語。拡張子は `.saba`、コマンドは `saba` です。
詳しい仕様は `docs/` の日本語マニュアル（正本）へ分け、
このページは導入と最小例の入口にしています。英語版
（[README.en.md](README.en.md)）は構文・例・安全機構・CLI・サンプル案内を
まとめた英語ガイドです。細部で食い違う場合は
日本語マニュアルと [ARCHITECTURE.md](ARCHITECTURE.md) を優先してください。

> 下記の単体バイナリとRust版のDAVE・映像・メディア対応は
> **v0.38.0** で配布しています。GitHub Releaseの単体バイナリ
> （Go版 `saba-<os>-<arch>`・Rust版 `saba-rust-<os>-<arch>`）か、
> PyPIのPython版（`pipx install "sabalang[discord]"`）を
> 導入してください。変更点は
> [CHANGELOG.md](CHANGELOG.md) の0.38.0節を参照してください。

| 項目 | 内容 |
|---|---|
| バージョン | v0.38.0（最新リリース） |
| 状態 | ベータ版 |
| 実装 | Python 3.11+、Go／Rust単体バイナリ |
| ライセンス | MIT |

## 概要

SabaLang は、Discordbotを書くためだけの小さな言語です。
汎用プログラミング言語は目指さず、イベント、スラッシュコマンド、
返信、権限まわりの安全な既定値を中心に置きます。
利用者は `async` / `await`、Gateway、再接続、レート制限を
意識しません。内部では discord.py を使います。
構文は英語、エラーメッセージは日本語（行番号付き）です。
intent・権限・オプション型・イベント名・宣言名などの
打ち間違いでは、近い名前があれば「もしかして ○○ ですか」と
候補も出します。大文字小文字やハイフン／アンダースコアの
違い（`Guilds`、`guild-messages`）、単数形／複数形の違い、
途中まで書いた名前も拾い、近い候補が複数あれば最大3件まで
並べます。遠い名前では候補を出しません。サンプルは全25件で、
[examples/README.md](examples/README.md) の目的別コース
（まず動かす／コミュニティ運営／保存と定時実行／画面部品／
運用と安全）と用途別索引から探せます。

## 機能

- イベント（`on message` 等）とスラッシュコマンド、プレフィックス
  コマンド、コンテキストメニュー、オートコンプリート
- ボタン・選択メニュー・モーダル等の画面部品（永続部品、連打ロック）
- メッセージ・Embed・Components V2 レイアウト、投票、スレッド・
  フォーラム、リアクション
- サーバー管理（メンバー・ロール・チャンネル・権限上書き、AutoMod、
  監査ログ、招待、Webhook、スケジュールイベント）
- 保存（SQLite store、Bot間共有store）と定時実行、リマインダー
- 音声（VC参加・再生・読み上げ、明示opt-inの録音・文字起こし）
- 画像生成・加工・合成・額縁生成、添付ファイルの送受信
- 安全側の既定値（トークンは環境変数のみ、メンション無効が既定、
  危険な操作は権限宣言必須、外部HTTPは許可ホスト明示制など。
  詳細は[安全側の既定値](docs/reference.ja.md#安全側の既定値)）
- 接続なしで検証できる検査・dry-run・偽Discordテスト
  （`saba check` / `saba run --dry-run` / `saba test`）

対応範囲表140件のうち、意図的に対応しない7件を除く133件が
対応済みです（詳細は[未実装範囲](docs/reference.ja.md#未実装範囲)）。

## まずここから

初めての人は、この順番で読むと迷いにくくなります。

1. [はじめに（最短手順）](GETTING_STARTED.md) で導入し、
   `saba new`、`saba check`、`saba test`、`saba doctor` を通す
2. Discord側の準備をして、テスト用サーバーで `/ping` を確認する
3. [サンプル索引](examples/README.md) の読む順番でサンプルを読み、
   そのあとは目的別コースから作りたいものに合わせて選ぶ
4. [構文とコマンド](docs/syntax.ja.md) から、使いたい機能だけ読む
5. 動かないときは [つまずき対処](TROUBLESHOOTING.md) を見る

## インストール

### 単体バイナリ（おすすめ）

次回リリースからは、[GitHub Releases](https://github.com/sabalang/sabalang/releases)
から使っている環境向けの単体バイナリ
（`saba-linux-amd64`、`saba-linux-arm64`、
`saba-windows-amd64.exe`、`saba-darwin-arm64`）をダウンロードし、
`saba`（Windowsでは `saba.exe`）へ名前を変えてください。
Pythonなどの実行環境は要りません。同じバイナリ1つで
`.saba` の検査・コンパイル・実行ができます。

```bash
saba --version
saba check bot.saba
saba compile bot.saba --out bot.ir.json
saba run bot.saba --dry-run
DISCORD_TOKEN=... saba run bot.saba
```

単体バイナリは `check` / `compile` / `run`
（dry-runとDiscord実接続）、プロジェクト作成（`new`）、
偽Discordでのテスト（`test`）、`doctor`、`sync`、`format`、
`lsp`、`recompile`、`reference`、`import-store`、
`--watch` ホットリロード、音声サイドカー（`voice-sidecar`、
localhost限定・bearer必須。Rust版はDAVEコア（MLS・フレーム
暗号化・セッション状態機械）と音声トランスポートを配線済みで、
DAVE必須の通話へも参加できます。実Discord未検証です）を
担います。
SQLite storeは単体バイナリでも読み取りと
`saba migrate-store` でのJSON store移行ができます。
書き込みは実行時にシステムのlibsqlite3を読み込みます
（Rust単体バイナリはLinux/macOSでlibsqlite3、Windowsで
winsqlite3.dll）。配布するGo単体バイナリはcgo無効ビルドのため、
SQLiteの読み取りと移行はできますが書き込みは明示エラーに
なります（JSON storeは使えます）。Go版でSQLiteへ書く場合は
Linux/macOS・cgo有効・libsqlite3ありで自前ビルドするか、
Rust単体バイナリかPython版を使ってください。
既存DBは書き込む前に整合性検査（integrity_check）を行い、
壊れていれば上書きせず止めます。表・列・索引を足すなど
形を変える場合だけ先に退避コピー
（`<DB>.bak-YYYYMMDD-HHMMSS`）を取り、表の用意と保存は
取引で行います。純Go/RustのSQLiteファイル形式writerは、
B-tree・freelist・WAL/journal・libsqlite3互換ロックまで
再現しないと共有storeを他プロセスと同時に書くときに
既存DBを壊す恐れがあるため、意図的に実装していません。

Rust単体バイナリも同じ4プラットフォーム分
（`saba-rust-linux-amd64`、`saba-rust-linux-arm64`、
`saba-rust-windows-amd64.exe`、`saba-rust-darwin-arm64`）あります。
コンパイラとRust実行系（dry-run＋Discord実接続）を1バイナリに
まとめたもので、`sync` / `lsp` / `recompile` /
`voice-sidecar` / `migrate-store` / `reference` /
`import-store` / `--watch` を含むCLIに対応します。生成IRは
Python版・Go版とバイト一致します。Rust版音声サイドカーは
転送層・話者一覧・文字起こし・録音削除・状態確認に加え、
VC参加・退出・移動、再生（キュー・一時停止・ループ・音量）、
読み上げ、録音、ステージVCに対応します。DAVEコア（MLS
ciphersuite 2・TreeKEM・Welcome/Commit処理・フレーム暗号化・
音声ゲートウェイのセッション状態機械）と音声トランスポート
（本体Gateway・音声ゲートウェイWebSocket v8・UDP/RTP・Opus・
転送暗号化 `aead_aes256_gcm_rtpsize` 優先 /
`aead_xchacha20_poly1305_rtpsize`・DAVE op 21〜31・切断時
resume）は配線済みで、RFCテストベクタとモックGateway/UDPの
統合テストで検証しています。実Discordとの相互運用は未確認です。
通常VCの映像は `start_video "video/clip.mp4"` /
`stop_video` でRust版サイドカーから送れます（音声Gateway
Identifyの映像申告、Readyの映像SSRC/RTX SSRC、Select
ProtocolのH264申告、op 12、本体Gateway op 4の
`self_video`、ffmpeg変換したH264 Annex BのRTP送信まで。
DAVE必須時はフレーム暗号化も通します）。検証はモック
Gateway/UDPまでで、実Discordでの表示は未確認です。
Discord側でBot映像が制限される可能性があります。
Go Live専用の別ストリーム接続（画面共有）は対象外です。
Python版・Go版サイドカーでは映像操作は明示エラーです。
サイドカー本体Gatewayは切断時にresume（op 6）します。自前実装のP-256演算は定数時間では
なく、通話ごとの使い捨て鍵前提です。
実接続ではメディア実ファイル生成・加工（PNG・BMP・GIF・JPEG・
WebPの読み書きを自前コーデックで対応。JPEGはベースライン・
拡張逐次・プログレッシブ・ロスレス予測（ハフマン、スペクトル
選択・逐次近似・リスタートマーカー・予測子1〜7・ポイント変換
含む、精度2〜16bitで12bitも8bitへ換算して復号）、WebPは
ロスレス（VP8L）とロッシー（VP8キーフレーム、ループフィルタ・
ALPH付き含む）の復号と、ロスレス・ロッシー両符号化（小さい方を
自動選択、alphaはALPHで保持）に対応し、算術符号・階層型JPEGは
明示エラー。GIF・WebPのアニメーションはフレーム・遅延・ループを
加工後も保持し、make_image・frame_imageの文字はASCII・JIS
第二水準までの漢字・カラー絵文字・複合絵文字（ZWJ連結・国旗・
肌色・キーキャップ等）を収めた埋め込みビットマップフォントで
描画）、許可リスト制run_externalの
シェルなし実行、
Components V2送信にも対応します。

### Python版

全コマンドを使う場合はPython 3.11以上が必要です。
まず版を確認します。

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

実Discordへ接続できる形で入れるおすすめは `pipx` です。

```bash
pipx install "sabalang[discord]"
saba --version
```

`uv` を使っている場合は次でも同じです。

```bash
uv tool install "sabalang[discord]"
```

`pip` で入れる場合はこちらです。

```bash
python -m pip install "sabalang[discord]"
```

> PyPIではなく開発版をgitから入れたい場合は
> `pipx install "sabalang[discord] @ git+https://github.com/sabalang/sabalang.git@main"`
> を使ってください（`main` を `v0.38.0` のようなタグに変えると版を固定できます）。

リポジトリを手元に置いて開発する場合は、仮想環境の中で次を使います。

```bash
pip install .
# 実Discordへ接続する場合（discord.py 2.7 以上）
pip install ".[discord]"
# 音声受信・録音を実接続で使う場合
pip install ".[voice-recv]"
# PNG以外の画像加工も使う場合
pip install ".[image]"
```

`pip` が見つからない場合は `python -m pip`（Windowsでは
`py -m pip`）を使ってください。`externally-managed-environment`
と出る場合は、OS全体へ無理に入れず、`pipx`、`uv tool`、仮想環境の
どれかを使ってください。詳しくは
[はじめに（最短手順）](GETTING_STARTED.md) と
[つまずき対処](TROUBLESHOOTING.md) を参照してください。

実接続の任意依存は discord.py 2.7 以上です。Components V2
（`layout`）は 2.6、モーダル内のファイルアップロードは 2.7 で
追加されたためです。検査・dry-run・テストには discord.py は
要りません。

開発中は、リポジトリ直下で次でも動きます。

```bash
PYTHONPATH=src python -m sabalang.cli --version
```

## 最初のBot

```saba
bot "pingbot" {
  intents guilds
}

on ready {
  log "ログインしました"
}

command ping {
  description "応答速度を確認します"
  reply "pong"
}
```

新しいBotは `saba new` で作れます。

```bash
saba new mybot
cd mybot
saba check bot.saba
saba test .
saba doctor bot.saba
saba run --dry-run bot.saba --command ping
```

サンプルで検査と dry-run を試す場合（Discordへ接続しません）:

```bash
saba check examples/ping.saba
saba run --dry-run examples/ping.saba --command ping
saba run --dry-run examples/greeting.saba --message "おはよう"
```

実接続の前に、Discord Developer PortalでアプリとBotを作り、
必要な特権intentだけを有効にし、OAuth2 URL Generatorで
`bot` と `applications.commands` の両方を選んで、テスト用
サーバーへ招待してください。手順の全体は
[はじめに（最短手順）](GETTING_STARTED.md) にまとめています。

トークンは環境変数で渡します。Windows（PowerShell）:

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

スラッシュコマンドは登録直後に反映まで少し時間がかかる場合が
あります。表示されないときは数分待ち、Discordクライアントを
再起動し、招待URLのScopeを確認してください。コマンド登録だけを
やり直す場合は `saba sync bot.saba` を使います。

トークンは環境変数 `DISCORD_TOKEN` だけで受け取ります。
コードへ書かないでください。トークンらしき文字列がコードにあると、
検査時に警告します。

## ドキュメント

詳しい仕様は `docs/` の日本語マニュアル（正本）へ分けています。

- [構文とコマンド](docs/syntax.ja.md) — bot宣言、イベント、
  スラッシュコマンド、コマンド拡張
- [画面部品・サーバー管理・保存と定時実行](docs/components-admin.ja.md)
  — ボタン・モーダル、権限と管理操作、storeとschedule
- [運用・音声・乱数と履歴](docs/operations-voice.ja.md)
  — saba new／test／doctor、音声、関数と履歴
- [メッセージ・イベント・メンバーとロール](docs/messages-events.ja.md)
  — Embed・投票・Components V2、追加イベント、ロールとチャンネル
- [スレッド・添付とメディア・VCと権限](docs/threads-media.ja.md)
  — スレッド・フォーラム、メディア、録音と文字起こし
- [言語機能・設定とオーナー・状態と連携](docs/language-config.ja.md)
  — リマインダー、外部HTTP、env、招待追跡
- [安全側の既定値・CLI・IRと実行系](docs/reference.ja.md)
  — 安全機構、CLI、エディタ支援、中間表現と各言語の実行系、
  テスト用API、未実装範囲、開発・テスト
- [はじめに（最短手順）](GETTING_STARTED.md) /
  [つまずき対処](TROUBLESHOOTING.md) /
  [サンプル索引](examples/README.md)
- [IR形式と実行系の区分](IR.md) /
  [構成](ARCHITECTURE.md) / [更新履歴](CHANGELOG.md) /
  [今後の計画](ROADMAP.md)
- 相談先は [SUPPORT.md](SUPPORT.md)、脆弱性の報告は
  [SECURITY.md](SECURITY.md) を参照してください

## ライセンス

MIT License（[LICENSE](LICENSE)）です。
