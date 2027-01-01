// 📌 読み上げ・文字起こしエンジン（Go単体版 cli_sidecar_engines.go の移植）
// 💡 エンジンは環境変数で差し替える。未設定なら日本語エラーで
// 💡 案内し、どこへも送らない。設定値・APIキーはログや
// 💡 エラーへ出さない

const TTS_MAX_AUDIO_BYTES: usize = 20 * 1024 * 1024;
const TTS_TIMEOUT_SECONDS: u64 = 120;
const STT_MAX_TEXT_BYTES: usize = 1024 * 1024;
const STT_MAX_AUDIO_BYTES: u64 = 25_000_000;
const ENGINE_USER_AGENT: &str = "SabaLang/0.39.4";

// 💡 環境変数を読む（無ければ空）
fn sidecar_env(
    environ: &HashMap<String, String>,
    name: &str,
) -> String {
    environ.get(name).cloned().unwrap_or_default()
}

// 📌 外部コマンド文字列を引数へ分ける
fn split_command(command: &str) -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        let mut parts = split_command_non_posix(command)?;
        for part in parts.iter_mut() {
            let chars: Vec<char> = part.chars().collect();
            if chars.len() >= 2
                && chars[0] == chars[chars.len() - 1]
                && (chars[0] == '"' || chars[0] == '\'')
            {
                *part =
                    chars[1..chars.len() - 1].iter().collect();
            }
        }
        Ok(parts)
    }
    #[cfg(not(windows))]
    {
        split_command_posix(command)
    }
}

// 💡 POSIX形式（shlex.split）の分割
fn split_command_posix(
    command: &str,
) -> Result<Vec<String>, String> {
    let runes: Vec<char> = command.chars().collect();
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut has_current = false;
    let mut index = 0;
    while index < runes.len() {
        let ch = runes[index];
        match ch {
            ' ' | '\t' | '\n' | '\r' => {
                if has_current {
                    parts.push(std::mem::take(&mut current));
                    has_current = false;
                }
                index += 1;
            }
            '\'' => {
                has_current = true;
                index += 1;
                let mut closed = false;
                while index < runes.len() {
                    if runes[index] == '\'' {
                        closed = true;
                        index += 1;
                        break;
                    }
                    current.push(runes[index]);
                    index += 1;
                }
                if !closed {
                    return Err("引用符が閉じていません".to_string());
                }
            }
            '"' => {
                has_current = true;
                index += 1;
                let mut closed = false;
                while index < runes.len() {
                    if runes[index] == '"' {
                        closed = true;
                        index += 1;
                        break;
                    }
                    if runes[index] == '\\'
                        && index + 1 < runes.len()
                        && matches!(
                            runes[index + 1],
                            '$' | '`' | '"' | '\\' | '\n'
                        )
                    {
                        index += 1;
                        if runes[index] != '\n' {
                            current.push(runes[index]);
                        }
                        index += 1;
                        continue;
                    }
                    current.push(runes[index]);
                    index += 1;
                }
                if !closed {
                    return Err("引用符が閉じていません".to_string());
                }
            }
            '\\' => {
                has_current = true;
                if index + 1 >= runes.len() {
                    return Err("引用符が閉じていません".to_string());
                }
                index += 1;
                if runes[index] != '\n' {
                    current.push(runes[index]);
                }
                index += 1;
            }
            _ => {
                has_current = true;
                current.push(ch);
                index += 1;
            }
        }
    }
    if has_current {
        parts.push(current);
    }
    Ok(parts)
}

// 💡 非POSIX形式（引用符を残したまま空白で分ける）
#[cfg(windows)]
fn split_command_non_posix(
    command: &str,
) -> Result<Vec<String>, String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut has_current = false;
    let mut quote: Option<char> = None;
    for ch in command.chars() {
        if let Some(active) = quote {
            current.push(ch);
            if ch == active {
                quote = None;
            }
        } else if ch == '\'' || ch == '"' {
            quote = Some(ch);
            has_current = true;
            current.push(ch);
        } else if matches!(ch, ' ' | '\t' | '\n' | '\r') {
            if has_current {
                parts.push(std::mem::take(&mut current));
                has_current = false;
            }
        } else {
            has_current = true;
            current.push(ch);
        }
    }
    if quote.is_some() {
        return Err("引用符が閉じていません".to_string());
    }
    if has_current {
        parts.push(current);
    }
    Ok(parts)
}

// 💡 コマンドを上限時間付きで実行する
// 💡 戻り値は (終了コード, 標準出力, 出力総量)
fn run_engine_command(
    argv: &[String],
    timeout: std::time::Duration,
    stdout_limit: usize,
) -> Result<(i32, Vec<u8>, usize), EngineCommandError> {
    let mut child = match process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdout(process::Stdio::piped())
        .stderr(process::Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(EngineCommandError::NotFound)
        }
        Err(_) => return Err(EngineCommandError::Failed(-1)),
    };
    let mut stdout = child.stdout.take();
    let reader = std::thread::spawn(move || {
        use io::Read;
        let mut kept: Vec<u8> = Vec::new();
        let mut total = 0usize;
        if let Some(mut pipe) = stdout.take() {
            let mut buf = [0u8; 8192];
            loop {
                match pipe.read(&mut buf) {
                    Ok(0) => break,
                    Ok(read) => {
                        total += read;
                        if kept.len() < stdout_limit {
                            let take =
                                (stdout_limit - kept.len()).min(read);
                            kept.extend_from_slice(&buf[..take]);
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        (kept, total)
    });
    let deadline = std::time::Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return Err(EngineCommandError::Timeout);
                }
                std::thread::sleep(
                    std::time::Duration::from_millis(20),
                );
            }
            Err(_) => {
                let _ = reader.join();
                return Err(EngineCommandError::Failed(-1));
            }
        }
    };
    let (kept, total) = reader.join().unwrap_or_default();
    Ok((status.code().unwrap_or(-1), kept, total))
}

// 💡 外部コマンドの失敗種別
enum EngineCommandError {
    Timeout,
    NotFound,
    Failed(i32),
}

// 📌 読み上げエンジン
struct TextToSpeech {
    url: String,
    command: String,
    default_speaker: i64,
}

impl TextToSpeech {
    // 💡 環境変数から作る
    fn from_env(environ: &HashMap<String, String>) -> TextToSpeech {
        let speaker = sidecar_env(environ, "SABA_TTS_SPEAKER")
            .trim()
            .parse::<i64>()
            .unwrap_or(1);
        TextToSpeech {
            url: sidecar_env(environ, "SABA_TTS_URL")
                .trim()
                .trim_end_matches('/')
                .to_string(),
            command: sidecar_env(environ, "SABA_TTS_COMMAND")
                .trim()
                .to_string(),
            default_speaker: speaker,
        }
    }

    // 💡 エンジンURLの検査（認証情報の埋め込みは受け付けない）
    fn parse_and_check_url(&self) -> Result<(String, u16), String> {
        let parsed = parse_engine_url(&self.url).ok_or_else(|| {
            "SABA_TTS_URL は http:// か https:// で始まる\
             エンジンの場所にしてください。"
                .to_string()
        })?;
        if parsed.userinfo {
            return Err(
                "SABA_TTS_URL へ認証情報を埋め込まないでください。"
                    .to_string(),
            );
        }
        if parsed.fragment {
            return Err(
                "SABA_TTS_URL に # 以降は書けません。".to_string(),
            );
        }
        let host = parsed.host.trim_end_matches('.').to_lowercase();
        if host == "metadata.google.internal" || host == "metadata" {
            return Err(
                "SABA_TTS_URL の送信先が許可されていません。"
                    .to_string(),
            );
        }
        Ok((host, parsed.port))
    }

    // 💡 エンジンURLの検査のみ実行する
    fn check_url(&self) -> Result<(), String> {
        self.parse_and_check_url().map(|_| ())
    }

    // 🔐 解決先IP検査付きHTTPクライアント（メタデータ・リンクローカル遮断）
    fn validated_agent(&self) -> Result<ureq::Agent, String> {
        let (host, port) = self.parse_and_check_url()?;
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(std::time::Duration::from_secs(
                TTS_TIMEOUT_SECONDS,
            )))
            .build();
        Ok(ureq::Agent::with_parts(
            config,
            ureq::unversioned::transport::DefaultConnector::default(),
            EngineResolver { host, port },
        ))
    }

    // 💡 エンジンへPOSTして本文を読む（上限付き）
    fn request_bytes(
        &self,
        endpoint: &str,
        data: &[u8],
        content_type: &str,
    ) -> Result<Vec<u8>, String> {
        let mut builder = self
            .validated_agent()?
            .post(endpoint)
            .header("Accept", "application/json, audio/wav")
            .header("User-Agent", ENGINE_USER_AGENT);
        if !content_type.is_empty() {
            builder = builder.header("Content-Type", content_type);
        }
        let mut response = builder.send(data).map_err(|error| {
            tts_request_error(&error.to_string())
        })?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit((TTS_MAX_AUDIO_BYTES + 1) as u64)
            .read_to_vec()
            .map_err(|error| tts_request_error(&error.to_string()))?;
        if !(200..300).contains(&status) {
            return Err(format!(
                "読み上げエンジンがエラーを返しました（HTTP {}）。\
                 話者IDと文章、SABA_TTS_URL を確認してください。",
                status
            ));
        }
        if body.len() > TTS_MAX_AUDIO_BYTES {
            return Err("読み上げ音声が大きすぎます。".to_string());
        }
        if body.is_empty() {
            return Err(
                "読み上げエンジンから音声が返りませんでした。"
                    .to_string(),
            );
        }
        Ok(body)
    }

    // 📌 話者一覧（VOICEVOX互換API）
    fn list_speakers(&self) -> Result<Vec<JVal>, String> {
        if !self.command.is_empty() && self.url.is_empty() {
            return Err(
                "話者一覧は VOICEVOX互換エンジン\
                 （SABA_TTS_URL）設定時だけ取得できます。\
                 外部コマンド方式では取得できません。"
                    .to_string(),
            );
        }
        if self.url.is_empty() {
            return Err(
                "読み上げエンジンが設定されていません。\
                 話者一覧を取得するには環境変数 SABA_TTS_URL\
                 （例: http://127.0.0.1:50021）を設定してください。"
                    .to_string(),
            );
        }
        self.check_url()?;
        let mut response = self
            .validated_agent()?
            .get(&format!("{}/speakers", self.url))
            .header("Accept", "application/json")
            .header("User-Agent", ENGINE_USER_AGENT)
            .call()
            .map_err(|error| tts_request_error(&error.to_string()))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit((TTS_MAX_AUDIO_BYTES + 1) as u64)
            .read_to_vec()
            .map_err(|error| tts_request_error(&error.to_string()))?;
        if !(200..300).contains(&status) {
            return Err(format!(
                "読み上げエンジンがエラーを返しました（HTTP {}）。\
                 話者IDと文章、SABA_TTS_URL を確認してください。",
                status
            ));
        }
        if body.len() > TTS_MAX_AUDIO_BYTES {
            return Err("話者一覧の応答が大きすぎます。".to_string());
        }
        let text = String::from_utf8(body).map_err(|_| {
            "読み上げエンジンの応答が正しくありません。".to_string()
        })?;
        let data = JParser::parse(&text).map_err(|_| {
            "読み上げエンジンの応答が正しくありません。".to_string()
        })?;
        normalize_speakers(&data)
    }

    // 📌 文章を音声ファイルへ合成し、そのパスを返す
    fn synthesize(
        &self,
        text: &str,
        speaker: Option<i64>,
        rate: f64,
    ) -> Result<PathBuf, String> {
        let chosen = speaker.unwrap_or(self.default_speaker);
        if !self.command.is_empty() {
            return self.synthesize_command(text, chosen, rate);
        }
        if !self.url.is_empty() {
            return self.synthesize_voicevox(text, chosen, rate);
        }
        Err(
            "読み上げエンジンが設定されていません。\
             VOICEVOX互換エンジンなら環境変数 SABA_TTS_URL\
             （例: http://127.0.0.1:50021）、外部コマンドなら\
             SABA_TTS_COMMAND を設定してください。"
                .to_string(),
        )
    }

    // 💡 VOICEVOX互換HTTPで合成する
    fn synthesize_voicevox(
        &self,
        text: &str,
        speaker: i64,
        rate: f64,
    ) -> Result<PathBuf, String> {
        self.check_url()?;
        let body = self.request_bytes(
            &format!(
                "{}/audio_query?text={}&speaker={}",
                self.url,
                engine_query_escape(text),
                speaker
            ),
            &[],
            "",
        )?;
        let text_body = String::from_utf8(body).map_err(|_| {
            "読み上げエンジンの応答が正しくありません。".to_string()
        })?;
        let mut audio_query =
            JParser::parse(&text_body).map_err(|_| {
                "読み上げエンジンの応答が正しくありません。"
                    .to_string()
            })?;
        if !matches!(audio_query, JVal::Object(_)) {
            return Err(
                "読み上げエンジンの応答が正しくありません。"
                    .to_string(),
            );
        }
        audio_query.set("speedScale", JVal::float(rate));
        let audio = self.request_bytes(
            &format!("{}/synthesis?speaker={}", self.url, speaker),
            // 💡 数値は正準表記（audio_queryの再送でも意味は同じ）
            audio_query.to_canonical_py_text().as_bytes(),
            "application/json",
        )?;
        write_tts_temp(&audio)
    }

    // 💡 外部コマンドで合成する（シェルを使わない）
    fn synthesize_command(
        &self,
        text: &str,
        speaker: i64,
        rate: f64,
    ) -> Result<PathBuf, String> {
        let argv = split_command(&self.command).map_err(|_| {
            "SABA_TTS_COMMAND の書き方が正しくありません。\
             引用符の対応を確認してください。"
                .to_string()
        })?;
        if argv.is_empty()
            || !argv.iter().any(|part| part.contains("{output}"))
        {
            return Err(
                "SABA_TTS_COMMAND には出力先の {output} が必要です\
                 （例: my-tts --text {text} --out {output}）。"
                    .to_string(),
            );
        }
        let output = tts_temp_path();
        fs::write(&output, []).map_err(|error| error.to_string())?;
        let command: Vec<String> = argv
            .iter()
            .map(|part| {
                part.replace("{text}", text)
                    .replace("{output}", &output.to_string_lossy())
                    .replace("{speaker}", &speaker.to_string())
                    .replace("{rate}", &format_number(rate))
            })
            .collect();
        let result = run_engine_command(
            &command,
            std::time::Duration::from_secs(TTS_TIMEOUT_SECONDS),
            0,
        );
        match result {
            Err(EngineCommandError::Timeout) => {
                let _ = fs::remove_file(&output);
                Err("読み上げコマンドが時間内に終わりませんでした。"
                    .to_string())
            }
            Err(EngineCommandError::NotFound) => {
                let _ = fs::remove_file(&output);
                Err(
                    "SABA_TTS_COMMAND のコマンドが見つかりません。\
                     パスを確認してください。"
                        .to_string(),
                )
            }
            Err(EngineCommandError::Failed(code)) => {
                let _ = fs::remove_file(&output);
                Err(format!(
                    "読み上げコマンドが失敗しました。終了コード: {}",
                    code
                ))
            }
            Ok((code, _, _)) => {
                let size = fs::metadata(&output)
                    .map(|info| info.len())
                    .unwrap_or(0);
                if code != 0 || size == 0 {
                    let _ = fs::remove_file(&output);
                    return Err(format!(
                        "読み上げコマンドが失敗しました。\
                         終了コード: {}",
                        code
                    ));
                }
                if size > TTS_MAX_AUDIO_BYTES as u64 {
                    let _ = fs::remove_file(&output);
                    return Err(
                        "読み上げ音声が大きすぎます。".to_string()
                    );
                }
                Ok(output)
            }
        }
    }
}

// 💡 エンジン通信の失敗を日本語エラーへ寄せる
fn tts_request_error(detail: &str) -> String {
    let lowered = detail.to_lowercase();
    if lowered.contains("timeout") || lowered.contains("timed out") {
        "読み上げエンジンの応答が時間内に返りませんでした。\
         文章を短くするか、時間をおいて再度お試しください。"
            .to_string()
    } else {
        "読み上げエンジンへ接続できませんでした。\
         エンジンが起動しているか、SABA_TTS_URL が\
         正しいか確認してください。"
            .to_string()
    }
}

// 💡 VOICEVOX互換 /speakers の応答を平らなリストへそろえる
fn normalize_speakers(data: &JVal) -> Result<Vec<JVal>, String> {
    let speakers = match data {
        JVal::List(items) => items,
        _ => {
            return Err(
                "読み上げエンジンの応答が正しくありません。"
                    .to_string(),
            )
        }
    };
    let mut result = Vec::new();
    for item in speakers.iter().take(200) {
        if !matches!(item, JVal::Object(_)) {
            continue;
        }
        let name = engine_text(item.get("name"));
        let uuid = engine_text(item.get("speaker_uuid"));
        let styles: Vec<JVal> = match item.get("styles") {
            Some(JVal::List(items)) => items.clone(),
            _ => Vec::new(),
        };
        if styles.is_empty() {
            result.push(JVal::obj(vec![
                ("name", JVal::Str(name)),
                ("id", JVal::int(-1)),
                ("style", JVal::text("")),
                ("speaker_uuid", JVal::Str(uuid)),
            ]));
            continue;
        }
        for style in styles.iter().take(100) {
            if !matches!(style, JVal::Object(_)) {
                continue;
            }
            let style_id = style
                .get("id")
                .and_then(|value| value.as_f64())
                .map(|number| number as i64)
                .unwrap_or(-1);
            result.push(JVal::obj(vec![
                ("name", JVal::Str(name.clone())),
                ("id", JVal::int(style_id)),
                (
                    "style",
                    JVal::Str(engine_text(style.get("name"))),
                ),
                ("speaker_uuid", JVal::Str(uuid.clone())),
            ]));
        }
    }
    Ok(result)
}

// 💡 エンジン応答の値を文字列として読む
fn engine_text(value: Option<&JVal>) -> String {
    match value {
        None | Some(JVal::Null) => String::new(),
        Some(JVal::Str(text)) => text.clone(),
        Some(other) => other.py_str(),
    }
}

// 💡 一時ファイルの場所
fn tts_temp_path() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    env::temp_dir().join(format!(
        "sabalang-tts-{}-{}.wav",
        process::id(),
        nanos
    ))
}

// 💡 合成音声を一時ファイルへ書く
fn write_tts_temp(audio: &[u8]) -> Result<PathBuf, String> {
    let path = tts_temp_path();
    fs::write(&path, audio).map_err(|error| error.to_string())?;
    Ok(path)
}

// 💡 クエリの逃がし（url.Values.Encode相当）
fn engine_query_escape(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'
            | b'.' | b'~' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

// 📌 文字起こし結果
struct SidecarTranscript {
    text: String,
    language: String,
    duration_seconds: f64,
}

// 📌 文字起こしエンジン
struct SpeechToText {
    url: String,
    command: String,
    model: String,
    api_key: String,
    format: String,
    timeout: f64,
}

impl SpeechToText {
    // 💡 環境変数から作る
    fn from_env(environ: &HashMap<String, String>) -> SpeechToText {
        let raw_timeout =
            sidecar_env(environ, "SABA_STT_TIMEOUT");
        let timeout = if raw_timeout.trim().is_empty() {
            120.0
        } else {
            raw_timeout.trim().parse::<f64>().unwrap_or(-1.0)
        };
        let model = sidecar_env(environ, "SABA_STT_MODEL");
        let model = if model.trim().is_empty() {
            "whisper-1".to_string()
        } else {
            model.trim().to_string()
        };
        SpeechToText {
            url: sidecar_env(environ, "SABA_STT_URL")
                .trim()
                .trim_end_matches('/')
                .to_string(),
            command: sidecar_env(environ, "SABA_STT_COMMAND")
                .trim()
                .to_string(),
            model,
            api_key: sidecar_env(environ, "SABA_STT_API_KEY"),
            format: sidecar_env(environ, "SABA_STT_FORMAT")
                .trim()
                .to_lowercase(),
            timeout,
        }
    }

    // 📌 音声ファイルを文字起こしする
    fn transcribe(
        &self,
        path: &Path,
        language: &str,
        prompt: &str,
    ) -> Result<SidecarTranscript, String> {
        let info = match fs::metadata(path) {
            Ok(info) if !info.is_dir() => info,
            _ => {
                return Err(
                    "文字起こしする音声ファイルが見つかりません。"
                        .to_string(),
                )
            }
        };
        if info.len() == 0 {
            return Err(
                "文字起こしする音声ファイルが空です。".to_string()
            );
        }
        if info.len() > STT_MAX_AUDIO_BYTES {
            return Err(format!(
                "文字起こしする音声ファイルが大きすぎます\
                 （{}バイトまで）。",
                STT_MAX_AUDIO_BYTES
            ));
        }
        let language = language.trim();
        if !language.is_empty() && !valid_stt_language(language) {
            return Err(
                "文字起こしの language は \"ja\" のような\
                 言語コードにしてください。"
                    .to_string(),
            );
        }
        if prompt.chars().count() > 2000 {
            return Err(
                "文字起こしの prompt は2000文字までにしてください。"
                    .to_string(),
            );
        }
        if self.timeout.is_nan()
            || self.timeout < 1.0
            || self.timeout > 600.0
        {
            return Err(
                "SABA_STT_TIMEOUT は1〜600秒の数値にしてください。"
                    .to_string(),
            );
        }
        if !self.command.is_empty() {
            let text = self.transcribe_command(path, language)?;
            return Ok(SidecarTranscript {
                text: truncate_chars(text.trim(), 8000),
                language: language.to_string(),
                duration_seconds: 0.0,
            });
        }
        if !self.url.is_empty() {
            let (text, found_language, duration) =
                self.transcribe_http(path, language, prompt)?;
            return Ok(SidecarTranscript {
                text: truncate_chars(text.trim(), 8000),
                language: if found_language.is_empty() {
                    language.to_string()
                } else {
                    found_language
                },
                duration_seconds: duration,
            });
        }
        Err(
            "文字起こしエンジンが設定されていません。\
             Whisper互換エンジンなら環境変数 SABA_STT_URL\
             （例: http://127.0.0.1:9000）、外部コマンドなら\
             SABA_STT_COMMAND を設定してください。"
                .to_string(),
        )
    }

    // 💡 外部コマンドで文字起こしする（シェルを使わない）
    fn transcribe_command(
        &self,
        path: &Path,
        language: &str,
    ) -> Result<String, String> {
        let argv = split_command(&self.command).map_err(|_| {
            "SABA_STT_COMMAND の書き方が正しくありません。\
             引用符の対応を確認してください。"
                .to_string()
        })?;
        if argv.is_empty()
            || !argv.iter().any(|part| part.contains("{input}"))
        {
            return Err(
                "SABA_STT_COMMAND には入力の {input} が必要です\
                 （例: my-stt --input {input} \
                 --language {language}）。"
                    .to_string(),
            );
        }
        let command: Vec<String> = argv
            .iter()
            .map(|part| {
                part.replace("{input}", &path.to_string_lossy())
                    .replace("{language}", language)
            })
            .collect();
        match run_engine_command(
            &command,
            std::time::Duration::from_secs_f64(self.timeout),
            STT_MAX_TEXT_BYTES + 1,
        ) {
            Err(EngineCommandError::Timeout) => Err(
                "文字起こしコマンドが時間内に終わりませんでした。"
                    .to_string(),
            ),
            Err(EngineCommandError::NotFound) => Err(
                "SABA_STT_COMMAND のコマンドが見つかりません。\
                 パスを確認してください。"
                    .to_string(),
            ),
            Err(EngineCommandError::Failed(code)) => Err(format!(
                "文字起こしコマンドが失敗しました。終了コード: {}",
                code
            )),
            Ok((code, stdout, total)) => {
                if code != 0 {
                    return Err(format!(
                        "文字起こしコマンドが失敗しました。\
                         終了コード: {}",
                        code
                    ));
                }
                if total > STT_MAX_TEXT_BYTES {
                    return Err(
                        "文字起こしの結果が大きすぎます。"
                            .to_string(),
                    );
                }
                Ok(String::from_utf8_lossy(&stdout).to_string())
            }
        }
    }

    // 💡 送信先URLと形式（openai / whisper）を決める
    fn endpoint(&self) -> Result<(String, &'static str), String> {
        if !self.format.is_empty()
            && self.format != "openai"
            && self.format != "whisper"
        {
            return Err(
                "SABA_STT_FORMAT は openai か whisper に\
                 してください（未指定は openai 互換）。"
                    .to_string(),
            );
        }
        if self.url.ends_with("/v1/audio/transcriptions") {
            return Ok((self.url.clone(), "openai"));
        }
        if self.url.ends_with("/inference") {
            return Ok((self.url.clone(), "whisper"));
        }
        if self.format == "whisper" {
            return Ok((format!("{}/inference", self.url), "whisper"));
        }
        Ok((
            format!("{}/v1/audio/transcriptions", self.url),
            "openai",
        ))
    }

    // 💡 Whisper互換HTTPで文字起こしする
    fn transcribe_http(
        &self,
        path: &Path,
        language: &str,
        prompt: &str,
    ) -> Result<(String, String, f64), String> {
        let (endpoint, style) = self.endpoint()?;
        let parsed = parse_engine_url(&endpoint).ok_or_else(|| {
            "SABA_STT_URL は http:// か https:// で始まる\
             エンジンの場所にしてください。"
                .to_string()
        })?;
        if parsed.userinfo {
            return Err(
                "SABA_STT_URL へ認証情報を埋め込まないでください。\
                 認証は SABA_STT_API_KEY で渡してください。"
                    .to_string(),
            );
        }
        if parsed.fragment {
            return Err(
                "SABA_STT_URL に # 以降は書けません。".to_string()
            );
        }
        let host = parsed.host.trim_end_matches('.').to_lowercase();
        if host == "metadata.google.internal" || host == "metadata" {
            return Err(
                "SABA_STT_URL の送信先が許可されていません。"
                    .to_string(),
            );
        }
        if self.model.chars().count() > 200
            || has_control_char(&self.model)
        {
            return Err(
                "SABA_STT_MODEL の書き方が正しくありません。"
                    .to_string(),
            );
        }
        if !self.api_key.is_empty()
            && has_control_char(&self.api_key)
        {
            return Err(
                "SABA_STT_API_KEY の書き方が正しくありません。"
                    .to_string(),
            );
        }
        let (body, content_type) =
            self.multipart(path, language, prompt, style)?;
        // 🔐 解決先IPを検査し、メタデータ・リンクローカルを止める
        let resolver = EngineResolver {
            host: host.clone(),
            port: parsed.port,
        };
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(
                std::time::Duration::from_secs_f64(self.timeout),
            ))
            .build();
        let agent = ureq::Agent::with_parts(
            config,
            ureq::unversioned::transport::DefaultConnector::default(),
            resolver,
        );
        let mut builder = agent
            .post(&endpoint)
            .header("Connection", "close")
            .header("Content-Type", &content_type)
            .header("Accept", "application/json")
            .header("User-Agent", ENGINE_USER_AGENT);
        if !self.api_key.is_empty() {
            builder = builder.header(
                "Authorization",
                &format!("Bearer {}", self.api_key),
            );
        }
        let mut response = builder.send(&body[..]).map_err(|error| {
            let detail = error.to_string().to_lowercase();
            if detail.contains("timeout")
                || detail.contains("timed out")
            {
                "文字起こしがタイムアウトしました。\
                 SABA_STT_TIMEOUT を上げるか、短い音声で\
                 試してください。"
                    .to_string()
            } else if detail.contains("hostnotfound")
                || detail.contains("host not found")
            {
                "文字起こしエンジンの場所を解決できませんでした。\
                 SABA_STT_URL を確認してください。"
                    .to_string()
            } else {
                "文字起こしエンジンへ接続できませんでした。\
                 エンジンが起動しているか、SABA_STT_URL が\
                 正しいか確認してください。"
                    .to_string()
            }
        })?;
        let status = response.status().as_u16();
        let raw = response
            .body_mut()
            .with_config()
            .limit((STT_MAX_TEXT_BYTES + 1) as u64)
            .read_to_vec()
            .map_err(|_| {
                "文字起こしエンジンへ接続できませんでした。\
                 エンジンが起動しているか、SABA_STT_URL が\
                 正しいか確認してください。"
                    .to_string()
            })?;
        if raw.len() > STT_MAX_TEXT_BYTES {
            return Err("文字起こしの結果が大きすぎます。".to_string());
        }
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            return Err(
                "文字起こしエンジンがリダイレクトを返しました。\
                 SABA_STT_URL を転送先ではなくエンジン自体の\
                 場所にしてください。"
                    .to_string(),
            );
        }
        if !(200..300).contains(&status) {
            return Err(format!(
                "文字起こしエンジンがエラーを返しました\
                 （status {}）。エンジンの状態と \
                 SABA_STT_URL / SABA_STT_MODEL / \
                 SABA_STT_FORMAT を確認してください。",
                status
            ));
        }
        Ok(parse_stt_response(&raw))
    }

    // 💡 multipart本文を組み立てる
    fn multipart(
        &self,
        path: &Path,
        language: &str,
        prompt: &str,
        style: &str,
    ) -> Result<(Vec<u8>, String), String> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let boundary = format!(
            "sabalang-{:032x}",
            nanos ^ (process::id() as u128) << 64
        );
        let mut body: Vec<u8> = Vec::new();
        let field = |body: &mut Vec<u8>, name: &str, value: &str| {
            body.extend_from_slice(
                format!(
                    "--{}\r\nContent-Disposition: form-data; \
                     name=\"{}\"\r\n\r\n{}\r\n",
                    boundary, name, value
                )
                .as_bytes(),
            );
        };
        if style == "openai" {
            field(&mut body, "model", &self.model);
        }
        if !language.is_empty() {
            field(&mut body, "language", language);
        }
        if !prompt.is_empty() {
            field(&mut body, "prompt", prompt);
        }
        field(&mut body, "response_format", "json");
        let filename = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default()
            .replace(['"', '\r', '\n', '\\', '/'], "_");
        let filename = if filename.is_empty() {
            "audio.wav".to_string()
        } else {
            filename
        };
        let ext = path
            .extension()
            .map(|ext| {
                format!(".{}", ext.to_string_lossy().to_lowercase())
            })
            .unwrap_or_default();
        let audio_type = match ext.as_str() {
            ".wav" => "audio/wav",
            ".mp3" => "audio/mpeg",
            ".ogg" => "audio/ogg",
            ".opus" => "audio/opus",
            ".m4a" => "audio/mp4",
            ".flac" => "audio/flac",
            ".webm" => "audio/webm",
            _ => "application/octet-stream",
        };
        let audio = fs::read(path).map_err(|_| {
            "文字起こしする音声ファイルが見つかりません。".to_string()
        })?;
        body.extend_from_slice(
            format!(
                "--{}\r\nContent-Disposition: form-data; \
                 name=\"file\"; filename=\"{}\"\r\n\
                 Content-Type: {}\r\n\r\n",
                boundary, filename, audio_type
            )
            .as_bytes(),
        );
        body.extend_from_slice(&audio);
        body.extend_from_slice(
            format!("\r\n--{}--\r\n", boundary).as_bytes(),
        );
        Ok((
            body,
            format!("multipart/form-data; boundary={}", boundary),
        ))
    }
}

// 💡 言語コードの形
fn valid_stt_language(text: &str) -> bool {
    let (head, tail) = match text.split_once('-') {
        Some((head, tail)) => (head, Some(tail)),
        None => (text, None),
    };
    if !(2..=3).contains(&head.len())
        || !head.chars().all(|ch| ch.is_ascii_alphabetic())
    {
        return false;
    }
    match tail {
        None => true,
        Some(tail) => {
            (2..=8).contains(&tail.len())
                && tail.chars().all(|ch| ch.is_ascii_alphanumeric())
        }
    }
}

// 💡 制御文字を含むかどうか
fn has_control_char(text: &str) -> bool {
    text.chars().any(|ch| (ch as u32) < 0x20)
}

// 💡 文字数で切り詰める
fn truncate_chars(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

// 💡 エンジンURLの分解
struct EngineUrl {
    host: String,
    port: u16,
    userinfo: bool,
    fragment: bool,
}

fn parse_engine_url(url: &str) -> Option<EngineUrl> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.is_empty() {
        return None;
    }
    let userinfo = authority.contains('@');
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let (host, port) = if let Some(stripped) =
        host_port.strip_prefix('[')
    {
        let (host, tail) = stripped.split_once(']')?;
        let port = match tail.strip_prefix(':') {
            Some(text) => text.parse::<u16>().ok()?,
            None => {
                if scheme == "https" {
                    443
                } else {
                    80
                }
            }
        };
        (host.to_string(), port)
    } else if let Some((host, text)) = host_port.rsplit_once(':') {
        (host.to_string(), text.parse::<u16>().ok()?)
    } else {
        (
            host_port.to_string(),
            if scheme == "https" { 443 } else { 80 },
        )
    };
    if host.is_empty() {
        return None;
    }
    Some(EngineUrl {
        host,
        port,
        userinfo,
        fragment: url.contains('#'),
    })
}

// 🔐 解決先IPを検査するリゾルバ（メタデータ・リンクローカル禁止）
#[derive(Debug)]
struct EngineResolver {
    host: String,
    port: u16,
}

impl ureq::unversioned::resolver::Resolver for EngineResolver {
    fn resolve(
        &self,
        _uri: &ureq::http::Uri,
        _config: &ureq::config::Config,
        _timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<
        ureq::unversioned::resolver::ResolvedSocketAddrs,
        ureq::Error,
    > {
        use std::net::ToSocketAddrs;
        let addrs: Vec<std::net::SocketAddr> =
            (self.host.as_str(), self.port)
                .to_socket_addrs()
                .map_err(|_| ureq::Error::HostNotFound)?
                .collect();
        if addrs.is_empty() {
            return Err(ureq::Error::HostNotFound);
        }
        let mut seen: Vec<std::net::IpAddr> = Vec::new();
        for addr in &addrs {
            let ip = addr.ip();
            if seen.contains(&ip) {
                continue;
            }
            seen.push(ip);
            let blocked = match ip {
                std::net::IpAddr::V4(v4) => {
                    v4.is_link_local()
                        || v4.is_unspecified()
                        || v4.is_multicast()
                        || ip.to_string() == "169.254.169.254"
                        || ip.to_string() == "100.100.100.200"
                }
                std::net::IpAddr::V6(v6) => {
                    (v6.segments()[0] & 0xffc0) == 0xfe80
                        || (v6.segments()[0] & 0xff00) == 0xff00
                        || v6.is_unspecified()
                        || v6.is_multicast()
                        || ip.to_string() == "fd00:ec2::254"
                }
            };
            if blocked {
                return Err(ureq::Error::HostNotFound);
            }
        }
        let mut result = self.empty();
        for addr in addrs.into_iter().take(16) {
            result.push(addr);
        }
        Ok(result)
    }
}

// 💡 応答から (文章, 言語, 秒数) を取り出す
fn parse_stt_response(raw: &[u8]) -> (String, String, f64) {
    let text = String::from_utf8_lossy(raw).to_string();
    let decoded = match JParser::parse(&text) {
        Ok(value) => value,
        Err(_) => return (text, String::new(), 0.0),
    };
    if !matches!(decoded, JVal::Object(_)) {
        return (String::new(), String::new(), 0.0);
    }
    let mut transcript = engine_text(decoded.get("text"));
    if transcript.trim().is_empty() {
        if let Some(JVal::List(segments)) = decoded.get("segments") {
            let mut joined = String::new();
            for segment in segments {
                if matches!(segment, JVal::Object(_)) {
                    joined.push_str(&engine_text(segment.get("text")));
                }
            }
            transcript = joined;
        }
    }
    let language = engine_text(decoded.get("language"));
    let duration = decoded
        .get("duration")
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
        .max(0.0);
    (transcript, language, duration)
}

// 🧪 外部音声エンジンのURL検証・IP制限テスト
#[cfg(test)]
mod sidecar_engine_tests {
    use super::*;

    #[test]
    fn tts_url_validation_and_metadata_blocking() {
        let tts = |url: &str| TextToSpeech {
            url: url.to_string(),
            command: String::new(),
            default_speaker: 1,
        };
        // 🔐 userinfo・fragment・メタデータホストは事前に拒否
        assert!(tts("http://user:pass@127.0.0.1:50021").check_url().is_err());
        assert!(tts("http://127.0.0.1:50021#frag").check_url().is_err());
        assert!(tts("http://metadata.google.internal").check_url().is_err());
        assert!(tts("http://metadata/computeMetadata").check_url().is_err());
        assert!(tts("ftp://127.0.0.1:50021").check_url().is_err());
        // 🔐 メタデータIP（169.254.169.254）はEngineResolverで解決失敗
        assert!(tts("http://169.254.169.254/latest/meta-data")
            .list_speakers()
            .is_err());
        // 💡 ローカルループバック（127.0.0.1）は許可される
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            use io::{Read, Write};
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let body = r#"[{"name":"Test","styles":[{"id":1,"name":"Normal"}]}]"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });
        let speakers = tts(&format!("http://{}", addr))
            .list_speakers()
            .unwrap();
        assert_eq!(speakers.len(), 1);
        let _ = handle.join();
    }
}
