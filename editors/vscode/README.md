# 🐟 SabaLang for VS Code

Discordbot専用言語 [SabaLang](https://sabalang.vercel.app)
（`.saba`）向けのVS Code拡張です。安全機構の上で動く初心者向け
言語という前提はそのままに、エディタで書くときの支援を足します。

## English summary

VS Code extension for SabaLang (`.saba`), a beginner-friendly
language for Discord bots that runs on top of safety mechanisms.
It provides syntax highlighting, snippets, completion, hover,
diagnostics, formatting, and document symbols, plus commands to
check the current file (`saba check`) and restart the language
server. Completion, hover, diagnostics, and formatting use the
language server built into SabaLang (`saba lsp`); it never connects
to Discord and never reads or shows secrets such as the token.
Install SabaLang first so that `saba --version` works (see
[Getting started](https://github.com/i-mabu/sabalang/blob/main/GETTING_STARTED.md)).
The extension is not on the VS Code Marketplace yet; build a VSIX
from the repository and install it:

```bash
python3 scripts/package_vscode.py
code --install-extension dist/sabalang-vscode-0.1.0.vsix
```

Settings: `sabalang.enableLanguageServer` (default `true`;
highlighting and snippets work even when disabled),
`sabalang.serverCommand` (default `saba`), and
`sabalang.serverArgs` (default `["lsp"]`). If `saba` is not on your
`PATH`, point `sabalang.serverCommand` at the executable. The
Japanese text below is the reference.

## できること

- シンタックスハイライト（宣言・文・文字列・補間・コメント・数値）
- スニペット（Bot宣言、コマンド、イベント、store、schedule、
  ボタン、モーダル、try-catch、関数）
- 補完（宣言・文・組み込み・イベント・intent・オプション型・権限）
- ホバー（名前の説明と例）
- 診断（構文と定義の検査結果をその場で表示。Discordへは接続しません）
- フォーマッタ（インデント・行末空白・空行・末尾改行の整形）
- ドキュメントシンボル（宣言の一覧）
- コマンド「SabaLang: 現在のファイルを検査（saba check）」と
  「SabaLang: 言語サーバーを再起動」

補完・ホバー・診断・整形は、SabaLang本体の言語サーバー
（`saba lsp`）を使います。トークンなどの秘密値は読みも表示も
しません。

## 導入

先にSabaLang本体を導入し、`saba --version` が実行できる状態に
してください。手順は
[はじめに](https://github.com/i-mabu/sabalang/blob/main/GETTING_STARTED.ja.md)
を見てください。

この拡張は、現時点ではVS Codeマーケットプレイスへ公開していません。
リポジトリからVSIXを作って導入します。

```bash
python3 scripts/package_vscode.py
code --install-extension dist/sabalang-vscode-0.1.0.vsix
```

VS Codeの画面から入れる場合は、拡張機能ビューの「…」→
「VSIX からインストール…」で、作った `.vsix` を選んでください。

## 設定

| 設定 | 既定値 | 説明 |
|---|---|---|
| `sabalang.enableLanguageServer` | `true` | 言語サーバーを使うか。無効でもハイライトとスニペットは使えます |
| `sabalang.serverCommand` | `saba` | 言語サーバーを起動するコマンド |
| `sabalang.serverArgs` | `["lsp"]` | 言語サーバーへ渡す引数 |

`saba` がPATHに無い場合は、`sabalang.serverCommand` へ実行ファイルの
場所を指定してください。

## 開発

```bash
cd editors/vscode
npm test
```

依存パッケージはありません。VSIXはリポジトリ直下の
`scripts/package_vscode.py` が標準ライブラリだけで作ります。

## ライセンス

MIT License（[LICENSE](LICENSE)）。
