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
// 💡 dead_code許可は各crateの入口側で付ける

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
// 💡 HashMap等はincludeするVM側（../main.rs）のuseを共有する

mod program;

include!("../../main.rs");

// 📌 JSON変換（VMのValueとserde_jsonの間）
// 💡 VMの値を正準表記のJSON文字列へ（1.0は1、-0は0、
// 💡 指数表記はJSと同じ形、有限でなければnull）
// 💡 serde_jsonの数値表示は1e-6や1e+20で正準表記とずれるため、
// 💡 VM自前の書き出し（to_json）を使う
fn canonical_json_text(value: &Value) -> String {
    to_json(value).unwrap_or_else(|_| "null".to_string())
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
        Rest::with_timeout(token, Duration::from_secs(30))
    }

    // 💡 上限時間を変えてRESTクライアントを作る
    fn with_timeout(token: String, timeout: Duration) -> Rest {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build();
        Rest {
            token,
            agent: ureq::Agent::new_with_config(config),
            base: API_BASE.to_string(),
        }
    }

    // 💡 別スレッド用に同じ接続先の複製を作る（自動defer用）
    // 💡 応答期限が短いため上限も短くする
    fn clone_client(&self) -> Rest {
        let mut cloned = Rest::with_timeout(
            self.token.clone(),
            Duration::from_secs(5),
        );
        cloned.base = self.base.clone();
        cloned
    }

    // 💡 APIを呼ぶ。429はretry_afterだけ待って最大3回まで
    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        let url = format!("{}{}", self.base, path);
        let payload = body.map(|value| canonical_json_text(value));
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
                            value.get("message").and_then(|m| {
                                m.as_str().map(|text| {
                                    match value.get("errors") {
                                        Some(errors) => format!(
                                            "{} {}",
                                            text,
                                            errors
                                                .to_string()
                                                .chars()
                                                .take(500)
                                                .collect::<String>()
                                        ),
                                        None => text.to_string(),
                                    }
                                })
                            })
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

// 💡 ボタン1件をDiscord形式へ
fn button_json(button: &Value) -> Value {
    let style = match field_text(button, "style").as_str() {
        "secondary" => 2,
        "success" => 3,
        "danger" => 4,
        "link" => 5,
        _ => 1,
    };
    let item = obj(vec![
        ("type", Value::Num(2.0)),
        ("style", Value::Num(style as f64)),
        ("label", text_value(&field_text(button, "label"))),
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
    if let Some(emoji) = emoji_json(&field(button, "emoji")) {
        item.set("emoji", emoji);
    }
    item
}

// 💡 選択メニュー1件をDiscord形式へ
// 💡 kindはstring / user / role / mentionable / channel
fn select_json(select: &Value, kind: &str) -> Value {
    let type_code = match kind {
        "user" => 5,
        "role" => 6,
        "mentionable" => 7,
        "channel" => 8,
        _ => 3,
    };
    let min_values = field(select, "min_values");
    let max_values = field(select, "max_values");
    let item = obj(vec![
        ("type", Value::Num(type_code as f64)),
        (
            "custom_id",
            text_value(&field_text(select, "id")),
        ),
        (
            "min_values",
            if matches!(min_values, Value::Null) {
                Value::Num(1.0)
            } else {
                min_values
            },
        ),
        (
            "max_values",
            if matches!(max_values, Value::Null) {
                Value::Num(1.0)
            } else {
                max_values
            },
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
        let options: Vec<Value> = list_field(select, "options")
            .iter()
            .map(|option| {
                let entry = obj(vec![
                    (
                        "label",
                        text_value(&field_text(option, "label")),
                    ),
                    (
                        "value",
                        text_value(&to_text(&field(option, "value"))),
                    ),
                    (
                        "default",
                        Value::Bool(bool_field(option, "default")),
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
        let channel_types: HashMap<&str, i64> = [
            ("text", 0),
            ("dm", 1),
            ("voice", 2),
            ("group_dm", 3),
            ("category", 4),
            ("news", 5),
            ("announcement", 5),
            ("thread", 11),
            ("public_thread", 11),
            ("private_thread", 12),
            ("stage", 13),
            ("directory", 14),
            ("forum", 15),
            ("media", 16),
        ]
        .into_iter()
        .collect();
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
    // 💡 layout側はdefault_values、通常側はdefaultに入る
    let default = match select.get("default_values") {
        Some(values) if values.is_list() && !values.items().is_empty() => {
            values
        }
        _ => field(select, "default"),
    };
    if kind != "string"
        && !kind.is_empty()
        && !matches!(default, Value::Null)
    {
        let values = if default.is_list() {
            default.items()
        } else {
            vec![default]
        };
        let entries: Vec<Value> = values
            .iter()
            .map(|value| {
                let id = if value.is_object() {
                    field_text(value, "id")
                } else {
                    to_text(value)
                };
                // 💡 mentionableは対象の種類が分かればそれを使う
                let declared = if value.is_object() {
                    let kind_text = field_text(value, "type");
                    if kind_text.is_empty() {
                        field_text(value, "kind")
                    } else {
                        kind_text
                    }
                } else {
                    String::new()
                };
                let default_type = match declared.as_str() {
                    "user" | "role" | "channel" => declared.as_str(),
                    _ => match kind {
                        "role" => "role",
                        "channel" => "channel",
                        _ => "user",
                    },
                };
                obj(vec![
                    ("id", text_value(&id)),
                    ("type", text_value(default_type)),
                ])
            })
            .filter(|entry| is_id(&field_text(entry, "id")))
            .collect();
        if !entries.is_empty() {
            item.set("default_values", Value::list(entries));
        }
    }
    item
}

// 💡 ボタン・選択メニューをコンポーネント行へ
fn components_json(action: &Value) -> Vec<Value> {
    let mut rows: Vec<Value> = Vec::new();
    let buttons = list_field(action, "buttons");
    for chunk in buttons.chunks(5) {
        let row: Vec<Value> =
            chunk.iter().map(button_json).collect();
        rows.push(obj(vec![
            ("type", Value::Num(1.0)),
            ("components", Value::list(row)),
        ]));
    }
    for select in &list_field(action, "selects") {
        let kind = field_text(select, "kind");
        rows.push(obj(vec![
            ("type", Value::Num(1.0)),
            (
                "components",
                Value::list(vec![select_json(select, &kind)]),
            ),
        ]));
    }
    rows
}

// 📌 Components V2レイアウトをDiscordのcomponents JSONへ
// 💡 種別番号: section 9 / text 10 / thumbnail 11 / gallery 12 /
// 💡 separator 14 / container 17（Go版layoutComponentsと同じ）
fn layout_components(layout: &Value) -> Result<Vec<Value>, String> {
    fn walk(item: &Value) -> Result<Value, String> {
        let kind = field_text(item, "kind");
        match kind.as_str() {
            "container" => {
                let mut children: Vec<Value> = Vec::new();
                for child in list_field(item, "children") {
                    children.push(walk(&child)?);
                }
                let out = obj(vec![
                    ("type", Value::Num(17.0)),
                    ("components", Value::list(children)),
                    (
                        "spoiler",
                        Value::Bool(bool_field(item, "spoiler")),
                    ),
                ]);
                if let Some(color) = field(item, "color").as_num() {
                    out.set(
                        "accent_color",
                        Value::Num(color as i64 as f64),
                    );
                }
                Ok(out)
            }
            "text" => Ok(obj(vec![
                ("type", Value::Num(10.0)),
                (
                    "content",
                    text_value(&field_text(item, "content")),
                ),
            ])),
            "separator" => Ok(obj(vec![
                ("type", Value::Num(14.0)),
                (
                    "divider",
                    Value::Bool(
                        !matches!(
                            field(item, "visible"),
                            Value::Bool(false)
                        ),
                    ),
                ),
                (
                    "spacing",
                    Value::Num(
                        if field_text(item, "spacing") == "large" {
                            2.0
                        } else {
                            1.0
                        },
                    ),
                ),
            ])),
            "section" => {
                let mut children: Vec<Value> = Vec::new();
                for child in list_field(item, "children") {
                    children.push(walk(&child)?);
                }
                let accessory = field(item, "accessory");
                let accessory_data =
                    if field_text(&accessory, "kind") == "button" {
                        button_json(&accessory)
                    } else {
                        walk(&accessory)?
                    };
                Ok(obj(vec![
                    ("type", Value::Num(9.0)),
                    ("components", Value::list(children)),
                    ("accessory", accessory_data),
                ]))
            }
            "thumbnail" => {
                let out = obj(vec![
                    ("type", Value::Num(11.0)),
                    (
                        "media",
                        obj(vec![(
                            "url",
                            text_value(&field_text(item, "url")),
                        )]),
                    ),
                    (
                        "spoiler",
                        Value::Bool(bool_field(item, "spoiler")),
                    ),
                ]);
                let description = field(item, "description");
                if !matches!(description, Value::Null) {
                    out.set(
                        "description",
                        text_value(&to_text(&description)),
                    );
                }
                Ok(out)
            }
            "gallery" => {
                let mut items: Vec<Value> = Vec::new();
                for child in list_field(item, "children") {
                    let entry = obj(vec![
                        (
                            "media",
                            obj(vec![(
                                "url",
                                text_value(&field_text(
                                    &child, "url",
                                )),
                            )]),
                        ),
                        (
                            "spoiler",
                            Value::Bool(bool_field(
                                &child, "spoiler",
                            )),
                        ),
                    ]);
                    let description = field(&child, "description");
                    if !matches!(description, Value::Null) {
                        entry.set(
                            "description",
                            text_value(&to_text(&description)),
                        );
                    }
                    items.push(entry);
                }
                Ok(obj(vec![
                    ("type", Value::Num(12.0)),
                    ("items", Value::list(items)),
                ]))
            }
            "action_row" => {
                let mut children: Vec<Value> = Vec::new();
                for button in list_field(item, "buttons") {
                    children.push(button_json(&button));
                }
                for select in list_field(item, "selects") {
                    let kind = field_text(&select, "select_kind");
                    let kind = if kind.is_empty() {
                        "string".to_string()
                    } else {
                        kind
                    };
                    children.push(select_json(&select, &kind));
                }
                Ok(obj(vec![
                    ("type", Value::Num(1.0)),
                    ("components", Value::list(children)),
                ]))
            }
            _ => Err(format!(
                "知らない layout 部品 {} です。",
                kind
            )),
        }
    }
    let mut components: Vec<Value> = Vec::new();
    for item in list_field(layout, "items") {
        components.push(walk(&item)?);
    }
    Ok(components)
}

// 💡 アクションのlayoutを取り出す（payload優先、直下も見る）
fn action_layout(action: &Value) -> Option<Value> {
    let payload = field(action, "payload");
    for candidate in [
        payload.get("layout"),
        action.get("layout"),
    ] {
        if let Some(layout) = candidate {
            if layout.is_object() {
                return Some(layout);
            }
        }
    }
    None
}

// 💡 メッセージ系アクションを送信ボディへ
// 💡 layout（Components V2）はcontent / embeds / poll /
// 💡 stickerと併用できないため、layout側だけを送る
fn message_body(
    action: &Value,
    for_edit: bool,
) -> Result<Value, String> {
    let payload = field(action, "payload");
    let body = Value::empty_object();
    let layout = action_layout(action);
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
    if layout.is_none() && !media.is_empty() {
        content = [content, media.join("\n")]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<String>>()
            .join("\n");
    }
    if layout.is_none() {
        if !content.is_empty() || for_edit {
            body.set("content", text_value(&content));
        }
    } else if for_edit {
        // 💡 編集でComponents V2へ替える場合は旧本文・Embedを消す
        body.set("content", Value::Null);
    }
    let embeds = if layout.is_some() {
        Vec::new()
    } else if page_embeds.is_empty() {
        list_field(action, "embeds")
    } else {
        page_embeds
    };
    if !embeds.is_empty() || (for_edit && layout.is_some()) {
        body.set(
            "embeds",
            Value::list(embeds.iter().map(embed_json).collect()),
        );
    }
    let components = match &layout {
        Some(layout) => layout_components(layout)?,
        None => components_json(action),
    };
    if !components.is_empty() || for_edit {
        body.set("components", Value::list(components));
    }
    if layout.is_some() {
        // 💡 IS_COMPONENTS_V2
        add_flags(&body, 32768);
    }
    let poll = field(action, "poll");
    if layout.is_none() && !for_edit && poll.is_object() {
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
    if layout.is_none() && !stickers.is_empty() {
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
    Ok(body)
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
        // 💡 Discordの制約で必須オプションを先に並べる（安定ソート）
        let mut raw_options = list_field(&command, "options");
        raw_options.sort_by_key(|option| {
            if bool_field(option, "required") { 0 } else { 1 }
        });
        let options: Vec<Value> =
            raw_options.iter().map(option_json).collect();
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
// 💡 自動deferの状態（応答スレッドと分け合う）
// 💡 0=未応答、1=応答済みか取消、2=自動defer済み、3=自動defer中
const AUTO_DEFER_PENDING: u8 = 0;
const AUTO_DEFER_DONE: u8 = 1;
const AUTO_DEFER_DEFERRED: u8 = 2;
const AUTO_DEFER_IN_FLIGHT: u8 = 3;
// 💡 Python版と同じ2秒で自動deferする（応答期限は3秒）
const AUTO_DEFER_SECONDS: u64 = 2;

struct Interaction {
    id: String,
    token: String,
    responded: bool,
    deferred: bool,
    // 💡 自動deferで「考え中」を出したか（後片付け用）
    auto_deferred: bool,
    // 💡 自動deferスレッドとの共有状態
    auto_defer_state: Arc<AtomicU8>,
}

impl Interaction {
    // 💡 自動deferの結果を手元の表示へ取り込む
    // 💡 実行中なら短く待ってから判定する
    fn sync_auto_defer(&mut self) {
        for _ in 0..50 {
            match self.auto_defer_state.load(Ordering::SeqCst) {
                AUTO_DEFER_DEFERRED => {
                    self.deferred = true;
                    self.auto_deferred = true;
                    return;
                }
                AUTO_DEFER_IN_FLIGHT => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                _ => return,
            }
        }
        // 💡 待っても終わらなければdefer済みとして扱い、
        // 💡 二重のcallbackを避ける（followup側へ倒す）
        // 💡 結果が不明なため「考え中」の後片付けはしない
        self.deferred = true;
    }

    // 💡 最初の応答の権利を取る。取れたらtrue
    // 💡 自動defer済みならdeferredへ取り込んでfalse
    fn claim_first_response(&mut self) -> bool {
        self.sync_auto_defer();
        if self.responded || self.deferred {
            return false;
        }
        match self.auto_defer_state.compare_exchange(
            AUTO_DEFER_PENDING,
            AUTO_DEFER_DONE,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            Ok(_) => true,
            Err(_) => {
                self.sync_auto_defer();
                false
            }
        }
    }

    // 💡 自動deferを取り消す（応答済みになったとき）
    fn cancel_auto_defer(&self) {
        let _ = self.auto_defer_state.compare_exchange(
            AUTO_DEFER_PENDING,
            AUTO_DEFER_DONE,
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
    }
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
    // 💡 コマンド全体登録が済んだか（プロセスに1回だけ）
    commands_registered: bool,
    // 💡 サーバー限定コマンドを登録済みのサーバー（watchで外れた分を消す）
    registered_guilds: Vec<String>,
    // 💡 定時実行の初期化が済んだか（プロセスに1回だけ）
    schedules_initialized: bool,
    // 💡 一時障害で利用できないギルド（guild_leaveは走らせない）
    unavailable_guilds: std::collections::HashSet<String>,
    // 💡 メンバーchunkを要求済みのギルド（接続ごとに1回）
    chunk_requested: std::collections::HashSet<String>,
    // 💡 Gateway送信口（heartbeatスレッドが実送信する）
    gateway_tx: Option<std::sync::mpsc::Sender<String>>,
    // 💡 Gateway共有状態（heartbeat ACKのレイテンシ公開用）
    gateway_shared: Option<Arc<GatewayShared>>,
    // 💡 音声状態の取得中ギルド（取得を重ねない）
    voice_refreshing: HashMap<String, Arc<AtomicBool>>,
    // 💡 音声イベントの処理済み連番（再送を捨てる）
    voice_last_seq: i64,
    // 💡 音声イベント連番の保存先（再起動時の再送防止）
    voice_seq_path: Option<PathBuf>,
    // 💡 受信直後に始めた自動deferの共有状態（次のinteraction用）
    next_auto_defer: Option<Arc<AtomicU8>>,
}

// 📌 音声イベント連番の保持
// 💡 保存した連番を読む（なければNone）
fn voice_seq_load(path: &Option<PathBuf>) -> Option<i64> {
    let path = path.as_ref()?;
    let text = fs::read_to_string(path).ok()?;
    text.trim().parse::<i64>().ok().filter(|seq| *seq >= 0)
}

// 💡 連番を保存する（途中で落ちても壊れないよう置き換える）
fn voice_seq_save(path: &Option<PathBuf>, seq: i64) {
    let Some(path) = path else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, format!("{}\n", seq)).is_ok() {
        let _ = fs::rename(&tmp, path);
    }
}

// 💡 起動時の同期判定（新しいsinceと、届けてよい下限）
// 💡 保存がなければ過去分は届けず、保存より連番が戻っていたら
// 💡 サイドカー再起動とみなして過去分を届けない
fn voice_catchup(
    persisted: Option<i64>,
    probe_next_seq: i64,
) -> (i64, Option<i64>) {
    match persisted {
        Some(saved) if probe_next_seq >= saved => {
            (probe_next_seq, Some(saved))
        }
        _ => (probe_next_seq, None),
    }
}

// 💡 音声イベント取得の本体（別スレッドで長ポーリングする）
fn voice_event_polling_loop(
    sender: std::sync::mpsc::Sender<String>,
    seq_path: Option<PathBuf>,
) {
    let persisted = voice_seq_load(&seq_path);
    let mut backoff = Duration::from_secs(5);
    // 💡 初期同期: 過去イベントを再送しないよう現在地を取る
    let mut since: i64 = loop {
        match fetch_voice_events(0, 0.0, None) {
            Ok(data) => {
                let probe_next = field(&data, "next_seq")
                    .as_num()
                    .unwrap_or(0.0) as i64;
                let (next_since, deliver_after) =
                    voice_catchup(persisted, probe_next);
                if let Some(after) = deliver_after {
                    // 💡 停止中に起きた未配信分だけ届ける
                    for event in list_field(&data, "events") {
                        let seq = field(&event, "seq")
                            .as_num()
                            .unwrap_or(0.0) as i64;
                        if seq > after {
                            if let Ok(text) = to_json(&event) {
                                if sender.send(text).is_err() {
                                    return;
                                }
                            }
                        }
                    }
                }
                voice_seq_save(&seq_path, next_since);
                break next_since;
            }
            Err(message) => {
                eprintln!(
                    "エラー: 音声イベント取得に失敗しました: {}",
                    message
                );
                std::thread::sleep(backoff);
                backoff = (backoff * 2).min(Duration::from_secs(30));
            }
        }
    };
    backoff = Duration::from_secs(5);
    loop {
        match fetch_voice_events(since, 20.0, None) {
            Ok(data) => {
                backoff = Duration::from_secs(5);
                let events = list_field(&data, "events");
                if events.is_empty() {
                    // 💡 サイドカー再起動で連番が戻っていないか確かめる
                    if let Ok(probe) =
                        fetch_voice_events(0, 0.0, None)
                    {
                        let probe_next =
                            field(&probe, "next_seq")
                                .as_num()
                                .unwrap_or(0.0) as i64;
                        if probe_next < since {
                            since = probe_next;
                            voice_seq_save(&seq_path, since);
                            // 💡 落ちた分があるので状態を取り直させる
                            if sender
                                .send(
                                    "{\"event\":\"__voice_gap__\"}"
                                        .to_string(),
                                )
                                .is_err()
                            {
                                return;
                            }
                            continue;
                        }
                    }
                    continue;
                }
                if bool_field(&data, "gap") {
                    // 💡 保持上限で落ちた分があるので状態を取り直させる
                    if sender
                        .send(
                            "{\"event\":\"__voice_gap__\"}"
                                .to_string(),
                        )
                        .is_err()
                    {
                        return;
                    }
                }
                let previous = since;
                if let Some(next) =
                    field(&data, "next_seq").as_num()
                {
                    since = since.max(next as i64);
                }
                for event in events {
                    let seq = field(&event, "seq")
                        .as_num()
                        .unwrap_or(0.0) as i64;
                    if seq > 0 && seq <= previous {
                        continue;
                    }
                    since = since.max(seq);
                    if let Ok(text) = to_json(&event) {
                        if sender.send(text).is_err() {
                            return;
                        }
                    }
                }
                voice_seq_save(&seq_path, since);
            }
            Err(message) => {
                eprintln!(
                    "エラー: 音声イベント取得に失敗しました: {}",
                    message
                );
                std::thread::sleep(backoff);
                backoff = (backoff * 2).min(Duration::from_secs(30));
            }
        }
    }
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
                (
                    "ping",
                    Value::Num(
                        self.gateway_shared
                            .as_ref()
                            .map(|shared| {
                                shared
                                    .latency_ms
                                    .load(Ordering::SeqCst)
                                    .max(0) as f64
                            })
                            .unwrap_or(0.0),
                    ),
                ),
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
    // 💡 サイドカーが固まっても全体を止めないよう別スレッドで
    // 💡 取得し、短い上限で打ち切る（取得自体は裏で終わる）
    fn refresh_voice_status(&mut self, guild_id: &str) {
        if !self.uses_voice()
            || guild_id.is_empty()
            || !guild_id.chars().all(|ch| ch.is_ascii_digit())
        {
            return;
        }
        // 💡 同じギルドの取得を重ねない（固まった取得の積み上げ防止）
        let inflight = self
            .voice_refreshing
            .entry(guild_id.to_string())
            .or_insert_with(|| Arc::new(AtomicBool::new(false)))
            .clone();
        if inflight.swap(true, Ordering::SeqCst) {
            return;
        }
        let record = obj(vec![
            ("name", text_value("voice_status")),
            ("guild_id", text_value(guild_id)),
            ("channel_id", Value::Null),
            ("args", Value::list(Vec::new())),
            ("options", Value::empty_object()),
        ]);
        let Ok(payload) = to_json(&record) else {
            inflight.store(false, Ordering::SeqCst);
            return;
        };
        let (sender, receiver) =
            std::sync::mpsc::channel::<String>();
        std::thread::spawn(move || {
            let result = JsonParser::parse(&payload)
                .map_err(|message| message)
                .and_then(|record| {
                    voice_sidecar_request(
                        "POST",
                        "/v1/voice",
                        Some(&record),
                        None,
                    )
                });
            if let Ok(data) = result {
                if let Some(status) = data.get("status") {
                    if let Ok(text) = to_json(&status) {
                        let _ = sender.send(text);
                    }
                }
            }
            inflight.store(false, Ordering::SeqCst);
        });
        // 💡 上限を過ぎたら写しのまま進める（heartbeatは別スレッド）
        if let Ok(text) =
            receiver.recv_timeout(Duration::from_millis(1500))
        {
            if let Ok(status) = JsonParser::parse(&text) {
                self.vm.update_voice_status(guild_id, &status);
            }
        }
    }

    // 💡 音声イベント取得スレッドを始める
    // 💡 連番を保持し、再起動時に過去イベントを再送しない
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
        let seq_path = self.voice_seq_path.clone();
        std::thread::spawn(move || {
            voice_event_polling_loop(sender, seq_path);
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
            if name == "__voice_gap__" {
                // 💡 落ちた分があるので全ギルドの音声状態を取り直す
                let mut guild_ids: Vec<String> = self
                    .state
                    .borrow()
                    .guild_cache
                    .keys()
                    .cloned()
                    .collect();
                guild_ids.sort();
                for guild_id in guild_ids {
                    self.refresh_voice_status(&guild_id);
                }
                continue;
            }
            // 💡 処理済みの連番は再送として捨てる
            let seq =
                field(&event, "seq").as_num().unwrap_or(0.0) as i64;
            if seq > 0 {
                if seq <= self.voice_last_seq {
                    continue;
                }
                self.voice_last_seq = seq;
            }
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
        // 💡 自動defer済みならfollowup側へ倒し、二重応答を避ける
        if !interaction.responded && !interaction.deferred {
            let _ = interaction.claim_first_response();
        } else {
            interaction.sync_auto_defer();
        }
        if update && !interaction.responded && !interaction.deferred {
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
            // 💡 「考え中」は編集されて残らない
            interaction.auto_deferred = false;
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
        if interaction.auto_deferred {
            // 💡 自動deferの「考え中」を孤児にしない
            interaction.auto_deferred = false;
            let _ = self.state.borrow().rest.request(
                "DELETE",
                &format!(
                    "/webhooks/{}/{}/messages/@original",
                    self.state.borrow().app_id.clone(),
                    interaction.token
                ),
                None,
            );
        }
        Ok(())
    }

    // 💡 2秒たっても未応答なら自動でdeferする（Python版相当）
    fn start_auto_defer(
        &self,
        id: &str,
        token: &str,
        state: Arc<AtomicU8>,
    ) {
        let rest = self.state.borrow().rest.clone_client();
        let id = id.to_string();
        let token = token.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(
                AUTO_DEFER_SECONDS,
            ));
            // 💡 応答済みなら何もしない
            if state
                .compare_exchange(
                    AUTO_DEFER_PENDING,
                    AUTO_DEFER_IN_FLIGHT,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                )
                .is_err()
            {
                return;
            }
            let callback = obj(vec![
                ("type", Value::Num(5.0)),
                ("data", Value::empty_object()),
            ]);
            let result = rest.request(
                "POST",
                &format!("/interactions/{}/{}/callback", id, token),
                Some(&callback),
            );
            // 💡 失敗時は通常の応答経路に任せる
            // 💡 （既に応答済みの場合もここに来る）
            state.store(
                if result.is_ok() {
                    AUTO_DEFER_DEFERRED
                } else {
                    AUTO_DEFER_DONE
                },
                Ordering::SeqCst,
            );
        });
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
                        let body = message_body(&action, kind == "update")?;
                        let ephemeral =
                            bool_field(&action, "ephemeral");
                        if let Some(interaction) =
                            target.interaction.as_mut()
                        {
                            // 💡 添付付き応答は別経路のため先に
                            // 💡 自動deferと競合しないよう権利を取る
                            if !list_field(
                                &field(&action, "payload"),
                                "attachments",
                            )
                            .is_empty()
                                && !interaction.responded
                                && !interaction.deferred
                            {
                                let _ = interaction
                                    .claim_first_response();
                            }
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
                                    &message_body(&action, false)?,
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
                            .or_else(|| {
                                cached_channel_for_message(&message_id)
                            })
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
                        let body = message_body(&action, true)?;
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
                            // 💡 自動defer済みなら明示deferは成功扱い
                            if !interaction.responded
                                && !interaction.deferred
                            {
                                let _ = interaction
                                    .claim_first_response();
                            }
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
                        // 💡 自動defer済みならモーダルは開けない
                        if let Some(interaction) =
                            target.interaction.as_mut()
                        {
                            if !interaction.responded
                                && !interaction.deferred
                            {
                                let _ = interaction
                                    .claim_first_response();
                            }
                        }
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
            if !per_guild {
                let context = self.base_context(Vec::new());
                let target = Target::none(context.clone());
                let (actions, mut target) =
                    self.run_with_target(target, |vm| {
                        vm.run_schedule(&name, &context)
                    });
                self.execute(actions, &mut target);
                continue;
            }
            // 💡 ギルドごとに分けて実行し、1件のエラーで
            // 💡 残りのギルドや実行済みアクションを止めない
            // 💡 （VM側run_schedule_per_guildは最初のエラーで止まる）
            let mut guilds: Vec<(String, Value)> = self
                .state
                .borrow()
                .guild_cache
                .iter()
                .filter(|(id, _)| {
                    !self.unavailable_guilds.contains(*id)
                })
                .map(|(id, guild)| (id.clone(), guild_record(guild)))
                .collect();
            guilds.sort_by(|a, b| a.0.cmp(&b.0));
            if guilds.is_empty() {
                eprintln!(
                    "警告: schedule {}: 参加中のサーバーがありません。",
                    name
                );
                continue;
            }
            for (guild_id, guild) in guilds {
                let context =
                    self.base_context(vec![("guild", guild)]);
                let mut target = Target::none(context.clone());
                target.guild_id = Some(guild_id);
                let (actions, mut target) =
                    self.run_with_target(target, |vm| {
                        vm.run_schedule(&name, &context)
                    });
                self.execute(actions, &mut target);
            }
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

// 📌 ギルドキャッシュの更新
// 💡 IDで項目を差し替える（なければ末尾へ足す）
fn upsert_by_id(items: &mut Vec<Value>, item: Value) {
    let id = field_text(&item, "id");
    if id.is_empty() {
        return;
    }
    for existing in items.iter_mut() {
        if field_text(existing, "id") == id {
            *existing = item;
            return;
        }
    }
    items.push(item);
}

// 💡 IDで項目を取り除く。取り除けたらtrue
fn remove_by_id(items: &mut Vec<Value>, id: &str) -> bool {
    let before = items.len();
    items.retain(|item| field_text(item, "id") != id);
    items.len() != before
}

// 💡 ギルドのリスト項目（channels/roles/threads等）を更新する
fn update_guild_list(
    guild: &Value,
    key: &str,
    item: &Value,
    remove: bool,
) {
    let mut items = list_field(guild, key);
    if remove {
        remove_by_id(&mut items, &field_text(item, "id"));
    } else {
        upsert_by_id(&mut items, item.clone());
    }
    guild.set(key, Value::list(items));
}

// 💡 メンバーのユーザーID
fn member_user_id(member: &Value) -> String {
    let id = field_text(&field(member, "user"), "id");
    if id.is_empty() {
        field_text(member, "user_id")
    } else {
        id
    }
}

// 💡 メンバーをギルドキャッシュへ取り込む（部分更新は重ねる）
// 💡 新しく増えたらtrue
fn upsert_member(guild: &Value, member: &Value) -> bool {
    let user_id = member_user_id(member);
    if user_id.is_empty() || !member.is_object() {
        return false;
    }
    let mut members = list_field(guild, "members");
    for existing in members.iter() {
        if member_user_id(existing) == user_id {
            // 💡 届いた項目だけ重ね、joined_at等は保つ
            for (key, value) in member.entries() {
                if key == "guild_id" {
                    continue;
                }
                if key == "user" && value.is_object() {
                    // 💡 部分的なユーザー情報で名前等を消さない
                    let current = field(existing, "user");
                    if current.is_object() {
                        for (user_key, user_value) in
                            value.entries()
                        {
                            current.set(&user_key, user_value);
                        }
                        continue;
                    }
                }
                existing.set(&key, value);
            }
            guild.set("members", Value::list(members));
            return false;
        }
    }
    let copied = member.deep_clone();
    copied.remove("guild_id");
    members.push(copied);
    guild.set("members", Value::list(members));
    true
}

// 💡 メンバーをギルドキャッシュから取り除く。取り除けたらtrue
fn remove_member(guild: &Value, user_id: &str) -> bool {
    let mut members = list_field(guild, "members");
    let before = members.len();
    members.retain(|member| member_user_id(member) != user_id);
    let removed = members.len() != before;
    if removed {
        guild.set("members", Value::list(members));
    }
    removed
}

// 💡 member_countを増減する（分かっている場合だけ）
fn adjust_member_count(guild: &Value, delta: f64) {
    if let Some(count) = field(guild, "member_count").as_num() {
        guild.set(
            "member_count",
            Value::Num((count + delta).max(0.0)),
        );
    }
}

// 💡 GUILD_DELETEが一時障害かどうか
fn guild_delete_unavailable(data: &Value) -> bool {
    bool_field(data, "unavailable")
}

// 💡 ユーザーのアバターURL（未設定は既定アバター）
fn avatar_url(user: &Value) -> String {
    let id = field_text(user, "id");
    let avatar = field_text(user, "avatar");
    if !id.is_empty() && !avatar.is_empty() {
        let ext = if avatar.starts_with("a_") {
            "gif"
        } else {
            "png"
        };
        return format!(
            "https://cdn.discordapp.com/avatars/{}/{}.{}?size=512",
            id, avatar, ext
        );
    }
    let index = id.parse::<u64>().map(|v| (v >> 22) % 6).unwrap_or(0);
    format!(
        "https://cdn.discordapp.com/embed/avatars/{}.png",
        index
    )
}

// 💡 メッセージ用コンテキストメニューの対象（投稿者込みの実形）
// 💡 resolved.messages は guild_id / channel_id / member を
// 💡 持たないことがあるため、interaction側の値で補う
fn context_message_target(
    resolved: &Value,
    target_id: &str,
    guild_id: &str,
    channel_id: &str,
    guild: &Value,
) -> Value {
    let message = field(&field(resolved, "messages"), target_id);
    if !message.is_object() {
        return obj(vec![("id", text_value(target_id))]);
    }
    let raw = message.deep_clone();
    if field_text(&raw, "guild_id").is_empty()
        && !guild_id.is_empty()
    {
        raw.set("guild_id", text_value(guild_id));
    }
    if field_text(&raw, "channel_id").is_empty()
        && !channel_id.is_empty()
    {
        raw.set("channel_id", text_value(channel_id));
    }
    // 💡 投稿者メンバー情報は resolved.members に入ることがある
    if !field(&raw, "member").is_object() {
        let author_id = field_text(&field(&raw, "author"), "id");
        let member = field(&field(resolved, "members"), &author_id);
        if member.is_object() {
            raw.set("member", member);
        }
    }
    message_record_in(&raw, guild)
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
            ("avatar_url", text_value(&avatar_url(user))),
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
                    state.known_guilds.insert(id.clone());
                    // 💡 一時障害中のギルドは利用不可として覚える
                    if bool_field(&guild, "unavailable") {
                        self.unavailable_guilds.insert(id);
                    }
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
        // 💡 コマンド全体登録はプロセスに1回だけ行う
        // 💡 （再接続のたびに登録し直さない。失敗時は次回に再試行）
        if !self.commands_registered {
            let mut all_ok = true;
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
                    all_ok = false;
                    eprintln!(
                        "エラー: コマンド登録に失敗しました: {}",
                        message
                    )
                }
            }
            self.registered_guilds = guild_commands
                .iter()
                .map(|(guild_id, _)| guild_id.clone())
                .collect();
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
                    Err(message) => {
                        all_ok = false;
                        eprintln!(
                            "エラー: サーバー {} へのコマンド登録に\
                             失敗しました: {}",
                            guild_id, message
                        )
                    }
                }
            }
            self.commands_registered = all_ok;
        }
        self.start_voice_event_polling();
        // 💡 定時実行の初期化もプロセスに1回だけ行う
        // 💡 （再接続で次回時刻を戻したり二重化させたりしない）
        if !self.schedules_initialized {
            self.schedules_initialized = true;
            self.init_schedules();
        }
        // 💡 再起動前に残っていたリマインダーも仕掛け直す
        let context = self.base_context(Vec::new());
        let target = Target::none(context);
        self.arm_reminders(&target);
        // 💡 --watch の監視開始（単体バイナリ側が実装する）
        watch_ready(self);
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
                    // 💡 所属ギルドを付けて覚える（改名・削除の追跡用）
                    let copied = channel.deep_clone();
                    if field_text(&copied, "guild_id").is_empty() {
                        copied.set(
                            "guild_id",
                            text_value(&guild_id_early),
                        );
                    }
                    state.channel_cache.insert(channel_id, copied);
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
            // 💡 再接続時のGUILD_CREATEは音声状態の正本です。切断中に
            // 💡 退出した人の古い状態を残さず、ギルド分を入れ替えます
            // 💡 （残すと空のVCが入室中に見え、逆に人数判定もずれます）
            if !guild_id_early.is_empty() {
                let prefix = format!("{}:", guild_id_early);
                state
                    .voice_states
                    .retain(|key, _| !key.starts_with(&prefix));
            }
            for voice in list_field(data, "voice_states") {
                let user_id = field_text(&voice, "user_id");
                if !user_id.is_empty()
                    && !field_text(&voice, "channel_id").is_empty()
                {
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
        // 💡 届いた時点で一時障害は解けている
        self.unavailable_guilds.remove(&guild_id);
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
        self.request_member_chunk(data);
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

    // 💡 メンバーが足りなければchunk要求（op 8）で補う
    // 💡 guild_members intentがある場合だけ、接続ごとに1回
    fn request_member_chunk(&mut self, data: &Value) {
        let guild_id = field_text(data, "id");
        if guild_id.is_empty()
            || self.chunk_requested.contains(&guild_id)
            || intents_bits(&self.vm.ir) & (1 << 1) == 0
        {
            return;
        }
        let member_count =
            field(data, "member_count").as_num().unwrap_or(0.0);
        let cached = list_field(data, "members").len() as f64;
        if member_count <= cached {
            return;
        }
        let Some(sender) = self.gateway_tx.clone() else {
            return;
        };
        let payload = obj(vec![
            ("op", Value::Num(8.0)),
            (
                "d",
                obj(vec![
                    ("guild_id", text_value(&guild_id)),
                    ("query", text_value("")),
                    ("limit", Value::Num(0.0)),
                    ("presences", Value::Bool(false)),
                    ("nonce", text_value(&guild_id)),
                ]),
            ),
        ]);
        if sender
            .send(canonical_json_text(&payload))
            .is_ok()
        {
            self.chunk_requested.insert(guild_id);
        }
    }

    // 💡 chunkで届いたメンバーをキャッシュへ取り込む
    fn on_members_chunk(&mut self, data: &Value) {
        let guild_id = field_text(data, "guild_id");
        if guild_id.is_empty() {
            return;
        }
        let guild = self
            .state
            .borrow()
            .guild_cache
            .get(&guild_id)
            .cloned();
        if let Some(guild) = guild {
            for member in list_field(data, "members") {
                upsert_member(&guild, &member);
            }
            if let Some(count) =
                field(data, "member_count").as_num()
            {
                guild.set("member_count", Value::Num(count));
            }
        }
        // 💡 Bot自身のロールも取り込む
        let user_id = self.state.borrow().user_id.clone();
        if !user_id.is_empty() {
            for member in list_field(data, "members") {
                if member_user_id(&member) == user_id {
                    self.bot_roles.insert(
                        guild_id.clone(),
                        list_field(&member, "roles")
                            .iter()
                            .map(|role| to_text(role))
                            .collect(),
                    );
                }
            }
        }
    }

    // 💡 汎用イベントの前にキャッシュへ反映する
    // 💡 （メンバー増減・ロール変更・チャンネル改名など）
    fn update_cache_for_event(&mut self, event: &str, data: &Value) {
        let guild_id = {
            let id = field_text(data, "guild_id");
            if id.is_empty() && event == "GUILD_UPDATE" {
                field_text(data, "id")
            } else {
                id
            }
        };
        if guild_id.is_empty() {
            return;
        }
        let guild = self
            .state
            .borrow()
            .guild_cache
            .get(&guild_id)
            .cloned();
        match event {
            "GUILD_MEMBER_ADD" => {
                if let Some(guild) = &guild {
                    if upsert_member(guild, data) {
                        adjust_member_count(guild, 1.0);
                    }
                }
            }
            "GUILD_MEMBER_REMOVE" => {
                if let Some(guild) = &guild {
                    let user_id =
                        field_text(&field(data, "user"), "id");
                    if remove_member(guild, &user_id) {
                        adjust_member_count(guild, -1.0);
                    }
                }
            }
            "GUILD_MEMBER_UPDATE" => {
                if let Some(guild) = &guild {
                    upsert_member(guild, data);
                }
            }
            "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE" => {
                if let Some(guild) = &guild {
                    update_guild_list(
                        guild,
                        "roles",
                        &field(data, "role"),
                        false,
                    );
                }
            }
            "GUILD_ROLE_DELETE" => {
                if let Some(guild) = &guild {
                    let role_id = field_text(data, "role_id");
                    update_guild_list(
                        guild,
                        "roles",
                        &obj(vec![("id", text_value(&role_id))]),
                        true,
                    );
                    // 💡 メンバー側のロール参照も外す
                    for member in list_field(guild, "members") {
                        let roles: Vec<Value> =
                            list_field(&member, "roles")
                                .into_iter()
                                .filter(|role| {
                                    to_text(role) != role_id
                                })
                                .collect();
                        member.set("roles", Value::list(roles));
                    }
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE"
            | "CHANNEL_DELETE" => {
                let channel_id = field_text(data, "id");
                // 💡 改名・削除で古い名前の解決先を残さない
                {
                    let mut state = self.state.borrow_mut();
                    state.channels_by_name.retain(|_, id| {
                        id != &channel_id
                    });
                    if event != "CHANNEL_DELETE" {
                        let name = field_text(data, "name");
                        if !name.is_empty()
                            && is_id(&channel_id)
                        {
                            state.channels_by_name.insert(
                                name,
                                channel_id.clone(),
                            );
                        }
                    }
                }
                if let Some(guild) = &guild {
                    update_guild_list(
                        guild,
                        "channels",
                        data,
                        event == "CHANNEL_DELETE",
                    );
                }
            }
            "THREAD_CREATE" | "THREAD_UPDATE"
            | "THREAD_DELETE" => {
                if let Some(guild) = &guild {
                    update_guild_list(
                        guild,
                        "threads",
                        data,
                        event == "THREAD_DELETE",
                    );
                }
            }
            "GUILD_UPDATE" => {
                if let Some(guild) = &guild {
                    // 💡 channels/members等は届かないので保つ
                    for (key, value) in data.entries() {
                        if !matches!(
                            key.as_str(),
                            "channels"
                                | "members"
                                | "roles"
                                | "threads"
                                | "voice_states"
                                | "presences"
                        ) {
                            guild.set(&key, value);
                        }
                    }
                }
            }
            "GUILD_EMOJIS_UPDATE" => {
                if let Some(guild) = &guild {
                    guild.set(
                        "emojis",
                        field(data, "emojis"),
                    );
                }
            }
            "GUILD_STICKERS_UPDATE" => {
                if let Some(guild) = &guild {
                    guild.set(
                        "stickers",
                        field(data, "stickers"),
                    );
                }
            }
            "PRESENCE_UPDATE" => {
                if let Some(guild) = &guild {
                    // 💡 ユーザー情報とロールだけ重ねる
                    let member = obj(vec![
                        ("user", field(data, "user")),
                        ("roles", field(data, "roles")),
                    ]);
                    if field(&member, "roles").is_list() {
                        upsert_member(guild, &member);
                    }
                }
            }
            _ => {}
        }
    }

    // 💡 本当に退出したギルドのキャッシュを掃除する
    fn cleanup_guild_cache(&mut self, guild_id: &str) {
        {
            let mut state = self.state.borrow_mut();
            let ids: Vec<String> = state
                .channel_cache
                .iter()
                .filter(|(_, channel)| {
                    field_text(channel, "guild_id") == guild_id
                })
                .map(|(id, _)| id.clone())
                .collect();
            for id in &ids {
                state.channel_cache.remove(id);
            }
            state
                .channels_by_name
                .retain(|_, id| !ids.contains(id));
            let prefix = format!("{}:", guild_id);
            state
                .voice_states
                .retain(|key, _| !key.starts_with(&prefix));
        }
        self.guild_roles.remove(guild_id);
        self.bot_roles.remove(guild_id);
        self.unavailable_guilds.remove(guild_id);
        self.chunk_requested.remove(guild_id);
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
        // 💡 届いたメンバー情報（ロール・ニックネーム）を覚える
        {
            let guild_id = field_text(data, "guild_id");
            let member = field(data, "member");
            if !guild_id.is_empty() && member.is_object() {
                let guild = self
                    .state
                    .borrow()
                    .guild_cache
                    .get(&guild_id)
                    .cloned();
                if let Some(guild) = guild {
                    let merged = member.deep_clone();
                    merged.set("user", author.clone());
                    upsert_member(&guild, &merged);
                }
            }
        }
        // 💡 Bot自身・他Botの投稿も削除・編集ログで投稿者を引けるよう
        // 💡 ハンドラを止める前に覚える（再起動直後やWebhook経由の
        // 💡 投稿が「名前不明」になる穴を塞ぐ）
        cache_message_raw(data);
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
            Some(channel_id.clone())
        };
        target.guild_id = if guild_id.is_empty() {
            None
        } else {
            Some(guild_id.clone())
        };
        // 💡 受信直後に始めた自動deferを引き継ぐ
        // 💡 （前のイベント処理で待たされても期限に間に合わせる）
        let auto_defer_state = match self.next_auto_defer.take() {
            Some(state) => state,
            None => {
                let state =
                    Arc::new(AtomicU8::new(AUTO_DEFER_PENDING));
                if matches!(interaction_type, 2 | 3 | 5) {
                    self.start_auto_defer(
                        &field_text(data, "id"),
                        &field_text(data, "token"),
                        state.clone(),
                    );
                }
                state
            }
        };
        target.interaction = Some(Interaction {
            id: field_text(data, "id"),
            token: field_text(data, "token"),
            responded: false,
            deferred: false,
            auto_deferred: false,
            auto_defer_state,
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
                        context_message_target(
                            &resolved,
                            &target_id,
                            &guild_id,
                            &channel_id,
                            &guild_raw,
                        )
                    };
                    context.set("target", target_value.clone());
                    if data_type == 3 {
                        context.set("message", target_value);
                    }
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
        // 💡 処理が終わったら自動deferは取り消す
        // 💡 （「考え中」だけが残る形にしない）
        if let Some(interaction) = &target.interaction {
            interaction.cancel_auto_defer();
        }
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
                    // 💡 type等を含む完全なチャンネルレコードを返す
                    channel_record(&channel)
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
// 💡 送受信とheartbeatは専用スレッドが担い、REST・http・音声
// 💡 サイドカーの遅延でheartbeatが止まらないようにする
struct Session {
    id: Option<String>,
    resume_url: Option<String>,
    // 💡 resume用連番。本体が処理を終えたイベントだけで進める
    // 💡 （受信しただけの分まで進めると、切断時にキューへ残った
    // 💡 未処理イベントが再送されず、キャッシュがずれたままになる）
    processed_sequence: Option<i64>,
    // 💡 この接続でREADY/RESUMEDまで届いたか（backoffのリセット用）
    established: bool,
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

// 💡 再接続の待ち時間と次回の待ち時間
// 💡 接続が成立していたら1秒へ戻し、失敗が続くほど延ばす
fn reconnect_delay(
    current: Duration,
    established: bool,
) -> (Duration, Duration) {
    let delay = if established {
        Duration::from_secs(1)
    } else {
        current
    };
    let next = (delay * 2).min(Duration::from_secs(30));
    (delay, next)
}

// 🔐 認証の不備など、再接続しても直らないRESTエラーか
fn fatal_rest_error(message: &str) -> bool {
    message.contains(" 401）") || message.contains(" 403）")
}

// 💡 Gateway受信スレッドから本体への連絡
enum GatewayInbound {
    Text(String),
    Closed(u16),
    Failed(String),
}

// 💡 Gatewayスレッドと本体の共有状態
struct GatewayShared {
    // 💡 最後に受けた連番（-1は未受信）。heartbeat専用で、
    // 💡 resume用連番（Session::processed_sequence）とは分ける
    received_sequence: AtomicI64,
    stop: AtomicBool,
    // 💡 heartbeat送信からACKまでの実測ミリ秒（-1は未計測）
    latency_ms: AtomicI64,
}

// 💡 処理済み連番を進める（処理を終えたパケットの連番だけ渡す）
// 💡 後退はさせない（再送の重なりでresume地点を戻さないため）
fn advance_processed_sequence(
    processed: Option<i64>,
    packet_sequence: Option<i64>,
) -> Option<i64> {
    match (processed, packet_sequence) {
        (Some(current), Some(next)) => Some(current.max(next)),
        (None, Some(next)) => Some(next),
        (current, None) => current,
    }
}

// 🔐 resumeできない切断コードか（4007: 連番不正、4009: 失効）
// 💡 この場合はセッションを捨ててidentifyからやり直す
fn session_invalidated_by_close(code: u16) -> bool {
    matches!(code, 4007 | 4009)
}

// 💡 heartbeat ACKでレイテンシを記録する（送信時刻が無ければ何もしない）
fn record_gateway_latency(
    shared: &GatewayShared,
    sent_at: Option<Instant>,
) -> Option<i64> {
    let sent_at = sent_at?;
    let millis = sent_at.elapsed().as_millis() as i64;
    shared.latency_ms.store(millis, Ordering::SeqCst);
    Some(millis)
}

// 💡 heartbeatの本文（受信済み連番付き。resume用とは別物）
fn heartbeat_payload(shared: &GatewayShared) -> String {
    let sequence =
        shared.received_sequence.load(Ordering::SeqCst);
    if sequence < 0 {
        "{\"op\":1,\"d\":null}".to_string()
    } else {
        format!("{{\"op\":1,\"d\":{}}}", sequence)
    }
}

// 💡 resume前提で接続を閉じる（コード4000）
fn close_for_resume(
    socket: &mut tungstenite::WebSocket<
        tungstenite::stream::MaybeTlsStream<std::net::TcpStream>,
    >,
) {
    let _ = socket.close(Some(tungstenite::protocol::CloseFrame {
        code: tungstenite::protocol::frame::coding::CloseCode::Library(4000),
        reason: "再接続します".into(),
    }));
}

// 💡 Gateway送受信とheartbeatの本体（専用スレッド）
// 💡 本体がREST等で固まっていてもheartbeatとack処理は進む
fn gateway_io_loop(
    mut socket: tungstenite::WebSocket<
        tungstenite::stream::MaybeTlsStream<std::net::TcpStream>,
    >,
    outbound_rx: std::sync::mpsc::Receiver<String>,
    inbound_tx: std::sync::mpsc::Sender<GatewayInbound>,
    shared: Arc<GatewayShared>,
) {
    let mut heartbeat_interval: Option<Duration> = None;
    let mut next_heartbeat = Instant::now();
    let mut heartbeat_acked = true;
    // 💡 heartbeat送信時刻（ACKまでのレイテンシ計測用）
    let mut heartbeat_sent_at: Option<Instant> = None;
    // 💡 レイテンシのログ公開は1分に1回まで（監視・ベンチマーク用）
    let mut latency_logged_at: Option<Instant> = None;
    while !shared.stop.load(Ordering::SeqCst) {
        // 💡 本体からの送信要求（identify・presence・chunk等）を流す
        loop {
            match outbound_rx.try_recv() {
                Ok(payload) => {
                    if let Err(error) = socket.send(
                        tungstenite::Message::Text(payload.into()),
                    ) {
                        let _ = inbound_tx.send(
                            GatewayInbound::Failed(format!(
                                "Gatewayへ送信できません: {}",
                                error
                            )),
                        );
                        return;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    break;
                }
                Err(
                    std::sync::mpsc::TryRecvError::Disconnected,
                ) => {
                    close_for_resume(&mut socket);
                    return;
                }
            }
        }
        if let Some(interval) = heartbeat_interval {
            if Instant::now() >= next_heartbeat {
                if !heartbeat_acked {
                    // 💡 ackが無い接続は切ってresumeする
                    close_for_resume(&mut socket);
                    let _ = inbound_tx.send(GatewayInbound::Failed(
                        "heartbeatのackがありませんでした。"
                            .to_string(),
                    ));
                    return;
                }
                if let Err(error) = socket.send(
                    tungstenite::Message::Text(
                        heartbeat_payload(&shared).into(),
                    ),
                ) {
                    let _ = inbound_tx.send(
                        GatewayInbound::Failed(format!(
                            "heartbeatを送れません: {}",
                            error
                        )),
                    );
                    return;
                }
                heartbeat_acked = false;
                heartbeat_sent_at = Some(Instant::now());
                next_heartbeat = Instant::now() + interval;
            }
        }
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
                let _ =
                    inbound_tx.send(GatewayInbound::Closed(0));
                return;
            }
            Err(error) => {
                let _ = inbound_tx.send(GatewayInbound::Failed(
                    format!(
                        "Gatewayの読み取りに失敗しました: {}",
                        error
                    ),
                ));
                return;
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
                let _ =
                    inbound_tx.send(GatewayInbound::Closed(code));
                return;
            }
            tungstenite::Message::Text(text) => {
                // 💡 受信済み連番・ack・間隔はこのスレッドで即座に
                // 💡 反映する（heartbeat用。resume用連番は本体が
                // 💡 処理を終えた時点でだけ進める）
                let mut forward = true;
                if let Ok(packet) =
                    serde_json::from_str::<serde_json::Value>(&text)
                {
                    if let Some(seq) =
                        packet.get("s").and_then(|s| s.as_i64())
                    {
                        shared
                            .received_sequence
                            .store(seq, Ordering::SeqCst);
                    }
                    match packet
                        .get("op")
                        .and_then(|op| op.as_i64())
                    {
                        // 💡 HELLO: heartbeatを開始する
                        Some(10) => {
                            let interval_ms = packet
                                .get("d")
                                .and_then(|data| {
                                    data.get("heartbeat_interval")
                                })
                                .and_then(|value| value.as_f64())
                                .unwrap_or(40000.0);
                            let interval = Duration::from_millis(
                                (interval_ms as u64).max(1000),
                            );
                            heartbeat_interval = Some(interval);
                            heartbeat_acked = true;
                            // 💡 初回は間隔内のばらつきを持たせる
                            let jitter = std::time::SystemTime::now()
                                .duration_since(
                                    std::time::UNIX_EPOCH,
                                )
                                .map(|elapsed| {
                                    elapsed.subsec_nanos() % 1000
                                })
                                .unwrap_or(0);
                            next_heartbeat = Instant::now()
                                + interval * jitter / 1000;
                        }
                        // 💡 heartbeat要求にはすぐ応える
                        Some(1) => {
                            forward = false;
                            if socket
                                .send(tungstenite::Message::Text(
                                    heartbeat_payload(&shared)
                                        .into(),
                                ))
                                .is_ok()
                            {
                                heartbeat_acked = false;
                                heartbeat_sent_at =
                                    Some(Instant::now());
                                if let Some(interval) =
                                    heartbeat_interval
                                {
                                    next_heartbeat =
                                        Instant::now() + interval;
                                }
                            }
                        }
                        // 💡 heartbeatのack
                        Some(11) => {
                            forward = false;
                            heartbeat_acked = true;
                            if let Some(millis) =
                                record_gateway_latency(
                                    &shared,
                                    heartbeat_sent_at.take(),
                                )
                            {
                                let due = latency_logged_at
                                    .map(|at| {
                                        at.elapsed()
                                            >= Duration::from_secs(60)
                                    })
                                    .unwrap_or(true);
                                if due {
                                    latency_logged_at =
                                        Some(Instant::now());
                                    eprintln!(
                                        "Gatewayレイテンシ: {}ms",
                                        millis
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if forward
                    && inbound_tx
                        .send(GatewayInbound::Text(text.to_string()))
                        .is_err()
                {
                    close_for_resume(&mut socket);
                    return;
                }
            }
            _ => {}
        }
    }
    close_for_resume(&mut socket);
}

// 💡 identify／resumeの本文を作る
fn identify_payload(
    bot: &Bot,
    token: &str,
    session: &Session,
) -> Value {
    // 💡 resumeは処理済み連番から（未処理分は再送してもらう）
    if let (Some(id), Some(seq)) =
        (&session.id, session.processed_sequence)
    {
        return obj(vec![
            ("op", Value::Num(6.0)),
            (
                "d",
                obj(vec![
                    ("token", text_value(token)),
                    ("session_id", text_value(id)),
                    ("seq", Value::Num(seq as f64)),
                ]),
            ),
        ]);
    }
    let bot_decl = field(&bot.vm.ir, "bot");
    let status = field_text(&bot_decl, "presence_status");
    let activity_text = field_text(&bot_decl, "presence_text");
    let activity_kind = field_text(&bot_decl, "presence_activity");
    let activity_type = match activity_kind.as_str() {
        "streaming" => 1,
        "listening" => 2,
        "watching" => 3,
        "competing" => 5,
        _ => 0,
    };
    let activities = if activity_text.is_empty() {
        Value::list(Vec::new())
    } else {
        Value::list(vec![obj(vec![
            ("name", text_value(&activity_text)),
            ("type", Value::Num(activity_type as f64)),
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
                        intents_bits(&bot.vm.ir) as f64,
                    ),
                ),
                (
                    "properties",
                    obj(vec![
                        (
                            "os",
                            text_value(std::env::consts::OS),
                        ),
                        ("browser", text_value("sabalang-rust")),
                        ("device", text_value("sabalang-rust")),
                    ]),
                ),
                (
                    "presence",
                    obj(vec![
                        (
                            "status",
                            text_value(if status.is_empty() {
                                "online"
                            } else {
                                &status
                            }),
                        ),
                        ("activities", activities),
                        ("afk", Value::Bool(false)),
                    ]),
                ),
            ]),
        ),
    ])
}

// 💡 1接続分のGateway処理。戻り値は再接続してよいか
// 💡 一時的な失敗では終了せず、再接続側へ倒す
fn gateway_once(
    bot: &mut Bot,
    token: &str,
    session: &mut Session,
) -> Result<bool, String> {
    session.established = false;
    bot.chunk_requested.clear();
    let base_url = match &session.resume_url {
        Some(url) if session.id.is_some() => url.clone(),
        _ => {
            let gateway = match bot
                .state
                .borrow()
                .rest
                .request("GET", "/gateway/bot", None)
            {
                Ok(gateway) => gateway,
                Err(message) if fatal_rest_error(&message) => {
                    return Err(message);
                }
                Err(message) => {
                    eprintln!("エラー: {}", message);
                    return Ok(true);
                }
            };
            field_text(&gateway, "url")
        }
    };
    if !valid_gateway_url(&base_url) {
        return Err(format!(
            "Gatewayの接続先が想定と違います: {}",
            base_url
        ));
    }
    let url = format!("{}/?v=10&encoding=json", base_url);
    let (mut socket, _response) = match tungstenite::connect(&url) {
        Ok(connected) => connected,
        Err(error) => {
            eprintln!(
                "エラー: Gatewayへ接続できません: {}",
                error
            );
            return Ok(true);
        }
    };
    // 💡 読み取りは短く区切り、送信要求とheartbeatを回す
    match socket.get_mut() {
        tungstenite::stream::MaybeTlsStream::Plain(stream) => {
            let _ = stream
                .set_read_timeout(Some(Duration::from_millis(50)));
            let _ = stream
                .set_write_timeout(Some(Duration::from_secs(5)));
        }
        tungstenite::stream::MaybeTlsStream::Rustls(stream) => {
            let _ = stream
                .get_ref()
                .set_read_timeout(Some(Duration::from_millis(50)));
            let _ = stream
                .get_ref()
                .set_write_timeout(Some(Duration::from_secs(5)));
        }
        _ => {}
    }
    let (outbound_tx, outbound_rx) =
        std::sync::mpsc::channel::<String>();
    let (inbound_tx, inbound_rx) =
        std::sync::mpsc::channel::<GatewayInbound>();
    bot.state.borrow_mut().presence_tx =
        Some(outbound_tx.clone());
    bot.gateway_tx = Some(outbound_tx.clone());
    let shared = Arc::new(GatewayShared {
        // 💡 heartbeat用の受信済み連番は処理済み地点から始める
        received_sequence: AtomicI64::new(
            session.processed_sequence.unwrap_or(-1),
        ),
        stop: AtomicBool::new(false),
        latency_ms: AtomicI64::new(-1),
    });
    bot.gateway_shared = Some(shared.clone());
    let io_shared = shared.clone();
    let io_thread = std::thread::spawn(move || {
        gateway_io_loop(socket, outbound_rx, inbound_tx, io_shared);
    });
    let result: Result<bool, String> = 'connection: loop {
        // 💡 定時実行とリマインダーは接続中も回す
        bot.fire_schedules();
        bot.fire_reminders();
        bot.drain_voice_events();
        watch_tick(bot);
        let inbound = match inbound_rx
            .recv_timeout(Duration::from_millis(200))
        {
            Ok(inbound) => inbound,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                continue;
            }
            Err(
                std::sync::mpsc::RecvTimeoutError::Disconnected,
            ) => {
                break Ok(true);
            }
        };
        let text = match inbound {
            GatewayInbound::Text(text) => text,
            GatewayInbound::Failed(message) => {
                eprintln!("エラー: {}", message);
                break Ok(true);
            }
            GatewayInbound::Closed(code) => {
                // 🔐 認証・intentの不備は再接続しても直らない
                if matches!(
                    code,
                    4004 | 4010 | 4011 | 4012 | 4013 | 4014
                ) {
                    break Err(format!(
                        "Gatewayが接続を拒否しました（コード {}）。\
                         トークンとintentの設定を確認してください。",
                        code
                    ));
                }
                if session_invalidated_by_close(code) {
                    session.id = None;
                    session.processed_sequence = None;
                    session.resume_url = None;
                }
                break Ok(true);
            }
        };
        let parsed: serde_json::Value =
            match serde_json::from_str(&text) {
                Ok(parsed) => parsed,
                Err(_) => continue,
            };
        let packet = from_serde(&parsed);
        let op =
            field(&packet, "op").as_num().unwrap_or(-1.0) as i64;
        // 💡 連番はまだ進めない（処理を終えてから進める）
        let packet_sequence =
            field(&packet, "s").as_num().map(|seq| seq as i64);
        let data = field(&packet, "d");
        match op {
            // 💡 HELLO: identify/resumeを送る
            // 💡 （heartbeatは受信スレッドが既に回している）
            10 => {
                let payload = identify_payload(bot, token, session);
                if outbound_tx
                    .send(canonical_json_text(&payload))
                    .is_err()
                {
                    break Ok(true);
                }
            }
            // 💡 再接続要求（このパケット自体は処理済みにする。
            // 💡 後ろにキュー済みの未処理分は破棄され、resumeで
            // 💡 再送されるので二重処理にはならない）
            7 => {
                session.processed_sequence =
                    advance_processed_sequence(
                        session.processed_sequence,
                        packet_sequence,
                    );
                break Ok(true);
            }
            // 💡 無効なセッション
            9 => {
                if !data.truthy() {
                    // 💡 resume不可。捨ててidentifyからやり直す
                    // 💡 （READY後のGUILD_CREATEでキャッシュ再構築）
                    session.id = None;
                    session.processed_sequence = None;
                    session.resume_url = None;
                    shared
                        .received_sequence
                        .store(-1, Ordering::SeqCst);
                } else {
                    // 💡 resume可。未処理分は再送してもらう
                    session.processed_sequence =
                        advance_processed_sequence(
                            session.processed_sequence,
                            packet_sequence,
                        );
                }
                break Ok(true);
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
                        // 💡 新セッションの連番は前セッションと
                        // 💡 混ぜない（処理後にこのパケット分へ進む）
                        session.processed_sequence = None;
                        let resume_url = field_text(
                            &data,
                            "resume_gateway_url",
                        );
                        if valid_gateway_url(&resume_url) {
                            session.resume_url = Some(resume_url);
                        }
                        session.established = true;
                        println!("Discordへ接続しました。");
                        bot.on_ready(&data);
                    }
                    "RESUMED" => {
                        session.established = true;
                        println!("Discordへ再接続しました。");
                    }
                    "GUILD_CREATE" => {
                        bot.on_guild_create(&data);
                    }
                    "GUILD_MEMBERS_CHUNK" => {
                        bot.on_members_chunk(&data);
                    }
                    "GUILD_DELETE" => {
                        let guild_id = field_text(&data, "id");
                        if guild_delete_unavailable(&data) {
                            // 💡 一時障害では退出として扱わない
                            // 💡 （キャッシュもguild_leaveも保つ）
                            bot.unavailable_guilds
                                .insert(guild_id.clone());
                            eprintln!(
                                "警告: サーバー {} が一時的に\
                                 利用できません。",
                                guild_id
                            );
                        } else {
                            bot.cleanup_guild_cache(&guild_id);
                            bot.on_generic_event(&event, &data);
                        }
                    }
                    "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE"
                    | "GUILD_ROLE_DELETE" => {
                        bot.update_cache_for_event(&event, &data);
                        bot.on_guild_role(&event, &data);
                        bot.on_generic_event(&event, &data);
                    }
                    "GUILD_MEMBER_UPDATE" => {
                        // 💡 before（変更前ロール等）を取るため、メンバー
                        // 💡 キャッシュを書き換える前にハンドラへ渡します
                        bot.on_generic_event(&event, &data);
                        bot.update_cache_for_event(&event, &data);
                        bot.on_guild_member_update(&data);
                    }
                    "GUILD_MEMBER_ADD" | "GUILD_MEMBER_REMOVE"
                    | "CHANNEL_CREATE" | "CHANNEL_UPDATE"
                    | "CHANNEL_DELETE" | "THREAD_CREATE"
                    | "THREAD_UPDATE" | "THREAD_DELETE" => {
                        bot.update_cache_for_event(&event, &data);
                        bot.on_generic_event(&event, &data);
                    }
                    "GUILD_UPDATE" | "GUILD_EMOJIS_UPDATE"
                    | "GUILD_STICKERS_UPDATE"
                    | "PRESENCE_UPDATE" => {
                        bot.update_cache_for_event(&event, &data);
                    }
                    "MESSAGE_CREATE" => {
                        bot.on_message(&data);
                    }
                    "INTERACTION_CREATE" => {
                        // 💡 応答期限は受信時点から数えるため、
                        // 💡 処理開始前に自動deferを仕掛ける
                        let kind = field(&data, "type")
                            .as_num()
                            .unwrap_or(0.0) as i64;
                        if matches!(kind, 2 | 3 | 5) {
                            let state = Arc::new(AtomicU8::new(
                                AUTO_DEFER_PENDING,
                            ));
                            bot.start_auto_defer(
                                &field_text(&data, "id"),
                                &field_text(&data, "token"),
                                state.clone(),
                            );
                            bot.next_auto_defer = Some(state);
                        }
                        bot.on_interaction(&data);
                    }
                    "MESSAGE_UPDATE" | "MESSAGE_DELETE"
                    | "MESSAGE_DELETE_BULK"
                    | "VOICE_STATE_UPDATE" | "INVITE_CREATE"
                    | "INVITE_DELETE" | "MESSAGE_REACTION_ADD"
                    | "MESSAGE_REACTION_REMOVE" => {
                        bot.on_generic_event(&event, &data);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        // 💡 処理を終えたこのパケットの分だけresume用連番を進める
        // 💡 （処理中に受信スレッドが受けた分はまだ未処理なので
        // 💡 含めない。切断すればresumeで再送される）
        session.processed_sequence = advance_processed_sequence(
            session.processed_sequence,
            packet_sequence,
        );
        continue 'connection;
    };
    // 💡 受信スレッドを止めてから戻る（送信口も外す）
    shared.stop.store(true, Ordering::SeqCst);
    bot.state.borrow_mut().presence_tx = None;
    bot.gateway_tx = None;
    drop(outbound_tx);
    let _ = io_thread.join();
    // 💡 キューへ残った未処理イベントはここで破棄する。処理済み
    // 💡 連番を進めていないので、resume時に再送されて処理される
    // 💡 （破棄した分を処理していないため二重処理にもならない。
    // 💡 resume不可の場合はidentify後のGUILD_CREATEで音声状態を
    // 💡 入れ替えて再構築する）
    drop(inbound_rx);
    result
}

// 📌 入口
// 💡 単体バイナリ（standalone）側が入口を持つ場合は止める
#[cfg(not(feature = "standalone"))]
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
    run_ir_text(&ir_text, dry_run);
}

// 💡 --watch の受け口（単体バイナリ以外では何もしない）
#[cfg(not(feature = "standalone"))]
fn watch_tick(_bot: &mut Bot) {}

#[cfg(not(feature = "standalone"))]
fn watch_ready(_bot: &mut Bot) {}

// 📌 IR文字列の実行（dry-run／実接続）
// 💡 単体バイナリが .saba をコンパイルした結果もここへ渡す
fn run_ir_text(ir_text: &str, dry_run: bool) {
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
        store_path.clone(),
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
    // 💡 音声イベント連番の保存先（明示指定がなければ
    // 💡 保存先ファイルの隣に置く。どちらもなければ保持しない）
    let voice_seq_path = env::var_os("SABA_VOICE_SEQ_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            store_path.as_ref().map(|path| {
                let mut name = path
                    .file_name()
                    .map(|name| name.to_os_string())
                    .unwrap_or_default();
                name.push(".voice-seq");
                path.with_file_name(name)
            })
        });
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
        commands_registered: false,
        registered_guilds: Vec::new(),
        schedules_initialized: false,
        unavailable_guilds: std::collections::HashSet::new(),
        chunk_requested: std::collections::HashSet::new(),
        gateway_tx: None,
        gateway_shared: None,
        voice_refreshing: HashMap::new(),
        voice_last_seq: 0,
        voice_seq_path,
        next_auto_defer: None,
    };
    let mut session = Session {
        id: None,
        resume_url: None,
        processed_sequence: None,
        established: false,
    };
    let mut backoff = Duration::from_secs(1);
    loop {
        match gateway_once(&mut bot, &token, &mut session) {
            Ok(true) => {
                // 💡 成立していた接続は待ち時間を戻す
                let (delay, next) =
                    reconnect_delay(backoff, session.established);
                eprintln!(
                    "Gatewayへ再接続します（{}秒後）。",
                    delay.as_secs()
                );
                // 💡 待ち時間中も定時実行とリマインダーは回す
                let deadline = Instant::now() + delay;
                while Instant::now() < deadline {
                    bot.fire_schedules();
                    bot.fire_reminders();
                    bot.drain_voice_events();
                    watch_tick(&mut bot);
                    let remaining =
                        deadline.saturating_duration_since(
                            Instant::now(),
                        );
                    std::thread::sleep(
                        remaining.min(Duration::from_millis(200)),
                    );
                }
                backoff = next;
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

    // 🧪 Discord payloadの数値は正準表記
    // 💡 serde_json経由だと1e-6や1e+20へずれるため自前で書く
    #[test]
    fn canonical_json_text_numbers() {
        let value = obj(vec![
            ("tiny", Value::Num(0.000001)),
            ("big", Value::Num(1e20)),
            ("huge", Value::Num(1e21)),
            ("rate", Value::Num(1.0)),
            ("bad", Value::Num(f64::NAN)),
        ]);
        assert_eq!(
            canonical_json_text(&value),
            "{\"tiny\":0.000001,\"big\":100000000000000000000,\
             \"huge\":1e+21,\"rate\":1,\"bad\":null}"
        );
    }

    // 🧪 メッセージ用コンテキストメニューの対象は投稿者込み
    // 💡 実interaction形（resolved.messages + members）で、
    // 💡 target.author.id / avatar_url が空にならないこと
    #[test]
    fn context_message_target_has_author() {
        let author = obj(vec![
            ("id", text_value("111")),
            ("username", text_value("mafu")),
            ("global_name", text_value("戌貓 まふ")),
            ("avatar", text_value("abc123")),
            ("bot", Value::Bool(false)),
        ]);
        let message = obj(vec![
            ("id", text_value("222")),
            ("content", text_value("テスト")),
            ("author", author),
        ]);
        let member = obj(vec![
            ("nick", text_value("まふ")),
            ("roles", Value::list(Vec::new())),
        ]);
        let resolved = obj(vec![
            ("messages", obj(vec![("222", message)])),
            ("members", obj(vec![("111", member)])),
        ]);
        let target = context_message_target(
            &resolved,
            "222",
            "333",
            "444",
            &Value::Null,
        );
        assert_eq!(field_text(&target, "content"), "テスト");
        let target_author = field(&target, "author");
        assert_eq!(field_text(&target_author, "id"), "111");
        assert_eq!(
            field_text(&target_author, "display_name"),
            "まふ"
        );
        assert_eq!(
            field_text(&target_author, "avatar_url"),
            "https://cdn.discordapp.com/avatars/111/abc123.png?size=512"
        );
        assert_eq!(
            field_text(&target, "jump_url"),
            "https://discord.com/channels/333/444/222"
        );
    }

    #[test]
    fn silent_true_sets_suppress_notifications() {
        let body = message_body(&action(Some(true)), false).expect("body");
        assert_eq!(field(&body, "flags").as_num(), Some(4096.0));
    }

    #[test]
    fn audit_reason_is_percent_encoded() {
        // 💡 日本語の理由がヘッダ値として通るASCIIだけになること
        let encoded = encode_audit_reason("一時VCが空になったため");
        assert!(encoded.is_ascii());
        assert_eq!(
            encoded,
            "%E4%B8%80%E6%99%82VC%E3%81%8C%E7%A9%BA%E3%81%AB\
             %E3%81%AA%E3%81%A3%E3%81%9F%E3%81%9F%E3%82%81"
        );
        assert_eq!(encode_audit_reason("a b/c"), "a%20b%2Fc");
        assert_eq!(encode_audit_reason("plain-_.~"), "plain-_.~");
    }

    #[test]
    fn silent_default_has_no_flags() {
        for silent in [None, Some(false)] {
            let body = message_body(&action(silent), false).expect("body");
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
        let body = message_body(&action(Some(true)), false).expect("body");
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
            "[{},{},{},{},{},{},{},{},{},{},{}]",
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
            action(
                "start_video",
                &lit("\"video/clip.mp4\""),
                &format!("\"loop\":{}", lit("true")),
            ),
            action("stop_video", "", ""),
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
    // 🧪 再接続の待ち時間（成立でリセット、失敗で延長）
    #[test]
    fn reconnect_delay_resets_after_established() {
        let (delay, next) =
            reconnect_delay(Duration::from_secs(16), true);
        assert_eq!(delay, Duration::from_secs(1));
        assert_eq!(next, Duration::from_secs(2));
        let (delay, next) =
            reconnect_delay(Duration::from_secs(16), false);
        assert_eq!(delay, Duration::from_secs(16));
        assert_eq!(next, Duration::from_secs(30));
        let (delay, _) =
            reconnect_delay(Duration::from_secs(30), false);
        assert_eq!(delay, Duration::from_secs(30));
    }

    // 🧪 認証エラーだけ再接続を止める
    #[test]
    fn fatal_rest_error_only_for_auth() {
        assert!(fatal_rest_error(
            "Discord APIエラー（GET 401）: Unauthorized"
        ));
        assert!(!fatal_rest_error(
            "Discord APIエラー（GET 503）: unavailable"
        ));
        assert!(!fatal_rest_error(
            "Discord APIへ接続できません: timeout"
        ));
    }

    // 🧪 GUILD_DELETEの一時障害判定
    #[test]
    fn guild_delete_unavailable_is_detected() {
        let outage = obj(vec![
            ("id", text_value("123")),
            ("unavailable", Value::Bool(true)),
        ]);
        assert!(guild_delete_unavailable(&outage));
        let left = obj(vec![("id", text_value("123"))]);
        assert!(!guild_delete_unavailable(&left));
    }

    // 🧪 音声連番の起動時判定（過去分の再送防止）
    #[test]
    fn voice_catchup_skips_past_events() {
        // 💡 保存なし: 過去分は届けない
        assert_eq!(voice_catchup(None, 42), (42, None));
        // 💡 保存あり: 未配信分だけ届ける
        assert_eq!(
            voice_catchup(Some(40), 42),
            (42, Some(40))
        );
        // 💡 連番が戻った: サイドカー再起動として届けない
        assert_eq!(voice_catchup(Some(40), 3), (3, None));
    }

    // 🧪 音声連番の保存と読み戻し
    #[test]
    fn voice_seq_round_trip() {
        let path = std::env::temp_dir().join(format!(
            "saba-voice-seq-test-{}.txt",
            std::process::id()
        ));
        let saved = Some(path.clone());
        voice_seq_save(&saved, 123);
        assert_eq!(voice_seq_load(&saved), Some(123));
        let _ = fs::remove_file(&path);
        assert_eq!(voice_seq_load(&None), None);
    }

    // 🧪 メンバーキャッシュの増減と部分更新
    #[test]
    fn member_cache_upsert_and_remove() {
        let guild = obj(vec![
            ("id", text_value("999")),
            ("members", Value::list(Vec::new())),
            ("member_count", Value::Num(1.0)),
        ]);
        let member = obj(vec![
            (
                "user",
                obj(vec![
                    ("id", text_value("111")),
                    ("username", text_value("alice")),
                ]),
            ),
            ("roles", Value::list(vec![text_value("222")])),
            ("joined_at", text_value("2026-01-01T00:00:00Z")),
        ]);
        assert!(upsert_member(&guild, &member));
        // 💡 部分更新（ロール変更）で名前と参加日時を保つ
        let update = obj(vec![
            (
                "user",
                obj(vec![("id", text_value("111"))]),
            ),
            ("roles", Value::list(vec![text_value("333")])),
            ("guild_id", text_value("999")),
        ]);
        assert!(!upsert_member(&guild, &update));
        let members = list_field(&guild, "members");
        assert_eq!(members.len(), 1);
        assert_eq!(
            field_text(&field(&members[0], "user"), "username"),
            "alice"
        );
        assert_eq!(
            field_text(&members[0], "joined_at"),
            "2026-01-01T00:00:00Z"
        );
        assert_eq!(
            to_text(&list_field(&members[0], "roles")[0]),
            "333"
        );
        assert!(remove_member(&guild, "111"));
        assert!(!remove_member(&guild, "111"));
        assert!(list_field(&guild, "members").is_empty());
    }

    // 🧪 チャンネル・ロールのリスト更新（改名と削除）
    #[test]
    fn guild_list_update_and_remove() {
        let guild = obj(vec![
            ("id", text_value("999")),
            (
                "channels",
                Value::list(vec![obj(vec![
                    ("id", text_value("555")),
                    ("name", text_value("old")),
                ])]),
            ),
        ]);
        update_guild_list(
            &guild,
            "channels",
            &obj(vec![
                ("id", text_value("555")),
                ("name", text_value("new")),
            ]),
            false,
        );
        let channels = list_field(&guild, "channels");
        assert_eq!(channels.len(), 1);
        assert_eq!(field_text(&channels[0], "name"), "new");
        update_guild_list(
            &guild,
            "channels",
            &obj(vec![("id", text_value("555"))]),
            true,
        );
        assert!(list_field(&guild, "channels").is_empty());
    }

    // 🧪 スレッドのcategory_idは親チャンネルの所属カテゴリー
    #[test]
    fn thread_category_id_is_parent_category() {
        let guild = obj(vec![
            ("id", text_value("999")),
            (
                "channels",
                Value::list(vec![
                    obj(vec![
                        ("id", text_value("400")),
                        ("name", text_value("cat")),
                        ("type", Value::Num(4.0)),
                    ]),
                    obj(vec![
                        ("id", text_value("500")),
                        ("name", text_value("text")),
                        ("type", Value::Num(0.0)),
                        ("parent_id", text_value("400")),
                    ]),
                ]),
            ),
            ("roles", Value::list(Vec::new())),
            ("members", Value::list(Vec::new())),
        ]);
        let thread = obj(vec![
            ("id", text_value("600")),
            ("name", text_value("thread")),
            ("type", Value::Num(11.0)),
            ("parent_id", text_value("500")),
            ("guild_id", text_value("999")),
            ("owner_id", text_value("111")),
        ]);
        let record = channel_record_in(&thread, &guild);
        assert_eq!(field_text(&record, "category_id"), "400");
        assert_eq!(
            field_text(&field(&record, "category"), "id"),
            "400"
        );
        assert_eq!(
            field_text(&field(&record, "parent"), "id"),
            "500"
        );
        // 💡 所有者はメンバーキャッシュに無くてもIDで引ける
        assert_eq!(
            field_text(&field(&record, "owner"), "id"),
            "111"
        );
        assert_eq!(
            field_text(&field(&record, "owner"), "mention"),
            "<@111>"
        );
    }

    // 🧪 スレッド所有者とIDだけの投稿者はギルドメンバーから名前を補う
    #[test]
    fn thread_owner_and_author_resolved_from_guild() {
        let guild = obj(vec![
            ("id", text_value("999")),
            ("channels", Value::list(Vec::new())),
            ("roles", Value::list(Vec::new())),
            (
                "members",
                Value::list(vec![obj(vec![
                    (
                        "user",
                        obj(vec![
                            ("id", text_value("111")),
                            ("username", text_value("kagenui")),
                            ("bot", Value::Bool(true)),
                        ]),
                    ),
                    ("roles", Value::list(Vec::new())),
                ])]),
            ),
        ]);
        let thread = obj(vec![
            ("id", text_value("600")),
            ("name", text_value("thread")),
            ("type", Value::Num(11.0)),
            ("parent_id", text_value("500")),
            ("guild_id", text_value("999")),
            ("owner_id", text_value("111")),
        ]);
        let record = channel_record_in(&thread, &guild);
        assert_eq!(
            field_text(&field(&record, "owner"), "name"),
            "kagenui"
        );
        assert!(bool_field(&field(&record, "owner"), "bot"));
        // 💡 Bot自身の投稿（authorがIDだけ）も名前不明にならない
        let message = obj(vec![
            ("id", text_value("700")),
            ("channel_id", text_value("500")),
            ("guild_id", text_value("999")),
            ("content", text_value("hello")),
            (
                "author",
                obj(vec![("id", text_value("111"))]),
            ),
        ]);
        let record = message_record_in(&message, &guild);
        assert_eq!(
            field_text(&field(&record, "author"), "name"),
            "kagenui"
        );
        // 💡 Bot投稿も削除ログ用キャッシュへ入る
        let cached = cached_message_raw("500", "700");
        assert_eq!(
            field_text(&field(&cached, "author"), "id"),
            "111"
        );
        forget_message_raw("500", "700");
    }

    // 🧪 heartbeat ACKのレイテンシ記録
    #[test]
    fn gateway_latency_recorded_on_ack() {
        let shared = GatewayShared {
            received_sequence: AtomicI64::new(-1),
            stop: AtomicBool::new(false),
            latency_ms: AtomicI64::new(-1),
        };
        // 💡 送信時刻が無ければ記録しない
        assert_eq!(record_gateway_latency(&shared, None), None);
        assert_eq!(
            shared.latency_ms.load(Ordering::SeqCst),
            -1
        );
        let sent = Instant::now()
            - Duration::from_millis(42);
        let millis = record_gateway_latency(&shared, Some(sent))
            .expect("レイテンシが記録されるはず");
        assert!(millis >= 42, "millis={}", millis);
        assert_eq!(
            shared.latency_ms.load(Ordering::SeqCst),
            millis
        );
    }

    // 🧪 resume用連番は処理済み分だけで進む
    #[test]
    fn processed_sequence_advances_only_when_processed() {
        // 💡 処理を終えた分だけ進む
        let mut processed = None;
        processed =
            advance_processed_sequence(processed, Some(10));
        assert_eq!(processed, Some(10));
        // 💡 受信スレッドが11〜13を受けてキューへ積んだまま
        // 💡 切断しても、処理していない分では進まない
        // 💡 （resumeは10からで、11〜13が再送される）
        let shared = GatewayShared {
            received_sequence: AtomicI64::new(13),
            stop: AtomicBool::new(false),
            latency_ms: AtomicI64::new(-1),
        };
        assert_eq!(processed, Some(10));
        // 💡 heartbeatは受信済み連番（13）を使う
        assert_eq!(
            heartbeat_payload(&shared),
            "{\"op\":1,\"d\":13}"
        );
        // 💡 再送分を処理し終えるたびに進む
        for seq in [11, 12, 13] {
            processed =
                advance_processed_sequence(processed, Some(seq));
        }
        assert_eq!(processed, Some(13));
        // 💡 連番なしパケット（HELLO等）では進まない
        assert_eq!(
            advance_processed_sequence(processed, None),
            Some(13)
        );
        // 💡 後退はしない（再送の重なりで戻さない）
        assert_eq!(
            advance_processed_sequence(processed, Some(12)),
            Some(13)
        );
        // 💡 未受信ならheartbeatの連番はnull
        let fresh = GatewayShared {
            received_sequence: AtomicI64::new(-1),
            stop: AtomicBool::new(false),
            latency_ms: AtomicI64::new(-1),
        };
        assert_eq!(
            heartbeat_payload(&fresh),
            "{\"op\":1,\"d\":null}"
        );
    }

    // 🧪 resumeできない切断コード
    #[test]
    fn close_codes_that_invalidate_session() {
        // 💡 4007（連番不正）と4009（失効）は捨ててidentifyし直す
        assert!(session_invalidated_by_close(4007));
        assert!(session_invalidated_by_close(4009));
        // 💡 それ以外はresumeを試みる
        for code in [0, 1000, 1006, 4000, 4001, 4014] {
            assert!(!session_invalidated_by_close(code));
        }
    }

    // 🧪 自動deferの権利取りと取り込み
    #[test]
    fn auto_defer_claim_and_sync() {
        let mut interaction = Interaction {
            id: "1".to_string(),
            token: "token".to_string(),
            responded: false,
            deferred: false,
            auto_deferred: false,
            auto_defer_state: Arc::new(AtomicU8::new(
                AUTO_DEFER_PENDING,
            )),
        };
        // 💡 先に応答の権利を取れば自動deferは発火しない
        assert!(interaction.claim_first_response());
        assert_eq!(
            interaction
                .auto_defer_state
                .load(Ordering::SeqCst),
            AUTO_DEFER_DONE
        );
        // 💡 自動defer済みならdeferredとして取り込む
        let mut deferred = Interaction {
            id: "2".to_string(),
            token: "token".to_string(),
            responded: false,
            deferred: false,
            auto_deferred: false,
            auto_defer_state: Arc::new(AtomicU8::new(
                AUTO_DEFER_DEFERRED,
            )),
        };
        assert!(!deferred.claim_first_response());
        assert!(deferred.deferred);
        assert!(deferred.auto_deferred);
    }

    // 🧪 Components V2レイアウト変換（全種別・送信/編集）
    #[test]
    fn layout_components_v2_body() {
        let layout = obj(vec![
            ("kind", text_value("layout")),
            (
                "items",
                Value::list(vec![obj(vec![
                    ("kind", text_value("container")),
                    ("color", Value::Num(0x5865f2 as f64)),
                    ("spoiler", Value::Bool(true)),
                    (
                        "children",
                        Value::list(vec![
                            obj(vec![
                                ("kind", text_value("text")),
                                ("content", text_value("# 見出し")),
                            ]),
                            obj(vec![
                                ("kind", text_value("separator")),
                                ("visible", Value::Bool(false)),
                                ("spacing", text_value("large")),
                            ]),
                            obj(vec![
                                ("kind", text_value("section")),
                                (
                                    "children",
                                    Value::list(vec![obj(vec![
                                        ("kind", text_value("text")),
                                        (
                                            "content",
                                            text_value("説明"),
                                        ),
                                    ])]),
                                ),
                                (
                                    "accessory",
                                    obj(vec![
                                        (
                                            "kind",
                                            text_value("thumbnail"),
                                        ),
                                        (
                                            "url",
                                            text_value(
                                                "attachment://card.png",
                                            ),
                                        ),
                                        (
                                            "description",
                                            text_value("カード"),
                                        ),
                                        (
                                            "spoiler",
                                            Value::Bool(false),
                                        ),
                                    ]),
                                ),
                            ]),
                            obj(vec![
                                ("kind", text_value("gallery")),
                                (
                                    "children",
                                    Value::list(vec![obj(vec![
                                        ("kind", text_value("image")),
                                        (
                                            "url",
                                            text_value(
                                                "https://example.com/a.png",
                                            ),
                                        ),
                                        ("description", Value::Null),
                                        (
                                            "spoiler",
                                            Value::Bool(true),
                                        ),
                                    ])]),
                                ),
                            ]),
                            obj(vec![
                                ("kind", text_value("action_row")),
                                (
                                    "buttons",
                                    Value::list(vec![
                                        obj(vec![
                                            (
                                                "kind",
                                                text_value("button"),
                                            ),
                                            ("id", text_value("ok")),
                                            (
                                                "label",
                                                text_value("OK"),
                                            ),
                                            (
                                                "style",
                                                text_value("primary"),
                                            ),
                                            ("url", Value::Null),
                                            ("emoji", Value::Null),
                                            (
                                                "disabled",
                                                Value::Bool(false),
                                            ),
                                        ]),
                                        obj(vec![
                                            (
                                                "kind",
                                                text_value("button"),
                                            ),
                                            ("id", Value::Null),
                                            (
                                                "label",
                                                text_value("開く"),
                                            ),
                                            (
                                                "style",
                                                text_value("link"),
                                            ),
                                            (
                                                "url",
                                                text_value(
                                                    "https://example.com",
                                                ),
                                            ),
                                            ("emoji", Value::Null),
                                            (
                                                "disabled",
                                                Value::Bool(false),
                                            ),
                                        ]),
                                    ]),
                                ),
                                (
                                    "selects",
                                    Value::list(vec![obj(vec![
                                        ("kind", text_value("select")),
                                        (
                                            "select_kind",
                                            text_value("user"),
                                        ),
                                        ("id", text_value("pick")),
                                        (
                                            "placeholder",
                                            text_value("選ぶ"),
                                        ),
                                        (
                                            "options",
                                            Value::list(Vec::new()),
                                        ),
                                        (
                                            "channel_types",
                                            Value::list(Vec::new()),
                                        ),
                                        (
                                            "default_values",
                                            Value::list(vec![
                                                text_value(
                                                    "123456789012345678",
                                                ),
                                            ]),
                                        ),
                                        (
                                            "min_values",
                                            Value::Num(1.0),
                                        ),
                                        (
                                            "max_values",
                                            Value::Num(1.0),
                                        ),
                                        (
                                            "disabled",
                                            Value::Bool(false),
                                        ),
                                    ])]),
                                ),
                            ]),
                        ]),
                    ),
                ])]),
            ),
        ]);
        let action = obj(vec![
            ("kind", text_value("send")),
            ("text", text_value("本文は送られない")),
            (
                "payload",
                obj(vec![
                    ("layout", layout.clone()),
                    ("silent", Value::Bool(true)),
                    (
                        "allow_mentions",
                        Value::list(Vec::new()),
                    ),
                ]),
            ),
            ("layout", layout),
        ]);
        let body = message_body(&action, false).expect("body");
        // 💡 IS_COMPONENTS_V2 | SUPPRESS_NOTIFICATIONS
        assert_eq!(
            field(&body, "flags").as_num(),
            Some((32768 + 4096) as f64)
        );
        assert!(body.get("content").is_none());
        assert!(body.get("embeds").is_none());
        let json = canonical_json_text(&body);
        for needle in [
            "\"type\":17",
            "\"type\":10",
            "\"type\":14",
            "\"divider\":false",
            "\"spacing\":2",
            "\"type\":9",
            "\"type\":11",
            "\"type\":12",
            "\"type\":1",
            "\"type\":2",
            "\"type\":5",
            "\"accent_color\":5793266",
            "\"custom_id\":\"ok\"",
            "\"url\":\"https://example.com\"",
            "\"default_values\":[{\"id\":\"123456789012345678\",\"type\":\"user\"}]",
            "\"allowed_mentions\":{\"parse\":[]}",
        ] {
            assert!(json.contains(needle), "{} in {}", needle, json);
        }
        // 💡 編集時は旧content / embedsを消す形にする
        let edit = message_body(&action, true).expect("edit body");
        assert!(matches!(field(&edit, "content"), Value::Null));
        assert_eq!(list_field(&edit, "embeds").len(), 0);
        assert_eq!(
            field(&edit, "flags").as_num(),
            Some((32768 + 4096) as f64)
        );
        // 💡 知らない部品は明示エラー
        let bad = obj(vec![
            ("kind", text_value("layout")),
            (
                "items",
                Value::list(vec![obj(vec![(
                    "kind",
                    text_value("mystery"),
                )])]),
            ),
        ]);
        assert!(layout_components(&bad).is_err());
    }

    // 🧪 外部生成ファイルの相互運用確認用（手動実行のみ）
    // 💡 SABA_MEDIA_FIXTUREの画像を復号し、隣へPPMを書く
    #[test]
    #[ignore = "手動実行のみ: SABA_MEDIA_FIXTURE=<画像> cargo test -- --ignored media_fixture_dump"]
    fn media_fixture_dump() {
        let path = env::var("SABA_MEDIA_FIXTURE")
            .expect("SABA_MEDIA_FIXTURE");
        let data = fs::read(&path).expect("fixture read");
        let image = media_decode(&data).expect("fixture decode");
        let mut ppm = format!(
            "P6\n{} {}\n255\n",
            image.width, image.height
        )
        .into_bytes();
        for pixel in &image.pixels {
            ppm.extend_from_slice(&pixel[..3]);
        }
        fs::write(format!("{}.ppm", path), ppm).expect("ppm");
        println!("decoded {}x{}", image.width, image.height);
    }


    // 🧪 VP8符号化の相互運用確認用（手動実行のみ）
    // 💡 SABA_VP8_DUMPのパスへ写真的な絵のロッシーWebPを書く
    #[test]
    #[ignore = "手動実行のみ: SABA_VP8_DUMP=<出力.webp> cargo test -- --ignored media_vp8_dump"]
    fn media_vp8_dump() {
        let path =
            env::var("SABA_VP8_DUMP").expect("SABA_VP8_DUMP");
        let mut photo =
            RgbaImage::filled(128, 96, [0, 0, 0, 255]);
        for y in 0..96 {
            for x in 0..128 {
                let wave = ((x as f64 / 9.0).sin()
                    * (y as f64 / 7.0).cos()
                    * 40.0) as i32;
                photo.set(x as i64, y as i64, [
                    (x * 2 + wave).clamp(0, 255) as u8,
                    (y * 2 + 60 - wave).clamp(0, 255) as u8,
                    ((x + y) + 80).min(255) as u8,
                    if x < 32 { 128 } else { 255 },
                ]);
            }
        }
        fs::write(&path, webp_encode_lossy(&photo)).expect("dump");
        println!("wrote {}", path);
    }

    // 🧪 画像コーデック往復（PNG・BMP・GIF・JPEG・WebP）
    #[test]
    fn media_codecs_roundtrip() {
        // 💡 256色超・半透明を含む画像
        let mut image = RgbaImage::filled(64, 48, [0, 0, 0, 255]);
        for y in 0..48 {
            for x in 0..64 {
                image.set(
                    x as i64,
                    y as i64,
                    [
                        (x * 4) as u8,
                        (y * 5) as u8,
                        ((x + y) * 2) as u8,
                        if x < 4 { 0 } else { 255 },
                    ],
                );
            }
        }
        let png = png_encode(&image);
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let decoded = png_decode(&png).expect("png decode");
        assert_eq!((decoded.width, decoded.height), (64, 48));
        assert_eq!(decoded.get(10, 10), image.get(10, 10));
        assert_eq!(decoded.get(0, 0)[3], 0);
        let bmp = bmp_encode(&image);
        let decoded = bmp_decode(&bmp).expect("bmp decode");
        assert_eq!((decoded.width, decoded.height), (64, 48));
        assert_eq!(decoded.get(10, 10)[..3], image.get(10, 10)[..3]);
        let gif = gif_encode(&image);
        assert!(gif.starts_with(b"GIF89a"));
        let decoded = gif_decode(&gif).expect("gif decode");
        assert_eq!((decoded.width, decoded.height), (64, 48));
        assert_eq!(decoded.get(0, 0)[3], 0);
        // 💡 zlib往復（圧縮が効く列と効かない列）
        let mut state: u64 = 0x1234_5678;
        let mut random = Vec::new();
        for _ in 0..200_000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1);
            random.push((state >> 33) as u8);
        }
        for data in [vec![b'a'; 100_000], random] {
            let packed = zlib_deflate(&data);
            let unpacked =
                zlib_inflate(&packed, data.len()).expect("inflate");
            assert_eq!(unpacked, data);
        }
        // 💡 JPEG / WebPの寸法取得と壊れた入力の明示エラー
        let jpeg: Vec<u8> = vec![
            0xff, 0xd8, 0xff, 0xc0, 0x00, 0x11, 0x08, 0x01, 0xe0,
            0x02, 0x80, 0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01,
            0x03, 0x11, 0x01, 0xff, 0xd9,
        ];
        assert_eq!(jpeg_size(&jpeg), Some((640, 480)));
        assert!(media_decode(&jpeg).is_err());
        let mut webp = b"RIFF\x16\x00\x00\x00WEBPVP8X".to_vec();
        webp.extend_from_slice(&[10, 0, 0, 0, 0, 0, 0, 0]);
        webp.extend_from_slice(&[0xff, 0x01, 0x00, 0x63, 0x00, 0x00]);
        assert_eq!(webp_size(&webp), Some((512, 100)));
        assert!(media_decode(&webp).is_err());
        // 💡 JPEG往復（品質90・4:2:0、平均誤差が小さい）
        let encoded = media_encode(&image, "jpg").expect("jpeg");
        assert!(encoded.starts_with(&[0xff, 0xd8]));
        let decoded = media_decode(&encoded).expect("jpeg decode");
        assert_eq!((decoded.width, decoded.height), (64, 48));
        let mut total = 0f64;
        for (a, b) in decoded.pixels.iter().zip(image.pixels.iter())
        {
            for channel in 0..3 {
                total +=
                    (a[channel] as f64 - b[channel] as f64).abs();
            }
        }
        assert!(total / (64.0 * 48.0 * 3.0) < 8.0);
        // 💡 プログレッシブJPEG（Pillow生成・10スキャン）も読める
        let progressive: Vec<u8> = vec![
            255,216,255,224,0,16,74,70,73,70,0,1,1,0,0,1,
            0,1,0,0,255,219,0,67,0,4,3,3,3,3,2,4,
            3,3,3,4,4,4,5,6,10,6,6,5,5,6,12,8,
            9,7,10,14,12,15,14,14,12,13,13,15,17,22,19,15,
            16,21,17,13,13,19,26,19,21,23,24,25,25,25,15,18,
            27,29,27,24,29,22,24,25,24,255,219,0,67,1,4,4,
            4,6,5,6,11,6,6,11,24,16,13,16,24,24,24,24,
            24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,
            24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,
            24,24,24,24,24,24,24,24,24,24,24,24,24,24,255,194,
            0,17,8,0,23,0,37,3,1,34,0,2,17,1,3,17,
            1,255,196,0,24,0,1,1,1,1,1,0,0,0,0,0,
            0,0,0,0,0,0,0,5,6,2,7,255,196,0,25,1,
            1,0,2,3,0,0,0,0,0,0,0,0,0,0,0,0,
            6,4,5,1,7,8,255,218,0,12,3,1,0,2,16,3,
            16,0,0,1,242,26,186,58,185,129,156,173,163,171,106,203,
            52,220,44,18,67,172,11,230,122,180,201,108,248,26,121,199,
            255,196,0,26,16,0,3,1,1,1,1,0,0,0,0,0,
            0,0,0,0,0,0,3,4,2,1,33,18,255,218,0,8,
            1,1,0,1,5,2,92,162,229,23,40,185,76,203,226,229,
            23,40,185,69,202,102,95,23,40,185,69,202,102,126,103,61,
            79,217,255,196,0,30,17,0,1,4,2,3,1,0,0,0,
            0,0,0,0,0,0,0,0,1,2,4,5,3,17,33,49,
            97,81,255,218,0,8,1,3,1,1,63,1,131,111,233,6,
            223,209,182,252,118,65,144,255,0,165,126,119,170,162,108,102,
            119,163,116,135,255,196,0,27,17,0,2,3,0,3,0,0,
            0,0,0,0,0,0,0,0,0,1,3,0,2,4,17,49,
            145,255,218,0,8,1,2,1,1,63,1,75,98,91,3,98,
            108,102,141,22,70,102,54,189,214,164,248,35,116,49,247,44,
            97,228,153,255,196,0,24,16,1,1,1,1,1,0,0,0,
            0,0,0,0,0,0,0,0,0,49,1,17,32,255,218,0,
            8,1,1,0,6,63,2,136,136,136,136,137,227,186,238,191,
            255,196,0,26,16,1,0,2,3,1,0,0,0,0,0,0,
            0,0,0,0,0,1,0,81,17,33,65,48,255,218,0,8,
            1,1,0,1,63,33,242,73,46,73,38,10,32,81,2,137,
            194,68,87,163,28,42,127,255,218,0,12,3,1,0,2,0,
            3,0,0,0,16,30,35,97,4,15,255,196,0,23,17,0,
            3,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
            1,33,49,255,218,0,8,1,3,1,1,63,16,192,96,37,
            16,135,27,77,10,12,135,255,196,0,28,17,1,0,2,3,
            0,3,0,0,0,0,0,0,0,0,0,0,1,17,49,0,
            16,33,65,97,240,255,218,0,8,1,2,1,1,63,16,208,
            112,208,170,49,77,74,36,250,147,30,58,165,95,47,212,80,
            112,230,127,255,196,0,28,16,0,2,3,1,1,1,1,0,
            0,0,0,0,0,0,0,0,0,1,33,49,193,17,241,65,
            240,255,218,0,8,1,1,0,1,63,16,167,37,56,41,193,
            78,15,16,167,5,57,41,201,78,15,48,130,16,66,8,51,
            173,112,158,75,56,1,18,18,225,63,125,63,255,217,
        ];
        let decoded =
            media_decode(&progressive).expect("progressive jpeg");
        assert_eq!((decoded.width, decoded.height), (37, 23));
        let near = |pixel: [u8; 4], want: [i32; 3]| {
            (0..3).all(|c| {
                (pixel[c] as i32 - want[c]).abs() <= 3
            })
        };
        assert!(near(decoded.get(5, 5), [34, 55, 50]));
        // 💡 色差の拡大補間がPillowと違うため青だけ幅を持たせる
        let pixel = decoded.get(30, 18);
        assert!((pixel[0] as i32 - 215).abs() <= 8);
        assert!((pixel[1] as i32 - 195).abs() <= 8);
        assert!((pixel[2] as i32 - 244).abs() <= 25);
        // 💡 リスタートマーカー付きプログレッシブも同じ絵になる
        let progressive_rst: Vec<u8> = vec![
            255,216,255,224,0,16,74,70,73,70,0,1,1,0,0,1,
            0,1,0,0,255,219,0,67,0,4,3,3,3,3,2,4,
            3,3,3,4,4,4,5,6,10,6,6,5,5,6,12,8,
            9,7,10,14,12,15,14,14,12,13,13,15,17,22,19,15,
            16,21,17,13,13,19,26,19,21,23,24,25,25,25,15,18,
            27,29,27,24,29,22,24,25,24,255,219,0,67,1,4,4,
            4,6,5,6,11,6,6,11,24,16,13,16,24,24,24,24,
            24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,
            24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,
            24,24,24,24,24,24,24,24,24,24,24,24,24,24,255,194,
            0,17,8,0,23,0,37,3,1,34,0,2,17,1,3,17,
            1,255,196,0,25,0,1,1,1,0,3,0,0,0,0,0,
            0,0,0,0,0,0,0,5,6,2,4,7,255,196,0,26,
            1,0,1,5,1,0,0,0,0,0,0,0,0,0,0,0,
            0,6,1,2,4,5,7,8,255,221,0,4,0,2,255,218,
            0,12,3,1,0,2,16,3,16,0,0,1,242,26,186,58,
            171,3,57,91,71,86,212,203,255,208,234,55,2,109,30,29,
            96,47,153,255,0,255,209,222,83,25,67,192,99,199,31,255,
            196,0,26,16,0,3,1,1,1,1,0,0,0,0,0,0,
            0,0,0,0,0,3,4,2,1,33,18,255,218,0,8,1,
            1,0,1,5,2,92,162,229,63,255,208,92,162,229,63,255,
            209,204,190,46,83,255,210,92,162,229,63,255,211,92,166,101,
            243,255,212,92,162,229,63,255,213,92,166,103,230,115,255,214,
            234,126,207,255,196,0,30,17,0,1,4,2,3,1,0,0,
            0,0,0,0,0,0,0,0,0,1,2,4,5,3,17,33,
            49,97,81,255,218,0,8,1,3,1,1,63,1,131,111,233,
            6,223,211,255,208,109,191,29,144,100,63,233,255,209,175,206,
            245,84,77,140,206,244,110,144,255,196,0,27,17,0,2,3,
            0,3,0,0,0,0,0,0,0,0,0,0,0,1,3,0,
            2,4,17,49,145,255,218,0,8,1,2,1,1,63,1,75,
            98,91,63,255,208,13,137,177,159,255,209,209,162,200,204,198,
            215,186,212,159,4,110,134,62,229,140,60,147,63,255,196,0,
            24,16,1,1,1,1,1,0,0,0,0,0,0,0,0,0,
            0,0,0,49,1,17,16,255,218,0,8,1,1,0,6,63,
            2,136,255,208,136,255,209,136,255,210,136,255,211,136,255,212,
            243,255,213,119,95,255,214,238,191,255,196,0,26,16,1,0,
            3,1,1,1,0,0,0,0,0,0,0,0,0,0,1,0,
            16,81,65,17,33,255,218,0,8,1,1,0,1,63,33,164,
            191,255,208,164,191,255,209,174,95,255,210,164,191,255,211,164,
            223,255,212,12,32,97,63,255,213,12,39,9,19,255,214,87,
            240,243,134,79,255,218,0,12,3,1,0,2,0,3,0,0,
            0,16,30,47,255,208,54,31,255,209,4,15,255,196,0,23,
            17,0,3,1,0,0,0,0,0,0,0,0,0,0,0,0,
            0,0,1,33,49,255,218,0,8,1,3,1,1,63,16,192,
            96,63,255,208,148,66,63,255,209,113,180,208,160,200,127,255,
            196,0,28,17,1,0,2,3,0,3,0,0,0,0,0,0,
            0,0,0,0,1,17,49,0,16,33,65,97,240,255,218,0,
            8,1,2,1,1,63,16,208,127,255,208,225,161,255,209,170,
            49,77,74,36,250,147,30,58,165,95,47,212,80,112,230,127,
            255,196,0,28,16,0,2,3,1,1,1,1,0,0,0,0,
            0,0,0,0,0,0,1,33,49,193,17,241,65,240,255,218,
            0,8,1,1,0,1,63,16,167,37,56,63,255,208,167,5,
            56,63,255,209,241,10,112,127,255,210,167,37,57,63,255,211,
            167,7,152,127,255,212,130,16,67,255,213,130,12,235,92,39,
            146,207,255,214,224,4,72,75,132,253,244,255,217,
        ];
        let decoded_rst = media_decode(&progressive_rst)
            .expect("progressive jpeg restart");
        assert_eq!(decoded_rst.pixels, decoded.pixels);
        // 💡 WebP（VP8L）往復はalpha含め完全一致
        let encoded = media_encode(&image, "webp").expect("webp");
        assert!(encoded.starts_with(b"RIFF"));
        let decoded = media_decode(&encoded).expect("webp decode");
        assert_eq!(decoded.pixels, image.pixels);
        // 💡 ロッシーWebP（VP8、Pillow生成61x43品質75）も読める
        let lossy: Vec<u8> = vec![
            82,73,70,70,96,1,0,0,87,69,66,80,86,80,56,32,
            84,1,0,0,240,8,0,157,1,42,61,0,43,0,62,145,
            70,158,75,37,163,162,165,37,120,8,208,176,18,9,104,0,
            192,31,161,132,248,0,2,0,122,0,126,160,122,90,251,16,
            131,249,50,149,189,150,193,15,114,6,137,38,170,136,6,69,
            131,146,49,111,253,114,239,130,232,70,157,255,4,151,170,170,
            115,80,77,64,0,254,254,191,31,211,65,20,29,23,164,113,
            198,45,145,110,190,104,243,80,73,73,116,169,36,255,79,143,
            114,224,116,18,251,112,70,115,83,50,185,73,84,86,34,124,
            123,22,163,76,63,248,11,219,251,144,201,186,230,221,62,212,
            82,53,172,202,229,41,28,57,214,71,32,146,88,113,45,122,
            180,211,223,14,102,233,37,165,150,227,203,43,202,136,142,184,
            74,72,215,202,96,43,36,236,64,25,28,107,148,121,250,161,
            201,253,126,183,177,167,66,47,254,217,233,179,156,168,239,195,
            49,249,208,134,148,248,253,173,250,92,231,254,101,193,122,63,
            234,24,66,234,45,120,3,119,51,136,237,47,118,251,183,195,
            168,228,64,239,158,119,40,254,223,250,225,173,39,198,137,209,
            11,8,172,59,226,159,8,191,110,245,144,77,199,252,120,7,
            255,203,63,199,183,237,168,45,55,132,29,15,156,245,212,100,
            117,31,185,62,237,56,148,178,234,60,160,113,54,52,6,95,
            173,255,34,13,31,45,109,11,171,194,147,229,92,194,146,63,
            179,149,105,78,41,220,25,49,92,15,90,174,83,119,161,127,
            207,251,242,35,135,216,0,0,
        ];
        let decoded = media_decode(&lossy).expect("lossy webp");
        assert_eq!((decoded.width, decoded.height), (61, 43));
        assert!(near(decoded.get(10, 10), [47, 62, 57]));
        assert!(near(decoded.get(50, 35), [233, 236, 165]));
        // 💡 ALPH付きロッシーWebPはalphaも復元される
        let lossy_alpha: Vec<u8> = vec![
            82,73,70,70,184,1,0,0,87,69,66,80,86,80,56,88,
            10,0,0,0,16,0,0,0,60,0,0,42,0,0,65,76,
            80,72,23,0,0,0,1,153,10,68,244,63,160,166,109,3,
            38,29,252,137,247,175,34,38,32,89,83,28,64,0,86,80,
            56,32,122,1,0,0,80,11,0,157,1,42,61,0,43,0,
            62,109,52,151,72,164,34,162,34,37,120,8,208,128,13,137,
            104,0,192,31,209,0,159,198,113,196,197,204,26,191,108,214,
            224,27,232,28,0,31,169,62,152,30,196,255,181,95,176,30,
            208,1,20,185,105,50,32,73,134,10,185,141,142,205,96,223,
            49,220,112,191,204,173,0,43,181,246,209,232,61,7,77,165,
            56,173,250,149,217,55,122,181,0,0,254,255,30,244,52,108,
            179,29,115,177,70,43,177,197,201,111,223,194,142,103,142,235,
            210,90,210,123,6,125,46,197,240,208,227,16,147,145,129,180,
            241,200,85,220,237,110,249,183,105,228,103,49,66,210,139,73,
            30,233,175,72,234,207,99,163,120,230,44,146,166,15,16,87,
            230,251,38,136,251,61,27,227,179,0,108,144,54,186,130,239,
            127,156,60,221,216,42,211,227,33,165,175,243,102,67,90,165,
            83,120,227,41,164,118,41,65,245,54,208,138,127,228,199,12,
            60,184,251,234,249,19,81,235,90,123,161,69,26,161,254,11,
            248,99,180,150,145,142,118,60,103,24,215,40,60,173,24,112,
            214,8,29,12,123,209,23,96,215,224,147,220,54,188,124,0,
            224,56,249,174,56,99,140,17,143,254,199,191,230,247,119,18,
            128,164,246,91,67,69,252,127,156,76,178,139,231,218,8,220,
            171,137,92,64,237,241,22,200,190,38,98,144,247,10,171,132,
            158,120,220,251,37,198,159,93,46,232,252,226,94,133,207,148,
            118,255,173,255,162,192,195,15,92,118,209,110,168,119,173,160,
            240,219,152,171,218,91,255,166,208,27,151,133,102,253,83,67,
            151,189,31,19,192,144,31,202,15,234,137,210,35,160,0,0,
        ];
        let decoded =
            media_decode(&lossy_alpha).expect("lossy webp alpha");
        assert_eq!((decoded.width, decoded.height), (61, 43));
        assert_eq!(decoded.get(10, 10)[3], 40);
        assert_eq!(decoded.get(50, 35)[3], 200);
        assert!(near(decoded.get(50, 35), [244, 233, 171]));
        // 💡 壊れたVP8は明示エラー
        let mut broken = b"RIFF\x16\x00\x00\x00WEBPVP8 ".to_vec();
        broken.extend_from_slice(&[10, 0, 0, 0]);
        broken.extend_from_slice(&[0; 10]);
        assert!(media_decode(&broken).is_err());
        // 💡 既知サンプル（Pillow生成のJPEG・WebP）も読める
        let sample_jpeg: Vec<u8> = vec![
            255,216,255,224,0,16,74,70,73,70,0,1,1,0,0,1,
            0,1,0,0,255,219,0,67,0,5,3,4,4,4,3,5,
            4,4,4,5,5,5,6,7,12,8,7,7,7,7,15,11,
            11,9,12,17,15,18,18,17,15,17,17,19,22,28,23,19,
            20,26,21,17,17,24,33,24,26,29,29,31,31,31,19,23,
            34,36,34,30,36,28,30,31,30,255,219,0,67,1,5,5,
            5,7,6,7,14,8,8,14,30,20,17,20,30,30,30,30,
            30,30,30,30,30,30,30,30,30,30,30,30,30,30,30,30,
            30,30,30,30,30,30,30,30,30,30,30,30,30,30,30,30,
            30,30,30,30,30,30,30,30,30,30,30,30,30,30,255,192,
            0,17,8,0,16,0,16,3,1,34,0,2,17,1,3,17,
            1,255,196,0,21,0,1,1,0,0,0,0,0,0,0,0,
            0,0,0,0,0,0,6,5,255,196,0,34,16,0,2,1,
            3,4,2,3,0,0,0,0,0,0,0,0,0,1,2,3,
            4,5,17,0,6,7,65,18,81,33,34,113,255,196,0,21,
            1,1,1,0,0,0,0,0,0,0,0,0,0,0,0,0,
            0,5,6,255,196,0,31,17,0,1,3,4,3,1,0,0,
            0,0,0,0,0,0,0,0,3,1,2,17,0,4,5,6,
            19,33,34,145,255,218,0,12,3,1,0,2,17,3,17,0,
            63,0,63,195,28,65,183,183,14,217,154,227,118,154,225,21,
            68,117,109,10,173,60,136,170,84,34,16,72,100,39,57,99,
            223,173,90,220,188,119,109,177,94,225,163,181,154,137,97,104,
            22,66,103,101,102,242,44,195,160,62,48,6,154,108,84,185,
            89,173,230,134,146,24,12,79,41,148,151,82,78,72,3,162,
            61,13,46,138,205,81,116,170,74,154,168,147,204,40,79,170,
            144,49,146,123,253,212,237,198,107,42,204,177,12,83,72,22,
            97,179,243,170,67,77,220,109,22,220,60,78,247,9,53,255,
            217,
        ];
        let decoded =
            media_decode(&sample_jpeg).expect("sample jpeg");
        assert_eq!((decoded.width, decoded.height), (16, 16));
        let center = decoded.get(6, 6);
        assert!(center[0] > 200 && center[1] > 150);
        let sample_webp: Vec<u8> = vec![

            82,73,70,70,96,0,0,0,87,69,66,80,86,80,56,76,
            84,0,0,0,47,23,64,4,0,137,47,48,68,244,63,32,
            44,0,130,240,255,237,33,162,255,105,40,138,36,53,26,5,
            104,69,10,74,49,113,229,206,219,76,219,54,190,195,164,176,
            7,109,76,140,180,141,52,86,121,103,226,253,211,167,49,1,
            136,204,22,174,98,255,168,171,119,45,212,22,190,204,55,210,
            237,69,84,146,109,198,231,1,
        ];
        let decoded =
            media_decode(&sample_webp).expect("sample webp");
        assert_eq!((decoded.width, decoded.height), (24, 18));
        assert_eq!(decoded.get(10, 8), [255, 200, 40, 255]);
        assert_eq!(decoded.get(23, 17), [230, 238, 24, 255]);
    }


    // 🧪 ロスレス・12bit JPEGとVP8ロッシー符号化
    #[test]
    fn media_lossless_jpeg_and_vp8_encode() {
        // 💡 ロスレス予測子4・7（合成フィクスチャ、ffmpegで
        // 💡 復号一致を確認したもの）
        let pred4: Vec<u8> = vec![
            255,216,255,196,0,31,0,0,1,5,1,1,1,1,1,1,
            0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8,
            9,10,11,255,195,0,11,8,0,7,0,9,1,1,17,0,
            255,218,0,8,1,1,0,4,0,0,249,255,0,123,123,123,
            123,123,123,123,123,68,0,15,207,253,16,0,13,16,0,252,
            255,0,253,0,209,0,0,209,0,63,63,255,0,64,13,16,
            0,15,255,217,
        ];
        let pred7: Vec<u8> = vec![
            255,216,255,196,0,31,0,0,1,5,1,1,1,1,1,1,
            0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8,
            9,10,11,255,195,0,11,8,0,7,0,9,1,1,17,0,
            255,218,0,8,1,1,0,7,0,0,249,255,0,123,123,123,
            123,123,123,123,123,71,99,99,99,99,99,99,99,225,125,29,
            141,141,141,141,141,141,143,23,209,216,216,216,216,216,216,248,
            95,99,71,99,99,99,99,99,99,197,246,52,118,54,54,54,
            54,62,23,216,216,209,216,216,216,216,216,241,125,141,143,255,
            217,
        ];
        let rst5: Vec<u8> = vec![
            255,216,255,196,0,31,0,0,1,5,1,1,1,1,1,1,
            0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8,
            9,10,11,255,221,0,4,0,5,255,195,0,11,8,0,5,
            0,13,1,1,17,0,255,218,0,8,1,1,0,4,0,0,
            249,255,0,79,79,79,79,255,208,231,180,244,244,244,255,0,
            255,209,239,180,244,252,91,83,255,210,243,237,77,77,77,79,
            255,211,232,245,53,53,53,63,255,212,240,111,45,213,213,213,
            255,213,118,174,174,174,175,255,214,246,191,133,53,117,120,79,
            255,215,230,181,181,181,181,191,255,208,244,157,109,111,133,117,
            191,255,209,243,109,110,111,95,95,255,210,232,117,245,245,245,
            255,0,255,211,241,61,125,125,125,127,255,217,
        ];
        let al2: Vec<u8> = vec![
            255,216,255,196,0,31,0,0,1,5,1,1,1,1,1,1,
            0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8,
            9,10,11,255,195,0,11,8,0,5,0,9,1,1,17,0,
            255,218,0,8,1,1,0,1,0,2,231,231,158,121,231,158,
            121,238,207,60,243,207,60,252,53,217,231,158,121,248,105,231,
            187,60,243,240,211,207,60,247,103,225,167,158,121,231,159,255,
            217,
        ];
        let p12: Vec<u8> = vec![
            255,216,255,196,0,31,0,0,1,5,1,1,1,1,1,1,
            0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8,
            9,10,11,255,195,0,11,12,0,5,0,9,1,1,17,0,
            255,218,0,8,1,1,0,4,0,0,58,94,151,165,233,122,
            94,151,165,233,109,128,0,91,0,0,182,0,1,108,0,3,
            255,217,
        ];
        let s420: Vec<u8> = vec![
            255,216,255,196,0,31,0,0,1,5,1,1,1,1,1,1,
            0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8,
            9,10,11,255,195,0,17,8,0,16,0,16,3,1,34,0,
            2,17,0,3,17,0,255,218,0,12,3,1,0,2,0,3,
            0,4,0,0,249,254,204,225,233,22,108,132,133,155,33,33,
            102,200,72,89,178,18,22,108,132,133,155,33,33,102,200,72,
            78,78,16,128,0,0,0,0,0,0,0,0,0,4,228,225,
            8,0,0,0,0,0,0,0,0,0,0,78,78,16,128,0,
            0,0,0,0,0,0,0,0,4,228,225,8,0,0,0,0,
            0,0,0,0,0,0,78,78,16,128,0,0,0,0,0,0,
            0,0,0,4,228,225,8,0,0,0,0,0,0,0,0,0,
            0,78,78,16,128,0,0,0,0,0,0,0,0,0,7,255,
            217,
        ];
        let dct12: Vec<u8> = vec![
            255,216,255,219,0,131,16,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,255,196,0,49,0,0,1,5,1,
            1,1,1,1,1,0,0,0,0,0,0,0,0,1,2,3,
            4,5,6,7,8,9,10,11,16,1,0,0,0,0,0,0,
            0,0,0,0,0,0,0,0,0,0,255,193,0,11,12,0,
            16,0,16,1,1,17,0,255,218,0,8,1,1,0,0,63,
            0,255,0,64,7,243,254,255,0,31,247,250,0,63,255,217,
        ];
        let prog12: Vec<u8> = vec![
            255,216,255,219,0,131,16,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,0,8,0,8,0,8,0,8,0,
            8,0,8,0,8,0,8,255,196,0,49,0,0,1,5,1,
            1,1,1,1,1,0,0,0,0,0,0,0,0,1,2,3,
            4,5,6,7,8,9,10,11,16,1,0,0,0,0,0,0,
            0,0,0,0,0,0,0,0,0,64,255,194,0,11,12,0,
            16,0,16,1,1,17,0,255,218,0,8,1,1,0,0,0,
            0,255,0,64,15,231,255,0,252,127,255,0,208,3,255,218,
            0,8,1,1,0,1,63,0,7,255,217,
        ];

        let decoded = media_decode(&pred4).expect("pred4");
        assert_eq!((decoded.width, decoded.height), (9, 7));
        assert_eq!(decoded.get(5, 5), [235, 235, 235, 255]);
        assert_eq!(decoded.get(8, 6), [86, 86, 86, 255]);
        let decoded = media_decode(&pred7).expect("pred7");
        assert_eq!(decoded.get(5, 5), [235, 235, 235, 255]);
        // 💡 リスタート間隔5（区間外近傍は初期値へ戻る）
        let decoded = media_decode(&rst5).expect("rst5");
        assert_eq!(decoded.get(0, 4)[0], 92);
        assert_eq!(decoded.get(12, 4)[0], 112);
        // 💡 ポイント変換Al=2
        let decoded = media_decode(&al2).expect("al2");
        assert_eq!(decoded.get(8, 0)[0], 224);
        assert_eq!(decoded.get(0, 4)[0], 208);
        // 💡 12bitロスレス（8bitへ換算）
        let decoded = media_decode(&p12).expect("p12");
        assert_eq!(decoded.get(0, 0)[0], 128);
        assert_eq!(decoded.get(8, 0)[0], 146);
        // 💡 4:2:0標本化のロスレス
        let decoded = media_decode(&s420).expect("s420");
        assert_eq!((decoded.width, decoded.height), (16, 16));
        assert!((decoded.get(0, 0)[0] as i32 - 101).abs() <= 2);
        // 💡 12bit DCT（逐次・プログレッシブとも同じ絵）
        for fixture in [&dct12, &prog12] {
            let decoded = media_decode(fixture).expect("dct12");
            assert_eq!(decoded.get(0, 0)[0], 191);
            assert_eq!(decoded.get(8, 0)[0], 159);
            assert_eq!(decoded.get(0, 8)[0], 64);
            assert_eq!(decoded.get(8, 8)[0], 128);
        }
        // 💡 算術符号・階層型は理由付きの明示エラー
        let arith: Vec<u8> = vec![
            255, 216, 255, 201, 0, 11, 8, 0, 16, 0, 16, 1, 1,
            17, 0,
        ];
        assert!(matches!(
            media_decode(&arith),
            Err(message) if message.contains("算術符号")
        ));
        let hier: Vec<u8> = vec![
            255, 216, 255, 222, 0, 11, 8, 0, 16, 0, 16, 1, 1,
            17, 0,
        ];
        assert!(matches!(
            media_decode(&hier),
            Err(message) if message.contains("階層型")
        ));
        // 💡 ブール符号器は復号器と対になる
        let mut state: u64 = 0x9e37_79b9;
        let mut writer = Vp8BoolWriter::new();
        let mut sequence = Vec::new();
        for _ in 0..5000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1);
            let prob = ((state >> 33) % 255 + 1) as u8;
            let bit = ((state >> 40) & 1) as u32;
            writer.put(prob, bit);
            sequence.push((prob, bit));
        }
        let packed = writer.finish();
        let mut reader = Vp8Bool::new(&packed);
        for (prob, bit) in sequence {
            assert_eq!(reader.get(prob), bit);
        }
        // 💡 写真的な絵はVP8ロッシーが選ばれ、alphaは完全一致
        let mut photo =
            RgbaImage::filled(128, 96, [0, 0, 0, 255]);
        for y in 0..96 {
            for x in 0..128 {
                let wave = ((x as f64 / 9.0).sin()
                    * (y as f64 / 7.0).cos()
                    * 40.0) as i32;
                photo.set(x as i64, y as i64, [
                    (x * 2 + wave).clamp(0, 255) as u8,
                    (y * 2 + 60 - wave).clamp(0, 255) as u8,
                    ((x + y) + 80).min(255) as u8,
                    if x < 32 { 128 } else { 255 },
                ]);
            }
        }
        let lossy = webp_encode_lossy(&photo);
        let decoded = media_decode(&lossy).expect("vp8 decode");
        assert_eq!((decoded.width, decoded.height), (128, 96));
        let mut total = 0f64;
        for (a, b) in decoded.pixels.iter().zip(photo.pixels.iter())
        {
            assert_eq!(a[3], b[3]);
            for channel in 0..3 {
                total +=
                    (a[channel] as f64 - b[channel] as f64).abs();
            }
        }
        assert!(
            total / (128.0 * 96.0 * 3.0) < 10.0,
            "mean {}",
            total / (128.0 * 96.0 * 3.0)
        );
        let chosen = media_encode(&photo, "webp").expect("webp");
        assert!(chosen
            .windows(4)
            .any(|window| window == b"VP8 "));
        // 💡 平坦な絵はロスレスのまま完全一致する
        let flat = RgbaImage::filled(64, 64, [200, 30, 90, 255]);
        let chosen = media_encode(&flat, "webp").expect("webp");
        assert!(chosen
            .windows(4)
            .any(|window| window == b"VP8L"));
        let decoded = media_decode(&chosen).expect("flat decode");
        assert_eq!(decoded.pixels, flat.pixels);
    }

    // 🧪 アニメーション保持と文字描画
    #[test]
    fn media_animation_and_text() {
        // 💡 3フレーム・遅延・ループ付きアニメーションを作る
        let mut frames = Vec::new();
        for (index, color) in [
            [255, 0, 0, 255],
            [0, 200, 0, 255],
            [0, 0, 255, 255],
        ]
        .iter()
        .enumerate()
        {
            let mut frame =
                RgbaImage::filled(40, 30, [0, 0, 0, 0]);
            for y in 5..20 {
                for x in 5 + index * 10..20 + index * 10 {
                    frame.set(x as i64, y as i64, *color);
                }
            }
            frames.push(MediaFrame {
                image: frame,
                delay_ms: [100, 250, 40][index],
            });
        }
        let animation = AnimatedImage {
            width: 40,
            height: 30,
            frames,
            loop_count: Some(0),
        };
        // 💡 GIF往復でフレーム・遅延・ループ・透明を保つ
        let encoded = gif_encode_animated(&animation);
        let decoded = gif_decode_all(&encoded).expect("gif anim");
        assert_eq!(decoded.frames.len(), 3);
        assert_eq!(decoded.loop_count, Some(0));
        for (a, b) in
            animation.frames.iter().zip(decoded.frames.iter())
        {
            assert_eq!(a.delay_ms, b.delay_ms);
            assert_eq!(a.image.pixels, b.image.pixels);
        }
        // 💡 WebP往復でも同じ
        let encoded = webp_encode_animated(&animation);
        let decoded =
            webp_decode_all(&encoded).expect("webp anim");
        assert_eq!(decoded.frames.len(), 3);
        assert_eq!(decoded.loop_count, Some(0));
        for (a, b) in
            animation.frames.iter().zip(decoded.frames.iter())
        {
            assert_eq!(a.delay_ms, b.delay_ms);
            assert_eq!(a.image.pixels, b.image.pixels);
        }
        // 💡 加工してもフレームと遅延を保つ
        let options = obj(vec![("grayscale", Value::Bool(true))]);
        let mut processed = animation.clone();
        for frame in processed.frames.iter_mut() {
            frame.image =
                media_process(frame.image.clone(), &options)
                    .expect("process");
        }
        assert_eq!(processed.frames.len(), 3);
        assert_eq!(processed.frames[1].delay_ms, 250);
        assert_eq!(
            processed.frames[0].image.get(10, 10)[0],
            processed.frames[0].image.get(10, 10)[1]
        );
        // 💡 文字描画（日本語・ASCII・未収録は豆腐）
        assert!(media_glyph('夜').is_some());
        assert!(media_glyph('あ').is_some());
        assert!(media_glyph('A').is_some());
        // 💡 JIS第二水準（熙・凛）とカラー絵文字も収録する
        assert!(media_glyph('熙').is_some());
        assert!(media_glyph('凛').is_some());
        assert_eq!(
            media_glyph('\u{1f600}').map(|(kind, _)| kind),
            Some(3)
        );
        // 💡 絵文字は色付きで描かれ、異体字セレクタは幅0
        let mut emoji_canvas =
            RgbaImage::filled(64, 32, [255, 255, 255, 255]);
        let emoji_width = media_draw_text(
            &mut emoji_canvas,
            0,
            0,
            "\u{1f600}\u{2764}\u{fe0f}",
            2,
            [0, 0, 0],
        );
        assert_eq!(emoji_width, 64);
        let colored = emoji_canvas
            .pixels
            .iter()
            .filter(|pixel| {
                pixel[0] > 200 && pixel[1] > 150 && pixel[2] < 120
            })
            .count();
        assert!(colored > 20, "colored {}", colored);
        let mut canvas =
            RgbaImage::filled(240, 40, [255, 255, 255, 255]);
        let width = media_draw_text(
            &mut canvas,
            4,
            4,
            "夜凪テストABC123",
            2,
            [0, 0, 0],
        );
        assert_eq!(width, (16 * 5 + 8 * 6) * 2);
        let dark = canvas
            .pixels
            .iter()
            .filter(|pixel| pixel[0] < 128)
            .count();
        assert!(dark > 200, "dark {}", dark);
        let (fitted, scale) = media_fit_text("夜凪テスト", 4, 64);
        assert!(media_text_width(&fitted) * scale <= 64);
        // 💡 複合絵文字（ZWJ・国旗・キーキャップ・肌色・
        // 💡 虹旗・タグ国旗）はそれぞれ1セルで描く
        let composites = [
            "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
            "\u{1f1ef}\u{1f1f5}",
            "1\u{fe0f}\u{20e3}",
            "\u{1f44d}\u{1f3fd}",
            "\u{1f3f3}\u{fe0f}\u{200d}\u{1f308}",
            "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\
             \u{e006e}\u{e0067}\u{e007f}",
        ];
        for composite in composites {
            assert_eq!(
                media_text_width(composite),
                16,
                "{:?}",
                composite
            );
            let mut canvas =
                RgbaImage::filled(32, 32, [255, 255, 255, 255]);
            let drawn = media_draw_text(
                &mut canvas,
                0,
                0,
                composite,
                2,
                [0, 0, 0],
            );
            assert_eq!(drawn, 32);
            let colored = canvas
                .pixels
                .iter()
                .filter(|pixel| {
                    pixel[0] < 240
                        || pixel[1] < 240
                        || pixel[2] < 240
                })
                .count();
            assert!(colored > 20, "{:?} {}", composite, colored);
        }
        assert_eq!(
            media_text_width(&composites.join("")),
            16 * composites.len()
        );
        // 💡 切り詰めでも複合絵文字を割らない
        let (fitted, _) = media_fit_text(
            &format!("{}夜凪", composites[0]),
            1,
            40,
        );
        assert!(fitted.starts_with(composites[0]));
    }

    // 🧪 メディア実ファイル・run_external・モックREST送信
    // 💡 環境変数を使うため1テストにまとめて競合を避ける
    #[test]
    fn live_host_media_external_and_mock_send() {
        let dir = std::env::temp_dir().join(format!(
            "saba-host-test-{}",
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        let previous = env::var_os("SABA_AUDIO_DIR");
        env::set_var("SABA_AUDIO_DIR", &dir);
        let result = std::panic::catch_unwind(|| {
            // 💡 make_imageで実ファイル生成
            let made = media_live(
                "make_image",
                &[
                    text_value("card.png"),
                    obj(vec![
                        ("width", Value::Num(120.0)),
                        ("height", Value::Num(80.0)),
                        ("color", text_value("#123456")),
                        ("text", text_value("テスト")),
                    ]),
                ],
            )
            .expect("make_image");
            assert_eq!(field_text(&made, "path"), "card.png");
            assert!(field(&made, "size").as_num().unwrap_or(0.0) > 0.0);
            let bytes = fs::read(dir.join("card.png")).expect("file");
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert_eq!(png_size(&bytes), Some((120, 80)));
            // 💡 上書き禁止・process・overlay・frame・info
            assert!(media_live(
                "make_image",
                &[text_value("card.png")],
            )
            .is_err());
            let processed = media_live(
                "process_image",
                &[
                    text_value("card.png"),
                    text_value("small.gif"),
                    obj(vec![
                        ("width", Value::Num(60.0)),
                        ("height", Value::Num(40.0)),
                        ("grayscale", Value::Bool(true)),
                    ]),
                ],
            )
            .expect("process_image");
            assert_eq!(field(&processed, "width").as_num(), Some(60.0));
            let overlaid = media_live(
                "overlay_image",
                &[
                    text_value("card.png"),
                    text_value("small.gif"),
                    text_value("over.bmp"),
                    obj(vec![
                        ("x", Value::Num(5.0)),
                        ("y", Value::Num(5.0)),
                    ]),
                ],
            )
            .expect("overlay_image");
            assert_eq!(
                field_text(&overlaid, "content_type"),
                "image/bmp"
            );
            let framed = media_live(
                "frame_image",
                &[
                    text_value("card.png"),
                    text_value("framed.png"),
                    obj(vec![
                        ("style", text_value("金")),
                        ("title", text_value("題")),
                    ]),
                ],
            )
            .expect("frame_image");
            assert!(
                field(&framed, "width").as_num().unwrap_or(0.0) > 120.0
            );
            let info = media_live(
                "image_info",
                &[text_value("framed.png")],
            )
            .expect("image_info");
            assert_eq!(field_text(&info, "format"), "png");
            assert_eq!(
                field(&info, "width").as_num(),
                field(&framed, "width").as_num()
            );
            // 💡 フォルダ外は明示エラー、JPEG出力はできる
            assert!(media_live(
                "make_image",
                &[text_value("../escape.png")],
            )
            .is_err());
            let jpeg_out = media_live(
                "process_image",
                &[
                    text_value("card.png"),
                    text_value("out.jpg"),
                ],
            )
            .expect("jpeg out");
            assert_eq!(
                field_text(&jpeg_out, "content_type"),
                "image/jpeg"
            );
            // 💡 アニメーションGIFを加工してもフレームを保つ
            let mut anim_frames = Vec::new();
            for (index, color) in
                [[255, 0, 0, 255], [0, 0, 255, 255]]
                    .iter()
                    .enumerate()
            {
                let mut frame =
                    RgbaImage::filled(20, 20, [0, 0, 0, 0]);
                for y in 2..18 {
                    for x in 2 + index * 8..12 + index * 8 {
                        frame.set(x as i64, y as i64, *color);
                    }
                }
                anim_frames.push(MediaFrame {
                    image: frame,
                    delay_ms: 120,
                });
            }
            fs::write(
                dir.join("anim.gif"),
                gif_encode_animated(&AnimatedImage {
                    width: 20,
                    height: 20,
                    frames: anim_frames,
                    loop_count: Some(0),
                }),
            )
            .expect("anim gif");
            media_live(
                "process_image",
                &[
                    text_value("anim.gif"),
                    text_value("anim.webp"),
                    obj(vec![("width", Value::Num(10.0))]),
                ],
            )
            .expect("anim process");
            let anim_bytes =
                fs::read(dir.join("anim.webp")).expect("anim webp");
            let anim_decoded =
                webp_decode_all(&anim_bytes).expect("anim decode");
            assert_eq!(anim_decoded.frames.len(), 2);
            assert_eq!(anim_decoded.frames[0].delay_ms, 120);
            assert_eq!(anim_decoded.width, 10);

            // 💡 /bin/cat・/bin/sh前提のためUnix以外では省く
            if cfg!(unix) {
                // 💡 run_external: 許可リスト・入出力・上限・環境
                env::set_var("SABA_TEST_SECRET", "漏れてはいけない");
                let bot = obj(vec![(
                    "external_commands",
                    Value::list(vec![
                        obj(vec![
                            ("name", text_value("cat")),
                            ("command", text_value("/bin/cat")),
                            ("timeout_seconds", Value::Num(5.0)),
                            ("max_output_bytes", Value::Num(8.0)),
                            ("max_input_bytes", Value::Num(1024.0)),
                        ]),
                        obj(vec![
                            ("name", text_value("sh")),
                            ("command", text_value("/bin/sh")),
                            ("timeout_seconds", Value::Num(5.0)),
                            ("max_output_bytes", Value::Num(65536.0)),
                            ("max_input_bytes", Value::Num(1024.0)),
                        ]),
                        obj(vec![
                            ("name", text_value("missing")),
                            (
                                "command",
                                text_value("/no/such/saba-command"),
                            ),
                            ("timeout_seconds", Value::Num(5.0)),
                            ("max_output_bytes", Value::Num(65536.0)),
                            ("max_input_bytes", Value::Num(1024.0)),
                        ]),
                    ]),
                )]);
                let echoed = run_external_live(
                    &bot,
                    &[
                        text_value("cat"),
                        Value::list(Vec::new()),
                        obj(vec![("input", text_value("123456789"))]),
                    ],
                )
                .expect("cat");
                assert_eq!(field(&echoed, "exit_code").as_num(), Some(0.0));
                assert!(bool_field(&echoed, "truncated"));
                assert_eq!(field_text(&echoed, "stdout"), "12345678");
                let env_check = run_external_live(
                    &bot,
                    &[
                        text_value("sh"),
                        Value::list(vec![
                            text_value("-c"),
                            text_value(
                                "printf '%s|%s' \"$SABA_TEST_SECRET\" \"$PATH\"; exit 3",
                            ),
                        ]),
                    ],
                )
                .expect("sh");
                assert_eq!(
                    field(&env_check, "exit_code").as_num(),
                    Some(3.0)
                );
                let stdout = field_text(&env_check, "stdout");
                assert!(stdout.starts_with('|'), "{}", stdout);
                assert!(!stdout.contains("漏れてはいけない"));
                assert!(run_external_live(
                    &bot,
                    &[text_value("rm"), Value::list(Vec::new())],
                )
                .expect_err("未許可")
                .contains("許可されていません"));
                assert!(run_external_live(
                    &bot,
                    &[text_value("missing"), Value::list(Vec::new())],
                )
                .expect_err("不在")
                .contains("見つかりません"));
                assert!(run_external_live(
                    &bot,
                    &[
                        text_value("sh"),
                        Value::list(vec![
                            text_value("-c"),
                            text_value("sleep 2"),
                        ]),
                        obj(vec![("timeout_seconds", Value::Num(0.2))]),
                    ],
                )
                .expect_err("timeout")
                .contains("時間内"));
                env::remove_var("SABA_TEST_SECRET");
            }

            // 💡 モックHTTPへComponents V2＋添付を実送信する
            use std::io::{Read as _, Write as _};
            let listener =
                std::net::TcpListener::bind("127.0.0.1:0")
                    .expect("mock");
            let port = listener.local_addr().expect("addr").port();
            let server = std::thread::spawn(move || {
                let (mut stream, _) =
                    listener.accept().expect("accept");
                let mut raw: Vec<u8> = Vec::new();
                let mut buffer = [0u8; 8192];
                loop {
                    let count =
                        stream.read(&mut buffer).expect("read");
                    if count == 0 {
                        break;
                    }
                    raw.extend_from_slice(&buffer[..count]);
                    let head = String::from_utf8_lossy(&raw)
                        .to_string();
                    if let Some(pos) = head.find("\r\n\r\n") {
                        let length: usize = head[..pos]
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|value| {
                                        value.trim().parse().ok()
                                    })
                            })
                            .unwrap_or(0);
                        if raw.len() - (pos + 4) >= length {
                            break;
                        }
                    }
                }
                let reply = "{\"id\":\"999999999999999999\",\
                             \"channel_id\":\"123456789012345678\"}";
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: \
                     application/json\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{}",
                    reply.len(),
                    reply
                );
                stream
                    .write_all(response.as_bytes())
                    .expect("reply");
                raw
            });
            let mut rest = Rest::new("dummy-token".to_string());
            rest.base = format!("http://127.0.0.1:{}", port);
            let state = Rc::new(RefCell::new(LiveState::new(rest)));
            let mut target = Target::none(Value::empty_object());
            target.channel_id =
                Some("123456789012345678".to_string());
            let layout = obj(vec![
                ("kind", text_value("layout")),
                (
                    "items",
                    Value::list(vec![obj(vec![
                        ("kind", text_value("gallery")),
                        (
                            "children",
                            Value::list(vec![obj(vec![
                                ("kind", text_value("image")),
                                (
                                    "url",
                                    text_value(
                                        "attachment://card.png",
                                    ),
                                ),
                                ("description", Value::Null),
                                ("spoiler", Value::Bool(false)),
                            ])]),
                        ),
                    ])]),
                ),
            ]);
            let action = obj(vec![
                ("kind", text_value("send")),
                ("channel", text_value("123456789012345678")),
                (
                    "payload",
                    obj(vec![
                        ("layout", layout),
                        (
                            "attachments",
                            Value::list(vec![made.clone()]),
                        ),
                        (
                            "allow_mentions",
                            Value::list(Vec::new()),
                        ),
                    ]),
                ),
            ]);
            let (channel, message) =
                execute_action_free(&state, &mut target, &action)
                    .expect("mock send");
            assert_eq!(channel, "123456789012345678");
            assert_eq!(message, "999999999999999999");
            let raw = server.join().expect("server");
            let text = String::from_utf8_lossy(&raw).to_string();
            assert!(
                text.starts_with(
                    "POST /channels/123456789012345678/messages"
                ),
                "{}",
                &text[..text.len().min(200)]
            );
            assert!(text.contains("payload_json"), "{}", text);
            assert!(text.contains("\"flags\":32768"), "{}", text);
            assert!(text.contains("\"type\":12"), "{}", text);
            assert!(
                text.contains("attachment://card.png"),
                "{}",
                text
            );
            assert!(text.contains("card.png"), "{}", text);
            // 💡 添付の実バイト列（PNG署名）が入っている
            assert!(
                raw.windows(8)
                    .any(|window| window == b"\x89PNG\r\n\x1a\n")
            );
        });
        match previous {
            Some(value) => env::set_var("SABA_AUDIO_DIR", value),
            None => env::remove_var("SABA_AUDIO_DIR"),
        }
        let _ = fs::remove_dir_all(&dir);
        if let Err(payload) = result {
            std::panic::resume_unwind(payload);
        }
    }

}
