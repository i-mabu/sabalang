// 📌 単体バイナリのCLI
// 💡 check / compile / run / new / format / test / doctor を
// 💡 Python版・Go単体版と同じ表示・文面へ寄せる
// 💡 未対応コマンドは明示エラーで案内する（黙って成功しない）

use compiler::PyValue;

// 💡 版番号。リリース時はタグに合わせる
const SABA_VERSION: &str = "0.37.1";

// 📌 import の上限（loader.py・Go版と同じ）
const MAX_IMPORT_FILES: usize = 50;
const MAX_SOURCE_BYTES: usize = 2_000_000;

// 💡 コンパイラ呼び出しを例外捕捉で包む
// 💡 Python例外は panic_any(PyValue) で飛んでくる
fn compiler_call<T, F: FnOnce() -> T>(body: F) -> Result<T, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(value) => Ok(value),
        Err(payload) => Err(format_panic(payload)),
    }
}

// 💡 panicの中身を日本語エラー文にする
fn format_panic(payload: Box<dyn std::any::Any + Send>) -> String {
    let wrapped = payload
        .downcast_ref::<compiler::PyPanic>()
        .map(|panic| &panic.0);
    if let Some(value) = wrapped
        .or_else(|| payload.downcast_ref::<PyValue>())
    {
        return match value {
            PyValue::SabaError(error) => error.borrow().format(),
            PyValue::Exc(exc) => {
                if exc.args.is_empty() {
                    exc.type_name.clone()
                } else {
                    format!(
                        "{}: {}",
                        exc.type_name,
                        compiler::py_str_of(exc.args[0].clone())
                    )
                }
            }
            other => compiler::py_str_of(other.clone()),
        };
    }
    if let Some(text) = payload.downcast_ref::<&str>() {
        return text.to_string();
    }
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    "内部エラーが発生しました。".to_string()
}

// 💡 ~ をホームへ開く
fn expand_home(path: &str) -> PathBuf {
    if path == "~" || path.starts_with("~/") {
        if let Ok(home) = env::var("HOME") {
            return PathBuf::from(home).join(path.trim_start_matches("~/"));
        }
    }
    PathBuf::from(path)
}

// 💡 ノードのフィールドを読む
fn node_field(node: &PyValue, name: &str) -> PyValue {
    compiler::py_get_attr(node.clone(), name)
}

// 💡 ノードのフィールドを書く
fn set_node_field(node: &PyValue, name: &str, value: PyValue) {
    compiler::py_set_attr(node.clone(), name, value);
}

// 💡 リスト系フィールドの要素数
fn node_count(node: &PyValue, name: &str) -> usize {
    compiler::py_iter(&node_field(node, name)).len()
}

// 📌 ファイル読み込みと import 解決（loader.py・Go版の移植）
struct Loader {
    loaded: HashMap<PathBuf, PyValue>,
    order: Vec<PathBuf>,
    total_bytes: usize,
    root: PathBuf,
}

impl Loader {
    // 💡 1ファイル読み込み、import先をまとめたProgramを返す
    fn load_one(
        &mut self,
        path: &Path,
        stack: &[PathBuf],
        importer: Option<&Path>,
        line: PyValue,
    ) -> Result<PyValue, String> {
        if stack.iter().any(|item| item == path) {
            let mut names: Vec<String> = stack
                .iter()
                .map(|item| {
                    item.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string()
                })
                .collect();
            names.push(
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
            );
            return Err(located_error(
                &format!(
                    "import が循環しています（{}）。",
                    names.join(" → ")
                ),
                importer.unwrap_or(path),
                &line,
            ));
        }
        if let Some(program) = self.loaded.get(path) {
            return Ok(program.clone());
        }
        if self.loaded.len() >= MAX_IMPORT_FILES {
            return Err(located_error(
                &format!(
                    "import できるファイルは{}件までです。",
                    MAX_IMPORT_FILES
                ),
                importer.unwrap_or(path),
                &line,
            ));
        }
        let raw = fs::read(path).map_err(|_| {
            located_error(
                &format!("ファイル {} を読めませんでした。", path.display()),
                importer.unwrap_or(path),
                &line,
            )
        })?;
        self.total_bytes += raw.len();
        if self.total_bytes > MAX_SOURCE_BYTES {
            return Err(located_error(
                &format!(
                    "ソースの合計が大きすぎます（{}バイトまで）。",
                    MAX_SOURCE_BYTES
                ),
                importer.unwrap_or(path),
                &line,
            ));
        }
        let source = String::from_utf8(raw).map_err(|_| {
            located_error(
                &format!(
                    "ファイル {} はUTF-8で書いてください。",
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ),
                importer.unwrap_or(path),
                &line,
            )
        })?;
        let source = source.trim_start_matches('\u{feff}').to_string();
        let path_text = path.to_string_lossy().to_string();
        let program = compiler_call(|| {
            compiler::fn_parser_parse_source(
                compiler::py_nil(),
                &[
                    compiler::py_str(&source),
                    compiler::py_str(&path_text),
                ],
                &compiler::py_nil(),
            )
        })?;
        self.loaded.insert(path.to_path_buf(), program.clone());
        self.order.push(path.to_path_buf());
        let merged = new_program_node(node_field(&program, "bot"), &path_text);
        merge_program(&merged, &program);
        set_node_field(
            &merged,
            "extensions",
            compiler::py_list_of(compiler::py_iter(&node_field(
                &program,
                "extensions",
            ))),
        );
        let mut child_stack: Vec<PathBuf> = stack.to_vec();
        child_stack.push(path.to_path_buf());
        for entry in compiler::py_iter(&node_field(&program, "imports")) {
            let pair = compiler::py_iter(&entry);
            if pair.len() < 2 {
                continue;
            }
            let relative = compiler::py_str_of(pair[0].clone());
            let import_line = pair[1].clone();
            let child = self.resolve_import(
                &relative,
                path,
                &import_line,
            )?;
            let child_program = self.load_one(
                &child,
                &child_stack,
                Some(path),
                import_line.clone(),
            )?;
            if compiler::py_truthy(&node_field(&child_program, "bot")) {
                return Err(located_error(
                    "import 先に bot 宣言は書けません。\
                     bot 宣言は入口ファイルに1つだけ書いてください。",
                    path,
                    &import_line,
                ));
            }
            merge_program(&merged, &child_program);
        }
        self.loaded.insert(path.to_path_buf(), merged.clone());
        Ok(merged)
    }

    // 💡 import の相対パスを検査して解決する
    fn resolve_import(
        &self,
        relative: &str,
        importer: &Path,
        line: &PyValue,
    ) -> Result<PathBuf, String> {
        let text = relative.trim();
        if text.is_empty()
            || text.contains("://")
            || text.starts_with('/')
            || text.starts_with('\\')
            || text.starts_with('~')
        {
            return Err(located_error(
                "import には入口ファイルのあるフォルダ配下の\
                 相対パスを書いてください\
                 （例: import \"parts/commands.saba\"）。",
                importer,
                line,
            ));
        }
        if !text.ends_with(".saba") {
            return Err(located_error(
                "import できるのは .saba ファイルだけです。",
                importer,
                line,
            ));
        }
        let candidate = importer
            .parent()
            .unwrap_or(Path::new("."))
            .join(text);
        let candidate = fs::canonicalize(&candidate)
            .unwrap_or_else(|_| absolute_path(&candidate));
        if !candidate.starts_with(&self.root) {
            return Err(located_error(
                "import は入口ファイルのあるフォルダ配下だけに\
                 してください。フォルダ外のファイルは読めません。",
                importer,
                line,
            ));
        }
        match fs::metadata(&candidate) {
            Ok(info) if !info.is_dir() => Ok(candidate),
            _ => Err(located_error(
                &format!("import 先 {} が見つかりません。", text),
                importer,
                line,
            )),
        }
    }
}

// 💡 絶対パス化（存在しない場合の代用）
fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(path)
}

// 💡 場所付きエラー文
fn located_error(message: &str, filename: &Path, line: &PyValue) -> String {
    if compiler::py_truthy(line) {
        format!(
            "{}:{}: {}",
            filename.display(),
            compiler::py_str_of(line.clone()),
            message
        )
    } else {
        format!("{}: {}", filename.display(), message)
    }
}

// 💡 空のProgramノードを作る（Go版 newProgramNode と同じ）
fn new_program_node(bot: PyValue, filename: &str) -> PyValue {
    let node = compiler::py_node("Program");
    for field in [
        "handlers",
        "commands",
        "modals",
        "stores",
        "schedules",
        "functions",
        "histories",
        "command_groups",
        "context_menus",
        "prefix_commands",
        "reminders",
        "extensions",
        "imports",
        "source_files",
    ] {
        set_node_field(&node, field, compiler::py_list_of(Vec::new()));
    }
    set_node_field(&node, "bot", bot);
    set_node_field(&node, "filename", compiler::py_str(filename));
    set_node_field(&node, "entry_file", compiler::py_str(filename));
    node
}

// 💡 import先の宣言を入口へまとめる
fn merge_program(target: &PyValue, source: &PyValue) {
    for field in [
        "handlers",
        "commands",
        "command_groups",
        "context_menus",
        "prefix_commands",
        "modals",
        "stores",
        "schedules",
        "functions",
        "histories",
        "reminders",
    ] {
        let mut items = compiler::py_iter(&node_field(target, field));
        items.extend(compiler::py_iter(&node_field(source, field)));
        set_node_field(target, field, compiler::py_list_of(items));
    }
    let mut extensions =
        compiler::py_iter(&node_field(target, "extensions"));
    for name in compiler::py_iter(&node_field(source, "extensions")) {
        let text = compiler::py_str_of(name.clone());
        if !extensions
            .iter()
            .any(|item| compiler::py_str_of(item.clone()) == text)
        {
            extensions.push(name);
        }
    }
    set_node_field(target, "extensions", compiler::py_list_of(extensions));
}

// 💡 入口ファイルを読み込む
fn load_program(path_text: &str) -> Result<PyValue, String> {
    let entry = expand_home(path_text);
    match fs::metadata(&entry) {
        Ok(info) if !info.is_dir() => {}
        _ => {
            return Err(format!(
                "ファイル {} が見つかりません。",
                path_text
            ))
        }
    }
    let resolved =
        fs::canonicalize(&entry).unwrap_or_else(|_| absolute_path(&entry));
    let root = resolved
        .parent()
        .map(|parent| parent.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let mut loader = Loader {
        loaded: HashMap::new(),
        order: Vec::new(),
        total_bytes: 0,
        root,
    };
    let program = loader.load_one(
        &resolved,
        &[],
        None,
        compiler::py_nil(),
    )?;
    let resolved_text = resolved.to_string_lossy().to_string();
    set_node_field(&program, "filename", compiler::py_str(&resolved_text));
    set_node_field(
        &program,
        "entry_file",
        compiler::py_str(&resolved_text),
    );
    let source_files: Vec<PyValue> = loader
        .order
        .iter()
        .map(|path| compiler::py_str(&path.to_string_lossy()))
        .collect();
    set_node_field(
        &program,
        "source_files",
        compiler::py_list_of(source_files),
    );
    Ok(program)
}

// 📌 読み込み＋検査（警告は標準エラーへ）
fn load_and_check(path: &str) -> Result<PyValue, String> {
    let program = load_program(path)?;
    let checked = program.clone();
    let result = compiler_call(|| {
        compiler::fn_checker_check_program(
            compiler::py_nil(),
            &[checked],
            &compiler::py_nil(),
        )
    })?;
    for warning in compiler::py_iter(&node_field(&result, "warnings")) {
        eprintln!("警告: {}", compiler::py_str_of(warning));
    }
    Ok(program)
}

// 💡 プログラムをIR（JSON文字列）へコンパイルする
fn compile_to_ir(program: &PyValue) -> Result<String, String> {
    let target = program.clone();
    let result = compiler_call(|| {
        compiler::fn_ir_compile_program(
            compiler::py_nil(),
            &[target],
            &compiler::py_nil(),
        )
    })?;
    Ok(compiler::py_json_indent(result))
}

// 💡 エラーを表示して終了コードにする
fn cli_error(message: &str) -> i32 {
    eprintln!("エラー: {}", message);
    1
}

// 📌 check サブコマンド（Python版と同じ表示）
fn cli_check(args: &[String]) -> i32 {
    if args.len() != 1 {
        eprintln!("使い方: saba check <file.saba>");
        return 2;
    }
    let program = match load_and_check(&args[0]) {
        Ok(program) => program,
        Err(message) => return cli_error(&message),
    };
    let bot = node_field(&program, "bot");
    let commands = compiler::py_program_commands(program.clone(), true);
    println!(
        "OK: {}（コマンド {} 件、ハンドラ {} 件、モーダル {} 件、\
         store {} 件、schedule {} 件、reminder {} 件、\
         extension {} 件、ファイル {} 件）",
        compiler::py_str_of(node_field(&bot, "name")),
        compiler::py_iter(&commands).len(),
        node_count(&program, "handlers"),
        node_count(&program, "modals"),
        node_count(&program, "stores"),
        node_count(&program, "schedules"),
        node_count(&program, "reminders"),
        node_count(&program, "extensions"),
        node_count(&program, "source_files"),
    );
    0
}

// 📌 compile サブコマンド（Python版と同じ出力）
fn cli_compile(args: &[String]) -> i32 {
    let mut file = String::new();
    let mut out = String::new();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--out" && index + 1 < args.len() {
            out = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--out=") {
            out = value.to_string();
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
        eprintln!("使い方: saba compile <file.saba> [--out <file.json>]");
        return 2;
    }
    let program = match load_and_check(&file) {
        Ok(program) => program,
        Err(message) => return cli_error(&message),
    };
    let text = match compile_to_ir(&program) {
        Ok(text) => text,
        Err(message) => return cli_error(&message),
    };
    if out.is_empty() {
        println!("{}", text);
        0
    } else {
        match fs::write(&out, format!("{}\n", text)) {
            Ok(()) => {
                println!("中間表現を書き出しました: {}", out);
                0
            }
            Err(error) => cli_error(&error.to_string()),
        }
    }
}

// 📌 run サブコマンド
// 💡 .saba はその場でコンパイルし、IRファイルはそのまま実行する
// 🔐 実接続のトークンは環境変数 DISCORD_TOKEN だけから読む
fn cli_run(args: &[String]) -> i32 {
    let mut file = String::new();
    let mut dry_run = false;
    for arg in args {
        if arg == "--dry-run" {
            dry_run = true;
        } else if arg == "--watch" {
            return cli_error(
                "Rust単体版では --watch は未対応です。\
                 Go単体版かPython版を使ってください。",
            );
        } else if !arg.starts_with('-') && file.is_empty() {
            file = arg.clone();
        } else {
            eprintln!("エラー: 知らない引数です: {}", arg);
            return 2;
        }
    }
    if file.is_empty() {
        eprintln!("使い方: saba run <file.saba> [--dry-run]");
        return 2;
    }
    if !file.ends_with(".saba") {
        // 💡 IRファイルは従来どおり実行する
        let raw = match fs::read(expand_home(&file)) {
            Ok(raw) => raw,
            Err(_) => {
                return cli_error(&format!(
                    "中間表現ファイルを読めません: {}。\
                     saba compile で作ったファイルを指定してください。",
                    file
                ))
            }
        };
        let text = match String::from_utf8(raw) {
            Ok(text) => text,
            Err(_) => {
                return cli_error(
                    "中間表現ファイルをUTF-8で読めません。\
                     saba compile で作り直してください。",
                )
            }
        };
        run_ir_text(&text, dry_run);
        return 0;
    }
    let program = match load_and_check(&file) {
        Ok(program) => program,
        Err(message) => return cli_error(&message),
    };
    let text = match compile_to_ir(&program) {
        Ok(text) => text,
        Err(message) => return cli_error(&message),
    };
    if dry_run {
        // 💡 dry-runは保存先を読まずメモリ内だけで流す
        env::remove_var("SABA_IR_STORE_PATH");
        env::remove_var("SABA_SHARED_STORE_PATH");
    } else if env::var_os("SABA_IR_STORE_PATH").is_none()
        && node_count(&program, "stores") > 0
    {
        env::set_var(
            "SABA_IR_STORE_PATH",
            format!("{}.store.db", file.trim_end_matches(".saba")),
        );
    }
    run_ir_text(&text, dry_run);
    0
}

// 📌 format サブコマンド（formatter.py と同じ整形）
fn cli_format(args: &[String]) -> i32 {
    let mut file = String::new();
    let mut check = false;
    let mut write = false;
    let mut indent: i64 = 2;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--check" {
            check = true;
            index += 1;
        } else if arg == "--write" {
            write = true;
            index += 1;
        } else if arg == "--indent" && index + 1 < args.len() {
            match args[index + 1].parse::<i64>() {
                Ok(value) => indent = value,
                Err(_) => {
                    eprintln!(
                        "エラー: --indent は整数で書いてください: {}",
                        args[index + 1]
                    );
                    return 2;
                }
            }
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--indent=") {
            match value.parse::<i64>() {
                Ok(parsed) => indent = parsed,
                Err(_) => {
                    eprintln!(
                        "エラー: --indent は整数で書いてください: {}",
                        value
                    );
                    return 2;
                }
            }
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
            "使い方: saba format <file.saba> [--check] [--write] [--indent N]"
        );
        return 2;
    }
    let raw = match fs::read(expand_home(&file)) {
        Ok(raw) => raw,
        Err(_) => {
            return cli_error(&format!(
                "ファイル {} が見つかりません。",
                file
            ))
        }
    };
    let source = match String::from_utf8(raw) {
        Ok(text) => text
            .trim_start_matches('\u{feff}')
            .to_string(),
        Err(_) => {
            return cli_error(&format!(
                "ファイル {} はUTF-8で書いてください。",
                Path::new(&file)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
            ))
        }
    };
    let formatted = match format_source(&source, indent) {
        Ok(text) => text,
        Err(message) => return cli_error(&message),
    };
    if check {
        if formatted == source {
            println!("整形済みです: {}", file);
            return 0;
        }
        eprintln!("整形が必要です: {}", file);
        return 1;
    }
    if write {
        if formatted != source {
            if let Err(error) = fs::write(expand_home(&file), &formatted)
            {
                return cli_error(&error.to_string());
            }
        }
        println!("整形しました: {}", file);
        return 0;
    }
    print!("{}", formatted);
    0
}

// 💡 整形本体（formatter.py format_source の移植）
fn format_source(source: &str, indent_size: i64) -> Result<String, String> {
    if indent_size < 1 {
        return Err("indent_size は1以上にしてください。".to_string());
    }
    let text = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut result: Vec<String> = Vec::new();
    let mut depth: i64 = 0;
    let mut paren_depth: i64 = 0;
    let mut blank_run = 0;
    for raw_line in text.split('\n') {
        let line = raw_line.trim();
        if line.is_empty() {
            blank_run += 1;
            if !result.is_empty() && blank_run == 1 {
                result.push(String::new());
            }
            continue;
        }
        blank_run = 0;
        let mut line_depth = if line.starts_with('}') {
            depth - 1
        } else {
            depth
        };
        if paren_depth > 0
            && !line.starts_with(')')
            && !line.starts_with(']')
        {
            line_depth += 1;
        }
        result.push(format!(
            "{}{}",
            " ".repeat((indent_size * line_depth.max(0)) as usize),
            line
        ));
        depth = (depth + brace_delta(line, '{', '}')).max(0);
        paren_depth = (paren_depth
            + brace_delta(line, '(', ')')
            + brace_delta(line, '[', ']'))
        .max(0);
    }
    while result.last().map(|line| line.is_empty()).unwrap_or(false) {
        result.pop();
    }
    if result.is_empty() {
        Ok(String::new())
    } else {
        Ok(format!("{}\n", result.join("\n")))
    }
}

// 💡 文字列とコメントの外にある括弧だけを数える
fn brace_delta(line: &str, opening: char, closing: char) -> i64 {
    let mut delta: i64 = 0;
    let mut in_string = false;
    let mut escaped = false;
    for char in line.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if char == '\\' {
                escaped = true;
            } else if char == '"' {
                in_string = false;
            }
            continue;
        }
        if char == '"' {
            in_string = true;
        } else if char == '#' {
            break;
        } else if char == opening {
            delta += 1;
        } else if char == closing {
            delta -= 1;
        }
    }
    delta
}

// 📌 new サブコマンド（ops.py・Go版と同じテンプレート）
fn cli_new(args: &[String]) -> i32 {
    let mut name = String::new();
    let mut template = "minimal".to_string();
    let mut force = false;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--template" && index + 1 < args.len() {
            template = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--template=") {
            template = value.to_string();
            index += 1;
        } else if arg == "--force" {
            force = true;
            index += 1;
        } else if !arg.starts_with('-') && name.is_empty() {
            name = arg.clone();
            index += 1;
        } else {
            eprintln!("エラー: 知らない引数です: {}", arg);
            return 2;
        }
    }
    if name.is_empty() {
        eprintln!(
            "使い方: saba new <name> \
             [--template minimal|greeting|points] [--force]"
        );
        return 2;
    }
    if !valid_project_name(&name) {
        return cli_error(
            "プロジェクト名は小文字の英字で始まる、\
             小文字・数字・-・_ の32文字以内にしてください。",
        );
    }
    let files = match project_files(&name, &template) {
        Some(files) => files,
        None => {
            return cli_error(&format!(
                "知らないテンプレート {} です。{}テンプレートは \
                 minimal、greeting、points のどれかです。",
                template,
                suggestion_suffix(
                    &template,
                    &["minimal", "greeting", "points"]
                )
            ))
        }
    };
    if let Ok(info) = fs::metadata(&name) {
        let empty = info.is_dir()
            && fs::read_dir(&name)
                .map(|mut entries| entries.next().is_none())
                .unwrap_or(false);
        if !empty && !force {
            return cli_error(&format!(
                "{} は空ではありません。\
                 上書きする場合は --force を付けてください。",
                name
            ));
        }
    }
    let mut created: Vec<String> = Vec::new();
    for (relative, content) in &files {
        let path = Path::new(&name).join(relative);
        if let Some(parent) = path.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                return cli_error(&error.to_string());
            }
        }
        if let Err(error) = fs::write(&path, content) {
            return cli_error(&error.to_string());
        }
        created.push(path.to_string_lossy().to_string());
    }
    println!("プロジェクトを作成しました: {}", name);
    for path in &created {
        println!("  {}", path);
    }
    println!("次に: saba check {}/bot.saba", name);
    0
}

// 💡 プロジェクト名の形（ops.py _NAME_RE と同じ）
fn valid_project_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    name.len() <= 32
        && name.chars().all(|char| {
            char.is_ascii_lowercase()
                || char.is_ascii_digit()
                || char == '-'
                || char == '_'
        })
}

// 💡 名前の候補表示（errors.suggestion_suffix）
fn suggestion_suffix(word: &str, candidates: &[&str]) -> String {
    let items: Vec<PyValue> =
        candidates.iter().map(|name| compiler::py_str(name)).collect();
    let word = word.to_string();
    compiler_call(|| {
        compiler::fn_errors_suggestion_suffix(
            compiler::py_nil(),
            &[
                compiler::py_str(&word),
                compiler::py_tuple_of(items),
            ],
            &compiler::py_nil(),
        )
    })
    .map(|value| compiler::py_str_of(value))
    .unwrap_or_default()
}

// 💡 生成ファイル一式（Go版 projectFiles と同じ並び・中身）
fn project_files(
    name: &str,
    template: &str,
) -> Option<Vec<(String, String)>> {
    let bot = match template {
        "minimal" => TEMPLATE_MINIMAL,
        "greeting" => TEMPLATE_GREETING,
        "points" => TEMPLATE_POINTS,
        _ => return None,
    };
    let expect = match template {
        "minimal" => EXPECT_MINIMAL,
        "greeting" => EXPECT_GREETING,
        _ => EXPECT_POINTS,
    };
    let replace = |text: &str| {
        text.replace("{name}", name)
            .replace("{version}", SABA_VERSION)
    };
    Some(vec![
        ("bot.saba".to_string(), replace(bot)),
        ("bot.test.json".to_string(), expect.to_string()),
        ("README.md".to_string(), replace(PROJECT_README)),
        (".env.example".to_string(), PROJECT_ENV_EXAMPLE.to_string()),
        (".gitignore".to_string(), PROJECT_GITIGNORE.to_string()),
        ("Dockerfile".to_string(), replace(PROJECT_DOCKERFILE)),
        ("docker-compose.yml".to_string(), replace(PROJECT_COMPOSE)),
        (
            "deploy/sabalang.service".to_string(),
            replace(PROJECT_SERVICE),
        ),
    ])
}

include!("templates.rs");

// 📌 test サブコマンド
// 💡 各 .saba を検査・コンパイル・dry-runし、
// 💡 .test.json の期待文字列がアクションに含まれるか見る
fn cli_test(args: &[String]) -> i32 {
    if args.len() > 1 {
        eprintln!("使い方: saba test [path]");
        return 2;
    }
    let path = if args.is_empty() { "." } else { &args[0] };
    let files = discover_saba_files(Path::new(path));
    if files.is_empty() {
        return cli_error(&format!(
            "{} の中に .saba ファイルがありません。",
            path
        ));
    }
    let mut passed = 0usize;
    let mut total = 0usize;
    for file in &files {
        let label = file.to_string_lossy().to_string();
        total += 1;
        match run_test_file(file) {
            Ok(()) => {
                passed += 1;
                println!("OK   {}:check+dry-run", label);
            }
            Err(message) => {
                println!("失敗 {}:check+dry-run: {}", label, message);
            }
        }
    }
    println!(
        "{} 件成功、{} 件失敗（全 {} 件）",
        passed,
        total - passed,
        total
    );
    if passed == total {
        0
    } else {
        1
    }
}

// 💡 .saba ファイルを集める（フォルダは再帰、並びは名前順）
fn discover_saba_files(path: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if path.is_file() {
        if path.extension().map(|ext| ext == "saba").unwrap_or(false) {
            files.push(path.to_path_buf());
        }
        return files;
    }
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    stack.push(entry_path);
                } else if entry_path
                    .extension()
                    .map(|ext| ext == "saba")
                    .unwrap_or(false)
                {
                    files.push(entry_path);
                }
            }
        }
    }
    files.sort();
    files
}

// 💡 1ファイル分のテスト（検査＋dry-run＋期待文字列）
fn run_test_file(file: &Path) -> Result<(), String> {
    let program = load_and_check(&file.to_string_lossy())?;
    let text = compile_to_ir(&program)?;
    let ir = JsonParser::parse(text.trim_start_matches('\u{feff}'))
        .map_err(|message| format!("中間表現を読めません: {}", message))?;
    let mut vm = Vm::new_with_shared(ir, None, None)?;
    run_dry_run(&mut vm).map_err(|flow| flow_message(&flow))?;
    let actions = to_json(&Value::list(vm.actions.clone()))
        .map_err(|message| message)?;
    // 💡 期待値ファイルがあれば文字列の有無を見る
    let expect_path = file.with_extension("test.json");
    if let Ok(raw) = fs::read_to_string(&expect_path) {
        for expected in expectation_strings(&raw) {
            if !actions.contains(&expected) {
                return Err(format!(
                    "期待した文字列がありません: {}",
                    expected
                ));
            }
        }
    }
    Ok(())
}

// 💡 .test.json の expect 配列の文字列を取り出す
fn expectation_strings(raw: &str) -> Vec<String> {
    let parsed = match JsonParser::parse(raw) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    if let Some(expect) = parsed.get("expect") {
        for (_, value) in expect.entries() {
            for item in value.items() {
                if let Value::Str(text) = item {
                    out.push(text);
                }
            }
        }
    }
    out
}

// 📌 doctor サブコマンド（接続しない診断）
fn cli_doctor(args: &[String]) -> i32 {
    if args.len() > 1 {
        eprintln!("使い方: saba doctor [file.saba]");
        return 2;
    }
    println!("saba {}（Rust単体版）", SABA_VERSION);
    // 🔐 トークンの有無だけ見て値は出さない
    match env::var("DISCORD_TOKEN") {
        Ok(token) if !token.trim().is_empty() => {
            println!("OK   DISCORD_TOKEN が設定されています");
        }
        _ => {
            println!(
                "警告 DISCORD_TOKEN が未設定です\
                 （check/compile/dry-runには不要です）"
            );
        }
    }
    if args.is_empty() {
        return 0;
    }
    match load_and_check(&args[0]) {
        Ok(program) => {
            let bot = node_field(&program, "bot");
            println!(
                "OK   {}（{}）を検査できました",
                args[0],
                compiler::py_str_of(node_field(&bot, "name"))
            );
            match compile_to_ir(&program) {
                Ok(_) => println!("OK   IRへコンパイルできます"),
                Err(message) => {
                    println!("失敗 IRへコンパイルできません: {}", message);
                    return 1;
                }
            }
            0
        }
        Err(message) => {
            println!("失敗 {}: {}", args[0], message);
            1
        }
    }
}

// 💡 未対応コマンドの明示エラー
fn cli_unsupported(command: &str) -> i32 {
    cli_error(&format!(
        "Rust単体版では {} は未対応です。\
         Go単体版かPython版を使ってください。",
        command
    ))
}

// 💡 使い方の表示
fn print_help() {
    println!("使い方: saba <コマンド> [引数]");
    println!();
    println!("SabaLang: Discordbot専用言語（Rust単体バイナリ版）");
    println!();
    println!("コマンド:");
    println!("  check <file.saba>            接続せずに構文と定義を検査する");
    println!("  compile <file.saba> [--out <file.json>]");
    println!("                               中間表現（IR）へコンパイルする");
    println!("  run <file.saba> [--dry-run]  Botを実行する");
    println!("  run <file.ir.json> [--dry-run]");
    println!("                               IRを実行する");
    println!("  new <name> [--template minimal|greeting|points]");
    println!("                               新しいBotプロジェクトを作る");
    println!("  format <file.saba> [--check] [--write] [--indent N]");
    println!("                               .saba ファイルを整形する");
    println!("  test [file.saba|フォルダ]    dry-runで動作確認する（接続しない）");
    println!("  doctor [file.saba]           環境と設定を診断する（接続しない）");
    println!("  --version                    版番号を表示する");
    println!();
    println!("sync / lsp / recompile / voice-sidecar / migrate-store /");
    println!("reference / import-store はRust単体版では未対応です。");
    println!("Go単体版かPython版を使ってください。");
    println!();
    println!("実接続では環境変数DISCORD_TOKENにBotトークンを");
    println!("設定してください。");
}

// 📌 入口
fn main() {
    // 💡 コンパイラ例外のpanic表示を抑える（文面は自前で出す）
    if env::var_os("SABA_DEBUG_PANIC").is_none() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    compiler::py_init_all();
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        process::exit(2);
    }
    let code = match args[0].as_str() {
        "--version" | "-V" | "version" => {
            println!("saba {}", SABA_VERSION);
            0
        }
        "--help" | "-h" | "help" => {
            print_help();
            0
        }
        "check" => cli_check(&args[1..]),
        "compile" => cli_compile(&args[1..]),
        "run" => cli_run(&args[1..]),
        "new" => cli_new(&args[1..]),
        "format" => cli_format(&args[1..]),
        "test" => cli_test(&args[1..]),
        "doctor" => cli_doctor(&args[1..]),
        "sync" | "lsp" | "recompile" | "voice-sidecar"
        | "migrate-store" | "reference" | "import-store" => {
            cli_unsupported(&args[0])
        }
        other => {
            // 💡 パスらしくない裸の単語は打ち間違いとして案内する
            if !other.contains(['/', '\\', '.'])
                && !other.starts_with('-')
            {
                eprintln!(
                    "知らないコマンド {} です。{}使えるコマンドは \
                     check、compile、new、test、doctor、format、run \
                     です。saba --help で使い方を見られます。",
                    other,
                    suggestion_suffix(
                        other,
                        &[
                            "check", "compile", "new", "test",
                            "doctor", "format", "run"
                        ]
                    )
                );
                2
            } else {
                // 💡 IRファイルの従来形式（dry-run実行）
                cli_run(&args)
            }
        }
    };
    process::exit(code);
}
