// 📌 IR v5実接続ホスト（Discord REST・添付・action文・実HTTP）
// 💡 共有状態（Botとホスト境界で分け合う）
struct LiveState {
    rest: Rest,
    app_id: String,
    user_id: String,
    channels_by_name: HashMap<String, String>,
    guild_cache: HashMap<String, Value>,
    channel_cache: HashMap<String, Value>,
    known_guilds: std::collections::HashSet<String>,
    ready_done: bool,
    voice_states: HashMap<String, Value>,
    presence_tx: Option<std::sync::mpsc::Sender<String>>,
    current: Option<Target>,
}

impl LiveState {
    // 💡 共有状態を作る
    fn new(rest: Rest) -> LiveState {
        LiveState {
            rest,
            app_id: String::new(),
            user_id: String::new(),
            channels_by_name: HashMap::new(),
            guild_cache: HashMap::new(),
            channel_cache: HashMap::new(),
            known_guilds: std::collections::HashSet::new(),
            ready_done: false,
            voice_states: HashMap::new(),
            presence_tx: None,
            current: None,
        }
    }
}

// 💡 権限名の一覧（ビット順）
const PERMISSION_NAMES: &[&str] = &[
    "create_instant_invite", "kick_members", "ban_members",
    "administrator", "manage_channels", "manage_guild",
    "add_reactions", "view_audit_log", "priority_speaker",
    "stream", "view_channel", "send_messages", "send_tts_messages",
    "manage_messages", "embed_links", "attach_files",
    "read_message_history", "mention_everyone",
    "use_external_emojis", "view_guild_insights", "connect",
    "speak", "mute_members", "deafen_members", "move_members",
    "use_voice_activation", "change_nickname", "manage_nicknames",
    "manage_roles", "manage_webhooks", "manage_expressions",
    "use_application_commands", "request_to_speak",
    "manage_events", "manage_threads", "create_public_threads",
    "create_private_threads", "use_external_stickers",
    "send_messages_in_threads", "use_embedded_activities",
    "moderate_members", "use_soundboard", "create_expressions",
    "create_events", "use_external_sounds", "send_voice_messages",
    "set_voice_channel_status", "send_polls", "use_external_apps",
    "pin_messages", "bypass_slowmode",
];

// 💡 権限ビット文字列を権限名リストにする
fn permission_names(bits_text: &str) -> Vec<String> {
    let bits: u64 = bits_text.parse().unwrap_or(0);
    PERMISSION_NAMES
        .iter()
        .filter(|name| {
            permission_bit(name)
                .map(|bit| bits & (1u64 << bit) != 0)
                .unwrap_or(false)
        })
        .map(|name| name.to_string())
        .collect()
}

// 💡 Botの実効権限名をギルド生データから出す
fn bot_permission_names(guild: &Value, user_id: &str) -> Vec<String> {
    let guild_id = field_text(guild, "id");
    let mut role_bits: HashMap<String, u64> = HashMap::new();
    for role in list_field(guild, "roles") {
        role_bits.insert(
            field_text(&role, "id"),
            field_text(&role, "permissions").parse().unwrap_or(0),
        );
    }
    for member in list_field(guild, "members") {
        if field_text(&field(&member, "user"), "id") == user_id {
            let mut bits =
                role_bits.get(&guild_id).copied().unwrap_or(0);
            for role_id in list_field(&member, "roles") {
                bits |= role_bits
                    .get(&to_text(&role_id))
                    .copied()
                    .unwrap_or(0);
            }
            return permission_names(&bits.to_string());
        }
    }
    Vec::new()
}

// 💡 チャンネル種別番号を名前へ
fn channel_type_name(raw: &Value) -> String {
    match raw.as_num().map(|n| n as i64) {
        Some(0) => "text".to_string(),
        Some(1) => "dm".to_string(),
        Some(2) => "voice".to_string(),
        Some(3) => "group_dm".to_string(),
        Some(4) => "category".to_string(),
        Some(5) => "announcement".to_string(),
        Some(10) => "announcement_thread".to_string(),
        Some(11) => "public_thread".to_string(),
        Some(12) => "private_thread".to_string(),
        Some(13) => "stage".to_string(),
        Some(15) => "forum".to_string(),
        Some(16) => "media".to_string(),
        _ => {
            let text = to_text(raw);
            if text.is_empty() {
                "text".to_string()
            } else {
                text
            }
        }
    }
}

// 💡 Discordチャンネルをレコードにする
fn channel_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let overwrites: Vec<Value> =
        list_field(raw, "permission_overwrites")
            .iter()
            .map(|item| {
                obj(vec![
                    ("id", text_value(&field_text(item, "id"))),
                    ("type", field(item, "type")),
                    (
                        "allow",
                        text_value(&field_text(item, "allow")),
                    ),
                    ("deny", text_value(&field_text(item, "deny"))),
                ])
            })
            .collect();
    let parent = field_text(raw, "parent_id");
    obj(vec![
        ("id", text_value(&field_text(raw, "id"))),
        ("name", text_value(&field_text(raw, "name"))),
        ("type", text_value(&channel_type_name(&field(raw, "type")))),
        (
            "parent_id",
            if parent.is_empty() {
                Value::Null
            } else {
                text_value(&parent)
            },
        ),
        (
            "mention",
            text_value(&format!("<#{}>", field_text(raw, "id"))),
        ),
        (
            "position",
            Value::Num(field(raw, "position").as_num().unwrap_or(0.0)),
        ),
        ("topic", text_value(&field_text(raw, "topic"))),
        (
            "voice",
            Value::Bool(matches!(
                field(raw, "type").as_num().map(|n| n as i64),
                Some(2) | Some(13)
            ) || matches!(
                channel_type_name(&field(raw, "type")).as_str(),
                "voice" | "stage_voice" | "stage"
            )),
        ),
        ("guild_id", text_value(&field_text(raw, "guild_id"))),
        ("overwrites", Value::list(overwrites)),
        ("nsfw", Value::Bool(bool_field(raw, "nsfw"))),
        (
            "slowmode",
            Value::Num(
                field(raw, "rate_limit_per_user")
                    .as_num()
                    .unwrap_or(0.0),
            ),
        ),
    ])
}

// 💡 Discordロールをレコードにする
fn role_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let color = field(raw, "color").as_num().unwrap_or(0.0) as i64;
    obj(vec![
        ("id", text_value(&field_text(raw, "id"))),
        ("name", text_value(&field_text(raw, "name"))),
        (
            "mention",
            text_value(&format!("<@&{}>", field_text(raw, "id"))),
        ),
        (
            "position",
            Value::Num(field(raw, "position").as_num().unwrap_or(0.0)),
        ),
        ("color", text_value(&format!("#{:06X}", color & 0xffffff))),
        (
            "permissions",
            Value::list(
                permission_names(&field_text(raw, "permissions"))
                    .iter()
                    .map(|name| text_value(name))
                    .collect(),
            ),
        ),
        ("hoist", Value::Bool(bool_field(raw, "hoist"))),
        ("mentionable", Value::Bool(bool_field(raw, "mentionable"))),
        ("managed", Value::Bool(bool_field(raw, "managed"))),
        ("kind", text_value("role")),
    ])
}

// 💡 Discord絵文字をレコードにする
fn emoji_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let id = field_text(raw, "id");
    let name = field_text(raw, "name");
    let mention = if id.is_empty() {
        name.clone()
    } else if bool_field(raw, "animated") {
        format!("<a:{}:{}>", name, id)
    } else {
        format!("<:{}:{}>", name, id)
    };
    obj(vec![
        ("id", text_value(&id)),
        ("name", text_value(&name)),
        ("mention", text_value(&mention)),
        ("animated", Value::Bool(bool_field(raw, "animated"))),
    ])
}

// 💡 Discord添付をレコードにする
fn attachment_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let mut filename = field_text(raw, "filename");
    if filename.is_empty() {
        filename = field_text(raw, "name");
    }
    obj(vec![
        ("id", text_value(&field_text(raw, "id"))),
        ("name", text_value(&filename)),
        ("filename", text_value(&filename)),
        ("url", text_value(&field_text(raw, "url"))),
        (
            "size",
            Value::Num(field(raw, "size").as_num().unwrap_or(0.0)),
        ),
        (
            "spoiler",
            Value::Bool(filename.starts_with("SPOILER_")),
        ),
        ("description", text_value(&field_text(raw, "description"))),
        (
            "content_type",
            text_value(&field_text(raw, "content_type")),
        ),
        ("kind", text_value("attachment")),
    ])
}

// 💡 Discord招待をレコードにする
fn invite_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let code = field_text(raw, "code");
    let out = obj(vec![
        ("code", text_value(&code)),
        (
            "uses",
            Value::Num(field(raw, "uses").as_num().unwrap_or(0.0)),
        ),
        (
            "max_uses",
            Value::Num(field(raw, "max_uses").as_num().unwrap_or(0.0)),
        ),
        (
            "max_age",
            Value::Num(field(raw, "max_age").as_num().unwrap_or(0.0)),
        ),
        ("temporary", Value::Bool(bool_field(raw, "temporary"))),
        ("url", text_value(&format!("https://discord.gg/{}", code))),
    ]);
    let channel = field(raw, "channel");
    if channel.is_object() {
        out.set("channel", channel_record(&channel));
    }
    let inviter = field(raw, "inviter");
    if inviter.is_object() {
        out.set("inviter", Bot::user_context(&inviter));
    }
    let guild = field(raw, "guild");
    if guild.is_object() {
        out.set("guild_id", text_value(&field_text(&guild, "id")));
    }
    out
}

// 💡 メンバーをレコードにする（ロール・権限付き）
fn member_record(member: &Value, user: &Value, guild: &Value) -> Value {
    let record = Bot::user_context(user);
    let role_ids: Vec<Value> = list_field(member, "roles");
    let mut roles: Vec<Value> = Vec::new();
    let guild_id = field_text(guild, "id");
    let mut bits: u64 = 0;
    let mut have_bits = false;
    for role in list_field(guild, "roles") {
        let role_id = field_text(&role, "id");
        let role_bits: u64 =
            field_text(&role, "permissions").parse().unwrap_or(0);
        if role_id == guild_id {
            bits |= role_bits;
            have_bits = true;
        }
        if role_ids.iter().any(|id| to_text(id) == role_id) {
            bits |= role_bits;
            have_bits = true;
            roles.push(role_record(&role));
        }
    }
    if let Ok(member_bits) =
        field_text(member, "permissions").parse::<u64>()
    {
        bits = member_bits;
        have_bits = true;
    }
    record.set("roles", Value::list(roles));
    record.set("role_ids", Value::list(role_ids));
    record.set(
        "permissions",
        Value::list(if have_bits {
            permission_names(&bits.to_string())
                .iter()
                .map(|name| text_value(name))
                .collect()
        } else {
            Vec::new()
        }),
    );
    let nick = field_text(member, "nick");
    if !nick.is_empty() {
        record.set("display_name", text_value(&nick));
        record.set("nick", text_value(&nick));
    }
    record
}

// 💡 GUILD_CREATE全体をギルドレコードにする
fn guild_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let guild_id = field_text(raw, "id");
    let channels: Vec<Value> = list_field(raw, "channels")
        .iter()
        .map(|channel| {
            let copied = channel.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            channel_record(&copied)
        })
        .collect();
    let roles: Vec<Value> = list_field(raw, "roles")
        .iter()
        .map(role_record)
        .collect();
    let members: Vec<Value> = list_field(raw, "members")
        .iter()
        .map(|member| {
            member_record(member, &field(member, "user"), raw)
        })
        .collect();
    let owner = field_text(raw, "owner_id");
    obj(vec![
        ("id", text_value(&guild_id)),
        ("name", text_value(&field_text(raw, "name"))),
        ("channels", Value::list(channels)),
        ("roles", Value::list(roles)),
        ("members", Value::list(members)),
        (
            "owner_id",
            if owner.is_empty() {
                Value::Null
            } else {
                text_value(&owner)
            },
        ),
        (
            "member_count",
            Value::Num(
                field(raw, "member_count").as_num().unwrap_or(0.0),
            ),
        ),
    ])
}

// 💡 Discordメッセージをレコードにする
fn message_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let author = field(raw, "author");
    let attachments: Vec<Value> = list_field(raw, "attachments")
        .iter()
        .map(attachment_record)
        .collect();
    let embeds = embed_list(raw);
    let record = obj(vec![
        ("id", text_value(&field_text(raw, "id"))),
        ("content", text_value(&field_text(raw, "content"))),
        ("author", Bot::user_context(&author)),
        (
            "channel_id",
            text_value(&field_text(raw, "channel_id")),
        ),
        ("guild_id", text_value(&field_text(raw, "guild_id"))),
        (
            "attachment_count",
            Value::Num(attachments.len() as f64),
        ),
        ("attachments", Value::list(attachments)),
        ("embed_count", Value::Num(embeds.len() as f64)),
        ("embeds", Value::list(embeds)),
        ("created_at", text_value(&field_text(raw, "timestamp"))),
        ("pinned", Value::Bool(bool_field(raw, "pinned"))),
    ]);
    let referenced = field(raw, "referenced_message");
    if referenced.is_object() {
        record.set("referenced_message", message_record(&referenced));
    }
    record
}

// 💡 汎用レコードへname・urlを補う
fn generic_record(raw: &Value, name: &str) -> Value {
    let out = if raw.is_object() {
        raw.deep_clone()
    } else {
        Value::empty_object()
    };
    if out.get("name").is_none() {
        out.set("name", text_value(name));
    }
    let code = field_text(&out, "code");
    if !code.is_empty() && out.get("url").is_none() {
        out.set(
            "url",
            text_value(&format!("https://discord.gg/{}", code)),
        );
    }
    out
}

// 💡 引数からIDを取り出す
fn arg_id(value: &Value) -> String {
    if value.is_object() {
        for key in ["id", "code", "name"] {
            let text = field_text(value, key);
            if !text.is_empty() {
                return text;
            }
        }
        return String::new();
    }
    let text = to_text(value).trim().to_string();
    for prefix in ["<@&", "<@!", "<@", "<#"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            return rest.trim_end_matches('>').to_string();
        }
    }
    text
}

// 💡 文脈と届け先からギルドIDを取る
fn context_guild_id(context: &Value, target: Option<&Target>) -> String {
    let id = field_text(&field(context, "guild"), "id");
    if !id.is_empty() && id != "dm" {
        return id;
    }
    target
        .and_then(|t| t.guild_id.clone())
        .unwrap_or_default()
}

// 💡 文脈と届け先からチャンネルIDを取る
fn context_channel_id(
    context: &Value,
    target: Option<&Target>,
) -> String {
    let id = field_text(&field(context, "channel"), "id");
    if !id.is_empty() {
        return id;
    }
    target
        .and_then(|t| t.channel_id.clone())
        .unwrap_or_default()
}

// 💡 オプション値を文字列で取る
fn option_text(options: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(value) = options.get(key) {
            if !matches!(value, Value::Null) {
                return to_text(&value);
            }
        }
    }
    String::new()
}

// 💡 オプション値を数値で取る
fn option_number(options: &Value, fallback: f64, keys: &[&str]) -> f64 {
    for key in keys {
        if let Some(value) = options.get(key) {
            if let Some(number) = value.as_num() {
                return number;
            }
        }
    }
    fallback
}

// 💡 名前・IDで一覧から探す
fn find_record(rows: &[Value], wanted: &str) -> Value {
    for row in rows {
        if field_text(row, "id") == wanted
            || field_text(row, "name") == wanted
        {
            return row.clone();
        }
    }
    Value::Null
}

// 📌 REST拡張（監査理由・multipart）
impl Rest {
    // 💡 監査ログ理由付きでAPIを呼ぶ
    fn request_reason(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        reason: &str,
    ) -> Result<Value, String> {
        if reason.is_empty() {
            return self.request(method, path, body);
        }
        self.request_headers(
            method,
            path,
            body,
            &[("X-Audit-Log-Reason", reason)],
        )
    }

    // 💡 追加ヘッダ付きでAPIを呼ぶ（429は最大3回）
    fn request_headers(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        headers: &[(&str, &str)],
    ) -> Result<Value, String> {
        let url = format!("{}{}", self.base, path);
        let payload = body.map(|value| to_serde(value).to_string());
        for attempt in 0..3 {
            macro_rules! send_req {
                ($builder:expr) => {{
                    let mut builder = $builder
                        .header(
                            "Authorization",
                            &format!("Bot {}", self.token),
                        )
                        .header(
                            "User-Agent",
                            "DiscordBot (sabalang-rust-runtime, 0.1.0)",
                        );
                    for (name, value) in headers {
                        builder = builder.header(*name, *value);
                    }
                    match &payload {
                        Some(payload) => builder
                            .header("Content-Type", "application/json")
                            .send(payload.as_str()),
                        None => builder.send(""),
                    }
                }};
            }
            let response = match method {
                "GET" => {
                    let mut builder = self
                        .agent
                        .get(&url)
                        .header(
                            "Authorization",
                            &format!("Bot {}", self.token),
                        )
                        .header(
                            "User-Agent",
                            "DiscordBot (sabalang-rust-runtime, 0.1.0)",
                        );
                    for (name, value) in headers {
                        builder = builder.header(*name, *value);
                    }
                    builder.call()
                }
                "POST" => send_req!(self.agent.post(&url)),
                "PUT" => send_req!(self.agent.put(&url)),
                "PATCH" => send_req!(self.agent.patch(&url)),
                "DELETE" => {
                    let mut builder = self
                        .agent
                        .delete(&url)
                        .header(
                            "Authorization",
                            &format!("Bot {}", self.token),
                        )
                        .header(
                            "User-Agent",
                            "DiscordBot (sabalang-rust-runtime, 0.1.0)",
                        );
                    for (name, value) in headers {
                        builder = builder.header(*name, *value);
                    }
                    match &payload {
                        Some(payload) => {
                            let mut request =
                                ureq::http::Request::builder()
                                    .method("DELETE")
                                    .uri(&url)
                                    .header(
                                        "Authorization",
                                        format!(
                                            "Bot {}",
                                            self.token
                                        ),
                                    )
                                    .header(
                                        "User-Agent",
                                        "DiscordBot \
                                         (sabalang-rust-runtime, 0.1.0)",
                                    )
                                    .header(
                                        "Content-Type",
                                        "application/json",
                                    );
                            for (name, value) in headers {
                                request = request.header(*name, *value);
                            }
                            match request.body(payload.clone()) {
                                Ok(request) => {
                                    self.agent.run(request)
                                }
                                Err(_) => builder.call(),
                            }
                        }
                        None => builder.call(),
                    }
                }
                _ => {
                    return Err(format!(
                        "対応していないHTTPメソッドです: {}",
                        method
                    ))
                }
            };
            let mut response = response.map_err(|error| {
                format!("Discord APIへ接続できません: {}", error)
            })?;
            let status = response.status().as_u16();
            let raw = response
                .body_mut()
                .read_to_string()
                .unwrap_or_default();
            if status == 429 && attempt < 2 {
                let wait = serde_json::from_str::<serde_json::Value>(
                    &raw,
                )
                .ok()
                .and_then(|v| v.get("retry_after")?.as_f64())
                .unwrap_or(1.0)
                .clamp(0.1, 60.0);
                std::thread::sleep(Duration::from_secs_f64(wait));
                continue;
            }
            if !(200..300).contains(&status) {
                let detail =
                    serde_json::from_str::<serde_json::Value>(&raw)
                        .ok()
                        .and_then(|v| {
                            v.get("message")?
                                .as_str()
                                .map(|m| m.to_string())
                        })
                        .unwrap_or_else(|| {
                            raw.chars().take(200).collect()
                        });
                return Err(format!(
                    "Discord APIエラー（{} {}）: {}",
                    method, status, detail
                ));
            }
            if raw.trim().is_empty() {
                return Ok(Value::Null);
            }
            return Ok(
                serde_json::from_str::<serde_json::Value>(&raw)
                    .map(|v| from_serde(&v))
                    .unwrap_or(Value::Null),
            );
        }
        Err("Discord APIのレート制限で実行できませんでした。".to_string())
    }

    // 💡 multipart（payload_json＋files）でAPIを呼ぶ
    fn request_multipart(
        &self,
        method: &str,
        path: &str,
        body: &Value,
        files: &[(String, Vec<u8>)],
    ) -> Result<Value, String> {
        let boundary = format!(
            "sabalang-{}-{}",
            process::id(),
            now_seconds() as i64
        );
        let mut data: Vec<u8> = Vec::new();
        let push = |data: &mut Vec<u8>, text: &str| {
            data.extend_from_slice(text.as_bytes());
        };
        push(&mut data, &format!("--{}\r\n", boundary));
        push(
            &mut data,
            "Content-Disposition: form-data; \
             name=\"payload_json\"\r\nContent-Type: \
             application/json\r\n\r\n",
        );
        push(&mut data, &to_serde(body).to_string());
        push(&mut data, "\r\n");
        for (index, (filename, bytes)) in files.iter().enumerate() {
            push(&mut data, &format!("--{}\r\n", boundary));
            push(
                &mut data,
                &format!(
                    "Content-Disposition: form-data; \
                     name=\"files[{}]\"; filename=\"{}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n",
                    index,
                    filename.replace('"', "")
                ),
            );
            data.extend_from_slice(bytes);
            push(&mut data, "\r\n");
        }
        push(&mut data, &format!("--{}--\r\n", boundary));
        let url = format!("{}{}", self.base, path);
        for attempt in 0..3 {
            macro_rules! send_mp {
                ($builder:expr) => {
                    $builder
                        .header(
                            "Authorization",
                            &format!("Bot {}", self.token),
                        )
                        .header(
                            "User-Agent",
                            "DiscordBot (sabalang-rust-runtime, 0.1.0)",
                        )
                        .header(
                            "Content-Type",
                            &format!(
                                "multipart/form-data; boundary={}",
                                boundary
                            ),
                        )
                        .send(&data[..])
                };
            }
            let response = match method {
                "POST" => send_mp!(self.agent.post(&url)),
                "PATCH" => send_mp!(self.agent.patch(&url)),
                "PUT" => send_mp!(self.agent.put(&url)),
                _ => {
                    return Err(format!(
                        "multipartは{}では使えません。",
                        method
                    ))
                }
            };
            let mut response = response.map_err(|error| {
                format!("Discord APIへ接続できません: {}", error)
            })?;
            let status = response.status().as_u16();
            let raw = response
                .body_mut()
                .read_to_string()
                .unwrap_or_default();
            if status == 429 && attempt < 2 {
                let wait = serde_json::from_str::<serde_json::Value>(
                    &raw,
                )
                .ok()
                .and_then(|v| v.get("retry_after")?.as_f64())
                .unwrap_or(1.0)
                .clamp(0.1, 60.0);
                std::thread::sleep(Duration::from_secs_f64(wait));
                continue;
            }
            if !(200..300).contains(&status) {
                return Err(format!(
                    "Discord APIエラー（{} {}）: {}",
                    method,
                    status,
                    raw.chars().take(200).collect::<String>()
                ));
            }
            if raw.trim().is_empty() {
                return Ok(Value::Null);
            }
            return Ok(
                serde_json::from_str::<serde_json::Value>(&raw)
                    .map(|v| from_serde(&v))
                    .unwrap_or(Value::Null),
            );
        }
        Err("Discord APIのレート制限で実行できませんでした。".to_string())
    }
}

// 📌 添付ファイル（作業ディレクトリ配下の相対パスだけ）
const SEND_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "mp4", "webm",
    "mov", "m4v", "mp3", "wav", "ogg", "opus", "m4a", "flac",
    "pdf", "txt", "md", "csv", "json", "zip", "log",
];

// 💡 添付記述子からファイル名を取る
fn attachment_filename(attachment: &Value) -> String {
    for key in ["filename", "name", "url"] {
        let raw = field_text(attachment, key);
        if raw.is_empty() {
            continue;
        }
        let normalized = raw.replace('\\', "/");
        let base = normalized
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("");
        if !base.is_empty() && base != "." {
            if bool_field(attachment, "spoiler")
                && !base.starts_with("SPOILER_")
            {
                return format!("SPOILER_{}", base);
            }
            return base.to_string();
        }
    }
    "file".to_string()
}

// 🔐 相対パスを作業ディレクトリ配下へ限定する
fn safe_local_path(raw: &str) -> Result<(PathBuf, String), String> {
    if raw.is_empty()
        || raw.contains("://")
        || Path::new(raw).is_absolute()
        || raw.starts_with('~')
    {
        return Err(format!(
            "ファイルは作業ディレクトリ配下の相対パスで指定してください: {}",
            raw
        ));
    }
    let mut clean = PathBuf::new();
    for part in Path::new(raw).components() {
        match part {
            std::path::Component::Normal(part) => clean.push(part),
            std::path::Component::CurDir => {}
            _ => {
                return Err(format!(
                    "作業ディレクトリの外のファイルは使えません: {}",
                    raw
                ))
            }
        }
    }
    let ext = clean
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if !SEND_EXTENSIONS.contains(&ext.as_str()) {
        return Err(format!(
            "この拡張子のファイルは送信できません: {}",
            raw
        ));
    }
    let cwd = env::current_dir()
        .map_err(|_| "作業ディレクトリを読めません。".to_string())?;
    let full = cwd.join(&clean);
    if !full.starts_with(&cwd) {
        return Err(format!(
            "作業ディレクトリの外のファイルは使えません: {}",
            raw
        ));
    }
    Ok((full, clean.to_string_lossy().into_owned()))
}

// 💡 local_file・spoiler_fileの実接続記述子を作る
fn local_file_record(
    name: &str,
    args: &[Value],
) -> Result<Value, String> {
    let first = args
        .first()
        .ok_or_else(|| format!("{} にはパスが必要です。", name))?;
    let raw = attachment_label(first);
    let (full, clean) = safe_local_path(&raw)?;
    let meta = fs::metadata(&full).map_err(|_| {
        format!("ファイルが見つかりません: {}", raw)
    })?;
    if meta.is_dir() {
        return Err(format!("ファイルが見つかりません: {}", raw));
    }
    let options = args.get(1).cloned().unwrap_or(Value::Null);
    let max_size = option_number(&options, 25000000.0, &["max_size"])
        as u64;
    if meta.len() > max_size {
        return Err(format!(
            "ファイルが大きすぎます: {}（上限 {} バイト）",
            raw, max_size
        ));
    }
    let mut filename = Path::new(&clean)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let mut spoiler = name == "spoiler_file";
    let wanted = field_text(&options, "filename");
    if !wanted.is_empty() {
        filename = Path::new(&wanted)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(filename);
    }
    if bool_field(&options, "spoiler") {
        spoiler = true;
    }
    if spoiler && !filename.starts_with("SPOILER_") {
        filename = format!("SPOILER_{}", filename);
    }
    let record = obj(vec![
        ("id", text_value(&clean)),
        ("name", text_value(&filename)),
        ("filename", text_value(&filename)),
        ("url", text_value(&clean)),
        ("size", Value::Num(meta.len() as f64)),
        ("spoiler", Value::Bool(spoiler)),
        ("kind", text_value("local_file")),
        ("path", text_value(&clean)),
    ]);
    let description = field_text(&options, "description");
    if !description.is_empty() {
        record.set("description", text_value(&description));
    }
    Ok(record)
}

// 💡 payload添付を実ファイルとして読む
fn attachment_files(
    action: &Value,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let payload = field(action, "payload");
    let mut files = Vec::new();
    for attachment in list_field(&payload, "attachments") {
        if !attachment.is_object() {
            return Err(
                "添付は local_file(...) で指定してください。".to_string(),
            );
        }
        let mut raw = field_text(&attachment, "path");
        if raw.is_empty() {
            raw = field_text(&attachment, "url");
        }
        let (full, _) = safe_local_path(&raw)?;
        let meta = fs::metadata(&full).map_err(|_| {
            format!("添付ファイルが見つかりません: {}", raw)
        })?;
        if meta.is_dir() || meta.len() > 25000000 {
            return Err(format!(
                "添付ファイルが大きすぎます: {}",
                raw
            ));
        }
        let data = fs::read(&full).map_err(|_| {
            format!("添付ファイルを読めません: {}", raw)
        })?;
        files.push((attachment_filename(&attachment), data));
    }
    Ok(files)
}

// 🔐 Discord CDN添付だけをダウンロードする
fn download_attachment_record(
    args: &[Value],
) -> Result<Value, String> {
    if args.len() < 2 {
        return Err(
            "download_attachment には添付と保存先が必要です。"
                .to_string(),
        );
    }
    let source_url = if args[0].is_object() {
        field_text(&args[0], "url")
    } else {
        to_text(&args[0])
    };
    let host = source_url
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("");
    if host != "cdn.discordapp.com"
        && host != "media.discordapp.net"
    {
        return Err(
            "download_attachment はDiscord添付URLだけ保存できます。"
                .to_string(),
        );
    }
    let dest_raw = to_text(&args[1]);
    let (full, clean) = safe_local_path(&dest_raw)?;
    let options = args.get(2).cloned().unwrap_or(Value::Null);
    let max_size = option_number(&options, 10000000.0, &["max_size"])
        as usize;
    if full.exists() && !bool_field(&options, "overwrite") {
        return Err(format!(
            "保存先が既にあります: {}（overwrite指定で上書きできます）",
            dest_raw
        ));
    }
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(30)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent.get(&source_url).call().map_err(|_| {
        "添付をダウンロードできませんでした。".to_string()
    })?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!(
            "添付をダウンロードできませんでした（HTTP {}）。",
            status
        ));
    }
    let data = response
        .body_mut()
        .with_config()
        .limit((max_size + 1) as u64)
        .read_to_vec()
        .map_err(|_| "添付を読めませんでした。".to_string())?;
    if data.len() > max_size {
        return Err(format!(
            "添付が大きすぎます（上限 {} バイト）。",
            max_size
        ));
    }
    if let Some(parent) = full.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&full, &data)
        .map_err(|_| "添付を保存できませんでした。".to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(
            &full,
            fs::Permissions::from_mode(0o600),
        );
    }
    local_file_record("local_file", &[text_value(&clean)])
}

// 💡 画像等をdata URIにする
fn image_data_uri(arg: &Value) -> Result<String, String> {
    let raw = attachment_label(arg);
    let (full, _) = safe_local_path(&raw)?;
    let data = fs::read(&full)
        .map_err(|_| format!("ファイルが見つかりません: {}", raw))?;
    if data.len() > 1048576 {
        return Err(format!("画像ファイルが大きすぎます: {}", raw));
    }
    let ext = full
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        _ => "application/octet-stream",
    };
    Ok(format!(
        "data:{};base64,{}",
        mime,
        base64_encode(&data)
    ))
}

// 💡 base64符号化（依存を増やさない）
fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [
            chunk[0] as u32,
            *chunk.get(1).unwrap_or(&0) as u32,
            *chunk.get(2).unwrap_or(&0) as u32,
        ];
        let n = (b[0] << 16) | (b[1] << 8) | b[2];
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

// 💡 添付があればmultipart、無ければJSONで送る
fn send_message_files(
    rest: &Rest,
    path: &str,
    body: &Value,
    action: &Value,
) -> Result<Value, String> {
    send_message_files_method(rest, "POST", path, body, action)
}

// 💡 メソッド指定で添付付き送信する
fn send_message_files_method(
    rest: &Rest,
    method: &str,
    path: &str,
    body: &Value,
    action: &Value,
) -> Result<Value, String> {
    let files = attachment_files(action)?;
    if files.is_empty() {
        rest.request(method, path, Some(body))
    } else {
        rest.request_multipart(method, path, body, &files)
    }
}

impl Bot {
    // 💡 添付付きインタラクション応答
    fn interaction_reply_files(
        &self,
        interaction: &mut Interaction,
        body: Value,
        ephemeral: bool,
        update: bool,
        action: &Value,
    ) -> Result<(), String> {
        let files = attachment_files(action)?;
        if files.is_empty() {
            return self.interaction_reply(
                interaction, body, ephemeral, update,
            );
        }
        let app_id = self.state.borrow().app_id.clone();
        if update && !interaction.responded {
            remove_flags(&body, 4096);
            let callback = obj(vec![
                ("type", Value::Num(7.0)),
                ("data", body),
            ]);
            self.state.borrow().rest.request_multipart(
                "POST",
                &format!(
                    "/interactions/{}/{}/callback",
                    interaction.id, interaction.token
                ),
                &callback,
                &files,
            )?;
            interaction.responded = true;
            return Ok(());
        }
        if !interaction.responded && !interaction.deferred {
            if ephemeral {
                add_flags(&body, 64);
            }
            let callback = obj(vec![
                ("type", Value::Num(4.0)),
                ("data", body),
            ]);
            self.state.borrow().rest.request_multipart(
                "POST",
                &format!(
                    "/interactions/{}/{}/callback",
                    interaction.id, interaction.token
                ),
                &callback,
                &files,
            )?;
            interaction.responded = true;
            return Ok(());
        }
        if update {
            remove_flags(&body, 4096);
            self.state.borrow().rest.request_multipart(
                "PATCH",
                &format!(
                    "/webhooks/{}/{}/messages/@original",
                    app_id, interaction.token
                ),
                &body,
                &files,
            )?;
            return Ok(());
        }
        if ephemeral {
            add_flags(&body, 64);
        }
        self.state.borrow().rest.request_multipart(
            "POST",
            &format!("/webhooks/{}/{}", app_id, interaction.token),
            &body,
            &files,
        )?;
        Ok(())
    }
}

// 📌 ホスト境界の実接続実装
struct LiveHost {
    state: Rc<RefCell<LiveState>>,
}

// 💡 チャンネル名をIDへ解決する
fn resolve_channel_state(
    state: &LiveState,
    label: &str,
    fallback: &Option<String>,
) -> Option<String> {
    if is_id(label) {
        return Some(label.to_string());
    }
    if !label.is_empty() {
        if let Some(id) = state.channels_by_name.get(label) {
            return Some(id.clone());
        }
    }
    fallback.clone()
}

// 💡 アクション1件を実行し、送信先とメッセージIDを返す
fn execute_action_free(
    state: &Rc<RefCell<LiveState>>,
    target: &mut Target,
    action: &Value,
) -> Result<(String, String), String> {
    let kind = field_text(action, "kind");
    match kind.as_str() {
        "log" => {
            println!("{}", field_text(action, "text"));
            Ok((String::new(), String::new()))
        }
        "remind" => Ok((String::new(), String::new())),
        "reply" | "followup" | "update" => {
            let body = message_body(action);
            let ephemeral = bool_field(action, "ephemeral");
            if target.interaction.is_some() {
                let app_id = state.borrow().app_id.clone();
                let files = attachment_files(action)?;
                let interaction = target.interaction.as_mut().unwrap();
                let update = kind == "update";
                let response = if update && !interaction.responded {
                    remove_flags(&body, 4096);
                    let callback = obj(vec![
                        ("type", Value::Num(7.0)),
                        ("data", body),
                    ]);
                    let path = format!(
                        "/interactions/{}/{}/callback",
                        interaction.id, interaction.token
                    );
                    let result = if files.is_empty() {
                        state.borrow().rest.request(
                            "POST",
                            &path,
                            Some(&callback),
                        )
                    } else {
                        state.borrow().rest.request_multipart(
                            "POST", &path, &callback, &files,
                        )
                    };
                    interaction.responded = true;
                    result?
                } else if !interaction.responded
                    && !interaction.deferred
                {
                    if ephemeral {
                        add_flags(&body, 64);
                    }
                    let callback = obj(vec![
                        ("type", Value::Num(4.0)),
                        ("data", body),
                    ]);
                    let path = format!(
                        "/interactions/{}/{}/callback",
                        interaction.id, interaction.token
                    );
                    let result = if files.is_empty() {
                        state.borrow().rest.request(
                            "POST",
                            &path,
                            Some(&callback),
                        )
                    } else {
                        state.borrow().rest.request_multipart(
                            "POST", &path, &callback, &files,
                        )
                    };
                    interaction.responded = true;
                    result?
                } else if update {
                    remove_flags(&body, 4096);
                    let path = format!(
                        "/webhooks/{}/{}/messages/@original",
                        app_id, interaction.token
                    );
                    if files.is_empty() {
                        state.borrow().rest.request(
                            "PATCH",
                            &path,
                            Some(&body),
                        )?
                    } else {
                        state.borrow().rest.request_multipart(
                            "PATCH", &path, &body, &files,
                        )?
                    }
                } else {
                    if ephemeral {
                        add_flags(&body, 64);
                    }
                    let path = format!(
                        "/webhooks/{}/{}",
                        app_id, interaction.token
                    );
                    if files.is_empty() {
                        state.borrow().rest.request(
                            "POST",
                            &path,
                            Some(&body),
                        )?
                    } else {
                        state.borrow().rest.request_multipart(
                            "POST", &path, &body, &files,
                        )?
                    }
                };
                return Ok((
                    field_text(&response, "channel_id"),
                    field_text(&response, "id"),
                ));
            }
            let channel = match &target.channel_id {
                Some(channel) => channel.clone(),
                None => {
                    println!("{}", field_text(action, "text"));
                    return Ok((String::new(), String::new()));
                }
            };
            if kind == "reply" {
                if let Some(message_id) = &target.message_id {
                    if !field(&body, "message_reference").is_object()
                    {
                        body.set(
                            "message_reference",
                            obj(vec![(
                                "message_id",
                                text_value(message_id),
                            )]),
                        );
                    }
                }
            }
            if kind == "update" {
                if let Some(message_id) = &target.message_id {
                    remove_flags(&body, 4096);
                    let response = send_message_files_method(
                        &state.borrow().rest,
                        "PATCH",
                        &format!(
                            "/channels/{}/messages/{}",
                            channel, message_id
                        ),
                        &body,
                        action,
                    )?;
                    return Ok((
                        channel,
                        field_text(&response, "id"),
                    ));
                }
            }
            let response = send_message_files(
                &state.borrow().rest,
                &format!("/channels/{}/messages", channel),
                &body,
                action,
            )?;
            Ok((channel, field_text(&response, "id")))
        }
        "send" => {
            let label = field_text(action, "channel");
            let channel = {
                let borrowed = state.borrow();
                resolve_channel_state(
                    &borrowed,
                    &label,
                    &target.channel_id,
                )
            };
            match channel {
                Some(channel) => {
                    let response = send_message_files(
                        &state.borrow().rest,
                        &format!("/channels/{}/messages", channel),
                        &message_body(action),
                        action,
                    )?;
                    Ok((channel, field_text(&response, "id")))
                }
                None => Err(format!(
                    "送信先チャンネルが分かりません: {}",
                    label
                )),
            }
        }
        "edit_message" => {
            let message_id = field_text(action, "target");
            let channel = target.channel_id.clone().ok_or_else(|| {
                "編集先チャンネルが分かりません。".to_string()
            })?;
            if !is_id(&message_id) {
                return Err(format!(
                    "編集先メッセージが分かりません: {}",
                    message_id
                ));
            }
            let body = message_body(action);
            remove_flags(&body, 4096);
            send_message_files_method(
                &state.borrow().rest,
                "PATCH",
                &format!(
                    "/channels/{}/messages/{}",
                    channel, message_id
                ),
                &body,
                action,
            )?;
            Ok((channel, message_id))
        }
        "typing" => {
            let label = field_text(action, "channel");
            let channel = {
                let borrowed = state.borrow();
                resolve_channel_state(
                    &borrowed,
                    &label,
                    &target.channel_id,
                )
            };
            if let Some(channel) = channel {
                state.borrow().rest.request(
                    "POST",
                    &format!("/channels/{}/typing", channel),
                    None,
                )?;
            }
            Ok((String::new(), String::new()))
        }
        "defer" => {
            if let Some(interaction) = target.interaction.as_mut() {
                if !interaction.responded && !interaction.deferred {
                    let data = if bool_field(action, "ephemeral") {
                        obj(vec![("flags", Value::Num(64.0))])
                    } else {
                        Value::empty_object()
                    };
                    let callback = obj(vec![
                        ("type", Value::Num(5.0)),
                        ("data", data),
                    ]);
                    state.borrow().rest.request(
                        "POST",
                        &format!(
                            "/interactions/{}/{}/callback",
                            interaction.id, interaction.token
                        ),
                        Some(&callback),
                    )?;
                    interaction.deferred = true;
                }
            }
            Ok((String::new(), String::new()))
        }
        "show_modal" => {
            match target.interaction.as_mut() {
                Some(interaction)
                    if !interaction.responded
                        && !interaction.deferred =>
                {
                    let callback = obj(vec![
                        ("type", Value::Num(9.0)),
                        ("data", modal_body(action)),
                    ]);
                    state.borrow().rest.request(
                        "POST",
                        &format!(
                            "/interactions/{}/{}/callback",
                            interaction.id, interaction.token
                        ),
                        Some(&callback),
                    )?;
                    interaction.responded = true;
                    Ok((String::new(), String::new()))
                }
                _ => Err(
                    "モーダルはコマンドやボタンの応答でだけ開けます。"
                        .to_string(),
                ),
            }
        }
        "disable_components" => {
            let body = obj(vec![(
                "components",
                Value::list(Vec::new()),
            )]);
            if target.interaction.is_some() {
                let app_id = state.borrow().app_id.clone();
                let interaction =
                    target.interaction.as_mut().unwrap();
                if !interaction.responded {
                    let callback = obj(vec![
                        ("type", Value::Num(7.0)),
                        ("data", body),
                    ]);
                    state.borrow().rest.request(
                        "POST",
                        &format!(
                            "/interactions/{}/{}/callback",
                            interaction.id, interaction.token
                        ),
                        Some(&callback),
                    )?;
                    interaction.responded = true;
                } else {
                    state.borrow().rest.request(
                        "PATCH",
                        &format!(
                            "/webhooks/{}/{}/messages/@original",
                            app_id, interaction.token
                        ),
                        Some(&body),
                    )?;
                }
                return Ok((String::new(), String::new()));
            }
            if let (Some(channel), Some(message_id)) =
                (&target.channel_id, &target.message_id)
            {
                state.borrow().rest.request(
                    "PATCH",
                    &format!(
                        "/channels/{}/messages/{}",
                        channel, message_id
                    ),
                    Some(&body),
                )?;
            }
            Ok((String::new(), String::new()))
        }
        _ => Err(format!(
            "アクション {} はこの実行系の実接続では未対応です。\
             Python版ではそのまま実行できます。",
            kind
        )),
    }
}

impl LiveHost {
    // 💡 現在の届け先を取り出す（無ければ空）
    fn take_target(&self) -> Target {
        self.state
            .borrow_mut()
            .current
            .take()
            .unwrap_or_else(|| Target::none(Value::empty_object()))
    }

    // 💡 届け先を戻す
    fn put_target(&self, target: Target) {
        self.state.borrow_mut().current = Some(target);
    }
}

impl HostBoundary for LiveHost {
    // 💡 溜まったアクションを順に送る
    fn flush_actions(&mut self, vm: &mut Vm) -> VmResult<()> {
        let actions = std::mem::take(&mut vm.actions);
        let mut target = self.take_target();
        let mut result: VmResult<()> = Ok(());
        for action in &actions {
            if let Err(message) =
                execute_action_free(&self.state, &mut target, action)
            {
                result = fail(message);
                break;
            }
        }
        self.put_target(target);
        result
    }

    // 💡 メッセージ系を即時送信し、実IDレコードを返す
    fn execute_message(
        &mut self,
        vm: &mut Vm,
        action: &Value,
    ) -> VmResult<Value> {
        self.flush_actions(vm)?;
        let mut target = self.take_target();
        let outcome =
            execute_action_free(&self.state, &mut target, action);
        self.put_target(target);
        let (channel_id, message_id) =
            outcome.map_err(flow_error)?;
        let embeds = action
            .get("embeds")
            .unwrap_or_else(|| Value::list(Vec::new()));
        let attachments = field(action, "payload")
            .get("attachments")
            .unwrap_or_else(|| Value::list(Vec::new()));
        let channel_value = if !channel_id.is_empty() {
            text_value(&channel_id)
        } else {
            action.get("channel").unwrap_or(Value::Null)
        };
        Ok(obj(vec![
            ("id", text_value(&message_id)),
            ("content", field(action, "text")),
            ("channel_id", channel_value),
            ("embeds", embeds),
            ("attachments", attachments),
        ]))
    }

    // 💡 ホスト組み込みの実接続実装へ委ねる
    fn host_call(
        &mut self,
        _vm: &mut Vm,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Option<Value>> {
        let target = self.take_target();
        let outcome = host_call_live(
            &self.state,
            name,
            args,
            context,
            Some(&target),
        );
        self.put_target(target);
        match outcome {
            Ok(value) => Ok(value),
            Err(message) => fail(message),
        }
    }

    // 💡 action文の実接続実装へ委ねる
    fn action_call(
        &mut self,
        _vm: &mut Vm,
        name: &str,
        args: &[Value],
        options: &Value,
        payload: Option<&Value>,
        context: &Value,
    ) -> VmResult<()> {
        let mut target = self.take_target();
        let outcome = action_call_live(
            &self.state,
            &mut target,
            name,
            args,
            options,
            payload,
            context,
        );
        self.put_target(target);
        match outcome {
            Ok(()) => Ok(()),
            Err(message) => fail(message),
        }
    }

    // 💡 実HTTP通信へ委ねる
    fn http_call(
        &mut self,
        vm: &mut Vm,
        method: &str,
        url: &str,
        options: &Value,
    ) -> VmResult<Value> {
        let bot = field(&vm.ir, "bot");
        match live_http(&bot, method, url, options) {
            Ok(value) => Ok(value),
            Err(message) => fail(message),
        }
    }
}

// 💡 URLパス要素をエスケープする
fn path_escape(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-'
            | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

// 💡 クエリ値をエスケープする
fn query_escape(text: &str) -> String {
    path_escape(text).replace("%20", "+")
}

// 💡 色指定を数値へ
fn parse_color(value: &Value) -> i64 {
    if let Some(number) = value.as_num() {
        return number as i64 & 0xffffff;
    }
    i64::from_str_radix(
        to_text(value).trim_start_matches('#'),
        16,
    )
    .unwrap_or(0)
        & 0xffffff
}

// 💡 権限指定をビット文字列へ
fn permission_bits_text(value: &Value) -> String {
    if let Some(number) = value.as_num() {
        return (number as u64).to_string();
    }
    let mut bits: u64 = 0;
    for item in value.items() {
        if let Some(bit) = permission_bit(&to_text(&item)) {
            bits |= 1u64 << bit;
        }
    }
    bits.to_string()
}

// 💡 REST一覧をレコード変換して返す
fn rest_records<F>(
    state: &Rc<RefCell<LiveState>>,
    path: &str,
    convert: F,
) -> Result<Vec<Value>, String>
where
    F: Fn(&Value) -> Value,
{
    let raw = state.borrow().rest.request("GET", path, None)?;
    Ok(raw.items().iter().map(|row| convert(row)).collect())
}

// 💡 purge_messagesの実接続実装
fn purge_messages_live(
    state: &Rc<RefCell<LiveState>>,
    channel_id: &str,
    limit: usize,
    options: &Value,
) -> Result<(), String> {
    let limit = limit.clamp(1, 100);
    let rows = state.borrow().rest.request(
        "GET",
        &format!(
            "/channels/{}/messages?limit={}",
            path_escape(channel_id),
            limit
        ),
        None,
    )?;
    let user_id = option_text(options, &["user", "user_id", "author"]);
    let contains = option_text(options, &["contains", "text"]);
    let now = now_seconds();
    let mut recent: Vec<String> = Vec::new();
    let mut old: Vec<String> = Vec::new();
    for row in rows.items() {
        if !user_id.is_empty()
            && field_text(&field(&row, "author"), "id") != user_id
            && arg_id(&field(options, "user")) != field_text(&field(&row, "author"), "id")
        {
            continue;
        }
        if !contains.is_empty()
            && !field_text(&row, "content").contains(&contains)
        {
            continue;
        }
        let created = parse_moment(
            &text_value(&field_text(&row, "timestamp")),
            "UTC",
        )
        .unwrap_or(now);
        if now - created > 14.0 * 86400.0 {
            old.push(field_text(&row, "id"));
        } else {
            recent.push(field_text(&row, "id"));
        }
    }
    for id in old {
        state.borrow().rest.request(
            "DELETE",
            &format!(
                "/channels/{}/messages/{}",
                path_escape(channel_id),
                path_escape(&id)
            ),
            None,
        )?;
    }
    if recent.len() == 1 {
        state.borrow().rest.request(
            "DELETE",
            &format!(
                "/channels/{}/messages/{}",
                path_escape(channel_id),
                path_escape(&recent[0])
            ),
            None,
        )?;
    } else if recent.len() > 1 {
        let body = obj(vec![(
            "messages",
            Value::list(
                recent.iter().map(|id| text_value(id)).collect(),
            ),
        )]);
        state.borrow().rest.request(
            "POST",
            &format!(
                "/channels/{}/messages/bulk-delete",
                path_escape(channel_id)
            ),
            Some(&body),
        )?;
    }
    Ok(())
}

// 📌 ホスト組み込みの実接続実装（find/list/fetch/create系）
fn host_call_live(
    state: &Rc<RefCell<LiveState>>,
    name: &str,
    args: &[Value],
    context: &Value,
    target: Option<&Target>,
) -> Result<Option<Value>, String> {
    let mut guild_id = context_guild_id(context, target);
    let channel_id = context_channel_id(context, target);
    if let Some(first) = args.first() {
        if first.is_object()
            && (name.starts_with("find_")
                || name.starts_with("list_")
                || name.starts_with("search_")
                || name.starts_with("create_"))
            && (first.get("channels").is_some()
                || first.get("roles").is_some()
                || first.get("owner_id").is_some())
        {
            guild_id = field_text(first, "id");
        }
    }
    let guild_path = format!("/guilds/{}", path_escape(&guild_id));
    let channel_path =
        format!("/channels/{}", path_escape(&channel_id));
    let mut options = Value::empty_object();
    for arg in args {
        if arg.is_object() {
            options = arg.clone();
        }
    }
    let last = args.last().cloned().unwrap_or(Value::Null);
    let guild_raw = state
        .borrow()
        .guild_cache
        .get(&guild_id)
        .cloned()
        .unwrap_or(Value::Null);
    let result: Value = match name {
        "local_file" | "spoiler_file" => {
            local_file_record(name, args)?
        }
        "download_attachment" => download_attachment_record(args)?,
        "find_channel" | "list_channels" | "search_channels"
        | "list_categories" => {
            let mut records = rest_records(
                state,
                &format!("{}/channels", guild_path),
                |row| {
                    let copied = row.deep_clone();
                    copied.set("guild_id", text_value(&guild_id));
                    channel_record(&copied)
                },
            )?;
            if name == "list_categories" {
                records.retain(|record| {
                    field_text(record, "type") == "category"
                });
            }
            if name == "find_channel" {
                return Ok(Some(find_record(
                    &records,
                    &arg_id(&last),
                )));
            }
            if name == "search_channels" {
                let query = to_text(&last).to_ascii_lowercase();
                records.retain(|record| {
                    field_text(record, "name")
                        .to_ascii_lowercase()
                        .contains(&query)
                });
            }
            Value::list(records)
        }
        "find_role" | "list_roles" | "search_roles" => {
            let mut records = rest_records(
                state,
                &format!("{}/roles", guild_path),
                role_record,
            )?;
            if name == "find_role" {
                return Ok(Some(find_record(
                    &records,
                    &arg_id(&last),
                )));
            }
            if name == "search_roles" {
                let query = to_text(&last).to_ascii_lowercase();
                records.retain(|record| {
                    field_text(record, "name")
                        .to_ascii_lowercase()
                        .contains(&query)
                });
            }
            Value::list(records)
        }
        "find_member" | "fetch_member" => {
            let wanted = arg_id(&last);
            if is_id(&wanted) {
                let raw = state.borrow().rest.request(
                    "GET",
                    &format!(
                        "{}/members/{}",
                        guild_path,
                        path_escape(&wanted)
                    ),
                    None,
                )?;
                member_record(&raw, &field(&raw, "user"), &guild_raw)
            } else {
                let rows = state.borrow().rest.request(
                    "GET",
                    &format!(
                        "{}/members/search?query={}&limit=10",
                        guild_path,
                        query_escape(&wanted)
                    ),
                    None,
                )?;
                let mut found = Value::Null;
                for row in rows.items() {
                    let member = member_record(
                        &row,
                        &field(&row, "user"),
                        &guild_raw,
                    );
                    if field_text(&member, "name") == wanted
                        || field_text(&member, "display_name")
                            == wanted
                    {
                        found = member;
                        break;
                    }
                }
                found
            }
        }
        "list_members" | "search_members" | "role_members" => {
            let path = if name == "search_members" {
                format!(
                    "{}/members/search?query={}&limit=100",
                    guild_path,
                    query_escape(&to_text(&last))
                )
            } else {
                format!("{}/members?limit=1000", guild_path)
            };
            let rows =
                state.borrow().rest.request("GET", &path, None)?;
            let role_id = arg_id(&last);
            let mut records = Vec::new();
            for row in rows.items() {
                if name == "role_members"
                    && !list_field(&row, "roles")
                        .iter()
                        .any(|id| to_text(id) == role_id)
                {
                    continue;
                }
                records.push(member_record(
                    &row,
                    &field(&row, "user"),
                    &guild_raw,
                ));
            }
            Value::list(records)
        }
        "fetch_message" => {
            let message_id = arg_id(&last);
            let mut target_channel = channel_id.clone();
            if args.len() >= 2 {
                let id = arg_id(&args[0]);
                if is_id(&id) {
                    target_channel = id;
                }
            }
            let raw = state.borrow().rest.request(
                "GET",
                &format!(
                    "/channels/{}/messages/{}",
                    path_escape(&target_channel),
                    path_escape(&message_id)
                ),
                None,
            )?;
            let copied = raw.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            message_record(&copied)
        }
        "fetch_messages" | "search_messages" => {
            let mut limit = 50usize;
            if let Some(number) = last.as_num() {
                if number > 0.0 {
                    limit = number as usize;
                }
            }
            let rows = state.borrow().rest.request(
                "GET",
                &format!(
                    "{}/messages?limit={}",
                    channel_path,
                    limit.min(100)
                ),
                None,
            )?;
            let query = if name == "search_messages" {
                args.first()
                    .map(|value| to_text(value).to_ascii_lowercase())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let mut records = Vec::new();
            for row in rows.items() {
                let copied = row.deep_clone();
                copied.set("guild_id", text_value(&guild_id));
                let record = message_record(&copied);
                if query.is_empty()
                    || field_text(&record, "content")
                        .to_ascii_lowercase()
                        .contains(&query)
                {
                    records.push(record);
                }
            }
            Value::list(records)
        }
        "purge_messages" => {
            let limit = args
                .first()
                .and_then(|value| value.as_num())
                .map(|number| number as usize)
                .unwrap_or(50);
            purge_messages_live(state, &channel_id, limit, &options)?;
            Value::Null
        }
        "list_invites" => Value::list(rest_records(
            state,
            &format!("{}/invites", guild_path),
            invite_record,
        )?),
        "create_invite" => {
            let mut target_channel = channel_id.clone();
            if let Some(first) = args.first() {
                let id = arg_id(first);
                if is_id(&id) {
                    target_channel = id;
                }
            }
            let body = Value::empty_object();
            for key in ["max_age", "max_uses"] {
                if let Some(value) = options.get(key) {
                    body.set(
                        key,
                        Value::Num(
                            value.as_num().unwrap_or(0.0) as i64 as f64,
                        ),
                    );
                }
            }
            for key in ["temporary", "unique"] {
                if options.get(key).is_some() {
                    body.set(key, Value::Bool(bool_field(&options, key)));
                }
            }
            let raw = state.borrow().rest.request(
                "POST",
                &format!(
                    "/channels/{}/invites",
                    path_escape(&target_channel)
                ),
                Some(&body),
            )?;
            invite_record(&raw)
        }
        "list_webhooks" => Value::list(rest_records(
            state,
            &format!("{}/webhooks", channel_path),
            |row| generic_record(row, &field_text(row, "name")),
        )?),
        "create_webhook" => {
            let webhook_name = args
                .first()
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "SabaLang".to_string());
            let body = obj(vec![("name", text_value(&webhook_name))]);
            let raw = state.borrow().rest.request(
                "POST",
                &format!("{}/webhooks", channel_path),
                Some(&body),
            )?;
            generic_record(&raw, &webhook_name)
        }
        "create_channel" => {
            let channel_name = args
                .first()
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "new-channel".to_string());
            let body = obj(vec![("name", text_value(&channel_name))]);
            if let Some(value) = options.get("type") {
                body.set(
                    "type",
                    Value::Num(value.as_num().unwrap_or(0.0)),
                );
            }
            if options.get("topic").is_some() {
                body.set(
                    "topic",
                    text_value(&field_text(&options, "topic")),
                );
            }
            for key in ["parent_id", "category"] {
                if let Some(value) = options.get(key) {
                    body.set("parent_id", text_value(&arg_id(&value)));
                }
            }
            let raw = state.borrow().rest.request(
                "POST",
                &format!("{}/channels", guild_path),
                Some(&body),
            )?;
            let copied = raw.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            channel_record(&copied)
        }
        "create_role" => {
            let role_name = args
                .first()
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "new-role".to_string());
            let body = obj(vec![("name", text_value(&role_name))]);
            if let Some(value) = options.get("color") {
                body.set("color", Value::Num(parse_color(&value) as f64));
            }
            for key in ["hoist", "mentionable"] {
                if options.get(key).is_some() {
                    body.set(key, Value::Bool(bool_field(&options, key)));
                }
            }
            if let Some(value) = options.get("permissions") {
                body.set(
                    "permissions",
                    text_value(&permission_bits_text(&value)),
                );
            }
            let raw = state.borrow().rest.request(
                "POST",
                &format!("{}/roles", guild_path),
                Some(&body),
            )?;
            role_record(&raw)
        }
        "create_dm" | "open_dm" => {
            let body = obj(vec![(
                "recipient_id",
                text_value(&arg_id(&last)),
            )]);
            let raw = state.borrow().rest.request(
                "POST",
                "/users/@me/channels",
                Some(&body),
            )?;
            channel_record(&raw)
        }
        "create_thread" | "create_forum_post" => {
            let thread_name = args
                .first()
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "thread".to_string());
            let body = obj(vec![("name", text_value(&thread_name))]);
            if let Some(value) = options.get("auto_archive_minutes") {
                body.set(
                    "auto_archive_duration",
                    Value::Num(value.as_num().unwrap_or(0.0)),
                );
            }
            if name == "create_forum_post" {
                let mut content =
                    option_text(&options, &["content", "message"]);
                if content.is_empty() {
                    content = thread_name.clone();
                }
                body.set(
                    "message",
                    obj(vec![
                        ("content", text_value(&content)),
                        (
                            "allowed_mentions",
                            obj(vec![(
                                "parse",
                                Value::list(Vec::new()),
                            )]),
                        ),
                    ]),
                );
                let tags = list_field(&options, "tags");
                if !tags.is_empty() {
                    body.set(
                        "applied_tags",
                        Value::list(
                            tags.iter()
                                .map(|tag| text_value(&arg_id(tag)))
                                .collect(),
                        ),
                    );
                }
            }
            let raw = state.borrow().rest.request(
                "POST",
                &format!("{}/threads", channel_path),
                Some(&body),
            )?;
            let copied = raw.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            channel_record(&copied)
        }
        "list_threads" | "find_thread" => {
            let raw = state.borrow().rest.request(
                "GET",
                &format!("{}/threads/active", guild_path),
                None,
            )?;
            let records: Vec<Value> = list_field(&raw, "threads")
                .iter()
                .map(|thread| {
                    let copied = thread.deep_clone();
                    copied.set("guild_id", text_value(&guild_id));
                    channel_record(&copied)
                })
                .collect();
            if name == "find_thread" {
                return Ok(Some(find_record(
                    &records,
                    &arg_id(&last),
                )));
            }
            Value::list(records)
        }
        "list_forum_tags" | "create_forum_tag" => {
            let raw = state
                .borrow()
                .rest
                .request("GET", &channel_path, None)?;
            if name == "list_forum_tags" {
                Value::list(
                    list_field(&raw, "available_tags")
                        .iter()
                        .map(|row| {
                            generic_record(
                                row,
                                &field_text(row, "name"),
                            )
                        })
                        .collect(),
                )
            } else {
                let tag_name = to_text(&last);
                let mut tags = list_field(&raw, "available_tags");
                tags.push(obj(vec![
                    ("name", text_value(&tag_name)),
                    ("moderated", Value::Bool(false)),
                ]));
                let body = obj(vec![(
                    "available_tags",
                    Value::list(tags),
                )]);
                let updated = state.borrow().rest.request(
                    "PATCH",
                    &channel_path,
                    Some(&body),
                )?;
                let mut found = generic_record(&Value::Null, &tag_name);
                for row in list_field(&updated, "available_tags") {
                    if field_text(&row, "name") == tag_name {
                        found = generic_record(&row, &tag_name);
                    }
                }
                found
            }
        }
        "start_stage" => {
            let topic = args
                .first()
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "stage".to_string());
            let body = obj(vec![
                ("channel_id", text_value(&channel_id)),
                ("topic", text_value(&topic)),
            ]);
            let raw = state.borrow().rest.request(
                "POST",
                "/stage-instances",
                Some(&body),
            )?;
            generic_record(&raw, &topic)
        }
        "stage_instance" => {
            let raw = state.borrow().rest.request(
                "GET",
                &format!(
                    "/stage-instances/{}",
                    path_escape(&channel_id)
                ),
                None,
            )?;
            generic_record(&raw, &field_text(&raw, "topic"))
        }
        "list_scheduled_events" | "find_scheduled_event"
        | "create_scheduled_event" => {
            if name == "create_scheduled_event" {
                let event_name = args
                    .first()
                    .filter(|value| !value.is_object())
                    .map(|value| to_text(value))
                    .unwrap_or_else(|| "event".to_string());
                let body = obj(vec![
                    ("name", text_value(&event_name)),
                    ("privacy_level", Value::Num(2.0)),
                    ("entity_type", Value::Num(2.0)),
                    ("channel_id", text_value(&channel_id)),
                    (
                        "scheduled_start_time",
                        text_value(&option_text(
                            &options,
                            &["start_at", "scheduled_start_time"],
                        )),
                    ),
                ]);
                if options.get("description").is_some() {
                    body.set(
                        "description",
                        text_value(&field_text(&options, "description")),
                    );
                }
                if options.get("end_at").is_some() {
                    body.set(
                        "scheduled_end_time",
                        text_value(&field_text(&options, "end_at")),
                    );
                }
                if options.get("location").is_some() {
                    body.set("entity_type", Value::Num(3.0));
                    body.set(
                        "entity_metadata",
                        obj(vec![(
                            "location",
                            text_value(&field_text(
                                &options, "location",
                            )),
                        )]),
                    );
                    body.remove("channel_id");
                }
                let raw = state.borrow().rest.request(
                    "POST",
                    &format!("{}/scheduled-events", guild_path),
                    Some(&body),
                )?;
                generic_record(&raw, &event_name)
            } else {
                let records = rest_records(
                    state,
                    &format!("{}/scheduled-events", guild_path),
                    |row| {
                        generic_record(row, &field_text(row, "name"))
                    },
                )?;
                if name == "find_scheduled_event" {
                    return Ok(Some(find_record(
                        &records,
                        &arg_id(&last),
                    )));
                }
                Value::list(records)
            }
        }
        "fetch_audit_logs" => {
            let limit = args
                .first()
                .and_then(|value| value.as_num())
                .map(|number| number as usize)
                .unwrap_or(50)
                .clamp(1, 100);
            let raw = state.borrow().rest.request(
                "GET",
                &format!("{}/audit-logs?limit={}", guild_path, limit),
                None,
            )?;
            Value::list(
                list_field(&raw, "audit_log_entries")
                    .iter()
                    .map(|row| generic_record(row, ""))
                    .collect(),
            )
        }
        "list_automod_rules" | "create_automod_rule" => {
            if name == "list_automod_rules" {
                Value::list(rest_records(
                    state,
                    &format!("{}/auto-moderation/rules", guild_path),
                    |row| {
                        generic_record(row, &field_text(row, "name"))
                    },
                )?)
            } else {
                let rule_name = args
                    .first()
                    .filter(|value| !value.is_object())
                    .map(|value| to_text(value))
                    .unwrap_or_else(|| "rule".to_string());
                let keywords: Vec<Value> =
                    list_field(&options, "keywords")
                        .iter()
                        .map(|keyword| text_value(&to_text(keyword)))
                        .collect();
                let body = obj(vec![
                    ("name", text_value(&rule_name)),
                    ("event_type", Value::Num(1.0)),
                    ("trigger_type", Value::Num(1.0)),
                    (
                        "trigger_metadata",
                        obj(vec![(
                            "keyword_filter",
                            Value::list(keywords),
                        )]),
                    ),
                    (
                        "actions",
                        Value::list(vec![obj(vec![(
                            "type",
                            Value::Num(1.0),
                        )])]),
                    ),
                    ("enabled", Value::Bool(true)),
                ]);
                let raw = state.borrow().rest.request(
                    "POST",
                    &format!("{}/auto-moderation/rules", guild_path),
                    Some(&body),
                )?;
                generic_record(&raw, &rule_name)
            }
        }
        "list_emojis" | "find_emoji" | "create_emoji"
        | "guild_emoji" | "emoji_mention" => {
            if name == "create_emoji" {
                let emoji_name =
                    args.first().map(|v| to_text(v)).unwrap_or_default();
                let image = image_data_uri(
                    args.get(1).unwrap_or(&Value::Null),
                )?;
                let body = obj(vec![
                    ("name", text_value(&emoji_name)),
                    ("image", text_value(&image)),
                ]);
                let raw = state.borrow().rest.request(
                    "POST",
                    &format!("{}/emojis", guild_path),
                    Some(&body),
                )?;
                emoji_record(&raw)
            } else {
                let records = rest_records(
                    state,
                    &format!("{}/emojis", guild_path),
                    emoji_record,
                )?;
                if name == "list_emojis" {
                    Value::list(records)
                } else {
                    let found = find_record(&records, &arg_id(&last));
                    if name == "emoji_mention"
                        && found.is_object()
                    {
                        text_value(&field_text(&found, "mention"))
                    } else {
                        found
                    }
                }
            }
        }
        "list_stickers" | "find_sticker" | "create_sticker" => {
            if name == "create_sticker" {
                let sticker_name =
                    args.first().map(|v| to_text(v)).unwrap_or_default();
                let tags = args
                    .get(2)
                    .map(|v| to_text(v))
                    .unwrap_or_else(|| "sticker".to_string());
                let file = local_file_record(
                    "local_file",
                    &[args.get(1).cloned().unwrap_or(Value::Null)],
                )?;
                let (full, _) =
                    safe_local_path(&field_text(&file, "path"))?;
                let data = fs::read(&full).map_err(|_| {
                    "ステッカー画像を読めません。".to_string()
                })?;
                let body = obj(vec![
                    ("name", text_value(&sticker_name)),
                    ("tags", text_value(&tags)),
                    ("description", text_value(&sticker_name)),
                ]);
                let raw = state.borrow().rest.request_multipart(
                    "POST",
                    &format!("{}/stickers", guild_path),
                    &body,
                    &[(attachment_filename(&file), data)],
                )?;
                generic_record(&raw, &sticker_name)
            } else {
                let records = rest_records(
                    state,
                    &format!("{}/stickers", guild_path),
                    |row| {
                        generic_record(row, &field_text(row, "name"))
                    },
                )?;
                if name == "find_sticker" {
                    return Ok(Some(find_record(
                        &records,
                        &arg_id(&last),
                    )));
                }
                Value::list(records)
            }
        }
        "list_soundboard_sounds" | "find_soundboard_sound"
        | "create_soundboard_sound" => {
            if name == "create_soundboard_sound" {
                let sound_name =
                    args.first().map(|v| to_text(v)).unwrap_or_default();
                let sound = image_data_uri(
                    args.get(1).unwrap_or(&Value::Null),
                )?;
                let body = obj(vec![
                    ("name", text_value(&sound_name)),
                    ("sound", text_value(&sound)),
                ]);
                if let Some(volume) = options.get("volume") {
                    body.set(
                        "volume",
                        Value::Num(volume.as_num().unwrap_or(0.0)),
                    );
                }
                let raw = state.borrow().rest.request(
                    "POST",
                    &format!("{}/soundboard-sounds", guild_path),
                    Some(&body),
                )?;
                generic_record(&raw, &sound_name)
            } else {
                let raw = state.borrow().rest.request(
                    "GET",
                    &format!("{}/soundboard-sounds", guild_path),
                    None,
                )?;
                let records: Vec<Value> =
                    list_field(&raw, "items")
                        .iter()
                        .map(|row| {
                            generic_record(
                                row,
                                &field_text(row, "name"),
                            )
                        })
                        .collect();
                if name == "find_soundboard_sound" {
                    return Ok(Some(find_record(
                        &records,
                        &arg_id(&last),
                    )));
                }
                Value::list(records)
            }
        }
        "reaction_users" | "list_reaction_users" => {
            let mut message_id = args
                .first()
                .map(|value| arg_id(value))
                .unwrap_or_default();
            if message_id.is_empty() {
                if let Some(target) = target {
                    message_id =
                        target.message_id.clone().unwrap_or_default();
                }
            }
            let emoji = match args.get(1) {
                Some(value) if value.is_object() => {
                    let id = field_text(value, "id");
                    if id.is_empty() {
                        field_text(value, "name")
                    } else {
                        format!("{}:{}", field_text(value, "name"), id)
                    }
                }
                Some(value) => to_text(value),
                None => String::new(),
            };
            Value::list(rest_records(
                state,
                &format!(
                    "{}/messages/{}/reactions/{}?limit=100",
                    channel_path,
                    path_escape(&message_id),
                    path_escape(&emoji)
                ),
                |row| Bot::user_context(row),
            )?)
        }
        _ => return Ok(None),
    };
    Ok(Some(result))
}

// 💡 リアクション絵文字をAPI形式にする
fn reaction_emoji(value: &Value) -> String {
    if value.is_object() {
        let id = field_text(value, "id");
        if !id.is_empty() {
            return format!("{}:{}", field_text(value, "name"), id);
        }
        return field_text(value, "name");
    }
    to_text(value)
}

// 💡 ISO8601のUTC時刻を作る（timeout用）
fn iso8601_utc(epoch: f64) -> String {
    let record = datetime_record(epoch, "UTC");
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        field(&record, "year").as_num().unwrap_or(1970.0) as i64,
        field(&record, "month").as_num().unwrap_or(1.0) as i64,
        field(&record, "day").as_num().unwrap_or(1.0) as i64,
        field(&record, "hour").as_num().unwrap_or(0.0) as i64,
        field(&record, "minute").as_num().unwrap_or(0.0) as i64,
        field(&record, "second").as_num().unwrap_or(0.0) as i64,
    )
}

// 📌 action文の実接続実装（Discord操作をRESTへ）
fn action_call_live(
    state: &Rc<RefCell<LiveState>>,
    target: &mut Target,
    name: &str,
    args: &[Value],
    options: &Value,
    payload: Option<&Value>,
    context: &Value,
) -> Result<(), String> {
    let guild_id = context_guild_id(context, Some(target));
    let channel_id = context_channel_id(context, Some(target));
    let reason = option_text(options, &["reason"]);
    let arg = |index: usize| {
        args.get(index).cloned().unwrap_or(Value::Null)
    };
    let id = |index: usize| arg_id(&arg(index));
    let guild_path = format!("/guilds/{}", path_escape(&guild_id));
    let member_path = |user_id: &str| {
        format!("{}/members/{}", guild_path, path_escape(user_id))
    };
    let channel_path = |target_id: &str| {
        let target_id = if target_id.is_empty() {
            channel_id.as_str()
        } else {
            target_id
        };
        format!("/channels/{}", path_escape(target_id))
    };
    let message_path = |message_id: &str| {
        format!(
            "{}/messages/{}",
            channel_path(&channel_id),
            path_escape(message_id)
        )
    };
    let do_req = |method: &str,
                  path: &str,
                  body: Option<&Value>|
     -> Result<(), String> {
        state
            .borrow()
            .rest
            .request_reason(method, path, body, &reason)?;
        Ok(())
    };
    match name {
        "leave_guild" => {
            let mut target_id = id(0);
            if target_id.is_empty() {
                target_id = guild_id.clone();
            }
            do_req(
                "DELETE",
                &format!("/users/@me/guilds/{}", path_escape(&target_id)),
                None,
            )
        }
        "kick" => do_req("DELETE", &member_path(&id(0)), None),
        "ban" => {
            let body = Value::empty_object();
            if let Some(days) = options.get("delete_days") {
                body.set(
                    "delete_message_seconds",
                    Value::Num(
                        (days.as_num().unwrap_or(0.0) * 86400.0) as i64
                            as f64,
                    ),
                );
            }
            do_req(
                "PUT",
                &format!("{}/bans/{}", guild_path, path_escape(&id(0))),
                Some(&body),
            )
        }
        "unban" => do_req(
            "DELETE",
            &format!("{}/bans/{}", guild_path, path_escape(&id(0))),
            None,
        ),
        "timeout" => {
            let mut minutes = option_number(options, 10.0, &["minutes"]);
            if let Some(hours) = options.get("hours") {
                minutes = hours.as_num().unwrap_or(0.0) * 60.0;
            }
            if let Some(days) = options.get("days") {
                minutes = days.as_num().unwrap_or(0.0) * 1440.0;
            }
            let body = obj(vec![(
                "communication_disabled_until",
                text_value(&iso8601_utc(
                    now_seconds() + minutes * 60.0,
                )),
            )]);
            do_req("PATCH", &member_path(&id(0)), Some(&body))
        }
        "remove_timeout" => {
            let body = obj(vec![(
                "communication_disabled_until",
                Value::Null,
            )]);
            do_req("PATCH", &member_path(&id(0)), Some(&body))
        }
        "add_role" => do_req(
            "PUT",
            &format!(
                "{}/roles/{}",
                member_path(&id(0)),
                path_escape(&id(1))
            ),
            None,
        ),
        "remove_role" => do_req(
            "DELETE",
            &format!(
                "{}/roles/{}",
                member_path(&id(0)),
                path_escape(&id(1))
            ),
            None,
        ),
        "set_nickname" | "clear_nickname" => {
            let mut nick = option_text(options, &["name", "nickname"]);
            if args.len() > 1 {
                nick = to_text(&arg(1));
            }
            if name == "clear_nickname" {
                nick = String::new();
            }
            let body = obj(vec![(
                "nick",
                if nick.is_empty() {
                    Value::Null
                } else {
                    text_value(&nick)
                },
            )]);
            do_req("PATCH", &member_path(&id(0)), Some(&body))
        }
        "delete_role" => do_req(
            "DELETE",
            &format!("{}/roles/{}", guild_path, path_escape(&id(0))),
            None,
        ),
        "edit_role" => {
            if let Some(position) = options.get("position") {
                let body = Value::list(vec![obj(vec![
                    ("id", text_value(&id(0))),
                    (
                        "position",
                        Value::Num(
                            position.as_num().unwrap_or(0.0),
                        ),
                    ),
                ])]);
                state.borrow().rest.request_reason(
                    "PATCH",
                    &format!("{}/roles", guild_path),
                    Some(&body),
                    &reason,
                )?;
            }
            let body = Value::empty_object();
            if options.get("name").is_some() {
                body.set(
                    "name",
                    text_value(&field_text(options, "name")),
                );
            }
            if let Some(color) = options.get("color") {
                body.set("color", Value::Num(parse_color(&color) as f64));
            }
            for key in ["hoist", "mentionable"] {
                if options.get(key).is_some() {
                    body.set(key, Value::Bool(bool_field(options, key)));
                }
            }
            if let Some(permissions) = options.get("permissions") {
                body.set(
                    "permissions",
                    text_value(&permission_bits_text(&permissions)),
                );
            }
            if body.entries().is_empty() {
                return Ok(());
            }
            do_req(
                "PATCH",
                &format!("{}/roles/{}", guild_path, path_escape(&id(0))),
                Some(&body),
            )
        }
        "delete_channel" | "delete_thread" => {
            do_req("DELETE", &channel_path(&id(0)), None)
        }
        "rename_channel" => {
            let body = obj(vec![("name", text_value(&to_text(&arg(1))))]);
            do_req("PATCH", &channel_path(&id(0)), Some(&body))
        }
        "set_topic" => {
            let body =
                obj(vec![("topic", text_value(&to_text(&arg(1))))]);
            do_req("PATCH", &channel_path(&id(0)), Some(&body))
        }
        "edit_channel" => {
            let body = Value::empty_object();
            for key in ["name", "topic"] {
                if options.get(key).is_some() {
                    body.set(key, text_value(&field_text(options, key)));
                }
            }
            if let Some(slowmode) = options.get("slowmode") {
                body.set(
                    "rate_limit_per_user",
                    Value::Num(slowmode.as_num().unwrap_or(0.0)),
                );
            }
            if options.get("nsfw").is_some() {
                body.set("nsfw", Value::Bool(bool_field(options, "nsfw")));
            }
            if let Some(category) = options.get("category") {
                body.set("parent_id", text_value(&arg_id(&category)));
            }
            if let Some(position) = options.get("position") {
                body.set(
                    "position",
                    Value::Num(position.as_num().unwrap_or(0.0)),
                );
            }
            do_req("PATCH", &channel_path(&id(0)), Some(&body))
        }
        "set_channel_overwrite" | "edit_channel_overwrite"
        | "clear_channel_overwrite" => {
            let (target_channel, target_id) = if args.len() >= 2 {
                (id(0), id(1))
            } else {
                (channel_id.clone(), id(0))
            };
            let path = format!(
                "{}/permissions/{}",
                channel_path(&target_channel),
                path_escape(&target_id)
            );
            if name == "clear_channel_overwrite" {
                return do_req("DELETE", &path, None);
            }
            let body = obj(vec![
                (
                    "type",
                    Value::Num(option_number(options, 0.0, &["type"])),
                ),
                (
                    "allow",
                    text_value(&permission_bits_text(
                        &options.get("allow").unwrap_or(Value::Null),
                    )),
                ),
                (
                    "deny",
                    text_value(&permission_bits_text(
                        &options.get("deny").unwrap_or(Value::Null),
                    )),
                ),
            ]);
            do_req("PUT", &path, Some(&body))
        }
        "sync_channel_permissions" | "lock_channel"
        | "unlock_channel" => {
            let mut target_channel = id(0);
            if target_channel.is_empty() {
                target_channel = channel_id.clone();
            }
            let raw = state.borrow().rest.request(
                "GET",
                &channel_path(&target_channel),
                None,
            )?;
            if name == "sync_channel_permissions" {
                let parent_id = field_text(&raw, "parent_id");
                if parent_id.is_empty() {
                    return Err("親カテゴリがありません。".to_string());
                }
                let parent = state.borrow().rest.request(
                    "GET",
                    &channel_path(&parent_id),
                    None,
                )?;
                let body = obj(vec![(
                    "permission_overwrites",
                    field(&parent, "permission_overwrites"),
                )]);
                return do_req(
                    "PATCH",
                    &channel_path(&target_channel),
                    Some(&body),
                );
            }
            let mut overwrites =
                list_field(&raw, "permission_overwrites");
            let bit = 1u64
                << permission_bit("send_messages").unwrap_or(11);
            let mut found = false;
            for overwrite in &overwrites {
                if field_text(overwrite, "id") == guild_id {
                    found = true;
                    let mut allow: u64 =
                        field_text(overwrite, "allow")
                            .parse()
                            .unwrap_or(0);
                    let mut deny: u64 =
                        field_text(overwrite, "deny")
                            .parse()
                            .unwrap_or(0);
                    if name == "lock_channel" {
                        deny |= bit;
                        allow &= !bit;
                    } else {
                        deny &= !bit;
                    }
                    overwrite.set("allow", text_value(&allow.to_string()));
                    overwrite.set("deny", text_value(&deny.to_string()));
                    overwrite.set("type", Value::Num(0.0));
                }
            }
            if !found {
                let deny = if name == "lock_channel" { bit } else { 0 };
                overwrites.push(obj(vec![
                    ("id", text_value(&guild_id)),
                    ("type", Value::Num(0.0)),
                    ("allow", text_value("0")),
                    ("deny", text_value(&deny.to_string())),
                ]));
            }
            let body = obj(vec![(
                "permission_overwrites",
                Value::list(overwrites),
            )]);
            do_req(
                "PATCH",
                &channel_path(&target_channel),
                Some(&body),
            )
        }
        "pin" => do_req(
            "PUT",
            &format!(
                "{}/pins/{}",
                channel_path(&channel_id),
                path_escape(&id(0))
            ),
            None,
        ),
        "unpin" => do_req(
            "DELETE",
            &format!(
                "{}/pins/{}",
                channel_path(&channel_id),
                path_escape(&id(0))
            ),
            None,
        ),
        "delete_message" => {
            do_req("DELETE", &message_path(&id(0)), None)
        }
        "end_poll" => {
            state.borrow().rest.request(
                "POST",
                &format!("{}/polls/expire", message_path(&id(0))),
                None,
            )?;
            Ok(())
        }
        "add_reaction" | "remove_reaction" | "clear_reaction" => {
            let emoji = reaction_emoji(&arg(1));
            let method = if name == "add_reaction" {
                "PUT"
            } else {
                "DELETE"
            };
            let suffix = if name == "clear_reaction" {
                String::new()
            } else {
                "/@me".to_string()
            };
            do_req(
                method,
                &format!(
                    "{}/reactions/{}{}",
                    message_path(&id(0)),
                    path_escape(&emoji),
                    suffix
                ),
                None,
            )
        }
        "remove_user_reaction" => {
            let emoji = reaction_emoji(&arg(2));
            do_req(
                "DELETE",
                &format!(
                    "{}/reactions/{}/{}",
                    message_path(&id(0)),
                    path_escape(&emoji),
                    path_escape(&id(1))
                ),
                None,
            )
        }
        "clear_reactions" => do_req(
            "DELETE",
            &format!("{}/reactions", message_path(&id(0))),
            None,
        ),
        "crosspost" => {
            state.borrow().rest.request(
                "POST",
                &format!("{}/crosspost", message_path(&id(0))),
                None,
            )?;
            Ok(())
        }
        "send_dm" => {
            let body =
                obj(vec![("recipient_id", text_value(&id(0)))]);
            let raw = state.borrow().rest.request(
                "POST",
                "/users/@me/channels",
                Some(&body),
            )?;
            let payload_value =
                payload.cloned().unwrap_or(Value::Null);
            let action = obj(vec![
                ("kind", text_value("send")),
                (
                    "text",
                    text_value(&field_text(&payload_value, "content")),
                ),
                ("payload", payload_value.clone()),
                ("embeds", field(&payload_value, "embeds")),
                ("buttons", field(&payload_value, "buttons")),
                ("selects", field(&payload_value, "selects")),
                ("poll", field(&payload_value, "poll")),
                ("pages", field(&payload_value, "pages")),
                ("channel", text_value(&field_text(&raw, "id"))),
            ]);
            execute_action_free(state, target, &action)?;
            Ok(())
        }
        "send_sticker" => {
            let body = obj(vec![
                (
                    "sticker_ids",
                    Value::list(vec![text_value(&id(0))]),
                ),
                (
                    "allowed_mentions",
                    obj(vec![("parse", Value::list(Vec::new()))]),
                ),
            ]);
            if let Some(payload) = payload {
                let content = field_text(payload, "content");
                if !content.is_empty() {
                    body.set("content", text_value(&content));
                }
            }
            state.borrow().rest.request(
                "POST",
                &format!("{}/messages", channel_path(&channel_id)),
                Some(&body),
            )?;
            Ok(())
        }
        "set_presence" => {
            let status = if args.is_empty() {
                "online".to_string()
            } else {
                to_text(&arg(0))
            };
            let activity = to_text(&arg(1));
            let text = to_text(&arg(2));
            let activity_type = match activity.as_str() {
                "streaming" => 1,
                "listening" => 2,
                "watching" => 3,
                "custom" => 4,
                "competing" => 5,
                _ => 0,
            };
            let mut activities = Vec::new();
            if !text.is_empty() && activity != "none" {
                let item = if activity == "custom" {
                    obj(vec![
                        ("name", text_value("Custom Status")),
                        ("type", Value::Num(4.0)),
                        ("state", text_value(&text)),
                    ])
                } else {
                    obj(vec![
                        ("name", text_value(&text)),
                        ("type", Value::Num(activity_type as f64)),
                    ])
                };
                if options.get("url").is_some() {
                    item.set(
                        "url",
                        text_value(&field_text(options, "url")),
                    );
                }
                activities.push(item);
            }
            let packet = obj(vec![
                ("op", Value::Num(3.0)),
                (
                    "d",
                    obj(vec![
                        ("since", Value::Null),
                        ("status", text_value(&status)),
                        ("activities", Value::list(activities)),
                        ("afk", Value::Bool(false)),
                    ]),
                ),
            ]);
            let sender = state.borrow().presence_tx.clone();
            match sender {
                Some(sender) => sender
                    .send(to_serde(&packet).to_string())
                    .map_err(|_| {
                        "Gatewayへ接続していないためpresenceを変更できません。"
                            .to_string()
                    }),
                None => Err(
                    "Gatewayへ接続していないためpresenceを変更できません。"
                        .to_string(),
                ),
            }
        }
        "delete_invite" => do_req(
            "DELETE",
            &format!("/invites/{}", path_escape(&id(0))),
            None,
        ),
        "delete_webhook" => do_req(
            "DELETE",
            &format!("/webhooks/{}", path_escape(&id(0))),
            None,
        ),
        "edit_webhook" => {
            let body = Value::empty_object();
            if options.get("name").is_some() {
                body.set(
                    "name",
                    text_value(&field_text(options, "name")),
                );
            }
            if let Some(channel) = options.get("channel") {
                body.set("channel_id", text_value(&arg_id(&channel)));
            }
            do_req(
                "PATCH",
                &format!("/webhooks/{}", path_escape(&id(0))),
                Some(&body),
            )
        }
        "send_webhook" => {
            let webhook_id = id(0);
            let mut token = option_text(options, &["token"]);
            if arg(0).is_object() {
                let from_arg = field_text(&arg(0), "token");
                if !from_arg.is_empty() {
                    token = from_arg;
                }
            }
            if token.is_empty() {
                return Err(
                    "send_webhook にはWebhookトークンが必要です。"
                        .to_string(),
                );
            }
            let content = payload
                .map(|payload| field_text(payload, "content"))
                .unwrap_or_default();
            let body = obj(vec![
                ("content", text_value(&content)),
                (
                    "allowed_mentions",
                    obj(vec![("parse", Value::list(Vec::new()))]),
                ),
            ]);
            for key in ["username", "avatar_url"] {
                if options.get(key).is_some() {
                    body.set(key, text_value(&field_text(options, key)));
                }
            }
            state.borrow().rest.request(
                "POST",
                &format!(
                    "/webhooks/{}/{}?wait=true",
                    path_escape(&webhook_id),
                    path_escape(&token)
                ),
                Some(&body),
            )?;
            Ok(())
        }
        "join_thread" => do_req(
            "PUT",
            &format!("{}/thread-members/@me", channel_path(&id(0))),
            None,
        ),
        "leave_thread" => do_req(
            "DELETE",
            &format!("{}/thread-members/@me", channel_path(&id(0))),
            None,
        ),
        "add_thread_member" => do_req(
            "PUT",
            &format!(
                "{}/thread-members/{}",
                channel_path(&id(0)),
                path_escape(&id(1))
            ),
            None,
        ),
        "remove_thread_member" => do_req(
            "DELETE",
            &format!(
                "{}/thread-members/{}",
                channel_path(&id(0)),
                path_escape(&id(1))
            ),
            None,
        ),
        "archive_thread" | "unarchive_thread" | "lock_thread"
        | "unlock_thread" | "edit_thread" => {
            let body = Value::empty_object();
            match name {
                "archive_thread" => {
                    body.set("archived", Value::Bool(true))
                }
                "unarchive_thread" => {
                    body.set("archived", Value::Bool(false))
                }
                "lock_thread" => body.set("locked", Value::Bool(true)),
                "unlock_thread" => {
                    body.set("locked", Value::Bool(false))
                }
                _ => {}
            }
            if options.get("name").is_some() {
                body.set(
                    "name",
                    text_value(&field_text(options, "name")),
                );
            }
            for key in ["archived", "locked", "invitable"] {
                if options.get(key).is_some() {
                    body.set(key, Value::Bool(bool_field(options, key)));
                }
            }
            if let Some(minutes) = options.get("auto_archive_minutes") {
                body.set(
                    "auto_archive_duration",
                    Value::Num(minutes.as_num().unwrap_or(0.0)),
                );
            }
            do_req("PATCH", &channel_path(&id(0)), Some(&body))
        }
        "add_thread_tags" | "remove_thread_tags"
        | "set_thread_tags" => {
            let thread_id = id(0);
            let raw = state.borrow().rest.request(
                "GET",
                &channel_path(&thread_id),
                None,
            )?;
            let mut current: Vec<String> = if name == "set_thread_tags" {
                Vec::new()
            } else {
                list_field(&raw, "applied_tags")
                    .iter()
                    .map(|tag| to_text(tag))
                    .collect()
            };
            let wanted = if arg(1).is_list() {
                arg(1).items()
            } else if args.len() > 1 {
                vec![arg(1)]
            } else {
                Vec::new()
            };
            for tag in wanted {
                let tag_id = arg_id(&tag);
                if name == "remove_thread_tags" {
                    current.retain(|item| item != &tag_id);
                } else if !current.contains(&tag_id) {
                    current.push(tag_id);
                }
            }
            current.sort();
            let body = obj(vec![(
                "applied_tags",
                Value::list(
                    current.iter().map(|tag| text_value(tag)).collect(),
                ),
            )]);
            do_req("PATCH", &channel_path(&thread_id), Some(&body))
        }
        "edit_stage" | "end_stage" => {
            if name == "end_stage" {
                return do_req(
                    "DELETE",
                    &format!(
                        "/stage-instances/{}",
                        path_escape(&channel_id)
                    ),
                    None,
                );
            }
            let mut topic = field_text(options, "topic");
            if !args.is_empty() {
                topic = to_text(&arg(0));
            }
            let body = obj(vec![("topic", text_value(&topic))]);
            do_req(
                "PATCH",
                &format!(
                    "/stage-instances/{}",
                    path_escape(&channel_id)
                ),
                Some(&body),
            )
        }
        "invite_speaker" | "move_to_audience" => {
            let body = obj(vec![
                ("channel_id", text_value(&channel_id)),
                (
                    "suppress",
                    Value::Bool(name == "move_to_audience"),
                ),
            ]);
            do_req(
                "PATCH",
                &format!("{}/voice", member_path(&id(0))),
                Some(&body),
            )
        }
        "edit_scheduled_event" | "delete_scheduled_event"
        | "start_scheduled_event" | "end_scheduled_event"
        | "cancel_scheduled_event" => {
            let path = format!(
                "{}/scheduled-events/{}",
                guild_path,
                path_escape(&id(0))
            );
            if name == "delete_scheduled_event"
                || name == "cancel_scheduled_event"
            {
                return do_req("DELETE", &path, None);
            }
            let body = Value::empty_object();
            match name {
                "start_scheduled_event" => {
                    body.set("status", Value::Num(2.0))
                }
                "end_scheduled_event" => {
                    body.set("status", Value::Num(3.0))
                }
                _ => {
                    for key in ["name", "description"] {
                        if options.get(key).is_some() {
                            body.set(
                                key,
                                text_value(&field_text(options, key)),
                            );
                        }
                    }
                    if options.get("start_at").is_some() {
                        body.set(
                            "scheduled_start_time",
                            text_value(&field_text(options, "start_at")),
                        );
                    }
                    if options.get("end_at").is_some() {
                        body.set(
                            "scheduled_end_time",
                            text_value(&field_text(options, "end_at")),
                        );
                    }
                    if options.get("location").is_some() {
                        body.set(
                            "entity_metadata",
                            obj(vec![(
                                "location",
                                text_value(&field_text(
                                    options, "location",
                                )),
                            )]),
                        );
                    }
                }
            }
            do_req("PATCH", &path, Some(&body))
        }
        "edit_automod_rule" | "delete_automod_rule" => {
            let path = format!(
                "{}/auto-moderation/rules/{}",
                guild_path,
                path_escape(&id(0))
            );
            if name == "delete_automod_rule" {
                return do_req("DELETE", &path, None);
            }
            let body = Value::empty_object();
            if options.get("name").is_some() {
                body.set(
                    "name",
                    text_value(&field_text(options, "name")),
                );
            }
            if options.get("enabled").is_some() {
                body.set(
                    "enabled",
                    Value::Bool(bool_field(options, "enabled")),
                );
            }
            if options.get("keywords").is_some() {
                let keywords: Vec<Value> =
                    list_field(options, "keywords")
                        .iter()
                        .map(|keyword| text_value(&to_text(keyword)))
                        .collect();
                body.set(
                    "trigger_metadata",
                    obj(vec![(
                        "keyword_filter",
                        Value::list(keywords),
                    )]),
                );
            }
            do_req("PATCH", &path, Some(&body))
        }
        "edit_guild" => {
            let body = Value::empty_object();
            for key in ["name", "description", "preferred_locale"] {
                if options.get(key).is_some() {
                    body.set(key, text_value(&field_text(options, key)));
                }
            }
            do_req("PATCH", &guild_path, Some(&body))
        }
        "edit_emoji" | "delete_emoji" => {
            let path = format!(
                "{}/emojis/{}",
                guild_path,
                path_escape(&id(0))
            );
            if name == "delete_emoji" {
                return do_req("DELETE", &path, None);
            }
            let body = Value::empty_object();
            if options.get("name").is_some() {
                body.set(
                    "name",
                    text_value(&field_text(options, "name")),
                );
            }
            do_req("PATCH", &path, Some(&body))
        }
        "edit_forum_tag" | "delete_forum_tag" => {
            let raw = state.borrow().rest.request(
                "GET",
                &channel_path(&channel_id),
                None,
            )?;
            let mut tags = Vec::new();
            for row in list_field(&raw, "available_tags") {
                if field_text(&row, "id") == id(0) {
                    if name == "delete_forum_tag" {
                        continue;
                    }
                    if options.get("name").is_some() {
                        row.set(
                            "name",
                            text_value(&field_text(options, "name")),
                        );
                    }
                }
                tags.push(row);
            }
            let body =
                obj(vec![("available_tags", Value::list(tags))]);
            do_req(
                "PATCH",
                &channel_path(&channel_id),
                Some(&body),
            )
        }
        "edit_sticker" | "delete_sticker" => {
            let path = format!(
                "{}/stickers/{}",
                guild_path,
                path_escape(&id(0))
            );
            if name == "delete_sticker" {
                return do_req("DELETE", &path, None);
            }
            let body = Value::empty_object();
            for key in ["name", "description", "tags"] {
                if options.get(key).is_some() {
                    body.set(key, text_value(&field_text(options, key)));
                }
            }
            do_req("PATCH", &path, Some(&body))
        }
        "edit_soundboard_sound" | "delete_soundboard_sound"
        | "play_soundboard_sound" => {
            if name == "play_soundboard_sound" {
                let body =
                    obj(vec![("sound_id", text_value(&id(0)))]);
                if !guild_id.is_empty() {
                    body.set(
                        "source_guild_id",
                        text_value(&guild_id),
                    );
                }
                return do_req(
                    "POST",
                    &format!(
                        "{}/send-soundboard-sound",
                        channel_path(&channel_id)
                    ),
                    Some(&body),
                );
            }
            let path = format!(
                "{}/soundboard-sounds/{}",
                guild_path,
                path_escape(&id(0))
            );
            if name == "delete_soundboard_sound" {
                return do_req("DELETE", &path, None);
            }
            let body = Value::empty_object();
            if options.get("name").is_some() {
                body.set(
                    "name",
                    text_value(&field_text(options, "name")),
                );
            }
            if let Some(volume) = options.get("volume") {
                body.set(
                    "volume",
                    Value::Num(volume.as_num().unwrap_or(0.0)),
                );
            }
            do_req("PATCH", &path, Some(&body))
        }
        "mute_member" | "unmute_member" | "deafen_member"
        | "undeafen_member" | "move_member"
        | "disconnect_member" => {
            let body = Value::empty_object();
            match name {
                "mute_member" => body.set("mute", Value::Bool(true)),
                "unmute_member" => {
                    body.set("mute", Value::Bool(false))
                }
                "deafen_member" => {
                    body.set("deaf", Value::Bool(true))
                }
                "undeafen_member" => {
                    body.set("deaf", Value::Bool(false))
                }
                "move_member" => {
                    body.set("channel_id", text_value(&id(1)))
                }
                _ => body.set("channel_id", Value::Null),
            }
            do_req("PATCH", &member_path(&id(0)), Some(&body))
        }
        "purge_messages" => {
            let limit = args
                .first()
                .and_then(|value| value.as_num())
                .map(|number| number as usize)
                .unwrap_or(50);
            purge_messages_live(state, &channel_id, limit, options)
        }
        _ => Err(format!(
            "action {} はこの実行系の実接続では未対応です。\
             Python版ではそのまま実行できます。",
            name
        )),
    }
}

// 📌 実HTTP（許可ホスト・SSRF対策・bearer_env値は出さない）
// 🔐 公開IPかどうか
fn is_public_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.octets()[0] == 0
                || (v4.octets()[0] == 100
                    && (64..128).contains(&v4.octets()[1]))
                || (v4.octets()[0] == 192
                    && v4.octets()[1] == 0
                    && v4.octets()[2] == 0)
                || (v4.octets()[0] == 198
                    && (v4.octets()[1] == 18
                        || v4.octets()[1] == 19))
                || v4.octets()[0] >= 240)
        }
        std::net::IpAddr::V6(v6) => {
            !(v6.is_loopback()
                || v6.is_multicast()
                || v6.is_unspecified()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80
                || (v6.segments()[0] == 0x2001
                    && v6.segments()[1] == 0x0db8))
        }
    }
}

// 🔐 解決先IPを検査するリゾルバ（DNS再バインド対策）
#[derive(Debug)]
struct SsrfResolver {
    local: bool,
}

impl ureq::unversioned::resolver::Resolver for SsrfResolver {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        _config: &ureq::config::Config,
        _timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<
        ureq::unversioned::resolver::ResolvedSocketAddrs,
        ureq::Error,
    > {
        use std::net::ToSocketAddrs;
        let host = uri.host().unwrap_or_default();
        let port = uri.port_u16().unwrap_or(
            if uri.scheme_str() == Some("https") {
                443
            } else {
                80
            },
        );
        let host_clean = host.trim_matches(|ch| ch == '[' || ch == ']');
        let addrs: Vec<std::net::SocketAddr> =
            (host_clean, port)
                .to_socket_addrs()
                .map_err(|_| ureq::Error::HostNotFound)?
                .collect();
        if addrs.is_empty() {
            return Err(ureq::Error::HostNotFound);
        }
        for addr in &addrs {
            if self.local {
                if !addr.ip().is_loopback() {
                    return Err(ureq::Error::HostNotFound);
                }
            } else if !is_public_ip(addr.ip()) {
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

// 💡 相対リダイレクト先を解決する
fn resolve_redirect(base: &str, location: &str) -> String {
    if location.contains("://") {
        return location.to_string();
    }
    let (scheme, rest) = match base.split_once("://") {
        Some(pair) => pair,
        None => return location.to_string(),
    };
    let authority = rest.split('/').next().unwrap_or_default();
    if let Some(path) = location.strip_prefix("//") {
        return format!("{}://{}", scheme, path);
    }
    if location.starts_with('/') {
        return format!("{}://{}{}", scheme, authority, location);
    }
    let base_path = rest
        .split_once('/')
        .map(|(_, path)| path)
        .unwrap_or_default();
    let dir = match base_path.rfind('/') {
        Some(index) => &base_path[..index + 1],
        None => "",
    };
    format!("{}://{}/{}{}", scheme, authority, dir, location)
}

// 💡 実HTTP通信を行う
fn live_http(
    bot: &Value,
    method: &str,
    raw_url: &str,
    options: &Value,
) -> Result<Value, String> {
    if !matches!(
        method,
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD"
    ) {
        return Err(format!(
            "httpのメソッドに対応していません: {}",
            method
        ));
    }
    for (key, _) in options.entries() {
        if !matches!(
            key.as_str(),
            "headers" | "body" | "json" | "timeout" | "max_bytes"
                | "follow_redirects" | "bearer_env" | "header_env"
                | "query"
        ) {
            return Err(format!(
                "httpのオプションに対応していません: {}",
                key
            ));
        }
    }
    let allow_hosts: Vec<String> = list_field(bot, "http_allow_hosts")
        .iter()
        .map(|value| to_text(value))
        .collect();
    let allow_local: Vec<String> = list_field(bot, "http_allow_local")
        .iter()
        .map(|value| to_text(value))
        .collect();
    let allow_http = bool_field(bot, "http_allow_http");
    let mut timeout = field(bot, "http_timeout")
        .as_num()
        .unwrap_or(5.0);
    if timeout == 0.0 {
        timeout = 5.0;
    }
    if let Some(value) = options.get("timeout") {
        timeout = value.as_num().unwrap_or(f64::NAN);
    }
    if !timeout.is_finite() || !(0.1..=30.0).contains(&timeout) {
        return Err(
            "httpのtimeoutは0.1〜30秒で指定してください。".to_string(),
        );
    }
    let mut max_bytes = field(bot, "http_max_bytes")
        .as_num()
        .unwrap_or(262144.0) as usize;
    if max_bytes == 0 {
        max_bytes = 262144;
    }
    if let Some(value) = options.get("max_bytes") {
        max_bytes = value.as_num().unwrap_or(0.0) as usize;
    }
    if !(1024..=1048576).contains(&max_bytes) {
        return Err(
            "httpのmax_bytesは1024〜1048576で指定してください。"
                .to_string(),
        );
    }
    let mut headers: Vec<(String, String)> = vec![
        ("User-Agent".to_string(), "SabaLang/0.37.0".to_string()),
        (
            "Accept".to_string(),
            "application/json, text/plain, */*".to_string(),
        ),
    ];
    let set_header = |headers: &mut Vec<(String, String)>,
                      name: &str,
                      value: &str|
     -> Result<(), String> {
        let valid_name = !name.is_empty()
            && name.chars().all(|ch| {
                ch.is_ascii_alphanumeric()
                    || "!#$%&'*+-.^_`|~".contains(ch)
            });
        let forbidden = matches!(
            name.to_ascii_lowercase().as_str(),
            "host" | "content-length" | "connection"
                | "transfer-encoding" | "proxy-authorization"
                | "proxy-connection" | "te" | "trailer" | "upgrade"
                | "expect"
        );
        if !valid_name || forbidden {
            return Err(format!(
                "httpヘッダー名が正しくありません: {}",
                name
            ));
        }
        if value.chars().count() > 4096
            || value.chars().any(|ch| (ch as u32) < 0x20)
        {
            return Err(format!(
                "httpヘッダー値が正しくありません: {}",
                name
            ));
        }
        headers.retain(|(existing, _)| {
            !existing.eq_ignore_ascii_case(name)
        });
        headers.push((name.to_string(), value.to_string()));
        Ok(())
    };
    let raw_headers = field(options, "headers");
    if raw_headers.is_object() {
        if raw_headers.entries().len() > 20 {
            return Err("httpヘッダーは20件までです。".to_string());
        }
        for (name, value) in raw_headers.entries() {
            set_header(&mut headers, &name, &to_text(&value))?;
        }
    }
    let env_name_valid = |name: &str| {
        !name.is_empty()
            && name.len() <= 64
            && name
                .chars()
                .next()
                .map(|ch| ch.is_ascii_uppercase())
                .unwrap_or(false)
            && name.chars().all(|ch| {
                ch.is_ascii_uppercase()
                    || ch.is_ascii_digit()
                    || ch == '_'
            })
    };
    if let Some(value) = options.get("bearer_env") {
        let env_name = to_text(&value);
        if !env_name_valid(&env_name) {
            return Err(
                "bearer_env の環境変数名が正しくありません。"
                    .to_string(),
            );
        }
        let secret = env::var(&env_name).unwrap_or_default();
        if secret.is_empty() {
            return Err(format!(
                "環境変数 {} が設定されていません。",
                env_name
            ));
        }
        set_header(
            &mut headers,
            "Authorization",
            &format!("Bearer {}", secret),
        )?;
    }
    let header_env = field(options, "header_env");
    if header_env.is_object() {
        if header_env.entries().len() > 5 {
            return Err("header_env は5件までです。".to_string());
        }
        for (header_name, env_value) in header_env.entries() {
            let env_name = to_text(&env_value);
            if !env_name_valid(&env_name) {
                return Err(
                    "header_env の環境変数名が正しくありません。"
                        .to_string(),
                );
            }
            let secret = env::var(&env_name).unwrap_or_default();
            if secret.is_empty() {
                return Err(format!(
                    "環境変数 {} が設定されていません。",
                    env_name
                ));
            }
            set_header(&mut headers, &header_name, &secret)?;
        }
    }
    let has_json = options.get("json").is_some();
    let has_body = options.get("body").is_some();
    if has_json && has_body {
        return Err(
            "httpのjsonとbodyは同時に指定できません。".to_string(),
        );
    }
    let mut body: Vec<u8> = Vec::new();
    if has_json {
        let json = options.get("json").unwrap();
        body = to_json(&json)
            .map_err(|_| {
                "httpのjsonを変換できませんでした。".to_string()
            })?
            .into_bytes();
        set_header(&mut headers, "Content-Type", "application/json")?;
    }
    if has_body {
        match options.get("body") {
            Some(Value::Str(text)) => body = text.into_bytes(),
            _ => {
                return Err(
                    "httpのbodyは文字列にしてください。".to_string(),
                )
            }
        }
    }
    if body.len() > 65536 {
        return Err("httpのリクエスト本文が大きすぎます。".to_string());
    }
    if (method == "GET" || method == "HEAD") && !body.is_empty() {
        return Err(format!("{} に本文は付けられません。", method));
    }
    let mut current_url = raw_url.to_string();
    let query = field(options, "query");
    if query.is_object() {
        if query.entries().len() > 20 {
            return Err("httpのqueryは20件までです。".to_string());
        }
        let mut pairs: Vec<String> = Vec::new();
        let mut entries = query.entries();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (key, value) in entries {
            if !matches!(value, Value::Null) {
                pairs.push(format!(
                    "{}={}",
                    query_escape(&key),
                    query_escape(&to_text(&value))
                ));
            }
        }
        if !pairs.is_empty() {
            let separator = if current_url.contains('?') {
                "&"
            } else {
                "?"
            };
            current_url =
                format!("{}{}{}", current_url, separator, pairs.join("&"));
        }
    }
    let follow = bool_field(options, "follow_redirects");
    let mut current_method = method.to_string();
    let mut current_body = body;
    for redirect in 0..=3 {
        let parsed = validate_http_url(
            &current_url,
            &allow_hosts,
            &allow_local,
            allow_http,
        )
        .map_err(|flow| flow_message(&flow))?;
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs_f64(timeout)))
            .build();
        let agent = ureq::Agent::with_parts(
            config,
            ureq::unversioned::transport::DefaultConnector::default(),
            SsrfResolver { local: parsed.local },
        );
        let response = {
            let mut request = ureq::http::Request::builder()
                .method(current_method.as_str())
                .uri(&current_url);
            for (name, value) in &headers {
                request = request.header(name.as_str(), value.as_str());
            }
            match request.body(current_body.clone()) {
                Ok(request) => agent.run(request),
                Err(_) => {
                    return Err(
                        "httpリクエストを作れませんでした。".to_string(),
                    )
                }
            }
        };
        let mut response = response.map_err(|_| {
            format!(
                "http通信に失敗しました（{}）。接続先と許可設定を確認してください。",
                parsed.host
            )
        })?;
        let status = response.status().as_u16();
        let mut response_headers: Vec<(String, String)> = Vec::new();
        for (name, value) in response.headers() {
            response_headers.push((
                name.as_str().to_ascii_lowercase(),
                value.to_str().unwrap_or_default().to_string(),
            ));
        }
        response_headers.sort_by(|a, b| a.0.cmp(&b.0));
        let location = response_headers
            .iter()
            .find(|(name, _)| name == "location")
            .map(|(_, value)| value.clone())
            .unwrap_or_default();
        let content_type = response_headers
            .iter()
            .find(|(name, _)| name == "content-type")
            .map(|(_, value)| value.clone())
            .unwrap_or_default();
        let data = response
            .body_mut()
            .with_config()
            .limit((max_bytes + 1) as u64)
            .read_to_vec()
            .map_err(|_| "http応答を読めませんでした。".to_string())?;
        if data.len() > max_bytes {
            return Err(format!(
                "http応答が max_bytes {} を超えました。",
                max_bytes
            ));
        }
        let is_redirect =
            matches!(status, 301 | 302 | 303 | 307 | 308);
        if follow && is_redirect && !location.is_empty() {
            if redirect >= 3 {
                return Err(
                    "httpのリダイレクトが多すぎます。".to_string(),
                );
            }
            current_url = resolve_redirect(&current_url, &location);
            headers.retain(|(name, _)| {
                !name.eq_ignore_ascii_case("authorization")
                    && !name.eq_ignore_ascii_case("cookie")
            });
            if status == 303
                || ((status == 301 || status == 302)
                    && current_method != "GET"
                    && current_method != "HEAD")
            {
                current_method = "GET".to_string();
                current_body = Vec::new();
                headers.retain(|(name, _)| {
                    !name.eq_ignore_ascii_case("content-type")
                });
            }
            continue;
        }
        let text = String::from_utf8_lossy(&data).into_owned();
        let trimmed = text.trim();
        let json_value = if content_type.contains("json")
            || trimmed.starts_with('{')
            || trimmed.starts_with('[')
        {
            serde_json::from_str::<serde_json::Value>(&text)
                .map(|value| from_serde(&value))
                .unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        let headers_value = Value::empty_object();
        for (name, value) in response_headers {
            match headers_value.get(&name) {
                Some(existing) => headers_value.set(
                    &name,
                    text_value(&format!(
                        "{}, {}",
                        to_text(&existing),
                        value
                    )),
                ),
                None => {
                    headers_value.set(&name, text_value(&value));
                }
            }
        }
        return Ok(obj(vec![
            ("status", Value::Num(status as f64)),
            ("ok", Value::Bool((200..300).contains(&status))),
            ("headers", headers_value),
            ("text", text_value(&text)),
            ("json", json_value),
            ("url", text_value(&current_url)),
            ("bytes", Value::Num(data.len() as f64)),
        ]));
    }
    Err("httpのリダイレクトが多すぎます。".to_string())
}

// 📌 汎用Gatewayイベント
impl Bot {
    // 💡 追加イベントを文脈付きでハンドラへ流す
    fn on_generic_event(&mut self, event: &str, data: &Value) {
        let guild_id = field_text(data, "guild_id");
        let channel_id = field_text(data, "channel_id");
        let guild_raw = self
            .state
            .borrow()
            .guild_cache
            .get(&guild_id)
            .cloned()
            .unwrap_or(Value::Null);
        let guild_value = if guild_raw.is_object() {
            guild_record(&guild_raw)
        } else {
            obj(vec![("id", text_value(&guild_id))])
        };
        let channel_raw = self
            .state
            .borrow()
            .channel_cache
            .get(&channel_id)
            .cloned()
            .unwrap_or_else(|| {
                obj(vec![("id", text_value(&channel_id))])
            });
        let mut extra: Vec<(&str, Value)> = vec![
            ("guild", guild_value),
            ("channel", channel_record(&channel_raw)),
        ];
        let mut message_id: Option<String> = None;
        let handler = match event {
            "GUILD_DELETE" => {
                let id = field_text(data, "id");
                {
                    let mut state = self.state.borrow_mut();
                    state.guild_cache.remove(&id);
                    state.known_guilds.remove(&id);
                }
                extra[0].1 = obj(vec![("id", text_value(&id))]);
                "guild_leave"
            }
            "GUILD_MEMBER_ADD" | "GUILD_MEMBER_REMOVE"
            | "GUILD_MEMBER_UPDATE" => {
                let user = field(data, "user");
                let member =
                    member_record(data, &user, &guild_raw);
                extra.push(("member", member.clone()));
                extra.push(("author", member.clone()));
                extra.push(("user", member));
                match event {
                    "GUILD_MEMBER_ADD" => "member_join",
                    "GUILD_MEMBER_REMOVE" => "member_leave",
                    _ => "member_update",
                }
            }
            "MESSAGE_UPDATE" | "MESSAGE_DELETE" => {
                let message = message_record(data);
                message_id = Some(field_text(data, "id"));
                let author = field(&message, "author");
                extra.push(("message", message.clone()));
                extra.push(("before", message.clone()));
                extra.push(("after", message));
                extra.push(("member", author.clone()));
                extra.push(("author", author.clone()));
                extra.push(("user", author));
                if event == "MESSAGE_UPDATE" {
                    "message_edit"
                } else {
                    "message_delete"
                }
            }
            "MESSAGE_DELETE_BULK" => {
                let ids = list_field(data, "ids");
                let messages: Vec<Value> = ids
                    .iter()
                    .map(|id| {
                        obj(vec![
                            ("id", text_value(&to_text(id))),
                            (
                                "channel_id",
                                text_value(&channel_id),
                            ),
                            ("guild_id", text_value(&guild_id)),
                        ])
                    })
                    .collect();
                extra.push(("messages", Value::list(messages)));
                extra.push(("message_ids", Value::list(ids.clone())));
                extra.push((
                    "message_count",
                    Value::Num(ids.len() as f64),
                ));
                "message_bulk_delete"
            }
            "VOICE_STATE_UPDATE" => {
                let user_id = field_text(data, "user_id");
                let key = format!("{}:{}", guild_id, user_id);
                let before = self
                    .state
                    .borrow()
                    .voice_states
                    .get(&key)
                    .cloned()
                    .unwrap_or(Value::Null);
                // 💡 before/afterは音声状態の形（仕様どおり）
                let channel_of = |state: &Value| -> Value {
                    let id = field_text(state, "channel_id");
                    if id.is_empty() {
                        return Value::Null;
                    }
                    let raw = self
                        .state
                        .borrow()
                        .channel_cache
                        .get(&id)
                        .cloned();
                    match raw {
                        Some(raw) => channel_record(&raw),
                        None => obj(vec![
                            ("id", text_value(&id)),
                            ("name", text_value("")),
                            ("type", text_value("voice")),
                            ("voice", Value::Bool(true)),
                            ("members", Value::list(Vec::new())),
                        ]),
                    }
                };
                let state_of = |state: &Value| -> Value {
                    obj(vec![
                        ("channel", channel_of(state)),
                        (
                            "self_mute",
                            Value::Bool(bool_field(state, "self_mute")),
                        ),
                        (
                            "self_deaf",
                            Value::Bool(bool_field(state, "self_deaf")),
                        ),
                        (
                            "mute",
                            Value::Bool(bool_field(state, "mute")),
                        ),
                        (
                            "deaf",
                            Value::Bool(bool_field(state, "deaf")),
                        ),
                        (
                            "streaming",
                            Value::Bool(bool_field(
                                state,
                                "self_stream",
                            )),
                        ),
                        (
                            "video",
                            Value::Bool(bool_field(
                                state,
                                "self_video",
                            )),
                        ),
                        (
                            "suppress",
                            Value::Bool(bool_field(state, "suppress")),
                        ),
                        (
                            "requested_to_speak_at",
                            text_value(&field_text(
                                state,
                                "request_to_speak_timestamp",
                            )),
                        ),
                    ])
                };
                let after_state = state_of(data);
                let after_channel = field(&after_state, "channel");
                {
                    let mut state = self.state.borrow_mut();
                    if field_text(data, "channel_id").is_empty() {
                        state.voice_states.remove(&key);
                    } else {
                        state.voice_states.insert(key, data.clone());
                    }
                }
                let member_raw = field(data, "member");
                let user = field(&member_raw, "user");
                let member =
                    member_record(&member_raw, &user, &guild_raw);
                member.set("voice_channel", after_channel);
                extra.push(("before", state_of(&before)));
                extra.push(("after", after_state));
                extra.push(("member", member.clone()));
                extra.push(("author", member.clone()));
                extra.push(("user", member));
                "voice_state"
            }
            "THREAD_CREATE" | "THREAD_UPDATE" | "THREAD_DELETE" => {
                let thread = channel_record(data);
                {
                    let mut state = self.state.borrow_mut();
                    let id = field_text(data, "id");
                    if event == "THREAD_DELETE" {
                        state.channel_cache.remove(&id);
                    } else if !id.is_empty() {
                        state.channel_cache.insert(id, data.clone());
                    }
                }
                extra[1].1 = thread.clone();
                extra.push(("thread", thread));
                match event {
                    "THREAD_CREATE" => "thread_create",
                    "THREAD_UPDATE" => "thread_update",
                    _ => "thread_delete",
                }
            }
            "INVITE_CREATE" | "INVITE_DELETE" => {
                extra.push(("invite", invite_record(data)));
                if event == "INVITE_CREATE" {
                    "invite_create"
                } else {
                    "invite_delete"
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE"
            | "CHANNEL_DELETE" => {
                let channel = channel_record(data);
                {
                    let mut state = self.state.borrow_mut();
                    let id = field_text(data, "id");
                    if event == "CHANNEL_DELETE" {
                        state.channel_cache.remove(&id);
                    } else if !id.is_empty() {
                        state.channel_cache.insert(id, data.clone());
                        let name = field_text(data, "name");
                        if !name.is_empty() {
                            state.channels_by_name.insert(
                                name,
                                field_text(data, "id"),
                            );
                        }
                    }
                }
                extra[1].1 = channel;
                match event {
                    "CHANNEL_CREATE" => "channel_create",
                    "CHANNEL_UPDATE" => "channel_update",
                    _ => "channel_delete",
                }
            }
            "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE"
            | "GUILD_ROLE_DELETE" => {
                let role = if event == "GUILD_ROLE_DELETE" {
                    obj(vec![(
                        "id",
                        text_value(&field_text(data, "role_id")),
                    )])
                } else {
                    role_record(&field(data, "role"))
                };
                extra.push(("role", role));
                match event {
                    "GUILD_ROLE_CREATE" => "role_create",
                    "GUILD_ROLE_UPDATE" => "role_update",
                    _ => "role_delete",
                }
            }
            "MESSAGE_REACTION_ADD" | "MESSAGE_REACTION_REMOVE" => {
                let emoji_raw = field(data, "emoji");
                let emoji = emoji_record(&emoji_raw);
                message_id = Some(field_text(data, "message_id"));
                extra.push(("emoji", emoji.clone()));
                extra.push((
                    "reaction",
                    obj(vec![
                        (
                            "emoji",
                            text_value(&field_text(&emoji, "name")),
                        ),
                        ("count", Value::Num(1.0)),
                    ]),
                ));
                extra.push((
                    "message",
                    obj(vec![
                        (
                            "id",
                            text_value(&field_text(
                                data, "message_id",
                            )),
                        ),
                        ("channel_id", text_value(&channel_id)),
                        ("guild_id", text_value(&guild_id)),
                    ]),
                ));
                let member_raw = field(data, "member");
                let user = if member_raw.is_object() {
                    field(&member_raw, "user")
                } else {
                    obj(vec![(
                        "id",
                        text_value(&field_text(data, "user_id")),
                    )])
                };
                let member =
                    member_record(&member_raw, &user, &guild_raw);
                extra.push(("member", member.clone()));
                extra.push(("author", member.clone()));
                extra.push(("user", member));
                if event == "MESSAGE_REACTION_ADD" {
                    "reaction_add"
                } else {
                    "reaction_remove"
                }
            }
            _ => return,
        };
        let context = self.base_context(extra);
        self.dispatch_event(
            handler,
            context,
            if channel_id.is_empty() {
                None
            } else {
                Some(channel_id)
            },
            if guild_id.is_empty() {
                None
            } else {
                Some(guild_id)
            },
            message_id,
        );
    }
}
