// 📌 音声状態と再生・録音（サーバーごと、単体バイナリ版）
// 💡 Python版 VoiceManager と同じ状態遷移・エラー文・
// 💡 イベント（playback_end / recording_end /
// 💡 transcription）にそろえる。再生はffmpegでOpus
// 💡 （48kHzステレオ・20ms）へ変換してRTP送信し、録音は
// 💡 受信Opusフレーム（DAVE復号済み）をffmpegでWAVへ
// 💡 復号して保存する。Go単体版
// 💡 cli_sidecar_voice_manager.go の移植

// 📌 再生トラック1件
struct VoiceTrack {
    kind: String, // 💡 play / speak
    title: String,
    path: PathBuf,
    volume: f64,
    loop_playback: bool,
    cleanup: bool,
}

// 📌 録音セッション1件
// 💡 同時話者ごとのデコーダ上限と終了待ち上限
const VOICE_MAX_SPEAKER_DECODERS: usize = 32;
const VOICE_DECODER_WAIT_TIMEOUT_SECS: u64 = 5;
const VOICE_DECODER_KILL_WAIT_SECS: u64 = 2;
const VOICE_PCM_SAMPLE_RATE: u32 = 48000;
const VOICE_PCM_CHANNELS: u16 = 2;
const VOICE_PCM_FRAME_SAMPLES: usize = VOICE_FRAME_SAMPLES as usize * VOICE_PCM_CHANNELS as usize;
const VOICE_MAX_OFFSET_FRAMES: usize = 180_000; // 💡 最大1時間（20ms刻み）

// 💡 話者ごとの独立Ogg Opus→PCM(s16le)復号器
struct SpeakerDecoder {
    serial: u32,
    sequence: u32,
    frames: usize,
    offset_frames: usize,
    pcm_path: PathBuf,
    stdin: Option<std::process::ChildStdin>,
    child: Option<std::process::Child>,
}

// 📌 録音セッション1件
struct VoiceRecording {
    path: PathBuf, // 💡 絶対パス
    relative: String, // 💡 audio_baseからの相対パス
    channel_id: String,
    channel_name: String,
    started_at: Instant,
    options: JVal,
    inner: std::sync::Mutex<VoiceRecordingInner>,
}

struct VoiceRecordingInner {
    frames: HashMap<String, usize>, // 💡 user_id→フレーム数
    members: std::collections::HashSet<String>,
    tracks: HashMap<String, SpeakerDecoder>, // 💡 user_id→独立Ogg復号器
    next_serial: u32,
    first_frame_at: Option<Instant>,
    closed: bool,
    overflow_logged: bool,
}

impl Drop for VoiceRecording {
    // 💡 予期せぬ早期離脱時でも子プロセスと一時PCMを片付ける
    fn drop(&mut self) {
        let tracks = {
            let mut inner = self
                .inner
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            inner.closed = true;
            std::mem::take(&mut inner.tracks)
        };
        stop_speaker_decoders(
            tracks,
            Duration::from_secs(VOICE_DECODER_WAIT_TIMEOUT_SECS),
            true,
        );
    }
}

impl VoiceRecording {
    // 💡 空の録音セッションを作る
    fn new(
        path: PathBuf,
        relative: String,
        channel_id: String,
        channel_name: String,
        options: JVal,
    ) -> VoiceRecording {
        VoiceRecording {
            path,
            relative,
            channel_id,
            channel_name,
            started_at: Instant::now(),
            options,
            inner: std::sync::Mutex::new(VoiceRecordingInner {
                frames: HashMap::new(),
                members: std::collections::HashSet::new(),
                tracks: HashMap::new(),
                next_serial: 1,
                first_frame_at: None,
                closed: false,
                overflow_logged: false,
            }),
        }
    }

    // 💡 合計フレーム数
    fn total_frames(&self) -> usize {
        self.inner
            .lock()
            .unwrap()
            .frames
            .values()
            .sum()
    }

    // 💡 話者ごとの最大フレーム数（同時発話時の録音長に使う）
    fn max_speaker_frames(&self) -> usize {
        self.inner
            .lock()
            .unwrap()
            .frames
            .values()
            .copied()
            .max()
            .unwrap_or(0)
    }

    // 💡 録音開始時にffmpegの存在だけ先に確認する（話者ごとに起動）
    fn start_decoder(&self) -> Result<(), String> {
        require_ffmpeg().map_err(|_| {
            "録音を開始できませんでした。ffmpeg を\
             確認してください。"
                .to_string()
        })?;
        Ok(())
    }

    // 💡 受信フレームを話者別の独立Oggストリームへ渡す
    fn write_frame(&self, user_id: &str, opus: &[u8]) {
        use io::Write;
        let mut inner = self.inner.lock().unwrap();
        if inner.closed {
            return;
        }
        if !inner.tracks.contains_key(user_id) {
            if inner.tracks.len() >= VOICE_MAX_SPEAKER_DECODERS {
                if !inner.overflow_logged {
                    inner.overflow_logged = true;
                    eprintln!(
                        "録音の同時話者数が上限（{}人）に達したため、\
                         追加の話者をスキップします。",
                        VOICE_MAX_SPEAKER_DECODERS
                    );
                }
                return;
            }
            let serial = inner.next_serial;
            inner.next_serial = inner.next_serial.saturating_add(1);
            let now = Instant::now();
            let offset_frames = match inner.first_frame_at {
                None => {
                    inner.first_frame_at = Some(now);
                    0
                }
                Some(first) => {
                    let elapsed_ms =
                        now.saturating_duration_since(first).as_millis();
                    ((elapsed_ms / VOICE_FRAME_MILLIS as u128) as usize)
                        .min(VOICE_MAX_OFFSET_FRAMES)
                }
            };
            let pcm_path = speaker_pcm_path(&self.path, serial);
            match spawn_speaker_decoder(serial, &pcm_path) {
                Ok((stdin, child)) => {
                    inner.tracks.insert(
                        user_id.to_string(),
                        SpeakerDecoder {
                            serial,
                            sequence: 2,
                            frames: 0,
                            offset_frames,
                            pcm_path,
                            stdin: Some(stdin),
                            child: Some(child),
                        },
                    );
                }
                Err(error) => {
                    eprintln!(
                        "話者別録音デコーダの起動に失敗しました: {}",
                        error
                    );
                    return;
                }
            }
        }
        *inner.frames.entry(user_id.to_string()).or_insert(0) += 1;
        inner.members.insert(user_id.to_string());
        let track = match inner.tracks.get_mut(user_id) {
            Some(track) => track,
            None => return,
        };
        track.frames += 1;
        let sequence = track.sequence;
        track.sequence = track.sequence.wrapping_add(1);
        let page = ogg_page(
            opus,
            track.serial,
            track.frames as u64 * VOICE_FRAME_SAMPLES as u64,
            sequence,
            0,
        );
        if let Some(stdin) = track.stdin.as_mut() {
            let _ = stdin.write_all(&page);
        }
    }

    // 💡 全話者の復号器を終了し、単一WAVへミックスして確定する
    fn finish(&self) -> Result<(), String> {
        let tracks = {
            let mut inner = self.inner.lock().unwrap();
            inner.closed = true;
            std::mem::take(&mut inner.tracks)
        };
        let inputs = stop_speaker_decoders(
            tracks,
            Duration::from_secs(VOICE_DECODER_WAIT_TIMEOUT_SECS),
            false,
        );
        let result = mix_pcm_tracks_to_wav(&inputs, &self.path);
        for (_, path) in &inputs {
            let _ = fs::remove_file(path);
        }
        result
    }

    // 💡 復号器をタイムアウト付きで中断し、一時PCMを破棄する
    fn abort(&self) {
        let tracks = {
            let mut inner = self.inner.lock().unwrap();
            inner.closed = true;
            std::mem::take(&mut inner.tracks)
        };
        stop_speaker_decoders(
            tracks,
            Duration::from_secs(VOICE_DECODER_WAIT_TIMEOUT_SECS),
            true,
        );
    }
}

// 💡 話者ごとの一時PCMファイルパスを作る
fn speaker_pcm_path(wav_path: &Path, serial: u32) -> PathBuf {
    let stem = wav_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("recording");
    let name = format!("{}.spk-{}.pcm", stem, serial);
    match wav_path.parent() {
        Some(parent) => parent.join(name),
        None => PathBuf::from(name),
    }
}

// 💡 話者1人分のffmpeg復号器（Ogg Opus→s16le PCM）を起動する
fn spawn_speaker_decoder(
    serial: u32,
    pcm_path: &Path,
) -> Result<(std::process::ChildStdin, std::process::Child), String> {
    use io::Write;
    let mut child = std::process::Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "ogg",
            "-i",
            "pipe:0",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-f",
            "s16le",
            "-y",
        ])
        .arg(pcm_path)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| {
            "録音を開始できませんでした。ffmpeg を\
             確認してください。"
                .to_string()
        })?;
    let mut stdin = match child.stdin.take() {
        Some(stdin) => stdin,
        None => {
            stop_child_with_timeout(
                &mut child,
                Duration::from_secs(VOICE_DECODER_WAIT_TIMEOUT_SECS),
            );
            let _ = fs::remove_file(pcm_path);
            return Err(
                "録音を開始できませんでした。ffmpeg を\
                 確認してください。"
                    .to_string(),
            );
        }
    };
    // 💡 話者固有のserialでOgg Opusヘッダを先に書く
    if let Err(error) = stdin.write_all(&ogg_opus_header_page_with_serial(serial)) {
        drop(stdin);
        stop_child_with_timeout(
            &mut child,
            Duration::from_secs(VOICE_DECODER_WAIT_TIMEOUT_SECS),
        );
        let _ = fs::remove_file(pcm_path);
        return Err(error.to_string());
    }
    Ok((stdin, child))
}

// 💡 子プロセスを有限時間待ち、超過したら強制終了して回収する
fn stop_child_with_timeout(
    child: &mut std::process::Child,
    timeout: Duration,
) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return true,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => break,
        }
    }
    let _ = child.kill();
    let kill_deadline =
        Instant::now() + Duration::from_secs(VOICE_DECODER_KILL_WAIT_SECS);
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => break,
            Ok(None) if Instant::now() < kill_deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => break,
        }
    }
    false
}

// 💡 全話者の復号器stdinを先に閉じて並列終了を待ち、必要なら破棄する
fn stop_speaker_decoders(
    mut tracks: HashMap<String, SpeakerDecoder>,
    timeout: Duration,
    remove_files: bool,
) -> Vec<(usize, PathBuf)> {
    let mut pending: Vec<(u32, usize, PathBuf, Option<std::process::Child>)> =
        Vec::with_capacity(tracks.len());
    for (_, mut track) in tracks.drain() {
        drop(track.stdin.take());
        pending.push((
            track.serial,
            track.offset_frames,
            track.pcm_path,
            track.child.take(),
        ));
    }
    pending.sort_by_key(|item| item.0);
    let mut outputs: Vec<(usize, PathBuf)> = Vec::new();
    for (_, offset_frames, pcm_path, child) in pending {
        if let Some(mut child) = child {
            stop_child_with_timeout(&mut child, timeout);
        }
        if remove_files {
            let _ = fs::remove_file(&pcm_path);
        } else if pcm_path.is_file() {
            outputs.push((offset_frames, pcm_path));
        }
    }
    outputs
}

// 💡 48kHzステレオ16bit PCMの標準44バイトWAVヘッダを作る
fn wav_header(data_len: u32) -> [u8; 44] {
    let byte_rate =
        VOICE_PCM_SAMPLE_RATE * VOICE_PCM_CHANNELS as u32 * 2;
    let block_align = VOICE_PCM_CHANNELS * 2;
    let mut header = [0u8; 44];
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8]
        .copy_from_slice(&(36u32.saturating_add(data_len)).to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes()); // 💡 PCM
    header[22..24].copy_from_slice(&VOICE_PCM_CHANNELS.to_le_bytes());
    header[24..28].copy_from_slice(&VOICE_PCM_SAMPLE_RATE.to_le_bytes());
    header[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    header[32..34].copy_from_slice(&block_align.to_le_bytes());
    header[34..36].copy_from_slice(&16u16.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&data_len.to_le_bytes());
    header
}

// 💡 話者ごとのraw PCM(s16le)を飽和加算で1本のWAVへ合成する
fn mix_pcm_tracks_to_wav(
    inputs: &[(usize, PathBuf)],
    output_path: &Path,
) -> Result<(), String> {
    use io::{Read, Write};
    let mut out = fs::File::create(output_path)
        .map_err(|error| error.to_string())?;
    if inputs.is_empty() {
        out.write_all(&wav_header(0))
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
    // 💡 単一話者・先頭オフセットなしは再計算せずそのままWAV化する
    if inputs.len() == 1 && inputs[0].0 == 0 {
        let src = fs::File::open(&inputs[0].1)
            .map_err(|error| error.to_string())?;
        let raw_len = src
            .metadata()
            .map(|meta| meta.len())
            .unwrap_or(0);
        let aligned_len = (raw_len & !3u64).min(u32::MAX as u64);
        out.write_all(&wav_header(aligned_len as u32))
            .map_err(|error| error.to_string())?;
        let mut limited = src.take(aligned_len);
        io::copy(&mut limited, &mut out)
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
    struct PcmReader {
        skip_samples: usize,
        file: fs::File,
        eof: bool,
    }
    let mut readers: Vec<PcmReader> = Vec::with_capacity(inputs.len());
    let mut max_samples: usize = 0;
    for (offset_frames, path) in inputs {
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(_) => continue,
        };
        let raw_samples = file
            .metadata()
            .map(|meta| (meta.len() / 4) as usize * 2)
            .unwrap_or(0);
        if raw_samples == 0 {
            continue;
        }
        let skip_samples =
            offset_frames.saturating_mul(VOICE_PCM_FRAME_SAMPLES);
        let end_samples = skip_samples.saturating_add(raw_samples);
        if end_samples > max_samples {
            max_samples = end_samples;
        }
        readers.push(PcmReader {
            skip_samples,
            file,
            eof: false,
        });
    }
    // 💡 WAVの32bit dataサイズ上限（約4GiB）へ収める
    let max_bytes =
        (max_samples.saturating_mul(2) & !3usize).min(u32::MAX as usize);
    let max_samples = max_bytes / 2;
    out.write_all(&wav_header(max_bytes as u32))
        .map_err(|error| error.to_string())?;
    if max_samples == 0 {
        return Ok(());
    }
    const CHUNK_SAMPLES: usize = 16_384;
    let mut mix_buf = vec![0i32; CHUNK_SAMPLES];
    let mut byte_buf = vec![0u8; CHUNK_SAMPLES * 2];
    let mut out_buf = vec![0u8; CHUNK_SAMPLES * 2];
    let mut remaining_total = max_samples;
    while remaining_total > 0 {
        let chunk = remaining_total.min(CHUNK_SAMPLES);
        mix_buf[..chunk].fill(0);
        for reader in &mut readers {
            if reader.eof {
                continue;
            }
            let start = if reader.skip_samples >= chunk {
                reader.skip_samples -= chunk;
                continue;
            } else {
                let start = reader.skip_samples;
                reader.skip_samples = 0;
                start
            };
            let want_bytes = (chunk - start) * 2;
            let mut filled = 0usize;
            while filled < want_bytes {
                match reader.file.read(&mut byte_buf[filled..want_bytes]) {
                    Ok(0) => {
                        reader.eof = true;
                        break;
                    }
                    Ok(read) => filled += read,
                    Err(_) => {
                        reader.eof = true;
                        break;
                    }
                }
            }
            let sample_count = filled / 2;
            for idx in 0..sample_count {
                let sample = i16::from_le_bytes([
                    byte_buf[idx * 2],
                    byte_buf[idx * 2 + 1],
                ]);
                mix_buf[start + idx] += sample as i32;
            }
        }
        for idx in 0..chunk {
            let clamped =
                mix_buf[idx].clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let bytes = clamped.to_le_bytes();
            out_buf[idx * 2] = bytes[0];
            out_buf[idx * 2 + 1] = bytes[1];
        }
        out.write_all(&out_buf[..chunk * 2])
            .map_err(|error| error.to_string())?;
        remaining_total -= chunk;
    }
    Ok(())
}

// 📌 サーバーごとの音声状態
struct GuildVoiceState {
    inner: std::sync::Mutex<GuildVoiceInner>,
}

#[derive(Default)]
struct GuildVoiceInner {
    conn: Option<Arc<VoiceConnection>>,
    channel_id: String,
    channel_name: String,
    channel_type: i64,
    listening: bool,
    queue: std::collections::VecDeque<Arc<VoiceTrack>>,
    current: Option<Arc<VoiceTrack>>,
    paused: bool,
    playing: bool,
    recording: Option<Arc<VoiceRecording>>,
    transcribing: bool,
    // 💡 ステージVCで発言者になれているか
    stage_speaker: bool,
    // 💡 再生ループの取消（pause/stop/leave/切断）
    play_cancel: Option<Arc<AtomicBool>>,
    // 💡 映像配信中かどうかと対象ファイル・取消
    streaming: bool,
    stream: String,
    video_cancel: Option<Arc<AtomicBool>>,
}

impl GuildVoiceState {
    fn new() -> GuildVoiceState {
        GuildVoiceState {
            inner: std::sync::Mutex::new(GuildVoiceInner::default()),
        }
    }
}

// 💡 チャンネル要約（member_count 付きの正規形）
fn sidecar_channel_summary(
    id: &str,
    name: &str,
    channel_type: &str,
    members: Vec<JVal>,
) -> JVal {
    let member_count = members.len();
    JVal::obj(vec![
        ("id", JVal::Str(id.to_string())),
        ("name", JVal::Str(name.to_string())),
        ("type", JVal::Str(channel_type.to_string())),
        ("members", JVal::List(members)),
        ("member_count", JVal::int(member_count as i64)),
    ])
}

// 💡 文字起こしレコード（正規形のフィールド順）
fn sidecar_transcript_record(
    text: &str,
    language: &str,
    duration_seconds: f64,
    guild_id: &str,
    guild_name: &str,
) -> JVal {
    let guild = if guild_id.is_empty() {
        JVal::Null
    } else {
        JVal::obj(vec![
            ("id", JVal::Str(guild_id.to_string())),
            ("name", JVal::Str(guild_name.to_string())),
        ])
    };
    JVal::obj(vec![
        ("text", JVal::Str(text.to_string())),
        ("language", JVal::Str(language.to_string())),
        (
            "duration_seconds",
            JVal::float(duration_seconds),
        ),
        ("member", JVal::Null),
        ("channel", JVal::Null),
        ("guild", guild),
        ("recording", JVal::Null),
    ])
}

// 💡 録音レコード（正規形のフィールド順）
fn sidecar_recording_record(
    path: &str,
    size: i64,
    duration: f64,
    channel: JVal,
    guild_id: &str,
    guild_name: &str,
    member_count: usize,
    transcribed: bool,
    deleted: bool,
) -> JVal {
    let filename = path
        .replace('\\', "/")
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_string();
    let guild = if guild_id.is_empty() {
        JVal::Null
    } else {
        JVal::obj(vec![
            ("id", JVal::Str(guild_id.to_string())),
            ("name", JVal::Str(guild_name.to_string())),
        ])
    };
    let duration = if duration.is_finite() {
        duration
    } else {
        0.0
    };
    JVal::obj(vec![
        ("path", JVal::Str(path.to_string())),
        ("filename", JVal::Str(filename)),
        ("size", JVal::int(size)),
        ("duration_seconds", JVal::float(duration)),
        ("channel", channel),
        ("guild", guild),
        ("member_count", JVal::int(member_count as i64)),
        ("transcribed", JVal::Bool(transcribed)),
        ("deleted", JVal::Bool(deleted)),
    ])
}

impl DiscordSidecarBackend {
    // 💡 状態を取る（無ければ作る）
    fn voice_state(&self, guild_id: &str) -> Arc<GuildVoiceState> {
        let mut states = self.voice_states.lock().unwrap();
        states
            .entry(guild_id.to_string())
            .or_insert_with(|| Arc::new(GuildVoiceState::new()))
            .clone()
    }

    // 💡 イベントを発行する
    fn publish(&self, fields: Vec<(&str, JVal)>) {
        self.events.push(fields);
    }

    // 📌 音声状態の要約（status正規形）
    fn voice_status(&self, guild_id: &str) -> JVal {
        let state = self.voice_state(guild_id);
        let inner = state.inner.lock().unwrap();
        let connected = inner
            .conn
            .as_ref()
            .map(|conn| conn.is_connected())
            .unwrap_or(false);
        let channel = if connected && !inner.channel_id.is_empty() {
            let channel_type = if inner.channel_type == 13 {
                "stage_voice"
            } else {
                "voice"
            };
            let members = self
                .gateway
                .channel_members(guild_id, &inner.channel_id);
            sidecar_channel_summary(
                &inner.channel_id,
                &inner.channel_name,
                channel_type,
                members,
            )
        } else {
            JVal::Null
        };
        let current = inner
            .current
            .as_ref()
            .map(|track| track.title.clone())
            .unwrap_or_default();
        JVal::obj(vec![
            ("connected", JVal::Bool(connected)),
            (
                "playing",
                JVal::Bool(
                    connected && inner.playing && !inner.paused,
                ),
            ),
            ("paused", JVal::Bool(connected && inner.paused)),
            ("channel", channel),
            (
                "queue_count",
                JVal::int(inner.queue.len() as i64),
            ),
            ("current", JVal::Str(current)),
            ("recording", JVal::Bool(inner.recording.is_some())),
            ("transcribing", JVal::Bool(inner.transcribing)),
            (
                "listening",
                JVal::Bool(connected && inner.listening),
            ),
            (
                "streaming",
                JVal::Bool(connected && inner.streaming),
            ),
            (
                "stream",
                JVal::Str(if connected && inner.streaming {
                    inner.stream.clone()
                } else {
                    String::new()
                }),
            ),
        ])
    }

    // 💡 音声操作の成功応答（{name,guild_id,channel_id,status}）
    fn voice_result(&self, request: &SidecarRequest) -> JVal {
        JVal::obj(vec![
            ("name", JVal::Str(request.name.clone())),
            ("guild_id", JVal::Str(request.guild_id.clone())),
            ("channel_id", request.channel_id.clone()),
            ("status", self.voice_status(&request.guild_id)),
        ])
    }

    // 📌 VC参加（新規・移動・入り直し・受信有無の切替）
    fn join_voice(
        &self,
        request: &SidecarRequest,
        channel: &Value,
    ) -> Result<(), String> {
        let guild_id = &request.guild_id;
        let channel_id = request
            .channel_id
            .as_str()
            .unwrap_or_default()
            .to_string();
        let listen = request
            .options
            .get("listen")
            .map(|value| value.truthy())
            .unwrap_or(false);
        if !self.gateway.is_connected() {
            return Err(sidecar_gateway_unavailable_error());
        }
        let state = self.voice_state(guild_id);
        let (existing, same_channel, same_listen, recording) = {
            let inner = state.inner.lock().unwrap();
            (
                inner.conn.clone(),
                inner.channel_id == channel_id,
                inner.listening == listen,
                inner.recording.is_some(),
            )
        };
        let existing_connected = existing
            .as_ref()
            .map(|conn| conn.is_connected())
            .unwrap_or(false);
        if existing_connected && same_channel && same_listen {
            return Ok(());
        }
        if recording && existing_connected && !same_listen {
            return Err(
                "録音中は音声の受け取り有無を変更できません。\
                 stop_recording してから参加し直してください。"
                    .to_string(),
            );
        }
        if existing_connected && same_channel && !same_listen {
            // 💡 同じVCの受信有無切替はself_deafだけ変える
            self.gateway
                .send_voice_state(guild_id, &channel_id, !listen)?;
            state.inner.lock().unwrap().listening = listen;
            return Ok(());
        }
        // 💡 移動・入り直し・新規参加は接続を作り直す。
        // 💡 受信有無が変わる場合は再生キューを破棄する
        if existing.is_some() {
            self.teardown_voice(guild_id, !same_listen);
        }
        let info = self
            .gateway
            .request_voice(guild_id, &channel_id, !listen)?;
        let conn = match VoiceConnection::dial(
            guild_id,
            &channel_id,
            &self.gateway.self_id(),
            &info,
            self.voice_endpoint_allow_loopback,
        ) {
            Ok(conn) => conn,
            Err(error) => {
                // 💡 参加失敗時はVCからも抜ける
                let _ =
                    self.gateway.send_voice_state(guild_id, "", true);
                return Err(error);
            }
        };
        let channel_type = channel
            .get("type")
            .and_then(|value| value.as_num())
            .unwrap_or(2.0) as i64;
        {
            let mut inner = state.inner.lock().unwrap();
            inner.conn = Some(conn.clone());
            inner.channel_id = channel_id.clone();
            inner.channel_name = str_field(channel, "name");
            inner.channel_type = channel_type;
            inner.listening = listen;
            inner.stage_speaker = channel_type != 13;
        }
        // 💡 予期しない切断時の後片付けを配線する
        if let Some(weak) = self.self_weak() {
            let guild_id_owned = guild_id.to_string();
            let conn_weak = Arc::downgrade(&conn);
            *conn.on_disconnect.lock().unwrap() =
                Some(Arc::new(move || {
                    if let (Some(backend), Some(conn)) =
                        (weak.upgrade(), conn_weak.upgrade())
                    {
                        backend
                            .on_voice_disconnect(&guild_id_owned, &conn);
                    }
                }));
        }
        // 💡 ステージVCは発言者への昇格を試みる
        // 💡 （失敗しても聴衆として参加は成功。再生時に
        // 💡 再試行し、だめなら明示エラーにする）
        if channel_type == 13 {
            if let Err(error) =
                self.ensure_stage_speaker(guild_id, &channel_id)
            {
                eprintln!(
                    "音声サイドカー: ステージVCで発言者になれませんでした: {}",
                    error
                );
            }
        }
        Ok(())
    }

    // 💡 ステージVCで発言者になる（suppress解除）。
    // 💡 権限不足・招待待ちは明示エラーにする
    fn ensure_stage_speaker(
        &self,
        guild_id: &str,
        channel_id: &str,
    ) -> Result<(), String> {
        let state = self.voice_state(guild_id);
        {
            let inner = state.inner.lock().unwrap();
            if inner.channel_type != 13 || inner.stage_speaker {
                return Ok(());
            }
        }
        let body = Value::object(vec![
            (
                "channel_id".to_string(),
                Value::Str(channel_id.to_string()),
            ),
            ("suppress".to_string(), Value::Bool(false)),
        ]);
        let rest = self.rest.lock().unwrap().clone_client();
        match rest.request(
            "PATCH",
            &format!("/guilds/{}/voice-states/@me", guild_id),
            Some(&body),
        ) {
            Ok(_) => {
                state.inner.lock().unwrap().stage_speaker = true;
                Ok(())
            }
            Err(error) => Err(format!(
                "ステージVCで発言者になれていません。\
                 モデレーターに発言者へ招待してもらうか、\
                 Botへステージ発言の権限を付けてください。（{}）",
                error
            )),
        }
    }

    // 💡 予期しない切断時の後片付け
    fn on_voice_disconnect(
        &self,
        guild_id: &str,
        conn: &Arc<VoiceConnection>,
    ) {
        let state = self.voice_state(guild_id);
        {
            let inner = state.inner.lock().unwrap();
            match &inner.conn {
                Some(current) if Arc::ptr_eq(current, conn) => {}
                _ => return,
            }
        }
        self.teardown_voice(guild_id, true);
        let _ = self.gateway.send_voice_state(guild_id, "", true);
    }

    // 💡 接続と再生・録音を破棄する（録音ファイルは残さない）
    fn teardown_voice(&self, guild_id: &str, clear_queue: bool) {
        let state = self.voice_state(guild_id);
        let (conn, current, cancel, queued, recording, video_cancel) = {
            let mut inner = state.inner.lock().unwrap();
            let conn = inner.conn.take();
            inner.channel_id = String::new();
            inner.channel_name = String::new();
            inner.channel_type = 0;
            inner.listening = false;
            inner.stage_speaker = false;
            let current = inner.current.take();
            inner.playing = false;
            inner.paused = false;
            let cancel = inner.play_cancel.take();
            let queued: Vec<Arc<VoiceTrack>> = if clear_queue {
                inner.queue.drain(..).collect()
            } else {
                Vec::new()
            };
            let recording = inner.recording.take();
            inner.streaming = false;
            inner.stream = String::new();
            let video_cancel = inner.video_cancel.take();
            (conn, current, cancel, queued, recording, video_cancel)
        };
        if let Some(cancel) = video_cancel {
            cancel.store(true, Ordering::SeqCst);
        }
        if let Some(cancel) = cancel {
            cancel.store(true, Ordering::SeqCst);
        }
        if let Some(track) = current {
            if track.cleanup {
                let _ = fs::remove_file(&track.path);
            }
        }
        for track in queued {
            if track.cleanup {
                let _ = fs::remove_file(&track.path);
            }
        }
        if let Some(recording) = recording {
            recording.abort();
            let _ = fs::remove_file(&recording.path);
        }
        if let Some(conn) = conn {
            conn.close();
        }
    }

    // 📌 VC退出（未参加でも成功する）
    fn leave_voice(&self, guild_id: &str) {
        self.teardown_voice(guild_id, true);
        let _ = self.gateway.send_voice_state(guild_id, "", true);
    }

    // 💡 再生キューへ積む（未参加・満杯・ステージ聴衆はエラー）
    fn enqueue_track(
        &self,
        guild_id: &str,
        track: Arc<VoiceTrack>,
    ) -> Result<(), String> {
        let state = self.voice_state(guild_id);
        let channel_id = {
            let inner = state.inner.lock().unwrap();
            let connected = inner
                .conn
                .as_ref()
                .map(|conn| conn.is_connected())
                .unwrap_or(false);
            if !connected {
                return Err(not_joined_message());
            }
            if inner.queue.len() >= VOICE_QUEUE_LIMIT {
                return Err(format!(
                    "再生キューがいっぱいです（{}件まで）。",
                    VOICE_QUEUE_LIMIT
                ));
            }
            inner.channel_id.clone()
        };
        // 💡 ステージVCでは発言者でないと音が届かない
        self.ensure_stage_speaker(guild_id, &channel_id)?;
        let start = {
            let mut inner = state.inner.lock().unwrap();
            if inner.current.is_none() {
                inner.current = Some(track.clone());
                true
            } else {
                inner.queue.push_back(track.clone());
                false
            }
        };
        if start {
            self.start_track(guild_id, track);
        }
        Ok(())
    }

    // 💡 再生を開始する（ffmpegでOpus化して送る）
    fn start_track(&self, guild_id: &str, track: Arc<VoiceTrack>) {
        let state = self.voice_state(guild_id);
        let cancel = Arc::new(AtomicBool::new(false));
        let conn = {
            let mut inner = state.inner.lock().unwrap();
            inner.play_cancel = Some(cancel.clone());
            inner.playing = true;
            inner.paused = false;
            inner.conn.clone()
        };
        let weak = self.self_weak();
        let guild_id_owned = guild_id.to_string();
        std::thread::spawn(move || {
            let result = match (weak.as_ref().and_then(|w| w.upgrade()), conn) {
                (Some(backend), Some(conn)) => backend
                    .stream_track_opus(
                        &cancel,
                        &guild_id_owned,
                        &conn,
                        &track,
                    ),
                _ => Err(not_joined_message()),
            };
            if let Some(backend) =
                weak.as_ref().and_then(|w| w.upgrade())
            {
                backend.track_finished(&guild_id_owned, &track, result);
            }
        });
    }

    // 💡 一時停止中かどうか
    fn is_paused(&self, guild_id: &str) -> bool {
        self.voice_state(guild_id)
            .inner
            .lock()
            .unwrap()
            .paused
    }

    // 💡 ffmpegで音声ファイルをOpusフレーム列へ変換して送る
    // 💡 出力はOgg Opus（48kHzステレオ・20msフレーム）
    fn stream_track_opus(
        &self,
        cancel: &Arc<AtomicBool>,
        guild_id: &str,
        conn: &Arc<VoiceConnection>,
        track: &Arc<VoiceTrack>,
    ) -> Result<(), String> {
        let mut command = std::process::Command::new("ffmpeg");
        command.args(["-v", "error", "-i"]).arg(&track.path).args([
            "-f",
            "ogg",
            "-c:a",
            "libopus",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-frame_duration",
            "20",
            "-application",
            "audio",
        ]);
        if (track.volume - 1.0).abs() > f64::EPSILON {
            command.args([
                "-af",
                &format!("volume={}", format_number(track.volume)),
            ]);
        }
        command
            .arg("pipe:1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        let mut child = command
            .spawn()
            .map_err(|error| error.to_string())?;
        let stdout = child.stdout.take().ok_or_else(|| {
            "音声の再生中にエラーが発生しました。\
             ffmpeg と音声ファイルを確認してください。"
                .to_string()
        })?;
        let result = (|| -> Result<(), String> {
            conn.set_speaking(true)?;
            let mut reader = OggPacketReader::new(io::BufReader::new(
                stdout,
            ));
            let mut start = Instant::now();
            let mut frame_index = 0u64;
            loop {
                if cancel.load(Ordering::SeqCst) {
                    return Err("cancelled".to_string());
                }
                let frame = match reader.read_opus() {
                    Ok(frame) => frame,
                    Err(_) if frame_index > 0 => break,
                    Err(_) => {
                        return Err(
                            "音声の再生中にエラーが発生しました。\
                             ffmpeg と音声ファイルを確認してください。"
                                .to_string(),
                        );
                    }
                };
                if frame.is_empty() {
                    continue;
                }
                // 💡 一時停止中は送信を止め、再開分だけ
                // 💡 開始時刻をずらす
                let paused_at = Instant::now();
                while self.is_paused(guild_id) {
                    if cancel.load(Ordering::SeqCst) {
                        return Err("cancelled".to_string());
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                start += paused_at.elapsed();
                // 💡 20ms刻みで送る（遅れたら追いつく）
                let target = start
                    + Duration::from_millis(
                        frame_index * VOICE_FRAME_MILLIS,
                    );
                if !sleep_until(cancel, target) {
                    return Err("cancelled".to_string());
                }
                conn.send_opus(&frame)?;
                frame_index += 1;
            }
            // 💡 終端は無音5フレームで補間を避ける
            for _ in 0..5 {
                let target = start
                    + Duration::from_millis(
                        frame_index * VOICE_FRAME_MILLIS,
                    );
                if !sleep_until(cancel, target) {
                    return Err("cancelled".to_string());
                }
                conn.send_opus(&VOICE_SILENCE_FRAME)?;
                frame_index += 1;
            }
            Ok(())
        })();
        let _ = conn.set_speaking(false);
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
        }
        let _ = child.wait();
        result
    }

    // 💡 再生終了（次を開始し、playback_endを出す）
    fn track_finished(
        &self,
        guild_id: &str,
        track: &Arc<VoiceTrack>,
        result: Result<(), String>,
    ) {
        let state = self.voice_state(guild_id);
        let next = {
            let mut inner = state.inner.lock().unwrap();
            match &inner.current {
                Some(current) if Arc::ptr_eq(current, track) => {}
                _ => {
                    // 💡 stop / leave で止めた分は終了イベントを
                    // 💡 出さない
                    if track.cleanup {
                        let _ = fs::remove_file(&track.path);
                    }
                    return;
                }
            }
            inner.current = None;
            inner.playing = false;
            inner.paused = false;
            inner.play_cancel = None;
            if let Err(error) = &result {
                if error != "cancelled" {
                    eprintln!("音声サイドカー: 音声再生: {}", error);
                }
            }
            if track.loop_playback && result.is_ok() {
                inner.queue.push_front(track.clone());
            } else if track.cleanup {
                let _ = fs::remove_file(&track.path);
            }
            let connected = inner
                .conn
                .as_ref()
                .map(|conn| conn.is_connected())
                .unwrap_or(false);
            if connected {
                let next = inner.queue.pop_front();
                if let Some(next) = &next {
                    inner.current = Some(next.clone());
                }
                next
            } else {
                None
            }
        };
        if let Some(next) = next {
            self.start_track(guild_id, next);
        }
        self.publish(vec![
            ("event", JVal::text("playback_end")),
            ("guild_id", JVal::Str(guild_id.to_string())),
            (
                "track",
                JVal::obj(vec![
                    ("title", JVal::Str(track.title.clone())),
                    ("kind", JVal::Str(track.kind.clone())),
                ]),
            ),
        ]);
    }

    // 📌 映像配信の開始（通常VCのカメラ映像）
    // 💡 ffmpegでH264 Annex B（30fps）へ変換し、アクセス
    // 💡 ユニット単位でRTP送信する。Go Live専用接続は対象外
    fn start_video(
        &self,
        guild_id: &str,
        source: &str,
        path: PathBuf,
        loop_playback: bool,
    ) -> Result<(), String> {
        let state = self.voice_state(guild_id);
        let (conn, channel_id, listening) = {
            let inner = state.inner.lock().unwrap();
            (
                inner.conn.clone(),
                inner.channel_id.clone(),
                inner.listening,
            )
        };
        let conn = match conn {
            Some(conn) if conn.is_connected() => conn,
            _ => return Err(not_joined_message()),
        };
        self.ensure_stage_speaker(guild_id, &channel_id)?;
        // 💡 先にop 12とop 4 self_videoで映像開始を通知する
        conn.set_video_streaming(true)?;
        if let Err(error) = self.gateway.send_voice_state_with_video(
            guild_id,
            &channel_id,
            !listening,
            true,
        ) {
            let _ = conn.set_video_streaming(false);
            return Err(error);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut inner = state.inner.lock().unwrap();
            if let Some(old) = inner.video_cancel.take() {
                old.store(true, Ordering::SeqCst);
            }
            inner.streaming = true;
            inner.stream = source.to_string();
            inner.video_cancel = Some(cancel.clone());
        }
        let weak = self.self_weak();
        let guild_id_owned = guild_id.to_string();
        std::thread::spawn(move || {
            let result =
                stream_video_h264(&cancel, &conn, &path, loop_playback);
            if let Some(backend) =
                weak.as_ref().and_then(|w| w.upgrade())
            {
                backend.video_finished(
                    &guild_id_owned,
                    &cancel,
                    result,
                );
            }
        });
        Ok(())
    }

    // 📌 映像配信の停止（未配信でも成功する）
    fn stop_video(&self, guild_id: &str) {
        let state = self.voice_state(guild_id);
        let (conn, channel_id, listening, cancel, was_streaming) = {
            let mut inner = state.inner.lock().unwrap();
            let was_streaming = inner.streaming;
            inner.streaming = false;
            inner.stream = String::new();
            (
                inner.conn.clone(),
                inner.channel_id.clone(),
                inner.listening,
                inner.video_cancel.take(),
                was_streaming,
            )
        };
        if let Some(cancel) = cancel {
            cancel.store(true, Ordering::SeqCst);
        }
        if was_streaming {
            if let Some(conn) = &conn {
                let _ = conn.set_video_streaming(false);
            }
            if !channel_id.is_empty() {
                let _ = self.gateway.send_voice_state_with_video(
                    guild_id,
                    &channel_id,
                    !listening,
                    false,
                );
            }
        }
    }

    // 💡 映像配信の自然終了・失敗時の後片付け
    fn video_finished(
        &self,
        guild_id: &str,
        cancel: &Arc<AtomicBool>,
        result: Result<(), String>,
    ) {
        let state = self.voice_state(guild_id);
        let current = {
            let inner = state.inner.lock().unwrap();
            inner
                .video_cancel
                .as_ref()
                .map(|current| Arc::ptr_eq(current, cancel))
                .unwrap_or(false)
        };
        if !current {
            return;
        }
        if let Err(error) = &result {
            if error != "cancelled" {
                eprintln!("音声サイドカー: 映像配信: {}", error);
            }
        }
        self.stop_video(guild_id);
    }

    // 📌 一時停止・再開・停止（未参加でも成功する）
    fn pause_playback(&self, guild_id: &str) {
        let state = self.voice_state(guild_id);
        let mut inner = state.inner.lock().unwrap();
        if inner.current.is_some() && inner.playing {
            inner.paused = true;
        }
    }

    fn resume_playback(&self, guild_id: &str) {
        self.voice_state(guild_id)
            .inner
            .lock()
            .unwrap()
            .paused = false;
    }

    fn stop_playback(&self, guild_id: &str) {
        let state = self.voice_state(guild_id);
        let (current, queued, cancel) = {
            let mut inner = state.inner.lock().unwrap();
            let current = inner.current.take();
            let queued: Vec<Arc<VoiceTrack>> =
                inner.queue.drain(..).collect();
            inner.playing = false;
            inner.paused = false;
            let cancel = inner.play_cancel.take();
            (current, queued, cancel)
        };
        if let Some(cancel) = cancel {
            cancel.store(true, Ordering::SeqCst);
        }
        if let Some(track) = current {
            if track.cleanup {
                let _ = fs::remove_file(&track.path);
            }
        }
        for track in queued {
            if track.cleanup {
                let _ = fs::remove_file(&track.path);
            }
        }
    }

    // 📌 録音開始
    fn start_recording(
        &self,
        request: &SidecarRequest,
        guild_name: &str,
    ) -> Result<(), String> {
        let guild_id = &request.guild_id;
        let state = self.voice_state(guild_id);
        let (conn, listening, channel_id, channel_name, already) = {
            let inner = state.inner.lock().unwrap();
            (
                inner.conn.clone(),
                inner.listening,
                inner.channel_id.clone(),
                inner.channel_name.clone(),
                inner.recording.is_some(),
            )
        };
        let conn = match conn {
            Some(conn) if conn.is_connected() => conn,
            _ => {
                return Err(
                    "まだVCに参加していません。先に join_voice \
                     listen で参加してください。"
                        .to_string(),
                );
            }
        };
        if !listening {
            return Err(
                "音声を受け取る参加になっていません。\
                 join_voice listen で参加してください。"
                    .to_string(),
            );
        }
        if already {
            return Err("すでに録音中です。".to_string());
        }
        let recordings = self.audio_base.join("recordings");
        fs::create_dir_all(&recordings).map_err(|_| {
            "録音の保存先 recordings を作れませんでした。\
             Botフォルダの書き込み権限を確認してください。"
                .to_string()
        })?;
        // 💡 同じ秒の再開でも前の録音を上書きしない
        let stamp = recording_stamp();
        let suffix = dave::crypto::random_bytes(4)
            .unwrap_or_else(|_| vec![0u8; 4]);
        let filename = format!(
            "recording-{}-{}-{}.wav",
            guild_id,
            stamp,
            suffix
                .iter()
                .map(|byte| format!("{:02x}", byte))
                .collect::<String>()
        );
        let recording = Arc::new(VoiceRecording::new(
            recordings.join(&filename),
            format!("recordings/{}", filename),
            channel_id,
            channel_name,
            request.options.clone(),
        ));
        recording.start_decoder()?;
        {
            let mut inner = state.inner.lock().unwrap();
            if inner.recording.is_some() {
                drop(inner);
                recording.abort();
                let _ = fs::remove_file(&recording.path);
                return Err("すでに録音中です。".to_string());
            }
            inner.recording = Some(recording.clone());
        }
        {
            let recording = recording.clone();
            *conn.on_frame.lock().unwrap() =
                Some(Arc::new(move |user_id, opus| {
                    recording.write_frame(&user_id, &opus);
                }));
        }
        // 💡 最大秒数で自動停止する
        let max_seconds = request
            .options
            .get("max_seconds")
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0) as u64;
        let max_seconds = if max_seconds == 0 {
            60
        } else {
            max_seconds
        };
        if let Some(weak) = self.self_weak() {
            let guild_id_owned = guild_id.to_string();
            let guild_name_owned = guild_name.to_string();
            let recording_weak = Arc::downgrade(&recording);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(max_seconds));
                if let (Some(backend), Some(recording)) =
                    (weak.upgrade(), recording_weak.upgrade())
                {
                    let state = backend.voice_state(&guild_id_owned);
                    let current = state
                        .inner
                        .lock()
                        .unwrap()
                        .recording
                        .clone();
                    let same = current
                        .as_ref()
                        .map(|current| {
                            Arc::ptr_eq(current, &recording)
                        })
                        .unwrap_or(false);
                    if same {
                        let _ = backend.stop_recording(
                            &guild_id_owned,
                            &guild_name_owned,
                            &JVal::obj(vec![]),
                        );
                    }
                }
            });
        }
        Ok(())
    }

    // 📌 録音停止（recordingレコードと文字起こしを返す）
    fn stop_recording(
        &self,
        guild_id: &str,
        guild_name: &str,
        stop_options: &JVal,
    ) -> Result<JVal, String> {
        let state = self.voice_state(guild_id);
        let (recording, conn) = {
            let mut inner = state.inner.lock().unwrap();
            (inner.recording.take(), inner.conn.clone())
        };
        let recording = match recording {
            Some(recording) => recording,
            None => return Err("録音中ではありません。".to_string()),
        };
        if let Some(conn) = &conn {
            *conn.on_frame.lock().unwrap() = None;
        }
        if let Err(error) = recording.finish() {
            eprintln!("録音ファイルの確定に失敗しました: {}", error);
        }
        // 💡 録音後は通常参加（self_deaf=true）へ戻す
        if let Some(conn) = &conn {
            if conn.is_connected()
                && self
                    .gateway
                    .send_voice_state(
                        guild_id,
                        &recording.channel_id,
                        true,
                    )
                    .is_ok()
            {
                state.inner.lock().unwrap().listening = false;
            }
        }
        let option_flag = |options: &JVal, key: &str| {
            options
                .get(key)
                .map(|value| value.truthy())
                .unwrap_or(false)
        };
        let transcribe = option_flag(stop_options, "transcribe")
            || option_flag(&recording.options, "transcribe");
        let keep = option_flag(stop_options, "keep_recording")
            || option_flag(&recording.options, "keep_recording");
        let size = fs::metadata(&recording.path)
            .map(|meta| meta.len() as i64)
            .unwrap_or(0);
        let frame_count = recording.max_speaker_frames();
        let duration = if frame_count > 0 {
            // 💡 実フレーム数から長さを出す（20ms刻み）
            frame_count as f64 * VOICE_FRAME_MILLIS as f64 / 1000.0
        } else {
            recording.started_at.elapsed().as_secs_f64()
        };
        let member_count =
            recording.inner.lock().unwrap().members.len();
        let channel = sidecar_channel_summary(
            &recording.channel_id,
            &recording.channel_name,
            "voice",
            Vec::new(),
        );
        let record = sidecar_recording_record(
            &recording.relative,
            size,
            duration,
            channel.clone(),
            guild_id,
            guild_name,
            member_count,
            transcribe,
            !keep,
        );
        let mut transcript: Option<JVal> = None;
        let mut failure: Option<String> = None;
        if transcribe {
            if !recording.path.is_file() {
                failure = Some(
                    "録音ファイルが見つかりませんでした。".to_string(),
                );
            } else {
                state.inner.lock().unwrap().transcribing = true;
                let language = recording
                    .options
                    .get("language")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                let result = SpeechToText::from_env(&self.environ)
                    .transcribe(&recording.path, &language, "");
                state.inner.lock().unwrap().transcribing = false;
                match result {
                    Ok(result) => {
                        let mut transcript_record =
                            sidecar_transcript_record(
                            &result.text,
                            &result.language,
                            result.duration_seconds,
                            guild_id,
                            guild_name,
                        );
                        transcript_record.set("channel", channel);
                        transcript_record
                            .set("recording", record.clone());
                        transcript = Some(transcript_record);
                    }
                    Err(error) => failure = Some(error),
                }
            }
        }
        if !keep {
            let _ = fs::remove_file(&recording.path);
        }
        // 💡 recording_end / transcription イベント
        self.publish(vec![
            ("event", JVal::text("recording_end")),
            ("guild_id", JVal::Str(guild_id.to_string())),
            (
                "channel_id",
                JVal::Str(recording.channel_id.clone()),
            ),
            ("recording", record.clone()),
        ]);
        if let Some(transcript) = transcript {
            self.publish(vec![
                ("event", JVal::text("transcription")),
                ("guild_id", JVal::Str(guild_id.to_string())),
                (
                    "channel_id",
                    JVal::Str(recording.channel_id.clone()),
                ),
                ("transcript", transcript),
            ]);
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(record),
        }
    }
}

// 💡 録音ファイル名の時刻部分（UTC、マイクロ秒まで）
fn recording_stamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let micros = now.subsec_micros();
    // 💡 civil-from-days（Howard Hinnantの方式）
    let days = secs.div_euclid(86400);
    let day_secs = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}{:02}{:02}{:02}{:02}{:02}{:06}",
        y,
        m,
        d,
        day_secs / 3600,
        (day_secs % 3600) / 60,
        day_secs % 60,
        micros
    )
}

// 💡 取消付きで指定時刻まで待つ（再生ペーシング用）
fn sleep_until(cancel: &Arc<AtomicBool>, target: Instant) -> bool {
    loop {
        if cancel.load(Ordering::SeqCst) {
            return false;
        }
        let now = Instant::now();
        if now >= target {
            return true;
        }
        std::thread::sleep(
            (target - now).min(Duration::from_millis(20)),
        );
    }
}

// 📌 Oggパケット読み取り（1ページ複数パケット対応）
// 💡 ffmpegのOgg出力は1ページに複数Opusパケットを含む
struct OggPacketReader<R: io::Read> {
    reader: io::BufReader<R>,
    queue: std::collections::VecDeque<Vec<u8>>,
    partial: Vec<u8>,
}

impl<R: io::Read> OggPacketReader<R> {
    fn new(reader: io::BufReader<R>) -> OggPacketReader<R> {
        OggPacketReader {
            reader,
            queue: std::collections::VecDeque::new(),
            partial: Vec::new(),
        }
    }

    // 💡 Opusパケットを1件読む（ヘッダは読み飛ばす）
    fn read_opus(&mut self) -> Result<Vec<u8>, String> {
        loop {
            let packet = self.read_packet()?;
            if packet.starts_with(b"OpusHead")
                || packet.starts_with(b"OpusTags")
            {
                continue;
            }
            return Ok(packet);
        }
    }

    // 💡 Oggパケットを1件読む（ページをまたぐ分はつなぐ）
    fn read_packet(&mut self) -> Result<Vec<u8>, String> {
        while self.queue.is_empty() {
            match self.read_page() {
                Ok(()) => {}
                Err(error) => {
                    if !self.partial.is_empty() {
                        return Ok(std::mem::take(&mut self.partial));
                    }
                    return Err(error);
                }
            }
        }
        Ok(self.queue.pop_front().unwrap_or_default())
    }

    // 💡 Oggページ1件を読み、パケットへ分ける
    fn read_page(&mut self) -> Result<(), String> {
        use io::Read;
        let mut header = vec![0u8; 27];
        self.reader
            .read_exact(&mut header)
            .map_err(|error| error.to_string())?;
        if &header[0..4] != b"OggS" {
            return Err("invalid ogg page".to_string());
        }
        let segments = header[26] as usize;
        let mut table = vec![0u8; segments];
        self.reader
            .read_exact(&mut table)
            .map_err(|error| error.to_string())?;
        for size in table {
            let mut data = vec![0u8; size as usize];
            self.reader
                .read_exact(&mut data)
                .map_err(|error| error.to_string())?;
            self.partial.extend_from_slice(&data);
            if size < 255 {
                self.queue
                    .push_back(std::mem::take(&mut self.partial));
            }
        }
        Ok(())
    }
}

// 💡 ffmpegで動画をH264 Annex Bへ変換して送る（30fps固定）
fn stream_video_h264(
    cancel: &Arc<AtomicBool>,
    conn: &Arc<VoiceConnection>,
    path: &Path,
    loop_playback: bool,
) -> Result<(), String> {
    let mut command = std::process::Command::new("ffmpeg");
    if loop_playback {
        command.args(["-stream_loop", "-1"]);
    }
    command
        .args(["-v", "error", "-re", "-i"])
        .arg(path)
        .args([
            "-an",
            "-vf",
            "fps=30,scale='min(1280,iw)':-2",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-tune",
            "zerolatency",
            "-pix_fmt",
            "yuv420p",
            "-g",
            "60",
            "-f",
            "h264",
            "pipe:1",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    let mut child =
        command.spawn().map_err(|error| error.to_string())?;
    let stdout = child.stdout.take().ok_or_else(|| {
        "映像配信中にエラーが発生しました。ffmpeg と動画ファイルを確認してください。"
            .to_string()
    })?;
    let result = (|| -> Result<(), String> {
        let mut reader =
            H264AccessUnitReader::new(io::BufReader::new(stdout));
        let start = Instant::now();
        let mut frame_index = 0u64;
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            let unit = match reader.read_access_unit() {
                Ok(unit) => unit,
                Err(_) if frame_index > 0 => break,
                Err(_) => {
                    return Err(
                        "映像配信中にエラーが発生しました。ffmpeg と動画ファイルを確認してください。"
                            .to_string(),
                    );
                }
            };
            if unit.is_empty() {
                break;
            }
            let target = start
                + Duration::from_millis(frame_index * 1000 / 30);
            if !sleep_until(cancel, target) {
                return Err("cancelled".to_string());
            }
            conn.send_h264_access_unit(&unit, 30)?;
            frame_index += 1;
        }
        Ok(())
    })();
    if cancel.load(Ordering::SeqCst) {
        let _ = child.kill();
    }
    let _ = child.wait();
    // 💡 loop時はffmpeg側で繰り返すため、ここでは戻らない
    result
}

// 📌 H264 Annex Bのアクセスユニット読み取り
// 💡 AUD（NAL型9）または次のVCL開始で区切る簡易分割。
// 💡 ffmpeg出力はAUD無しのため、SPS/PPS/SEI＋VCLを1件に束ねる
struct H264AccessUnitReader<R: io::Read> {
    reader: io::BufReader<R>,
    pending: Vec<u8>,
    eof: bool,
}

impl<R: io::Read> H264AccessUnitReader<R> {
    fn new(reader: io::BufReader<R>) -> H264AccessUnitReader<R> {
        H264AccessUnitReader {
            reader,
            pending: Vec::new(),
            eof: false,
        }
    }

    // 💡 アクセスユニットを1件読む（終端は空）
    fn read_access_unit(&mut self) -> Result<Vec<u8>, String> {
        loop {
            if let Some(unit) = self.take_access_unit(false) {
                return Ok(unit);
            }
            if self.eof {
                return Ok(self
                    .take_access_unit(true)
                    .unwrap_or_default());
            }
            use io::Read;
            let mut buffer = vec![0u8; 65536];
            match self.reader.read(&mut buffer) {
                Ok(0) => self.eof = true,
                Ok(count) => {
                    self.pending.extend_from_slice(&buffer[..count]);
                }
                Err(error) => return Err(error.to_string()),
            }
        }
    }

    // 💡 溜まった分から確定したアクセスユニットを取り出す
    fn take_access_unit(&mut self, flush: bool) -> Option<Vec<u8>> {
        let starts = annex_b_starts(&self.pending);
        if starts.len() < 2 {
            if flush && !self.pending.is_empty() {
                return Some(std::mem::take(&mut self.pending));
            }
            return None;
        }
        // 💡 2件目のVCL（型1/5）開始位置で切る
        let mut seen_vcl = false;
        for (start, prefix) in starts.iter().skip(1) {
            let nal_type = self
                .pending
                .get(start + prefix)
                .map(|byte| byte & 0x1f)
                .unwrap_or(0);
            if nal_type == 9 && seen_vcl {
                let unit: Vec<u8> =
                    self.pending.drain(..*start).collect();
                return Some(unit);
            }
            if matches!(nal_type, 1 | 5) {
                if seen_vcl {
                    // 💡 直前のSPS/PPS/SEIは次ユニット側へ残す
                    let mut cut = *start;
                    for (prev_start, prev_prefix) in starts.iter().rev()
                    {
                        if *prev_start >= *start {
                            continue;
                        }
                        let prev_type = self
                            .pending
                            .get(prev_start + prev_prefix)
                            .map(|byte| byte & 0x1f)
                            .unwrap_or(0);
                        if matches!(prev_type, 6..=8) {
                            cut = *prev_start;
                        } else {
                            break;
                        }
                    }
                    let unit: Vec<u8> =
                        self.pending.drain(..cut).collect();
                    return Some(unit);
                }
                seen_vcl = true;
            }
        }
        if flush && !self.pending.is_empty() {
            return Some(std::mem::take(&mut self.pending));
        }
        None
    }
}

// 💡 Annex B開始コードの位置一覧
fn annex_b_starts(data: &[u8]) -> Vec<(usize, usize)> {
    let mut starts = Vec::new();
    let mut index = 0usize;
    while index + 3 <= data.len() {
        if data[index..].starts_with(&[0, 0, 0, 1]) {
            starts.push((index, 4));
            index += 4;
        } else if data[index..].starts_with(&[0, 0, 1]) {
            starts.push((index, 3));
            index += 3;
        } else {
            index += 1;
        }
    }
    starts
}

// 💡 Ogg Opusヘッダページ（OpusHead＋OpusTags）
#[cfg(test)]
fn ogg_opus_header_page() -> Vec<u8> {
    ogg_opus_header_page_with_serial(1)
}

// 💡 話者ごとのserial付きOgg Opusヘッダページ（OpusHead＋OpusTags）
fn ogg_opus_header_page_with_serial(serial: u32) -> Vec<u8> {
    let mut head = b"OpusHead".to_vec();
    head.extend_from_slice(&[1, 2]); // 💡 版・チャンネル数
    head.extend_from_slice(&[0x38, 0x01]); // 💡 pre-skip 312
    head.extend_from_slice(&[0x80, 0xbb, 0x00, 0x00]); // 💡 48000
    head.extend_from_slice(&[0, 0, 0]); // 💡 gain・mapping
    let mut tags = b"OpusTags".to_vec();
    tags.extend_from_slice(&[0u8; 8]);
    let mut page = ogg_page(&head, serial, 0, 0, 0x02);
    page.extend_from_slice(&ogg_page(&tags, serial, 0, 1, 0));
    page
}

// 💡 Oggページ1件を組み立てる（CRC付き）
fn ogg_page(
    packet: &[u8],
    serial: u32,
    granule: u64,
    sequence: u32,
    flags: u8,
) -> Vec<u8> {
    let mut segments: Vec<u8> = Vec::new();
    let mut remaining = packet.len();
    while remaining >= 255 {
        segments.push(255);
        remaining -= 255;
    }
    segments.push(remaining as u8);
    let mut page =
        Vec::with_capacity(27 + segments.len() + packet.len());
    page.extend_from_slice(b"OggS");
    page.push(0);
    page.push(flags);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&serial.to_le_bytes());
    page.extend_from_slice(&sequence.to_le_bytes());
    page.extend_from_slice(&[0, 0, 0, 0]); // 💡 CRCは後で入れる
    page.push(segments.len() as u8);
    page.extend_from_slice(&segments);
    page.extend_from_slice(packet);
    let crc = ogg_crc(&page);
    page[22..26].copy_from_slice(&crc.to_le_bytes());
    page
}

// 💡 Ogg CRC32（多項式0x04C11DB7、初期値0）
fn ogg_crc(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for value in data {
        crc = (crc << 8) ^ ogg_crc_table_entry((crc >> 24) as u8 ^ value);
    }
    crc
}

fn ogg_crc_table_entry(index: u8) -> u32 {
    let mut value = (index as u32) << 24;
    for _ in 0..8 {
        if value & 0x80000000 != 0 {
            value = (value << 1) ^ 0x04c11db7;
        } else {
            value <<= 1;
        }
    }
    value
}

// 🧪 録音（話者別Ogg分離・PCMミックス・タイムアウト終了）の単体テスト
#[cfg(test)]
mod voice_recording_tests {
    use super::*;

    fn temp_recording_dir(tag: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "saba-voice-rec-{}-{}-{}",
            tag,
            std::process::id(),
            recording_stamp()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn ogg_opus_packets_for_test(freq_hz: u32) -> Vec<Vec<u8>> {
        let expr = format!(
            "sin(2*PI*{}*t)*0.25",
            freq_hz
        );
        let output = std::process::Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                &format!("aevalsrc={}:s=48000:c=stereo:d=0.4", expr),
                "-c:a",
                "libopus",
                "-b:a",
                "64k",
                "-frame_duration",
                "20",
                "-f",
                "ogg",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "ffmpeg encode failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        // 💡 OggページからOpusHead/OpusTagsを除いた音声パケットを取り出す
        let data = output.stdout;
        let mut packets = Vec::new();
        let mut pos = 0usize;
        while pos + 27 <= data.len() {
            if &data[pos..pos + 4] != b"OggS" {
                break;
            }
            let seg_count = data[pos + 26] as usize;
            let header_end = pos + 27 + seg_count;
            if header_end > data.len() {
                break;
            }
            let segs = &data[pos + 27..header_end];
            let mut body_pos = header_end;
            let mut current = Vec::new();
            for &seg in segs {
                current.extend_from_slice(
                    &data[body_pos..body_pos + seg as usize],
                );
                body_pos += seg as usize;
                if seg < 255 {
                    if !current.starts_with(b"OpusHead")
                        && !current.starts_with(b"OpusTags")
                        && !current.is_empty()
                    {
                        packets.push(current.clone());
                    }
                    current.clear();
                }
            }
            pos = body_pos;
        }
        assert!(!packets.is_empty());
        packets
    }

    #[test]
    fn recording_two_speakers_simultaneous_produces_valid_wav() {
        if require_ffmpeg().is_err() {
            return;
        }
        let dir = temp_recording_dir("multi");
        let wav_path = dir.join("recording-multi.wav");
        let rec = VoiceRecording::new(
            wav_path.clone(),
            "recordings/recording-multi.wav".to_string(),
            "1".to_string(),
            "vc".to_string(),
            JVal::obj(vec![]),
        );
        rec.start_decoder().unwrap();
        let spk_a = ogg_opus_packets_for_test(440);
        let spk_b = ogg_opus_packets_for_test(880);
        let count = spk_a.len().min(spk_b.len());
        // 💡 2話者のフレームを交互に同時投入する
        for i in 0..count {
            rec.write_frame("user-a", &spk_a[i]);
            rec.write_frame("user-b", &spk_b[i]);
        }
        assert_eq!(rec.total_frames(), count * 2);
        assert_eq!(rec.max_speaker_frames(), count);
        rec.finish().unwrap();
        // 💡 一時PCMファイルが残っていないこと
        let pcm_left: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    == Some("pcm")
            })
            .collect();
        assert!(pcm_left.is_empty());
        // 💡 出力WAVがffmpegでエラーなく読め、非無音サンプルを持つこと
        let probe = std::process::Command::new("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(&wav_path)
            .args(["-f", "null", "-"])
            .output()
            .unwrap();
        assert!(
            probe.status.success(),
            "ffmpeg decode error: {}",
            String::from_utf8_lossy(&probe.stderr)
        );
        assert!(
            probe.stderr.is_empty(),
            "unexpected ffmpeg stderr: {}",
            String::from_utf8_lossy(&probe.stderr)
        );
        let raw = fs::read(&wav_path).unwrap();
        assert!(raw.len() > 44);
        assert_eq!(&raw[0..4], b"RIFF");
        assert_eq!(&raw[8..12], b"WAVE");
        let peak = raw[44..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max()
            .unwrap_or(0);
        assert!(peak > 1000, "expected audible mixed signal, peak={}", peak);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn recording_single_speaker_and_empty_produce_valid_wav() {
        if require_ffmpeg().is_err() {
            return;
        }
        let dir = temp_recording_dir("single");
        // 💡 0話者でも有効な空WAVを作る
        let empty_path = dir.join("empty.wav");
        let empty = VoiceRecording::new(
            empty_path.clone(),
            "recordings/empty.wav".to_string(),
            "1".to_string(),
            "vc".to_string(),
            JVal::obj(vec![]),
        );
        empty.start_decoder().unwrap();
        empty.finish().unwrap();
        assert_eq!(fs::read(&empty_path).unwrap().len(), 44);
        // 💡 単一話者の互換パス
        let single_path = dir.join("single.wav");
        let single = VoiceRecording::new(
            single_path.clone(),
            "recordings/single.wav".to_string(),
            "1".to_string(),
            "vc".to_string(),
            JVal::obj(vec![]),
        );
        single.start_decoder().unwrap();
        for packet in ogg_opus_packets_for_test(440) {
            single.write_frame("user-a", &packet);
        }
        single.finish().unwrap();
        let raw = fs::read(&single_path).unwrap();
        assert!(raw.len() > 44);
        assert_eq!(&raw[0..4], b"RIFF");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stop_child_with_timeout_kills_stuck_process() {
        #[cfg(unix)]
        {
            let mut child = std::process::Command::new("sh")
                .args(["-c", "sleep 30"])
                .spawn()
                .unwrap();
            let started = Instant::now();
            let exited_cleanly = stop_child_with_timeout(
                &mut child,
                Duration::from_millis(120),
            );
            assert!(!exited_cleanly);
            assert!(started.elapsed() < Duration::from_secs(3));
            assert!(child.try_wait().unwrap().is_some());
        }
    }
}
