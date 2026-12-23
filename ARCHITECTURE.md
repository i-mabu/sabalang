# 🏗️ アーキテクチャ

SabaLang は、構文木と実行部を分け、Discord 依存を
アダプタへ閉じ込める構成にしています。

```text
src/sabalang/
  lexer.py            字句解析
  parser.py           構文解析
  ast_nodes.py        構文木
  checker.py          型・権限・intent の検査
  runtime.py          式と文の評価、メンション無効化
  fake.py             偽Discord環境（テスト・dry-run）
  discord_adapter.py  discord.py による実接続（任意依存）
  cli.py              saba コマンド
  errors.py           行番号付き日本語エラー
```

## 流れ

1. `lexer.tokenize` がソースをトークン列にする。
   改行は文の区切りとして残し、セミコロンは省略可能にする。
2. `parser.parse_source` が構文木を作る。
   文字列補間 `{member.mention}` は式として解析する。
3. `checker.check_program` が実行前に検査する。
   - bot 宣言、intent の妥当性
   - イベント、コマンド名、description、オプション定義
   - 変数とプロパティの存在、型の整合
   - `message.content` に対する `message_content` intent
   - トークンらしき文字列の警告
4. `runtime.Runtime` が1イベント分を評価する。
   送信はアダプタの `reply` / `send` / `log` へ委ね、
   同期・非同期のどちらでも受け付ける。
5. アダプタが実際の送信先を決める。
   - 偽Discord: 記録だけする（テスト、dry-run）。
     部品のセッション（所有者、期限、ページ位置）も保持し、
     ボタン・選択・モーダル送信を再現する
   - 実Discord: discord.py で送信する。Embed は discord.Embed、
     ボタン・選択は discord.ui.View、モーダルは discord.ui.Modal
     へ変換する。永続部品は起動時に add_view で登録する

## 設計判断

- **英語構文、日本語エラー**: キーワードは英語中心にし、
  エラーメッセージとドキュメントは日本語にする。
- **非同期を隠す**: 利用者は `async` / `await` を書かない。
  実行部は非同期アダプタを await し、偽環境では同期APIで包む。
- **IDは文字列**: Discord の ID は大きく、数値化すると
  精度を落とすため、プロパティでは文字列として返す。
- **安全側既定値**: Bot自身のメッセージ除外、
  `@everyone` / `@here` / ロールメンション無効化、
  トークンは環境変数のみ、特権 intent の明示必須。
- **任意依存の分離**: discord.py が無くても、検査、dry-run、
  テストはすべて動く。実接続時だけ必要になる。
- **コメント形式**: コード内コメントは絵文字付き1行形式・日本語。
- **部品の期限と所有者**: 一時部品は既定180秒で期限切れになり、
  押されてもエラーではなく案内を返す。`owner_only` の部品は
  実行した人だけが操作できる。永続部品は期限なしで、再起動後に
  復元するためラベルや選択肢を固定文字列に限る。
- **ページ送り**: `pages` は前へ・次へボタンを自動で付け、
  ページ位置は部品セッション（実接続では View）が保持する。
