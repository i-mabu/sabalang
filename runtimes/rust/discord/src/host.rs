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
    // 💡 メンバーの直前状態（GUILD_MEMBER_UPDATEのbefore用、キー=ギルド:ユーザー）
    member_cache: HashMap<String, Value>,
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
            member_cache: HashMap::new(),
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

// 💡 チャンネル種別番号を名前へ（Python版discord.pyのChannelType名）
fn channel_type_name(raw: &Value) -> String {
    match raw.as_num().map(|n| n as i64) {
        Some(0) => "text".to_string(),
        Some(1) => "private".to_string(),
        Some(2) => "voice".to_string(),
        Some(3) => "group".to_string(),
        Some(4) => "category".to_string(),
        Some(5) => "news".to_string(),
        Some(10) => "news_thread".to_string(),
        Some(11) => "public_thread".to_string(),
        Some(12) => "private_thread".to_string(),
        Some(13) => "stage_voice".to_string(),
        Some(14) => "directory".to_string(),
        Some(15) => "forum".to_string(),
        Some(16) => "media".to_string(),
        _ => {
            let text = to_text(raw);
            // 💡 旧表記で渡ってきてもPython版の名前にそろえる
            match text.as_str() {
                "" => "text".to_string(),
                "dm" => "private".to_string(),
                "group_dm" => "group".to_string(),
                "announcement" => "news".to_string(),
                "announcement_thread" => "news_thread".to_string(),
                "stage" => "stage_voice".to_string(),
                _ => text,
            }
        }
    }
}

// 💡 チャンネル種別名を番号へ（create_channelの種別引数用）
fn channel_type_code(name: &str) -> Option<i64> {
    Some(match name {
        "text" => 0,
        "private" | "dm" => 1,
        "voice" => 2,
        "group" | "group_dm" => 3,
        "category" => 4,
        "news" | "announcement" => 5,
        "news_thread" | "announcement_thread" => 10,
        "public_thread" => 11,
        "private_thread" => 12,
        "stage_voice" | "stage" => 13,
        "directory" => 14,
        "forum" => 15,
        "media" => 16,
        _ => return None,
    })
}

// 💡 権限上書き1件をPython版と同じ形にする
fn overwrite_record(item: &Value, target_name: &str) -> Value {
    let target_id = {
        let id = field_text(item, "id");
        if id.is_empty() {
            field_text(item, "target_id")
        } else {
            id
        }
    };
    // 💡 typeは0=ロール、1=メンバー。target_type文字列があれば優先する
    let type_code = match field_text(item, "target_type").as_str() {
        "member" => 1,
        "role" => 0,
        _ => field(item, "type").as_num().unwrap_or(0.0) as i64,
    };
    let names = |key: &str| -> Value {
        let value = field(item, key);
        if value.is_list() {
            // 💡 既に権限名リストならそのまま使う
            return value;
        }
        Value::list(
            permission_names(&to_text(&value))
                .iter()
                .map(|name| text_value(name))
                .collect(),
        )
    };
    obj(vec![
        ("target_id", text_value(&target_id)),
        (
            "target_type",
            text_value(if type_code == 1 {
                "member"
            } else {
                "role"
            }),
        ),
        ("target_name", text_value(target_name)),
        ("allow", names("allow")),
        ("deny", names("deny")),
        // 💡 旧形（id・数値type）で読むコード向けの互換項目
        ("id", text_value(&target_id)),
        ("type", Value::Num(type_code as f64)),
    ])
}

// 💡 チャンネルのメンバー一覧をレコードにする（生メンバー・ユーザー・ID混在可）
fn channel_members_record(raw: &Value, guild: &Value) -> Vec<Value> {
    let mut members = Vec::new();
    for item in list_field(raw, "members") {
        if item.is_object() {
            let user = field(&item, "user");
            if user.is_object() {
                members.push(member_record(&item, &user, guild));
            } else if item.get("username").is_some()
                || item.get("mention").is_some()
            {
                // 💡 既にレコード化済み・ユーザー生データはそのまま寄せる
                if item.get("username").is_some() {
                    members.push(Bot::user_context(&item));
                } else {
                    members.push(item.clone());
                }
            } else if !field_text(&item, "id").is_empty() {
                members.push(Bot::user_context(&item));
            }
        } else {
            let id = to_text(&item);
            if !id.is_empty() {
                members.push(Bot::user_context(
                    &obj(vec![("id", text_value(&id))]),
                ));
            }
        }
    }
    members
}

// 💡 Discordチャンネルをレコードにする
fn channel_record(raw: &Value) -> Value {
    channel_record_in(raw, &Value::Null)
}

// 💡 ギルド生データ付きでチャンネルをレコードにする（上書き先名・メンバー補完用）
fn channel_record_in(raw: &Value, guild: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    // 💡 既にレコード形（overwritesがtarget_id形）なら権限名を保つ
    let raw_overwrites = if raw.get("permission_overwrites").is_some() {
        list_field(raw, "permission_overwrites")
    } else {
        list_field(raw, "overwrites")
    };
    let overwrites: Vec<Value> = raw_overwrites
        .iter()
        .map(|item| {
            let target_id = {
                let id = field_text(item, "id");
                if id.is_empty() {
                    field_text(item, "target_id")
                } else {
                    id
                }
            };
            let mut target_name = field_text(item, "target_name");
            if target_name.is_empty() && guild.is_object() {
                for role in list_field(guild, "roles") {
                    if field_text(&role, "id") == target_id {
                        target_name = field_text(&role, "name");
                    }
                }
                if target_name.is_empty() {
                    for member in list_field(guild, "members") {
                        let user = field(&member, "user");
                        if field_text(&user, "id") == target_id {
                            target_name =
                                field_text(&user, "username");
                        }
                    }
                }
            }
            overwrite_record(item, &target_name)
        })
        .collect();
    let parent_id = {
        let id = field_text(raw, "parent_id");
        if id.is_empty() {
            field_text(raw, "category_id")
        } else {
            id
        }
    };
    let type_name = channel_type_name(&field(raw, "type"));
    let is_thread = matches!(
        type_name.as_str(),
        "news_thread" | "public_thread" | "private_thread"
    );
    // 💡 parentは生データがあればそれを、無ければIDだけの最小形を入れる
    let parent_raw = field(raw, "parent");
    let parent = if parent_raw.is_object()
        && !field_text(&parent_raw, "id").is_empty()
    {
        if parent_raw.get("permission_overwrites").is_some()
            || parent_raw.get("type").is_some()
        {
            channel_record_in(&parent_raw, guild)
        } else {
            parent_raw.clone()
        }
    } else if parent_id.is_empty() {
        Value::Null
    } else {
        obj(vec![
            ("id", text_value(&parent_id)),
            ("name", text_value("")),
            (
                "type",
                text_value(if is_thread { "text" } else { "category" }),
            ),
            ("mention", text_value(&format!("<#{}>", parent_id))),
            ("guild_id", text_value(&field_text(raw, "guild_id"))),
            ("members", Value::list(Vec::new())),
            ("member_count", Value::Num(0.0)),
            ("category_id", text_value("")),
            ("parent_id", Value::Null),
            ("parent", Value::Null),
            ("category", Value::Null),
        ])
    };
    // 💡 スレッドのcategory_idは親チャンネルの所属カテゴリーです
    // 💡 （discord.pyのThread.category_idと同じ。親チャンネルIDを入れると
    // 💡 カテゴリー別ログ振り分けが一致しなくなります）
    let category_id = if is_thread {
        let from_parent = {
            let id = field_text(&parent_raw, "parent_id");
            if id.is_empty() {
                field_text(&parent_raw, "category_id")
            } else {
                id
            }
        };
        if !from_parent.is_empty() {
            from_parent
        } else if guild.is_object() {
            list_field(guild, "channels")
                .iter()
                .find(|channel| field_text(channel, "id") == parent_id)
                .map(|channel| field_text(channel, "parent_id"))
                .unwrap_or_default()
        } else {
            String::new()
        }
    } else {
        parent_id.clone()
    };
    let category = if is_thread {
        if category_id.is_empty() {
            Value::Null
        } else if guild.is_object() {
            list_field(guild, "channels")
                .iter()
                .find(|channel| field_text(channel, "id") == category_id)
                .map(|channel| channel_record_in(channel, guild))
                .unwrap_or_else(|| {
                    obj(vec![
                        ("id", text_value(&category_id)),
                        ("name", text_value("")),
                        ("type", text_value("category")),
                        (
                            "mention",
                            text_value(&format!("<#{}>", category_id)),
                        ),
                    ])
                })
        } else {
            obj(vec![
                ("id", text_value(&category_id)),
                ("name", text_value("")),
                ("type", text_value("category")),
                ("mention", text_value(&format!("<#{}>", category_id))),
            ])
        }
    } else {
        parent.clone()
    };
    let members = channel_members_record(raw, guild);
    let member_count = match field(raw, "member_count").as_num() {
        Some(count) if count > 0.0 || members.is_empty() => count,
        _ => members.len() as f64,
    };
    let guild_id = field_text(raw, "guild_id");
    let channel_id = field_text(raw, "id");
    // 💡 スレッド所有者はowner_idから解決する（メンバーキャッシュに
    // 💡 無くてもIDだけの最小レコードを入れ、作った人が不明に
    // 💡 ならないようにする。Bot自身が作ったスレッドも同じ）
    let owner_id_text = field_text(raw, "owner_id");
    let owner = if field(raw, "owner").is_object()
        && !field_text(&field(raw, "owner"), "id").is_empty()
    {
        field(raw, "owner")
    } else if owner_id_text.is_empty() {
        Value::Null
    } else {
        let found = list_field(guild, "members")
            .into_iter()
            .find(|member| {
                let user = field(member, "user");
                let uid = if user.is_object() {
                    field_text(&user, "id")
                } else {
                    field_text(member, "id")
                };
                uid == owner_id_text
            });
        match found {
            Some(member) => {
                let user = field(&member, "user");
                if user.is_object() {
                    member_record(&member, &user, guild)
                } else {
                    member.clone()
                }
            }
            None => Bot::user_context(&obj(vec![(
                "id",
                text_value(&owner_id_text),
            )])),
        }
    };
    let jump_url = if channel_id.is_empty() {
        String::new()
    } else if guild_id.is_empty() {
        format!(
            "https://discord.com/channels/@me/{}",
            channel_id
        )
    } else {
        format!(
            "https://discord.com/channels/{}/{}",
            guild_id, channel_id
        )
    };
    let slowmode = field(raw, "rate_limit_per_user")
        .as_num()
        .unwrap_or_else(|| {
            field(raw, "slowmode").as_num().unwrap_or(0.0)
        });
    let record = obj(vec![
        ("id", text_value(&channel_id)),
        ("name", text_value(&field_text(raw, "name"))),
        ("type", text_value(&type_name)),
        (
            "parent_id",
            if parent_id.is_empty() {
                Value::Null
            } else {
                text_value(&parent_id)
            },
        ),
        // 💡 Python版category_idは文字列（無ければ空文字）
        ("category_id", text_value(&category_id)),
        ("parent", parent),
        ("category", category),
        (
            "mention",
            text_value(&format!("<#{}>", channel_id)),
        ),
        (
            "position",
            Value::Num(field(raw, "position").as_num().unwrap_or(0.0)),
        ),
        ("topic", text_value(&field_text(raw, "topic"))),
        (
            "voice",
            Value::Bool(matches!(
                type_name.as_str(),
                "voice" | "stage_voice"
            )),
        ),
        ("guild_id", text_value(&guild_id)),
        ("overwrites", Value::list(overwrites)),
        ("nsfw", Value::Bool(bool_field(raw, "nsfw"))),
        ("slowmode", Value::Num(slowmode)),
        ("slowmode_delay", Value::Num(slowmode)),
        ("members", Value::list(members)),
        ("member_count", Value::Num(member_count)),
        ("jump_url", text_value(&jump_url)),
        (
            "owner_id",
            text_value(&field_text(raw, "owner_id")),
        ),
        ("owner", owner),
        (
            "archived",
            Value::Bool(
                bool_field(raw, "archived")
                    || bool_field(&field(raw, "thread_metadata"), "archived"),
            ),
        ),
        (
            "locked",
            Value::Bool(
                bool_field(raw, "locked")
                    || bool_field(&field(raw, "thread_metadata"), "locked"),
            ),
        ),
        (
            "private",
            Value::Bool(type_name == "private_thread"),
        ),
        (
            "auto_archive_duration",
            Value::Num(
                field(&field(raw, "thread_metadata"), "auto_archive_duration")
                    .as_num()
                    .unwrap_or_else(|| {
                        field(raw, "auto_archive_duration")
                            .as_num()
                            .unwrap_or(0.0)
                    }),
            ),
        ),
        (
            "message_count",
            Value::Num(
                field(raw, "message_count").as_num().unwrap_or(0.0),
            ),
        ),
        (
            "applied_tags",
            Value::list(list_field(raw, "applied_tags")),
        ),
        (
            "available_tags",
            Value::list(
                list_field(raw, "available_tags")
                    .iter()
                    .map(|tag| {
                        generic_record(tag, &field_text(tag, "name"))
                    })
                    .collect(),
            ),
        ),
        ("kind", text_value("channel")),
    ]);
    record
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

// 💡 ファイル名の拡張子（ドットなし・小文字）
fn filename_extension(filename: &str) -> String {
    let base = filename.replace('\\', "/");
    let base = base.rsplit('/').next().unwrap_or("");
    match base.rsplit_once('.') {
        Some((_, ext)) if !ext.is_empty() => {
            ext.to_ascii_lowercase()
        }
        _ => String::new(),
    }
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
    let extension = filename_extension(&filename);
    // 💡 Python版media.pyと同じ拡張子分類
    let is_image = matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp"
    );
    let is_video = matches!(
        extension.as_str(),
        "mp4" | "webm" | "mov" | "m4v"
    );
    let is_audio = matches!(
        extension.as_str(),
        "mp3" | "wav" | "ogg" | "opus" | "m4a" | "flac" | "webm"
    );
    let url = field_text(raw, "url");
    let proxy_url = {
        let proxy = field_text(raw, "proxy_url");
        if proxy.is_empty() {
            url.clone()
        } else {
            proxy
        }
    };
    obj(vec![
        ("id", text_value(&field_text(raw, "id"))),
        ("name", text_value(&filename)),
        ("filename", text_value(&filename)),
        ("url", text_value(&url)),
        ("proxy_url", text_value(&proxy_url)),
        (
            "size",
            Value::Num(field(raw, "size").as_num().unwrap_or(0.0)),
        ),
        (
            "width",
            Value::Num(field(raw, "width").as_num().unwrap_or(0.0)),
        ),
        (
            "height",
            Value::Num(field(raw, "height").as_num().unwrap_or(0.0)),
        ),
        (
            "spoiler",
            Value::Bool(
                filename.starts_with("SPOILER_")
                    || bool_field(raw, "spoiler"),
            ),
        ),
        ("description", text_value(&field_text(raw, "description"))),
        (
            "content_type",
            text_value(&field_text(raw, "content_type")),
        ),
        ("extension", text_value(&extension)),
        ("is_image", Value::Bool(is_image)),
        ("is_video", Value::Bool(is_video)),
        ("is_audio", Value::Bool(is_audio)),
        ("is_gif", Value::Bool(extension == "gif")),
        (
            "ephemeral",
            Value::Bool(bool_field(raw, "ephemeral")),
        ),
        (
            "duration_seconds",
            Value::Num(
                field(raw, "duration_secs")
                    .as_num()
                    .unwrap_or_else(|| {
                        field(raw, "duration_seconds")
                            .as_num()
                            .unwrap_or(0.0)
                    }),
            ),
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
    let channel = field(raw, "channel");
    let inviter = field(raw, "inviter");
    let guild = field(raw, "guild");
    let guild_id = {
        let id = field_text(&guild, "id");
        if id.is_empty() {
            field_text(raw, "guild_id")
        } else {
            id
        }
    };
    let channel_id = {
        let id = field_text(&channel, "id");
        if id.is_empty() {
            field_text(raw, "channel_id")
        } else {
            id
        }
    };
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
        (
            "url",
            text_value(&if code.is_empty() {
                String::new()
            } else {
                format!("https://discord.gg/{}", code)
            }),
        ),
        ("guild_id", text_value(&guild_id)),
        ("channel_id", text_value(&channel_id)),
        (
            "inviter_id",
            text_value(&field_text(&inviter, "id")),
        ),
        (
            "created_at",
            text_value(&field_text(raw, "created_at")),
        ),
        (
            "expires_at",
            text_value(&field_text(raw, "expires_at")),
        ),
        (
            "channel",
            if channel.is_object() {
                let copied = channel.deep_clone();
                if copied.get("guild_id").is_none() {
                    copied.set("guild_id", text_value(&guild_id));
                }
                channel_record(&copied)
            } else if channel_id.is_empty() {
                Value::Null
            } else {
                channel_record(&obj(vec![
                    ("id", text_value(&channel_id)),
                    ("guild_id", text_value(&guild_id)),
                ]))
            },
        ),
        (
            "inviter",
            if inviter.is_object() {
                Bot::user_context(&inviter)
            } else {
                Value::Null
            },
        ),
        ("kind", text_value("invite")),
    ]);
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

// 📌 メッセージキャッシュ（編集・削除ログの旧本文用）
// 💡 Gateway受信・REST取得・送信応答の全経路がmessage_recordを通るため、
// 💡 そこで覚える。MESSAGE_UPDATEの部分ペイロード（author無し）は覚えない
thread_local! {
    static MESSAGE_CACHE: RefCell<(
        HashMap<String, Value>,
        std::collections::VecDeque<String>,
    )> = RefCell::new((HashMap::new(), std::collections::VecDeque::new()));
}

// 💡 メッセージ生データをキャッシュへ入れる（上限1000件・古い順に捨てる）
fn cache_message_raw(raw: &Value) {
    if !raw.is_object() {
        return;
    }
    let id = field_text(raw, "id");
    let channel_id = field_text(raw, "channel_id");
    // 💡 authorが無い部分ペイロードで旧本文を上書きしない
    if id.is_empty()
        || channel_id.is_empty()
        || !field(raw, "author").is_object()
    {
        return;
    }
    let key = format!("{}:{}", channel_id, id);
    MESSAGE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if !cache.0.contains_key(&key) {
            cache.1.push_back(key.clone());
        }
        cache.0.insert(key, raw.deep_clone());
        while cache.1.len() > 1000 {
            if let Some(old) = cache.1.pop_front() {
                cache.0.remove(&old);
            }
        }
    });
}

// 💡 キャッシュ済みメッセージ生データを取り出す
fn cached_message_raw(channel_id: &str, message_id: &str) -> Value {
    let key = format!("{}:{}", channel_id, message_id);
    MESSAGE_CACHE.with(|cache| {
        cache
            .borrow()
            .0
            .get(&key)
            .cloned()
            .unwrap_or(Value::Null)
    })
}

// 💡 メッセージIDだけからキャッシュ済みチャンネルIDを引く
// 💡 schedule・reminder文脈にはチャンネルが無いため、edit_messageの
// 💡 編集先解決に使う（送信・取得時にキャッシュへ入っている）
fn cached_channel_for_message(message_id: &str) -> Option<String> {
    MESSAGE_CACHE.with(|cache| {
        let cache = cache.borrow();
        for (key, raw) in cache.0.iter() {
            if key.rsplit(':').next() == Some(message_id) {
                let channel_id = field_text(raw, "channel_id");
                if !channel_id.is_empty() {
                    return Some(channel_id);
                }
            }
        }
        None
    })
}

// 💡 キャッシュからメッセージを消す（削除後）
fn forget_message_raw(channel_id: &str, message_id: &str) {
    let key = format!("{}:{}", channel_id, message_id);
    MESSAGE_CACHE.with(|cache| {
        cache.borrow_mut().0.remove(&key);
    });
}

// 💡 部分ペイロードをキャッシュ済み生データへ重ねる（MESSAGE_UPDATE用）
fn merge_message_raw(base: &Value, patch: &Value) -> Value {
    if !base.is_object() {
        return patch.deep_clone();
    }
    let merged = base.deep_clone();
    for (key, value) in patch.entries() {
        merged.set(&key, value);
    }
    merged
}

// 💡 GUILD_CREATE全体をギルドレコードにする
fn guild_record(raw: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    let guild_id = field_text(raw, "id");
    // 💡 VC参加者をvoice_statesからチャンネルへ寄せる（一時VCの人数判定用）
    let mut voice_members: HashMap<String, Vec<Value>> =
        HashMap::new();
    for voice in list_field(raw, "voice_states") {
        let channel_id = field_text(&voice, "channel_id");
        let user_id = field_text(&voice, "user_id");
        if channel_id.is_empty() || user_id.is_empty() {
            continue;
        }
        let member = list_field(raw, "members")
            .into_iter()
            .find(|member| {
                field_text(&field(member, "user"), "id") == user_id
            })
            .unwrap_or_else(|| {
                obj(vec![(
                    "user",
                    obj(vec![("id", text_value(&user_id))]),
                )])
            });
        voice_members
            .entry(channel_id)
            .or_default()
            .push(member);
    }
    let channels: Vec<Value> = list_field(raw, "channels")
        .iter()
        .chain(list_field(raw, "threads").iter())
        .map(|channel| {
            let copied = channel.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            if copied.get("members").is_none() {
                if let Some(members) =
                    voice_members.get(&field_text(&copied, "id"))
                {
                    copied.set(
                        "members",
                        Value::list(members.clone()),
                    );
                }
            }
            // 💡 親カテゴリ名を引けるようparent生データを寄せる
            let parent_id = field_text(&copied, "parent_id");
            if !parent_id.is_empty()
                && !field(&copied, "parent").is_object()
            {
                if let Some(parent) = list_field(raw, "channels")
                    .into_iter()
                    .find(|row| {
                        field_text(row, "id") == parent_id
                    })
                {
                    let parent = parent.deep_clone();
                    parent.set("guild_id", text_value(&guild_id));
                    copied.set("parent", parent);
                }
            }
            channel_record_in(&copied, raw)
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
    let record = obj(vec![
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
    ]);
    if raw.get("invites").is_some() {
        record.set(
            "invites",
            Value::list(
                list_field(raw, "invites")
                    .iter()
                    .map(invite_record)
                    .collect(),
            ),
        );
    }
    record
}

// 💡 Discordメッセージをレコードにする
fn message_record(raw: &Value) -> Value {
    message_record_in(raw, &Value::Null)
}

// 💡 ギルド生データ付きでメッセージをレコードにする（投稿者ロール補完用）
fn message_record_in(raw: &Value, guild: &Value) -> Value {
    if !raw.is_object() {
        return Value::Null;
    }
    // 💡 旧本文を編集・削除ログで使えるよう覚える
    cache_message_raw(raw);
    let author_raw = field(raw, "author");
    let member_raw = field(raw, "member");
    let author = if member_raw.is_object()
        && author_raw.is_object()
    {
        member_record(&member_raw, &author_raw, guild)
    } else if author_raw.is_object()
        && field_text(&author_raw, "username").is_empty()
        && !field_text(&author_raw, "id").is_empty()
        && guild.is_object()
    {
        // 💡 IDだけの投稿者はギルドメンバーから名前を補う
        // 💡 （Bot自身の投稿が名前不明になる穴を塞ぐ）
        let author_id = field_text(&author_raw, "id");
        let found = list_field(guild, "members")
            .into_iter()
            .find(|member| {
                let user = field(member, "user");
                let uid = if user.is_object() {
                    field_text(&user, "id")
                } else {
                    field_text(member, "id")
                };
                uid == author_id
            });
        match found {
            Some(member) => {
                let user = field(&member, "user");
                if user.is_object() {
                    member_record(&member, &user, guild)
                } else {
                    member.clone()
                }
            }
            None => Bot::user_context(&author_raw),
        }
    } else {
        Bot::user_context(&author_raw)
    };
    let attachments: Vec<Value> = list_field(raw, "attachments")
        .iter()
        .map(attachment_record)
        .collect();
    let embeds = embed_list(raw);
    let mentions: Vec<Value> = list_field(raw, "mentions")
        .iter()
        .map(|user| {
            // 💡 mentions内のmember（ロール付き）があれば寄せる
            let member = field(user, "member");
            if member.is_object() {
                member_record(&member, user, guild)
            } else {
                Bot::user_context(user)
            }
        })
        .collect();
    let role_mentions: Vec<Value> = list_field(raw, "mention_roles")
        .iter()
        .map(|role_id| {
            let id = to_text(role_id);
            let found = list_field(guild, "roles")
                .into_iter()
                .find(|role| field_text(role, "id") == id);
            match found {
                Some(role) => role_record(&role),
                None => obj(vec![
                    ("id", text_value(&id)),
                    ("name", text_value("")),
                    (
                        "mention",
                        text_value(&format!("<@&{}>", id)),
                    ),
                    ("kind", text_value("role")),
                ]),
            }
        })
        .collect();
    let channel_mentions: Vec<Value> =
        list_field(raw, "mention_channels")
            .iter()
            .map(|channel| {
                let copied = channel.deep_clone();
                if copied.get("guild_id").is_none() {
                    copied.set(
                        "guild_id",
                        text_value(&field_text(raw, "guild_id")),
                    );
                }
                channel_record_in(&copied, guild)
            })
            .collect();
    let reference = field(raw, "message_reference");
    let reference_id = {
        let id = field_text(&reference, "message_id");
        if id.is_empty() {
            field_text(raw, "reference_id")
        } else {
            id
        }
    };
    let guild_id = field_text(raw, "guild_id");
    let channel_id = field_text(raw, "channel_id");
    let message_id = field_text(raw, "id");
    let jump_url = if message_id.is_empty()
        || channel_id.is_empty()
    {
        String::new()
    } else if guild_id.is_empty() {
        format!(
            "https://discord.com/channels/@me/{}/{}",
            channel_id, message_id
        )
    } else {
        format!(
            "https://discord.com/channels/{}/{}/{}",
            guild_id, channel_id, message_id
        )
    };
    let edited_at = field_text(raw, "edited_timestamp");
    let record = obj(vec![
        ("id", text_value(&message_id)),
        ("content", text_value(&field_text(raw, "content"))),
        ("author", author),
        ("channel_id", text_value(&channel_id)),
        ("guild_id", text_value(&guild_id)),
        (
            "attachment_count",
            Value::Num(attachments.len() as f64),
        ),
        ("attachments", Value::list(attachments)),
        ("embed_count", Value::Num(embeds.len() as f64)),
        ("embeds", Value::list(embeds)),
        ("created_at", text_value(&field_text(raw, "timestamp"))),
        ("edited_at", text_value(&edited_at)),
        ("edited", Value::Bool(!edited_at.is_empty())),
        ("pinned", Value::Bool(bool_field(raw, "pinned"))),
        ("mention_count", Value::Num(mentions.len() as f64)),
        ("mentions", Value::list(mentions)),
        ("role_mentions", Value::list(role_mentions)),
        ("channel_mentions", Value::list(channel_mentions)),
        (
            "mention_everyone",
            Value::Bool(bool_field(raw, "mention_everyone")),
        ),
        ("reference_id", text_value(&reference_id)),
        (
            "webhook_id",
            text_value(&field_text(raw, "webhook_id")),
        ),
        ("jump_url", text_value(&jump_url)),
        (
            "type",
            text_value(match field(raw, "type").as_num().map(|n| n as i64) {
                Some(1) => "recipient_add",
                Some(2) => "recipient_remove",
                Some(3) => "call",
                Some(4) => "channel_name_change",
                Some(5) => "channel_icon_change",
                Some(6) => "pins_add",
                Some(7) => "new_member",
                Some(8) => "premium_guild_subscription",
                Some(9) => "premium_guild_tier_1",
                Some(10) => "premium_guild_tier_2",
                Some(11) => "premium_guild_tier_3",
                Some(12) => "channel_follow_add",
                Some(14) => "guild_discovery_disqualified",
                Some(15) => "guild_discovery_requalified",
                Some(18) => "thread_created",
                Some(19) => "reply",
                Some(20) => "chat_input_command",
                Some(21) => "thread_starter_message",
                Some(22) => "guild_invite_reminder",
                Some(23) => "context_menu_command",
                Some(24) => "auto_moderation_action",
                Some(25) => "role_subscription_purchase",
                Some(26) => "interaction_premium_upsell",
                Some(27) => "stage_start",
                Some(28) => "stage_end",
                Some(29) => "stage_speaker",
                Some(31) => "stage_topic",
                Some(32) => "guild_application_premium_subscription",
                _ => "default",
            }),
        ),
        ("tts", Value::Bool(bool_field(raw, "tts"))),
        ("kind", text_value("message")),
    ]);
    let referenced = field(raw, "referenced_message");
    if referenced.is_object() {
        let copied = referenced.deep_clone();
        if copied.get("guild_id").is_none() {
            copied.set("guild_id", text_value(&guild_id));
        }
        let referenced_record = message_record_in(&copied, guild);
        record.set("referenced_message", referenced_record.clone());
        record.set("reference", referenced_record);
    } else {
        record.set("referenced_message", Value::Null);
        record.set("reference", Value::Null);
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

// 💡 チャンネル引数（レコード・ID・名前）をIDへ解決する
fn resolve_channel_id_arg(
    state: &LiveState,
    value: &Value,
    fallback: &str,
) -> String {
    let id = arg_id(value);
    if is_id(&id) {
        return id;
    }
    if !id.is_empty() {
        if let Some(found) = state.channels_by_name.get(&id) {
            return found.clone();
        }
        // 💡 名前で引けない文字列はそのまま返さず文脈へ倒す
        if value.is_object() {
            return fallback.to_string();
        }
    }
    fallback.to_string()
}

// 💡 共有状態のキャッシュで補ったチャンネルレコードを作る
fn channel_record_state(
    state: &LiveState,
    raw: &Value,
    guild_id: &str,
) -> Value {
    let mut copied = raw.deep_clone();
    if !copied.is_object() {
        copied = Value::empty_object();
    }
    let channel_id = field_text(&copied, "id");
    // 💡 IDだけのレコードはキャッシュの生データで補う
    if copied.get("type").is_none() && !channel_id.is_empty() {
        if let Some(cached) = state.channel_cache.get(&channel_id) {
            let merged = cached.deep_clone();
            for (key, value) in copied.entries() {
                if !to_text(&value).is_empty()
                    || merged.get(&key).is_none()
                {
                    merged.set(&key, value);
                }
            }
            copied = merged;
        }
    }
    if field_text(&copied, "guild_id").is_empty()
        && !guild_id.is_empty()
    {
        copied.set("guild_id", text_value(guild_id));
    }
    // 💡 親カテゴリの生データを寄せてparent.name等を読めるようにする
    let parent_id = field_text(&copied, "parent_id");
    if !parent_id.is_empty()
        && !field(&copied, "parent").is_object()
    {
        if let Some(parent) = state.channel_cache.get(&parent_id) {
            copied.set("parent", parent.deep_clone());
        }
    }
    // 💡 VC参加者をvoice_statesから寄せる（一時VC誤削除・人数判定用）
    // 🔐 membersが空リストで残っていても補います（空のまま人数判定へ
    // 🔐 渡すと、入室中のVCが空に見えて誤削除の原因になります。
    // 🔐 既存分は消さず、voice_states分を足すだけの安全側の合流です）
    let is_voice_channel = matches!(
        channel_type_name(&field(&copied, "type")).as_str(),
        "voice" | "stage_voice"
    );
    if (copied.get("members").is_none() || is_voice_channel)
        && !channel_id.is_empty()
    {
        let guild_raw = state
            .guild_cache
            .get(guild_id)
            .cloned()
            .unwrap_or(Value::Null);
        let mut members = list_field(&copied, "members");
        let mut known_ids: Vec<String> = members
            .iter()
            .map(|member| {
                let user_id = field_text(&field(member, "user"), "id");
                if user_id.is_empty() {
                    field_text(member, "id")
                } else {
                    user_id
                }
            })
            .collect();
        for (key, voice) in &state.voice_states {
            if field_text(voice, "channel_id") != channel_id {
                continue;
            }
            let user_id = field_text(voice, "user_id");
            if user_id.is_empty() || known_ids.contains(&user_id) {
                continue;
            }
            known_ids.push(user_id.clone());
            // 💡 キーはギルド:ユーザー。別ギルドの同名VCは混ぜない
            if !guild_id.is_empty()
                && !key.starts_with(&format!("{}:", guild_id))
            {
                continue;
            }
            let member = list_field(&guild_raw, "members")
                .into_iter()
                .find(|member| {
                    field_text(&field(member, "user"), "id")
                        == user_id
                })
                .or_else(|| {
                    state
                        .member_cache
                        .get(&format!("{}:{}", guild_id, user_id))
                        .cloned()
                })
                .unwrap_or_else(|| {
                    obj(vec![(
                        "user",
                        obj(vec![("id", text_value(&user_id))]),
                    )])
                });
            members.push(member);
        }
        if !members.is_empty()
            || matches!(
                channel_type_name(&field(&copied, "type")).as_str(),
                "voice" | "stage_voice"
            )
        {
            copied.set("members", Value::list(members));
        }
    }
    let guild_raw = state
        .guild_cache
        .get(guild_id)
        .cloned()
        .unwrap_or(Value::Null);
    channel_record_in(&copied, &guild_raw)
}

// 💡 メッセージ引数から所属チャンネルIDを取る（無ければ文脈）
fn message_channel_id_arg(value: &Value, fallback: &str) -> String {
    if value.is_object() {
        let channel_id = field_text(value, "channel_id");
        if is_id(&channel_id) {
            return channel_id;
        }
        let channel = field(value, "channel");
        let channel_id = arg_id(&channel);
        if is_id(&channel_id) {
            return channel_id;
        }
    }
    fallback.to_string()
}

// 💡 権限上書きの対象種別を判定する（0=ロール、1=メンバー）
fn overwrite_target_type(
    guild_raw: &Value,
    guild_id: &str,
    target: &Value,
) -> i64 {
    let target_id = arg_id(target);
    // 💡 @everyoneロールはギルドIDと同値
    if !guild_id.is_empty() && target_id == guild_id {
        return 0;
    }
    if target.is_object() {
        let kind = field_text(target, "kind");
        if kind == "role" {
            return 0;
        }
        if kind == "member" || kind == "user" {
            return 1;
        }
        let mention = field_text(target, "mention");
        if mention.starts_with("<@&") {
            return 0;
        }
        if mention.starts_with("<@") {
            return 1;
        }
        // 💡 ロールレコードはpermissions・position・colorを持ちusernameを持たない
        if target.get("username").is_some()
            || target.get("role_ids").is_some()
            || target.get("bot").is_some()
        {
            return 1;
        }
        if target.get("permissions").is_some()
            && target.get("position").is_some()
        {
            return 0;
        }
    }
    // 💡 IDだけのときはギルドキャッシュのロール・メンバーで判定する
    for role in list_field(guild_raw, "roles") {
        if field_text(&role, "id") == target_id {
            return 0;
        }
    }
    for member in list_field(guild_raw, "members") {
        if field_text(&field(&member, "user"), "id") == target_id {
            return 1;
        }
    }
    // 💡 判定できないIDはメンバーとして送る（ロールIDなら上のキャッシュで拾える）
    1
}

// 📌 招待追跡（Python版runtime._invite_builtinと同じ意味論）
// 💡 招待一覧レコードからスナップショットを作る
fn invite_snapshot_of(invites: &[Value]) -> Value {
    let snapshot = Value::empty_object();
    for invite in invites {
        let code = field_text(invite, "code");
        if code.is_empty() {
            continue;
        }
        let inviter_id = {
            let id = field_text(invite, "inviter_id");
            if id.is_empty() {
                field_text(&field(invite, "inviter"), "id")
            } else {
                id
            }
        };
        let channel_id = {
            let id = field_text(invite, "channel_id");
            if id.is_empty() {
                field_text(&field(invite, "channel"), "id")
            } else {
                id
            }
        };
        snapshot.set(
            &code,
            obj(vec![
                (
                    "uses",
                    Value::Num(
                        field(invite, "uses").as_num().unwrap_or(0.0),
                    ),
                ),
                ("inviter_id", text_value(&inviter_id)),
                ("channel_id", text_value(&channel_id)),
            ]),
        );
    }
    snapshot
}

// 💡 スナップショット差分から参加経路を特定する（増えた招待が1件だけのとき）
fn invite_join_record(
    guild_id: &str,
    member_id: &str,
    before: &Value,
    after: &Value,
    joined_at: &str,
) -> Value {
    let mut increased: Vec<String> = Vec::new();
    for (code, info) in after.entries() {
        let before_uses = field(before, &code)
            .get("uses")
            .and_then(|value| value.as_num())
            .unwrap_or(0.0);
        let after_uses =
            field(&info, "uses").as_num().unwrap_or(0.0);
        if after_uses > before_uses {
            increased.push(code);
        }
    }
    let vanished = before
        .entries()
        .iter()
        .any(|(code, _)| after.get(code).is_none());
    let known = increased.len() == 1 && !vanished;
    let code = if known {
        increased[0].clone()
    } else {
        String::new()
    };
    let inviter_id = if known {
        field_text(&field(after, &code), "inviter_id")
    } else {
        String::new()
    };
    obj(vec![
        ("guild_id", text_value(guild_id)),
        ("member_id", text_value(member_id)),
        ("inviter_id", text_value(&inviter_id)),
        ("code", text_value(&code)),
        ("known", Value::Bool(known)),
        ("joined_at", text_value(joined_at)),
        ("left_at", text_value("")),
        ("present", Value::Bool(true)),
    ])
}

// 💡 招待実績を集計する（Python版invite_statsと同じ並び）
fn invite_stats_of(
    records: &[(String, Value)],
    guild_id: &str,
) -> Vec<Value> {
    let mut stats: Vec<Value> = Vec::new();
    for (scope_id, record) in records {
        if !scope_id.starts_with(&format!("{}:", guild_id))
            || !record.is_object()
        {
            continue;
        }
        let inviter_id = field_text(record, "inviter_id");
        let entry = match stats.iter().find(|entry| {
            field_text(entry, "inviter_id") == inviter_id
        }) {
            Some(entry) => entry.clone(),
            None => {
                let entry = obj(vec![
                    ("inviter_id", text_value(&inviter_id)),
                    ("joins", Value::Num(0.0)),
                    ("leaves", Value::Num(0.0)),
                    ("current", Value::Num(0.0)),
                    ("net", Value::Num(0.0)),
                ]);
                stats.push(entry.clone());
                entry
            }
        };
        let joins =
            field(&entry, "joins").as_num().unwrap_or(0.0) + 1.0;
        entry.set("joins", Value::Num(joins));
        if bool_field(record, "present") {
            let current = field(&entry, "current")
                .as_num()
                .unwrap_or(0.0)
                + 1.0;
            entry.set("current", Value::Num(current));
        } else {
            let leaves = field(&entry, "leaves")
                .as_num()
                .unwrap_or(0.0)
                + 1.0;
            entry.set("leaves", Value::Num(leaves));
        }
        let current =
            field(&entry, "current").as_num().unwrap_or(0.0);
        entry.set("net", Value::Num(current));
    }
    stats.sort_by(|a, b| {
        let key = |entry: &Value| {
            (
                -(field(entry, "current").as_num().unwrap_or(0.0)
                    as i64),
                -(field(entry, "joins").as_num().unwrap_or(0.0)
                    as i64),
                field_text(entry, "inviter_id"),
            )
        };
        key(a).cmp(&key(b))
    });
    stats
}

// 💡 監査ログ理由をヘッダへ載せられる形に符号化します
// 💡 DiscordはURL符号化した理由を受け付けます。日本語等をそのまま
// 💡 ヘッダへ入れるとHTTP層が値として受け付けず、操作自体が失敗します
fn encode_audit_reason(reason: &str) -> String {
    let mut encoded = String::new();
    for ch in reason.chars().take(512) {
        let mut buf = [0u8; 4];
        for byte in ch.encode_utf8(&mut buf).bytes() {
            if byte.is_ascii_alphanumeric()
                || matches!(byte, b'-' | b'_' | b'.' | b'~')
            {
                encoded.push(byte as char);
            } else {
                encoded.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    encoded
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
        let encoded = encode_audit_reason(reason);
        self.request_headers(
            method,
            path,
            body,
            &[("X-Audit-Log-Reason", &encoded)],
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
                            v.get("message")?.as_str().map(|m| {
                                match v.get("errors") {
                                    Some(errors) => format!(
                                        "{} {}",
                                        m,
                                        errors
                                            .to_string()
                                            .chars()
                                            .take(500)
                                            .collect::<String>()
                                    ),
                                    None => m.to_string(),
                                }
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

// 💡 素材ファイルの基準ディレクトリ（SABA_AUDIO_DIR優先、無ければ作業ディレクトリ）
fn audio_base_dir() -> PathBuf {
    let configured = env::var("SABA_AUDIO_DIR")
        .unwrap_or_default()
        .trim()
        .to_string();
    audio_base_from(&configured)
}

// 💡 基準ディレクトリ指定を解決する（~展開・相対は作業ディレクトリ基準）
fn audio_base_from(configured: &str) -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if configured.is_empty() {
        return cwd;
    }
    let expanded = if configured == "~" {
        env::var("HOME").unwrap_or_else(|_| configured.to_string())
    } else if let Some(rest) = configured.strip_prefix("~/") {
        match env::var("HOME") {
            Ok(home) => format!("{}/{}", home.trim_end_matches('/'), rest),
            Err(_) => configured.to_string(),
        }
    } else {
        configured.to_string()
    };
    let path = PathBuf::from(expanded);
    if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    }
}

// 🔐 相対パスを基準ディレクトリ配下へ限定する
fn safe_local_path(raw: &str) -> Result<(PathBuf, String), String> {
    safe_local_path_in(&audio_base_dir(), raw)
}

// 🔐 相対パスを指定基準配下へ限定する（シンボリックリンク越えも防ぐ）
fn safe_local_path_in(
    base: &Path,
    raw: &str,
) -> Result<(PathBuf, String), String> {
    if raw.is_empty()
        || raw.contains("://")
        || Path::new(raw).is_absolute()
        || raw.starts_with('~')
    {
        return Err(format!(
            "ファイルはBotフォルダ配下の相対パスで指定してください: {}",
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
                    "Botフォルダの外のファイルは使えません: {}",
                    raw
                ))
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(format!(
            "ファイルはBotフォルダ配下の相対パスで指定してください: {}",
            raw
        ));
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
    let base_full = if base.is_absolute() {
        base.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|_| "作業ディレクトリを読めません。".to_string())?
            .join(base)
    };
    // 💡 基準自体がシンボリックリンクでも実体で比べる
    let base_real = fs::canonicalize(&base_full)
        .unwrap_or_else(|_| base_full.clone());
    let full = base_real.join(&clean);
    if !full.starts_with(&base_real) {
        return Err(format!(
            "Botフォルダの外のファイルは使えません: {}",
            raw
        ));
    }
    // 💡 既存ファイル・既存の親がリンクで外を指していないか確かめる
    let mut probe = full.clone();
    loop {
        if let Ok(real) = fs::canonicalize(&probe) {
            if !real.starts_with(&base_real) {
                return Err(format!(
                    "Botフォルダの外のファイルは使えません: {}",
                    raw
                ));
            }
            break;
        }
        if !probe.pop() {
            break;
        }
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
    let extension = filename_extension(&filename);
    let record = obj(vec![
        ("id", text_value(&clean)),
        ("name", text_value(&filename)),
        ("filename", text_value(&filename)),
        ("url", text_value(&clean)),
        ("size", Value::Num(meta.len() as f64)),
        ("spoiler", Value::Bool(spoiler)),
        ("kind", text_value("local_file")),
        ("path", text_value(&clean)),
        ("extension", text_value(&extension)),
        (
            "is_image",
            Value::Bool(matches!(
                extension.as_str(),
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp"
            )),
        ),
        (
            "is_video",
            Value::Bool(matches!(
                extension.as_str(),
                "mp4" | "webm" | "mov" | "m4v"
            )),
        ),
        (
            "is_audio",
            Value::Bool(matches!(
                extension.as_str(),
                "mp3" | "wav" | "ogg" | "opus" | "m4a" | "flac"
                    | "webm"
            )),
        ),
        ("is_gif", Value::Bool(extension == "gif")),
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
    // 💡 local_file・相対パス指定はBotフォルダ内の複製として扱う（Python版と同じ）
    let local_source = if args[0].is_object() {
        let path = field_text(&args[0], "path");
        if !path.is_empty()
            && !source_url.starts_with("https://")
        {
            path
        } else {
            String::new()
        }
    } else if !source_url.contains("://") {
        source_url.clone()
    } else {
        String::new()
    };
    let host = source_url
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("");
    if local_source.is_empty()
        && host != "cdn.discordapp.com"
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
    // 💡 保存先拡張子の許可リスト（Python版extensions）
    let allowed = list_field(&options, "extensions");
    if !allowed.is_empty() {
        let extension = filename_extension(&clean);
        let ok = allowed.iter().any(|item| {
            to_text(item)
                .trim_start_matches('.')
                .to_ascii_lowercase()
                == extension
        });
        if !ok {
            return Err(
                "保存先の拡張子が extensions に入っていません。"
                    .to_string(),
            );
        }
    }
    let max_size = option_number(&options, 10000000.0, &["max_size"])
        as usize;
    if full.exists() && !bool_field(&options, "overwrite") {
        return Err(format!(
            "保存先が既にあります: {}（overwrite指定で上書きできます）",
            dest_raw
        ));
    }
    if !local_source.is_empty() {
        let (source_full, _) = safe_local_path(&local_source)?;
        let data = fs::read(&source_full).map_err(|_| {
            format!("ファイルが見つかりません: {}", local_source)
        })?;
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
        return local_file_record(
            "local_file",
            &[text_value(&clean)],
        );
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
            let body = message_body(action, kind == "update")?;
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
                // 💡 自分の送信も削除・編集ログで引けるよう覚える
                cache_message_raw(&response);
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
                    cache_message_raw(&response);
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
            cache_message_raw(&response);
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
                        &message_body(action, false)?,
                        action,
                    )?;
                    cache_message_raw(&response);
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
            let channel = target
                .channel_id
                .clone()
                .or_else(|| cached_channel_for_message(&message_id))
                .ok_or_else(|| {
                    "編集先チャンネルが分かりません。".to_string()
                })?;
            if !is_id(&message_id) {
                return Err(format!(
                    "編集先メッセージが分かりません: {}",
                    message_id
                ));
            }
            let body = message_body(action, true)?;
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
            cache_message_raw(&response);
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
        vm: &mut Vm,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Option<Value>> {
        // 💡 メディア実ファイルと外部コマンドはRESTを使わない
        if is_media_builtin(name) {
            return match media_live(name, args) {
                Ok(value) => Ok(Some(value)),
                Err(message) => fail(message),
            };
        }
        if name == "run_external" {
            let bot = field(&vm.ir, "bot");
            return match run_external_live(&bot, args) {
                Ok(value) => Ok(Some(value)),
                Err(message) => fail(message),
            };
        }
        let target = self.take_target();
        // 💡 招待追跡の記録はVMのstore（__invites__）へ永続化する
        let invites = vm.invites();
        let outcome = host_call_live(
            &self.state,
            &invites,
            name,
            args,
            context,
            Some(&target),
        );
        self.put_target(target);
        match outcome {
            Ok(value) => {
                if name.starts_with("invite_") {
                    vm.save_store()?;
                }
                Ok(value)
            }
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
    let mut path = format!(
        "/channels/{}/messages?limit={}",
        path_escape(channel_id),
        limit
    );
    for key in ["before", "after"] {
        let id = arg_id(&field(options, key));
        if is_id(&id) {
            path.push_str(&format!("&{}={}", key, path_escape(&id)));
        }
    }
    let rows = state.borrow().rest.request("GET", &path, None)?;
    // 💡 Python版optionsは from（メンバー）・contains・before・after
    let user_id = {
        let from = arg_id(&field(options, "from"));
        if from.is_empty() {
            let user = arg_id(&field(options, "user"));
            if user.is_empty() {
                option_text(options, &["user_id", "author"])
            } else {
                user
            }
        } else {
            from
        }
    };
    let contains = option_text(options, &["contains", "text"]);
    let now = now_seconds();
    let mut recent: Vec<String> = Vec::new();
    let mut old: Vec<String> = Vec::new();
    for row in rows.items() {
        // 💡 ピン留めは安全側として残す（Python版と同じ）
        if bool_field(&row, "pinned") {
            continue;
        }
        if !user_id.is_empty()
            && field_text(&field(&row, "author"), "id") != user_id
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
    invites_store: &Value,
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
            let rows = state.borrow().rest.request(
                "GET",
                &format!("{}/channels", guild_path),
                None,
            )?;
            let mut records = Vec::new();
            for row in rows.items() {
                let copied = row.deep_clone();
                copied.set("guild_id", text_value(&guild_id));
                {
                    let mut borrowed = state.borrow_mut();
                    let id = field_text(&copied, "id");
                    if !id.is_empty() {
                        borrowed
                            .channel_cache
                            .insert(id.clone(), copied.clone());
                        let channel_name =
                            field_text(&copied, "name");
                        if !channel_name.is_empty() {
                            borrowed
                                .channels_by_name
                                .insert(channel_name, id);
                        }
                    }
                }
                records.push(channel_record_state(
                    &state.borrow(),
                    &copied,
                    &guild_id,
                ));
            }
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
            // 💡 引数は (channel, message_id)。404はNone相当（Python版と同じ）
            let message_id = arg_id(&last);
            let target_channel = if args.len() >= 2 {
                resolve_channel_id_arg(
                    &state.borrow(),
                    &args[0],
                    &channel_id,
                )
            } else {
                channel_id.clone()
            };
            let outcome = state.borrow().rest.request(
                "GET",
                &format!(
                    "/channels/{}/messages/{}",
                    path_escape(&target_channel),
                    path_escape(&message_id)
                ),
                None,
            );
            match outcome {
                Ok(raw) => {
                    let copied = raw.deep_clone();
                    if field_text(&copied, "guild_id").is_empty() {
                        copied
                            .set("guild_id", text_value(&guild_id));
                    }
                    message_record_in(&copied, &guild_raw)
                }
                Err(message)
                    if message.contains(" 404")
                        || message.contains("Unknown Message") =>
                {
                    Value::Null
                }
                Err(message) => return Err(message),
            }
        }
        "fetch_messages" | "search_messages" => {
            // 💡 引数は fetch=(channel, limit[, options])、search=(channel, keyword, limit)
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            let (limit, query, fetch_options) =
                if name == "search_messages" {
                    let query = args
                        .get(1)
                        .map(|value| to_text(value))
                        .unwrap_or_default();
                    let limit = args
                        .get(2)
                        .and_then(|value| value.as_num())
                        .map(|number| number as usize)
                        .unwrap_or(50);
                    (limit, query, Value::empty_object())
                } else {
                    let limit = args
                        .get(1)
                        .and_then(|value| value.as_num())
                        .map(|number| number as usize)
                        .unwrap_or(50);
                    let fetch_options = args
                        .get(2)
                        .filter(|value| value.is_object())
                        .cloned()
                        .unwrap_or_else(Value::empty_object);
                    let query =
                        field_text(&fetch_options, "contains");
                    (limit, query, fetch_options)
                };
            let limit = limit.clamp(1, 100);
            let from_id = arg_id(&field(&fetch_options, "from"));
            // 💡 絞り込みがあるときは多めに読んでから絞る（Python版・上限200件）
            let scan_limit = if !from_id.is_empty()
                || !query.is_empty()
            {
                200
            } else {
                limit
            };
            let mut records = Vec::new();
            let mut scanned = 0usize;
            let mut before = arg_id(&field(&fetch_options, "before"));
            let after = arg_id(&field(&fetch_options, "after"));
            while records.len() < limit && scanned < scan_limit {
                let page = (scan_limit - scanned).min(100);
                let mut path = format!(
                    "/channels/{}/messages?limit={}",
                    path_escape(&target_channel),
                    page
                );
                if is_id(&before) {
                    path.push_str(&format!(
                        "&before={}",
                        path_escape(&before)
                    ));
                }
                if is_id(&after) {
                    path.push_str(&format!(
                        "&after={}",
                        path_escape(&after)
                    ));
                }
                let rows =
                    state.borrow().rest.request("GET", &path, None)?;
                let items = rows.items();
                if items.is_empty() {
                    break;
                }
                scanned += items.len();
                let mut last_id = String::new();
                for row in &items {
                    last_id = field_text(row, "id");
                    if !from_id.is_empty()
                        && field_text(&field(row, "author"), "id")
                            != from_id
                    {
                        continue;
                    }
                    if !query.is_empty()
                        && !field_text(row, "content")
                            .contains(&query)
                    {
                        continue;
                    }
                    let copied = row.deep_clone();
                    if field_text(&copied, "guild_id").is_empty() {
                        copied
                            .set("guild_id", text_value(&guild_id));
                    }
                    records.push(message_record_in(
                        &copied, &guild_raw,
                    ));
                    if records.len() >= limit {
                        break;
                    }
                }
                if items.len() < page || last_id.is_empty() {
                    break;
                }
                before = last_id;
            }
            Value::list(records)
        }
        "purge_messages" => {
            // 💡 引数は (channel, limit[, options])。数値だけの旧形も受ける
            let (target_channel, limit) =
                if args.first().and_then(|v| v.as_num()).is_some() {
                    (
                        channel_id.clone(),
                        args.first()
                            .and_then(|value| value.as_num())
                            .map(|number| number as usize)
                            .unwrap_or(50),
                    )
                } else {
                    (
                        args.first()
                            .map(|value| {
                                resolve_channel_id_arg(
                                    &state.borrow(),
                                    value,
                                    &channel_id,
                                )
                            })
                            .unwrap_or_else(|| channel_id.clone()),
                        args.get(1)
                            .and_then(|value| value.as_num())
                            .map(|number| number as usize)
                            .unwrap_or(50),
                    )
                };
            let purge_options = args
                .iter()
                .rev()
                .find(|value| value.is_object())
                .cloned()
                .unwrap_or_else(|| options.clone());
            purge_messages_live(
                state,
                &target_channel,
                limit,
                &purge_options,
            )?;
            Value::Null
        }
        "list_channel_overwrites" | "channel_overwrite" => {
            // 💡 引数は (channel[, target])。最新状態をRESTで取り直す
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            let raw = state.borrow().rest.request(
                "GET",
                &format!(
                    "/channels/{}",
                    path_escape(&target_channel)
                ),
                None,
            )?;
            let copied = raw.deep_clone();
            if field_text(&copied, "guild_id").is_empty() {
                copied.set("guild_id", text_value(&guild_id));
            }
            {
                let mut borrowed = state.borrow_mut();
                borrowed
                    .channel_cache
                    .insert(target_channel.clone(), copied.clone());
            }
            let record = channel_record_state(
                &state.borrow(),
                &copied,
                &guild_id,
            );
            let entries = list_field(&record, "overwrites");
            if name == "channel_overwrite" {
                let wanted = args
                    .get(1)
                    .map(|value| arg_id(value))
                    .unwrap_or_default();
                let mut found = Value::Null;
                for entry in entries {
                    if field_text(&entry, "target_id") == wanted {
                        found = entry;
                        break;
                    }
                }
                found
            } else {
                Value::list(entries)
            }
        }
        "invite_snapshot" | "invite_join" | "invite_leave"
        | "invite_stats" | "invite_stats_for" => {
            // 💡 Python版runtime._invite_builtinと同じ意味論。
            // 💡 記録はVMのstore（__invites__）へ置き、呼び出し側で保存する
            if guild_id.is_empty() || guild_id == "dm" {
                return Err(format!(
                    "{} はサーバー内だけで使えます。",
                    name
                ));
            }
            let fetch_snapshot = |state: &Rc<RefCell<LiveState>>|
             -> Result<Value, String> {
                let rows = state.borrow().rest.request(
                    "GET",
                    &format!(
                        "/guilds/{}/invites",
                        path_escape(&guild_id)
                    ),
                    None,
                )?;
                let records: Vec<Value> = rows
                    .items()
                    .iter()
                    .map(|row| {
                        let copied = row.deep_clone();
                        if field_text(&copied, "guild_id")
                            .is_empty()
                        {
                            copied.set(
                                "guild_id",
                                text_value(&guild_id),
                            );
                        }
                        invite_record(&copied)
                    })
                    .collect();
                Ok(invite_snapshot_of(&records))
            };
            let now_iso = iso8601_utc_z(now_seconds());
            match name {
                "invite_snapshot" => {
                    let snapshot = fetch_snapshot(state)?;
                    let count = snapshot.entries().len();
                    invites_store.set(
                        &format!("snapshot:{}", guild_id),
                        snapshot,
                    );
                    obj(vec![
                        ("guild_id", text_value(&guild_id)),
                        (
                            "invite_count",
                            Value::Num(count as f64),
                        ),
                    ])
                }
                "invite_join" => {
                    let member = args
                        .first()
                        .cloned()
                        .unwrap_or_else(|| {
                            let member =
                                field(context, "member");
                            if member.is_object() {
                                member
                            } else {
                                field(context, "author")
                            }
                        });
                    let member_id = arg_id(&member);
                    if member_id.is_empty() {
                        return Err(
                            "invite_join の対象メンバーがありません。"
                                .to_string(),
                        );
                    }
                    let before = invites_store
                        .get(&format!("snapshot:{}", guild_id))
                        .unwrap_or_else(Value::empty_object);
                    let after = fetch_snapshot(state)?;
                    invites_store.set(
                        &format!("snapshot:{}", guild_id),
                        after.clone(),
                    );
                    let record = invite_join_record(
                        &guild_id,
                        &member_id,
                        &before,
                        &after,
                        &now_iso,
                    );
                    invites_store.set(
                        &format!(
                            "member:{}:{}",
                            guild_id, member_id
                        ),
                        record.clone(),
                    );
                    record
                }
                "invite_leave" => {
                    let member = args
                        .first()
                        .cloned()
                        .unwrap_or_else(|| {
                            let member =
                                field(context, "member");
                            if member.is_object() {
                                member
                            } else {
                                field(context, "author")
                            }
                        });
                    let member_id = arg_id(&member);
                    if member_id.is_empty() {
                        return Err(
                            "invite_leave の対象メンバーがありません。"
                                .to_string(),
                        );
                    }
                    let key =
                        format!("member:{}:{}", guild_id, member_id);
                    match invites_store.get(&key) {
                        Some(record) if record.is_object() => {
                            let record = record.deep_clone();
                            record.set(
                                "left_at",
                                text_value(&now_iso),
                            );
                            record.set(
                                "present",
                                Value::Bool(false),
                            );
                            invites_store
                                .set(&key, record.clone());
                            record
                        }
                        _ => obj(vec![
                            ("guild_id", text_value(&guild_id)),
                            (
                                "member_id",
                                text_value(&member_id),
                            ),
                            ("inviter_id", text_value("")),
                            ("code", text_value("")),
                            ("known", Value::Bool(false)),
                            ("joined_at", text_value("")),
                            ("left_at", text_value(&now_iso)),
                            ("present", Value::Bool(false)),
                        ]),
                    }
                }
                _ => {
                    let records: Vec<(String, Value)> =
                        invites_store
                            .entries()
                            .into_iter()
                            .filter_map(|(key, value)| {
                                key.strip_prefix("member:")
                                    .map(|rest| {
                                        (rest.to_string(), value)
                                    })
                            })
                            .collect();
                    let stats =
                        invite_stats_of(&records, &guild_id);
                    if name == "invite_stats_for" {
                        let target_id = args
                            .first()
                            .map(|value| arg_id(value))
                            .unwrap_or_default();
                        stats
                            .into_iter()
                            .find(|entry| {
                                field_text(entry, "inviter_id")
                                    == target_id
                            })
                            .unwrap_or_else(|| {
                                obj(vec![
                                    (
                                        "inviter_id",
                                        text_value(&target_id),
                                    ),
                                    ("joins", Value::Num(0.0)),
                                    ("leaves", Value::Num(0.0)),
                                    ("current", Value::Num(0.0)),
                                    ("net", Value::Num(0.0)),
                                ])
                            })
                    } else {
                        Value::list(stats)
                    }
                }
            }
        }
        "list_invites" => {
            // 💡 引数は guild か channel。チャンネル指定ならその招待だけ返す
            let first = args.first().cloned().unwrap_or(Value::Null);
            let first_id = arg_id(&first);
            let is_channel = first.is_object()
                && (first.get("type").is_some()
                    || field_text(&first, "kind") == "channel")
                || (!first_id.is_empty()
                    && first_id != guild_id
                    && state
                        .borrow()
                        .channel_cache
                        .contains_key(&first_id));
            let path = if is_channel {
                format!(
                    "/channels/{}/invites",
                    path_escape(&first_id)
                )
            } else {
                let target_guild = if is_id(&first_id) {
                    first_id.clone()
                } else {
                    guild_id.clone()
                };
                format!(
                    "/guilds/{}/invites",
                    path_escape(&target_guild)
                )
            };
            let rows =
                state.borrow().rest.request("GET", &path, None)?;
            Value::list(
                rows.items()
                    .iter()
                    .map(|row| {
                        let copied = row.deep_clone();
                        if field_text(&copied, "guild_id")
                            .is_empty()
                        {
                            copied.set(
                                "guild_id",
                                text_value(&guild_id),
                            );
                        }
                        invite_record(&copied)
                    })
                    .collect(),
            )
        }
        "create_invite" => {
            // 💡 引数は (channel[, options])
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            let invite_options = args
                .get(1)
                .filter(|value| value.is_object())
                .cloned()
                .unwrap_or_else(|| options.clone());
            let body = Value::empty_object();
            for key in ["max_age", "max_uses"] {
                if let Some(value) = invite_options.get(key) {
                    body.set(
                        key,
                        Value::Num(
                            value.as_num().unwrap_or(0.0) as i64
                                as f64,
                        ),
                    );
                }
            }
            for key in ["temporary", "unique"] {
                if invite_options.get(key).is_some() {
                    body.set(
                        key,
                        Value::Bool(bool_field(
                            &invite_options,
                            key,
                        )),
                    );
                }
            }
            let raw = state.borrow().rest.request_reason(
                "POST",
                &format!(
                    "/channels/{}/invites",
                    path_escape(&target_channel)
                ),
                Some(&body),
                &field_text(&invite_options, "reason"),
            )?;
            let copied = raw.deep_clone();
            if field_text(&copied, "guild_id").is_empty() {
                copied.set("guild_id", text_value(&guild_id));
            }
            invite_record(&copied)
        }
        "list_webhooks" => {
            // 💡 引数は channel（無ければ文脈チャンネル）
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            Value::list(rest_records(
                state,
                &format!(
                    "/channels/{}/webhooks",
                    path_escape(&target_channel)
                ),
                |row| generic_record(row, &field_text(row, "name")),
            )?)
        }
        "create_webhook" => {
            // 💡 引数は (channel, name[, options])
            let (target_channel, webhook_name) =
                if args.len() >= 2 {
                    (
                        resolve_channel_id_arg(
                            &state.borrow(),
                            &args[0],
                            &channel_id,
                        ),
                        to_text(&args[1]),
                    )
                } else {
                    (
                        channel_id.clone(),
                        args.first()
                            .filter(|value| !value.is_object())
                            .map(|value| to_text(value))
                            .unwrap_or_else(|| {
                                "SabaLang".to_string()
                            }),
                    )
                };
            let webhook_name = if webhook_name.trim().is_empty() {
                "SabaLang".to_string()
            } else {
                webhook_name
            };
            let body = obj(vec![("name", text_value(&webhook_name))]);
            let raw = state.borrow().rest.request_reason(
                "POST",
                &format!(
                    "/channels/{}/webhooks",
                    path_escape(&target_channel)
                ),
                Some(&body),
                &field_text(&options, "reason"),
            )?;
            generic_record(&raw, &webhook_name)
        }
        "create_channel" => {
            // 💡 引数は (name[, "voice"等の種別][, options])（Python版と同じ）
            let channel_name = args
                .first()
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "new-channel".to_string());
            let mut kind_name = "text".to_string();
            let mut create_options = Value::empty_object();
            for arg in args.iter().skip(1) {
                if arg.is_object() {
                    create_options = arg.clone();
                } else if !to_text(arg).trim().is_empty() {
                    kind_name = to_text(arg).trim().to_string();
                }
            }
            if let Some(value) = create_options.get("type") {
                if let Some(code) = value.as_num() {
                    kind_name =
                        channel_type_name(&Value::Num(code));
                } else if !to_text(&value).is_empty() {
                    kind_name = to_text(&value);
                }
            }
            let type_code = channel_type_code(&kind_name)
                .ok_or_else(|| {
                    "チャンネルの種類は text、voice、category、news、stage_voice、forum、media のどれかです。"
                        .to_string()
                })?;
            let body = obj(vec![
                ("name", text_value(&channel_name)),
                ("type", Value::Num(type_code as f64)),
            ]);
            // 💡 カテゴリ指定はレコード・ID・名前のどれでも受ける
            for key in ["category", "parent_id", "parent"] {
                if let Some(value) = create_options.get(key) {
                    if matches!(value, Value::Null) {
                        continue;
                    }
                    let parent_id = resolve_channel_id_arg(
                        &state.borrow(),
                        &value,
                        "",
                    );
                    if is_id(&parent_id) {
                        body.set(
                            "parent_id",
                            text_value(&parent_id),
                        );
                    }
                }
            }
            if create_options.get("topic").is_some()
                && matches!(
                    kind_name.as_str(),
                    "text" | "news" | "forum" | "media"
                )
            {
                body.set(
                    "topic",
                    text_value(&field_text(
                        &create_options,
                        "topic",
                    )),
                );
            }
            if let Some(position) = create_options.get("position") {
                body.set(
                    "position",
                    Value::Num(position.as_num().unwrap_or(0.0)),
                );
            }
            if create_options.get("nsfw").is_some() {
                body.set(
                    "nsfw",
                    Value::Bool(bool_field(&create_options, "nsfw")),
                );
            }
            // 💡 slowmodeは種別で送る項目名が変わる
            let slowmode = create_options
                .get("slowmode")
                .or_else(|| create_options.get("slowmode_delay"));
            if let Some(slowmode) = slowmode {
                let key = if matches!(
                    kind_name.as_str(),
                    "forum" | "media"
                ) {
                    "default_thread_rate_limit_per_user"
                } else {
                    "rate_limit_per_user"
                };
                body.set(
                    key,
                    Value::Num(slowmode.as_num().unwrap_or(0.0)),
                );
            }
            if matches!(kind_name.as_str(), "voice" | "stage_voice")
            {
                if let Some(bitrate) =
                    create_options.get("bitrate")
                {
                    body.set(
                        "bitrate",
                        Value::Num(bitrate.as_num().unwrap_or(0.0)),
                    );
                }
                if let Some(user_limit) =
                    create_options.get("user_limit")
                {
                    body.set(
                        "user_limit",
                        Value::Num(
                            user_limit.as_num().unwrap_or(0.0),
                        ),
                    );
                }
            }
            if matches!(kind_name.as_str(), "forum" | "media") {
                // 💡 フォーラム系の並び順・レイアウトは番号で送る
                if let Some(value) =
                    create_options.get("default_sort_order")
                {
                    let code = match to_text(&value).as_str() {
                        "creation_date" => 1.0,
                        _ => value.as_num().unwrap_or(0.0),
                    };
                    body.set(
                        "default_sort_order",
                        Value::Num(code),
                    );
                }
                if let Some(value) =
                    create_options.get("default_layout")
                {
                    let code = match to_text(&value).as_str() {
                        "list_view" => 1.0,
                        "gallery_view" => 2.0,
                        _ => value.as_num().unwrap_or(0.0),
                    };
                    body.set("default_layout", Value::Num(code));
                }
                if create_options.get("require_tag").is_some() {
                    // 💡 require_tagはflagsのbit4
                    if bool_field(&create_options, "require_tag") {
                        body.set("flags", Value::Num(16.0));
                    }
                }
                if let Some(value) =
                    create_options.get("default_thread_slowmode")
                {
                    body.set(
                        "default_thread_rate_limit_per_user",
                        Value::Num(value.as_num().unwrap_or(0.0)),
                    );
                }
                let emoji = field_text(
                    &create_options,
                    "default_reaction_emoji",
                );
                if !emoji.is_empty() {
                    // 💡 カスタム絵文字は name:id、通常絵文字はemoji_name
                    let emoji_body = match emoji.rsplit_once(':') {
                        Some((emoji_name, emoji_id))
                            if is_id(emoji_id) =>
                        {
                            obj(vec![
                                (
                                    "emoji_id",
                                    text_value(emoji_id),
                                ),
                                (
                                    "emoji_name",
                                    text_value(
                                        emoji_name
                                            .trim_matches(|ch| {
                                                ch == '<'
                                                    || ch == '>'
                                                    || ch == ':'
                                            }),
                                    ),
                                ),
                            ])
                        }
                        _ => obj(vec![
                            ("emoji_id", Value::Null),
                            ("emoji_name", text_value(&emoji)),
                        ]),
                    };
                    body.set(
                        "default_reaction_emoji",
                        emoji_body,
                    );
                }
            }
            let raw = state.borrow().rest.request_reason(
                "POST",
                &format!("{}/channels", guild_path),
                Some(&body),
                &field_text(&create_options, "reason"),
            )?;
            let copied = raw.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            {
                let mut borrowed = state.borrow_mut();
                let id = field_text(&copied, "id");
                if !id.is_empty() {
                    borrowed
                        .channel_cache
                        .insert(id.clone(), copied.clone());
                    borrowed
                        .channels_by_name
                        .insert(channel_name.clone(), id);
                }
            }
            channel_record_state(
                &state.borrow(),
                &copied,
                &guild_id,
            )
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
            // 💡 引数は thread=(channel, name[, options])、
            // 💡 forum=(channel, name, content[, options])
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            let thread_name = args
                .get(1)
                .filter(|value| !value.is_object())
                .map(|value| to_text(value))
                .unwrap_or_else(|| "thread".to_string());
            let thread_options = args
                .iter()
                .rev()
                .find(|value| value.is_object())
                .filter(|value| {
                    // 💡 チャンネルレコード自体をoptionsと誤認しない
                    arg_id(value) != target_channel
                        || value.get("auto_archive_minutes").is_some()
                        || value.get("tags").is_some()
                        || value.get("private").is_some()
                })
                .cloned()
                .unwrap_or_else(Value::empty_object);
            // 💡 種別が分かる場合はPython版と同じく事前に弾く
            let known_type = {
                let borrowed = state.borrow();
                borrowed
                    .channel_cache
                    .get(&target_channel)
                    .map(|raw| {
                        channel_type_name(&field(raw, "type"))
                    })
                    .or_else(|| {
                        args.first()
                            .and_then(|value| value.get("type"))
                            .map(|value| channel_type_name(&value))
                            .filter(|kind| !kind.is_empty())
                    })
                    .unwrap_or_default()
            };
            if name == "create_thread"
                && matches!(known_type.as_str(), "forum" | "media")
            {
                return Err(
                    "フォーラムへ投稿するには create_forum_post を使ってください。"
                        .to_string(),
                );
            }
            if name == "create_forum_post"
                && !known_type.is_empty()
                && !matches!(known_type.as_str(), "forum" | "media")
            {
                return Err(
                    "create_forum_post にはフォーラムチャンネルが必要です。"
                        .to_string(),
                );
            }
            let body = obj(vec![("name", text_value(&thread_name))]);
            if let Some(value) =
                thread_options.get("auto_archive_minutes")
            {
                body.set(
                    "auto_archive_duration",
                    Value::Num(value.as_num().unwrap_or(0.0)),
                );
            }
            let slowmode = thread_options
                .get("slowmode")
                .or_else(|| thread_options.get("slowmode_delay"));
            if let Some(slowmode) = slowmode {
                body.set(
                    "rate_limit_per_user",
                    Value::Num(slowmode.as_num().unwrap_or(0.0)),
                );
            }
            let reason = field_text(&thread_options, "reason");
            let raw = if name == "create_forum_post" {
                let mut content = args
                    .get(2)
                    .filter(|value| !value.is_object())
                    .map(|value| to_text(value))
                    .unwrap_or_default();
                if content.is_empty() {
                    content = option_text(
                        &thread_options,
                        &["content", "message"],
                    );
                }
                if content.trim().is_empty() {
                    return Err(
                        "create_forum_post の本文が空です。"
                            .to_string(),
                    );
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
                let tags = list_field(&thread_options, "tags");
                if !tags.is_empty() {
                    // 💡 タグ名指定はフォーラムのavailable_tagsでIDへ寄せる
                    let available = {
                        let borrowed = state.borrow();
                        borrowed
                            .channel_cache
                            .get(&target_channel)
                            .map(|raw| {
                                list_field(raw, "available_tags")
                            })
                            .unwrap_or_default()
                    };
                    let mut applied = Vec::new();
                    for tag in &tags {
                        let wanted = arg_id(tag);
                        if is_id(&wanted) {
                            applied.push(text_value(&wanted));
                            continue;
                        }
                        let found = available.iter().find(|row| {
                            field_text(row, "name") == wanted
                        });
                        match found {
                            Some(row) => applied.push(text_value(
                                &field_text(row, "id"),
                            )),
                            None => {
                                return Err(format!(
                                    "フォーラムタグ {} が見つかりません。list_forum_tags で確認してください。",
                                    wanted
                                ));
                            }
                        }
                    }
                    body.set("applied_tags", Value::list(applied));
                }
                state.borrow().rest.request_reason(
                    "POST",
                    &format!(
                        "/channels/{}/threads",
                        path_escape(&target_channel)
                    ),
                    Some(&body),
                    &reason,
                )?
            } else {
                if bool_field(&thread_options, "private") {
                    body.set("type", Value::Num(12.0));
                }
                if thread_options.get("invitable").is_some() {
                    body.set(
                        "invitable",
                        Value::Bool(bool_field(
                            &thread_options,
                            "invitable",
                        )),
                    );
                }
                // 💡 message指定はそのメッセージからスレッドを作る
                let message_id =
                    arg_id(&field(&thread_options, "message"));
                let path = if is_id(&message_id) {
                    format!(
                        "/channels/{}/messages/{}/threads",
                        path_escape(&target_channel),
                        path_escape(&message_id)
                    )
                } else {
                    format!(
                        "/channels/{}/threads",
                        path_escape(&target_channel)
                    )
                };
                state.borrow().rest.request_reason(
                    "POST",
                    &path,
                    Some(&body),
                    &reason,
                )?
            };
            let copied = raw.deep_clone();
            copied.set("guild_id", text_value(&guild_id));
            if field_text(&copied, "parent_id").is_empty() {
                copied
                    .set("parent_id", text_value(&target_channel));
            }
            {
                let mut borrowed = state.borrow_mut();
                let id = field_text(&copied, "id");
                if !id.is_empty() {
                    borrowed
                        .channel_cache
                        .insert(id, copied.clone());
                }
            }
            channel_record_state(
                &state.borrow(),
                &copied,
                &guild_id,
            )
        }
        "list_threads" | "find_thread" => {
            // 💡 引数は list=(guild|channel[, limit])、find=(guild, wanted)
            let raw = state.borrow().rest.request(
                "GET",
                &format!("{}/threads/active", guild_path),
                None,
            )?;
            let parent_filter = if name == "list_threads" {
                args.first()
                    .map(|value| arg_id(value))
                    .filter(|id| {
                        is_id(id)
                            && id != &guild_id
                            && state
                                .borrow()
                                .channel_cache
                                .contains_key(id)
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let limit = args
                .iter()
                .filter_map(|value| value.as_num())
                .last()
                .map(|number| number as usize)
                .unwrap_or(100)
                .clamp(1, 100);
            let mut records = Vec::new();
            for thread in list_field(&raw, "threads") {
                if !parent_filter.is_empty()
                    && field_text(&thread, "parent_id")
                        != parent_filter
                {
                    continue;
                }
                let copied = thread.deep_clone();
                copied.set("guild_id", text_value(&guild_id));
                {
                    let mut borrowed = state.borrow_mut();
                    let id = field_text(&copied, "id");
                    if !id.is_empty() {
                        borrowed
                            .channel_cache
                            .insert(id, copied.clone());
                    }
                }
                records.push(channel_record_state(
                    &state.borrow(),
                    &copied,
                    &guild_id,
                ));
                if name == "list_threads"
                    && records.len() >= limit
                {
                    break;
                }
            }
            if name == "find_thread" {
                return Ok(Some(find_record(
                    &records,
                    &arg_id(&last),
                )));
            }
            Value::list(records)
        }
        "list_forum_tags" | "create_forum_tag" => {
            // 💡 引数は list=(channel)、create=(channel, name[, options])
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            let target_path = format!(
                "/channels/{}",
                path_escape(&target_channel)
            );
            let raw = state
                .borrow()
                .rest
                .request("GET", &target_path, None)?;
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
                let tag_name = args
                    .get(1)
                    .map(|value| to_text(value))
                    .unwrap_or_else(|| to_text(&last));
                let tag_options = args
                    .get(2)
                    .filter(|value| value.is_object())
                    .cloned()
                    .unwrap_or_else(Value::empty_object);
                let mut tags = list_field(&raw, "available_tags");
                let new_tag = obj(vec![
                    ("name", text_value(&tag_name)),
                    (
                        "moderated",
                        Value::Bool(bool_field(
                            &tag_options,
                            "moderated",
                        )),
                    ),
                ]);
                let emoji = field_text(&tag_options, "emoji");
                if !emoji.is_empty() {
                    match emoji.rsplit_once(':') {
                        Some((emoji_name, emoji_id))
                            if is_id(emoji_id) =>
                        {
                            new_tag.set(
                                "emoji_id",
                                text_value(emoji_id),
                            );
                            new_tag.set(
                                "emoji_name",
                                text_value(
                                    emoji_name.trim_matches(
                                        |ch| {
                                            ch == '<'
                                                || ch == '>'
                                                || ch == ':'
                                        },
                                    ),
                                ),
                            );
                        }
                        _ => {
                            new_tag.set(
                                "emoji_name",
                                text_value(&emoji),
                            );
                        }
                    }
                }
                tags.push(new_tag);
                let body = obj(vec![(
                    "available_tags",
                    Value::list(tags),
                )]);
                let updated = state.borrow().rest.request_reason(
                    "PATCH",
                    &target_path,
                    Some(&body),
                    &field_text(&tag_options, "reason"),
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
            // 💡 引数は (channel, topic[, options])
            let (target_channel, topic) = if args.len() >= 2 {
                (
                    resolve_channel_id_arg(
                        &state.borrow(),
                        &args[0],
                        &channel_id,
                    ),
                    to_text(&args[1]),
                )
            } else {
                (
                    channel_id.clone(),
                    args.first()
                        .filter(|value| !value.is_object())
                        .map(|value| to_text(value))
                        .unwrap_or_else(|| "stage".to_string()),
                )
            };
            let body = obj(vec![
                ("channel_id", text_value(&target_channel)),
                ("topic", text_value(&topic)),
            ]);
            if let Some(privacy) = options.get("privacy") {
                let code = match to_text(&privacy).as_str() {
                    "guild_only" => 2.0,
                    _ => privacy.as_num().unwrap_or(1.0),
                };
                body.set("privacy_level", Value::Num(code));
            }
            if options.get("send_start_notification").is_some() {
                body.set(
                    "send_start_notification",
                    Value::Bool(bool_field(
                        &options,
                        "send_start_notification",
                    )),
                );
            }
            let scheduled = arg_id(&field(&options, "scheduled_event"));
            if is_id(&scheduled) {
                body.set(
                    "guild_scheduled_event_id",
                    text_value(&scheduled),
                );
            }
            let raw = state.borrow().rest.request_reason(
                "POST",
                "/stage-instances",
                Some(&body),
                &field_text(&options, "reason"),
            )?;
            generic_record(&raw, &topic)
        }
        "stage_instance" => {
            // 💡 引数は channel
            let target_channel = args
                .first()
                .map(|value| {
                    resolve_channel_id_arg(
                        &state.borrow(),
                        value,
                        &channel_id,
                    )
                })
                .unwrap_or_else(|| channel_id.clone());
            let outcome = state.borrow().rest.request(
                "GET",
                &format!(
                    "/stage-instances/{}",
                    path_escape(&target_channel)
                ),
                None,
            );
            match outcome {
                Ok(raw) => {
                    generic_record(&raw, &field_text(&raw, "topic"))
                }
                Err(message) if message.contains(" 404") => {
                    Value::Null
                }
                Err(message) => return Err(message),
            }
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
            // 💡 メッセージ引数の所属チャンネルを優先する
            let target_channel = args
                .first()
                .map(|value| {
                    message_channel_id_arg(value, &channel_id)
                })
                .unwrap_or_else(|| channel_id.clone());
            Value::list(rest_records(
                state,
                &format!(
                    "/channels/{}/messages/{}/reactions/{}?limit=100",
                    path_escape(&target_channel),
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
fn iso8601_utc_z(epoch: f64) -> String {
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
                text_value(&iso8601_utc_z(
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
            // 💡 引数は (channel, target)。targetがメンバーならtype=1、ロールならtype=0
            let (target_channel, target_arg) = if args.len() >= 2 {
                (
                    resolve_channel_id_arg(
                        &state.borrow(),
                        &arg(0),
                        &channel_id,
                    ),
                    arg(1),
                )
            } else {
                (channel_id.clone(), arg(0))
            };
            let target_id = arg_id(&target_arg);
            let path = format!(
                "{}/permissions/{}",
                channel_path(&target_channel),
                path_escape(&target_id)
            );
            if name == "clear_channel_overwrite" {
                do_req("DELETE", &path, None)?;
                // 💡 キャッシュ側の上書きも消して古い判定を残さない
                let borrowed = state.borrow_mut();
                if let Some(cached) =
                    borrowed.channel_cache.get(&target_channel)
                {
                    let cached = cached.clone();
                    let kept: Vec<Value> =
                        list_field(&cached, "permission_overwrites")
                            .into_iter()
                            .filter(|item| {
                                field_text(item, "id") != target_id
                            })
                            .collect();
                    cached.set(
                        "permission_overwrites",
                        Value::list(kept),
                    );
                }
                return Ok(());
            }
            let guild_raw = state
                .borrow()
                .guild_cache
                .get(&guild_id)
                .cloned()
                .unwrap_or(Value::Null);
            // 💡 options.typeの明示指定があればそれを優先する
            let type_code = match options.get("type") {
                Some(value) if value.as_num().is_some() => {
                    value.as_num().unwrap_or(0.0) as i64
                }
                Some(value)
                    if matches!(
                        to_text(&value).as_str(),
                        "member" | "role"
                    ) =>
                {
                    if to_text(&value) == "member" {
                        1
                    } else {
                        0
                    }
                }
                _ => overwrite_target_type(
                    &guild_raw,
                    &guild_id,
                    &target_arg,
                ),
            };
            let allow_bits = permission_bits_text(
                &options.get("allow").unwrap_or(Value::Null),
            );
            let deny_bits = permission_bits_text(
                &options.get("deny").unwrap_or(Value::Null),
            );
            let body = obj(vec![
                ("type", Value::Num(type_code as f64)),
                ("allow", text_value(&allow_bits)),
                ("deny", text_value(&deny_bits)),
            ]);
            do_req("PUT", &path, Some(&body))?;
            // 💡 キャッシュ側の上書きも更新する（チケット判定の材料）
            let borrowed = state.borrow_mut();
            if let Some(cached) =
                borrowed.channel_cache.get(&target_channel)
            {
                let cached = cached.clone();
                let mut overwrites =
                    list_field(&cached, "permission_overwrites");
                overwrites.retain(|item| {
                    field_text(item, "id") != target_id
                });
                overwrites.push(obj(vec![
                    ("id", text_value(&target_id)),
                    ("type", Value::Num(type_code as f64)),
                    ("allow", text_value(&allow_bits)),
                    ("deny", text_value(&deny_bits)),
                ]));
                cached.set(
                    "permission_overwrites",
                    Value::list(overwrites),
                );
            }
            Ok(())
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
        "pin" | "unpin" => {
            // 💡 メッセージ引数の所属チャンネルを優先する
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            do_req(
                if name == "pin" { "PUT" } else { "DELETE" },
                &format!(
                    "/channels/{}/messages/pins/{}",
                    path_escape(&target_channel),
                    path_escape(&id(0))
                ),
                None,
            )
        }
        "delete_message" => {
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            let message_id = id(0);
            let path = format!(
                "/channels/{}/messages/{}",
                path_escape(&target_channel),
                path_escape(&message_id)
            );
            let delay = option_number(options, 0.0, &["delay"]);
            if delay > 0.0 {
                // 💡 delayは別スレッドで待つ（Gatewayを止めない）
                let rest = state.borrow().rest.clone_client();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs_f64(
                        delay.clamp(0.0, 3600.0),
                    ));
                    let _ = rest.request("DELETE", &path, None);
                });
                forget_message_raw(&target_channel, &message_id);
                return Ok(());
            }
            do_req("DELETE", &path, None)?;
            forget_message_raw(&target_channel, &message_id);
            Ok(())
        }
        "end_poll" => {
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            state.borrow().rest.request(
                "POST",
                &format!(
                    "/channels/{}/messages/{}/polls/expire",
                    path_escape(&target_channel),
                    path_escape(&id(0))
                ),
                None,
            )?;
            Ok(())
        }
        "add_reaction" | "remove_reaction" | "clear_reaction" => {
            // 💡 引数は (message, emoji)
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
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            do_req(
                method,
                &format!(
                    "/channels/{}/messages/{}/reactions/{}{}",
                    path_escape(&target_channel),
                    path_escape(&id(0)),
                    path_escape(&emoji),
                    suffix
                ),
                None,
            )
        }
        "remove_user_reaction" => {
            // 💡 引数は (message, emoji, user)（Python版と同じ順）
            let emoji = reaction_emoji(&arg(1));
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            do_req(
                "DELETE",
                &format!(
                    "/channels/{}/messages/{}/reactions/{}/{}",
                    path_escape(&target_channel),
                    path_escape(&id(0)),
                    path_escape(&emoji),
                    path_escape(&id(2))
                ),
                None,
            )
        }
        "clear_reactions" => {
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            do_req(
                "DELETE",
                &format!(
                    "/channels/{}/messages/{}/reactions",
                    path_escape(&target_channel),
                    path_escape(&id(0))
                ),
                None,
            )
        }
        "crosspost" => {
            let target_channel =
                message_channel_id_arg(&arg(0), &channel_id);
            state.borrow().rest.request(
                "POST",
                &format!(
                    "/channels/{}/messages/{}/crosspost",
                    path_escape(&target_channel),
                    path_escape(&id(0))
                ),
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
            let payload_value =
                payload.cloned().unwrap_or(Value::Null);
            // 💡 layout等がある場合は通常送信と同じボディにする
            let rich = payload_value.get("layout").is_some()
                || !list_field(&payload_value, "embeds").is_empty()
                || !list_field(&payload_value, "buttons").is_empty()
                || !list_field(&payload_value, "selects").is_empty()
                || !list_field(&payload_value, "attachments")
                    .is_empty();
            let action = obj(vec![
                ("kind", text_value("send")),
                (
                    "text",
                    text_value(&field_text(
                        &payload_value,
                        "content",
                    )),
                ),
                ("payload", payload_value.clone()),
                ("embeds", field(&payload_value, "embeds")),
                ("buttons", field(&payload_value, "buttons")),
                ("selects", field(&payload_value, "selects")),
                ("poll", field(&payload_value, "poll")),
                ("pages", field(&payload_value, "pages")),
            ]);
            let body = if rich {
                message_body(&action, false)?
            } else {
                obj(vec![
                    (
                        "content",
                        text_value(&field_text(
                            &payload_value,
                            "content",
                        )),
                    ),
                    (
                        "allowed_mentions",
                        obj(vec![(
                            "parse",
                            Value::list(Vec::new()),
                        )]),
                    ),
                ])
            };
            for key in ["username", "avatar_url"] {
                if options.get(key).is_some() {
                    body.set(key, text_value(&field_text(options, key)));
                }
            }
            // 💡 WebhookのComponents V2はwith_componentsが必須
            let query = if action_layout(&action).is_some() {
                "?wait=true&with_components=true"
            } else {
                "?wait=true"
            };
            let path = format!(
                "/webhooks/{}/{}{}",
                path_escape(&webhook_id),
                path_escape(&token),
                query
            );
            let files = attachment_files(&action)?;
            if files.is_empty() {
                state.borrow().rest.request(
                    "POST",
                    &path,
                    Some(&body),
                )?;
            } else {
                state.borrow().rest.request_multipart(
                    "POST",
                    &path,
                    &body,
                    &files,
                )?;
            }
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
            // 💡 action形は purge_messages channel limit N from member contains "..."
            let target_channel = if args.is_empty()
                || args.first().and_then(|v| v.as_num()).is_some()
            {
                channel_id.clone()
            } else {
                resolve_channel_id_arg(
                    &state.borrow(),
                    &arg(0),
                    &channel_id,
                )
            };
            let limit = option_number(options, 0.0, &["limit"]);
            let limit = if limit > 0.0 {
                limit as usize
            } else {
                args.iter()
                    .filter_map(|value| value.as_num())
                    .last()
                    .map(|number| number as usize)
                    .unwrap_or(50)
            };
            purge_messages_live(
                state,
                &target_channel,
                limit,
                options,
            )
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
        ("User-Agent".to_string(), "SabaLang/0.37.1".to_string()),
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
            (
                "channel",
                channel_record_state(
                    &self.state.borrow(),
                    &channel_raw,
                    &guild_id,
                ),
            ),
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
                let user_id = field_text(&user, "id");
                let key = format!("{}:{}", guild_id, user_id);
                // 💡 beforeはメンバーキャッシュ、無ければGUILD_CREATE時点のメンバー
                // 💡 値は共有参照のため、後続のキャッシュ更新でbeforeまで
                // 💡 書き換わらないよう深い複製で切り離します
                let before_raw = self
                    .state
                    .borrow()
                    .member_cache
                    .get(&key)
                    .cloned()
                    .or_else(|| {
                        list_field(&guild_raw, "members")
                            .into_iter()
                            .find(|member| {
                                field_text(
                                    &field(member, "user"),
                                    "id",
                                ) == user_id
                            })
                    })
                    .map(|member| member.deep_clone())
                    .unwrap_or(Value::Null);
                // 💡 UPDATEは部分ペイロードなのでbeforeへ重ねてafterを作る
                let after_raw = if event == "GUILD_MEMBER_UPDATE"
                    && before_raw.is_object()
                {
                    merge_message_raw(&before_raw, data)
                } else {
                    data.clone()
                };
                let before = if before_raw.is_object() {
                    member_record(
                        &before_raw,
                        &field(&before_raw, "user"),
                        &guild_raw,
                    )
                } else {
                    member_record(data, &user, &guild_raw)
                };
                let member =
                    member_record(&after_raw, &user, &guild_raw);
                {
                    let mut state = self.state.borrow_mut();
                    if event == "GUILD_MEMBER_REMOVE" {
                        state.member_cache.remove(&key);
                    } else {
                        // 💡 guild側のメンバー更新（共有参照の書き換え）で
                        // 💡 次回のbeforeが汚れないよう深い複製を覚えます
                        state
                            .member_cache
                            .insert(key, after_raw.deep_clone());
                    }
                    // 💡 guild_cacheのメンバー一覧も追随させる
                    if let Some(guild) =
                        state.guild_cache.get(&guild_id).cloned()
                    {
                        let mut members =
                            list_field(&guild, "members");
                        members.retain(|row| {
                            field_text(&field(row, "user"), "id")
                                != user_id
                        });
                        if event != "GUILD_MEMBER_REMOVE" {
                            members.push(after_raw.clone());
                        }
                        guild.set("members", Value::list(members));
                        extra[0].1 = guild_record(&guild);
                    }
                }
                extra.push(("member", member.clone()));
                extra.push(("author", member.clone()));
                extra.push(("user", member.clone()));
                if event == "GUILD_MEMBER_UPDATE" {
                    extra.push(("before", before));
                    extra.push(("after", member));
                }
                match event {
                    "GUILD_MEMBER_ADD" => "member_join",
                    "GUILD_MEMBER_REMOVE" => "member_leave",
                    _ => "member_update",
                }
            }
            "MESSAGE_UPDATE" | "MESSAGE_DELETE" => {
                let message_id_text = field_text(data, "id");
                message_id = Some(message_id_text.clone());
                // 💡 旧本文・投稿者・添付はキャッシュから取る
                let cached =
                    cached_message_raw(&channel_id, &message_id_text);
                let (before_raw, after_raw) =
                    if event == "MESSAGE_UPDATE" {
                        if cached.is_object() {
                            (
                                cached.clone(),
                                merge_message_raw(&cached, data),
                            )
                        } else {
                            // 💡 キャッシュに無い編集はRESTで現在形を取り、
                            // 💡 投稿者だけでも欠けないようにする
                            let fetched = self
                                .state
                                .borrow()
                                .rest
                                .request(
                                    "GET",
                                    &format!(
                                        "/channels/{}/messages/{}",
                                        path_escape(&channel_id),
                                        path_escape(&message_id_text)
                                    ),
                                    None,
                                )
                                .unwrap_or(Value::Null);
                            if fetched.is_object() {
                                (data.clone(), fetched)
                            } else {
                                (data.clone(), data.clone())
                            }
                        }
                    } else if cached.is_object() {
                        (cached.clone(), cached)
                    } else {
                        (data.clone(), data.clone())
                    };
                let enrich = |raw: &Value| -> Value {
                    let copied = raw.deep_clone();
                    if field_text(&copied, "guild_id").is_empty() {
                        copied
                            .set("guild_id", text_value(&guild_id));
                    }
                    if field_text(&copied, "channel_id").is_empty() {
                        copied.set(
                            "channel_id",
                            text_value(&channel_id),
                        );
                    }
                    message_record_in(&copied, &guild_raw)
                };
                let before = enrich(&before_raw);
                let message = enrich(&after_raw);
                if event == "MESSAGE_UPDATE" {
                    // 💡 次の編集・削除に備えて新しい形を覚える
                    cache_message_raw(&after_raw);
                } else {
                    forget_message_raw(
                        &channel_id,
                        &message_id_text,
                    );
                }
                let author = field(&message, "author");
                extra.push(("message", message.clone()));
                extra.push(("before", before));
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
                // 💡 件数はids全体、本文はキャッシュにある分だけ補う
                let messages: Vec<Value> = ids
                    .iter()
                    .map(|id| {
                        let message_id_text = to_text(id);
                        let cached = cached_message_raw(
                            &channel_id,
                            &message_id_text,
                        );
                        let raw = if cached.is_object() {
                            cached
                        } else {
                            obj(vec![
                                (
                                    "id",
                                    text_value(&message_id_text),
                                ),
                                (
                                    "channel_id",
                                    text_value(&channel_id),
                                ),
                                (
                                    "guild_id",
                                    text_value(&guild_id),
                                ),
                            ])
                        };
                        let copied = raw.deep_clone();
                        if field_text(&copied, "guild_id")
                            .is_empty()
                        {
                            copied.set(
                                "guild_id",
                                text_value(&guild_id),
                            );
                        }
                        forget_message_raw(
                            &channel_id,
                            &message_id_text,
                        );
                        message_record_in(&copied, &guild_raw)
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
                // 💡 先に音声状態を更新してからチャンネルを作る。
                // 💡 退室直後のbefore.channel.member_countが0になる
                // 💡 （一時VCの誤削除・消し忘れ防止、discord.pyと同じ）
                {
                    let mut state = self.state.borrow_mut();
                    if field_text(data, "channel_id").is_empty() {
                        state.voice_states.remove(&key);
                    } else {
                        state
                            .voice_states
                            .insert(key.clone(), data.clone());
                    }
                    let member_raw = field(data, "member");
                    if member_raw.is_object() {
                        state
                            .member_cache
                            .insert(key, member_raw.deep_clone());
                    }
                }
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
                        .cloned()
                        .unwrap_or_else(|| {
                            obj(vec![
                                ("id", text_value(&id)),
                                ("type", Value::Num(2.0)),
                                (
                                    "guild_id",
                                    text_value(&guild_id),
                                ),
                            ])
                        });
                    channel_record_state(
                        &self.state.borrow(),
                        &raw,
                        &guild_id,
                    )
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
                let before_state = state_of(&before);
                let after_state = state_of(data);
                let after_channel = field(&after_state, "channel");
                let member_raw = field(data, "member");
                let user = field(&member_raw, "user");
                let member =
                    member_record(&member_raw, &user, &guild_raw);
                member.set(
                    "voice_channel",
                    after_channel.clone(),
                );
                // 💡 文脈チャンネルは入室先、退室時は退室元
                extra[1].1 = if after_channel.is_object() {
                    after_channel
                } else {
                    field(&before_state, "channel")
                };
                extra.push(("before", before_state));
                extra.push(("after", after_state));
                extra.push(("member", member.clone()));
                extra.push(("author", member.clone()));
                extra.push(("user", member));
                "voice_state"
            }
            "THREAD_CREATE" | "THREAD_UPDATE" | "THREAD_DELETE" => {
                let id = field_text(data, "id");
                let before_raw = self
                    .state
                    .borrow()
                    .channel_cache
                    .get(&id)
                    .cloned()
                    .unwrap_or(Value::Null);
                {
                    let mut state = self.state.borrow_mut();
                    if event == "THREAD_DELETE" {
                        state.channel_cache.remove(&id);
                    } else if !id.is_empty() {
                        state.channel_cache.insert(id.clone(), data.clone());
                    }
                }
                let thread = channel_record_state(
                    &self.state.borrow(),
                    data,
                    &guild_id,
                );
                extra[1].1 = thread.clone();
                extra.push(("thread", thread.clone()));
                if event == "THREAD_UPDATE" {
                    let before = if before_raw.is_object() {
                        channel_record_state(
                            &self.state.borrow(),
                            &before_raw,
                            &guild_id,
                        )
                    } else {
                        thread.clone()
                    };
                    extra.push(("before", before));
                    extra.push(("after", thread));
                }
                match event {
                    "THREAD_CREATE" => "thread_create",
                    "THREAD_UPDATE" => "thread_update",
                    _ => "thread_delete",
                }
            }
            "INVITE_CREATE" | "INVITE_DELETE" => {
                let invite = invite_record(data);
                let invite_channel = field(&invite, "channel");
                if invite_channel.is_object() {
                    extra[1].1 = invite_channel;
                }
                extra.push(("invite", invite));
                if event == "INVITE_CREATE" {
                    "invite_create"
                } else {
                    "invite_delete"
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE"
            | "CHANNEL_DELETE" => {
                let id = field_text(data, "id");
                let before_raw = self
                    .state
                    .borrow()
                    .channel_cache
                    .get(&id)
                    .cloned()
                    .unwrap_or(Value::Null);
                {
                    let mut state = self.state.borrow_mut();
                    if event == "CHANNEL_DELETE" {
                        state.channel_cache.remove(&id);
                    } else if !id.is_empty() {
                        state.channel_cache.insert(id.clone(), data.clone());
                        let name = field_text(data, "name");
                        if !name.is_empty() {
                            state.channels_by_name.insert(
                                name,
                                field_text(data, "id"),
                            );
                        }
                    }
                    // 💡 guild_cacheのチャンネル一覧も追随させる
                    if let Some(guild) =
                        state.guild_cache.get(&guild_id).cloned()
                    {
                        let mut channels =
                            list_field(&guild, "channels");
                        channels.retain(|row| {
                            field_text(row, "id") != id
                        });
                        if event != "CHANNEL_DELETE" {
                            channels.push(data.clone());
                        }
                        guild.set("channels", Value::list(channels));
                        extra[0].1 = guild_record(&guild);
                    }
                }
                let channel = channel_record_state(
                    &self.state.borrow(),
                    data,
                    &guild_id,
                );
                extra[1].1 = channel.clone();
                if event == "CHANNEL_UPDATE" {
                    let before = if before_raw.is_object() {
                        channel_record_state(
                            &self.state.borrow(),
                            &before_raw,
                            &guild_id,
                        )
                    } else {
                        channel.clone()
                    };
                    extra.push(("before", before));
                    extra.push(("after", channel));
                }
                match event {
                    "CHANNEL_CREATE" => "channel_create",
                    "CHANNEL_UPDATE" => "channel_update",
                    _ => "channel_delete",
                }
            }
            "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE"
            | "GUILD_ROLE_DELETE" => {
                let role_raw = field(data, "role");
                let role_id = if event == "GUILD_ROLE_DELETE" {
                    field_text(data, "role_id")
                } else {
                    field_text(&role_raw, "id")
                };
                let before_raw = list_field(&guild_raw, "roles")
                    .into_iter()
                    .find(|row| field_text(row, "id") == role_id)
                    .unwrap_or(Value::Null);
                {
                    let state = self.state.borrow_mut();
                    if let Some(guild) =
                        state.guild_cache.get(&guild_id).cloned()
                    {
                        let mut roles = list_field(&guild, "roles");
                        roles.retain(|row| {
                            field_text(row, "id") != role_id
                        });
                        if event != "GUILD_ROLE_DELETE" {
                            roles.push(role_raw.clone());
                        }
                        guild.set("roles", Value::list(roles));
                        extra[0].1 = guild_record(&guild);
                    }
                }
                let role = if event == "GUILD_ROLE_DELETE" {
                    if before_raw.is_object() {
                        role_record(&before_raw)
                    } else {
                        obj(vec![("id", text_value(&role_id))])
                    }
                } else {
                    role_record(&role_raw)
                };
                extra.push(("role", role.clone()));
                if event == "GUILD_ROLE_UPDATE" {
                    let before = if before_raw.is_object() {
                        role_record(&before_raw)
                    } else {
                        role.clone()
                    };
                    extra.push(("before", before));
                    extra.push(("after", role));
                }
                match event {
                    "GUILD_ROLE_CREATE" => "role_create",
                    "GUILD_ROLE_UPDATE" => "role_update",
                    _ => "role_delete",
                }
            }
            "MESSAGE_REACTION_ADD" | "MESSAGE_REACTION_REMOVE" => {
                let emoji_raw = field(data, "emoji");
                let emoji = emoji_record(&emoji_raw);
                let reaction_message_id =
                    field_text(data, "message_id");
                message_id = Some(reaction_message_id.clone());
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
                // 💡 対象メッセージはキャッシュがあれば本文付きで渡す
                let cached = cached_message_raw(
                    &channel_id,
                    &reaction_message_id,
                );
                let message = if cached.is_object() {
                    let copied = cached.deep_clone();
                    if field_text(&copied, "guild_id").is_empty() {
                        copied
                            .set("guild_id", text_value(&guild_id));
                    }
                    message_record_in(&copied, &guild_raw)
                } else {
                    obj(vec![
                        ("id", text_value(&reaction_message_id)),
                        ("channel_id", text_value(&channel_id)),
                        ("guild_id", text_value(&guild_id)),
                        ("content", text_value("")),
                    ])
                };
                extra.push(("message", message));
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

// 📌 メディア実ファイル・外部コマンドの実接続実装
include!("host_extras.rs");
