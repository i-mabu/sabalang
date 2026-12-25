# コントリビューション

[English](CONTRIBUTING.md) | [日本語](CONTRIBUTING.ja.md)

## 開発

```bash
pip install -e ".[discord,image]"
python -m unittest discover -s tests
saba test examples
```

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
