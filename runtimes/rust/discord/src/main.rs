// 📌 SabaLang Rust実接続（Discord Gateway + REST）
// 💡 VM本体は ../main.rs を include! して再利用し、重複を持たない
// 💡 dry-run単体ビルド（rustc main.rs）は外部クレートなしのまま
// 💡 使い方: DISCORD_TOKEN=... cargo run --release -- bot.ir.json
// 💡 動作確認: cargo run -- bot.ir.json --dry-run（トークン不要）
// 🔐 トークンは環境変数 DISCORD_TOKEN をこのランタイムだけが読む
// 🔐 接続先は discord.com のRESTと、そこが返すGatewayだけに固定する
// 🔐 メンションは許可宣言がない限り allowed_mentions parse=[]
// 🔐 命令数上限10000はイベント単位でVM側が維持する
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

// 📌 Discord REST（接続先は discord.com に固定）
const API_BASE: &str = "https://discord.com/api/v10";

struct Rest {
    token: String,
    agent: ureq::Agent,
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
        }
    }

    // 💡 APIを呼ぶ。429はretry_afterだけ待って最大3回まで
    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        let url = format!("{}{}", API_BASE, path);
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
    if bool_field(option, "autocomplete") {
        out.set("autocomplete", Value::Bool(true));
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

// 💡 全コマンド（サブコマンド・context menu含む）の登録形式
fn commands_json(ir: &Value) -> Value {
    let mut top: Vec<Value> = Vec::new();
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
            top.push(obj(vec![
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
            ]));
            continue;
        }
        let parent_index = match parents.get(&path[0]) {
            Some(index) => *index,
            None => {
                let group = list_field(ir, "command_groups")
                    .into_iter()
                    .find(|group| {
                        field_text(group, "name") == path[0]
                    });
                let group_description = group
                    .as_ref()
                    .map(|group| field_text(group, "description"))
                    .unwrap_or_default();
                top.push(obj(vec![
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
                ]));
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
        let parent = top[parent_index].clone();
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
                    parent_options.push(obj(vec![
                        ("name", text_value(&path[1])),
                        ("type", Value::Num(2.0)),
                        ("description", text_value(&path[1])),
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
        top.push(obj(vec![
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
        ]));
    }
    Value::list(top)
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
}

// 💡 遅延実行中のリマインダー
struct ArmedReminder {
    due_epoch: f64,
    channel_id: Option<String>,
    base_context: Value,
}

struct Bot {
    vm: Vm,
    rest: Rest,
    app_id: String,
    user_id: String,
    channels_by_name: HashMap<String, String>,
    schedules: Vec<ScheduleState>,
    armed: HashMap<String, ArmedReminder>,
    started: Instant,
}

impl Bot {
    // 💡 文脈の土台（bot情報）
    fn base_context(&self, extra: Vec<(&str, Value)>) -> Value {
        let context = obj(vec![(
            "bot",
            obj(vec![
                ("ping", Value::Num(0.0)),
                (
                    "uptime",
                    Value::Num(self.started.elapsed().as_secs_f64()),
                ),
            ]),
        )]);
        for (key, value) in extra {
            context.set(key, value);
        }
        context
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
            if let Some(id) = self.channels_by_name.get(label) {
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
            self.rest.request(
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
            self.rest.request(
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
            self.rest.request(
                "PATCH",
                &format!(
                    "/webhooks/{}/{}/messages/@original",
                    self.app_id, interaction.token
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
        self.rest.request(
            "POST",
            &format!(
                "/webhooks/{}/{}",
                self.app_id, interaction.token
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
                            return self.interaction_reply(
                                interaction,
                                body,
                                ephemeral,
                                kind == "update",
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
                                self.rest.request(
                                    "PATCH",
                                    &format!(
                                        "/channels/{}/messages/{}",
                                        channel, message_id
                                    ),
                                    Some(&body),
                                )?;
                                return Ok(());
                            }
                        }
                        self.rest.request(
                            "POST",
                            &format!("/channels/{}/messages", channel),
                            Some(&body),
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
                                self.rest.request(
                                    "POST",
                                    &format!(
                                        "/channels/{}/messages",
                                        channel
                                    ),
                                    Some(&message_body(&action)),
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
                        self.rest.request(
                            "PATCH",
                            &format!(
                                "/channels/{}/messages/{}",
                                channel, message_id
                            ),
                            Some(&body),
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
                                self.rest.request(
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
                                self.rest.request(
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
                                self.rest.request(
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
                            self.rest.request(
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
                    _ => {
                        let text = field_text(&action, "text");
                        if !text.is_empty() {
                            println!("{}", text);
                        }
                        Ok(())
                    }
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
            let actions = self.run_vm(|vm| {
                vm.run_reminder(&name, &args, &context)
            });
            let mut target = Target::none(armed.base_context);
            target.channel_id = armed.channel_id;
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
                }
            })
            .collect();
    }

    // 💡 期限が来た定時実行を回す
    fn fire_schedules(&mut self) {
        let now = now_seconds();
        let mut due: Vec<String> = Vec::new();
        for schedule in self.schedules.iter_mut() {
            if schedule.next_epoch <= now {
                due.push(schedule.name.clone());
                schedule.next_epoch = if schedule.kind == "daily" {
                    next_daily(&schedule.time, &schedule.zone, now)
                } else if schedule.interval_seconds > 0.0 {
                    now + schedule.interval_seconds
                } else {
                    f64::INFINITY
                };
            }
        }
        for name in due {
            let context = self.base_context(Vec::new());
            let actions = self.run_vm(|vm| {
                vm.run_schedule(&name, &context)
            });
            let mut target = Target::none(context);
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
        ])
    }

    // 💡 ready: ハンドラ・コマンド登録・定時実行・残リマインダー
    fn on_ready(&mut self, data: &Value) {
        self.user_id = field_text(&field(data, "user"), "id");
        let app_id = field_text(&field(data, "application"), "id");
        if !app_id.is_empty() {
            self.app_id = app_id;
        }
        if self.app_id.is_empty() {
            self.app_id = self.user_id.clone();
        }
        let context = self.base_context(Vec::new());
        let actions =
            self.run_vm(|vm| vm.run_handler("ready", &context, None));
        let mut target = Target::none(context);
        self.execute(actions, &mut target);
        // 💡 コマンド登録（全体を置き換える）
        let commands = commands_json(&self.vm.ir.clone());
        match self.rest.request(
            "PUT",
            &format!("/applications/{}/commands", self.app_id),
            Some(&commands),
        ) {
            Ok(_) => println!("コマンドを登録しました。"),
            Err(message) => {
                eprintln!("エラー: コマンド登録に失敗しました: {}", message)
            }
        }
        self.init_schedules();
        // 💡 再起動前に残っていたリマインダーも仕掛け直す
        let context = self.base_context(Vec::new());
        let target = Target::none(context);
        self.arm_reminders(&target);
    }

    // 💡 チャンネル名を覚える（sendの名前解決用）
    fn on_guild_create(&mut self, data: &Value) {
        for channel in list_field(data, "channels") {
            let name = field_text(&channel, "name");
            let id = field_text(&channel, "id");
            if !name.is_empty() && is_id(&id) {
                self.channels_by_name.insert(name, id);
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
        let user = Self::user_context(&author);
        let embeds = embed_list(data);
        let embed_count = embeds.len() as f64;
        let context = self.base_context(vec![
            (
                "message",
                obj(vec![
                    ("id", text_value(&field_text(data, "id"))),
                    (
                        "content",
                        text_value(&field_text(data, "content")),
                    ),
                    ("embeds", Value::list(embeds)),
                    ("embed_count", Value::Num(embed_count)),
                    (
                        "author",
                        obj(vec![
                            (
                                "id",
                                text_value(&field_text(
                                    &author, "id",
                                )),
                            ),
                            (
                                "bot",
                                Value::Bool(bool_field(
                                    &author, "bot",
                                )),
                            ),
                        ]),
                    ),
                ]),
            ),
            (
                "channel",
                obj(vec![("id", text_value(&channel_id))]),
            ),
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
            ("author", user),
        ]);
        let content = field_text(data, "content");
        let prefix_commands = self.vm.section("prefix_commands");
        let bot_prefix =
            field_text(&field(&self.vm.ir, "bot"), "prefix");
        let context_for_run = context.clone();
        let actions = self.run_vm(|vm| {
            vm.run_handler("message", &context_for_run, None)?;
            // 💡 プレフィックスコマンドは宣言した接頭辞と名前・別名だけ
            for command in &prefix_commands {
                let prefix = {
                    let declared = field_text(command, "prefix");
                    if declared.is_empty() {
                        bot_prefix.clone()
                    } else {
                        declared
                    }
                };
                if prefix.is_empty()
                    || !content.starts_with(&prefix)
                {
                    continue;
                }
                let rest = content[prefix.len()..].trim();
                let mut parts = rest.split_whitespace();
                let name = match parts.next() {
                    Some(name) => name.to_string(),
                    None => continue,
                };
                let matched = field_text(command, "name") == name
                    || list_field(command, "aliases")
                        .iter()
                        .any(|alias| to_text(alias) == name);
                if !matched {
                    continue;
                }
                let rest_parts: Vec<String> =
                    parts.map(|part| part.to_string()).collect();
                let options = Value::empty_object();
                let declared_options =
                    list_field(command, "options");
                for (index, option) in
                    declared_options.iter().enumerate()
                {
                    let value = if index + 1
                        == declared_options.len()
                    {
                        rest_parts[index.min(rest_parts.len())..]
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
                vm.run_prefix_command(
                    &name,
                    &options,
                    &context_for_run,
                )?;
                break;
            }
            Ok(())
        });
        let mut target = Target::none(context);
        target.channel_id = Some(channel_id);
        target.message_id = Some(field_text(data, "id"));
        target.guild_id = if guild_id.is_empty() {
            None
        } else {
            Some(guild_id)
        };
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
        let user = Self::user_context(&user_raw);
        let context = self.base_context(vec![
            (
                "channel",
                obj(vec![("id", text_value(&channel_id))]),
            ),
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
            ("author", user),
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
        let inner = field(data, "data");
        let actions: Vec<Value> = match interaction_type {
            // 💡 pingにはpongを返す
            1 => {
                if let Some(interaction) = target.interaction.as_mut()
                {
                    let callback =
                        obj(vec![("type", Value::Num(1.0))]);
                    let _ = self.rest.request(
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
                    target.base_context = context.clone();
                    let name = field_text(&inner, "name");
                    let kind = if data_type == 2 {
                        "context_user"
                    } else {
                        "context_message"
                    };
                    self.run_vm(|vm| {
                        vm.run_context_menu(
                            &name,
                            Some(kind),
                            &context,
                        )
                    })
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
                    self.run_vm(|vm| {
                        vm.run_command(&qualified, &options, &context)
                    })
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
                    context.set("selected", selected.clone());
                    context.set(
                        "value",
                        selected
                            .items()
                            .first()
                            .cloned()
                            .unwrap_or(Value::Null),
                    );
                    target.base_context = context.clone();
                    self.run_vm(|vm| {
                        vm.run_handler(
                            "select",
                            &context,
                            Some(&custom_id),
                        )
                    })
                }
            }
            // 💡 オートコンプリートは空の候補で応答する
            4 => {
                if let Some(interaction) = target.interaction.as_mut()
                {
                    let callback = obj(vec![
                        ("type", Value::Num(8.0)),
                        (
                            "data",
                            obj(vec![(
                                "choices",
                                Value::list(Vec::new()),
                            )]),
                        ),
                    ]);
                    let _ = self.rest.request(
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
                for row in list_field(&inner, "components") {
                    for component in
                        list_field(&row, "components")
                    {
                        values.set(
                            &field_text(&component, "custom_id"),
                            text_value(&field_text(
                                &component, "value",
                            )),
                        );
                    }
                }
                self.run_vm(|vm| {
                    vm.run_modal(&custom_id, &values, &context)
                })
            }
            _ => Vec::new(),
        };
        self.execute(actions, &mut target);
    }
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
    let gateway = bot.rest.request("GET", "/gateway/bot", None)?;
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
    let mut heartbeat_interval = Duration::from_secs(40);
    let mut next_heartbeat = Instant::now() + heartbeat_interval;
    let mut heartbeat_acked = true;
    let mut identified = false;
    loop {
        // 💡 定時実行とリマインダーは接続中も回す
        bot.fire_schedules();
        bot.fire_reminders();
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
                            "MESSAGE_CREATE" => {
                                bot.on_message(&data);
                            }
                            "INTERACTION_CREATE" => {
                                bot.on_interaction(&data);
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
    let mut vm = match Vm::new(ir, store_path) {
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
    let mut bot = Bot {
        vm,
        rest: Rest::new(token.clone()),
        app_id: String::new(),
        user_id: String::new(),
        channels_by_name: HashMap::new(),
        schedules: Vec::new(),
        armed: HashMap::new(),
        started: Instant::now(),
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
}
