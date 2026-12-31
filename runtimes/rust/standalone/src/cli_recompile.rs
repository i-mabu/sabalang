// 📌 recompile サブコマンド（Go単体版 cli_recompile.go の移植）
// 💡 .saba をIRへコンパイルし、対象言語のソースへ埋め込む
// 💡 テンプレートは単体バイナリへ埋め込み済みで、
// 💡 SABA_RUNTIMES_DIR が有効な場合はそのフォルダを優先する

include!("cli_recompile_templates.rs");

const RECOMPILE_TARGETS: &[&str] = &[
    "python", "node", "typescript", "go", "csharp", "java", "rust",
];

// 💡 言語ごとの表示名
fn recompile_label(target: &str) -> &'static str {
    match target {
        "python" => "Python",
        "node" => "Node.js",
        "typescript" => "TypeScript",
        "go" => "Go",
        "csharp" => "C#",
        "java" => "Java",
        _ => "Rust",
    }
}

// 💡 言語ごとの実行手順（生成README用）
fn recompile_run_steps(target: &str) -> &'static str {
    match target {
        "python" => "pip install -r requirements.txt\npython bot.py --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... python bot.py",
        "node" => "npm install\nnode bot.mjs --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... node bot.mjs",
        "typescript" => "npm ci\nnpm run build\nnode dist/bot.js --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... node dist/bot.js",
        "go" => "go run . --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... go run .",
        "csharp" => "dotnet run -- --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... dotnet run",
        "java" => "javac -encoding UTF-8 Bot.java SabaVm.java\njava Bot --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... java Bot",
        _ => "cargo run --locked -- --dry-run\n# 実接続（トークンは環境変数で渡す）\nDISCORD_TOKEN=... cargo run --locked",
    }
}

// 💡 別名を正規の対象名へ寄せる
fn normalize_recompile_target(text: &str) -> Result<String, String> {
    let lowered = text.to_lowercase();
    let target = match lowered.as_str() {
        "py" => "python",
        "nodejs" | "js" => "node",
        "ts" => "typescript",
        "golang" => "go",
        "cs" | "c#" => "csharp",
        "rs" => "rust",
        other => other,
    };
    if RECOMPILE_TARGETS.contains(&target) {
        return Ok(target.to_string());
    }
    Err(format!(
        "再コンパイル先 {} は対応していません。{}対応言語は {} です。\
         --to にこのどれかを指定してください。",
        text,
        suggestion_suffix(&lowered, RECOMPILE_TARGETS),
        RECOMPILE_TARGETS.join("、")
    ))
}

// 💡 IR（PyValue辞書）を読む道具
fn ir_get(value: &PyValue, key: &str) -> PyValue {
    compiler::py_dict_get(
        value.clone(),
        compiler::py_str(key),
        compiler::py_nil(),
    )
}

fn ir_list(value: &PyValue, key: &str) -> Vec<PyValue> {
    let item = ir_get(value, key);
    if matches!(item, PyValue::Nil) {
        return Vec::new();
    }
    compiler_call(|| compiler::py_iter(&item)).unwrap_or_default()
}

fn ir_str(value: &PyValue, key: &str) -> String {
    compiler::py_str_of(ir_get(value, key))
}

fn ir_line(value: &PyValue) -> String {
    let line = ir_get(value, "line");
    if matches!(line, PyValue::Nil) {
        "?".to_string()
    } else {
        compiler::py_str_of(line)
    }
}

// 💡 元の .saba の宣言を見出しとして並べる
fn recompile_outline(ir: &PyValue) -> Vec<String> {
    let bot = ir_get(ir, "bot");
    let mut lines = vec![format!("Bot: {}", ir_str(&bot, "name"))];
    let intents: Vec<String> = ir_list(&bot, "intents")
        .into_iter()
        .map(compiler::py_str_of)
        .collect();
    if !intents.is_empty() {
        lines.push(format!("intents: {}", intents.join(", ")));
    }
    for handler in ir_list(ir, "handlers") {
        let target = ir_get(&handler, "target_id");
        let suffix = if compiler::py_truthy(&target) {
            format!(" {}", compiler::py_str_of(target))
        } else {
            String::new()
        };
        lines.push(format!(
            "on {}{}（{}行目）",
            ir_str(&handler, "event"),
            suffix,
            ir_line(&handler)
        ));
    }
    for command in ir_list(ir, "commands") {
        let mut parts: Vec<String> = ir_list(&command, "path")
            .into_iter()
            .map(compiler::py_str_of)
            .collect();
        if parts.is_empty() {
            parts.push(ir_str(&command, "name"));
        }
        lines.push(format!(
            "command /{}: {}（{}行目）",
            parts.join(" "),
            ir_str(&command, "description"),
            ir_line(&command)
        ));
    }
    for command in ir_list(ir, "context_menus") {
        lines.push(format!(
            "context_menu {}（{}行目）",
            ir_str(&command, "name"),
            ir_line(&command)
        ));
    }
    for command in ir_list(ir, "prefix_commands") {
        lines.push(format!(
            "prefix_command {}: {}（{}行目）",
            ir_str(&command, "name"),
            ir_str(&command, "description"),
            ir_line(&command)
        ));
    }
    for modal in ir_list(ir, "modals") {
        lines.push(format!(
            "modal {}: {}（{}行目）",
            ir_str(&modal, "id"),
            ir_str(&modal, "title"),
            ir_line(&modal)
        ));
    }
    for store in ir_list(ir, "stores") {
        let fields: Vec<String> = ir_list(&store, "fields")
            .iter()
            .map(|field| ir_str(field, "name"))
            .collect();
        lines.push(format!(
            "store {}: {}（{}行目）",
            ir_str(&store, "scope"),
            fields.join(", "),
            ir_line(&store)
        ));
    }
    for schedule in ir_list(ir, "schedules") {
        lines.push(format!(
            "schedule {}（{}行目）",
            ir_str(&schedule, "name"),
            ir_line(&schedule)
        ));
    }
    for reminder in ir_list(ir, "reminders") {
        lines.push(format!(
            "reminder {}（{}行目）",
            ir_str(&reminder, "name"),
            ir_line(&reminder)
        ));
    }
    for history in ir_list(ir, "histories") {
        lines.push(format!(
            "history {}: limit {}（{}行目）",
            ir_str(&history, "name"),
            compiler::py_str_of(ir_get(&history, "limit")),
            ir_line(&history)
        ));
    }
    for function in ir_list(ir, "functions") {
        lines.push(format!(
            "function {}（{}行目）",
            ir_str(&function, "name"),
            ir_line(&function)
        ));
    }
    lines
}

// 💡 生成ファイル共通の冒頭コメント
fn recompile_header(
    comment: &str,
    source_name: &str,
    target: &str,
    ir: &PyValue,
) -> String {
    let mut lines = vec![
        format!(
            "{} 📌 {} の再コンパイル生成物（{}）",
            comment,
            source_name,
            recompile_label(target)
        ),
        format!(
            "{} saba recompile（SabaLang v{}）で生成しました。\
             手で直す場合は元の .saba を直して再生成してください。",
            comment, SABA_VERSION
        ),
        format!(
            "{} 安全機構: トークンは環境変数 DISCORD_TOKEN \
             から実行系だけが読み、メンションは既定で無効、",
            comment
        ),
        format!(
            "{} 命令数上限10000、任意コード実行・無制限\
             ファイル／ネットワーク／プロセス起動はできません。",
            comment
        ),
        comment.to_string(),
        format!("{} 元の .saba の宣言:", comment),
    ];
    for line in recompile_outline(ir) {
        lines.push(format!("{} - {}", comment, line));
    }
    format!("{}\n", lines.join("\n"))
}

// 💡 生成先README（Python版・Go版と同じ文面）
fn recompile_readme(
    source_name: &str,
    target: &str,
    ir: &PyValue,
) -> String {
    let outline: Vec<String> = recompile_outline(ir)
        .into_iter()
        .map(|line| format!("- {}", line))
        .collect();
    let label = recompile_label(target);
    format!(
        "# {bot}（{label}再コンパイル生成物）\n\n\
         `{source}` を `saba recompile --to {target}` で\n\
         {label} へ再コンパイルしたプロジェクトです\n\
         （SabaLang v{version}、中間表現 IR 版{ir_version}）。\n\n\
         ## 実行\n\n\
         ```bash\n{steps}\n```\n\n\
         `--dry-run` は Discord へ接続せず、送信予定のアクションを\n\
         JSON 1行で出します。実接続のトークンは環境変数\n\
         `DISCORD_TOKEN` で渡してください。コードへは書きません。\n\n\
         store をファイルへ残す場合は、ホスト側で環境変数\n\
         `SABA_IR_STORE_PATH` に保存先を指定してください。\n\
         プログラムからは場所が見えません。\n\n\
         ## 構成\n\n\
         - 生成された入口ソースに、元の `.saba` をコンパイルした\n  \
         中間表現（IR）が埋め込まれています\n\
         - 同梱の実行系（ランタイム）が IR を読み、意味論と\n  \
         安全機構（命令数上限10000、メンション既定無効、\n  \
         任意コード実行・無制限ファイル／ネットワーク／\n  \
         プロセス起動の禁止）を維持します\n\
         - 直したい場合は元の `.saba` を直して再生成してください\n\n\
         ## 元の宣言\n\n{outline}\n",
        bot = ir_str(&ir_get(ir, "bot"), "name"),
        label = label,
        source = source_name,
        target = target,
        version = SABA_VERSION,
        ir_version = compiler::py_str_of(ir_get(ir, "version")),
        steps = recompile_run_steps(target),
        outline = outline.join("\n"),
    )
}

// 📌 テンプレートの読み先（埋め込み or SABA_RUNTIMES_DIR）
struct RecompileTemplates {
    dir: Option<String>,
}

fn resolve_recompile_templates() -> RecompileTemplates {
    if let Ok(dir) = env::var("SABA_RUNTIMES_DIR") {
        if !dir.is_empty() {
            let probe = Path::new(&dir).join("node/saba-vm.mjs");
            if probe.is_file() {
                return RecompileTemplates { dir: Some(dir) };
            }
        }
    }
    RecompileTemplates { dir: None }
}

impl RecompileTemplates {
    // 💡 テンプレート1件を読む（rel は runtimes/ からの相対パス）
    fn read(&self, rel: &str) -> Result<Vec<u8>, String> {
        if let Some(dir) = &self.dir {
            return fs::read(Path::new(dir).join(rel))
                .map_err(|error| error.to_string());
        }
        for (name, data) in RECOMPILE_TEMPLATES {
            if *name == rel {
                return Ok(data.to_vec());
            }
        }
        Err(format!(
            "実行系テンプレート {} が単体バイナリに入っていません。\
             SabaLangのリポジトリから実行するか、環境変数 \
             SABA_RUNTIMES_DIR に runtimes フォルダの場所を\
             指定してください。",
            rel
        ))
    }

    // 💡 C#テンプレートの一覧（Embedded.cs を除く名前順）
    fn csharp_files(&self) -> Result<Vec<String>, String> {
        let mut names: Vec<String> = Vec::new();
        if let Some(dir) = &self.dir {
            let entries = fs::read_dir(Path::new(dir).join("csharp"))
                .map_err(|error| error.to_string())?;
            for entry in entries {
                let entry =
                    entry.map_err(|error| error.to_string())?;
                let name =
                    entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".cs") && name != "Embedded.cs" {
                    names.push(name);
                }
            }
        } else {
            for (rel, _) in RECOMPILE_TEMPLATES {
                if let Some(name) = rel.strip_prefix("csharp/") {
                    if name.ends_with(".cs") {
                        names.push(name.to_string());
                    }
                }
            }
        }
        names.sort();
        Ok(names)
    }

    // 💡 Goテンプレートの一覧（テストとembedded.goを除く名前順）
    fn go_files(&self) -> Result<Vec<String>, String> {
        let mut names: Vec<String> = Vec::new();
        if let Some(dir) = &self.dir {
            let entries = fs::read_dir(Path::new(dir).join("go"))
                .map_err(|error| error.to_string())?;
            for entry in entries {
                let entry =
                    entry.map_err(|error| error.to_string())?;
                names.push(
                    entry.file_name().to_string_lossy().to_string(),
                );
            }
        } else {
            for (rel, _) in RECOMPILE_TEMPLATES {
                if let Some(name) = rel.strip_prefix("go/") {
                    names.push(name.to_string());
                }
            }
        }
        names.retain(|name| {
            name.ends_with(".go")
                && !name.ends_with("_test.go")
                && name != "embedded.go"
        });
        names.sort();
        Ok(names)
    }
}

// 💡 生成先へファイルを書く（親フォルダも作る）
fn recompile_write(
    out: &str,
    rel: &str,
    data: &[u8],
) -> Result<(), String> {
    let dest = Path::new(out).join(rel);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| error.to_string())?;
    }
    fs::write(&dest, data).map_err(|error| error.to_string())
}

// 💡 テンプレートを生成先へ写す
fn recompile_copy(
    source: &RecompileTemplates,
    out: &str,
    rel: &str,
    dest_rel: &str,
) -> Result<(), String> {
    let data = source.read(rel)?;
    recompile_write(out, dest_rel, &data)
}

// 💡 大きな文字列リテラルを行単位で分割する（Java / C# 用）
fn recompile_quoted_chunks(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut chunks: Vec<String> = lines[..lines.len() - 1]
        .iter()
        .map(|line| format!("{}\n", line))
        .collect();
    chunks.push(lines[lines.len() - 1].to_string());
    chunks
}

// 💡 JSON文字列リテラル（pyJSONString相当）
fn json_string_literal(text: &str) -> String {
    let mut out = String::new();
    write_json_string(text, &mut out);
    out
}

// 📌 Python生成
fn recompile_gen_python(
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
    program: &PyValue,
) -> Result<Vec<String>, String> {
    let mut pairs: Vec<PyValue> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for path_value in
        compiler::py_iter(&node_field(program, "source_files"))
    {
        let path = compiler::py_str_of(path_value);
        if let Ok(info) = fs::metadata(&path) {
            if !info.is_dir() {
                let raw = fs::read(&path)
                    .map_err(|error| error.to_string())?;
                let base = Path::new(&path)
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_default();
                if !seen.contains(&base) {
                    seen.push(base.clone());
                }
                pairs.push(compiler::py_str(&base));
                pairs.push(compiler::py_string(
                    String::from_utf8_lossy(&raw).to_string(),
                ));
            }
        }
    }
    if seen.is_empty() {
        return Err(
            "元の .saba ソースを読めませんでした。ファイルの場所と\
             読み取り権限を確認してください。"
                .to_string(),
        );
    }
    let sources = compiler::py_dict_of(pairs);
    let entry_file = node_str(program, "entry_file");
    let entry = if entry_file.is_empty() {
        source_name.to_string()
    } else {
        Path::new(&entry_file)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| source_name.to_string())
    };
    let header = recompile_header("#", source_name, "python", ir);
    let bot = format!(
        "{header}\"\"\"再コンパイル生成物。元の .saba は SOURCE_FILES に入っています。\"\"\"\n\n\
         import json\nimport os\nimport sys\nimport tempfile\nfrom pathlib import Path\n\n\
         # 💡 元の .saba ソース（import 先を含む）\n\
         SOURCE_FILES = {sources}\n\
         ENTRY_FILE = {entry}\n\n\
         # 💡 中間表現（IR）。dry-run の意味論確認に使う\n\
         PROGRAM_IR_JSON = {ir_json}\n\n\n\
         def main() -> int:\n    \
         if \"--dry-run\" in sys.argv[1:]:\n        \
         from sabalang.ir_vm import IrVm\n        \
         from sabalang.numfmt import canonical_json_dumps\n\n        \
         vm = IrVm(json.loads(PROGRAM_IR_JSON),\n                  \
         os.environ.get(\"SABA_IR_STORE_PATH\") or None)\n        \
         actions = vm.run_dry_run()\n        \
         # 💡 Windowsの改行変換を避けてUTF-8のまま出す\n        \
         # 💡 数値は正準表記（1.0は1）で他実行系とそろえる\n        \
         sys.stdout.buffer.write(\n            \
         (canonical_json_dumps(actions,\n                                  \
         separators=(\",\", \":\")) + \"\\n\")\n            \
         .encode(\"utf-8\"))\n        \
         return 0\n    \
         # 🔐 トークンは環境変数からだけ読む。コードへは書かない\n    \
         token = os.environ.get(\"DISCORD_TOKEN\", \"\")\n    \
         if not token:\n        \
         print(\"エラー: 環境変数 DISCORD_TOKEN が設定されて\"\n              \
         \"いません。Discord開発者ポータルで発行した\"\n              \
         \"Botトークンを DISCORD_TOKEN に設定して\"\n              \
         \"再実行してください（--dry-run では不要です）。\",\n              \
         file=sys.stderr)\n        \
         return 1\n    \
         from sabalang.discord_adapter import run_bot\n    \
         from sabalang.loader import load_program\n\n    \
         with tempfile.TemporaryDirectory() as tmp:\n        \
         root = Path(tmp)\n        \
         for name, text in SOURCE_FILES.items():\n            \
         (root / name).write_text(text, encoding=\"utf-8\")\n        \
         program = load_program(str(root / ENTRY_FILE))\n        \
         store_path = os.environ.get(\"SABA_IR_STORE_PATH\") or str(\n            \
         Path(__file__).with_suffix(\".store.db\"))\n        \
         run_bot(program, token, store_path=store_path)\n    \
         return 0\n\n\n\
         if __name__ == \"__main__\":\n    \
         raise SystemExit(main())\n",
        header = header,
        sources = compiler::py_repr(sources),
        entry = compiler::py_repr(compiler::py_str(&entry)),
        ir_json = compiler::py_repr(compiler::py_str(ir_json)),
    );
    recompile_write(out, "bot.py", bot.as_bytes())?;
    recompile_write(
        out,
        "requirements.txt",
        format!("sabalang[discord]=={}\n", SABA_VERSION).as_bytes(),
    )?;
    Ok(vec![
        "bot.py".to_string(),
        "requirements.txt".to_string(),
    ])
}

// 📌 Node.js生成
fn recompile_gen_node(
    source: &RecompileTemplates,
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
) -> Result<Vec<String>, String> {
    let header = recompile_header("//", source_name, "node", ir);
    let bot = format!(
        "{header}import {{ runDiscord, runDryRun }} from \"./saba-vm.mjs\";\n\n\
         // 💡 中間表現（IR）。元の .saba の宣言順のまま入っています\n\
         const programIr = {ir_json};\n\n\
         if (process.argv.includes(\"--dry-run\")) {{\n  \
         const actions = runDryRun(programIr,\n    \
         process.env.SABA_IR_STORE_PATH || null);\n  \
         process.stdout.write(`${{JSON.stringify(actions)}}\\n`, \"utf-8\");\n\
         }} else {{\n  \
         // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む\n  \
         await runDiscord(programIr);\n}}\n",
        header = header,
        ir_json = ir_json,
    );
    recompile_write(out, "bot.mjs", bot.as_bytes())?;
    recompile_copy(source, out, "node/saba-vm.mjs", "saba-vm.mjs")?;
    let package = JVal::obj(vec![
        (
            "name",
            JVal::Str(format!(
                "{}-bot",
                ir_str(&ir_get(ir, "bot"), "name")
            )),
        ),
        ("private", JVal::Bool(true)),
        ("type", JVal::text("module")),
        (
            "engines",
            JVal::obj(vec![("node", JVal::text(">=18"))]),
        ),
        (
            "scripts",
            JVal::obj(vec![
                ("start", JVal::text("node bot.mjs")),
                ("dry-run", JVal::text("node bot.mjs --dry-run")),
            ]),
        ),
        (
            "dependencies",
            JVal::obj(vec![("discord.js", JVal::text("14.29.0"))]),
        ),
    ]);
    recompile_write(
        out,
        "package.json",
        format!("{}\n", package.to_indent()).as_bytes(),
    )?;
    Ok(vec![
        "bot.mjs".to_string(),
        "saba-vm.mjs".to_string(),
        "package.json".to_string(),
    ])
}

// 📌 TypeScript生成
fn recompile_gen_typescript(
    source: &RecompileTemplates,
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for name in [
        "vm.ts",
        "discord.ts",
        "dry-run.ts",
        "types.ts",
        "index.ts",
        "cli.ts",
        "restrictions.ts",
    ] {
        recompile_copy(
            source,
            out,
            &format!("typescript/src/{}", name),
            &format!("src/{}", name),
        )?;
        written.push(format!("src/{}", name));
    }
    for name in ["package.json", "package-lock.json", "tsconfig.json"] {
        recompile_copy(
            source,
            out,
            &format!("typescript/{}", name),
            name,
        )?;
        written.push(name.to_string());
    }
    let header =
        recompile_header("//", source_name, "typescript", ir);
    let bot = format!(
        "{header}import {{runDiscord}} from './discord.js';\n\
         import {{runDryRun}} from './dry-run.js';\n\
         import {{parseIr}} from './vm.js';\n\n\
         // 💡 中間表現（IR）。元の .saba の宣言順のまま入っています\n\
         const programIrJson: unknown = {ir_json};\n\n\
         const ir = parseIr(programIrJson);\n\
         const storePath = process.env['SABA_IR_STORE_PATH'] || null;\n\
         if (process.argv.includes('--dry-run')) {{\n  \
         const actions = runDryRun(ir, {{storePath}});\n  \
         process.stdout.write(`${{JSON.stringify(actions)}}\\n`, 'utf-8');\n\
         }} else {{\n  \
         // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む\n  \
         await runDiscord(ir, {{storePath}});\n}}\n",
        header = header,
        ir_json = ir_json,
    );
    recompile_write(out, "src/bot.ts", bot.as_bytes())?;
    written.push("src/bot.ts".to_string());
    Ok(written)
}

// 📌 Go生成
fn recompile_gen_go(
    source: &RecompileTemplates,
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for name in source.go_files()? {
        recompile_copy(
            source,
            out,
            &format!("go/{}", name),
            &name,
        )?;
        written.push(name);
    }
    recompile_copy(source, out, "go/go.mod", "go.mod")?;
    written.push("go.mod".to_string());
    let header = recompile_header("//", source_name, "go", ir);
    let program = format!(
        "{}package main\n\n\
         // 💡 中間表現（IR）。元の .saba の宣言順のまま入っています\n\
         const embeddedIR = {}\n",
        header,
        json_string_literal(ir_json)
    );
    recompile_write(out, "program.go", program.as_bytes())?;
    written.push("program.go".to_string());
    Ok(written)
}

// 📌 C#生成
fn recompile_gen_csharp(
    source: &RecompileTemplates,
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for name in source.csharp_files()? {
        recompile_copy(
            source,
            out,
            &format!("csharp/{}", name),
            &name,
        )?;
        written.push(name);
    }
    recompile_copy(
        source,
        out,
        "csharp/SabaVm.csproj",
        "SabaVm.csproj",
    )?;
    written.push("SabaVm.csproj".to_string());
    let quoted: Vec<String> = recompile_quoted_chunks(ir_json)
        .iter()
        .map(|chunk| json_string_literal(chunk))
        .collect();
    let header = recompile_header("//", source_name, "csharp", ir);
    let embedded = format!(
        "{}namespace SabaLang.CSharpRuntime;\n\n\
         // 💡 中間表現（IR）。元の .saba の宣言順のまま入っています\n\
         internal static partial class Program\n{{\n    \
         private const string EmbeddedIr =\n        {};\n}}\n",
        header,
        quoted.join(" +\n        ")
    );
    recompile_write(out, "Embedded.cs", embedded.as_bytes())?;
    written.push("Embedded.cs".to_string());
    Ok(written)
}

// 📌 Java生成
fn recompile_gen_java(
    source: &RecompileTemplates,
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
) -> Result<Vec<String>, String> {
    recompile_copy(source, out, "java/SabaVm.java", "SabaVm.java")?;
    let appends: Vec<String> = recompile_quoted_chunks(ir_json)
        .iter()
        .map(|chunk| {
            format!("builder.append({});", json_string_literal(chunk))
        })
        .collect();
    let header = recompile_header("//", source_name, "java", ir);
    let bot = format!(
        "{header}// 💡 中間表現（IR）は PROGRAM_IR に、元の .saba の\n\
         // 💡 宣言順のまま入っています\n\
         public class Bot {{\n    \
         private static final String PROGRAM_IR = buildProgramIr();\n\n    \
         private static String buildProgramIr() {{\n        \
         StringBuilder builder = new StringBuilder();\n        \
         {appends}\n        \
         return builder.toString();\n    }}\n\n    \
         public static void main(String[] args) {{\n        \
         // 🔐 トークンは実行系が環境変数 DISCORD_TOKEN からだけ読む\n        \
         SabaVm.runEmbedded(PROGRAM_IR, args);\n    }}\n}}\n",
        header = header,
        appends = appends.join("\n        "),
    );
    recompile_write(out, "Bot.java", bot.as_bytes())?;
    Ok(vec!["Bot.java".to_string(), "SabaVm.java".to_string()])
}

// 📌 Rust生成
fn recompile_gen_rust(
    source: &RecompileTemplates,
    out: &str,
    source_name: &str,
    ir: &PyValue,
    ir_json: &str,
) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    recompile_copy(source, out, "rust/main.rs", "main.rs")?;
    written.push("main.rs".to_string());
    for name in ["Cargo.toml", "Cargo.lock"] {
        recompile_copy(
            source,
            out,
            &format!("rust/discord/{}", name),
            name,
        )?;
        written.push(name.to_string());
    }
    let main_rs = source.read("rust/discord/src/main.rs")?;
    let adjusted = String::from_utf8_lossy(&main_rs).replace(
        "include!(\"../../main.rs\");",
        "include!(\"../main.rs\");",
    );
    recompile_write(out, "src/main.rs", adjusted.as_bytes())?;
    written.push("src/main.rs".to_string());
    recompile_copy(
        source,
        out,
        "rust/discord/src/host.rs",
        "src/host.rs",
    )?;
    written.push("src/host.rs".to_string());
    // 💡 host.rs が include! するメディア実装と埋め込みフォント
    recompile_copy(
        source,
        out,
        "rust/discord/src/host_extras.rs",
        "src/host_extras.rs",
    )?;
    written.push("src/host_extras.rs".to_string());
    recompile_copy(
        source,
        out,
        "rust/discord/src/host_font.bin",
        "src/host_font.bin",
    )?;
    written.push("src/host_font.bin".to_string());
    recompile_copy(
        source,
        out,
        "rust/discord/FONT_LICENSE.txt",
        "FONT_LICENSE.txt",
    )?;
    written.push("FONT_LICENSE.txt".to_string());
    let header = recompile_header("//", source_name, "rust", ir);
    let program = format!(
        "{}// 💡 中間表現（IR）。元の .saba の宣言順のまま入っています\n\
         pub const PROGRAM_IR: &str = {};\n",
        header,
        json_string_literal(ir_json)
    );
    recompile_write(out, "src/program.rs", program.as_bytes())?;
    written.push("src/program.rs".to_string());
    Ok(written)
}

// 📌 検査済みプログラムを対象言語のプロジェクトへ生成する
fn recompile_program(
    program: &PyValue,
    source_name: &str,
    target_text: &str,
    out_dir: &str,
    force: bool,
) -> Result<Vec<String>, String> {
    let target = normalize_recompile_target(target_text)?;
    let target_program = program.clone();
    let ir = compiler_call(|| {
        compiler::fn_ir_compile_program(
            compiler::py_nil(),
            &[target_program],
            &compiler::py_nil(),
        )
    })?;
    let ir_json = compiler::py_json_indent(ir.clone());
    if !force {
        if let Ok(entries) = fs::read_dir(out_dir) {
            if entries.count() > 0 {
                return Err(format!(
                    "出力先 {} は空ではありません。中身を確認して、\
                     空のフォルダを指定するか、--force を付けて\
                     上書きしてください。",
                    out_dir
                ));
            }
        }
    }
    fs::create_dir_all(out_dir)
        .map_err(|error| error.to_string())?;
    let mut written = if target == "python" {
        recompile_gen_python(
            out_dir, source_name, &ir, &ir_json, program,
        )?
    } else {
        let source = resolve_recompile_templates();
        match target.as_str() {
            "node" => recompile_gen_node(
                &source, out_dir, source_name, &ir, &ir_json,
            )?,
            "typescript" => recompile_gen_typescript(
                &source, out_dir, source_name, &ir, &ir_json,
            )?,
            "go" => recompile_gen_go(
                &source, out_dir, source_name, &ir, &ir_json,
            )?,
            "csharp" => recompile_gen_csharp(
                &source, out_dir, source_name, &ir, &ir_json,
            )?,
            "java" => recompile_gen_java(
                &source, out_dir, source_name, &ir, &ir_json,
            )?,
            _ => recompile_gen_rust(
                &source, out_dir, source_name, &ir, &ir_json,
            )?,
        }
    };
    let readme = recompile_readme(source_name, &target, &ir);
    recompile_write(out_dir, "README.md", readme.as_bytes())?;
    written.push("README.md".to_string());
    Ok(written)
}

// 📌 recompile サブコマンド
fn cli_recompile(args: &[String]) -> i32 {
    let mut file = String::new();
    let mut to = String::new();
    let mut out = String::new();
    let mut force = false;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--to" && index + 1 < args.len() {
            to = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--to=") {
            to = value.to_string();
            index += 1;
        } else if arg == "--out" && index + 1 < args.len() {
            out = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--out=") {
            out = value.to_string();
            index += 1;
        } else if arg == "--force" {
            force = true;
            index += 1;
        } else if !arg.starts_with('-') && file.is_empty() {
            file = arg.clone();
            index += 1;
        } else {
            eprintln!("エラー: 知らない引数です: {}", arg);
            return 2;
        }
    }
    if file.is_empty() || to.is_empty() || out.is_empty() {
        eprintln!(
            "使い方: saba recompile <file.saba> --to <言語> \
             --out <フォルダ> [--force]"
        );
        return 2;
    }
    let program = match load_and_check(&file) {
        Ok(program) => program,
        Err(message) => return cli_error(&message),
    };
    let source_name = Path::new(&file)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| file.clone());
    let written = match recompile_program(
        &program,
        &source_name,
        &to,
        &out,
        force,
    ) {
        Ok(written) => written,
        Err(message) => return cli_error(&message),
    };
    println!("再コンパイルしました: {}（{}）", out, to);
    for path in &written {
        println!("  {}", path);
    }
    println!("実行手順は生成先の README.md を見てください。");
    0
}

#[cfg(test)]
mod recompile_tests {
    use super::*;

    #[test]
    fn recompile_all_targets() {
        compiler::py_init_all();
        let dir = env::temp_dir().join(format!(
            "saba-rust-recompile-{}",
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let entry = dir.join("bot.saba");
        fs::write(
            &entry,
            "bot \"t\" {\n  intents guilds\n}\n\
             command ping {\n  description \"d\"\n  \
             reply \"pong\"\n}\n",
        )
        .unwrap();
        let program =
            load_and_check(entry.to_str().unwrap()).unwrap();
        for target in RECOMPILE_TARGETS {
            let out = dir.join(format!("out-{}", target));
            let written = recompile_program(
                &program,
                "bot.saba",
                target,
                out.to_str().unwrap(),
                false,
            )
            .unwrap();
            assert_eq!(written.last().unwrap(), "README.md");
            for rel in &written {
                assert!(out.join(rel).exists(), "{} {}", target, rel);
            }
            // 🧪 空でない出力先は--forceなしで拒否
            assert!(recompile_program(
                &program,
                "bot.saba",
                target,
                out.to_str().unwrap(),
                false,
            )
            .is_err());
        }
        assert!(normalize_recompile_target("py").is_ok());
        assert!(normalize_recompile_target("cobol").is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
