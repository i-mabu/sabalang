// 📌 import-store サブコマンド（Go単体版 cli_import_store.go の移植）
// 💡 既存JSON / CSV / SQLiteからstoreへ取り込む。値は表示しない
// 🔐 移行元SQLiteは読み取り専用パーサで読み、実DBを壊さない
// 🔐 shared の項目は共有storeへ入れ、保存先が無ければ止める

const MAX_IMPORT_ROWS: usize = 100_000;
const MAX_STORE_STRING_LENGTH: usize = 4000;
const MAX_STORE_DICT_ENTRIES: usize = 1000;
const MAX_STORE_DICT_DEPTH: usize = 8;
const MAX_STORE_DICT_TEXT: usize = 65536;

// 💡 取り込み値（JSON値か、SQLiteのblob）
#[derive(Clone, Debug)]
enum ImportValue {
    Json(JVal),
    Blob(Vec<u8>),
}

impl ImportValue {
    // 💡 Pythonのstr()相当
    fn py_str(&self) -> String {
        match self {
            ImportValue::Json(value) => value.py_str(),
            ImportValue::Blob(bytes) => {
                SqliteValue::Blob(bytes.clone()).py_str()
            }
        }
    }

    // 💡 文字列かどうか
    fn as_str(&self) -> Option<&str> {
        match self {
            ImportValue::Json(JVal::Str(text)) => Some(text),
            _ => None,
        }
    }

    // 💡 保存用JSON文字列（Python json.dumpsと同じ区切り）
    fn json_text(&self) -> String {
        match self {
            ImportValue::Json(value) => value.to_canonical_py_text(),
            ImportValue::Blob(_) => {
                JVal::Str(self.py_str()).to_canonical_py_text()
            }
        }
    }
}

// 💡 移行元の1行
struct ImportRow {
    scope: String,
    scope_id: String,
    field: String,
    value: ImportValue,
}

// 💡 取り込み結果の件数（値は含めない）
struct ImportReport {
    total: usize,
    imported: usize,
    skipped_existing: usize,
    fields: Vec<(String, usize)>,
}

// 💡 import-store の引数
#[derive(Default)]
struct ImportStoreOptions {
    file: String,
    source: String,
    store: String,
    shared_store: String,
    table: String,
    scope: String,
    field: String,
    id_column: String,
    value_column: String,
    overwrite: bool,
    dry_run: bool,
    source_set: bool,
}

// 💡 移行元ファイルの形に合わせて行を読む
fn load_import_rows(
    opts: &ImportStoreOptions,
) -> Result<Vec<ImportRow>, String> {
    let path = &opts.source;
    match fs::metadata(path) {
        Ok(info) if !info.is_dir() => {}
        _ => return Err(format!("移行元 {} がありません。", path)),
    }
    let ext = Path::new(path)
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let rows = match ext.as_str() {
        "json" => import_rows_from_json(path)?,
        "csv" => import_rows_from_csv(path, opts)?,
        "db" | "sqlite" | "sqlite3" => {
            import_rows_from_sqlite(path, opts)?
        }
        _ => {
            return Err(
                "移行元は .json / .csv / .db / .sqlite / .sqlite3 \
                 のどれかにしてください。"
                    .to_string(),
            )
        }
    };
    if rows.len() > MAX_IMPORT_ROWS {
        return Err(format!("移行元は{}件までです。", MAX_IMPORT_ROWS));
    }
    Ok(rows)
}

// 💡 JSONの移行元を読む（2つの形に対応）
fn import_rows_from_json(
    path: &str,
) -> Result<Vec<ImportRow>, String> {
    let shape_error = "JSON の移行元は、scope / scope_id / field / \
                       value を持つレコードのリストか、\
                       {\"member\": {\"ID\": {\"points\": 10}}} \
                       の形にしてください。"
        .to_string();
    let read_error =
        format!("移行元 {} を JSON として読めませんでした。", path);
    let raw = fs::read(path).map_err(|_| read_error.clone())?;
    let text = String::from_utf8(raw).map_err(|_| read_error.clone())?;
    let text = text.trim_start_matches('\u{feff}');
    let data = JParser::parse(text).map_err(|_| read_error)?;
    let mut rows = Vec::new();
    match &data {
        JVal::List(items) => {
            for item in items {
                if !matches!(item, JVal::Object(_)) {
                    return Err(shape_error);
                }
                let get = |key: &str| {
                    item.get(key).cloned().unwrap_or(JVal::Null)
                };
                rows.push(ImportRow {
                    scope: get("scope").py_str(),
                    scope_id: get("scope_id").py_str(),
                    field: get("field").py_str(),
                    value: ImportValue::Json(get("value")),
                });
            }
            Ok(rows)
        }
        JVal::Object(scopes) => {
            for (scope, by_id) in scopes {
                let by_id = match by_id {
                    JVal::Object(pairs) => pairs,
                    _ => return Err(shape_error),
                };
                for (scope_id, fields) in by_id {
                    let fields = match fields {
                        JVal::Object(pairs) => pairs,
                        _ => {
                            return Err(
                                "JSON の移行元の項目部分は辞書に\
                                 してください。"
                                    .to_string(),
                            )
                        }
                    };
                    for (field, value) in fields {
                        rows.push(ImportRow {
                            scope: scope.clone(),
                            scope_id: scope_id.clone(),
                            field: field.clone(),
                            value: ImportValue::Json(value.clone()),
                        });
                    }
                }
            }
            Ok(rows)
        }
        _ => Err("JSON の移行元の形が正しくありません。".to_string()),
    }
}

// 💡 CSVを読む（引用符・埋め込み改行・二重引用符対応）
fn parse_csv(text: &str) -> Result<Vec<Vec<String>>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut field_started = false;
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if in_quotes {
            if ch == '"' {
                if chars.get(index + 1) == Some(&'"') {
                    field.push('"');
                    index += 2;
                    continue;
                }
                in_quotes = false;
                index += 1;
                continue;
            }
            field.push(ch);
            index += 1;
            continue;
        }
        match ch {
            '"' if !field_started => {
                in_quotes = true;
                field_started = true;
                index += 1;
            }
            ',' => {
                record.push(std::mem::take(&mut field));
                field_started = false;
                index += 1;
            }
            '\r' => {
                index += 1;
            }
            '\n' => {
                if field_started || !record.is_empty() {
                    record.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut record));
                } else {
                    // 💡 空行は空レコードとして残し、後で飛ばす
                    records.push(Vec::new());
                }
                field_started = false;
                index += 1;
            }
            _ => {
                field.push(ch);
                field_started = true;
                index += 1;
            }
        }
    }
    if in_quotes {
        return Err("CSVの引用符が閉じていません".to_string());
    }
    if field_started || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    Ok(records)
}

// 💡 CSVの移行元を読む（標準の列か、既存表の列指定）
fn import_rows_from_csv(
    path: &str,
    opts: &ImportStoreOptions,
) -> Result<Vec<ImportRow>, String> {
    let read_error = format!("移行元 {} を読めませんでした。", path);
    let raw = fs::read(path).map_err(|_| read_error.clone())?;
    let text =
        String::from_utf8(raw).map_err(|_| read_error.clone())?;
    let text = text.trim_start_matches('\u{feff}');
    let records = parse_csv(text).map_err(|_| read_error)?;
    let kept: Vec<&Vec<String>> =
        records.iter().filter(|record| !record.is_empty()).collect();
    if kept.is_empty() {
        return Err("CSV の移行元にヘッダー行がありません。".to_string());
    }
    let header = kept[0];
    let body = &kept[1..];
    let column_index = |name: &str| -> Option<usize> {
        // 💡 同名の列が重なった場合は後ろが勝つ
        header.iter().rposition(|column| column == name)
    };
    let cell = |record: &Vec<String>, index: Option<usize>| {
        index
            .and_then(|pos| record.get(pos))
            .map(|text| ImportValue::Json(JVal::Str(text.clone())))
            .unwrap_or(ImportValue::Json(JVal::Null))
    };
    let cell_text = |record: &Vec<String>, index: Option<usize>| {
        index
            .and_then(|pos| record.get(pos))
            .cloned()
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    if !opts.scope.is_empty() && !opts.field.is_empty() {
        let id_column = if opts.id_column.is_empty() {
            "id"
        } else {
            &opts.id_column
        };
        let value_column = if opts.value_column.is_empty() {
            &opts.field
        } else {
            &opts.value_column
        };
        for column in [id_column, value_column] {
            if column_index(column).is_none() {
                return Err(format!(
                    "CSV に列 {} がありません。ある列: {}",
                    column,
                    header.join(", ")
                ));
            }
        }
        for record in body {
            rows.push(ImportRow {
                scope: opts.scope.clone(),
                scope_id: cell_text(record, column_index(id_column)),
                field: opts.field.clone(),
                value: cell(record, column_index(value_column)),
            });
        }
        return Ok(rows);
    }
    for column in ["scope", "scope_id", "field", "value"] {
        if column_index(column).is_none() {
            return Err(
                "CSV の移行元には scope,scope_id,field,value の列が\
                 必要です。既存表の形なら --scope と --field と \
                 --id-column / --value-column で指定してください。"
                    .to_string(),
            );
        }
    }
    for record in body {
        rows.push(ImportRow {
            scope: cell_text(record, column_index("scope")),
            scope_id: cell_text(record, column_index("scope_id")),
            field: cell_text(record, column_index("field")),
            value: cell(record, column_index("value")),
        });
    }
    Ok(rows)
}

// 💡 SQLiteの値を取り込み値へ変える
fn sqlite_to_import(value: &SqliteValue) -> ImportValue {
    match value {
        SqliteValue::Null => ImportValue::Json(JVal::Null),
        SqliteValue::Int(number) => {
            ImportValue::Json(JVal::int(*number))
        }
        SqliteValue::Float(number) => {
            ImportValue::Json(JVal::float(*number))
        }
        SqliteValue::Text(text) => {
            ImportValue::Json(JVal::Str(text.clone()))
        }
        SqliteValue::Blob(bytes) => ImportValue::Blob(bytes.clone()),
    }
}

// 💡 SQLiteの移行元を読む（読み取り専用パーサ）
fn import_rows_from_sqlite(
    path: &str,
    opts: &ImportStoreOptions,
) -> Result<Vec<ImportRow>, String> {
    sqlite_check_sidecars(path).map_err(|_| {
        format!("移行元 {} の読み取りに失敗しました。", path)
    })?;
    let raw = fs::read(path).map_err(|_| {
        format!("移行元 {} を SQLite として開けませんでした。", path)
    })?;
    if raw.is_empty() {
        // 💡 空DBには表が無い
        if opts.table.is_empty()
            || opts.scope.is_empty()
            || opts.field.is_empty()
        {
            return Err(
                "sabalang_store 表が無い SQLite では、--table と \
                 --scope と --field（必要なら --id-column / \
                 --value-column）の指定が必要です。"
                    .to_string(),
            );
        }
        return Err(format!(
            "移行元に表 {} がありません。ある表: ",
            opts.table
        ));
    }
    let file = open_sqlite_file(raw).map_err(|_| {
        format!("移行元 {} を SQLite として開けませんでした。", path)
    })?;
    let tables = file.tables().map_err(|_| {
        format!("移行元 {} の読み取りに失敗しました。", path)
    })?;
    let table_names: Vec<String> =
        tables.iter().map(|table| table.name.clone()).collect();
    let find = |name: &str| {
        tables.iter().find(|table| table.name == name)
    };
    let read_records = |table: &SqliteTable| {
        if table.sql.to_uppercase().contains("WITHOUT ROWID") {
            return Err(format!(
                "移行元 {} の読み取りに失敗しました。WITHOUT ROWID\
                 の表には対応していません。JSON / CSV へ書き出して\
                 から取り込んでください。",
                path
            ));
        }
        if table.root <= 0 {
            return Ok(Vec::new());
        }
        file.walk_table(table.root as usize).map_err(|_| {
            format!("移行元 {} の読み取りに失敗しました。", path)
        })
    };
    if opts.table.is_empty() {
        if let Some(table) = find("sabalang_store") {
            let columns = sqlite_table_columns(&table.sql)
                .map_err(|_| {
                    format!(
                        "移行元 {} の読み取りに失敗しました。",
                        path
                    )
                })?;
            let pos = |name: &str| {
                columns
                    .iter()
                    .position(|column| {
                        column.to_lowercase() == name
                    })
                    .ok_or_else(|| {
                        format!(
                            "移行元 {} の読み取りに失敗しました。",
                            path
                        )
                    })
            };
            let (scope_pos, id_pos, field_pos, value_pos) = (
                pos("scope")?,
                pos("scope_id")?,
                pos("field")?,
                pos("value")?,
            );
            let mut rows = Vec::new();
            for record in read_records(table)? {
                let get = |index: usize| {
                    record
                        .get(index)
                        .cloned()
                        .unwrap_or(SqliteValue::Null)
                };
                let raw_value = get(value_pos);
                let value = match &raw_value {
                    SqliteValue::Text(text) => {
                        match JParser::parse(text) {
                            Ok(parsed) => ImportValue::Json(parsed),
                            Err(_) => sqlite_to_import(&raw_value),
                        }
                    }
                    _ => sqlite_to_import(&raw_value),
                };
                rows.push(ImportRow {
                    scope: get(scope_pos).py_str(),
                    scope_id: get(id_pos).py_str(),
                    field: get(field_pos).py_str(),
                    value,
                });
            }
            return Ok(rows);
        }
    }
    if opts.table.is_empty()
        || opts.scope.is_empty()
        || opts.field.is_empty()
    {
        return Err(
            "sabalang_store 表が無い SQLite では、--table と --scope \
             と --field（必要なら --id-column / --value-column）の\
             指定が必要です。"
                .to_string(),
        );
    }
    let table = match find(&opts.table) {
        Some(table) => table,
        None => {
            let mut names = table_names.clone();
            names.sort();
            return Err(format!(
                "移行元に表 {} がありません。ある表: {}",
                opts.table,
                names.join(", ")
            ));
        }
    };
    let columns = sqlite_table_columns(&table.sql).map_err(|_| {
        format!("移行元 {} の読み取りに失敗しました。", path)
    })?;
    let id_column = if opts.id_column.is_empty() {
        "id"
    } else {
        &opts.id_column
    };
    let value_column = if opts.value_column.is_empty() {
        &opts.field
    } else {
        &opts.value_column
    };
    for column in [id_column, value_column] {
        if !columns.iter().any(|candidate| candidate == column) {
            return Err(format!(
                "表 {} に列 {} がありません。ある列: {}",
                opts.table,
                column,
                columns.join(", ")
            ));
        }
    }
    let id_pos =
        columns.iter().position(|column| column == id_column).unwrap();
    let value_pos = columns
        .iter()
        .position(|column| column == value_column)
        .unwrap();
    let mut rows = Vec::new();
    for record in read_records(table)? {
        let get = |index: usize| {
            record.get(index).cloned().unwrap_or(SqliteValue::Null)
        };
        rows.push(ImportRow {
            scope: opts.scope.clone(),
            scope_id: get(id_pos).py_str(),
            field: opts.field.clone(),
            value: sqlite_to_import(&get(value_pos)),
        });
    }
    Ok(rows)
}

// 💡 Pythonの float() と同じ読み方で文字列を数値にする
fn parse_import_float(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.contains(['x', 'X']) {
        return None;
    }
    let bytes = trimmed.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if *byte != b'_' {
            continue;
        }
        if index == 0 || index == bytes.len() - 1 {
            return None;
        }
        if !bytes[index - 1].is_ascii_digit()
            || !bytes[index + 1].is_ascii_digit()
        {
            return None;
        }
    }
    let cleaned = trimmed.replace('_', "");
    // 💡 Pythonのinf/nan表記も受ける
    let lowered = cleaned.to_lowercase();
    let normalized = match lowered.as_str() {
        "inf" | "+inf" | "infinity" | "+infinity" => {
            return Some(f64::INFINITY)
        }
        "-inf" | "-infinity" => return Some(f64::NEG_INFINITY),
        "nan" | "+nan" | "-nan" => return Some(f64::NAN),
        _ => cleaned.as_str(),
    };
    normalized.parse::<f64>().ok()
}

// 💡 CSV / 既存表の文字列値を宣言の型へ寄せる
fn convert_import_value(
    type_name: &str,
    value: &ImportValue,
) -> ImportValue {
    let text = match value.as_str() {
        Some(text) => text,
        None => return value.clone(),
    };
    let trimmed = text.trim();
    match type_name {
        "number" => {
            let number = match parse_import_float(trimmed) {
                Some(number) => number,
                None => return value.clone(),
            };
            if number == number.trunc()
                && number.is_finite()
            {
                if number >= i64::MIN as f64
                    && number <= i64::MAX as f64
                {
                    return ImportValue::Json(JVal::int(
                        number as i64,
                    ));
                }
                return ImportValue::Json(JVal::Num(format!(
                    "{:.0}",
                    number
                )));
            }
            ImportValue::Json(JVal::float(number))
        }
        "boolean" => match trimmed.to_lowercase().as_str() {
            "true" | "1" | "yes" => {
                ImportValue::Json(JVal::Bool(true))
            }
            "false" | "0" | "no" => {
                ImportValue::Json(JVal::Bool(false))
            }
            _ => value.clone(),
        },
        "dict" => match JParser::parse(trimmed) {
            Ok(parsed) => ImportValue::Json(parsed),
            Err(_) => value.clone(),
        },
        _ => value.clone(),
    }
}

// 💡 辞書へ入れられる値かどうか
fn validate_import_json_value(value: &JVal, depth: usize) -> bool {
    if depth > MAX_STORE_DICT_DEPTH {
        return false;
    }
    match value {
        JVal::Null | JVal::Bool(_) => true,
        JVal::Num(text) => {
            if value.is_integer_text() {
                true
            } else {
                text.parse::<f64>()
                    .map(|number| number.is_finite())
                    .unwrap_or(false)
            }
        }
        JVal::Str(text) => {
            text.chars().count() <= MAX_STORE_STRING_LENGTH
        }
        JVal::List(items) => {
            items.len() <= MAX_STORE_DICT_ENTRIES
                && items.iter().all(|item| {
                    validate_import_json_value(item, depth + 1)
                })
        }
        JVal::Object(pairs) => {
            pairs.len() <= MAX_STORE_DICT_ENTRIES
                && pairs.iter().all(|(key, item)| {
                    !key.is_empty()
                        && key.chars().count() <= 200
                        && validate_import_json_value(item, depth + 1)
                })
        }
    }
}

// 💡 storeへ入れる値の型と大きさを検査する
fn validate_import_value(
    field_name: &str,
    type_name: &str,
    value: &ImportValue,
) -> Result<(), String> {
    let ok = match (type_name, value) {
        ("string", ImportValue::Json(JVal::Str(_))) => true,
        ("number", ImportValue::Json(JVal::Num(_))) => true,
        ("boolean", ImportValue::Json(JVal::Bool(_))) => true,
        ("dict", ImportValue::Json(JVal::Object(_))) => true,
        _ => false,
    };
    if !ok {
        let label = match type_name {
            "string" => "文字列",
            "number" => "数値",
            "boolean" => "真偽値",
            "dict" => "辞書",
            other => other,
        };
        return Err(format!(
            "store の項目 {} は{}にしてください。",
            field_name, label
        ));
    }
    if type_name == "dict" {
        if let ImportValue::Json(json) = value {
            if !validate_import_json_value(json, 0) {
                return Err(format!(
                    "store の項目 {}（辞書）には、文字列キーと、\
                     文字列・数値・真偽値・none・リスト・辞書だけ\
                     入れられます（項目は{}件まで、入れ子は{}段まで、\
                     文字列は{}文字まで）。",
                    field_name,
                    MAX_STORE_DICT_ENTRIES,
                    MAX_STORE_DICT_DEPTH,
                    MAX_STORE_STRING_LENGTH
                ));
            }
            if json.to_canonical_py_text().chars().count()
                > MAX_STORE_DICT_TEXT
            {
                return Err(format!(
                    "store の項目 {}（辞書）が大きすぎます\
                     （{}文字分まで）。",
                    field_name, MAX_STORE_DICT_TEXT
                ));
            }
        }
    }
    if type_name == "string" {
        if let Some(text) = value.as_str() {
            if text.chars().count() > MAX_STORE_STRING_LENGTH {
                return Err(format!(
                    "store の項目 {} は{}文字以内にしてください。",
                    field_name, MAX_STORE_STRING_LENGTH
                ));
            }
        }
    }
    if type_name == "number" {
        if let ImportValue::Json(JVal::Num(text)) = value {
            if !value_json_is_integer(value) {
                if let Ok(number) = text.parse::<f64>() {
                    if !number.is_finite() {
                        return Err(format!(
                            "store の項目 {} には有限の数値を入れて\
                             ください。",
                            field_name
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

// 💡 整数表記かどうか
fn value_json_is_integer(value: &ImportValue) -> bool {
    match value {
        ImportValue::Json(json) => json.is_integer_text(),
        _ => false,
    }
}

// 📌 取り込み先（メモリ / SQLite）
struct ImportBackend {
    path: String,
    existing: std::collections::HashSet<String>,
    pending: Vec<SqliteStoreRow>,
}

// 💡 既存判定用のキー
fn import_key(scope: &str, scope_id: &str, field: &str) -> String {
    format!("{}\0{}\0{}", scope, scope_id, field)
}

// 💡 保存先を開く（dry-runではファイルを作らない）
#[allow(unreachable_code)]
fn open_import_backend(
    path: &str,
    dry_run: bool,
) -> Result<ImportBackend, String> {
    let mut backend = ImportBackend {
        path: path.to_string(),
        existing: std::collections::HashSet::new(),
        pending: Vec::new(),
    };
    if dry_run {
        return Ok(backend);
    }
    #[cfg(any(unix, windows))]
    {
        // 💡 既存行はlibsqlite3で読む（WALの未反映分も含める）
        let loaded = (|| -> Result<Vec<(String, String, String)>, String> {
            sqlite_prepare(Path::new(path))
                .map_err(|flow| flow_message(&flow))?;
            let conn = sqlite_conn(Path::new(path))
                .map_err(|flow| flow_message(&flow))?;
            let rows = conn
                .query(
                    "SELECT scope, scope_id, field \
                     FROM sabalang_store",
                    &[],
                )
                .map_err(|flow| flow_message(&flow))?;
            Ok(rows
                .into_iter()
                .map(|row| {
                    (
                        row.first().cloned().flatten().unwrap_or_default(),
                        row.get(1).cloned().flatten().unwrap_or_default(),
                        row.get(2).cloned().flatten().unwrap_or_default(),
                    )
                })
                .collect())
        })();
        match loaded {
            Ok(rows) => {
                for (scope, scope_id, field) in rows {
                    backend.existing.insert(import_key(
                        &scope, &scope_id, &field,
                    ));
                }
                return Ok(backend);
            }
            Err(message) => {
                if message.contains("このビルドでは使えません") {
                    return Err(message);
                }
                return Err(format!(
                    "store の保存先 {} を開けませんでした。\
                     書き込める場所を指定してください。",
                    path
                ));
            }
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        // 💡 既存行は読み取り専用パーサで数える（元DBを壊さない）
        if let Ok(info) = fs::metadata(path) {
            if info.len() > 0 {
                let rows = (|| -> Result<Vec<SqliteStoreRow>, String> {
                    sqlite_check_sidecars(path)?;
                    let raw = fs::read(path)
                        .map_err(|error| error.to_string())?;
                    Ok(parse_sqlite_store(raw)?.rows)
                })();
                match rows {
                    Ok(rows) => {
                        for row in rows {
                            backend.existing.insert(import_key(
                                &row.scope,
                                &row.scope_id,
                                &row.field,
                            ));
                        }
                    }
                    Err(_) => {
                        return Err(format!(
                            "store の保存先 {} を開けませんでした。\
                             書き込める場所を指定してください。",
                            path
                        ));
                    }
                }
            }
        }
        // 🔐 書き込み経路（libsqlite3）が使えるか先に確かめる
        sqlite_prepare(Path::new(path)).map_err(|flow| {
            let message = flow_message(&flow);
            if message.contains("このビルドでは使えません") {
                message
            } else {
                format!(
                    "store の保存先 {} を開けませんでした。\
                     書き込める場所を指定してください。",
                    path
                )
            }
        })?;
        return Ok(backend);
    }
    #[cfg(any(unix, windows))]
    {
        unreachable!()
    }
}

impl ImportBackend {
    // 💡 ためた行を書き込む
    fn flush(&mut self) -> Result<(), String> {
        if self.pending.is_empty() {
            return Ok(());
        }
        for row in &self.pending {
            import_write_row(&self.path, row).map_err(|message| {
                if message.contains("このビルドでは使えません") {
                    message
                } else {
                    format!(
                        "store への書き込みに失敗しました。（{}）",
                        self.path
                    )
                }
            })?;
        }
        self.pending.clear();
        Ok(())
    }
}

// 💡 1行をSQLiteへ書く（値はJSON文字列のまま）
#[cfg(any(unix, windows))]
fn import_write_row(
    path: &str,
    row: &SqliteStoreRow,
) -> Result<(), String> {
    let conn = sqlite_conn(Path::new(path))
        .map_err(|flow| flow_message(&flow))?;
    conn.execute(
        "INSERT INTO sabalang_store (scope, scope_id, field, value) \
         VALUES (?, ?, ?, ?) \
         ON CONFLICT(scope, scope_id, field) \
         DO UPDATE SET value=excluded.value, \
         updated_at=CURRENT_TIMESTAMP",
        &[
            SqlParam::Text(row.scope.clone()),
            SqlParam::Text(row.scope_id.clone()),
            SqlParam::Text(row.field.clone()),
            SqlParam::Text(row.value.clone()),
        ],
    )
    .map_err(|flow| flow_message(&flow))?;
    Ok(())
}

// 💡 SQLiteが使えない環境では明示エラー（黙って切り替えない）
#[cfg(not(any(unix, windows)))]
fn import_write_row(
    _path: &str,
    _row: &SqliteStoreRow,
) -> Result<(), String> {
    Err(flow_message(
        &sqlite_unavailable::<()>().unwrap_err(),
    ))
}

// 💡 ノードの真偽フィールドを読む
fn node_bool(node: &PyValue, name: &str) -> bool {
    compiler::py_truthy(&node_field(node, name))
}

// 💡 ノードの文字列フィールドを読む
fn node_str(node: &PyValue, name: &str) -> String {
    compiler::py_str_of(node_field(node, name))
}

// 📌 取り込み本体
fn import_store_rows(
    program: &PyValue,
    rows: Vec<ImportRow>,
    store: &mut ImportBackend,
    shared_store: Option<&mut ImportBackend>,
    opts: &ImportStoreOptions,
) -> Result<ImportReport, String> {
    struct FieldDecl {
        name: String,
        type_name: String,
        shared: bool,
    }
    let mut decls: Vec<(String, Vec<FieldDecl>)> = Vec::new();
    for entry in compiler::py_iter(&node_field(program, "stores")) {
        let scope = node_str(&entry, "scope");
        let store_shared = node_bool(&entry, "shared");
        let mut fields = Vec::new();
        for field in compiler::py_iter(&node_field(&entry, "fields")) {
            fields.push(FieldDecl {
                name: node_str(&field, "name"),
                type_name: node_str(&field, "type_name"),
                shared: store_shared || node_bool(&field, "shared"),
            });
        }
        decls.push((scope, fields));
    }
    let mut report = ImportReport {
        total: rows.len(),
        imported: 0,
        skipped_existing: 0,
        fields: Vec::new(),
    };
    // 💡 先に全部検査してから書く（途中まで入る形にしない）
    struct Prepared {
        shared: bool,
        row: ImportRow,
        value: ImportValue,
    }
    let mut prepared: Vec<Prepared> = Vec::new();
    for (index, row) in rows.into_iter().enumerate() {
        let fields = match decls
            .iter()
            .find(|(scope, _)| *scope == row.scope)
        {
            Some((_, fields)) => fields,
            None => {
                return Err(format!(
                    "移行元の{}件目: store {} の宣言がありません。\
                     bot の store 宣言と合わせてください。",
                    index + 1,
                    row.scope
                ))
            }
        };
        let found =
            fields.iter().find(|field| field.name == row.field);
        let found = match found {
            Some(field) => field,
            None => {
                let names: Vec<&str> = fields
                    .iter()
                    .map(|field| field.name.as_str())
                    .collect();
                return Err(format!(
                    "移行元の{}件目: {}_store に項目 {} がありません。\
                     使えるのは {} です。",
                    index + 1,
                    row.scope,
                    row.field,
                    names.join("、")
                ));
            }
        };
        if row.scope != "global" && row.scope_id.trim().is_empty() {
            return Err(format!(
                "移行元の{}件目: scope_id が空です。",
                index + 1
            ));
        }
        let converted =
            convert_import_value(&found.type_name, &row.value);
        validate_import_value(&found.name, &found.type_name, &converted)
            .map_err(|message| {
                format!("移行元の{}件目: {}", index + 1, message)
            })?;
        if found.shared && shared_store.is_none() {
            return Err(format!(
                "{}.{} は shared の項目です。--shared-store で\
                 共有storeの保存先を指定してください。",
                row.scope, row.field
            ));
        }
        let key = format!("{}.{}", row.scope, row.field);
        if let Some(pair) =
            report.fields.iter_mut().find(|(name, _)| *name == key)
        {
            pair.1 += 1;
        } else {
            report.fields.push((key, 1));
        }
        prepared.push(Prepared {
            shared: found.shared,
            row,
            value: converted,
        });
    }
    let mut shared_store = shared_store;
    for item in prepared {
        let backend = if item.shared {
            shared_store.as_deref_mut().unwrap()
        } else {
            &mut *store
        };
        let key = import_key(
            &item.row.scope,
            &item.row.scope_id,
            &item.row.field,
        );
        if !opts.overwrite && backend.existing.contains(&key) {
            report.skipped_existing += 1;
            continue;
        }
        if !opts.dry_run {
            backend.pending.push(SqliteStoreRow {
                scope: item.row.scope.clone(),
                scope_id: item.row.scope_id.clone(),
                field: item.row.field.clone(),
                value: item.value.json_text(),
            });
        }
        backend.existing.insert(key);
        report.imported += 1;
    }
    store.flush()?;
    if let Some(shared) = shared_store.as_deref_mut() {
        shared.flush()?;
    }
    Ok(report)
}

// 💡 import-store の実行本体
fn run_import_store(
    opts: &ImportStoreOptions,
) -> Result<(ImportReport, String), String> {
    let program = load_and_check(&opts.file)?;
    let rows = load_import_rows(opts)?;
    let store_path = if opts.store.is_empty() {
        let base = &opts.file;
        let ext = Path::new(base)
            .extension()
            .map(|ext| format!(".{}", ext.to_string_lossy()))
            .unwrap_or_default();
        let file_name = Path::new(base)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let trimmed = if !ext.is_empty() && file_name.len() > ext.len()
        {
            base.trim_end_matches(&ext).to_string()
        } else {
            base.clone()
        };
        format!("{}.store.db", trimmed)
    } else {
        opts.store.clone()
    };
    let mut store = open_import_backend(&store_path, opts.dry_run)?;
    let mut shared_store = if opts.shared_store.is_empty() {
        None
    } else {
        Some(open_import_backend(&opts.shared_store, opts.dry_run)?)
    };
    let report = import_store_rows(
        &program,
        rows,
        &mut store,
        shared_store.as_mut(),
        opts,
    )?;
    Ok((report, store_path))
}

// 📌 import-store サブコマンド
fn cli_import_store(args: &[String]) -> i32 {
    let mut opts = ImportStoreOptions::default();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        let (name, inline) = if arg.starts_with("--") {
            match arg.find('=') {
                Some(pos) => {
                    (arg[..pos].to_string(), Some(arg[pos + 1..].to_string()))
                }
                None => (arg.clone(), None),
            }
        } else {
            (arg.clone(), None)
        };
        let value_flags = [
            "--from",
            "--store",
            "--shared-store",
            "--table",
            "--scope",
            "--field",
            "--id-column",
            "--value-column",
        ];
        if name == "--overwrite" && inline.is_none() {
            opts.overwrite = true;
            index += 1;
        } else if name == "--dry-run" && inline.is_none() {
            opts.dry_run = true;
            index += 1;
        } else if value_flags.contains(&name.as_str()) {
            let value = match inline {
                Some(value) => value,
                None => {
                    if index + 1 >= args.len() {
                        eprintln!(
                            "エラー: {} には値が必要です。",
                            name
                        );
                        return 2;
                    }
                    index += 1;
                    args[index].clone()
                }
            };
            match name.as_str() {
                "--from" => {
                    opts.source = value;
                    opts.source_set = true;
                }
                "--store" => opts.store = value,
                "--shared-store" => opts.shared_store = value,
                "--table" => opts.table = value,
                "--scope" => opts.scope = value,
                "--field" => opts.field = value,
                "--id-column" => opts.id_column = value,
                _ => opts.value_column = value,
            }
            index += 1;
        } else if !arg.starts_with('-') && opts.file.is_empty() {
            opts.file = arg.clone();
            index += 1;
        } else {
            eprintln!("エラー: 知らない引数です: {}", arg);
            return 2;
        }
    }
    if opts.file.is_empty() || !opts.source_set {
        eprintln!(
            "使い方: saba import-store <file.saba> --from <移行元> \
             [--store <保存先>] [--shared-store <保存先>] \
             [--table <表>] [--scope <範囲>] [--field <項目>] \
             [--id-column <列>] [--value-column <列>] \
             [--overwrite] [--dry-run]"
        );
        return 2;
    }
    let (report, store_path) = match run_import_store(&opts) {
        Ok(found) => found,
        Err(message) => return cli_error(&message),
    };
    let label = if opts.dry_run {
        "dry-run（書き込みなし）"
    } else {
        "取り込み"
    };
    println!(
        "{}: 全{}件、取り込み{}件、既存のため見送り{}件",
        label, report.total, report.imported, report.skipped_existing
    );
    let mut fields = report.fields.clone();
    fields.sort_by(|left, right| left.0.cmp(&right.0));
    for (name, count) in fields {
        println!("  {}: {}件", name, count);
    }
    if !opts.dry_run {
        println!("保存先: {}", store_path);
    }
    0
}

#[cfg(test)]
mod import_store_tests {
    use super::*;

    // 🧪 一時フォルダと最小の.sabaを作る
    fn setup(name: &str) -> PathBuf {
        compiler::py_init_all();
        let dir = env::temp_dir().join(format!(
            "saba-rust-import-{}-{}",
            name,
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("bot.saba"),
            "bot \"testbot\" {\n  intents guilds\n}\n\
             store member {\n  points: number default 0\n}\n\
             command ping {\n  description \"d\"\n  reply \"pong\"\n}\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn import_json_dry_run_and_write() {
        let dir = setup("json");
        fs::write(
            dir.join("data.json"),
            "{\"member\": {\"123\": {\"points\": 10}}}",
        )
        .unwrap();
        let mut opts = ImportStoreOptions {
            file: dir.join("bot.saba").to_string_lossy().to_string(),
            source: dir.join("data.json").to_string_lossy().to_string(),
            dry_run: true,
            source_set: true,
            ..Default::default()
        };
        let (report, store_path) = run_import_store(&opts).unwrap();
        assert_eq!(report.imported, 1);
        assert!(!Path::new(&store_path).exists());
        opts.dry_run = false;
        let (report, store_path) = run_import_store(&opts).unwrap();
        assert_eq!(report.imported, 1);
        assert!(Path::new(&store_path).exists());
        // 🧪 既存は見送り、overwriteで上書き
        let (report, _) = run_import_store(&opts).unwrap();
        assert_eq!(report.skipped_existing, 1);
        opts.overwrite = true;
        let (report, _) = run_import_store(&opts).unwrap();
        assert_eq!(report.imported, 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_csv_and_validation() {
        let dir = setup("csv");
        fs::write(
            dir.join("data.csv"),
            "scope,scope_id,field,value\nmember,42,points,7\n",
        )
        .unwrap();
        let opts = ImportStoreOptions {
            file: dir.join("bot.saba").to_string_lossy().to_string(),
            source: dir.join("data.csv").to_string_lossy().to_string(),
            dry_run: true,
            source_set: true,
            ..Default::default()
        };
        let (report, _) = run_import_store(&opts).unwrap();
        assert_eq!(report.imported, 1);
        fs::write(
            dir.join("bad.json"),
            "[{\"scope\":\"member\",\"scope_id\":\"1\",\
             \"field\":\"nope\",\"value\":1}]",
        )
        .unwrap();
        let opts = ImportStoreOptions {
            source: dir.join("bad.json").to_string_lossy().to_string(),
            ..opts
        };
        assert!(run_import_store(&opts).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
