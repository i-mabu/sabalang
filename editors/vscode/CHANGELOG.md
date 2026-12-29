# 📝 更新履歴

## 0.3.0

- 音声操作（join_voice・leave_voice・play・speak・
  pause_playback・resume_playback・stop_playback・
  start_recording・stop_recording）と音声系組み込み
  （tts_speakers・transcribe_file・delete_recording）、
  音声イベント（playback_end・recording_end・transcription）の
  ハイライトを追随させた
- 言語サーバーはSabaLang本体v0.37.0の `saba lsp` を使う

## 0.2.0

- IR v5ホスト境界（env・http・leave_guild・session・招待追跡・
  添付等）のハイライトとスニペットを追随させた
- 言語サーバーはSabaLang本体v0.36.0の `saba lsp` を使う

## 0.1.0

- 初版。シンタックスハイライト、スニペット、補完、ホバー、診断、
  フォーマッタ、ドキュメントシンボルを用意した
- 言語サーバーはSabaLang本体の `saba lsp` を使う。依存パッケージは
  なし
- VSIXは `scripts/package_vscode.py` で作る。マーケットプレイスへは
  未公開
