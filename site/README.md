# 📌 SabaLang公式サイト

SabaLangの公式サイトです。静的HTML/CSS/JSのみで、ビルドは不要です。

- 置き場所: sabalangリポジトリ内の `site/`。ドキュメント
  （README・GETTING_STARTED・サンプル索引・IR.md）と同じ
  リポジトリで版をそろえやすく、別リポジトリを増やさないため
- 公開: Vercelプロジェクト `sabalang`（Root Directory: `site`）
- デザイン: 月夜・夜桜。ライトテーマ「明け方」へ切替可能
- 内容の正本はリポジトリ側のドキュメント。サイトは入口と
  要約に徹し、詳しい手順は各ドキュメントへリンクする

ローカル確認:

```bash
python3 -m http.server 8000 --directory site
```
