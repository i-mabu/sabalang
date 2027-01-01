// 📌 単体バイナリのCLI
// 💡 全サブコマンドをPython版・Go単体版と同じ表示・文面へ寄せる
// 💡 対応できない操作は明示エラーで案内する（黙って成功しない）

use compiler::PyValue;

// 💡 版番号。リリース時はタグに合わせる
const SABA_VERSION: &str = "0.39.0";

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
    let mut watch = false;
    for arg in args {
        if arg == "--dry-run" {
            dry_run = true;
        } else if arg == "--watch" {
            watch = true;
        } else if !arg.starts_with('-') && file.is_empty() {
            file = arg.clone();
        } else {
            eprintln!("エラー: 知らない引数です: {}", arg);
            return 2;
        }
    }
    if watch && dry_run {
        return cli_error(
            "--watch は実接続のときだけ使えます。\
             dry-run では使えません。",
        );
    }
    if file.is_empty() {
        eprintln!("使い方: saba run <file.saba> [--dry-run] [--watch]");
        return 2;
    }
    if watch && !file.ends_with(".saba") {
        return cli_error(
            "--watch は.saba ファイルの実接続のときだけ使えます。\
             IRファイルでは使えません。",
        );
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
        && (node_count(&program, "stores") > 0
            || (watch && needs_private_store(&program, &text)))
    {
        env::set_var(
            "SABA_IR_STORE_PATH",
            watch_default_store_path(&file),
        );
    }
    if watch {
        run_ir_text_watch(
            &text,
            &file,
            program,
            watch_default_store_path(&file),
        );
    } else {
        run_ir_text(&text, dry_run);
    }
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
    .map(compiler::py_str_of)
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
include!("cli_json.rs");
include!("cli_reference_lsp.rs");
include!("cli_sqlite.rs");
include!("cli_import_store.rs");
include!("cli_sync_watch.rs");
include!("cli_recompile.rs");
include!("cli_sidecar_engines.rs");
include!("cli_sidecar_voice.rs");
include!("cli_sidecar_voice_manager.rs");
include!("cli_sidecar.rs");
include!("cli_self_update.rs");

// 📌 test サブコマンド
// 💡 Python版 ops.py run_tests と同じく、ready・message・
// 💡 全slashコマンド・autocomplete・context menu・prefix・
// 💡 schedule・reminder をケース単位で偽Discord文脈へ流し、
// 💡 .test.json の期待文字列をケースごとのアクション差分で見る
// 💡 実Discordへは接続せず、storeもメモリ内だけで流す

// 💡 テストケース1件の結果
struct TestCaseResult {
    name: String,
    ok: bool,
    detail: String,
}

// 💡 テストケースの種類（宣言はIRのレコードを持つ）
enum TestCaseKind {
    Ready,
    Message,
    Slash(Value),
    Autocomplete(Value, Value),
    ContextMenu(Value),
    Prefix(Value),
    Schedule(Value),
    Reminder(Value),
}

// 💡 テストケース1件の定義
struct TestCaseDef {
    name: String,
    kind: TestCaseKind,
}

fn cli_test(args: &[String]) -> i32 {
    if args.len() > 1 {
        eprintln!("使い方: saba test [path]");
        return 2;
    }
    let path = if args.is_empty() { "." } else { &args[0] };
    let files = match discover_saba_files(Path::new(path)) {
        Ok(files) => files,
        Err(message) => return cli_error(&message),
    };
    if files.is_empty() {
        return cli_error(&format!(
            "{} の中に .saba ファイルがありません。",
            path
        ));
    }
    let mut results: Vec<TestCaseResult> = Vec::new();
    for file in &files {
        let label = file.to_string_lossy().to_string();
        results.extend(run_tests_for_file(&label, file));
    }
    let mut passed = 0usize;
    for result in &results {
        if result.ok {
            passed += 1;
            println!("OK   {}", result.name);
        } else {
            println!("失敗 {}: {}", result.name, result.detail);
        }
    }
    println!(
        "{} 件成功、{} 件失敗（全 {} 件）",
        passed,
        results.len() - passed,
        results.len()
    );
    if passed == results.len() {
        0
    } else {
        1
    }
}

// 💡 .saba ファイルを探索する（ops.py _discover_saba_files と同じ）
// 💡 隠しフォルダ・build配下は除き、import先は入口経由で
// 💡 検査されるため単独では流さない
fn discover_saba_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    match fs::metadata(path) {
        Ok(info) if !info.is_dir() => {
            return Ok(vec![path.to_path_buf()])
        }
        Ok(_) => {}
        Err(_) => {
            return Err(format!("{} が見つかりません。", path.display()))
        }
    }
    let mut files: Vec<PathBuf> = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            // 💡 隠しフォルダ・build配下（相対パスの各要素）は除く
            if name.starts_with('.') || name == "build" {
                continue;
            }
            let entry_path = entry.path();
            let is_dir = entry
                .file_type()
                .map(|kind| kind.is_dir())
                .unwrap_or(false);
            if is_dir {
                stack.push(entry_path);
            } else if name.ends_with(".saba") {
                files.push(entry_path);
            }
        }
    }
    files.sort();
    // 💡 import先を集めて入口だけに絞る（全部import先なら全件）
    let mut imported: Vec<PathBuf> = Vec::new();
    for candidate in &files {
        let raw = match fs::read(candidate) {
            Ok(raw) => raw,
            Err(_) => continue,
        };
        let source = String::from_utf8_lossy(&raw);
        let source = source.trim_start_matches('\u{feff}');
        for line in source.lines() {
            if let Some(target) = import_target_of_line(line) {
                let joined = candidate
                    .parent()
                    .unwrap_or(Path::new("."))
                    .join(target);
                imported.push(resolve_path_text(&joined));
            }
        }
    }
    let entries: Vec<PathBuf> = files
        .iter()
        .filter(|candidate| {
            !imported.contains(&resolve_path_text(candidate))
        })
        .cloned()
        .collect();
    if entries.is_empty() {
        Ok(files)
    } else {
        Ok(entries)
    }
}

// 💡 import文の行から相対パスを取り出す
// 💡 （ops.py の正規表現 ^\s*import\s+"([^"]+)" と同じ範囲）
fn import_target_of_line(line: &str) -> Option<String> {
    let rest = line.trim_start().strip_prefix("import")?;
    if !rest.starts_with(|ch: char| ch.is_whitespace()) {
        return None;
    }
    let rest = rest.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    if end == 0 {
        return None;
    }
    Some(rest[..end].to_string())
}

// 💡 シンボリックリンクを解決した絶対パスにする
fn resolve_path_text(path: &Path) -> PathBuf {
    if let Ok(resolved) = fs::canonicalize(path) {
        return resolved;
    }
    // 💡 存在しない場合は . と .. を畳んだ絶対パスで比べる
    let absolute = absolute_path(path);
    let mut normalized = PathBuf::new();
    for part in absolute.components() {
        match part {
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::CurDir => {}
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

// 💡 期待値ファイル（<名前>.test.json）を読む
// 💡 ops.py _load_expectations と同じ検査・文面にする
fn load_test_expectations(
    saba_path: &Path,
) -> Result<HashMap<String, Vec<String>>, String> {
    let sidecar = saba_path.with_extension("test.json");
    let raw = match fs::read_to_string(&sidecar) {
        Ok(raw) => raw,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(HashMap::new())
        }
        Err(error) => {
            return Err(format!(
                "{} を読めません: {}",
                sidecar
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy(),
                error
            ))
        }
    };
    let name = sidecar
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let data = JsonParser::parse(raw.trim_start_matches('\u{feff}'))
        .map_err(|message| format!("{} を読めません: {}", name, message))?;
    if !data.is_object() {
        return Err(format!(
            "{} はオブジェクトで書いてください。",
            name
        ));
    }
    let mut unknown: Vec<String> = data
        .entries()
        .into_iter()
        .map(|(key, _)| key)
        .filter(|key| key != "expect")
        .collect();
    if !unknown.is_empty() {
        unknown.sort();
        return Err(format!(
            "{} に知らない項目があります: {}",
            name,
            unknown.join("、")
        ));
    }
    let mut result: HashMap<String, Vec<String>> = HashMap::new();
    let expect = match data.get("expect") {
        Some(value) => value,
        None => return Ok(result),
    };
    if !expect.is_object() {
        return Err(format!("{} の expect はオブジェクトです。", name));
    }
    for (key, value) in expect.entries() {
        match &value {
            Value::Str(text) => {
                result.insert(key, vec![text.clone()]);
            }
            Value::List(_) => {
                let mut items: Vec<String> = Vec::new();
                let mut valid = true;
                for item in value.items() {
                    match item {
                        Value::Str(text) => items.push(text),
                        _ => valid = false,
                    }
                }
                if !valid {
                    return Err(format!(
                        "{} の expect.{} は文字列か配列です。",
                        name, key
                    ));
                }
                result.insert(key, items);
            }
            _ => {
                return Err(format!(
                    "{} の expect.{} は文字列か配列です。",
                    name, key
                ))
            }
        }
    }
    Ok(result)
}

// 📌 偽Discord相当のレコード（fake.py の既定値に合わせる）

// 💡 レコードの値
fn record_value(pairs: Vec<(&str, Value)>) -> Value {
    Value::object(
        pairs
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    )
}

// 💡 文字列リストの値
fn text_list_value(items: &[&str]) -> Value {
    Value::list(items.iter().map(|item| text_value(item)).collect())
}

// 💡 逆参照用の浅い複製。循環参照を作らないためのもの
// 💡 （2段目以降のレコード参照は落とす）
fn shallow_fake_value(value: &Value) -> Value {
    match value {
        Value::Object(_) => {
            let pairs: Vec<(String, Value)> = value
                .entries()
                .into_iter()
                .map(|(name, item)| {
                    let copied = match &item {
                        Value::Object(_) => Value::Null,
                        Value::List(_) => shallow_fake_value(&item),
                        other => other.clone(),
                    };
                    (name, copied)
                })
                .collect();
            Value::object(pairs)
        }
        Value::List(_) => Value::list(
            value
                .items()
                .iter()
                .map(|item| match item {
                    Value::Object(_) => shallow_fake_value(item),
                    other => other.clone(),
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

// 💡 偽ロールを作る（fake.py FakeRole の既定値）
fn fake_role_record(id: &str, name: &str) -> Value {
    record_value(vec![
        ("id", text_value(id)),
        ("name", text_value(name)),
        ("color", text_value("#99AAB5")),
        ("position", Value::Num(1.0)),
        ("managed", Value::Bool(false)),
        ("mention", text_value(&format!("<@&{}>", id))),
        ("member_count", Value::Num(0.0)),
        ("hoist", Value::Bool(false)),
        ("mentionable", Value::Bool(false)),
        ("created_at", text_value("2026-01-01T00:00:00+00:00")),
        ("permissions", Value::list(Vec::new())),
        ("icon_url", text_value("")),
        ("unicode_emoji", text_value("")),
        ("is_default", Value::Bool(false)),
        ("members", Value::list(Vec::new())),
        ("guild", Value::Null),
    ])
}

// 💡 偽チャンネルを作る（fake.py FakeChannel の既定値）
fn fake_channel_record(id: &str, name: &str, kind: &str) -> Value {
    record_value(vec![
        ("id", text_value(id)),
        ("name", text_value(name)),
        ("type", text_value(kind)),
        ("topic", text_value("")),
        ("mention", text_value(&format!("<#{}>", id))),
        (
            "voice",
            Value::Bool(kind == "voice" || kind == "stage_voice"),
        ),
        ("position", Value::Num(0.0)),
        ("category", Value::Null),
        ("parent", Value::Null),
        ("category_id", text_value("")),
        ("slowmode_delay", Value::Num(0.0)),
        ("nsfw", Value::Bool(false)),
        ("created_at", text_value("2026-01-01T00:00:00+00:00")),
        ("member_count", Value::Num(0.0)),
        ("members", Value::list(Vec::new())),
        ("overwrites", Value::list(Vec::new())),
        ("invites", Value::list(Vec::new())),
        ("webhooks", Value::list(Vec::new())),
        ("available_tags", Value::list(Vec::new())),
        ("applied_tags", Value::list(Vec::new())),
        ("default_sort_order", text_value("latest_activity")),
        ("default_layout", text_value("not_set")),
        ("require_tag", Value::Bool(false)),
        ("default_thread_slowmode", Value::Num(0.0)),
        ("default_reaction_emoji", text_value("")),
        ("stage_instance", Value::Null),
        ("threads", Value::list(Vec::new())),
        ("messages", Value::list(Vec::new())),
        (
            "jump_url",
            text_value(&format!(
                "https://discord.com/channels/300000000000000001/{}",
                id
            )),
        ),
        ("guild", Value::Null),
    ])
}

// 💡 実行者の権限（ops.py で FakeMember へ渡す集合と同じ）
const TEST_MEMBER_PERMISSIONS: &[&str] = &[
    "kick_members",
    "ban_members",
    "moderate_members",
    "manage_roles",
    "manage_channels",
    "manage_messages",
    "manage_guild",
    "connect",
    "speak",
    "read_message_history",
    "send_polls",
    "manage_nicknames",
    "create_instant_invite",
    "manage_webhooks",
    "view_audit_log",
    "manage_threads",
    "create_public_threads",
    "create_private_threads",
    "send_messages_in_threads",
    "manage_events",
    "create_expressions",
    "manage_expressions",
    "use_soundboard",
    "mute_members",
    "deafen_members",
    "move_members",
    "attach_files",
    "embed_links",
    "use_external_stickers",
    "use_external_emojis",
    "send_messages",
    "view_channel",
    "add_reactions",
];

// 💡 偽メンバーを作る（fake.py FakeMember の既定値）
fn fake_member_record(
    id: &str,
    name: &str,
    display_name: &str,
    permissions: &[&str],
    voice_channel: Value,
) -> Value {
    let member = record_value(vec![
        ("id", text_value(id)),
        ("name", text_value(name)),
        ("username", text_value(name)),
        ("display_name", text_value(display_name)),
        ("global_name", text_value(display_name)),
        ("nickname", text_value("")),
        ("nick", text_value("")),
        ("mention", text_value(&format!("<@{}>", id))),
        ("bot", Value::Bool(false)),
        ("roles", Value::list(Vec::new())),
        ("role_ids", Value::list(Vec::new())),
        ("role_count", Value::Num(0.0)),
        ("role_names", Value::list(Vec::new())),
        ("top_role", Value::Null),
        ("color", text_value("#000000")),
        ("permissions", text_list_value(permissions)),
        ("joined_at", text_value("2026-01-01T00:00:00+00:00")),
        ("created_at", text_value("2025-01-01T00:00:00+00:00")),
        ("kicked", Value::Bool(false)),
        ("banned", Value::Bool(false)),
        ("timeout_minutes", Value::Null),
        ("voice_channel", voice_channel),
        (
            "avatar_url",
            text_value(
                "https://cdn.discordapp.com/embed/avatars/0.png",
            ),
        ),
        ("status", text_value("online")),
        ("activity", text_value("")),
        ("activities", Value::list(Vec::new())),
        ("pending", Value::Bool(false)),
        ("premium_since", text_value("")),
        ("timed_out_until", text_value("")),
        ("is_on_mobile", Value::Bool(false)),
        ("suppress", Value::Bool(true)),
        ("speaker", Value::Bool(false)),
        ("voice_mute", Value::Bool(false)),
        ("voice_deaf", Value::Bool(false)),
        ("guild", Value::Null),
        ("dm_channel", Value::Null),
    ]);
    member.set(
        "presence",
        record_value(vec![
            ("status", text_value("online")),
            ("activity", text_value("")),
            ("activities", Value::list(Vec::new())),
            ("member", shallow_fake_value(&member)),
            ("guild", Value::Null),
            ("mobile_status", text_value("offline")),
            ("desktop_status", text_value("online")),
            ("web_status", text_value("offline")),
        ]),
    );
    member
}

// 💡 偽サーバーを作る（fake.py FakeGuild の既定値）
fn fake_guild_record(
    id: &str,
    name: &str,
    channels: Vec<Value>,
    roles: Vec<Value>,
    members: Vec<Value>,
) -> Value {
    let owner = fake_member_record(
        "100000000000000099",
        "owner",
        "オーナー",
        &[],
        Value::Null,
    );
    let text_channels: Vec<Value> = channels
        .iter()
        .filter(|channel| {
            matches!(str_field(channel, "type").as_str(), "text" | "news")
        })
        .cloned()
        .collect();
    let voice_channels: Vec<Value> = channels
        .iter()
        .filter(|channel| {
            matches!(
                str_field(channel, "type").as_str(),
                "voice" | "stage_voice"
            )
        })
        .cloned()
        .collect();
    let role_count = roles.len() as f64;
    let channel_count = channels.len() as f64;
    let guild = record_value(vec![
        ("id", text_value(id)),
        ("name", text_value(name)),
        ("member_count", Value::Num(10.0)),
        ("channels", Value::list(channels.clone())),
        ("roles", Value::list(roles.clone())),
        ("members", Value::list(members.clone())),
        ("owner", owner),
        ("owner_id", text_value("100000000000000099")),
        ("description", text_value("")),
        ("icon_url", text_value("")),
        ("banner_url", text_value("")),
        ("splash_url", text_value("")),
        ("discovery_splash_url", text_value("")),
        ("system_channel_flags", Value::list(Vec::new())),
        ("created_at", text_value("2025-01-01T00:00:00+00:00")),
        ("premium_tier", Value::Num(0.0)),
        ("boost_count", Value::Num(0.0)),
        ("role_count", Value::Num(role_count)),
        ("channel_count", Value::Num(channel_count)),
        ("emoji_count", Value::Num(0.0)),
        ("sticker_count", Value::Num(0.0)),
        ("emojis", Value::list(Vec::new())),
        ("stickers", Value::list(Vec::new())),
        ("threads", Value::list(Vec::new())),
        ("invites", Value::list(Vec::new())),
        ("webhooks", Value::list(Vec::new())),
        ("scheduled_events", Value::list(Vec::new())),
        ("automod_rules", Value::list(Vec::new())),
        ("audit_log_entries", Value::list(Vec::new())),
        ("soundboard_sounds", Value::list(Vec::new())),
        ("stage_instances", Value::list(Vec::new())),
        ("categories", Value::list(Vec::new())),
        ("text_channels", Value::list(text_channels)),
        ("voice_channels", Value::list(voice_channels)),
        ("forums", Value::list(Vec::new())),
        ("stage_channels", Value::list(Vec::new())),
        ("afk_channel", Value::Null),
        ("afk_timeout", Value::Num(300.0)),
        ("system_channel", Value::Null),
        ("rules_channel", Value::Null),
        ("public_updates_channel", Value::Null),
        ("verification_level", text_value("none")),
        ("default_notifications", text_value("all_messages")),
        ("explicit_content_filter", text_value("disabled")),
        ("preferred_locale", text_value("ja")),
        ("premium_progress_bar_enabled", Value::Bool(false)),
        ("features", Value::list(Vec::new())),
        ("left", Value::Bool(false)),
        ("leave_reason", text_value("")),
    ]);
    // 💡 配下オブジェクトへサーバー参照をそろえる（FakeGuild.sync）
    for channel in &channels {
        channel.set("guild", shallow_fake_value(&guild));
    }
    for role in &roles {
        role.set("guild", shallow_fake_value(&guild));
    }
    for member in &members {
        member.set("guild", shallow_fake_value(&guild));
        let presence = field(member, "presence");
        if presence.is_object() {
            presence.set("guild", shallow_fake_value(&guild));
        }
    }
    guild
}

// 💡 偽添付ファイルを作る（fake.py FakeAttachment の既定値）
fn fake_attachment_record(filename: &str, size: f64) -> Value {
    let extension = filename
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    let is_image = matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp"
    );
    let is_video =
        matches!(extension.as_str(), "mp4" | "mov" | "webm" | "mkv");
    let is_audio = matches!(
        extension.as_str(),
        "mp3" | "wav" | "ogg" | "opus" | "m4a" | "flac"
    );
    let url =
        "https://cdn.discordapp.com/attachments/example/file.png";
    record_value(vec![
        ("id", text_value("700000000000000001")),
        ("filename", text_value(filename)),
        ("size", Value::Num(size)),
        ("content_type", text_value("image/png")),
        ("url", text_value(url)),
        ("proxy_url", text_value(url)),
        ("width", Value::Num(0.0)),
        ("height", Value::Num(0.0)),
        ("description", text_value("")),
        ("extension", text_value(&extension)),
        (
            "spoiler",
            Value::Bool(filename.starts_with("SPOILER_")),
        ),
        ("ephemeral", Value::Bool(false)),
        ("duration_seconds", Value::Num(0.0)),
        ("is_image", Value::Bool(is_image)),
        ("is_video", Value::Bool(is_video)),
        ("is_audio", Value::Bool(is_audio)),
        ("is_gif", Value::Bool(extension == "gif")),
        ("path", text_value(filename)),
    ])
}

// 💡 偽メッセージを作る（fake.py FakeMessage の既定値）
fn fake_message_record(
    content: &str,
    author: &Value,
    channel: &Value,
    guild: &Value,
    attachments: Vec<Value>,
) -> Value {
    let guild_id = str_field(guild, "id");
    let channel_id = str_field(channel, "id");
    let jump_guild = if guild_id.is_empty() {
        "@me".to_string()
    } else {
        guild_id.clone()
    };
    let attachment_count = attachments.len() as f64;
    record_value(vec![
        ("id", text_value("400000000000000001")),
        ("content", text_value(content)),
        ("clean_content", text_value(content)),
        ("author", author.clone()),
        ("channel", channel.clone()),
        ("guild", guild.clone()),
        ("channel_id", text_value(&channel_id)),
        ("guild_id", text_value(&guild_id)),
        ("is_self", Value::Bool(false)),
        ("pinned", Value::Bool(false)),
        ("deleted", Value::Bool(false)),
        ("reactions", Value::list(Vec::new())),
        ("reaction_count", Value::Num(0.0)),
        ("attachments", Value::list(attachments)),
        ("attachment_count", Value::Num(attachment_count)),
        ("created_at", text_value("2026-01-01T00:00:00+00:00")),
        ("edited_at", text_value("")),
        ("edited", Value::Bool(false)),
        ("reference", Value::Null),
        ("reference_id", text_value("")),
        ("mentions", Value::list(Vec::new())),
        ("mention_count", Value::Num(0.0)),
        ("role_mentions", Value::list(Vec::new())),
        ("channel_mentions", Value::list(Vec::new())),
        ("mention_everyone", Value::Bool(false)),
        ("type", text_value("default")),
        ("system", Value::Bool(false)),
        ("tts", Value::Bool(false)),
        ("webhook_id", text_value("")),
        ("embeds", Value::list(Vec::new())),
        ("embed_count", Value::Num(0.0)),
        ("poll", Value::Null),
        ("layout", Value::Null),
        ("components", Value::list(Vec::new())),
        ("crossposted", Value::Bool(false)),
        ("silent", Value::Bool(false)),
        ("stickers", Value::list(Vec::new())),
        ("sticker_count", Value::Num(0.0)),
        (
            "jump_url",
            text_value(&format!(
                "https://discord.com/channels/{}/{}/400000000000000001",
                jump_guild, channel_id
            )),
        ),
    ])
}

// 📌 テスト実行の文脈一式
struct TestEnv {
    vm: Vm,
    filename: String,
    bot: Value,
    bot_prefix: String,
    owner_ids: Vec<String>,
    member: Value,
    guild: Value,
    channels: Vec<Value>,
    roles: Vec<Value>,
    // 💡 クールダウン記録（偽の時計は進まない）
    cooldowns: HashMap<String, usize>,
    // 💡 チャンネル履歴の写し（送信済みメッセージ）
    // 💡 VMのfetch_messagesは文脈のmessageしか返さないため、
    // 💡 直近の送信をmessageへ入れて履歴の先頭として見せる
    history: Vec<Value>,
}

impl TestEnv {
    // 💡 ops.py run_tests と同じ member / guild を組み立てる
    fn new(mut vm: Vm, ir: &Value, filename: &str) -> TestEnv {
        // 💡 dry-runと同じ決定的な状態にする（環境変数は読まない）
        vm.dry_run = true;
        // 🧪 偽Discordの意味論はtest経路だけ有効化する
        // 🧪 （run --dry-run の決定的応答とは分ける）
        vm.test_fake = true;
        vm.rng_state = 42;
        vm.host_counter = 0;
        vm.message_counter = 0;
        vm.last_message = Value::Null;
        let member_voice =
            fake_channel_record("200000000000000003", "vc", "voice");
        let member = fake_member_record(
            "100000000000000001",
            "tester",
            "テスター",
            TEST_MEMBER_PERMISSIONS,
            member_voice.clone(),
        );
        // 💡 音声コマンドも流せるよう、仮のVCへ入った状態にする
        member_voice.set(
            "members",
            Value::list(vec![shallow_fake_value(&member)]),
        );
        member_voice.set("member_count", Value::Num(1.0));
        let channels = vec![
            fake_channel_record(
                "200000000000000001",
                "ようこそ",
                "text",
            ),
            fake_channel_record(
                "200000000000000002",
                "general",
                "text",
            ),
            member_voice,
        ];
        let roles = vec![
            fake_role_record("600000000000000001", "member"),
            fake_role_record("600000000000000002", "運営"),
        ];
        let guild = fake_guild_record(
            "300000000000000001",
            "テストサーバー",
            channels.clone(),
            roles.clone(),
            vec![member.clone()],
        );
        let bot_decl = field(ir, "bot");
        let timezone = str_field(&bot_decl, "timezone");
        let shard_count = field(&bot_decl, "shard_count")
            .as_num()
            .filter(|count| *count != 0.0)
            .unwrap_or(1.0);
        let bot = record_value(vec![
            ("name", text_value(&str_field(&bot_decl, "name"))),
            ("id", text_value("100000000000000000")),
            ("mention", text_value("<@100000000000000000>")),
            ("avatar_url", text_value("")),
            (
                "status",
                text_value(&{
                    let status = str_field(&bot_decl, "presence_status");
                    if status.is_empty() {
                        "online".to_string()
                    } else {
                        status
                    }
                }),
            ),
            (
                "activity",
                text_value(&str_field(&bot_decl, "presence_activity")),
            ),
            ("shard_count", Value::Num(shard_count)),
            ("shard_ids", field(&bot_decl, "shard_ids")),
            (
                "timezone",
                text_value(if timezone.is_empty() {
                    "Asia/Tokyo"
                } else {
                    &timezone
                }),
            ),
            ("ping", Value::Num(42.0)),
            ("uptime", Value::Num(0.0)),
            ("permissions", Value::list(Vec::new())),
        ]);
        let bot_prefix = str_field(&bot_decl, "prefix");
        TestEnv {
            vm,
            filename: filename.to_string(),
            bot,
            bot_prefix,
            owner_ids: str_list_field(&bot_decl, "owner_ids"),
            member,
            guild,
            channels,
            roles,
            cooldowns: HashMap::new(),
            history: Vec::new(),
        }
    }

    // 💡 既定チャンネル（FakeChannel() と同じ）
    fn default_channel(&self) -> Value {
        let channel =
            fake_channel_record("200000000000000001", "general", "text");
        channel.set("guild", shallow_fake_value(&self.guild));
        channel.set(
            "messages",
            Value::list(self.history.clone()),
        );
        channel
    }

    // 💡 空のサーバー（DM文脈。fake.py と同じ）
    fn empty_guild(&self) -> Value {
        fake_guild_record("", "", Vec::new(), Vec::new(), Vec::new())
    }

    // 💡 実行文脈の土台。dry_run_context の決定的な項目
    // 💡 （selected・voice・transcript等）を残し、member / guild /
    // 💡 channel / message は偽Discordの値へ差し替える
    fn base_context(&self, guild: &Value) -> Value {
        let context = dry_run_context();
        let channel = self.default_channel();
        context.set("bot", self.bot.clone());
        context.set("guild", guild.clone());
        context.set("member", self.member.clone());
        context.set("author", self.member.clone());
        context.set("user", self.member.clone());
        context.set("channel", channel.clone());
        context.set("thread", channel.clone());
        let message = match self.history.last() {
            Some(latest) => latest.clone(),
            None => fake_message_record(
                "",
                &self.member,
                &channel,
                guild,
                Vec::new(),
            ),
        };
        context.set("message", message.clone());
        context.set("messages", Value::list(self.history.clone()));
        context.set(
            "message_count",
            Value::Num(self.history.len() as f64),
        );
        context.set("before", message.clone());
        context.set("after", message);
        let target = fake_member_record(
            "100000000000000001",
            "target",
            "テスター",
            &[],
            Value::Null,
        );
        target.set("content", text_value("引用元"));
        context.set("target", target);
        context
    }

    // 💡 案内アクションを記録する
    fn notice(&mut self, text: &str, ephemeral: bool) {
        self.vm.actions.push(record_value(vec![
            ("kind", text_value("notice")),
            ("text", text_value(text)),
            ("ephemeral", Value::Bool(ephemeral)),
        ]));
    }

    // 🔐 Botオーナーかどうか（環境変数は読まない。fake.py と同じ）
    fn is_bot_owner(&self) -> bool {
        let user_id = str_field(&self.member, "id");
        is_user_id(&user_id)
            && self
                .owner_ids
                .iter()
                .any(|owner_id| owner_id == &user_id && is_user_id(owner_id))
    }
}

// 💡 IRの文字列リスト項目を読む
fn str_list_field(decl: &Value, name: &str) -> Vec<String> {
    list_field(decl, name)
        .iter()
        .map(to_text)
        .collect()
}

// 💡 IRのnull許容文字列リスト項目を読む
fn nullable_str_list_field(
    decl: &Value,
    name: &str,
) -> Option<Vec<String>> {
    match field(decl, name) {
        Value::Null => None,
        value => Some(
            value.items().iter().map(to_text).collect(),
        ),
    }
}

// 💡 コマンドのqualified name（path優先）
fn qualified_name(decl: &Value) -> String {
    let path = str_list_field(decl, "path");
    if path.is_empty() {
        str_field(decl, "name")
    } else {
        path.join(" ")
    }
}

// 📌 コマンド実行の制限判定（fake.py _execute_command と同じ順序）
impl TestEnv {
    // 💡 文脈・インストール・サーバー指定の案内
    fn context_notice(
        &self,
        command: &Value,
        context_name: &str,
        install: &str,
        guild_id: &str,
    ) -> String {
        let installs = nullable_str_list_field(command, "installs")
            .unwrap_or_else(|| vec!["guild".to_string()]);
        if !installs.iter().any(|item| item == install) {
            if install == "user" {
                return "このコマンドはユーザーインストールでは\
                        使えません。"
                    .to_string();
            }
            return "このコマンドはサーバーへのインストールでは\
                    使えません。"
                .to_string();
        }
        let guild_ids = str_list_field(command, "guild_ids");
        if !guild_ids.is_empty() {
            let allowed =
                guild_ids.iter().any(|item| item == guild_id);
            if context_name != "guild" || !allowed {
                return "このコマンドはこのサーバーでは使えません。"
                    .to_string();
            }
            return String::new();
        }
        if let Some(contexts) =
            nullable_str_list_field(command, "contexts")
        {
            if !contexts.iter().any(|item| item == context_name) {
                if context_name == "guild" {
                    return "このコマンドはサーバー内では使えません。"
                        .to_string();
                }
                return "このコマンドはサーバー内だけで使えます。"
                    .to_string();
            }
        } else if bool_field(command, "guild_only")
            && context_name != "guild"
        {
            return "このコマンドはサーバー内だけで使えます。"
                .to_string();
        }
        String::new()
    }

    // 💡 チャンネル制限の案内（環境変数は空として判定する）
    fn channel_notice(
        &self,
        command: &Value,
        channel_id: &str,
    ) -> String {
        let channel_ids = str_list_field(command, "channel_ids");
        let channel_env = str_field(command, "channel_env");
        if channel_ids.is_empty() && channel_env.is_empty() {
            return String::new();
        }
        // 💡 env未設定のため、宣言側IDが無ければどこでも使えない
        if channel_ids.iter().any(|item| item == channel_id) {
            return String::new();
        }
        "このコマンドは決められたチャンネルでだけ使えます。"
            .to_string()
    }

    // 💡 権限・Botオーナーの案内（fake.py _permission_notice）
    // 💡 Bot側権限は偽Discordの既定（全部あり）として通す
    fn permission_notice(
        &self,
        command: &Value,
        check_actor: bool,
    ) -> String {
        if check_actor {
            for name in str_list_field(command, "permissions") {
                if !TEST_MEMBER_PERMISSIONS.contains(&name.as_str())
                    && name != "administrator"
                {
                    return "このコマンドを使う権限がありません。"
                        .to_string();
                }
            }
        }
        if bool_field(command, "bot_owner_only") && !self.is_bot_owner()
        {
            return "この操作はBotのオーナーだけが使えます。"
                .to_string();
        }
        String::new()
    }

    // 💡 クールダウン判定（偽の時計は進まないため2回目から案内）
    fn cooldown_notice(
        &mut self,
        command: &Value,
        guild_id: &str,
        channel_id: &str,
    ) -> String {
        let seconds = match field(command, "cooldown_seconds").as_num()
        {
            Some(seconds) if seconds != 0.0 => seconds,
            _ => return String::new(),
        };
        let user_id = str_field(&self.member, "id");
        let mut scope = str_field(command, "cooldown_scope");
        let scope_id = match scope.as_str() {
            "guild" => {
                if guild_id.is_empty() {
                    format!("dm:{}", user_id)
                } else {
                    guild_id.to_string()
                }
            }
            "channel" => {
                if channel_id.is_empty() {
                    format!("dm:{}", user_id)
                } else {
                    channel_id.to_string()
                }
            }
            "global" => "global".to_string(),
            _ => {
                scope = "user".to_string();
                user_id
            }
        };
        let key = format!(
            "{}:{}:{}:{}",
            str_field(command, "kind"),
            qualified_name(command),
            scope,
            scope_id
        );
        let rate = field(command, "cooldown_rate")
            .as_num()
            .map(|value| value as usize)
            .unwrap_or(1)
            .max(1);
        let count = self.cooldowns.entry(key).or_insert(0);
        if *count >= rate {
            return cooldown_notice_text(seconds);
        }
        *count += 1;
        String::new()
    }

    // 💡 コマンド共通の制限判定を通してから本体を流す
    // 💡 run は制限を通った場合だけ呼ばれる
    fn execute_command(
        &mut self,
        command: &Value,
        context: &Value,
        context_name: &str,
        install: &str,
        run: impl FnOnce(&mut Vm) -> VmResult<()>,
    ) -> Result<(), String> {
        let guild_id = if context_name == "guild" {
            str_field(&field(context, "guild"), "id")
        } else {
            String::new()
        };
        let channel_id = str_field(&field(context, "channel"), "id");
        let text =
            self.context_notice(command, context_name, install, &guild_id);
        if !text.is_empty() {
            self.notice(&text, true);
            return Ok(());
        }
        let text = self.channel_notice(command, &channel_id);
        if !text.is_empty() {
            self.notice(&text, true);
            return Ok(());
        }
        if !str_list_field(command, "permissions").is_empty()
            && context_name != "guild"
        {
            self.notice("このコマンドを使う権限がありません。", true);
            return Ok(());
        }
        let text = self.permission_notice(command, true);
        if !text.is_empty() {
            self.notice(&text, false);
            return Ok(());
        }
        let text = self.cooldown_notice(command, &guild_id, &channel_id);
        if !text.is_empty() {
            self.notice(&text, true);
            return Ok(());
        }
        run(&mut self.vm).map_err(|flow| flow_message(&flow))
    }

    // 💡 ハンドラを流す（Botオーナー制限だけ判定する）
    // 💡 VMのrun_handlerはイベント単位のため、混在時は
    // 💡 オーナー専用ハンドラだけを止められない（既知差異）
    fn run_handlers(
        &mut self,
        event: &str,
        context: &Value,
    ) -> Result<(), String> {
        let handlers: Vec<Value> = self
            .vm
            .section("handlers")
            .into_iter()
            .filter(|handler| str_field(handler, "event") == event)
            .collect();
        if !handlers.is_empty()
            && handlers
                .iter()
                .all(|handler| bool_field(handler, "bot_owner_only"))
            && !self.is_bot_owner()
        {
            self.notice(
                "この操作はBotのオーナーだけが使えます。",
                false,
            );
            return Ok(());
        }
        self.vm
            .run_handler(event, context, None)
            .map_err(|flow| flow_message(&flow))
    }
}

// 💡 オプション値の制限検査。問題があれば文面を返す
// 💡 （fake.py _validate_option_value の制限部分）
fn validate_test_option(option: &Value, value: &Value) -> String {
    let name = str_field(option, "name");
    let type_name = str_field(option, "type");
    if type_name == "number" || type_name == "integer" {
        let number = value.as_num().unwrap_or(0.0);
        if let Some(minimum) = field(option, "minimum").as_num() {
            if number < minimum {
                return format!(
                    "オプション {} は {} 以上にしてください。",
                    name,
                    format_number(minimum)
                );
            }
        }
        if let Some(maximum) = field(option, "maximum").as_num() {
            if number > maximum {
                return format!(
                    "オプション {} は {} 以下にしてください。",
                    name,
                    format_number(maximum)
                );
            }
        }
    }
    let choices = list_field(option, "choices");
    if !choices.is_empty() {
        let found = choices.iter().any(|choice| {
            let choice_value = field(choice, "value");
            choice_value.deep_eq(value)
                || to_text(&choice_value) == to_text(value)
        });
        if !found {
            return format!(
                "オプション {} は選択肢の中から選んでください。",
                name
            );
        }
    }
    if type_name == "string" {
        let length = value.as_text().chars().count();
        if let Some(minimum) = field(option, "min_length").as_num() {
            if length < minimum as usize {
                return format!(
                    "オプション {} は {} 文字以上にしてください。",
                    name, minimum as i64
                );
            }
        }
        if let Some(maximum) = field(option, "max_length").as_num() {
            if length > maximum as usize {
                return format!(
                    "オプション {} は {} 文字以内にしてください。",
                    name, maximum as i64
                );
            }
        }
    }
    if type_name == "attachment" {
        if let Some(maximum) = field(option, "max_size").as_num() {
            if field(value, "size").as_num().unwrap_or(0.0) > maximum {
                return format!(
                    "オプション {} のファイルが大きすぎます。",
                    name
                );
            }
        }
        let extensions = str_list_field(option, "extensions");
        if !extensions.is_empty()
            && !extensions.contains(&str_field(value, "extension"))
        {
            return format!(
                "オプション {} に使えるのは {} ファイルです。",
                name,
                extensions.join("、")
            );
        }
    }
    String::new()
}

impl TestEnv {
    // 💡 仮のオプション値（ops.py _dummy_options をIR定義から生成）
    fn dummy_options(&self, command: &Value) -> Value {
        let options = Value::empty_object();
        for option in list_field(command, "options") {
            let name = str_field(&option, "name");
            let choices = list_field(&option, "choices");
            if let Some(first) = choices.first() {
                options.set(&name, field(first, "value"));
                continue;
            }
            let value = match str_field(&option, "type").as_str() {
                "string" => {
                    let mut text = "テスト".to_string();
                    if let Some(minimum) =
                        field(&option, "min_length").as_num()
                    {
                        let minimum = minimum as usize;
                        let length = text.chars().count();
                        if length < minimum {
                            text.push_str(
                                &"あ".repeat(minimum - length),
                            );
                        }
                    }
                    if let Some(maximum) =
                        field(&option, "max_length").as_num()
                    {
                        text =
                            text.chars().take(maximum as usize).collect();
                    }
                    text_value(&text)
                }
                "number" | "integer" => {
                    let mut number =
                        field(&option, "minimum").as_num().unwrap_or(1.0);
                    if let Some(maximum) =
                        field(&option, "maximum").as_num()
                    {
                        number = number.min(maximum);
                    }
                    if str_field(&option, "type") == "integer" {
                        number = number.trunc();
                    }
                    Value::Num(number)
                }
                "boolean" => Value::Bool(false),
                "channel" | "text_channel" => {
                    let channel = fake_channel_record(
                        "200000000000000001",
                        "general",
                        "text",
                    );
                    channel
                        .set("guild", shallow_fake_value(&self.guild));
                    channel
                }
                "voice_channel" => {
                    let channel = fake_channel_record(
                        "200000000000000001",
                        "vc",
                        "voice",
                    );
                    channel
                        .set("guild", shallow_fake_value(&self.guild));
                    channel
                }
                "role" => {
                    let role =
                        fake_role_record("600000000000000001", "member");
                    role.set("guild", shallow_fake_value(&self.guild));
                    role
                }
                "mentionable" => {
                    let target = fake_member_record(
                        "100000000000000001",
                        "target",
                        "テスター",
                        &[],
                        Value::Null,
                    );
                    record_value(vec![
                        ("id", field(&target, "id")),
                        ("name", text_value("target")),
                        ("mention", field(&target, "mention")),
                        ("kind", text_value("member")),
                        ("target", target),
                    ])
                }
                "attachment" => {
                    let extensions = str_list_field(&option, "extensions");
                    let extension = extensions
                        .first()
                        .map(|item| item.as_str())
                        .unwrap_or("png");
                    let mut size: f64 = 1024.0;
                    if let Some(maximum) =
                        field(&option, "max_size").as_num()
                    {
                        size = size.min(maximum);
                    }
                    fake_attachment_record(
                        &format!("test.{}", extension),
                        size,
                    )
                }
                // 💡 member / user
                _ => fake_member_record(
                    "100000000000000001",
                    "target",
                    "テスター",
                    &[],
                    Value::Null,
                ),
            };
            options.set(&name, value);
        }
        options
    }
}

// 📌 ケース実行
impl TestEnv {
    // 💡 ready ケース
    fn run_ready(&mut self) -> Result<Vec<Value>, String> {
        let guild = self.guild.clone();
        let context = self.base_context(&guild);
        self.run_handlers("ready", &context)?;
        Ok(Vec::new())
    }

    // 💡 message ケース（「おはよう」を流す）
    fn run_message(&mut self) -> Result<Vec<Value>, String> {
        let guild = self.guild.clone();
        let context = self.base_context(&guild);
        let channel = field(&context, "channel");
        let message = fake_message_record(
            "おはよう",
            &self.member.clone(),
            &channel,
            &guild,
            Vec::new(),
        );
        self.history.push(message.clone());
        context.set("message", message.clone());
        context.set("messages", Value::list(self.history.clone()));
        context.set(
            "message_count",
            Value::Num(self.history.len() as f64),
        );
        // 💡 プレフィックス一致時はコマンド側が処理する
        // 💡 （fake.py dispatch_message と同じ振り分け）
        if let Some(command) = self.match_prefix_message("おはよう") {
            let options = self.dummy_options(&command);
            let run_context = context.clone();
            return self
                .execute_command(&command, &context, "guild", "guild", {
                    let name = str_field(&command, "name");
                    move |vm| {
                        vm.run_prefix_command(
                            &name,
                            &options,
                            &run_context,
                        )
                    }
                })
                .map(|()| Vec::new());
        }
        self.run_handlers("message", &context)?;
        Ok(Vec::new())
    }

    // 💡 本文に一致するプレフィックスコマンドを探す
    fn match_prefix_message(&self, content: &str) -> Option<Value> {
        let mut matched: Option<Value> = None;
        let mut matched_prefix = String::new();
        for command in self.vm.section("prefix_commands") {
            let mut prefix = str_field(&command, "prefix");
            if prefix.is_empty() {
                prefix = self.bot_prefix.clone();
            }
            if prefix.is_empty() || !content.starts_with(&prefix) {
                continue;
            }
            let rest = &content[prefix.len()..];
            let head = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            let mut names = vec![str_field(&command, "name")];
            names.extend(str_list_field(&command, "aliases"));
            if names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&head))
                && (matched.is_none()
                    || prefix.len() > matched_prefix.len())
            {
                matched = Some(command);
                matched_prefix = prefix;
            }
        }
        matched
    }

    // 💡 登録先・文脈・インストール種別に合わせて流す準備
    // 💡 （ops.py run_slash と同じ判定）
    fn slash_target(
        &self,
        command: &Value,
    ) -> (Value, String, String) {
        let mut guild = self.guild.clone();
        let guild_ids = str_list_field(command, "guild_ids");
        if let Some(first) = guild_ids.first() {
            guild = fake_guild_record(
                first,
                "テストサーバー",
                self.channels.clone(),
                self.roles.clone(),
                vec![self.member.clone()],
            );
        }
        let contexts =
            nullable_str_list_field(command, "contexts")
                .unwrap_or_default();
        let mut context_name = "guild".to_string();
        if !contexts.is_empty()
            && !contexts.iter().any(|item| item == "guild")
        {
            context_name = contexts[0].clone();
        }
        let installs =
            nullable_str_list_field(command, "installs")
                .unwrap_or_default();
        let mut install = "guild".to_string();
        if !installs.is_empty()
            && !installs.iter().any(|item| item == "guild")
        {
            install = "user".to_string();
        } else if context_name == "private_channel" {
            install = "user".to_string();
        }
        let guild_value = if context_name == "guild" {
            guild
        } else {
            self.empty_guild()
        };
        (guild_value, context_name, install)
    }

    // 💡 interactionレコードを文脈へ足す
    fn add_interaction(&self, context: &Value, guild: &Value) {
        context.set(
            "interaction",
            record_value(vec![
                ("id", text_value("500000000000000001")),
                ("member", self.member.clone()),
                ("author", self.member.clone()),
                ("channel", field(context, "channel")),
                ("guild", guild.clone()),
            ]),
        );
    }

    // 💡 スラッシュコマンドのケース
    fn run_slash(
        &mut self,
        command: &Value,
    ) -> Result<Vec<Value>, String> {
        let (guild, context_name, install) = self.slash_target(command);
        let context = self.base_context(&guild);
        self.add_interaction(&context, &guild);
        let options = self.dummy_options(command);
        // 💡 オプション制限に反したらPython版と同じくエラーにする
        for option in list_field(command, "options") {
            let name = str_field(&option, "name");
            if let Some(value) = options.get(&name) {
                let text = validate_test_option(&option, &value);
                if !text.is_empty() {
                    return Err(format!(
                        "{}:{}: {}",
                        self.filename,
                        line_of(command),
                        text
                    ));
                }
            }
        }
        let qualified = qualified_name(command);
        let run_context = context.clone();
        self.execute_command(
            command,
            &context,
            &context_name,
            &install,
            move |vm| {
                vm.run_command(&qualified, &options, &run_context)
            },
        )?;
        Ok(Vec::new())
    }

    // 💡 オートコンプリートのケース
    fn run_autocomplete_case(
        &mut self,
        command: &Value,
        option: &Value,
    ) -> Result<Vec<Value>, String> {
        // 💡 Botオーナー・チャンネル制限では候補を出さない
        if bool_field(command, "bot_owner_only") && !self.is_bot_owner()
        {
            return Ok(Vec::new());
        }
        if !self
            .channel_notice(command, "200000000000000001")
            .is_empty()
        {
            return Ok(Vec::new());
        }
        let guild = self.guild.clone();
        let context = self.base_context(&guild);
        self.add_interaction(&context, &guild);
        let items = self
            .vm
            .run_autocomplete(
                &str_field(option, "autocomplete"),
                &[text_value("")],
                &context,
            )
            .map_err(|flow| flow_message(&flow))?;
        normalize_autocomplete(items, option, line_of(command))
    }

    // 💡 コンテキストメニューのケース
    fn run_context_menu_case(
        &mut self,
        command: &Value,
    ) -> Result<Vec<Value>, String> {
        let kind = str_field(command, "kind");
        let contexts =
            nullable_str_list_field(command, "contexts")
                .unwrap_or_default();
        let mut context_name = "guild".to_string();
        if !contexts.is_empty()
            && !contexts.iter().any(|item| item == "guild")
        {
            context_name = contexts[0].clone();
        }
        let installs =
            nullable_str_list_field(command, "installs")
                .unwrap_or_default();
        let mut install = "guild".to_string();
        if !installs.is_empty()
            && !installs.iter().any(|item| item == "guild")
        {
            install = "user".to_string();
        }
        let guild = if context_name == "guild" {
            self.guild.clone()
        } else {
            self.empty_guild()
        };
        let context = self.base_context(&guild);
        self.add_interaction(&context, &guild);
        if kind == "context_user" {
            context.set(
                "target",
                fake_member_record(
                    "100000000000000001",
                    "target",
                    "テスター",
                    &[],
                    Value::Null,
                ),
            );
        } else {
            let channel = field(&context, "channel");
            let target = fake_message_record(
                "対象メッセージ",
                &self.member.clone(),
                &channel,
                &guild,
                Vec::new(),
            );
            context.set("target", target.clone());
            context.set("message", target);
        }
        let name = str_field(command, "name");
        let run_context = context.clone();
        self.execute_command(
            command,
            &context,
            &context_name,
            &install,
            move |vm| {
                vm.run_context_menu(
                    &name,
                    if kind.is_empty() {
                        None
                    } else {
                        Some(kind.as_str())
                    },
                    &run_context,
                )
            },
        )?;
        Ok(Vec::new())
    }

    // 💡 プレフィックスコマンドのケース
    // 💡 ops.py _run_prefix_case が組み立てる本文をmessageへ入れ、
    // 💡 仮の引数は型付きのまま本体へ渡す（引数解析の案内文は
    // 💡 再現しない既知差異）
    fn run_prefix_case(
        &mut self,
        command: &Value,
    ) -> Result<Vec<Value>, String> {
        let mut prefix = str_field(command, "prefix");
        if prefix.is_empty() {
            prefix = self.bot_prefix.clone();
        }
        if prefix.is_empty() {
            prefix = "!".to_string();
        }
        let dummy = self.dummy_options(command);
        let mut tokens: Vec<String> = Vec::new();
        let mut attachments: Vec<Value> = Vec::new();
        for option in list_field(command, "options") {
            let name = str_field(&option, "name");
            let value = dummy.get(&name).unwrap_or(Value::Null);
            match str_field(&option, "type").as_str() {
                "attachment" => attachments.push(value),
                "member" | "user" | "mentionable" => tokens.push(
                    format!("<@{}>", str_field(&self.member, "id")),
                ),
                "role" => tokens.push(format!(
                    "<@&{}>",
                    str_field(&self.roles[0], "id")
                )),
                "channel" | "text_channel" | "voice_channel" => {
                    let type_name = str_field(&option, "type");
                    let channel = self
                        .channels
                        .iter()
                        .find(|candidate| {
                            (type_name != "voice_channel"
                                || bool_field(candidate, "voice"))
                                && (type_name != "text_channel"
                                    || matches!(
                                        str_field(candidate, "type")
                                            .as_str(),
                                        "text" | "news"
                                    ))
                        })
                        .unwrap_or(&self.channels[0]);
                    tokens.push(format!(
                        "<#{}>",
                        str_field(channel, "id")
                    ));
                }
                "boolean" => tokens.push(
                    if value.truthy() { "true" } else { "false" }
                        .to_string(),
                ),
                _ => tokens.push(to_text(&value)),
            }
        }
        let mut content =
            format!("{}{}", prefix, str_field(command, "name"));
        if !tokens.is_empty() {
            content.push(' ');
            content.push_str(&tokens.join(" "));
        }
        let contexts =
            nullable_str_list_field(command, "contexts")
                .unwrap_or_default();
        let dm = !contexts.is_empty()
            && !contexts.iter().any(|item| item == "guild");
        let guild = if dm {
            self.empty_guild()
        } else {
            self.guild.clone()
        };
        let context = self.base_context(&guild);
        let channel = field(&context, "channel");
        let message = fake_message_record(
            &content,
            &self.member.clone(),
            &channel,
            &guild,
            attachments,
        );
        self.history.push(message.clone());
        context.set("message", message);
        context.set("messages", Value::list(self.history.clone()));
        self.add_interaction(&context, &guild);
        let context_name = if dm { "bot_dm" } else { "guild" };
        let name = str_field(command, "name");
        let run_context = context.clone();
        let start = self.vm.actions.len();
        let result = self.execute_command(
            command,
            &context,
            context_name,
            "guild",
            move |vm| {
                vm.run_prefix_command(&name, &dummy, &run_context)
            },
        );
        // 💡 プレフィックスでは案内も通常の返信として見せる
        for action in self.vm.actions[start..].to_vec() {
            if str_field(&action, "kind") == "notice" {
                action.set("kind", text_value("reply"));
            }
        }
        result?;
        Ok(Vec::new())
    }

    // 💡 schedule のケース
    fn run_schedule_case(
        &mut self,
        decl: &Value,
    ) -> Result<Vec<Value>, String> {
        let guild = self.guild.clone();
        let context = self.base_context(&guild);
        self.vm
            .run_schedule(&str_field(decl, "name"), &context)
            .map_err(|flow| flow_message(&flow))?;
        Ok(Vec::new())
    }

    // 💡 reminder のケース（期限切れとして1件発火させる）
    fn run_reminder_case(
        &mut self,
        decl: &Value,
    ) -> Result<Vec<Value>, String> {
        let types = str_list_field(decl, "param_types");
        let mut args: Vec<Value> = Vec::new();
        for (index, _) in list_field(decl, "params").iter().enumerate()
        {
            let type_name =
                types.get(index).map(|item| item.as_str()).unwrap_or("");
            args.push(match type_name {
                "number" => Value::Num(1.0),
                "boolean" => Value::Bool(false),
                "list" => Value::list(Vec::new()),
                "record" | "dict" => Value::empty_object(),
                "datetime" => text_value("2026-01-01"),
                _ => text_value("テスト"),
            });
        }
        self.vm.actions.push(record_value(vec![
            ("kind", text_value("reminder_fired")),
            ("text", text_value(&str_field(decl, "name"))),
        ]));
        let guild = self.guild.clone();
        let context = self.base_context(&guild);
        // 💡 予約時のチャンネル（general）で発火させる
        context.set("channel", self.channels[1].clone());
        self.vm
            .run_reminder(&str_field(decl, "name"), &args, &context)
            .map_err(|flow| flow_message(&flow))?;
        Ok(Vec::new())
    }

    // 💡 ケース1件を実行する（panicも1件の失敗として受ける）
    fn run_case(
        &mut self,
        def: &TestCaseDef,
    ) -> Result<Vec<Value>, String> {
        self.vm.steps = 0;
        let result = std::panic::catch_unwind(
            std::panic::AssertUnwindSafe(|| match &def.kind {
                TestCaseKind::Ready => self.run_ready(),
                TestCaseKind::Message => self.run_message(),
                TestCaseKind::Slash(command) => {
                    let command = command.clone();
                    self.run_slash(&command)
                }
                TestCaseKind::Autocomplete(command, option) => {
                    let command = command.clone();
                    let option = option.clone();
                    self.run_autocomplete_case(&command, &option)
                }
                TestCaseKind::ContextMenu(command) => {
                    let command = command.clone();
                    self.run_context_menu_case(&command)
                }
                TestCaseKind::Prefix(command) => {
                    let command = command.clone();
                    self.run_prefix_case(&command)
                }
                TestCaseKind::Schedule(decl) => {
                    let decl = decl.clone();
                    self.run_schedule_case(&decl)
                }
                TestCaseKind::Reminder(decl) => {
                    let decl = decl.clone();
                    self.run_reminder_case(&decl)
                }
            }),
        );
        match result {
            Ok(result) => result,
            Err(payload) => Err(format_panic(payload)),
        }
    }

    // 💡 ケース中の送信をチャンネル履歴へ積む
    // 💡 （ephemeralな返信は履歴に入らない）
    fn collect_history(&mut self, start: usize) {
        let actions: Vec<Value> =
            self.vm.actions[start..].to_vec();
        for action in actions {
            let kind = str_field(&action, "kind");
            if kind != "reply" && kind != "send" {
                continue;
            }
            let payload = field(&action, "payload");
            if bool_field(&action, "ephemeral")
                || bool_field(&payload, "ephemeral")
            {
                continue;
            }
            let text = str_field(&action, "text");
            let poll = {
                let from_action = field(&action, "poll");
                if from_action.is_object() {
                    from_action
                } else {
                    field(&payload, "poll")
                }
            };
            if text.is_empty() && !poll.is_object() {
                continue;
            }
            let channel = self.default_channel();
            let guild = self.guild.clone();
            let bot_member = fake_member_record(
                "100000000000000000",
                &str_field(&self.bot, "name"),
                &str_field(&self.bot, "name"),
                &[],
                Value::Null,
            );
            bot_member.set("bot", Value::Bool(true));
            let message = fake_message_record(
                &text,
                &bot_member,
                &channel,
                &guild,
                list_field(&payload, "attachments"),
            );
            message.set(
                "id",
                text_value(&format!(
                    "400000000000000{:03}",
                    self.history.len() + 2
                )),
            );
            message.set("is_self", Value::Bool(true));
            message.set("embeds", field(&action, "embeds"));
            if poll.is_object() {
                let answers: Vec<Value> =
                    list_field(&poll, "answers")
                        .iter()
                        .map(|answer| {
                            record_value(vec![
                                (
                                    "text",
                                    text_value(&str_field(
                                        answer, "text",
                                    )),
                                ),
                                ("emoji", field(answer, "emoji")),
                                ("votes", Value::Num(0.0)),
                            ])
                        })
                        .collect();
                message.set(
                    "poll",
                    record_value(vec![
                        (
                            "question",
                            text_value(&str_field(&poll, "question")),
                        ),
                        ("answers", Value::list(answers)),
                        ("finalized", Value::Bool(false)),
                        ("total_votes", Value::Num(0.0)),
                        (
                            "multiple",
                            Value::Bool(bool_field(&poll, "multiple")),
                        ),
                        (
                            "duration_hours",
                            field(&poll, "duration_hours"),
                        ),
                    ]),
                );
            }
            self.history.push(message);
        }
    }
}

// 💡 オートコンプリート候補を整える（commands.py と同じ）
fn normalize_autocomplete(
    items: Vec<Value>,
    option: &Value,
    line: usize,
) -> Result<Vec<Value>, String> {
    let fail = |message: &str| -> String {
        format!("{}行目: {}", line, message)
    };
    let type_name = str_field(option, "type");
    let mut choices: Vec<Value> = Vec::new();
    for item in items.into_iter().take(25) {
        let (name, value) = if item.is_object() {
            let name = field(&item, "name");
            let value = item.get("value").unwrap_or_else(|| name.clone());
            (name, value)
        } else {
            (item.clone(), item)
        };
        let value = if type_name == "number" || type_name == "integer" {
            let number = match value.as_num() {
                Some(number) => number,
                None => {
                    return Err(fail(
                        "autocomplete の候補は数値にしてください。",
                    ))
                }
            };
            if type_name == "integer" && number != number.trunc() {
                return Err(fail(
                    "autocomplete の候補は整数にしてください。",
                ));
            }
            Value::Num(if type_name == "integer" {
                number.trunc()
            } else {
                number
            })
        } else {
            match &value {
                Value::Str(text) => {
                    if text.chars().count() > 100 {
                        return Err(fail(
                            "autocomplete の候補は100文字以内に\
                             してください。",
                        ));
                    }
                    value.clone()
                }
                _ => {
                    return Err(fail(
                        "autocomplete の候補は文字列にしてください。",
                    ))
                }
            }
        };
        let shown = to_text(&name);
        if shown.trim().is_empty() {
            return Err(fail("autocomplete の候補名が空です。"));
        }
        let shown: String = shown.chars().take(100).collect();
        choices.push(record_value(vec![
            ("name", text_value(&shown)),
            ("value", value),
        ]));
    }
    Ok(choices)
}

// 📌 結果テキスト（ops.py _result_text と同じ範囲）

// 💡 アクション群と候補から期待文字列確認用のテキストを作る
fn test_result_text(actions: &[Value], choices: &[Value]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for choice in choices {
        parts.push(str_field(choice, "name"));
        parts.push(to_text(&field(choice, "value")));
    }
    for action in actions {
        let text = str_field(action, "text");
        if !text.is_empty() {
            parts.push(text);
        }
        let payload = field(action, "payload");
        for poll in [field(action, "poll"), field(&payload, "poll")] {
            if poll.is_object() {
                parts.push(str_field(&poll, "question"));
                for answer in list_field(&poll, "answers") {
                    parts.push(str_field(&answer, "text"));
                }
            }
        }
        collect_layout_text(&field(action, "layout"), &mut parts, 0);
        collect_layout_text(&field(&payload, "layout"), &mut parts, 0);
        for embed in list_field(action, "embeds") {
            parts.push(str_field(&embed, "title"));
            parts.push(str_field(&embed, "description"));
        }
        for embed in list_field(&payload, "embeds") {
            parts.push(str_field(&embed, "title"));
            parts.push(str_field(&embed, "description"));
        }
        for entry in list_field(&payload, "attachments") {
            parts.push(str_field(&entry, "filename"));
            parts.push(str_field(&entry, "path"));
        }
        for sticker in list_field(&payload, "stickers") {
            if sticker.is_object() {
                parts.push(str_field(&sticker, "name"));
            } else {
                parts.push(to_text(&sticker));
            }
        }
        for media in list_field(&payload, "media_urls") {
            if media.is_list() {
                if let Some(url) = media.items().get(1) {
                    parts.push(to_text(url));
                }
            } else {
                parts.push(to_text(&media));
            }
        }
    }
    parts.join("\n")
}

// 💡 layout の text / content を再帰的に集める
fn collect_layout_text(
    value: &Value,
    parts: &mut Vec<String>,
    depth: usize,
) {
    if depth > 64 {
        return;
    }
    match value {
        Value::List(_) => {
            for item in value.items() {
                collect_layout_text(&item, parts, depth + 1);
            }
        }
        Value::Object(_) => {
            for key in ["text", "content"] {
                if let Some(Value::Str(text)) = value.get(key) {
                    parts.push(text);
                }
            }
            for (_, item) in value.entries() {
                collect_layout_text(&item, parts, depth + 1);
            }
        }
        _ => {}
    }
}

// 📌 test 本体

// 💡 ops.py run_tests と同じ並びでケースを列挙する（IRから）
fn enumerate_test_cases(vm: &Vm) -> Vec<TestCaseDef> {
    let mut cases = vec![
        TestCaseDef {
            name: "ready".to_string(),
            kind: TestCaseKind::Ready,
        },
        TestCaseDef {
            name: "message".to_string(),
            kind: TestCaseKind::Message,
        },
    ];
    for command in vm.section("commands") {
        cases.push(TestCaseDef {
            name: format!("command:{}", qualified_name(&command)),
            kind: TestCaseKind::Slash(command.clone()),
        });
        for option in list_field(&command, "options") {
            if str_field(&option, "autocomplete").is_empty() {
                continue;
            }
            cases.push(TestCaseDef {
                name: format!(
                    "autocomplete:{}:{}",
                    qualified_name(&command),
                    str_field(&option, "name")
                ),
                kind: TestCaseKind::Autocomplete(
                    command.clone(),
                    option,
                ),
            });
        }
    }
    for command in vm.section("context_menus") {
        cases.push(TestCaseDef {
            name: format!(
                "{}:{}",
                str_field(&command, "kind"),
                str_field(&command, "name")
            ),
            kind: TestCaseKind::ContextMenu(command),
        });
    }
    for command in vm.section("prefix_commands") {
        cases.push(TestCaseDef {
            name: format!("prefix:{}", str_field(&command, "name")),
            kind: TestCaseKind::Prefix(command),
        });
    }
    for decl in vm.section("schedules") {
        cases.push(TestCaseDef {
            name: format!("schedule:{}", str_field(&decl, "name")),
            kind: TestCaseKind::Schedule(decl),
        });
    }
    for decl in vm.section("reminders") {
        cases.push(TestCaseDef {
            name: format!("reminder:{}", str_field(&decl, "name")),
            kind: TestCaseKind::Reminder(decl),
        });
    }
    cases
}

// 💡 IRへ変換できない場合のケース名列挙（プログラム側から）
// 💡 件数・ケース名をPython版とそろえるためのもの
fn enumerate_case_names_from_program(
    program: &PyValue,
) -> Vec<TestCaseDef> {
    let mut cases = vec![
        TestCaseDef {
            name: "ready".to_string(),
            kind: TestCaseKind::Ready,
        },
        TestCaseDef {
            name: "message".to_string(),
            kind: TestCaseKind::Message,
        },
    ];
    let slash = compiler::py_program_commands(program.clone(), false);
    for command in compiler::py_iter(&slash) {
        let path: Vec<String> =
            compiler::py_iter(&node_field(&command, "path"))
                .iter()
                .map(|part| compiler::py_str_of(part.clone()))
                .collect();
        let qualified = if path.is_empty() {
            compiler::py_str_of(node_field(&command, "name"))
        } else {
            path.join(" ")
        };
        cases.push(TestCaseDef {
            name: format!("command:{}", qualified),
            kind: TestCaseKind::Slash(Value::Null),
        });
        for option in
            compiler::py_iter(&node_field(&command, "options"))
        {
            if !compiler::py_truthy(&node_field(&option, "autocomplete"))
            {
                continue;
            }
            cases.push(TestCaseDef {
                name: format!(
                    "autocomplete:{}:{}",
                    qualified,
                    compiler::py_str_of(node_field(&option, "name"))
                ),
                kind: TestCaseKind::Autocomplete(
                    Value::Null,
                    Value::Null,
                ),
            });
        }
    }
    for command in compiler::py_iter(&node_field(program, "context_menus"))
    {
        cases.push(TestCaseDef {
            name: format!(
                "{}:{}",
                compiler::py_str_of(node_field(&command, "kind")),
                compiler::py_str_of(node_field(&command, "name"))
            ),
            kind: TestCaseKind::ContextMenu(Value::Null),
        });
    }
    for command in
        compiler::py_iter(&node_field(program, "prefix_commands"))
    {
        cases.push(TestCaseDef {
            name: format!(
                "prefix:{}",
                compiler::py_str_of(node_field(&command, "name"))
            ),
            kind: TestCaseKind::Prefix(Value::Null),
        });
    }
    for decl in compiler::py_iter(&node_field(program, "schedules")) {
        cases.push(TestCaseDef {
            name: format!(
                "schedule:{}",
                compiler::py_str_of(node_field(&decl, "name"))
            ),
            kind: TestCaseKind::Schedule(Value::Null),
        });
    }
    for decl in compiler::py_iter(&node_field(program, "reminders")) {
        cases.push(TestCaseDef {
            name: format!(
                "reminder:{}",
                compiler::py_str_of(node_field(&decl, "name"))
            ),
            kind: TestCaseKind::Reminder(Value::Null),
        });
    }
    cases
}

// 💡 1ファイル分のテストを流す
fn run_tests_for_file(label: &str, file: &Path) -> Vec<TestCaseResult> {
    let mut results: Vec<TestCaseResult> = Vec::new();
    let expectations = load_test_expectations(file);
    let program = match &expectations {
        Ok(_) => load_and_check(label),
        Err(message) => Err(message.clone()),
    };
    let (expectations, program) = match (expectations, program) {
        (Ok(expectations), Ok(program)) => (expectations, program),
        (Err(message), _) | (_, Err(message)) => {
            results.push(TestCaseResult {
                name: format!("{}:check", label),
                ok: false,
                detail: message,
            });
            return results;
        }
    };
    results.push(TestCaseResult {
        name: format!("{}:check", label),
        ok: true,
        detail: String::new(),
    });
    let filename =
        compiler::py_str_of(node_field(&program, "filename"));
    // 💡 IRへ変換できないプログラムは全ケース失敗として知らせる
    let compiled = compile_to_ir(&program).and_then(|text| {
        JsonParser::parse(text.trim_start_matches('\u{feff}'))
            .map_err(|message| {
                format!("中間表現を読めません: {}", message)
            })
    });
    let mut env: Option<TestEnv> = None;
    let mut compile_error = String::new();
    let cases = match compiled {
        Ok(ir) => {
            // 🔐 store保存先は渡さず、メモリ内だけで流す
            match Vm::new_with_shared(ir.clone(), None, None) {
                Ok(vm) => {
                    let cases = enumerate_test_cases(&vm);
                    env = Some(TestEnv::new(vm, &ir, &filename));
                    cases
                }
                Err(message) => {
                    compile_error = message;
                    enumerate_case_names_from_program(&program)
                }
            }
        }
        Err(message) => {
            compile_error = message;
            enumerate_case_names_from_program(&program)
        }
    };
    let mut known: Vec<String> = vec!["check".to_string()];
    for def in &cases {
        known.push(def.name.clone());
        let name = format!("{}:{}", label, def.name);
        let env = match env.as_mut() {
            Some(env) => env,
            None => {
                results.push(TestCaseResult {
                    name,
                    ok: false,
                    detail: compile_error.clone(),
                });
                continue;
            }
        };
        let start = env.vm.actions.len();
        match env.run_case(def) {
            Ok(choices) => {
                let result_text = test_result_text(
                    &env.vm.actions[start..],
                    &choices,
                );
                env.collect_history(start);
                let missing: Vec<String> = expectations
                    .get(&def.name)
                    .map(|expected| {
                        expected
                            .iter()
                            .filter(|text| !result_text.contains(*text))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                if missing.is_empty() {
                    results.push(TestCaseResult {
                        name,
                        ok: true,
                        detail: String::new(),
                    });
                } else {
                    results.push(TestCaseResult {
                        name,
                        ok: false,
                        detail: format!(
                            "期待した文字列がありません: {}",
                            missing.join("、")
                        ),
                    });
                }
            }
            Err(message) => {
                env.collect_history(start);
                results.push(TestCaseResult {
                    name,
                    ok: false,
                    detail: message,
                });
            }
        }
    }
    // 💡 対応するケースが無い期待値はタイプミスとして失敗にする
    let mut unknown: Vec<String> = expectations
        .keys()
        .filter(|key| !known.contains(key))
        .cloned()
        .collect();
    unknown.sort();
    for key in unknown {
        results.push(TestCaseResult {
            name: format!("{}:expect:{}", label, key),
            ok: false,
            detail: "対応するテストケースがありません\
                     （期待値のキー名を確認してください）"
                .to_string(),
        });
    }
    results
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
    println!("  recompile <file.saba> --to <言語> --out <フォルダ>");
    println!("                               他言語のプロジェクトへ再コンパイルする");
    println!("  run <file.saba> [--dry-run] [--watch]");
    println!("                               Botを実行する");
    println!("  run <file.ir.json> [--dry-run]");
    println!("                               IRを実行する");
    println!("  new <name> [--template minimal|greeting|points]");
    println!("                               新しいBotプロジェクトを作る");
    println!("  format <file.saba> [--check] [--write] [--indent N]");
    println!("                               .saba ファイルを整形する");
    println!("  test [file.saba|フォルダ]    dry-runで動作確認する（接続しない）");
    println!("  doctor [file.saba]           環境と設定を診断する（接続しない）");
    println!("  sync <file.saba> [--dry-run] コマンドだけをDiscordへ同期する");
    println!("  import-store <file.saba> --from <移行元>");
    println!("                               既存データをstoreへ取り込む");
    println!("  reference [名前] [--kind <分類>]");
    println!("                               言語リファレンスを表示する");
    println!("  lsp                          言語サーバーを起動する");
    println!("  voice-sidecar [--host <host>] [--port <port>]");
    println!("                               音声サイドカーを起動する");
    println!("  migrate-store <store.db> --out <store.json> [--force]");
    println!("                               SQLite storeをJSONへ移行する");
    println!("  self-update [--check] [--version <vX.Y.Z>] [--runtime go|rust]");
    println!("                               新しいリリースを確認・検証して更新する");
    println!("  --version                    版番号を表示する");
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
        "sync" => cli_sync(&args[1..]),
        "lsp" => cli_lsp(&args[1..]),
        "recompile" => cli_recompile(&args[1..]),
        "voice-sidecar" => cli_voice_sidecar(&args[1..]),
        "migrate-store" => cli_migrate_store(&args[1..]),
        "reference" => cli_reference(&args[1..]),
        "import-store" => cli_import_store(&args[1..]),
        "self-update" => cli_self_update(&args[1..]),
        other => {
            // 💡 パスらしくない裸の単語は打ち間違いとして案内する
            if !other.contains(['/', '\\', '.'])
                && !other.starts_with('-')
            {
                eprintln!(
                    "知らないコマンド {} です。{}使えるコマンドは \
                     check、compile、recompile、new、test、doctor、\
                     sync、import-store、reference、format、lsp、run、\
                     voice-sidecar、migrate-store、self-update です。\
                     saba --help で使い方を見られます。",
                    other,
                    suggestion_suffix(
                        other,
                        &[
                            "check", "compile", "recompile", "new",
                            "test", "doctor", "sync", "import-store",
                            "reference", "format", "lsp", "run",
                            "voice-sidecar", "migrate-store", "self-update"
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
