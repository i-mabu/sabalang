# 📌 音声操作と音声サイドカー仕様

SabaLangの音声操作（VC参加・再生・読み上げ・録音・文字起こし・映像配信）を、
全言語の実行系で同じ意味論・同じ安全機構で動かすための仕様です。
正規形の正本はこの文書と Python参照実装
`src/sabalang/voice_spec.py` です。他言語の実行系は、
この文書のフィールド名・順序・既定値・エラー文にそろえてください。

## 方式の決定と比較

採用方式は、**共通仕様の音声サイドカーへの委譲**です。各実行系は
音声操作を正規形へそろえ、localhost限定・bearerトークン必須の
HTTP JSONでサイドカーへ送ります。サイドカー実装は3つあります。
Python版（`saba voice-sidecar`）は既存の `discord_adapter` の
音声部品（`voice_manager.VoiceManager`）、VOICEVOX互換の読み上げ
（`tts.py`）、whisper互換の文字起こし（`stt.py`）を再利用し、
DAVE（Discordの音声暗号化）は discord.py と davey が処理します。
Go単体版サイドカーは音声トランスポート（音声Gateway v8・
UDP/RTP・転送暗号化・resume）を自前実装しますが、DAVEと映像は
未実装で明示エラー（503、Rust単体版かPython版への案内付き）です。
Rust単体版サイドカー（`saba-rust voice-sidecar`）はDAVEコア
（MLS・フレーム暗号化・セッション状態機械）と音声トランスポートを
配線済みでDAVE必須の通話へも参加でき、通常VC映像
（`start_video` / `stop_video`）も送れます。検証はRFCテスト
ベクタとモックGateway/UDPまでで、実Discordとの相互運用・表示は
未確認です。Go／Rust単体バイナリとそのサイドカーはUnreleasedで、
v0.37.1には含まれません（次回リリースで配布予定）。

| 観点 | 各言語のネイティブ音声ライブラリ | 共通サイドカー（採用） |
|---|---|---|
| 実装量 | 7言語それぞれに送受信・Opus・暗号化・録音の実装が要る | 音声はサイドカー実装（Python／Go／Rust）へ集約。実行系はHTTP委譲だけ |
| DAVE対応 | 言語ごとに成熟度がばらつき、未対応・実験的のものがある | Python版はdiscord.py + davey、Rust単体版は自前コア（実Discord未確認）、Go版は未実装で明示エラー |
| 安全機構 | speech上限・録音opt-in・告知・パス制限を7回再実装し、ずれやすい | 正規化は実行系、最終検証はサイドカーの二重検査 |
| VOICEVOX / whisper | 接続コードが言語ごとに重複する | `tts.py` / `stt.py` をそのまま再利用 |
| 依存と監査 | 音声依存が7言語分増え、固定と脆弱性監査も7倍 | 追加依存はサイドカー側だけ。実行系は標準HTTPで足りる |
| 性能・低負担 | 言語によっては重い音声依存を引き込む | localhost HTTPの往復は音声処理に対して無視できる。実行系本体は軽いまま |
| 欠点 | 言語単体で完結する | サイドカープロセスが1つ増える。同一BotのGateway接続が実行系とサイドカーで2本になる。音声ファイル置き場の共有が要る |

欠点への対処は次のとおりです。音声参加はサイドカーだけが行い、
実行系本体はVCへ参加しません（参加状態はサイドカーへ問い合わせます）。
サイドカーはBot1体につき1プロセスとし、トークンは環境変数だけから
読みます。再生・録音ファイルは `SABA_AUDIO_DIR` の共有フォルダを
基準に相対パスで扱います。

## IRでの保持

音声操作は通常のDiscord操作文と同じく
`{"op": "action", "name": <操作名>, "args": [...],
"options": {...}, "payload": null, "line": <行>}` としてIRへ保持します。
`join_voice` / `leave_voice` / `play` / `speak` /
`pause_playback` / `resume_playback` / `stop_playback` /
`start_recording` / `stop_recording` / `start_video` /
`stop_video` の11操作が対象です。

安全機構の宣言は黙って落としません。`bot.voice_recording`、
`bot.speech_max_chars`、`bot.speech_on_exceed`、`bot.intents` は
IRの `bot` へ保持済みで、実行系は実行時にも再検査します
（手書きIRでも fail-closed にするためです）。

音声系の組み込み `tts_speakers()`、`transcribe_file(...)`、
`delete_recording(...)` は通常の `call` 式としてIRへ保持し、
ホスト境界の組み込みとして扱います。

## 正規dry-runアクション形式

dry-runでは実接続せず、正規アクションを記録だけします。
音声アクションは次のフィールド順で固定します。

```json
{"kind": "action", "name": "join_voice",
 "guild_id": "dry-run-guild",
 "channel_id": "dry-run-voice-channel",
 "args": ["dry-run-voice-channel"],
 "options": {"listen": false, "reason": ""}}
```

| フィールド | 内容 |
|---|---|
| `kind` | 常に `"action"` |
| `name` | 操作名（上記11操作） |
| `guild_id` | 実行文脈のサーバーID（文字列） |
| `channel_id` | `join_voice` の参加先ID。それ以外は `null` |
| `args` | 正規化済み引数の配列（操作ごとの表を参照） |
| `options` | 正規化済みオプション。省略された項目も既定値で必ず出す |

`kind` を除いた `{name, guild_id, channel_id, args, options}` が、
そのままサイドカーへの要求本文になります。実接続の実行系は、
dry-runで記録するものと同じ正規形を送ってください。

### 操作ごとの args / options

| 操作 | `args` | `options`（この順・既定値） |
|---|---|---|
| `join_voice` | `[参加先チャンネルID]` | `{"listen": false, "reason": ""}` |
| `leave_voice` | `[]` | `{}` |
| `play` | `[Botフォルダ内の相対パス]` | `{"volume": 1.0, "loop": false}` |
| `speak` | `[整形済みの読み上げ文1件]` | `{"speaker": null, "rate": 1.0, "volume": 1.0}` |
| `pause_playback` | `[]` | `{}` |
| `resume_playback` | `[]` | `{}` |
| `stop_playback` | `[]` | `{}` |
| `start_recording` | `[]` | `{"consent_notice": "...", "notice_channel_id": "...", "max_seconds": 60, "language": "", "transcribe": false, "keep_recording": false}` |
| `stop_recording` | `[]` | `{"transcribe": false, "keep_recording": false}` |
| `start_video` | `[Botフォルダ内の動画相対パス]` | `{"loop": false}` |
| `stop_video` | `[]` | `{}` |

- 数値はJSONの数値です。`1` と `1.0` は同じ値として扱います。
- `speak` の `speaker` 省略時は `null` で、サイドカー側の
  既定話者（`SABA_TTS_SPEAKER`）を使います。
- `speak` が上限超過で分割される場合は、分割後の文ごとに
  アクションを1件ずつ、順番に記録・送信します。
- `start_recording` の直前には、告知送信の通常アクションを
  1件置きます。形式は
  `{"kind": "send", "text": <告知文>, "channel": <告知先ID>}` で、
  payloadは付けません。告知文はメンション無効化済みです。
  実接続では実行系がこの送信を行ってから、サイドカーへ
  `start_recording` を送ります。サイドカー自身は告知を送りません
  （二重告知を防ぐためです）。ただしサイドカーは
  `consent_notice` の有無・長さと告知先の実在を再検査します。

### 音声系組み込みの host_call

組み込みは既存のホスト境界と同じ
`{"kind": "host_call", "name": <名前>, "args": [...]}` で記録します。

| 組み込み | 正規 `args` | dry-runの戻り値 |
|---|---|---|
| `tts_speakers` | `[]` | `[]` |
| `transcribe_file` | `[相対パス, {"language": "", "prompt": ""}]` | 文字起こしレコード（下記） |
| `delete_recording` | `[recordings/配下の相対パス]` | `true` |

- `transcribe_file` の第1引数が録音レコードの場合は `path` を、
  ファイル記述子の場合は `path` または `filename` を取り出して
  相対パスへ寄せます。URL・絶対パス・`..` は拒否します。
- 文字起こしレコードのフィールド順は
  `{"text", "language", "duration_seconds", "member",
  "channel", "guild", "recording"}` です。dry-runでは
  `text` は `（偽Discordの文字起こし）`、`language` は指定値、
  `duration_seconds` は `0`、`member` と `recording` は `null`、
  `channel` は文脈チャンネルの要約、`guild` は
  `{"id": ..., "name": ...}` です。
- 録音レコードのフィールド順は
  `{"path", "filename", "size", "duration_seconds", "channel",
  "guild", "member_count", "transcribed", "deleted"}` です。
- チャンネル要約のフィールド順は
  `{"id", "name", "type", "members", "member_count"}`、
  メンバー要約は `{"id", "name", "bot"}` です。

### voice 状態と遷移

`voice.connected` 等の状態は次の形で固定します。

```json
{"connected": false, "playing": false, "paused": false,
 "channel": null, "queue_count": 0, "current": "",
 "recording": false, "transcribing": false, "listening": false,
 "streaming": false, "stream": ""}
```

dry-runと実接続の状態表示は、次の決定的な遷移でそろえます。
実接続ではサイドカーの `voice_status` が正であり、実行系の
写しは委譲直後の表示更新のための近似です。

- `join_voice`: `connected=true`、`channel`=参加先要約、
  `listening`=指定値。参加中に受信有無（`listen`）が変わる場合は
  入り直しとなり、再生中・待機中は破棄します
  （`current=""`、`queue_count=0`、`paused=false`）。
  受信有無が同じでチャンネルだけ変わる場合は移動として扱い、
  キューは保ちます。実接続で同じVCの受信有無だけを変える場合は、
  受信対応クライアントで参加していれば入り直さず
  `self_deaf` の切替だけを行い、キューを保ちます。
  録音停止後も通常参加（`self_deaf=true`）へ戻します。
  録音中に退出した場合は録音を破棄し、ファイルも
  `recording_end` イベントも残しません。
- `leave_voice`: 状態を初期値へ戻します。
- `play` / `speak`: `current` が空なら `current` へ入れ、
  そうでなければキューへ積みます。`queue_count` は待機件数で、
  再生中の1件は含みません。`playing` は
  `current` があり一時停止中でないときに `true` です。
  `current` は `play` ではパス、`speak` では文そのものです。
- `pause_playback`: `current` があるときだけ `paused=true`。
- `resume_playback`: `paused=false`。
- `stop_playback`: `current` とキューを空にし `paused=false`。
- `start_recording`: `recording=true`。
- `stop_recording`: `recording=false`、`transcribing=false`。
- `start_video`: `streaming=true`、`stream`=動画相対パス。
  通常VCのカメラ映像として送る操作で、Go Live専用の
  別ストリーム接続（画面共有）ではありません。
- `stop_video`: `streaming=false`、`stream=""`。
  `leave_voice` でも映像状態は初期値へ戻ります。

dry-runでは接続状態の前提（参加中かどうか、録音中かどうか）は
検査しません。未参加のまま `play` / `speak` /
`start_recording` を実行しても、アクションを記録して状態遷移だけ
行います。これは、コマンドを一通り実行するdry-runの性質に合わせた
決めです。実接続ではサイドカーが前提を判定し、後述のエラーで
止めます。安全機構の検査（次節）はdry-runでも必ず行います。

### dry-runの固定文脈と実行順

既存のdry-run順序（ready、message、イベント系、コマンド、
context_menu、prefix、button/select、modal、schedule、reminder）は
変えず、次を追加します。

- 固定文脈にボイスチャンネル
  `{"id": "dry-run-voice-channel", "name": "テスト",
  "type": "voice", "voice": true, ...}` を加え、
  `guild.channels` はテキストとボイスの2件にします。
  実行者 `member.voice_channel` はこのボイスチャンネルで、
  その `members` は実行者1件の要約です。
  Botの音声状態は未参加（初期値）から始めます。
- 必須オプションのうち `voice_channel` 型だけは、文字列
  「テスト」ではなく上記ボイスチャンネルを渡します。
- イベント系の末尾（`reaction_remove` の後、コマンドの前）に
  `playback_end`、`recording_end`、`transcription` の順で実行します。
  - `voice_state` の `before` は `channel: null` の音声状態、
    `after` は `channel` が上記ボイスチャンネルの音声状態です。
    音声状態の項目は `channel`、`self_mute`、`self_deaf`、`mute`、
    `deaf`、`streaming`、`video`、`suppress`、
    `requested_to_speak_at`（空文字）です。
  - `playback_end` の `track` は
    `{"title": "テスト", "kind": "speak"}` です。
  - `recording_end` の `recording` は
    `recordings/recording-1.wav`、`size` 44、
    `duration_seconds` 1、`member_count` 1 の録音レコードです。
  - `transcription` の `transcript` は
    `text` が `（偽Discordの文字起こし）`、`language` が `ja`、
    `duration_seconds` が 1 の文字起こしレコードです。

### 安全機構の検査とエラー文

次の検査はdry-run・実接続の実行系・サイドカーのすべてで行います。
エラー文は行番号付き日本語エラーの本文として、そのまま使います。

| 条件 | エラー文 |
|---|---|
| サーバー文脈がない | `{操作名} はサーバー内だけで使えます。` |
| `guild_voice_states` intentがない | `{操作名} には bot 宣言の intents に guild_voice_states が必要です。` |
| 参加先がない | `参加先のボイスチャンネルがありません。先にVCへ入ってから実行してください。` |
| 参加先がボイスチャンネルでない | `join_voice にはボイスチャンネルが必要です。member.voice_channel や voice_channel 型のオプションを使ってください。` |
| `join_voice listen` で `voice_recording` 宣言なし | `join_voice listen には bot 宣言の voice_recording enabled が必要です。音声受信は明示opt-inのときだけ有効になります。` |
| `start_recording` で宣言なし | `start_recording には bot 宣言の voice_recording enabled が必要です。録音は既定で無効です。` |
| `consent_notice` なし | `start_recording には consent_notice が必要です（例: start_recording consent_notice "録音を開始します" max_seconds 60）。参加者への告知なしに録音はできません。` |
| 告知文が1〜500文字でない | `consent_notice は1〜500文字にしてください。` |
| 告知先がない | `録音の告知先チャンネルがありません。notice_channel で指定してください。` |
| `max_seconds` が1〜600の整数でない | `max_seconds は1〜600の整数にしてください。` |
| `volume` が0〜2でない | `volume は0〜2にしてください。` |
| `rate` が0.5〜2でない | `rate は0.5〜2にしてください。` |
| `speaker` が0〜10000の整数でない | `speaker は0〜10000の整数にしてください。` |
| 読み上げ文が空 | `speak の文章が空です。` |
| 上限超過で `on_exceed error` | `speak の文章は{上限}文字以内にしてください。上限は bot 宣言の speech { max_chars 数値 } か環境変数 SABA_TTS_MAX_CHARS で変えられ、on_exceed split / truncate も選べます。` |
| キュー上限（20件） | `再生キューがいっぱいです（20件まで）。stop_playback で止めるか、終わるまで待ってください。` |
| `play` にURL | `play ではURLを再生できません。Botフォルダへ置いた音声ファイルの相対パスを指定してください。` |
| `play` のパス不正 | `play のパスはBotフォルダ内の相対パスにしてください（例: audio/chime.mp3）。` |
| `play` の拡張子不正 | `play できるのは mp3、wav、ogg、opus、m4a、flac、webm ファイルです。` |
| `start_video` にURL | `start_video ではURLを配信できません。Botフォルダへ置いた動画ファイルの相対パスを指定してください。` |
| `start_video` のパス不正 | `start_video のパスはBotフォルダ内の相対パスにしてください（例: video/clip.mp4）。` |
| `start_video` の拡張子不正 | `start_video できるのは mp4、mov、webm、mkv ファイルです。` |
| 映像未対応サイドカー | `映像配信はこの音声サイドカーでは使えません。Rust単体版の saba-rust voice-sidecar を起動してください。`（503） |
| 許可外オプション | `{操作名} に {キー} は書けません。使えるのは {許可キー} です。` |
| `delete_recording` で宣言なし | `delete_recording には bot 宣言の voice_recording enabled が必要です。` |
| 削除対象が `recordings/` 配下でない | `delete_recording できるのは recordings/ 配下の録音だけです。` |
| 言語コード不正 | `文字起こしの language は "ja" のような言語コードにしてください。` |
| `prompt` が2000文字超 | `文字起こしの prompt は2000文字までにしてください。` |

`speak` の整形は次の順です。カスタム絵文字 `<:名前:ID>` は名前へ、
メンション記法 `<@ID>` / `<@&ID>` / `<#ID>` は「メンション」へ、
URLは「リンク」へ、`@everyone` は「全員」へ、`@here` は
「ここにいる人」へ置き換え、連続空白を1つへ寄せます。
その後メンション無効化（`@everyone` 等へのゼロ幅文字挿入）を行います。

上限は bot宣言 `speech.max_chars`（既定200）で、環境変数
`SABA_TTS_MAX_CHARS`（1〜2000の整数）があればそちらを優先します。
dry-runでは実環境を読まないため、環境変数の上書きはありません。
`on_exceed` は `error`（既定）/ `truncate`（上限で切る）/
`split`（分割）です。分割は、上限以内の窓の中で
`。！？!?、 ` と改行のうち最も後ろの位置で切り、その位置が
窓の3分の1未満なら上限ちょうどで切ります。各断片は前後の
空白を取り除き、空の断片は捨てます。

## 実接続の委譲手順（実行系側）

1. 音声操作を実行するときは、まず正規形へそろえます
   （安全機構の検査を含む）。`start_recording` では告知送信を
   先に行います。
2. 正規アクションの `kind` を除いた本文を
   `POST /v1/voice` へ送ります。組み込みも同じ経路で、
   `{"name": "tts_speakers", "guild_id": null,
   "channel_id": null, "args": [], "options": {}}` の形にします。
   `transcribe_file` / `delete_recording` は実行文脈の
   `guild_id` を付けます。
3. `voice.*` の読み取りは、イベント処理の開始時などに
   `voice_status` 操作でサイドカーへ問い合わせ、写しを更新します。
   委譲直後は応答の `status` で写しを更新してください。
4. `playback_end` / `recording_end` / `transcription`
   ハンドラは、イベント取得（後述）を定期的に行い、
   受け取ったイベントで起動します。`stop_recording` の応答にも
   録音レコードが入りますが、ハンドラ起動はイベント経由に
   一本化してください（二重起動を防ぐためです）。
5. サイドカーのエラー応答は、行番号付き日本語エラーとして
   そのまま利用者へ出します。接続できない場合は
   「音声サイドカーへ接続できませんでした。saba voice-sidecar が
   起動しているか、SABA_VOICE_SIDECAR_URL が正しいか
   確認してください。」と案内します。

## HTTPプロトコル

- 待ち受けはlocalhost限定です。既定は `127.0.0.1:8791`。
  `--host` / `SABA_VOICE_SIDECAR_HOST` で `127.0.0.1`、`::1`、
  `localhost` のどれかへ変えられます。それ以外は起動エラーです。
  ポートは `--port` / `SABA_VOICE_SIDECAR_PORT` です。
- 全経路で `Authorization: Bearer <トークン>` が必須です。
  トークンは環境変数 `SABA_VOICE_SIDECAR_TOKEN` だけから読み、
  未設定では起動しません。照合は定数時間比較です。
  クライアントはリダイレクトを追いません（トークン漏れ防止）。
- 要求本文は64KiBまでです。応答はUTF-8 JSONで、
  成功時は `{"ok": true, ...}`、失敗時は
  `{"ok": false, "error": "日本語の理由"}` です。
- クライアントとサイドカーの待ち時間は、通常操作120秒、
  文字起こしを含む `transcribe_file` / `stop_recording` は
  660秒です（最長600秒の録音と `SABA_STT_TIMEOUT` 上限600秒に
  余裕を持たせた値です）。

### POST /v1/voice

要求は正規形 `{name, guild_id, channel_id, args, options}` です。
操作名のホワイトリストは音声11操作に
`tts_speakers`、`transcribe_file`、`delete_recording`、
`voice_status` を加えた15件です。未知の操作・未知のフィールドは
黙って落とさず拒否します。

成功応答は操作ごとに次の形です（`ok` の後にこの順）。

| 操作 | 応答 |
|---|---|
| 音声11操作 | `{"name", "guild_id", "channel_id", "status"}`。`stop_recording` は末尾に `"recording"` を追加 |
| `voice_status` | `{"name", "guild_id", "status"}` |
| `tts_speakers` | `{"name", "speakers": [{"name", "id", "style", "speaker_uuid"}]}` |
| `transcribe_file` | `{"name", "guild_id", "transcript"}` |
| `delete_recording` | `{"name", "guild_id", "deleted": 真偽値}` |

`status` は前述の voice 状態で、`channel` はチャンネル要約
（参加者の `members` を含む）または `null` です。

サイドカーは要求を再検証します。主な追加検査は次のとおりです。

- `guild_id` / `channel_id` / `notice_channel_id` は数字の
  Discord IDであること。Botがそのサーバーに参加していること。
  参加先チャンネルがそのサーバーのボイスチャンネルであること。
  告知先がそのサーバーの送信可能チャンネルであること。
- `SABA_VOICE_SIDECAR_ALLOWED_GUILD_IDS`（カンマ区切り）が
  設定されている場合は、そのサーバー以外を拒否します。
- 録音系（`join_voice listen`、`start_recording`、
  `delete_recording`）は、サイドカー側の明示opt-in
  `SABA_VOICE_RECORDING_ENABLED=1` が必要です。bot宣言の
  `voice_recording enabled` と二重の opt-in になります。
- `speak` の文は絶対上限2000文字で検査します
  （宣言ごとの上限は実行系側で検査済みのためです）。
- ファイルパスは `SABA_AUDIO_DIR` 配下の相対パスだけを受け付け、
  拡張子と実在を確認します。

### GET /v1/voice/health

`{"ok": true, "name": "health", "status": "ready"}` を返します。
Discord接続前は `"status": "starting"` です。

### GET /v1/voice/events?since=<連番>&wait_seconds=<秒>

再生終了・録音終了・文字起こし完了のイベントを連番順に返します。

```json
{"ok": true,
 "events": [{"seq": 1, "event": "recording_end",
             "guild_id": "123", "channel_id": "456",
             "recording": {...}}],
 "next_seq": 1, "gap": false}
```

- `since` は最後に受け取った `seq` です。初回は `0`。
- `wait_seconds` は0〜25秒の長ポーリング待ちです。
- 保持は直近100件までで、落ちた分がある場合は `gap: true` です。
  その場合は `voice_status` で状態を取り直してください。
- イベント種別は `playback_end`（`track` 付き）、
  `recording_end`（`recording` 付き）、
  `transcription`（`transcript` 付き）です。
  `stop_recording` に `transcribe` を付けた場合と、
  録音の自動停止（`max_seconds` 到達）の両方で届きます。

### HTTPステータス

| コード | 意味 |
|---|---|
| 200 | 成功 |
| 400 | 要求の検証エラー（操作名・ID・値域・パス等） |
| 401 | 認証失敗。本文は `音声サイドカーの認証に失敗しました。` |
| 403 | 許可サーバー制限で拒否 |
| 404 | 経路なし |
| 405 | メソッド不可 |
| 409 | 状態の競合（未参加での再生、録音中の再開始等） |
| 413 | 要求本文が大きすぎる |
| 503 | Discord未接続、エンジン未設定、録音未有効化 |
| 500 | サイドカー内部エラー（詳細はサイドカーのログ） |

状態競合の主なエラー文は、未参加での再生・録音開始が
「まだVCに参加していません。先に join_voice で参加してください。」
（録音開始は `join_voice listen`）、受信なし参加での録音開始が
「音声を受け取る参加になっていません。join_voice listen で
参加してください。」、録音中の再開始が「すでに録音中です。」、
録音中でない停止が「録音中ではありません。」、録音中の受信切替が
「録音中は音声の受け取り有無を変更できません。stop_recording
してから参加し直してください。」です。

## 起動と設定

```bash
DISCORD_TOKEN="..." \
SABA_VOICE_SIDECAR_TOKEN="..." \
SABA_VOICE_RECORDING_ENABLED=1 \
SABA_AUDIO_DIR="/path/to/bot" \
SABA_TTS_URL="http://127.0.0.1:50021" \
SABA_STT_URL="http://127.0.0.1:9000" \
saba voice-sidecar
```

| 環境変数 | 内容 |
|---|---|
| `DISCORD_TOKEN` | Botトークン（必須） |
| `SABA_VOICE_SIDECAR_TOKEN` | 実行系との共有トークン（必須） |
| `SABA_VOICE_SIDECAR_HOST` / `_PORT` | 待ち受け先（localhost限定、既定 `127.0.0.1:8791`） |
| `SABA_VOICE_SIDECAR_URL` | 実行系側の接続先（既定 `http://127.0.0.1:8791`） |
| `SABA_VOICE_RECORDING_ENABLED` | `1` で録音系を有効化（既定は無効） |
| `SABA_VOICE_SIDECAR_ALLOWED_GUILD_IDS` | 許可サーバーIDのカンマ区切り（任意） |
| `SABA_AUDIO_DIR` | 再生・録音ファイルの基準フォルダ |
| `SABA_TTS_URL` / `SABA_TTS_COMMAND` / `SABA_TTS_SPEAKER` | 読み上げエンジン（既存仕様） |
| `SABA_STT_URL` / `SABA_STT_COMMAND` 等 | 文字起こしエンジン（既存仕様） |
| `SABA_TTS_MAX_CHARS` | 読み上げ上限の上書き（実行系側で検査） |

再生・映像変換にはffmpegが必要です。Python版サイドカーでは
加えてdiscord.py の音声依存（PyNaCl、davey）、録音する場合は
discord-ext-voice-recv が必要です（Go／Rust単体版サイドカーは
discord.py等を要りません）。不足時は日本語エラーで案内します。

## 制限と未確認事項

- 実Discord接続での目視確認は、この仕様の実装時点では未実施です。
- 映像送信（`start_video` / `stop_video`）はRust単体版
  サイドカーだけが実装します。音声Gateway Identifyで映像と
  stream layerを申告し、Readyの映像SSRC/RTX SSRC、Select
  ProtocolのH264 codec申告、op 12、本体Gateway op 4の
  `self_video`、ffmpegで変換したH264 Annex BのRTP送信
  （単一NAL/FU-A、DAVE必須時はフレーム暗号化）までを
  モックGateway/UDPで検証しています。Python版・Go版
  サイドカーでは明示エラー（503）です。Discord側でBotの
  映像が制限される可能性があり、実Discordでの表示確認は
  未実施です。Go Live専用の別ストリーム接続は未対応です。
- Rust版・Go版サイドカーの本体Gatewayは、READYの
  `session_id` / `resume_gateway_url` と連番を保持して
  切断時にop 6 Resumeを試みます。op 7はresume前提で
  閉じ、op 9のresumableが偽の場合とclose 4007/4009では
  セッションを捨ててIdentifyし直します。heartbeat ACKが
  無い接続は閉じて再接続し、バックオフにはjitterを付けます。
  Go版は音声Gatewayのresume（op 7）も試みます。
  試験サーバーで参加・読み上げ・録音・文字起こしを一度ずつ
  確認してください。
- 同じBotで実行系とサイドカーが同時にGateway接続します。
  プレゼンス表示などは実行系側が正とし、サイドカーは
  コマンド登録やプレゼンス設定を行いません。
- `transcribe_file` はサイドカーと共有するファイルパスだけを
  受け付けます。添付ファイルを文字起こしする場合は、実行系が
  先に `recordings/` 配下へ保存してからパスを渡してください。
- イベントはポーリング取得のため、ハンドラ起動に
  ポーリング間隔分の遅れがあります。長ポーリング
  （`wait_seconds`）で遅れを小さくできます。
- サイドカーはBot1体分です。複数のBotで音声を使う場合は
  Botごとにサイドカーとポート・トークンを分けてください。

## 他実行系の実装チェックリスト

- [ ] 音声11操作（映像2操作含む）を正規形へそろえ、dry-runで記録する
- [ ] `speak` の整形・上限・分割と、告知送信の前置き
- [ ] `voice.*` 状態の写しと遷移、dry-run固定文脈と実行順
- [ ] 音声系組み込み3件の host_call と決定的な戻り値
- [ ] 実接続では `POST /v1/voice` へ委譲し、エラー文をそのまま出す
- [ ] `voice_status` での状態取得と、イベント取得による
      `playback_end` / `recording_end` / `transcription` 起動
- [ ] 接続先URLのlocalhost検査と、トークンをログへ出さないこと
