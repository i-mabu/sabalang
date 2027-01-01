# 📝 更新履歴

## [Unreleased]

- 🐞 Rust単体版で、メッセージ用コンテキストメニューの `target` に
  本文しか入らず投稿者（`target.author.id` 等）が空になる不具合を
  修正した。`resolved.messages` の実形から投稿者込みで組み立て、
  `message` にも同じ対象を入れる。あわせて `avatar_url` が
  Rust単体版のメンバー文脈で常に空だった問題も直し、アバター
  ハッシュから CDN URL を組み立てるようにした。


## [0.40.0] - 2027-01-01

- 🖼️ 名言画像生成 `make_quote_image(avatar, "generated/quote.png",
  {text, author, username})` を追加した。左に大きなアバターを
  グレースケール＋黒フェード、右の黒地に大きな引用文・表示名・
  @ユーザー名を描く 1200x675 画像を生成する。アバターは
  Discord CDN の画像URL・添付・Botフォルダ内の画像を受け付ける。
  実描画は Python版（Pillow＋Noto Sans CJK、カラー絵文字対応）と
  Rust単体版（埋め込みビットマップフォント、カラー絵文字対応）で、
  他実行系は dry-run 記述子（1200x675）まで対応する

- 🔢 版を `0.39.4` → `0.40.0`（minor）に同期した

## [0.39.4] - 2027-01-01

- 🐞 全 7 IR VM（Python `src/sabalang/ir_vm.py` / Rust `runtimes/rust/main.rs` /
  Go `runtimes/go/main.go` / Node.js `runtimes/node/saba-vm.mjs` /
  TypeScript `runtimes/typescript/src/vm.ts` / C# `runtimes/csharp/Program.cs` /
  Java `runtimes/java/SabaVm.java`）の `property` 評価を修正し、
  オブジェクトが実フィールド `size` / `length` / `count` を持つ場合は
  キー数（要素数）より先に実フィールド値を返すようにした（`attachment.size`
  等が `19` のようなキー数になる不具合を解消。実フィールドが存在しない場合や
  リスト・文字列に対するフォールバック挙動は維持）

- 🧪 共通テストデータ `runtimes/testdata/property-size.{saba,ir.json,actions.json}`
  を追加し、19 フィールド相当の `attachment.size`（`123456`）・`length`・
  `count`（`0` を含む）の実フィールド優先と、未定義時の要素数フォールバックを
  全 7 実行系で照合するようにした。あわせて `tests/test_regressions.py` に
  `size: None` およびリスト・文字列フォールバックの回帰テストを追加した

- 🔢 全実行系・package metadata・lockfile・Go 埋め込み再コンパイルテンプレートを
  `0.39.3` → `0.39.4`（patch）に同期した

## [0.39.3] - 2027-01-01

- 🔊 Rust 単体版音声サイドカーの録音パイプラインを話者別独立 Ogg/Opus
  デコーダ（`SpeakerDecoder`・上限 32 話者・話者ごとの `serial` /
  `sequence` / `granule` と開始オフセット）へ分離し、終了時に全話者の
  PCM を飽和加算で単一 WAV へ合成する構成へ刷新した（単一話者・0 話者の
  既存互換維持、一時 `.pcm` ファイルは `finish` / `abort` / `Drop` で
  破棄）。複数話者が同時に発話しても Ogg ストリームが破損しなくなり、
  2 話者同時発話の単体テストを追加した（R-01）

- 🛑 `SIGTERM` / `SIGINT` 受信時に `backend.stop()` で全ギルド退出および
  Gateway 切断を行ってから終了コード `0` で停止するグレースフル終了を
  実装した（R-02）

- 🔁 起動時の `verify_token` に指数バックオフ付き有限リトライ
  （最大 4 回、恒久的な HTTP 400/401/403/404 は即時失敗）を追加し、
  失敗時や Gateway 致命的エラー時は `/v1/voice/health` を
  `status: "error"` へ更新して終了コード `1` で終了するようにした（R-03）

- 🔐 `SABA_VOICE_SIDECAR_TOKEN_PREVIOUS` による新旧デュアルトークンの
  定数時間比較（長さ差分を含む非短絡比較）を追加し、無停止での
  サイドカー認証トークンローテーションに対応した（R-04）

- 📈 `/v1/voice/health` の応答を拡張し、既存の `ok` / `name` / `status`
  を維持したまま `version` / `uptime_sec` / `gateway_connected` /
  `active_guilds` / `dave_required_guilds` / `ffmpeg_available` /
  `last_error` / `rss_bytes`（Linux の `/proc/self/status` `VmRSS`）を
  返すようにした（R-05）

- 🛡️ HTTP サーバに同時接続上限（64 接続、超過時は HTTP `503` JSON）と
  書き込みタイムアウト（30 秒）を追加し、非対応の `Transfer-Encoding`
  には HTTP `411`、不正な `Content-Length` には HTTP `400` を明示的に
  返すようにした（R-06）

- ⏱️ 録音 `finish` / `abort` の `ffmpeg` 終了待ちにタイムアウト
  （5 秒 poll → `SIGKILL` → 2 秒回収）を導入し、停止した子プロセスで
  ハングしないようにした（R-07）

- 🔒 `TextToSpeech` の `list_speakers` / `request_bytes` に
  `EngineResolver` ベースの URL・IP 検証（`metadata.google.internal` /
  `metadata` / `169.254.169.254` / `100.100.100.200` / `fd00:ec2::254` /
  link-local / unspecified / multicast 遮断、loopback 許可）を適用した
  （R-08）

- 🔢 全実行系・package metadata・lockfile・Go 埋め込み再コンパイルテンプレートを
  `0.39.2` → `0.39.3`（patch）に同期した

## [0.39.2] - 2027-01-01

- ⚡ `src/sabalang/store.py` のトップレベル `import asyncio` と
  `from concurrent.futures import ThreadPoolExecutor` を
  `SqliteStore._get_executor()` および `SqliteStore.run_async()` 内へ
  遅延 import 化し、型注釈は `from __future__ import annotations` と
  `if TYPE_CHECKING:` で解決した。これにより `FakeDiscord` 起動時に
  不要な `asyncio` / `concurrent.futures` が読み込まれなくなった
  （実測: 起動 126.4 ms → 108.1 ms / -14.5%、アイドル RSS
  26.1 MB → 23.3 MB / -10.7%、`sys.modules` 200 → 159 / -41件）

- 🔢 全実行系・package metadata・lockfile・Go 埋め込み再コンパイルテンプレートを
  `0.39.1` → `0.39.2`（patch）に同期した

## [0.39.1] - 2027-01-01

- 🐞 `v0.39.0` タグの Release ワークフローで `Generate release notes` が
  `CHANGELOG.md に v0.39.0 の節がありません` で停止した問題を修正した。
  `## [0.39.0] - 2027-01-01` と `## [0.39.1] - 2027-01-01` の節を追加し、
  空の `## [Unreleased]` を残す構成へ整理した。`release.yml` では空の節も
  拒否するよう補強し、`src/sabalang/__init__.py` 読込みに `encoding="utf-8"`
  を明示した

- 🧪 再発防止として、`tests/test_packaging.py` に `release.yml` の
  `Check version matches tag` および `Generate release notes` の抽出実行テストを
  追加し、現行バージョンに対応する非空の節が `CHANGELOG.md` に存在することと
  不一致タグ・空節を拒否することをCIで検証するようにした

- 🐛 `install.sh` の全角括弧直前にあった未波括弧の変数展開6箇所
  （`${RUNTIME}`・`${VERSION}`・`${OS_RAW}`・`${ARCH_RAW}`・`${EXPECTED_HASH}`・
  `${ACTUAL_HASH}`）を波括弧形式へ修正し、macOS `/bin/sh` での互換性不具合を
  解消した

- 🐛 `scripts/generate_package_manifests.py` の `main()` で標準出力・
  標準エラー出力を UTF-8 へ `reconfigure` し、Windows `cp1252` 環境での
  出力エラーを防いだ

- ✅ CI の `installer-packaging` ジョブを `ubuntu-latest` / `macos-latest` /
  `windows-latest` の3 OS へ広げ、`FastServer` と疎通ポーリングを用いた
  ローカル HTTP モックでの `install.sh` / `install.ps1` 実導入・SHA-256 検証・
  不正ハッシュ／形式拒否・失敗時ログ出力、および CLI 経由での
  Homebrew/Scoop マニフェスト生成・構文検査を追加した

- 🔢 全実行系・package metadata・lockfile・Go 埋め込み再コンパイルテンプレートを
  `0.39.0` → `0.39.1`（patch）に同期した

## [0.39.0] - 2027-01-01

- 🔢 次回版を 0.39.0 に統一した。Pythonを版数の正本とし、各実行系の
  既定版とHTTP User-Agent、RustのCargo manifest/lockfile、
  TypeScriptのpackage.json/package-lock.jsonも同期した。0.38.0の
  配布済みREADME・導入手順・リリースノートは、公開済み版の記録として
  維持した

- ✨ 導入・更新の利便性を改善した。SHA-256検証・PATH設定・
  Go/Rust切替に対応した1行インストーラー（`install.sh` /
  `install.ps1`）を追加した。`saba self-update`（`--check`・
  `--version`・`--runtime` 対応）を Go/Rust単体バイナリと
  Python版へ追加し、サイレント自動上書きを行わず手動実行・
  SHA-256検証・原子的差し替え（Windowsは `.old` 退避）・
  Python版は更新コマンド案内とした。`packaging/` に
  Homebrew Formula / Scoop manifest のテンプレートと生成
  スクリプト（`scripts/generate_package_manifests.py`）を
  追加し、`release.yml` での自動生成・リリース添付へ連携した
  （外部 tap/bucket 公開は未実施）。あわせて `README.md`・
  `README.en.md`・`GETTING_STARTED.md`・
  `GETTING_STARTED.en.md` を表形式中心の読みやすい構成へ整理した

- ⚡ Goコンパイラ／実行系の頻出経路で一時割当てと正規表現処理を
  減らし、ホットパスの処理量を抑えた。埋め込み実行系テンプレートを
  CLI側の正本へ戻して再生成し、各言語のコメント・
  書式を規約に合わせた整理も反映した。CIではWindows/macOS上の
  インストーラーdry-run、Python/Go/Rustのself-updateテストと、
  生成後のHomebrew Ruby Formula／Scoop JSON構文検査を追加した。
  さらに、タグの版数確認時にCargo.tomlを読むrelease workflowで
  `tomllib` のimport漏れがあったため修正し、公開準備テストへ
  再発防止の検査を追加した

- 🔐 外部レビューのCI・公開・セキュリティ指摘へ対応した。
  Node.js実行系の単体テストをCIへ追加し（Node 18・22・24）、
  TypeScript実行系もengines下限のNode 18で回すようにした。
  GoはCI・リリース・go.modを1.24へ統一した（Goテストは
  PRでも実行済み）。PyPI公開は同じコミットの全CI成功を
  待ってから行い、手動公開でもタグの内容を公開するよう
  直し、公開用ActionをコミットSHAで固定した。リリース
  ノートのPyPI説明は公開する旨へ修正済みであることを
  確認した。相対パス検証は末尾ドットと代替データ
  ストリーム表記（`a.exe.`、`d/a.exe::$DATA`等）を
  拒否するようになり、Node/TypeScript/Go/Rust実行系も
  同じ判定へそろえた。存在しない `editors/` の
  MANIFEST.in指定を外し、テスト件数の下限を現行へ
  更新した。RuffとmypyをCIへ段階導入し（行長と
  エラーが残るモジュールは当面除外を明記）、未使用
  importを解消した

- 🧹 外部レビューの整理系指摘に対応した。実行系を正式
  （Python・Node.js）と実験的（TypeScript・Go・C#・Java・
  Rust）に区分し、定義をIR.mdと各実行系READMEへ明記した。
  全実行系共通のテストデータ5ケース（原稿・IR・期待
  アクション列）を `runtimes/testdata/` へ追加し、CIの
  各ジョブで期待値とdiffするようにした。版数は
  `src/sabalang/__init__.py` の `__version__` だけを正本とし、
  pyproject.tomlはdynamic versionで読み、公開名 `__all__` は
  `_LAZY` から生成する形にした。checker.py（42行）と
  parser.py（25行）の79文字超えを折り返し、未使用importを
  削除した（再エクスポートと可用性確認のimportは保持）。
  READMEは導入と最小例だけを残し、詳しい仕様を `docs/` へ
  分けた（日本語マニュアルが正本、英語ガイドも同様に分割）

- 🧹 外部レビューの保守指摘（コード分割・長い関数・同期
  SQLite・広いexcept）へ対応した。実接続の `run_bot`
  （約4,660行）を共有状態 `BotContext` 経由の部品
  モジュール（ビュー／ペイロード／操作／イベント／
  コマンド／定期実行）へ分け、`_community_builtin`・
  `_check_community_builtin`・`_check_action` は名前と
  処理関数の対応表で振り分ける形にした。SQLite storeは
  実測（通常0.01〜0.5ms、競合時はbusy_timeout 5秒級）を
  踏まえて計測（件数・合計・最大・遅い件数の警告）と
  専用スレッド実行を追加し、イベントループを止めない
  ようにした。広い `except` 76か所のうち型を絞れる
  14か所を絞り、無言のフォールバックは全てdebugログへ
  残すようにした（残りは報告・再送出する隔離境界）。
  動作・IR・公開APIは不変で、分割前後のAST等価と
  examples 208件・dry-run一致で確認した

## [0.38.0] - 2026-12-31

- 🧪 Rust単体バイナリのCI（4プラットフォーム）で、ffmpegが無い
  ランナーでは録音テストが、Windowsでは`/bin/cat`・`/bin/sh`前提の
  `run_external`テストが落ちていた問題を直した。ffmpegが無い環境では
  録音区間だけを省略し（再生・映像と同じ扱い）、`run_external`区間は
  Unix以外で省略する。CIとReleaseの共通定義ではテスト前にffmpegを
  用意し、録音区間も実際に検証する。あわせて、Windowsでも
  SQLite書き込みに対応したのに `import-store` だけUnix限定の
  まま残っていたため、Windowsでもコンパイル・書き込みできる
  ようにした

- docs・CONTRIBUTING・SECURITY等へ説明画像と流れ図を追加しました。
- READMEへ生成バナー画像を追加しました。


- 🧩 Node/TypeScript/C#/Java実行系の新IR残差をそろえた。
  Components V2 `layout` の評価と実送信・編集、メディア
  組み込み5件、`run_external`、`replace_dict` /
  `apply_dictionary`、型付きdry-runダミーと選択・モーダル
  文脈、`join(null)`、リスト・レコードの文字化、
  ブロックスコープ、`emoji_mention`、HTTP payload短縮形、
  C#の正準JSON非BMP絵文字をPython参照実装へ合わせた。
  メディア実処理はNode/TypeScript/C#がPNG中心（他形式は
  明示エラー）、JavaがImageIO対応形式（WebP出力は明示
  エラー）で、実Discord目視は未実施

- 🔐 依存関係の監査を広げた。Rust依存を互換範囲で更新し
  （ureq 3.6.1、serde_json 1.0.158等、実接続・単体バイナリ
  両ロック）、単体バイナリ側の `Cargo.lock` をDependabotと
  CIの `cargo audit` の対象へ加え、TypeScript実行系の
  `npm audit` もCIでmoderate以上を失敗させるようにした。
  既知のmoderate 2件（Pillow 13.0.0のCVE-2026-137940と
  PyNaCl 1.5.0のCVE-2025-69277）は2026-12-31に再確認し、
  前者は修正版13.1.0が未公開、後者はdiscord.py[voice]の
  PyNaCl<1.6上限と両立しないため固定を継続する。対象API
  （ImageMath、ed25519点検証）を使い始めたらテストで
  止まるようにした

- 🖼️ Rust単体バイナリのメディア対応を広げた。JPEGは
  ロスレス予測（SOF3、予測子1〜7・ポイント変換・
  リスタート時の予測リセット・任意の標本化率、ffmpeg等の
  精度9・可逆色変換RGB形式含む）と精度2〜16bit
  （12bitの逐次・プログレッシブDCTとロスレスを8bitへ
  換算）の復号に対応した。算術符号（SOF9〜11）と階層型
  （SOF5〜7・13〜15）は、統計モデルと差分フレームの
  検証用符号化器が手元になく誤復号を避けるため、理由を
  示す明示エラーのままにした。WebPはロッシー符号化
  （VP8キーフレーム、ブール算術符号・順DCT/WHT・
  16x16/8x8予測モード選択、alphaはALPHでロスレス保持）
  に対応し、出力時はロスレスVP8LとロッシーVP8の小さい方を
  自動で選ぶ（アニメーションはフレームごと）。平坦な絵は
  ロスレスのまま完全一致し、写真的な絵はロッシーで
  小さくなる。make_image・frame_imageの文字は複合絵文字
  （ZWJ連結・国旗・肌色・キーキャップ・タグ国旗等、
  Noto Color EmojiのGSUB合字表から約4,000シーケンスを
  埋め込みフォントへ追加）を最長一致で1セルに合成して
  描画するようになった。検証はffmpeg・Pillow（libwebp）
  との相互運用と単体テストで行い、実Discord目視は未実施

- 💾 SQLite storeの書き込みを安全化し、対応OSを広げた。
  Rust単体バイナリはWindowsでも `winsqlite3.dll` を動的に
  読み込んでSQLiteへ書けるようになり（Linux/macOSは従来どおり
  システムのlibsqlite3）、Go版のcgoビルドはmacOS
  （libsqlite3.dylib）でも書き込めるようになった。既存DBは
  書き込む前に `PRAGMA integrity_check` で整合性を確かめ、
  壊れていれば上書きせず明示エラーで止める。表・列・索引を
  足すなど既存DBの形を変える場合だけ、先に `VACUUM INTO` で
  `<DB>.bak-YYYYMMDD-HHMMSS` へ退避コピーを取り、表の用意と
  保存・履歴追記・リマインダー完了は取引で行う。純Go/Rustの
  SQLiteファイル形式writerは、B-tree・freelist・
  WAL/journal・libsqlite3互換ロックまで再現しないと共有
  storeを他プロセスと同時に書くときに既存DBを壊す恐れが
  あるため、意図的に実装せず、書き込みは本物のlibsqlite3に
  任せる（読み取りとJSON storeへの移行は純Go/Rustのまま）

- 🔊 Rust単体バイナリの音声サイドカーへ音声トランスポートを
  配線し、DAVE必須の通話へも参加できるようにした。本体
  Gateway（op4・VOICE_STATE/SERVER_UPDATE・再接続）、音声
  Gateway v8（Identifyで `max_dave_protocol_version=1` 申告・
  Ready・Select Protocol・Session Description・Heartbeat・
  Speaking・DAVE op 21〜31・切断時resume）、UDP IP
  discovery、RTP＋転送暗号化（`aead_aes256_gcm_rtpsize`
  優先、`aead_xchacha20_poly1305_rtpsize` は自前実装で公式
  テストベクタ検証）、DAVEフレーム暗号化との配線（送信・
  受信とも。無音パケット素通し、平文フレームは録音へ混ぜ
  ない）までを担う。VC参加・退出・移動・受信有無切替、
  再生キュー・一時停止・再開・停止・ループ・音量、読み上げ
  （TTS）、録音（WAV）・文字起こし・録音削除、ステージVC
  （発言者への昇格を試み、権限不足は明示エラー）、状態確認
  （参加者一覧付き）と playback_end / recording_end /
  transcription イベントもPython版・Go版と同じ形で使える。
  DAVEフレームはOpus/VP8/VP9に加えH264/H265（Annex Bの
  NAL単位）・AV1（OBU列）の非暗号化範囲にも対応する。
  検証はモックGateway/UDPの統合テスト（平文・DAVE・
  ステージ・resume）と公式暗号テストベクタで行い、
  実Discord確認は未実施
- 📹 映像操作 `start_video` / `stop_video` を追加した。
  Botフォルダ内の動画ファイル（mp4・mov・webm・mkv、
  URL・絶対パス・`..` 不可、`loop` オプション、`permission
  stream` 必須）を通常VCのカメラ映像として送る。voice状態に
  `streaming` / `stream` を追加し、全実行系の正規化・
  dry-run・偽Discordで同じ遷移にした。Rust単体版
  サイドカーは音声Gateway Identifyの映像申告、Readyの
  映像SSRC/RTX SSRC、Select ProtocolのH264申告、op 12、
  本体Gateway op 4の `self_video`、ffmpeg変換したH264
  Annex BのRTP送信（単一NAL/FU-A、DAVE必須時はフレーム
  暗号化）まで実装し、モックGateway/UDPで検証した。
  Python版・Go版サイドカーでは明示エラー（503）にする。
  Go Live専用の別ストリーム接続は対象外で、Discord側の
  Bot映像制限と実Discord表示は未確認
- 🔁 Rust版・Go版サイドカーの本体Gatewayへresumeを実装した。
  READYの `session_id` / `resume_gateway_url` と連番を保持し、
  切断時はop 6 Resume、op 7はresume前提で閉じ、op 9の
  resumable偽とclose 4007/4009ではセッションを捨てて
  Identifyし直す。heartbeat ACKなしの接続は閉じて
  再接続し、バックオフへjitterを付けた。Go版は音声Gateway
  resume（op 7）も実装し、DAVE必須通話の503案内に
  Rust単体版 `saba-rust voice-sidecar` を追加した
  （Go版DAVE本体は未実装のまま）
- 🧪 Rust単体バイナリの4プラットフォーム
  （linux/amd64・linux/arm64・windows/amd64・darwin/arm64）
  確認を、タグpush時だけでなくCI（push/PR）でも回すようにした。
  Releaseと共通のreusable workflow
  （`.github/workflows/rust-binaries.yml`）で各OSランナーの
  ネイティブテスト・releaseビルド・実機smoke
  （`--version`・`check`・dry-run）を行い、CIでは
  `runtimes/rust/` 配下かビルド定義が変わったときだけ実行して
  成果物は残さない。依存クレートの取得はキャッシュするが、
  `target` はキャッシュせずリリース成果物へ古い生成物を
  混ぜない。手動実行（workflow_dispatch）でも確認できる
- 🔢 数値のJSON表記・文字列化を実行系間でそろえた。正準表記は
  JavaScriptの `String(number)` /
  `JSON.stringify(number)` と同じ形で、整数値は小数点なし
  （`1.0` は `1`）、`-0` は `0`、指数表記は絶対値が
  `1e21` 以上か `1e-6` 未満のときだけ使う（`1e+21` /
  `1.5e-7`、`0.00001` は固定表記）。Python版が
  dry-runアクション・store保存値等へ `1.0` / `180.0` /
  `1e-05` と書いていた差と、Go/Rust版の `to_text` の
  指数表記の差（`1e-05` / `0.0000001`）を解消し、
  `to_text`・dry-runアクションJSON・store／履歴／
  セッション／reminder保存値・HTTP `json` 本文・
  Discord payload・import-store／migrate-store保存値を
  Python／Go／Rustで同じ表記にした。有限でない数値は
  JSONでは `null`。IRファイル自体は従来表記を保ち生成IRの
  バイト一致は変わらない。`scripts/dry_run_parity.py` は
  数値表記を吸収せず生JSONテキストで厳密比較する
- 🔢 数値表記の残差も統一した。内部プロトコル
  （音声サイドカーHTTP・VOICEVOX `audio_query` 再送・
  TTSコマンドの `{rate}`・LSP・JSONログ）とHTTP数値
  ヘッダー・クエリ値、Java／C#実行系の `to_text`・JSON
  書き出し、Rust版Discord payload
  （serde_json経由で `1e-6` / `1e+20` へずれていた分）も
  正準表記にした。Go版dry-runはIR・store・HTTP応答JSONの
  辞書キー順を保つようになり、Python／Rustとキー順まで
  一致する（parity確認も生テキスト厳密比較へ変更）。
  Sabaの数値は全実行系でIEEE 754倍精度とし、
  `9007199254740991`（`2^53 - 1`）を超える整数は実行値に
  なるときに最も近い倍精度へ丸める（Python版の任意精度整数
  保持を解消。大きなIDは文字列で持つ）。IRファイル自体は
  バイト一致優先で従来表記を保ち、import-store／
  migrate-storeのファイル移行中とLSPリクエストIDは
  整数表記を正確に保つ（実行値として読むと丸める）
- 🔐 Rust単体バイナリへDAVE（Discord音声E2EE）のコアを実装した。
  MLS 1.0 ciphersuite 2（P-256 ECDH/ECDSA・AES-128-GCM・
  SHA-256、HPKE、TreeKEM、external_senders・Add/Remove提案・
  PublicMessage・Welcome/Commit処理）、フレーム暗号化
  （切り詰めタグ・ULEB128 nonce・非暗号化範囲・supplemental
  data、Opus/VP8/VP9、無音パケット素通し、nonce再使用拒否、
  epoch authenticator表示）、音声ゲートウェイop 21〜31の
  セッション状態機械（pending commit・transition・旧epoch鍵の
  10秒保持・不正Commit/Welcome時のop 31とリセット）までを
  純Rustで担う。依存は増やさず、rustls経由で既にあるringを
  直接依存化してSHA-256/HMAC/AES-GCM/乱数に使う。P-256演算は
  自前実装で定数時間ではなく、通話ごとの使い捨て鍵前提。
  検証はRFC 9180/9420系テストベクタとモックゲートウェイの
  単体テストで行い、実Discord確認は未実施。音声トランスポート
  への配線は上記のとおり別途実施した。
  KeyRatchet導出式・送信nonce開始値・GroupInfo暗号化のAAD・
  full nonceのバイト順・ProposalRef revoke形式は実相互運用で
  要確認

- 🔧 Python版・Go単体版のIR dry-runをRust単体版へそろえた。
  必須オプションは宣言した型どおりのダミー値（choices・
  数値・真偽・チャンネル・ロール・メンバー・添付等）になり、
  ボタン／選択ハンドラへ `selected_count`・`selected_items`・
  `selected_ids` も渡る。モーダル送信値は項目の種類どおり
  （選択・ユーザー／ロール／チャンネル／mentionable選択・
  ファイル、`_values` 一覧付き）になる。欠けた一覧
  プロパティの `join` は空文字、レコードの文字列化は
  他実行系と同じ `[object Object]` にした。examples全25件で
  Python／Go／Rustのdry-runアクション列が一致することを
  `scripts/dry_run_parity.py` で確認できる

- 📦 Rust単体バイナリを追加した。コンパイラ
  （lexer・parser・checker・IR生成）をRustへ移植し、既存の
  Rust実行系（dry-run＋Discord実接続）と同一バイナリ
  （`runtimes/rust/standalone/`）に統合したため、Pythonなしで
  `saba check` / `saba compile` / `saba run` ができる。
  `new`・`format`・`test`・`doctor`・`sync`・`lsp`・
  `recompile`・`voice-sidecar`・`migrate-store`・
  `reference`・`import-store`・`--watch` も単体化した。
  examples全25件とnightcalm 5体で生成IRがPython版と
  バイト一致する。音声サイドカーは転送層・話者一覧・
  文字起こし・録音削除・状態確認に加え、上記のとおり
  音声トランスポート配線でVC参加・再生・録音も担う。リリース時はGo版と同じ
  4プラットフォーム（linux/amd64・linux/arm64・
  windows/amd64・darwin/arm64）分の
  `saba-rust-<os>-<arch>` を各OSランナーでビルドして
  GitHub Releaseへ添付し、SHA256SUMSへ含める。
  生成コードのビルド警告も解消し、警告ゼロでビルドできる。
  `test` は偽Discordのケース単位テストでexamples全208件が
  成功し、コンパイラは割り当て削減でnightcalm 5体合計の
  check・compileともGo単体版より速くなった。Rust実行系へ
  メディア・外部実行・辞書置換等の組み込みとComponents V2
  レイアウト評価も追加した。実接続ホスト側も実装し、
  メディア実ファイル生成・加工（PNG・BMP・GIF・JPEG・WebPの
  読み書きを自前コーデックで対応。JPEGはベースライン・
  拡張逐次・プログレッシブDCT（スペクトル選択・逐次近似・
  リスタートマーカー含む）の復号と符号化、WebPはロスレスVP8Lと
  ロッシーVP8キーフレーム（セグメンテーション・ループ
  フィルタ・ALPH含む）の復号に対応する（JPEGロスレス予測・
  精度2〜16bitとWebPロッシー符号化は冒頭のとおり追加し、
  算術符号・階層型JPEGだけ明示エラーのまま）。
  GIF・WebPのアニメーションは全フレーム・遅延・ループを
  加工・合成・額縁でも保持する。make_imageのtextと
  frame_imageのtitle・authorはASCII・かな・JIS第二水準まで
  の漢字・カラー絵文字を収めた埋め込みビットマップ
  フォント（Noto Sans CJKとNoto Color Emoji由来、
  SIL Open Font License 1.1）で描画する）、bot宣言
  external_commandsの許可リストだけをシェルなし・
  入出力上限・タイムアウト・最小環境変数で実行する
  run_external、Components V2（container / text /
  separator / section / thumbnail / gallery / action row）
  のREST送信（編集・Webhook含む）に対応した。検証は
  モックHTTPと生成ファイル確認で行い、実Discord目視は
  未実施

- ⚡ 単体バイナリのコンパイラ（`saba check` / `saba compile`）を
  高速化した。字句解析がソース全文へ1文字ずつ触るたびに全文を
  変換していた二乗の処理を文字位置表の使い回しへ変え、生成コードの
  呼び出し規約とメソッド・組み込み呼び出しの直接実行、小さい
  辞書・集合のmap確保回避、コンパイル中だけGC間隔を広げる調整で
  割り当てを減らした。nightcalm 5体（約1.3万行）の合計で
  check・compileともPython版より速くなり、生成IRは従来どおり
  Python版とバイト一致する

- 📦 単体バイナリへ完全移行した。`.saba` → IRのコンパイラ
  （lexer・parser・checker・IR生成）をGoへ移植し、既存Go実行系と
  同一バイナリに統合したため、Pythonなしで
  `saba check` / `saba compile` / `saba run`
  （dry-run＋Discord実接続）ができる。リリース時は単体バイナリ
  （`saba-<os>-<arch>`、静的リンク、4プラットフォーム）を
  GitHub Releaseへ添付し、SHA256SUMSへ含める。examples全件で
  Python版とIRがバイト一致し、エラー文面も一致することをCIで
  確認する。`new`・`test`・`doctor`・`sync`・`format`・`lsp`・
  `recompile`・音声サイドカー（localhost限定・bearer必須。
  Go版サイドカーのDAVE・映像は未実装で、DAVE必須の通話と
  映像ではRust単体版かPython版サイドカーが必要）も
  単体バイナリへ移植し、`run --dry-run` の表示もPython版へ
  寄せた。`reference`・`import-store`・`--watch`
  ホットリロードも単体バイナリへ移植した。SQLite storeは単体バイナリ（cgo無効）でも純Goの
  読み取り専用パーサで読め、`saba migrate-store` で元DBを
  変更せずJSON storeへ移行できる。書き込みはLinux/macOS・cgo・
  libsqlite3ありの自前ビルドだけ（配布するGo単体バイナリは
  cgo無効のため書き込みは明示エラー。純Go書き込みはWAL・索引・
  共有ロックまで再現しないと既存DBを壊す恐れがあるため
  入れていない）

- 📦 IR対応範囲を拡大し、Components V2レイアウト・外部
  コマンド宣言と実行・メディア組み込みをPython版IR VMと
  Go単体バイナリで扱えるようにした。あわせてGo版
  `saba test` の偽Discord状態（履歴・リアクション・権限
  上書き・作成系レコード等）とHTTPスタブ応答をPython版へ
  寄せ、examples全208ケースが両版で成功するようにした。
  他言語実行系（Node/TypeScript/C#/Java/Rust）の新IR対応は
  残件

- 📦 単体バイナリ版音声サイドカーへDiscord音声接続を実装した。
  本体GatewayのVoice State Update、音声Gateway v8
  （Identify / Ready / Select Protocol / Session
  Description / Heartbeat / Speaking）、UDP IP discovery、
  RTP＋転送暗号化（`aead_aes256_gcm_rtpsize` 優先、
  `aead_xchacha20_poly1305_rtpsize` 必須対応。XChaCha20-
  Poly1305は標準ライブラリに無いため自前実装し公式
  テストベクタで検証）、ffmpeg経由のOpus再生
  （キュー・一時停止・ループ）と受信OpusのWAV録音までを
  Go標準ライブラリだけで担う。ただしDAVE（MLSによる
  E2EE）は未実装で、E2EE必須の通話では `join_voice` が
  Python版サイドカー（discord.py＋davey）への案内付き
  明示エラー（503）になる。検証はモックGateway/UDPの
  単体テストで行い、実Discord確認は未実施

- 📦 PUBLISHING.mdのVS Codeマーケットプレイス節を、PAT前提から
  Trusted Publishing（OIDC）方式へ整合させた

- 📦 PyPI公開（0.37.1）に伴い、README・GETTING_STARTED（英日）の
  導入案内を `pipx install "sabalang[discord]"` 形式へ切り替えた
  （git URL形式は開発版向けの注記として残した）

### 追加

- 📦 リリース時に単体バイナリ8種（Go版 `saba-<os>-<arch>` と
  Rust版 `saba-rust-<os>-<arch>`、各4プラットフォーム、Python不要で
  check/compile/run可能）をGitHub Releaseへ添付し、SHA256SUMSへ
  含めるようにした
- 📝 リリースノートと公開前チェックを
  `docs/release-notes-next.md` にまとめた
- 🔧 Markdownの相対リンク切れ検査
  （`scripts/check_markdown_links.py`）をCIへ追加した

### 変更

- 📌 ドキュメントを日本語正本へ統一した: `README.md`・
  `CONTRIBUTING.md`・`GETTING_STARTED.md`・`TROUBLESHOOTING.md`・
  `SECURITY.md`・`SUPPORT.md` は日本語版を正本ファイル名、英語版を
  `.en.md` とし、言語切替（日本語を先に表示）・参照リンク・
  PR／イシューテンプレートを更新した（旧 `.ja.md` は廃止）。
  英日併記だった `SECURITY.md`・`SUPPORT.md` は日本語正本と
  英語版へ分割した
- 🔧 依存関係を更新した: Rust実行系の `ureq` 3.6.0→3.6.1
  （`ureq-proto` 0.7.2→0.7.3）、TypeScript実行系の
  `@types/node` 24.19.5→25.9.13、Python推移的依存の
  `audioop-lts` 0.3.0→0.3.1。CIはNode.js 24へ上げ、
  リリース用 `actions/setup-go` を v7 へ統一した
- 🔧 意図的に固定している依存（PyNaCl 1.5.0、davey 0.1.7、
  `@types/node` 25系まで）は、理由を明記したうえでDependabotの
  更新提案を止めた。PyNaCl 1.5.0の脆弱性2件
  （PYSEC-2026-1448 / PYSEC-2026-3002）は、
  `discord.py[voice]` のPyNaCl<1.6上限のため修正版1.6.2と
  両立せず未解消で、CI監査でも理由付きで除外している

## [0.37.1] - 2026-12-30

- Java実行系でも、Gatewayのresume用連番が受信しただけで進み、
  切断時にキューへ残った未処理イベントが再送されず失われる
  問題を直した（Rust実行系と同じ考え方）。heartbeat用の
  受信済み連番とresume用の処理済み連番を分け、処理済み連番は
  イベント処理を終えた時点でだけ進める。旧接続のキュー残りは
  世代で破棄してresumeの再送に任せ、無効セッション後に旧
  セッションの残りが新セッションで処理されることもない。
  処理中のイベントが終わるまで再接続を待つため、二重処理にも
  ならない。READY処理前に切断した場合はidentifyからやり直し、
  新セッションの連番を前セッションと混ぜない。

- 🌐 公式サイトとVS Code拡張を専用リポジトリ（`sabalang/sabalang-site`、`sabalang/vscode-sabalang`）へ分離し、本体は `sabalang` 組織へ移管した

- Rust実行系で、Gatewayのresume用連番が受信しただけで進み、
  切断時にキューへ残った未処理イベントが再送されず失われる
  問題を直した。heartbeat用の受信済み連番とresume用の処理済み
  連番を分け、処理済み連番は本体がイベント処理を終えた時点で
  だけ進める。キューへ残った未処理分は破棄してresumeで再送
  してもらうため、二重処理にはならない。あわせて切断コード
  4007（連番不正）でもセッションを捨ててidentifyからやり直す
  ようにした（従来は4009だけ）。

- 読み上げ・文字起こしのデバッグで見つけた穴を直した。
  録音の自動停止タイマーが自分を取消して止まれない問題、
  録音中の退出で録音ファイルが残る問題、録音後も受信参加の
  ままになる問題、同じ秒の録音再開で上書きする問題、
  録音開始・停止の競合、再生開始失敗でキューが詰まる問題、
  `stop_playback` で待機中の一時ファイルが残る問題、
  未接続・キュー満杯でも合成が走る問題を修正した。
  あわせて全実行系とサイドカーの待ち時間を通常120秒・
  文字起こし660秒へそろえ、最長600秒の録音でも
  文字起こし結果が制限時間で失われないようにした。
  VOICEVOXのHTTPエラー（話者ID不正など）を接続エラーと
  区別して案内するようにした。
  さらに実測で、200字程度の合成でも30秒を超えて失敗する
  ことが分かったため、合成の制限時間を120秒へ延ばし、
  タイムアウト時は接続失敗と区別して案内するようにした。

- Rust実行系でGatewayレイテンシを実測・公開するようにした。
  heartbeat送信からACK（op 11）までの時間を記録し、`bot.ping`
  へ実測ミリ秒を入れる（従来は常に0）。あわせて1分に1回まで
  `Gatewayレイテンシ: ○ms` をログへ出し、監視・ベンチマーク表示
  から読めるようにした。

- Rust実行系でスレッド所有者（thread.owner）をowner_idから解決する
  ようにした。従来はチャンネルレコードにownerが無く、Bot自身が
  作ったスレッドでも作った人が不明になっていた。メンバー
  キャッシュに無い場合もIDだけの最小レコードを返す。Python版も
  owner_idから引く形にそろえた。あわせてBot自身・他Botの投稿も
  削除・編集ログ用メッセージキャッシュへ入れるようにし、IDだけの
  投稿者はギルドメンバーから名前を補う（名前不明の穴を塞ぐ）。

- Rust実行系で、member_updateのbeforeがキャッシュ更新で
  書き換わり、ロール変更ログが出ないことがある問題を直した。
  ハンドラへ渡す順序と、メンバーキャッシュの深い複製で保全する。
  あわせてスレッドのcategory_idを親チャンネルの所属カテゴリーに
  そろえた（従来は親チャンネルIDで、カテゴリー別ログ振り分けが
  一致しなかった）。開発環境での実接続テストで発見した
- Rust実行系で、監査ログ理由（`X-Audit-Log-Reason`）を
  URL符号化して送るようにした。日本語等の理由をそのまま
  ヘッダへ入れるとHTTP層が値を受け付けず、理由付き操作
  （一時VCの削除など）がすべて失敗していた。理由は512文字
  までとし、Go実行系・discord.jsと同じ符号化にそろえた。
- 本番反映時に見つけたRust実行系・音声サイドカーの修正を
  取り込んだ（SQLite DDLのPython版互換、共有storeの競合解消、
  session/history/リマインダーの永続化、チケット部屋作成、
  メッセージ/メンバーキャッシュ、招待追跡、Gateway再接続、
  音声イベント連番の永続化、コマンド登録の必須オプション
  並び替え、録音開始の listen(sink) 呼び出しなど）。

## v0.37.0 - 2026-12-29

- 音声操作をIRで扱えるようにした。join_voice・leave_voice・
  play・speak・pause_playback・resume_playback・stop_playback・
  start_recording・stop_recording を action として保持し、
  speech・voice_recording等の安全機構宣言も落とさない。
  dry-runでは正規アクション（フィールド順・既定値・エラー文を
  VOICE_SIDECAR.md で固定）を記録し、voice状態の遷移、
  speakの整形・上限・分割、録音告知の前置き、音声イベントの
  dry-run実行までそろえた。音声系組み込み tts_speakers・
  transcribe_file・delete_recording もホスト境界で扱う。
  実接続は各言語実行系から共通の音声サイドカー
  （`saba voice-sidecar`、localhost限定・bearerトークン必須・
  操作名ホワイトリスト・サーバー/チャンネル検証）へ委譲する
  方式とし、既存の VoiceManager・VOICEVOX読み上げ・
  whisper文字起こしを再利用する。DAVEは discord.py 側で処理する。
  実Discord接続での目視確認は未実施
- store集計（store_entries・store_count・store_sum・
  top_members）の意味論を全7実行系で本体実行系へそろえた。
  内部領域を混ぜず、guild/member/globalの区別、shared項目、
  現在サーバーへの絞り込み、top_membersの順位・名前解決まで
  共通化した
- 実フィールドを持つ `*_count`（voice.queue_count等）が
  一覧件数の補完に覆われていた問題、整数値floatの表記ゆれ、
  C#実行系の乱数手順のずれを直し、全7実行系のdry-run
  アクション列が一致するようにした
- 余分な処理を削った。storeビューの再生成を全7実行系で
  キャッシュ化し、Node.js/TypeScriptの日時フォーマッタを
  再利用し、JavaのJSON文字列解析を切り出し中心にし、
  Python実行系の起動時に画像処理モジュールを読み込まない
  形にした。安全機構は削っていない

## v0.36.0 - 2026-12-29

- IR v5として、全7言語実行系（Python・Node.js・TypeScript・
  Go・C#・Java・Rust）へホスト境界をそろえた。bot宣言の
  env allow/override、http allow/allow_local/timeout/max_bytes、
  guild_leave、speech、voice_recording等の安全機構宣言、
  ハンドラ・schedule・関数のbot_permissions/bot_owner_onlyを
  IRへ保持し、黙って落ちない形にした。env/env_listと上書き、
  許可ホスト検証付きhttp_*、leave_guild等のDiscord操作文、
  find/fetch/list/create系、session、招待追跡、添付、
  send/reply戻り値、per_guild schedule、autocomplete、
  has_role/has_permission実判定、イベント系ハンドラの
  dry-run実行を共通化した。storeはSQLite保存先と
  SABA_SHARED_STORE_PATH共有先に対応する。音声操作と
  Components V2・外部コマンドは、黙って落とさず明示エラーに
  する。添字（欠けたキー・範囲外・None対象）とcatch変数
  （{message, line, filename}）の意味論も本体実行系へそろえた。
  実Discord接続での目視確認は未実施

## v0.35.0 - 2026-12-29

- IR実行系の安全機構を全ネイティブ実行系へそろえた。
  Python・Node.js・TypeScript・Go・C#・Java・Rustの全実行系で
  コマンド実行制限（guild_ids・contexts・guild_only・installs・
  channel_ids/channel_env・permissions・bot_permissions・
  bot_owner_only・クールダウン）をPython版と同じ意味論・
  同じ案内文で判定するようにした。制限なしコマンドは
  判定を省略する高速経路を通る。IRのbotへowner_ids・
  owner_envを追加し（環境変数の値そのものは含まない）、
  command_groupsへ登録用制限メタデータを追加した。登録時は
  contexts・integration_types・default_member_permissions
  （permissionsのみ。bot_permissionsは出さない）を反映し、
  guild_ids指定は指定サーバーへだけ登録する。
  TypeScript実行系はdiscord.jsを実接続時だけ読み込む形にし、
  dry-run起動の中央値は約100ms（Node.js約94ms、同一IRで
  各7回実測）。メンション抑制（allowed_mentions parse:[]）は
  維持した。実Discord接続での目視確認は未実施
- Go実行系でコマンドとハンドラを索引化し、毎回の線形走査を
  避けた。/ping相当の実行は約5.1μs、制限なし判定は
  約23ns（go test -bench実測）
- 各実行系を同一IR・同一条件で実測する
  scripts/benchmark_runtimes.py を追加した。dry-run
  起動〜終了の中央値はRust約2.8ms、Go約7.1ms、
  Java約106ms、C#約131ms、Node約188ms
  （Python版の起動は約120ms）

## v0.34.0 - 2026-12-29

- 処理速度を大きく改善した。構文木ノードを dataclass から
  __slots__ 付き軽量ノードへ替え（ast_nodes の読み込み
  約39ms→約2ms）、由来ファイルの付与を反復走査にし、
  asyncio・外部HTTP・タイムゾーン一覧の読み込みを実使用時まで
  遅らせた。実行時はプログラム単位の索引キャッシュ、実行ログ
  無効時の計時省略、リテラル本文の高速経路、制限なし
  コマンドの判定省略、偽Discordの slots 化で軽くした。
  安全機構（許可サーバー・権限・チャンネル制限・メンション
  無効化・クールダウン）は従来どおりで、制限付きコマンドは
  従来の判定経路を通る。実測（scripts/benchmark.py）:
  起動 約177ms→約120ms、/ping 約0.083ms→約0.062ms、
  RSS 約27MB→約24.5MB

- CHANGELOGの未リリース節を Keep a Changelog 形式の `## [Unreleased]` へそろえた（全リポジトリCI・設定再確認、2026-12-28）

- PyNaCl 1.6.2（CVE-2025-69277修正）への更新を検証し、
  現時点では取り込めないことを記録した。discord.py 2.7.1と
  PyNaCl 1.6.2の組み合わせ自体はSecretBoxの暗号化・復号と
  `pip check` で動作するが、`voice-recv` extraの
  discord-ext-voice-recv 0.5.2a179が `discord.py[voice]>=2.5`
  を要求し、そのvoice extraのPyNaCl<1.6上限と衝突して
  pipの解決が失敗する（ResolutionImpossible、2026-12-28実測）。
  discord.py側の上限が外れるまでPyNaClは1.5.0へ固定し、
  監査除外PYSEC-2026-1448 / PYSEC-2026-3002を維持する。
  Dependabotにはpynacl 1.6以上のignoreを追加した
  （Dependabot PR #90はこの記録をもって閉じる）

## v0.33.0 - 2026-12-27

- サイレント送信 `silent` を追加した。単文送信の後ろ
  （`send channel "本文" silent`）にもブロック形式の中
  （`silent` の行）にも書け、`allow_mention` /
  `allow_mentions` と併用できる。明示したときだけ
  Discordの通知なし送信（SUPPRESS_NOTIFICATIONS）になり、
  メンションは表示されるが通知音やプッシュ通知は届かない。
  既定は従来どおり通知ありで、`edit_message` / `update`
  では使えない。Python・Node.js・TypeScript・Go・C#・
  Java・Rustの全7言語の実行系とIRでそろえた

## v0.32.0 - 2026-12-27

- 起動とコマンド処理を軽くした。`import sabalang` と
  `saba --version` / `--help` は重い部品を読み込まず、使う名前や
  サブコマンドごとに遅延読み込みする。外部HTTP・文字起こし・
  ログファイル出力の重い標準部品も実使用時まで読み込まない。
  偽Discordはイベントループを使い回し、履歴の重複確認を索引化
  して、メッセージが積み上がっても処理が重くならないように
  した。単純な本文だけの送信には高速経路を用意した。
  安全機構（権限検証・許可サーバー・メンション無効化・
  SSRF対策など）は変えていない。測定用に
  `scripts/benchmark.py` を追加した
- v0.31.1: discord.py 2.7.1でVCへ参加できない問題を直した。
  `sabalang[discord]` へ davey 0.1.7 を追加し（0.2系は
  2.7.1の鍵遷移が完了しない報告があるため固定）、
  PyNaClは discord.py[voice] の要求に合わせて 1.5.0 へ
  そろえた。音声受信は discord-ext-voice-recv 0.5.2a179
  へ固定し、DAVEで暗号化された受信音声を discord.py の
  DAVEセッションで話者ごとに復号する互換処理を追加した
  （復号できないパケットは無音へ置き換えて受信を続ける）。
  接続失敗の案内も、不足している依存（davey / PyNaCl /
  discord-ext-voice-recv）を正しく名指しするよう直し、
  `saba doctor` でも確認できるようにした。PyNaCl 1.5.0 の
  PYSEC-2026-1448 / PYSEC-2026-3002 は、discord.py[voice] の
  PyNaCl<1.6 上限で修正版1.6.2と両立しないため、理由付きで
  監査除外した（対象はed25519点検証の特殊用途）

- DependabotのGitHub Actions更新を取り込んだ
  （setup-python 6→7、setup-node 4/6→7、setup-go 6→7、
  setup-java 4→6、setup-dotnet 4→6）。入力は従来どおりで、
  CIで全ジョブの通過を確認する
- Dependabotの残置分を検証して取り込んだ。TypeScript
  5.9.3→7.1.2（TypeScript実行系のビルドとテスト通過）、
  tungstenite 0.28→0.30.0（Rust実接続実行系の
  `cargo build --locked` 通過）。@types/node 24.19.5→26.6.12は
  discord.js経由の@sapphire/shapeshiftが参照する
  `InspectOptionsStylized` が@types/node 26で無くなり
  型検査が落ちるため残置した（discord.js側の追随待ち）
- Pillow 13.0.0のCVE-2026-137940は、2026-12-27にPyPI索引で
  修正版13.1.0が未公開（最新は13.0.0）であることと、
  本体・nightcalm-sabalangともImageMathを使っていないことを
  再確認した。公開後に版を上げて監査除外を外す

## v0.31.0 - 2026-12-27

- 受信した埋め込みの詳細を取得できるようにした。
  `message.embeds` の各件が、送信時の `embed` と同じ名前で
  読める平らなレコードになり、`title` / `description` / `url` /
  `type` / `color`（`#RRGGBB`）/ `timestamp` / `footer` /
  `footer_icon` / `author` / `author_url` / `author_icon` /
  `thumbnail` / `image`（大きさ付き）/ `video` / `provider` /
  `provider_url` / `fields` / `field_count` を
  `dict_get(emb, "footer", "")` の形で読める。`fields` の各件は
  `name` / `value` / `inline` で、無い項目は空文字・0・
  空リストで返るため存在確認は要らない。従来の
  `title` / `description` / `url` の読み方はそのまま使える
- 全7言語の実行系（Python・Node.js・TypeScript・Go・C#・
  Java・Rust）で同じ名前・同じ形にそろえた。Pythonは
  削除・編集・一括削除・履歴取得を含む全経路、他言語は
  メッセージ受信とコンテキストメニュー対象で取得できる
  （削除・編集イベント自体の対応範囲は実行系ごとに異なる）。
  偽Discord（dry-run / `saba test`）でも同じ形で読め、
  `dispatch_message_delete` / `dispatch_message_edit` へ
  埋め込みを渡してテストできるようにした
- 安全機構は変えていない。命令数上限10000、メンション
  無効化、任意コード実行・無制限ファイル／ネットワーク／
  プロセス起動・環境変数・トークン読み取りの禁止は維持した

## v0.30.0 - 2026-12-26

- PyPIとVS Codeマーケットプレイスへ公開できる形に整えた
  （#73）。PyPIはOIDCのTrusted Publishingワークフロー
  （`publish-pypi.yml`）、拡張は手動実行の公開ワークフロー
  （`publish-vscode.yml`、PATはGitHub Secrets参照のみ）と
  手順書 `PUBLISHING.md` を追加した。アカウント作成と認証は
  管理者の手作業として残し、公開そのものはまだ行っていない

- エラーメッセージの「もしかして」候補を拡充した（#76）。
  大文字小文字・ハイフン／アンダースコアの違い、単数形／
  複数形の近さ、接頭辞の一致、編集距離が小さいものを拾い、
  近い候補が複数ある場合は最大3件まで
  「もしかして A / B ですか。」と並べる。遠い名前では
  従来どおり候補を出さない。候補が出ていなかった
  イベント名・引数型・store型・timezone・ロケール・
  モーダル／reminder／履歴名・autocomplete関数名・
  メソッド名などの検査エラー、宣言名・bot設定名・文の名前の
  構文エラー、CLIサブコマンド・`saba reference --kind`・
  再コンパイル先・テンプレート名の誤りにも候補を付けた。
  `guild-messages` のようなハイフン違いは、列挙名の位置では
  1つの名前として読んで候補を案内する
- 公式サイトにブラウザで試せるプレイグラウンド
  （`site/playground.html`）を追加した（#74）。短いサンプル
  （ping・greeting・points）を書き換えて、簡易検査とdry-run相当を
  ブラウザ内だけで実行できる。Discordへ接続せず、入力を外部送信
  せず、秘密値は読みも表示もしない。トークンらしき文字列があると
  実行を止める。対応範囲外の構文は「プレイグラウンド未対応。
  本体では `saba check` で確認」と表示し、検査できたことには
  しない。トップページのnav・hero・サンプル節・リンク集から
  辿れるようにし、静的整合テスト（`tests/test_playground.py`）で
  外部送信手段がないことと、サンプルが本体の検査を通ることを
  確かめる形にした
- サンプルを4件追加し、全24件にした（#75）。
  `examples/welcome.saba`（ようこそカードと使い方の案内）、
  `examples/reminder.saba`（リマインダーと定時お知らせ）、
  `examples/poll.saba`（投票の開始・締め切り・票数確認）、
  `examples/error-handling.saba`（入力検証・try / catch・
  権限不足の案内）で、いずれも期待値ファイル付き。
  乱数・時刻に依存する出力は含めていない
- サンプル索引（`examples/README.md`）へ目的別コース5本
  （まず動かす／コミュニティ運営／保存と定時実行／画面部品／
  運用と安全）を追加し、各コースの読み順を明示した。
  公式サイトのサンプル節とREADME英日の案内も追随した。
  言語の仕様と安全な既定値は変えていない
- 英語ドキュメントの厚みを日本語版に近づけた（#77）。
  `README.md` へ構文の見取り図、ping／greeting／panel／points
  相当の短い例、安全機構の既定値、CLI一覧表、サンプル索引と
  読み順、対応言語とIR、エディタ支援、よくあるつまずき、
  未実装範囲、リンク集を足し、サンプル索引の英語版
  `examples/README.en.md` を追加して相互リンクした。
  `editors/vscode/README.md` へ英語要約を足し、日本語版が正本で
  ある旨は維持した。言語の仕様と安全な既定値は変えていない
- Python／Node.js実行系のdry-runで、乱数の種と現在時刻を
  固定し、実行環境や実行時刻でアクション列がぶれない形にした
  （#71）。乱数組み込み（`random_int`、`random_number`、
  `chance`、`choice`、`random_choice`、`shuffle`）を両実行系で
  同じ手順にそろえ、Node.js側の日付解釈も指定タイムゾーンで
  行うよう直した。実接続時の乱数と現在時刻は従来どおり。
  あわせてNode.js実行系の入口判定を実パス比較にも対応させ、
  macOSの一時フォルダのようなシンボリックリンク経由でも
  起動するよう直した

## v0.29.0 - 2026-12-26

外部提供と開発環境を改善し、エディタ支援を追加した
（#59、#60、#62、#14）。安全機構上で動作する初心者向けという
前提は崩しておらず、命令数上限10000、メンション無効化、
任意コード実行・無制限ファイル／ネットワーク／プロセス起動／
環境変数・トークン読み取りの禁止は維持した。

- VS Code拡張（`editors/vscode/`、版0.1.0）を追加した。
  シンタックスハイライト、スニペット、補完、ホバー、診断、
  フォーマッタ、ドキュメントシンボルが使える。依存パッケージは
  なく、VSIXは `scripts/package_vscode.py` で作る。
  マーケットプレイスへは未公開で、公開の判断は残した
- 言語サーバー `saba lsp`（stdio、標準ライブラリのみ）を追加した。
  Discordへは接続せず、トークンなどの秘密値は読みも表示もしない
- リファレンス検索 `saba reference` を追加した（#14）。
  宣言・文・組み込み・イベント・intent・オプション型・権限・
  予約語・CLIを名前から引ける。エディタの補完とホバーも
  同じ目録を使う
- フォーマッタ `saba format`（`--check` / `--write`）を追加した。
  意味を変えない範囲でインデント・行末空白・空行・末尾改行を
  整える
- 開発用コマンド `scripts/dev.py`（setup / test / examples /
  vscode / check）、EditorConfig、VS Codeワークスペース設定と
  タスクを追加した。Dependabotの対象へTypeScriptとRustを足し、
  CIへmacOSとVS Code拡張の確認を足した
- バージョン表記を v0.29.0 へ追随した
- 実Botトークンと実サーバーでの目視確認は未実施。
  本番nightcalm-sabalangとminasebot試作へは未反映

- 外部提供の入口を整えた（#59）。`SECURITY.md`（脆弱性の非公開
  報告と安全な既定値）と `SUPPORT.md`（相談前の確認と添える
  情報）、英語の `TROUBLESHOOTING.md` を追加した。READMEのCLI
  一覧へ `compile` / `recompile` を入れ、ライセンス節の後ろに
  あった再コンパイルとIRの説明を使用法の節へ移した。
  GETTING_STARTED（英日）へ更新・チェックサム確認・削除の手順を
  足し、パッケージメタデータ（説明・分類・URL）とsdist同梱文書を
  そろえた。言語の仕様と安全な既定値は変えていない

- 公式サイトのモーションとアニメーションを作り込んだ（#57）。
  鯖の群れの泳ぎと尾びれのしなり、立ち上る泡、底の波のうねりと
  見出し下線の流れ、カード・ボタンのホバー、スクロールで浮かび
  上がる出現、テーマ切替のクロスフェード、ナビ・コピーの小さな
  反応を入れた。`prefers-reduced-motion` で止められ、
  スマートフォンでも重くならないようtransformとopacity中心にした。
  内容は変えていない

- 公式サイトのスマートフォン表示を見直した（#55）。
  固定ヘッダーを2段に収め、手順カードのはみ出しを直し、
  表とコード例を画面幅へ収まる形にした。内容は変えていない

## v0.28.0 - 2026-12-25

主要言語へ再コンパイルする機能を追加した（#53）。
安全機構上で動作する初心者向けという前提は崩しておらず、
命令数上限10000、メンション無効化、任意コード実行・
無制限ファイル／ネットワーク／プロセス起動／環境変数・
トークン読み取りの禁止は生成物でも維持した。

- `saba recompile bot.saba --to <言語> --out <フォルダ>` を
  追加した。対象は Python・Node.js・TypeScript・Go・C#・
  Java・Rust。`.saba` を中間表現（IR）へコンパイルし、
  対象言語の入口ソースへ埋め込んだうえで実行系を同梱する
  形で、生成物がそのまま動く。生成コードの冒頭には元の
  宣言（コマンド・ハンドラ・store 等）の見出しを並べ、
  構造が追えるようにした
- 対応範囲はIRの対応範囲と同じ。変換できない構文は、
  原因と次の手順を含む日本語エラーで止め、黙って
  落とさない。生成物の dry-run 出力が元の意味論と
  一致することをCIで確認する形にした
- 各実行系の入口に、埋め込みプログラムで起動する形を
  足した（Node.jsの `runDryRun` / `runDiscord` 公開、
  Go・C#・Rustの埋め込み定数、Javaの `runEmbedded`、
  Python実行系の `run_dry_run`）
- README EN/JA、IR.md、GETTING_STARTED、公式サイト、
  バージョン表記を v0.28.0 へ追随した
- 実Botトークンと実サーバーでの目視確認は未実施。
  本番nightcalm-sabalangとminasebot試作へは未反映

- 公式サイトを `site/` に追加し、https://sabalang.vercel.app
  へ公開した（#41）。概要、導入手順、サンプルと読む順番、
  対応言語と対応範囲、よくあるつまずき、リンクと
  ライセンスを1ページにまとめ、鯖モチーフのデザインと
  ライトテーマ切替を入れた
- 公式サイトの内容を開発言語の公式サイトという観点から
  見直した（#50）。構文の見取り図、エラー表示の実例、
  CLI一覧、安全機構の節、対応範囲の内訳、更新履歴、
  英語ドキュメントとイシューへの導線、OGPメタ情報を
  追加した
- Goランタイム `runtimes/go/main.go` の `call` 内 switch の
  閉じ位置がずれていて、後半の case が switch の外に出ていた
  問題を修正した（#40）。意味論は変えていない
## v0.27.0 - 2026-12-25

対応言語と対応範囲を拡張し、あわせて全体デバッグを行った
（#43、#44、#45、#46、#47、#48、#49）。
安全機構上で動作する初心者向けという前提は崩しておらず、
命令数上限10000、メンション無効化、任意コード実行・
無制限ファイル／ネットワーク／プロセス起動／環境変数・
トークン読み取りの禁止は全言語で維持した。

- IRを版4へ上げ、選択メニュー（string／user／role／
  channel／mentionable）、投票、返信参照、ステッカー、
  メディアURL、ページ送りpayload、edit_message文、
  typing文、レコード／リストへの添字代入をIRへ足した（#43）。
  全実行系は版1・2・3・4を読み、未知の版は日本語エラーで
  拒否する。添付ファイルとComponents V2レイアウトは、
  ファイルアクセスにつながる境界としてIR未対応のままにした
- 純粋な組み込み（文字列・数値・レコード・リスト・日時の
  変換と整形）を全実行系へそろえた。IRでコンパイルできた
  サンプルが実行時に未対応組み込みで落ちる問題を直した
- Go実行系に実Discord接続を追加した（#44）。外部依存なしで、
  標準ライブラリだけでGateway WebSocketとRESTを実装した
- C#実行系に実Discord接続を追加した（#45）。Discord.Netへ
  依存せず、ClientWebSocketとHttpClientだけで実装した
- Java実行系に実Discord接続を追加した（#46）。JDAへ依存せず、
  java.net.httpだけで実装した（JDK 11以降）
- Rust実行系に実Discord接続を追加した（#47）。dry-run単体は
  外部クレートなしのままにし、実接続だけを
  `runtimes/rust/discord/` のCargoプロジェクトへ分け、
  最小依存をCargo.lockで固定した
- トークンはどの言語でもランタイムだけが環境変数
  `DISCORD_TOKEN` から読み、プログラムからは見えない。
  実接続の検証手順を各ランタイムREADMEへ置いた
- 公式サイト `site/` を追加し、鯖モチーフのデザインと
  ライトテーマ切替を入れて https://sabalang.vercel.app へ
  公開した（#41）。対応言語と対応範囲の節を
  IR版4・全言語実接続へ追随させた（#48）
- 全体デバッグで、末尾オプション付き送信（reply_toなど）が
  IR変換で黙って落ちる問題、純粋組み込み未対応、
  joinの既定区切り、round_number／percentの丸め、
  sumの整数化、appendの戻り値の言語間不一致を直し、
  回帰テストを追加した（#49）
- README EN/JA、IR.md、GETTING_STARTED、公式サイトの
  対応言語・対応範囲とバージョン表記を v0.27.0 へ追随した
- Goランタイムの `call` 内 switch の閉じ位置ずれも修正した
  （#40）。意味論は変えていない
- 本番nightcalm-sabalangとminasebot試作へは未反映

## v0.26.0 - 2026-12-25

いろんな人が使用できる形として、導入から最初の1体を動かす
までの案内を整えた（#27、#28、#29、#30、#31）。
安全機構上で動作する初心者向けという前提は崩しておらず、
任意コード実行などの逃げ道は足していない。

- `GETTING_STARTED.ja.md` / `GETTING_STARTED.md` を追加し、
  Pythonの確認、`pipx` / `uv tool` / 仮想環境 / wheelによる
  1コマンド導入、Windows／macOS／Linuxの違い、`pip` が
  使えない環境への案内をまとめた
- Discord Developer Portalでのアプリ作成、Bot追加、トークンの
  取得と再発行、特権intentの有効化、OAuth2 URL Generatorでの
  scopeと権限、テスト用サーバーへの招待、コマンド同期の
  待ち時間を含む最短手順を用意した。`saba new`、
  `saba check`、`saba test`、`saba doctor`、dry-runを
  手順へ組み込んだ
- トークンは環境変数 `DISCORD_TOKEN` のみで案内し、
  Windows（PowerShell／コマンドプロンプト）とmacOS／Linuxの
  書き方を入れた。`saba new` の生成READMEにも同じ案内を入れた
- サンプル索引へ読む順番、難易度、必要なintent、主な権限、
  トークンの要否を足した
- `TROUBLESHOOTING.ja.md` を追加し、intent未有効化、
  トークン不正、コマンドが表示されない、権限不足、
  Pythonが見つからない、discord.py未導入などの対処をまとめた
- README EN/JAを初めての人が読む順に整えた。日本語マニュアルが
  正本である形は保ち、英語版にも導入から実接続までの手順を入れた
- 他言語対応としてIRを版3へ上げ、context_menu・
  prefix_command・reminder・history・Embed／ボタンpayloadを
  IRへ足した（#32、#33）。Python・Node.js・Goで同じ意味で
  実行でき、Node.js実接続ではcontext menu・prefix・button・
  Embed／ボタン・reminder遅延実行に対応した
- TypeScript・C#・Java・Rustのdry-run実行系を追加した
  （#36、#37、#38、#39）。実接続はPython本体とNode.js実行系が
  担い、Go／C#／Java／RustはDiscordライブラリ依存の固定・
  監査・実接続検証を整えてから追加する形にした（#34）
- IR仕様と各言語の対応範囲を `IR.md` へ文書化し、第三者が
  ランタイムを書ける粒度で命令・式・dry-run順序を示した（#35）
- バージョン表記を v0.26.0 へ追随した
- 本番・テスト配置へは未反映

あわせて、Go実行系のコンパイルエラーを直した（#26）。
制御の流れを運ぶ `*flow` 型に `Error` メソッドが無く、
CIのGoジョブとPythonテストが落ちていた。意味論は変えていない。

## v0.25.0 - 2026-12-25

書きやすさの改善として、中間表現（IR）の対応範囲を広げ、
エラー案内を強めた（#23、#24、#25）。

- IRの版を2へ上げ、store・schedule・modal・command_group
  （サブコマンド）を変換対象へ追加した。send / update /
  followup / defer、break / continue / try / throw、
  レコード式とメソッド呼び出しも載せた。各実行系は
  版1と版2の両方を読み、未知の版は日本語エラーで拒否する
- Python・Node.js実行系へ同じ意味論で実装した。storeの
  保存先はホストが指定した場合だけ実行系が書き、
  プログラムからは場所が見えない。Node.js実接続では
  サブコマンド登録・モーダル表示と送信・定時実行に対応した
- Go実行系を、標準ライブラリのみでdry-run実行できる形へ
  書き換えた。CIでGoの実実行も回す。discordgo接続は
  後から足す
- 変数・関数・store項目・プロパティの打ち間違いへ
  「もしかして」候補を追加し、IR未対応エラーには原因と
  次の一手（IR.mdの対応範囲）を含めるようにした
- IR対応サンプル `examples/ir-bot.saba` を追加し、
  サンプル索引・IR.md・ARCHITECTUREを追随した
- 安全機構（命令数上限・メンション無効化・逃げ道なし）は
  維持した。バージョン表記を v0.25.0 へ追随した
- 本番・テスト配置へは未反映

- Windows CIの導入実体検査を直した（#22）。ランナー同梱の
  道具類（pipx等）が「ロックに無いパッケージ」として
  引っかかっていたため、導入と検査を仮想環境で行い、対象を
  プロジェクトが導入した依存だけに絞った。例外の列挙はせず、
  素の環境で検査を実行した場合は理由を添えて止める

- 依存検査のCI失敗を直した（#21）。Python 3.13以降で
  discord.py経由で入る `audioop-lts` をバージョン条件付きで
  ロックへ固定し、Windowsコンソールでも日本語の案内が
  文字コードで落ちないよう出力をUTF-8へそろえた

- 依存関係の変更による不安定化を防ぐ機構を入れた（#19）。
  直接依存を `pyproject.toml` で固定し、推移的依存を
  `requirements.lock.txt` で固定、宣言・ロック・導入実体の
  一致検査と依存監査（pip-audit）をCIへ追加、Dependabotで
  更新をPR提案する形にした。Pillow 13.0.0の修正版のない
  脆弱性CVE-2026-137940は理由付きで監査除外した

- Node.js実行系の入口判定を、パス文字列の単純比較から
  URL変換後の比較へ直した。Windowsのドライブ文字・
  区切り文字や空白を含むパスでは一致せず、何も出力せずに
  終了していた。dry-runの標準出力はUTF-8のJSON1行に固定した

## v0.24.0 - 2026-12-25

Javaのコンパイル方式を参考に、中間表現（IR）と各言語の
実行系を用意した（#15、#16、#17、#18）。

- `saba compile` で .saba を中間表現（JSON、形式
  `sabalang-ir` 版1）へコンパイルできるようにした。
  命令は文単位、式は木構造で、行番号を保持する。
  未対応の構文は行番号付き日本語エラーで知らせる
- Python実行系（参照実装）とNode.js実行系
  （`runtimes/node/saba-vm.mjs`、dry-runとdiscord.js接続）を
  追加し、代表サンプル ping / greeting が同じIRで動くことを
  テストで固定した
- Go実行系は同じIRを読む最小形（標準ライブラリのみ）を
  `runtimes/go/main.go` に用意した。discordgo接続は後から足す
- 設計と方式比較は `IR.md` にまとめた。既存のPython版の
  挙動は変えていない
- テスト7件を追加。バージョン表記を v0.24.0 へ追随した
- 本番・テスト配置へは未反映

## v0.23.0 - 2026-12-25

似たプロジェクト（aoi.js、Bot Designer for Discord、Sapphire）の
探しやすさと案内を参考に、エラー表示とサンプル索引を改善した
（#12、#13）。考え方のみ参考とし、文章・コードは転載していない。

- 知らない名前のエラーへ「もしかして」候補を追加した。
  intent・権限・オプション型・チャンネルの種類・実行文脈・
  インストール種別・メンション種別・監査ログの操作で、
  近い名前が1件ある場合だけ候補を提示し、遠い場合は
  従来どおりの表示にする
- `examples/README.md` へ用途別サンプル索引を追加した
  （全19件、確認コマンド付き）。索引に全サンプルが載る
  ことをテストで固定した
- 回帰テスト8件を追加。バージョン表記を v0.23.0 へ追随した
- 本番・テスト配置へは未反映

あわせて、CI・互換性・抜け穴の監査で見つかった問題を修正した。

- CI: 権限を読み取り専用にし、タイムアウト・同時実行の打ち切り・
  pipキャッシュを追加。Python 3.14とWindows（3.12）をマトリクスへ
  追加し、1つの版の失敗で他の結果が隠れないようにした。
  examplesは一覧の手書きをやめて全件を検査し、テスト件数の減少と
  skipされたテストを失敗として出すようにした
- リリース: examplesのテストも回し、wheel/sdistの中身を公開前に
  検証するようにした。CHANGELOGに該当節が無ければ止まり、
  途中失敗後の再実行でも既存リリースへ上書き添付できる。
  sdistへCHANGELOG・examples・testsを同梱するようにした
- 互換性: BOM付きUTF-8の.saba／期待値JSON／移行元JSONを読める
  ようにした。列の少ない旧版store DBを開いたときに不足列を
  自動で足すようにした。Windows向けにtzdataを依存へ追加し、
  discord.py・PyNaCl・Pillowへ検証済みメジャー版の上限を付けた
- Pillow 14で消える `Image.getdata` の使用をやめ、新API優先・
  旧版フォールバックにした
- `saba test` の期待値キー名のタイプミスや、形の違う期待値
  ファイルが黙って無視されていた問題を、失敗として出すようにした
- `.gitignore` と `saba new` の生成テンプレートへ、store DBの
  WAL/SHM・録音・`.env.*` の除外を追加。生成Dockerfileは
  本体の版へ固定するようにした
- Windowsで実際に回して見つかった問題も直した: 外部コマンド文字列の
  分割でWindowsパスが壊れる問題、初期化失敗時にstore DBの接続が
  残る問題、テストのencoding未指定・パス区切り・`/bin/echo`依存
- 回帰テスト8件を追加（当時全585件）
- ドキュメント: READMEを英日二本立てにした（`README.md` は英語の
  概要、`README.ja.md` は日本語の詳細マニュアルで正本。冒頭に
  言語リンク、機能・開発/テスト・ライセンス節を整理）
- 運用: イシューフォーム3種（bug / enhancement / task）と
  `config.yml`（空イシュー無効）、PRテンプレート、
  `CONTRIBUTING.md` / `CONTRIBUTING.ja.md`（イシューと
  プルリクエストの運用、バージョン管理）を追加した

## v0.22.0 - 2026-12-24

第21段階（実接続の堅牢化）。実Discord接続の残件に対応した。

- 永続部品: プログラム全体を再帰走査して登録漏れ
  （try/catch・for/while・ページ内など）を解消し、容量
  （5行）を超える分は複数のViewへ分割。登録失敗の一部で
  起動は止まらない
- ボタン・選択の連打ロック（同じ部品・メッセージ・人の
  同時実行を1つに絞り、処理中は案内を返す）
- Bot権限ゲートがチャンネル権限上書きを反映するようにした
- チャンネル種別不一致（send先がボイス等）を事前に
  日本語エラーで弾くようにした
- 画像処理（make/process/overlay/frame）を実接続では
  別スレッド化。PNG展開の打ち切りとPillowの展開前寸法
  検査で展開爆弾を防ぐ
- 音声: 参加・退出・再生をサーバー単位で直列化し、退出時に
  待機中の読み上げ一時ファイルも削除。VC未参加での
  キュー投入を拒否
- コマンド同期の失敗で起動を止めないようにした
  （`saba sync` は従来どおり失敗を返す）
- `delete_recording` を追加（keep_recordingで保持した録音の
  明示削除。recordings/配下の音声のみ、
  voice_recording enabled必須）
- examples 全件を最新版で check / test し、media.sabaへ
  delete_recordingを反映。回帰テスト10件を追加
- 実接続確認済みは水無瀬組試作（omikuji/game/profile/
  ranking/quiz/frame等）。nightcalm試作の実接続とVC再生・
  録音の実接続は未確認

## v0.21.0 - 2026-12-24

素材ファイルなしで額縁を生成する `frame_image` を追加した。
スタイルは金・木・黒・白・銀の5種（英語名・日本語名の両対応）、
影（壁付き）は既定で有効、`title` / `author` で下辺のプレートへ
文字を刻める。PNG同士は標準ライブラリだけで動き、プレートの
文字入れとPNG以外は Pillow を使う。実接続では別スレッドで
生成し、イベントループを止めない。テスト8件を追加。

## v0.20.4 - 2026-12-24

実接続経路の監査で見つかった抜け穴を修正した。
intent名の対応表がなく12個のintentが黙って無効になっていた
問題（イベント系が実接続で発火しない）、部品の行数容量と
button/select間のID重複を検査で弾くようになったこと、
mediaチャンネル作成とフォーラムタグ編集・削除が常に
失敗していた問題、自動defer後の明示deferがエラーになる
競合とupdate後の「考え中」孤児化、ファイル読み込み・
録音フォルダ作成・store破損時の例外が捕捉できない形で
伝播していた問題、イベントハンドラ1件の失敗で後続が
止まる問題を修正した。回帰テスト2件を追加。

## v0.20.3 - 2026-12-23

実Discord接続で /frame が汎用エラーになった不具合を修正した。
読み取り専用配置で添付保存先へ書き込めない場合に、
捕捉できない OSError がそのまま伝播していた。Botフォルダへの
書き込み失敗（download_attachment / process_image 等）は
日本語の SabaError にして try/catch で案内を返せるようにした。
回帰テスト1件を追加。

## v0.20.2 - 2026-12-23

実Discord接続で見つかった応答まわりの不具合を修正した。
部品のない送信で `view=None` を渡しており、送信後に例外に
なっていた（/omikuji・/profile 等）。部品が無いときは引数
自体を渡さないようにした。あわせて、処理が長引いたら
2秒で自動deferし、それでも応答期限（3秒）を過ぎて
Unknown interaction になった場合はチャンネル送信（ephemeral
はDM）へ倒して届けるようにした（/ranking の期限切れ対策）。
回帰テスト2件を追加。

## v0.20.1 - 2026-12-23

実Discord接続で全スラッシュコマンドが応答しなかった不具合を修正した。
`_ChannelView` が `overwrites` プロパティへ代入しており、
インタラクション受信時の表示生成で例外になっていた。
初期化側の重複処理を削除し、権限上書きの読み取りを堅牢化した。
実接続経路の回帰テスト2件を追加（テスト554件）。

## v0.20.0 - 2026-12-23

第20段階（状態・招待・連携）。
nightcalm 試作の残件と水無瀬組試作の言語側不足（#9）の
第3段階を実装した。既存の `.saba` はそのまま動き、
危険機能は明示opt-inのときだけ有効。

- store の辞書型 `dict`（上限・型検査・共有store対応）、
  `send` / `reply` / `followup` の戻り値（送信メッセージ）
- セッション状態 `session_set` / `session_get` /
  `session_exists` / `session_delete` / `session_keys`
  （キーで複数保持、期限・破棄つき）
- 招待追跡 `invite_join` / `invite_leave` /
  `invite_snapshot` / `invite_stats` / `invite_stats_for`
  （招待一覧の差分で招待者を特定。特定不能は known: false）
- `tts_speakers()`（`SABA_TTS_URL` 設定時だけ
  VOICEVOX互換APIから実取得）と `replace_dict`
  （最長一致・二重置換防止）
- 読み上げ上限の bot宣言 `speech { max_chars on_exceed }`
  と環境変数 `SABA_TTS_MAX_CHARS`（error / truncate / split）
- コマンド単位のチャンネル制限 `only_in_channels` /
  `only_in_channel_env`（環境変数で上書き）
- 実行ログ `execution_log enabled`（opt-in。本文・値は
  出さない）
- 数値整形 `round_number` / `floor_number` /
  `ceil_number` / `percent` / `clamp_number` /
  `abs_number` / `min_number` / `max_number`
- ブロックスコープ（内側 let のシャドーイング）と
  同一場所での `let` 再宣言。後方互換のため、ブロックで
  初めて let した名前は従来どおり外でも使える
- 外部コマンド連携 `external_commands` 宣言と
  `run_external`（許可リスト・シェル不使用・入出力と
  時間の上限・環境変数は最小限。偽Discordはスタブのみ）
- 移行支援 CLI `saba import-store`（JSON / CSV / SQLite
  から store へ。型検査・dry-run・既存値の見送り・
  shared 振り分け。SQLite は読み取り専用）
- サンプル `examples/phase20.saba`（期待値JSON付き）を
  追加し、CI の check / dry-run 対象へ入れた。
  バージョン表記を v0.20.0 へ追随した。
  実Discord・実エンジンでの確認は未実施
  （偽DiscordとモックHTTPサーバーまでの検証）

## v0.19.0 - 2026-12-23

第19段階（予約語の名前・オプション順序・型・ping）。
nightcalm 試作の残件実装（#9）の第2段階を実装した。
既存の `.saba` はそのまま動き、既定値は変わらない。

- 予約語の名前: コマンド名・グループ名・サブコマンド名・
  プレフィックスコマンド名と別名・オプション名に予約語を
  使えるようにした（`command disable` / `reset` / `stop`、
  `option title: string`）。引用符表記
  （`command "stop"`、`option "title": string`）も可。
  文脈で判定するため、文の先頭の `stop` 文・
  `disable buttons`・`reset store項目` は従来どおり。
  演算子・固定値の語（`and` / `true` / `none` 等）は
  オプション名には使えず、行番号付き日本語エラーになる
- オプション順序: スラッシュコマンドは宣言順を自由に
  書けるようにした。Discord の登録では required を前に
  並べる決まりのため、登録時に required 優先で安定に
  並べ替える（クライアント表示順も登録順。任意→必須の
  表示順は Discord 側の制約で実現できない）。
  プレフィックスコマンドは位置で受け取るため、従来どおり
  required 先行を要求する。偽Discordに
  `registered_option_names` を追加した
- 型: `integer`（整数だけ。`min` / `max` は整数のみ、
  `default` / `choices` / `autocomplete` 対応）と
  `text_channel`（テキストチャンネルだけ、アナウンス
  含む）をオプション型へ追加した。`channel` は
  全ギルドチャンネルへそろえた（従来は実接続で
  テキストだけに絞られていた）
- `bot.ping`（Gateway遅延・ミリ秒、未接続・未計測時は
  -1）と `bot.uptime`（起動からの経過秒数。
  ホットリロードで戻らない）を追加した。偽Discordでは
  ping は決定的な既定値 42（`fake.bot_info.ping` で変更可）、
  uptime は `advance_time` で進む
- サンプル `examples/command-options.saba`
  （期待値JSON付き）を追加し、CI の check / dry-run 対象へ
  入れた。`examples/ping.saba` へ ping / uptime 表示を
  入れた。バージョン表記を v0.19.0 へ追随した。
  実Discordでの登録・表示順確認は未実施

## v0.18.0 - 2026-12-23

第18段階（ギルド退出・共有履歴・環境変数上書き）。
nightcalm 試作の残件実装（#9）の第1段階を実装した。
既存の `.saba` はそのまま動き、既定値は変わらない。

- ギルド退出: bot宣言の `guild_leave enabled` 明示opt-in
  （既定無効）と、対象・理由を書いた
  `leave_guild guild reason "理由"` 明示文がそろった場合だけ、
  Bot自身がいま処理しているサーバーから退出できる。
  理由は必須で記録と実接続ログに残る。関数・reminder・
  `on guild_leave` の中やサーバー未確定の場所には書けず、
  別のサーバーを対象にすると実行時エラーになる。退出したら
  そのハンドラは終わる。dry-run / 偽Discordは実退出せず
  `left` / `leave_reason` と結果の `guild_leaves` へ記録する。
  `guild_leave` の切替はホットリロードできず再起動が必要で、
  `saba doctor` でも警告する。実Discordでの確認は未実施
- 共有履歴: `history shared 名前 { limit 件数 }` と書いた
  履歴だけが共有storeへ入り、複数Botで同じ履歴を指す
  （`history 名前 shared` や中へ `shared` と書く形も可）。
  同じ名前の `limit` がBot同士で違うと起動時にエラーになる。
  追加・間引きは共有側の即時取引（メモリではロック）で
  原子的に行い、共有先未指定の実接続は起動エラーになる
- 環境変数上書き: `env { allow "名前" override "名前" }` と
  明示した非秘密の設定だけ、共有store側の上書きで初期値を
  変えられる。`env_list_add` / `env_list_remove` は追加と
  削除印で、環境変数の初期リストの項目も無効化できる。
  `env_list_reset` で初期リストへ戻る。`env_set` は値の
  差し替え（空文字列で初期値を無効化）、`env_clear` で
  初期値へ戻る。環境変数そのものは書き換えず、`owner_env` は
  上書きできず、Botオーナー判定や認証は影響を受けない。
  上書きは原子的に保存し、記録には名前・操作・件数だけを
  残して値は表示しない。共有先未指定の実接続は起動エラー
- サンプル `examples/guild-access.saba`（期待値JSON付き）を
  追加し、CI の check / dry-run 対象へ入れた。
  バージョン表記を v0.18.0 へ追随した

## v0.17.0 - 2026-12-23

第17段階（localhost HTTP・文字起こし実接続）。nightcalm 試作で
挙がったP0不足機能の第3段階を実装した（#8）。既存の `.saba` は
そのまま動き、既定の拒否・未設定時の案内も変わらない。

- localhost HTTP: bot宣言の `http { allow_local
  "127.0.0.1:11434" }` 明示opt-inで、同一マシンの
  サービス（llama / Ollama等）へ `http_get` / `http_post`
  等からつなげる。書けるのはループバックのホスト:ポート
  完全一致だけ（`localhost:8080`、`[::1]:9000` も可）で
  ワイルドカード不可。その宛先に限って平文HTTPも使え、
  許可外ポート・プライベートLAN・クラウドメタデータ
  宛先は opt-in しても拒否する。リダイレクト先も同じ
  検査を通し、`localhost` がループバック以外へ解決
  された場合は接続しない。タイムアウト・応答サイズ上限は
  従来どおり。dry-run / 偽Discordは実通信しない
- 文字起こし実接続: `SABA_STT_URL` 設定時に
  `transcribe_file` と録音後の文字起こしが Whisper互換
  エンジンへ multipart で実際に送る。OpenAI互換
  （`/v1/audio/transcriptions`、既定）と whisper.cpp
  （`/inference`、`SABA_STT_FORMAT=whisper`）の両形式に
  対応し、URL末尾でも自動判定する。`SABA_STT_API_KEY`
  （Bearer、表示しない）、`SABA_STT_TIMEOUT`（既定120秒、
  1〜600）を追加し、`transcribe_file` へ `prompt`
  オプションを追加した。応答の言語・秒数・segments を
  `transcript` へ反映する。リダイレクトは追わず、
  URL内認証情報とメタデータ・リンクローカル宛先は
  拒否し、音声・応答サイズに上限がある。エラーは
  status だけを日本語で案内し、本文やキーは出さない。
  未設定時は従来どおり日本語エラーで案内する。
  `saba doctor` は形式・タイムアウトの設定も診断する
- サンプル `examples/local-ai.saba`（期待値JSON付き）を
  追加し、CI の check / dry-run 対象へ入れた。
  バージョン表記を v0.17.0 へ追随した。
  実whisper・実Discordでの確認は未実施（モックサーバー
  までの検証）

## v0.16.0 - 2026-12-23

第16段階（Bot間DB共有・共有store）。nightcalm 試作で挙がった
P0不足機能の第2段階を実装した（#8）。既存の `.saba` は
そのまま動き、既定の保存先も変わらない。

- 共有store: 項目に `shared` と書くか、宣言全体を
  `store shared member` と書くと、その項目だけが複数Botで
  共有するSQLiteファイルへ入る（明示opt-in）。共有でない
  項目・履歴・リマインダーは従来どおりBot専用の保存先へ入る。
  保存先は `--shared-store パス` か環境変数
  `SABA_SHARED_STORE_PATH` で、共有するBot全員に同じファイルを
  指定する。`shared` の項目があるのに未指定だと起動エラーに
  なる（黙ってBot専用ファイルへ入れない）。`saba doctor` と
  dry-run 概要でも確認できる
- 名前空間: 同じ名前（範囲と項目名）の共有項目は、どのBotから
  見ても同じデータを指す。片方にしか無い共有項目はそのまま
  使えるが、同じ項目の型と `default` がBot同士で違うと、
  登録済み定義との食い違いとして起動時に行番号付きで弾く
- 競合対策: SQLite は WAL モード＋`busy_timeout`（5秒）で開き、
  書き込みは `BEGIN IMMEDIATE` の即時取引で行う。`+=` / `-=`
  （文字列の追記含む）は現在値の読み取りから保存までを取引内で
  完結させる原子的な操作になり、複数Bot・複数接続が同時に
  ポイントを加減しても値が消えない。競合時は待って再試行し、
  それでも駄目なら日本語エラーにする。履歴の間引きと
  リマインダーの取得も同じ即時取引へ寄せた
- 共有ファイルの権限は可能な範囲で `600`（WAL側も含む）。
  dry-run / `saba test` / 偽Discordは既定でメモリ内共有で、
  偽Discordは同じ `shared_store=` / `shared_store_path=` を
  複数インスタンスへ渡してBot間連携を再現できる
- サンプル `examples/shared-points.saba`（期待値JSON付き）を
  追加し、CI の check / dry-run 対象へ入れた。
  バージョン表記を v0.16.0 へ追随した

## v0.15.0 - 2026-12-23

第15段階（Bot権限だけの宣言・環境変数の読み取り・
Botオーナー確認）。nightcalm 試作で挙がったP0不足機能の
第1段階を実装した（#8）。既存の `.saba` はそのまま動く。

- `bot_permission`: 実行者には要求せずBot側の権限だけを
  必須にする宣言を追加。コマンドは全員に見え
  （default_permissions に入れない）、Botに権限が無ければ
  案内を返して実行しない。コマンド／グループ（配下へ
  継承）／プレフィックス／コンテキスト／イベント／
  ボタン・選択・モーダルのハンドラ／`schedule` /
  `reminder` / 関数に対応。危険な操作は `permission` /
  `bot_permission` のどちらかの宣言で守られ、無宣言は
  従来どおり検査エラー。関数の `bot_permission` は
  呼び出し側のどちらかで満たせ、関数の `permission` は
  呼び出し側の `permission` が必要。`administrator` 付与は
  権限昇格防止のため実行者側の `permission administrator`
  が引き続き必要
- 環境変数: bot 宣言の `env { allow "名前", ... }` に
  明示した名前だけ、`env("名前"[, "既定値"])` /
  `env_list("名前"[, "既定値"])` で読める。名前は固定
  文字列のみ（最大50件）。トークン・鍵・パスワード・
  接続文字列らしい名前（`DISCORD_TOKEN`、`MY_API_KEY`、
  `DATABASE_URL` など）は許可リストへ書いても検査・実行の
  両方で弾く。未設定時は `""` / 既定値 / 空リスト。
  dry-run / `saba test` / 偽Discordは実環境を読まず、
  偽Discordは `environ=` でテスト用値を注入できる。
  `saba doctor` と dry-run 概要は名前と設定有無だけ表示し、
  値は表示しない
- Botオーナー: bot 宣言の `owner_env "SABA_OWNER_ID"`
  （カンマ区切りで複数可）と `owner_id "..."`（複数可）で
  指定し、`bot_owner_only` 宣言、`is_bot_owner(member)`、
  `bot_owner_ids()` で判定できる。未設定・形式不正時は
  誰もオーナーでない（安全側）。実行者のいない
  `schedule` / `reminder` / `on ready` へは書けず、
  オートコンプリートは非オーナーへ候補を返さない。
  既存 `is_owner`（サーバーオーナー）と部品 `owner_only`
  の意味は変えていない
- サンプル `examples/settings.saba`（期待値JSON付き）を
  追加し、CI の check / dry-run 対象へ入れた。
  バージョン表記を v0.15.0 へ追随した

## v0.14.0 - 2026-12-23

最終段階（対応範囲表の棚卸し・残件対応・CI修正）。
対応範囲表140件を現在の実装と突き合わせ、残っていた
細部を実装した（#7）。意図的に対応しない7件は対象外のまま。
これで対応済み133件・一部対応0件・未対応0件・対象外7件（合計140件。従来の集計144件は各区分+1の数え違い）。

- スケジュールイベントのカバー画像: 作成時の
  `image: "assets/cover.png"` と
  `edit_scheduled_event event image "..." / clear_image`。
  Botフォルダ内相対パスだけ（png/jpg/jpeg/gif/webp）、
  URL・絶対パス・`..` は検査で弾く。`event.cover_url` で
  読める
- サーバー設定の残り: `edit_guild` の `splash` /
  `discovery_splash` / `clear_splash` /
  `clear_discovery_splash` / `system_channel_flags`
  （抑制するシステム通知名のリスト、未知の名前は検査で
  弾く）と `guild.splash_url` /
  `guild.discovery_splash_url` /
  `guild.system_channel_flags`。owner譲渡・vanity・
  コミュニティ化・発見可能化は引き続き露出しない
- フォーラム細部: `edit_forum_tag` / `delete_forum_tag`
  （`permission manage_channels`）、フォーラム／メディア
  チャンネルの作成・編集での `default_sort_order` /
  `default_layout` / `require_tag` /
  `default_thread_slowmode` / `default_reaction_emoji`、
  チャンネル種類 `media`（実接続は discord.py 2.7 以上）。
  チャンネルの同名プロパティで現在値も読める。
  フォーラム設定を forum / media 以外へ書くと弾く
- 音声受信の実接続: 任意依存 `sabalang[voice-recv]`
  （discord-ext-voice-recv）を追加。入っている場合は
  `join_voice ... listen` で受信対応クライアントへ接続し、
  WaveSink で録音、`stop_recording` で停止する。
  入っていない場合は従来どおり録音開始時に日本語エラーで
  案内する。実接続での受信は未検証
- CI修正: v0.12.0 / v0.13.0 の CI がサンプル
  `media_permissions` の必須 `role` オプション未指定で
  失敗していたため、CI の dry-run 実行へ
  `--option role=運営` を追加した。再発防止テストも追加
- サンプル `examples/threads.saba` を新機能で更新し、
  バージョン表記を v0.14.0 へ追随した

## v0.13.0 - 2026-12-23

第13段階（保存・定時実行、運用・エラー処理、言語機能）。
対応範囲表「16. 保存・定時実行」「17. 運用・エラー処理」
「18. 言語機能」の未対応・一部対応をまとめて実装した（#7）。
任意ファイル読み書き、非同期の直接記述、クラスは対象外。

- リマインダー: `reminder` 宣言、`remind ... in/after/at`、
  SQLite永続化と再起動時の `reminder_restart fire|skip`、
  実行済みを先に確定させる二重実行防止、
  `schedule_reminder` / `cancel_reminder` /
  `list_reminders` / `reminder_count`、件数・遅延・引数上限。
  `saba test` は reminder のケースも実行する
- シャーディング: `sharding auto` /
  `sharding manual count N ids ...`、`SABA_SHARD_COUNT` /
  `SABA_SHARD_IDS` 上書き、`bot.shard_count` / `bot.shard_ids`
- ロギング: `log debug|info|warn|error`、bot宣言の
  `logging` ブロック、`saba run --log-level/--log-format`、
  `SABA_LOG_LEVEL` / `SABA_LOG_FORMAT` / `SABA_LOG_FILE`
  （5MB・3世代ローテーション）、秘密情報の伏せ字
- ファイル分割・運用: 入口配下限定の `import`、`extension`、
  `saba run --watch` ホットリロード（検査通過版だけ採用し、
  壊れた版では前の版で継続。intents・シャーディング・
  録音設定の変更は再起動必須）。`saba check` / dry-run /
  `saba doctor` の表示も追随
- 言語機能: 文字列操作拡充（組み込みとメソッド）、辞書
  （要素代入、`for key, value`、合流、組み込みとメソッド、
  型名 `dict`）、リスト補助（`range` / `enumerate` /
  `sort_list` / `reverse_list` / `unique_list`）、
  日付・時刻（bot宣言の `timezone`、既定 `Asia/Tokyo`）、
  `try` / `catch` / `finally` / `throw`、`while`
  （最大10,000回、`break` / `continue`）
- 外部HTTP: `http_get` ほか6メソッドと `http_request`。
  bot宣言の `http { allow ... }` 必須、HTTPS既定
  （平文は `allow_http` 明示時だけ）、SSRF検査
  （IP直書き・localhost・内部解決先・非標準ポート拒否）、
  タイムアウトと応答サイズ上限、リダイレクトは明示時のみ
  最大3回で各転送先を再検査、認証情報は
  `bearer_env` / `header_env` の環境変数経由だけ。
  偽Discordは `add_http_response` スタブで実通信なしに検証
- サンプル `examples/operations.saba`（import 先
  `examples/parts/operations_extra.saba`）を追加し、
  バージョン表記を v0.13.0 へ追随した

## v0.12.0 - 2026-12-23

第12段階（添付・メディア、リアクション、VC・録音・
文字起こし、権限上書き・権限チェック）。
対応範囲表「12. ファイル・メディア」「13. リアクション・
絵文字」「14. ボイス・音声」「15. 権限・intent」の
未対応・一部対応をまとめて実装した（#7）。
URL再生と Go Live（画面共有）は対象外のまま。

- 添付送信: `reply` / `send` / `followup` / `send_dm` /
  `send_webhook` の単文修飾とペイロードブロックで
  `attach`（最大10件、`permission attach_files` 必須）。
  対象は Botフォルダ内相対パス、`local_file` /
  `spoiler_file`（新しい `file` 型）、受け取った
  `attachment`、それらのリスト。URL・絶対パス・`..`・
  実行形式拡張子を弾き、送信可能拡張子を画像・動画・
  音声・PDF・テキスト系・zip・log に限定、1件
  25,000,000バイトまで。`edit_message` / `update` の
  差し替えと `clear_attachments` に対応
- ステッカー・動画/GIF: `sticker`（最大3件、
  `permission use_external_stickers`）と単独送信
  `send_sticker`。Webhook・編集では不可。`video` / `gif`
  は合わせて最大5件、`permission embed_links` 必須、
  `https://` と拡張子（Tenor / GIPHY 含む）で制限し
  本文へ足して埋め込ませる。`pages` / `poll` と
  メディア、`layout` と `sticker` / `video` / `gif` の
  併用は検査で弾く
- 添付受け取り・ダウンロード: `message.attachments` /
  `attachment_count` / `first_attachment`、添付
  プロパティ拡充（`proxy_url` / `extension` / `spoiler` /
  `is_image` など）。`download_attachment` は
  Botフォルダ内へ保存し、既定上限10,000,000バイト、
  既定で上書きしない
- 画像生成・加工連携: `make_image`（カード風PNG生成）/
  `process_image`（拡大縮小・切り抜き・白黒・反転・
  回転）/ `overlay_image`（額縁合成）/ `image_info`。
  PNGは標準ライブラリだけで処理し、PNG以外は Pillow
  （任意依存 `sabalang[image]`）がある場合だけ対応する。
  保存先は Botフォルダ内相対パスだけ、既定で上書きせず、
  ピクセル上限16,000,000
- リアクション・カスタム絵文字: `reaction_users`
  （別名 `list_reaction_users`、最大100件、
  `permission read_message_history` 必須、reaction
  オブジェクト指定も可）、`clear_reaction` /
  `remove_user_reaction`（`permission manage_messages`）、
  `guild_emoji` / `emoji_mention`、リアクション操作での
  絵文字オブジェクト・`:名前:` 指定、`reaction` の
  `emoji_id` / `emoji_name` / `animated` / `custom` /
  `me` と `message.stickers` / `sticker_count`
- VCメンバー管理: `mute_member` / `unmute_member`
  （`mute_members`）、`deafen_member` / `undeafen_member`
  （`deafen_members`）、`move_member` /
  `disconnect_member`（`move_members`）。`reason` 対応、
  `guild_voice_states` intent とサーバー内文脈が必須。
  `member.voice_mute` / `voice_deaf` を追加
- 音声受信・録音・文字起こし: bot宣言の
  `voice_recording enabled` 明示opt-in（既定無効、
  `guild_voice_states` 必須）、`join_voice ... listen`
  （通常参加は従来どおり `self_deaf`）、
  `start_recording` の `consent_notice` 告知必須
  （告知してから開始、`notice_channel` 指定可）、
  `max_seconds` 1〜600（既定60、到達で自動停止）、
  `language` / `transcribe` / `keep_recording`、
  `stop_recording`、`on recording_end` /
  `on transcription`、`voice.recording` /
  `transcribing` / `listening`、新しい `recording` /
  `transcript` 型。録音ファイルは `recordings/` へ置き
  既定で削除する。文字起こしは `SABA_STT_URL`
  （Whisper互換HTTP）/ `SABA_STT_MODEL` /
  `SABA_STT_COMMAND`（シェル不使用）で差し替え、
  `transcribe_file` でも使える。設定値は表示しない。
  実接続の受信は対応クライアントがある場合だけ開始でき、
  discord.py 本体だけでは録音開始時に日本語エラーで
  案内する（偽Discordでは流れを検証できる）
- 権限上書き・権限チェック: `edit_channel_overwrite`
  （allow / deny / neutral の部分編集、重複指定は検査で
  弾く）、`sync_channel_permissions`、`lock_channel` /
  `unlock_channel`（解除は中立へ戻す）、
  `list_channel_overwrites` / `channel_overwrite` /
  `channel.overwrites`。組み込み `has_permission` /
  `has_any_permission` / `has_all_permissions` /
  `member_permissions` / `bot_permissions` / `has_role` /
  `has_any_role` / `has_all_roles` / `is_owner` /
  `is_administrator` とメソッド形式
  （`member.has_permission`、`channel.permissions_for`
  など）。`administrator` は全権限として扱い、
  チャンネル指定で上書きを反映する
- 偽Discord・CLI・運用: 仮想ファイルシステム
  （`fake.add_file` / `fake.file_bytes`）、送信添付・
  ステッカーの記録（`result.attachments` /
  `result.stickers`）、リアクションしたユーザーの保持、
  VC管理・権限上書き・ロックの状態反映、録音・
  文字起こしの仮想再現と `fake.finish_recording`。
  `saba test` / dry-run の仮権限と表示、`saba doctor` の
  録音opt-in・文字起こしエンジン・Pillow診断を追加
- サンプル `examples/media.saba`（+ `media.test.json`）と
  テスト `tests/test_phase12.py` を追加。バージョンを
  v0.12.0 へ追随し、任意依存 `image` を追加した

## v0.11.0 - 2026-12-23

第11段階（スレッド・フォーラム・ステージ、
スケジュールイベント・監査ログ・AutoMod）。
対応範囲表「10. スレッド・フォーラム・ステージ」
「11. スケジュールイベント・監査ログ・AutoMod」の
未対応・一部対応をまとめて実装した（#7）。

- スレッド: `create_thread`（公開／非公開、メッセージ起点、
  自動アーカイブ 60/1440/4320/10080 分、スローモード、
  invitable）、`list_threads` / `find_thread`、操作文
  `join_thread` / `leave_thread` / `add_thread_member` /
  `remove_thread_member` / `archive_thread` /
  `unarchive_thread` / `lock_thread` / `unlock_thread` /
  `edit_thread` / `delete_thread`。非公開は
  `permission create_private_threads` が必須で、`private` が
  式の場合は公開・非公開の両宣言を要する
- フォーラム: `create_forum_post`（本文必須・2000文字以内、
  タグ最大5件）、`create_forum_tag` / `list_forum_tags`、
  `add_thread_tags` / `remove_thread_tags` /
  `set_thread_tags`。存在しないタグは日本語エラー
- ステージ: `start_stage` / `stage_instance` / `edit_stage` /
  `end_stage`、`invite_speaker` / `move_to_audience`。
  既に始まっているステージの再開始は日本語エラー
- アナウンス公開: `crosspost`（別名 `publish_message`）。
  アナウンスチャンネル以外では日本語エラー
- スケジュールイベント: `create_scheduled_event` /
  `list_scheduled_events` / `find_scheduled_event` と操作文
  `edit_scheduled_event` / `delete_scheduled_event` /
  `start_scheduled_event` / `end_scheduled_event` /
  `cancel_scheduled_event`。日時はタイムゾーン付き
  ISO 8601 必須、`entity_type` はチャンネルから推定可能、
  `external` は `location` と `end_at` が必須
- 監査ログ: `fetch_audit_logs`（`permission view_audit_log`、
  件数必須・1〜100、`action` は `AuditLogAction` 名で検証、
  user・before・after・oldest_first 対応）
- AutoMod: `create_automod_rule` / `list_automod_rules` /
  `edit_automod_rule` / `delete_automod_rule`
  （`permission manage_guild`）。安全側既定値として既定では
  無効で作成する。トリガー種別ごとの必須項目
  （keywords / presets / mention_limit 等）と、アクション
  ごとの必須項目（alert_channel / timeout_minutes）を検査する
- サーバー設定: `edit_guild`（名前・説明・アイコン・
  バナーとその消去、AFK、システム／ルール／
  公開更新チャンネル、ロケール、認証レベル、通知設定、
  コンテンツフィルター、ブースト進捗バー）。
  owner譲渡・vanity・コミュニティ化・発見可能化は
  意図的に露出しない
- 絵文字・ステッカー・サウンドボード: `create_emoji` /
  `list_emojis` / `find_emoji` / `edit_emoji` /
  `delete_emoji`、`create_sticker` / `list_stickers` /
  `find_sticker` / `edit_sticker` / `delete_sticker`、
  `create_soundboard_sound` / `list_soundboard_sounds` /
  `find_soundboard_sound` / `edit_soundboard_sound` /
  `delete_soundboard_sound` / `play_soundboard_sound`
  （別名 `send_soundboard_sound`、`permission use_soundboard`
  と `speak` の両宣言必須）。素材は Botフォルダ内の
  相対パスだけで、URL・絶対パス・`..` と拡張子を検査し、
  実接続ではサイズ上限も確認する。サウンドボードは
  discord.py 2.7 で可能な範囲を実装した
- 型・プロパティ: `forum_tag` / `stage_instance` /
  `soundboard_sound` を追加し、channel / thread / guild /
  emoji / scheduled_event / automod_rule のプロパティを
  拡充した。権限名に `create_expressions`、
  `manage_expressions`、`use_external_sounds`、
  `pin_messages`、`bypass_slowmode`、`manage_permissions`、
  `set_voice_channel_status`、`create_polls` を追加した
  （既存の `send_polls` / `manage_emojis_and_stickers` は
  後方互換のため残す）
- 偽Discord・dry-run・`saba test` の仮メンバー権限へ
  新しい権限を追加し、サンプル `examples/threads.saba` と
  テスト `tests/test_phase11.py` を追加した

## v0.10.0 - 2026-12-23

第10段階（イベント・メンバー・ロール・チャンネル）。
対応範囲表「6. イベント」「7. メンバー・ユーザー」
「8. ロール」「9. チャンネル」の未対応・一部対応を
まとめて実装した（#7）。
生Gatewayイベントは意図的に対応しない。

- イベント: `message_bulk_delete`、スレッド
  （`thread_create` / `delete` / `update` /
  `thread_member_join` / `leave`）、招待
  （`invite_create` / `delete`）、`emoji_update` /
  `sticker_update`、`presence_update`、`typing_start`、
  `webhook_update`、スケジュールイベント
  （`scheduled_event_create` / `update` / `delete` /
  `start` / `end`）、AutoMod（`automod_rule_create` /
  `update` / `delete`、`automod_execution`）、
  `audit_log_create`、`disconnect` / `reconnect`。
  イベントごとに必須intentを検査し、`on disconnect` では
  送信を禁止する
- メンバー: プロパティ拡充（`avatar_url`、`joined_at`、
  `roles` / `role_names`、`nickname`、`color`、`guild` など）、
  `set_nickname` / `clear_nickname`
  （`permission manage_nicknames` 必須）、
  `find_member` / `fetch_member` / `search_members` /
  `list_members`（件数上限、fetch・search・list は
  特権intent `guild_members` 必須）、`create_dm`、
  プレゼンス参照（`status` / `activity` / `presence`、
  特権intent `guild_presences` 必須）
- Bot自身のプレゼンス: bot宣言の `presence online playing "..."`
  と `set_presence` 文。状態・アクティビティ・文章長・
  streaming の https URL を検査し、`bot.status` /
  `bot.activity` で読める
- ロール: `edit_role`（名前・色・位置・hoist・mentionable・
  権限）と別名 `rename_role` / `set_role_color` /
  `set_role_position`、プロパティ拡充（`members` /
  `member_count` / `permissions` など）、`role_members`、
  `search_roles` / `list_roles`、`create_role` の
  オプション（権限・hoist・mentionable・位置）
- チャンネル: `create_channel` のカテゴリ指定と
  オプション（トピック・位置・スローモード・NSFW）、
  種類に news / stage_voice / forum を追加。`edit_channel`
  と別名 `set_slowmode` / `set_nsfw` /
  `set_channel_category` / `set_channel_position`、
  `set_channel_overwrite` / `clear_channel_overwrite`、
  プロパティ拡充（`category`、`slowmode_delay`、`nsfw`、
  `overwrites` など）、`search_channels` / `list_channels` /
  `list_categories`、`guild.category`
- 招待: `create_invite`（既定の有効期限1日、上限検査つき）、
  `list_invites`、`delete_invite`
- Webhook: `create_webhook` / `list_webhooks` /
  `edit_webhook` / `delete_webhook` / `send_webhook`
  （username・avatar_url 上書き、メンション既定無効）。
  URLとトークンは秘密情報のため保持・表示しない
- 権限名を Discord の権限一式へ拡充し、ロール・上書きで
  `administrator` を与える場合は
  `permission administrator` の宣言も必須にした
- 偽Discord: 新イベントの `dispatch_*`、偽オブジェクト
  （FakeThread / FakeInvite / FakeEmoji / FakeSticker /
  FakePresence / FakeScheduledEvent / FakeAutoModRule /
  FakeAutoModExecution / FakeAuditLogEntry / FakeWebhook）
  の公開、状態反映。CLI dry-run の `--event` にも追加し、
  `saba test` の仮メンバー権限へ新権限を追加
- サンプル `examples/community.saba`

## v0.9.0 - 2026-12-23

第9段階（メッセージ・Embed・部品・モーダル）。対応範囲表
「2. メッセージ」「3. Embed」「4. 部品」「5. モーダル」の
未対応・一部対応をまとめて実装した（#7）。

- defer / followup: `defer ephemeral thinking`、
  `followup "本文"` / ブロック形式。defer は最初の応答として
  1回だけ、followup は defer か reply の後だけ
- typing: `typing` / `typing channel`
- メッセージ編集・削除の一般化: `edit_message`（単文・
  ブロック）、`delete_message delay 秒数`（0〜3600）
- 履歴取得: `fetch_message` / `fetch_messages` /
  `search_messages`（`permission read_message_history` 必須、
  件数1〜100、絞り込み時は新しい順に最大200件を走査）
- 一括削除: `purge_messages channel limit 上限 ...` と
  組み込み形式。上限必須（1〜100、走査件数の上限でもある）、
  `from` / `contains` / `reason` / `before` / `after` 修飾、
  ピン留めは残す。`permission manage_messages` 必須
- メンション個別許可: `allow_mention 対象` /
  `allow_mentions users, roles, everyone, replied_user`。
  既定は従来どおりメンション無効
- 返信参照: `reply_to メッセージ`（send とメッセージ文脈の
  reply / send_dm のみ）
- メッセージのプロパティ拡充: `clean_content`、`edited`、
  `reference`、`attachment_count`、`embed_count`、
  `reaction_count`、`mention_count`、`poll` など
- 投票: `poll` ブロック（質問・回答・期間・複数選択、
  `permission send_polls` 必須）と管理操作 `end_poll`。
  `message.poll` から結果を読める
- Embed 拡張: `url`、`author`（url / icon）、`thumbnail`、
  `image`、`footer` の icon、`timestamp`（now / ISO 8601）、
  複数Embed（合計6000文字まで）
- 対象選択メニュー: `select user|role|channel|mentionable`
  （`channel_types`、初期選択 `default`）。文字列選択の
  初期値も追加。ハンドラで `selected_items` /
  `selected_ids` / `selected_count` が使える
- Components V2: `layout`（container / text / separator /
  section / gallery / action_row）。本文・Embed・投票とは
  併用不可。永続部品を含む layout は固定文字列のみ
- モーダル拡張: 動的初期値（宣言側 `default` の式と
  `show_modal ... with {...}` の上書き）、`description`、
  `type select|user_select|role_select|channel_select|
  mentionable_select|file_upload`。ファイルは件数・
  `max_size`・`extensions` で制限し、受け取りだけを行う
- 偽Discord: `add_message` / `messages` / `vote_poll`、
  履歴・一括削除・投票・レイアウト・対象選択・モーダル
  選択／ファイルの再現、結果の `followups` / `polls` /
  `layouts`
- `saba test` の仮メンバー権限へ `read_message_history` /
  `send_polls` を追加し、投票・レイアウト・followup も
  期待文字列の対象にした。CLI dry-run は対象選択を
  ID文字列、モーダルのファイル欄をファイル名で受け取る
- discord.py の任意依存を `>=2.7` へ引き上げ
  （Components V2 は 2.6、モーダル内ファイルアップロードは
  2.7 で追加されたため）
- サンプル `examples/messages.saba`

## v0.8.0 - 2026-12-23

第8段階（コマンド拡張）。対応範囲表「1. コマンド」の
未対応・一部対応をまとめて実装した（#7）。
ハイブリッドコマンドは意図的に対応しない。

- サブコマンド／グループ: `command_group`（2階層まで、
  中身25件まで）。グループの `permission` / `guild_only` /
  `contexts` / `installs` / `guilds` / `cooldown` は配下へ伝播
- コンテキストメニュー: `context_menu user "名前"` /
  `context_menu message "名前"`。対象は `target` で取れる。
  種類ごとに15件まで
- 固定選択肢 `choices`（string / number、25件まで）、
  文字列長制限 `min_length` / `max_length`（0〜6000）、
  オートコンプリート `autocomplete 関数名`
  （入力中の文字列を受け取り候補リストを返す、25件で打ち切り）
- オプション型 `mentionable`（`kind` / `name` / `mention`）と
  `attachment`（`filename` / `size` / `content_type` / `url` など。
  受け取りの土台までで、`max_size` / `extensions` で絞れる。
  ダウンロード・画像処理・送信は後段階）
- 実行文脈 `contexts guild, bot_dm, private_channel` と
  ユーザーインストール `installs guild, user`。
  `guild_only` は従来表記として残る。permission 宣言のある
  コマンドはサーバー外では実行できない
- 多言語化: `name_localization` / `description_localization`
  （コマンド・グループ・オプション・選択肢・コンテキストメニュー）。
  ロケールは Discord の対応一覧だけ受け付ける
- クールダウン: `cooldown 数値 単位 per user|guild|channel|global
  rate 回数`。残り時間の案内を返し、弾かれた実行は数えない
- プレフィックスコマンド: bot宣言の `prefix "!"` と
  `prefix_command`（別名 `aliases`、型付きオプション、
  メンション・名前・添付での受け取り、使い方の返信）。
  一致したメッセージでは `on message` を実行しない
- コマンド同期: `guilds "サーバーID"` でサーバー専用登録、
  bot宣言の `command_sync global / guilds / manual`、
  `saba sync`（`--dry-run` で計画表示）で登録だけを同期
- 偽Discord: サブコマンド実行、`run_context_menu`、
  `autocomplete`、`command_sync_plan` / `registered_commands`、
  文脈・インストール種別の指定、プレフィックス実行、
  クールダウン（`advance_time` で進む）
- `saba test` はサブコマンド・コンテキストメニュー・
  プレフィックス・オートコンプリートも流す。
  CLI dry-run に `--context-user` / `--context-message` /
  `--autocomplete` / `--dm` / `--install` を追加
- discord.py の任意依存を `>=2.4` へ引き上げ
  （実行文脈・ユーザーインストール対応のため）
- サンプル `examples/commands.saba`

## v0.7.0 - 2026-12-23

第7段階（乱数・リスト・関数・集計・履歴）。
水無瀬組の試作で見つかった不足機能への対応。

- 乱数: `random_int` / `random_number` / `chance` / `choice`
  （別名 `random_choice`）/ `shuffle`。偽Discordでは
  `seed` 指定で結果を再現できる
- リスト・レコードリテラル、添字アクセス、`count` / `append` /
  `push` / `join` / `first` / `last` / `sum` / `keys`、
  `for` / `break` / `continue`（上限10000件）
- 関数: `fn` / `return`、型付き引数、再帰上限。関数は文脈変数と
  store だけを見て、危険な操作には関数と呼び出し側の両方に
  `permission` 宣言が必要
- store列挙・集計: `store_entries` / `store_count` /
  `store_sum` / `top_members`（ランキング、同点はID順）
- 履歴: `history` 宣言と `append_record` / `recent_records` /
  `count_records`。保持上限つきで、store と同じ保存先へ永続化
- ハイフン付きコマンド名（`game-logs` 等）を受け付けるよう修正
  （ドキュメントと実装の不一致を解消）
- 文字列補間の中でレコードリテラルを使えるよう修正
- サンプル `examples/games.saba`

## v0.6.0 - 2026-12-23

第6段階（音声）。

- `join_voice` / `leave_voice` でVCへ参加・退出・移動。
  参加時は音声を受け取らない `self_deaf`。参加先は
  `member.voice_channel` か `voice_channel` 型オプションで指定
- `play` で音声ファイルを再生。Botフォルダ内の相対パスだけを
  許可し、URL・絶対パス・`..` はエラー。`volume`（0〜2）と
  `loop` に対応。置き場所は `SABA_AUDIO_DIR` で変更可能
- `speak` で読み上げ。VOICEVOX互換HTTP（`SABA_TTS_URL`、
  話者は `SABA_TTS_SPEAKER`）と外部コマンド
  （`SABA_TTS_COMMAND`、シェル不使用）の受け口を用意。
  `speaker` / `rate` / `volume` に対応し、文章は200文字まで、
  メンションやURLは読み替える
- サーバーごとの再生キュー（20件まで）、`pause_playback` /
  `resume_playback` / `stop_playback`、`voice` 状態
  （connected / playing / paused / channel / queue_count / current）、
  `on playback_end`（track.title / track.kind）
- 権限宣言 `connect` / `speak` と `guild_voice_states` intent を
  実行前に検査。未参加での再生やキュー満杯は日本語エラー
- 偽Discordの音声状態（`voice_status` / `finish_playback`）、
  CLI dry-run の `--finish-playback`、`saba doctor` の
  ffmpeg / PyNaCl / 読み上げエンジン診断
- discord 任意依存へ PyNaCl を追加。実接続には ffmpeg も必要
- サンプル `examples/voice.saba`

## v0.5.0 - 2026-12-23

第5段階（運用まわり）。

- `saba new` でプロジェクト作成（minimal / greeting / points
  テンプレート）。`bot.saba`、`bot.test.json`、README、
  `.env.example`、`.gitignore`、`Dockerfile`、
  `docker-compose.yml`、`deploy/sabalang.service` を生成。
  空でないフォルダへは既定で書かず、トークンは生成しない
- `saba test` で偽Discordによる動作確認。検査、ready、message、
  全コマンド、全scheduleを流し、隣の `<名前>.test.json` の
  期待文字列（部分一致）も確認する
- `saba doctor` で接続なしの環境診断。Python、discord.py、
  Botファイル、`DISCORD_TOKEN` の有無（値は表示しない）、
  特権intent、store保存先、`.env` を確認する
- エラー通知。実行時エラーは標準エラーへ出し、利用者には詳細を
  出さない。`SABA_ERROR_CHANNEL_ID` 設定時はそのチャンネルへも
  通知し、同じ通知は60秒に1回まで、メンション無効
- 再接続の案内。切断・再開・再接続回数を知らせ、ログイン失敗と
  特権intent未有効化は日本語の対処案内で終了する
- サンプル `examples/ping.test.json`

## v0.4.0 - 2026-12-23

第4段階（保存と定時実行）。

- store 宣言（guild / member / global の3範囲、型付き項目、
  default 必須）と `guild_store` / `member_store` / `global_store`
- store 項目への代入（`=` / `+=` / `-=`）、`reset`、
  `member_store_for(member)` / `guild_store_for(guild)`
- SQLite への永続化。実接続の既定は `.saba` ファイルの隣
  （例: `bot.store.db`）、`--store` と環境変数 `SABA_STORE_PATH`
  で変更可能。dry-run は既定でメモリ内のみ
- schedule 宣言（`daily at "HH:MM"` + `timezone`、
  `every 数値 単位`）。既定はサーバーごとに実行、`global` で
  全体1回。間隔は1分〜7日、取りこぼしは再実行しない
- 偽Discordの定時実行API（`dispatch_schedule`、`set_clock`、
  `advance_time` の定時発火、`next_schedule_time`）と
  store の永続化再現（`store_path`）
- CLI dry-run の `--schedule` / `--store`
- サンプル `examples/points.saba`

## v0.3.0 - 2026-12-23

第3段階（サーバー管理）。

- 追加イベント: member_join / member_leave / member_update、
  message_edit / message_delete、reaction_add / reaction_remove、
  voice_state、channel_create / channel_delete / channel_update、
  role_create / role_delete / role_update、guild_join / guild_leave
  （必須intentを実行前に検査）
- 権限宣言 `permission` と `guild_only`。危険な操作は対応する
  権限宣言が無いと検査エラー。コマンドは実行者とBot双方の
  権限を確認し、実接続では default_permissions にも反映
- 管理操作: kick / ban / unban / timeout / remove_timeout、
  add_role / remove_role / delete_role、delete_channel /
  rename_channel / set_topic、pin / unpin / delete_message /
  add_reaction / remove_reaction / clear_reactions、send_dm
- 組み込み呼び出し: guild.channel / guild.role / guild.member、
  find_channel / find_role、create_role / create_channel、
  member.has_role。`none` と `exists` で「無い」場合を扱える
- オプション型に role / user を追加。member / channel オプションは
  文脈変数を対象として上書きできる
- 偽Discordの追加イベント投入APIと管理操作の状態反映、
  CLI dry-run の `--event` / `--emoji`
- サンプル `examples/moderation.saba`

## v0.2.0 - 2026-12-23

第2段階（画面部品）。

- Embed、ボタン、選択メニュー、モーダル、ページ送り、永続部品
- `on button ID` / `on select ID` / `on modal ID` ハンドラ
- `update`、`disable buttons`、`show_modal`
- `owner_only` と `timeout`、期限切れ・他人操作の案内表示
- 偽Discordの部品操作API（dispatch_button / dispatch_select /
  submit_modal / advance_time）
- CLI dry-run の `--button` / `--select` / `--modal` / `--field`
- サンプル `examples/panel.saba`

## v0.1.0 - 2026-12-23

第1段階（最小Bot）の初版。

- 字句解析・構文解析・検査（行番号付き日本語エラー）
- `bot` 宣言、`on ready`、`on message`、スラッシュコマンド
- オプション型 string / number / boolean / member / channel、
  required / default / min / max
- `let`、代入、`if` / `else`、`reply`、`send`、`log`、`stop`
- 文字列補間、プロパティ参照、比較、論理、contains、算術
- `reply ephemeral`
- CLI: `saba check`、`saba run --dry-run`、`saba run`、
  `saba --version`、`saba --help`
- 偽Discord環境のテスト用API（`FakeDiscord`）
- 安全側既定値: Bot自身のメッセージ除外、メンション無効化、
  トークンらしき文字列の警告、message_content intent 必須
- サンプル `examples/ping.saba`、`examples/greeting.saba`
- discord.py は任意依存として分離
