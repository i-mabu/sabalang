// 📌 CLI用JSON値（順序と数値表記を保つ）
// 💡 migrate-store / import-store / lsp / voice-sidecar で使う
// 💡 数値は原文のまま保持し、大きな整数の精度を落とさない

#[derive(Clone, Debug, PartialEq)]
enum JVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    List(Vec<JVal>),
    Object(Vec<(String, JVal)>),
}

impl JVal {
    // 💡 レコードを作る
    fn obj(pairs: Vec<(&str, JVal)>) -> JVal {
        JVal::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    // 💡 整数を作る
    fn int(value: i64) -> JVal {
        JVal::Num(value.to_string())
    }

    // 💡 浮動小数点を作る（Pythonのfloat表示へ寄せる）
    fn float(value: f64) -> JVal {
        JVal::Num(jval_float_text(value))
    }

    // 💡 文字列を作る
    fn text(value: &str) -> JVal {
        JVal::Str(value.to_string())
    }

    // 💡 項目を読む
    fn get(&self, key: &str) -> Option<&JVal> {
        match self {
            JVal::Object(pairs) => pairs
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    // 💡 項目を書く（既存キーは位置を保つ）
    fn set(&mut self, key: &str, value: JVal) {
        if let JVal::Object(pairs) = self {
            for pair in pairs.iter_mut() {
                if pair.0 == key {
                    pair.1 = value;
                    return;
                }
            }
            pairs.push((key.to_string(), value));
        }
    }

    // 💡 文字列として読む
    fn as_str(&self) -> Option<&str> {
        match self {
            JVal::Str(text) => Some(text),
            _ => None,
        }
    }

    // 💡 真偽判定（Pythonと同じ）
    fn truthy(&self) -> bool {
        match self {
            JVal::Null => false,
            JVal::Bool(value) => *value,
            JVal::Num(text) => text
                .parse::<f64>()
                .map(|value| value != 0.0)
                .unwrap_or(false),
            JVal::Str(text) => !text.is_empty(),
            JVal::List(items) => !items.is_empty(),
            JVal::Object(pairs) => !pairs.is_empty(),
        }
    }

    // 💡 数値として読む
    fn as_f64(&self) -> Option<f64> {
        match self {
            JVal::Num(text) => text.parse::<f64>().ok(),
            _ => None,
        }
    }

    // 💡 整数表記かどうか
    fn is_integer_text(&self) -> bool {
        match self {
            JVal::Num(text) => {
                !text.contains(['.', 'e', 'E'])
            }
            _ => false,
        }
    }

    // 💡 Pythonのstr()相当の表示
    fn py_str(&self) -> String {
        match self {
            JVal::Null => "None".to_string(),
            JVal::Bool(true) => "True".to_string(),
            JVal::Bool(false) => "False".to_string(),
            JVal::Num(text) => {
                if self.is_integer_text() {
                    // 💡 先行ゼロ等は整数として整える
                    match text.parse::<i128>() {
                        Ok(value) => value.to_string(),
                        Err(_) => text.clone(),
                    }
                } else {
                    match text.parse::<f64>() {
                        Ok(value) => jval_float_text(value),
                        Err(_) => text.clone(),
                    }
                }
            }
            JVal::Str(text) => text.clone(),
            JVal::List(items) => {
                let parts: Vec<String> =
                    items.iter().map(|item| item.py_repr()).collect();
                format!("[{}]", parts.join(", "))
            }
            JVal::Object(pairs) => {
                let parts: Vec<String> = pairs
                    .iter()
                    .map(|(key, value)| {
                        format!(
                            "{}: {}",
                            JVal::Str(key.clone()).py_repr(),
                            value.py_repr()
                        )
                    })
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
        }
    }

    // 💡 Pythonのrepr()相当の表示
    fn py_repr(&self) -> String {
        match self {
            JVal::Str(text) => jval_py_repr_string(text),
            other => other.py_str(),
        }
    }

    // 💡 VMのValueへ変える（数値はf64になる）
    fn to_value(&self) -> Value {
        match self {
            JVal::Null => Value::Null,
            JVal::Bool(value) => Value::Bool(*value),
            JVal::Num(text) => {
                Value::Num(text.parse::<f64>().unwrap_or(0.0))
            }
            JVal::Str(text) => Value::Str(text.clone()),
            JVal::List(items) => Value::list(
                items.iter().map(|item| item.to_value()).collect(),
            ),
            JVal::Object(pairs) => Value::object(
                pairs
                    .iter()
                    .map(|(key, value)| {
                        (key.clone(), value.to_value())
                    })
                    .collect(),
            ),
        }
    }

    // 💡 VMのValueから作る
    fn from_value(value: &Value) -> JVal {
        match value {
            Value::Null => JVal::Null,
            Value::Bool(flag) => JVal::Bool(*flag),
            Value::Num(number) => JVal::float(*number),
            Value::Str(text) => JVal::Str(text.clone()),
            Value::List(_) => JVal::List(
                value
                    .items()
                    .iter()
                    .map(|item| JVal::from_value(item))
                    .collect(),
            ),
            Value::Object(_) => JVal::Object(
                value
                    .entries()
                    .into_iter()
                    .map(|(key, item)| {
                        (key, JVal::from_value(&item))
                    })
                    .collect(),
            ),
        }
    }

    // 💡 1行JSON（GoのmarshalJSONValueと同じ詰めた形）
    fn to_compact(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out, None, 0, false);
        out
    }

    // 💡 数値を正準表記にした1行JSON（store保存用）
    fn to_canonical_compact(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out, None, 0, true);
        out
    }

    // 💡 Python json.dumps(indent=2) と同じ形
    fn to_indent(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out, Some(2), 0, false);
        out
    }

    // 💡 Python json.dumps既定（区切り ", " と ": "）
    fn to_py_text(&self) -> String {
        let mut out = String::new();
        self.write_py_json(&mut out, false);
        out
    }

    // 💡 区切りはPython既定のまま数値だけ正準表記（保存値用）
    fn to_canonical_py_text(&self) -> String {
        let mut out = String::new();
        self.write_py_json(&mut out, true);
        out
    }

    // 💡 JSONを書き足す（indent=Noneは詰めた形）
    fn write_json(
        &self,
        out: &mut String,
        indent: Option<usize>,
        depth: usize,
        canonical: bool,
    ) {
        match self {
            JVal::Null => out.push_str("null"),
            JVal::Bool(true) => out.push_str("true"),
            JVal::Bool(false) => out.push_str("false"),
            JVal::Num(text) => {
                if canonical {
                    out.push_str(&jval_canonical_number_text(text));
                } else {
                    out.push_str(text);
                }
            }
            JVal::Str(text) => write_json_string(text, out),
            JVal::List(items) => {
                if items.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    if let Some(width) = indent {
                        out.push('\n');
                        out.push_str(
                            &" ".repeat(width * (depth + 1)),
                        );
                    }
                    item.write_json(out, indent, depth + 1, canonical);
                }
                if let Some(width) = indent {
                    out.push('\n');
                    out.push_str(&" ".repeat(width * depth));
                }
                out.push(']');
            }
            JVal::Object(pairs) => {
                if pairs.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push('{');
                for (index, (key, item)) in pairs.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    if let Some(width) = indent {
                        out.push('\n');
                        out.push_str(
                            &" ".repeat(width * (depth + 1)),
                        );
                    }
                    write_json_string(key, out);
                    out.push(':');
                    if indent.is_some() {
                        out.push(' ');
                    }
                    item.write_json(out, indent, depth + 1, canonical);
                }
                if let Some(width) = indent {
                    out.push('\n');
                    out.push_str(&" ".repeat(width * depth));
                }
                out.push('}');
            }
        }
    }

    // 💡 Python既定の区切りで書き足す
    fn write_py_json(&self, out: &mut String, canonical: bool) {
        match self {
            JVal::List(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push_str(", ");
                    }
                    item.write_py_json(out, canonical);
                }
                out.push(']');
            }
            JVal::Object(pairs) => {
                out.push('{');
                for (index, (key, item)) in pairs.iter().enumerate() {
                    if index > 0 {
                        out.push_str(", ");
                    }
                    write_json_string(key, out);
                    out.push_str(": ");
                    item.write_py_json(out, canonical);
                }
                out.push('}');
            }
            other => other.write_json(out, None, 0, canonical),
        }
    }
}

// 💡 数値原文を正準表記へ（整数原文は精度を保ち、-0は0）
fn jval_canonical_number_text(text: &str) -> String {
    if !text.contains(['.', 'e', 'E']) {
        return if text == "-0" {
            "0".to_string()
        } else {
            text.to_string()
        };
    }
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() => format_number(value),
        // 💡 有限でない数値はJSONではnull（JSと同じ）
        _ => "null".to_string(),
    }
}

// 💡 Pythonのfloat表示（repr）へ寄せる
fn jval_float_text(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    if value == value.trunc() && value.abs() < 1e16 {
        return format!("{:.1}", value);
    }
    let text = format!("{}", value);
    text
}

// 💡 Pythonの文字列repr（引用符の選び方も寄せる）
fn jval_py_repr_string(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch == quote => {
                out.push('\\');
                out.push(ch);
            }
            ch if (ch as u32) < 0x20 || (ch as u32) == 0x7f => {
                out.push_str(&format!("\\x{:02x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push(quote);
    out
}

// 📌 JSON読み取り（数値原文とキー順を保つ）
struct JParser<'a> {
    chars: Vec<char>,
    pos: usize,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> JParser<'a> {
    // 💡 全文を読み、末尾の余りを許さない
    fn parse(text: &str) -> Result<JVal, String> {
        let mut parser = JParser {
            chars: text.chars().collect(),
            pos: 0,
            _marker: std::marker::PhantomData,
        };
        parser.skip_ws();
        let value = parser.parse_value(0)?;
        parser.skip_ws();
        if parser.pos != parser.chars.len() {
            return Err("JSONの末尾に余りがあります".to_string());
        }
        Ok(value)
    }

    // 💡 空白を飛ばす
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], ' ' | '\t' | '\n' | '\r')
        {
            self.pos += 1;
        }
    }

    // 💡 次の文字を見る
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    // 💡 値を1つ読む
    fn parse_value(&mut self, depth: usize) -> Result<JVal, String> {
        if depth > 512 {
            return Err("JSONの入れ子が深すぎます".to_string());
        }
        match self.peek() {
            Some('{') => {
                self.pos += 1;
                let mut pairs: Vec<(String, JVal)> = Vec::new();
                self.skip_ws();
                if self.peek() == Some('}') {
                    self.pos += 1;
                    return Ok(JVal::Object(pairs));
                }
                loop {
                    self.skip_ws();
                    let key = match self.parse_value(depth + 1)? {
                        JVal::Str(text) => text,
                        _ => {
                            return Err(
                                "JSONのキーは文字列です".to_string()
                            )
                        }
                    };
                    self.skip_ws();
                    if self.peek() != Some(':') {
                        return Err("JSONに : がありません".to_string());
                    }
                    self.pos += 1;
                    self.skip_ws();
                    let value = self.parse_value(depth + 1)?;
                    // 💡 重複キーは位置を保って上書き（Pythonと同じ）
                    if let Some(pair) =
                        pairs.iter_mut().find(|(name, _)| *name == key)
                    {
                        pair.1 = value;
                    } else {
                        pairs.push((key, value));
                    }
                    self.skip_ws();
                    match self.peek() {
                        Some(',') => {
                            self.pos += 1;
                        }
                        Some('}') => {
                            self.pos += 1;
                            return Ok(JVal::Object(pairs));
                        }
                        _ => {
                            return Err(
                                "JSONの区切りが正しくありません"
                                    .to_string(),
                            )
                        }
                    }
                }
            }
            Some('[') => {
                self.pos += 1;
                let mut items = Vec::new();
                self.skip_ws();
                if self.peek() == Some(']') {
                    self.pos += 1;
                    return Ok(JVal::List(items));
                }
                loop {
                    self.skip_ws();
                    items.push(self.parse_value(depth + 1)?);
                    self.skip_ws();
                    match self.peek() {
                        Some(',') => {
                            self.pos += 1;
                        }
                        Some(']') => {
                            self.pos += 1;
                            return Ok(JVal::List(items));
                        }
                        _ => {
                            return Err(
                                "JSONの区切りが正しくありません"
                                    .to_string(),
                            )
                        }
                    }
                }
            }
            Some('"') => Ok(JVal::Str(self.parse_string()?)),
            Some('t') => self.parse_literal("true", JVal::Bool(true)),
            Some('f') => {
                self.parse_literal("false", JVal::Bool(false))
            }
            Some('n') => self.parse_literal("null", JVal::Null),
            Some(ch) if ch == '-' || ch.is_ascii_digit() => {
                self.parse_number()
            }
            _ => Err("JSONの値を読めません".to_string()),
        }
    }

    // 💡 固定文字列を読む
    fn parse_literal(
        &mut self,
        literal: &str,
        value: JVal,
    ) -> Result<JVal, String> {
        for expected in literal.chars() {
            if self.peek() != Some(expected) {
                return Err("JSONの値を読めません".to_string());
            }
            self.pos += 1;
        }
        Ok(value)
    }

    // 💡 文字列を読む（サロゲートペア対応）
    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some('"') {
            return Err("JSONの文字列を読めません".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            let ch = match self.peek() {
                Some(ch) => ch,
                None => {
                    return Err("JSONの文字列が閉じていません".to_string())
                }
            };
            self.pos += 1;
            match ch {
                '"' => return Ok(out),
                '\\' => {
                    let esc = self.peek().ok_or_else(|| {
                        "JSONの文字列が閉じていません".to_string()
                    })?;
                    self.pos += 1;
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let first = self.parse_hex4()?;
                            if (0xd800..0xdc00).contains(&first) {
                                // 💡 サロゲートペアを結合する
                                if self.peek() == Some('\\') {
                                    let saved = self.pos;
                                    self.pos += 1;
                                    if self.peek() == Some('u') {
                                        self.pos += 1;
                                        let second =
                                            self.parse_hex4()?;
                                        if (0xdc00..0xe000)
                                            .contains(&second)
                                        {
                                            let code = 0x10000
                                                + ((first - 0xd800)
                                                    << 10)
                                                + (second - 0xdc00);
                                            out.push(
                                                char::from_u32(code)
                                                    .unwrap_or(
                                                        '\u{fffd}',
                                                    ),
                                            );
                                            continue;
                                        }
                                        out.push('\u{fffd}');
                                        out.push(
                                            char::from_u32(second)
                                                .unwrap_or('\u{fffd}'),
                                        );
                                        continue;
                                    }
                                    self.pos = saved;
                                }
                                out.push('\u{fffd}');
                            } else {
                                out.push(
                                    char::from_u32(first)
                                        .unwrap_or('\u{fffd}'),
                                );
                            }
                        }
                        _ => {
                            return Err(
                                "JSONの逃がし方が正しくありません"
                                    .to_string(),
                            )
                        }
                    }
                }
                ch if (ch as u32) < 0x20 => {
                    return Err(
                        "JSONの文字列に制御文字があります".to_string()
                    )
                }
                ch => out.push(ch),
            }
        }
    }

    // 💡 \u の4桁を読む
    fn parse_hex4(&mut self) -> Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..4 {
            let ch = self.peek().ok_or_else(|| {
                "JSONの文字列が閉じていません".to_string()
            })?;
            let digit = ch.to_digit(16).ok_or_else(|| {
                "JSONの逃がし方が正しくありません".to_string()
            })?;
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    // 💡 数値を原文のまま読む
    fn parse_number(&mut self) -> Result<JVal, String> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        match self.peek() {
            Some('0') => {
                self.pos += 1;
            }
            Some(ch) if ch.is_ascii_digit() => {
                while matches!(self.peek(), Some(c) if c.is_ascii_digit())
                {
                    self.pos += 1;
                }
            }
            _ => return Err("JSONの数値を読めません".to_string()),
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                return Err("JSONの数値を読めません".to_string());
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                return Err("JSONの数値を読めません".to_string());
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let text: String =
            self.chars[start..self.pos].iter().collect();
        Ok(JVal::Num(text))
    }
}

// 💡 一時ファイル経由で原子的に書く（権限0600、親0700）
fn write_file_atomic_private(
    path: &Path,
    bytes: &[u8],
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|error| error.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(
                    parent,
                    fs::Permissions::from_mode(0o700),
                );
            }
        }
    }
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "store".to_string());
    let temp = path.with_file_name(format!(
        ".{}.tmp-{}",
        file_name,
        process::id()
    ));
    fs::write(&temp, bytes).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(
            &temp,
            fs::Permissions::from_mode(0o600),
        );
    }
    fs::rename(&temp, path).map_err(|error| {
        let _ = fs::remove_file(&temp);
        error.to_string()
    })
}
