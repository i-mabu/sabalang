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
  store.py            保存領域（メモリ / SQLite、範囲ビュー）
  scheduling.py       定時実行の時刻計算
  fake.py             偽Discord環境（テスト・dry-run）
  discord_adapter.py  discord.py による実接続（任意依存）
  cli.py              saba コマンド
  ops.py              運用（new / test / doctor、エラー通知）
  tts.py              読み上げ連携（VOICEVOX互換 / 外部コマンド）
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
   - イベントごとの必須 intent
   - 危険な操作に対する `permission` 宣言と `guild_only`
   - `message.content` に対する `message_content` intent
   - トークンらしき文字列の警告
4. `runtime.Runtime` が1イベント分を評価する。
   送信はアダプタの `reply` / `send` / `log` へ委ね、
   同期・非同期のどちらでも受け付ける。
5. アダプタが実際の送信先を決める。
   - 偽Discord: 記録だけする（テスト、dry-run）。
     部品のセッション（所有者、期限、ページ位置）も保持し、
     ボタン・選択・モーダル送信を再現する。管理操作は
     偽メンバー・偽ロール・偽チャンネルの状態へ反映する。
     store はメモリ内（store_path 指定時は SQLite）、
     定時実行は偽の時計で発火を再現する。音声はサーバーごとの
     接続・キュー状態を保持し、finish_playback で再生終了を再現する
   - 実Discord: discord.py で送信する。Embed は discord.Embed、
     ボタン・選択は discord.ui.View、モーダルは discord.ui.Modal
     へ変換する。永続部品は起動時に add_view で登録する。
     管理操作は discord.py のメンバー・ロール・チャンネル
     操作へ変換し、権限不足は日本語エラーへそろえる。
     store は SQLite ファイルへ永続化し、定時実行は
     asyncio タスクで次回時刻まで待って実行する。音声は
     サーバーごとの VoiceClient とキューをマネージャが持ち、
     再生終了コールバックから次曲と on playback_end へつなぐ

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
- **権限宣言**: kick / ban / timeout、ロール・チャンネル操作、
  メッセージ管理などの危険な操作は、対応する `permission` 宣言が
  無いと実行前にエラーになる。コマンドでは宣言が実行者の必須権限
  （実接続では default_permissions）にもなり、Bot自身の権限も
  実行時に確認する。`administrator` 宣言は警告する。
- **無い値**: 検索で見つからない対象は `none` になり、
  `exists` と `== none` で分岐できる。`none` のプロパティを
  読むと日本語エラーになる。
- **保存領域の範囲**: store は guild / member / global の3範囲で、
  項目は型と default を宣言する。member はサーバーとメンバーの
  組で分け、サーバーをまたいで漏れない。未保存の項目は default を
  返し、reset で default へ戻る。保存先は SQLite
  （dry-run とテストはメモリ内）で、値は文字列・数値・真偽値だけ。
- **運用コマンド**: `saba new` はテンプレートと Docker / systemd
  例を生成し、トークンは生成しない。`saba test` は偽Discordで
  ready・message・全コマンド・全scheduleを流し、`.test.json` の
  期待文字列も確認する。`saba doctor` は接続せずに環境を診断し、
  トークンの値は表示しない。
- **エラー通知と再接続**: 実行時エラーは標準エラーへ出し、
  `SABA_ERROR_CHANNEL_ID` 設定時はそのチャンネルへも通知する
  （メンション無効、同じ通知は60秒に1回まで）。利用者には詳細を
  出さない。切断・再開・再接続は案内を出し、取りこぼした
  定時実行は再実行しない。
- **音声**: VC参加は `self_deaf` で音声を受け取らない。
  再生はBotフォルダ内の音声ファイルだけに限ってURL再生を
  許可せず、キューはサーバーごとに20件まで。読み上げは
  VOICEVOX互換HTTPか外部コマンドへ委ね、設定値は表示せず、
  外部コマンドはシェルを使わない。文章は200文字までで、
  メンションやURLは読み替える。参加・再生には connect / speak
  権限宣言と guild_voice_states intent が必要。
- **定時実行**: daily はタイムゾーン付きの壁時計、every は間隔で
  次回を計算する。既定はサーバーごとに実行し、global は全体で
  1回だけ。止まっていた間の取りこぼしは再実行せず、再起動後の
  次回から数える。間隔の下限は1分。
