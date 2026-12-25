// 📌 中間表現のRust実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、この実行系が同じIRを読む
// 💡 外部クレートなしでrustcだけで動く形にし、JSONの読み書きも自前で行う
// 💡 serenityへの実接続は依存の固定と検証を整えるまで入れず、dry-run専用にする
// 💡 実接続はNode.js実行系かPython版を使ってください（README.md参照）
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
const SUPPORTED_IR_VERSIONS: [i64; 3] = [1, 2, 3];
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
                Value::List(_) | Value::Object(_) => String::new(),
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
                "中間表現の版に対応していません: {}（対応: 1, 2, 3）。\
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
        let content = match self.eval_field(raw, "content", scope)? {
            Some(value) => Value::Str(neutralize_mentions(
                &to_text(&value),
                &allow,
            )),
            None => Value::Null,
        };
        let mut targets: Vec<Value> = Vec::new();
        for target in list_field(raw, "allow_targets") {
            targets.push(self.expr(&target, scope)?);
        }
        Ok(Some(Value::object(vec![
            ("content".to_string(), content),
            ("embeds".to_string(), Value::list(embeds)),
            ("buttons".to_string(), Value::list(buttons)),
            ("timeout".to_string(), field(raw, "timeout")),
            (
                "owner_only".to_string(),
                Value::Bool(bool_field(raw, "owner_only")),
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
            action.set("embeds", field(&payload_value, "embeds"));
            action.set("buttons", field(&payload_value, "buttons"));
            // 💡 キーの順序を他実行系（payload, embeds, buttons）にそろえる
            let ordered = Value::object(vec![
                ("kind".to_string(), field(&action, "kind")),
                ("text".to_string(), field(&action, "text")),
                ("payload".to_string(), payload_value.clone()),
                ("embeds".to_string(), field(&payload_value, "embeds")),
                (
                    "buttons".to_string(),
                    field(&payload_value, "buttons"),
                ),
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
                let label = if channel.is_object() {
                    let id = field(&channel, "id");
                    if matches!(id, Value::Null) {
                        to_text(&field(&channel, "name"))
                    } else {
                        to_text(&id)
                    }
                } else {
                    to_text(&channel)
                };
                action.set("channel", Value::Str(label));
                self.actions.push(action);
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
            "append" if args.len() == 2 => {
                match &args[0] {
                    Value::List(items) => {
                        items.borrow_mut().push(args[1].clone());
                        Ok(Value::Null)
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
        // 💡 serenity接続は依存の固定と検証を整えるまで入れない
        eprintln!(
            "bot: {}（ハンドラ {} 件、コマンド {} 件）",
            str_field(&field(&vm.ir, "bot"), "name"),
            vm.section("handlers").len(),
            vm.section("commands").len()
        );
        eprintln!(
            "serenity接続は未実装です。Node.js実行系かPython版で\
             実接続してください。--dry-run で動作確認してください。\
             トークンは読んでいません。"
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
