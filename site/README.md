# 📌 SabaLang公式サイト

SabaLangの公式サイトです。静的HTML/CSS/JSのみで、ビルドは不要です。

- 置き場所: sabalangリポジトリ内の `site/`。ドキュメント
  （README・GETTING_STARTED・サンプル索引・IR.md）と同じ
  リポジトリで版をそろえやすく、別リポジトリを増やさないため
- 公開: Vercelプロジェクト `sabalang`（Root Directory: `site`）
- デザイン: 鯖モチーフ（深海の青緑＋銀）。ライトテーマ「浅瀬」へ切替可能
- 公開URL: https://sabalang.vercel.app
- 内容の正本はリポジトリ側のドキュメント。サイトは入口と
  要約に徹し、詳しい手順は各ドキュメントへリンクする
- 英語ドキュメントは `README.md`（英語ガイド）と
  `examples/README.en.md`（サンプル索引の英語版）が入口で、
  日本語版が正本という前提は変わらない

ローカル確認:

```bash
python3 -m http.server 8000 --directory site
```
