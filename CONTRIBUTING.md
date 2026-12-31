# コントリビューション

![SabaLang 説明画像：鯖と吹き出し・音声波形・盾](assets/sabalang-docs.jpg)

[日本語](CONTRIBUTING.md) | [English](CONTRIBUTING.en.md)

## 開発

```bash
python3 scripts/dev.py setup
python3 scripts/dev.py check
```

`scripts/dev.py` がWindows・macOS・Linux共通の入口です
（`setup`、`test`、`examples`、`vscode`、`check`）。Windowsでは
`python3` の代わりに `py scripts/dev.py check` を使ってください。
手作業での等価手順は次のとおりです。

```bash
python -m venv .venv
.venv/bin/pip install -e ".[discord,image]" -c requirements.lock.txt
.venv/bin/python -m unittest discover -s tests
.venv/bin/saba test examples
```

Windowsでは `.venv/bin/` の代わりに `.venv/Scripts/python.exe` と
`.venv/Scripts/saba.exe` を使ってください。

VS Code拡張は専用リポジトリ `sabalang/vscode-sabalang` にあり、
npm依存はありません。そのリポジトリで `npm test` を回し、VSIXは
`python3 scripts/package_vscode.py` で作ります。マーケット
プレイス公開は別の判断とし、変更のついでに公開しないでください。

- 導入と検査は仮想環境で行います。素の環境ではOSやCIランナーに
  最初から入っている道具類まで依存検査の対象になるためです
  （Windowsでは `.venv/Scripts/` 配下を使います）。

- テストは偽Discord環境で回します。テストから実Discordへ接続せず、
  テスト・examples・フィクスチャに実トークンを使わないでください。
- ユーザー向け文言とエラーメッセージは日本語です。追加時も
  その形にそろえてください。
- コード内コメントは絵文字付き1行形式（例: `# 📌 見出し`）で、
  本文は日本語で書いてください。
- 危険な機能は明示opt-in・安全側の既定値のままにし、READMEの
  「安全側の既定値」を弱めないでください。
- `.env`、トークン、store DB、録音、本番データをコミットしないで
  ください。
- 挙動を変えたら、同じ変更でREADME（該当する場合は英日両方）と
  `CHANGELOG.md` も更新してください。

## 依存関係の更新

- 直接依存は `pyproject.toml` で版を固定し、推移的依存は
  `requirements.lock.txt` で固定します。範囲指定へ戻さないで
  ください。`discord-ext-voice-recv` は alpha 版のため、
  実証済みの版へ固定します。
- 更新は Dependabot の PR（minor/patch はグループ化、major は
  個別）で提案されます。CI（テスト・ロック一致・依存監査）が
  緑のものだけ取り込んでください。major 更新は変更内容を確認し、
  実接続まわりの影響を見てから取り込んでください。
- 手で上げる場合は、`pyproject.toml` の固定と
  `requirements.lock.txt` を同じ変更で更新し、
  仮想環境のpythonで `scripts/check_dependencies.py --installed` と
  `pip-audit -r requirements.lock.txt --no-deps --disable-pip`
  を通してください。片方だけの更新は CI の一致検査で止まります。
- 監査の除外は、修正版が無い（または依存の上限で使えない）
  場合だけ理由と確認日を添えて1件ずつ入れてください
  （現在は Pillow 13.0.0 の CVE-2026-137940 と、discord.py[voice]
  の PyNaCl<1.6 上限のため修正版1.6.2と両立しない
  PyNaCl 1.5.0 の PYSEC-2026-1448 / PYSEC-2026-3002、
  2026-12-28再確認。discord-ext-voice-recv経由の
  discord.py[voice]上限で修正版1.6.2と解決できないため、
  Dependabotでもpynacl 1.6以上をignoreしています）。
  使える修正版が出たら除外を外して
  版を上げてください。
- 戻す場合は、更新コミットを revert するだけで宣言とロックが
  一緒に戻ります。ロックだけ・宣言だけを戻さないでください。

## バージョン管理

- Semantic Versioningに従います。タグはGPG署名付きで、
  `vX.Y.Z`形式のみを使います。
- 変更は `CHANGELOG.md` の `## [Unreleased]` へ記録し、リリース時に
  その節を `## vX.Y.Z - YYYY-MM-DD` へ改めます。
- バージョン表記（`pyproject.toml`、`src/sabalang/__init__.py`、
  README、User-Agent文字列、テスト）はタグと同時に揃えてください。
  表記が古いままタグを打たないでください。
- Releaseはタグpushを起点に `.github/workflows/release.yml` が
  作成し、タグと `pyproject.toml` の版の一致とCHANGELOG該当節の
  存在を検証し、テストを回して wheel・sdist・`SHA256SUMS` を
  添付します。Release本文には実Discordでの確認済み・未確認の
  範囲を明記します。

## イシューとプルリクエスト

- イシューは小さい話題ごとに一つ作成してください。大きな作業は
  小さい話題へ分けてイシューを切り、親イシューには子イシューへの
  リンクと全体像だけを残してください。
- 作業の節目ごとに、進捗・判断と理由・検証結果・残件をメモとして
  イシューへコメントでまとめて追加してください。イシューを閉じる前に
  結果（コミット、テスト・CI、未確認事項）をコメントし、イシューだけ
  読めば経緯が追える形にしてください。
- イシューテンプレート（バグ報告 / 機能要望 / 作業）を使ってください。
  ラベルは種類 `bug` / `enhancement` / `task` / `documentation`、
  優先度 `priority: high` / `priority: low`、
  状態 `blocked` / `needs decision` です。
- Pull Request は小さく、1イシューの範囲に絞り、`Closes #<番号>` で
  イシューと連携してください。検証結果を書き、CI が緑のときだけ
  マージしてください。
- コミットメッセージは英語の
  [Conventional Commits](https://www.conventionalcommits.org/) 形式で、
  コミットには GPG 署名を付けてください。
- 秘密情報や個人情報をイシュー・Pull Request に書かないでください。
  伏せてから貼ってください。
