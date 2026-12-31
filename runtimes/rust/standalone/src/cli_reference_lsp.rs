// 📌 reference / lsp サブコマンド（Go単体版 cli_reference.go・cli_lsp.go の移植）
// 🔐 Discordへ接続せず、トークンなどの秘密値は読みも表示もしない

#[derive(Clone, Debug)]
struct ReferenceEntry {
    name: String,
    kind: String,
    summary: String,
    example: String,
}

// 💡 宣言・文・CLIの説明（Go版・Python版 reference.py と同じ）
const REFERENCE_DECLARATIONS: &[(&str, &str, &str, &str)] = &[
    ("bot", "宣言", "Botの名前とintentなどを宣言します。", "bot \"pingbot\" {\n  intents guilds\n}"),
    ("command", "宣言", "スラッシュコマンドを宣言します。", "command ping {\n  description \"応答速度を確認します\"\n  reply \"pong\"\n}"),
    ("command_group", "宣言", "サブコマンドをまとめるグループを宣言します。", "command_group config {\n  command set {\n    description \"設定します\"\n  }\n}"),
    ("context_menu", "宣言", "ユーザー／メッセージ用コンテキストメニューを宣言します。", "context_menu user \"プロフィール\" {\n  reply \"こんにちは\"\n}"),
    ("prefix_command", "宣言", "プレフィックスコマンドを宣言します。", "prefix_command echo {\n  description \"そのまま返します\"\n}"),
    ("on", "宣言", "イベントハンドラを宣言します（例: on ready、on message）。", "on message {\n  reply \"こんにちは\"\n}"),
    ("store", "宣言", "保存する項目を宣言します（guild / member / global）。", "store member {\n  points: number default 0\n}"),
    ("schedule", "宣言", "定時実行を宣言します。", "schedule morning daily at \"09:00\" {\n  log \"おはようございます\"\n}"),
    ("reminder", "宣言", "あとで実行する処理を宣言します。", "reminder greet(name: string) {\n  log \"こんにちは\"\n}"),
    ("history", "宣言", "履歴を残す項目を宣言します。", "history games {\n  limit 100\n}"),
    ("modal", "宣言", "モーダル（入力フォーム）を宣言します。", "modal application {\n  title \"申請\"\n}"),
    ("fn", "宣言", "関数を宣言します。引数は10個までです。", "fn double(value: number) -> number {\n  return value * 2\n}"),
    ("import", "宣言", "同じフォルダ配下の .saba ファイルを取り込みます。", "import \"parts/commands.saba\""),
    ("extension", "宣言", "拡張機能の利用を宣言します。", "extension voice"),
];

const REFERENCE_STATEMENTS: &[(&str, &str, &str, &str)] = &[
    ("let", "文", "変数を宣言します。", "let total = 1 + 2"),
    ("if", "文", "条件で分岐します。else も使えます。", "if message.content contains \"おはよう\" {\n  reply \"おはようございます\"\n}"),
    ("else", "文", "if の条件に合わない場合の処理を書きます。", ""),
    ("for", "文", "リストなどを繰り返します。", "for item in items {\n  log item\n}"),
    ("while", "文", "条件が成り立つ間、繰り返します（上限あり）。", ""),
    ("break", "文", "繰り返しを抜けます。", ""),
    ("continue", "文", "次の繰り返しへ進みます。", ""),
    ("return", "文", "関数から値を返します。", "return value"),
    ("reply", "文", "コマンドやメッセージへ返信します。", "reply \"pong\""),
    ("send", "文", "チャンネルへメッセージを送ります。", "send channel \"お知らせ\""),
    ("log", "文", "ログへ出力します。", "log \"起動しました\""),
    ("stop", "文", "現在の処理を止めます。", "stop"),
    ("defer", "文", "応答を遅らせることをDiscordへ伝えます。", "defer"),
    ("followup", "文", "defer のあとに追加の応答を送ります。", ""),
    ("edit_message", "文", "送信済みメッセージを編集します。", ""),
    ("show_modal", "文", "モーダルを表示します。", ""),
    ("try", "文", "エラーを受け止める処理を書きます。catch と組み合わせます。", "try {\n  reply \"ok\"\n} catch error {\n  log error\n}"),
    ("catch", "文", "try で起きたエラーを受け止めます。", ""),
    ("finally", "文", "成功・失敗にかかわらず最後に実行します。", ""),
    ("throw", "文", "エラーを発生させます。", "throw \"失敗しました\""),
    ("remind", "文", "reminder の実行を予約します。", ""),
    ("description", "文", "コマンドの説明を書きます。", "description \"応答速度を確認します\""),
    ("option", "文", "コマンドのオプションを宣言します。", "option fruit: string required"),
    ("permission", "文", "実行者に必要な権限を宣言します。", "permission manage_guild"),
    ("bot_permission", "文", "Botに必要な権限を宣言します。", "bot_permission send_messages"),
    ("guild_only", "文", "サーバー内だけで使えるようにします。", "guild_only"),
    ("owner_only", "文", "Botオーナーだけが使えるようにします。", "owner_only"),
    ("ephemeral", "文", "本人だけに見える返信にします。", "reply ephemeral \"本人だけに見えます\""),
    ("silent", "文", "通知なしで送信します（メンションしても通知されません）。単文送信の後ろか、返信ブロックの中に書きます。", "send channel \"お知らせ\" silent"),
    ("embed", "文", "Embed（埋め込みメッセージ）を作ります。", ""),
    ("buttons", "文", "ボタンの並びを作ります。", ""),
    ("button", "文", "ボタンを1つ作ります。", ""),
    ("select", "文", "選択メニューを作ります。", ""),
    ("pages", "文", "ページ送りのメッセージを作ります。", ""),
    ("components", "文", "Components V2 のレイアウトを作ります。", ""),
];

const REFERENCE_CLI: &[(&str, &str, &str, &str)] = &[
    ("check", "CLI", "接続せずに構文と定義を検査します。", "saba check bot.saba"),
    ("new", "CLI", "新しいBotプロジェクトを作ります。", "saba new mybot"),
    ("test", "CLI", "偽Discordで動作確認します（接続しません）。", "saba test ."),
    ("doctor", "CLI", "接続せずに環境と設定を診断します（トークンは出しません）。", "saba doctor bot.saba"),
    ("run", "CLI", "Botを実行します。--dry-run は接続しません。", "saba run --dry-run bot.saba --command ping"),
    ("sync", "CLI", "コマンド登録だけを同期します。", "saba sync bot.saba"),
    ("compile", "CLI", "中間表現（IR）へコンパイルします。", "saba compile bot.saba --out bot.ir.json"),
    ("recompile", "CLI", "主要言語のプロジェクトへ再コンパイルします。", "saba recompile bot.saba --to go --out mybot-go"),
    ("import-store", "CLI", "既存JSON / CSV / SQLiteからstoreへ取り込みます。", "saba import-store bot.saba --from data.json"),
    ("reference", "CLI", "組み込み・宣言・文の名前を検索します。", "saba reference reply"),
    ("format", "CLI", ".saba ファイルを整形します（--check / --write）。", "saba format bot.saba --check"),
    ("lsp", "CLI", "エディタ向け言語サーバーを起動します（stdio）。", "saba lsp"),
    ("voice-sidecar", "CLI", "音声サイドカーを起動します（localhost限定）。各言語の実行系は音声操作をここへ委譲します。", "saba voice-sidecar"),
];

// 💡 生成コードの集合・辞書から名前を並べ替えて取り出す
fn sorted_py_names(value: &PyValue) -> Vec<String> {
    let mut names: Vec<String> = compiler_call(|| {
        compiler::py_iter(value)
            .into_iter()
            .map(compiler::py_str_of)
            .collect::<Vec<String>>()
    })
    .unwrap_or_default();
    names.sort();
    names
}

// 💡 全分類の目録を組み立てる
fn all_reference_entries() -> Vec<ReferenceEntry> {
    let mut entries: Vec<ReferenceEntry> = Vec::new();
    for table in [
        REFERENCE_DECLARATIONS,
        REFERENCE_STATEMENTS,
        REFERENCE_CLI,
    ] {
        for (name, kind, summary, example) in table {
            entries.push(ReferenceEntry {
                name: name.to_string(),
                kind: kind.to_string(),
                summary: summary.to_string(),
                example: example.to_string(),
            });
        }
    }
    for name in sorted_py_names(&compiler::catalog_builtin_names()) {
        entries.push(ReferenceEntry {
            example: format!("{}(...)", name),
            name,
            kind: "組み込み".to_string(),
            summary: "組み込み関数です。詳しい引数は日本語マニュアルと\
                      サンプル索引を見てください。"
                .to_string(),
        });
    }
    let event_intents = compiler::catalog_event_intents();
    for name in sorted_py_names(&event_intents) {
        let intent = compiler::py_str_of(compiler::py_dict_get(
            event_intents.clone(),
            compiler::py_str(&name),
            compiler::py_str(""),
        ));
        entries.push(ReferenceEntry {
            summary: format!(
                "on {} で受け取るイベントです。必要なintentは {} です。",
                name, intent
            ),
            example: format!("on {} {{\n}}", name),
            name,
            kind: "イベント".to_string(),
        });
    }
    entries.push(ReferenceEntry {
        name: "ready".to_string(),
        kind: "イベント".to_string(),
        summary: "Botが起動して接続できたときに呼ばれます。".to_string(),
        example: "on ready {\n  log \"ログインしました\"\n}".to_string(),
    });
    for name in sorted_py_names(&compiler::catalog_known_intents()) {
        let note = if matches!(
            name.as_str(),
            "message_content" | "guild_members" | "guild_presences"
        ) {
            "（特権intent。開発者ポータル側の有効化も必要です）"
        } else {
            ""
        };
        entries.push(ReferenceEntry {
            summary: format!(
                "bot宣言の intents に書く名前です{}。",
                note
            ),
            example: format!("intents {}", name),
            name,
            kind: "intent".to_string(),
        });
    }
    for name in sorted_py_names(&compiler::catalog_option_types()) {
        entries.push(ReferenceEntry {
            example: format!("option value: {}", name),
            name,
            kind: "オプション型".to_string(),
            summary: "コマンドオプションの型です。".to_string(),
        });
    }
    for name in sorted_py_names(&compiler::catalog_permissions()) {
        entries.push(ReferenceEntry {
            example: format!("permission {}", name),
            name,
            kind: "権限".to_string(),
            summary: "permission / bot_permission に書く権限名です。\
                      必要なものだけを付けてください。"
                .to_string(),
        });
    }
    let known: std::collections::HashSet<String> =
        entries.iter().map(|entry| entry.name.clone()).collect();
    for name in sorted_py_names(&compiler::catalog_reserved()) {
        if !known.contains(&name) {
            entries.push(ReferenceEntry {
                name,
                kind: "予約語".to_string(),
                summary: "SabaLangの予約語です。名前には使えません。"
                    .to_string(),
                example: String::new(),
            });
        }
    }
    entries
}

// 💡 名前・分類・説明に含まれる語で目録を絞る
fn search_reference(query: &str, kind: &str) -> Vec<ReferenceEntry> {
    let needle = query.trim().to_lowercase();
    let mut result: Vec<ReferenceEntry> = all_reference_entries()
        .into_iter()
        .filter(|entry| {
            if !kind.is_empty() && entry.kind != kind {
                return false;
            }
            needle.is_empty()
                || entry.name.to_lowercase().contains(&needle)
                || entry.kind.to_lowercase().contains(&needle)
                || entry.summary.to_lowercase().contains(&needle)
        })
        .collect();
    result.sort_by(|left, right| {
        let left_exact = left.name.to_lowercase() == needle;
        let right_exact = right.name.to_lowercase() == needle;
        right_exact
            .cmp(&left_exact)
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.name.cmp(&right.name))
    });
    result
}

// 💡 CLIとホバーで使う表示文を返す
fn format_reference_entry(entry: &ReferenceEntry) -> String {
    let mut lines = vec![
        format!("{}（{}）", entry.name, entry.kind),
        entry.summary.clone(),
    ];
    if !entry.example.is_empty() {
        lines.push("例:".to_string());
        for line in entry.example.split('\n') {
            lines.push(format!("  {}", line));
        }
    }
    lines.join("\n")
}

// 💡 分類と件数を分類名順で返す
fn reference_kinds() -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for entry in all_reference_entries() {
        if let Some(pair) =
            counts.iter_mut().find(|(kind, _)| *kind == entry.kind)
        {
            pair.1 += 1;
        } else {
            counts.push((entry.kind, 1));
        }
    }
    counts.sort_by(|left, right| left.0.cmp(&right.0));
    counts
}

// 📌 reference サブコマンド
fn cli_reference(args: &[String]) -> i32 {
    run_reference(args, &mut io::stdout(), &mut io::stderr())
}

// 💡 reference の実行本体（表示と終了コードはGo版と同じ）
fn run_reference(
    args: &[String],
    stdout: &mut dyn io::Write,
    stderr: &mut dyn io::Write,
) -> i32 {
    let mut query = String::new();
    let mut query_set = false;
    let mut kind = String::new();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--kind" {
            if index + 1 >= args.len() {
                let _ = writeln!(
                    stderr,
                    "エラー: --kind には値が必要です。"
                );
                return 2;
            }
            kind = args[index + 1].clone();
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--kind=") {
            kind = value.to_string();
            index += 1;
        } else if !arg.starts_with('-') && !query_set {
            query = arg.clone();
            query_set = true;
            index += 1;
        } else {
            let _ = writeln!(
                stderr,
                "エラー: 知らない引数です: {}",
                arg
            );
            return 2;
        }
    }
    if query.is_empty() && kind.is_empty() {
        let _ = writeln!(stdout, "分類（--kind で絞れます）:");
        for (name, count) in reference_kinds() {
            let _ = writeln!(stdout, "  {}: {} 件", name, count);
        }
        let _ = writeln!(
            stdout,
            "例: saba reference reply / saba reference --kind 組み込み"
        );
        return 0;
    }
    let kinds: Vec<String> = reference_kinds()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    if !kind.is_empty() && !kinds.iter().any(|name| name == &kind) {
        let candidates: Vec<&str> =
            kinds.iter().map(|name| name.as_str()).collect();
        let _ = writeln!(
            stderr,
            "知らない分類 {} です。{}使える分類は {} です。",
            kind,
            suggestion_suffix(&kind, &candidates),
            kinds.join("、")
        );
        return 1;
    }
    let entries = search_reference(&query, &kind);
    if entries.is_empty() {
        let names: Vec<String> = all_reference_entries()
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        let candidates: Vec<&str> =
            names.iter().map(|name| name.as_str()).collect();
        let _ = writeln!(
            stderr,
            "「{}」に合う項目が見つかりませんでした。{}saba reference \
             だけを実行すると分類の一覧が出ます。",
            query,
            suggestion_suffix(&query, &candidates)
        );
        return 1;
    }
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            let _ = writeln!(stdout);
        }
        let _ = writeln!(stdout, "{}", format_reference_entry(entry));
    }
    0
}

// 📌 言語サーバー（lsp）

// 💡 コンパイラ呼び出しの構造化エラー（文面と行番号）
fn compiler_call_detailed<T, F: FnOnce() -> T>(
    body: F,
) -> Result<T, (String, Option<i64>)> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(value) => Ok(value),
        Err(payload) => {
            let wrapped = payload
                .downcast_ref::<compiler::PyPanic>()
                .map(|panic| &panic.0);
            if let Some(value) =
                wrapped.or_else(|| payload.downcast_ref::<PyValue>())
            {
                if let PyValue::SabaError(error) = value {
                    let error = error.borrow();
                    let line = match &error.line {
                        PyValue::Int(number) => Some(*number),
                        PyValue::Float(number) => {
                            Some(*number as i64)
                        }
                        _ => None,
                    };
                    return Err((error.message.clone(), line));
                }
            }
            Err((format_panic(payload), None))
        }
    }
}

// 💡 Python str.splitlines 相当の行分割
fn split_lines_py(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let normalized =
        text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<String> =
        normalized.split('\n').map(|line| line.to_string()).collect();
    if lines.last().map(|line| line.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    lines
}

// 💡 検査だけを行い、警告の一覧を返す（表示はしない）
fn check_program_silent(
    program: &PyValue,
) -> Result<Vec<String>, (String, Option<i64>)> {
    let target = program.clone();
    let result = compiler_call_detailed(|| {
        compiler::fn_checker_check_program(
            compiler::py_nil(),
            &[target],
            &compiler::py_nil(),
        )
    })?;
    Ok(compiler::py_iter(&node_field(&result, "warnings"))
        .into_iter()
        .map(compiler::py_str_of)
        .collect())
}

// 💡 LSP診断の範囲を作る
fn lsp_range(
    start_line: i64,
    start_char: i64,
    end_line: i64,
    end_char: i64,
) -> JVal {
    JVal::obj(vec![
        (
            "start",
            JVal::obj(vec![
                ("line", JVal::int(start_line)),
                ("character", JVal::int(start_char)),
            ]),
        ),
        (
            "end",
            JVal::obj(vec![
                ("line", JVal::int(end_line)),
                ("character", JVal::int(end_char)),
            ]),
        ),
    ])
}

// 💡 構文と定義の検査結果をLSPの診断へ変える
fn lsp_diagnostics(source: &str, filename: &str) -> Vec<JVal> {
    let mut lines = split_lines_py(source);
    if lines.is_empty() {
        lines.push(String::new());
    }
    let source_owned = source.to_string();
    let filename_owned = filename.to_string();
    let parsed = compiler_call_detailed(|| {
        compiler::fn_parser_parse_source(
            compiler::py_nil(),
            &[
                compiler::py_str(&source_owned),
                compiler::py_str(&filename_owned),
            ],
            &compiler::py_nil(),
        )
    });
    let mut warnings: Vec<String> = Vec::new();
    let mut failure: Option<(String, Option<i64>)> = None;
    match parsed {
        Ok(program) => {
            set_node_field(
                &program,
                "filename",
                compiler::py_str(filename),
            );
            match check_program_silent(&program) {
                Ok(found) => warnings = found,
                Err(error) => failure = Some(error),
            }
        }
        Err(error) => failure = Some(error),
    }
    if let Some((message, line_number)) = failure {
        let mut line = line_number.map(|number| number - 1).unwrap_or(0);
        if line < 0 {
            line = 0;
        }
        let text = lines
            .get(line as usize)
            .map(|line| line.as_str())
            .unwrap_or("");
        let end = (text.chars().count() as i64).max(1);
        return vec![JVal::obj(vec![
            ("range", lsp_range(line, 0, line, end)),
            ("severity", JVal::int(1)),
            ("source", JVal::text("sabalang")),
            ("message", JVal::Str(message)),
        ])];
    }
    warnings
        .into_iter()
        .map(|warning| {
            JVal::obj(vec![
                ("range", lsp_range(0, 0, 0, 1)),
                ("severity", JVal::int(2)),
                ("source", JVal::text("sabalang")),
                ("message", JVal::Str(warning)),
            ])
        })
        .collect()
}

// 💡 入力中の語に合う補完候補を返す
fn lsp_completion_items(prefix: &str) -> Vec<JVal> {
    let mut items = Vec::new();
    for entry in search_reference(prefix, "") {
        if !prefix.is_empty()
            && !entry
                .name
                .to_lowercase()
                .starts_with(&prefix.to_lowercase())
        {
            continue;
        }
        let kind = match entry.kind.as_str() {
            "宣言" => 7,
            "文" => 14,
            "組み込み" => 3,
            "イベント" => 23,
            "intent" => 20,
            "オプション型" => 25,
            "権限" => 20,
            "予約語" => 14,
            "CLI" => 14,
            _ => 1,
        };
        items.push(JVal::obj(vec![
            ("label", JVal::Str(entry.name.clone())),
            ("kind", JVal::int(kind)),
            ("detail", JVal::Str(entry.kind.clone())),
            (
                "documentation",
                JVal::obj(vec![
                    ("kind", JVal::text("markdown")),
                    (
                        "value",
                        JVal::Str(format_reference_entry(&entry)),
                    ),
                ]),
            ),
        ]));
        if items.len() >= 200 {
            break;
        }
    }
    items
}

// 💡 語に合う説明を返す（無ければNull）
fn lsp_hover(word: &str) -> JVal {
    for entry in all_reference_entries() {
        if entry.name == word {
            return JVal::obj(vec![(
                "contents",
                JVal::obj(vec![
                    ("kind", JVal::text("markdown")),
                    (
                        "value",
                        JVal::Str(format_reference_entry(&entry)),
                    ),
                ]),
            )]);
        }
    }
    JVal::Null
}

// 💡 宣言行の照合（Go版の正規表現と同じ範囲）
// 💡 戻り値は (宣言種別, 名前, 宣言開始文字位置, 名前終了文字位置)
fn lsp_match_declaration(
    line: &str,
) -> Option<(String, String, usize, usize)> {
    const KINDS: &[&str] = &[
        "bot",
        "command_group",
        "command",
        "context_menu",
        "prefix_command",
        "on",
        "store",
        "schedule",
        "reminder",
        "history",
        "modal",
        "fn",
    ];
    let chars: Vec<char> = line.chars().collect();
    let mut start = 0;
    while start < chars.len() && chars[start].is_whitespace() {
        start += 1;
    }
    let rest: String = chars[start..].iter().collect();
    for kind in KINDS {
        if !rest.starts_with(kind) {
            continue;
        }
        let after = &rest[kind.len()..];
        // 💡 宣言種別の直後は空白が必須
        if !after.starts_with(|ch: char| ch.is_whitespace()) {
            continue;
        }
        let after_trimmed = after.trim_start();
        let quoted = after_trimmed.starts_with('"');
        let name_source = if quoted {
            &after_trimmed[1..]
        } else {
            after_trimmed
        };
        // 💡 名前は英数字・_・-・空白。末尾は { か行末（引用符ありは " の後）
        let mut name_end = 0usize;
        for (index, ch) in name_source.char_indices() {
            if ch.is_ascii_alphanumeric()
                || ch == '_'
                || ch == '-'
                || ch == ' '
            {
                name_end = index + ch.len_utf8();
            } else {
                break;
            }
        }
        if name_end == 0 {
            continue;
        }
        // 💡 最短一致: 名前を短くしながら末尾条件に合う位置を探す
        let mut candidate_end = 1usize;
        let mut found: Option<usize> = None;
        while candidate_end <= name_end {
            if !name_source.is_char_boundary(candidate_end) {
                candidate_end += 1;
                continue;
            }
            let tail = &name_source[candidate_end..];
            let tail = if quoted {
                match tail.strip_prefix('"') {
                    Some(rest) => rest,
                    None => {
                        candidate_end += 1;
                        continue;
                    }
                }
            } else {
                tail
            };
            let tail_trimmed = tail.trim_start();
            if tail_trimmed.is_empty()
                || tail_trimmed.starts_with('{')
            {
                found = Some(candidate_end);
                break;
            }
            candidate_end += 1;
        }
        let name_byte_end = match found {
            Some(end) => end,
            None => continue,
        };
        let name = name_source[..name_byte_end].trim().to_string();
        let name_start_chars = start
            + kind.chars().count()
            + (after.len() - after_trimmed.len())
            + if quoted { 1 } else { 0 };
        let name_end_chars =
            name_start_chars + name_source[..name_byte_end].chars().count();
        return Some((kind.to_string(), name, start, name_end_chars));
    }
    None
}

// 💡 宣言の一覧を返す
fn lsp_document_symbols(source: &str) -> Vec<JVal> {
    let mut symbols = Vec::new();
    for (index, line) in split_lines_py(source).iter().enumerate() {
        let (kind, name, decl_start, name_end) =
            match lsp_match_declaration(line) {
                Some(found) => found,
                None => continue,
            };
        let label = if name.is_empty() {
            kind
        } else {
            format!("{} {}", kind, name)
        };
        symbols.push(JVal::obj(vec![
            ("name", JVal::Str(label)),
            ("kind", JVal::int(5)),
            (
                "range",
                lsp_range(
                    index as i64,
                    0,
                    index as i64,
                    line.chars().count() as i64,
                ),
            ),
            (
                "selectionRange",
                lsp_range(
                    index as i64,
                    decl_start as i64,
                    index as i64,
                    name_end as i64,
                ),
            ),
        ]));
    }
    symbols
}

// 💡 URIからファイル名を作る（file: のみ復号する）
fn filename_from_uri(uri: &str) -> String {
    let rest = match uri.strip_prefix("file:") {
        Some(rest) => rest,
        None => return uri.to_string(),
    };
    // 💡 file://host/path は path 部分だけ使う（Goのurl.Parseと同じ）
    let path = if let Some(after) = rest.strip_prefix("//") {
        match after.find('/') {
            Some(pos) => &after[pos..],
            None => "",
        }
    } else {
        rest
    };
    percent_decode(path)
}

// 💡 %XX を復号する（不正な並びはそのまま）
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && (bytes[index + 1] as char).is_ascii_hexdigit()
            && (bytes[index + 2] as char).is_ascii_hexdigit()
        {
            let hex = &text[index + 1..index + 3];
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

// 📌 stdioでJSON-RPCを受け付ける最小の言語サーバー
struct LanguageServer<R: io::BufRead, W: io::Write> {
    reader: R,
    writer: W,
    documents: HashMap<String, String>,
    shutdown: bool,
}

impl<R: io::BufRead, W: io::Write> LanguageServer<R, W> {
    // 💡 1件送る
    fn send(&mut self, payload: &JVal) {
        // 💡 数値は正準表記（診断の位置等は整数のまま）
        let body = payload.to_canonical_compact();
        let _ = write!(
            self.writer,
            "Content-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = self.writer.flush();
    }

    // 💡 1件読む（終わりならNone）
    fn read_message(&mut self) -> Option<JVal> {
        let mut length: Option<usize> = None;
        loop {
            let mut line = String::new();
            match self.reader.read_line(&mut line) {
                Ok(0) => return None,
                Ok(_) => {}
                Err(_) => {
                    if line.is_empty() {
                        return None;
                    }
                }
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                break;
            }
            if trimmed
                .to_lowercase()
                .starts_with("content-length:")
            {
                let value = trimmed
                    .splitn(2, ':')
                    .nth(1)
                    .unwrap_or("")
                    .trim();
                length = value.parse::<usize>().ok();
                if length.is_none() {
                    return None;
                }
            }
        }
        let length = length?;
        let mut body = vec![0u8; length];
        self.reader.read_exact(&mut body).ok()?;
        let text = String::from_utf8(body).ok()?;
        JParser::parse(&text).ok()
    }

    // 💡 診断を通知する
    fn publish(&mut self, uri: &str) {
        let source =
            self.documents.get(uri).cloned().unwrap_or_default();
        let diagnostics =
            lsp_diagnostics(&source, &filename_from_uri(uri));
        self.send(&JVal::obj(vec![
            ("jsonrpc", JVal::text("2.0")),
            (
                "method",
                JVal::text("textDocument/publishDiagnostics"),
            ),
            (
                "params",
                JVal::obj(vec![
                    ("uri", JVal::Str(uri.to_string())),
                    ("diagnostics", JVal::List(diagnostics)),
                ]),
            ),
        ]));
    }

    // 💡 位置の語を取り出す
    fn word_at(&self, uri: &str, position: &JVal) -> String {
        let source =
            self.documents.get(uri).map(|text| text.as_str()).unwrap_or("");
        let lines = split_lines_py(source);
        let mut line_no = position
            .get("line")
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0) as i64;
        if line_no < 0 {
            line_no += lines.len() as i64;
        }
        if line_no < 0 || line_no as usize >= lines.len() {
            return String::new();
        }
        let line = &lines[line_no as usize];
        let chars: Vec<char> = line.chars().collect();
        let mut character = position
            .get("character")
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0) as i64;
        if character > chars.len() as i64 {
            character = chars.len() as i64;
        }
        let mut index = 0;
        while index < chars.len() {
            if chars[index].is_ascii_alphabetic() || chars[index] == '_'
            {
                let start = index;
                while index < chars.len()
                    && (chars[index].is_ascii_alphanumeric()
                        || chars[index] == '_')
                {
                    index += 1;
                }
                if (start as i64) <= character
                    && character <= index as i64
                {
                    return chars[start..index].iter().collect();
                }
            } else {
                index += 1;
            }
        }
        String::new()
    }

    // 💡 要求を処理する。終了ならfalseを返す
    fn handle(&mut self, message: &JVal) -> bool {
        let method = message
            .get("method")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_string();
        let params = message
            .get("params")
            .cloned()
            .unwrap_or(JVal::Object(Vec::new()));
        let request_id = message.get("id").cloned();
        let has_id = matches!(&request_id, Some(id) if *id != JVal::Null);
        let reply = |server: &mut Self, result: JVal| {
            if has_id {
                server.send(&JVal::obj(vec![
                    ("jsonrpc", JVal::text("2.0")),
                    (
                        "id",
                        request_id.clone().unwrap_or(JVal::Null),
                    ),
                    ("result", result),
                ]));
            }
        };
        let document_uri = |params: &JVal| -> String {
            params
                .get("textDocument")
                .and_then(|doc| doc.get("uri"))
                .and_then(|uri| uri.as_str())
                .unwrap_or("")
                .to_string()
        };
        match method.as_str() {
            "initialize" => {
                reply(
                    self,
                    JVal::obj(vec![
                        (
                            "capabilities",
                            JVal::obj(vec![
                                ("textDocumentSync", JVal::int(1)),
                                (
                                    "completionProvider",
                                    JVal::obj(vec![(
                                        "triggerCharacters",
                                        JVal::List(vec![
                                            JVal::text("."),
                                            JVal::text(" "),
                                        ]),
                                    )]),
                                ),
                                ("hoverProvider", JVal::Bool(true)),
                                (
                                    "documentFormattingProvider",
                                    JVal::Bool(true),
                                ),
                                (
                                    "documentSymbolProvider",
                                    JVal::Bool(true),
                                ),
                            ]),
                        ),
                        (
                            "serverInfo",
                            JVal::obj(vec![
                                ("name", JVal::text("sabalang-lsp")),
                                (
                                    "version",
                                    JVal::text(SABA_VERSION),
                                ),
                            ]),
                        ),
                    ]),
                );
            }
            "initialized" | "$/cancelRequest" => {}
            "shutdown" => {
                self.shutdown = true;
                reply(self, JVal::Null);
            }
            "exit" => return false,
            "textDocument/didOpen" => {
                let uri = document_uri(&params);
                let text = params
                    .get("textDocument")
                    .and_then(|doc| doc.get("text"))
                    .and_then(|text| text.as_str())
                    .unwrap_or("")
                    .to_string();
                self.documents.insert(uri.clone(), text);
                self.publish(&uri);
            }
            "textDocument/didChange" => {
                let uri = document_uri(&params);
                if let Some(JVal::List(changes)) =
                    params.get("contentChanges")
                {
                    if let Some(last) = changes.last() {
                        let text = last
                            .get("text")
                            .and_then(|text| text.as_str())
                            .unwrap_or("")
                            .to_string();
                        self.documents.insert(uri.clone(), text);
                    }
                }
                self.publish(&uri);
            }
            "textDocument/didSave" => {
                let uri = document_uri(&params);
                if let Some(text) =
                    params.get("text").and_then(|text| text.as_str())
                {
                    self.documents
                        .insert(uri.clone(), text.to_string());
                }
                self.publish(&uri);
            }
            "textDocument/didClose" => {
                let uri = document_uri(&params);
                self.documents.remove(&uri);
                self.send(&JVal::obj(vec![
                    ("jsonrpc", JVal::text("2.0")),
                    (
                        "method",
                        JVal::text(
                            "textDocument/publishDiagnostics",
                        ),
                    ),
                    (
                        "params",
                        JVal::obj(vec![
                            ("uri", JVal::Str(uri)),
                            ("diagnostics", JVal::List(Vec::new())),
                        ]),
                    ),
                ]));
            }
            "textDocument/completion" => {
                let uri = document_uri(&params);
                let position = params
                    .get("position")
                    .cloned()
                    .unwrap_or(JVal::Object(Vec::new()));
                let word = self.word_at(&uri, &position);
                reply(
                    self,
                    JVal::obj(vec![
                        ("isIncomplete", JVal::Bool(false)),
                        (
                            "items",
                            JVal::List(lsp_completion_items(&word)),
                        ),
                    ]),
                );
            }
            "textDocument/hover" => {
                let uri = document_uri(&params);
                let position = params
                    .get("position")
                    .cloned()
                    .unwrap_or(JVal::Object(Vec::new()));
                let word = self.word_at(&uri, &position);
                let result = lsp_hover(&word);
                reply(self, result);
            }
            "textDocument/formatting" => {
                let uri = document_uri(&params);
                let source = self
                    .documents
                    .get(&uri)
                    .cloned()
                    .unwrap_or_default();
                let mut tab_size: i64 = 2;
                if let Some(value) = params
                    .get("options")
                    .and_then(|options| options.get("tabSize"))
                {
                    if let JVal::Num(text) = value {
                        if let Ok(parsed) = text.parse::<i64>() {
                            tab_size = parsed;
                        }
                    }
                }
                let formatted =
                    format_source(&source, tab_size.max(1))
                        .unwrap_or_else(|_| source.clone());
                if formatted == source {
                    reply(self, JVal::List(Vec::new()));
                } else {
                    let lines = split_lines_py(&source);
                    let end_character = lines
                        .last()
                        .map(|line| line.chars().count() as i64)
                        .unwrap_or(0);
                    reply(
                        self,
                        JVal::List(vec![JVal::obj(vec![
                            (
                                "range",
                                lsp_range(
                                    0,
                                    0,
                                    lines.len() as i64,
                                    end_character,
                                ),
                            ),
                            ("newText", JVal::Str(formatted)),
                        ])]),
                    );
                }
            }
            "textDocument/documentSymbol" => {
                let uri = document_uri(&params);
                let source = self
                    .documents
                    .get(&uri)
                    .cloned()
                    .unwrap_or_default();
                reply(
                    self,
                    JVal::List(lsp_document_symbols(&source)),
                );
            }
            _ => {
                if has_id {
                    self.send(&JVal::obj(vec![
                        ("jsonrpc", JVal::text("2.0")),
                        (
                            "id",
                            request_id.unwrap_or(JVal::Null),
                        ),
                        (
                            "error",
                            JVal::obj(vec![
                                ("code", JVal::int(-32601)),
                                (
                                    "message",
                                    JVal::Str(format!(
                                        "未対応の要求です: {}",
                                        method
                                    )),
                                ),
                            ]),
                        ),
                    ]));
                }
            }
        }
        true
    }

    // 💡 実行する
    fn run(&mut self) -> i32 {
        loop {
            match self.read_message() {
                None => return if self.shutdown { 0 } else { 1 },
                Some(message) => {
                    if !self.handle(&message) {
                        return if self.shutdown { 0 } else { 1 };
                    }
                }
            }
        }
    }
}

// 📌 lsp サブコマンド
fn cli_lsp(args: &[String]) -> i32 {
    if !args.is_empty() {
        eprintln!("使い方: saba lsp");
        return 2;
    }
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut server = LanguageServer {
        reader: io::BufReader::new(stdin.lock()),
        writer: io::BufWriter::new(stdout.lock()),
        documents: HashMap::new(),
        shutdown: false,
    };
    let code = server.run();
    let _ = io::Write::flush(&mut server.writer);
    code
}

#[cfg(test)]
mod reference_lsp_tests {
    use super::*;

    // 🧪 目録の初期化（スレッドごとに必要）
    fn init() {
        compiler::py_init_all();
    }

    #[test]
    fn reference_kinds_and_search() {
        init();
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        assert_eq!(run_reference(&[], &mut out, &mut err), 0);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("分類（--kind で絞れます）:"));
        assert!(text.contains("組み込み:"));
        let mut out: Vec<u8> = Vec::new();
        assert_eq!(
            run_reference(
                &["reply".to_string()],
                &mut out,
                &mut err
            ),
            0
        );
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("reply（文）"));
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        assert_eq!(
            run_reference(
                &["--kind".to_string(), "存在しない".to_string()],
                &mut out,
                &mut err
            ),
            1
        );
        assert!(String::from_utf8(err)
            .unwrap()
            .contains("知らない分類"));
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        assert_eq!(
            run_reference(
                &["zzzz_no_such_name".to_string()],
                &mut out,
                &mut err
            ),
            1
        );
        assert!(String::from_utf8(err)
            .unwrap()
            .contains("見つかりませんでした"));
    }

    #[test]
    fn lsp_protocol_round_trip() {
        init();
        let mut input = String::new();
        for message in [
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}",
            "{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{\"textDocument\":{\"uri\":\"file:///tmp/bot.saba\",\"text\":\"bot \\\"x\\\" {\\n  intents guilds\\n}\\ncommand ping {\\n  description \\\"d\\\"\\n  reply \\\"pong\\\"\\n}\\n\"}}}",
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/documentSymbol\",\"params\":{\"textDocument\":{\"uri\":\"file:///tmp/bot.saba\"}}}",
            "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"unknown/method\",\"params\":{}}",
            "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"shutdown\"}",
            "{\"jsonrpc\":\"2.0\",\"method\":\"exit\"}",
        ] {
            input.push_str(&format!(
                "Content-Length: {}\r\n\r\n{}",
                message.len(),
                message
            ));
        }
        let mut server = LanguageServer {
            reader: io::Cursor::new(input.into_bytes()),
            writer: Vec::new(),
            documents: HashMap::new(),
            shutdown: false,
        };
        assert_eq!(server.run(), 0);
        let output = String::from_utf8(server.writer).unwrap();
        assert!(output.contains("sabalang-lsp"));
        assert!(output.contains("publishDiagnostics"));
        assert!(output.contains("command ping"));
        assert!(output.contains("-32601"));
    }

    #[test]
    fn lsp_exit_without_shutdown_is_one() {
        init();
        let message =
            "{\"jsonrpc\":\"2.0\",\"method\":\"exit\"}";
        let input = format!(
            "Content-Length: {}\r\n\r\n{}",
            message.len(),
            message
        );
        let mut server = LanguageServer {
            reader: io::Cursor::new(input.into_bytes()),
            writer: Vec::new(),
            documents: HashMap::new(),
            shutdown: false,
        };
        assert_eq!(server.run(), 1);
    }
}
