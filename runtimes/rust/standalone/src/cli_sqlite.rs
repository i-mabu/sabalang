// 📌 SQLite読み取り専用パーサと migrate-store
// 💡 Go単体版 sqlite_readonly.go / sqlite_migrate.go の移植
// 🔐 既存DB保護のため書き込み互換は実装しない。読み取りだけを
// 🔐 純Rustで担い、移行はJSON storeへ、書き込みはlibsqlite3経由へ

const SQLITE_MAX_FILE_BYTES: usize = 512 << 20;
const SQLITE_MAX_ROWS: usize = 2_000_000;
const SQLITE_MAX_DEPTH: usize = 100;

// 💡 SQLiteの値1件
#[derive(Clone, Debug, PartialEq)]
enum SqliteValue {
    Null,
    Int(i64),
    Float(f64),
    Blob(Vec<u8>),
    Text(String),
}

impl SqliteValue {
    // 💡 テキストとして読む
    fn as_text(&self) -> Option<&str> {
        match self {
            SqliteValue::Text(text) => Some(text),
            _ => None,
        }
    }

    // 💡 Pythonのstr()相当（import-store用）
    fn py_str(&self) -> String {
        match self {
            SqliteValue::Null => "None".to_string(),
            SqliteValue::Int(value) => value.to_string(),
            SqliteValue::Float(value) => jval_float_text(*value),
            SqliteValue::Text(text) => text.clone(),
            SqliteValue::Blob(bytes) => {
                // 💡 Pythonのbytes reprへ寄せる
                let mut out = String::from("b'");
                for byte in bytes {
                    match byte {
                        b'\'' => out.push_str("\\'"),
                        b'\\' => out.push_str("\\\\"),
                        b'\n' => out.push_str("\\n"),
                        b'\r' => out.push_str("\\r"),
                        b'\t' => out.push_str("\\t"),
                        0x20..=0x7e => out.push(*byte as char),
                        _ => {
                            out.push_str(&format!("\\x{:02x}", byte))
                        }
                    }
                }
                out.push('\'');
                out
            }
        }
    }
}

// 💡 表1件の定義
#[derive(Clone, Debug)]
struct SqliteTable {
    name: String,
    root: i64,
    sql: String,
}

// 💡 sabalang_storeの行1件
#[derive(Clone, Debug)]
struct SqliteStoreRow {
    scope: String,
    scope_id: String,
    field: String,
    value: String,
}

// 💡 解析結果（store行と、移行対象外の表の件数）
struct SqliteStoreDump {
    rows: Vec<SqliteStoreRow>,
    store_found: bool,
    other_counts: Vec<(String, usize)>,
}

// 💡 SQLiteファイル1件の読み取り状態
struct SqliteFile {
    data: Vec<u8>,
    page_size: usize,
    usable: usize,
    pages: usize,
}

// 💡 WAL・hot journalに未反映分がある場合は明示エラーにする
fn sqlite_check_sidecars(path: &str) -> Result<(), String> {
    for suffix in ["-wal", "-journal"] {
        let sidecar = format!("{}{}", path, suffix);
        if let Ok(info) = fs::metadata(&sidecar) {
            if info.len() > 0 {
                return Err(format!(
                    "SQLite store {} には未反映の{}があります。\
                     Botを停止してcheckpoint（WALを本体へ反映）\
                     してから再実行するか、Linux/macOSでcgo有効・\
                     libsqlite3ありのビルドを使ってください。",
                    path, suffix
                ));
            }
        }
    }
    Ok(())
}

// 💡 ヘッダを検証してページ寸法を決める
fn open_sqlite_file(raw: Vec<u8>) -> Result<SqliteFile, String> {
    if raw.len() < 100 || &raw[..16] != b"SQLite format 3\0" {
        return Err(
            "SQLiteファイルではありません（ヘッダ不一致）".to_string()
        );
    }
    let mut page_size =
        u16::from_be_bytes([raw[16], raw[17]]) as usize;
    if page_size == 1 {
        page_size = 65536;
    }
    if page_size < 512 || page_size & (page_size - 1) != 0 {
        return Err(format!("ページサイズが不正です: {}", page_size));
    }
    if raw.len() % page_size != 0 {
        return Err(format!(
            "ファイルが途中で切れています（{}バイト）",
            raw.len()
        ));
    }
    if raw[18] > 2 || raw[19] > 2 || raw[18] == 0 || raw[19] == 0 {
        return Err(format!(
            "対応していないSQLite書式版です: {}/{}",
            raw[18], raw[19]
        ));
    }
    if raw[21] != 64 || raw[22] != 32 || raw[23] != 32 {
        return Err("SQLiteヘッダの割合値が壊れています".to_string());
    }
    let encoding =
        u32::from_be_bytes([raw[56], raw[57], raw[58], raw[59]]);
    if encoding != 1 {
        return Err(format!(
            "UTF-8以外のSQLite（encoding={}）には対応していません",
            encoding
        ));
    }
    let reserved = raw[20] as usize;
    if reserved >= page_size {
        return Err(format!("予約領域が不正です: {}", reserved));
    }
    let pages = raw.len() / page_size;
    Ok(SqliteFile {
        data: raw,
        page_size,
        usable: page_size - reserved,
        pages,
    })
}

impl SqliteFile {
    // 💡 ページ番号（1始まり）のバイト列を返す
    fn page(&self, number: usize) -> Result<&[u8], String> {
        if number < 1 || number > self.pages {
            return Err(format!(
                "ページ番号が範囲外です: {}（全{}ページ）",
                number, self.pages
            ));
        }
        let start = (number - 1) * self.page_size;
        Ok(&self.data[start..start + self.page_size])
    }

    // 💡 表B-treeをたどって全レコードを集める（循環・深さを検査）
    fn walk_table(
        &self,
        root: usize,
    ) -> Result<Vec<Vec<SqliteValue>>, String> {
        let mut records = Vec::new();
        let mut visited = std::collections::HashSet::new();
        self.walk_page(root, 0, &mut visited, &mut records)?;
        Ok(records)
    }

    // 💡 B-treeの1ページをたどる
    fn walk_page(
        &self,
        page_number: usize,
        depth: usize,
        visited: &mut std::collections::HashSet<usize>,
        records: &mut Vec<Vec<SqliteValue>>,
    ) -> Result<(), String> {
        if depth > SQLITE_MAX_DEPTH {
            return Err("B-treeが深すぎます".to_string());
        }
        if !visited.insert(page_number) {
            return Err(format!(
                "B-treeに循環があります（ページ{}）",
                page_number
            ));
        }
        let page = self.page(page_number)?.to_vec();
        let offset = if page_number == 1 { 100 } else { 0 };
        if offset + 8 > page.len() {
            return Err(format!("ページ{}が壊れています", page_number));
        }
        let kind = page[offset];
        if kind != 0x05 && kind != 0x0d {
            return Err(format!(
                "ページ{}は表B-treeではありません（種別0x{:02x}）",
                page_number, kind
            ));
        }
        let header_size = if kind == 0x05 { 12 } else { 8 };
        let cell_count = u16::from_be_bytes([
            page[offset + 3],
            page[offset + 4],
        ]) as usize;
        let pointer_base = offset + header_size;
        if pointer_base + 2 * cell_count > self.usable {
            return Err(format!(
                "ページ{}のセル数が不正です: {}",
                page_number, cell_count
            ));
        }
        for index in 0..cell_count {
            let cell_pos = u16::from_be_bytes([
                page[pointer_base + 2 * index],
                page[pointer_base + 2 * index + 1],
            ]) as usize;
            if cell_pos >= self.usable {
                return Err(format!(
                    "ページ{}のセル位置が不正です: {}",
                    page_number, cell_pos
                ));
            }
            if kind == 0x05 {
                if cell_pos + 4 > self.usable {
                    return Err(format!(
                        "ページ{}の内部セルが壊れています",
                        page_number
                    ));
                }
                let child = u32::from_be_bytes([
                    page[cell_pos],
                    page[cell_pos + 1],
                    page[cell_pos + 2],
                    page[cell_pos + 3],
                ]) as usize;
                self.walk_page(child, depth + 1, visited, records)?;
                continue;
            }
            let record = self.read_leaf_cell(&page, cell_pos)?;
            records.push(record);
            if records.len() > SQLITE_MAX_ROWS {
                return Err(format!(
                    "行数が多すぎます（上限{}件）",
                    SQLITE_MAX_ROWS
                ));
            }
        }
        if kind == 0x05 {
            let rightmost = u32::from_be_bytes([
                page[offset + 8],
                page[offset + 9],
                page[offset + 10],
                page[offset + 11],
            ]) as usize;
            self.walk_page(rightmost, depth + 1, visited, records)?;
        }
        Ok(())
    }

    // 💡 表の葉セル1件（payloadとoverflow）をレコードへ変換する
    fn read_leaf_cell(
        &self,
        page: &[u8],
        mut pos: usize,
    ) -> Result<Vec<SqliteValue>, String> {
        let (payload_len, used) = sqlite_varint(page, pos)?;
        pos += used;
        let (_, used) = sqlite_varint(page, pos)?;
        pos += used;
        if payload_len < 0
            || payload_len > SQLITE_MAX_FILE_BYTES as i64
        {
            return Err(format!("レコード長が不正です: {}", payload_len));
        }
        let payload_len = payload_len as usize;
        let mut local = payload_len;
        let threshold = self.usable - 35;
        if local > threshold {
            let min_local = (self.usable - 12) * 32 / 255 - 23;
            let candidate = min_local
                + (payload_len - min_local) % (self.usable - 4);
            local = if candidate <= threshold {
                candidate
            } else {
                min_local
            };
        }
        if pos + local > self.usable {
            return Err(
                "レコードがページからはみ出しています".to_string()
            );
        }
        let mut payload = page[pos..pos + local].to_vec();
        if payload_len > local {
            if pos + local + 4 > self.usable {
                return Err("overflow参照が壊れています".to_string());
            }
            let mut overflow = u32::from_be_bytes([
                page[pos + local],
                page[pos + local + 1],
                page[pos + local + 2],
                page[pos + local + 3],
            ]) as usize;
            let mut visited = std::collections::HashSet::new();
            while payload.len() < payload_len {
                if overflow == 0 || !visited.insert(overflow) {
                    return Err(
                        "overflowページの連なりが壊れています"
                            .to_string(),
                    );
                }
                let over_page = self.page(overflow)?;
                let next = u32::from_be_bytes([
                    over_page[0],
                    over_page[1],
                    over_page[2],
                    over_page[3],
                ]) as usize;
                let take =
                    (self.usable - 4).min(payload_len - payload.len());
                payload.extend_from_slice(&over_page[4..4 + take]);
                overflow = next;
            }
        }
        sqlite_record(&payload)
    }

    // 💡 sqlite_masterから表の一覧を読む
    fn tables(&self) -> Result<Vec<SqliteTable>, String> {
        let master = self.walk_table(1)?;
        let mut tables: Vec<SqliteTable> = Vec::new();
        for record in &master {
            if record.len() < 5 {
                return Err(
                    "sqlite_masterの行が壊れています".to_string()
                );
            }
            let kind = record[0].as_text().unwrap_or("");
            let name = record[1].as_text().unwrap_or("");
            let root = match &record[3] {
                SqliteValue::Int(value) => *value,
                _ => 0,
            };
            let sql = record[4].as_text().unwrap_or("");
            if kind == "table" && !name.is_empty() {
                if let Some(existing) =
                    tables.iter_mut().find(|table| table.name == name)
                {
                    existing.root = root;
                    existing.sql = sql.to_string();
                } else {
                    tables.push(SqliteTable {
                        name: name.to_string(),
                        root,
                        sql: sql.to_string(),
                    });
                }
            }
        }
        Ok(tables)
    }
}

// 💡 SQLiteの可変長整数を読む
fn sqlite_varint(buf: &[u8], pos: usize) -> Result<(i64, usize), String> {
    let mut value: i64 = 0;
    for index in 0..9 {
        if pos + index >= buf.len() {
            return Err("可変長整数が途中で切れています".to_string());
        }
        let byte = buf[pos + index];
        if index == 8 {
            value = (value << 8) | byte as i64;
            return Ok((value, 9));
        }
        value = (value << 7) | (byte & 0x7f) as i64;
        if byte & 0x80 == 0 {
            return Ok((value, index + 1));
        }
    }
    Err("可変長整数が不正です".to_string())
}

// 💡 レコード形式（ヘッダ＋直列型ごとの値）を解釈する
fn sqlite_record(payload: &[u8]) -> Result<Vec<SqliteValue>, String> {
    let (header_len, used) = sqlite_varint(payload, 0)?;
    if header_len < used as i64 || header_len > payload.len() as i64 {
        return Err(format!("レコードヘッダ長が不正です: {}", header_len));
    }
    let mut serials = Vec::new();
    let mut pos = used;
    while pos < header_len as usize {
        let (serial, size) = sqlite_varint(payload, pos)?;
        serials.push(serial);
        pos += size;
    }
    let mut values = Vec::new();
    let mut pos = header_len as usize;
    for serial in serials {
        let size = sqlite_serial_size(serial)?;
        if pos + size > payload.len() {
            return Err("レコードの値が途中で切れています".to_string());
        }
        let raw = &payload[pos..pos + size];
        pos += size;
        let value = match serial {
            0 => SqliteValue::Null,
            1..=6 => {
                let mut number: i64 = 0;
                for byte in raw {
                    number = (number << 8) | *byte as i64;
                }
                if size > 0 && raw[0] & 0x80 != 0 {
                    number -= 1i64 << (8 * size);
                }
                SqliteValue::Int(number)
            }
            7 => SqliteValue::Float(f64::from_bits(
                u64::from_be_bytes(raw.try_into().unwrap()),
            )),
            8 => SqliteValue::Int(0),
            9 => SqliteValue::Int(1),
            _ if serial >= 12 && serial % 2 == 0 => {
                SqliteValue::Blob(raw.to_vec())
            }
            _ => SqliteValue::Text(
                String::from_utf8_lossy(raw).to_string(),
            ),
        };
        values.push(value);
    }
    Ok(values)
}

// 💡 直列型から値のバイト数を決める
fn sqlite_serial_size(serial: i64) -> Result<usize, String> {
    match serial {
        0 | 8 | 9 => Ok(0),
        1 => Ok(1),
        2 => Ok(2),
        3 => Ok(3),
        4 => Ok(4),
        5 => Ok(6),
        6 | 7 => Ok(8),
        10 | 11 => Err(format!("予約済みの直列型です: {}", serial)),
        _ if serial < 12 => {
            Err(format!("直列型が不正です: {}", serial))
        }
        _ if serial % 2 == 0 => Ok(((serial - 12) / 2) as usize),
        _ => Ok(((serial - 13) / 2) as usize),
    }
}

// 💡 CREATE TABLE文から列名の並びを取り出す
fn sqlite_table_columns(sql: &str) -> Result<Vec<String>, String> {
    let bytes = sql.as_bytes();
    let start = match sql.find('(') {
        Some(pos) => pos,
        None => return Err("表定義を読めません".to_string()),
    };
    let mut depth = 0i64;
    let mut end: Option<usize> = None;
    let mut quote: u8 = 0;
    for index in start..bytes.len() {
        let ch = bytes[index];
        if quote != 0 {
            if ch == quote {
                quote = 0;
            }
            continue;
        }
        match ch {
            b'\'' | b'"' | b'`' => quote = ch,
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(index);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = match end {
        Some(pos) => pos,
        None => return Err("表定義を読めません".to_string()),
    };
    let mut parts: Vec<&str> = Vec::new();
    let mut depth = 0i64;
    let mut quote: u8 = 0;
    let mut last = start + 1;
    for index in start + 1..end {
        let ch = bytes[index];
        if quote != 0 {
            if ch == quote {
                quote = 0;
            }
            continue;
        }
        match ch {
            b'\'' | b'"' | b'`' => quote = ch,
            b'(' => depth += 1,
            b')' => depth -= 1,
            b',' if depth == 0 => {
                parts.push(&sql[last..index]);
                last = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&sql[last..end]);
    let mut columns = Vec::new();
    for part in parts {
        let first = match part.split_whitespace().next() {
            Some(field) => field,
            None => continue,
        };
        let name = first.trim_matches(['"', '`', '[', ']']);
        if matches!(
            name.to_uppercase().as_str(),
            "PRIMARY" | "UNIQUE" | "CHECK" | "FOREIGN" | "CONSTRAINT"
        ) {
            continue;
        }
        columns.push(name.to_string());
    }
    if columns.is_empty() {
        return Err("表定義に列がありません".to_string());
    }
    Ok(columns)
}

// 💡 SQLiteファイル全体を解析してsabalang_storeの行を取り出す
fn parse_sqlite_store(raw: Vec<u8>) -> Result<SqliteStoreDump, String> {
    let mut dump = SqliteStoreDump {
        rows: Vec::new(),
        store_found: false,
        other_counts: Vec::new(),
    };
    if raw.is_empty() {
        return Ok(dump);
    }
    if raw.len() > SQLITE_MAX_FILE_BYTES {
        return Err(format!(
            "ファイルが大きすぎます（上限{}MiB）",
            SQLITE_MAX_FILE_BYTES >> 20
        ));
    }
    let file = open_sqlite_file(raw)?;
    let tables = file.tables()?;
    for name in [
        "sabalang_history",
        "sabalang_reminders",
        "sabalang_shared_schema",
    ] {
        if let Some(table) =
            tables.iter().find(|table| table.name == name)
        {
            if table.root > 0 {
                let records = file.walk_table(table.root as usize)?;
                dump.other_counts
                    .push((name.to_string(), records.len()));
            }
        }
    }
    let table = match tables
        .iter()
        .find(|table| table.name == "sabalang_store")
    {
        Some(table) => table.clone(),
        None => return Ok(dump),
    };
    dump.store_found = true;
    if table.root <= 0 {
        return Err(
            "sabalang_store表のrootページが不正です".to_string()
        );
    }
    if table.sql.to_uppercase().contains("WITHOUT ROWID") {
        return Err(
            "WITHOUT ROWIDのsabalang_store表には対応していません"
                .to_string(),
        );
    }
    let columns = sqlite_table_columns(&table.sql)?;
    let mut index: HashMap<String, usize> = HashMap::new();
    for (pos, column) in columns.iter().enumerate() {
        index.insert(column.to_lowercase(), pos);
    }
    for required in ["scope", "scope_id", "field", "value"] {
        if !index.contains_key(required) {
            return Err(format!(
                "sabalang_store表に列{}がありません",
                required
            ));
        }
    }
    let records = file.walk_table(table.root as usize)?;
    if records.len() > SQLITE_MAX_ROWS {
        return Err(format!(
            "sabalang_storeの行数が多すぎます（上限{}件）",
            SQLITE_MAX_ROWS
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for record in &records {
        let text = |column: &str| -> Result<String, String> {
            let pos = index[column];
            let value = record.get(pos).ok_or_else(|| {
                format!("sabalang_storeの行に列{}がありません", column)
            })?;
            match value {
                SqliteValue::Text(text) => {
                    if std::str::from_utf8(text.as_bytes()).is_err() {
                        return Err(format!(
                            "sabalang_storeの列{}がUTF-8ではありません",
                            column
                        ));
                    }
                    Ok(text.clone())
                }
                _ => Err(format!(
                    "sabalang_storeの列{}がテキストではありません",
                    column
                )),
            }
        };
        let row = SqliteStoreRow {
            scope: text("scope")?,
            scope_id: text("scope_id")?,
            field: text("field")?,
            value: text("value")?,
        };
        let key = format!(
            "{}\0{}\0{}",
            row.scope, row.scope_id, row.field
        );
        if !seen.insert(key) {
            return Err(format!(
                "sabalang_storeに重複行があります: {}/{}/{}",
                row.scope, row.scope_id, row.field
            ));
        }
        dump.rows.push(row);
    }
    dump.rows.sort_by(|left, right| {
        left.scope
            .cmp(&right.scope)
            .then_with(|| left.scope_id.cmp(&right.scope_id))
            .then_with(|| left.field.cmp(&right.field))
    });
    Ok(dump)
}

// 💡 キーを再帰的に並べ替える（Goのmap書き出しと同じ）
fn jval_sorted(value: &JVal) -> JVal {
    match value {
        JVal::List(items) => {
            JVal::List(items.iter().map(jval_sorted).collect())
        }
        JVal::Object(pairs) => {
            let mut sorted: Vec<(String, JVal)> = pairs
                .iter()
                .map(|(key, item)| (key.clone(), jval_sorted(item)))
                .collect();
            sorted.sort_by(|left, right| left.0.cmp(&right.0));
            JVal::Object(sorted)
        }
        other => other.clone(),
    }
}

// 💡 sabalang_storeの行をJSON storeの入れ子へ変換する
fn sqlite_rows_to_json_store(
    rows: &[SqliteStoreRow],
) -> Result<JVal, String> {
    let mut data = JVal::Object(Vec::new());
    for row in rows {
        let key = match row.scope.as_str() {
            "global" => {
                if row.scope_id != "global" {
                    return Err(format!(
                        "global scopeのscope_idが不正です: {}",
                        row.scope_id
                    ));
                }
                "global".to_string()
            }
            "guild" | "member" => {
                if row.scope_id.is_empty() {
                    return Err(format!(
                        "{} scopeのscope_idが空です",
                        row.scope
                    ));
                }
                format!("{}:{}", row.scope, row.scope_id)
            }
            "env_override" => {
                if row.field != "state" || row.scope_id.is_empty() {
                    return Err(format!(
                        "env_override行が不正です: {}/{}",
                        row.scope_id, row.field
                    ));
                }
                "__env_override__".to_string()
            }
            other => {
                return Err(format!(
                    "未知のscope {} はJSON storeへ移行できません",
                    other
                ))
            }
        };
        let value = JParser::parse(&row.value).map_err(|_| {
            format!(
                "SQLite storeの値をJSONとして読めません: {}/{}/{}",
                row.scope, row.scope_id, row.field
            )
        })?;
        let field = if row.scope == "env_override" {
            row.scope_id.clone()
        } else {
            row.field.clone()
        };
        if data.get(&key).is_none() {
            data.set(&key, JVal::Object(Vec::new()));
        }
        if let JVal::Object(pairs) = &mut data {
            if let Some((_, bucket)) =
                pairs.iter_mut().find(|(name, _)| *name == key)
            {
                bucket.set(&field, value);
            }
        }
    }
    Ok(data)
}

// 💡 移行結果の件数
struct SqliteMigrateReport {
    rows: usize,
    buckets: usize,
    other_counts: Vec<(String, usize)>,
}

// 💡 SQLite storeをJSON store形式へ変換して原子的に書く（元DB不変）
fn migrate_sqlite_store_to_json(
    source: &str,
    dest: &str,
    force: bool,
) -> Result<SqliteMigrateReport, String> {
    if !is_sqlite_path(Path::new(source)) {
        return Err(format!(
            "移行元は.db / .sqlite / .sqlite3のSQLite storeを\
             指定してください: {}",
            source
        ));
    }
    let dest_ext = Path::new(dest)
        .extension()
        .map(|ext| ext.to_string_lossy().to_string())
        .unwrap_or_default();
    if is_sqlite_path(Path::new(dest)) || dest_ext != "json" {
        return Err(format!(
            "移行先は.jsonのJSON storeを指定してください: {}",
            dest
        ));
    }
    if absolute_path(Path::new(source))
        == absolute_path(Path::new(dest))
    {
        return Err("移行元と移行先が同じファイルです".to_string());
    }
    match fs::metadata(source) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(format!("移行元 {} がありません", source));
        }
        Err(_) => {
            return Err(format!("移行元 {} を読めません", source));
        }
    }
    if fs::metadata(dest).is_ok() && !force {
        return Err(format!(
            "移行先 {} が既にあります。\
             上書きする場合は--forceを指定してください",
            dest
        ));
    }
    sqlite_check_sidecars(source)?;
    let raw = fs::read(source)
        .map_err(|_| format!("移行元 {} を読めません", source))?;
    let dump = parse_sqlite_store(raw).map_err(|error| {
        format!(
            "移行元 {} をSQLite storeとして読めません: {}",
            source, error
        )
    })?;
    if !dump.store_found {
        return Err(format!(
            "移行元 {} にsabalang_store表がありません",
            source
        ));
    }
    let data = sqlite_rows_to_json_store(&dump.rows)?;
    let buckets = match &data {
        JVal::Object(pairs) => pairs.len(),
        _ => 0,
    };
    let text = jval_sorted(&data).to_canonical_compact();
    write_file_atomic_private(Path::new(dest), text.as_bytes())
        .map_err(|error| {
            format!("移行先 {} へ書けません: {}", dest, error)
        })?;
    Ok(SqliteMigrateReport {
        rows: dump.rows.len(),
        buckets,
        other_counts: dump.other_counts,
    })
}

// 📌 migrate-store サブコマンド
fn cli_migrate_store(args: &[String]) -> i32 {
    let usage =
        "使い方: saba migrate-store <store.db> --out <store.json> [--force]";
    let mut source = String::new();
    let mut dest = String::new();
    let mut force = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                if index + 1 >= args.len() {
                    eprintln!("{}", usage);
                    return 2;
                }
                dest = args[index + 1].clone();
                index += 2;
            }
            "--force" => {
                force = true;
                index += 1;
            }
            _ => {
                if !source.is_empty() {
                    eprintln!("{}", usage);
                    return 2;
                }
                source = args[index].clone();
                index += 1;
            }
        }
    }
    if source.is_empty() || dest.is_empty() {
        eprintln!("{}", usage);
        return 2;
    }
    let report =
        match migrate_sqlite_store_to_json(&source, &dest, force) {
            Ok(report) => report,
            Err(message) => return cli_error(&message),
        };
    println!(
        "移行しました: {} -> {}（{}件、{}区分）",
        source, dest, report.rows, report.buckets
    );
    let mut counts = report.other_counts.clone();
    counts.sort_by(|left, right| left.0.cmp(&right.0));
    for (name, count) in counts {
        if count > 0 {
            eprintln!(
                "警告: {} の{}件はJSON storeへ移行されません。\
                 必要な場合は元DBを残してください。",
                name, count
            );
        }
    }
    println!(
        "元DBは変更していません。保存先をJSONへ切り替えてから\
         動作確認してください。"
    );
    0
}

#[cfg(test)]
mod sqlite_tests {
    use super::*;

    // 🧪 一時フォルダを作る
    fn temp_dir(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "saba-rust-sqlite-{}-{}",
            name,
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn migrate_fixture_round_trip() {
        let dir = temp_dir("migrate");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../go/testdata/sqlite_store_fixture.db");
        let source = dir.join("store.db");
        fs::copy(&fixture, &source).unwrap();
        let before = fs::read(&source).unwrap();
        let dest = dir.join("store.json");
        let report = migrate_sqlite_store_to_json(
            source.to_str().unwrap(),
            dest.to_str().unwrap(),
            false,
        )
        .unwrap();
        assert!(report.rows > 0);
        assert_eq!(fs::read(&source).unwrap(), before);
        let text = fs::read_to_string(&dest).unwrap();
        let parsed = JParser::parse(&text).unwrap();
        assert!(parsed.get("global").is_some());
        // 🧪 上書きは--forceなしでは拒否
        assert!(migrate_sqlite_store_to_json(
            source.to_str().unwrap(),
            dest.to_str().unwrap(),
            false,
        )
        .is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrate_rejects_bad_paths() {
        assert!(migrate_sqlite_store_to_json(
            "x.txt", "y.json", false
        )
        .is_err());
        assert!(migrate_sqlite_store_to_json(
            "x.db", "y.db", false
        )
        .is_err());
        assert!(parse_sqlite_store(vec![1, 2, 3]).is_err());
        let empty = parse_sqlite_store(Vec::new()).unwrap();
        assert!(!empty.store_found);
    }
}
