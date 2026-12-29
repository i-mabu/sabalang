// 📌 SabaLang Rust実接続（Discord Gateway + REST）
// 💡 VM本体は ../main.rs を include! して再利用し、重複を持たない
// 💡 dry-run単体ビルド（rustc main.rs）は外部クレートなしのまま
// 💡 使い方: DISCORD_TOKEN=... cargo run --release -- bot.ir.json
// 💡 動作確認: cargo run -- bot.ir.json --dry-run（トークン不要）
// 🔐 トークンは環境変数 DISCORD_TOKEN をこのランタイムだけが読む
// 🔐 接続先は discord.com のRESTと、そこが返すGatewayだけに固定する
// 🔐 メンションは許可宣言がない限り allowed_mentions parse=[]
// 🔐 命令数上限10000はイベント単位でVM側が維持する
// 🔐 コマンド制限（サーバー・チャンネル・権限・Botオーナー・
// 🔐 クールダウン・文脈）は実行前に判定し、案内文で拒否する
#![allow(dead_code)]

use std::time::{Duration, Instant};
// 💡 HashMap等はincludeするVM側（../main.rs）のuseを共有する

mod program;

include!("../../main.rs");

// 📌 JSON変換（VMのValueとserde_jsonの間）
// 💡 VMの値をserde_jsonへ
fn to_serde(value: &Value) -> serde_json::Value {
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(flag) => serde_json::Value::Bool(*flag),
        Value::Num(number) => {
            if number.fract() == 0.0 && number.abs() < 9.0e15 {
                serde_json::json!(*number as i64)
            } else {
                serde_json::json!(*number)
            }
        }
        Value::Str(text) => serde_json::Value::String(text.clone()),
        Value::List(_) => serde_json::Value::Array(
            value.items().iter().map(to_serde).collect(),
        ),
        Value::Object(_) => {
            let mut map = serde_json::Map::new();
            for (key, item) in value.entries() {
                map.insert(key, to_serde(&item));
            }
            serde_json::Value::Object(map)
        }
    }
}

// 💡 serde_jsonの値をVMの値へ（数値はf64、IDは文字列のまま）
fn from_serde(value: &serde_json::Value) -> Value {
    match value {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(flag) => Value::Bool(*flag),
        serde_json::Value::Number(number) => {
            Value::Num(number.as_f64().unwrap_or(0.0))
        }
        serde_json::Value::String(text) => Value::Str(text.clone()),
        serde_json::Value::Array(items) => {
            Value::list(items.iter().map(from_serde).collect())
        }
        serde_json::Value::Object(map) => Value::object(
            map.iter()
                .map(|(key, item)| (key.clone(), from_serde(item)))
                .collect(),
        ),
    }
}

// 💡 レコードを作る短縮形
fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::object(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

// 💡 文字列の値
fn text(value: &str) -> Value {
    Value::Str(value.to_string())
}

// 💡 項目を文字列で読む（なければ空文字）
fn field_text(value: &Value, key: &str) -> String {
    to_text(&field(value, key))
}

// 💡 DiscordのIDらしい文字列か
fn is_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() >= 5
        && value.chars().all(|ch| ch.is_ascii_digit())
}

// 📌 コマンド制限（Python版 commands.py / env_config.py と同じ意味論）
// 💡 制限のないコマンドは判定自体を行わず高速経路を保つ
// 🔐 判定できない材料は安全側（拒否）に倒す

// 💡 実行者の文脈（判定に必要な材料だけ）
struct ActorContext {
    // 💡 "guild" / "bot_dm" / "private_channel"
    context: &'static str,
    // 💡 ユーザーインストール経由の実行か
    install_user: bool,
    guild_id: String,
    channel_id: String,
    user_id: String,
    // 💡 interactionのmember.permissions（文字列のビット列）
    member_permissions: Option<u64>,
    // 💡 prefix用: メッセージのmember.roles（ロール権限表で解決）
    member_roles: Vec<String>,
    // 💡 Bot側の実効権限（app_permissions等、不明はNone）
    bot_permissions: Option<u64>,
}

// 💡 権限名→ビット位置（Discord公式の権限フラグ）
fn permission_bit(name: &str) -> Option<u32> {
    Some(match name {
        "create_instant_invite" => 0,
        "kick_members" => 1,
        "ban_members" => 2,
        "administrator" => 3,
        "manage_channels" => 4,
        "manage_guild" => 5,
        "add_reactions" => 6,
        "view_audit_log" => 7,
        "priority_speaker" => 8,
        "stream" => 9,
        "view_channel" => 10,
        "send_messages" => 11,
        "send_tts_messages" => 12,
        "manage_messages" => 13,
        "embed_links" => 14,
        "attach_files" => 15,
        "read_message_history" => 16,
        "mention_everyone" => 17,
        "use_external_emojis" => 18,
        "view_guild_insights" => 19,
        "connect" => 20,
        "speak" => 21,
        "mute_members" => 22,
        "deafen_members" => 23,
        "move_members" => 24,
        "use_voice_activation" => 25,
        "change_nickname" => 26,
        "manage_nicknames" => 27,
        "manage_roles" | "manage_permissions" => 28,
        "manage_webhooks" => 29,
        "manage_emojis_and_stickers" | "manage_expressions" => 30,
        "use_application_commands" => 31,
        "request_to_speak" => 32,
        "manage_events" => 33,
        "manage_threads" => 34,
        "create_public_threads" => 35,
        "create_private_threads" => 36,
        "use_external_stickers" => 37,
        "send_messages_in_threads" => 38,
        "use_embedded_activities" => 39,
        "moderate_members" => 40,
        "use_soundboard" => 42,
        "create_expressions" => 43,
        "create_events" => 44,
        "use_external_sounds" => 45,
        "send_voice_messages" => 46,
        "set_voice_channel_status" => 48,
        "send_polls" | "create_polls" => 49,
        "use_external_apps" => 50,
        "pin_messages" => 51,
        "bypass_slowmode" => 52,
        _ => return None,
    })
}

// 💡 ユーザーIDらしい形か（17〜20桁の数字、Python版と同じ）
fn is_user_id(value: &str) -> bool {
    (17..=20).contains(&value.len())
        && value.chars().all(|ch| ch.is_ascii_digit())
}

// 💡 BotオーナーのID集合（直書きと環境変数値の合併、形の悪い値は捨てる）
// 🔐 未設定なら誰もオーナーにならない（安全側）
fn owner_ids_from(
    declared: &[String],
    env_values: &[Option<String>],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for id in declared {
        if is_user_id(id) && !found.contains(id) {
            found.push(id.clone());
        }
    }
    for value in env_values.iter().flatten() {
        for part in parse_env_list(value) {
            if is_user_id(&part) && !found.contains(&part) {
                found.push(part);
            }
        }
    }
    found
}

// 💡 IRからBotオーナーを解決する（bot.owner_ids と bot.owner_env）
// 💡 owner_env を運ばない旧IRでは、規約として環境変数
// 💡 SABA_OWNER_ID（サンプルの owner_env 名）を読む
fn resolve_owner_ids(ir: &Value) -> Vec<String> {
    let bot = field(ir, "bot");
    let declared: Vec<String> = list_field(&bot, "owner_ids")
        .iter()
        .map(|id| to_text(id))
        .collect();
    let mut names: Vec<String> = Vec::new();
    match bot.get("owner_env") {
        Some(_) => {
            let owner_env = field_text(&bot, "owner_env");
            if !owner_env.is_empty()
                && !is_secret_env_name(&owner_env)
            {
                names.push(owner_env);
            }
        }
        None => names.push("SABA_OWNER_ID".to_string()),
    }
    let values: Vec<Option<String>> =
        names.iter().map(|name| env::var(name).ok()).collect();
    owner_ids_from(&declared, &values)
}

// 💡 制限判定が要るコマンドか（要らない場合は何も読まない）
fn needs_restriction_check(
    command: &Value,
    actor: &ActorContext,
) -> bool {
    actor.install_user
        || !list_field(command, "guild_ids").is_empty()
        || field(command, "contexts").is_list()
        || field(command, "installs").is_list()
        || bool_field(command, "guild_only")
        || !list_field(command, "channel_ids").is_empty()
        || !field_text(command, "channel_env").is_empty()
        || !list_field(command, "permissions").is_empty()
        || !list_field(command, "bot_permissions").is_empty()
        || bool_field(command, "bot_owner_only")
}

// 💡 文脈・インストール・サーバー指定の案内（Python版 context_notice）
fn context_notice(
    command: &Value,
    actor: &ActorContext,
) -> Option<&'static str> {
    let installs = field(command, "installs");
    let install = if actor.install_user { "user" } else { "guild" };
    let install_ok = if installs.is_list() {
        installs.items().iter().any(|item| to_text(item) == install)
    } else {
        install == "guild"
    };
    if !install_ok {
        return Some(if actor.install_user {
            "このコマンドはユーザーインストールでは使えません。"
        } else {
            "このコマンドはサーバーへのインストールでは使えません。"
        });
    }
    let guild_ids = list_field(command, "guild_ids");
    if !guild_ids.is_empty() {
        let allowed = actor.context == "guild"
            && guild_ids
                .iter()
                .any(|id| to_text(id) == actor.guild_id);
        return if allowed {
            None
        } else {
            Some("このコマンドはこのサーバーでは使えません。")
        };
    }
    let contexts = field(command, "contexts");
    if contexts.is_list() {
        let allowed = contexts
            .items()
            .iter()
            .any(|item| to_text(item) == actor.context);
        if !allowed {
            return Some(if actor.context == "guild" {
                "このコマンドはサーバー内では使えません。"
            } else {
                "このコマンドはサーバー内だけで使えます。"
            });
        }
    } else if bool_field(command, "guild_only")
        && actor.context != "guild"
    {
        return Some("このコマンドはサーバー内だけで使えます。");
    }
    None
}

// 💡 チャンネル制限の案内（Python版 channel_notice）
// 💡 channel_env の環境変数が設定されていればそのリストで上書きし、
// 💡 環境変数だけ指定で未設定なら空リスト＝どこでも不可（安全側）
fn channel_notice(
    command: &Value,
    actor: &ActorContext,
    channel_env_raw: Option<&str>,
) -> Option<&'static str> {
    let channel_ids = list_field(command, "channel_ids");
    let channel_env = field_text(command, "channel_env");
    if channel_ids.is_empty() && channel_env.is_empty() {
        return None;
    }
    let allowed: Vec<String> = if !channel_env.is_empty() {
        match channel_env_raw {
            Some(raw) if !raw.trim().is_empty() => parse_env_list(raw)
                .into_iter()
                .filter(|id| {
                    !id.is_empty()
                        && id.chars().all(|ch| ch.is_ascii_digit())
                })
                .collect(),
            _ if channel_ids.is_empty() => Vec::new(),
            _ => channel_ids.iter().map(|id| to_text(id)).collect(),
        }
    } else {
        channel_ids.iter().map(|id| to_text(id)).collect()
    };
    if allowed.iter().any(|id| id == &actor.channel_id) {
        None
    } else {
        Some("このコマンドは決められたチャンネルでだけ使えます。")
    }
}

// 💡 実行者の権限ビット列（interaction優先、prefixはロール権限表）
// 🔐 材料が無ければNone（呼び出し側で安全側に拒否する）
fn actor_permissions(
    actor: &ActorContext,
    guild_roles: Option<&HashMap<String, u64>>,
) -> Option<u64> {
    if let Some(bits) = actor.member_permissions {
        return Some(bits);
    }
    let roles = guild_roles?;
    // 💡 @everyone ロールのIDはサーバーIDと同じ
    let mut bits = roles.get(&actor.guild_id).copied().unwrap_or(0);
    for role_id in &actor.member_roles {
        if let Some(role_bits) = roles.get(role_id) {
            bits |= role_bits;
        }
    }
    Some(bits)
}

// 💡 権限・Botオーナーの案内（Python版と同じ文面・同じ順序）
fn permission_notice(
    command: &Value,
    actor: &ActorContext,
    owner_ids: &[String],
    guild_roles: Option<&HashMap<String, u64>>,
) -> Option<&'static str> {
    let permissions = list_field(command, "permissions");
    if !permissions.is_empty() {
        if actor.context != "guild" {
            return Some("このコマンドを使う権限がありません。");
        }
        let bits = actor_permissions(actor, guild_roles);
        let allowed = match bits {
            // 💡 administrator は全許可
            Some(bits) if bits & (1u64 << 3) != 0 => true,
            Some(bits) => permissions.iter().all(|name| {
                permission_bit(&to_text(name))
                    .map(|bit| bits & (1u64 << bit) != 0)
                    .unwrap_or(false)
            }),
            None => false,
        };
        if !allowed {
            return Some("このコマンドを使う権限がありません。");
        }
    }
    if bool_field(command, "bot_owner_only")
        && !owner_ids.iter().any(|id| id == &actor.user_id)
    {
        return Some("この操作はBotのオーナーだけが使えます。");
    }
    // 🔐 Bot側権限（Python版と同じくpermissionsと
    // 🔐 bot_permissionsの両方をBotが持つこと。
    // 🔐 DM・判定材料なしは通す。administratorは全許可）
    let mut required = list_field(command, "permissions");
    required.extend(list_field(command, "bot_permissions"));
    if !actor.guild_id.is_empty() && !required.is_empty() {
        if let Some(bits) = actor.bot_permissions {
            let allowed = bits & (1u64 << 3) != 0
                || required.iter().all(|name| {
                    permission_bit(&to_text(name))
                        .map(|bit| bits & (1u64 << bit) != 0)
                        .unwrap_or(false)
                });
            if !allowed {
                return Some(
                    "Botに必要な権限がありません。\
                     Botの権限とロール順位を確認してください。",
                );
            }
        }
    }
    None
}

// 💡 制限全体の案内（文脈→チャンネル→権限→オーナーの順）
// 💡 channel_env_raw は channel_env 指定時の環境変数値（未設定はNone）
fn restriction_notice(
    command: &Value,
    actor: &ActorContext,
    owner_ids: &[String],
    channel_env_raw: Option<&str>,
    guild_roles: Option<&HashMap<String, u64>>,
) -> Option<&'static str> {
    if let Some(notice) = context_notice(command, actor) {
        return Some(notice);
    }
    if let Some(notice) =
        channel_notice(command, actor, channel_env_raw)
    {
        return Some(notice);
    }
    permission_notice(command, actor, owner_ids, guild_roles)
}

// 💡 クールダウン中の案内文（Python版 cooldown_notice）
fn cooldown_notice_text(remaining_seconds: f64) -> String {
    let wait = (remaining_seconds.ceil() as i64).max(1);
    let text = if wait >= 3600 {
        format!("約{}時間", (wait as f64 / 3600.0).ceil() as i64)
    } else if wait >= 60 {
        format!("約{}分", (wait as f64 / 60.0).ceil() as i64)
    } else {
        format!("あと{}秒", wait)
    };
    format!(
        "クールダウン中です。{}待ってからもう一度試してください。",
        text
    )
}

// 💡 クールダウンのキー（Python版 CooldownTracker と同じ形）
fn cooldown_key(command: &Value, actor: &ActorContext) -> String {
    let kind = {
        let declared = field_text(command, "kind");
        if declared.is_empty() {
            "slash".to_string()
        } else {
            declared
        }
    };
    let mut path: Vec<String> = list_field(command, "path")
        .iter()
        .map(|part| to_text(part))
        .collect();
    if path.is_empty() {
        path.push(field_text(command, "name"));
    }
    let scope = {
        let declared = field_text(command, "cooldown_scope");
        if declared.is_empty() {
            "user".to_string()
        } else {
            declared
        }
    };
    let scope_id = match scope.as_str() {
        "guild" => {
            if actor.guild_id.is_empty() {
                format!("dm:{}", actor.user_id)
            } else {
                actor.guild_id.clone()
            }
        }
        "channel" => {
            if actor.channel_id.is_empty() {
                format!("dm:{}", actor.user_id)
            } else {
                actor.channel_id.clone()
            }
        }
        "global" => "global".to_string(),
        _ => actor.user_id.clone(),
    };
    format!("{}:{}:{}:{}", kind, path.join(" "), scope, scope_id)
}

// 💡 クールダウンの記録（使える場合は記録してNone、待つ場合は残り秒数）
fn cooldown_record(
    cooldowns: &mut HashMap<String, Vec<Instant>>,
    key: &str,
    seconds: f64,
    rate: usize,
    now: Instant,
) -> Option<f64> {
    let window = cooldowns.entry(key.to_string()).or_default();
    // 💡 古い記録は先頭から落とす（全走査しない）
    let mut drop = 0;
    while drop < window.len()
        && now.duration_since(window[drop]).as_secs_f64() >= seconds
    {
        drop += 1;
    }
    if drop > 0 {
        window.drain(..drop);
    }
    if window.len() >= rate.max(1) {
        let remaining =
            seconds - now.duration_since(window[0]).as_secs_f64();
        return Some(remaining.max(0.0));
    }
    window.push(now);
    None
}

// 💡 プレフィックスコマンドの使い方の行（Python版 usage_text）
fn prefix_usage(command: &Value, prefix: &str) -> String {
    let mut parts =
        vec![format!("{}{}", prefix, field_text(command, "name"))];
    for option in list_field(command, "options") {
        let choices = list_field(&option, "choices");
        let shown = if choices.is_empty() {
            format!("<{}>", field_text(&option, "name"))
        } else {
            let values: Vec<String> = choices
                .iter()
                .map(|choice| to_text(&field(choice, "value")))
                .collect();
            format!("<{}>", values.join("|"))
        };
        if bool_field(&option, "required") {
            parts.push(shown);
        } else {
            parts.push(format!(
                "[{}]",
                &shown[1..shown.len() - 1]
            ));
        }
    }
    parts.join(" ")
}

// 📌 Discord REST（接続先は discord.com に固定）
const API_BASE: &str = "https://discord.com/api/v10";

struct Rest {
    token: String,
    agent: ureq::Agent,
    // 💡 テストで差し替えるための接続先（既定はDiscord）
    base: String,
}

impl Rest {
    // 💡 RESTクライアントを作る
    fn new(token: String) -> Rest {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        Rest {
            token,
            agent: ureq::Agent::new_with_config(config),
            base: API_BASE.to_string(),
        }
    }

    // 💡 APIを呼ぶ。429はretry_afterだけ待って最大3回まで
    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        let url = format!("{}{}", self.base, path);
        let payload = body.map(|value| to_serde(value).to_string());
        for attempt in 0..3 {
            // 💡 ureqはボディ有無で型が分かれるため分岐する
            macro_rules! send_request {
                ($builder:expr) => {{
                    let builder = $builder
                        .header(
                            "Authorization",
                            &format!("Bot {}", self.token),
                        )
                        .header(
                            "User-Agent",
                            "DiscordBot (sabalang-rust-runtime, 0.1.0)",
                        );
                    match &payload {
                        Some(payload) => builder
                            .header(
                                "Content-Type",
                                "application/json",
                            )
                            .send(payload.as_str()),
                        None => builder.send(""),
                    }
                }};
            }
            let response = match method {
                "GET" => {
                    let builder = self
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
                    builder.call()
                }
                "POST" => send_request!(self.agent.post(&url)),
                "PUT" => send_request!(self.agent.put(&url)),
                "PATCH" => send_request!(self.agent.patch(&url)),
                "DELETE" => self
                    .agent
                    .delete(&url)
                    .header(
                        "Authorization",
                        &format!("Bot {}", self.token),
                    )
                    .header(
                        "User-Agent",
                        "DiscordBot (sabalang-rust-runtime, 0.1.0)",
                    )
                    .call(),
                _ => {
                    return Err(format!(
                        "対応していないHTTPメソッドです: {}",
                        method
                    ))
                }
            };
            let mut response = match response {
                Ok(response) => response,
                Err(error) => {
                    return Err(format!(
                        "Discord APIへ接続できません: {}",
                        error
                    ))
                }
            };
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
                .and_then(|value| {
                    value.get("retry_after")?.as_f64()
                })
                .unwrap_or(1.0)
                .clamp(0.1, 60.0);
                std::thread::sleep(Duration::from_secs_f64(wait));
                continue;
            }
            if !(200..300).contains(&status) {
                let detail =
                    serde_json::from_str::<serde_json::Value>(&raw)
                        .ok()
                        .and_then(|value| {
                            value
                                .get("message")
                                .and_then(|m| m.as_str())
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
            return match serde_json::from_str::<serde_json::Value>(
                &raw,
            ) {
                Ok(value) => Ok(from_serde(&value)),
                Err(_) => Ok(Value::Null),
            };
        }
        Err("Discord APIのレート制限で実行できませんでした。"
            .to_string())
    }
}

// 📌 アクションをDiscordの送信形式へ
// 💡 絵文字（文字列 / 名前:ID / レコード）をDiscord形式へ
fn emoji_json(value: &Value) -> Option<Value> {
    match value {
        Value::Str(text) if !text.is_empty() => {
            if let Some((name, id)) = text.rsplit_once(':') {
                if is_id(id) {
                    return Some(obj(vec![
                        ("id", text_value(id)),
                        ("name", text_value(name)),
                    ]));
                }
            }
            Some(obj(vec![("name", text_value(text))]))
        }
        Value::Object(_) => {
            let id = field_text(value, "id");
            let name = field_text(value, "name");
            let mut pairs: Vec<(&str, Value)> = Vec::new();
            if !id.is_empty() {
                pairs.push(("id", text_value(&id)));
            }
            if !name.is_empty() {
                pairs.push(("name", text_value(&name)));
            }
            if pairs.is_empty() {
                None
            } else {
                Some(obj(pairs))
            }
        }
        _ => None,
    }
}

// 💡 文字列の値を所有で作る
fn text_value(value: &str) -> Value {
    Value::Str(value.to_string())
}

// 💡 受信した埋め込みを送信時と同じ名前の平らなレコードにする
fn embed_record(embed: &Value) -> Value {
    let color = match field(embed, "color") {
        Value::Num(number) => {
            format!("#{:06X}", (number as i64) & 0xffffff)
        }
        _ => String::new(),
    };
    let fields: Vec<Value> = list_field(embed, "fields")
        .iter()
        .map(|item| {
            obj(vec![
                ("name", text_value(&field_text(item, "name"))),
                ("value", text_value(&field_text(item, "value"))),
                (
                    "inline",
                    Value::Bool(bool_field(item, "inline")),
                ),
            ])
        })
        .collect();
    let field_count = fields.len() as f64;
    let footer = field(embed, "footer");
    let author = field(embed, "author");
    let thumbnail = field(embed, "thumbnail");
    let image = field(embed, "image");
    let video = field(embed, "video");
    let provider = field(embed, "provider");
    let number = |value: &Value, key: &str| match field(value, key) {
        Value::Num(number) => number,
        _ => 0.0,
    };
    obj(vec![
        ("title", text_value(&field_text(embed, "title"))),
        (
            "description",
            text_value(&field_text(embed, "description")),
        ),
        ("url", text_value(&field_text(embed, "url"))),
        ("type", text_value(&field_text(embed, "type"))),
        ("color", text_value(&color)),
        (
            "timestamp",
            text_value(&field_text(embed, "timestamp")),
        ),
        ("footer", text_value(&field_text(&footer, "text"))),
        (
            "footer_icon",
            text_value(&field_text(&footer, "icon_url")),
        ),
        ("author", text_value(&field_text(&author, "name"))),
        ("author_url", text_value(&field_text(&author, "url"))),
        (
            "author_icon",
            text_value(&field_text(&author, "icon_url")),
        ),
        (
            "thumbnail",
            text_value(&field_text(&thumbnail, "url")),
        ),
        (
            "thumbnail_width",
            Value::Num(number(&thumbnail, "width")),
        ),
        (
            "thumbnail_height",
            Value::Num(number(&thumbnail, "height")),
        ),
        ("image", text_value(&field_text(&image, "url"))),
        ("image_width", Value::Num(number(&image, "width"))),
        ("image_height", Value::Num(number(&image, "height"))),
        ("video", text_value(&field_text(&video, "url"))),
        ("provider", text_value(&field_text(&provider, "name"))),
        (
            "provider_url",
            text_value(&field_text(&provider, "url")),
        ),
        ("fields", Value::list(fields)),
        ("field_count", Value::Num(field_count)),
    ])
}

// 💡 メッセージの埋め込み一覧をレコードのリストにする
fn embed_list(message: &Value) -> Vec<Value> {
    list_field(message, "embeds")
        .iter()
        .map(embed_record)
        .collect()
}

// 💡 Embed1件をDiscord形式へ
fn embed_json(embed: &Value) -> Value {
    let out = Value::empty_object();
    for key in ["title", "description", "url"] {
        let value = field_text(embed, key);
        if !value.is_empty() {
            out.set(key, text_value(&value));
        }
    }
    // 💡 色は "#5865F2" / 数値のどちらでも受ける
    let color = field(embed, "color");
    let color_number = match &color {
        Value::Num(number) => Some(*number as i64),
        Value::Str(value) => i64::from_str_radix(
            value.trim_start_matches('#'),
            16,
        )
        .ok(),
        _ => None,
    };
    if let Some(number) = color_number {
        out.set("color", Value::Num(number as f64));
    }
    let author = field_text(embed, "author");
    if !author.is_empty() {
        let item = obj(vec![("name", text_value(&author))]);
        let url = field_text(embed, "author_url");
        if !url.is_empty() {
            item.set("url", text_value(&url));
        }
        let icon = field_text(embed, "author_icon");
        if !icon.is_empty() {
            item.set("icon_url", text_value(&icon));
        }
        out.set("author", item);
    }
    for (key, target) in
        [("thumbnail", "thumbnail"), ("image", "image")]
    {
        let url = field_text(embed, key);
        if !url.is_empty() {
            out.set(target, obj(vec![("url", text_value(&url))]));
        }
    }
    let footer = field_text(embed, "footer");
    if !footer.is_empty() {
        let item = obj(vec![("text", text_value(&footer))]);
        let icon = field_text(embed, "footer_icon");
        if !icon.is_empty() {
            item.set("icon_url", text_value(&icon));
        }
        out.set("footer", item);
    }
    if bool_field(embed, "timestamp") {
        out.set(
            "timestamp",
            field(
                &datetime_record(now_seconds(), "UTC"),
                "iso",
            ),
        );
    }
    let fields: Vec<Value> = list_field(embed, "fields")
        .iter()
        .map(|item| {
            obj(vec![
                ("name", text_value(&field_text(item, "name"))),
                ("value", text_value(&field_text(item, "value"))),
                (
                    "inline",
                    Value::Bool(bool_field(item, "inline")),
                ),
            ])
        })
        .collect();
    if !fields.is_empty() {
        out.set("fields", Value::list(fields));
    }
    out
}

// 💡 ボタン・選択メニューをコンポーネント行へ
fn components_json(action: &Value) -> Vec<Value> {
    let mut rows: Vec<Value> = Vec::new();
    let styles: HashMap<&str, i64> = [
        ("primary", 1),
        ("secondary", 2),
        ("success", 3),
        ("danger", 4),
        ("link", 5),
    ]
    .into_iter()
    .collect();
    let buttons = list_field(action, "buttons");
    for chunk in buttons.chunks(5) {
        let mut row: Vec<Value> = Vec::new();
        for button in chunk {
            let style_name = field_text(button, "style");
            let style = styles
                .get(style_name.as_str())
                .cloned()
                .unwrap_or(1);
            let item = obj(vec![
                ("type", Value::Num(2.0)),
                ("style", Value::Num(style as f64)),
                (
                    "label",
                    text_value(&field_text(button, "label")),
                ),
                (
                    "disabled",
                    Value::Bool(bool_field(button, "disabled")),
                ),
            ]);
            let url = field_text(button, "url");
            if style == 5 && !url.is_empty() {
                item.set("url", text_value(&url));
            } else {
                item.set(
                    "custom_id",
                    text_value(&field_text(button, "id")),
                );
            }
            if let Some(emoji) =
                emoji_json(&field(button, "emoji"))
            {
                item.set("emoji", emoji);
            }
            row.push(item);
        }
        rows.push(obj(vec![
            ("type", Value::Num(1.0)),
            ("components", Value::list(row)),
        ]));
    }
    let select_types: HashMap<&str, i64> = [
        ("string", 3),
        ("user", 5),
        ("role", 6),
        ("mentionable", 7),
        ("channel", 8),
    ]
    .into_iter()
    .collect();
    let channel_types: HashMap<&str, i64> = [
        ("text", 0),
        ("voice", 2),
        ("category", 4),
        ("news", 5),
        ("announcement", 5),
        ("thread", 11),
        ("forum", 15),
        ("stage", 13),
    ]
    .into_iter()
    .collect();
    let selects = list_field(action, "selects");
    for select in &selects {
        let kind = field_text(select, "kind");
        let item = obj(vec![
            (
                "type",
                Value::Num(
                    select_types
                        .get(kind.as_str())
                        .cloned()
                        .unwrap_or(3) as f64,
                ),
            ),
            (
                "custom_id",
                text_value(&field_text(select, "id")),
            ),
            (
                "min_values",
                field(select, "min_values"),
            ),
            (
                "max_values",
                field(select, "max_values"),
            ),
            (
                "disabled",
                Value::Bool(bool_field(select, "disabled")),
            ),
        ]);
        let placeholder = field_text(select, "placeholder");
        if !placeholder.is_empty() {
            item.set("placeholder", text_value(&placeholder));
        }
        if kind == "string" || kind.is_empty() {
            let options: Vec<Value> =
                list_field(select, "options")
                    .iter()
                    .map(|option| {
                        let entry = obj(vec![
                            (
                                "label",
                                text_value(&field_text(
                                    option, "label",
                                )),
                            ),
                            (
                                "value",
                                text_value(&to_text(&field(
                                    option, "value",
                                ))),
                            ),
                            (
                                "default",
                                Value::Bool(bool_field(
                                    option, "default",
                                )),
                            ),
                        ]);
                        let description =
                            field_text(option, "description");
                        if !description.is_empty() {
                            entry.set(
                                "description",
                                text_value(&description),
                            );
                        }
                        if let Some(emoji) =
                            emoji_json(&field(option, "emoji"))
                        {
                            entry.set("emoji", emoji);
                        }
                        entry
                    })
                    .collect();
            if !options.is_empty() {
                item.set("options", Value::list(options));
            }
        }
        if kind == "channel" {
            let types: Vec<Value> =
                list_field(select, "channel_types")
                    .iter()
                    .filter_map(|name| {
                        channel_types
                            .get(to_text(name).as_str())
                            .map(|code| Value::Num(*code as f64))
                    })
                    .collect();
            if !types.is_empty() {
                item.set("channel_types", Value::list(types));
            }
        }
        // 💡 既定値はuser/role/channel系だけdefault_valuesへ
        let default = field(select, "default");
        if kind != "string" && !matches!(default, Value::Null) {
            let values = if default.is_list() {
                default.items()
            } else {
                vec![default]
            };
            let default_type = match kind.as_str() {
                "user" => "user",
                "role" => "role",
                _ => "channel",
            };
            let entries: Vec<Value> = values
                .iter()
                .map(|value| {
                    let id = if value.is_object() {
                        field_text(value, "id")
                    } else {
                        to_text(value)
                    };
                    obj(vec![
                        ("id", text_value(&id)),
                        ("type", text_value(default_type)),
                    ])
                })
                .filter(|entry| {
                    is_id(&field_text(entry, "id"))
                })
                .collect();
            if !entries.is_empty() {
                item.set("default_values", Value::list(entries));
            }
        }
        rows.push(obj(vec![
            ("type", Value::Num(1.0)),
            ("components", Value::list(vec![item])),
        ]));
    }
    rows
}

// 💡 メッセージ系アクションを送信ボディへ
fn message_body(action: &Value) -> Value {
    let payload = field(action, "payload");
    let body = Value::empty_object();
    // 💡 pagesは最初のページ表示まで（落ちない形）
    let pages = list_field(action, "pages");
    let (page_content, page_embeds) = match pages.first() {
        Some(page) => (
            field_text(page, "content"),
            list_field(page, "embeds"),
        ),
        None => (String::new(), Vec::new()),
    };
    let mut content = field_text(action, "text");
    if content.is_empty() && !page_content.is_empty() {
        content = page_content;
    }
    // 💡 メディアURLは本文へ添える
    let media: Vec<String> = list_field(&payload, "media_urls")
        .iter()
        .filter_map(|pair| {
            pair.items().get(1).map(|url| to_text(url))
        })
        .filter(|url| !url.is_empty())
        .collect();
    if !media.is_empty() {
        content = [content, media.join("\n")]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<String>>()
            .join("\n");
    }
    if !content.is_empty() {
        body.set("content", text_value(&content));
    }
    let embeds = if page_embeds.is_empty() {
        list_field(action, "embeds")
    } else {
        page_embeds
    };
    if !embeds.is_empty() {
        body.set(
            "embeds",
            Value::list(embeds.iter().map(embed_json).collect()),
        );
    }
    let components = components_json(action);
    if !components.is_empty() {
        body.set("components", Value::list(components));
    }
    let poll = field(action, "poll");
    if poll.is_object() {
        let answers: Vec<Value> = list_field(&poll, "answers")
            .iter()
            .map(|answer| {
                let media = obj(vec![(
                    "text",
                    text_value(&field_text(answer, "text")),
                )]);
                if let Some(emoji) =
                    emoji_json(&field(answer, "emoji"))
                {
                    media.set("emoji", emoji);
                }
                obj(vec![("poll_media", media)])
            })
            .collect();
        let duration = field(&poll, "duration_hours")
            .as_num()
            .unwrap_or(24.0);
        body.set(
            "poll",
            obj(vec![
                (
                    "question",
                    obj(vec![(
                        "text",
                        text_value(&field_text(&poll, "question")),
                    )]),
                ),
                ("answers", Value::list(answers)),
                ("duration", Value::Num(duration)),
                (
                    "allow_multiselect",
                    Value::Bool(bool_field(&poll, "multiple")),
                ),
                ("layout_type", Value::Num(1.0)),
            ]),
        );
    }
    let reference = field(&payload, "reference");
    let reference_id = if reference.is_object() {
        field_text(&reference, "id")
    } else {
        to_text(&reference)
    };
    if is_id(&reference_id) {
        body.set(
            "message_reference",
            obj(vec![("message_id", text_value(&reference_id))]),
        );
    }
    let stickers: Vec<Value> = list_field(&payload, "stickers")
        .iter()
        .map(|sticker| {
            if sticker.is_object() {
                field_text(sticker, "id")
            } else {
                to_text(sticker)
            }
        })
        .filter(|id| is_id(id))
        .map(|id| text_value(&id))
        .collect();
    if !stickers.is_empty() {
        body.set("sticker_ids", Value::list(stickers));
    }
    // 🔐 メンションは許可宣言がない限り無効化する
    let allow: Vec<String> = list_field(&payload, "allow_mentions")
        .iter()
        .map(|value| to_text(value))
        .collect();
    let mut parse: Vec<Value> = Vec::new();
    for name in ["everyone", "users", "roles"] {
        if allow.iter().any(|value| value == name) {
            parse.push(text_value(name));
        }
    }
    let mentions = obj(vec![("parse", Value::list(parse))]);
    if allow.iter().any(|value| value == "replied_user") {
        mentions.set("replied_user", Value::Bool(true));
    }
    body.set("allowed_mentions", mentions);
    // 💡 添付メタデータ（実ファイルはmultipart側で送る）
    let attachments = list_field(&payload, "attachments");
    if bool_field(&payload, "clear_attachments") {
        body.set("attachments", Value::list(Vec::new()));
    } else if !attachments.is_empty() {
        let metas: Vec<Value> = attachments
            .iter()
            .enumerate()
            .map(|(index, attachment)| {
                let meta = obj(vec![
                    ("id", Value::Num(index as f64)),
                    (
                        "filename",
                        text_value(&attachment_filename(attachment)),
                    ),
                ]);
                let description =
                    field_text(attachment, "description");
                if !description.is_empty() {
                    meta.set("description", text_value(&description));
                }
                meta
            })
            .collect();
        body.set("attachments", Value::list(metas));
    }
    // 🔕 silent送信は通知抑制フラグを立てる（編集時は外す）
    if bool_field(&payload, "silent") {
        add_flags(&body, 4096);
    }
    body
}

// 💡 flagsへビットを足す（ephemeral等と合成する）
fn add_flags(body: &Value, flags: i64) {
    let current = field(body, "flags").as_num().unwrap_or(0.0) as i64;
    body.set("flags", Value::Num((current | flags) as f64));
}

// 💡 flagsからビットを外す（0になれば項目自体を消す）
fn remove_flags(body: &Value, flags: i64) {
    let current = field(body, "flags").as_num().unwrap_or(0.0) as i64;
    let next = current & !flags;
    if next == 0 {
        body.remove("flags");
    } else {
        body.set("flags", Value::Num(next as f64));
    }
}

// 💡 モーダル表示のボディ
fn modal_body(action: &Value) -> Value {
    let defaults = field(action, "defaults");
    let mut rows: Vec<Value> = Vec::new();
    for modal_field in list_field(action, "fields") {
        let name = field_text(&modal_field, "name");
        let kind = field_text(&modal_field, "kind");
        if kind == "select" || kind == "file_upload" {
            let label = {
                let label = field_text(&modal_field, "label");
                if label.is_empty() { name.clone() } else { label }
            };
            let component = if kind == "file_upload" {
                let comp = obj(vec![
                    ("type", Value::Num(19.0)),
                    ("custom_id", text_value(&name)),
                    (
                        "required",
                        Value::Bool(bool_field(
                            &modal_field, "required",
                        )),
                    ),
                ]);
                if let Some(max) =
                    field(&modal_field, "max_values").as_num()
                {
                    comp.set("max_values", Value::Num(max));
                }
                comp
            } else {
                let options: Vec<Value> =
                    list_field(&modal_field, "options")
                        .iter()
                        .map(|option| {
                            if option.is_object() {
                                obj(vec![
                                    (
                                        "label",
                                        text_value(&field_text(
                                            option, "label",
                                        )),
                                    ),
                                    (
                                        "value",
                                        text_value(&field_text(
                                            option, "value",
                                        )),
                                    ),
                                ])
                            } else {
                                obj(vec![
                                    (
                                        "label",
                                        text_value(&to_text(option)),
                                    ),
                                    (
                                        "value",
                                        text_value(&to_text(option)),
                                    ),
                                ])
                            }
                        })
                        .collect();
                let comp = obj(vec![
                    ("type", Value::Num(3.0)),
                    ("custom_id", text_value(&name)),
                    ("options", Value::list(options)),
                    (
                        "required",
                        Value::Bool(bool_field(
                            &modal_field, "required",
                        )),
                    ),
                ]);
                for key in ["min_values", "max_values"] {
                    if let Some(value) =
                        field(&modal_field, key).as_num()
                    {
                        comp.set(key, Value::Num(value));
                    }
                }
                let placeholder =
                    field_text(&modal_field, "placeholder");
                if !placeholder.is_empty() {
                    comp.set(
                        "placeholder",
                        text_value(&placeholder),
                    );
                }
                comp
            };
            rows.push(obj(vec![
                ("type", Value::Num(18.0)),
                ("label", text_value(&label)),
                ("component", component),
            ]));
            continue;
        }
        let input = obj(vec![
            ("type", Value::Num(4.0)),
            ("custom_id", text_value(&name)),
            (
                "label",
                text_value(&{
                    let label = field_text(&modal_field, "label");
                    if label.is_empty() {
                        name.clone()
                    } else {
                        label
                    }
                }),
            ),
            (
                "style",
                Value::Num(
                    if field_text(&modal_field, "style")
                        == "paragraph"
                    {
                        2.0
                    } else {
                        1.0
                    },
                ),
            ),
            (
                "required",
                Value::Bool(bool_field(&modal_field, "required")),
            ),
        ]);
        let placeholder = field_text(&modal_field, "placeholder");
        if !placeholder.is_empty() {
            input.set("placeholder", text_value(&placeholder));
        }
        let preset = match defaults.get(&name) {
            Some(value) if !matches!(value, Value::Null) => {
                to_text(&value)
            }
            _ => field_text(&modal_field, "default"),
        };
        if !preset.is_empty() {
            input.set("value", text_value(&preset));
        }
        for key in ["min_length", "max_length"] {
            let value = field(&modal_field, key);
            if value.as_num().is_some() {
                input.set(key, value);
            }
        }
        rows.push(obj(vec![
            ("type", Value::Num(1.0)),
            ("components", Value::list(vec![input])),
        ]));
    }
    let modal_id = field_text(action, "modal");
    let title = {
        let title = field_text(action, "title");
        if title.is_empty() {
            modal_id.clone()
        } else {
            title
        }
    };
    obj(vec![
        ("custom_id", text_value(&modal_id)),
        ("title", text_value(&title)),
        ("components", Value::list(rows)),
    ])
}

// 📌 コマンド登録用JSON
// 💡 オプション1件を登録形式へ
fn option_json(option: &Value) -> Value {
    let type_name = field_text(option, "type");
    let (code, channel_types): (i64, Vec<i64>) =
        match type_name.as_str() {
            "integer" => (4, vec![]),
            "boolean" => (5, vec![]),
            "user" | "member" => (6, vec![]),
            "channel" => (7, vec![]),
            "text_channel" => (7, vec![0, 5]),
            "voice_channel" => (7, vec![2]),
            "role" => (8, vec![]),
            "mentionable" => (9, vec![]),
            "number" => (10, vec![]),
            "attachment" => (11, vec![]),
            _ => (3, vec![]),
        };
    let name = field_text(option, "name");
    let description = field_text(option, "description");
    let out = obj(vec![
        ("name", text_value(&name)),
        (
            "description",
            text_value(if description.is_empty() {
                &name
            } else {
                &description
            }),
        ),
        ("type", Value::Num(code as f64)),
        (
            "required",
            Value::Bool(bool_field(option, "required")),
        ),
    ]);
    if !channel_types.is_empty() {
        out.set(
            "channel_types",
            Value::list(
                channel_types
                    .iter()
                    .map(|code| Value::Num(*code as f64))
                    .collect(),
            ),
        );
    }
    let choices: Vec<Value> = list_field(option, "choices")
        .iter()
        .map(|choice| {
            obj(vec![
                (
                    "name",
                    text_value(&field_text(choice, "name")),
                ),
                ("value", field(choice, "value")),
            ])
        })
        .collect();
    if !choices.is_empty() {
        out.set("choices", Value::list(choices));
    }
    // 💡 autocompleteは関数名（文字列）で宣言される
    if bool_field(option, "autocomplete")
        || !field_text(option, "autocomplete").is_empty()
    {
        out.set("autocomplete", Value::Bool(true));
    }
    for key in ["name_localizations", "description_localizations"] {
        let value = field(option, key);
        if value.is_object() && !value.entries().is_empty() {
            out.set(key, value);
        }
    }
    for (from, to) in [
        ("minimum", "min_value"),
        ("maximum", "max_value"),
        ("min_length", "min_length"),
        ("max_length", "max_length"),
    ] {
        let value = field(option, from);
        if value.as_num().is_some() {
            out.set(to, value);
        }
    }
    out
}

// 💡 contexts・installs・guild_only・権限を登録へ反映する
// 🔐 default_member_permissionsはpermissionsだけで、
// 🔐 bot_permissionsは登録へ出さない（Python版と同じ）
fn apply_registration_restrictions(entry: &Value, decl: &Value) {
    let contexts = field(decl, "contexts");
    if contexts.is_list() {
        let values: Vec<Value> = contexts
            .items()
            .iter()
            .filter_map(|item| match to_text(item).as_str() {
                "guild" => Some(Value::Num(0.0)),
                "bot_dm" => Some(Value::Num(1.0)),
                "private_channel" => Some(Value::Num(2.0)),
                _ => None,
            })
            .collect();
        entry.set("contexts", Value::list(values));
    } else if bool_field(decl, "guild_only") {
        entry.set(
            "contexts",
            Value::list(vec![Value::Num(0.0)]),
        );
    }
    let installs = field(decl, "installs");
    if installs.is_list() {
        let values: Vec<Value> = installs
            .items()
            .iter()
            .filter_map(|item| match to_text(item).as_str() {
                "guild" => Some(Value::Num(0.0)),
                "user" => Some(Value::Num(1.0)),
                _ => None,
            })
            .collect();
        entry.set("integration_types", Value::list(values));
    }
    let permissions = list_field(decl, "permissions");
    if !permissions.is_empty() {
        let mut bits: u64 = 0;
        for name in &permissions {
            if let Some(bit) = permission_bit(&to_text(name)) {
                bits |= 1u64 << bit;
            }
        }
        entry.set(
            "default_member_permissions",
            text_value(&bits.to_string()),
        );
    }
}

// 💡 グループ宣言を経路で探す
fn find_group(ir: &Value, path: &[String]) -> Option<Value> {
    let mut groups = list_field(ir, "command_groups");
    let mut found = None;
    for name in path {
        found = groups
            .into_iter()
            .find(|group| field_text(group, "name") == *name);
        match &found {
            Some(group) => groups = list_field(group, "groups"),
            None => return None,
        }
    }
    found
}

// 💡 旧IR向けに配下コマンドの共通制限をグループ宣言へ補う
fn group_decl(ir: &Value, name: &str) -> Value {
    let group = find_group(ir, &[name.to_string()]);
    let decl = group.clone().unwrap_or_else(Value::empty_object);
    if group.is_some()
        && field(&decl, "guild_ids").is_list()
    {
        return decl;
    }
    let commands: Vec<Value> = list_field(ir, "commands")
        .into_iter()
        .filter(|command| {
            let path = list_field(command, "path");
            path.len() > 1 && to_text(&path[0]) == name
        })
        .collect();
    if commands.is_empty() {
        return decl;
    }
    for key in ["guild_ids", "contexts", "installs"] {
        if decl.get(key).is_some() {
            continue;
        }
        let first = field(&commands[0], key);
        let same = commands.iter().all(|command| {
            format!("{:?}", field(command, key))
                == format!("{:?}", first)
        });
        if same && first.is_list() {
            decl.set(key, first);
        }
    }
    if decl.get("guild_only").is_none()
        && commands
            .iter()
            .all(|command| bool_field(command, "guild_only"))
    {
        decl.set("guild_only", Value::Bool(true));
    }
    decl
}

// 💡 登録計画（全体用とサーバー限定用に分ける）
// 💡 guild_ids指定はそのサーバーへだけ登録し全体には出さない
fn commands_json(
    ir: &Value,
) -> (Value, Vec<(String, Value)>) {
    let mut top: Vec<(Value, Vec<String>)> = Vec::new();
    let mut parents: HashMap<String, usize> = HashMap::new();
    for command in list_field(ir, "commands") {
        let mut path: Vec<String> = list_field(&command, "path")
            .iter()
            .map(|part| to_text(part))
            .collect();
        if path.is_empty() {
            path.push(field_text(&command, "name"));
        }
        let options: Vec<Value> = list_field(&command, "options")
            .iter()
            .map(option_json)
            .collect();
        let description = field_text(&command, "description");
        if path.len() == 1 {
            let name = field_text(&command, "name");
            let entry = obj(vec![
                ("name", text_value(&name)),
                (
                    "description",
                    text_value(if description.is_empty() {
                        &name
                    } else {
                        &description
                    }),
                ),
                ("options", Value::list(options)),
            ]);
            apply_registration_restrictions(&entry, &command);
            let guild_ids = list_field(&command, "guild_ids")
                .iter()
                .map(|id| to_text(id))
                .collect();
            top.push((entry, guild_ids));
            continue;
        }
        let parent_index = match parents.get(&path[0]) {
            Some(index) => *index,
            None => {
                let decl = group_decl(ir, &path[0]);
                let group_description =
                    field_text(&decl, "description");
                let entry = obj(vec![
                    ("name", text_value(&path[0])),
                    (
                        "description",
                        text_value(if group_description.is_empty() {
                            &path[0]
                        } else {
                            &group_description
                        }),
                    ),
                    ("options", Value::list(Vec::new())),
                ]);
                apply_registration_restrictions(&entry, &decl);
                let guild_ids = list_field(&decl, "guild_ids")
                    .iter()
                    .map(|id| to_text(id))
                    .collect();
                top.push((entry, guild_ids));
                parents.insert(path[0].clone(), top.len() - 1);
                top.len() - 1
            }
        };
        let leaf_name = path[path.len() - 1].clone();
        let leaf = obj(vec![
            ("name", text_value(&leaf_name)),
            ("type", Value::Num(1.0)),
            (
                "description",
                text_value(if description.is_empty() {
                    &leaf_name
                } else {
                    &description
                }),
            ),
            ("options", Value::list(options)),
        ]);
        let parent = top[parent_index].0.clone();
        let mut parent_options = list_field(&parent, "options");
        if path.len() == 2 {
            parent_options.push(leaf);
        } else {
            let sub_index = parent_options.iter().position(|item| {
                field_text(item, "name") == path[1]
                    && field(item, "type").as_num() == Some(2.0)
            });
            let sub_index = match sub_index {
                Some(index) => index,
                None => {
                    let sub_description = find_group(
                        ir,
                        &path[..2],
                    )
                    .map(|group| {
                        field_text(&group, "description")
                    })
                    .filter(|text| !text.is_empty())
                    .unwrap_or_else(|| path[1].clone());
                    parent_options.push(obj(vec![
                        ("name", text_value(&path[1])),
                        ("type", Value::Num(2.0)),
                        (
                            "description",
                            text_value(&sub_description),
                        ),
                        ("options", Value::list(Vec::new())),
                    ]));
                    parent_options.len() - 1
                }
            };
            let sub = parent_options[sub_index].clone();
            let mut sub_options = list_field(&sub, "options");
            sub_options.push(leaf);
            sub.set("options", Value::list(sub_options));
        }
        parent.set("options", Value::list(parent_options));
    }
    for menu in list_field(ir, "context_menus") {
        let entry = obj(vec![
            ("name", text_value(&field_text(&menu, "name"))),
            (
                "type",
                Value::Num(
                    if field_text(&menu, "kind")
                        == "context_message"
                    {
                        3.0
                    } else {
                        2.0
                    },
                ),
            ),
        ]);
        apply_registration_restrictions(&entry, &menu);
        let guild_ids = list_field(&menu, "guild_ids")
            .iter()
            .map(|id| to_text(id))
            .collect();
        top.push((entry, guild_ids));
    }
    let mut global: Vec<Value> = Vec::new();
    let mut guilds: Vec<(String, Vec<Value>)> = Vec::new();
    for (entry, guild_ids) in top {
        if guild_ids.is_empty() {
            global.push(entry);
            continue;
        }
        for guild_id in guild_ids {
            match guilds
                .iter_mut()
                .find(|(id, _)| *id == guild_id)
            {
                Some((_, commands)) => {
                    commands.push(entry.clone())
                }
                None => {
                    guilds.push((guild_id, vec![entry.clone()]))
                }
            }
        }
    }
    (
        Value::list(global),
        guilds
            .into_iter()
            .map(|(id, commands)| (id, Value::list(commands)))
            .collect(),
    )
}

// 📌 実接続の実行主体
struct Interaction {
    id: String,
    token: String,
    responded: bool,
    deferred: bool,
}

// 💡 アクションの届け先
struct Target {
    interaction: Option<Interaction>,
    channel_id: Option<String>,
    message_id: Option<String>,
    guild_id: Option<String>,
    base_context: Value,
}

impl Target {
    // 💡 届け先なし（schedule等）
    fn none(base_context: Value) -> Target {
        Target {
            interaction: None,
            channel_id: None,
            message_id: None,
            guild_id: None,
            base_context,
        }
    }
}

// 💡 定時実行の次回時刻
struct ScheduleState {
    name: String,
    kind: String,
    time: String,
    zone: String,
    interval_seconds: f64,
    next_epoch: f64,
    per_guild: bool,
}

// 💡 遅延実行中のリマインダー
struct ArmedReminder {
    due_epoch: f64,
    channel_id: Option<String>,
    base_context: Value,
}

struct Bot {
    vm: Vm,
    // 💡 実接続の共有状態（ホスト境界と分け合う）
    state: Rc<RefCell<LiveState>>,
    schedules: Vec<ScheduleState>,
    armed: HashMap<String, ArmedReminder>,
    started: Instant,
    // 💡 クールダウンの使用記録（キー→使用時刻の列）
    cooldowns: HashMap<String, Vec<Instant>>,
    // 💡 サーバーID→ロールID→権限ビット列（prefixの権限判定用）
    guild_roles: HashMap<String, HashMap<String, u64>>,
    // 💡 サーバーID→BotのロールID（prefixのBot権限判定用）
    bot_roles: HashMap<String, Vec<String>>,
    // 💡 BotオーナーのユーザーID（起動時に環境変数から解決）
    owner_ids: Vec<String>,
    // 💡 音声イベント取得スレッドからの受け口
    voice_rx: Option<std::sync::mpsc::Receiver<String>>,
    voice_used: Option<bool>,
}

impl Bot {
    // 💡 文脈の土台（bot情報）
    fn base_context(&self, extra: Vec<(&str, Value)>) -> Value {
        let (user_id, guild_cache) = {
            let state = self.state.borrow();
            (state.user_id.clone(), state.guild_cache.clone())
        };
        let context = obj(vec![
            ("voice", initial_voice_status()),
            (
            "bot",
            obj(vec![
                ("id", text_value(&user_id)),
                ("ping", Value::Num(0.0)),
                (
                    "uptime",
                    Value::Num(self.started.elapsed().as_secs_f64()),
                ),
                ("permissions", Value::list(Vec::new())),
            ]),
            ),
        ]);
        for (key, value) in extra {
            context.set(key, value);
        }
        // 💡 ギルド文脈はキャッシュの全情報で補う
        let guild = field(&context, "guild");
        let guild_id = field_text(&guild, "id");
        if let Some(cached) = guild_cache.get(&guild_id) {
            if guild.entries().len() <= 1 {
                context.set("guild", guild_record(cached));
            }
            let permissions =
                bot_permission_names(cached, &user_id);
            field(&context, "bot").set(
                "permissions",
                Value::list(
                    permissions
                        .iter()
                        .map(|name| text_value(name))
                        .collect(),
                ),
            );
        }
        // 💡 実行者の参加中VCをvoice_statesキャッシュから補う
        let guild_id = field_text(&field(&context, "guild"), "id");
        if !guild_id.is_empty() {
            for key in ["member", "author", "user"] {
                let member = field(&context, key);
                if !member.is_object()
                    || field(&member, "voice_channel").is_object()
                {
                    continue;
                }
                let user_id = field_text(&member, "id");
                if user_id.is_empty() {
                    continue;
                }
                let state = self
                    .state
                    .borrow()
                    .voice_states
                    .get(&format!("{}:{}", guild_id, user_id))
                    .cloned();
                if let Some(state) = state {
                    let channel_id = field_text(&state, "channel_id");
                    if channel_id.is_empty() {
                        continue;
                    }
                    let raw = self
                        .state
                        .borrow()
                        .channel_cache
                        .get(&channel_id)
                        .cloned();
                    let channel = match raw {
                        Some(raw) => channel_record(&raw),
                        None => obj(vec![
                            ("id", text_value(&channel_id)),
                            ("name", text_value("")),
                            ("type", text_value("voice")),
                            ("voice", Value::Bool(true)),
                            ("members", Value::list(Vec::new())),
                        ]),
                    };
                    member.set("voice_channel", channel);
                }
            }
        }
        context
    }

    // 💡 音声を使うBotかどうか（IR全体を一度だけ走査する）
    fn uses_voice(&mut self) -> bool {
        if let Some(used) = self.voice_used {
            return used;
        }
        let text = to_json(&self.vm.ir).unwrap_or_default();
        let used = VOICE_ACTIONS
            .iter()
            .chain(VOICE_BUILTINS.iter())
            .chain(
                ["playback_end", "recording_end", "transcription"]
                    .iter(),
            )
            .any(|name| text.contains(&format!("\"{}\"", name)));
        self.voice_used = Some(used);
        used
    }

    // 💡 そのイベントのハンドラがあるか確かめる
    fn has_handler(&self, event: &str) -> bool {
        self.vm
            .section("handlers")
            .iter()
            .any(|handler| str_field(handler, "event") == event)
    }

    // 💡 イベント開始時に音声状態を取り直す
    // 💡 取得できない場合は写しを保ち、操作時点で明示する
    fn refresh_voice_status(&mut self, guild_id: &str) {
        if !self.uses_voice()
            || guild_id.is_empty()
            || !guild_id.chars().all(|ch| ch.is_ascii_digit())
        {
            return;
        }
        let record = obj(vec![
            ("name", text_value("voice_status")),
            ("guild_id", text_value(guild_id)),
            ("channel_id", Value::Null),
            ("args", Value::list(Vec::new())),
            ("options", Value::empty_object()),
        ]);
        if let Ok(data) =
            voice_sidecar_request("POST", "/v1/voice", Some(&record), None)
        {
            if let Some(status) = data.get("status") {
                self.vm.update_voice_status(guild_id, &status);
            }
        }
    }

    // 💡 音声イベント取得スレッドを始める
    fn start_voice_event_polling(&mut self) {
        if self.voice_rx.is_some()
            || (!self.has_handler("playback_end")
                && !self.has_handler("recording_end")
                && !self.has_handler("transcription"))
        {
            return;
        }
        let (sender, receiver) = std::sync::mpsc::channel::<String>();
        self.voice_rx = Some(receiver);
        std::thread::spawn(move || {
            let mut since: i64 = 0;
            loop {
                match fetch_voice_events(since, 20.0, None) {
                    Ok(data) => {
                        if let Some(next) =
                            field(&data, "next_seq").as_num()
                        {
                            since = next as i64;
                        }
                        for event in list_field(&data, "events") {
                            if let Ok(text) = to_json(&event) {
                                if sender.send(text).is_err() {
                                    return;
                                }
                            }
                        }
                    }
                    Err(message) => {
                        eprintln!(
                            "エラー: 音声イベント取得に失敗しました: {}",
                            message
                        );
                        std::thread::sleep(
                            std::time::Duration::from_secs(5),
                        );
                    }
                }
            }
        });
    }

    // 💡 届いた音声イベントでハンドラを起動する
    fn drain_voice_events(&mut self) {
        let mut texts = Vec::new();
        if let Some(receiver) = &self.voice_rx {
            while let Ok(text) = receiver.try_recv() {
                texts.push(text);
            }
        }
        for text in texts {
            let event = match JsonParser::parse(&text) {
                Ok(event) => event,
                Err(_) => continue,
            };
            let name = field_text(&event, "event");
            if !self.has_handler(&name) {
                continue;
            }
            let guild_id = field_text(&event, "guild_id");
            let channel_id = field_text(&event, "channel_id");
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
            if let Some(track) = event.get("track") {
                extra.push(("track", track));
            }
            if let Some(recording) = event.get("recording") {
                extra.push(("recording", recording));
            }
            if let Some(transcript) = event.get("transcript") {
                extra.push(("transcript", transcript));
            }
            let context = self.base_context(extra);
            let target = Target {
                interaction: None,
                channel_id: if channel_id.is_empty() {
                    None
                } else {
                    Some(channel_id)
                },
                message_id: None,
                guild_id: if guild_id.is_empty() {
                    None
                } else {
                    Some(guild_id)
                },
                base_context: context.clone(),
            };
            let (actions, mut target) =
                self.run_with_target(target, |vm| {
                    vm.run_handler(&name, &context, None)
                });
            self.execute(actions, &mut target);
        }
    }

    // 💡 チャンネル名をIDへ（GUILD_CREATEで覚えた分だけ）
    fn resolve_channel(
        &self,
        label: &str,
        fallback: &Option<String>,
    ) -> Option<String> {
        if is_id(label) {
            return Some(label.to_string());
        }
        if !label.is_empty() {
            if let Some(id) = self.state.borrow().channels_by_name.get(label) {
                return Some(id.clone());
            }
        }
        fallback.clone()
    }

    // 💡 VMを実行してアクション列を取り出す（エラーは日本語で表示）
    fn run_vm<F>(&mut self, run: F) -> Vec<Value>
    where
        F: FnOnce(&mut Vm) -> VmResult<()>,
    {
        self.vm.reset_for_event();
        match run(&mut self.vm) {
            Ok(()) => self.vm.actions.clone(),
            Err(flow) => {
                eprintln!("エラー: {}", flow_message(&flow));
                Vec::new()
            }
        }
    }

    // 💡 届け先を共有状態へ置いてVMを実行する（ホスト境界用）
    fn run_with_target<F>(
        &mut self,
        target: Target,
        run: F,
    ) -> (Vec<Value>, Target)
    where
        F: FnOnce(&mut Vm) -> VmResult<()>,
    {
        let guild_id = target
            .guild_id
            .clone()
            .unwrap_or_else(|| {
                field_text(
                    &field(&target.base_context, "guild"),
                    "id",
                )
            });
        self.refresh_voice_status(&guild_id);
        self.state.borrow_mut().current = Some(target);
        let actions = self.run_vm(run);
        let target = self
            .state
            .borrow_mut()
            .current
            .take()
            .unwrap_or_else(|| Target::none(Value::empty_object()));
        (actions, target)
    }

    // 💡 インタラクションへ応答する（callback / followup / 編集）
    fn interaction_reply(
        &self,
        interaction: &mut Interaction,
        body: Value,
        ephemeral: bool,
        update: bool,
    ) -> Result<(), String> {
        if update && !interaction.responded {
            // 🔕 更新は編集なので通知抑制フラグは付けない
            remove_flags(&body, 4096);
            let callback = obj(vec![
                ("type", Value::Num(7.0)),
                ("data", body),
            ]);
            self.state.borrow().rest.request(
                "POST",
                &format!(
                    "/interactions/{}/{}/callback",
                    interaction.id, interaction.token
                ),
                Some(&callback),
            )?;
            interaction.responded = true;
            return Ok(());
        }
        if !interaction.responded && !interaction.deferred {
            let data = body;
            if ephemeral {
                // 💡 ephemeralはsilentの通知抑制と合成する
                add_flags(&data, 64);
            }
            let callback = obj(vec![
                ("type", Value::Num(4.0)),
                ("data", data),
            ]);
            self.state.borrow().rest.request(
                "POST",
                &format!(
                    "/interactions/{}/{}/callback",
                    interaction.id, interaction.token
                ),
                Some(&callback),
            )?;
            interaction.responded = true;
            return Ok(());
        }
        if update {
            // 🔕 更新は編集なので通知抑制フラグは付けない
            remove_flags(&body, 4096);
            self.state.borrow().rest.request(
                "PATCH",
                &format!(
                    "/webhooks/{}/{}/messages/@original",
                    self.state.borrow().app_id.clone(), interaction.token
                ),
                Some(&body),
            )?;
            return Ok(());
        }
        let data = body;
        if ephemeral {
            // 💡 ephemeralはsilentの通知抑制と合成する
            add_flags(&data, 64);
        }
        self.state.borrow().rest.request(
            "POST",
            &format!(
                "/webhooks/{}/{}",
                self.state.borrow().app_id.clone(), interaction.token
            ),
            Some(&data),
        )?;
        Ok(())
    }

    // 💡 アクション列をDiscordへ届ける
    fn execute(&mut self, actions: Vec<Value>, target: &mut Target) {
        for action in actions {
            let kind = field_text(&action, "kind");
            let result: Result<(), String> = (|| {
                match kind.as_str() {
                    "log" => {
                        println!("{}", field_text(&action, "text"));
                        Ok(())
                    }
                    "remind" => Ok(()),
                    "reply" | "followup" | "update" => {
                        let body = message_body(&action);
                        let ephemeral =
                            bool_field(&action, "ephemeral");
                        if let Some(interaction) =
                            target.interaction.as_mut()
                        {
                            return self.interaction_reply_files(
                                interaction,
                                body,
                                ephemeral,
                                kind == "update",
                                &action,
                            );
                        }
                        let channel = match &target.channel_id {
                            Some(channel) => channel.clone(),
                            None => {
                                println!(
                                    "{}",
                                    field_text(&action, "text")
                                );
                                return Ok(());
                            }
                        };
                        let body = body;
                        if kind == "reply" {
                            if let Some(message_id) =
                                &target.message_id
                            {
                                if field(&body, "message_reference")
                                    .is_object()
                                    == false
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
                            if let Some(message_id) =
                                &target.message_id
                            {
                                // 🔕 更新は編集なので通知抑制は外す
                                remove_flags(&body, 4096);
                                send_message_files_method(
                                    &self.state.borrow().rest,
                                    "PATCH",
                                    &format!(
                                        "/channels/{}/messages/{}",
                                        channel, message_id
                                    ),
                                    &body,
                                    &action,
                                )?;
                                return Ok(());
                            }
                        }
                        send_message_files(
                            &self.state.borrow().rest,
                            &format!("/channels/{}/messages", channel),
                            &body,
                            &action,
                        )?;
                        Ok(())
                    }
                    "send" => {
                        let label = field_text(&action, "channel");
                        let channel = self.resolve_channel(
                            &label,
                            &target.channel_id,
                        );
                        match channel {
                            Some(channel) => {
                                send_message_files(
                                    &self.state.borrow().rest,
                                    &format!(
                                        "/channels/{}/messages",
                                        channel
                                    ),
                                    &message_body(&action),
                                    &action,
                                )?;
                                Ok(())
                            }
                            None => Err(format!(
                                "送信先チャンネルが分かりません: {}",
                                label
                            )),
                        }
                    }
                    "edit_message" => {
                        let message_id =
                            field_text(&action, "target");
                        let channel = target
                            .channel_id
                            .clone()
                            .ok_or_else(|| {
                                "編集先チャンネルが分かりません。"
                                    .to_string()
                            })?;
                        if !is_id(&message_id) {
                            return Err(format!(
                                "編集先メッセージが分かりません: {}",
                                message_id
                            ));
                        }
                        let body = message_body(&action);
                        // 🔕 編集では通知抑制フラグは付けない
                        remove_flags(&body, 4096);
                        send_message_files_method(
                            &self.state.borrow().rest,
                            "PATCH",
                            &format!(
                                "/channels/{}/messages/{}",
                                channel, message_id
                            ),
                            &body,
                            &action,
                        )?;
                        Ok(())
                    }
                    "typing" => {
                        let label = field_text(&action, "channel");
                        let channel = self.resolve_channel(
                            &label,
                            &target.channel_id,
                        );
                        match channel {
                            Some(channel) => {
                                self.state.borrow().rest.request(
                                    "POST",
                                    &format!(
                                        "/channels/{}/typing",
                                        channel
                                    ),
                                    None,
                                )?;
                                Ok(())
                            }
                            None => Ok(()),
                        }
                    }
                    "defer" => {
                        if let Some(interaction) =
                            target.interaction.as_mut()
                        {
                            if !interaction.responded
                                && !interaction.deferred
                            {
                                let data = if bool_field(
                                    &action,
                                    "ephemeral",
                                ) {
                                    obj(vec![(
                                        "flags",
                                        Value::Num(64.0),
                                    )])
                                } else {
                                    Value::empty_object()
                                };
                                let callback = obj(vec![
                                    ("type", Value::Num(5.0)),
                                    ("data", data),
                                ]);
                                self.state.borrow().rest.request(
                                    "POST",
                                    &format!(
                                        "/interactions/{}/{}/callback",
                                        interaction.id,
                                        interaction.token
                                    ),
                                    Some(&callback),
                                )?;
                                interaction.deferred = true;
                            }
                        }
                        Ok(())
                    }
                    "show_modal" => {
                        match target.interaction.as_mut() {
                            Some(interaction)
                                if !interaction.responded
                                    && !interaction.deferred =>
                            {
                                let callback = obj(vec![
                                    ("type", Value::Num(9.0)),
                                    (
                                        "data",
                                        modal_body(&action),
                                    ),
                                ]);
                                self.state.borrow().rest.request(
                                    "POST",
                                    &format!(
                                        "/interactions/{}/{}/callback",
                                        interaction.id,
                                        interaction.token
                                    ),
                                    Some(&callback),
                                )?;
                                interaction.responded = true;
                                Ok(())
                            }
                            _ => Err(
                                "モーダルはコマンドやボタンの応答で\
                                 だけ開けます。"
                                    .to_string(),
                            ),
                        }
                    }
                    "disable_components" => {
                        let body = obj(vec![(
                            "components",
                            Value::list(Vec::new()),
                        )]);
                        if let Some(interaction) =
                            target.interaction.as_mut()
                        {
                            return self.interaction_reply(
                                interaction, body, false, true,
                            );
                        }
                        if let (Some(channel), Some(message_id)) = (
                            &target.channel_id,
                            &target.message_id,
                        ) {
                            self.state.borrow().rest.request(
                                "PATCH",
                                &format!(
                                    "/channels/{}/messages/{}",
                                    channel, message_id
                                ),
                                Some(&body),
                            )?;
                        }
                        Ok(())
                    }
                    _ => Err(format!(
                        "アクション {} はこの実行系の実接続では\
                         未対応です。Python版ではそのまま実行できます。",
                        kind
                    )),
                }
            })();
            if let Err(message) = result {
                eprintln!("エラー: {}", message);
            }
        }
        self.arm_reminders(target);
    }

    // 💡 未実行リマインダーを遅延実行へ仕掛ける
    fn arm_reminders(&mut self, target: &Target) {
        let pending = self.vm.pending_reminders().items();
        for record in pending {
            let id = field_text(&record, "id");
            if id.is_empty() || self.armed.contains_key(&id) {
                continue;
            }
            let at_text = field_text(&record, "at_text");
            let due = if !at_text.is_empty() {
                parse_moment(
                    &text_value(&at_text),
                    "Asia/Tokyo",
                )
                .unwrap_or_else(|_| now_seconds())
            } else {
                now_seconds()
                    + field(&record, "delay_seconds")
                        .as_num()
                        .unwrap_or(0.0)
                        .max(0.0)
            };
            self.armed.insert(
                id,
                ArmedReminder {
                    due_epoch: due,
                    channel_id: target.channel_id.clone(),
                    base_context: target.base_context.clone(),
                },
            );
        }
    }

    // 💡 期限が来たリマインダーを実行する
    fn fire_reminders(&mut self) {
        let now = now_seconds();
        let due_ids: Vec<String> = self
            .armed
            .iter()
            .filter(|(_, armed)| armed.due_epoch <= now)
            .map(|(id, _)| id.clone())
            .collect();
        for id in due_ids {
            let armed = match self.armed.remove(&id) {
                Some(armed) => armed,
                None => continue,
            };
            let pending = self.vm.pending_reminders().items();
            let record = pending
                .iter()
                .find(|record| field_text(record, "id") == id)
                .cloned();
            let kept: Vec<Value> = pending
                .into_iter()
                .filter(|record| field_text(record, "id") != id)
                .collect();
            self.vm.set_pending_reminders(Value::list(kept));
            let _ = self.vm.save_store();
            let record = match record {
                Some(record) => record,
                None => continue,
            };
            let name = field_text(&record, "name");
            let args = list_field(&record, "args");
            let context = armed.base_context.clone();
            let mut target = Target::none(armed.base_context);
            target.channel_id = armed.channel_id;
            let (actions, mut target) =
                self.run_with_target(target, |vm| {
                    vm.run_reminder(&name, &args, &context)
                });
            self.execute(actions, &mut target);
        }
    }

    // 💡 定時実行の初期化（ready時）
    fn init_schedules(&mut self) {
        let bot_zone = {
            let zone =
                field_text(&field(&self.vm.ir, "bot"), "timezone");
            if zone.is_empty() {
                "Asia/Tokyo".to_string()
            } else {
                zone
            }
        };
        self.schedules = self
            .vm
            .section("schedules")
            .iter()
            .map(|schedule| {
                let kind = field_text(schedule, "kind");
                let time = field_text(schedule, "time");
                let zone = {
                    let zone = field_text(schedule, "timezone");
                    if zone.is_empty() {
                        bot_zone.clone()
                    } else {
                        zone
                    }
                };
                let interval =
                    field(schedule, "interval_seconds")
                        .as_num()
                        .unwrap_or(0.0);
                let next = if kind == "daily" {
                    next_daily(&time, &zone, now_seconds())
                } else if interval > 0.0 {
                    now_seconds() + interval
                } else {
                    f64::INFINITY
                };
                ScheduleState {
                    name: field_text(schedule, "name"),
                    kind,
                    time,
                    zone,
                    interval_seconds: interval,
                    next_epoch: next,
                    per_guild: bool_field(schedule, "per_guild"),
                }
            })
            .collect();
    }

    // 💡 期限が来た定時実行を回す
    fn fire_schedules(&mut self) {
        let now = now_seconds();
        let mut due: Vec<(String, bool)> = Vec::new();
        for schedule in self.schedules.iter_mut() {
            if schedule.next_epoch <= now {
                due.push((schedule.name.clone(), schedule.per_guild));
                schedule.next_epoch = if schedule.kind == "daily" {
                    next_daily(&schedule.time, &schedule.zone, now)
                } else if schedule.interval_seconds > 0.0 {
                    now + schedule.interval_seconds
                } else {
                    f64::INFINITY
                };
            }
        }
        for (name, per_guild) in due {
            let context = self.base_context(Vec::new());
            let target = Target::none(context.clone());
            let guilds: Vec<Value> = if per_guild {
                self.state
                    .borrow()
                    .guild_cache
                    .values()
                    .map(|guild| guild_record(guild))
                    .collect()
            } else {
                Vec::new()
            };
            let (actions, mut target) =
                self.run_with_target(target, |vm| {
                    if per_guild {
                        vm.run_schedule_per_guild(
                            &name, &guilds, &context,
                        )
                        .map(|_| ())
                    } else {
                        vm.run_schedule(&name, &context)
                    }
                });
            self.execute(actions, &mut target);
        }
    }
}

// 💡 次の日次実行時刻（指定ゾーンのHH:MM）
fn next_daily(time: &str, zone: &str, after: f64) -> f64 {
    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() < 2 {
        return f64::INFINITY;
    }
    let hour: i64 = parts[0].parse().unwrap_or(0);
    let minute: i64 = parts[1].parse().unwrap_or(0);
    let offset = zone_offset(zone, after);
    let local = after as i64 + offset;
    let days = local.div_euclid(86400);
    let mut candidate =
        days * 86400 + hour * 3600 + minute * 60 - offset;
    if (candidate as f64) <= after {
        candidate += 86400;
    }
    candidate as f64
}

// 📌 Gatewayイベントの処理
impl Bot {
    // 💡 ユーザーの文脈
    fn user_context(user: &Value) -> Value {
        let id = field_text(user, "id");
        let username = field_text(user, "username");
        let display = {
            let global = field_text(user, "global_name");
            if global.is_empty() {
                username.clone()
            } else {
                global
            }
        };
        obj(vec![
            ("id", text_value(&id)),
            ("username", text_value(&username)),
            ("name", text_value(&username)),
            ("display_name", text_value(&display)),
            ("mention", text_value(&format!("<@{}>", id))),
            ("bot", Value::Bool(bool_field(user, "bot"))),
            ("roles", Value::list(Vec::new())),
            ("role_ids", Value::list(Vec::new())),
            ("permissions", Value::list(Vec::new())),
            ("voice_channel", Value::Null),
        ])
    }

    // 💡 案内文の返信アクション（interactionはephemeral）
    fn notice_action(text: &str, ephemeral: bool) -> Value {
        obj(vec![
            ("kind", text_value("reply")),
            ("text", text_value(text)),
            ("ephemeral", Value::Bool(ephemeral)),
        ])
    }

    // 💡 コマンド制限とクールダウンの判定。拒否なら案内文を返す
    // 💡 制限のないコマンドは環境変数も権限表も読まない
    fn command_notice(
        &mut self,
        command: &Value,
        actor: &ActorContext,
    ) -> Option<String> {
        if needs_restriction_check(command, actor) {
            let channel_env = field_text(command, "channel_env");
            // 🔐 秘密情報らしい名前の環境変数は読まない（未設定扱い）
            let channel_env_raw = if channel_env.is_empty()
                || is_secret_env_name(&channel_env)
            {
                None
            } else {
                env::var(&channel_env).ok()
            };
            let guild_roles = self.guild_roles.get(&actor.guild_id);
            if let Some(notice) = restriction_notice(
                command,
                actor,
                &self.owner_ids,
                channel_env_raw.as_deref(),
                guild_roles,
            ) {
                return Some(notice.to_string());
            }
        }
        self.cooldown_notice(command, actor)
    }

    // 💡 クールダウン判定（使える場合は記録してNone）
    fn cooldown_notice(
        &mut self,
        command: &Value,
        actor: &ActorContext,
    ) -> Option<String> {
        let seconds =
            field(command, "cooldown_seconds").as_num()?;
        if seconds <= 0.0 {
            return None;
        }
        let rate = field(command, "cooldown_rate")
            .as_num()
            .unwrap_or(1.0)
            .max(1.0) as usize;
        let key = cooldown_key(command, actor);
        cooldown_record(
            &mut self.cooldowns,
            &key,
            seconds,
            rate,
            Instant::now(),
        )
        .map(cooldown_notice_text)
    }

    // 💡 スラッシュコマンド宣言を探す（VMの照合と同じ規則）
    fn find_slash_command(&self, qualified: &str) -> Option<Value> {
        for command in self.vm.section("commands") {
            let mut path: Vec<String> =
                list_field(&command, "path")
                    .iter()
                    .map(|part| to_text(part))
                    .collect();
            if path.is_empty() {
                path.push(field_text(&command, "name"));
            }
            if path.join(" ") == qualified
                || field_text(&command, "name") == qualified
            {
                return Some(command);
            }
        }
        None
    }

    // 💡 コンテキストメニュー宣言を探す（VMの照合と同じ規則）
    fn find_context_menu(
        &self,
        name: &str,
        kind: &str,
    ) -> Option<Value> {
        self.vm
            .section("context_menus")
            .into_iter()
            .find(|menu| {
                field_text(menu, "name") == name
                    && field_text(menu, "kind") == kind
            })
    }

    // 💡 ready: ハンドラ・コマンド登録・定時実行・残リマインダー
    fn on_ready(&mut self, data: &Value) {
        {
            let mut state = self.state.borrow_mut();
            state.user_id =
                field_text(&field(data, "user"), "id");
            let app_id =
                field_text(&field(data, "application"), "id");
            if !app_id.is_empty() {
                state.app_id = app_id;
            }
            if state.app_id.is_empty() {
                state.app_id = state.user_id.clone();
            }
            // 💡 READYのギルド一覧は初期参加として覚える
            for guild in list_field(data, "guilds") {
                let id = field_text(&guild, "id");
                if !id.is_empty() {
                    state.known_guilds.insert(id);
                }
            }
        }
        let context = self.base_context(Vec::new());
        let target = Target::none(context.clone());
        let (actions, mut target) =
            self.run_with_target(target, |vm| {
                vm.run_handler("ready", &context, None)
            });
        self.execute(actions, &mut target);
        self.state.borrow_mut().ready_done = true;
        // 💡 コマンド登録（全体を置き換える）
        let (commands, guild_commands) =
            commands_json(&self.vm.ir.clone());
        match self.state.borrow().rest.request(
            "PUT",
            &format!(
                "/applications/{}/commands",
                self.state.borrow().app_id.clone()
            ),
            Some(&commands),
        ) {
            Ok(_) => println!("コマンドを登録しました。"),
            Err(message) => {
                eprintln!("エラー: コマンド登録に失敗しました: {}", message)
            }
        }
        // 💡 サーバー限定コマンドは指定サーバーへだけ登録する
        for (guild_id, commands) in guild_commands {
            match self.state.borrow().rest.request(
                "PUT",
                &format!(
                    "/applications/{}/guilds/{}/commands",
                    self.state.borrow().app_id.clone(),
                    guild_id
                ),
                Some(&commands),
            ) {
                Ok(_) => println!(
                    "サーバー {} へコマンドを登録しました。",
                    guild_id
                ),
                Err(message) => eprintln!(
                    "エラー: サーバー {} へのコマンド登録に\
                     失敗しました: {}",
                    guild_id, message
                ),
            }
        }
        self.start_voice_event_polling();
        self.init_schedules();
        // 💡 再起動前に残っていたリマインダーも仕掛け直す
        let context = self.base_context(Vec::new());
        let target = Target::none(context);
        self.arm_reminders(&target);
    }

    // 💡 チャンネル名を覚える（sendの名前解決用）
    // 💡 ロール権限表も覚える（prefixコマンドの権限判定用）
    fn on_guild_create(&mut self, data: &Value) {
        let guild_id_early = field_text(data, "id");
        let is_new = {
            let mut state = self.state.borrow_mut();
            for channel in list_field(data, "channels") {
                let name = field_text(&channel, "name");
                let id = field_text(&channel, "id");
                if !name.is_empty() && is_id(&id) {
                    state.channels_by_name.insert(name, id);
                }
                let channel_id = field_text(&channel, "id");
                if !channel_id.is_empty() {
                    state
                        .channel_cache
                        .insert(channel_id, channel.clone());
                }
            }
            for thread in list_field(data, "threads") {
                let thread_id = field_text(&thread, "id");
                if !thread_id.is_empty() {
                    state
                        .channel_cache
                        .insert(thread_id, thread.clone());
                }
            }
            for voice in list_field(data, "voice_states") {
                let user_id = field_text(&voice, "user_id");
                if !user_id.is_empty() {
                    state.voice_states.insert(
                        format!("{}:{}", guild_id_early, user_id),
                        voice.clone(),
                    );
                }
            }
            if !guild_id_early.is_empty() {
                state.guild_cache.insert(
                    guild_id_early.clone(),
                    data.clone(),
                );
            }
            let known =
                state.known_guilds.contains(&guild_id_early);
            if !guild_id_early.is_empty() {
                state.known_guilds.insert(guild_id_early.clone());
            }
            state.ready_done && !known
        };
        let guild_id = field_text(data, "id");
        if guild_id.is_empty() {
            return;
        }
        let mut roles: HashMap<String, u64> = HashMap::new();
        for role in list_field(data, "roles") {
            let id = field_text(&role, "id");
            if let Ok(bits) =
                field_text(&role, "permissions").parse::<u64>()
            {
                if !id.is_empty() {
                    roles.insert(id, bits);
                }
            }
        }
        self.guild_roles.insert(guild_id.clone(), roles);
        for member in list_field(data, "members") {
            let user = field(&member, "user");
            if field_text(&user, "id")
                == self.state.borrow().user_id
                && !self.state.borrow().user_id.is_empty()
            {
                self.bot_roles.insert(
                    guild_id.clone(),
                    list_field(&member, "roles")
                        .iter()
                        .map(|role| to_text(role))
                        .collect(),
                );
            }
        }
        if is_new {
            let context = self.base_context(vec![
                ("guild", guild_record(data)),
                (
                    "channel",
                    obj(vec![("id", text_value(""))]),
                ),
            ]);
            let mut target = Target::none(context.clone());
            target.guild_id = Some(guild_id_early);
            let (actions, mut target) =
                self.run_with_target(target, |vm| {
                    vm.run_handler("guild_join", &context, None)
                });
            self.execute(actions, &mut target);
        }
    }

    // 💡 汎用Gatewayイベントをハンドラへ流す
    fn dispatch_event(
        &mut self,
        event: &str,
        context: Value,
        channel_id: Option<String>,
        guild_id: Option<String>,
        message_id: Option<String>,
    ) {
        let mut target = Target::none(context.clone());
        target.channel_id = channel_id;
        target.guild_id = guild_id;
        target.message_id = message_id;
        let (actions, mut target) =
            self.run_with_target(target, |vm| {
                vm.run_handler(event, &context, None)
            });
        self.execute(actions, &mut target);
    }

    // 💡 Botメンバーの変更を権限キャッシュへ反映する
    fn on_guild_member_update(&mut self, data: &Value) {
        let guild_id = field_text(data, "guild_id");
        let user = field(data, "user");
        if guild_id.is_empty()
            || self.state.borrow().user_id.is_empty()
            || field_text(&user, "id")
                != self.state.borrow().user_id
        {
            return;
        }
        self.bot_roles.insert(
            guild_id,
            list_field(data, "roles")
                .iter()
                .map(|role| to_text(role))
                .collect(),
        );
    }

    // 💡 サーバー単位のBot権限（覚えていなければNoneで通す）
    fn bot_permissions_for(&self, guild_id: &str) -> Option<u64> {
        let roles = self.guild_roles.get(guild_id)?;
        let bot_role_ids = self.bot_roles.get(guild_id)?;
        let mut bits = roles.get(guild_id).copied().unwrap_or(0);
        for role_id in bot_role_ids {
            if let Some(role_bits) = roles.get(role_id) {
                bits |= role_bits;
            }
        }
        Some(bits)
    }

    // 💡 ロールの作成・更新・削除を権限表へ反映する
    fn on_guild_role(&mut self, event: &str, data: &Value) {
        let guild_id = field_text(data, "guild_id");
        if guild_id.is_empty() {
            return;
        }
        let roles = self.guild_roles.entry(guild_id).or_default();
        if event == "GUILD_ROLE_DELETE" {
            roles.remove(&field_text(data, "role_id"));
            return;
        }
        let role = field(data, "role");
        let id = field_text(&role, "id");
        if let Ok(bits) =
            field_text(&role, "permissions").parse::<u64>()
        {
            if !id.is_empty() {
                roles.insert(id, bits);
            }
        }
    }

    // 💡 messageCreate: messageハンドラとprefixコマンド
    fn on_message(&mut self, data: &Value) {
        let author = field(data, "author");
        if bool_field(&author, "bot") {
            return;
        }
        let channel_id = field_text(data, "channel_id");
        let guild_id = field_text(data, "guild_id");
        let guild_raw = self
            .state
            .borrow()
            .guild_cache
            .get(&guild_id)
            .cloned()
            .unwrap_or(Value::Null);
        let user = member_record(
            &field(data, "member"),
            &author,
            &guild_raw,
        );
        let channel_raw = self
            .state
            .borrow()
            .channel_cache
            .get(&channel_id)
            .cloned()
            .unwrap_or_else(|| {
                obj(vec![("id", text_value(&channel_id))])
            });
        let message = message_record(data);
        message.set("author", user.clone());
        message.set("channel", channel_record(&channel_raw));
        let context = self.base_context(vec![
            ("message", message),
            ("channel", channel_record(&channel_raw)),
            (
                "guild",
                obj(vec![(
                    "id",
                    text_value(if guild_id.is_empty() {
                        "dm"
                    } else {
                        &guild_id
                    }),
                )]),
            ),
            ("member", user.clone()),
            ("author", user.clone()),
            ("user", user),
        ]);
        let content = field_text(data, "content");
        let prefix_commands = self.vm.section("prefix_commands");
        let bot_prefix =
            field_text(&field(&self.vm.ir, "bot"), "prefix");
        // 💡 プレフィックスコマンドは宣言した接頭辞と名前・別名だけ
        // 💡 一致したらmessageハンドラは走らせない（Python版と同じ）
        let mut matched: Option<(Value, String, String, Vec<String>)> =
            None;
        for command in &prefix_commands {
            let prefix = {
                let declared = field_text(command, "prefix");
                if declared.is_empty() {
                    bot_prefix.clone()
                } else {
                    declared
                }
            };
            if prefix.is_empty() || !content.starts_with(&prefix) {
                continue;
            }
            let rest = content[prefix.len()..].trim();
            let mut parts = rest.split_whitespace();
            let name = match parts.next() {
                Some(name) => name.to_string(),
                None => continue,
            };
            let is_match = field_text(command, "name") == name
                || list_field(command, "aliases")
                    .iter()
                    .any(|alias| to_text(alias) == name);
            if !is_match {
                continue;
            }
            let rest_parts: Vec<String> =
                parts.map(|part| part.to_string()).collect();
            matched =
                Some((command.clone(), prefix, name, rest_parts));
            break;
        }
        let context_for_run = context.clone();
        let mut target = Target::none(context.clone());
        target.channel_id = Some(channel_id.clone());
        target.message_id = Some(field_text(data, "id"));
        target.guild_id = if guild_id.is_empty() {
            None
        } else {
            Some(guild_id.clone())
        };
        self.state.borrow_mut().current = Some(target);
        let actions = match matched {
            Some((command, prefix, name, rest_parts)) => {
                let member = field(data, "member");
                let actor = ActorContext {
                    context: if guild_id.is_empty() {
                        "bot_dm"
                    } else {
                        "guild"
                    },
                    install_user: false,
                    guild_id: guild_id.clone(),
                    channel_id: channel_id.clone(),
                    user_id: field_text(&author, "id"),
                    member_permissions: field_text(
                        &member,
                        "permissions",
                    )
                    .parse::<u64>()
                    .ok(),
                    member_roles: list_field(&member, "roles")
                        .iter()
                        .map(|role| to_text(role))
                        .collect(),
                    bot_permissions: self
                        .bot_permissions_for(&guild_id),
                };
                // 🔐 制限・クールダウンに当たれば案内だけ返して終わる
                if let Some(notice) =
                    self.command_notice(&command, &actor)
                {
                    let text = format!(
                        "{}\n使い方: {}",
                        notice,
                        prefix_usage(&command, &prefix)
                    );
                    let text: String =
                        text.chars().take(1900).collect();
                    vec![Self::notice_action(&text, false)]
                } else {
                    let options = Value::empty_object();
                    let declared_options =
                        list_field(&command, "options");
                    for (index, option) in
                        declared_options.iter().enumerate()
                    {
                        let value = if index + 1
                            == declared_options.len()
                        {
                            rest_parts
                                [index.min(rest_parts.len())..]
                                .join(" ")
                        } else {
                            rest_parts
                                .get(index)
                                .cloned()
                                .unwrap_or_default()
                        };
                        options.set(
                            &field_text(option, "name"),
                            text_value(&value),
                        );
                    }
                    self.run_vm(|vm| {
                        vm.run_prefix_command(
                            &name,
                            &options,
                            &context_for_run,
                        )
                    })
                }
            }
            None => self.run_vm(|vm| {
                vm.run_handler("message", &context_for_run, None)
            }),
        };
        let mut target = self
            .state
            .borrow_mut()
            .current
            .take()
            .unwrap_or_else(|| Target::none(context));
        self.execute(actions, &mut target);
    }

    // 💡 interactionCreate: コマンド・ボタン・選択・モーダル
    fn on_interaction(&mut self, data: &Value) {
        let interaction_type =
            field(data, "type").as_num().unwrap_or(0.0) as i64;
        let channel_id = field_text(data, "channel_id");
        let guild_id = field_text(data, "guild_id");
        let user_raw = {
            let member_user =
                field(&field(data, "member"), "user");
            if member_user.is_object() {
                member_user
            } else {
                field(data, "user")
            }
        };
        let guild_raw = self
            .state
            .borrow()
            .guild_cache
            .get(&guild_id)
            .cloned()
            .unwrap_or(Value::Null);
        let user = member_record(
            &field(data, "member"),
            &user_raw,
            &guild_raw,
        );
        // 💡 制限判定の材料（文脈・インストール・権限ビット列）
        let actor = {
            let member = field(data, "member");
            let context_name = match field(data, "context")
                .as_num()
            {
                Some(0.0) => "guild",
                Some(1.0) => "bot_dm",
                Some(2.0) => "private_channel",
                _ if !guild_id.is_empty() => "guild",
                _ if field(&field(data, "channel"), "type")
                    .as_num()
                    == Some(3.0) =>
                {
                    "private_channel"
                }
                _ => "bot_dm",
            };
            // 💡 authorizing_integration_owners: "0"=サーバー、"1"=ユーザー
            let owners =
                field(data, "authorizing_integration_owners");
            ActorContext {
                context: context_name,
                install_user: owners.get("1").is_some()
                    && owners.get("0").is_none(),
                guild_id: guild_id.clone(),
                channel_id: channel_id.clone(),
                user_id: field_text(&user_raw, "id"),
                member_permissions: field_text(
                    &member,
                    "permissions",
                )
                .parse::<u64>()
                .ok(),
                member_roles: list_field(&member, "roles")
                    .iter()
                    .map(|role| to_text(role))
                    .collect(),
                // 💡 app_permissionsはチャンネルでのBotの実効権限
                bot_permissions: field_text(
                    data,
                    "app_permissions",
                )
                .parse::<u64>()
                .ok(),
            }
        };
        let channel_raw = {
            let cached = self
                .state
                .borrow()
                .channel_cache
                .get(&channel_id)
                .cloned();
            cached.unwrap_or_else(|| {
                let channel = field(data, "channel");
                if channel.is_object() {
                    channel
                } else {
                    obj(vec![("id", text_value(&channel_id))])
                }
            })
        };
        let message_raw = field(data, "message");
        let context = self.base_context(vec![
            ("channel", channel_record(&channel_raw)),
            (
                "guild",
                obj(vec![(
                    "id",
                    text_value(if guild_id.is_empty() {
                        "dm"
                    } else {
                        &guild_id
                    }),
                )]),
            ),
            ("member", user.clone()),
            ("author", user.clone()),
            ("user", user),
            (
                "message",
                if message_raw.is_object() {
                    message_record(&message_raw)
                } else {
                    Value::Null
                },
            ),
        ]);
        let mut target = Target::none(context.clone());
        target.channel_id = if channel_id.is_empty() {
            None
        } else {
            Some(channel_id)
        };
        target.guild_id = if guild_id.is_empty() {
            None
        } else {
            Some(guild_id)
        };
        target.interaction = Some(Interaction {
            id: field_text(data, "id"),
            token: field_text(data, "token"),
            responded: false,
            deferred: false,
        });
        let message_id = field_text(&field(data, "message"), "id");
        if !message_id.is_empty() {
            target.message_id = Some(message_id);
        }
        self.state.borrow_mut().current = Some(target);
        let inner = field(data, "data");
        let actions: Vec<Value> = match interaction_type {
            // 💡 pingにはpongを返す
            1 => {
                if let Some(interaction) = self.state.borrow_mut().current.as_mut().and_then(|t| t.interaction.as_mut())
                {
                    let callback =
                        obj(vec![("type", Value::Num(1.0))]);
                    let _ = self.state.borrow().rest.request(
                        "POST",
                        &format!(
                            "/interactions/{}/{}/callback",
                            interaction.id, interaction.token
                        ),
                        Some(&callback),
                    );
                    interaction.responded = true;
                }
                Vec::new()
            }
            // 💡 スラッシュ・context menu
            2 => {
                let data_type =
                    field(&inner, "type").as_num().unwrap_or(1.0)
                        as i64;
                if data_type == 2 || data_type == 3 {
                    let target_id = field_text(&inner, "target_id");
                    let resolved = field(&inner, "resolved");
                    let target_value = if data_type == 2 {
                        let resolved_user = field(
                            &field(&resolved, "users"),
                            &target_id,
                        );
                        if resolved_user.is_object() {
                            Self::user_context(&resolved_user)
                        } else {
                            obj(vec![
                                ("id", text_value(&target_id)),
                            ])
                        }
                    } else {
                        let message = field(
                            &field(&resolved, "messages"),
                            &target_id,
                        );
                        obj(vec![
                            ("id", text_value(&target_id)),
                            (
                                "content",
                                text_value(&field_text(
                                    &message, "content",
                                )),
                            ),
                        ])
                    };
                    context.set("target", target_value);
                    if let Some(current) =
                        self.state.borrow_mut().current.as_mut()
                    {
                        current.base_context = context.clone();
                    }
                    let name = field_text(&inner, "name");
                    let kind = if data_type == 2 {
                        "context_user"
                    } else {
                        "context_message"
                    };
                    // 🔐 制限・クールダウンに当たれば案内だけ返す
                    let denied = self
                        .find_context_menu(&name, kind)
                        .and_then(|menu| {
                            self.command_notice(&menu, &actor)
                        });
                    match denied {
                        Some(notice) => {
                            vec![Self::notice_action(&notice, true)]
                        }
                        None => self.run_vm(|vm| {
                            vm.run_context_menu(
                                &name,
                                Some(kind),
                                &context,
                            )
                        }),
                    }
                } else {
                    let mut path =
                        vec![field_text(&inner, "name")];
                    let options = Value::empty_object();
                    collect_options(
                        &list_field(&inner, "options"),
                        &field(&inner, "resolved"),
                        &mut path,
                        &options,
                    );
                    let qualified = path.join(" ");
                    // 🔐 制限・クールダウンに当たれば案内だけ返す
                    let denied = self
                        .find_slash_command(&qualified)
                        .and_then(|command| {
                            self.command_notice(&command, &actor)
                        });
                    match denied {
                        Some(notice) => {
                            vec![Self::notice_action(&notice, true)]
                        }
                        None => self.run_vm(|vm| {
                            vm.run_command(
                                &qualified,
                                &options,
                                &context,
                            )
                        }),
                    }
                }
            }
            // 💡 ボタン・選択メニュー
            3 => {
                let component_type = field(&inner, "component_type")
                    .as_num()
                    .unwrap_or(0.0) as i64;
                let custom_id = field_text(&inner, "custom_id");
                if component_type == 2 {
                    self.run_vm(|vm| {
                        vm.run_handler(
                            "button",
                            &context,
                            Some(&custom_id),
                        )
                    })
                } else {
                    let selected = field(&inner, "values");
                    let selected = if selected.is_list() {
                        selected
                    } else {
                        Value::list(Vec::new())
                    };
                    context.set(
                        "selected",
                        selected
                            .items()
                            .first()
                            .cloned()
                            .unwrap_or(Value::Null),
                    );
                    context.set("values", selected.clone());
                    context.set(
                        "value",
                        selected
                            .items()
                            .first()
                            .cloned()
                            .unwrap_or(Value::Null),
                    );
                    if let Some(current) =
                        self.state.borrow_mut().current.as_mut()
                    {
                        current.base_context = context.clone();
                    }
                    context.set(
                        "selected",
                        selected
                            .items()
                            .first()
                            .cloned()
                            .unwrap_or(Value::Null),
                    );
                    context.set("values", selected.clone());
                    self.run_vm(|vm| {
                        vm.run_handler(
                            "select",
                            &context,
                            Some(&custom_id),
                        )
                    })
                }
            }
            // 💡 オートコンプリート関数を評価して候補を返す
            4 => {
                let mut path = vec![field_text(&inner, "name")];
                let options = Value::empty_object();
                let focused = collect_options_focused(
                    &list_field(&inner, "options"),
                    &field(&inner, "resolved"),
                    &mut path,
                    &options,
                );
                let mut choices: Vec<Value> = Vec::new();
                if let Some(focused) = focused {
                    let qualified = path.join(" ");
                    let mut fn_name = String::new();
                    let mut option_type = String::new();
                    if let Some(command) =
                        self.find_slash_command(&qualified)
                    {
                        for option in list_field(&command, "options")
                        {
                            if field_text(&option, "name")
                                == field_text(&focused, "name")
                            {
                                fn_name =
                                    field_text(&option, "autocomplete");
                                option_type =
                                    field_text(&option, "type");
                            }
                        }
                    }
                    if !fn_name.is_empty() {
                        self.vm.reset_for_event();
                        let current = field(&focused, "value");
                        match self.vm.run_autocomplete(
                            &fn_name,
                            &[current],
                            &context,
                        ) {
                            Ok(items) => {
                                let pending =
                                    self.vm.actions.clone();
                                self.vm.actions.clear();
                                let taken = self
                                    .state
                                    .borrow_mut()
                                    .current
                                    .take();
                                if let Some(mut current_target) =
                                    taken
                                {
                                    self.execute(
                                        pending,
                                        &mut current_target,
                                    );
                                    self.state
                                        .borrow_mut()
                                        .current =
                                        Some(current_target);
                                }
                                for item in items {
                                    if choices.len() >= 25 {
                                        break;
                                    }
                                    let (name, value) =
                                        if item.is_object() {
                                            let mut name =
                                                field_text(&item, "name");
                                            if name.is_empty() {
                                                name = field_text(
                                                    &item, "label",
                                                );
                                            }
                                            let value =
                                                match item.get("value") {
                                                    Some(v) => v,
                                                    None => {
                                                        text_value(&name)
                                                    }
                                                };
                                            (name, value)
                                        } else {
                                            (to_text(&item), item.clone())
                                        };
                                    if name.trim().is_empty() {
                                        continue;
                                    }
                                    if (option_type == "number"
                                        || option_type == "integer")
                                        && value.as_num().is_none()
                                    {
                                        continue;
                                    }
                                    if option_type != "number"
                                        && option_type != "integer"
                                        && !matches!(
                                            value,
                                            Value::Str(_)
                                        )
                                    {
                                        continue;
                                    }
                                    let shown: String =
                                        name.chars().take(100).collect();
                                    choices.push(obj(vec![
                                        ("name", text_value(&shown)),
                                        ("value", value),
                                    ]));
                                }
                            }
                            Err(flow) => {
                                eprintln!(
                                    "エラー: {}",
                                    flow_message(&flow)
                                );
                            }
                        }
                    }
                }
                if let Some(interaction) = self
                    .state
                    .borrow_mut()
                    .current
                    .as_mut()
                    .and_then(|t| t.interaction.as_mut())
                {
                    let callback = obj(vec![
                        ("type", Value::Num(8.0)),
                        (
                            "data",
                            obj(vec![(
                                "choices",
                                Value::list(choices),
                            )]),
                        ),
                    ]);
                    let _ = self.state.borrow().rest.request(
                        "POST",
                        &format!(
                            "/interactions/{}/{}/callback",
                            interaction.id, interaction.token
                        ),
                        Some(&callback),
                    );
                    interaction.responded = true;
                }
                Vec::new()
            }
            // 💡 モーダル送信
            5 => {
                let custom_id = field_text(&inner, "custom_id");
                let values = Value::empty_object();
                fn collect_modal_values(
                    component: &Value,
                    values: &Value,
                ) {
                    let custom_id =
                        field_text(component, "custom_id");
                    if !custom_id.is_empty() {
                        let listed = field(component, "values");
                        if listed.is_list() {
                            let items = listed.items();
                            values.set(
                                &custom_id,
                                items
                                    .first()
                                    .cloned()
                                    .unwrap_or(Value::Null),
                            );
                            values.set(
                                &format!("{}_values", custom_id),
                                listed,
                            );
                        } else if component.get("value").is_some() {
                            values.set(
                                &custom_id,
                                text_value(&field_text(
                                    component, "value",
                                )),
                            );
                        }
                    }
                    for child in list_field(component, "components") {
                        collect_modal_values(&child, values);
                    }
                    let inner_component =
                        field(component, "component");
                    if inner_component.is_object() {
                        collect_modal_values(&inner_component, values);
                    }
                }
                for row in list_field(&inner, "components") {
                    collect_modal_values(&row, &values);
                }
                self.run_vm(|vm| {
                    vm.run_modal(&custom_id, &values, &context)
                })
            }
            _ => Vec::new(),
        };
        let mut target = self
            .state
            .borrow_mut()
            .current
            .take()
            .unwrap_or_else(|| Target::none(context));
        self.execute(actions, &mut target);
    }
}

// 💡 focused付きでオプションを集める
fn collect_options_focused(
    options: &[Value],
    resolved: &Value,
    path: &mut Vec<String>,
    out: &Value,
) -> Option<Value> {
    for option in options {
        if bool_field(option, "focused") {
            collect_options(options, resolved, path, out);
            return Some(option.clone());
        }
        let nested = list_field(option, "options");
        if !nested.is_empty() {
            let mut nested_path = path.clone();
            nested_path.push(field_text(option, "name"));
            if let Some(found) = collect_options_focused(
                &nested,
                resolved,
                &mut nested_path,
                out,
            ) {
                *path = nested_path;
                return Some(found);
            }
        }
    }
    collect_options(options, resolved, path, out);
    None
}

// 💡 コマンドオプションを平らに集める（サブコマンド経路付き）
fn collect_options(
    options: &[Value],
    resolved: &Value,
    path: &mut Vec<String>,
    out: &Value,
) {
    for option in options {
        let option_type =
            field(option, "type").as_num().unwrap_or(0.0) as i64;
        if option_type == 1 || option_type == 2 {
            path.push(field_text(option, "name"));
            collect_options(
                &list_field(option, "options"),
                resolved,
                path,
                out,
            );
            continue;
        }
        let value = field(option, "value");
        let resolved_value = match option_type {
            // 💡 user / member
            6 => {
                let user =
                    field(&field(resolved, "users"), &to_text(&value));
                if user.is_object() {
                    Bot::user_context(&user)
                } else {
                    value.clone()
                }
            }
            // 💡 channel
            7 => {
                let channel = field(
                    &field(resolved, "channels"),
                    &to_text(&value),
                );
                if channel.is_object() {
                    obj(vec![
                        (
                            "id",
                            text_value(&field_text(&channel, "id")),
                        ),
                        (
                            "name",
                            text_value(&field_text(
                                &channel, "name",
                            )),
                        ),
                    ])
                } else {
                    value.clone()
                }
            }
            // 💡 role
            8 => {
                let role =
                    field(&field(resolved, "roles"), &to_text(&value));
                if role.is_object() {
                    obj(vec![
                        (
                            "id",
                            text_value(&field_text(&role, "id")),
                        ),
                        (
                            "name",
                            text_value(&field_text(&role, "name")),
                        ),
                        (
                            "mention",
                            text_value(&format!(
                                "<@&{}>",
                                field_text(&role, "id")
                            )),
                        ),
                    ])
                } else {
                    value.clone()
                }
            }
            // 💡 mentionableはuserかroleのどちらか
            9 => {
                let user =
                    field(&field(resolved, "users"), &to_text(&value));
                if user.is_object() {
                    Bot::user_context(&user)
                } else {
                    value.clone()
                }
            }
            // 💡 attachment
            11 => {
                let attachment = field(
                    &field(resolved, "attachments"),
                    &to_text(&value),
                );
                if attachment.is_object() {
                    obj(vec![
                        (
                            "id",
                            text_value(&field_text(
                                &attachment,
                                "id",
                            )),
                        ),
                        (
                            "filename",
                            text_value(&field_text(
                                &attachment,
                                "filename",
                            )),
                        ),
                        (
                            "url",
                            text_value(&field_text(
                                &attachment, "url",
                            )),
                        ),
                    ])
                } else {
                    value.clone()
                }
            }
            _ => value.clone(),
        };
        out.set(&field_text(option, "name"), resolved_value);
    }
}

// 💡 intent名をビットへ
fn intents_bits(ir: &Value) -> i64 {
    let table: HashMap<&str, i64> = [
        ("guilds", 1 << 0),
        ("guild_members", 1 << 1),
        ("guild_moderation", 1 << 2),
        ("guild_emojis_and_stickers", 1 << 3),
        ("guild_integrations", 1 << 4),
        ("guild_webhooks", 1 << 5),
        ("guild_invites", 1 << 6),
        ("guild_voice_states", 1 << 7),
        ("guild_presences", 1 << 8),
        ("guild_messages", 1 << 9),
        ("guild_reactions", 1 << 10),
        ("guild_typing", 1 << 11),
        ("direct_messages", 1 << 12),
        ("direct_reactions", 1 << 13),
        ("direct_typing", 1 << 14),
        ("message_content", 1 << 15),
        ("guild_scheduled_events", 1 << 16),
        ("auto_moderation_configuration", 1 << 20),
        ("auto_moderation_execution", 1 << 21),
        ("guild_polls", 1 << 24),
        ("direct_polls", 1 << 25),
    ]
    .into_iter()
    .collect();
    let mut bits = 0i64;
    for name in list_field(&field(ir, "bot"), "intents") {
        if let Some(bit) = table.get(to_text(&name).as_str()) {
            bits |= bit;
        }
    }
    bits
}

// 📌 Gateway接続（再接続・resume・heartbeat）
struct Session {
    id: Option<String>,
    resume_url: Option<String>,
    sequence: Option<i64>,
}

// 💡 Gateway URLがDiscordのものか確かめる
fn valid_gateway_url(url: &str) -> bool {
    let host = url
        .strip_prefix("wss://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("");
    host == "discord.gg"
        || host.ends_with(".discord.gg")
        || host == "discord.com"
        || host.ends_with(".discord.com")
}

// 💡 1接続分のGateway処理。戻り値は再接続してよいか
fn gateway_once(
    bot: &mut Bot,
    token: &str,
    session: &mut Session,
) -> Result<bool, String> {
    let gateway = bot.state.borrow().rest.request("GET", "/gateway/bot", None)?;
    let base_url = match &session.resume_url {
        Some(url) if session.id.is_some() => url.clone(),
        _ => field_text(&gateway, "url"),
    };
    if !valid_gateway_url(&base_url) {
        return Err(format!(
            "Gatewayの接続先が想定と違います: {}",
            base_url
        ));
    }
    let url = format!("{}/?v=10&encoding=json", base_url);
    let (mut socket, _response) =
        tungstenite::connect(&url).map_err(|error| {
            format!("Gatewayへ接続できません: {}", error)
        })?;
    // 💡 読み取りは短く区切り、heartbeatと定時実行を回す
    match socket.get_mut() {
        tungstenite::stream::MaybeTlsStream::Plain(stream) => {
            let _ = stream
                .set_read_timeout(Some(Duration::from_millis(250)));
        }
        tungstenite::stream::MaybeTlsStream::Rustls(stream) => {
            let _ = stream
                .get_ref()
                .set_read_timeout(Some(Duration::from_millis(250)));
        }
        _ => {}
    }
    let (presence_tx, presence_rx) =
        std::sync::mpsc::channel::<String>();
    bot.state.borrow_mut().presence_tx = Some(presence_tx);
    let mut heartbeat_interval = Duration::from_secs(40);
    let mut next_heartbeat = Instant::now() + heartbeat_interval;
    let mut heartbeat_acked = true;
    let mut identified = false;
    loop {
        // 💡 定時実行とリマインダーは接続中も回す
        bot.fire_schedules();
        bot.fire_reminders();
        // 💡 set_presenceの送信要求をGatewayへ流す
        while let Ok(payload) = presence_rx.try_recv() {
            let _ = socket
                .send(tungstenite::Message::Text(payload.into()));
        }
        if identified && Instant::now() >= next_heartbeat {
            if !heartbeat_acked {
                // 💡 ackが無い接続は切ってresumeする
                let _ = socket.close(None);
                return Ok(true);
            }
            let payload = obj(vec![
                ("op", Value::Num(1.0)),
                (
                    "d",
                    session
                        .sequence
                        .map(|seq| Value::Num(seq as f64))
                        .unwrap_or(Value::Null),
                ),
            ]);
            socket
                .send(tungstenite::Message::Text(
                    to_serde(&payload).to_string().into(),
                ))
                .map_err(|error| {
                    format!("heartbeatを送れません: {}", error)
                })?;
            heartbeat_acked = false;
            next_heartbeat = Instant::now() + heartbeat_interval;
        }
        bot.drain_voice_events();
        let message = match socket.read() {
            Ok(message) => message,
            Err(tungstenite::Error::Io(error))
                if error.kind()
                    == std::io::ErrorKind::WouldBlock
                    || error.kind()
                        == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(tungstenite::Error::ConnectionClosed) => {
                return Ok(true);
            }
            Err(error) => {
                return Err(format!(
                    "Gatewayの読み取りに失敗しました: {}",
                    error
                ));
            }
        };
        match message {
            tungstenite::Message::Ping(data) => {
                let _ = socket.send(tungstenite::Message::Pong(data));
            }
            tungstenite::Message::Close(frame) => {
                let code = frame
                    .as_ref()
                    .map(|frame| u16::from(frame.code))
                    .unwrap_or(0);
                // 🔐 認証・intentの不備は再接続しても直らない
                if matches!(code, 4004 | 4010 | 4011 | 4012 | 4013 | 4014)
                {
                    return Err(format!(
                        "Gatewayが接続を拒否しました（コード {}）。\
                         トークンとintentの設定を確認してください。",
                        code
                    ));
                }
                if code == 4009 {
                    session.id = None;
                    session.sequence = None;
                }
                return Ok(true);
            }
            tungstenite::Message::Text(text) => {
                let parsed: serde_json::Value =
                    match serde_json::from_str(&text) {
                        Ok(parsed) => parsed,
                        Err(_) => continue,
                    };
                let packet = from_serde(&parsed);
                let op =
                    field(&packet, "op").as_num().unwrap_or(-1.0)
                        as i64;
                if let Some(seq) = field(&packet, "s").as_num() {
                    session.sequence = Some(seq as i64);
                }
                let data = field(&packet, "d");
                match op {
                    // 💡 HELLO: heartbeat間隔を受けてidentify/resume
                    10 => {
                        let interval_ms =
                            field(&data, "heartbeat_interval")
                                .as_num()
                                .unwrap_or(40000.0);
                        heartbeat_interval = Duration::from_millis(
                            interval_ms as u64,
                        );
                        next_heartbeat =
                            Instant::now() + heartbeat_interval;
                        heartbeat_acked = true;
                        let payload = if let (Some(id), Some(seq)) =
                            (&session.id, session.sequence)
                        {
                            obj(vec![
                                ("op", Value::Num(6.0)),
                                (
                                    "d",
                                    obj(vec![
                                        ("token", text_value(token)),
                                        (
                                            "session_id",
                                            text_value(id),
                                        ),
                                        (
                                            "seq",
                                            Value::Num(seq as f64),
                                        ),
                                    ]),
                                ),
                            ])
                        } else {
                            let bot_decl = field(&bot.vm.ir, "bot");
                            let status =
                                field_text(&bot_decl, "presence_status");
                            let activity_text =
                                field_text(&bot_decl, "presence_text");
                            let activity_kind = field_text(
                                &bot_decl,
                                "presence_activity",
                            );
                            let activity_type = match activity_kind
                                .as_str()
                            {
                                "streaming" => 1,
                                "listening" => 2,
                                "watching" => 3,
                                "competing" => 5,
                                _ => 0,
                            };
                            let activities =
                                if activity_text.is_empty() {
                                    Value::list(Vec::new())
                                } else {
                                    Value::list(vec![obj(vec![
                                        (
                                            "name",
                                            text_value(
                                                &activity_text,
                                            ),
                                        ),
                                        (
                                            "type",
                                            Value::Num(
                                                activity_type as f64,
                                            ),
                                        ),
                                    ])])
                                };
                            obj(vec![
                                ("op", Value::Num(2.0)),
                                (
                                    "d",
                                    obj(vec![
                                        ("token", text_value(token)),
                                        (
                                            "intents",
                                            Value::Num(
                                                intents_bits(
                                                    &bot.vm.ir.clone(),
                                                )
                                                    as f64,
                                            ),
                                        ),
                                        (
                                            "properties",
                                            obj(vec![
                                                (
                                                    "os",
                                                    text_value(
                                                        std::env::consts::OS,
                                                    ),
                                                ),
                                                (
                                                    "browser",
                                                    text_value(
                                                        "sabalang-rust",
                                                    ),
                                                ),
                                                (
                                                    "device",
                                                    text_value(
                                                        "sabalang-rust",
                                                    ),
                                                ),
                                            ]),
                                        ),
                                        (
                                            "presence",
                                            obj(vec![
                                                (
                                                    "status",
                                                    text_value(
                                                        if status
                                                            .is_empty()
                                                        {
                                                            "online"
                                                        } else {
                                                            &status
                                                        },
                                                    ),
                                                ),
                                                (
                                                    "activities",
                                                    activities,
                                                ),
                                                (
                                                    "afk",
                                                    Value::Bool(false),
                                                ),
                                            ]),
                                        ),
                                    ]),
                                ),
                            ])
                        };
                        socket
                            .send(tungstenite::Message::Text(
                                to_serde(&payload)
                                    .to_string()
                                    .into(),
                            ))
                            .map_err(|error| {
                                format!(
                                    "identifyを送れません: {}",
                                    error
                                )
                            })?;
                        identified = true;
                    }
                    // 💡 heartbeat要求
                    1 => {
                        let payload = obj(vec![
                            ("op", Value::Num(1.0)),
                            (
                                "d",
                                session
                                    .sequence
                                    .map(|seq| {
                                        Value::Num(seq as f64)
                                    })
                                    .unwrap_or(Value::Null),
                            ),
                        ]);
                        let _ = socket.send(
                            tungstenite::Message::Text(
                                to_serde(&payload)
                                    .to_string()
                                    .into(),
                            ),
                        );
                    }
                    // 💡 再接続要求
                    7 => return Ok(true),
                    // 💡 無効なセッション
                    9 => {
                        if !data.truthy() {
                            session.id = None;
                            session.sequence = None;
                            session.resume_url = None;
                        }
                        return Ok(true);
                    }
                    // 💡 heartbeatのack
                    11 => {
                        heartbeat_acked = true;
                    }
                    // 💡 イベント
                    0 => {
                        let event = field_text(&packet, "t");
                        match event.as_str() {
                            "READY" => {
                                session.id = Some(field_text(
                                    &data,
                                    "session_id",
                                ));
                                let resume_url = field_text(
                                    &data,
                                    "resume_gateway_url",
                                );
                                if valid_gateway_url(&resume_url) {
                                    session.resume_url =
                                        Some(resume_url);
                                }
                                println!(
                                    "Discordへ接続しました。"
                                );
                                bot.on_ready(&data);
                            }
                            "RESUMED" => {
                                println!(
                                    "Discordへ再接続しました。"
                                );
                            }
                            "GUILD_CREATE" => {
                                bot.on_guild_create(&data);
                            }
                            "GUILD_ROLE_CREATE"
                            | "GUILD_ROLE_UPDATE"
                            | "GUILD_ROLE_DELETE" => {
                                bot.on_guild_role(&event, &data);
                                bot.on_generic_event(&event, &data);
                            }
                            "GUILD_MEMBER_UPDATE" => {
                                bot.on_guild_member_update(&data);
                                bot.on_generic_event(&event, &data);
                            }
                            "MESSAGE_CREATE" => {
                                bot.on_message(&data);
                            }
                            "INTERACTION_CREATE" => {
                                bot.on_interaction(&data);
                            }
                            "GUILD_DELETE"
                            | "GUILD_MEMBER_ADD"
                            | "GUILD_MEMBER_REMOVE"
                            | "MESSAGE_UPDATE"
                            | "MESSAGE_DELETE"
                            | "MESSAGE_DELETE_BULK"
                            | "VOICE_STATE_UPDATE"
                            | "THREAD_CREATE"
                            | "THREAD_UPDATE"
                            | "THREAD_DELETE"
                            | "INVITE_CREATE"
                            | "INVITE_DELETE"
                            | "CHANNEL_CREATE"
                            | "CHANNEL_UPDATE"
                            | "CHANNEL_DELETE"
                            | "MESSAGE_REACTION_ADD"
                            | "MESSAGE_REACTION_REMOVE" => {
                                bot.on_generic_event(&event, &data);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

// 📌 入口
fn main() {
    let mut args = env::args_os();
    let _program = args.next();
    let rest: Vec<_> = args.collect();
    // 💡 再コンパイル生成物: 引数なし／--dry-runだけなら
    // 💡 埋め込みプログラムを使う
    let embedded = !program::PROGRAM_IR.is_empty()
        && (rest.is_empty()
            || (rest.len() == 1 && rest[0] == "--dry-run"));
    let mut dry_run = false;
    let raw: Vec<u8>;
    if embedded {
        dry_run = rest.len() == 1;
        raw = program::PROGRAM_IR.as_bytes().to_vec();
    } else {
        let ir_path = match rest.first() {
            Some(path) => PathBuf::from(path),
            None => {
                eprintln!(
                    "使い方: saba-vm-rust-discord bot.ir.json [--dry-run]"
                );
                process::exit(2);
            }
        };
        for arg in &rest[1..] {
            if arg == "--dry-run" {
                dry_run = true;
            } else {
                eprintln!(
                    "知らないオプションです: {}",
                    arg.to_string_lossy()
                );
                process::exit(2);
            }
        }
        raw = match fs::read(&ir_path) {
            Ok(raw) => raw,
            Err(_) => exit_with_error(&format!(
                "中間表現ファイルを読めません: {}。\
                 saba compile で作ったファイルを指定してください。",
                ir_path.display()
            )),
        };
    }
    let ir_text = match String::from_utf8(raw) {
        Ok(text) => text,
        Err(_) => exit_with_error(
            "中間表現ファイルをUTF-8で読めません。\
             saba compile で作り直してください。",
        ),
    };
    let ir = match JsonParser::parse(
        ir_text.trim_start_matches('\u{feff}'),
    ) {
        Ok(ir) => ir,
        Err(message) => exit_with_error(&format!(
            "中間表現を読めません: {}",
            message
        )),
    };
    // 🔐 保存先はホスト指定時のみ
    let store_path = env::var_os("SABA_IR_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let shared_store_path = env::var_os("SABA_SHARED_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let mut vm = match Vm::new_with_shared(
        ir,
        store_path,
        shared_store_path,
    ) {
        Ok(vm) => vm,
        Err(message) => exit_with_error(&message),
    };
    if dry_run {
        if let Err(flow) = run_dry_run(&mut vm) {
            exit_with_error(&flow_message(&flow));
        }
        match to_json(&Value::list(vm.actions.clone())) {
            Ok(json) => println!("{}", json),
            Err(message) => exit_with_error(&message),
        }
        return;
    }
    // 💡 TLSの暗号プロバイダ（ring）を既定にする
    // 💡 aws-lcのCビルドを避けるための意図的な選択
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider()
        .install_default();
    // 🔐 トークンは環境変数からランタイムだけが読む
    let token = match env::var("DISCORD_TOKEN") {
        Ok(token) if !token.trim().is_empty() => token,
        _ => exit_with_error(
            "環境変数 DISCORD_TOKEN が設定されていません。\
             Discord Developer Portalで発行したBotトークンを\
             設定してください。",
        ),
    };
    // 🔐 Botオーナーは起動時に一度だけ解決する（値は表示しない）
    let owner_ids = resolve_owner_ids(&vm.ir);
    let state = Rc::new(RefCell::new(LiveState::new(
        Rest::new(token.clone()),
    )));
    vm.host = Some(Rc::new(RefCell::new(LiveHost {
        state: state.clone(),
    })));
    let mut bot = Bot {
        vm,
        state,
        schedules: Vec::new(),
        armed: HashMap::new(),
        started: Instant::now(),
        cooldowns: HashMap::new(),
        guild_roles: HashMap::new(),
        bot_roles: HashMap::new(),
        owner_ids,
        voice_rx: None,
        voice_used: None,
    };
    let mut session = Session {
        id: None,
        resume_url: None,
        sequence: None,
    };
    let mut backoff = Duration::from_secs(1);
    loop {
        match gateway_once(&mut bot, &token, &mut session) {
            Ok(true) => {
                eprintln!(
                    "Gatewayへ再接続します（{}秒後）。",
                    backoff.as_secs()
                );
                std::thread::sleep(backoff);
                backoff = (backoff * 2).min(Duration::from_secs(30));
            }
            Ok(false) => return,
            Err(message) => exit_with_error(&message),
        }
    }
}

// 📌 IR v5ホスト境界の実接続実装
include!("host.rs");

// 🧪 silent送信のflags確認
#[cfg(test)]
mod tests {
    use super::*;

    // 💡 silent指定の有無でアクションを作る
    fn action(silent: Option<bool>) -> Value {
        let mut payload = vec![(
            "allow_mentions",
            Value::list(Vec::new()),
        )];
        if let Some(value) = silent {
            payload.push(("silent", Value::Bool(value)));
        }
        obj(vec![
            ("kind", text_value("send")),
            ("text", text_value("やあ")),
            ("payload", obj(payload)),
        ])
    }

    #[test]
    fn silent_true_sets_suppress_notifications() {
        let body = message_body(&action(Some(true)));
        assert_eq!(field(&body, "flags").as_num(), Some(4096.0));
    }

    #[test]
    fn silent_default_has_no_flags() {
        for silent in [None, Some(false)] {
            let body = message_body(&action(silent));
            assert!(body.get("flags").is_none());
        }
    }

    // 💡 制限判定テスト用のコマンド宣言
    fn decl(pairs: Vec<(&str, Value)>) -> Value {
        let mut base = vec![
            ("name", text_value("test")),
            ("path", Value::list(vec![text_value("test")])),
            ("kind", text_value("slash")),
        ];
        base.extend(pairs);
        obj(base)
    }

    // 💡 制限判定テスト用の実行者
    fn actor() -> ActorContext {
        ActorContext {
            context: "guild",
            install_user: false,
            guild_id: "300000000000000001".to_string(),
            channel_id: "300000000000000002".to_string(),
            user_id: "300000000000000003".to_string(),
            member_permissions: Some(0),
            member_roles: Vec::new(),
            bot_permissions: None,
        }
    }

    fn strings(items: &[&str]) -> Value {
        Value::list(items.iter().map(|item| text_value(item)).collect())
    }

    #[test]
    fn unrestricted_command_needs_no_check() {
        let command = decl(vec![]);
        assert!(!needs_restriction_check(&command, &actor()));
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                None,
                None
            ),
            None
        );
    }

    #[test]
    fn guild_ids_and_contexts_are_enforced() {
        let command = decl(vec![(
            "guild_ids",
            strings(&["300000000000000009"]),
        )]);
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                None,
                None
            ),
            Some("このコマンドはこのサーバーでは使えません。")
        );
        let mut dm = actor();
        dm.context = "bot_dm";
        dm.guild_id = String::new();
        let guild_only =
            decl(vec![("guild_only", Value::Bool(true))]);
        assert_eq!(
            restriction_notice(
                &guild_only,
                &dm,
                &[],
                None,
                None
            ),
            Some("このコマンドはサーバー内だけで使えます。")
        );
        let contexts =
            decl(vec![("contexts", strings(&["bot_dm"]))]);
        assert_eq!(
            restriction_notice(
                &contexts,
                &actor(),
                &[],
                None,
                None
            ),
            Some("このコマンドはサーバー内では使えません。")
        );
    }

    #[test]
    fn user_install_is_denied_by_default() {
        let mut user_install = actor();
        user_install.install_user = true;
        let command = decl(vec![]);
        assert!(needs_restriction_check(&command, &user_install));
        assert_eq!(
            restriction_notice(
                &command,
                &user_install,
                &[],
                None,
                None
            ),
            Some(
                "このコマンドはユーザーインストールでは使えません。"
            )
        );
        let allowed = decl(vec![(
            "installs",
            strings(&["guild", "user"]),
        )]);
        assert_eq!(
            restriction_notice(
                &allowed,
                &user_install,
                &[],
                None,
                None
            ),
            None
        );
    }

    #[test]
    fn channel_env_overrides_and_unset_denies_all() {
        let command = decl(vec![
            ("channel_ids", strings(&["300000000000000002"])),
            ("channel_env", text_value("PANEL_CHANNEL_IDS")),
        ]);
        // 💡 環境変数があれば上書きされる
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                Some("300000000000000009"),
                None
            ),
            Some(
                "このコマンドは決められたチャンネルでだけ使えます。"
            )
        );
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                Some("300000000000000002, 300000000000000009"),
                None
            ),
            None
        );
        // 💡 未設定なら宣言側のIDを使う
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                None,
                None
            ),
            None
        );
        // 💡 環境変数だけ指定で未設定ならどこでも不可
        let env_only = decl(vec![(
            "channel_env",
            text_value("PANEL_CHANNEL_IDS"),
        )]);
        assert_eq!(
            restriction_notice(
                &env_only,
                &actor(),
                &[],
                None,
                None
            ),
            Some(
                "このコマンドは決められたチャンネルでだけ使えます。"
            )
        );
    }

    #[test]
    fn permissions_use_bitfield_and_administrator() {
        let command = decl(vec![(
            "permissions",
            strings(&["manage_guild"]),
        )]);
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                None,
                None
            ),
            Some("このコマンドを使う権限がありません。")
        );
        let mut manager = actor();
        manager.member_permissions = Some(1 << 5);
        assert_eq!(
            restriction_notice(
                &command,
                &manager,
                &[],
                None,
                None
            ),
            None
        );
        let mut admin = actor();
        admin.member_permissions = Some(1 << 3);
        assert_eq!(
            restriction_notice(
                &command,
                &admin,
                &[],
                None,
                None
            ),
            None
        );
        // 💡 prefixはロール権限表で解決する（@everyone含む）
        let mut prefix_actor = actor();
        prefix_actor.member_permissions = None;
        prefix_actor.member_roles =
            vec!["300000000000000010".to_string()];
        let mut roles: HashMap<String, u64> = HashMap::new();
        roles.insert(
            "300000000000000010".to_string(),
            1 << 5,
        );
        assert_eq!(
            restriction_notice(
                &command,
                &prefix_actor,
                &[],
                None,
                Some(&roles)
            ),
            None
        );
        // 🔐 材料が無ければ安全側に拒否する
        assert_eq!(
            restriction_notice(
                &command,
                &prefix_actor,
                &[],
                None,
                None
            ),
            Some("このコマンドを使う権限がありません。")
        );
    }

    #[test]
    fn bot_owner_only_uses_owner_ids() {
        let command =
            decl(vec![("bot_owner_only", Value::Bool(true))]);
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &[],
                None,
                None
            ),
            Some("この操作はBotのオーナーだけが使えます。")
        );
        let owners = owner_ids_from(
            &[],
            &[Some(
                "300000000000000003, invalid".to_string(),
            )],
        );
        assert_eq!(owners, vec!["300000000000000003"]);
        assert_eq!(
            restriction_notice(
                &command,
                &actor(),
                &owners,
                None,
                None
            ),
            None
        );
        // 🔐 形の悪いIDはオーナーにならない
        assert!(owner_ids_from(&["123".to_string()], &[]).is_empty());
    }

    #[test]
    fn cooldown_key_scopes_and_notice_text() {
        let base = vec![
            ("cooldown_seconds", Value::Num(60.0)),
            ("cooldown_rate", Value::Num(1.0)),
        ];
        let mut pairs = base.clone();
        pairs.push(("cooldown_scope", text_value("guild")));
        assert_eq!(
            cooldown_key(&decl(pairs), &actor()),
            "slash:test:guild:300000000000000001"
        );
        let mut pairs = base.clone();
        pairs.push(("cooldown_scope", text_value("global")));
        assert_eq!(
            cooldown_key(&decl(pairs), &actor()),
            "slash:test:global:global"
        );
        let mut dm = actor();
        dm.guild_id = String::new();
        dm.channel_id = String::new();
        let mut pairs = base;
        pairs.push(("cooldown_scope", text_value("channel")));
        assert_eq!(
            cooldown_key(&decl(pairs), &dm),
            "slash:test:channel:dm:300000000000000003"
        );
        assert_eq!(
            cooldown_notice_text(4.2),
            "クールダウン中です。あと5秒待ってからもう一度試してください。"
        );
        assert_eq!(
            cooldown_notice_text(90.0),
            "クールダウン中です。約2分待ってからもう一度試してください。"
        );
        assert_eq!(
            cooldown_notice_text(5400.0),
            "クールダウン中です。約2時間待ってからもう一度試してください。"
        );
    }

    #[test]
    fn cooldown_record_enforces_rate_and_window() {
        let mut cooldowns: HashMap<String, Vec<Instant>> =
            HashMap::new();
        let start = Instant::now();
        // 💡 rate 2 までは通り、3回目は残り秒数で拒否される
        assert_eq!(
            cooldown_record(&mut cooldowns, "k", 60.0, 2, start),
            None
        );
        assert_eq!(
            cooldown_record(&mut cooldowns, "k", 60.0, 2, start),
            None
        );
        let remaining =
            cooldown_record(&mut cooldowns, "k", 60.0, 2, start)
                .expect("3回目は拒否される");
        assert!(remaining > 59.0 && remaining <= 60.0);
        // 💡 別キーは影響を受けない
        assert_eq!(
            cooldown_record(&mut cooldowns, "other", 60.0, 1, start),
            None
        );
        // 💡 窓を過ぎれば再び使える
        let later = start + Duration::from_secs(61);
        assert_eq!(
            cooldown_record(&mut cooldowns, "k", 60.0, 2, later),
            None
        );
    }

    #[test]
    fn ephemeral_and_silent_flags_combine() {
        let body = message_body(&action(Some(true)));
        add_flags(&body, 64);
        assert_eq!(field(&body, "flags").as_num(), Some(4160.0));
        // 💡 編集時は通知抑制だけ外れてephemeralが残る
        remove_flags(&body, 4096);
        assert_eq!(field(&body, "flags").as_num(), Some(64.0));
        remove_flags(&body, 64);
        assert!(body.get("flags").is_none());
    }

    #[test]
    fn bot_permissions_are_enforced() {
        let command = decl(vec![
            ("permissions", strings(&["manage_messages"])),
            ("bot_permissions", strings(&["ban_members"])),
        ]);
        let mut who = actor();
        who.member_permissions = Some(1 << 13);
        who.bot_permissions = Some(1 << 13);
        // 🔐 Botにban_membersが無ければ案内文で拒否する
        assert_eq!(
            restriction_notice(&command, &who, &[], None, None),
            Some(
                "Botに必要な権限がありません。\
                 Botの権限とロール順位を確認してください。"
            )
        );
        who.bot_permissions = Some((1 << 13) | (1 << 2));
        assert_eq!(
            restriction_notice(&command, &who, &[], None, None),
            None
        );
        who.bot_permissions = Some(1 << 3);
        assert_eq!(
            restriction_notice(&command, &who, &[], None, None),
            None
        );
        // 💡 判定材料なし・DMは通す（Python版と同じ）
        who.bot_permissions = None;
        assert_eq!(
            restriction_notice(&command, &who, &[], None, None),
            None
        );
        let only = decl(vec![(
            "bot_permissions",
            strings(&["ban_members"]),
        )]);
        assert!(needs_restriction_check(&only, &who));
        let mut dm = actor();
        dm.context = "bot_dm";
        dm.guild_id = String::new();
        dm.bot_permissions = Some(0);
        assert_eq!(
            restriction_notice(&only, &dm, &[], None, None),
            None
        );
    }

    #[test]
    fn registration_reflects_restrictions() {
        let ir = obj(vec![
            (
                "commands",
                Value::list(vec![
                    obj(vec![
                        ("name", text_value("mod")),
                        ("path", strings(&["mod"])),
                        ("description", text_value("mod")),
                        (
                            "permissions",
                            strings(&["manage_messages"]),
                        ),
                        (
                            "bot_permissions",
                            strings(&["ban_members"]),
                        ),
                        ("contexts", strings(&["guild"])),
                        (
                            "installs",
                            strings(&["guild", "user"]),
                        ),
                        ("options", Value::list(Vec::new())),
                    ]),
                    obj(vec![
                        ("name", text_value("local")),
                        ("path", strings(&["local"])),
                        ("description", text_value("local")),
                        ("guild_ids", strings(&["222"])),
                        ("options", Value::list(Vec::new())),
                    ]),
                    obj(vec![
                        ("name", text_value("show")),
                        ("path", strings(&["point", "show"])),
                        ("description", text_value("show")),
                        ("options", Value::list(Vec::new())),
                    ]),
                ]),
            ),
            (
                "command_groups",
                Value::list(vec![obj(vec![
                    ("name", text_value("point")),
                    ("description", text_value("point")),
                    (
                        "permissions",
                        strings(&["manage_guild"]),
                    ),
                    (
                        "contexts",
                        strings(&["guild", "bot_dm"]),
                    ),
                    ("guild_ids", strings(&["333"])),
                    ("groups", Value::list(Vec::new())),
                ])]),
            ),
            ("context_menus", Value::list(Vec::new())),
        ]);
        let (global, guilds) = commands_json(&ir);
        assert_eq!(global.items().len(), 1);
        let mod_entry = &global.items()[0];
        // 🔐 default_member_permissionsはpermissionsだけ
        assert_eq!(
            field_text(mod_entry, "default_member_permissions"),
            "8192"
        );
        assert_eq!(
            list_field(mod_entry, "contexts").len(),
            1
        );
        assert_eq!(
            list_field(mod_entry, "integration_types").len(),
            2
        );
        assert_eq!(guilds.len(), 2);
        let point = guilds
            .iter()
            .find(|(id, _)| id == "333")
            .expect("333向け登録がある");
        assert_eq!(
            field_text(
                &point.1.items()[0],
                "default_member_permissions"
            ),
            "32"
        );
    }
    // 💡 IR v5テスト用VMを作る
    fn host_vm(bot: &str, body: &str, stores: &str) -> Vm {
        let bot_json = if bot.is_empty() {
            "\"name\":\"t\",\"intents\":[\"guilds\"]".to_string()
        } else if bot.contains("\"intents\"") {
            format!("\"name\":\"t\",{}", bot)
        } else {
            format!("\"name\":\"t\",\"intents\":[\"guilds\"],{}", bot)
        };
        let ir = JsonParser::parse(&format!(
            "{{\"format\":\"sabalang-ir\",\"version\":5,\
             \"bot\":{{{}}},\"handlers\":[],\
             \"commands\":[{{\"name\":\"test\",\"path\":[\"test\"],\
             \"options\":[],\"body\":{}}}],\"stores\":{},\
             \"command_groups\":[],\"schedules\":[],\"modals\":[],\
             \"context_menus\":[],\"prefix_commands\":[],\
             \"reminders\":[],\"histories\":[],\"functions\":[]}}",
            bot_json, body, stores
        ))
        .expect("テストIRを読める");
        Vm::new(ir, None).expect("VMを作れる")
    }

    // 💡 アクション列をJSON文字列にする
    fn actions_json(vm: &Vm) -> String {
        to_json(&Value::list(vm.actions.clone()))
            .expect("JSON化できる")
    }

    #[test]
    fn env_secret_and_allow_fail_closed() {
        assert!(is_secret_env_name("DISCORD_TOKEN"));
        assert!(is_secret_env_name("DATABASE_URL"));
        assert!(!is_secret_env_name("SABA_ALLOWED_GUILD_IDS"));
        let bot = "\"env_allow\":[\"SABA_IDS\"],\
                   \"env_override\":[\"SABA_IDS\"]";
        for name in ["DISCORD_TOKEN", "OTHER_NAME"] {
            let body = format!(
                "[{{\"op\":\"log\",\"value\":{{\"kind\":\"call\",\
                 \"name\":\"env\",\"args\":[{{\"kind\":\"literal\",\
                 \"value\":\"{}\"}}]}}}}]",
                name
            );
            let mut vm = host_vm(bot, &body, "[]");
            assert!(vm
                .run_command("test", &obj(vec![]), &dry_run_context())
                .is_err());
        }
    }

    #[test]
    fn http_dry_run_validates_and_returns_200() {
        let bot = "\"http_allow_hosts\":[\"api.example.com\"],\
                   \"http_timeout\":5,\"http_max_bytes\":262144";
        let body = "[{\"op\":\"log\",\"value\":{\"kind\":\"template\",\
            \"parts\":[{\"kind\":\"property\",\"name\":\"status\",\
            \"target\":{\"kind\":\"call\",\"name\":\"http_get\",\
            \"args\":[{\"kind\":\"literal\",\"value\":\
            \"https://api.example.com/status\"}]}}]}}]";
        let mut vm = host_vm(bot, body, "[]");
        run_dry_run(&mut vm).expect("dry-runできる");
        let out = actions_json(&vm);
        assert!(out.contains("\"kind\":\"host_call\""));
        assert!(out.contains("\"text\":\"200\""));
        for url in [
            "https://evil.example.net/x",
            "http://api.example.com/x",
            "https://127.0.0.1/x",
        ] {
            let body = format!(
                "[{{\"op\":\"expr\",\"value\":{{\"kind\":\"call\",\
                 \"name\":\"http_get\",\"args\":[{{\"kind\":\"literal\",\
                 \"value\":\"{}\"}}]}}}}]",
                url
            );
            let mut vm = host_vm(bot, &body, "[]");
            vm.dry_run = true;
            assert!(vm
                .run_command("test", &obj(vec![]), &dry_run_context())
                .is_err());
        }
    }

    #[test]
    fn leave_guild_requires_declaration() {
        let body = "[{\"op\":\"action\",\"name\":\"leave_guild\",\
            \"args\":[{\"kind\":\"var\",\"name\":\"guild\"}],\
            \"options\":{}}]";
        let mut vm = host_vm("", body, "[]");
        assert!(vm
            .run_command("test", &obj(vec![]), &dry_run_context())
            .is_err());
        let mut vm = host_vm("\"guild_leave\":true", body, "[]");
        run_dry_run(&mut vm).expect("dry-runできる");
        assert!(actions_json(&vm)
            .contains("\"kind\":\"action\",\"name\":\"leave_guild\""));
    }

    // 🧪 音声操作のdry-run記録・宣言検査・サイドカー委譲
    #[test]
    fn voice_actions_dry_run_and_sidecar() {
        // 💡 実接続ホストの代わり（音声はホストへ来ないはず）
        struct StubHost;
        impl HostBoundary for StubHost {
            fn flush_actions(
                &mut self,
                _vm: &mut Vm,
            ) -> VmResult<()> {
                Ok(())
            }
            fn execute_message(
                &mut self,
                _vm: &mut Vm,
                _action: &Value,
            ) -> VmResult<Value> {
                Ok(Value::Null)
            }
            fn host_call(
                &mut self,
                _vm: &mut Vm,
                _name: &str,
                _args: &[Value],
                _context: &Value,
            ) -> VmResult<Option<Value>> {
                Ok(None)
            }
            fn action_call(
                &mut self,
                _vm: &mut Vm,
                name: &str,
                _args: &[Value],
                _options: &Value,
                _payload: Option<&Value>,
                _context: &Value,
            ) -> VmResult<()> {
                fail(format!("ホストへ来てはいけない: {}", name))
            }
            fn http_call(
                &mut self,
                _vm: &mut Vm,
                _method: &str,
                _url: &str,
                _options: &Value,
            ) -> VmResult<Value> {
                fail("httpは使わない".to_string())
            }
        }
        let lit = |value: &str| {
            format!(
                "{{\"kind\":\"literal\",\"value\":{}}}",
                value
            )
        };
        let action = |name: &str, args: &str, options: &str| {
            format!(
                "{{\"op\":\"action\",\"name\":\"{}\",\"line\":3,\
                 \"args\":[{}],\"options\":{{{}}}}}",
                name, args, options
            )
        };
        let channel = lit(
            "{\"id\":\"555\",\"name\":\"vc\",\"type\":\"voice\"}",
        );
        let body = format!(
            "[{},{},{},{},{},{},{},{},{}]",
            action(
                "join_voice",
                &channel,
                &format!("\"listen\":{}", lit("true")),
            ),
            action(
                "speak",
                &lit(
                    "\"こんにちは <@123> \
                     https://example.com/x @everyone\""
                ),
                "",
            ),
            action("play", &lit("\"audio/chime.mp3\""), ""),
            action("pause_playback", "", ""),
            action("resume_playback", "", ""),
            action("stop_playback", "", ""),
            action(
                "start_recording",
                "",
                &format!(
                    "\"consent_notice\":{},\"max_seconds\":{}",
                    lit("\"録音を開始します\""),
                    lit("30")
                ),
            ),
            action("stop_recording", "", ""),
            action("leave_voice", "", ""),
        );
        let bot = "\"intents\":[\"guilds\",\"guild_voice_states\"],\
                   \"voice_recording\":true,\
                   \"speech_max_chars\":200,\
                   \"speech_on_exceed\":\"error\"";
        let mut vm = host_vm(bot, &body, "[]");
        vm.run_command("test", &obj(vec![]), &dry_run_context())
            .expect("dry-runできる");
        let out = actions_json(&vm);
        for name in VOICE_ACTIONS {
            assert!(
                out.contains(&format!(
                    "\"kind\":\"action\",\"name\":\"{}\"",
                    name
                )),
                "{} の記録がない: {}",
                name,
                out
            );
        }
        // 💡 speak本文はPython版と同じ整形で記録する
        assert!(
            out.contains("こんにちは メンション リンク 全員"),
            "{}",
            out
        );
        // 💡 正規形: guild_id・channel_id・既定値補完・告知前置き
        assert!(out.contains(
            "\"name\":\"join_voice\",\"guild_id\":\"dry-run-guild\",\
             \"channel_id\":\"555\",\"args\":[\"555\"],\
             \"options\":{\"listen\":true,\"reason\":\"\"}"
        ), "{}", out);
        assert!(out.contains(
            "\"options\":{\"speaker\":null,\"rate\":1,\"volume\":1}"
        ), "{}", out);
        let notice_pos = out
            .find("\"kind\":\"send\",\"text\":\"録音を開始します\"")
            .expect("告知sendがある");
        let record_pos = out
            .find("\"name\":\"start_recording\"")
            .expect("start_recordingがある");
        assert!(notice_pos < record_pos, "{}", out);
        assert!(out.contains(
            "\"notice_channel_id\":\"dry-run-channel\""
        ), "{}", out);
        // 💡 speech宣言が無ければ既定200文字で進む
        let speak_body = format!(
            "[{}]",
            action("speak", &lit("\"こんにちは\""), "")
        );
        let mut vm = host_vm(
            "\"intents\":[\"guild_voice_states\"]",
            &speak_body,
            "[]",
        );
        vm.run_command("test", &obj(vec![]), &dry_run_context())
            .expect("既定値で進める");
        // 💡 intents不足はエラー（黙って成功にしない）
        let mut vm = host_vm("", &speak_body, "[]");
        assert!(vm
            .run_command("test", &obj(vec![]), &dry_run_context())
            .is_err());
        let record_body = format!(
            "[{}]",
            action(
                "start_recording",
                "",
                &format!(
                    "\"consent_notice\":{}",
                    lit("\"録音を開始します\"")
                ),
            )
        );
        let mut vm = host_vm(
            "\"intents\":[\"guild_voice_states\"],\
             \"speech_max_chars\":200",
            &record_body,
            "[]",
        );
        assert!(vm
            .run_command("test", &obj(vec![]), &dry_run_context())
            .is_err());
        // 💡 on_exceed splitは分割して記録する
        let split_body = format!(
            "[{}]",
            action("speak", &lit("\"あい。うえおかき\""), "")
        );
        let mut vm = host_vm(
            "\"intents\":[\"guild_voice_states\"],\
             \"speech_max_chars\":5,\"speech_on_exceed\":\"split\"",
            &split_body,
            "[]",
        );
        vm.run_command("test", &obj(vec![]), &dry_run_context())
            .expect("分割dry-runできる");
        assert_eq!(
            actions_json(&vm).matches("\"name\":\"speak\"").count(),
            2
        );
        // 💡 実接続はlocalhostサイドカーへ委譲する
        use std::io::{Read as _, Write as _};
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0")
                .expect("テスト用サーバーを開ける");
        let port = listener.local_addr().expect("addr").port();
        let captured = std::sync::Arc::new(
            std::sync::Mutex::new(Vec::<String>::new()),
        );
        let captured_server = captured.clone();
        let server = std::thread::spawn(move || {
            for _ in 0..3 {
                let (mut stream, _) =
                    listener.accept().expect("受け付ける");
                let mut raw = Vec::new();
                let mut buffer = [0u8; 4096];
                loop {
                    let count =
                        stream.read(&mut buffer).expect("読める");
                    if count == 0 {
                        break;
                    }
                    raw.extend_from_slice(&buffer[..count]);
                    let text =
                        String::from_utf8_lossy(&raw).to_string();
                    if let Some(pos) = text.find("\r\n\r\n") {
                        let head = &text[..pos];
                        let length: usize = head
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|value| {
                                        value.trim().parse().ok()
                                    })
                            })
                            .unwrap_or(0);
                        if text.len() - (pos + 4) >= length {
                            break;
                        }
                    }
                }
                let text =
                    String::from_utf8_lossy(&raw).to_string();
                let fail = text.contains("stop_playback");
                captured_server
                    .lock()
                    .expect("lock")
                    .push(text);
                let (status, reply) = if fail {
                    ("409 Conflict",
                     "{\"ok\":false,\"error\":\"まだVCに参加していません。\"}")
                } else {
                    ("200 OK", "{\"ok\":true}")
                };
                let response = format!(
                    "HTTP/1.1 {}\r\nContent-Type: \
                     application/json\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{}",
                    status,
                    reply.len(),
                    reply
                );
                stream
                    .write_all(response.as_bytes())
                    .expect("返せる");
            }
        });
        let live_body = format!(
            "[{},{}]",
            action("join_voice", &channel, ""),
            action("speak", &lit("\"こんにちは\""), ""),
        );
        let live_vm = |body: &str| {
            let mut vm = host_vm(bot, body, "[]");
            vm.host = Some(Rc::new(RefCell::new(StubHost)));
            vm.dry_run = false;
            vm
        };
        std::env::set_var(
            "SABA_VOICE_SIDECAR_URL",
            format!("http://127.0.0.1:{}", port),
        );
        std::env::set_var("SABA_VOICE_SIDECAR_TOKEN", "test-token");
        let mut vm = live_vm(&live_body);
        vm.run_command("test", &obj(vec![]), &dry_run_context())
            .expect("サイドカーへ委譲できる");
        assert!(vm.actions.is_empty());
        // 💡 サイドカーのエラーは日本語エラーになりトークンは出ない
        let stop_body =
            format!("[{}]", action("stop_playback", "", ""));
        let mut vm = live_vm(&stop_body);
        let error = vm
            .run_command("test", &obj(vec![]), &dry_run_context())
            .expect_err("エラーになる");
        let message = flow_message(&error);
        assert!(
            message.contains("まだVCに参加していません。"),
            "{}",
            message
        );
        assert!(!message.contains("test-token"), "{}", message);
        server.join().expect("サーバー終了");
        let requests = captured.lock().expect("lock").join("\n");
        assert!(requests.contains("Authorization: Bearer test-token"));
        assert!(requests.contains("POST /v1/voice HTTP/1.1"));
        // 💡 委譲本文は正規形からkindを除いた形
        assert!(requests.contains(
            "{\"name\":\"join_voice\",\"guild_id\":\"dry-run-guild\",\
             \"channel_id\":\"555\",\"args\":[\"555\"]"
        ), "{}", requests);
        assert!(!requests.contains("\"kind\":\"action\""));
        // 💡 未設定・localhost以外は明示エラー
        std::env::remove_var("SABA_VOICE_SIDECAR_TOKEN");
        let mut vm = live_vm(&live_body);
        assert!(vm
            .run_command("test", &obj(vec![]), &dry_run_context())
            .is_err());
        std::env::set_var("SABA_VOICE_SIDECAR_TOKEN", "test-token");
        std::env::set_var(
            "SABA_VOICE_SIDECAR_URL",
            "https://example.com",
        );
        let mut vm = live_vm(&live_body);
        assert!(vm
            .run_command("test", &obj(vec![]), &dry_run_context())
            .is_err());
        std::env::remove_var("SABA_VOICE_SIDECAR_URL");
        std::env::remove_var("SABA_VOICE_SIDECAR_TOKEN");
    }

    #[test]
    fn role_permission_and_message_effect() {
        let body = "[{\"op\":\"let\",\"name\":\"sent\",\"value\":\
            {\"kind\":\"message_effect\",\"stmt\":{\"op\":\"send\",\
            \"channel\":{\"kind\":\"var\",\"name\":\"channel\"},\
            \"value\":{\"kind\":\"literal\",\"value\":\"hi\"}}}},\
            {\"op\":\"log\",\"value\":{\"kind\":\"template\",\"parts\":\
            [{\"kind\":\"property\",\"name\":\"id\",\"target\":\
            {\"kind\":\"var\",\"name\":\"sent\"}}]}}]";
        let mut vm = host_vm("", body, "[]");
        run_dry_run(&mut vm).expect("dry-runできる");
        assert!(actions_json(&vm)
            .contains("\"text\":\"dry-run-message-1\""));
        assert!(is_host_builtin("has_role"));
        assert!(is_host_builtin("http_get"));
        assert!(!is_host_builtin("not_a_builtin"));
    }

    #[test]
    fn sqlite_store_round_trip() {
        let dir = std::env::temp_dir().join(format!(
            "saba-rust-sqlite-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("一時dirを作れる");
        let main = dir.join("store.db");
        let shared = dir.join("shared.db");
        let stores = "[{\"scope\":\"guild\",\"fields\":[\
            {\"name\":\"counter\",\"has_default\":true,\"default\":0},\
            {\"name\":\"shared_note\",\"has_default\":true,\
            \"default\":\"\",\"shared\":true}]}]";
        let body = "[{\"op\":\"assign_property\",\"target\":\
            {\"kind\":\"var\",\"name\":\"guild_store\"},\
            \"name\":\"counter\",\"assign_op\":\"+=\",\"value\":\
            {\"kind\":\"literal\",\"value\":1}},\
            {\"op\":\"log\",\"value\":{\"kind\":\"template\",\"parts\":\
            [{\"kind\":\"property\",\"name\":\"counter\",\"target\":\
            {\"kind\":\"var\",\"name\":\"guild_store\"}}]}}]";
        for want in ["\"text\":\"1\"", "\"text\":\"2\""] {
            let bot_json = "\"name\":\"t\",\"intents\":[\"guilds\"]";
            let ir = JsonParser::parse(&format!(
                "{{\"format\":\"sabalang-ir\",\"version\":5,\
                 \"bot\":{{{}}},\"handlers\":[],\
                 \"commands\":[{{\"name\":\"test\",\"path\":[\"test\"],\
                 \"options\":[],\"body\":{}}}],\"stores\":{},\
                 \"command_groups\":[],\"schedules\":[],\"modals\":[],\
                 \"context_menus\":[],\"prefix_commands\":[],\
                 \"reminders\":[],\"histories\":[],\"functions\":[]}}",
                bot_json, body, stores
            ))
            .expect("テストIRを読める");
            let mut vm = Vm::new_with_shared(
                ir,
                Some(main.clone()),
                Some(shared.clone()),
            )
            .expect("VMを作れる");
            vm.run_command("test", &obj(vec![]), &dry_run_context())
                .expect("実行できる");
            assert!(actions_json(&vm).contains(want), "{}", actions_json(&vm));
        }
        let raw = std::fs::read(&main).expect("SQLiteを読める");
        assert!(raw.starts_with(b"SQLite format 3"));
        let _ = std::fs::remove_dir_all(&dir);
    }


    // 🧪 添字とcatchの意味論（本体・Python参照実装とそろえる）
    #[test]
    fn index_and_catch_semantics() {
        let caught = |body: &str| {
            format!(
                r#"{{"op":"try","line":1,"has_catch":true,
                "catch_name":"error","body":[{}],
                "catch_body":[{{"op":"log","value":
                {{"kind":"template","parts":[
                {{"kind":"property","name":"message","target":
                {{"kind":"var","name":"error"}}}},"/",
                {{"kind":"property","name":"line","target":
                {{"kind":"var","name":"error"}}}}]}}}}],
                "finally_body":[]}}"#,
                body
            )
        };
        let idx = |target: &str, index: &str, line: u32| {
            format!(
                r#"{{"kind":"index","line":{},"target":{},
                "index":{}}}"#,
                line, target, index
            )
        };
        let lit = |value: &str| {
            format!(r#"{{"kind":"literal","value":{}}}"#, value)
        };
        let expr = |value: String, line: u32| {
            format!(
                r#"{{"op":"expr","line":{},"value":{}}}"#,
                line, value
            )
        };
        let list = format!(
            r#"{{"kind":"list","items":[{},{}]}}"#,
            lit("10"),
            lit("20")
        );
        let record = format!(
            r#"{{"kind":"record","items":[["a",{}]]}}"#,
            lit("1")
        );
        let stmts = vec![
            // 💡 範囲外・欠けたキー・null対象は日本語エラーで受けられる
            caught(&expr(idx(&list, &lit("5"), 11), 11)),
            caught(&expr(idx(&record, &lit("\"b\""), 12), 12)),
            caught(&expr(idx(&lit("null"), &lit("0"), 13), 13)),
            // 💡 throw文字列・throwレコードはerror.messageへ入る
            caught(&format!(
                r#"{{"op":"throw","line":14,"value":{}}}"#,
                lit("\"やばい\"")
            )),
            caught(&format!(
                r#"{{"op":"throw","line":15,"value":
                {{"kind":"record","items":[["message",{}]]}}}}"#,
                lit("\"内側\"")
            )),
            caught(&expr(idx(&list, &lit("0.5"), 16), 16)),
            caught(&expr(idx(&record, &lit("0"), 17), 17)),
            caught(&expr(idx(&lit("\"あい\""), &lit("-3"), 18), 18)),
            // 💡 負の添字は巻き戻し、文字列はコードポイント単位
            format!(
                r#"{{"op":"log","value":{}}}"#,
                idx(&list, &lit("-1"), 1)
            ),
            format!(
                r#"{{"op":"log","value":{}}}"#,
                idx(&lit("\"あ𐮷い\""), &lit("1"), 1)
            ),
        ];
        let body = format!("[{}]", stmts.join(","));
        let mut vm = host_vm("", &body, "[]");
        run_dry_run(&mut vm).expect("dry-runできる");
        let out = actions_json(&vm);
        for want in [
            "\"text\":\"添字 5 は範囲外です（2件）。/11\"",
            "\"text\":\"レコードにキー b がありません。/12\"",
            "\"text\":\"添字を使えるのはリスト・文字列・レコードです。/13\"",
            "\"text\":\"やばい/14\"",
            "\"text\":\"内側/15\"",
            "\"text\":\"添字は整数にしてください。/16\"",
            "\"text\":\"レコードのキーは文字列にしてください。/17\"",
            "\"text\":\"添字 -3 は範囲外です（2件）。/18\"",
            "\"text\":\"20\"",
            "\"text\":\"𐮷\"",
        ] {
            assert!(
                out.contains(want),
                "{} がありません: {}",
                want,
                out
            );
        }
    }
}
