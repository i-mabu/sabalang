// 📌 音声サイドカー（Go単体版 cli_sidecar.go の転送層の移植）
// 💡 localhost限定・ベアラートークン必須のHTTPで、Python版
// 💡 サイドカーと同じ要求を受け付ける。VC参加・再生・読み上げ・
// 💡 録音・文字起こしは cli_sidecar_voice.rs（本体Gateway・
// 💡 音声Gateway v8・UDP/RTP・転送暗号化・DAVE配線）と
// 💡 cli_sidecar_voice_manager.rs（状態・再生キュー・録音）が
// 💡 担い、DAVE必須の通話へも参加できる。実Discord検証は未実施

const SIDECAR_MAX_BODY: usize = 65536;
const SIDECAR_EXECUTE_TIMEOUT: u64 = 660;

// 📌 正規化済みの要求
#[derive(Debug)]
struct SidecarRequest {
    name: String,
    guild_id: String,
    channel_id: JVal,
    args: Vec<JVal>,
    options: JVal,
}

// 💡 要求の値の文字列化（Go版 sidecarValueText）
fn sidecar_value_text(value: &JVal) -> String {
    match value {
        JVal::Null => "None".to_string(),
        JVal::Bool(true) => "True".to_string(),
        JVal::Bool(false) => "False".to_string(),
        JVal::Str(text) => text.clone(),
        JVal::Num(text) => match text.parse::<f64>() {
            Ok(number)
                if number.fract() == 0.0
                    && number.abs() < 9.3e18 =>
            {
                format!("{}", number as i64)
            }
            _ => value.py_str(),
        },
        _ => value.py_str(),
    }
}

// 💡 DiscordのID（数字だけ）かどうか
fn is_snowflake(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 25
        && text.chars().all(|ch| ch.is_ascii_digit())
}

// 💡 正規化用の合成bot宣言
fn sidecar_bot(recording_enabled: bool) -> Value {
    Value::object(vec![
        (
            "intents".to_string(),
            Value::list(vec![Value::Str(
                "guild_voice_states".to_string(),
            )]),
        ),
        (
            "voice_recording".to_string(),
            Value::Bool(recording_enabled),
        ),
        ("speech_max_chars".to_string(), Value::Num(2000.0)),
        (
            "speech_on_exceed".to_string(),
            Value::Str("error".to_string()),
        ),
    ])
}

// 📌 要求を検査し、正規化する
fn validate_sidecar_request(
    payload: &JVal,
    recording_enabled: bool,
    allowed_guilds: &std::collections::HashSet<String>,
) -> Result<SidecarRequest, String> {
    let entries = match payload {
        JVal::Object(entries) => entries,
        _ => return Err("要求はJSONオブジェクトにしてください。".to_string()),
    };
    for (key, _) in entries {
        if !matches!(
            key.as_str(),
            "name" | "guild_id" | "channel_id" | "args" | "options"
        ) {
            return Err(format!(
                "要求の {} は使えません。使えるのは name、\
                 guild_id、channel_id、args、options です。",
                key
            ));
        }
    }
    let mut allowed: Vec<&str> = Vec::new();
    allowed.extend_from_slice(&VOICE_ACTIONS);
    allowed.extend_from_slice(&VOICE_BUILTINS);
    allowed.push("voice_status");
    let name_value = payload.get("name").cloned().unwrap_or(JVal::Null);
    let name = match &name_value {
        JVal::Str(text) => text.clone(),
        _ => String::new(),
    };
    if !allowed.contains(&name.as_str()) {
        return Err(format!(
            "音声サイドカーで使えない操作です: {}。使えるのは {} です。",
            sidecar_value_text(&name_value),
            allowed.join("、")
        ));
    }
    let args = match payload.get("args") {
        None => Vec::new(),
        Some(JVal::List(items)) => items.clone(),
        Some(_) => return Err("args は配列にしてください。".to_string()),
    };
    let options = match payload.get("options") {
        None => JVal::obj(vec![]),
        Some(value @ JVal::Object(_)) => value.clone(),
        Some(_) => {
            return Err(
                "options はオブジェクトにしてください。".to_string()
            )
        }
    };
    let channel_id = payload
        .get("channel_id")
        .cloned()
        .unwrap_or(JVal::Null);
    if name == "tts_speakers" {
        if !args.is_empty()
            || !matches!(&options, JVal::Object(items) if items.is_empty())
        {
            return Err(
                "tts_speakers には引数や options は書けません。"
                    .to_string(),
            );
        }
        return Ok(SidecarRequest {
            name,
            guild_id: String::new(),
            channel_id: JVal::Null,
            args: Vec::new(),
            options: JVal::obj(vec![]),
        });
    }
    let guild_value = payload
        .get("guild_id")
        .cloned()
        .unwrap_or(JVal::Null);
    let guild_id = match &guild_value {
        JVal::Str(text) => text.clone(),
        _ => String::new(),
    };
    if !is_snowflake(&guild_id) {
        return Err(
            "guild_id はDiscordのサーバーID（数字）にしてください。"
                .to_string(),
        );
    }
    if !allowed_guilds.is_empty()
        && !allowed_guilds.contains(&guild_id)
    {
        return Err(
            "このサーバーでは音声サイドカーを使えません。".to_string()
        );
    }
    if name == "voice_status" {
        if !args.is_empty()
            || !matches!(&options, JVal::Object(items) if items.is_empty())
        {
            return Err(
                "voice_status には引数や options は書けません。"
                    .to_string(),
            );
        }
        return Ok(SidecarRequest {
            name,
            guild_id,
            channel_id: JVal::Null,
            args: Vec::new(),
            options: JVal::obj(vec![]),
        });
    }
    if VOICE_BUILTINS.contains(&name.as_str()) {
        if name == "delete_recording" && !recording_enabled {
            return Err(recording_disabled_message());
        }
        let bot = sidecar_bot(
            recording_enabled || name == "transcribe_file",
        );
        let values: Vec<Value> =
            args.iter().map(|item| item.to_value()).collect();
        let normalized = normalize_voice_builtin(
            &bot,
            &name,
            &values,
            0,
        )
        .map_err(|flow| flow_message(&flow))?;
        return Ok(SidecarRequest {
            name,
            guild_id,
            channel_id: JVal::Null,
            args: normalized
                .iter()
                .map(JVal::from_value)
                .collect(),
            options: JVal::obj(vec![]),
        });
    }
    // 💡 音声アクションは VM の正規化へ通す
    let bot = sidecar_bot(recording_enabled);
    let mut option_entries: Vec<(String, JVal)> = match &options {
        JVal::Object(items) => items.clone(),
        _ => Vec::new(),
    };
    for (key, value) in option_entries.iter_mut() {
        if matches!(
            key.as_str(),
            "listen" | "loop" | "transcribe" | "keep_recording"
        ) {
            *value = JVal::Bool(value.truthy());
        }
    }
    let mut notice_channel = Value::Null;
    match name.as_str() {
        "join_voice" => {
            let channel_text = match &channel_id {
                JVal::Str(text) => text.clone(),
                _ => String::new(),
            };
            if !is_snowflake(&channel_text) {
                return Err(
                    "channel_id はDiscordのボイスチャンネルID\
                     （数字）にしてください。"
                        .to_string(),
                );
            }
            let listen = option_entries
                .iter()
                .any(|(key, value)| {
                    key == "listen" && value.truthy()
                });
            if listen && !recording_enabled {
                return Err(recording_disabled_message());
            }
            if args.len() != 1
                || args[0].as_str() != Some(channel_text.as_str())
            {
                return Err(
                    "join_voice の args は [channel_id] に                     してください。"
                        .to_string(),
                );
            }
            notice_channel = Value::object(vec![
                ("id".to_string(), Value::Str(channel_text)),
                ("name".to_string(), Value::Str(String::new())),
                (
                    "type".to_string(),
                    Value::Str("voice".to_string()),
                ),
                ("members".to_string(), Value::list(Vec::new())),
            ]);
        }
        "start_recording" => {
            if !recording_enabled {
                return Err(recording_disabled_message());
            }
            if option_entries
                .iter()
                .any(|(key, _)| key == "notice_channel")
            {
                return Err(
                    "start_recording の options に notice_channel \
                     は書けません。使えるのは consent_notice、\
                     notice_channel_id、max_seconds、language、\
                     transcribe、keep_recording です。"
                        .to_string(),
                );
            }
            for (key, _) in option_entries.iter_mut() {
                if key == "notice_channel_id" {
                    *key = "notice_channel".to_string();
                }
            }
        }
        _ => {
            if channel_id != JVal::Null {
                return Err(format!(
                    "{} の channel_id は null にしてください。",
                    name
                ));
            }
        }
    }
    let mut values: Vec<Value> =
        args.iter().map(|item| item.to_value()).collect();
    if name == "join_voice" {
        // 💡 正規化はチャンネルオブジェクトを受ける
        values = vec![notice_channel.clone()];
    }
    let options_value =
        JVal::Object(option_entries).to_value();
    let records = normalize_voice_action(
        &bot,
        &name,
        &guild_id,
        &values,
        &options_value,
        &notice_channel,
        0,
        None,
        0,
    )
    .map_err(|flow| flow_message(&flow))?;
    let mut record: Option<Value> = None;
    for (candidate, _) in records {
        if str_field(&candidate, "kind") == "action" {
            record = Some(candidate);
        }
    }
    let record = record.unwrap_or(Value::empty_object());
    let normalized_args = match record.get("args") {
        Some(Value::List(items)) => {
            items.borrow().iter().map(JVal::from_value).collect()
        }
        _ => Vec::new(),
    };
    let normalized_options = match record.get("options") {
        Some(value) => JVal::from_value(&value),
        None => JVal::obj(vec![]),
    };
    let normalized_channel = match record.get("channel_id") {
        Some(value) => JVal::from_value(&value),
        None => JVal::Null,
    };
    if name == "start_recording" {
        let notice = normalized_options
            .get("notice_channel_id")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string();
        if !is_snowflake(&notice) {
            return Err(
                "notice_channel_id はDiscordのテキストチャンネルID\
                 （数字）にしてください。"
                    .to_string(),
            );
        }
    }
    Ok(SidecarRequest {
        name,
        guild_id,
        channel_id: normalized_channel,
        args: normalized_args,
        options: normalized_options,
    })
}

// 💡 録音無効の案内
fn recording_disabled_message() -> String {
    "録音は音声サイドカー側で有効化されていません。\
     SABA_VOICE_RECORDING_ENABLED=1 を設定してください。"
        .to_string()
}

// 📌 イベントの保持と配信
struct SidecarEvents {
    state: std::sync::Mutex<(Vec<JVal>, i64)>,
    changed: std::sync::Condvar,
}

impl SidecarEvents {
    // 💡 空の保持場所
    fn new() -> SidecarEvents {
        SidecarEvents {
            state: std::sync::Mutex::new((Vec::new(), 1)),
            changed: std::sync::Condvar::new(),
        }
    }

    // 💡 イベントを積む（最大100件）
    fn push(&self, fields: Vec<(&str, JVal)>) {
        let mut guard = self.state.lock().unwrap();
        let seq = guard.1;
        guard.1 += 1;
        let mut entries = vec![("seq".to_string(), JVal::int(seq))];
        for (key, value) in fields {
            entries.push((key.to_string(), value));
        }
        guard.0.push(JVal::Object(entries));
        if guard.0.len() > 100 {
            let drop = guard.0.len() - 100;
            guard.0.drain(0..drop);
        }
        self.changed.notify_all();
    }

    // 💡 since より後のイベントを待って返す
    fn wait(&self, since: i64, wait_seconds: f64) -> JVal {
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_secs_f64(
                wait_seconds.clamp(0.0, 25.0),
            );
        let mut guard = self.state.lock().unwrap();
        loop {
            let events: Vec<JVal> = guard
                .0
                .iter()
                .filter(|event| {
                    event
                        .get("seq")
                        .and_then(|value| value.as_f64())
                        .map(|seq| seq as i64 > since)
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
            if !events.is_empty() {
                let next = events
                    .last()
                    .and_then(|event| event.get("seq"))
                    .and_then(|value| value.as_f64())
                    .map(|seq| seq as i64)
                    .unwrap_or(since);
                let oldest = guard
                    .0
                    .first()
                    .and_then(|event| event.get("seq"))
                    .and_then(|value| value.as_f64())
                    .map(|seq| seq as i64)
                    .unwrap_or(0);
                let gap = since != 0 && oldest > since + 1;
                return JVal::obj(vec![
                    ("ok", JVal::Bool(true)),
                    ("events", JVal::List(events)),
                    ("next_seq", JVal::int(next)),
                    ("gap", JVal::Bool(gap)),
                ]);
            }
            let now = std::time::Instant::now();
            if now >= deadline {
                return JVal::obj(vec![
                    ("ok", JVal::Bool(true)),
                    ("events", JVal::List(Vec::new())),
                    ("next_seq", JVal::int(since)),
                    ("gap", JVal::Bool(false)),
                ]);
            }
            let (next_guard, _) = self
                .changed
                .wait_timeout(guard, deadline - now)
                .unwrap();
            guard = next_guard;
        }
    }
}

// 📌 バックエンドの境界（テストで差し替える）
// 💡 同時HTTP接続上限と起動時トークン確認のリトライ設定
const SIDECAR_MAX_CONNECTIONS: usize = 64;
const SIDECAR_VERIFY_TOKEN_MAX_ATTEMPTS: usize = 4;
const SIDECAR_VERIFY_TOKEN_BASE_DELAY_SECS: u64 = 1;

// 💡 /v1/voice/health の追加観測情報
#[derive(Clone, Default)]
struct SidecarHealthSnapshot {
    gateway_connected: bool,
    active_guilds: usize,
    dave_required_guilds: usize,
    last_error: String,
    failed: bool,
}

// 📌 バックエンドの境界（テストで差し替える）
trait SidecarBackend: Send + Sync {
    // 💡 Discordへ接続できているか
    fn ready(&self) -> bool;
    // 💡 ヘルスチェック用の拡張状態（既定は最小構成）
    fn health_snapshot(&self) -> SidecarHealthSnapshot {
        SidecarHealthSnapshot::default()
    }
    // 💡 要求を実行する
    fn execute(&self, request: &SidecarRequest)
        -> Result<JVal, String>;
}

// 📌 実バックエンド
// 💡 Discord RESTでトークンとサーバー・チャンネルを確かめ、
// 💡 本体Gateway＋音声GatewayでVC参加・再生・録音を担う
struct DiscordSidecarBackend {
    rest: std::sync::Mutex<Rest>,
    ready_flag: Arc<AtomicBool>,
    failed_flag: Arc<AtomicBool>,
    shutdown_flag: Arc<AtomicBool>,
    last_error: std::sync::Mutex<String>,
    environ: HashMap<String, String>,
    audio_base: PathBuf,
    gateway: Arc<SidecarGateway>,
    voice_states:
        std::sync::Mutex<HashMap<String, Arc<GuildVoiceState>>>,
    events: Arc<SidecarEvents>,
    // 🔐 テスト専用: 音声endpointのループバック許可。
    // 🔐 本番では常にfalseで、Discordのホストだけへ繋ぐ
    voice_endpoint_allow_loopback: bool,
    // 💡 切断通知・再生終了・録音タイマー用の自己参照
    self_ref:
        std::sync::Mutex<Option<std::sync::Weak<DiscordSidecarBackend>>>,
}

// 💡 verify_token の恒久エラー（認証失敗などリトライしても復旧しない）判定
fn is_permanent_token_error(error: &str) -> bool {
    [
        "Discord APIエラー（GET 400）",
        "Discord APIエラー（GET 401）",
        "Discord APIエラー（GET 403）",
        "Discord APIエラー（GET 404）",
    ]
    .iter()
    .any(|marker| error.contains(marker))
}

// 💡 起動時 verify_token を指数バックオフ付きで有限回試す
fn verify_token_with_retry<F, S>(
    max_attempts: usize,
    base_delay: std::time::Duration,
    shutdown: &AtomicBool,
    mut check: F,
    mut sleep_fn: S,
) -> Result<String, String>
where
    F: FnMut() -> Result<String, String>,
    S: FnMut(std::time::Duration),
{
    let attempts = max_attempts.max(1);
    let mut last_error = String::new();
    for attempt in 0..attempts {
        if shutdown.load(Ordering::SeqCst) {
            return Err("停止要求により接続確認を中断しました。".to_string());
        }
        match check() {
            Ok(app_id) => return Ok(app_id),
            Err(error) => {
                last_error = error;
                if is_permanent_token_error(&last_error)
                    || attempt + 1 >= attempts
                {
                    return Err(last_error);
                }
                let factor = 1u32.checked_shl(attempt as u32).unwrap_or(u32::MAX);
                let delay = base_delay.saturating_mul(factor);
                sleep_fn(delay);
            }
        }
    }
    Err(last_error)
}

impl DiscordSidecarBackend {
    // 💡 自己参照を取り出す（後片付けスレッド用）
    fn self_weak(
        &self,
    ) -> Option<std::sync::Weak<DiscordSidecarBackend>> {
        self.self_ref.lock().unwrap().clone()
    }

    // 💡 Discord接続（トークン確認＋Gateway）を別スレッドで
    // 💡 始める。readyはGatewayのREADY受信で立つ（Python版と同じ）
    fn start(&self) {
        let rest = self.rest.lock().unwrap().clone_client();
        let result = verify_token_with_retry(
            SIDECAR_VERIFY_TOKEN_MAX_ATTEMPTS,
            std::time::Duration::from_secs(SIDECAR_VERIFY_TOKEN_BASE_DELAY_SECS),
            &self.shutdown_flag,
            || verify_token(&rest),
            |delay| {
                let deadline = Instant::now() + delay;
                while Instant::now() < deadline
                    && !self.shutdown_flag.load(Ordering::SeqCst)
                {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            },
        );
        match result {
            Ok(_) => {
                self.gateway.run();
                let fatal = self.gateway.fatal_error();
                if !fatal.is_empty() && !self.shutdown_flag.load(Ordering::SeqCst) {
                    *self.last_error.lock().unwrap() = fatal;
                    self.ready_flag.store(false, Ordering::SeqCst);
                    self.failed_flag.store(true, Ordering::SeqCst);
                }
            }
            Err(error) => {
                if !self.shutdown_flag.load(Ordering::SeqCst) {
                    eprintln!(
                        "音声サイドカーのDiscord接続に失敗しました: {}",
                        error
                    );
                    *self.last_error.lock().unwrap() = error;
                    self.ready_flag.store(false, Ordering::SeqCst);
                    self.failed_flag.store(true, Ordering::SeqCst);
                }
            }
        }
    }

    // 💡 終了する（全ギルド退出＋Gateway切断）
    fn stop(&self) {
        self.shutdown_flag.store(true, Ordering::SeqCst);
        self.ready_flag.store(false, Ordering::SeqCst);
        let guild_ids: Vec<String> = self
            .voice_states
            .lock()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        for guild_id in guild_ids {
            self.leave_voice(&guild_id);
        }
        self.gateway.close();
    }

    // 💡 サーバーの存在を確かめる
    fn guild(&self, guild_id: &str) -> Result<Value, String> {
        let rest = self.rest.lock().unwrap().clone_client();
        let guild = rest
            .request("GET", &format!("/guilds/{}", guild_id), None)
            .unwrap_or(Value::Null);
        if !guild.is_object()
            || str_field(&guild, "id").is_empty()
        {
            return Err(
                "サーバーが見つかりません。Botがそのサーバーに\
                 参加しているか確認してください。"
                    .to_string(),
            );
        }
        Ok(guild)
    }

    // 💡 チャンネルを解決し、所属と種類を確かめる
    fn checked_channel(
        &self,
        guild_id: &str,
        channel_id: &str,
        voice: bool,
    ) -> Result<Value, String> {
        let not_found = if voice {
            "ボイスチャンネルが見つかりません。             Botがそのサーバーに参加しているか確認してください。"
        } else {
            "録音の告知先チャンネルが見つかりません。"
        };
        let channel = self.channel(channel_id);
        if !channel.is_object()
            || str_field(&channel, "id").is_empty()
        {
            return Err(not_found.to_string());
        }
        if str_field(&channel, "guild_id") != guild_id {
            if voice {
                return Err(
                    "指定されたチャンネルはこのサーバーの                     ボイスチャンネルではありません。"
                        .to_string(),
                );
            }
            return Err(not_found.to_string());
        }
        let kind = channel
            .get("type")
            .and_then(|value| value.as_num())
            .unwrap_or(-1.0);
        if voice && kind != 2.0 && kind != 13.0 {
            return Err(
                "指定されたチャンネルはこのサーバーの                 ボイスチャンネルではありません。"
                    .to_string(),
            );
        }
        // 💡 告知先は送信可能チャンネルだけ（voice/stage/
        // 💡 category/forum/media は除く）
        if !voice && matches!(kind, 2.0 | 13.0 | 4.0 | 15.0 | 16.0) {
            return Err(not_found.to_string());
        }
        Ok(channel)
    }

    // 💡 チャンネルを読む
    fn channel(&self, channel_id: &str) -> Value {
        let rest = self.rest.lock().unwrap().clone_client();
        rest.request(
            "GET",
            &format!("/channels/{}", channel_id),
            None,
        )
        .unwrap_or(Value::Null)
    }
}

impl SidecarBackend for DiscordSidecarBackend {
    fn ready(&self) -> bool {
        self.ready_flag.load(Ordering::SeqCst)
    }

    fn health_snapshot(&self) -> SidecarHealthSnapshot {
        let mut active_guilds = 0usize;
        let mut dave_required_guilds = 0usize;
        let states: Vec<Arc<GuildVoiceState>> = self
            .voice_states
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect();
        for state in states {
            let conn = state.inner.lock().unwrap().conn.clone();
            if let Some(conn) = conn {
                if conn.is_connected() {
                    active_guilds += 1;
                    if conn.dave_required() {
                        dave_required_guilds += 1;
                    }
                }
            }
        }
        SidecarHealthSnapshot {
            gateway_connected: self.gateway.is_connected(),
            active_guilds,
            dave_required_guilds,
            last_error: self.last_error.lock().unwrap().clone(),
            failed: self.failed_flag.load(Ordering::SeqCst),
        }
    }

    fn execute(
        &self,
        request: &SidecarRequest,
    ) -> Result<JVal, String> {
        if !self.ready() {
            return Err(
                "音声サイドカーがDiscordへ接続できていません。\
                 少し待ってから再試行してください。"
                    .to_string(),
            );
        }
        let name = request.name.as_str();
        if name == "tts_speakers" {
            let speakers =
                TextToSpeech::from_env(&self.environ).list_speakers()?;
            return Ok(JVal::obj(vec![
                ("name", JVal::text("tts_speakers")),
                ("speakers", JVal::List(speakers)),
            ]));
        }
        let guild = self.guild(&request.guild_id)?;
        match name {
            "voice_status" => Ok(JVal::obj(vec![
                ("name", JVal::text("voice_status")),
                ("guild_id", JVal::Str(request.guild_id.clone())),
                ("status", self.voice_status(&request.guild_id)),
            ])),
            "transcribe_file" => {
                let relative = request
                    .args
                    .first()
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                let (language, prompt) =
                    match request.args.get(1) {
                        Some(options) => (
                            options
                                .get("language")
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string(),
                            options
                                .get("prompt")
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string(),
                        ),
                        None => (String::new(), String::new()),
                    };
                let path = resolve_sidecar_path(
                    &self.audio_base,
                    &relative,
                    "transcribe_file のパスはBotフォルダ内の\
                     相対パスにしてください。",
                )?;
                if !path.is_file() {
                    return Err(format!(
                        "ファイル {} が見つかりません。",
                        relative
                    ));
                }
                let result = SpeechToText::from_env(&self.environ)
                    .transcribe(&path, &language, &prompt)?;
                Ok(JVal::obj(vec![
                    ("name", JVal::text("transcribe_file")),
                    (
                        "guild_id",
                        JVal::Str(request.guild_id.clone()),
                    ),
                    (
                        "transcript",
                        JVal::obj(vec![
                            ("text", JVal::Str(result.text)),
                            (
                                "language",
                                JVal::Str(result.language),
                            ),
                            (
                                "duration_seconds",
                                JVal::float(result.duration_seconds),
                            ),
                            ("member", JVal::Null),
                            ("channel", JVal::Null),
                            (
                                "guild",
                                JVal::obj(vec![
                                    (
                                        "id",
                                        JVal::Str(
                                            request.guild_id.clone(),
                                        ),
                                    ),
                                    (
                                        "name",
                                        JVal::Str(str_field(
                                            &guild, "name",
                                        )),
                                    ),
                                ]),
                            ),
                            ("recording", JVal::Null),
                        ]),
                    ),
                ]))
            }
            "delete_recording" => {
                let relative = request
                    .args
                    .first()
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                if !relative.starts_with("recordings/") {
                    return Err(
                        "delete_recording できるのは recordings/ \
                         配下の録音だけです。"
                            .to_string(),
                    );
                }
                let path = resolve_sidecar_path(
                    &self.audio_base,
                    &relative,
                    "delete_recording のパスはBotフォルダ内の\
                     相対パスにしてください。",
                )?;
                let existed = path.exists();
                if existed && fs::remove_file(&path).is_err() {
                    return Err(
                        "録音ファイルを削除できませんでした。"
                            .to_string(),
                    );
                }
                Ok(JVal::obj(vec![
                    ("name", JVal::text("delete_recording")),
                    (
                        "guild_id",
                        JVal::Str(request.guild_id.clone()),
                    ),
                    ("deleted", JVal::Bool(existed)),
                ]))
            }
            "join_voice" => {
                let channel_id = request
                    .channel_id
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                let channel = self.checked_channel(
                    &request.guild_id,
                    &channel_id,
                    true,
                )?;
                self.join_voice(request, &channel)?;
                Ok(self.voice_result(request))
            }
            "leave_voice" => {
                self.leave_voice(&request.guild_id);
                Ok(self.voice_result(request))
            }
            "play" => {
                // 💡 Python版と同じ順序（ffmpeg→ファイル→参加確認）
                require_ffmpeg()?;
                let source = request
                    .args
                    .first()
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                let path = resolve_sidecar_path(
                    &self.audio_base,
                    &source,
                    "play のパスはBotフォルダ内の相対パスに\
                     してください。",
                )?;
                if !path.is_file() {
                    return Err(format!(
                        "音声ファイル {} が見つかりません。\
                         Botフォルダからの相対パスを確認してください。",
                        source
                    ));
                }
                let volume = request
                    .options
                    .get("volume")
                    .and_then(|value| value.as_f64())
                    .unwrap_or(1.0);
                let loop_playback = request
                    .options
                    .get("loop")
                    .map(|value| value.truthy())
                    .unwrap_or(false);
                self.enqueue_track(
                    &request.guild_id,
                    Arc::new(VoiceTrack {
                        kind: "play".to_string(),
                        title: source,
                        path,
                        volume,
                        loop_playback,
                        cleanup: false,
                    }),
                )?;
                Ok(self.voice_result(request))
            }
            "speak" => {
                require_ffmpeg()?;
                let text = request
                    .args
                    .first()
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                // 💡 未接続・キュー満杯では合成を走らせない
                let state = self.voice_state(&request.guild_id);
                let (connected, queue_full) = {
                    let inner = state.inner.lock().unwrap();
                    (
                        inner
                            .conn
                            .as_ref()
                            .map(|conn| conn.is_connected())
                            .unwrap_or(false),
                        inner.queue.len() >= VOICE_QUEUE_LIMIT,
                    )
                };
                if !connected {
                    return Err(not_joined_message());
                }
                if queue_full {
                    return Err(format!(
                        "再生キューがいっぱいです（{}件まで）。",
                        VOICE_QUEUE_LIMIT
                    ));
                }
                let speaker = request
                    .options
                    .get("speaker")
                    .and_then(|value| value.as_f64())
                    .map(|value| value as i64);
                let rate = request
                    .options
                    .get("rate")
                    .and_then(|value| value.as_f64())
                    .filter(|value| *value != 0.0)
                    .unwrap_or(1.0);
                let volume = request
                    .options
                    .get("volume")
                    .and_then(|value| value.as_f64())
                    .unwrap_or(1.0);
                let path = TextToSpeech::from_env(&self.environ)
                    .synthesize(&text, speaker, rate)?;
                let track = Arc::new(VoiceTrack {
                    kind: "speak".to_string(),
                    title: text,
                    path: path.clone(),
                    volume,
                    loop_playback: false,
                    cleanup: true,
                });
                if let Err(error) =
                    self.enqueue_track(&request.guild_id, track)
                {
                    let _ = fs::remove_file(&path);
                    return Err(error);
                }
                Ok(self.voice_result(request))
            }
            "pause_playback" => {
                self.pause_playback(&request.guild_id);
                Ok(self.voice_result(request))
            }
            "resume_playback" => {
                self.resume_playback(&request.guild_id);
                Ok(self.voice_result(request))
            }
            "stop_playback" => {
                self.stop_playback(&request.guild_id);
                Ok(self.voice_result(request))
            }
            "start_video" => {
                require_ffmpeg()?;
                let source = request
                    .args
                    .first()
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                let path = resolve_sidecar_path(
                    &self.audio_base,
                    &source,
                    "start_video のパスはBotフォルダ内の相対パスにしてください。",
                )?;
                if !path.is_file() {
                    return Err(format!(
                        "動画ファイル {} が見つかりません。Botフォルダからの相対パスを確認してください。",
                        source
                    ));
                }
                let loop_playback = request
                    .options
                    .get("loop")
                    .map(|value| value.truthy())
                    .unwrap_or(false);
                self.start_video(
                    &request.guild_id,
                    &source,
                    path,
                    loop_playback,
                )?;
                Ok(self.voice_result(request))
            }
            "stop_video" => {
                self.stop_video(&request.guild_id);
                Ok(self.voice_result(request))
            }
            "start_recording" => {
                let notice = request
                    .options
                    .get("notice_channel_id")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                self.checked_channel(
                    &request.guild_id,
                    &notice,
                    false,
                )?;
                self.start_recording(
                    request,
                    &str_field(&guild, "name"),
                )?;
                Ok(self.voice_result(request))
            }
            "stop_recording" => {
                let record = self.stop_recording(
                    &request.guild_id,
                    &str_field(&guild, "name"),
                    &request.options,
                )?;
                let mut result = self.voice_result(request);
                result.set("recording", record);
                Ok(result)
            }
            _ => Err(format!(
                "音声サイドカーで使えない操作です: {}。",
                name
            )),
        }
    }
}

// 💡 未参加の案内
fn not_joined_message() -> String {
    "まだVCに参加していません。先に join_voice で参加してください。"
        .to_string()
}

// 💡 ffmpeg の有無を確かめる
fn require_ffmpeg() -> Result<(), String> {
    let found = env::var_os("PATH")
        .map(|paths| {
            env::split_paths(&paths).any(|dir| {
                dir.join("ffmpeg").is_file()
                    || dir.join("ffmpeg.exe").is_file()
            })
        })
        .unwrap_or(false);
    if found {
        Ok(())
    } else {
        Err(
            "音声再生に必要な ffmpeg が見つかりません。\
             ffmpeg を入れてから再起動してください。\
             saba doctor でも確認できます。"
                .to_string(),
        )
    }
}

// 🔐 Botフォルダの外へ出ない実パスへ解決する
fn resolve_sidecar_path(
    base: &Path,
    relative: &str,
    message: &str,
) -> Result<PathBuf, String> {
    let joined = base.join(
        relative.replace('/', std::path::MAIN_SEPARATOR_STR),
    );
    let resolved = match fs::canonicalize(&joined) {
        Ok(path) => path,
        Err(_) => {
            absolute_path(&joined)
        }
    };
    let base_resolved = fs::canonicalize(base)
        .unwrap_or_else(|_| absolute_path(base));
    if resolved != base_resolved
        && !resolved.starts_with(&base_resolved)
    {
        return Err(message.to_string());
    }
    Ok(resolved)
}

// 📌 HTTPサービス
struct SidecarService {
    token: String,
    previous_token: String,
    backend: std::sync::Arc<dyn SidecarBackend>,
    events: std::sync::Arc<SidecarEvents>,
    recording_enabled: bool,
    allowed_guilds: std::collections::HashSet<String>,
    execute_timeout: std::time::Duration,
    started_at: Instant,
}

// 🔐 Bearerトークンの定数時間比較
fn constant_time_bearer_eq(header: &str, token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let expected = format!("Bearer {}", token);
    let max_len = header.len().max(expected.len());
    let hb = header.as_bytes();
    let eb = expected.as_bytes();
    let mut diff: u8 = if header.len() == expected.len() { 0 } else { 1 };
    for idx in 0..max_len {
        let left = *hb.get(idx).unwrap_or(&0);
        let right = *eb.get(idx).unwrap_or(&0);
        diff |= left ^ right;
    }
    diff == 0
}

// 💡 現プロセスの常駐メモリ（Linuxの/proc/self/statusから取得）
fn process_rss_bytes() -> Option<i64> {
    #[cfg(target_os = "linux")]
    {
        let text = fs::read_to_string("/proc/self/status").ok()?;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kb: i64 = rest.split_whitespace().next()?.parse().ok()?;
                return Some(kb.saturating_mul(1024));
            }
        }
        None
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

impl SidecarService {
    // 💡 認証（新旧デュアルトークンの定数時間比較）
    fn authorized(&self, header: &str) -> bool {
        let mut ok = constant_time_bearer_eq(header, &self.token);
        if !self.previous_token.is_empty() {
            ok |= constant_time_bearer_eq(header, &self.previous_token);
        }
        ok
    }

    // 💡 1要求を処理して (状態, 本文) を返す
    fn handle(
        &self,
        method: &str,
        target: &str,
        authorization: &str,
        body: &[u8],
    ) -> (u16, JVal) {
        let (route, query) = match target.split_once('?') {
            Some((route, query)) => (route, query),
            None => (target, ""),
        };
        let known = matches!(
            (method, route),
            ("GET", "/v1/voice/health")
                | ("GET", "/v1/voice/events")
                | ("POST", "/v1/voice")
        );
        if !known {
            if method == "GET" || method == "POST" {
                return (
                    404,
                    error_body(
                        "音声サイドカーにその経路はありません。",
                    ),
                );
            }
            return (
                405,
                error_body(
                    "音声サイドカーではそのメソッドを使えません。",
                ),
            );
        }
        if !self.authorized(authorization) {
            return (
                401,
                error_body("音声サイドカーの認証に失敗しました。"),
            );
        }
        match (method, route) {
            ("GET", "/v1/voice/health") => {
                let snapshot = self.backend.health_snapshot();
                let status = if snapshot.failed {
                    "error"
                } else if self.backend.ready() {
                    "ready"
                } else {
                    "starting"
                };
                let last_error = if snapshot.last_error.is_empty() {
                    JVal::Null
                } else {
                    JVal::Str(snapshot.last_error)
                };
                let rss = match process_rss_bytes() {
                    Some(bytes) => JVal::int(bytes),
                    None => JVal::Null,
                };
                (
                    200,
                    JVal::obj(vec![
                        ("ok", JVal::Bool(true)),
                        ("name", JVal::text("health")),
                        ("status", JVal::text(status)),
                        ("version", JVal::text(SABA_VERSION)),
                        (
                            "uptime_sec",
                            JVal::int(self.started_at.elapsed().as_secs() as i64),
                        ),
                        (
                            "gateway_connected",
                            JVal::Bool(snapshot.gateway_connected),
                        ),
                        (
                            "active_guilds",
                            JVal::int(snapshot.active_guilds as i64),
                        ),
                        (
                            "dave_required_guilds",
                            JVal::int(snapshot.dave_required_guilds as i64),
                        ),
                        (
                            "ffmpeg_available",
                            JVal::Bool(require_ffmpeg().is_ok()),
                        ),
                        ("last_error", last_error),
                        ("rss_bytes", rss),
                    ]),
                )
            }
            ("GET", "/v1/voice/events") => {
                let mut since = 0i64;
                let mut wait_seconds = 0.0f64;
                for pair in query.split('&') {
                    if pair.is_empty() {
                        continue;
                    }
                    let (key, value) =
                        match pair.split_once('=') {
                            Some((key, value)) => {
                                (key, query_unescape(value))
                            }
                            None => (pair, String::new()),
                        };
                    match key {
                        "since" if !value.is_empty() => {
                            match value.parse::<i64>() {
                                Ok(parsed) => since = parsed,
                                Err(_) => {
                                    return (
                                        400,
                                        error_body(
                                            "since と wait_seconds \
                                             は数値にしてください。",
                                        ),
                                    )
                                }
                            }
                        }
                        "wait_seconds" if !value.is_empty() => {
                            match value.parse::<f64>() {
                                Ok(parsed) => {
                                    wait_seconds = parsed
                                }
                                Err(_) => {
                                    return (
                                        400,
                                        error_body(
                                            "since と wait_seconds \
                                             は数値にしてください。",
                                        ),
                                    )
                                }
                            }
                        }
                        _ => {}
                    }
                }
                (200, self.events.wait(since, wait_seconds))
            }
            _ => {
                if body.len() > SIDECAR_MAX_BODY {
                    return (
                        413,
                        error_body(
                            "音声サイドカーへの要求が大きすぎます。",
                        ),
                    );
                }
                let text = match std::str::from_utf8(body) {
                    Ok(text) => text,
                    Err(_) => {
                        return (
                            400,
                            error_body(
                                "音声サイドカーへの要求はJSONに\
                                 してください。",
                            ),
                        )
                    }
                };
                let payload = match JParser::parse(text) {
                    Ok(payload) => payload,
                    Err(_) => {
                        return (
                            400,
                            error_body(
                                "音声サイドカーへの要求はJSONに\
                                 してください。",
                            ),
                        )
                    }
                };
                let request = match validate_sidecar_request(
                    &payload,
                    self.recording_enabled,
                    &self.allowed_guilds,
                ) {
                    Ok(request) => request,
                    Err(message) => {
                        return (
                            sidecar_error_status(&message),
                            error_body(&message),
                        )
                    }
                };
                let backend = self.backend.clone();
                let (sender, receiver) =
                    std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let result =
                        std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                backend.execute(&request)
                            }),
                        );
                    let _ = sender.send(result);
                });
                match receiver.recv_timeout(self.execute_timeout) {
                    Ok(Ok(Ok(result))) => {
                        let mut entries = vec![(
                            "ok".to_string(),
                            JVal::Bool(true),
                        )];
                        if let JVal::Object(items) = result {
                            entries.extend(items);
                        }
                        (200, JVal::Object(entries))
                    }
                    Ok(Ok(Err(message))) => (
                        sidecar_error_status(&message),
                        error_body(&message),
                    ),
                    Ok(Err(_)) => {
                        eprintln!(
                            "音声サイドカーのバックエンドで\
                             エラーが発生しました"
                        );
                        (
                            500,
                            error_body(
                                "音声サイドカーでエラーが\
                                 発生しました。サイドカーのログを\
                                 確認してください。",
                            ),
                        )
                    }
                    Err(_) => (
                        503,
                        error_body(
                            "音声サイドカーの処理が時間内に\
                             終わりませんでした。",
                        ),
                    ),
                }
            }
        }
    }
}

// 💡 エラー本文
fn error_body(message: &str) -> JVal {
    JVal::obj(vec![
        ("ok", JVal::Bool(false)),
        ("error", JVal::Str(message.to_string())),
    ])
}

// 💡 エラーメッセージからHTTP状態を決める
fn sidecar_error_status(message: &str) -> u16 {
    if message.contains("このサーバーでは音声サイドカーを使えません") {
        403
    } else if [
        "まだVCに参加していません",
        "すでに録音中です",
        "録音中ではありません",
        "録音中は音声の受け取り",
        "再生キューがいっぱいです",
        "音声を受け取る参加になっていません",
    ]
    .iter()
    .any(|part| message.contains(part))
    {
        409
    } else if [
        "設定されていません",
        "接続できていません",
        "入っていません",
        "有効化されていません",
    ]
    .iter()
    .any(|part| message.contains(part))
    {
        503
    } else {
        400
    }
}

// 💡 クエリ値の復号
fn query_unescape(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(
                    &bytes[index + 1..index + 3],
                )
                .unwrap_or_default();
                match u8::from_str_radix(hex, 16) {
                    Ok(value) => {
                        out.push(value);
                        index += 3;
                    }
                    Err(_) => {
                        out.push(bytes[index]);
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

// 📌 `saba voice-sidecar`
// 💡 SIGTERM/SIGINT 受信フラグ（async-signal-safeな整数storeのみ）
#[cfg(unix)]
static SIDECAR_SHUTDOWN_SIGNAL: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

#[cfg(unix)]
extern "C" fn sidecar_signal_handler(sig: i32) {
    SIDECAR_SHUTDOWN_SIGNAL.store(sig, Ordering::SeqCst);
}

#[cfg(unix)]
extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

#[cfg(unix)]
fn install_sidecar_signal_handlers() {
    SIDECAR_SHUTDOWN_SIGNAL.store(0, Ordering::SeqCst);
    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;
    unsafe {
        signal(SIGINT, sidecar_signal_handler as *const () as usize);
        signal(SIGTERM, sidecar_signal_handler as *const () as usize);
    }
}

#[cfg(not(unix))]
fn install_sidecar_signal_handlers() {}

fn sidecar_shutdown_signal() -> i32 {
    #[cfg(unix)]
    {
        SIDECAR_SHUTDOWN_SIGNAL.load(Ordering::SeqCst)
    }
    #[cfg(not(unix))]
    {
        0
    }
}

// 💡 同時接続スロットを原子的に確保し、上限超過なら拒否する
struct SidecarConnectionGuard {
    active: Arc<std::sync::atomic::AtomicUsize>,
}

impl Drop for SidecarConnectionGuard {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

fn try_acquire_sidecar_connection(
    active: &Arc<std::sync::atomic::AtomicUsize>,
    limit: usize,
) -> Option<SidecarConnectionGuard> {
    loop {
        let current = active.load(Ordering::SeqCst);
        if current >= limit {
            return None;
        }
        if active
            .compare_exchange(
                current,
                current + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_ok()
        {
            return Some(SidecarConnectionGuard {
                active: active.clone(),
            });
        }
    }
}

// 💡 JSONエラー応答を書き込む
fn write_sidecar_json_response(
    stream: &mut std::net::TcpStream,
    status: u16,
    payload: &JVal,
) {
    use io::Write;
    let text = payload.to_canonical_py_text();
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        411 => "Length Required",
        413 => "Payload Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let _ = stream.write_all(
        format!(
            "HTTP/1.1 {} {}\r\n\
             Content-Type: application/json; charset=utf-8\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{}",
            status,
            reason,
            text.len(),
            text
        )
        .as_bytes(),
    );
}

// 💡 接続上限・停止フラグ・起動失敗フラグ付き accept ループ
fn run_sidecar_accept_loop<F>(
    listener: std::net::TcpListener,
    service: Arc<SidecarService>,
    failed_flag: Arc<AtomicBool>,
    max_connections: usize,
    mut should_shutdown: F,
) -> i32
where
    F: FnMut() -> bool,
{
    if let Err(error) = listener.set_nonblocking(true) {
        eprintln!("エラー: {}", error);
        return 1;
    }
    let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    loop {
        if should_shutdown() {
            return 0;
        }
        if failed_flag.load(Ordering::SeqCst) {
            return 1;
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let guard =
                    match try_acquire_sidecar_connection(&active, max_connections) {
                        Some(guard) => guard,
                        None => {
                            let _ = stream.set_write_timeout(Some(
                                std::time::Duration::from_secs(5),
                            ));
                            write_sidecar_json_response(
                                &mut stream,
                                503,
                                &error_body(
                                    "音声サイドカーの同時接続数が上限に達しています。",
                                ),
                            );
                            continue;
                        }
                    };
                let service = service.clone();
                std::thread::spawn(move || {
                    let _guard = guard;
                    serve_sidecar_connection(stream, &service);
                });
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(_) => {
                return 1;
            }
        }
    }
}

fn cli_voice_sidecar(args: &[String]) -> i32 {
    let mut host_arg = String::new();
    let mut port_arg = String::new();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--host" && index + 1 < args.len() {
            host_arg = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--host=") {
            host_arg = value.to_string();
            index += 1;
        } else if arg == "--port" && index + 1 < args.len() {
            port_arg = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--port=") {
            port_arg = value.to_string();
            index += 1;
        } else {
            eprintln!(
                "使い方: saba voice-sidecar [--host <host>] \
                 [--port <port>]"
            );
            return 2;
        }
    }
    let environ: HashMap<String, String> = env::vars().collect();
    let token =
        sidecar_env(&environ, "SABA_VOICE_SIDECAR_TOKEN");
    if token.is_empty() {
        eprintln!(
            "エラー: 環境変数 SABA_VOICE_SIDECAR_TOKEN が\
             設定されていません。音声サイドカーはトークンなしでは\
             起動しません。"
        );
        return 1;
    }
    let previous_token = sidecar_env(&environ, "SABA_VOICE_SIDECAR_TOKEN_PREVIOUS")
        .trim()
        .to_string();
    let host = if !host_arg.is_empty() {
        host_arg
    } else {
        let env_host =
            sidecar_env(&environ, "SABA_VOICE_SIDECAR_HOST");
        if env_host.is_empty() {
            "127.0.0.1".to_string()
        } else {
            env_host
        }
    };
    if !matches!(host.as_str(), "127.0.0.1" | "::1" | "localhost") {
        eprintln!(
            "エラー: 音声サイドカーはlocalhost限定です。\
             --host は 127.0.0.1、::1、localhost のどれかに\
             してください。"
        );
        return 1;
    }
    let port_text = if !port_arg.is_empty() {
        port_arg
    } else {
        let env_port =
            sidecar_env(&environ, "SABA_VOICE_SIDECAR_PORT");
        if env_port.is_empty() {
            "8791".to_string()
        } else {
            env_port
        }
    };
    let port = match port_text.parse::<i64>() {
        Ok(port) => port,
        Err(_) => {
            eprintln!(
                "エラー: SABA_VOICE_SIDECAR_PORT は整数に\
                 してください。"
            );
            return 1;
        }
    };
    if !(1..=65535).contains(&port) {
        eprintln!(
            "エラー: SABA_VOICE_SIDECAR_PORT は1〜65535に\
             してください。"
        );
        return 1;
    }
    let discord_token = sidecar_env(&environ, "DISCORD_TOKEN");
    if discord_token.trim().is_empty() {
        eprintln!(
            "エラー: 環境変数 DISCORD_TOKEN が設定されていません。\
             音声サイドカーはBotトークンなしでは起動しません。"
        );
        return 1;
    }
    let allowed_guilds: std::collections::HashSet<String> =
        sidecar_env(&environ, "SABA_VOICE_SIDECAR_ALLOWED_GUILD_IDS")
            .split(',')
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect();
    let recording_enabled = matches!(
        sidecar_env(&environ, "SABA_VOICE_RECORDING_ENABLED")
            .trim(),
        "1" | "true" | "yes"
    );
    let audio_dir = sidecar_env(&environ, "SABA_AUDIO_DIR");
    let audio_base = {
        let raw = if audio_dir.trim().is_empty() {
            ".".to_string()
        } else {
            audio_dir.trim().to_string()
        };
        let expanded = expand_home(&raw);
        let absolute = absolute_path(&expanded);
        fs::canonicalize(&absolute)
            .unwrap_or(absolute)
    };
    let events = std::sync::Arc::new(SidecarEvents::new());
    let ready_flag = Arc::new(AtomicBool::new(false));
    let failed_flag = Arc::new(AtomicBool::new(false));
    let shutdown_flag = Arc::new(AtomicBool::new(false));
    let gateway = Arc::new(SidecarGateway::new(
        discord_token.trim().to_string(),
        Rest::new(discord_token.trim().to_string()),
        ready_flag.clone(),
    ));
    let backend = std::sync::Arc::new(DiscordSidecarBackend {
        rest: std::sync::Mutex::new(Rest::new(
            discord_token.trim().to_string(),
        )),
        ready_flag,
        failed_flag: failed_flag.clone(),
        shutdown_flag,
        last_error: std::sync::Mutex::new(String::new()),
        environ,
        audio_base,
        gateway,
        voice_states: std::sync::Mutex::new(HashMap::new()),
        events: events.clone(),
        voice_endpoint_allow_loopback: false,
        self_ref: std::sync::Mutex::new(None),
    });
    *backend.self_ref.lock().unwrap() =
        Some(Arc::downgrade(&backend));
    {
        let backend = backend.clone();
        std::thread::spawn(move || backend.start());
    }
    let service = std::sync::Arc::new(SidecarService {
        token,
        previous_token,
        backend: backend
            .clone() as std::sync::Arc<dyn SidecarBackend>,
        events,
        recording_enabled,
        allowed_guilds,
        execute_timeout: std::time::Duration::from_secs(
            SIDECAR_EXECUTE_TIMEOUT,
        ),
        started_at: Instant::now(),
    });
    let bind_host = if host == "localhost" {
        "127.0.0.1"
    } else {
        host.as_str()
    };
    let listener = match std::net::TcpListener::bind(format!(
        "{}:{}",
        if bind_host.contains(':') {
            format!("[{}]", bind_host)
        } else {
            bind_host.to_string()
        },
        port
    )) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("エラー: {}", error);
            return 1;
        }
    };
    install_sidecar_signal_handlers();
    println!(
        "音声サイドカーを http://{}:{} で待ち受けます\
         （localhost限定）。",
        host, port
    );
    let exit_code = run_sidecar_accept_loop(
        listener,
        service,
        failed_flag,
        SIDECAR_MAX_CONNECTIONS,
        || sidecar_shutdown_signal() != 0,
    );
    let sig = sidecar_shutdown_signal();
    if sig != 0 {
        println!(
            "終了シグナル（{}）を受け取ったため、音声サイドカーを\
             停止します。",
            sig
        );
    }
    backend.stop();
    exit_code
}

// 💡 1接続を処理する（要求1件で閉じる）
fn serve_sidecar_connection(
    mut stream: std::net::TcpStream,
    service: &SidecarService,
) {
    use io::Read;
    let _ = stream.set_read_timeout(Some(
        std::time::Duration::from_secs(30),
    ));
    let _ = stream.set_write_timeout(Some(
        std::time::Duration::from_secs(30),
    ));
    let mut raw: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let header_end = loop {
        if let Some(position) = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
        {
            break position + 4;
        }
        if raw.len() > 65536 {
            return;
        }
        match stream.read(&mut buf) {
            Ok(0) => return,
            Ok(read) => raw.extend_from_slice(&buf[..read]),
            Err(_) => return,
        }
    };
    let head = String::from_utf8_lossy(&raw[..header_end]).to_string();
    let mut lines = head.lines();
    let request_line = lines.next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or_default().to_string();
    let mut authorization = String::new();
    let mut content_length = 0usize;
    let mut content_length_invalid = false;
    let mut has_transfer_encoding = false;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            let name = name.trim().to_lowercase();
            let value = value.trim().to_string();
            if name == "authorization" {
                authorization = value;
            } else if name == "content-length" {
                match value.parse::<usize>() {
                    Ok(parsed) => content_length = parsed,
                    Err(_) => content_length_invalid = true,
                }
            } else if name == "transfer-encoding" {
                let lowered = value.to_lowercase();
                if !lowered.is_empty() && lowered != "identity" {
                    has_transfer_encoding = true;
                }
            }
        }
    }
    if has_transfer_encoding {
        write_sidecar_json_response(
            &mut stream,
            411,
            &error_body(
                "Transfer-Encoding: chunked には対応していません。\
                 Content-Length を指定してください。",
            ),
        );
        return;
    }
    if content_length_invalid {
        write_sidecar_json_response(
            &mut stream,
            400,
            &error_body("Content-Length の書き方が正しくありません。"),
        );
        return;
    }
    if content_length > SIDECAR_MAX_BODY {
        write_sidecar_json_response(
            &mut stream,
            413,
            &error_body("音声サイドカーへの要求が大きすぎます。"),
        );
        return;
    }
    let mut body = raw[header_end..].to_vec();
    while body.len() < content_length {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(read) => body.extend_from_slice(&buf[..read]),
            Err(_) => break,
        }
    }
    body.truncate(content_length);
    let (status, payload) =
        service.handle(&method, &target, &authorization, &body);
    write_sidecar_json_response(&mut stream, status, &payload);
}

// 🧪 音声サイドカーの単体テスト
#[cfg(test)]
mod sidecar_tests {
    use super::*;

    // 🧪 偽バックエンド
    struct FakeBackend;

    impl SidecarBackend for FakeBackend {
        fn ready(&self) -> bool {
            true
        }

        fn execute(
            &self,
            request: &SidecarRequest,
        ) -> Result<JVal, String> {
            Ok(JVal::obj(vec![
                ("name", JVal::Str(request.name.clone())),
                ("guild_id", JVal::Str(request.guild_id.clone())),
            ]))
        }
    }

    fn service(recording: bool) -> SidecarService {
        SidecarService {
            token: "secret".to_string(),
            previous_token: String::new(),
            backend: std::sync::Arc::new(FakeBackend),
            events: std::sync::Arc::new(SidecarEvents::new()),
            recording_enabled: recording,
            allowed_guilds: std::collections::HashSet::new(),
            execute_timeout: std::time::Duration::from_secs(5),
            started_at: Instant::now(),
        }
    }

    #[test]
    fn sidecar_auth_routes_and_validation() {
        let service = service(false);
        let (status, _) = service.handle(
            "GET",
            "/v1/voice/health",
            "",
            &[],
        );
        assert_eq!(status, 401);
        let (status, body) = service.handle(
            "GET",
            "/v1/voice/health",
            "Bearer secret",
            &[],
        );
        assert_eq!(status, 200);
        assert_eq!(body.get("status").unwrap().as_str(), Some("ready"));
        let (status, _) = service.handle(
            "GET",
            "/nope",
            "Bearer secret",
            &[],
        );
        assert_eq!(status, 404);
        let (status, _) = service.handle(
            "PUT",
            "/v1/voice",
            "Bearer secret",
            &[],
        );
        assert_eq!(status, 405);
        // 💡 録音無効では delete_recording が 503
        let (status, _) = service.handle(
            "POST",
            "/v1/voice",
            "Bearer secret",
            br#"{"name":"delete_recording","guild_id":"123","args":["recordings/a.wav"]}"#,
        );
        assert_eq!(status, 503);
        // 💡 知らない操作は 400
        let (status, _) = service.handle(
            "POST",
            "/v1/voice",
            "Bearer secret",
            br#"{"name":"nope"}"#,
        );
        assert_eq!(status, 400);
        // 💡 voice_status は通る
        let (status, body) = service.handle(
            "POST",
            "/v1/voice",
            "Bearer secret",
            br#"{"name":"voice_status","guild_id":"123"}"#,
        );
        assert_eq!(status, 200);
        assert_eq!(
            body.get("name").unwrap().as_str(),
            Some("voice_status")
        );
    }

    #[test]
    fn sidecar_events_gap() {
        let events = SidecarEvents::new();
        for index in 0..105 {
            events.push(vec![("n", JVal::int(index))]);
        }
        let result = events.wait(1, 0.0);
        assert_eq!(
            result.get("gap"),
            Some(&JVal::Bool(true))
        );
        assert_eq!(
            result.get("next_seq"),
            Some(&JVal::int(105))
        );
    }

    #[test]
    fn sidecar_join_validation() {
        let allowed: std::collections::HashSet<String> = std::collections::HashSet::new();
        let payload = JParser::parse(
            r#"{"name":"join_voice","guild_id":"123","channel_id":"456","args":["456"],"options":{}}"#,
        )
        .unwrap();
        let request =
            validate_sidecar_request(&payload, false, &allowed)
                .unwrap();
        assert_eq!(request.channel_id.as_str(), Some("456"));
        // 💡 許可外サーバーは 403 相当の文面
        let mut restricted: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        restricted.insert("999".to_string());
        let error =
            validate_sidecar_request(&payload, false, &restricted)
                .unwrap_err();
        assert_eq!(sidecar_error_status(&error), 403);
    }

    #[test]
    fn sidecar_engine_command_split() {
        let parts =
            split_command("my-tts --text {text} --out '{output}'")
                .unwrap();
        assert_eq!(parts.len(), 5);
        assert_eq!(parts[4], "{output}");
        assert!(split_command("my-tts 'open").is_err());
    }

    #[test]
    fn sidecar_dual_token_rotation() {
        let mut svc = service(false);
        svc.previous_token = "old-secret".to_string();
        let (s_new, _) = svc.handle(
            "GET",
            "/v1/voice/health",
            "Bearer secret",
            &[],
        );
        let (s_old, _) = svc.handle(
            "GET",
            "/v1/voice/health",
            "Bearer old-secret",
            &[],
        );
        let (s_bad, _) = svc.handle(
            "GET",
            "/v1/voice/health",
            "Bearer wrong",
            &[],
        );
        let (s_empty, _) = svc.handle(
            "GET",
            "/v1/voice/health",
            "Bearer ",
            &[],
        );
        assert_eq!(s_new, 200);
        assert_eq!(s_old, 200);
        assert_eq!(s_bad, 401);
        assert_eq!(s_empty, 401);
        // 💡 previous_token が空なら旧トークンは無効
        let svc_single = service(false);
        let (s_none, _) = svc_single.handle(
            "GET",
            "/v1/voice/health",
            "Bearer old-secret",
            &[],
        );
        assert_eq!(s_none, 401);
    }

    #[test]
    fn sidecar_health_extended_fields() {
        struct DetailedBackend;
        impl SidecarBackend for DetailedBackend {
            fn ready(&self) -> bool {
                false
            }
            fn health_snapshot(&self) -> SidecarHealthSnapshot {
                SidecarHealthSnapshot {
                    gateway_connected: true,
                    active_guilds: 2,
                    dave_required_guilds: 1,
                    last_error: "Discord APIエラー（GET 401）: 401: Unauthorized".to_string(),
                    failed: true,
                }
            }
            fn execute(&self, _request: &SidecarRequest) -> Result<JVal, String> {
                Ok(JVal::obj(vec![]))
            }
        }
        let svc = SidecarService {
            token: "secret".to_string(),
            previous_token: String::new(),
            backend: Arc::new(DetailedBackend),
            events: Arc::new(SidecarEvents::new()),
            recording_enabled: false,
            allowed_guilds: std::collections::HashSet::new(),
            execute_timeout: std::time::Duration::from_secs(5),
            started_at: Instant::now(),
        };
        let (status, body) = svc.handle(
            "GET",
            "/v1/voice/health",
            "Bearer secret",
            &[],
        );
        assert_eq!(status, 200);
        assert_eq!(body.get("ok"), Some(&JVal::Bool(true)));
        assert_eq!(body.get("name").and_then(|v| v.as_str()), Some("health"));
        assert_eq!(body.get("status").and_then(|v| v.as_str()), Some("error"));
        assert_eq!(body.get("version").and_then(|v| v.as_str()), Some(SABA_VERSION));
        assert_eq!(body.get("gateway_connected"), Some(&JVal::Bool(true)));
        assert_eq!(body.get("active_guilds").and_then(|v| v.as_f64()), Some(2.0));
        assert_eq!(body.get("dave_required_guilds").and_then(|v| v.as_f64()), Some(1.0));
        assert!(body.get("uptime_sec").is_some());
        assert!(body.get("ffmpeg_available").is_some());
        assert!(body
            .get("last_error")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .contains("401"));
        assert!(body.get("rss_bytes").is_some());
    }

    #[test]
    fn sidecar_verify_token_retry_policy() {
        let shutdown = AtomicBool::new(false);
        let mut calls = 0usize;
        let mut delays = Vec::new();
        // 💡 恒久エラー（401）は即時終了しリトライしない
        let err = verify_token_with_retry(
            4,
            std::time::Duration::from_millis(10),
            &shutdown,
            || {
                calls += 1;
                Err("Discord APIエラー（GET 401）: 401: Unauthorized".to_string())
            },
            |d| delays.push(d),
        )
        .unwrap_err();
        assert_eq!(calls, 1);
        assert!(delays.is_empty());
        assert!(err.contains("401"));
        // 💡 一時エラーは指数バックオフで有限回リトライし回復できる
        let mut calls = 0usize;
        let mut delays = Vec::new();
        let ok = verify_token_with_retry(
            4,
            std::time::Duration::from_millis(10),
            &shutdown,
            || {
                calls += 1;
                if calls < 3 {
                    Err("Discord APIへ接続できません: timeout".to_string())
                } else {
                    Ok("12345".to_string())
                }
            },
            |d| delays.push(d),
        )
        .unwrap();
        assert_eq!(ok, "12345");
        assert_eq!(calls, 3);
        assert_eq!(
            delays,
            vec![
                std::time::Duration::from_millis(10),
                std::time::Duration::from_millis(20),
            ]
        );
        // 💡 有限回数すべて失敗した場合はErrを返す
        let mut calls = 0usize;
        let err = verify_token_with_retry(
            3,
            std::time::Duration::from_millis(1),
            &shutdown,
            || {
                calls += 1;
                Err("Discord APIエラー（GET 503）: unavailable".to_string())
            },
            |_| {},
        )
        .unwrap_err();
        assert_eq!(calls, 3);
        assert!(err.contains("503"));
    }

    #[test]
    fn sidecar_connection_limit_and_chunked_rejection() {
        use io::{Read, Write};
        // 💡 接続上限ガードが上限で拒否しDropで解放すること
        let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let g1 = try_acquire_sidecar_connection(&active, 2).unwrap();
        let g2 = try_acquire_sidecar_connection(&active, 2).unwrap();
        assert!(try_acquire_sidecar_connection(&active, 2).is_none());
        drop(g1);
        let g3 = try_acquire_sidecar_connection(&active, 2).unwrap();
        drop(g2);
        drop(g3);
        assert_eq!(active.load(Ordering::SeqCst), 0);

        // 💡 Transfer-Encoding: chunked は 411 を返すこと
        let svc = Arc::new(service(false));
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = {
            let svc = svc.clone();
            std::thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                serve_sidecar_connection(stream, &svc);
            })
        };
        let mut client = std::net::TcpStream::connect(addr).unwrap();
        client
            .write_all(
                b"POST /v1/voice HTTP/1.1\r\nHost: 127.0.0.1\r\n\
                  Authorization: Bearer secret\r\n\
                  Transfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
            )
            .unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        server.join().unwrap();
        assert!(response.starts_with("HTTP/1.1 411 "), "{}", response);

        // 💡 起動失敗フラグ立上時に accept ループが終了コード 1 を返すこと
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let failed = Arc::new(AtomicBool::new(true));
        let code = run_sidecar_accept_loop(
            listener,
            svc.clone(),
            failed,
            4,
            || false,
        );
        assert_eq!(code, 1);
        // 💡 停止要求時に accept ループが終了コード 0 を返すこと
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let failed = Arc::new(AtomicBool::new(false));
        let code = run_sidecar_accept_loop(
            listener,
            svc,
            failed,
            4,
            || true,
        );
        assert_eq!(code, 0);
    }
}
