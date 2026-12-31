// 📌 sync サブコマンドと --watch ホットリロード
// 💡 Go単体版 cliSync / cli_watch.go の移植
// 🔐 トークンは環境変数 DISCORD_TOKEN からだけ読む

// 💡 同期計画の表示（commands.sync_plan）
fn print_sync_plan(program: &PyValue) -> Result<(), String> {
    let target = program.clone();
    let plan = compiler_call(|| {
        compiler::fn_commands_sync_plan(
            compiler::py_nil(),
            &[target],
            &compiler::py_nil(),
        )
    })?;
    let get = |key: &str| {
        compiler::py_dict_get(
            plan.clone(),
            compiler::py_str(key),
            compiler::py_nil(),
        )
    };
    println!("command_sync: {}", compiler::py_str_of(get("mode")));
    let global: Vec<String> = compiler::py_iter(&get("global"))
        .into_iter()
        .map(compiler::py_str_of)
        .collect();
    if !global.is_empty() {
        println!("  global: {}", global.join(", "));
    }
    let guilds = get("guilds");
    for key in compiler::py_iter(&guilds) {
        let names: Vec<String> = compiler::py_iter(
            &compiler::py_dict_get(
                guilds.clone(),
                key.clone(),
                compiler::py_nil(),
            ),
        )
        .into_iter()
        .map(compiler::py_str_of)
        .collect();
        println!(
            "  guild {}: {}",
            compiler::py_str_of(key),
            names.join(", ")
        );
    }
    Ok(())
}

// 💡 パス区切りの逃がし（url.PathEscape相当）
fn sync_path_escape(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'
            | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

// 💡 トークンを確かめてアプリIDを返す
fn verify_token(rest: &Rest) -> Result<String, String> {
    let me = rest.request("GET", "/users/@me", None)?;
    let mut app_id = field_text(&me, "id");
    if let Ok(app) = rest.request("GET", "/applications/@me", None) {
        let id = field_text(&app, "id");
        if !id.is_empty() {
            app_id = id;
        }
    }
    Ok(app_id)
}

// 💡 登録計画へsync_modeを反映する（guilds方式だけ）
fn sync_plan_for_mode(
    ir: &Value,
) -> (Value, Vec<(String, Value)>) {
    let (global, mut guilds) = commands_json(ir);
    let mode = field_text(&field(ir, "bot"), "sync_mode");
    if mode == "guilds" && !global.items().is_empty() {
        for guild_value in
            list_field(&field(ir, "bot"), "sync_guild_ids")
        {
            let guild_id = to_text(&guild_value);
            let mut merged = global.items();
            if let Some((_, existing)) = guilds
                .iter()
                .find(|(id, _)| *id == guild_id)
            {
                merged.extend(existing.items());
            }
            if let Some(pair) =
                guilds.iter_mut().find(|(id, _)| *id == guild_id)
            {
                pair.1 = Value::list(merged);
            } else {
                guilds.push((guild_id, Value::list(merged)));
            }
        }
        return (Value::list(Vec::new()), guilds);
    }
    (global, guilds)
}

// 💡 同期だけを実行する（Gatewayへ接続せずRESTで一括登録する）
fn sync_commands_only(
    ir: &Value,
    rest: &Rest,
) -> Result<(), String> {
    let app_id = verify_token(rest)?;
    let (global, mut guilds) = sync_plan_for_mode(ir);
    if !global.items().is_empty() {
        rest.request(
            "PUT",
            &format!(
                "/applications/{}/commands",
                sync_path_escape(&app_id)
            ),
            Some(&global),
        )?;
        println!(
            "全体用コマンドを同期しました（{}件）。",
            global.items().len()
        );
    }
    guilds.sort_by(|left, right| left.0.cmp(&right.0));
    for (guild_id, commands) in guilds {
        rest.request(
            "PUT",
            &format!(
                "/applications/{}/guilds/{}/commands",
                sync_path_escape(&app_id),
                sync_path_escape(&guild_id)
            ),
            Some(&commands),
        )?;
        println!(
            "サーバー {} へコマンドを同期しました（{}件）。",
            guild_id,
            commands.items().len()
        );
    }
    Ok(())
}

// 📌 sync サブコマンド
fn cli_sync(args: &[String]) -> i32 {
    let mut file = String::new();
    let mut shared_store = String::new();
    let mut dry_run = false;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--dry-run" {
            dry_run = true;
            index += 1;
        } else if arg == "--shared-store" && index + 1 < args.len() {
            shared_store = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--shared-store=")
        {
            shared_store = value.to_string();
            index += 1;
        } else if !arg.starts_with('-') && file.is_empty() {
            file = arg.clone();
            index += 1;
        } else {
            eprintln!("エラー: 知らない引数です: {}", arg);
            return 2;
        }
    }
    if file.is_empty() {
        eprintln!(
            "使い方: saba sync <file.saba> [--dry-run] \
             [--shared-store <file>]"
        );
        return 2;
    }
    let program = match load_and_check(&file) {
        Ok(program) => program,
        Err(message) => return cli_error(&message),
    };
    if let Err(message) = print_sync_plan(&program) {
        return cli_error(&message);
    }
    if dry_run {
        println!("dry-run: Discordへ接続しません。");
        return 0;
    }
    // 🔐 トークンは環境変数からだけ読む
    let token = env::var("DISCORD_TOKEN").unwrap_or_default();
    if token.is_empty() {
        return cli_error(
            "環境変数 DISCORD_TOKEN が設定されていません。\
             トークンはコードへ書かず、環境変数で渡してください。",
        );
    }
    let text = match compile_to_ir(&program) {
        Ok(text) => text,
        Err(message) => return cli_error(&message),
    };
    let ir = match JsonParser::parse(&text) {
        Ok(ir) => ir,
        Err(message) => return cli_error(&message),
    };
    if !shared_store.is_empty() {
        env::set_var("SABA_SHARED_STORE_PATH", &shared_store);
    }
    // 💡 Go版と同じくVMを作って保存先の用意を通す
    let store_path = env::var_os("SABA_IR_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let shared_path = env::var_os("SABA_SHARED_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    if let Err(message) =
        Vm::new_with_shared(ir.clone(), store_path, shared_path)
    {
        return cli_error(&message);
    }
    let rest = Rest::new(token.trim().to_string());
    if let Err(message) = sync_commands_only(&ir, &rest) {
        return cli_error(&message);
    }
    println!("コマンド同期が終わりました。");
    0
}

// 📌 ホットリロード（--watch）
// 💡 実接続中に .saba（import先含む）の変更を1秒ごとに確かめ、
// 💡 検査を通った版だけを採用する。壊れた版では前の版で動き続ける

// 💡 ファイルの変更判定用（更新時刻と大きさ）
#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    mtime_nano: i128,
    size: u64,
}

// 💡 ソースの変更を見張り、検査を通った版だけを渡す
struct ProgramReloader {
    entry: String,
    program: PyValue,
    stamps: Vec<(String, FileStamp)>,
}

// 💡 プログラムが読んだ全ファイルの現在状態
fn program_stamps(program: &PyValue) -> Vec<(String, FileStamp)> {
    let mut names: Vec<String> =
        compiler::py_iter(&node_field(program, "source_files"))
            .into_iter()
            .map(compiler::py_str_of)
            .collect();
    if names.is_empty() {
        let entry = node_str(program, "entry_file");
        if !entry.is_empty() {
            names.push(entry);
        } else {
            let filename = node_str(program, "filename");
            if !filename.is_empty() {
                names.push(filename);
            }
        }
    }
    names
        .into_iter()
        .map(|name| {
            let stamp = match fs::metadata(&name) {
                Ok(info) => {
                    let mtime_nano = info
                        .modified()
                        .ok()
                        .and_then(|time| {
                            time.duration_since(
                                std::time::UNIX_EPOCH,
                            )
                            .ok()
                        })
                        .map(|duration| duration.as_nanos() as i128)
                        .unwrap_or(0);
                    FileStamp {
                        mtime_nano,
                        size: info.len(),
                    }
                }
                Err(_) => FileStamp {
                    mtime_nano: 0,
                    size: 0,
                },
            };
            (name, stamp)
        })
        .collect()
}

impl ProgramReloader {
    // 💡 入口ファイルと現在のプログラムから見張りを作る
    fn new(entry: &str, program: PyValue) -> ProgramReloader {
        let stamps = program_stamps(&program);
        ProgramReloader {
            entry: entry.to_string(),
            program,
            stamps,
        }
    }

    // 💡 変わっていて検査を通れば新プログラム、変わりなければNone
    fn check_changed(
        &mut self,
    ) -> Result<Option<PyValue>, String> {
        if program_stamps(&self.program) == self.stamps {
            return Ok(None);
        }
        let candidate = load_program(&self.entry)?;
        check_program_silent(&candidate)
            .map_err(|(message, _)| message)?;
        let old_bot = node_field(&self.program, "bot");
        let new_bot = node_field(&candidate, "bot");
        for field_name in [
            "intents",
            "shard_mode",
            "shard_count",
            "shard_ids",
            "voice_recording",
            "guild_leave",
        ] {
            let old = compiler::py_repr(node_field(&old_bot, field_name));
            let new = compiler::py_repr(node_field(&new_bot, field_name));
            if old != new {
                return Err(
                    "intents・sharding・voice_recording・guild_leave \
                     の変更はホットリロードできません。\
                     Botを再起動してください。前の版で動き続けます。"
                        .to_string(),
                );
            }
        }
        self.program = candidate.clone();
        self.stamps = program_stamps(&candidate);
        Ok(Some(candidate))
    }

    // 💡 現在のファイル状態を既読にする（失敗時の再試行抑制用）
    fn mark_seen(&mut self) {
        self.stamps = program_stamps(&self.program);
    }
}

// 💡 共有storeを使う宣言があるか
fn has_shared_store(program: &PyValue) -> bool {
    for entry in compiler::py_iter(&node_field(program, "stores")) {
        let decl_shared = node_bool(&entry, "shared");
        for field in compiler::py_iter(&node_field(&entry, "fields")) {
            if decl_shared || node_bool(&field, "shared") {
                return true;
            }
        }
    }
    for entry in compiler::py_iter(&node_field(program, "histories")) {
        if node_bool(&entry, "shared") {
            return true;
        }
    }
    let bot = node_field(program, "bot");
    !compiler::py_iter(&node_field(&bot, "env_override")).is_empty()
}

// 💡 私的storeが要る宣言・組み込みがあるか
fn needs_private_store(program: &PyValue, ir_text: &str) -> bool {
    if node_count(program, "reminders") > 0 {
        return true;
    }
    for entry in compiler::py_iter(&node_field(program, "histories")) {
        if !node_bool(&entry, "shared") {
            return true;
        }
    }
    for entry in compiler::py_iter(&node_field(program, "stores")) {
        let decl_shared = node_bool(&entry, "shared");
        for field in compiler::py_iter(&node_field(&entry, "fields")) {
            if !decl_shared && !node_bool(&field, "shared") {
                return true;
            }
        }
    }
    [
        "session_set",
        "session_get",
        "session_exists",
        "session_delete",
        "session_keys",
        "invite_join",
        "invite_leave",
        "invite_snapshot",
        "invite_stats",
        "invite_stats_for",
    ]
    .iter()
    .any(|name| ir_text.contains(&format!("\"{}\"", name)))
}

// 💡 watch用の既定store保存先（.saba の隣）
fn watch_default_store_path(file: &str) -> String {
    let ext = Path::new(file)
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    format!("{}.store.db", file.trim_end_matches(&ext))
}

// 📌 watch の設定（スレッド内に保持し、Gateway側から呼ばれる）
struct WatchState {
    reloader: ProgramReloader,
    default_store_path: String,
    started: bool,
    last_check: Option<std::time::Instant>,
}

thread_local! {
    static WATCH_STATE: RefCell<Option<WatchState>> =
        RefCell::new(None);
}

// 💡 watch付きでIRを実行する
fn run_ir_text_watch(
    ir_text: &str,
    entry: &str,
    program: PyValue,
    default_store_path: String,
) {
    WATCH_STATE.with(|state| {
        *state.borrow_mut() = Some(WatchState {
            reloader: ProgramReloader::new(entry, program),
            default_store_path,
            started: false,
            last_check: None,
        });
    });
    run_ir_text(ir_text, false);
}

// 💡 READY後に監視開始を告げる（1回だけ）
fn watch_ready(_bot: &mut Bot) {
    WATCH_STATE.with(|state| {
        if let Some(watch) = state.borrow_mut().as_mut() {
            if !watch.started {
                watch.started = true;
                println!("ホットリロードの監視を始めました。");
            }
        }
    });
}

// 💡 1秒ごとに変更を確かめる（Gateway・再接続待ちから呼ばれる）
fn watch_tick(bot: &mut Bot) {
    // 💡 候補の取り出し（借用を長く持たない）
    let candidate = WATCH_STATE.with(|state| {
        let mut state = state.borrow_mut();
        let watch = state.as_mut()?;
        if !watch.started {
            return None;
        }
        let now = std::time::Instant::now();
        if let Some(last) = watch.last_check {
            if now.duration_since(last)
                < std::time::Duration::from_secs(1)
            {
                return None;
            }
        }
        watch.last_check = Some(now);
        match watch.reloader.check_changed() {
            Ok(candidate) => candidate.map(|program| {
                (program, watch.default_store_path.clone())
            }),
            Err(message) => {
                eprintln!(
                    "ホットリロードできませんでした\
                     （前の版で動き続けます）: {}",
                    message
                );
                watch.reloader.mark_seen();
                None
            }
        }
    });
    let (candidate, default_store_path) = match candidate {
        Some(found) => found,
        None => return,
    };
    if let Err(message) =
        adopt_reloaded(bot, &candidate, &default_store_path)
    {
        eprintln!(
            "ホットリロードできませんでした\
             （前の版で動き続けます）: {}",
            message
        );
    }
}

// 💡 検査を通った新版へ切り替える（失敗したら旧版のまま）
fn adopt_reloaded(
    bot: &mut Bot,
    candidate: &PyValue,
    default_store_path: &str,
) -> Result<(), String> {
    let text = compile_to_ir(candidate)?;
    let ir = JsonParser::parse(&text)?;
    if has_shared_store(candidate)
        && env::var("SABA_SHARED_STORE_PATH")
            .map(|value| value.is_empty())
            .unwrap_or(true)
    {
        return Err(
            "共有store（shared の項目・共有履歴・env override）の\
             保存先が指定されていません。--shared-store か環境変数 \
             SABA_SHARED_STORE_PATH で指定してください。"
                .to_string(),
        );
    }
    if needs_private_store(candidate, &text)
        && env::var("SABA_IR_STORE_PATH")
            .map(|value| value.is_empty())
            .unwrap_or(true)
        && !default_store_path.is_empty()
    {
        env::set_var("SABA_IR_STORE_PATH", default_store_path);
    }
    let store_path = env::var_os("SABA_IR_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let shared_path = env::var_os("SABA_SHARED_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let mut vm = Vm::new_with_shared(ir, store_path, shared_path)?;
    // 💡 store・履歴・reminder・音声状態は旧VMから引き継ぐ
    vm.store_data = bot.vm.store_data.clone();
    vm.shared_data = bot.vm.shared_data.clone();
    vm.buckets = bot.vm.buckets.clone();
    vm.voice_statuses = bot.vm.voice_statuses.clone();
    vm.voice_queues = bot.vm.voice_queues.clone();
    vm.known_reminder_ids = bot.vm.known_reminder_ids.clone();
    vm.host = bot.vm.host.clone();
    vm.dry_run = bot.vm.dry_run;
    bot.vm = vm;
    bot.voice_used = None;
    bot.cooldowns.clear();
    // 💡 コマンドを登録し直し、scheduleとreminderを張り直す
    register_commands_watch(bot);
    bot.init_schedules();
    bot.armed.clear();
    let context = bot.base_context(Vec::new());
    let target = Target::none(context);
    bot.arm_reminders(&target);
    bot.start_voice_event_polling();
    apply_declared_presence(bot);
    println!(
        "ソースの変更を読み直しました（{} ファイル）。",
        node_count(candidate, "source_files")
    );
    Ok(())
}

// 💡 コマンドを登録し直す（外れたサーバー分は消す）
fn register_commands_watch(bot: &mut Bot) {
    let (global, guilds) = commands_json(&bot.vm.ir.clone());
    let app_id = bot.state.borrow().app_id.clone();
    match bot.state.borrow().rest.request(
        "PUT",
        &format!("/applications/{}/commands", sync_path_escape(&app_id)),
        Some(&global),
    ) {
        Ok(_) => println!(
            "コマンドを {} 件登録しました。",
            global.items().len()
        ),
        Err(message) => {
            eprintln!("コマンド登録に失敗しました: {}", message)
        }
    }
    let current: Vec<String> =
        guilds.iter().map(|(id, _)| id.clone()).collect();
    for guild_id in bot.registered_guilds.clone() {
        if current.contains(&guild_id) {
            continue;
        }
        let empty = Value::list(Vec::new());
        if let Err(message) = bot.state.borrow().rest.request(
            "PUT",
            &format!(
                "/applications/{}/guilds/{}/commands",
                sync_path_escape(&app_id),
                sync_path_escape(&guild_id)
            ),
            Some(&empty),
        ) {
            eprintln!(
                "サーバー {} のコマンド削除に失敗しました: {}",
                guild_id, message
            );
        }
    }
    for (guild_id, commands) in &guilds {
        match bot.state.borrow().rest.request(
            "PUT",
            &format!(
                "/applications/{}/guilds/{}/commands",
                sync_path_escape(&app_id),
                sync_path_escape(guild_id)
            ),
            Some(commands),
        ) {
            Ok(_) => println!(
                "サーバー {} へコマンドを {} 件登録しました。",
                guild_id,
                commands.items().len()
            ),
            Err(message) => eprintln!(
                "サーバー {} へのコマンド登録に失敗しました: {}",
                guild_id, message
            ),
        }
    }
    bot.registered_guilds = current;
    bot.commands_registered = true;
}

// 💡 bot宣言のプレゼンスをGatewayへ送る（宣言がある場合だけ）
fn apply_declared_presence(bot: &mut Bot) {
    let bot_decl = field(&bot.vm.ir, "bot");
    let status = field_text(&bot_decl, "presence_status");
    if status.is_empty() {
        return;
    }
    let sender = match bot.state.borrow().presence_tx.clone() {
        Some(sender) => sender,
        None => return,
    };
    let activity = field_text(&bot_decl, "presence_activity");
    let text = field_text(&bot_decl, "presence_text");
    let mut activities: Vec<Value> = Vec::new();
    if !text.is_empty() && activity != "none" {
        let kind = match activity.as_str() {
            "playing" => 0.0,
            "streaming" => 1.0,
            "listening" => 2.0,
            "watching" => 3.0,
            "competing" => 5.0,
            "custom" => 4.0,
            _ => 0.0,
        };
        let item = obj(vec![
            (
                "name",
                text_value(if activity == "custom" {
                    "Custom Status"
                } else {
                    &text
                }),
            ),
            ("type", Value::Num(kind)),
        ]);
        if activity == "custom" {
            item.set("state", text_value(&text));
        }
        let url = field_text(&bot_decl, "presence_url");
        if !url.is_empty() {
            item.set("url", text_value(&url));
        }
        activities.push(item);
    }
    let payload = obj(vec![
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
    if sender.send(to_serde(&payload).to_string()).is_err() {
        eprintln!("presenceの更新に失敗しました: Gateway送信口が閉じています");
    }
}

#[cfg(test)]
mod sync_watch_tests {
    use super::*;
    use std::io::{Read, Write};

    // 🧪 モックRESTサーバー（応答を順に返す）
    fn mock_rest(
        responses: Vec<String>,
    ) -> (String, std::sync::mpsc::Receiver<String>) {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for response in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = stream.set_read_timeout(Some(
                    std::time::Duration::from_secs(5),
                ));
                let mut raw: Vec<u8> = Vec::new();
                let mut buf = [0u8; 8192];
                loop {
                    match stream.read(&mut buf) {
                        Ok(0) => break,
                        Ok(read) => {
                            raw.extend_from_slice(&buf[..read]);
                            let text =
                                String::from_utf8_lossy(&raw);
                            if let Some(split) =
                                text.find("\r\n\r\n")
                            {
                                let length = text[..split]
                                    .lines()
                                    .find_map(|line| {
                                        line.to_lowercase()
                                            .strip_prefix(
                                                "content-length:",
                                            )
                                            .and_then(|value| {
                                                value
                                                    .trim()
                                                    .parse::<usize>()
                                                    .ok()
                                            })
                                    })
                                    .unwrap_or(0);
                                if raw.len() >= split + 4 + length {
                                    break;
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
                let _ = tx.send(
                    String::from_utf8_lossy(&raw).to_string(),
                );
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: \
                     application/json\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{}",
                    response.len(),
                    response
                );
            }
        });
        (format!("http://{}", addr), rx)
    }

    #[test]
    fn sync_puts_global_and_guilds() {
        compiler::py_init_all();
        let (base, rx) = mock_rest(vec![
            "{\"id\":\"111\"}".to_string(),
            "{\"id\":\"222\"}".to_string(),
            "[]".to_string(),
        ]);
        let mut rest = Rest::new("dummy-token".to_string());
        rest.base = base;
        let ir = JsonParser::parse(
            "{\"format\":\"sabalang-ir\",\"version\":5,\
             \"bot\":{\"name\":\"t\",\"sync_mode\":\"guilds\",\
             \"sync_guild_ids\":[\"999\"]},\
             \"commands\":[{\"name\":\"ping\",\"path\":[\"ping\"],\
             \"description\":\"d\",\"options\":[]}],\
             \"context_menus\":[]}",
        )
        .unwrap();
        sync_commands_only(&ir, &rest).unwrap();
        let requests: Vec<String> = rx.iter().collect();
        assert_eq!(requests.len(), 3);
        assert!(requests[0].contains("GET /users/@me"));
        assert!(requests[1].contains("GET /applications/@me"));
        // 💡 guilds方式では全体用を指定サーバーへ写す
        assert!(requests[2]
            .contains("PUT /applications/222/guilds/999/commands"));
        assert!(requests[2].contains("ping"));
    }

    #[test]
    fn reloader_keeps_broken_and_rejects_intents() {
        compiler::py_init_all();
        let dir = env::temp_dir().join(format!(
            "saba-rust-watch-{}",
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let entry = dir.join("bot.saba");
        let source = "bot \"t\" {\n  intents guilds\n}\n\
                      command ping {\n  description \"d\"\n  \
                      reply \"pong\"\n}\n";
        fs::write(&entry, source).unwrap();
        let program =
            load_program(entry.to_str().unwrap()).unwrap();
        let mut reloader =
            ProgramReloader::new(entry.to_str().unwrap(), program);
        assert!(reloader.check_changed().unwrap().is_none());
        // 🧪 壊れた版はエラーで前版保持
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(&entry, "bot \"t\" {\n  intents guilds\n").unwrap();
        assert!(reloader.check_changed().is_err());
        reloader.mark_seen();
        // 🧪 intents変更は拒否
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(
            &entry,
            source.replace("intents guilds", "intents guilds, guild_messages"),
        )
        .unwrap();
        let error = reloader.check_changed().unwrap_err();
        assert!(error.contains("ホットリロードできません"));
        reloader.mark_seen();
        // 🧪 通常変更は採用
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(&entry, source.replace("pong", "pong2")).unwrap();
        assert!(reloader.check_changed().unwrap().is_some());
        let _ = fs::remove_dir_all(&dir);
    }
}
