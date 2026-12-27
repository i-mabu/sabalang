// 📌 中間表現のRust実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、この実行系が同じIRを読む
// 💡 外部クレートなしでrustcだけで動く形にし、JSONの読み書きも自前で行う
// 💡 このファイル単体はdry-run専用で、トークンは読まない
// 💡 実Discord接続は discord/ のCargoプロジェクトがこのファイルを
// 💡 include! してVMを再利用する（README.md参照）
// 💡 使い方: rustc --edition=2021 -O -o saba-vm-rust main.rs
// 💡 実行: ./saba-vm-rust bot.ir.json --dry-run
// 🔐 安全機構: 任意コード実行・無制限ファイル/ネットワーク・プロセス起動・
// 🔐 環境変数やトークンの読み取りへの逃げ道は用意しない
// 🔐 トークンは読まない。保存先ファイルはホストが指定した場合だけ書く
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::rc::Rc;

const IR_FORMAT: &str = "sabalang-ir";
// 💡 対応するIRの版。未知の版は日本語エラーで拒否する
const SUPPORTED_IR_VERSIONS: [i64; 4] = [1, 2, 3, 4];
// 💡 安全機構: 命令数上限は全実行系で共通
const MAX_STEPS: usize = 10000;
// 💡 式とJSONの入れ子の上限（深すぎる入力で落ちないため）
const MAX_DEPTH: usize = 512;

// 📌 値（JSONの値をそのまま受け渡す）
// 💡 リストとレコードは共有参照にし、appendやstoreへの代入が呼び出し側へ見える
#[derive(Clone, Debug)]
enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Rc<RefCell<Vec<Value>>>),
    Object(Rc<RefCell<Vec<(String, Value)>>>),
}

impl Value {
    // 💡 レコードを作る（キーの順序を保つ）
    fn object(pairs: Vec<(String, Value)>) -> Value {
        Value::Object(Rc::new(RefCell::new(pairs)))
    }

    // 💡 リストを作る
    fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(items)))
    }

    // 💡 空のレコードを作る
    fn empty_object() -> Value {
        Value::object(Vec::new())
    }

    // 💡 レコードの項目を読む（なければNone）
    fn get(&self, key: &str) -> Option<Value> {
        match self {
            Value::Object(entries) => entries
                .borrow()
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone()),
            _ => None,
        }
    }

    // 💡 レコードの項目を書く（既存キーは位置を保って置き換える）
    fn set(&self, key: &str, value: Value) {
        if let Value::Object(entries) = self {
            let mut entries = entries.borrow_mut();
            for pair in entries.iter_mut() {
                if pair.0 == key {
                    pair.1 = value;
                    return;
                }
            }
            entries.push((key.to_string(), value));
        }
    }

    // 💡 レコードの項目を取り除いて返す
    fn remove(&self, key: &str) -> Option<Value> {
        if let Value::Object(entries) = self {
            let mut entries = entries.borrow_mut();
            if let Some(pos) =
                entries.iter().position(|(name, _)| name == key)
            {
                return Some(entries.remove(pos).1);
            }
        }
        None
    }

    // 💡 レコードの項目一覧を複製する
    fn entries(&self) -> Vec<(String, Value)> {
        match self {
            Value::Object(entries) => entries.borrow().clone(),
            _ => Vec::new(),
        }
    }

    // 💡 リストの要素一覧を複製する
    fn items(&self) -> Vec<Value> {
        match self {
            Value::List(items) => items.borrow().clone(),
            _ => Vec::new(),
        }
    }

    // 💡 レコードかどうか
    fn is_object(&self) -> bool {
        match self {
            Value::Object(_) => true,
            _ => false,
        }
    }

    // 💡 リストかどうか
    fn is_list(&self) -> bool {
        match self {
            Value::List(_) => true,
            _ => false,
        }
    }

    // 💡 真偽の判定（Node.js・Go実行系とそろえる）
    fn truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(value) => *value,
            Value::Num(value) => *value != 0.0,
            Value::Str(value) => !value.is_empty(),
            _ => true,
        }
    }

    // 💡 数値として読む（数値でなければNone）
    fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(value) => Some(*value),
            _ => None,
        }
    }

    // 💡 文字列として読む（文字列でなければ空文字）
    fn as_text(&self) -> String {
        match self {
            Value::Str(value) => value.clone(),
            _ => String::new(),
        }
    }

    // 💡 深い複製（循環や深すぎる入れ子では途中で打ち切る）
    fn deep_clone(&self) -> Value {
        self.deep_clone_at(0)
    }

    // 💡 深い複製の本体
    fn deep_clone_at(&self, depth: usize) -> Value {
        if depth > MAX_DEPTH {
            return Value::Null;
        }
        match self {
            Value::List(items) => Value::list(
                items
                    .borrow()
                    .iter()
                    .map(|item| item.deep_clone_at(depth + 1))
                    .collect(),
            ),
            Value::Object(entries) => Value::object(
                entries
                    .borrow()
                    .iter()
                    .map(|(name, value)| {
                        (name.clone(), value.deep_clone_at(depth + 1))
                    })
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    // 💡 深い等しさ（循環や深すぎる入れ子では途中で打ち切る）
    fn deep_eq(&self, other: &Value) -> bool {
        self.deep_eq_at(other, 0)
    }

    // 💡 深い等しさの本体
    fn deep_eq_at(&self, other: &Value, depth: usize) -> bool {
        if depth > MAX_DEPTH {
            return false;
        }
        match (self, other) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Num(a), Value::Num(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::List(a), Value::List(b)) => {
                let a_items = a.borrow().clone();
                let b_items = b.borrow().clone();
                a_items.len() == b_items.len()
                    && a_items.iter().zip(b_items.iter()).all(|(x, y)| {
                        x.deep_eq_at(y, depth + 1)
                    })
            }
            (Value::Object(a), Value::Object(b)) => {
                let a_entries = a.borrow().clone();
                let b_entries = b.borrow().clone();
                a_entries.len() == b_entries.len()
                    && a_entries.iter().all(|(name, value)| {
                        match other.get(name) {
                            Some(other_value) => {
                                value.deep_eq_at(&other_value, depth + 1)
                            }
                            None => false,
                        }
                    })
                    && b_entries
                        .iter()
                        .all(|(name, _)| self.get(name).is_some())
            }
            _ => false,
        }
    }
}

// 💡 数値の文字列化（整数は整数として出す）
fn format_number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        if value > 0.0 {
            return "Infinity".to_string();
        }
        return "-Infinity".to_string();
    }
    if value == value.trunc() && value.abs() < 1e15 {
        return format!("{}", value as i64);
    }
    format!("{}", value)
}

// 💡 値の文字列化（他実行系とそろえる）
fn to_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(true) => "true".to_string(),
        Value::Bool(false) => "false".to_string(),
        Value::Num(number) => format_number(*number),
        Value::Str(text) => text.clone(),
        Value::List(items) => items
            .borrow()
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                // 💡 入れ子のレコードはJSのString()にそろえる
                Value::Object(_) => "[object Object]".to_string(),
                other => to_text(other),
            })
            .collect::<Vec<String>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

// 🔐 メンション無効化（許可宣言がない限り全実行系で既定）
fn neutralize_mentions(text: &str, allow: &[Value]) -> String {
    let allowed = |name: &str| {
        allow.iter().any(|value| to_text(value) == name)
    };
    let mut result = text.to_string();
    if !allowed("everyone") {
        result = result.replace("@everyone", "@ everyone");
    }
    if !allowed("here") && !allowed("everyone") {
        result = result.replace("@here", "@ here");
    }
    result
}

// 💡 打ち間違いの候補（近い名前が1件だけある場合）
fn suggestion(name: &str, candidates: &[String]) -> String {
    let distance = |a: &str, b: &str| -> usize {
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        let mut dp: Vec<Vec<usize>> =
            vec![vec![0; b_chars.len() + 1]; a_chars.len() + 1];
        for i in 0..=a_chars.len() {
            dp[i][0] = i;
        }
        for j in 0..=b_chars.len() {
            dp[0][j] = j;
        }
        for i in 1..=a_chars.len() {
            for j in 1..=b_chars.len() {
                let cost = if a_chars[i - 1] == b_chars[j - 1] {
                    0
                } else {
                    1
                };
                dp[i][j] = (dp[i - 1][j] + 1)
                    .min(dp[i][j - 1] + 1)
                    .min(dp[i - 1][j - 1] + cost);
            }
        }
        dp[a_chars.len()][b_chars.len()]
    };
    let limit = (name.chars().count() as f64 / 3.0).max(1.0);
    let mut seen: Vec<String> = Vec::new();
    let mut close: Vec<String> = Vec::new();
    for candidate in candidates {
        if seen.contains(candidate) {
            continue;
        }
        seen.push(candidate.clone());
        if (distance(name, candidate) as f64) <= limit {
            close.push(candidate.clone());
        }
    }
    if close.len() == 1 {
        format!("もしかして {} ですか。", close[0])
    } else {
        String::new()
    }
}

// 📌 JSONの読み取り（外部クレートなしの自前実装）
struct JsonParser {
    chars: Vec<char>,
    pos: usize,
}

impl JsonParser {
    // 💡 入力全体を1つの値として読む
    fn parse(text: &str) -> Result<Value, String> {
        let mut parser = JsonParser {
            chars: text.chars().collect(),
            pos: 0,
        };
        parser.skip_ws();
        let value = parser.value(0)?;
        parser.skip_ws();
        if parser.pos != parser.chars.len() {
            return Err(parser.error("末尾に余分な文字があります"));
        }
        Ok(value)
    }

    // 💡 位置付きの日本語エラー
    fn error(&self, message: &str) -> String {
        format!("{}（{}文字目）", message, self.pos + 1)
    }

    // 💡 空白を飛ばす
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], ' ' | '\t' | '\n' | '\r')
        {
            self.pos += 1;
        }
    }

    // 💡 次の文字を見る（消費しない）
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).cloned()
    }

    // 💡 期待した文字を消費する
    fn expect(&mut self, expected: char) -> Result<(), String> {
        if self.peek() == Some(expected) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error(&format!("{} が必要です", expected)))
        }
    }

    // 💡 値を1つ読む
    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err(self.error("入れ子が深すぎます"));
        }
        match self.peek() {
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('"') => Ok(Value::Str(self.string()?)),
            Some('t') => self.keyword("true", Value::Bool(true)),
            Some('f') => self.keyword("false", Value::Bool(false)),
            Some('n') => self.keyword("null", Value::Null),
            Some('-') => self.number(),
            Some(ch) if ch.is_ascii_digit() => self.number(),
            _ => Err(self.error("値を読めません")),
        }
    }

    // 💡 true / false / null を読む
    fn keyword(
        &mut self,
        word: &str,
        value: Value,
    ) -> Result<Value, String> {
        for expected in word.chars() {
            if self.peek() != Some(expected) {
                return Err(self.error("値を読めません"));
            }
            self.pos += 1;
        }
        Ok(value)
    }

    // 💡 レコードを読む
    fn object(&mut self, depth: usize) -> Result<Value, String> {
        self.expect('{')?;
        let result = Value::empty_object();
        self.skip_ws();
        if self.peek() == Some('}') {
            self.pos += 1;
            return Ok(result);
        }
        loop {
            self.skip_ws();
            if self.peek() != Some('"') {
                return Err(self.error("キーは文字列にしてください"));
            }
            let key = self.string()?;
            self.skip_ws();
            self.expect(':')?;
            self.skip_ws();
            let value = self.value(depth + 1)?;
            result.set(&key, value);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                Some('}') => {
                    self.pos += 1;
                    return Ok(result);
                }
                _ => return Err(self.error(", か } が必要です")),
            }
        }
    }

    // 💡 リストを読む
    fn array(&mut self, depth: usize) -> Result<Value, String> {
        self.expect('[')?;
        let mut items: Vec<Value> = Vec::new();
        self.skip_ws();
        if self.peek() == Some(']') {
            self.pos += 1;
            return Ok(Value::list(items));
        }
        loop {
            self.skip_ws();
            items.push(self.value(depth + 1)?);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                Some(']') => {
                    self.pos += 1;
                    return Ok(Value::list(items));
                }
                _ => return Err(self.error(", か ] が必要です")),
            }
        }
    }

    // 💡 文字列を読む（エスケープとサロゲートペアを含む）
    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut result = String::new();
        loop {
            let ch = match self.peek() {
                Some(ch) => ch,
                None => return Err(self.error("文字列が終わっていません")),
            };
            self.pos += 1;
            match ch {
                '"' => return Ok(result),
                '\\' => {
                    let escaped = match self.peek() {
                        Some(ch) => ch,
                        None => {
                            return Err(
                                self.error("文字列が終わっていません")
                            )
                        }
                    };
                    self.pos += 1;
                    match escaped {
                        '"' => result.push('"'),
                        '\\' => result.push('\\'),
                        '/' => result.push('/'),
                        'b' => result.push('\u{0008}'),
                        'f' => result.push('\u{000c}'),
                        'n' => result.push('\n'),
                        'r' => result.push('\r'),
                        't' => result.push('\t'),
                        'u' => result.push(self.unicode_escape()?),
                        _ => {
                            return Err(
                                self.error("エスケープが正しくありません")
                            )
                        }
                    }
                }
                ch if (ch as u32) < 0x20 => {
                    return Err(
                        self.error("文字列に制御文字は直接書けません")
                    )
                }
                ch => result.push(ch),
            }
        }
    }

    // 💡 \uXXXX を読む（サロゲートペアは1文字にまとめる）
    fn unicode_escape(&mut self) -> Result<char, String> {
        let first = self.hex4()?;
        if (0xd800..0xdc00).contains(&first) {
            // 💡 上位サロゲートの次は下位サロゲートが続くはず
            if self.peek() == Some('\\')
                && self.chars.get(self.pos + 1).cloned() == Some('u')
            {
                self.pos += 2;
                let second = self.hex4()?;
                if (0xdc00..0xe000).contains(&second) {
                    let code = 0x10000
                        + ((first - 0xd800) << 10)
                        + (second - 0xdc00);
                    return Ok(char::from_u32(code)
                        .unwrap_or('\u{fffd}'));
                }
                return Ok('\u{fffd}');
            }
            return Ok('\u{fffd}');
        }
        Ok(char::from_u32(first).unwrap_or('\u{fffd}'))
    }

    // 💡 16進数4桁を読む
    fn hex4(&mut self) -> Result<u32, String> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let ch = match self.peek() {
                Some(ch) => ch,
                None => {
                    return Err(self.error("\\u の後ろは16進数4桁です"))
                }
            };
            let digit = match ch.to_digit(16) {
                Some(digit) => digit,
                None => {
                    return Err(self.error("\\u の後ろは16進数4桁です"))
                }
            };
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    // 💡 数値を読む（JSONの文法どおりに限る）
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        match self.peek() {
            Some('0') => {
                self.pos += 1;
            }
            Some(ch) if ('1'..='9').contains(&ch) => {
                while matches!(self.peek(), Some(ch) if ch.is_ascii_digit())
                {
                    self.pos += 1;
                }
            }
            _ => return Err(self.error("数値を読めません")),
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(ch) if ch.is_ascii_digit()) {
                return Err(self.error("数値を読めません"));
            }
            while matches!(self.peek(), Some(ch) if ch.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(ch) if ch.is_ascii_digit()) {
                return Err(self.error("数値を読めません"));
            }
            while matches!(self.peek(), Some(ch) if ch.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let text: String =
            self.chars[start..self.pos].iter().collect();
        match text.parse::<f64>() {
            Ok(value) => Ok(Value::Num(value)),
            Err(_) => Err(self.error("数値を読めません")),
        }
    }
}

// 📌 JSONの書き出し（UTF-8でそのまま出す）
// 💡 値をJSON文字列にする
fn to_json(value: &Value) -> Result<String, String> {
    let mut out = String::new();
    write_json(value, &mut out, 0)?;
    Ok(out)
}

// 💡 値をJSONとして書き足す
fn write_json(
    value: &Value,
    out: &mut String,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_DEPTH {
        return Err("入れ子が深すぎるためJSONにできません。".to_string());
    }
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Num(number) => {
            if number.is_finite() {
                out.push_str(&format_number(*number));
            } else {
                out.push_str("null");
            }
        }
        Value::Str(text) => write_json_string(text, out),
        Value::List(items) => {
            out.push('[');
            for (index, item) in items.borrow().iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_json(item, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Object(entries) => {
            out.push('{');
            for (index, (name, item)) in
                entries.borrow().iter().enumerate()
            {
                if index > 0 {
                    out.push(',');
                }
                write_json_string(name, out);
                out.push(':');
                write_json(item, out, depth + 1)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

// 💡 文字列をJSONとして書き足す
fn write_json_string(text: &str, out: &mut String) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
}

// 📌 制御の流れとエラー
#[derive(Debug)]
enum Flow {
    Error(String),
    Stop,
    Break,
    Continue,
    Return(Value),
    Throw(Value),
}

type VmResult<T> = Result<T, Flow>;

// 💡 日本語エラーで止める
fn fail<T>(message: String) -> VmResult<T> {
    Err(Flow::Error(message))
}

// 💡 終了時に表示する文にする
fn flow_message(flow: &Flow) -> String {
    match flow {
        Flow::Error(message) => message.clone(),
        Flow::Stop => "stopで止まりました。".to_string(),
        Flow::Break => "breakはループの中で使ってください。".to_string(),
        Flow::Continue => {
            "continueはループの中で使ってください。".to_string()
        }
        Flow::Return(_) => {
            "returnは関数の中で使ってください。".to_string()
        }
        Flow::Throw(value) => {
            format!("throwされた値です: {}", to_text(value))
        }
    }
}

// 📌 IRの項目を読む補助
// 💡 項目を読む（なければNull）
fn field(value: &Value, key: &str) -> Value {
    value.get(key).unwrap_or(Value::Null)
}

// 💡 文字列の項目を読む
fn str_field(value: &Value, key: &str) -> String {
    field(value, key).as_text()
}

// 💡 真偽の項目を読む
fn bool_field(value: &Value, key: &str) -> bool {
    field(value, key).truthy()
}

// 💡 リストの項目を読む
fn list_field(value: &Value, key: &str) -> Vec<Value> {
    field(value, key).items()
}

// 💡 行番号を読む
fn line_of(value: &Value) -> usize {
    match field(value, "line").as_num() {
        Some(line) if line >= 1.0 => line as usize,
        _ => 1,
    }
}

// 💡 チャンネル・メッセージ等の対象をid/name/文字列化で表す
fn target_label(value: &Value) -> Value {
    if value.is_object() {
        let id = field(value, "id");
        if !matches!(id, Value::Null) {
            return Value::Str(to_text(&id));
        }
        let name = field(value, "name");
        if !matches!(name, Value::Null) {
            return Value::Str(to_text(&name));
        }
        return Value::Null;
    }
    Value::Str(to_text(value))
}

// 📌 変数の置き場（順序を保つ）
type Scope = Vec<(String, Value)>;

// 💡 変数を読む
fn scope_get(scope: &Scope, name: &str) -> Option<Value> {
    scope
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
}

// 💡 変数を書く
fn scope_set(scope: &mut Scope, name: &str, value: Value) {
    for pair in scope.iter_mut() {
        if pair.0 == name {
            pair.1 = value;
            return;
        }
    }
    scope.push((name.to_string(), value));
}

// 📌 実行系（VM）
struct Vm {
    ir: Value,
    actions: Vec<Value>,
    steps: usize,
    depth: usize,
    functions: HashMap<String, Value>,
    store_data: Value,
    store_path: Option<PathBuf>,
}

impl Vm {
    // 💡 IRを確かめて実行系を作る（未知の版は拒否する）
    fn new(ir: Value, store_path: Option<PathBuf>) -> Result<Vm, String> {
        let format = str_field(&ir, "format");
        if format != IR_FORMAT {
            return Err(format!(
                "中間表現の形式が違います: {}",
                format
            ));
        }
        let version = field(&ir, "version");
        let supported = match version.as_num() {
            Some(number) => SUPPORTED_IR_VERSIONS
                .iter()
                .any(|supported| number == *supported as f64),
            None => false,
        };
        if !supported {
            return Err(format!(
                "中間表現の版に対応していません: {}（対応: 1, 2, 3, 4）。\
                 saba compile で作り直してください。",
                to_text(&version)
            ));
        }
        let mut functions: HashMap<String, Value> = HashMap::new();
        for function in list_field(&ir, "functions") {
            functions.insert(str_field(&function, "name"), function);
        }
        // 💡 storeは実行系が保持する。保存先はホスト指定時のみ
        let mut store_data = Value::empty_object();
        if let Some(path) = &store_path {
            if path.exists() {
                let raw = fs::read(path).map_err(|_| {
                    "storeの保存ファイルを読めません。\
                     壊れている場合は退避してから再実行してください。"
                        .to_string()
                })?;
                let text = String::from_utf8(raw).map_err(|_| {
                    "storeの保存ファイルを読めません。\
                     壊れている場合は退避してから再実行してください。"
                        .to_string()
                })?;
                let parsed =
                    JsonParser::parse(text.trim_start_matches('\u{feff}'))
                        .map_err(|_| {
                            "storeの保存ファイルを読めません。\
                             壊れている場合は退避してから再実行してください。"
                                .to_string()
                        })?;
                if !parsed.is_object() {
                    return Err(
                        "storeの保存ファイルを読めません。\
                         壊れている場合は退避してから再実行してください。"
                            .to_string(),
                    );
                }
                store_data = parsed;
            }
        }
        let vm = Vm {
            ir,
            actions: Vec::new(),
            steps: 0,
            depth: 0,
            functions,
            store_data,
            store_path,
        };
        // 💡 履歴と未実行リマインダーもホスト指定ファイルへ残す
        vm.histories();
        vm.pending_reminders();
        Ok(vm)
    }

    // 💡 IRの節（commands等）を読む
    fn section(&self, name: &str) -> Vec<Value> {
        list_field(&self.ir, name)
    }

    // 💡 履歴の置き場を用意する
    fn histories(&self) -> Value {
        match self.store_data.get("__histories__") {
            Some(value) if value.is_object() => value,
            _ => {
                let value = Value::empty_object();
                self.store_data.set("__histories__", value.clone());
                value
            }
        }
    }

    // 💡 未実行リマインダーの置き場を用意する
    fn pending_reminders(&self) -> Value {
        match self.store_data.get("__reminders__") {
            Some(value) if value.is_list() => value,
            _ => {
                let value = Value::list(Vec::new());
                self.store_data.set("__reminders__", value.clone());
                value
            }
        }
    }

    // 💡 未実行リマインダーを差し替える
    fn set_pending_reminders(&self, value: Value) {
        self.store_data.set("__reminders__", value);
    }

    // 💡 storeの保存先（メンバー・サーバー・全体）
    fn store_for(
        &self,
        scope_name: &str,
        context: &Value,
        member_id: Option<Value>,
        guild_id: Option<Value>,
    ) -> VmResult<Value> {
        let decl = self
            .section("stores")
            .into_iter()
            .find(|store| str_field(store, "scope") == scope_name);
        let decl = match decl {
            Some(decl) => decl,
            None => {
                return fail(format!(
                    "{} のstoreが宣言されていません。\
                     store {} {{ ... }} を追加してください。",
                    scope_name, scope_name
                ))
            }
        };
        let id_text = |explicit: Option<Value>,
                       owners: &[&str],
                       fallback: &str|
         -> String {
            if let Some(value) = explicit {
                if !matches!(value, Value::Null) {
                    return to_text(&value);
                }
            }
            for owner in owners {
                let id = field(&field(context, owner), "id");
                if !matches!(id, Value::Null) {
                    return to_text(&id);
                }
            }
            fallback.to_string()
        };
        let guild_text =
            id_text(guild_id, &["guild"], "dry-run-guild");
        let member_text =
            id_text(member_id, &["member", "author"], "dry-run-member");
        let key = if scope_name == "global" {
            "global".to_string()
        } else if scope_name == "guild" {
            format!("guild:{}", guild_text)
        } else {
            format!("member:{}:{}", guild_text, member_text)
        };
        let bucket = match self.store_data.get(&key) {
            Some(value) if value.is_object() => value,
            _ => {
                let value = Value::empty_object();
                self.store_data.set(&key, value.clone());
                value
            }
        };
        for field_decl in list_field(&decl, "fields") {
            let name = str_field(&field_decl, "name");
            if bucket.get(&name).is_none() {
                let default = if bool_field(&field_decl, "has_default") {
                    field(&field_decl, "default").deep_clone()
                } else {
                    Value::Null
                };
                bucket.set(&name, default);
            }
        }
        Ok(bucket)
    }

    // 💡 文脈とstoreを変数の置き場にする
    fn scope(&self, context: &Value) -> VmResult<Scope> {
        let mut scope: Scope = Vec::new();
        for (name, value) in context.entries() {
            scope_set(&mut scope, &name, value);
        }
        scope_set(&mut scope, "__context__", context.clone());
        for store in self.section("stores") {
            let scope_name = str_field(&store, "scope");
            let bucket =
                self.store_for(&scope_name, context, None, None)?;
            scope_set(
                &mut scope,
                &format!("{}_store", scope_name),
                bucket,
            );
        }
        Ok(scope)
    }

    // 🔐 保存先はホストが指定した場合だけ書く（プログラムからは見えない）
    fn save_store(&self) -> VmResult<()> {
        let path = match &self.store_path {
            Some(path) => path.clone(),
            None => return Ok(()),
        };
        let text = match to_json(&self.store_data) {
            Ok(text) => text,
            Err(message) => return fail(message),
        };
        #[cfg(unix)]
        let result = {
            use std::io::Write as _;
            use std::os::unix::fs::OpenOptionsExt as _;
            fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&path)
                .and_then(|mut file| file.write_all(text.as_bytes()))
        };
        #[cfg(not(unix))]
        let result = fs::write(&path, text.as_bytes());
        match result {
            Ok(()) => Ok(()),
            Err(_) => fail(
                "storeの保存ファイルへ書けません。\
                 保存先の権限を確認してください。"
                    .to_string(),
            ),
        }
    }

    // 💡 実接続側用: イベントごとにアクションと命令数を戻す
    // 🔐 命令数上限10000はイベント単位で維持する
    // 💡 dry-run単体では未使用のためdead_codeを許可する
    #[allow(dead_code)]
    fn reset_for_event(&mut self) {
        self.actions.clear();
        self.steps = 0;
    }

    // 💡 ハンドラを実行する
    fn run_handler(
        &mut self,
        event: &str,
        context: &Value,
        target_id: Option<&str>,
    ) -> VmResult<()> {
        for handler in self.section("handlers") {
            if str_field(&handler, "event") != event {
                continue;
            }
            if let Some(target) = target_id {
                if str_field(&handler, "target_id") != target {
                    continue;
                }
            }
            let mut scope = self.scope(context)?;
            self.run_body(&list_field(&handler, "body"), &mut scope)?;
        }
        self.save_store()
    }

    // 💡 モーダルの送信を実行する
    fn run_modal(
        &mut self,
        modal_id: &str,
        values: &Value,
        context: &Value,
    ) -> VmResult<()> {
        let merged = Value::empty_object();
        for (name, value) in context.entries() {
            merged.set(&name, value);
        }
        for (name, value) in values.entries() {
            merged.set(&name, value);
        }
        self.run_handler("modal", &merged, Some(modal_id))
    }

    // 💡 定時実行を1件実行する
    fn run_schedule(
        &mut self,
        name: &str,
        context: &Value,
    ) -> VmResult<()> {
        let schedules = self.section("schedules");
        let names: Vec<String> = schedules
            .iter()
            .map(|schedule| str_field(schedule, "name"))
            .collect();
        for schedule in schedules {
            if str_field(&schedule, "name") != name {
                continue;
            }
            let mut scope = self.scope(context)?;
            self.run_body(&list_field(&schedule, "body"), &mut scope)?;
            return self.save_store();
        }
        fail(format!(
            "scheduleがありません: {}。{}",
            name,
            suggestion(name, &names)
        ))
    }

    // 💡 コマンドのオプションを変数の置き場へ入れる
    fn apply_options(
        &self,
        command: &Value,
        options: &Value,
        scope: &mut Scope,
    ) {
        for option in list_field(command, "options") {
            let name = str_field(&option, "name");
            if let Some(value) = options.get(&name) {
                scope_set(scope, &name, value);
            } else if bool_field(&option, "has_default") {
                scope_set(scope, &name, field(&option, "default"));
            }
        }
    }

    // 💡 スラッシュコマンドを実行する
    fn run_command(
        &mut self,
        name: &str,
        options: &Value,
        context: &Value,
    ) -> VmResult<()> {
        let commands = self.section("commands");
        let mut names: Vec<String> = Vec::new();
        for command in commands {
            let mut path: Vec<String> = list_field(&command, "path")
                .iter()
                .map(|part| to_text(part))
                .collect();
            if path.is_empty() {
                path.push(str_field(&command, "name"));
            }
            let qualified = path.join(" ");
            names.push(qualified.clone());
            if qualified != name && str_field(&command, "name") != name {
                continue;
            }
            let mut scope = self.scope(context)?;
            self.apply_options(&command, options, &mut scope);
            self.run_body(&list_field(&command, "body"), &mut scope)?;
            return self.save_store();
        }
        fail(format!(
            "コマンドがありません: {}。{}",
            name,
            suggestion(name, &names)
        ))
    }

    // 💡 コンテキストメニューを実行する
    fn run_context_menu(
        &mut self,
        name: &str,
        kind: Option<&str>,
        context: &Value,
    ) -> VmResult<()> {
        let menus = self.section("context_menus");
        let names: Vec<String> = menus
            .iter()
            .map(|menu| str_field(menu, "name"))
            .collect();
        for menu in menus {
            if str_field(&menu, "name") != name {
                continue;
            }
            if let Some(kind) = kind {
                if str_field(&menu, "kind") != kind {
                    continue;
                }
            }
            let mut scope = self.scope(context)?;
            self.run_body(&list_field(&menu, "body"), &mut scope)?;
            return self.save_store();
        }
        fail(format!(
            "コンテキストメニューがありません: {}。{}",
            name,
            suggestion(name, &names)
        ))
    }

    // 💡 プレフィックスコマンドを実行する
    fn run_prefix_command(
        &mut self,
        name: &str,
        options: &Value,
        context: &Value,
    ) -> VmResult<()> {
        let commands = self.section("prefix_commands");
        let mut names: Vec<String> = Vec::new();
        for command in commands {
            names.push(str_field(&command, "name"));
            let mut matched = str_field(&command, "name") == name;
            for alias in list_field(&command, "aliases") {
                names.push(to_text(&alias));
                if to_text(&alias) == name {
                    matched = true;
                }
            }
            if !matched {
                continue;
            }
            let mut scope = self.scope(context)?;
            self.apply_options(&command, options, &mut scope);
            self.run_body(&list_field(&command, "body"), &mut scope)?;
            return self.save_store();
        }
        fail(format!(
            "プレフィックスコマンドがありません: {}。{}",
            name,
            suggestion(name, &names)
        ))
    }

    // 💡 リマインダーを1件実行する
    fn run_reminder(
        &mut self,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<()> {
        let reminders = self.section("reminders");
        let names: Vec<String> = reminders
            .iter()
            .map(|reminder| str_field(reminder, "name"))
            .collect();
        for reminder in reminders {
            if str_field(&reminder, "name") != name {
                continue;
            }
            let mut scope = self.scope(context)?;
            for (index, param) in
                list_field(&reminder, "params").iter().enumerate()
            {
                let value = args
                    .get(index)
                    .cloned()
                    .unwrap_or(Value::Null);
                scope_set(&mut scope, &to_text(param), value);
            }
            self.run_body(&list_field(&reminder, "body"), &mut scope)?;
            return self.save_store();
        }
        fail(format!(
            "reminderがありません: {}。{}",
            name,
            suggestion(name, &names)
        ))
    }

    // 💡 本体を実行する（stopで終わる）
    fn run_body(
        &mut self,
        body: &[Value],
        scope: &mut Scope,
    ) -> VmResult<()> {
        match self.run_stmts(body, scope) {
            Ok(()) => Ok(()),
            Err(Flow::Stop) => Ok(()),
            Err(flow) => Err(flow),
        }
    }

    // 💡 文を順に実行する
    fn run_stmts(
        &mut self,
        body: &[Value],
        scope: &mut Scope,
    ) -> VmResult<()> {
        for stmt in body {
            self.stmt(stmt, scope)?;
        }
        Ok(())
    }

    // 🔐 命令数上限（無限ループは日本語エラーで止める）
    fn tick(&mut self, line: usize) -> VmResult<()> {
        self.steps += 1;
        if self.steps > MAX_STEPS {
            return fail(format!(
                "実行が長すぎるため止めました（命令数上限 {}）。\
                 ループの条件を確認してください。（{}行目）",
                MAX_STEPS, line
            ));
        }
        Ok(())
    }

    // 💡 式の項目を評価する（項目が無ければNone）
    fn eval_field(
        &mut self,
        owner: &Value,
        key: &str,
        scope: &mut Scope,
    ) -> VmResult<Option<Value>> {
        match owner.get(key) {
            Some(expr) if !matches!(expr, Value::Null) => {
                Ok(Some(self.expr(&expr, scope)?))
            }
            _ => Ok(None),
        }
    }

    // 💡 Embed・ボタン等のペイロードを作る
    fn payload(
        &mut self,
        raw: &Value,
        scope: &mut Scope,
    ) -> VmResult<Option<Value>> {
        if !raw.is_object() {
            return Ok(None);
        }
        let allow = list_field(raw, "allow_mentions");
        let mut embeds: Vec<Value> = Vec::new();
        for embed in list_field(raw, "embeds") {
            let item = Value::empty_object();
            for pair in list_field(&embed, "items") {
                let parts = pair.items();
                if parts.len() < 2 {
                    continue;
                }
                let evaluated = self.expr(&parts[1], scope)?;
                let value = match &evaluated {
                    Value::Str(text) => Value::Str(
                        neutralize_mentions(text, &allow),
                    ),
                    other => other.clone(),
                };
                item.set(&to_text(&parts[0]), value);
            }
            let mut fields: Vec<Value> = Vec::new();
            for embed_field in list_field(&embed, "fields") {
                let name = self
                    .eval_field(&embed_field, "name", scope)?
                    .unwrap_or(Value::Null);
                let value = self
                    .eval_field(&embed_field, "value", scope)?
                    .unwrap_or(Value::Null);
                fields.push(Value::object(vec![
                    (
                        "name".to_string(),
                        Value::Str(neutralize_mentions(
                            &to_text(&name),
                            &allow,
                        )),
                    ),
                    (
                        "value".to_string(),
                        Value::Str(neutralize_mentions(
                            &to_text(&value),
                            &allow,
                        )),
                    ),
                    (
                        "inline".to_string(),
                        Value::Bool(bool_field(
                            &embed_field,
                            "inline",
                        )),
                    ),
                ]));
            }
            item.set("fields", Value::list(fields));
            embeds.push(item);
        }
        let mut buttons: Vec<Value> = Vec::new();
        for button in list_field(raw, "buttons") {
            let label = self
                .eval_field(&button, "label", scope)?
                .unwrap_or(Value::Null);
            let url = self
                .eval_field(&button, "url", scope)?
                .unwrap_or(Value::Null);
            let emoji = self
                .eval_field(&button, "emoji", scope)?
                .unwrap_or(Value::Null);
            let style = str_field(&button, "style");
            buttons.push(Value::object(vec![
                ("id".to_string(), Value::Str(str_field(&button, "id"))),
                (
                    "label".to_string(),
                    Value::Str(neutralize_mentions(
                        &to_text(&label),
                        &allow,
                    )),
                ),
                (
                    "style".to_string(),
                    Value::Str(if style.is_empty() {
                        "primary".to_string()
                    } else {
                        style
                    }),
                ),
                ("url".to_string(), url),
                ("emoji".to_string(), emoji),
                (
                    "disabled".to_string(),
                    Value::Bool(bool_field(&button, "disabled")),
                ),
                (
                    "persistent".to_string(),
                    Value::Bool(bool_field(&button, "persistent")),
                ),
            ]));
        }
        // 💡 選択メニュー（IR v4）。キー順はNode.js実行系にそろえる
        let mut selects: Vec<Value> = Vec::new();
        for select in list_field(raw, "selects") {
            let placeholder = match self
                .eval_field(&select, "placeholder", scope)?
            {
                Some(value) => Value::Str(neutralize_mentions(
                    &to_text(&value),
                    &allow,
                )),
                None => Value::Null,
            };
            let mut options: Vec<Value> = Vec::new();
            for option in list_field(&select, "options") {
                let value = self
                    .eval_field(&option, "value", scope)?
                    .unwrap_or(Value::Null);
                let label = self
                    .eval_field(&option, "label", scope)?
                    .unwrap_or(Value::Null);
                let description = match self
                    .eval_field(&option, "description", scope)?
                {
                    Some(value) => Value::Str(neutralize_mentions(
                        &to_text(&value),
                        &allow,
                    )),
                    None => Value::Null,
                };
                let emoji = self
                    .eval_field(&option, "emoji", scope)?
                    .unwrap_or(Value::Null);
                options.push(Value::object(vec![
                    ("value".to_string(), value),
                    (
                        "label".to_string(),
                        Value::Str(neutralize_mentions(
                            &to_text(&label),
                            &allow,
                        )),
                    ),
                    ("description".to_string(), description),
                    ("emoji".to_string(), emoji),
                    (
                        "default".to_string(),
                        Value::Bool(bool_field(&option, "default")),
                    ),
                ]));
            }
            let kind = str_field(&select, "kind");
            let min_values = field(&select, "min_values");
            let max_values = field(&select, "max_values");
            let default = self
                .eval_field(&select, "default", scope)?
                .unwrap_or(Value::Null);
            selects.push(Value::object(vec![
                ("id".to_string(), Value::Str(str_field(&select, "id"))),
                (
                    "kind".to_string(),
                    Value::Str(if kind.is_empty() {
                        "string".to_string()
                    } else {
                        kind
                    }),
                ),
                ("placeholder".to_string(), placeholder),
                ("options".to_string(), Value::list(options)),
                (
                    "min_values".to_string(),
                    if matches!(min_values, Value::Null) {
                        Value::Num(1.0)
                    } else {
                        min_values
                    },
                ),
                (
                    "max_values".to_string(),
                    if matches!(max_values, Value::Null) {
                        Value::Num(1.0)
                    } else {
                        max_values
                    },
                ),
                (
                    "disabled".to_string(),
                    Value::Bool(bool_field(&select, "disabled")),
                ),
                (
                    "persistent".to_string(),
                    Value::Bool(bool_field(&select, "persistent")),
                ),
                (
                    "channel_types".to_string(),
                    match select.get("channel_types") {
                        Some(types) if types.is_list() => types,
                        _ => Value::list(Vec::new()),
                    },
                ),
                ("default".to_string(), default),
            ]));
        }
        // 💡 投票（IR v4）
        let poll_raw = field(raw, "poll");
        let poll = if poll_raw.is_object() {
            let question = match self
                .eval_field(&poll_raw, "question", scope)?
            {
                Some(value) => Value::Str(neutralize_mentions(
                    &to_text(&value),
                    &allow,
                )),
                None => Value::Null,
            };
            let mut answers: Vec<Value> = Vec::new();
            for answer in list_field(&poll_raw, "answers") {
                let text = self
                    .eval_field(&answer, "text", scope)?
                    .unwrap_or(Value::Null);
                let emoji = self
                    .eval_field(&answer, "emoji", scope)?
                    .unwrap_or(Value::Null);
                answers.push(Value::object(vec![
                    (
                        "text".to_string(),
                        Value::Str(neutralize_mentions(
                            &to_text(&text),
                            &allow,
                        )),
                    ),
                    ("emoji".to_string(), emoji),
                ]));
            }
            let duration = self
                .eval_field(&poll_raw, "duration_hours", scope)?
                .unwrap_or(Value::Null);
            Value::object(vec![
                ("question".to_string(), question),
                ("answers".to_string(), Value::list(answers)),
                ("duration_hours".to_string(), duration),
                (
                    "multiple".to_string(),
                    Value::Bool(bool_field(&poll_raw, "multiple")),
                ),
            ])
        } else {
            Value::Null
        };
        let content = match self.eval_field(raw, "content", scope)? {
            Some(value) => Value::Str(neutralize_mentions(
                &to_text(&value),
                &allow,
            )),
            None => Value::Null,
        };
        // 💡 返信参照・ステッカー・メディアURL（IR v4）
        let reference = self
            .eval_field(raw, "reference", scope)?
            .unwrap_or(Value::Null);
        let mut stickers: Vec<Value> = Vec::new();
        for sticker in list_field(raw, "stickers") {
            stickers.push(self.expr(&sticker, scope)?);
        }
        let mut media_urls: Vec<Value> = Vec::new();
        for media in list_field(raw, "media_urls") {
            let parts = media.items();
            if parts.len() < 2 {
                continue;
            }
            let url = self.expr(&parts[1], scope)?;
            media_urls.push(Value::list(vec![
                parts[0].clone(),
                Value::Str(to_text(&url)),
            ]));
        }
        // 💡 ページ送り（各ページは本文とEmbed）
        let mut pages: Vec<Value> = Vec::new();
        for page in list_field(raw, "pages") {
            let page_content = match self
                .eval_field(&page, "content", scope)?
            {
                Some(value) => Value::Str(neutralize_mentions(
                    &to_text(&value),
                    &allow,
                )),
                None => Value::Null,
            };
            let page_raw = Value::object(vec![
                (
                    "embeds".to_string(),
                    match page.get("embeds") {
                        Some(embeds) => embeds,
                        None => Value::list(Vec::new()),
                    },
                ),
                (
                    "allow_mentions".to_string(),
                    Value::list(allow.clone()),
                ),
            ]);
            let page_payload = self.payload(&page_raw, scope)?;
            let page_embeds = match &page_payload {
                Some(value) => field(value, "embeds"),
                None => Value::list(Vec::new()),
            };
            pages.push(Value::object(vec![
                ("content".to_string(), page_content),
                ("embeds".to_string(), page_embeds),
            ]));
        }
        let mut targets: Vec<Value> = Vec::new();
        for target in list_field(raw, "allow_targets") {
            targets.push(self.expr(&target, scope)?);
        }
        Ok(Some(Value::object(vec![
            ("content".to_string(), content),
            ("embeds".to_string(), Value::list(embeds)),
            ("buttons".to_string(), Value::list(buttons)),
            ("selects".to_string(), Value::list(selects)),
            ("poll".to_string(), poll),
            ("reference".to_string(), reference),
            ("stickers".to_string(), Value::list(stickers)),
            ("media_urls".to_string(), Value::list(media_urls)),
            ("pages".to_string(), Value::list(pages)),
            ("timeout".to_string(), field(raw, "timeout")),
            (
                "owner_only".to_string(),
                Value::Bool(bool_field(raw, "owner_only")),
            ),
            // 🔕 silentは通知抑制の指定（欠落・falseは通常送信）
            (
                "silent".to_string(),
                Value::Bool(bool_field(raw, "silent")),
            ),
            ("allow_mentions".to_string(), Value::list(allow)),
            ("allow_targets".to_string(), Value::list(targets)),
        ])))
    }

    // 💡 メッセージ系アクションを作る
    fn message_action(
        &mut self,
        kind: &str,
        stmt: &Value,
        scope: &mut Scope,
    ) -> VmResult<Value> {
        let payload = self.payload(&field(stmt, "payload"), scope)?;
        let text = match &payload {
            Some(payload_value)
                if !matches!(
                    field(payload_value, "content"),
                    Value::Null
                ) =>
            {
                to_text(&field(payload_value, "content"))
            }
            _ => match self.eval_field(stmt, "value", scope)? {
                Some(value) => {
                    let allow = match &payload {
                        Some(payload_value) => {
                            list_field(payload_value, "allow_mentions")
                        }
                        None => Vec::new(),
                    };
                    neutralize_mentions(&to_text(&value), &allow)
                }
                None => String::new(),
            },
        };
        let action = Value::object(vec![
            ("kind".to_string(), Value::Str(kind.to_string())),
            ("text".to_string(), Value::Str(text)),
        ]);
        if let Some(payload_value) = payload {
            // 💡 キーの順序を他実行系にそろえる
            let ordered = Value::object(vec![
                ("kind".to_string(), field(&action, "kind")),
                ("text".to_string(), field(&action, "text")),
                ("payload".to_string(), payload_value.clone()),
                ("embeds".to_string(), field(&payload_value, "embeds")),
                (
                    "buttons".to_string(),
                    field(&payload_value, "buttons"),
                ),
                (
                    "selects".to_string(),
                    field(&payload_value, "selects"),
                ),
                ("poll".to_string(), field(&payload_value, "poll")),
                ("pages".to_string(), field(&payload_value, "pages")),
            ]);
            return Ok(ordered);
        }
        Ok(action)
    }
}

// 📌 文の実行
impl Vm {
    // 💡 代入演算子（= / += / -= / *= / /=）を共通で処理する
    fn apply_assign(
        &self,
        current: Value,
        value: Value,
        op: &str,
    ) -> VmResult<Value> {
        if op == "=" || op.is_empty() {
            return Ok(value);
        }
        let base = if matches!(current, Value::Null) {
            Value::Num(0.0)
        } else {
            current
        };
        match op {
            "+=" => self.plus(&base, &value),
            "-=" | "*=" | "/=" => {
                self.arithmetic(&base, &value, op.trim_end_matches('='))
            }
            _ => fail(format!("代入演算子に対応していません: {}", op)),
        }
    }

    // 💡 足し算（文字列とリストの連結を含む）
    fn plus(&self, left: &Value, right: &Value) -> VmResult<Value> {
        match (left, right) {
            (Value::Str(_), _) | (_, Value::Str(_)) => Ok(Value::Str(
                format!("{}{}", to_text(left), to_text(right)),
            )),
            (Value::List(_), Value::List(_)) => {
                let mut items = left.items();
                items.extend(right.items());
                Ok(Value::list(items))
            }
            _ => self.arithmetic(left, right, "+"),
        }
    }

    // 💡 数値の四則演算と剰余
    fn arithmetic(
        &self,
        left: &Value,
        right: &Value,
        op: &str,
    ) -> VmResult<Value> {
        let a = match left.as_num() {
            Some(value) => value,
            None => {
                return fail(format!(
                    "数値でない値に {} は使えません。\
                     number() で数値にしてください。",
                    op
                ))
            }
        };
        let b = match right.as_num() {
            Some(value) => value,
            None => {
                return fail(format!(
                    "数値でない値に {} は使えません。\
                     number() で数値にしてください。",
                    op
                ))
            }
        };
        let result = match op {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => {
                if b == 0.0 {
                    return fail("0で割れません。".to_string());
                }
                a / b
            }
            "%" => {
                if b == 0.0 {
                    return fail("0で割れません。".to_string());
                }
                a % b
            }
            _ => {
                return fail(format!(
                    "中間表現の演算子に対応していません: {}",
                    op
                ))
            }
        };
        Ok(Value::Num(result))
    }

    // 💡 文を1つ実行する
    fn stmt(&mut self, stmt: &Value, scope: &mut Scope) -> VmResult<()> {
        let line = line_of(stmt);
        self.tick(line)?;
        let op = str_field(stmt, "op");
        match op.as_str() {
            "reply" | "update" | "followup" => {
                let action = self.message_action(&op, stmt, scope)?;
                action.set(
                    "ephemeral",
                    Value::Bool(bool_field(stmt, "ephemeral")),
                );
                self.actions.push(action);
                Ok(())
            }
            "log" => {
                let value = self
                    .eval_field(stmt, "value", scope)?
                    .unwrap_or(Value::Null);
                let level = str_field(stmt, "level");
                self.actions.push(Value::object(vec![
                    ("kind".to_string(), Value::Str("log".to_string())),
                    ("text".to_string(), Value::Str(to_text(&value))),
                    (
                        "level".to_string(),
                        Value::Str(if level.is_empty() {
                            "info".to_string()
                        } else {
                            level
                        }),
                    ),
                ]));
                Ok(())
            }
            "send" => {
                let channel = self
                    .eval_field(stmt, "channel", scope)?
                    .unwrap_or(Value::Null);
                let action = self.message_action("send", stmt, scope)?;
                action.set("channel", target_label(&channel));
                self.actions.push(action);
                Ok(())
            }
            "edit_message" => {
                let target = self
                    .eval_field(stmt, "target", scope)?
                    .unwrap_or(Value::Null);
                let action =
                    self.message_action("edit_message", stmt, scope)?;
                action.set("target", target_label(&target));
                self.actions.push(action);
                Ok(())
            }
            "typing" => {
                let channel = match self
                    .eval_field(stmt, "channel", scope)?
                {
                    Some(value) => target_label(&value),
                    None => Value::Null,
                };
                self.actions.push(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("typing".to_string()),
                    ),
                    ("channel".to_string(), channel),
                ]));
                Ok(())
            }
            "show_modal" => {
                let modal_id = str_field(stmt, "modal");
                let modals = self.section("modals");
                let ids: Vec<String> = modals
                    .iter()
                    .map(|modal| str_field(modal, "id"))
                    .collect();
                let modal = modals
                    .into_iter()
                    .find(|modal| str_field(modal, "id") == modal_id);
                let modal = match modal {
                    Some(modal) => modal,
                    None => {
                        return fail(format!(
                            "モーダルがありません: {}。{}",
                            modal_id,
                            suggestion(&modal_id, &ids)
                        ))
                    }
                };
                let defaults = self
                    .eval_field(stmt, "defaults", scope)?
                    .unwrap_or(Value::Null);
                self.actions.push(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("show_modal".to_string()),
                    ),
                    ("modal".to_string(), Value::Str(modal_id)),
                    (
                        "title".to_string(),
                        Value::Str(str_field(&modal, "title")),
                    ),
                    (
                        "fields".to_string(),
                        match modal.get("fields") {
                            Some(fields) => fields,
                            None => Value::list(Vec::new()),
                        },
                    ),
                    ("defaults".to_string(), defaults),
                ]));
                Ok(())
            }
            "defer" => {
                self.actions.push(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("defer".to_string()),
                    ),
                    (
                        "ephemeral".to_string(),
                        Value::Bool(bool_field(stmt, "ephemeral")),
                    ),
                    (
                        "thinking".to_string(),
                        Value::Bool(bool_field(stmt, "thinking")),
                    ),
                ]));
                Ok(())
            }
            "disable_components" => {
                self.actions.push(Value::object(vec![(
                    "kind".to_string(),
                    Value::Str("disable_components".to_string()),
                )]));
                Ok(())
            }
            "remind" => {
                let mut args: Vec<Value> = Vec::new();
                for arg in list_field(stmt, "args") {
                    args.push(self.expr(&arg, scope)?);
                }
                let delay = self
                    .eval_field(stmt, "delay_seconds", scope)?
                    .unwrap_or(Value::Null);
                let at_text = self
                    .eval_field(stmt, "at_text", scope)?
                    .unwrap_or(Value::Null);
                let pending = self.pending_reminders();
                let id = format!("{}", pending.items().len() + 1);
                let record = Value::object(vec![
                    ("id".to_string(), Value::Str(id)),
                    (
                        "name".to_string(),
                        Value::Str(str_field(stmt, "name")),
                    ),
                    ("args".to_string(), Value::list(args)),
                    ("delay_seconds".to_string(), delay),
                    ("at_text".to_string(), at_text),
                ]);
                if let Value::List(items) = &pending {
                    items.borrow_mut().push(record.clone());
                }
                let action = Value::object(vec![(
                    "kind".to_string(),
                    Value::Str("remind".to_string()),
                )]);
                for (name, value) in record.entries() {
                    action.set(&name, value);
                }
                self.actions.push(action);
                Ok(())
            }
            "if" => {
                let condition = self
                    .eval_field(stmt, "condition", scope)?
                    .unwrap_or(Value::Null);
                let branch = if condition.truthy() {
                    list_field(stmt, "then")
                } else {
                    list_field(stmt, "else")
                };
                self.run_stmts(&branch, scope)
            }
            "let" | "assign" => {
                let name = str_field(stmt, "name");
                let value = self
                    .eval_field(stmt, "value", scope)?
                    .unwrap_or(Value::Null);
                let value = if op == "assign" {
                    let current = scope_get(scope, &name)
                        .unwrap_or(Value::Null);
                    self.apply_assign(
                        current,
                        value,
                        &str_field(stmt, "assign_op"),
                    )?
                } else {
                    value
                };
                scope_set(scope, &name, value);
                Ok(())
            }
            "assign_property" => {
                let target = self
                    .eval_field(stmt, "target", scope)?
                    .unwrap_or(Value::Null);
                if !target.is_object() {
                    return fail(
                        "保存先が見つかりません。\
                         storeの項目へ代入してください。"
                            .to_string(),
                    );
                }
                let name = str_field(stmt, "name");
                let value = self
                    .eval_field(stmt, "value", scope)?
                    .unwrap_or(Value::Null);
                let current =
                    target.get(&name).unwrap_or(Value::Null);
                let value = self.apply_assign(
                    current,
                    value,
                    &str_field(stmt, "assign_op"),
                )?;
                target.set(&name, value);
                Ok(())
            }
            "assign_index" => {
                let target = self
                    .eval_field(stmt, "target", scope)?
                    .unwrap_or(Value::Null);
                let index = self
                    .eval_field(stmt, "index", scope)?
                    .unwrap_or(Value::Null);
                if !target.is_object() && !target.is_list() {
                    return fail(
                        "代入先が見つかりません。\
                         レコードかリストへ代入してください。"
                            .to_string(),
                    );
                }
                let current = if target.is_object() {
                    target
                        .get(&to_text(&index))
                        .unwrap_or(Value::Null)
                } else {
                    // 💡 リスト添字はNode.js版に合わせ、負の添字は
                    // 💡 要素ではなくプロパティ扱い（見えない）
                    let items = target.items();
                    match index.as_num() {
                        Some(number)
                            if number >= 0.0
                                && number.fract() == 0.0
                                && (number as usize) < items.len() =>
                        {
                            items[number as usize].clone()
                        }
                        _ => Value::Null,
                    }
                };
                let value = self
                    .eval_field(stmt, "value", scope)?
                    .unwrap_or(Value::Null);
                let value = self.apply_assign(
                    current,
                    value,
                    &str_field(stmt, "assign_op"),
                )?;
                if target.is_object() {
                    target.set(&to_text(&index), value);
                } else if let Value::List(items) = &target {
                    // 💡 範囲外の正の添字は穴（null）で伸ばす。
                    // 💡 負・非整数・文字列の添字は要素に触れない
                    if let Some(number) = index.as_num() {
                        if number >= 0.0
                            && number.fract() == 0.0
                            && number <= 10000.0
                        {
                            let pos = number as usize;
                            let mut items = items.borrow_mut();
                            while items.len() < pos {
                                items.push(Value::Null);
                            }
                            if pos == items.len() {
                                items.push(value);
                            } else {
                                items[pos] = value;
                            }
                        }
                    }
                }
                Ok(())
            }
            "reset" => {
                let target_expr = field(stmt, "target");
                let target = self
                    .eval_field(&target_expr, "target", scope)?
                    .unwrap_or(Value::Null);
                let name = str_field(&target_expr, "name");
                let mut fallback = Value::Null;
                for store in self.section("stores") {
                    for field_decl in list_field(&store, "fields") {
                        if str_field(&field_decl, "name") == name
                            && bool_field(&field_decl, "has_default")
                        {
                            fallback = field(&field_decl, "default")
                                .deep_clone();
                        }
                    }
                }
                if target.is_object() {
                    target.set(&name, fallback);
                }
                Ok(())
            }
            "stop" => Err(Flow::Stop),
            "break" => Err(Flow::Break),
            "continue" => Err(Flow::Continue),
            "return" => {
                let value = self
                    .eval_field(stmt, "value", scope)?
                    .unwrap_or(Value::Null);
                Err(Flow::Return(value))
            }
            "throw" => {
                let value = self
                    .eval_field(stmt, "value", scope)?
                    .unwrap_or(Value::Null);
                Err(Flow::Throw(value))
            }
            "try" => {
                let body = list_field(stmt, "body");
                let mut pending: VmResult<()> =
                    self.run_stmts(&body, scope);
                if let Err(flow) = &pending {
                    let flow = match flow {
                        Flow::Stop
                        | Flow::Return(_)
                        | Flow::Break
                        | Flow::Continue => None,
                        Flow::Throw(value) => Some(Ok(value.clone())),
                        Flow::Error(message) => {
                            Some(Err(message.clone()))
                        }
                    };
                    if let Some(caught) = flow {
                        if bool_field(stmt, "has_catch") {
                            let catch_name =
                                str_field(stmt, "catch_name");
                            if !catch_name.is_empty() {
                                let value = match caught {
                                    Ok(value) => value,
                                    Err(message) => {
                                        Value::Str(message)
                                    }
                                };
                                scope_set(scope, &catch_name, value);
                            }
                            let catch_body =
                                list_field(stmt, "catch_body");
                            pending =
                                self.run_stmts(&catch_body, scope);
                        }
                    }
                }
                let finally_body = list_field(stmt, "finally_body");
                match self.run_stmts(&finally_body, scope) {
                    Ok(()) => pending,
                    Err(flow) => Err(flow),
                }
            }
            "for" => {
                let iterable = self
                    .eval_field(stmt, "iterable", scope)?
                    .unwrap_or(Value::Null);
                let entries: Vec<(Value, Value)> = match &iterable {
                    Value::List(_) => iterable
                        .items()
                        .into_iter()
                        .map(|item| (item, Value::Null))
                        .collect(),
                    Value::Object(_) => iterable
                        .entries()
                        .into_iter()
                        .map(|(name, value)| (Value::Str(name), value))
                        .collect(),
                    Value::Str(text) => text
                        .chars()
                        .map(|ch| {
                            (Value::Str(ch.to_string()), Value::Null)
                        })
                        .collect(),
                    _ => {
                        return fail(
                            "forの対象はリスト・レコード・文字列に\
                             してください。"
                                .to_string(),
                        )
                    }
                };
                let name = str_field(stmt, "name");
                let value_name = str_field(stmt, "value_name");
                let body = list_field(stmt, "body");
                for (key, value) in entries {
                    scope_set(scope, &name, key);
                    if !value_name.is_empty() {
                        scope_set(scope, &value_name, value);
                    }
                    match self.run_stmts(&body, scope) {
                        Ok(()) => {}
                        Err(Flow::Break) => break,
                        Err(Flow::Continue) => continue,
                        Err(flow) => return Err(flow),
                    }
                }
                Ok(())
            }
            "while" => {
                let body = list_field(stmt, "body");
                loop {
                    let condition = self
                        .eval_field(stmt, "condition", scope)?
                        .unwrap_or(Value::Null);
                    if !condition.truthy() {
                        break;
                    }
                    // 🔐 本体が空のwhileでも命令数上限で止まるようにする
                    if body.is_empty() {
                        self.tick(line)?;
                    }
                    match self.run_stmts(&body, scope) {
                        Ok(()) => {}
                        Err(Flow::Break) => break,
                        Err(Flow::Continue) => continue,
                        Err(flow) => return Err(flow),
                    }
                }
                Ok(())
            }
            "expr" => {
                let _ = self.eval_field(stmt, "value", scope)?;
                Ok(())
            }
            _ => fail(format!(
                "中間表現の命令に対応していません: {}（{}行目）",
                op, line
            )),
        }
    }
}

// 📌 式の評価
impl Vm {
    // 💡 式を評価する（入れ子の深さに上限を付ける）
    fn expr(
        &mut self,
        expr: &Value,
        scope: &mut Scope,
    ) -> VmResult<Value> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return fail(
                "式や呼び出しが深すぎるため止めました。\
                 再帰の終わる条件を確認してください。"
                    .to_string(),
            );
        }
        let result = self.expr_inner(expr, scope);
        self.depth -= 1;
        result
    }

    // 💡 式の評価の本体
    fn expr_inner(
        &mut self,
        expr: &Value,
        scope: &mut Scope,
    ) -> VmResult<Value> {
        let line = line_of(expr);
        let kind = str_field(expr, "kind");
        match kind.as_str() {
            "literal" => Ok(field(expr, "value").deep_clone()),
            "template" => {
                let mut result = String::new();
                for part in list_field(expr, "parts") {
                    match &part {
                        Value::Str(text) => result.push_str(text),
                        _ => {
                            let value = self.expr(&part, scope)?;
                            result.push_str(&to_text(&value));
                        }
                    }
                }
                Ok(Value::Str(result))
            }
            "var" => {
                let name = str_field(expr, "name");
                match scope_get(scope, &name) {
                    Some(value) => Ok(value),
                    None => {
                        let names: Vec<String> = scope
                            .iter()
                            .map(|(key, _)| key.clone())
                            .filter(|key| !key.starts_with("__"))
                            .collect();
                        fail(format!(
                            "知らない名前です: {}。{}（{}行目）",
                            name,
                            suggestion(&name, &names),
                            line
                        ))
                    }
                }
            }
            "record" => {
                let result = Value::empty_object();
                for pair in list_field(expr, "items") {
                    let parts = pair.items();
                    if parts.len() == 2 {
                        let value = self.expr(&parts[1], scope)?;
                        result.set(&to_text(&parts[0]), value);
                    }
                }
                Ok(result)
            }
            "method" => {
                // 💡 guild.channel("名前") 等はdry-runでは名前を保持する
                let _ = self.eval_field(expr, "target", scope)?;
                let mut args: Vec<Value> = Vec::new();
                for arg in list_field(expr, "args") {
                    args.push(self.expr(&arg, scope)?);
                }
                let name = str_field(expr, "name");
                let label = match args.first() {
                    Some(value) => to_text(value),
                    None => name.clone(),
                };
                Ok(Value::object(vec![
                    ("id".to_string(), Value::Str(label.clone())),
                    ("name".to_string(), Value::Str(label)),
                    ("kind".to_string(), Value::Str(name)),
                ]))
            }
            "property" => {
                let target = self
                    .eval_field(expr, "target", scope)?
                    .unwrap_or(Value::Null);
                let name = str_field(expr, "name");
                if target.is_object() {
                    return Ok(target
                        .get(&name)
                        .unwrap_or(Value::Null));
                }
                if name == "length" {
                    match &target {
                        Value::List(_) => {
                            return Ok(Value::Num(
                                target.items().len() as f64,
                            ))
                        }
                        Value::Str(text) => {
                            return Ok(Value::Num(
                                text.chars().count() as f64,
                            ))
                        }
                        _ => {}
                    }
                }
                Ok(Value::Null)
            }
            "unary" => {
                let value = self
                    .eval_field(expr, "operand", scope)?
                    .unwrap_or(Value::Null);
                match str_field(expr, "op").as_str() {
                    "not" => Ok(Value::Bool(!value.truthy())),
                    "exists" => {
                        Ok(Value::Bool(!matches!(value, Value::Null)))
                    }
                    "-" => match value.as_num() {
                        Some(number) => Ok(Value::Num(-number)),
                        None => fail(
                            "数値でない値に - は使えません。\
                             number() で数値にしてください。"
                                .to_string(),
                        ),
                    },
                    op => fail(format!(
                        "中間表現の演算子に対応していません: {}",
                        op
                    )),
                }
            }
            "list" => {
                let mut items: Vec<Value> = Vec::new();
                for item in list_field(expr, "items") {
                    items.push(self.expr(&item, scope)?);
                }
                Ok(Value::list(items))
            }
            "index" => {
                let target = self
                    .eval_field(expr, "target", scope)?
                    .unwrap_or(Value::Null);
                let index = self
                    .eval_field(expr, "index", scope)?
                    .unwrap_or(Value::Null);
                match &target {
                    Value::List(_) => {
                        let items = target.items();
                        let raw = index.as_num().unwrap_or(0.0) as i64;
                        let position = if raw < 0 {
                            items.len() as i64 + raw
                        } else {
                            raw
                        };
                        if position < 0
                            || position >= items.len() as i64
                        {
                            return fail(format!(
                                "範囲外です: {}",
                                raw
                            ));
                        }
                        Ok(items[position as usize].clone())
                    }
                    Value::Str(text) => {
                        let chars: Vec<char> = text.chars().collect();
                        let raw = index.as_num().unwrap_or(0.0) as i64;
                        let position = if raw < 0 {
                            chars.len() as i64 + raw
                        } else {
                            raw
                        };
                        if position < 0
                            || position >= chars.len() as i64
                        {
                            return fail(format!(
                                "範囲外です: {}",
                                raw
                            ));
                        }
                        Ok(Value::Str(
                            chars[position as usize].to_string(),
                        ))
                    }
                    Value::Object(_) => Ok(target
                        .get(&to_text(&index))
                        .unwrap_or(Value::Null)),
                    _ => Ok(Value::Null),
                }
            }
            "binary" => self.binary(expr, scope),
            "call" => self.call(expr, scope),
            _ => fail(format!(
                "中間表現の式に対応していません: {}（{}行目）",
                kind, line
            )),
        }
    }

    // 💡 二項演算（and / or は短絡する）
    fn binary(
        &mut self,
        expr: &Value,
        scope: &mut Scope,
    ) -> VmResult<Value> {
        let op = str_field(expr, "op");
        let left = self
            .eval_field(expr, "left", scope)?
            .unwrap_or(Value::Null);
        if op == "and" && !left.truthy() {
            return Ok(Value::Bool(false));
        }
        if op == "or" && left.truthy() {
            return Ok(Value::Bool(true));
        }
        let right = self
            .eval_field(expr, "right", scope)?
            .unwrap_or(Value::Null);
        match op.as_str() {
            "and" | "or" => Ok(Value::Bool(right.truthy())),
            "==" => Ok(Value::Bool(left.deep_eq(&right))),
            "!=" => Ok(Value::Bool(!left.deep_eq(&right))),
            "<" | "<=" | ">" | ">=" => {
                let ordering = match (&left, &right) {
                    (Value::Num(a), Value::Num(b)) => {
                        a.partial_cmp(b)
                    }
                    (Value::Str(a), Value::Str(b)) => {
                        Some(a.cmp(b))
                    }
                    (Value::Bool(a), Value::Bool(b)) => {
                        Some(a.cmp(b))
                    }
                    _ => None,
                };
                match ordering {
                    Some(ordering) => {
                        let result = match op.as_str() {
                            "<" => ordering
                                == std::cmp::Ordering::Less,
                            "<=" => ordering
                                != std::cmp::Ordering::Greater,
                            ">" => ordering
                                == std::cmp::Ordering::Greater,
                            _ => ordering
                                != std::cmp::Ordering::Less,
                        };
                        Ok(Value::Bool(result))
                    }
                    None => fail(format!(
                        "比べられない値同士に {} は使えません。",
                        op
                    )),
                }
            }
            "+" => self.plus(&left, &right),
            "-" | "*" | "/" | "%" => {
                self.arithmetic(&left, &right, &op)
            }
            "contains" => Ok(Value::Bool(contains(&left, &right))),
            "in" => Ok(Value::Bool(contains(&right, &left))),
            _ => fail(format!(
                "中間表現の演算子に対応していません: {}",
                op
            )),
        }
    }

    // 💡 組み込みとユーザー関数の呼び出し
    fn call(
        &mut self,
        expr: &Value,
        scope: &mut Scope,
    ) -> VmResult<Value> {
        let name = str_field(expr, "name");
        let mut args: Vec<Value> = Vec::new();
        for arg in list_field(expr, "args") {
            args.push(self.expr(&arg, scope)?);
        }
        match name.as_str() {
            "append" | "push" if args.len() == 2 => {
                match &args[0] {
                    Value::List(items) => {
                        items.borrow_mut().push(args[1].clone());
                        Ok(args[0].clone())
                    }
                    _ => fail(
                        "appendの対象はリストにしてください。"
                            .to_string(),
                    ),
                }
            }
            "len" | "count" if args.len() == 1 => match &args[0] {
                Value::Str(text) => {
                    Ok(Value::Num(text.chars().count() as f64))
                }
                Value::List(_) => {
                    Ok(Value::Num(args[0].items().len() as f64))
                }
                Value::Object(_) => {
                    Ok(Value::Num(args[0].entries().len() as f64))
                }
                _ => fail(
                    "lenの対象は文字列・リスト・レコードに\
                     してください。"
                        .to_string(),
                ),
            },
            "member_store_for" | "guild_store_for"
                if args.len() == 1 =>
            {
                let target_id = if args[0].is_object() {
                    field(&args[0], "id")
                } else {
                    args[0].clone()
                };
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                if name == "member_store_for" {
                    self.store_for(
                        "member",
                        &context,
                        Some(target_id),
                        None,
                    )
                } else {
                    self.store_for(
                        "guild",
                        &context,
                        None,
                        Some(target_id),
                    )
                }
            }
            "text" if args.len() == 1 => {
                Ok(Value::Str(to_text(&args[0])))
            }
            "number" if args.len() == 1 => {
                Ok(Value::Num(parse_number(&args[0])?))
            }
            "integer" if args.len() == 1 => {
                Ok(Value::Num(parse_number(&args[0])?.trunc()))
            }
            "append_record" if args.len() == 3 => {
                let history_name = to_text(&args[0]);
                let decl = self
                    .section("histories")
                    .into_iter()
                    .find(|history| {
                        str_field(history, "name") == history_name
                    });
                let decl = match decl {
                    Some(decl) => decl,
                    None => {
                        return fail(format!(
                            "履歴 {} が宣言されていません。",
                            history_name
                        ))
                    }
                };
                let histories = self.histories();
                let entries = match histories.get(&history_name) {
                    Some(value) if value.is_list() => value,
                    _ => {
                        let value = Value::list(Vec::new());
                        histories
                            .set(&history_name, value.clone());
                        value
                    }
                };
                let member_id = if args[1].is_object() {
                    field(&args[1], "id")
                } else {
                    args[1].clone()
                };
                if let Value::List(items) = &entries {
                    let mut items = items.borrow_mut();
                    items.push(Value::object(vec![
                        ("member_id".to_string(), member_id),
                        (
                            "record".to_string(),
                            args[2].deep_clone(),
                        ),
                    ]));
                    let mut limit =
                        field(&decl, "limit").as_num().unwrap_or(0.0)
                            as i64;
                    if limit <= 0 {
                        limit = 10000;
                    }
                    let excess =
                        items.len().saturating_sub(limit as usize);
                    if excess > 0 {
                        for _ in items.drain(..excess) {}
                    }
                }
                Ok(Value::Null)
            }
            "recent_records" | "count_records"
                if !args.is_empty() =>
            {
                let history_name = to_text(&args[0]);
                let member = if name == "count_records"
                    && args.len() == 2
                {
                    Some(args[1].clone())
                } else if args.len() > 2 {
                    Some(args[2].clone())
                } else {
                    None
                };
                let member = match member {
                    Some(value)
                        if !matches!(value, Value::Null) =>
                    {
                        Some(value)
                    }
                    _ => None,
                };
                let member_id = match &member {
                    Some(value) if value.is_object() => {
                        field(value, "id")
                    }
                    Some(value) => value.clone(),
                    None => Value::Null,
                };
                let all = self
                    .histories()
                    .get(&history_name)
                    .map(|value| value.items())
                    .unwrap_or_default();
                let entries: Vec<Value> = all
                    .into_iter()
                    .filter(|entry| {
                        member.is_none()
                            || field(entry, "member_id")
                                .deep_eq(&member_id)
                    })
                    .collect();
                if name == "count_records" {
                    return Ok(Value::Num(entries.len() as f64));
                }
                let limit = if args.len() > 1 {
                    args[1].as_num().unwrap_or(20.0) as i64
                } else {
                    20
                };
                let limit = limit.max(0) as usize;
                let start = entries.len().saturating_sub(limit);
                let records: Vec<Value> = entries[start..]
                    .iter()
                    .rev()
                    .map(|entry| {
                        field(entry, "record").deep_clone()
                    })
                    .collect();
                Ok(Value::list(records))
            }
            "reminder_count" if args.is_empty() => Ok(Value::Num(
                self.pending_reminders().items().len() as f64,
            )),
            "schedule_reminder" if args.len() >= 2 => {
                let reminder_name = to_text(&args[0]);
                let decl = self
                    .section("reminders")
                    .into_iter()
                    .find(|reminder| {
                        str_field(reminder, "name") == reminder_name
                    });
                let decl = match decl {
                    Some(decl) => decl,
                    None => {
                        return fail(format!(
                            "reminder {} が宣言されていません。",
                            reminder_name
                        ))
                    }
                };
                let values = if args.len() > 2 && args[2].is_object()
                {
                    args[2].clone()
                } else {
                    Value::empty_object()
                };
                let params: Vec<Value> =
                    list_field(&decl, "params")
                        .iter()
                        .map(|param| {
                            values
                                .get(&to_text(param))
                                .unwrap_or(Value::Null)
                        })
                        .collect();
                let pending = self.pending_reminders();
                let id = format!("{}", pending.items().len() + 1);
                let record = Value::object(vec![
                    ("id".to_string(), Value::Str(id.clone())),
                    ("name".to_string(), Value::Str(reminder_name)),
                    ("args".to_string(), Value::list(params)),
                    ("delay_seconds".to_string(), args[1].clone()),
                    ("at_text".to_string(), Value::Null),
                ]);
                if let Value::List(items) = &pending {
                    items.borrow_mut().push(record);
                }
                Ok(Value::Str(id))
            }
            "cancel_reminder" if args.len() == 1 => {
                let pending = self.pending_reminders().items();
                let kept: Vec<Value> = pending
                    .iter()
                    .filter(|record| {
                        to_text(&field(record, "id"))
                            != to_text(&args[0])
                    })
                    .cloned()
                    .collect();
                let changed = kept.len() != pending.len();
                self.set_pending_reminders(Value::list(kept));
                Ok(Value::Bool(changed))
            }
            "list_reminders" if args.is_empty() => {
                Ok(self.pending_reminders().deep_clone())
            }
            _ => {
                if let Some(value) = pure_builtin(&name, &args)? {
                    return Ok(value);
                }
                if let Some(function) =
                    self.functions.get(&name).cloned()
                {
                    let mut inner: Scope = scope.clone();
                    for (index, param) in
                        list_field(&function, "params")
                            .iter()
                            .enumerate()
                    {
                        let value = args
                            .get(index)
                            .cloned()
                            .unwrap_or(Value::Null);
                        scope_set(&mut inner, &to_text(param), value);
                    }
                    let body = list_field(&function, "body");
                    return match self.run_stmts(&body, &mut inner) {
                        Ok(()) => Ok(Value::Null),
                        Err(Flow::Return(value)) => Ok(value),
                        Err(flow) => Err(flow),
                    };
                }
                let mut known: Vec<String> = [
                    "append",
                    "len",
                    "count",
                    "text",
                    "number",
                    "integer",
                    "member_store_for",
                    "guild_store_for",
                    "append_record",
                    "recent_records",
                    "count_records",
                    "reminder_count",
                    "schedule_reminder",
                    "cancel_reminder",
                    "list_reminders",
                    "trim", "strip", "lower", "upper", "title_case",
                    "capitalize", "reverse_text", "lines", "words",
                    "is_blank", "starts_with", "ends_with",
                    "index_of", "find_text", "last_index_of",
                    "remove_prefix", "remove_suffix", "count_text",
                    "replace", "split", "substring", "slice_text",
                    "repeat_text", "pad_left", "pad_right",
                    "truncate_text", "parse_number", "to_number",
                    "to_text", "to_string", "format_number",
                    "round_number", "floor_number", "ceil_number",
                    "abs_number", "percent", "format_percent",
                    "clamp_number", "min_number", "max_number",
                    "keys", "values", "dict_values", "entries",
                    "dict_entries", "dict_get", "get_value",
                    "dict_set", "set_value", "dict_remove",
                    "remove_key", "delete_key", "dict_has", "has_key",
                    "dict_merge", "merge_records", "merge",
                    "dict_from_entries", "range", "enumerate",
                    "sort_list", "sorted_list", "reverse_list",
                    "reversed_list", "unique_list", "unique", "join",
                    "first", "last", "sum", "now", "now_text",
                    "today", "current_time", "timestamp",
                    "date_parts", "parse_datetime",
                    "format_datetime", "add_seconds", "add_minutes",
                    "add_hours", "add_days", "seconds_between",
                    "minutes_between", "hours_between",
                    "days_between", "is_before", "is_after",
                    "weekday", "weekday_name", "is_today",
                    "time_until", "duration_text",
                ]
                .iter()
                .map(|known| known.to_string())
                .collect();
                let mut function_names: Vec<String> =
                    self.functions.keys().cloned().collect();
                function_names.sort();
                known.extend(function_names);
                fail(format!(
                    "中間表現の組み込みに対応していません: {}。{}\
                     Python版ではそのまま実行できます。",
                    name,
                    suggestion(&name, &known)
                ))
            }
        }
    }
}

// 📌 純粋な組み込み（文字列・数値・レコード・リスト・日時）
// 💡 Node.js実行系のpureBuiltinと意味論をそろえる。対象外はNone
// 💡 JSのNumber()相当の変換
fn js_number(value: &Value) -> f64 {
    match value {
        Value::Null => 0.0,
        Value::Bool(true) => 1.0,
        Value::Bool(false) => 0.0,
        Value::Num(number) => *number,
        Value::Str(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                0.0
            } else {
                trimmed.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::List(_) => {
            let items = value.items();
            if items.is_empty() {
                0.0
            } else if items.len() == 1 {
                js_number(&items[0])
            } else {
                f64::NAN
            }
        }
        Value::Object(_) => f64::NAN,
    }
}

// 💡 UTF-16単位の長さ（JSの文字列長にそろえる）
fn utf16_len(text: &str) -> usize {
    text.chars().map(|ch| ch.len_utf16()).sum()
}

// 💡 四捨五入（Node.js実行系のroundHalfにそろえる）
fn round_half(value: f64, digits: i64) -> f64 {
    let factor = 10f64.powi(digits as i32);
    let rounded = (value.abs() * factor + 0.5).floor() / factor;
    let signed = if value < 0.0 { -rounded } else { rounded };
    if digits <= 0 {
        signed.trunc()
    } else {
        signed
    }
}

// 💡 レコード・リストからキーで読む
fn index_get(target: &Value, key: &str) -> Option<Value> {
    if target.is_object() {
        return target.get(key);
    }
    if target.is_list() {
        if let Ok(pos) = key.parse::<usize>() {
            return target.items().get(pos).cloned();
        }
    }
    None
}

// 💡 純粋な組み込みの本体
fn pure_builtin(name: &str, args: &[Value]) -> VmResult<Option<Value>> {
    let t = |value: &Value| to_text(value);
    let n = |value: &Value| js_number(value);
    let text_list = |items: Vec<String>| {
        Value::list(items.into_iter().map(Value::Str).collect())
    };
    let result: Value = match name {
        "trim" | "strip" if args.len() == 1 => {
            Value::Str(t(&args[0]).trim().to_string())
        }
        "lower" if args.len() == 1 => {
            Value::Str(t(&args[0]).to_lowercase())
        }
        "upper" if args.len() == 1 => {
            Value::Str(t(&args[0]).to_uppercase())
        }
        "title_case" if args.len() == 1 => {
            let lowered = t(&args[0]).to_lowercase();
            let mut out = String::new();
            let mut prev_ascii = false;
            for ch in lowered.chars() {
                if ch.is_ascii_lowercase() && !prev_ascii {
                    out.push(ch.to_ascii_uppercase());
                } else {
                    out.push(ch);
                }
                prev_ascii = ch.is_ascii_alphabetic();
            }
            Value::Str(out)
        }
        "capitalize" if args.len() == 1 => {
            let text = t(&args[0]);
            let mut chars = text.chars();
            match chars.next() {
                Some(first) => Value::Str(format!(
                    "{}{}",
                    first.to_uppercase(),
                    chars.as_str().to_lowercase()
                )),
                None => Value::Str(String::new()),
            }
        }
        "reverse_text" if args.len() == 1 => {
            Value::Str(t(&args[0]).chars().rev().collect())
        }
        "lines" if args.len() == 1 => {
            let text = t(&args[0]).replace("\r\n", "\n");
            text_list(
                text.split(['\r', '\n'])
                    .take(10000)
                    .map(|line| line.to_string())
                    .collect(),
            )
        }
        "words" if args.len() == 1 => text_list(
            t(&args[0])
                .split_whitespace()
                .take(10000)
                .map(|word| word.to_string())
                .collect(),
        ),
        "is_blank" if args.len() == 1 => {
            Value::Bool(t(&args[0]).trim().is_empty())
        }
        "starts_with" if args.len() == 2 => {
            Value::Bool(t(&args[0]).starts_with(&t(&args[1])))
        }
        "ends_with" if args.len() == 2 => {
            Value::Bool(t(&args[0]).ends_with(&t(&args[1])))
        }
        "index_of" | "find_text" if args.len() == 2 => {
            let text = t(&args[0]);
            let needle = t(&args[1]);
            match text.find(&needle) {
                Some(pos) => {
                    Value::Num(utf16_len(&text[..pos]) as f64)
                }
                None => Value::Num(-1.0),
            }
        }
        "last_index_of" if args.len() == 2 => {
            let text = t(&args[0]);
            let needle = t(&args[1]);
            if needle.is_empty() {
                Value::Num(utf16_len(&text) as f64)
            } else {
                match text.rfind(&needle) {
                    Some(pos) => {
                        Value::Num(utf16_len(&text[..pos]) as f64)
                    }
                    None => Value::Num(-1.0),
                }
            }
        }
        "remove_prefix" if args.len() == 2 => {
            let text = t(&args[0]);
            let prefix = t(&args[1]);
            if !prefix.is_empty() && text.starts_with(&prefix) {
                Value::Str(text[prefix.len()..].to_string())
            } else {
                Value::Str(text)
            }
        }
        "remove_suffix" if args.len() == 2 => {
            let text = t(&args[0]);
            let suffix = t(&args[1]);
            if !suffix.is_empty() && text.ends_with(&suffix) {
                Value::Str(
                    text[..text.len() - suffix.len()].to_string(),
                )
            } else {
                Value::Str(text)
            }
        }
        "count_text" if args.len() == 2 => {
            let needle = t(&args[1]);
            if needle.is_empty() {
                return fail("count_text の2番目が空です。".to_string());
            }
            Value::Num(
                t(&args[0]).matches(&needle).count() as f64,
            )
        }
        "replace" if args.len() == 3 => {
            let needle = t(&args[1]);
            if needle.is_empty() {
                return fail("replace の2番目が空です。".to_string());
            }
            let replaced = t(&args[0]).replace(&needle, &t(&args[2]));
            if utf16_len(&replaced) > 100000 {
                return fail(
                    "replace の結果が長すぎます。".to_string(),
                );
            }
            Value::Str(replaced)
        }
        "split" if args.len() == 1 => text_list(
            t(&args[0])
                .split_whitespace()
                .take(10000)
                .map(|part| part.to_string())
                .collect(),
        ),
        "split" if args.len() == 2 => {
            let separator = t(&args[1]);
            if separator.is_empty() {
                return fail("split の区切りが空です。".to_string());
            }
            let parts: Vec<String> = t(&args[0])
                .split(&separator)
                .map(|part| part.to_string())
                .collect();
            if parts.len() > 10000 {
                return fail(
                    "split の結果は10000件までです。".to_string(),
                );
            }
            text_list(parts)
        }
        "substring" | "slice_text"
            if args.len() >= 2 && args.len() <= 3 =>
        {
            let chars: Vec<char> = t(&args[0]).chars().collect();
            let length = chars.len() as i64;
            let mut start = n(&args[1]).trunc() as i64;
            let mut end = if args.len() > 2 {
                n(&args[2]).trunc() as i64
            } else {
                length
            };
            if start < 0 {
                start += length;
            }
            if end < 0 {
                end += length;
            }
            start = start.clamp(0, length);
            end = end.clamp(0, length);
            if end >= start {
                Value::Str(
                    chars[start as usize..end as usize]
                        .iter()
                        .collect(),
                )
            } else {
                Value::Str(String::new())
            }
        }
        "repeat_text" if args.len() == 2 => {
            let count = n(&args[1]).trunc() as i64;
            let text = t(&args[0]);
            if count < 0
                || count > 10000
                || utf16_len(&text) as i64 * count > 100000
            {
                return fail(
                    "repeat_text の結果は100000文字までです。"
                        .to_string(),
                );
            }
            Value::Str(text.repeat(count as usize))
        }
        "pad_left" | "pad_right"
            if args.len() >= 2 && args.len() <= 3 =>
        {
            let width = n(&args[1]).trunc() as i64;
            let fill = if args.len() > 2 {
                t(&args[2])
            } else {
                " ".to_string()
            };
            if width < 0 || width > 10000 || utf16_len(&fill) != 1 {
                return fail(format!(
                    "{} の幅は0〜10000、埋める文字は1文字に\
                     してください。",
                    name
                ));
            }
            let text = t(&args[0]);
            let missing =
                (width as usize).saturating_sub(utf16_len(&text));
            let padding = fill.repeat(missing);
            if name == "pad_left" {
                Value::Str(format!("{}{}", padding, text))
            } else {
                Value::Str(format!("{}{}", text, padding))
            }
        }
        "truncate_text" if args.len() >= 2 && args.len() <= 3 => {
            let text = t(&args[0]);
            let limit = n(&args[1]).trunc() as i64;
            let suffix = if args.len() > 2 {
                t(&args[2])
            } else {
                "…".to_string()
            };
            let chars: Vec<char> = text.chars().collect();
            if (chars.len() as i64) <= limit {
                Value::Str(text)
            } else if limit <= suffix.chars().count() as i64 {
                Value::Str(
                    suffix
                        .chars()
                        .take(limit.max(0) as usize)
                        .collect(),
                )
            } else {
                let keep = (limit as usize)
                    .saturating_sub(suffix.chars().count());
                Value::Str(format!(
                    "{}{}",
                    chars[..keep].iter().collect::<String>(),
                    suffix
                ))
            }
        }
        "parse_number" | "to_number" if args.len() == 1 => {
            if let Value::Num(number) = args[0] {
                Value::Num(number)
            } else {
                let cleaned =
                    t(&args[0]).trim().replace(',', "");
                match cleaned.parse::<f64>() {
                    Ok(value) if value.is_finite() => {
                        Value::Num(if value.fract() == 0.0 {
                            value.trunc()
                        } else {
                            value
                        })
                    }
                    _ => {
                        return fail(format!(
                            "{} で数値にできませんでした: {}",
                            name,
                            t(&args[0])
                                .chars()
                                .take(50)
                                .collect::<String>()
                        ))
                    }
                }
            }
        }
        "to_text" | "to_string" if args.len() == 1 => {
            Value::Str(t(&args[0]))
        }
        "format_number" if args.len() >= 1 && args.len() <= 2 => {
            let digits = if args.len() > 1 {
                (n(&args[1]).trunc() as i64).clamp(0, 20) as usize
            } else {
                0
            };
            Value::Str(group_number(n(&args[0]), digits))
        }
        "abs_number" if args.len() == 1 => {
            Value::Num(n(&args[0]).abs())
        }
        "floor_number" if args.len() == 1 => {
            Value::Num(n(&args[0]).floor())
        }
        "ceil_number" if args.len() == 1 => {
            Value::Num(n(&args[0]).ceil())
        }
        "round_number" if args.len() >= 1 && args.len() <= 2 => {
            let digits = if args.len() > 1 {
                n(&args[1]).trunc() as i64
            } else {
                0
            };
            Value::Num(round_half(n(&args[0]), digits))
        }
        "percent" | "format_percent"
            if args.len() >= 1 && args.len() <= 2 =>
        {
            let digits = if args.len() > 1 {
                n(&args[1]).trunc() as i64
            } else {
                1
            };
            let value = round_half(n(&args[0]) * 100.0, digits);
            if digits <= 0 {
                Value::Str(format!("{}%", value.trunc() as i64))
            } else {
                Value::Str(format!(
                    "{:.*}%",
                    digits as usize,
                    value
                ))
            }
        }
        "clamp_number" if args.len() == 3 => Value::Num(
            n(&args[0]).max(n(&args[1])).min(n(&args[2])),
        ),
        "min_number" if args.len() == 2 => {
            Value::Num(n(&args[0]).min(n(&args[1])))
        }
        "max_number" if args.len() == 2 => {
            Value::Num(n(&args[0]).max(n(&args[1])))
        }
        "keys" if args.len() == 1 => {
            if args[0].is_list() {
                text_list(
                    (0..args[0].items().len())
                        .map(|pos| pos.to_string())
                        .collect(),
                )
            } else {
                text_list(
                    args[0]
                        .entries()
                        .into_iter()
                        .map(|(key, _)| key)
                        .collect(),
                )
            }
        }
        "values" | "dict_values" if args.len() == 1 => {
            if args[0].is_list() {
                Value::list(args[0].items())
            } else {
                Value::list(
                    args[0]
                        .entries()
                        .into_iter()
                        .map(|(_, value)| value)
                        .collect(),
                )
            }
        }
        "entries" | "dict_entries" if args.len() == 1 => {
            let pairs: Vec<(String, Value)> = if args[0].is_list() {
                args[0]
                    .items()
                    .into_iter()
                    .enumerate()
                    .map(|(pos, value)| (pos.to_string(), value))
                    .collect()
            } else {
                args[0].entries()
            };
            Value::list(
                pairs
                    .into_iter()
                    .map(|(key, value)| {
                        Value::object(vec![
                            ("key".to_string(), Value::Str(key)),
                            ("value".to_string(), value),
                        ])
                    })
                    .collect(),
            )
        }
        "dict_get" | "get_value"
            if args.len() >= 2 && args.len() <= 3 =>
        {
            match index_get(&args[0], &t(&args[1])) {
                Some(value) if !matches!(value, Value::Null) => {
                    value
                }
                _ => {
                    if args.len() > 2 {
                        args[2].clone()
                    } else {
                        Value::Null
                    }
                }
            }
        }
        "dict_set" | "set_value" if args.len() == 3 => {
            if args[0].is_object() {
                args[0].set(&t(&args[1]), args[2].clone());
            }
            args[0].clone()
        }
        "dict_remove" | "remove_key" | "delete_key"
            if args.len() == 2 =>
        {
            args[0].remove(&t(&args[1])).unwrap_or(Value::Null)
        }
        "dict_has" | "has_key" if args.len() == 2 => {
            Value::Bool(index_get(&args[0], &t(&args[1])).is_some())
        }
        "dict_merge" | "merge_records" | "merge"
            if args.len() == 2 =>
        {
            let merged = Value::empty_object();
            for source in [&args[0], &args[1]] {
                if source.is_list() {
                    for (pos, value) in
                        source.items().into_iter().enumerate()
                    {
                        merged.set(&pos.to_string(), value);
                    }
                } else {
                    for (key, value) in source.entries() {
                        merged.set(&key, value);
                    }
                }
            }
            merged
        }
        "dict_from_entries" if args.len() == 1 => {
            let record = Value::empty_object();
            for item in args[0].items() {
                if item.is_object() && item.get("key").is_some() {
                    record.set(
                        &t(&field(&item, "key")),
                        field(&item, "value"),
                    );
                } else if item.is_list() && item.items().len() == 2 {
                    let parts = item.items();
                    record.set(&t(&parts[0]), parts[1].clone());
                } else {
                    return fail(
                        "dict_from_entries には key と value を持つ\
                         レコードのリストが必要です。"
                            .to_string(),
                    );
                }
            }
            record
        }
        "range" if args.len() >= 1 && args.len() <= 3 => {
            let nums: Vec<i64> = args
                .iter()
                .map(|arg| n(arg).trunc() as i64)
                .collect();
            let (start, end, step) = if nums.len() == 1 {
                (0, nums[0], 1)
            } else if nums.len() == 2 {
                (nums[0], nums[1], 1)
            } else {
                (nums[0], nums[1], nums[2])
            };
            if step == 0 {
                return fail(
                    "range の刻みは0にできません。".to_string(),
                );
            }
            let mut result: Vec<Value> = Vec::new();
            let mut current = start;
            while if step > 0 {
                current < end
            } else {
                current > end
            } {
                result.push(Value::Num(current as f64));
                if result.len() > 10000 {
                    return fail(
                        "range は10000件までです。".to_string(),
                    );
                }
                current += step;
            }
            Value::list(result)
        }
        "enumerate" if args.len() == 1 => Value::list(
            args[0]
                .items()
                .into_iter()
                .enumerate()
                .map(|(pos, value)| {
                    Value::object(vec![
                        (
                            "index".to_string(),
                            Value::Num(pos as f64),
                        ),
                        ("value".to_string(), value),
                    ])
                })
                .collect(),
        ),
        "sort_list" | "sorted_list"
            if args.len() >= 1 && args.len() <= 2 =>
        {
            let mut items = args[0].items();
            items.sort_by(|a, b| compare_values(a, b));
            if args.len() > 1 && args[1].truthy() {
                items.reverse();
            }
            Value::list(items)
        }
        "reverse_list" | "reversed_list" if args.len() == 1 => {
            let mut items = args[0].items();
            items.reverse();
            Value::list(items)
        }
        "unique_list" | "unique" if args.len() == 1 => {
            let mut result: Vec<Value> = Vec::new();
            let mut seen: Vec<String> = Vec::new();
            for item in args[0].items() {
                let key = to_json(&item).unwrap_or_default();
                if !seen.contains(&key) {
                    seen.push(key);
                    result.push(item);
                }
            }
            Value::list(result)
        }
        "join" if args.len() >= 1 && args.len() <= 2 => {
            let separator = if args.len() > 1 {
                t(&args[1])
            } else {
                "、".to_string()
            };
            Value::Str(
                args[0]
                    .items()
                    .iter()
                    .map(|item| t(item))
                    .collect::<Vec<String>>()
                    .join(&separator),
            )
        }
        "first" | "last" if args.len() == 1 => {
            let items = args[0].items();
            if items.is_empty() {
                Value::Null
            } else if name == "first" {
                items[0].clone()
            } else {
                items[items.len() - 1].clone()
            }
        }
        "sum" if args.len() == 1 => {
            let total: f64 =
                args[0].items().iter().map(|item| n(item)).sum();
            Value::Num(if total.fract() == 0.0 {
                total.trunc()
            } else {
                total
            })
        }
        // 📌 日時組み込み
        "now" | "now_text" | "today" | "current_time"
            if args.len() <= 1 =>
        {
            let zone = if args.is_empty() {
                "Asia/Tokyo".to_string()
            } else {
                t(&args[0])
            };
            let record = datetime_record(now_seconds(), &zone);
            match name {
                "now" => record,
                "now_text" => field(&record, "iso"),
                "today" => field(&record, "date"),
                _ => field(&record, "time"),
            }
        }
        "timestamp" if args.len() <= 1 => {
            if args.is_empty() {
                Value::Num(now_seconds().floor())
            } else {
                Value::Num(
                    parse_moment(&args[0], "Asia/Tokyo")?.floor(),
                )
            }
        }
        "date_parts" | "parse_datetime"
            if args.len() >= 1 && args.len() <= 2 =>
        {
            let zone = if args.len() > 1 {
                t(&args[1])
            } else {
                "Asia/Tokyo".to_string()
            };
            datetime_record(parse_moment(&args[0], &zone)?, &zone)
        }
        "format_datetime" if args.len() >= 2 && args.len() <= 3 => {
            let zone = if args.len() > 2 {
                t(&args[2])
            } else {
                "Asia/Tokyo".to_string()
            };
            let record =
                datetime_record(parse_moment(&args[0], &zone)?, &zone);
            let num = |key: &str| {
                field(&record, key).as_num().unwrap_or(0.0) as i64
            };
            Value::Str(
                t(&args[1])
                    .replace("%Y", &num("year").to_string())
                    .replace(
                        "%y",
                        &format!("{:02}", num("year") % 100),
                    )
                    .replace("%m", &format!("{:02}", num("month")))
                    .replace("%d", &format!("{:02}", num("day")))
                    .replace("%H", &format!("{:02}", num("hour")))
                    .replace("%M", &format!("{:02}", num("minute")))
                    .replace("%S", &format!("{:02}", num("second")))
                    .replace("%%", "%"),
            )
        }
        "add_seconds" | "add_minutes" | "add_hours" | "add_days"
            if args.len() >= 2 && args.len() <= 3 =>
        {
            let factor = match name {
                "add_seconds" => 1.0,
                "add_minutes" => 60.0,
                "add_hours" => 3600.0,
                _ => 86400.0,
            };
            let zone = if args.len() > 2 {
                t(&args[2])
            } else {
                "Asia/Tokyo".to_string()
            };
            let shifted =
                parse_moment(&args[0], &zone)? + n(&args[1]) * factor;
            field(&datetime_record(shifted, &zone), "iso")
        }
        "seconds_between" | "minutes_between" | "hours_between"
        | "days_between" | "is_before" | "is_after"
            if args.len() == 2 =>
        {
            let first = parse_moment(&args[0], "Asia/Tokyo")?;
            let second = parse_moment(&args[1], "Asia/Tokyo")?;
            match name {
                "is_before" => Value::Bool(first < second),
                "is_after" => Value::Bool(first > second),
                _ => {
                    let factor = match name {
                        "seconds_between" => 1.0,
                        "minutes_between" => 60.0,
                        "hours_between" => 3600.0,
                        _ => 86400.0,
                    };
                    let value = (second - first) / factor;
                    Value::Num(if value.fract() == 0.0 {
                        value.trunc()
                    } else {
                        value
                    })
                }
            }
        }
        "weekday" | "weekday_name" | "is_today"
            if args.len() >= 1 && args.len() <= 2 =>
        {
            let zone = if args.len() > 1 {
                t(&args[1])
            } else {
                "Asia/Tokyo".to_string()
            };
            let record =
                datetime_record(parse_moment(&args[0], &zone)?, &zone);
            match name {
                "weekday" => field(&record, "weekday"),
                "weekday_name" => field(&record, "weekday_name"),
                _ => Value::Bool(
                    to_text(&field(&record, "date"))
                        == to_text(&field(
                            &datetime_record(now_seconds(), &zone),
                            "date",
                        )),
                ),
            }
        }
        "time_until" if args.len() == 1 => Value::Num(
            (parse_moment(&args[0], "Asia/Tokyo")? - now_seconds())
                .trunc(),
        ),
        "duration_text" if args.len() == 1 => {
            let seconds = n(&args[0]).trunc() as i64;
            let sign = if seconds < 0 { "-" } else { "" };
            let mut rest = seconds.abs();
            let days = rest / 86400;
            rest %= 86400;
            let hours = rest / 3600;
            rest %= 3600;
            let minutes = rest / 60;
            let secs = rest % 60;
            let mut parts: Vec<String> = Vec::new();
            if days != 0 {
                parts.push(format!("{}日", days));
            }
            if hours != 0 {
                parts.push(format!("{}時間", hours));
            }
            if minutes != 0 {
                parts.push(format!("{}分", minutes));
            }
            if secs != 0 || parts.is_empty() {
                parts.push(format!("{}秒", secs));
            }
            Value::Str(format!("{}{}", sign, parts.join("")))
        }
        _ => return Ok(None),
    };
    Ok(Some(result))
}

// 💡 3桁区切りの数値表記（en-US）
fn group_number(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return format_number(value);
    }
    let fixed = format!("{:.*}", digits, value.abs());
    let (int_part, frac_part) = match fixed.split_once('.') {
        Some((int_part, frac_part)) => {
            (int_part.to_string(), format!(".{}", frac_part))
        }
        None => (fixed, String::new()),
    };
    let mut grouped = String::new();
    for (pos, ch) in int_part.chars().enumerate() {
        if pos > 0 && (int_part.len() - pos) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!(
        "{}{}{}",
        if value < 0.0 { "-" } else { "" },
        grouped,
        frac_part
    )
}

// 💡 並べ替えの比較（JSの<に寄せる）
fn compare_values(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a, b) {
        (Value::Num(x), Value::Num(y)) => {
            x.partial_cmp(y).unwrap_or(Ordering::Equal)
        }
        (Value::Str(x), Value::Str(y)) => x.cmp(y),
        _ => to_text(a).cmp(&to_text(b)),
    }
}

// 📌 日時の変換（外部クレートなし）
// 💡 現在時刻（UNIX秒）
fn now_seconds() -> f64 {
    match std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
    {
        Ok(duration) => duration.as_secs_f64(),
        Err(error) => -error.duration().as_secs_f64(),
    }
}

// 💡 日数から年月日へ（Howard Hinnantのcivil_from_days）
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

// 💡 年月日から日数へ（days_from_civil）
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let adjusted = if month <= 2 { year - 1 } else { year };
    let era = if adjusted >= 0 {
        adjusted
    } else {
        adjusted - 399
    } / 400;
    let yoe = adjusted - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

// 💡 タイムゾーンのUTCオフセット（秒）。zoneinfoがあれば読む
fn zone_offset(zone: &str, epoch: f64) -> i64 {
    match zone {
        "UTC" | "Etc/UTC" | "GMT" | "Etc/GMT" => return 0,
        "Asia/Tokyo" | "Japan" => return 9 * 3600,
        _ => {}
    }
    if let Some(offset) = tzif_offset(zone, epoch) {
        return offset;
    }
    // 💡 zoneinfoが無い環境向けの固定オフセット（夏時間なし）
    match zone {
        "Asia/Osaka" => 9 * 3600,
        "Asia/Seoul" => 9 * 3600,
        "Asia/Shanghai" => 8 * 3600,
        "Asia/Taipei" => 8 * 3600,
        "Asia/Singapore" => 8 * 3600,
        "Asia/Bangkok" => 7 * 3600,
        "Asia/Kolkata" | "Asia/Calcutta" => 5 * 3600 + 1800,
        "Europe/London" => 0,
        "Europe/Paris" | "Europe/Berlin" => 3600,
        "America/New_York" => -5 * 3600,
        "America/Chicago" => -6 * 3600,
        "America/Denver" => -7 * 3600,
        "America/Los_Angeles" => -8 * 3600,
        "Australia/Sydney" => 10 * 3600,
        "Pacific/Auckland" => 12 * 3600,
        _ => 9 * 3600,
    }
}

// 💡 TZif（/usr/share/zoneinfo）からオフセットを読む
fn tzif_offset(zone: &str, epoch: f64) -> Option<i64> {
    // 🔐 ゾーン名でパスを抜け出せないよう英数字と/_+-だけ許す
    if zone.is_empty()
        || !zone.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, '/' | '_' | '-' | '+')
        })
        || zone.contains("..")
    {
        return None;
    }
    let data = fs::read(format!("/usr/share/zoneinfo/{}", zone)).ok()?;
    if data.len() < 44 || &data[0..4] != b"TZif" {
        return None;
    }
    let read32 = |pos: usize| -> u32 {
        u32::from_be_bytes([
            data[pos],
            data[pos + 1],
            data[pos + 2],
            data[pos + 3],
        ])
    };
    let counts = |base: usize| -> [usize; 6] {
        [
            read32(base) as usize,
            read32(base + 4) as usize,
            read32(base + 8) as usize,
            read32(base + 12) as usize,
            read32(base + 16) as usize,
            read32(base + 20) as usize,
        ]
    };
    let version = data[4];
    let first = counts(20);
    let v1_len = 44
        + first[3] * 5
        + first[4] * 6
        + first[5]
        + first[2] * 8
        + first[0]
        + first[1];
    // 💡 版2以降は64bit遷移時刻のブロックを使う
    let (base, time_size) = if version >= b'2' && data.len() > v1_len + 44
    {
        (v1_len, 8)
    } else {
        (0, 4)
    };
    let counts = counts(base + 20);
    let (type_count, time_count) = (counts[4], counts[3]);
    let times_at = base + 44;
    let types_at = times_at + time_count * time_size;
    let infos_at = types_at + time_count;
    if data.len() < infos_at + type_count * 6 || type_count == 0 {
        return None;
    }
    let read_time = |index: usize| -> i64 {
        let pos = times_at + index * time_size;
        if time_size == 8 {
            let mut buf = [0u8; 8];
            buf.copy_from_slice(&data[pos..pos + 8]);
            i64::from_be_bytes(buf)
        } else {
            read32(pos) as i32 as i64
        }
    };
    let mut type_index = 0usize;
    if time_count > 0 {
        type_index = data[types_at] as usize;
        for index in 0..time_count {
            if epoch >= read_time(index) as f64 {
                type_index = data[types_at + index] as usize;
            } else {
                break;
            }
        }
    }
    if type_index >= type_count {
        return None;
    }
    let pos = infos_at + type_index * 6;
    Some(read32(pos) as i32 as i64)
}

// 💡 日時レコード（Python・Node.js版と同じ項目）
fn datetime_record(epoch: f64, zone: &str) -> Value {
    let offset = zone_offset(zone, epoch);
    let local = epoch.floor() as i64 + offset;
    let days = local.div_euclid(86400);
    let secs = local.rem_euclid(86400);
    let (year, month, day) = civil_from_days(days);
    let (hour, minute, second) =
        (secs / 3600, (secs % 3600) / 60, secs % 60);
    // 💡 1970-01-01は木曜。1=月曜〜7=日曜
    let weekday = (days + 3).rem_euclid(7) + 1;
    let weekday_name = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ][(weekday - 1) as usize];
    let date = format!("{:04}-{:02}-{:02}", year, month, day);
    let time = format!("{:02}:{:02}:{:02}", hour, minute, second);
    let sign = if offset < 0 { "-" } else { "+" };
    let abs = offset.abs();
    let offset_text = format!(
        "{}{:02}:{:02}",
        sign,
        abs / 3600,
        (abs % 3600) / 60
    );
    Value::object(vec![
        (
            "iso".to_string(),
            Value::Str(format!("{}T{}{}", date, time, offset_text)),
        ),
        ("date".to_string(), Value::Str(date)),
        ("time".to_string(), Value::Str(time)),
        ("year".to_string(), Value::Num(year as f64)),
        ("month".to_string(), Value::Num(month as f64)),
        ("day".to_string(), Value::Num(day as f64)),
        ("hour".to_string(), Value::Num(hour as f64)),
        ("minute".to_string(), Value::Num(minute as f64)),
        ("second".to_string(), Value::Num(second as f64)),
        ("weekday".to_string(), Value::Num(weekday as f64)),
        (
            "weekday_name".to_string(),
            Value::Str(weekday_name.to_string()),
        ),
        ("timestamp".to_string(), Value::Num(epoch.floor())),
        ("timezone".to_string(), Value::Str(zone.to_string())),
    ])
}

// 💡 日時文字列・数値・レコードをUNIX秒へ
fn parse_moment(value: &Value, zone: &str) -> VmResult<f64> {
    if value.is_object() {
        for key in ["timestamp", "iso", "date"] {
            let inner = field(value, key);
            if !matches!(inner, Value::Null) {
                return parse_moment(&inner, zone);
            }
        }
    }
    if let Value::Num(number) = value {
        return Ok(*number);
    }
    let text = to_text(value).trim().to_string();
    let parsed = parse_moment_text(&text, zone);
    match parsed {
        Some(epoch) => Ok(epoch),
        None => fail(format!(
            "日時 {} を読み取れませんでした。",
            text.chars().take(60).collect::<String>()
        )),
    }
}

// 💡 ISO形式の日時文字列を読む（日付だけは+09:00固定でNode.js版に合わせる）
fn parse_moment_text(text: &str, zone: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    if bytes.len() < 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
    {
        return None;
    }
    let num = |from: usize, to: usize| -> Option<i64> {
        text.get(from..to)?.parse::<i64>().ok()
    };
    let year = num(0, 4)?;
    let month = num(5, 7)? as u32;
    let day = num(8, 10)? as u32;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days = days_from_civil(year, month, day);
    if text.len() == 10 {
        return Some((days * 86400 - 9 * 3600) as f64);
    }
    let rest = text.get(10..)?;
    let rest = rest.strip_prefix(['T', ' '])?;
    let (hour, minute, second, tail) = {
        let hour: i64 = rest.get(0..2)?.parse().ok()?;
        if rest.get(2..3)? != ":" {
            return None;
        }
        let minute: i64 = rest.get(3..5)?.parse().ok()?;
        let (second, tail) = if rest.get(5..6) == Some(":") {
            let second: f64 = rest.get(6..8)?.parse().ok()?;
            let mut tail = &rest[8..];
            let mut fraction = 0.0;
            if let Some(stripped) = tail.strip_prefix('.') {
                let digits: String = stripped
                    .chars()
                    .take_while(|ch| ch.is_ascii_digit())
                    .collect();
                if digits.is_empty() {
                    return None;
                }
                fraction =
                    format!("0.{}", digits).parse::<f64>().ok()?;
                tail = &stripped[digits.len()..];
            }
            (second + fraction, tail)
        } else {
            (0.0, &rest[5..])
        };
        (hour, minute, second, tail)
    };
    let local = days * 86400 + hour * 3600 + minute * 60;
    let epoch = if tail.is_empty() {
        // 💡 オフセットなしは指定ゾーンの時刻として読む
        let guess = local as f64;
        guess - zone_offset(zone, guess) as f64
    } else if tail == "Z" || tail == "z" {
        local as f64
    } else {
        let sign = match tail.chars().next() {
            Some('+') => 1i64,
            Some('-') => -1i64,
            _ => return None,
        };
        let body = &tail[1..];
        let (off_hour, off_minute) = if let Some(pos) = body.find(':')
        {
            (
                body[..pos].parse::<i64>().ok()?,
                body[pos + 1..].parse::<i64>().ok()?,
            )
        } else if body.len() == 4 {
            (
                body[..2].parse::<i64>().ok()?,
                body[2..].parse::<i64>().ok()?,
            )
        } else if body.len() == 2 {
            (body.parse::<i64>().ok()?, 0)
        } else {
            return None;
        };
        (local - sign * (off_hour * 3600 + off_minute * 60)) as f64
    };
    Some(epoch + second)
}

// 💡 含むかどうかの判定（文字列・リスト・レコード）
fn contains(left: &Value, right: &Value) -> bool {
    match left {
        Value::Str(text) => text.contains(&to_text(right)),
        Value::List(_) => left
            .items()
            .iter()
            .any(|item| item.deep_eq(right)),
        Value::Object(_) => left.get(&to_text(right)).is_some(),
        _ => false,
    }
}

// 💡 数値への変換（number / integer 用）
fn parse_number(value: &Value) -> VmResult<f64> {
    match value {
        Value::Num(number) => Ok(*number),
        Value::Bool(true) => Ok(1.0),
        Value::Bool(false) => Ok(0.0),
        Value::Str(text) => match text.trim().parse::<f64>() {
            Ok(number) => Ok(number),
            Err(_) => fail(format!(
                "数値に変換できません: {}",
                text
            )),
        },
        _ => fail(format!(
            "数値に変換できません: {}",
            to_text(value)
        )),
    }
}

// 📌 入口
// 💡 dry-runの文脈（他実行系とそろえる）
fn dry_run_context() -> Value {
    Value::object(vec![
        (
            "bot".to_string(),
            Value::object(vec![
                ("ping".to_string(), Value::Num(0.0)),
                ("uptime".to_string(), Value::Num(0.0)),
            ]),
        ),
        (
            "guild".to_string(),
            Value::object(vec![(
                "id".to_string(),
                Value::Str("dry-run-guild".to_string()),
            )]),
        ),
        (
            "member".to_string(),
            Value::object(vec![
                (
                    "id".to_string(),
                    Value::Str("dry-run-member".to_string()),
                ),
                (
                    "mention".to_string(),
                    Value::Str("@テスト".to_string()),
                ),
            ]),
        ),
        (
            "author".to_string(),
            Value::object(vec![
                (
                    "id".to_string(),
                    Value::Str("dry-run-member".to_string()),
                ),
                (
                    "mention".to_string(),
                    Value::Str("@テスト".to_string()),
                ),
            ]),
        ),
        (
            "message".to_string(),
            Value::object(vec![
                (
                    "content".to_string(),
                    Value::Str("おはよう".to_string()),
                ),
                (
                    "author".to_string(),
                    Value::object(vec![(
                        "bot".to_string(),
                        Value::Bool(false),
                    )]),
                ),
            ]),
        ),
        (
            "channel".to_string(),
            Value::object(vec![(
                "id".to_string(),
                Value::Str("dry-run-channel".to_string()),
            )]),
        ),
        (
            "target".to_string(),
            Value::object(vec![
                (
                    "id".to_string(),
                    Value::Str("dry-run-target".to_string()),
                ),
                ("name".to_string(), Value::Str("テスト".to_string())),
                (
                    "display_name".to_string(),
                    Value::Str("テスト".to_string()),
                ),
                (
                    "content".to_string(),
                    Value::Str("引用元".to_string()),
                ),
            ]),
        ),
    ])
}

// 💡 必須オプションへdry-run用の値を入れる
fn dry_run_options(command: &Value) -> Value {
    let options = Value::empty_object();
    for option in list_field(command, "options") {
        if bool_field(&option, "required") {
            options.set(
                &str_field(&option, "name"),
                Value::Str("テスト".to_string()),
            );
        }
    }
    options
}

// 💡 dry-runを他実行系と同じ順序で実行する
fn run_dry_run(vm: &mut Vm) -> VmResult<()> {
    let context = dry_run_context();
    vm.run_handler("ready", &context, None)?;
    vm.run_handler("message", &context, None)?;
    for command in vm.section("commands") {
        let mut path: Vec<String> = list_field(&command, "path")
            .iter()
            .map(|part| to_text(part))
            .collect();
        if path.is_empty() {
            path.push(str_field(&command, "name"));
        }
        let options = dry_run_options(&command);
        vm.run_command(&path.join(" "), &options, &context)?;
    }
    for menu in vm.section("context_menus") {
        let kind = str_field(&menu, "kind");
        vm.run_context_menu(
            &str_field(&menu, "name"),
            if kind.is_empty() {
                None
            } else {
                Some(kind.as_str())
            },
            &context,
        )?;
    }
    for command in vm.section("prefix_commands") {
        let options = dry_run_options(&command);
        vm.run_prefix_command(
            &str_field(&command, "name"),
            &options,
            &context,
        )?;
    }
    for modal in vm.section("modals") {
        let values = Value::empty_object();
        for modal_field in list_field(&modal, "fields") {
            values.set(
                &str_field(&modal_field, "name"),
                Value::Str("テスト".to_string()),
            );
        }
        vm.run_modal(&str_field(&modal, "id"), &values, &context)?;
    }
    for schedule in vm.section("schedules") {
        vm.run_schedule(&str_field(&schedule, "name"), &context)?;
    }
    for reminder in vm.section("reminders") {
        let args: Vec<Value> = list_field(&reminder, "params")
            .iter()
            .map(|_| Value::Str("テスト".to_string()))
            .collect();
        vm.run_reminder(
            &str_field(&reminder, "name"),
            &args,
            &context,
        )?;
    }
    Ok(())
}

// 💡 エラーで終了する
fn exit_with_error(message: &str) -> ! {
    eprintln!("エラー: {}", message);
    process::exit(1)
}

#[cfg(not(feature = "live"))]
fn main() {
    let mut args = env::args_os();
    let _program = args.next();
    let ir_path = match args.next() {
        Some(path) => PathBuf::from(path),
        None => {
            eprintln!("使い方: saba-vm-rust bot.ir.json --dry-run");
            process::exit(2);
        }
    };
    let mut dry_run = false;
    for arg in args {
        if arg == "--dry-run" {
            dry_run = true;
        } else {
            eprintln!(
                "知らないオプションです: {}",
                arg.to_string_lossy()
            );
            eprintln!("使い方: saba-vm-rust bot.ir.json --dry-run");
            process::exit(2);
        }
    }
    let raw = match fs::read(&ir_path) {
        Ok(raw) => raw,
        Err(_) => exit_with_error(&format!(
            "中間表現ファイルを読めません: {}。\
             saba compile で作ったファイルを指定してください。",
            ir_path.display()
        )),
    };
    let text = match String::from_utf8(raw) {
        Ok(text) => text,
        Err(_) => exit_with_error(
            "中間表現ファイルをUTF-8で読めません。\
             saba compile で作り直してください。",
        ),
    };
    let ir = match JsonParser::parse(
        text.trim_start_matches('\u{feff}'),
    ) {
        Ok(ir) => ir,
        Err(message) => exit_with_error(&format!(
            "中間表現を読めません: {}",
            message
        )),
    };
    // 🔐 保存先はホスト指定時のみ。トークンは読まない
    let store_path = env::var_os("SABA_IR_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let mut vm = match Vm::new(ir, store_path) {
        Ok(vm) => vm,
        Err(message) => exit_with_error(&message),
    };
    if !dry_run {
        // 💡 単体ビルドはdry-run専用。実接続はdiscord/側の入口を使う
        eprintln!(
            "bot: {}（ハンドラ {} 件、コマンド {} 件）",
            str_field(&field(&vm.ir, "bot"), "name"),
            vm.section("handlers").len(),
            vm.section("commands").len()
        );
        eprintln!(
            "この単体ビルドはdry-run専用です。実接続は\
             runtimes/rust/discord のCargoプロジェクトを使って\
             ください。トークンは読んでいません。"
        );
        return;
    }
    if let Err(flow) = run_dry_run(&mut vm) {
        exit_with_error(&flow_message(&flow));
    }
    // 💡 標準出力はUTF-8のJSON1行に固定する
    match to_json(&Value::list(vm.actions.clone())) {
        Ok(json) => println!("{}", json),
        Err(message) => exit_with_error(&message),
    }
}
