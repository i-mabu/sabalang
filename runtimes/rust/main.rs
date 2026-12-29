// 📌 中間表現のRust実行系
// 💡 Java方式: .sabaを一度IR（JSON）へコンパイルし、この実行系が同じIRを読む
// 💡 外部クレートなしでrustcだけで動く形にし、JSONの読み書きも自前で行う
// 💡 このファイル単体はdry-run専用で、トークンは読まない（IR v5対応）
// 💡 実Discord接続は discord/ のCargoプロジェクトがこのファイルを
// 💡 include! してVMを再利用する（README.md参照）
// 💡 使い方: rustc --edition=2021 -O -o saba-vm-rust main.rs
// 💡 実行: ./saba-vm-rust bot.ir.json --dry-run
// 🔐 安全機構: 任意コード実行・無制限ファイル/ネットワーク・プロセス起動・
// 🔐 環境変数やトークンの読み取りへの逃げ道は用意しない
// 🔐 トークンは読まない。保存先ファイルはホストが指定した場合だけ書く
// 🔐 音声操作の実接続時だけ、localhost限定の共通音声サイドカーへ
// 🔐 SABA_VOICE_SIDECAR_URL／SABA_VOICE_SIDECAR_TOKENで委譲する
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::rc::Rc;

const IR_FORMAT: &str = "sabalang-ir";
// 💡 対応するIRの版。未知の版は日本語エラーで拒否する
const SUPPORTED_IR_VERSIONS: [i64; 5] = [1, 2, 3, 4, 5];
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
    // 💡 行番号はcatchのlineへ渡す（文面には付けない）
    Error {
        message: String,
        line: Option<usize>,
    },
    Stop,
    Break,
    Continue,
    Return(Value),
    Throw {
        value: Value,
        line: Option<usize>,
    },
}

// 💡 行番号なしの実行時エラーを作る
fn flow_error(message: String) -> Flow {
    Flow::Error {
        message,
        line: None,
    }
}

type VmResult<T> = Result<T, Flow>;

// 💡 日本語エラーで止める
fn fail<T>(message: String) -> VmResult<T> {
    Err(flow_error(message))
}

// 💡 行番号付きの日本語エラーで止める（catchのline用）
fn fail_at<T>(message: String, line: Option<usize>) -> VmResult<T> {
    Err(Flow::Error { message, line })
}

// 💡 終了時に表示する文にする
fn flow_message(flow: &Flow) -> String {
    match flow {
        Flow::Error { message, .. } => message.clone(),
        Flow::Stop => "stopで止まりました。".to_string(),
        Flow::Break => "breakはループの中で使ってください。".to_string(),
        Flow::Continue => {
            "continueはループの中で使ってください。".to_string()
        }
        Flow::Return(_) => {
            "returnは関数の中で使ってください。".to_string()
        }
        Flow::Throw { value, .. } => {
            format!("throwされた値です: {}", to_text(value))
        }
    }
}

// 💡 catch変数へ入れるエラーレコード（本体と同じ形）
fn catch_record(flow: &Flow, try_line: usize) -> Value {
    let (message, line) = match flow {
        Flow::Throw { value, line } => {
            let message = match value.get("message") {
                Some(inner) if value.is_object() => to_text(&inner),
                _ => to_text(value),
            };
            (message, line.unwrap_or(try_line))
        }
        Flow::Error { message, line } => {
            (message.clone(), line.unwrap_or(try_line))
        }
        _ => (flow_message(flow), try_line),
    };
    Value::object(vec![
        ("message".to_string(), Value::Str(message)),
        ("line".to_string(), Value::Num(line as f64)),
        ("filename".to_string(), Value::Str(String::new())),
    ])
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

// 💡 行番号を読む（無ければNone。catchでtry文の行へ落とす）
fn raw_line_of(value: &Value) -> Option<usize> {
    match field(value, "line").as_num() {
        Some(line) if line >= 1.0 => Some(line as usize),
        _ => None,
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

// 💡 実接続側が実装するホスト境界（dry-runでは未設定）
trait HostBoundary {
    fn flush_actions(&mut self, vm: &mut Vm) -> VmResult<()>;
    fn execute_message(
        &mut self,
        vm: &mut Vm,
        action: &Value,
    ) -> VmResult<Value>;
    fn host_call(
        &mut self,
        vm: &mut Vm,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Option<Value>>;
    fn action_call(
        &mut self,
        vm: &mut Vm,
        name: &str,
        args: &[Value],
        options: &Value,
        payload: Option<&Value>,
        context: &Value,
    ) -> VmResult<()>;
    fn http_call(
        &mut self,
        vm: &mut Vm,
        method: &str,
        url: &str,
        options: &Value,
    ) -> VmResult<Value>;
}

// 💡 shared項目と通常項目の対応（代入時に即時反映する）
#[derive(Clone)]
struct StoreBucketInfo {
    key: String,
    bucket: Value,
    targets: Vec<(String, Value)>,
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
    shared_data: Value,
    shared_store_path: Option<PathBuf>,
    buckets: Rc<RefCell<Vec<StoreBucketInfo>>>,
    dry_run: bool,
    host: Option<Rc<RefCell<dyn HostBoundary>>>,
    host_counter: usize,
    message_counter: usize,
    last_message: Value,
    rng_state: u32,
    // 💡 サーバーごとのvoice状態と再生キュー（写し）
    voice_statuses: Rc<RefCell<HashMap<String, Value>>>,
    voice_queues: Rc<RefCell<HashMap<String, Vec<String>>>>,
}

impl Vm {
    // 💡 IRを確かめて実行系を作る（未知の版は拒否する）
    #[allow(dead_code)]
    fn new(ir: Value, store_path: Option<PathBuf>) -> Result<Vm, String> {
        Self::new_with_shared(ir, store_path, None)
    }

    // 💡 共有store保存先付きで実行系を作る
    fn new_with_shared(
        ir: Value,
        store_path: Option<PathBuf>,
        shared_store_path: Option<PathBuf>,
    ) -> Result<Vm, String> {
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
                "中間表現の版に対応していません: {}（対応: 1, 2, 3, 4, 5）。\
                 saba compile で作り直してください。",
                to_text(&version)
            ));
        }
        let mut functions: HashMap<String, Value> = HashMap::new();
        for function in list_field(&ir, "functions") {
            functions.insert(str_field(&function, "name"), function);
        }
        // 💡 storeは実行系が保持する。保存先はホスト指定時のみ
        let store_data = load_store_path(&ir, &store_path)?;
        let shared_data = load_store_path(&ir, &shared_store_path)?;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u32)
            .unwrap_or(42)
            ^ std::process::id();
        let vm = Vm {
            ir,
            actions: Vec::new(),
            steps: 0,
            depth: 0,
            functions,
            store_data,
            store_path,
            shared_data,
            shared_store_path,
            buckets: Rc::new(RefCell::new(Vec::new())),
            dry_run: false,
            host: None,
            host_counter: 0,
            message_counter: 0,
            last_message: Value::Null,
            rng_state: if seed == 0 { 42 } else { seed },
            voice_statuses: Rc::new(RefCell::new(HashMap::new())),
            voice_queues: Rc::new(RefCell::new(HashMap::new())),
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
        // 💡 storeビューは使い回す（毎イベントの再生成と
        // バケット一覧の際限ない増加を避ける）
        let view_key = format!("{}:{}", scope_name, key);
        if let Some(info) = self
            .buckets
            .borrow()
            .iter()
            .find(|info| info.key == view_key)
        {
            return Ok(info.bucket.clone());
        }
        let bucket = Value::empty_object();
        let mut targets: Vec<(String, Value)> = Vec::new();
        for field_decl in list_field(&decl, "fields") {
            let name = str_field(&field_decl, "name");
            let shared = bool_field(&field_decl, "shared");
            if shared && self.host.is_some()
                && self.shared_store_path.is_none()
            {
                return fail(
                    "共有store項目には SABA_SHARED_STORE_PATH の\
                     指定が必要です。"
                        .to_string(),
                );
            }
            let data = if shared {
                &self.shared_data
            } else {
                &self.store_data
            };
            let target = match data.get(&key) {
                Some(value) if value.is_object() => value,
                _ => {
                    let value = Value::empty_object();
                    data.set(&key, value.clone());
                    value
                }
            };
            if target.get(&name).is_none() {
                let default = if bool_field(&field_decl, "has_default") {
                    field(&field_decl, "default").deep_clone()
                } else {
                    Value::Null
                };
                target.set(&name, default);
            }
            bucket.set(
                &name,
                target.get(&name).unwrap_or(Value::Null),
            );
            targets.push((name, target));
        }
        self.buckets.borrow_mut().push(StoreBucketInfo {
            key: view_key,
            bucket: bucket.clone(),
            targets,
        });
        Ok(bucket)
    }

    // 💡 サーバーのvoice状態を取り出す（ホスト提供分を採用）
    fn voice_status_for(
        &self,
        guild_id: &str,
        provided: &Value,
    ) -> Value {
        let mut statuses = self.voice_statuses.borrow_mut();
        if let Some(status) = statuses.get(guild_id) {
            return status.clone();
        }
        let status = initial_voice_status();
        if provided.is_object()
            && provided.get("connected").is_some()
        {
            for (key, value) in provided.entries() {
                status.set(&key, value);
            }
            let count =
                field(&status, "queue_count").as_num().unwrap_or(0.0);
            if count > 0.0 {
                self.voice_queues.borrow_mut().insert(
                    guild_id.to_string(),
                    vec![String::new(); count as usize],
                );
            }
        }
        statuses.insert(guild_id.to_string(), status.clone());
        status
    }

    // 💡 サイドカー応答の状態で写しを更新する
    fn update_voice_status(&self, guild_id: &str, provided: &Value) {
        if !provided.is_object() {
            return;
        }
        let status = self.voice_status_for(guild_id, &Value::Null);
        for (key, value) in provided.entries() {
            status.set(&key, value);
        }
        let count =
            field(&status, "queue_count").as_num().unwrap_or(0.0);
        let mut queues = self.voice_queues.borrow_mut();
        let queue = queues.entry(guild_id.to_string()).or_default();
        queue.resize(count.max(0.0) as usize, String::new());
    }

    // 💡 文脈とstoreを変数の置き場にする
    fn scope(&self, context: &Value) -> VmResult<Scope> {
        let mut scope: Scope = Vec::new();
        for (name, value) in context.entries() {
            scope_set(&mut scope, &name, value);
        }
        // 💡 voice状態の写しを差し込む
        let guild_id = str_field(&field(context, "guild"), "id");
        let provided = context.get("voice").unwrap_or(Value::Null);
        let status = self.voice_status_for(&guild_id, &provided);
        scope_set(&mut scope, "voice", status);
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
        if let Some(path) = &self.store_path {
            save_store_path(&self.ir, path, &self.store_data, false)?;
        }
        if let Some(path) = &self.shared_store_path {
            save_store_path(&self.ir, path, &self.shared_data, true)?;
        }
        Ok(())
    }

    // 💡 storeバケットへの代入を通常・共有先へ即時反映する
    fn sync_bucket_field(&self, bucket: &Value, name: &str) {
        let buckets = self.buckets.borrow().clone();
        for info in buckets.iter().rev() {
            if !same_object(&info.bucket, bucket) {
                continue;
            }
            for (field_name, target) in &info.targets {
                if field_name == name {
                    match bucket.get(name) {
                        Some(value) => target.set(name, value),
                        None => {
                            target.remove(name);
                        }
                    }
                }
            }
            return;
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
        self.apply_options_mode(command, options, scope, false)
    }

    // 💡 スラッシュは任意オプションをnullで埋める（Python版と同等）
    fn apply_options_mode(
        &self,
        command: &Value,
        options: &Value,
        scope: &mut Scope,
        fill_null: bool,
    ) {
        for option in list_field(command, "options") {
            let name = str_field(&option, "name");
            if let Some(value) = options.get(&name) {
                scope_set(scope, &name, value);
            } else if bool_field(&option, "has_default") {
                scope_set(scope, &name, field(&option, "default"));
            } else if fill_null {
                scope_set(scope, &name, Value::Null);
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
            self.apply_options_mode(&command, options, &mut scope, true);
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

    // 💡 autocomplete関数を評価して候補リストを返す
    #[allow(dead_code)]
    fn run_autocomplete(
        &mut self,
        function_name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Vec<Value>> {
        let function = match self.functions.get(function_name) {
            Some(function) => function.clone(),
            None => return Ok(Vec::new()),
        };
        let mut scope = self.scope(context)?;
        for (index, param) in
            list_field(&function, "params").iter().enumerate()
        {
            scope_set(
                &mut scope,
                &to_text(param),
                args.get(index).cloned().unwrap_or(Value::Null),
            );
        }
        let body = list_field(&function, "body");
        match self.run_stmts(&body, &mut scope) {
            Ok(()) => Ok(Vec::new()),
            Err(Flow::Return(value)) => Ok(value.items()),
            Err(Flow::Stop) => Ok(Vec::new()),
            Err(flow) => Err(flow),
        }
    }

    // 💡 per_guild scheduleをギルドごとに実行する
    #[allow(dead_code)]
    fn run_schedule_per_guild(
        &mut self,
        name: &str,
        guilds: &[Value],
        base_context: &Value,
    ) -> VmResult<()> {
        let decl = self
            .section("schedules")
            .into_iter()
            .find(|schedule| str_field(schedule, "name") == name);
        let per_guild = decl
            .as_ref()
            .map(|schedule| bool_field(schedule, "per_guild"))
            .unwrap_or(false);
        if !per_guild {
            return self.run_schedule(name, base_context);
        }
        for guild in guilds {
            let context = Value::empty_object();
            for (key, value) in base_context.entries() {
                context.set(&key, value);
            }
            context.set("guild", guild.clone());
            self.run_schedule(name, &context)?;
        }
        self.save_store()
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
        let mut attachments: Vec<Value> = Vec::new();
        for attachment in list_field(raw, "attachments") {
            attachments.push(host_summary(&self.expr(&attachment, scope)?));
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
            ("attachments".to_string(), Value::list(attachments)),
            (
                "clear_attachments".to_string(),
                Value::Bool(bool_field(raw, "clear_attachments")),
            ),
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
        // 💡 Python版と同じく文字列・リストの繰り返しも受ける
        if op == "*" {
            let repeated = match (left, right) {
                (Value::Str(text), Value::Num(count)) => {
                    Some(Value::Str(
                        text.repeat((*count).max(0.0) as usize),
                    ))
                }
                (Value::Num(count), Value::Str(text)) => {
                    Some(Value::Str(
                        text.repeat((*count).max(0.0) as usize),
                    ))
                }
                (Value::List(_), Value::Num(count)) => {
                    let mut items: Vec<Value> = Vec::new();
                    for _ in 0..((*count).max(0.0) as usize) {
                        items.extend(left.items());
                    }
                    Some(Value::list(items))
                }
                (Value::Num(count), Value::List(_)) => {
                    let mut items: Vec<Value> = Vec::new();
                    for _ in 0..((*count).max(0.0) as usize) {
                        items.extend(right.items());
                    }
                    Some(Value::list(items))
                }
                _ => None,
            };
            if let Some(value) = repeated {
                return Ok(value);
            }
        }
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
                self.emit_message(action)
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
                self.emit_message(action)
            }
            "action" => self.run_action_statement(stmt, scope),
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
                self.sync_bucket_field(&target, &name);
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
                    self.sync_bucket_field(&target, &to_text(&index));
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
                    self.sync_bucket_field(&target, &name);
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
                Err(Flow::Throw {
                    value,
                    line: raw_line_of(stmt),
                })
            }
            "try" => {
                let body = list_field(stmt, "body");
                let mut pending: VmResult<()> =
                    self.run_stmts(&body, scope);
                if let Err(flow) = &pending {
                    let caught = match flow {
                        Flow::Stop
                        | Flow::Return(_)
                        | Flow::Break
                        | Flow::Continue => None,
                        Flow::Throw { .. } | Flow::Error { .. } => {
                            Some(catch_record(flow, line_of(stmt)))
                        }
                    };
                    if let Some(value) = caught {
                        if bool_field(stmt, "has_catch") {
                            let catch_name =
                                str_field(stmt, "catch_name");
                            if !catch_name.is_empty() {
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
            "message_effect" => {
                let stmt = field(expr, "stmt");
                self.stmt(&stmt, scope)?;
                Ok(self.last_message.clone())
            }
            "method" => {
                let target = self
                    .eval_field(expr, "target", scope)?
                    .unwrap_or(Value::Null);
                let mut args: Vec<Value> = Vec::new();
                for arg in list_field(expr, "args") {
                    args.push(self.expr(&arg, scope)?);
                }
                let name = str_field(expr, "name");
                match name.as_str() {
                    "has_role" | "has_any_role" | "has_all_roles"
                    | "has_permission" | "has_any_permission"
                    | "has_all_permissions" => {
                        let context = scope_get(scope, "__context__")
                            .unwrap_or_else(Value::empty_object);
                        let mut all = vec![target];
                        all.extend(args);
                        return self.role_permission_builtin(
                            &name, &all, &context,
                        );
                    }
                    _ => {}
                }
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
                if name == "length" || name == "count" || name == "size" {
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
                        Value::Object(_) => {
                            return Ok(Value::Num(
                                target.entries().len() as f64,
                            ))
                        }
                        _ => {}
                    }
                }
                if target.is_object() {
                    // 💡 実フィールド（voice.queue_count等）を優先し、
                    // 無いときだけ *_count を一覧の件数として補う
                    if let Some(value) = target.get(&name) {
                        return Ok(value);
                    }
                    if let Some(base) = name.strip_suffix("_count") {
                        let list_name = format!("{}s", base);
                        let count = target
                            .get(&list_name)
                            .map(|value| value.items().len())
                            .unwrap_or(0);
                        return Ok(Value::Num(count as f64));
                    }
                    return Ok(target
                        .get(&name)
                        .unwrap_or(Value::Null));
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
                // 💡 添字エラーは本体と同じ文面で、行番号は別に保持する
                let line = raw_line_of(expr);
                match &target {
                    Value::Object(_) => {
                        let Value::Str(key) = &index else {
                            return fail_at(
                                "レコードのキーは文字列に\
                                 してください。"
                                    .to_string(),
                                line,
                            );
                        };
                        match target.get(key) {
                            Some(value) => Ok(value),
                            None => fail_at(
                                format!(
                                    "レコードにキー {} が\
                                     ありません。",
                                    key
                                ),
                                line,
                            ),
                        }
                    }
                    Value::List(_) | Value::Str(_) => {
                        // 💡 真偽値は添字に使えない（数値だけ受ける）
                        let raw = match index.as_num() {
                            Some(number)
                                if number.is_finite()
                                    && number.fract() == 0.0 =>
                            {
                                number
                            }
                            _ => {
                                return fail_at(
                                    "添字は整数にしてください。"
                                        .to_string(),
                                    line,
                                )
                            }
                        };
                        // 💡 文字列はコードポイント（chars）単位
                        let chars: Vec<char> = match &target {
                            Value::Str(text) => {
                                text.chars().collect()
                            }
                            _ => Vec::new(),
                        };
                        let items = target.items();
                        let length = if matches!(
                            target,
                            Value::Str(_)
                        ) {
                            chars.len()
                        } else {
                            items.len()
                        };
                        if raw < -(length as f64)
                            || raw >= length as f64
                        {
                            return fail_at(
                                format!(
                                    "添字 {} は範囲外です\
                                     （{}件）。",
                                    format_number(raw),
                                    length
                                ),
                                line,
                            );
                        }
                        let mut position = raw as i64;
                        if position < 0 {
                            position += length as i64;
                        }
                        if matches!(target, Value::Str(_)) {
                            Ok(Value::Str(
                                chars[position as usize]
                                    .to_string(),
                            ))
                        } else {
                            Ok(items[position as usize].clone())
                        }
                    }
                    _ => fail_at(
                        "添字を使えるのはリスト・文字列・\
                         レコードです。"
                            .to_string(),
                        line,
                    ),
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
                Value::Null => Ok(Value::Num(0.0)),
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
                if is_host_builtin(&name) {
                    let context = scope_get(scope, "__context__")
                        .unwrap_or_else(Value::empty_object);
                    return self.host_builtin(&name, &args, &context);
                }
                if let Some(value) = self.pure_builtin(&name, &args)? {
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
                known.extend(HOST_BUILTIN_NAMES.iter().map(|n| n.to_string()));
                known.extend(["random_int","random_number","chance","choice","random_choice","shuffle"].iter().map(|n| n.to_string()));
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

// 📌 IR v5ホスト境界（env・http検証・Discord参照・session等）
// 💡 Python版HOST_BUILTINSと同じ名前一覧
const HOST_BUILTIN_NAMES: &[&str] = &[
    "env", "env_list", "env_set", "env_clear", "env_list_add",
    "env_list_remove", "env_list_reset",
    "http_get", "http_post", "http_put", "http_patch",
    "http_delete", "http_head", "http_request",
    "find_channel", "find_role", "find_member", "fetch_member",
    "search_members", "list_members", "role_members",
    "list_roles", "search_roles", "list_channels",
    "search_channels", "list_categories", "fetch_message",
    "fetch_messages", "search_messages", "purge_messages",
    "create_channel", "create_role", "create_dm", "open_dm",
    "create_invite", "list_invites", "create_webhook",
    "list_webhooks", "create_thread", "create_forum_post",
    "list_threads", "find_thread", "create_forum_tag",
    "list_forum_tags", "start_stage", "stage_instance",
    "create_scheduled_event", "list_scheduled_events",
    "find_scheduled_event", "fetch_audit_logs",
    "create_automod_rule", "list_automod_rules",
    "create_emoji", "list_emojis", "find_emoji",
    "create_sticker", "list_stickers", "find_sticker",
    "create_soundboard_sound", "list_soundboard_sounds",
    "find_soundboard_sound", "local_file", "spoiler_file",
    "download_attachment", "first_attachment",
    "reaction_users", "list_reaction_users", "guild_emoji",
    "emoji_mention", "has_permission", "has_any_permission",
    "has_all_permissions", "member_permissions",
    "bot_permissions", "has_role", "has_any_role",
    "has_all_roles", "is_owner", "is_administrator",
    "is_bot_owner", "bot_owner_ids", "list_channel_overwrites",
    "channel_overwrite", "session_set", "session_get",
    "session_exists", "session_delete", "session_keys",
    "invite_join", "invite_leave", "invite_snapshot",
    "invite_stats", "invite_stats_for", "store_entries",
    "store_sum", "store_count", "top_members",
    "tts_speakers", "transcribe_file", "delete_recording",
];

// 💡 ホスト組み込みかどうかを判定する
fn is_host_builtin(name: &str) -> bool {
    HOST_BUILTIN_NAMES.contains(&name)
}

// 💡 同じレコード実体かどうか
fn same_object(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

// 💡 秘密らしいキー名を落として複製する（Python版_host_summary）
fn host_summary(value: &Value) -> Value {
    match value {
        Value::List(_) => Value::list(
            value.items().iter().map(host_summary).collect(),
        ),
        Value::Object(_) => {
            let out = Value::empty_object();
            for (key, item) in value.entries() {
                if matches!(
                    key.as_str(),
                    "token" | "authorization" | "bearer" | "secret"
                ) {
                    continue;
                }
                out.set(&key, host_summary(&item));
            }
            out
        }
        other => other.clone(),
    }
}

// 📌 音声操作（共通音声サイドカーへ委譲する）
// 💡 正規形はVOICE_SIDECAR.mdとPython版voice_spec.pyが正本。
// 💡 dry-run記録はkind,name,guild_id,channel_id,args,optionsの順で、
// 💡 optionsの省略項目も既定値で必ず出す。実接続の委譲本文は
// 💡 正規形からkindを除いた形をPOST /v1/voiceへ送る
const VOICE_ACTIONS: [&str; 9] = [
    "join_voice", "leave_voice", "play", "speak",
    "pause_playback", "resume_playback", "stop_playback",
    "start_recording", "stop_recording",
];

// 💡 音声系のホスト境界組み込み
const VOICE_BUILTINS: [&str; 3] = [
    "tts_speakers", "transcribe_file", "delete_recording",
];

// 💡 音声操作かどうか
fn is_voice_action(name: &str) -> bool {
    VOICE_ACTIONS.contains(&name)
}

// 💡 音声系組み込みかどうか
fn is_voice_builtin(name: &str) -> bool {
    VOICE_BUILTINS.contains(&name)
}

// 💡 宣言値が有効かどうか（真偽・enabled付きレコード・文字列）
fn decl_enabled(value: &Value) -> bool {
    match value {
        Value::Bool(flag) => *flag,
        Value::Str(text) => matches!(
            text.trim().to_ascii_lowercase().as_str(),
            "enabled" | "true" | "on" | "yes"
        ),
        Value::Object(_) => match value.get("enabled") {
            Some(enabled) => enabled.truthy(),
            None => true,
        },
        _ => false,
    }
}

// 💡 voice_recording宣言が有効かどうか
fn voice_recording_declared(bot: &Value) -> bool {
    match bot.get("voice_recording") {
        Some(value) => decl_enabled(&value),
        None => false,
    }
}

// 💡 メンバー要約（id、name、botの順）
fn member_summary(member: &Value) -> Value {
    if !member.is_object() {
        return Value::Null;
    }
    Value::object(vec![
        ("id".to_string(), Value::Str(str_field(member, "id"))),
        (
            "name".to_string(),
            Value::Str(str_field(member, "name")),
        ),
        (
            "bot".to_string(),
            Value::Bool(bool_field(member, "bot")),
        ),
    ])
}

// 💡 チャンネル要約（id、name、type、membersの順）
fn channel_summary(channel: &Value) -> Value {
    if !channel.is_object() {
        return Value::Null;
    }
    let members: Vec<Value> = list_field(channel, "members")
        .iter()
        .map(member_summary)
        .filter(|member| !matches!(member, Value::Null))
        .collect();
    Value::object(vec![
        ("id".to_string(), Value::Str(str_field(channel, "id"))),
        (
            "name".to_string(),
            Value::Str(str_field(channel, "name")),
        ),
        (
            "type".to_string(),
            Value::Str(str_field(channel, "type")),
        ),
        ("members".to_string(), Value::list(members)),
    ])
}

// 💡 voice状態の初期値（項目順は仕様どおり）
fn initial_voice_status() -> Value {
    Value::object(vec![
        ("connected".to_string(), Value::Bool(false)),
        ("playing".to_string(), Value::Bool(false)),
        ("paused".to_string(), Value::Bool(false)),
        ("channel".to_string(), Value::Null),
        ("queue_count".to_string(), Value::Num(0.0)),
        ("current".to_string(), Value::Str(String::new())),
        ("recording".to_string(), Value::Bool(false)),
        ("transcribing".to_string(), Value::Bool(false)),
        ("listening".to_string(), Value::Bool(false)),
    ])
}

// 💡 正規アクションをvoice状態へ反映する
fn apply_voice_action(
    status: &Value,
    queue: &mut Vec<String>,
    action: &Value,
    channel: &Value,
) {
    let name = str_field(action, "name");
    let options = field(action, "options");
    let args = list_field(action, "args");
    match name.as_str() {
        "join_voice" => {
            let listen = bool_field(&options, "listen");
            if bool_field(status, "connected")
                && bool_field(status, "listening") != listen
            {
                queue.clear();
                status.set("current", Value::Str(String::new()));
                status.set("paused", Value::Bool(false));
            }
            status.set("connected", Value::Bool(true));
            status.set("listening", Value::Bool(listen));
            if channel.is_object() {
                status.set("channel", channel_summary(channel));
            }
        }
        "leave_voice" => {
            queue.clear();
            for (key, value) in initial_voice_status().entries() {
                status.set(&key, value);
            }
        }
        "play" | "speak" => {
            let current = to_text(args.first().unwrap_or(&Value::Null));
            if str_field(status, "current").is_empty() {
                status.set("current", Value::Str(current));
            } else {
                queue.push(current);
            }
        }
        "pause_playback" => {
            if !str_field(status, "current").is_empty() {
                status.set("paused", Value::Bool(true));
            }
        }
        "resume_playback" => {
            status.set("paused", Value::Bool(false));
        }
        "stop_playback" => {
            queue.clear();
            status.set("current", Value::Str(String::new()));
            status.set("paused", Value::Bool(false));
        }
        "start_recording" => {
            status.set("recording", Value::Bool(true));
        }
        "stop_recording" => {
            status.set("recording", Value::Bool(false));
            status.set("transcribing", Value::Bool(false));
        }
        _ => {}
    }
    status.set(
        "queue_count",
        Value::Num(queue.len() as f64),
    );
    let playing = !str_field(status, "current").is_empty()
        && !bool_field(status, "paused");
    status.set("playing", Value::Bool(playing));
}

// 💡 読み上げ用に文章を整える（Python版clean_speech_textと同等）
fn clean_speech_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        let rest: String = chars[index..].iter().collect();
        if chars[index] == '<' {
            if let Some((replacement, consumed)) =
                speech_markup(&chars[index..])
            {
                out.push_str(&replacement);
                index += consumed;
                continue;
            }
        }
        if rest.starts_with("http://")
            || rest.starts_with("https://")
        {
            while index < chars.len()
                && !chars[index].is_whitespace()
            {
                index += 1;
            }
            out.push_str("リンク");
            continue;
        }
        if rest.starts_with("@everyone") {
            out.push_str("全員");
            index += "@everyone".chars().count();
            continue;
        }
        if rest.starts_with("@here") {
            out.push_str("ここにいる人");
            index += "@here".chars().count();
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

// 💡 メンション・カスタム絵文字の置き換え（消費文字数付き）
fn speech_markup(chars: &[char]) -> Option<(String, usize)> {
    let text: String = chars.iter().collect();
    let end = text.find('>')?;
    let inner: Vec<char> = text[1..end].chars().collect();
    let consumed = text[..=end].chars().count();
    // 💡 カスタム絵文字 <:name:id> / <a:name:id> は名前だけ読む
    let body: String = inner.iter().collect();
    let emoji = body.strip_prefix("a:").unwrap_or(&body);
    if let Some(rest) = emoji.strip_prefix(':') {
        if let Some((name, id)) = rest.rsplit_once(':') {
            if !name.is_empty()
                && name.chars().all(|ch| {
                    ch.is_ascii_alphanumeric() || ch == '_'
                })
                && !id.is_empty()
                && id.chars().all(|ch| ch.is_ascii_digit())
            {
                return Some((name.to_string(), consumed));
            }
        }
    }
    // 💡 メンション <@id> / <@!id> / <@&id> / <#id>
    let digits = if inner.len() >= 2
        && inner[0] == '@'
        && (inner[1] == '!' || inner[1] == '&')
    {
        &inner[2..]
    } else if !inner.is_empty()
        && (inner[0] == '@' || inner[0] == '#')
    {
        &inner[1..]
    } else {
        return None;
    };
    if !digits.is_empty()
        && digits.iter().all(|ch| ch.is_ascii_digit())
    {
        return Some(("メンション".to_string(), consumed));
    }
    None
}

// 💡 文章を上限以内へ分ける（Python版split_speechと同等）
fn split_speech(text: &str, limit: usize) -> Vec<String> {
    let mut rest: Vec<char> = text.chars().collect();
    if rest.len() <= limit {
        return if rest.is_empty() {
            Vec::new()
        } else {
            vec![text.to_string()]
        };
    }
    let mut chunks = Vec::new();
    while rest.len() > limit {
        let window = &rest[..limit];
        let mut cut: i64 = -1;
        for mark in ['。', '！', '？', '!', '?', '、', ' ', '\n'] {
            if let Some(found) =
                window.iter().rposition(|ch| *ch == mark)
            {
                if found as i64 > cut {
                    cut = found as i64;
                }
            }
        }
        if cut < (limit / 3) as i64 {
            cut = limit as i64 - 1;
        }
        let cut = cut as usize;
        let chunk: String =
            rest[..=cut].iter().collect::<String>().trim().to_string();
        let tail: String =
            rest[cut + 1..].iter().collect::<String>().trim().to_string();
        if !chunk.is_empty() {
            chunks.push(chunk);
        }
        rest = tail.chars().collect();
    }
    if !rest.is_empty() {
        chunks.push(rest.iter().collect());
    }
    chunks.into_iter().filter(|chunk| !chunk.is_empty()).collect()
}

// 💡 メンション無効化（Python版sanitize_mentionsと同等）
fn sanitize_mentions_text(text: &str) -> String {
    let out = text
        .replace("@everyone", "@\u{200b}everyone")
        .replace("@here", "@\u{200b}here");
    // 💡 ロールメンション <@&id> にもゼロ幅空白を入れる
    let chars: Vec<char> = out.chars().collect();
    let mut result = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '<'
            && index + 2 < chars.len()
            && chars[index + 1] == '@'
            && chars[index + 2] == '&'
        {
            result.push_str("<@\u{200b}&");
            index += 3;
            continue;
        }
        result.push(chars[index]);
        index += 1;
    }
    result
}

// 💡 数値として読む（数値文字列・真偽もPython版と同じく受ける）
fn voice_number(value: &Value) -> Option<f64> {
    match value {
        Value::Num(number) => Some(*number),
        Value::Bool(flag) => Some(if *flag { 1.0 } else { 0.0 }),
        Value::Str(text) => text.trim().parse::<f64>().ok(),
        _ => None,
    }
}

// 💡 音声ファイルの相対パスを検査する
fn check_audio_path(text: &str, line: usize) -> VmResult<String> {
    let path = text.trim().to_string();
    if path.contains("://")
        || path.starts_with("http:")
        || path.starts_with("https:")
    {
        return fail_at(
            "play ではURLを再生できません。\
             Botフォルダへ置いた音声ファイルの\
             相対パスを指定してください。"
                .to_string(),
            Some(line),
        );
    }
    let normalized = path.replace('\\', "/");
    if normalized.is_empty()
        || normalized.starts_with('/')
        || normalized.starts_with('~')
        || normalized.split('/').any(|part| part == "..")
    {
        return fail_at(
            "play のパスはBotフォルダ内の相対パスに\
             してください（例: audio/chime.mp3）。"
                .to_string(),
            Some(line),
        );
    }
    let suffix = match normalized.rsplit_once('.') {
        Some((_, ext)) => format!(".{}", ext.to_ascii_lowercase()),
        None => String::new(),
    };
    if !matches!(
        suffix.as_str(),
        ".mp3" | ".wav" | ".ogg" | ".opus" | ".m4a" | ".flac"
            | ".webm"
    ) {
        return fail_at(
            "play できるのは mp3、wav、ogg、opus、\
             m4a、flac、webm ファイルです。"
                .to_string(),
            Some(line),
        );
    }
    Ok(normalized)
}

// 💡 読み上げ上限と超過時の扱い（宣言なしは既定200文字・error）
fn speech_limit(
    bot: &Value,
    environ: Option<&HashMap<String, String>>,
) -> (usize, String) {
    let mut max_chars = field(bot, "speech_max_chars")
        .as_num()
        .map(|value| value as i64);
    let mut on_exceed = str_field(bot, "speech_on_exceed");
    if let Some(speech) = bot.get("speech") {
        if speech.is_object() {
            if let Some(value) = speech
                .get("max_chars")
                .or_else(|| speech.get("speech_max_chars"))
                .and_then(|value| value.as_num())
            {
                max_chars = Some(value as i64);
            }
            let text = str_field(&speech, "on_exceed");
            if !text.is_empty() {
                on_exceed = text;
            }
        }
    }
    let mut limit = max_chars
        .filter(|value| *value >= 1 && *value <= 2000)
        .map(|value| value as usize)
        .unwrap_or(200);
    // 💡 実接続では環境変数が優先する（dry-runでは読まない）
    if let Some(environ) = environ {
        if let Some(raw) = environ.get("SABA_TTS_MAX_CHARS") {
            if let Ok(value) = raw.trim().parse::<i64>() {
                if (1..=2000).contains(&value) {
                    limit = value as usize;
                }
            }
        }
    }
    let on_exceed = if matches!(
        on_exceed.as_str(),
        "error" | "truncate" | "split"
    ) {
        on_exceed
    } else {
        "error".to_string()
    };
    (limit, on_exceed)
}

// 💡 言語コードを検査する（空文字は自動判定）
fn check_language(text: &str, line: usize) -> VmResult<String> {
    let language = text.trim().to_string();
    if language.is_empty() {
        return Ok(language);
    }
    let (head, tail) = match language.split_once('-') {
        Some((head, tail)) => (head, Some(tail)),
        None => (language.as_str(), None),
    };
    let valid = (2..=3).contains(&head.len())
        && head.chars().all(|ch| ch.is_ascii_alphabetic())
        && match tail {
            None => true,
            Some(tail) => {
                (2..=8).contains(&tail.len())
                    && tail
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric())
            }
        };
    if !valid {
        return fail_at(
            "文字起こしの language は \"ja\" のような\
             言語コードにしてください。"
                .to_string(),
            Some(line),
        );
    }
    Ok(language)
}

// 💡 正規アクション1件を作る（フィールド順は仕様どおり）
fn voice_record(
    name: &str,
    guild_id: &str,
    channel_id: Value,
    args: Vec<Value>,
    options: Value,
) -> Value {
    Value::object(vec![
        ("kind".to_string(), Value::Str("action".to_string())),
        ("name".to_string(), Value::Str(name.to_string())),
        (
            "guild_id".to_string(),
            Value::Str(guild_id.to_string()),
        ),
        ("channel_id".to_string(), channel_id),
        ("args".to_string(), Value::list(args)),
        ("options".to_string(), options),
    ])
}

// 📌 音声操作を正規形へそろえる
// 💡 戻り値は（記録、参加先チャンネル）の列。告知sendが先頭に入る
#[allow(clippy::too_many_arguments)]
fn normalize_voice_action(
    bot: &Value,
    name: &str,
    guild_id: &str,
    args: &[Value],
    options: &Value,
    notice_channel: &Value,
    queue_count: usize,
    environ: Option<&HashMap<String, String>>,
    line: usize,
) -> VmResult<Vec<(Value, Value)>> {
    if guild_id.is_empty() || guild_id == "dm" {
        return fail_at(
            format!("{} はサーバー内だけで使えます。", name),
            Some(line),
        );
    }
    if let Some(intents) = bot.get("intents") {
        let has = intents
            .items()
            .iter()
            .any(|item| to_text(item) == "guild_voice_states");
        if !has {
            return fail_at(
                format!(
                    "{} には bot 宣言の intents に \
                     guild_voice_states が必要です。",
                    name
                ),
                Some(line),
            );
        }
    }
    let allowed: &[&str] = match name {
        "join_voice" => &["listen", "reason"],
        "play" => &["volume", "loop"],
        "speak" => &["speaker", "rate", "volume"],
        "start_recording" => &[
            "consent_notice", "notice_channel", "max_seconds",
            "language", "transcribe", "keep_recording",
        ],
        "stop_recording" => &["transcribe", "keep_recording"],
        _ => &[],
    };
    for (key, _) in options.entries() {
        if !allowed.contains(&key.as_str()) {
            let mut names: Vec<&str> = allowed.to_vec();
            names.sort();
            let usable = if names.is_empty() {
                "なし".to_string()
            } else {
                names.join("、")
            };
            return fail_at(
                format!(
                    "{} に {} は書けません。使えるのは {} です。",
                    name, key, usable
                ),
                Some(line),
            );
        }
    }
    let arg0 = args.first().cloned().unwrap_or(Value::Null);
    let opt = |key: &str| options.get(key);
    match name {
        "join_voice" => {
            let channel = arg0.clone();
            let channel_id = if channel.is_object() {
                str_field(&channel, "id")
            } else {
                String::new()
            };
            if channel_id.is_empty() {
                return fail_at(
                    "参加先のボイスチャンネルがありません。\
                     先にVCへ入ってから実行してください。"
                        .to_string(),
                    Some(line),
                );
            }
            let kind = str_field(&channel, "type");
            if !bool_field(&channel, "voice")
                && !matches!(kind.as_str(), "voice" | "stage_voice")
            {
                return fail_at(
                    "join_voice にはボイスチャンネルが必要です。\
                     member.voice_channel や voice_channel 型の\
                     オプションを使ってください。"
                        .to_string(),
                    Some(line),
                );
            }
            let listen = opt("listen")
                .map(|value| value.truthy())
                .unwrap_or(false);
            if listen && !voice_recording_declared(bot) {
                return fail_at(
                    "join_voice listen には bot 宣言の \
                     voice_recording enabled が必要です。\
                     音声受信は明示opt-inのときだけ有効になります。"
                        .to_string(),
                    Some(line),
                );
            }
            let reason = opt("reason")
                .map(|value| to_text(&value))
                .unwrap_or_default();
            Ok(vec![(
                voice_record(
                    name,
                    guild_id,
                    Value::Str(channel_id.clone()),
                    vec![Value::Str(channel_id)],
                    Value::object(vec![
                        ("listen".to_string(), Value::Bool(listen)),
                        ("reason".to_string(), Value::Str(reason)),
                    ]),
                ),
                channel,
            )])
        }
        "play" | "speak" => {
            if queue_count >= 20 {
                return fail_at(
                    "再生キューがいっぱいです（20件まで）。\
                     stop_playback で止めるか、終わるまで\
                     待ってください。"
                        .to_string(),
                    Some(line),
                );
            }
            let volume = match opt("volume") {
                Some(value) => {
                    let number =
                        voice_number(&value).unwrap_or(f64::NAN);
                    if !(0.0..=2.0).contains(&number) {
                        return fail_at(
                            "volume は0〜2にしてください。"
                                .to_string(),
                            Some(line),
                        );
                    }
                    number
                }
                None => 1.0,
            };
            if name == "play" {
                let path = check_audio_path(&to_text(&arg0), line)?;
                let loop_flag = opt("loop")
                    .map(|value| value.truthy())
                    .unwrap_or(false);
                return Ok(vec![(
                    voice_record(
                        name,
                        guild_id,
                        Value::Null,
                        vec![Value::Str(path)],
                        Value::object(vec![
                            (
                                "volume".to_string(),
                                Value::Num(volume),
                            ),
                            (
                                "loop".to_string(),
                                Value::Bool(loop_flag),
                            ),
                        ]),
                    ),
                    Value::Null,
                )]);
            }
            let rate = match opt("rate") {
                Some(value) => {
                    let number =
                        voice_number(&value).unwrap_or(f64::NAN);
                    if !(0.5..=2.0).contains(&number) {
                        return fail_at(
                            "rate は0.5〜2にしてください。"
                                .to_string(),
                            Some(line),
                        );
                    }
                    number
                }
                None => 1.0,
            };
            let speaker = match opt("speaker") {
                Some(value) if !matches!(value, Value::Null) => {
                    let number =
                        voice_number(&value).unwrap_or(f64::NAN);
                    if number.fract() != 0.0
                        || !(0.0..=10000.0).contains(&number)
                    {
                        return fail_at(
                            "speaker は0〜10000の整数に\
                             してください。"
                                .to_string(),
                            Some(line),
                        );
                    }
                    Value::Num(number)
                }
                _ => Value::Null,
            };
            let text = sanitize_mentions_text(
                &clean_speech_text(&to_text(&arg0)),
            );
            if text.is_empty() {
                return fail_at(
                    "speak の文章が空です。".to_string(),
                    Some(line),
                );
            }
            let (limit, on_exceed) = speech_limit(bot, environ);
            let chunks = if text.chars().count() > limit
                && on_exceed == "error"
            {
                return fail_at(
                    format!(
                        "speak の文章は{}文字以内にしてください。\
                         上限は bot 宣言の speech \
                         {{ max_chars 数値 }} か環境変数 \
                         SABA_TTS_MAX_CHARS で変えられ、\
                         on_exceed split / truncate も選べます。",
                        limit
                    ),
                    Some(line),
                );
            } else if on_exceed == "truncate" {
                vec![text.chars().take(limit).collect::<String>()]
            } else if on_exceed == "split" {
                split_speech(&text, limit)
            } else {
                vec![text]
            };
            if queue_count + chunks.len() > 20 {
                return fail_at(
                    "再生キューがいっぱいです（20件まで）。\
                     stop_playback で止めるか、終わるまで\
                     待ってください。"
                        .to_string(),
                    Some(line),
                );
            }
            Ok(chunks
                .into_iter()
                .map(|chunk| {
                    (
                        voice_record(
                            name,
                            guild_id,
                            Value::Null,
                            vec![Value::Str(chunk)],
                            Value::object(vec![
                                ("speaker".to_string(), speaker.clone()),
                                ("rate".to_string(), Value::Num(rate)),
                                (
                                    "volume".to_string(),
                                    Value::Num(volume),
                                ),
                            ]),
                        ),
                        Value::Null,
                    )
                })
                .collect())
        }
        "start_recording" => {
            if !voice_recording_declared(bot) {
                return fail_at(
                    "start_recording には bot 宣言の \
                     voice_recording enabled が必要です。\
                     録音は既定で無効です。"
                        .to_string(),
                    Some(line),
                );
            }
            let raw_notice = opt("consent_notice")
                .map(|value| to_text(&value))
                .unwrap_or_default();
            if raw_notice.trim().is_empty() {
                return fail_at(
                    "start_recording には consent_notice が\
                     必要です（例: start_recording \
                     consent_notice \"録音を開始します\" \
                     max_seconds 60）。参加者への告知なしに\
                     録音はできません。"
                        .to_string(),
                    Some(line),
                );
            }
            let notice =
                sanitize_mentions_text(raw_notice.trim());
            if !(1..=500).contains(&notice.chars().count()) {
                return fail_at(
                    "consent_notice は1〜500文字にしてください。"
                        .to_string(),
                    Some(line),
                );
            }
            let notice_id = match opt("notice_channel") {
                Some(value) if value.is_object() => {
                    str_field(&value, "id")
                }
                Some(value) => to_text(&value).trim().to_string(),
                None => {
                    if notice_channel.is_object() {
                        str_field(notice_channel, "id")
                    } else {
                        String::new()
                    }
                }
            };
            if notice_id.is_empty() {
                return fail_at(
                    "録音の告知先チャンネルがありません。\
                     notice_channel で指定してください。"
                        .to_string(),
                    Some(line),
                );
            }
            let max_seconds = match opt("max_seconds") {
                Some(value) => {
                    let number =
                        voice_number(&value).unwrap_or(f64::NAN);
                    if number.fract() != 0.0
                        || !(1.0..=600.0).contains(&number)
                    {
                        return fail_at(
                            "max_seconds は1〜600の整数に\
                             してください。"
                                .to_string(),
                            Some(line),
                        );
                    }
                    number
                }
                None => 60.0,
            };
            let language = check_language(
                &opt("language")
                    .map(|value| to_text(&value))
                    .unwrap_or_default(),
                line,
            )?;
            let transcribe = opt("transcribe")
                .map(|value| value.truthy())
                .unwrap_or(false);
            let keep = opt("keep_recording")
                .map(|value| value.truthy())
                .unwrap_or(false);
            Ok(vec![
                (
                    Value::object(vec![
                        (
                            "kind".to_string(),
                            Value::Str("send".to_string()),
                        ),
                        ("text".to_string(), Value::Str(notice.clone())),
                        (
                            "channel".to_string(),
                            Value::Str(notice_id.clone()),
                        ),
                    ]),
                    Value::Null,
                ),
                (
                    voice_record(
                        name,
                        guild_id,
                        Value::Null,
                        Vec::new(),
                        Value::object(vec![
                            (
                                "consent_notice".to_string(),
                                Value::Str(notice),
                            ),
                            (
                                "notice_channel_id".to_string(),
                                Value::Str(notice_id),
                            ),
                            (
                                "max_seconds".to_string(),
                                Value::Num(max_seconds),
                            ),
                            (
                                "language".to_string(),
                                Value::Str(language),
                            ),
                            (
                                "transcribe".to_string(),
                                Value::Bool(transcribe),
                            ),
                            (
                                "keep_recording".to_string(),
                                Value::Bool(keep),
                            ),
                        ]),
                    ),
                    Value::Null,
                ),
            ])
        }
        "stop_recording" => {
            // 💡 止める操作は宣言が無くても許可する
            let transcribe = opt("transcribe")
                .map(|value| value.truthy())
                .unwrap_or(false);
            let keep = opt("keep_recording")
                .map(|value| value.truthy())
                .unwrap_or(false);
            Ok(vec![(
                voice_record(
                    name,
                    guild_id,
                    Value::Null,
                    Vec::new(),
                    Value::object(vec![
                        (
                            "transcribe".to_string(),
                            Value::Bool(transcribe),
                        ),
                        (
                            "keep_recording".to_string(),
                            Value::Bool(keep),
                        ),
                    ]),
                ),
                Value::Null,
            )])
        }
        _ => Ok(vec![(
            voice_record(
                name,
                guild_id,
                Value::Null,
                Vec::new(),
                Value::empty_object(),
            ),
            Value::Null,
        )]),
    }
}

// 💡 Botフォルダ内相対パスを検査する（Python版mediaと同等）
fn validate_relative_path(
    text: &str,
    what: &str,
    line: usize,
) -> VmResult<String> {
    let raw = text.trim().replace('\\', "/");
    if raw.contains("://")
        || raw.starts_with("http:")
        || raw.starts_with("https:")
    {
        return fail_at(
            format!(
                "{} ではURLを使えません。Botフォルダへ置いた\
                 ファイルの相対パスを指定してください。",
                what
            ),
            Some(line),
        );
    }
    let parts: Vec<&str> = raw
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    let invalid = || {
        fail_at::<String>(
            format!(
                "{} のパスはBotフォルダ内の相対パスに\
                 してください（例: assets/cat.png）。",
                what
            ),
            Some(line),
        )
    };
    if parts.is_empty()
        || raw.starts_with('/')
        || raw.starts_with('~')
        || parts.iter().any(|part| *part == "..")
        || parts[0].contains(':')
    {
        return invalid();
    }
    let path = parts.join("/");
    let suffix = match path.rsplit_once('.') {
        Some((_, ext)) => format!(".{}", ext.to_ascii_lowercase()),
        None => String::new(),
    };
    if matches!(
        suffix.as_str(),
        ".exe" | ".dll" | ".bat" | ".cmd" | ".sh" | ".ps1"
            | ".msi" | ".com" | ".scr" | ".jar" | ".app" | ".dmg"
            | ".vbs" | ".js" | ".html" | ".htm"
    ) {
        return fail_at(
            format!(
                "{} では実行形式のファイル（{}）を扱えません。",
                what, suffix
            ),
            Some(line),
        );
    }
    if !matches!(
        suffix.as_str(),
        ".flac" | ".m4a" | ".mp3" | ".ogg" | ".opus" | ".wav"
            | ".webm"
    ) {
        return fail_at(
            format!(
                "{} に使えるのは.flac、.m4a、.mp3、.ogg、\
                 .opus、.wav、.webm ファイルです。",
                what
            ),
            Some(line),
        );
    }
    Ok(path)
}

// 📌 音声系組み込みを正規化する（host_callの引数列を返す）
fn normalize_voice_builtin(
    bot: &Value,
    name: &str,
    args: &[Value],
    line: usize,
) -> VmResult<Vec<Value>> {
    match name {
        "tts_speakers" => Ok(Vec::new()),
        "transcribe_file" => {
            let first =
                args.first().cloned().unwrap_or(Value::Null);
            let raw = if first.is_object() {
                let path = str_field(&first, "path");
                if !path.is_empty() {
                    path
                } else {
                    str_field(&first, "filename")
                }
            } else {
                to_text(&first)
            };
            let path =
                validate_relative_path(&raw, "transcribe_file", line)?;
            let options =
                args.get(1).cloned().unwrap_or(Value::Null);
            let language = check_language(
                &if options.is_object() {
                    str_field(&options, "language")
                } else {
                    String::new()
                },
                line,
            )?;
            let prompt = if options.is_object() {
                str_field(&options, "prompt")
            } else {
                String::new()
            };
            if prompt.chars().count() > 2000 {
                return fail_at(
                    "文字起こしの prompt は2000文字までに\
                     してください。"
                        .to_string(),
                    Some(line),
                );
            }
            Ok(vec![
                Value::Str(path),
                Value::object(vec![
                    ("language".to_string(), Value::Str(language)),
                    ("prompt".to_string(), Value::Str(prompt)),
                ]),
            ])
        }
        _ => {
            // 💡 delete_recording
            if !voice_recording_declared(bot) {
                return fail_at(
                    "delete_recording には bot 宣言の \
                     voice_recording enabled が必要です。"
                        .to_string(),
                    Some(line),
                );
            }
            let first =
                args.first().cloned().unwrap_or(Value::Null);
            let raw = if first.is_object() {
                let path = str_field(&first, "path");
                if !path.is_empty() {
                    path
                } else {
                    str_field(&first, "filename")
                }
            } else {
                to_text(&first)
            };
            let path =
                validate_relative_path(&raw, "delete_recording", line)?;
            if !path.starts_with("recordings/") {
                return fail_at(
                    "delete_recording できるのは recordings/ 配下の\
                     録音だけです。"
                        .to_string(),
                    Some(line),
                );
            }
            Ok(vec![Value::Str(path)])
        }
    }
}

// 💡 録音レコード（項目順は仕様どおり）
fn recording_record(
    path: &str,
    channel: &Value,
    guild_id: &str,
    guild_name: &str,
    member_count: usize,
) -> Value {
    let filename = path
        .rsplit('/')
        .next()
        .unwrap_or(path)
        .to_string();
    Value::object(vec![
        ("path".to_string(), Value::Str(path.to_string())),
        ("filename".to_string(), Value::Str(filename)),
        ("size".to_string(), Value::Num(44.0)),
        ("duration_seconds".to_string(), Value::Num(1.0)),
        ("channel".to_string(), channel_summary(channel)),
        (
            "guild".to_string(),
            Value::object(vec![
                ("id".to_string(), Value::Str(guild_id.to_string())),
                (
                    "name".to_string(),
                    Value::Str(guild_name.to_string()),
                ),
            ]),
        ),
        (
            "member_count".to_string(),
            Value::Num(member_count as f64),
        ),
        ("transcribed".to_string(), Value::Bool(false)),
        ("deleted".to_string(), Value::Bool(false)),
    ])
}

// 💡 文字起こしレコード（項目順は仕様どおり）
fn transcript_record(
    text: &str,
    language: &str,
    duration_seconds: f64,
    channel: &Value,
    guild_id: &str,
    guild_name: &str,
) -> Value {
    Value::object(vec![
        ("text".to_string(), Value::Str(text.to_string())),
        (
            "language".to_string(),
            Value::Str(language.to_string()),
        ),
        (
            "duration_seconds".to_string(),
            Value::Num(duration_seconds),
        ),
        ("member".to_string(), Value::Null),
        ("channel".to_string(), channel_summary(channel)),
        (
            "guild".to_string(),
            Value::object(vec![
                ("id".to_string(), Value::Str(guild_id.to_string())),
                (
                    "name".to_string(),
                    Value::Str(guild_name.to_string()),
                ),
            ]),
        ),
        ("recording".to_string(), Value::Null),
    ])
}

// 🔐 サイドカー接続先（localhostのhttpだけを許す）
struct SidecarTarget {
    connect_host: String,
    port: u16,
    host_header: String,
}

// 🔐 サイドカー接続先とトークンを環境変数から読む
// 💡 接続先の既定は http://127.0.0.1:8791（経路は付けない）
fn voice_sidecar_config(
    environ: Option<&HashMap<String, String>>,
) -> Result<(SidecarTarget, String), String> {
    let read = |name: &str| -> String {
        match environ {
            Some(map) => map.get(name).cloned().unwrap_or_default(),
            None => env::var(name).unwrap_or_default(),
        }
    };
    let raw_url = read("SABA_VOICE_SIDECAR_URL");
    let url = if raw_url.trim().is_empty() {
        "http://127.0.0.1:8791".to_string()
    } else {
        raw_url.trim().to_string()
    };
    let invalid = || {
        "音声サイドカーの接続先は http://127.0.0.1:8791 のような\
         localhostのURLにしてください。"
            .to_string()
    };
    let rest = url.strip_prefix("http://").ok_or_else(invalid)?;
    if rest.contains('@')
        || rest.contains('#')
        || rest.contains('?')
        || rest.contains('/')
    {
        return Err(invalid());
    }
    let (host, port) = if let Some(stripped) = rest.strip_prefix('[')
    {
        let (host, tail) =
            stripped.split_once(']').ok_or_else(invalid)?;
        let port = if tail.is_empty() {
            80
        } else {
            tail.strip_prefix(':')
                .and_then(|text| text.parse::<u16>().ok())
                .ok_or_else(invalid)?
        };
        (host.to_string(), port)
    } else {
        match rest.rsplit_once(':') {
            Some((host, text)) => (
                host.to_string(),
                text.parse::<u16>().map_err(|_| invalid())?,
            ),
            None => (rest.to_string(), 80),
        }
    };
    let lower = host.to_ascii_lowercase();
    if !matches!(lower.as_str(), "localhost" | "127.0.0.1" | "::1") {
        return Err(invalid());
    }
    let token = read("SABA_VOICE_SIDECAR_TOKEN");
    if token.trim().is_empty() {
        return Err(
            "環境変数 SABA_VOICE_SIDECAR_TOKEN が設定されて\
             いません。"
                .to_string(),
        );
    }
    let connect_host = if lower == "localhost" {
        "127.0.0.1".to_string()
    } else {
        lower.clone()
    };
    let host_header = if lower.contains(':') {
        format!("[{}]:{}", lower, port)
    } else {
        format!("{}:{}", lower, port)
    };
    Ok((
        SidecarTarget {
            connect_host,
            port,
            host_header,
        },
        token.trim().to_string(),
    ))
}

// 💡 chunked転送の本文をほどく
fn decode_chunked(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = body;
    loop {
        let Some(pos) = rest
            .windows(2)
            .position(|pair| pair == b"\r\n")
        else {
            break;
        };
        let size_text =
            String::from_utf8_lossy(&rest[..pos]).to_string();
        let size = usize::from_str_radix(
            size_text.split(';').next().unwrap_or("").trim(),
            16,
        )
        .unwrap_or(0);
        if size == 0 {
            break;
        }
        let start = pos + 2;
        let end = (start + size).min(rest.len());
        out.extend_from_slice(&rest[start..end]);
        if end + 2 > rest.len() {
            break;
        }
        rest = &rest[end + 2..];
    }
    out
}

// 🔐 音声サイドカーへ要求を送る（bearerトークン必須・localhost限定）
// 💡 エラー応答はサイドカーの日本語文をそのまま返す
fn voice_sidecar_request(
    method: &str,
    path: &str,
    payload: Option<&Value>,
    environ: Option<&HashMap<String, String>>,
) -> Result<Value, String> {
    use std::io::{Read as _, Write as _};
    let (target, token) = voice_sidecar_config(environ)?;
    let body = match payload {
        Some(payload) => to_json(payload).map_err(|_| {
            "音声操作をJSONにできませんでした。".to_string()
        })?,
        None => String::new(),
    };
    let connect_error = || {
        "音声サイドカーへ接続できませんでした。\
         saba voice-sidecar が起動しているか、\
         SABA_VOICE_SIDECAR_URL が正しいか確認してください。"
            .to_string()
    };
    let address = if target.connect_host.contains(':') {
        format!("[{}]:{}", target.connect_host, target.port)
    } else {
        format!("{}:{}", target.connect_host, target.port)
    };
    let socket: std::net::SocketAddr =
        address.parse().map_err(|_| connect_error())?;
    let mut stream = std::net::TcpStream::connect_timeout(
        &socket,
        std::time::Duration::from_secs(5),
    )
    .map_err(|_| connect_error())?;
    let timeout = Some(std::time::Duration::from_secs(120));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let request = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\n\
         Authorization: Bearer {}\r\n\
         User-Agent: SabaLang/0.37.0\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        method,
        path,
        target.host_header,
        token,
        body.len(),
        body
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|_| connect_error())?;
    let mut raw = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                raw.extend_from_slice(&buffer[..count]);
                if raw.len() > 1024 * 1024 {
                    return Err(connect_error());
                }
            }
            Err(_) => return Err(connect_error()),
        }
    }
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(connect_error)?;
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let status: u16 = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|text| text.parse().ok())
        .ok_or_else(connect_error)?;
    let mut response_body = raw[split + 4..].to_vec();
    if head.to_ascii_lowercase().contains("transfer-encoding: chunked")
    {
        response_body = decode_chunked(&response_body);
    }
    let response_text =
        String::from_utf8_lossy(&response_body).to_string();
    let value = JsonParser::parse(&response_text)
        .unwrap_or(Value::empty_object());
    let ok = matches!(value.get("ok"), Some(Value::Bool(true)));
    if !(200..300).contains(&status) || !ok {
        let detail = str_field(&value, "error");
        if !detail.trim().is_empty() {
            return Err(detail.replace(&token, "***"));
        }
        return Err(format!(
            "音声サイドカーがエラーを返しました（HTTP {}）。",
            status
        ));
    }
    Ok(value)
}

// 🔐 正規アクションをサイドカーへ委譲する（kindを除いた本文）
fn delegate_voice_action(
    record: &Value,
    environ: Option<&HashMap<String, String>>,
) -> Result<Value, String> {
    let payload = Value::object(vec![
        ("name".to_string(), field(record, "name")),
        ("guild_id".to_string(), field(record, "guild_id")),
        ("channel_id".to_string(), field(record, "channel_id")),
        ("args".to_string(), field(record, "args")),
        ("options".to_string(), field(record, "options")),
    ]);
    voice_sidecar_request("POST", "/v1/voice", Some(&payload), environ)
}

// 💡 音声イベントを取得する（長ポーリング、実接続側から使う）
#[allow(dead_code)]
fn fetch_voice_events(
    since: i64,
    wait_seconds: f64,
    environ: Option<&HashMap<String, String>>,
) -> Result<Value, String> {
    let path = format!(
        "/v1/voice/events?since={}&wait_seconds={}",
        since, wait_seconds
    );
    voice_sidecar_request("GET", &path, None, environ)
}

// 🔐 秘密らしい環境変数名かどうか（Python版env_configと同等）
fn is_secret_env_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "DATABASE_URL" | "REDIS_URL" | "AMQP_URL" | "MONGODB_URI"
            | "MONGO_URL" | "MYSQL_URL" | "POSTGRES_URL"
            | "POSTGRESQL_URL"
    ) {
        return true;
    }
    upper.split('_').any(|part| {
        matches!(
            part,
            "TOKEN" | "SECRET" | "PASSWORD" | "PASSWD" | "PRIVATE"
                | "CREDENTIAL" | "CREDENTIALS" | "KEY" | "AUTH"
                | "SESSION" | "COOKIE" | "BEARER" | "DSN" | "OAUTH"
                | "JWT"
        )
    })
}

// 💡 カンマ・空白区切りのリストを重複なしで読む
fn parse_env_list(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in text.split(|ch: char| {
        ch == ',' || ch.is_whitespace()
    }) {
        if !part.is_empty() && !out.iter().any(|v| v == part) {
            out.push(part.to_string());
        }
    }
    out
}

// 💡 env上書き状態の正規化（上限・重複除去）
fn normalize_env_state(raw: &Value) -> Value {
    let state = Value::object(vec![
        ("has_set".to_string(), Value::Bool(false)),
        ("set".to_string(), Value::Str(String::new())),
        ("add".to_string(), Value::list(Vec::new())),
        ("remove".to_string(), Value::list(Vec::new())),
    ]);
    if !raw.is_object() {
        return state;
    }
    if bool_field(raw, "has_set") {
        state.set("has_set", Value::Bool(true));
        let text: String =
            to_text(&field(raw, "set")).chars().take(4000).collect();
        state.set("set", Value::Str(text));
    }
    let clean = |value: &Value| -> Vec<Value> {
        let mut out: Vec<Value> = Vec::new();
        for item in value.items() {
            let text = to_text(&item);
            if text.is_empty()
                || text.chars().count() > 200
                || out.iter().any(|v| to_text(v) == text)
            {
                continue;
            }
            out.push(Value::Str(text));
            if out.len() >= 1000 {
                break;
            }
        }
        out
    };
    let add = clean(&field(raw, "add"));
    let remove = clean(&field(raw, "remove"));
    let kept: Vec<Value> = remove
        .into_iter()
        .filter(|item| {
            !add.iter().any(|v| to_text(v) == to_text(item))
        })
        .collect();
    state.set("add", Value::list(add));
    state.set("remove", Value::list(kept));
    state
}

// 💡 添付ファイル名を取り出す（dry-run記述子用）
fn attachment_label(arg: &Value) -> String {
    if arg.is_object() {
        for key in ["name", "filename", "url"] {
            let value = field(arg, key);
            if !matches!(value, Value::Null)
                && !to_text(&value).is_empty()
            {
                return to_text(&value);
            }
        }
        return String::new();
    }
    to_text(arg)
}

// 💡 dry-run添付記述子（Python版と同等）
fn dry_attachment(name: &str, arg: &Value) -> Value {
    let label = attachment_label(arg);
    let normalized = label.replace('\\', "/");
    let filename = normalized
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|part| !part.is_empty())
        .unwrap_or("file")
        .to_string();
    Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-attachment".to_string())),
        ("name".to_string(), Value::Str(filename.clone())),
        ("filename".to_string(), Value::Str(filename)),
        ("url".to_string(), Value::Str(label)),
        ("size".to_string(), Value::Num(0.0)),
        (
            "spoiler".to_string(),
            Value::Bool(name == "spoiler_file"),
        ),
    ])
}

impl Vm {
    // 💡 bot宣言の文字列リストを読む
    fn bot_string_list(&self, key: &str) -> Vec<String> {
        list_field(&field(&self.ir, "bot"), key)
            .iter()
            .map(|value| to_text(value))
            .collect()
    }

    // 💡 メッセージ系アクションを記録し、戻り値レコードを作る
    fn emit_message(&mut self, action: Value) -> VmResult<()> {
        self.message_counter += 1;
        let channel_id = action
            .get("channel")
            .unwrap_or(Value::Null);
        let embeds = action
            .get("embeds")
            .unwrap_or_else(|| Value::list(Vec::new()));
        let attachments = field(&action, "payload")
            .get("attachments")
            .unwrap_or_else(|| Value::list(Vec::new()));
        let record = Value::object(vec![
            (
                "id".to_string(),
                Value::Str(format!(
                    "dry-run-message-{}",
                    self.message_counter
                )),
            ),
            ("content".to_string(), field(&action, "text")),
            ("channel_id".to_string(), channel_id),
            ("embeds".to_string(), embeds),
            ("attachments".to_string(), attachments),
        ]);
        if let Some(host) = self.host.clone() {
            let sent = host.borrow_mut().execute_message(self, &action)?;
            self.last_message = sent;
            return Ok(());
        }
        self.actions.push(action);
        self.last_message = record;
        Ok(())
    }

    // 💡 溜まったアクションを実接続へ流す
    fn flush_host(&mut self) -> VmResult<()> {
        if let Some(host) = self.host.clone() {
            host.borrow_mut().flush_actions(self)?;
        }
        Ok(())
    }

    // 💡 action文を実行する（leave_guildは宣言必須）
    fn run_action_statement(
        &mut self,
        stmt: &Value,
        scope: &mut Scope,
    ) -> VmResult<()> {
        let name = str_field(stmt, "name");
        if name == "leave_guild"
            && !bool_field(&field(&self.ir, "bot"), "guild_leave")
        {
            return fail(
                "leave_guild には bot 宣言の guild_leave enabled が\\
                 必要です。"
                    .to_string(),
            );
        }
        let mut args: Vec<Value> = Vec::new();
        for arg in list_field(stmt, "args") {
            args.push(self.expr(&arg, scope)?);
        }
        let options = Value::empty_object();
        for (key, expr) in field(stmt, "options").entries() {
            let value = self.expr(&expr, scope)?;
            options.set(&key, value);
        }
        let payload = self.payload(&field(stmt, "payload"), scope)?;
        if is_voice_action(&name) {
            return self.run_voice_action(
                stmt, &name, &args, &options, scope,
            );
        }
        if let Some(host) = self.host.clone() {
            self.flush_host()?;
            let context = scope_get(scope, "__context__")
                .unwrap_or_else(Value::empty_object);
            return host.borrow_mut().action_call(
                self,
                &name,
                &args,
                &options,
                payload.as_ref(),
                &context,
            );
        }
        self.actions.push(Value::object(vec![
            ("kind".to_string(), Value::Str("action".to_string())),
            ("name".to_string(), Value::Str(name)),
            (
                "args".to_string(),
                host_summary(&Value::list(args)),
            ),
            ("options".to_string(), host_summary(&options)),
        ]));
        Ok(())
    }

    // 📌 音声操作を実行する（dry-runは記録、実接続はサイドカー委譲）
    fn run_voice_action(
        &mut self,
        stmt: &Value,
        name: &str,
        args: &[Value],
        options: &Value,
        scope: &mut Scope,
    ) -> VmResult<()> {
        let line = line_of(stmt);
        let bot = field(&self.ir, "bot");
        let context = scope_get(scope, "__context__")
            .unwrap_or_else(Value::empty_object);
        let guild_id = str_field(&field(&context, "guild"), "id");
        let notice_channel = field(&context, "channel");
        let status = self.voice_status_for(
            &guild_id,
            &context.get("voice").unwrap_or(Value::Null),
        );
        let queue_count = self
            .voice_queues
            .borrow()
            .get(&guild_id)
            .map(|queue| queue.len())
            .unwrap_or(0);
        let live = self.host.is_some() && !self.dry_run;
        // 💡 dry-runでは実環境を読まない
        let environ = if live {
            let mut map = HashMap::new();
            if let Ok(value) = env::var("SABA_TTS_MAX_CHARS") {
                map.insert("SABA_TTS_MAX_CHARS".to_string(), value);
            }
            Some(map)
        } else {
            None
        };
        let results = normalize_voice_action(
            &bot,
            name,
            &guild_id,
            args,
            options,
            &notice_channel,
            queue_count,
            environ.as_ref(),
            line,
        )?;
        for (record, channel) in results {
            if str_field(&record, "kind") == "send" {
                // 💡 録音の告知は開始前に通常送信する
                if live {
                    if let Some(host) = self.host.clone() {
                        host.borrow_mut()
                            .execute_message(self, &record)?;
                    }
                } else {
                    self.actions.push(record);
                }
                continue;
            }
            if live {
                self.flush_host()?;
                let data = delegate_voice_action(&record, None)
                    .map_err(|message| Flow::Error {
                        message,
                        line: Some(line),
                    })?;
                let mut queue = self
                    .voice_queues
                    .borrow_mut()
                    .entry(guild_id.clone())
                    .or_default()
                    .clone();
                apply_voice_action(
                    &status, &mut queue, &record, &channel,
                );
                self.voice_queues
                    .borrow_mut()
                    .insert(guild_id.clone(), queue);
                if let Some(provided) = data.get("status") {
                    self.update_voice_status(&guild_id, &provided);
                }
            } else {
                self.actions.push(record.clone());
                let mut queue = self
                    .voice_queues
                    .borrow_mut()
                    .entry(guild_id.clone())
                    .or_default()
                    .clone();
                apply_voice_action(
                    &status, &mut queue, &record, &channel,
                );
                self.voice_queues
                    .borrow_mut()
                    .insert(guild_id.clone(), queue);
            }
        }
        Ok(())
    }

    // 💡 env組み込みの引数名を検査する
    fn env_name(&self, args: &[Value]) -> VmResult<String> {
        let name = match args.first() {
            Some(Value::Str(text)) if !text.is_empty() => text.clone(),
            _ => {
                return fail(
                    "env の1番目は環境変数名にしてください。".to_string(),
                )
            }
        };
        if is_secret_env_name(&name) {
            return fail(format!(
                "環境変数 {} は秘密情報らしい名前のため読めません。",
                name
            ));
        }
        if self
            .bot_string_list("env_allow")
            .iter()
            .any(|allowed| allowed == &name)
        {
            return Ok(name);
        }
        fail(format!(
            "環境変数 {} は bot 宣言の env allow にありません。",
            name
        ))
    }

    // 💡 env上書き状態を読む（無ければ空状態）
    fn env_state(&self, name: &str) -> Value {
        let overrides = field(&self.shared_data, "__env_override__");
        normalize_env_state(&field(&overrides, name))
    }

    // 💡 env上書き状態を共有storeへ書く
    fn set_env_state(
        &mut self,
        name: &str,
        state: &Value,
    ) -> VmResult<()> {
        if !self
            .bot_string_list("env_override")
            .iter()
            .any(|allowed| allowed == name)
        {
            return fail(format!(
                "環境変数 {} は上書きが許可されていません。",
                name
            ));
        }
        if self.host.is_some() && self.shared_store_path.is_none() {
            return fail(
                "環境変数の上書きには SABA_SHARED_STORE_PATH の\\
                 指定が必要です。"
                    .to_string(),
            );
        }
        let overrides =
            match self.shared_data.get("__env_override__") {
                Some(value) if value.is_object() => value,
                _ => {
                    let value = Value::empty_object();
                    self.shared_data
                        .set("__env_override__", value.clone());
                    value
                }
            };
        overrides.set(name, normalize_env_state(state));
        Ok(())
    }

    // 💡 env系組み込みを実行する
    fn env_builtin(
        &mut self,
        name: &str,
        args: &[Value],
    ) -> VmResult<Value> {
        let env_name = self.env_name(args)?;
        match name {
            "env" => {
                let fallback = if args.len() > 1 {
                    to_text(&args[1])
                } else {
                    String::new()
                };
                let state = self.env_state(&env_name);
                if bool_field(&state, "has_set") {
                    return Ok(Value::Str(to_text(&field(
                        &state, "set",
                    ))));
                }
                if self.dry_run {
                    return Ok(Value::Str(fallback));
                }
                return Ok(Value::Str(
                    env::var(&env_name).unwrap_or(fallback),
                ));
            }
            "env_list" => {
                let state = self.env_state(&env_name);
                let base = if bool_field(&state, "has_set") {
                    parse_env_list(&to_text(&field(&state, "set")))
                } else if self.dry_run {
                    Vec::new()
                } else {
                    parse_env_list(&env::var(&env_name).unwrap_or_default())
                };
                let remove: Vec<String> = field(&state, "remove")
                    .items()
                    .iter()
                    .map(|value| to_text(value))
                    .collect();
                let mut out: Vec<Value> = Vec::new();
                for item in base {
                    if !remove.contains(&item)
                        && !out.iter().any(|v| to_text(v) == item)
                    {
                        out.push(Value::Str(item));
                    }
                }
                for item in field(&state, "add").items() {
                    let text = to_text(&item);
                    if !out.iter().any(|v| to_text(v) == text) {
                        out.push(Value::Str(text));
                    }
                }
                return Ok(Value::list(out));
            }
            _ => {}
        }
        let mut state = self.env_state(&env_name);
        match name {
            "env_set" => {
                if args.len() < 2 {
                    return fail(
                        "env_set の2番目は値にしてください。".to_string(),
                    );
                }
                state.set("has_set", Value::Bool(true));
                state.set("set", Value::Str(to_text(&args[1])));
            }
            "env_clear" | "env_list_reset" => {
                state = normalize_env_state(&Value::Null);
            }
            "env_list_add" | "env_list_remove" => {
                if args.len() < 2 {
                    return fail(format!(
                        "{} の2番目は値にしてください。",
                        name
                    ));
                }
                let value = to_text(&args[1]);
                let (add_key, remove_key) =
                    if name == "env_list_add" {
                        ("add", "remove")
                    } else {
                        ("remove", "add")
                    };
                let kept: Vec<Value> = field(&state, remove_key)
                    .items()
                    .into_iter()
                    .filter(|item| to_text(item) != value)
                    .collect();
                state.set(remove_key, Value::list(kept));
                let mut added = field(&state, add_key).items();
                if !added.iter().any(|item| to_text(item) == value) {
                    added.push(Value::Str(value));
                }
                state.set(add_key, Value::list(added));
            }
            _ => {}
        }
        self.set_env_state(&env_name, &state)?;
        Ok(Value::Null)
    }

    // 💡 session入れ物を読む
    fn sessions(&self) -> Value {
        match self.store_data.get("__sessions__") {
            Some(value) if value.is_object() => value,
            _ => {
                let value = Value::empty_object();
                self.store_data.set("__sessions__", value.clone());
                value
            }
        }
    }

    // 💡 invite記録入れ物を読む
    fn invites(&self) -> Value {
        match self.store_data.get("__invites__") {
            Some(value) if value.is_object() => value,
            _ => {
                let value = Value::empty_object();
                self.store_data.set("__invites__", value.clone());
                value
            }
        }
    }

    // 💡 権限・ロールの保有判定（Python版と同等）
    fn role_permission_builtin(
        &self,
        name: &str,
        args: &[Value],
        _context: &Value,
    ) -> VmResult<Value> {
        if args.is_empty() || !args[0].is_object() {
            return Ok(Value::Bool(false));
        }
        let target = &args[0];
        if name.contains("permission") {
            let held: Vec<String> = field(target, "permissions")
                .items()
                .iter()
                .map(|value| to_text(value))
                .collect();
            let check = |want: &str| {
                held.iter()
                    .any(|have| have == "administrator" || have == want)
            };
            if name == "has_permission"
                || name == "has_any_permission"
            {
                return Ok(Value::Bool(
                    args[1..].iter().any(|want| check(&to_text(want))),
                ));
            }
            return Ok(Value::Bool(
                args[1..].iter().all(|want| check(&to_text(want))),
            ));
        }
        let mut held: Vec<String> = Vec::new();
        for role in field(target, "roles").items() {
            if role.is_object() {
                held.push(to_text(&field(&role, "id")));
            } else {
                held.push(to_text(&role));
            }
        }
        for role_id in field(target, "role_ids").items() {
            held.push(to_text(&role_id));
        }
        let check = |want: &Value| {
            let id = if want.is_object() {
                to_text(&field(want, "id"))
            } else {
                to_text(want)
            };
            held.contains(&id)
        };
        if name == "has_role" || name == "has_any_role" {
            return Ok(Value::Bool(args[1..].iter().any(check)));
        }
        Ok(Value::Bool(args[1..].iter().all(check)))
    }

    // 💡 Bot所有者ID一覧（宣言＋owner_env、dry-runでは実環境を読まない）
    fn bot_owner_ids(&self) -> Vec<Value> {
        let bot = field(&self.ir, "bot");
        let mut out: Vec<Value> = list_field(&bot, "owner_ids")
            .iter()
            .map(|value| Value::Str(to_text(value)))
            .collect();
        let owner_env = str_field(&bot, "owner_env");
        if !owner_env.is_empty()
            && !is_secret_env_name(&owner_env)
            && !self.dry_run
        {
            for item in
                parse_env_list(&env::var(&owner_env).unwrap_or_default())
            {
                out.push(Value::Str(item));
            }
        }
        out
    }

    // 💡 store列挙・集計。Python実接続と同じ意味論で、範囲・項目・
    // shared振り分け・現在サーバー絞り込みを行う
    fn store_aggregate(
        &self,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Value> {
        let (scope_name, field_name, limit) =
            if name == "top_members" {
                let field_name = args
                    .first()
                    .map(|value| to_text(value))
                    .unwrap_or_default();
                let raw_limit = args
                    .get(1)
                    .and_then(|value| value.as_num());
                match raw_limit {
                    Some(value)
                        if value.fract() == 0.0
                            && (1.0..=100.0).contains(&value) =>
                    {
                        ("member".to_string(), field_name,
                         value as usize)
                    }
                    _ => {
                        return Err(flow_error(
                            "top_members の件数は1〜100に\
                             してください。"
                                .to_string(),
                        ));
                    }
                }
            } else {
                (
                    args.first()
                        .map(|value| to_text(value))
                        .unwrap_or_default(),
                    args.get(1)
                        .map(|value| to_text(value))
                        .unwrap_or_default(),
                    0,
                )
            };
        if !matches!(scope_name.as_str(),
                     "guild" | "member" | "global") {
            return Err(flow_error(
                "store の範囲は guild、member、global の\
                 どれかです。"
                    .to_string(),
            ));
        }
        let decl = field(&self.ir, "stores")
            .items()
            .into_iter()
            .find(|st| str_field(st, "scope") == scope_name);
        let Some(decl) = decl else {
            return Err(flow_error(format!(
                "store {} の宣言が必要です。",
                scope_name
            )));
        };
        let fields = field(&decl, "fields").items();
        let field_decl = fields
            .iter()
            .find(|f| str_field(f, "name") == field_name)
            .cloned();
        let Some(field_decl) = field_decl else {
            let names = fields
                .iter()
                .map(|f| str_field(f, "name"))
                .collect::<Vec<_>>()
                .join("、");
            return Err(flow_error(format!(
                "{}_store に項目 {} がありません。\
                 使えるのは {} です。",
                scope_name, field_name, names
            )));
        };
        let data = if bool_field(&field_decl, "shared") {
            &self.shared_data
        } else {
            &self.store_data
        };
        let guild = field(context, "guild");
        let guild_id = str_field(&guild, "id");
        struct Row {
            id: String,
            guild_id: String,
            member_id: String,
            value: Value,
        }
        let mut rows: Vec<Row> = Vec::new();
        for (key, bucket) in data.entries() {
            if !bucket.is_object() {
                continue;
            }
            let Some(value) = bucket.get(&field_name) else {
                continue;
            };
            match scope_name.as_str() {
                "member" => {
                    let Some(scope_id) =
                        key.strip_prefix("member:")
                    else {
                        continue;
                    };
                    let (saved_guild, member_id) =
                        match scope_id.split_once(':') {
                            Some((g, m)) =>
                                (g.to_string(), m.to_string()),
                            None => (scope_id.to_string(),
                                     String::new()),
                        };
                    if !guild_id.is_empty()
                        && saved_guild != guild_id
                    {
                        continue;
                    }
                    rows.push(Row {
                        id: scope_id.to_string(),
                        guild_id: saved_guild,
                        member_id,
                        value: value.deep_clone(),
                    });
                }
                "guild" => {
                    let Some(scope_id) =
                        key.strip_prefix("guild:")
                    else {
                        continue;
                    };
                    rows.push(Row {
                        id: scope_id.to_string(),
                        guild_id: scope_id.to_string(),
                        member_id: String::new(),
                        value: value.deep_clone(),
                    });
                }
                _ => {
                    if key != "global" {
                        continue;
                    }
                    rows.push(Row {
                        id: "global".to_string(),
                        guild_id: String::new(),
                        member_id: String::new(),
                        value: value.deep_clone(),
                    });
                }
            }
        }
        if name == "store_count" {
            return Ok(Value::Num(rows.len() as f64));
        }
        if name == "store_sum" {
            let total: f64 = rows
                .iter()
                .map(|row| row.value.as_num().unwrap_or(0.0))
                .sum();
            return Ok(Value::Num(total));
        }
        if name == "store_entries" {
            rows.sort_by(|a, b| a.id.cmp(&b.id));
            let items = rows
                .into_iter()
                .map(|row| {
                    let record = Value::empty_object();
                    record.set("id", Value::Str(row.id));
                    if scope_name == "member" {
                        record.set(
                            "guild_id",
                            Value::Str(row.guild_id),
                        );
                        record.set(
                            "member_id",
                            Value::Str(row.member_id),
                        );
                    } else if scope_name == "guild" {
                        record.set(
                            "guild_id",
                            Value::Str(row.guild_id),
                        );
                    }
                    record.set("value", row.value);
                    record
                })
                .collect();
            return Ok(Value::list(items));
        }
        // 💡 top_members: 数値の大きい順、同点はメンバーID順
        if str_field(&field_decl, "type") != "number" {
            return Err(flow_error(
                "top_members は数値の項目だけに使えます。"
                    .to_string(),
            ));
        }
        if guild_id.is_empty() {
            return Err(flow_error(
                "top_members はサーバー内だけで使えます。"
                    .to_string(),
            ));
        }
        rows.sort_by(|a, b| {
            let left = a.value.as_num().unwrap_or(0.0);
            let right = b.value.as_num().unwrap_or(0.0);
            right
                .partial_cmp(&left)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.member_id.cmp(&b.member_id))
        });
        rows.truncate(limit);
        let members = field(&guild, "members").items();
        let items = rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                let mut member = members
                    .iter()
                    .find(|m| {
                        m.is_object()
                            && str_field(m, "id")
                                == row.member_id
                    })
                    .cloned();
                if member.is_none() {
                    for key in ["member", "author"] {
                        let person = field(context, key);
                        if person.is_object()
                            && str_field(&person, "id")
                                == row.member_id
                        {
                            member = Some(person);
                            break;
                        }
                    }
                }
                let (display, mention, member_value) =
                    match &member {
                        Some(person) => {
                            let mut display =
                                str_field(person, "display_name");
                            if display.is_empty() {
                                display =
                                    str_field(person, "name");
                            }
                            (
                                display,
                                str_field(person, "mention"),
                                person.deep_clone(),
                            )
                        }
                        None => (String::new(), String::new(),
                                 Value::Null),
                    };
                let record = Value::empty_object();
                record.set(
                    "rank",
                    Value::Num((index + 1) as f64),
                );
                record.set(
                    "member_id",
                    Value::Str(row.member_id.clone()),
                );
                record.set(
                    "name",
                    Value::Str(if display.is_empty() {
                        row.member_id.clone()
                    } else {
                        display
                    }),
                );
                record.set(
                    "mention",
                    Value::Str(if mention.is_empty() {
                        format!("<@{}>", row.member_id)
                    } else {
                        mention
                    }),
                );
                record.set("value", row.value);
                record.set("member", member_value);
                record
            })
            .collect();
        Ok(Value::list(items))
    }

    // 💡 find系を文脈のギルド情報から探す
    fn find_in_context(
        &self,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> Option<Value> {
        let mut guild = field(context, "guild");
        let mut wanted_index = 0;
        if !args.is_empty() && args[0].is_object() {
            guild = args[0].clone();
            wanted_index = 1;
        }
        if !guild.is_object() || args.len() <= wanted_index {
            return None;
        }
        let wanted = to_text(&args[wanted_index]);
        if wanted.is_empty() {
            return None;
        }
        let key = match name {
            "find_role" => "roles",
            "find_member" | "fetch_member" => "members",
            "find_thread" => "threads",
            _ => "channels",
        };
        for item in field(&guild, key).items() {
            if to_text(&field(&item, "id")) == wanted
                || to_text(&field(&item, "name")) == wanted
            {
                return Some(item);
            }
        }
        None
    }

    // 💡 list/search系のdry-run戻り値を文脈から作る
    fn list_from_context(
        &self,
        name: &str,
        context: &Value,
    ) -> Vec<Value> {
        let guild = field(context, "guild");
        if !guild.is_object() {
            return Vec::new();
        }
        match name {
            "list_channels" | "search_channels" | "list_categories" => {
                field(&guild, "channels").items()
            }
            "list_roles" | "search_roles" => {
                field(&guild, "roles").items()
            }
            "list_members" | "search_members" => {
                field(&guild, "members").items()
            }
            "list_invites" => field(&guild, "invites").items(),
            "list_threads" => field(&guild, "threads").items(),
            _ => Vec::new(),
        }
    }

    // 📌 音声系組み込みを実行する
    // 💡 dry-runはhost_call記録と決定的な戻り値、実接続は委譲
    fn voice_builtin(
        &mut self,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Value> {
        let bot = field(&self.ir, "bot");
        let normalized =
            normalize_voice_builtin(&bot, name, args, 0)?;
        let guild = field(context, "guild");
        let guild_id = str_field(&guild, "id");
        if self.host.is_some() && !self.dry_run {
            self.flush_host()?;
            let record = Value::object(vec![
                ("name".to_string(), Value::Str(name.to_string())),
                (
                    "guild_id".to_string(),
                    if name == "tts_speakers" || guild_id.is_empty() {
                        Value::Null
                    } else {
                        Value::Str(guild_id.clone())
                    },
                ),
                ("channel_id".to_string(), Value::Null),
                (
                    "args".to_string(),
                    Value::list(normalized.clone()),
                ),
                ("options".to_string(), Value::empty_object()),
            ]);
            let data = voice_sidecar_request(
                "POST",
                "/v1/voice",
                Some(&record),
                None,
            )
            .map_err(flow_error)?;
            return Ok(match name {
                "tts_speakers" => field(&data, "speakers"),
                "delete_recording" => {
                    Value::Bool(bool_field(&data, "deleted"))
                }
                _ => field(&data, "transcript"),
            });
        }
        self.actions.push(Value::object(vec![
            (
                "kind".to_string(),
                Value::Str("host_call".to_string()),
            ),
            ("name".to_string(), Value::Str(name.to_string())),
            ("args".to_string(), Value::list(normalized.clone())),
        ]));
        Ok(match name {
            "tts_speakers" => Value::list(Vec::new()),
            "delete_recording" => Value::Bool(true),
            _ => {
                let options =
                    normalized.get(1).cloned().unwrap_or(Value::Null);
                transcript_record(
                    "（偽Discordの文字起こし）",
                    &str_field(&options, "language"),
                    0.0,
                    &field(context, "channel"),
                    &guild_id,
                    &str_field(&guild, "name"),
                )
            }
        })
    }

    // 📌 ホスト組み込みを実行する（Python版HOST_BUILTINSと同等）
    fn host_builtin(
        &mut self,
        name: &str,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Value> {
        if is_voice_builtin(name) {
            return self.voice_builtin(name, args, context);
        }
        if name.starts_with("env") {
            return self.env_builtin(name, args);
        }
        if name.starts_with("http_") {
            return self.http_builtin(name, args);
        }
        match name {
            "session_set" => {
                if args.len() < 2 {
                    return fail(
                        "session_set にはキーと値が必要です。".to_string(),
                    );
                }
                self.sessions()
                    .set(&to_text(&args[0]), args[1].deep_clone());
                return Ok(Value::Null);
            }
            "session_get" => {
                if args.is_empty() {
                    return fail(
                        "session_get にはキーが必要です。".to_string(),
                    );
                }
                if let Some(value) =
                    self.sessions().get(&to_text(&args[0]))
                {
                    return Ok(value.deep_clone());
                }
                if args.len() > 1 {
                    return Ok(args[1].deep_clone());
                }
                return Ok(Value::Null);
            }
            "session_exists" => {
                if args.is_empty() {
                    return Ok(Value::Bool(false));
                }
                return Ok(Value::Bool(
                    self.sessions().get(&to_text(&args[0])).is_some(),
                ));
            }
            "session_delete" => {
                if args.is_empty() {
                    return Ok(Value::Bool(false));
                }
                return Ok(Value::Bool(
                    self.sessions().remove(&to_text(&args[0])).is_some(),
                ));
            }
            "session_keys" => {
                let mut keys: Vec<String> = self
                    .sessions()
                    .entries()
                    .into_iter()
                    .map(|(key, _)| key)
                    .collect();
                keys.sort();
                return Ok(Value::list(
                    keys.into_iter().map(Value::Str).collect(),
                ));
            }
            "invite_snapshot" => {
                let mut guild = field(context, "guild");
                if !args.is_empty() && args[0].is_object() {
                    guild = args[0].clone();
                }
                let rows = field(&guild, "invites").items();
                let guild_id = to_text(&field(&guild, "id"));
                self.invites()
                    .set(&guild_id, Value::list(rows.clone()));
                return Ok(Value::list(rows));
            }
            "invite_join" | "invite_leave" => {
                let member = args.first().cloned().unwrap_or(Value::Null);
                let invite = args.get(1).cloned().unwrap_or(Value::Null);
                let record = Value::object(vec![
                    ("member".to_string(), host_summary(&member)),
                    ("invite".to_string(), host_summary(&invite)),
                ]);
                let mut records =
                    field(&self.invites(), name).items();
                records.push(record.clone());
                self.invites().set(name, Value::list(records));
                return Ok(record);
            }
            "invite_stats" | "invite_stats_for" => {
                let joins = field(&self.invites(), "invite_join").items();
                let leaves =
                    field(&self.invites(), "invite_leave").items();
                return Ok(Value::object(vec![
                    (
                        "joins".to_string(),
                        Value::Num(joins.len() as f64),
                    ),
                    (
                        "leaves".to_string(),
                        Value::Num(leaves.len() as f64),
                    ),
                    ("records".to_string(), Value::list(joins)),
                ]));
            }
            "has_permission" | "has_any_permission"
            | "has_all_permissions" | "has_role" | "has_any_role"
            | "has_all_roles" => {
                return self.role_permission_builtin(name, args, context);
            }
            "member_permissions" => {
                if !args.is_empty() && args[0].is_object() {
                    return Ok(Value::list(
                        field(&args[0], "permissions").items(),
                    ));
                }
                return Ok(Value::list(Vec::new()));
            }
            "bot_permissions" => {
                return Ok(Value::list(
                    field(&field(context, "bot"), "permissions").items(),
                ));
            }
            "is_owner" | "is_administrator" | "is_bot_owner" => {
                let target = if args.is_empty() {
                    field(context, "author")
                } else {
                    args[0].clone()
                };
                if name == "is_administrator" {
                    return self.role_permission_builtin(
                        "has_permission",
                        &[
                            target,
                            Value::Str("administrator".to_string()),
                        ],
                        context,
                    );
                }
                let target_id = if target.is_object() {
                    to_text(&field(&target, "id"))
                } else {
                    to_text(&target)
                };
                if name == "is_owner" {
                    return Ok(Value::Bool(
                        to_text(&field(
                            &field(context, "guild"),
                            "owner_id",
                        )) == target_id,
                    ));
                }
                return Ok(Value::Bool(
                    self.bot_owner_ids()
                        .iter()
                        .any(|id| to_text(id) == target_id),
                ));
            }
            "bot_owner_ids" => {
                return Ok(Value::list(self.bot_owner_ids()));
            }
            "store_entries" | "top_members" | "store_count"
            | "store_sum" => {
                return self.store_aggregate(name, args, context);
            }
            "local_file" | "spoiler_file" | "download_attachment" => {
                if let Some(host) = self.host.clone() {
                    self.flush_host()?;
                    if let Some(value) =
                        host.borrow_mut().host_call(
                            self, name, args, context,
                        )?
                    {
                        return Ok(value);
                    }
                }
                let arg = args.first().cloned().unwrap_or(Value::Null);
                return Ok(dry_attachment(name, &arg));
            }
            "first_attachment" => {
                let attachments =
                    field(&field(context, "message"), "attachments")
                        .items();
                return Ok(attachments
                    .first()
                    .cloned()
                    .unwrap_or(Value::Null));
            }
            "list_channel_overwrites" => {
                if !args.is_empty() && args[0].is_object() {
                    return Ok(Value::list(
                        field(&args[0], "overwrites").items(),
                    ));
                }
                return Ok(Value::list(Vec::new()));
            }
            "channel_overwrite" => {
                if args.len() >= 2 && args[0].is_object() {
                    for item in field(&args[0], "overwrites").items() {
                        if to_text(&field(&item, "id"))
                            == to_text(&args[1])
                        {
                            return Ok(item);
                        }
                    }
                }
                return Ok(Value::Null);
            }
            _ => {}
        }
        if name.starts_with("find_") || name == "fetch_member" {
            if let Some(found) =
                self.find_in_context(name, args, context)
            {
                return Ok(found);
            }
            if let Some(host) = self.host.clone() {
                self.flush_host()?;
                if let Some(value) =
                    host.borrow_mut().host_call(self, name, args, context)?
                {
                    return Ok(value);
                }
            }
            return Ok(Value::Null);
        }
        if name.starts_with("list_")
            || name.starts_with("search_")
            || name == "role_members"
            || name == "reaction_users"
        {
            if let Some(host) = self.host.clone() {
                self.flush_host()?;
                if let Some(value) =
                    host.borrow_mut().host_call(self, name, args, context)?
                {
                    return Ok(value);
                }
            }
            return Ok(Value::list(
                self.list_from_context(name, context),
            ));
        }
        if name == "fetch_message" {
            if let Some(host) = self.host.clone() {
                self.flush_host()?;
                if let Some(value) =
                    host.borrow_mut().host_call(self, name, args, context)?
                {
                    return Ok(value);
                }
            }
            return Ok(field(context, "message"));
        }
        if name == "fetch_messages" || name == "search_messages" {
            if let Some(host) = self.host.clone() {
                self.flush_host()?;
                if let Some(value) =
                    host.borrow_mut().host_call(self, name, args, context)?
                {
                    return Ok(value);
                }
            }
            return Ok(Value::list(vec![field(context, "message")]));
        }
        if let Some(host) = self.host.clone() {
            self.flush_host()?;
            if let Some(value) =
                host.borrow_mut().host_call(self, name, args, context)?
            {
                return Ok(value);
            }
            return fail(format!(
                "{} はこの実行系の実接続では未対応です。\\
                 Python版ではそのまま実行できます。",
                name
            ));
        }
        self.host_counter += 1;
        let label = args
            .last()
            .map(|value| to_text(value))
            .unwrap_or_else(|| name.to_string());
        self.actions.push(Value::object(vec![
            ("kind".to_string(), Value::Str("host_call".to_string())),
            ("name".to_string(), Value::Str(name.to_string())),
            (
                "args".to_string(),
                host_summary(&Value::list(args.to_vec())),
            ),
        ]));
        Ok(Value::object(vec![
            (
                "id".to_string(),
                Value::Str(format!(
                    "dry-run-{}-{}",
                    name, self.host_counter
                )),
            ),
            ("name".to_string(), Value::Str(label)),
            (
                "code".to_string(),
                Value::Str(format!("dry-run-{}", self.host_counter)),
            ),
            (
                "url".to_string(),
                Value::Str(format!(
                    "https://discord.com/dry-run/{}",
                    name
                )),
            ),
        ]))
    }
}

// 📌 IR v5 HTTP検証（許可ホスト・SSRF対策、Python版http_clientと同等）
// 💡 接続先を表す解析済みURL（実接続側で使う）
#[derive(Clone)]
#[allow(dead_code)]
struct ParsedHttpUrl {
    scheme: String,
    host: String,
    port: Option<u16>,
    local: bool,
}

// 💡 ローカルホストかどうか
fn is_local_http_host(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    if lower == "localhost" || lower.ends_with(".localhost") {
        return true;
    }
    match lower.parse::<std::net::IpAddr>() {
        Ok(ip) => ip.is_loopback(),
        Err(_) => false,
    }
}

// 💡 http_allow_localの完全一致かどうか
fn local_http_allowed(
    entries: &[String],
    host: &str,
    port: u16,
) -> bool {
    let lower = host.to_ascii_lowercase();
    for entry in entries {
        let text = entry.trim();
        let (entry_host, entry_port) =
            if let Some(rest) = text.strip_prefix('[') {
                match rest.split_once(']') {
                    Some((h, tail)) => (
                        h.to_string(),
                        tail.strip_prefix(':')
                            .and_then(|p| p.parse::<u16>().ok()),
                    ),
                    None => continue,
                }
            } else {
                match text.rsplit_once(':') {
                    Some((h, p)) => {
                        (h.to_string(), p.parse::<u16>().ok())
                    }
                    None => continue,
                }
            };
        if entry_port != Some(port) {
            continue;
        }
        if !is_local_http_host(&entry_host) {
            continue;
        }
        if entry_host.to_ascii_lowercase() == lower {
            return true;
        }
    }
    false
}

// 💡 公開ホスト名として妥当かどうか
fn valid_public_hostname(host: &str) -> bool {
    if host.len() > 253 || !host.contains('.') {
        return false;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|ch| {
                ch.is_ascii_alphanumeric() || ch == '-'
            })
    })
}

// 🔐 URLを検証する（dry-runでも行う）
fn validate_http_url(
    raw: &str,
    allow_hosts: &[String],
    allow_local: &[String],
    allow_http: bool,
) -> VmResult<ParsedHttpUrl> {
    if raw.is_empty()
        || raw.chars().count() > 2048
        || raw.chars().any(|ch| (ch as u32) < 0x20)
    {
        return fail("http のURLが不正です。".to_string());
    }
    let (scheme, rest) = match raw.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => return fail("http のURLが不正です。".to_string()),
    };
    if scheme != "https" && scheme != "http" {
        return fail(
            "http は https（許可時のみhttp）だけを使えます。".to_string(),
        );
    }
    let authority =
        rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return fail("http のURLに認証情報を含められません。".to_string());
    }
    let (host, port) = if let Some(inner) =
        authority.strip_prefix('[')
    {
        match inner.split_once(']') {
            Some((host, tail)) => {
                if tail.is_empty() {
                    (host.to_string(), None)
                } else if let Some(port) = tail.strip_prefix(':') {
                    match port.parse::<u16>() {
                        Ok(port) if port > 0 => {
                            (host.to_string(), Some(port))
                        }
                        _ => {
                            return fail(
                                "http のポートが不正です。".to_string(),
                            )
                        }
                    }
                } else {
                    return fail("http のURLが不正です。".to_string());
                }
            }
            None => return fail("http のURLが不正です。".to_string()),
        }
    } else if authority.matches(':').count() == 1 {
        let (host, port) = authority.rsplit_once(':').unwrap();
        match port.parse::<u16>() {
            Ok(port) if port > 0 => (host.to_string(), Some(port)),
            _ => return fail("http のポートが不正です。".to_string()),
        }
    } else if authority.contains(':') {
        return fail("http のURLが不正です。".to_string());
    } else {
        (authority.to_string(), None)
    };
    if host.is_empty() {
        return fail("http のホストがありません。".to_string());
    }
    let effective_port = port.unwrap_or(if scheme == "https" {
        443
    } else {
        80
    });
    let local = is_local_http_host(&host);
    if local {
        if local_http_allowed(allow_local, &host, effective_port) {
            return Ok(ParsedHttpUrl {
                scheme,
                host,
                port,
                local: true,
            });
        }
        return fail(
            "ローカルへのhttpは bot 宣言の http allow_local に\\
             完全一致する宛先だけ許可されます。"
                .to_string(),
        );
    }
    if scheme == "http" && !allow_http {
        return fail(
            "http（平文）は bot 宣言の http allow_http が必要です。"
                .to_string(),
        );
    }
    let lower = host.to_ascii_lowercase();
    if [".local", ".internal", ".home", ".lan"]
        .iter()
        .any(|suffix| lower.ends_with(suffix))
    {
        return fail("内部向けホストへのhttpは使えません。".to_string());
    }
    if lower.parse::<std::net::IpAddr>().is_ok() {
        return fail("IP直接指定のhttpは使えません。".to_string());
    }
    if !valid_public_hostname(&lower) {
        return fail("http のホスト名が不正です。".to_string());
    }
    let default_port = if scheme == "https" { 443 } else { 80 };
    if effective_port != default_port {
        return fail(
            "公開ホストへのhttpは標準ポートだけ使えます。".to_string(),
        );
    }
    let allowed = allow_hosts.iter().any(|pattern| {
        let pattern = pattern.trim().to_ascii_lowercase();
        if let Some(suffix) = pattern.strip_prefix("*.") {
            lower.len() > suffix.len() + 1
                && lower.ends_with(&format!(".{}", suffix))
        } else {
            lower == pattern
        }
    });
    if !allowed {
        return fail(format!(
            "ホスト {} は bot 宣言の http allow にありません。",
            lower
        ));
    }
    Ok(ParsedHttpUrl {
        scheme,
        host: lower,
        port,
        local: false,
    })
}

impl Vm {
    // 💡 bot宣言からhttp検証条件を読む
    fn http_policy(&self) -> (Vec<String>, Vec<String>, bool) {
        let bot = field(&self.ir, "bot");
        (
            self.bot_string_list("http_allow_hosts"),
            self.bot_string_list("http_allow_local"),
            bool_field(&bot, "http_allow_http"),
        )
    }

    // 💡 http組み込みを実行する（検証はdry-runでも行う）
    fn http_builtin(
        &mut self,
        name: &str,
        args: &[Value],
    ) -> VmResult<Value> {
        let (method, url_index) = if name == "http_request" {
            let method = args
                .first()
                .map(|value| to_text(value).to_ascii_uppercase())
                .unwrap_or_default();
            (method, 1)
        } else {
            (name[5..].to_ascii_uppercase(), 0)
        };
        if !matches!(
            method.as_str(),
            "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD"
        ) {
            return fail(format!(
                "http のメソッド {} は使えません。",
                method
            ));
        }
        let url = match args.get(url_index) {
            Some(Value::Str(text)) => text.clone(),
            _ => {
                return fail(
                    "http のURLは文字列にしてください。".to_string(),
                )
            }
        };
        let options = args
            .get(url_index + 1)
            .cloned()
            .unwrap_or_else(Value::empty_object);
        let (allow_hosts, allow_local, allow_http) =
            self.http_policy();
        validate_http_url(&url, &allow_hosts, &allow_local, allow_http)?;
        if self.dry_run || self.host.is_none() {
            self.actions.push(Value::object(vec![
                ("kind".to_string(), Value::Str("host_call".to_string())),
                ("name".to_string(), Value::Str(name.to_string())),
                (
                    "args".to_string(),
                    Value::list(vec![
                        Value::Str(url.clone()),
                        host_summary(&options),
                    ]),
                ),
            ]));
            return Ok(Value::object(vec![
                ("ok".to_string(), Value::Bool(true)),
                ("status".to_string(), Value::Num(200.0)),
                ("json".to_string(), Value::empty_object()),
                ("text".to_string(), Value::Str(String::new())),
                ("headers".to_string(), Value::empty_object()),
                ("url".to_string(), Value::Str(url)),
                ("bytes".to_string(), Value::Num(0.0)),
            ]));
        }
        self.flush_host()?;
        let host = self.host.clone().unwrap();
        let result = host.borrow_mut().http_call(self, &method, &url, &options);
        result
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
// 💡 テスト等から使う純粋な組み込み（乱数は決定的に初期化する）
#[allow(dead_code)]
fn pure_builtin(name: &str, args: &[Value]) -> VmResult<Option<Value>> {
    let mut vm = Vm {
        ir: Value::empty_object(),
        actions: Vec::new(),
        steps: 0,
        depth: 0,
        functions: HashMap::new(),
        store_data: Value::empty_object(),
        store_path: None,
        shared_data: Value::empty_object(),
        shared_store_path: None,
        buckets: Rc::new(RefCell::new(Vec::new())),
        dry_run: false,
        host: None,
        host_counter: 0,
        message_counter: 0,
        last_message: Value::Null,
        rng_state: 42,
        voice_statuses: Rc::new(RefCell::new(HashMap::new())),
        voice_queues: Rc::new(RefCell::new(HashMap::new())),
    };
    vm.pure_builtin(name, args)
}

impl Vm {
    // 💡 Python版と同じ乱数列を1つ進める
    fn next_random(&mut self) -> f64 {
        if self.rng_state == 0 {
            self.rng_state = 42;
        }
        self.rng_state = self.rng_state.wrapping_add(0x6D2B79F5);
        let mut value = self.rng_state;
        value = (value ^ (value >> 15)).wrapping_mul(value | 1);
        value ^= value.wrapping_add(
            (value ^ (value >> 7)).wrapping_mul(value | 61),
        );
        ((value ^ (value >> 14)) as f64) / 4294967296.0
    }

    // 💡 dry-runでは固定時刻、それ以外は現在時刻を返す
    fn now_seconds(&self) -> f64 {
        if self.dry_run {
            // 💡 2026-01-01T00:00:00Z
            1767225600.0
        } else {
            now_seconds()
        }
    }

    // 📌 純粋な組み込みの本体
    fn pure_builtin(
        &mut self,
        name: &str,
        args: &[Value],
    ) -> VmResult<Option<Value>> {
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
                self.sync_bucket_field(&args[0], &t(&args[1]));
            }
            args[0].clone()
        }
        "dict_remove" | "remove_key" | "delete_key"
            if args.len() == 2 =>
        {
            let removed =
                args[0].remove(&t(&args[1])).unwrap_or(Value::Null);
            self.sync_bucket_field(&args[0], &t(&args[1]));
            removed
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
        "random_int" if args.len() == 2 => {
            let mut low = n(&args[0]).ceil();
            let mut high = n(&args[1]).floor();
            if high < low {
                std::mem::swap(&mut low, &mut high);
            }
            Value::Num(
                low + (self.next_random() * (high - low + 1.0)).floor(),
            )
        }
        "random_number" if args.is_empty() => {
            Value::Num(self.next_random())
        }
        "random_number" if args.len() == 2 => Value::Num(
            n(&args[0])
                + self.next_random() * (n(&args[1]) - n(&args[0])),
        ),
        "chance" if args.len() == 1 => {
            Value::Bool(self.next_random() * 100.0 < n(&args[0]))
        }
        "choice" | "random_choice" if args.len() == 1 => {
            let items = args[0].items();
            if items.is_empty() {
                Value::Null
            } else {
                let pos = (self.next_random() * items.len() as f64)
                    as usize
                    % items.len();
                items[pos].clone()
            }
        }
        "shuffle" if args.len() == 1 => {
            let mut items = args[0].items();
            for i in (1..items.len()).rev() {
                let j = (self.next_random() * (i + 1) as f64) as usize;
                items.swap(i, j);
            }
            Value::list(items)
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
            let record = datetime_record(self.now_seconds(), &zone);
            match name {
                "now" => record,
                "now_text" => field(&record, "iso"),
                "today" => field(&record, "date"),
                _ => field(&record, "time"),
            }
        }
        "timestamp" if args.len() <= 1 => {
            if args.is_empty() {
                Value::Num(self.now_seconds().floor())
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
                            &datetime_record(self.now_seconds(), &zone),
                            "date",
                        )),
                ),
            }
        }
        "time_until" if args.len() == 1 => Value::Num(
            (parse_moment(&args[0], "Asia/Tokyo")? - self.now_seconds())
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
}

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

// 📌 store保存（JSON従来互換・SQLiteはPython版と同じ表）
// 💡 SQLite指定かどうか
fn is_sqlite_path(path: &Path) -> bool {
    let text = path.to_string_lossy().to_ascii_lowercase();
    text.ends_with(".db")
        || text.ends_with(".sqlite")
        || text.ends_with(".sqlite3")
}

// 💡 宣言済みstore項目を読む
fn store_field_defs(ir: &Value) -> Vec<Value> {
    let mut defs: Vec<Value> = Vec::new();
    for store in list_field(ir, "stores") {
        let scope = str_field(&store, "scope");
        for field_decl in list_field(&store, "fields") {
            let def = field_decl.deep_clone();
            def.set("scope", Value::Str(scope.clone()));
            defs.push(def);
        }
    }
    defs
}

// 💡 storeキーからscopeとscope_idへ分ける
fn store_scope_of(key: &str) -> Option<(String, String)> {
    if key == "global" {
        return Some(("global".to_string(), "global".to_string()));
    }
    if let Some(id) = key.strip_prefix("guild:") {
        return Some(("guild".to_string(), id.to_string()));
    }
    if let Some(id) = key.strip_prefix("member:") {
        return Some(("member".to_string(), id.to_string()));
    }
    None
}

// 💡 scopeとscope_idからstoreキーへ戻す
fn store_key_of(scope: &str, scope_id: &str) -> Option<String> {
    match scope {
        "global" => Some("global".to_string()),
        "guild" => Some(format!("guild:{}", scope_id)),
        "member" => Some(format!("member:{}", scope_id)),
        _ => None,
    }
}

// 💡 JSON保存先を読む（無ければ空、壊れていれば明示エラー）
fn load_json_store(path: &Path) -> Result<Value, String> {
    match fs::read_to_string(path) {
        Ok(text) => {
            let value = JsonParser::parse(
                text.trim_start_matches('\u{feff}'),
            )
            .map_err(|message| {
                format!("store保存先を読めません: {}", message)
            })?;
            if value.is_object() {
                Ok(value)
            } else {
                Err("store保存先の形式が不正です。".to_string())
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(Value::empty_object())
        }
        Err(_) => Err(format!(
            "store保存先を読めません: {}",
            path.display()
        )),
    }
}

// 💡 JSONへ原子的に書く（権限600）
fn save_json_store(path: &Path, data: &Value) -> VmResult<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|_| {
                flow_error(format!(
                    "store保存先のフォルダを作れません: {}",
                    parent.display()
                ))
            })?;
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
    let text = to_json(data).map_err(flow_error)?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text).map_err(|_| {
        flow_error(format!(
            "store保存先へ書けません: {}",
            path.display()
        ))
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(
            &tmp,
            fs::Permissions::from_mode(0o600),
        );
    }
    fs::rename(&tmp, path).map_err(|_| {
        flow_error(format!(
            "store保存先へ書けません: {}",
            path.display()
        ))
    })
}

// 💡 保存先を読む（SQLiteは黙ってJSONへ落とさない）
fn load_store_path(
    ir: &Value,
    path: &Option<PathBuf>,
) -> Result<Value, String> {
    let Some(path) = path else {
        return Ok(Value::empty_object());
    };
    if is_sqlite_path(path) {
        return sqlite_load(ir, path)
            .map_err(|message| flow_message(&message));
    }
    load_json_store(path)
}

// 💡 保存先へ書く（shared側は共有項目とenv上書きのみ）
fn save_store_path(
    ir: &Value,
    path: &Path,
    data: &Value,
    shared: bool,
) -> VmResult<()> {
    if is_sqlite_path(path) {
        return sqlite_save(ir, path, data, shared);
    }
    save_json_store(path, data)
}

// 📌 SQLite（システムlibsqlite3をdlopenし、依存を増やさない）
#[cfg(unix)]
mod sqlite_ffi {
    use std::ffi::{c_char, c_int, c_void, CString};

    // 💡 dlopen/dlsymの宣言
    extern "C" {
        fn dlopen(filename: *const c_char, flag: c_int)
            -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char)
            -> *mut c_void;
    }

    // 💡 sqlite3関数の型
    pub type OpenFn = unsafe extern "C" fn(
        *const c_char,
        *mut *mut c_void,
    ) -> c_int;
    pub type CloseFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    pub type ExecFn = unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        *mut c_void,
        *mut c_void,
        *mut *mut c_char,
    ) -> c_int;
    pub type PrepareFn = unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        c_int,
        *mut *mut c_void,
        *mut *const c_char,
    ) -> c_int;
    pub type StepFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    pub type FinalizeFn =
        unsafe extern "C" fn(*mut c_void) -> c_int;
    pub type BindTextFn = unsafe extern "C" fn(
        *mut c_void,
        c_int,
        *const c_char,
        c_int,
        *mut c_void,
    ) -> c_int;
    pub type ColumnTextFn =
        unsafe extern "C" fn(*mut c_void, c_int) -> *const u8;
    pub type ErrmsgFn =
        unsafe extern "C" fn(*mut c_void) -> *const c_char;
    pub type FreeFn = unsafe extern "C" fn(*mut c_void);

    // 💡 読み込んだ関数表
    pub struct Sqlite {
        pub open: OpenFn,
        pub close: CloseFn,
        pub exec: ExecFn,
        pub prepare: PrepareFn,
        pub step: StepFn,
        pub finalize: FinalizeFn,
        pub bind_text: BindTextFn,
        pub column_text: ColumnTextFn,
        pub errmsg: ErrmsgFn,
        pub free: FreeFn,
        pub reset: FinalizeFn,
        pub clear_bindings: FinalizeFn,
    }

    // 🔐 libsqlite3を読み込む（無ければ明示エラー）
    pub fn load() -> Result<Sqlite, String> {
        unsafe {
            let mut handle: *mut c_void = std::ptr::null_mut();
            for name in [
                "libsqlite3.so.0",
                "libsqlite3.so",
                "libsqlite3.dylib",
            ] {
                if let Ok(c_name) = CString::new(name) {
                    handle = dlopen(c_name.as_ptr(), 2);
                    if !handle.is_null() {
                        break;
                    }
                }
            }
            if handle.is_null() {
                return Err(
                    "SQLite storeにはシステムのlibsqlite3が必要です。\\
                     JSON保存先を使うか、libsqlite3を入れてください。\\
                     （黙ってJSONへは切り替えません）"
                        .to_string(),
                );
            }
            macro_rules! sym {
                ($name:literal, $ty:ty) => {{
                    let c_name = CString::new($name).unwrap();
                    let ptr = dlsym(handle, c_name.as_ptr());
                    if ptr.is_null() {
                        return Err(
                            "libsqlite3の関数を読めません。".to_string(),
                        );
                    }
                    std::mem::transmute::<*mut c_void, $ty>(ptr)
                }};
            }
            Ok(Sqlite {
                open: sym!("sqlite3_open", OpenFn),
                close: sym!("sqlite3_close", CloseFn),
                exec: sym!("sqlite3_exec", ExecFn),
                prepare: sym!("sqlite3_prepare_v2", PrepareFn),
                step: sym!("sqlite3_step", StepFn),
                finalize: sym!("sqlite3_finalize", FinalizeFn),
                bind_text: sym!("sqlite3_bind_text", BindTextFn),
                column_text: sym!("sqlite3_column_text", ColumnTextFn),
                errmsg: sym!("sqlite3_errmsg", ErrmsgFn),
                free: sym!("sqlite3_free", FreeFn),
                reset: sym!("sqlite3_reset", FinalizeFn),
                clear_bindings: sym!(
                    "sqlite3_clear_bindings",
                    FinalizeFn
                ),
            })
        }
    }
}

// 💡 SQLite接続を開き、Python版と同じ表を用意する
#[cfg(unix)]
fn sqlite_open(
    path: &Path,
) -> VmResult<(sqlite_ffi::Sqlite, *mut std::ffi::c_void)> {
    use std::ffi::CString;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let sqlite = sqlite_ffi::load().map_err(flow_error)?;
    let c_path = CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| {
            flow_error("store保存先のパスが不正です。".to_string())
        })?;
    let mut db: *mut std::ffi::c_void = std::ptr::null_mut();
    let rc = unsafe { (sqlite.open)(c_path.as_ptr(), &mut db) };
    if rc != 0 || db.is_null() {
        if !db.is_null() {
            unsafe { (sqlite.close)(db) };
        }
        return fail(format!(
            "SQLite storeを開けません: {}",
            path.display()
        ));
    }
    let ddl = CString::new(
        "PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000; \
         CREATE TABLE IF NOT EXISTS sabalang_store(\
         scope TEXT NOT NULL, scope_id TEXT NOT NULL, \
         field TEXT NOT NULL, value TEXT NOT NULL, \
         updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, \
         PRIMARY KEY(scope,scope_id,field)); \
         CREATE TABLE IF NOT EXISTS sabalang_history(\
         id INTEGER PRIMARY KEY AUTOINCREMENT, scope TEXT NOT NULL, \
         scope_id TEXT NOT NULL, field TEXT NOT NULL, \
         value TEXT NOT NULL, created_at TEXT NOT NULL \
         DEFAULT CURRENT_TIMESTAMP); \
         CREATE INDEX IF NOT EXISTS idx_sabalang_history \
         ON sabalang_history(scope,scope_id,field,id); \
         CREATE TABLE IF NOT EXISTS sabalang_reminders(\
         id TEXT PRIMARY KEY, name TEXT NOT NULL, args TEXT NOT NULL, \
         due_at TEXT NOT NULL, context TEXT NOT NULL, \
         created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP); \
         CREATE INDEX IF NOT EXISTS idx_sabalang_reminders_due \
         ON sabalang_reminders(due_at); \
         CREATE TABLE IF NOT EXISTS sabalang_shared_schema(\
         scope TEXT NOT NULL, field TEXT NOT NULL, \
         type_name TEXT NOT NULL, default_value TEXT, \
         PRIMARY KEY(scope,field));",
    )
    .unwrap();
    let mut err: *mut std::ffi::c_char = std::ptr::null_mut();
    let rc = unsafe {
        (sqlite.exec)(
            db,
            ddl.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut err,
        )
    };
    if rc != 0 {
        let message = sqlite_error(&sqlite, db, err);
        unsafe { (sqlite.close)(db) };
        return fail(message);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for suffix in ["", "-wal", "-shm"] {
            let file = PathBuf::from(format!(
                "{}{}",
                path.display(),
                suffix
            ));
            let _ = fs::set_permissions(
                file,
                fs::Permissions::from_mode(0o600),
            );
        }
    }
    Ok((sqlite, db))
}

// 💡 SQLiteのエラー文を読む（値は含めない）
#[cfg(unix)]
fn sqlite_error(
    sqlite: &sqlite_ffi::Sqlite,
    db: *mut std::ffi::c_void,
    err: *mut std::ffi::c_char,
) -> String {
    unsafe {
        let ptr = if !err.is_null() {
            err
        } else {
            (sqlite.errmsg)(db)
        };
        let text = if ptr.is_null() {
            "不明なエラー".to_string()
        } else {
            std::ffi::CStr::from_ptr(ptr)
                .to_string_lossy()
                .into_owned()
        };
        if !err.is_null() {
            (sqlite.free)(err as *mut std::ffi::c_void);
        }
        format!("SQLite storeの操作に失敗しました: {}", text)
    }
}

// 💡 文字列をバインドする（SQLITE_TRANSIENT相当）
#[cfg(unix)]
fn sqlite_bind(
    sqlite: &sqlite_ffi::Sqlite,
    stmt: *mut std::ffi::c_void,
    index: i32,
    text: &str,
) -> i32 {
    unsafe {
        (sqlite.bind_text)(
            stmt,
            index,
            text.as_ptr() as *const std::ffi::c_char,
            text.len() as i32,
            (-1isize) as *mut std::ffi::c_void,
        )
    }
}

// 💡 列の文字列を読む
#[cfg(unix)]
fn sqlite_column(
    sqlite: &sqlite_ffi::Sqlite,
    stmt: *mut std::ffi::c_void,
    index: i32,
) -> String {
    unsafe {
        let ptr = (sqlite.column_text)(stmt, index);
        if ptr.is_null() {
            String::new()
        } else {
            std::ffi::CStr::from_ptr(
                ptr as *const std::ffi::c_char,
            )
            .to_string_lossy()
            .into_owned()
        }
    }
}

// 💡 SQLiteから宣言済み項目とenv上書きを読む
#[cfg(unix)]
fn sqlite_load(ir: &Value, path: &Path) -> VmResult<Value> {
    use std::ffi::CString;
    let (sqlite, db) = sqlite_open(path)?;
    let result = (|| -> VmResult<Value> {
        let data = Value::empty_object();
        let sql = CString::new(
            "SELECT scope, scope_id, field, value \
             FROM sabalang_store ORDER BY scope, scope_id, field",
        )
        .unwrap();
        let mut stmt: *mut std::ffi::c_void = std::ptr::null_mut();
        let rc = unsafe {
            (sqlite.prepare)(
                db,
                sql.as_ptr(),
                -1,
                &mut stmt,
                std::ptr::null_mut(),
            )
        };
        if rc != 0 {
            return fail(sqlite_error(
                &sqlite,
                db,
                std::ptr::null_mut(),
            ));
        }
        let declared: Vec<(String, String)> = store_field_defs(ir)
            .iter()
            .map(|def| {
                (
                    str_field(def, "scope"),
                    str_field(def, "name"),
                )
            })
            .collect();
        let overrides: Vec<String> =
            list_field(&field(ir, "bot"), "env_override")
                .iter()
                .map(|value| to_text(value))
                .collect();
        loop {
            let rc = unsafe { (sqlite.step)(stmt) };
            if rc == 101 {
                break;
            }
            if rc != 100 {
                let message =
                    sqlite_error(&sqlite, db, std::ptr::null_mut());
                unsafe { (sqlite.finalize)(stmt) };
                return fail(message);
            }
            let scope = sqlite_column(&sqlite, stmt, 0);
            let scope_id = sqlite_column(&sqlite, stmt, 1);
            let field_name = sqlite_column(&sqlite, stmt, 2);
            let raw = sqlite_column(&sqlite, stmt, 3);
            let value = JsonParser::parse(&raw)
                .unwrap_or(Value::Null);
            if scope == "env_override"
                && field_name == "state"
                && overrides.contains(&scope_id)
            {
                let map = match data.get("__env_override__") {
                    Some(value) if value.is_object() => value,
                    _ => {
                        let value = Value::empty_object();
                        data.set("__env_override__", value.clone());
                        value
                    }
                };
                map.set(&scope_id, normalize_env_state(&value));
                continue;
            }
            if !declared
                .iter()
                .any(|(s, f)| s == &scope && f == &field_name)
            {
                continue;
            }
            if let Some(key) = store_key_of(&scope, &scope_id) {
                let bucket = match data.get(&key) {
                    Some(value) if value.is_object() => value,
                    _ => {
                        let value = Value::empty_object();
                        data.set(&key, value.clone());
                        value
                    }
                };
                bucket.set(&field_name, value);
            }
        }
        unsafe { (sqlite.finalize)(stmt) };
        Ok(data)
    })();
    unsafe { (sqlite.close)(db) };
    result
}

// 💡 SQLiteへ宣言済み項目とenv上書きを書く
#[cfg(unix)]
fn sqlite_save(
    ir: &Value,
    path: &Path,
    data: &Value,
    shared: bool,
) -> VmResult<()> {
    use std::ffi::CString;
    let (sqlite, db) = sqlite_open(path)?;
    let result = (|| -> VmResult<()> {
        let exec = |sql: &str| -> VmResult<()> {
            let c_sql = CString::new(sql).unwrap();
            let mut err: *mut std::ffi::c_char =
                std::ptr::null_mut();
            let rc = unsafe {
                (sqlite.exec)(
                    db,
                    c_sql.as_ptr(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &mut err,
                )
            };
            if rc != 0 {
                return fail(sqlite_error(&sqlite, db, err));
            }
            Ok(())
        };
        exec("BEGIN IMMEDIATE")?;
        let inner = (|| -> VmResult<()> {
            let sql = CString::new(
                "INSERT INTO sabalang_store\
                 (scope,scope_id,field,value,updated_at) \
                 VALUES(?,?,?,?,CURRENT_TIMESTAMP) \
                 ON CONFLICT(scope,scope_id,field) DO UPDATE SET \
                 value=excluded.value, \
                 updated_at=CURRENT_TIMESTAMP",
            )
            .unwrap();
            let mut stmt: *mut std::ffi::c_void =
                std::ptr::null_mut();
            let rc = unsafe {
                (sqlite.prepare)(
                    db,
                    sql.as_ptr(),
                    -1,
                    &mut stmt,
                    std::ptr::null_mut(),
                )
            };
            if rc != 0 {
                return fail(sqlite_error(
                    &sqlite,
                    db,
                    std::ptr::null_mut(),
                ));
            }
            let write_row = |scope: &str,
                                 scope_id: &str,
                                 field_name: &str,
                                 value: &Value|
             -> VmResult<()> {
                let raw = to_json(value).map_err(flow_error)?;
                for (index, text) in
                    [scope, scope_id, field_name, raw.as_str()]
                        .iter()
                        .enumerate()
                {
                    if sqlite_bind(
                        &sqlite,
                        stmt,
                        (index + 1) as i32,
                        text,
                    ) != 0
                    {
                        return fail(sqlite_error(
                            &sqlite,
                            db,
                            std::ptr::null_mut(),
                        ));
                    }
                }
                let rc = unsafe { (sqlite.step)(stmt) };
                unsafe {
                    (sqlite.reset)(stmt);
                    (sqlite.clear_bindings)(stmt);
                }
                if rc != 101 {
                    return fail(sqlite_error(
                        &sqlite,
                        db,
                        std::ptr::null_mut(),
                    ));
                }
                Ok(())
            };
            let outcome = (|| -> VmResult<()> {
                for def in store_field_defs(ir) {
                    if bool_field(&def, "shared") != shared {
                        continue;
                    }
                    let scope = str_field(&def, "scope");
                    let field_name = str_field(&def, "name");
                    for (key, bucket) in data.entries() {
                        if !bucket.is_object() {
                            continue;
                        }
                        let Some((bucket_scope, scope_id)) =
                            store_scope_of(&key)
                        else {
                            continue;
                        };
                        if bucket_scope != scope {
                            continue;
                        }
                        if let Some(value) =
                            bucket.get(&field_name)
                        {
                            write_row(
                                &scope,
                                &scope_id,
                                &field_name,
                                &value,
                            )?;
                        }
                    }
                }
                if shared {
                    let overrides =
                        field(data, "__env_override__");
                    for (name, state) in overrides.entries() {
                        write_row(
                            "env_override",
                            &name,
                            "state",
                            &normalize_env_state(&state),
                        )?;
                    }
                }
                Ok(())
            })();
            unsafe { (sqlite.finalize)(stmt) };
            outcome
        })();
        match inner {
            Ok(()) => exec("COMMIT"),
            Err(flow) => {
                let _ = exec("ROLLBACK");
                Err(flow)
            }
        }
    })();
    unsafe { (sqlite.close)(db) };
    result
}

// 💡 非UnixではSQLiteを使えない旨を明示する
#[cfg(not(unix))]
fn sqlite_load(_ir: &Value, _path: &Path) -> VmResult<Value> {
    fail(
        "SQLite storeはこのビルドでは使えません。JSON保存先を\\
         使ってください。（黙ってJSONへは切り替えません）"
            .to_string(),
    )
}

// 💡 非UnixではSQLiteを使えない旨を明示する
#[cfg(not(unix))]
fn sqlite_save(
    _ir: &Value,
    _path: &Path,
    _data: &Value,
    _shared: bool,
) -> VmResult<()> {
    fail(
        "SQLite storeはこのビルドでは使えません。JSON保存先を\\
         使ってください。（黙ってJSONへは切り替えません）"
            .to_string(),
    )
}

// 📌 入口
// 💡 dry-runの文脈（Python版run_dry_runと同等）
fn dry_run_context() -> Value {
    let channel = Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-channel".to_string())),
        ("name".to_string(), Value::Str("テスト".to_string())),
        ("type".to_string(), Value::Str("text".to_string())),
        ("parent_id".to_string(), Value::Null),
        ("mention".to_string(), Value::Str("#テスト".to_string())),
        ("position".to_string(), Value::Num(0.0)),
        ("topic".to_string(), Value::Str(String::new())),
        ("overwrites".to_string(), Value::list(Vec::new())),
    ]);
    let role = Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-role".to_string())),
        ("name".to_string(), Value::Str("テスト".to_string())),
        ("mention".to_string(), Value::Str("@テスト".to_string())),
        ("position".to_string(), Value::Num(0.0)),
        ("color".to_string(), Value::Str("#000000".to_string())),
    ]);
    // 💡 音声の決定的文脈。実行者はVC参加済み、Botは未参加
    let voice_channel = Value::object(vec![
        (
            "id".to_string(),
            Value::Str("dry-run-voice-channel".to_string()),
        ),
        ("name".to_string(), Value::Str("テスト".to_string())),
        ("type".to_string(), Value::Str("voice".to_string())),
        ("voice".to_string(), Value::Bool(true)),
        ("parent_id".to_string(), Value::Null),
        ("mention".to_string(), Value::Str("#テスト".to_string())),
        ("position".to_string(), Value::Num(1.0)),
        ("topic".to_string(), Value::Str(String::new())),
        ("overwrites".to_string(), Value::list(Vec::new())),
        (
            "members".to_string(),
            Value::list(vec![Value::object(vec![
                (
                    "id".to_string(),
                    Value::Str("dry-run-member".to_string()),
                ),
                ("name".to_string(), Value::Str("テスト".to_string())),
                (
                    "display_name".to_string(),
                    Value::Str("テスト".to_string()),
                ),
                (
                    "mention".to_string(),
                    Value::Str("@テスト".to_string()),
                ),
                ("bot".to_string(), Value::Bool(false)),
                ("roles".to_string(), Value::list(Vec::new())),
                ("role_ids".to_string(), Value::list(Vec::new())),
                (
                    "permissions".to_string(),
                    Value::list(Vec::new()),
                ),
            ])]),
        ),
    ]);
    let member = Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-member".to_string())),
        ("name".to_string(), Value::Str("テスト".to_string())),
        ("display_name".to_string(), Value::Str("テスト".to_string())),
        ("mention".to_string(), Value::Str("@テスト".to_string())),
        ("bot".to_string(), Value::Bool(false)),
        ("roles".to_string(), Value::list(Vec::new())),
        ("role_ids".to_string(), Value::list(Vec::new())),
        ("permissions".to_string(), Value::list(Vec::new())),
        ("voice_channel".to_string(), voice_channel.clone()),
        ("content".to_string(), Value::Str("おはよう".to_string())),
    ]);
    let guild = Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-guild".to_string())),
        ("name".to_string(), Value::Str("テスト".to_string())),
        (
            "channels".to_string(),
            Value::list(vec![channel.clone(), voice_channel.clone()]),
        ),
        ("roles".to_string(), Value::list(vec![role])),
        (
            "members".to_string(),
            Value::list(vec![member.clone()]),
        ),
        (
            "owner_id".to_string(),
            Value::Str("dry-run-member".to_string()),
        ),
    ]);
    let message = Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-message".to_string())),
        ("content".to_string(), Value::Str("おはよう".to_string())),
        ("author".to_string(), member.clone()),
        ("channel".to_string(), channel.clone()),
        (
            "channel_id".to_string(),
            Value::Str("dry-run-channel".to_string()),
        ),
        (
            "guild_id".to_string(),
            Value::Str("dry-run-guild".to_string()),
        ),
        ("attachments".to_string(), Value::list(Vec::new())),
        ("embeds".to_string(), Value::list(Vec::new())),
        ("roles".to_string(), Value::list(Vec::new())),
        ("role_ids".to_string(), Value::list(Vec::new())),
        ("permissions".to_string(), Value::list(Vec::new())),
        ("display_name".to_string(), Value::Str("テスト".to_string())),
        ("name".to_string(), Value::Str("テスト".to_string())),
        ("mention".to_string(), Value::Str("@テスト".to_string())),
        ("embed_count".to_string(), Value::Num(0.0)),
        ("attachment_count".to_string(), Value::Num(0.0)),
        ("position".to_string(), Value::Num(0.0)),
        (
            "created_at".to_string(),
            Value::Str("2026-01-01".to_string()),
        ),
    ]);
    let invite = Value::object(vec![
        ("code".to_string(), Value::Str("dry-run".to_string())),
        ("uses".to_string(), Value::Num(0.0)),
        ("channel".to_string(), channel.clone()),
        ("inviter".to_string(), member.clone()),
    ]);
    Value::object(vec![
        (
            "bot".to_string(),
            Value::object(vec![
                ("id".to_string(), Value::Str("dry-run-bot".to_string())),
                ("ping".to_string(), Value::Num(0.0)),
                ("uptime".to_string(), Value::Num(0.0)),
                ("permissions".to_string(), Value::list(Vec::new())),
            ]),
        ),
        ("guild".to_string(), guild),
        ("member".to_string(), member.clone()),
        ("author".to_string(), member.clone()),
        ("user".to_string(), member),
        ("message".to_string(), message.clone()),
        ("messages".to_string(), Value::list(vec![message.clone()])),
        ("selected".to_string(), Value::Str("テスト".to_string())),
        (
            "values".to_string(),
            Value::list(vec![Value::Str("テスト".to_string())]),
        ),
        ("message_count".to_string(), Value::Num(1.0)),
        (
            "emoji".to_string(),
            Value::object(vec![
                ("id".to_string(), Value::Str("dry-run-emoji".to_string())),
                ("name".to_string(), Value::Str("テスト".to_string())),
            ]),
        ),
        (
            "reaction".to_string(),
            Value::object(vec![
                ("emoji".to_string(), Value::Str("テスト".to_string())),
                ("count".to_string(), Value::Num(1.0)),
            ]),
        ),
        ("before".to_string(), message.clone()),
        ("after".to_string(), message),
        ("channel".to_string(), channel.clone()),
        ("thread".to_string(), channel.clone()),
        ("invite".to_string(), invite),
        ("voice".to_string(), initial_voice_status()),
        (
            "track".to_string(),
            Value::object(vec![
                ("title".to_string(), Value::Str("テスト".to_string())),
                ("kind".to_string(), Value::Str("speak".to_string())),
            ]),
        ),
        (
            "recording".to_string(),
            recording_record(
                "recordings/recording-1.wav",
                &voice_channel,
                "dry-run-guild",
                "テスト",
                1,
            ),
        ),
        (
            "transcript".to_string(),
            transcript_record(
                "（偽Discordの文字起こし）",
                "ja",
                1.0,
                &channel,
                "dry-run-guild",
                "テスト",
            ),
        ),
        (
            "target".to_string(),
            Value::object(vec![
                ("id".to_string(), Value::Str("dry-run-target".to_string())),
                ("name".to_string(), Value::Str("テスト".to_string())),
                (
                    "display_name".to_string(),
                    Value::Str("テスト".to_string()),
                ),
                ("content".to_string(), Value::Str("引用元".to_string())),
            ]),
        ),
    ])
}

// 💡 必須オプションへdry-run用の値を入れる
fn dry_run_options(command: &Value, context: &Value) -> Value {
    let options = Value::empty_object();
    for option in list_field(command, "options") {
        if bool_field(&option, "required") {
            let value =
                if str_field(&option, "type") == "voice_channel" {
                    field(&field(context, "member"), "voice_channel")
                } else {
                    Value::Str("テスト".to_string())
                };
            options.set(&str_field(&option, "name"), value);
        }
    }
    options
}

// 💡 dry-runをPython版と同じ順序で実行する
fn run_dry_run(vm: &mut Vm) -> VmResult<()> {
    vm.dry_run = true;
    vm.rng_state = 42;
    vm.host_counter = 0;
    vm.message_counter = 0;
    vm.last_message = Value::Null;
    let context = dry_run_context();
    vm.run_handler("ready", &context, None)?;
    vm.run_handler("message", &context, None)?;
    for event in [
        "guild_join",
        "member_join",
        "member_leave",
        "member_update",
        "message_edit",
        "message_delete",
        "message_bulk_delete",
        "voice_state",
        "thread_create",
        "invite_create",
        "channel_delete",
        "channel_create",
        "channel_update",
        "role_create",
        "role_delete",
        "role_update",
        "reaction_add",
        "reaction_remove",
        "playback_end",
        "recording_end",
        "transcription",
    ] {
        let event_context = if event == "voice_state" {
            let copied = Value::empty_object();
            for (name, value) in context.entries() {
                copied.set(&name, value);
            }
            let state = |channel: Value| {
                Value::object(vec![
                    ("channel".to_string(), channel),
                    ("self_mute".to_string(), Value::Bool(false)),
                    ("self_deaf".to_string(), Value::Bool(false)),
                    ("mute".to_string(), Value::Bool(false)),
                    ("deaf".to_string(), Value::Bool(false)),
                    ("streaming".to_string(), Value::Bool(false)),
                    ("video".to_string(), Value::Bool(false)),
                    ("suppress".to_string(), Value::Bool(false)),
                    (
                        "requested_to_speak_at".to_string(),
                        Value::Str(String::new()),
                    ),
                ])
            };
            copied.set("before", state(Value::Null));
            copied.set(
                "after",
                state(field(
                    &field(&context, "member"),
                    "voice_channel",
                )),
            );
            copied
        } else {
            context.clone()
        };
        vm.run_handler(event, &event_context, None)?;
    }
    for command in vm.section("commands") {
        let mut path: Vec<String> = list_field(&command, "path")
            .iter()
            .map(|part| to_text(part))
            .collect();
        if path.is_empty() {
            path.push(str_field(&command, "name"));
        }
        let options = dry_run_options(&command, &context);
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
        let options = dry_run_options(&command, &context);
        vm.run_prefix_command(
            &str_field(&command, "name"),
            &options,
            &context,
        )?;
    }
    for handler in vm.section("handlers") {
        let event = str_field(&handler, "event");
        if event != "button" && event != "select" {
            continue;
        }
        let component_context = Value::empty_object();
        for (name, value) in context.entries() {
            component_context.set(&name, value);
        }
        component_context
            .set("selected", Value::Str("テスト".to_string()));
        component_context.set(
            "values",
            Value::list(vec![Value::Str("テスト".to_string())]),
        );
        component_context.set(
            "component",
            Value::object(vec![(
                "id".to_string(),
                Value::Str(str_field(&handler, "target_id")),
            )]),
        );
        vm.run_handler(
            &event,
            &component_context,
            Some(&str_field(&handler, "target_id")),
        )?;
    }
    for modal in vm.section("modals") {
        let values = Value::empty_object();
        for modal_field in list_field(&modal, "fields") {
            let name = str_field(&modal_field, "name");
            let value = if ["capacity", "count", "number", "amount"]
                .iter()
                .any(|suffix| name.ends_with(suffix))
            {
                "1"
            } else {
                "テスト"
            };
            values.set(&name, Value::Str(value.to_string()));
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
    let shared_store_path = env::var_os("SABA_SHARED_STORE_PATH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let mut vm = match Vm::new_with_shared(
        ir,
        store_path,
        shared_store_path,
    ) {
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
