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

// 💡 数値の正準表記（JSのString(number)と同じ形）
// 💡 整数値は小数点なし（1.0は1）、-0は0、指数表記は
// 💡 絶対値が1e21以上か1e-6未満（0を除く）のときだけ使う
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
    if value == 0.0 {
        return "0".to_string();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    // 💡 指数表記から最短数字列と10進指数を取り出す
    let sci = format!("{:e}", value.abs());
    let (mantissa, exp_text) = sci.split_once('e').unwrap();
    let exponent: i32 = exp_text.parse().unwrap_or(0);
    let digits: String = mantissa
        .chars()
        .filter(|ch| *ch != '.')
        .collect::<String>()
        .trim_end_matches('0')
        .to_string();
    let digits = if digits.is_empty() { "0" } else { &digits };
    // 💡 小数点の位置（値 = 0.<digits> × 10^point）
    let point = exponent + 1;
    let count = digits.len() as i32;
    if count <= point && point <= 21 {
        return format!(
            "{}{}{}",
            sign,
            digits,
            "0".repeat((point - count) as usize)
        );
    }
    if 0 < point && point <= 21 {
        let split = point as usize;
        return format!(
            "{}{}.{}",
            sign,
            &digits[..split],
            &digits[split..]
        );
    }
    if -6 < point && point <= 0 {
        return format!(
            "{}0.{}{}",
            sign,
            "0".repeat((-point) as usize),
            digits
        );
    }
    let mantissa = if count > 1 {
        format!("{}.{}", &digits[..1], &digits[1..])
    } else {
        digits.to_string()
    };
    let exp_sign = if exponent >= 0 { "+" } else { "-" };
    format!("{}{}e{}{}", sign, mantissa, exp_sign, exponent.abs())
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
    targets: Vec<StoreTargetInfo>,
}

// 💡 store項目1件の保存先と、最後に同期した値の写し
// 💡 写しと違う項目だけを書き戻すので、他プロセスの新しい値を
// 💡 起動時スナップショットで上書きしない
#[derive(Clone)]
struct StoreTargetInfo {
    name: String,
    target: Value,
    scope: String,
    scope_id: String,
    shared: bool,
    default: Value,
    snapshot: Option<String>,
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
    // 🧪 saba test専用の偽Discord状態（Go版vm.testFakeと同じ）
    // 🧪 dry-runの決定的応答とは分け、test経路だけ有効化する
    test_fake: bool,
    fake_history: Vec<Value>,
    fake_channel_id: String,
    fake_bot: Value,
    host: Option<Rc<RefCell<dyn HostBoundary>>>,
    host_counter: usize,
    message_counter: usize,
    last_message: Value,
    rng_state: u32,
    // 💡 サーバーごとのvoice状態と再生キュー（写し）
    voice_statuses: Rc<RefCell<HashMap<String, Value>>>,
    voice_queues: Rc<RefCell<HashMap<String, Vec<String>>>>,
    // 💡 このプロセスが把握している未実行リマインダーのID
    known_reminder_ids: Rc<RefCell<Vec<String>>>,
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
        // 💡 storeは項目単位で都度読み書きする。起動時は表の用意と
        // 💡 共有定義の登録だけを行い、全件スナップショットは持たない
        let store_data = load_store_path(&ir, &store_path)?;
        let shared_data = load_store_path(&ir, &shared_store_path)?;
        if let Some(path) = &shared_store_path {
            if is_sqlite_path(path) {
                sqlite_register_shared_schema(&ir, path)
                    .map_err(|flow| flow_message(&flow))?;
            }
        }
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
            test_fake: false,
            fake_history: Vec::new(),
            fake_channel_id: String::new(),
            fake_bot: Value::Null,
            host: None,
            host_counter: 0,
            message_counter: 0,
            last_message: Value::Null,
            rng_state: if seed == 0 { 42 } else { seed },
            voice_statuses: Rc::new(RefCell::new(HashMap::new())),
            voice_queues: Rc::new(RefCell::new(HashMap::new())),
            known_reminder_ids: Rc::new(RefCell::new(Vec::new())),
        };
        // 💡 履歴と未実行リマインダーもホスト指定ファイルへ残す
        vm.histories();
        vm.pending_reminders();
        // 💡 Python版が残した未実行リマインダーを読み戻す
        vm.load_pending_reminders()
            .map_err(|flow| flow_message(&flow))?;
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
    // 💡 SQLite指定時は表の現在値と突き合わせ、他プロセスや
    // 💡 Python版が足した分も再起動なしで見えるようにする
    fn pending_reminders(&self) -> Value {
        let pending = match self.store_data.get("__reminders__") {
            Some(value) if value.is_list() => value,
            _ => {
                let value = Value::list(Vec::new());
                self.store_data
                    .set("__reminders__", value.clone());
                value
            }
        };
        if let Some(path) = self.sqlite_path_for(false) {
            match sqlite_list_reminders(&path) {
                Ok(rows) => {
                    let mut known =
                        self.known_reminder_ids.borrow_mut();
                    let db_ids: Vec<String> = rows
                        .iter()
                        .map(|row| str_field(row, "id"))
                        .collect();
                    let mut items: Vec<Value> = pending
                        .items()
                        .into_iter()
                        .filter(|record| {
                            let id = str_field(record, "id");
                            !known.contains(&id)
                                || db_ids.contains(&id)
                        })
                        .collect();
                    for row in &rows {
                        let id = str_field(row, "id");
                        if !known.contains(&id) {
                            known.push(id.clone());
                        }
                        if !items.iter().any(|record| {
                            str_field(record, "id") == id
                        }) {
                            items.push(
                                self.reminder_pending_record(row),
                            );
                        }
                    }
                    self.store_data
                        .set("__reminders__", Value::list(items));
                }
                Err(flow) => {
                    eprintln!(
                        "リマインダーを読み取れませんでした: {}",
                        flow_message(&flow)
                    );
                }
            }
        }
        match self.store_data.get("__reminders__") {
            Some(value) if value.is_list() => value,
            _ => pending,
        }
    }

    // 💡 未実行リマインダーを差し替える（保存はsave_store側）
    fn set_pending_reminders(&self, value: Value) {
        self.store_data.set("__reminders__", value);
    }

    // 💡 項目の保存先パス（shared側／Bot専用側）
    fn store_path_for(&self, shared: bool) -> Option<PathBuf> {
        if shared {
            self.shared_store_path.clone()
        } else {
            self.store_path.clone()
        }
    }

    // 💡 SQLite保存先のパス（JSON・未指定ならNone）
    fn sqlite_path_for(&self, shared: bool) -> Option<PathBuf> {
        self.store_path_for(shared)
            .filter(|path| is_sqlite_path(path))
    }

    // 💡 JSON保存先のパス（SQLite・未指定ならNone）
    fn json_path_for(&self, shared: bool) -> Option<PathBuf> {
        self.store_path_for(shared)
            .filter(|path| !is_sqlite_path(path))
    }

    // 💡 メモリ側の置き場（JSON・未指定時の実体）
    fn memory_data(&self, shared: bool) -> Value {
        if shared {
            self.shared_data.clone()
        } else {
            self.store_data.clone()
        }
    }

    // 💡 現在時刻（SQLite保存時は実時刻、dry-runは固定時刻）
    fn store_now(&self) -> f64 {
        if self.sqlite_path_for(false).is_some()
            || self.sqlite_path_for(true).is_some()
        {
            now_seconds()
        } else {
            self.now_seconds()
        }
    }

    // 💡 store項目を1件だけ都度読む（Python版SqliteStore.get相当）
    // 💡 json_cacheはJSON保存先を項目ごとに読み直さないための写し
    fn read_store_row(
        &self,
        shared: bool,
        scope: &str,
        scope_id: &str,
        field_name: &str,
        json_cache: &mut Option<Value>,
    ) -> VmResult<Option<Value>> {
        if let Some(path) = self.sqlite_path_for(shared) {
            return sqlite_get_row(&path, scope, scope_id, field_name);
        }
        let data = if let Some(path) = self.json_path_for(shared) {
            if json_cache.is_none() {
                *json_cache = Some(
                    load_json_store(&path).map_err(flow_error)?,
                );
            }
            json_cache.clone().unwrap_or_else(Value::empty_object)
        } else {
            self.memory_data(shared)
        };
        let Some(key) = store_key_of(scope, scope_id) else {
            return Ok(None);
        };
        Ok(data
            .get(&key)
            .and_then(|bucket| bucket.get(field_name)))
    }

    // 💡 store項目を1件だけ都度書く（Noneは削除）
    // 💡 全件上書きをしないので他プロセスの変更を消さない
    fn write_store_row(
        &self,
        shared: bool,
        scope: &str,
        scope_id: &str,
        field_name: &str,
        value: Option<&Value>,
    ) -> VmResult<()> {
        if let Some(path) = self.sqlite_path_for(shared) {
            return match value {
                Some(value) => sqlite_set_row(
                    &path, scope, scope_id, field_name, value,
                ),
                None => sqlite_delete_row(
                    &path, scope, scope_id, field_name,
                ),
            };
        }
        let Some(key) = store_key_of(scope, scope_id) else {
            return Ok(());
        };
        // 💡 JSONは読み直して対象項目だけ差し替えて書き戻す
        let data = if let Some(path) = self.json_path_for(shared) {
            let data =
                load_json_store(&path).map_err(flow_error)?;
            let bucket = match data.get(&key) {
                Some(bucket) if bucket.is_object() => bucket,
                _ => {
                    let bucket = Value::empty_object();
                    data.set(&key, bucket.clone());
                    bucket
                }
            };
            match value {
                Some(value) => {
                    bucket.set(field_name, value.deep_clone())
                }
                None => {
                    bucket.remove(field_name);
                }
            }
            save_json_store(&path, &data)?;
            data
        } else {
            self.memory_data(shared)
        };
        // 💡 メモリ側の写しもそろえる
        let memory = self.memory_data(shared);
        if !same_object(&memory, &data) {
            let bucket = match memory.get(&key) {
                Some(bucket) if bucket.is_object() => bucket,
                _ => {
                    let bucket = Value::empty_object();
                    memory.set(&key, bucket.clone());
                    bucket
                }
            };
            match value {
                Some(value) => {
                    bucket.set(field_name, value.deep_clone())
                }
                None => {
                    bucket.remove(field_name);
                }
            }
        } else {
            let bucket = match data.get(&key) {
                Some(bucket) if bucket.is_object() => bucket,
                _ => {
                    let bucket = Value::empty_object();
                    data.set(&key, bucket.clone());
                    bucket
                }
            };
            match value {
                Some(value) => {
                    bucket.set(field_name, value.clone())
                }
                None => {
                    bucket.remove(field_name);
                }
            }
        }
        Ok(())
    }

    // 💡 保存済み項目の列挙を都度読む（Python版entries相当）
    fn store_entries_fresh(
        &self,
        shared: bool,
        scope: &str,
        field_name: &str,
    ) -> VmResult<Vec<(String, Value)>> {
        if let Some(path) = self.sqlite_path_for(shared) {
            return sqlite_entries(&path, scope, field_name);
        }
        let data = if let Some(path) = self.json_path_for(shared) {
            load_json_store(&path).map_err(flow_error)?
        } else {
            self.memory_data(shared)
        };
        let mut rows: Vec<(String, Value)> = Vec::new();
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
            if let Some(value) = bucket.get(field_name) {
                rows.push((scope_id, value.deep_clone()));
            }
        }
        Ok(rows)
    }

    // 💡 バケット項目の保存先情報を探す
    fn bucket_target(
        &self,
        bucket: &Value,
        name: &str,
    ) -> Option<StoreTargetInfo> {
        let buckets = self.buckets.borrow().clone();
        for info in buckets.iter().rev() {
            if !same_object(&info.bucket, bucket) {
                continue;
            }
            for target in &info.targets {
                if target.name == name {
                    return Some(target.clone());
                }
            }
        }
        None
    }

    // 💡 同期済みの写しを更新する
    fn update_bucket_snapshot(
        &self,
        bucket: &Value,
        name: &str,
        snapshot: Option<String>,
        value: Option<&Value>,
    ) {
        let mut buckets = self.buckets.borrow_mut();
        for info in buckets.iter_mut().rev() {
            if !same_object(&info.bucket, bucket) {
                continue;
            }
            for target in info.targets.iter_mut() {
                if target.name == name {
                    target.snapshot = snapshot.clone();
                    match value {
                        Some(value) => {
                            target.target.set(name, value.clone())
                        }
                        None => {
                            target.target.remove(name);
                        }
                    }
                }
            }
            return;
        }
    }

    // 💡 バケットの未変更項目を保存先の現在値へそろえる
    // 💡 変更済み（写しと違う）項目は上書きしない
    fn refresh_bucket(
        &self,
        info: &StoreBucketInfo,
    ) -> VmResult<()> {
        let mut json_caches: [Option<Value>; 2] = [None, None];
        for target in &info.targets {
            let current = info.bucket.get(&target.name);
            let current_json =
                current.as_ref().map(|value| value_json(value));
            if current_json != target.snapshot {
                continue;
            }
            let cache = &mut json_caches[target.shared as usize];
            let fresh = self.read_store_row(
                target.shared,
                &target.scope,
                &target.scope_id,
                &target.name,
                cache,
            )?;
            let value = fresh
                .unwrap_or_else(|| target.default.deep_clone());
            let snapshot = Some(value_json(&value));
            if snapshot != target.snapshot {
                info.bucket.set(&target.name, value.clone());
                self.update_bucket_snapshot(
                    &info.bucket,
                    &target.name,
                    snapshot,
                    Some(&value),
                );
            }
        }
        Ok(())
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
        // 💡 scope_idはPython版と同じ形（memberは guild:member、
        // 💡 DMは dm:member、globalは global）
        let scope_id = if scope_name == "global" {
            "global".to_string()
        } else if scope_name == "guild" {
            guild_text.clone()
        } else if guild_text.is_empty() {
            format!("dm:{}", member_text)
        } else {
            format!("{}:{}", guild_text, member_text)
        };
        let key = store_key_of(scope_name, &scope_id)
            .unwrap_or_else(|| scope_name.to_string());
        // 💡 storeビューは使い回すが、項目は毎回都度読み直す
        // 💡 （他プロセスの変更を再起動なしで見るため）
        let view_key = format!("{}:{}", scope_name, key);
        let cached = self
            .buckets
            .borrow()
            .iter()
            .find(|info| info.key == view_key)
            .cloned();
        if let Some(info) = cached {
            self.refresh_bucket(&info)?;
            return Ok(info.bucket.clone());
        }
        let bucket = Value::empty_object();
        let mut targets: Vec<StoreTargetInfo> = Vec::new();
        let mut json_caches: [Option<Value>; 2] = [None, None];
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
            let default = if bool_field(&field_decl, "has_default") {
                field(&field_decl, "default").deep_clone()
            } else {
                Value::Null
            };
            let cache = &mut json_caches[shared as usize];
            let fresh = self.read_store_row(
                shared,
                scope_name,
                &scope_id,
                &name,
                cache,
            )?;
            let value =
                fresh.unwrap_or_else(|| default.deep_clone());
            let snapshot = Some(value_json(&value));
            let data = self.memory_data(shared);
            let target = match data.get(&key) {
                Some(value) if value.is_object() => value,
                _ => {
                    let value = Value::empty_object();
                    data.set(&key, value.clone());
                    value
                }
            };
            target.set(&name, value.clone());
            bucket.set(&name, value);
            targets.push(StoreTargetInfo {
                name,
                target,
                scope: scope_name.to_string(),
                scope_id: scope_id.clone(),
                shared,
                default,
                snapshot,
            });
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
    fn scope(&mut self, context: &Value) -> VmResult<Scope> {
        if self.test_fake {
            // 🧪 偽Discordの既定チャンネルとBotを文脈から覚える
            let channel = field(context, "channel");
            if channel.is_object() {
                self.fake_channel_id = str_field(&channel, "id");
            }
            let bot = field(context, "bot");
            if !matches!(bot, Value::Null) {
                self.fake_bot = bot;
            }
        }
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
    // 💡 変更した項目だけを書く。全件上書きはしないので、
    // 💡 他プロセスが書いた新しい値を古い写しで消さない
    fn save_store(&self) -> VmResult<()> {
        self.flush_dirty_buckets()?;
        self.sync_reminders_to_store()?;
        // 💡 JSON保存先の招待記録だけは読み直して差し替える
        if let Some(path) = self.json_path_for(false) {
            if let Some(invites) = self.store_data.get("__invites__") {
                let data =
                    load_json_store(&path).map_err(flow_error)?;
                let current = data.get("__invites__");
                let same = match &current {
                    Some(value) => {
                        value_json(value) == value_json(&invites)
                    }
                    None => false,
                };
                if !same {
                    data.set("__invites__", invites.deep_clone());
                    save_json_store(&path, &data)?;
                }
            }
        }
        Ok(())
    }

    // 💡 写しと違う項目（辞書の入れ子変更を含む）だけ書き戻す
    fn flush_dirty_buckets(&self) -> VmResult<()> {
        let buckets = self.buckets.borrow().clone();
        for info in &buckets {
            for target in &info.targets {
                let current = info.bucket.get(&target.name);
                let current_json =
                    current.as_ref().map(|value| value_json(value));
                if current_json == target.snapshot {
                    continue;
                }
                match &current {
                    Some(value) => {
                        self.write_store_row(
                            target.shared,
                            &target.scope,
                            &target.scope_id,
                            &target.name,
                            Some(value),
                        )?;
                        self.update_bucket_snapshot(
                            &info.bucket,
                            &target.name,
                            current_json,
                            Some(value),
                        );
                    }
                    None => {
                        self.write_store_row(
                            target.shared,
                            &target.scope,
                            &target.scope_id,
                            &target.name,
                            None,
                        )?;
                        let default = target.default.deep_clone();
                        info.bucket.set(&target.name, default.clone());
                        self.update_bucket_snapshot(
                            &info.bucket,
                            &target.name,
                            Some(value_json(&default)),
                            Some(&default),
                        );
                    }
                }
            }
        }
        Ok(())
    }

    // 💡 storeバケットへの代入をその項目だけ即時反映する
    fn sync_bucket_field(
        &self,
        bucket: &Value,
        name: &str,
    ) -> VmResult<()> {
        let Some(target) = self.bucket_target(bucket, name) else {
            return Ok(());
        };
        match bucket.get(name) {
            Some(value) => {
                self.write_store_row(
                    target.shared,
                    &target.scope,
                    &target.scope_id,
                    name,
                    Some(&value),
                )?;
                self.update_bucket_snapshot(
                    bucket,
                    name,
                    Some(value_json(&value)),
                    Some(&value),
                );
            }
            None => {
                self.write_store_row(
                    target.shared,
                    &target.scope,
                    &target.scope_id,
                    name,
                    None,
                )?;
                let default = target.default.deep_clone();
                bucket.set(name, default.clone());
                self.update_bucket_snapshot(
                    bucket,
                    name,
                    Some(value_json(&default)),
                    Some(&default),
                );
            }
        }
        Ok(())
    }

    // 💡 += 等をSQLiteの即時取引で原子的に行う
    // 💡 （Python版SqliteStore.add相当。他プロセスと競合しても
    // 💡 加減が消えない）。対象でなければNone
    #[cfg(any(unix, windows))]
    fn atomic_store_assign(
        &self,
        bucket: &Value,
        name: &str,
        value: &Value,
        op: &str,
    ) -> Option<VmResult<Value>> {
        if op == "=" || op.is_empty() {
            return None;
        }
        let target = self.bucket_target(bucket, name)?;
        let path = self.sqlite_path_for(target.shared)?;
        let result = (|| -> VmResult<Value> {
            let conn = sqlite_conn(&path)?;
            conn.exec("BEGIN IMMEDIATE")?;
            let inner = (|| -> VmResult<Value> {
                let rows = conn.query(
                    "SELECT value FROM sabalang_store \
                     WHERE scope=? AND scope_id=? AND field=?",
                    &[
                        SqlParam::Text(target.scope.clone()),
                        SqlParam::Text(target.scope_id.clone()),
                        SqlParam::Text(name.to_string()),
                    ],
                )?;
                let current = match rows.first() {
                    Some(row) => match &row[0] {
                        Some(raw) => JsonParser::parse(raw)
                            .map_err(|_| {
                                flow_error(format!(
                                    "store の保存内容が壊れています。\
                                     （{}.{}）",
                                    target.scope, name
                                ))
                            })?,
                        None => target.default.deep_clone(),
                    },
                    None => target.default.deep_clone(),
                };
                let updated =
                    self.apply_assign(current, value.clone(), op)?;
                conn.execute(
                    "INSERT INTO sabalang_store \
                     (scope, scope_id, field, value) \
                     VALUES (?, ?, ?, ?) \
                     ON CONFLICT(scope, scope_id, field) \
                     DO UPDATE SET value=excluded.value, \
                     updated_at=CURRENT_TIMESTAMP",
                    &[
                        SqlParam::Text(target.scope.clone()),
                        SqlParam::Text(target.scope_id.clone()),
                        SqlParam::Text(name.to_string()),
                        SqlParam::Text(
                            to_json(&updated).map_err(flow_error)?,
                        ),
                    ],
                )?;
                Ok(updated)
            })();
            match inner {
                Ok(updated) => {
                    conn.exec("COMMIT")?;
                    Ok(updated)
                }
                Err(flow) => {
                    let _ = conn.exec("ROLLBACK");
                    Err(flow)
                }
            }
        })();
        Some(result.map(|updated| {
            bucket.set(name, updated.clone());
            self.update_bucket_snapshot(
                bucket,
                name,
                Some(value_json(&updated)),
                Some(&updated),
            );
            updated
        }))
    }

    // 💡 SQLiteが使えない環境では原子的な加減を使わない（通常経路へ落とす）
    #[cfg(not(any(unix, windows)))]
    fn atomic_store_assign(
        &self,
        _bucket: &Value,
        _name: &str,
        _value: &Value,
        _op: &str,
    ) -> Option<VmResult<Value>> {
        None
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

    // 💡 ブロックスコープ（runtime._exec_block と同じ）。
    // 💡 ブロック内でletし直した既存の名前は外側の値へ戻し、
    // 💡 初めてletした名前は外でも使える。代入はそのまま残る
    fn exec_block(
        &mut self,
        body: &[Value],
        scope: &mut Scope,
    ) -> VmResult<()> {
        let mut names: Vec<String> = Vec::new();
        let mut stack: Vec<Value> = body.to_vec();
        while let Some(stmt) = stack.pop() {
            if str_field(&stmt, "op") == "let" {
                let name = str_field(&stmt, "name");
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            for attr in
                ["then", "else", "body", "catch_body", "finally_body"]
            {
                stack.extend(list_field(&stmt, attr));
            }
        }
        let shadowed: Vec<(String, Value)> = names
            .iter()
            .filter_map(|name| {
                scope_get(scope, name).map(|value| (name.clone(), value))
            })
            .collect();
        let result = self.run_stmts(body, scope);
        for (name, value) in shadowed {
            scope_set(scope, &name, value);
        }
        result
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

    // 💡 layout内のボタンを他実行系と同じ形にする
    fn layout_button(
        &mut self,
        button: &Value,
        scope: &mut Scope,
        allow: &[Value],
    ) -> VmResult<Value> {
        let label = self
            .eval_field(button, "label", scope)?
            .unwrap_or(Value::Null);
        let url = self
            .eval_field(button, "url", scope)?
            .unwrap_or(Value::Null);
        let emoji = self
            .eval_field(button, "emoji", scope)?
            .unwrap_or(Value::Null);
        let style = str_field(button, "style");
        Ok(Value::object(vec![
            ("kind".to_string(), Value::Str("button".to_string())),
            ("id".to_string(), Value::Str(str_field(button, "id"))),
            (
                "label".to_string(),
                Value::Str(neutralize_mentions(
                    &to_text(&label),
                    allow,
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
                Value::Bool(bool_field(button, "disabled")),
            ),
            (
                "persistent".to_string(),
                Value::Bool(bool_field(button, "persistent")),
            ),
        ]))
    }

    // 💡 layout内の選択メニューを他実行系と同じ形にする
    fn layout_select(
        &mut self,
        select: &Value,
        scope: &mut Scope,
        allow: &[Value],
    ) -> VmResult<Value> {
        let kind = str_field(select, "kind");
        let kind = if kind.is_empty() {
            "string".to_string()
        } else {
            kind
        };
        let mut options: Vec<Value> = Vec::new();
        for option in list_field(select, "options") {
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
                    allow,
                )),
                None => Value::Null,
            };
            let emoji = self
                .eval_field(&option, "emoji", scope)?
                .unwrap_or(Value::Null);
            options.push(Value::object(vec![
                ("value".to_string(), Value::Str(to_text(&value))),
                (
                    "label".to_string(),
                    Value::Str(neutralize_mentions(
                        &to_text(&label),
                        allow,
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
        let mut default_values: Vec<Value> = Vec::new();
        if let Some(raw) =
            self.eval_field(select, "default", scope)?
        {
            if raw.is_list() {
                default_values = raw.items();
            } else {
                default_values.push(raw);
            }
            if kind == "string" {
                default_values = default_values
                    .iter()
                    .map(|value| Value::Str(to_text(value)))
                    .collect();
                for option in &options {
                    let found = default_values.iter().any(|value| {
                        to_text(value)
                            == str_field(option, "value")
                    });
                    option.set("default", Value::Bool(found));
                }
            }
        }
        let placeholder = match self
            .eval_field(select, "placeholder", scope)?
        {
            Some(value) => Value::Str(neutralize_mentions(
                &to_text(&value),
                allow,
            )),
            None => Value::Null,
        };
        let min_values = field(select, "min_values");
        let max_values = field(select, "max_values");
        Ok(Value::object(vec![
            ("kind".to_string(), Value::Str("select".to_string())),
            ("select_kind".to_string(), Value::Str(kind)),
            ("id".to_string(), Value::Str(str_field(select, "id"))),
            ("placeholder".to_string(), placeholder),
            ("options".to_string(), Value::list(options)),
            (
                "channel_types".to_string(),
                match select.get("channel_types") {
                    Some(types) if types.is_list() => types,
                    _ => Value::list(Vec::new()),
                },
            ),
            (
                "default_values".to_string(),
                Value::list(default_values),
            ),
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
                Value::Bool(bool_field(select, "disabled")),
            ),
            (
                "persistent".to_string(),
                Value::Bool(bool_field(select, "persistent")),
            ),
        ]))
    }

    // 💡 Components V2レイアウトを評価する（無ければNone）
    // 💡 Python版ir_vm._layout・Go版layoutEvalと同じ形・検証
    fn layout_eval(
        &mut self,
        raw: &Value,
        scope: &mut Scope,
        allow: &[Value],
    ) -> VmResult<Option<Value>> {
        if !raw.is_object() {
            return Ok(None);
        }
        let mut count = 0usize;
        let mut text_total = 0usize;
        let mut items: Vec<Value> = Vec::new();
        for item in list_field(raw, "items") {
            items.push(self.layout_item(
                &item,
                scope,
                allow,
                &mut count,
                &mut text_total,
            )?);
        }
        if count > 40 {
            return fail_at(
                "layout の部品は合計40件までです。".to_string(),
                Some(line_of(raw)),
            );
        }
        if text_total > 4000 {
            return fail_at(
                "layout の text は合計4000文字以内にしてください。"
                    .to_string(),
                Some(line_of(raw)),
            );
        }
        Ok(Some(Value::object(vec![
            ("kind".to_string(), Value::Str("layout".to_string())),
            ("items".to_string(), Value::list(items)),
        ])))
    }

    // 💡 layout部品1件を評価する
    fn layout_item(
        &mut self,
        item: &Value,
        scope: &mut Scope,
        allow: &[Value],
        count: &mut usize,
        text_total: &mut usize,
    ) -> VmResult<Value> {
        *count += 1;
        let kind = str_field(item, "kind");
        let line = line_of(item);
        // 💡 部品オプションの式を評価する（無ければNone）
        let option = |vm: &mut Vm,
                      scope: &mut Scope,
                      key: &str|
         -> VmResult<Option<Value>> {
            let options = field(item, "options");
            vm.eval_field(&options, key, scope)
        };
        match kind.as_str() {
            "container" => {
                let color = match option(self, scope, "color")? {
                    Some(value) => {
                        let text = to_text(&value);
                        let hex = text.strip_prefix('#');
                        let parsed = hex.and_then(|digits| {
                            if digits.len() == 6 {
                                i64::from_str_radix(digits, 16).ok()
                            } else {
                                None
                            }
                        });
                        match parsed {
                            Some(number) => {
                                Value::Num(number as f64)
                            }
                            None => {
                                return fail_at(
                                    "color は #RRGGBB の形で書いて\
                                     ください。"
                                        .to_string(),
                                    Some(line),
                                )
                            }
                        }
                    }
                    None => Value::Null,
                };
                let spoiler = option(self, scope, "spoiler")?
                    .map(|value| value.truthy())
                    .unwrap_or(false);
                let mut children: Vec<Value> = Vec::new();
                for child in list_field(item, "children") {
                    children.push(self.layout_item(
                        &child, scope, allow, count, text_total,
                    )?);
                }
                Ok(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("container".to_string()),
                    ),
                    ("color".to_string(), color),
                    ("spoiler".to_string(), Value::Bool(spoiler)),
                    ("children".to_string(), Value::list(children)),
                ]))
            }
            "text" => {
                let value = self
                    .eval_field(item, "value", scope)?
                    .unwrap_or(Value::Null);
                let text =
                    neutralize_mentions(&to_text(&value), allow);
                *text_total += text.chars().count();
                if text.is_empty() {
                    return fail_at(
                        "layout の text が空です。".to_string(),
                        Some(line),
                    );
                }
                Ok(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("text".to_string()),
                    ),
                    ("content".to_string(), Value::Str(text)),
                ]))
            }
            "separator" => {
                let visible = match option(self, scope, "visible")? {
                    Some(value) => value.truthy(),
                    None => true,
                };
                let spacing = option(self, scope, "spacing")?
                    .map(|value| to_text(&value))
                    .filter(|text| !text.is_empty())
                    .unwrap_or_else(|| "small".to_string());
                Ok(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("separator".to_string()),
                    ),
                    ("visible".to_string(), Value::Bool(visible)),
                    ("spacing".to_string(), Value::Str(spacing)),
                ]))
            }
            "section" => {
                let mut children: Vec<Value> = Vec::new();
                for child in list_field(item, "children") {
                    children.push(self.layout_item(
                        &child, scope, allow, count, text_total,
                    )?);
                }
                let accessory = field(item, "accessory");
                let button = field(&accessory, "button");
                let accessory_data = if button.is_object() {
                    *count += 1;
                    self.layout_button(&button, scope, allow)?
                } else if field(&accessory, "item").is_object() {
                    let inner = field(&accessory, "item");
                    self.layout_item(
                        &inner, scope, allow, count, text_total,
                    )?
                } else {
                    return fail_at(
                        "section のアクセサリがありません。"
                            .to_string(),
                        Some(line),
                    );
                };
                Ok(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("section".to_string()),
                    ),
                    ("children".to_string(), Value::list(children)),
                    ("accessory".to_string(), accessory_data),
                ]))
            }
            "thumbnail" | "image" => {
                let what = if kind == "thumbnail" {
                    "thumbnail"
                } else {
                    "gallery の image"
                };
                let value = self
                    .eval_field(item, "value", scope)?
                    .unwrap_or(Value::Null);
                let url = to_text(&value);
                if !(url.starts_with("https://")
                    || url.starts_with("http://")
                    || url.starts_with("attachment://"))
                    || url.chars().count() > 2048
                {
                    return fail_at(
                        format!(
                            "{} は https:// か http:// で始まる\
                             URLにしてください。",
                            what
                        ),
                        Some(line),
                    );
                }
                let description =
                    match option(self, scope, "description")? {
                        Some(value) => {
                            let text = neutralize_mentions(
                                &to_text(&value),
                                allow,
                            );
                            if text.chars().count() > 1024 {
                                return fail_at(
                                    format!(
                                        "{} の description は1024\
                                         文字以内にしてください。",
                                        kind
                                    ),
                                    Some(line),
                                );
                            }
                            Value::Str(text)
                        }
                        None => Value::Null,
                    };
                let spoiler = option(self, scope, "spoiler")?
                    .map(|value| value.truthy())
                    .unwrap_or(false);
                Ok(Value::object(vec![
                    ("kind".to_string(), Value::Str(kind)),
                    ("url".to_string(), Value::Str(url)),
                    ("description".to_string(), description),
                    ("spoiler".to_string(), Value::Bool(spoiler)),
                ]))
            }
            "gallery" => {
                let mut children: Vec<Value> = Vec::new();
                for child in list_field(item, "children") {
                    children.push(self.layout_item(
                        &child, scope, allow, count, text_total,
                    )?);
                }
                Ok(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("gallery".to_string()),
                    ),
                    ("children".to_string(), Value::list(children)),
                ]))
            }
            "action_row" => {
                let mut buttons: Vec<Value> = Vec::new();
                for button in list_field(item, "buttons") {
                    *count += 1;
                    buttons.push(
                        self.layout_button(&button, scope, allow)?,
                    );
                }
                let mut selects: Vec<Value> = Vec::new();
                for select in list_field(item, "selects") {
                    *count += 1;
                    selects.push(
                        self.layout_select(&select, scope, allow)?,
                    );
                }
                Ok(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("action_row".to_string()),
                    ),
                    ("buttons".to_string(), Value::list(buttons)),
                    ("selects".to_string(), Value::list(selects)),
                ]))
            }
            _ => fail_at(
                "知らない layout 部品です。".to_string(),
                Some(line),
            ),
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
        // 💡 Components V2レイアウト（他実行系と同じくpayloadへ載せる）
        let layout =
            self.layout_eval(&field(raw, "layout"), scope, &allow)?;
        let mut pairs: Vec<(String, Value)> = vec![
            ("content".to_string(), content),
            ("embeds".to_string(), Value::list(embeds)),
            ("buttons".to_string(), Value::list(buttons)),
            ("selects".to_string(), Value::list(selects)),
            ("poll".to_string(), poll),
            ("reference".to_string(), reference),
            ("stickers".to_string(), Value::list(stickers)),
            ("media_urls".to_string(), Value::list(media_urls)),
            ("pages".to_string(), Value::list(pages)),
        ];
        // 💡 layoutが無いときはキー自体を出さない
        // 💡 （他実行系のdry-run出力とそろえる）
        if let Some(layout) = layout {
            pairs.push(("layout".to_string(), layout));
        }
        pairs.extend(vec![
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
        ]);
        Ok(Some(Value::object(pairs)))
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
            let mut pairs: Vec<(String, Value)> = vec![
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
            ];
            // 💡 layoutがあるときだけアクション直下へも載せる
            if let Some(layout) = payload_value.get("layout") {
                if !matches!(layout, Value::Null) {
                    pairs.push(("layout".to_string(), layout));
                }
            }
            return Ok(Value::object(pairs));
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
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let record = self.schedule_reminder_record(
                    &str_field(stmt, "name"),
                    &args,
                    delay.as_num(),
                    Some(&at_text),
                    &context,
                )?;
                let action = Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("remind".to_string()),
                    ),
                    (
                        "id".to_string(),
                        Value::Str(str_field(&record, "id")),
                    ),
                    (
                        "name".to_string(),
                        Value::Str(str_field(stmt, "name")),
                    ),
                    ("args".to_string(), Value::list(args)),
                    ("delay_seconds".to_string(), delay),
                    ("at_text".to_string(), at_text),
                ]);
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
                self.exec_block(&branch, scope)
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
                let assign_op = str_field(stmt, "assign_op");
                if let Some(result) = self.atomic_store_assign(
                    &target, &name, &value, &assign_op,
                ) {
                    result?;
                    return Ok(());
                }
                let current =
                    target.get(&name).unwrap_or(Value::Null);
                let value = self.apply_assign(
                    current,
                    value,
                    &assign_op,
                )?;
                target.set(&name, value);
                self.sync_bucket_field(&target, &name)?;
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
                let assign_op = str_field(stmt, "assign_op");
                if target.is_object() {
                    if let Some(result) = self.atomic_store_assign(
                        &target,
                        &to_text(&index),
                        &value,
                        &assign_op,
                    ) {
                        result?;
                        return Ok(());
                    }
                }
                let value = self.apply_assign(
                    current,
                    value,
                    &assign_op,
                )?;
                if target.is_object() {
                    target.set(&to_text(&index), value);
                    self.sync_bucket_field(&target, &to_text(&index))?;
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
                    // 💡 resetは行を消してdefaultへ戻す（Python版相当）
                    if self.bucket_target(&target, &name).is_some() {
                        target.remove(&name);
                    } else {
                        target.set(&name, fallback);
                    }
                    self.sync_bucket_field(&target, &name)?;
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
                    self.exec_block(&body, scope);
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
                                self.exec_block(&catch_body, scope);
                        }
                    }
                }
                let finally_body = list_field(stmt, "finally_body");
                match self.exec_block(&finally_body, scope) {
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
                // 💡 ループ変数は終わったら外側の値へ戻す
                let previous = scope_get(scope, &name);
                let previous_value = if value_name.is_empty() {
                    None
                } else {
                    scope_get(scope, &value_name)
                };
                let mut result: VmResult<()> = Ok(());
                for (key, value) in entries {
                    scope_set(scope, &name, key);
                    if !value_name.is_empty() {
                        scope_set(scope, &value_name, value);
                    }
                    match self.exec_block(&body, scope) {
                        Ok(()) => {}
                        Err(Flow::Break) => break,
                        Err(Flow::Continue) => continue,
                        Err(flow) => {
                            result = Err(flow);
                            break;
                        }
                    }
                }
                match previous {
                    Some(value) => scope_set(scope, &name, value),
                    None => scope.retain(|(key, _)| key != &name),
                }
                if !value_name.is_empty() {
                    match previous_value {
                        Some(value) => {
                            scope_set(scope, &value_name, value)
                        }
                        None => {
                            scope.retain(|(key, _)| key != &value_name)
                        }
                    }
                }
                result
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
                    match self.exec_block(&body, scope) {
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
                if target.is_object() {
                    // 💡 実フィールド（voice.queue_count・attachment.size等）を
                    // 💡 優先し、無いときだけ要素数や *_count を件数として補う
                    if let Some(value) = target.get(&name) {
                        return Ok(value);
                    }
                    if name == "length" || name == "count" || name == "size" {
                        return Ok(Value::Num(
                            target.entries().len() as f64,
                        ));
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
                let decl = self.history_decl(&history_name)?;
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let guild_id =
                    Self::context_id(&context, &["guild"]);
                let member_id = if matches!(args[1], Value::Null) {
                    String::new()
                } else if args[1].is_object() {
                    let id = to_text(&field(&args[1], "id"));
                    if id.is_empty() {
                        return fail(
                            "append_record の対象メンバーが                             ありません。"
                                .to_string(),
                        );
                    }
                    id
                } else {
                    to_text(&args[1])
                };
                let data = &args[2];
                if !data.is_object() {
                    return fail(
                        "append_record の3番目はレコードに                         してください（例: {game: \"dice\"}）。"
                            .to_string(),
                    );
                }
                for reserved in
                    ["id", "guild_id", "member_id", "created_at"]
                {
                    if data.get(reserved).is_some() {
                        return fail(
                            "履歴レコードに id、guild_id、member_id、                             created_at は書けません。                             自動で付きます。"
                                .to_string(),
                        );
                    }
                }
                let encoded = to_json(data).map_err(|_| {
                    flow_error(
                        "履歴レコードには文字列・数値・真偽値・                         リスト・レコードだけ入れられます。"
                            .to_string(),
                    )
                })?;
                if encoded.chars().count() > 8000 {
                    return fail(
                        "履歴レコードは8000文字以内にしてください。"
                            .to_string(),
                    );
                }
                self.history_append(
                    &decl, &guild_id, &member_id, data,
                )
            }
            "recent_records" | "count_records"
                if !args.is_empty() =>
            {
                let history_name = to_text(&args[0]);
                let decl = self.history_decl(&history_name)?;
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let guild_id =
                    Self::context_id(&context, &["guild"]);
                let member = if name == "count_records"
                    && args.len() == 2
                {
                    Some(args[1].clone())
                } else if args.len() > 2 {
                    Some(args[2].clone())
                } else {
                    None
                };
                let member_id: Option<String> = match &member {
                    Some(value)
                        if !matches!(value, Value::Null) =>
                    {
                        if value.is_object() {
                            let id =
                                to_text(&field(value, "id"));
                            if id.is_empty() {
                                return fail(format!(
                                    "{} の対象メンバーが                                     ありません。",
                                    name
                                ));
                            }
                            Some(id)
                        } else {
                            Some(to_text(value))
                        }
                    }
                    _ => None,
                };
                if name == "count_records" {
                    let count = self.history_count(
                        &decl,
                        &guild_id,
                        member_id.as_deref(),
                    )?;
                    return Ok(Value::Num(count as f64));
                }
                let limit = if args.len() > 1 {
                    match args[1].as_num() {
                        Some(number)
                            if number.fract() == 0.0
                                && (1.0..=1000.0)
                                    .contains(&number) =>
                        {
                            number as i64
                        }
                        _ => {
                            return fail(
                                "recent_records の件数は1〜1000に                                 してください。"
                                    .to_string(),
                            );
                        }
                    }
                } else {
                    20
                };
                let records = self.history_list(
                    &decl,
                    &guild_id,
                    member_id.as_deref(),
                    limit,
                )?;
                Ok(Value::list(records))
            }
            "reminder_count" if args.is_empty() => {
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let records =
                    self.list_reminder_records(&context, usize::MAX)?;
                Ok(Value::Num(records.len() as f64))
            }
            "schedule_reminder" if args.len() >= 2 => {
                let reminder_name = to_text(&args[0]);
                let decl = self.reminder_decl(&reminder_name)?;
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
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let record = self.schedule_reminder_record(
                    &reminder_name,
                    &params,
                    args[1].as_num(),
                    None,
                    &context,
                )?;
                Ok(Value::Str(str_field(&record, "id")))
            }
            "cancel_reminder" if args.len() == 1 => {
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let changed = self.cancel_reminder_record(
                    &to_text(&args[0]).trim().to_string(),
                    &context,
                )?;
                Ok(Value::Bool(changed))
            }
            "list_reminders" if args.len() <= 1 => {
                let context = scope_get(scope, "__context__")
                    .unwrap_or_else(Value::empty_object);
                let limit = if args.is_empty() {
                    20
                } else {
                    match args[0].as_num() {
                        Some(number)
                            if number.fract() == 0.0
                                && (1.0..=100.0).contains(&number) =>
                        {
                            number as usize
                        }
                        _ => {
                            return fail(
                                "list_reminders の件数は1〜100に                                 してください。"
                                    .to_string(),
                            );
                        }
                    }
                };
                let records =
                    self.list_reminder_records(&context, limit)?;
                Ok(Value::list(records))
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
                    "remove_prefix", "remove_suffix", "matches",
                    "count_text", "replace", "split", "substring",
                    "slice_text", "repeat_text", "pad_left",
                    "pad_right", "truncate_text", "parse_number",
                    "to_number", "to_text", "to_string",
                    "format_number", "replace_dict",
                    "apply_dictionary",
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
    // 💡 メディア生成・加工と外部コマンド。実接続はホスト境界が担い、
    // 💡 dry-runでは決定的な記述子・未実行エラーになる
    "make_image", "process_image", "overlay_image", "frame_image",
    "make_quote_image", "image_info", "run_external",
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

// 🧪 絵文字引数を偽Discordのキー文字列にする
fn fake_emoji_key(value: &Value) -> String {
    if value.is_object() {
        let mention = str_field(value, "mention");
        if !mention.is_empty() {
            return mention;
        }
        return str_field(value, "name");
    }
    to_text(value)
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
const VOICE_ACTIONS: [&str; 11] = [
    "join_voice", "leave_voice", "play", "speak",
    "pause_playback", "resume_playback", "stop_playback",
    "start_recording", "stop_recording",
    "start_video", "stop_video",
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
        ("streaming".to_string(), Value::Bool(false)),
        ("stream".to_string(), Value::Str(String::new())),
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
        "start_video" => {
            status.set("streaming", Value::Bool(true));
            status.set(
                "stream",
                Value::Str(to_text(
                    args.first().unwrap_or(&Value::Null),
                )),
            );
        }
        "stop_video" => {
            status.set("streaming", Value::Bool(false));
            status.set("stream", Value::Str(String::new()));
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

// 💡 動画ファイルの相対パスを検査する（playと同じ安全側の決め）
fn check_video_path(text: &str, line: usize) -> VmResult<String> {
    let path = text.trim().to_string();
    if path.contains("://")
        || path.starts_with("http:")
        || path.starts_with("https:")
    {
        return fail_at(
            "start_video ではURLを配信できません。\
             Botフォルダへ置いた動画ファイルの\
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
            "start_video のパスはBotフォルダ内の相対パスに\
             してください（例: video/clip.mp4）。"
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
        ".mp4" | ".mov" | ".webm" | ".mkv"
    ) {
        return fail_at(
            "start_video できるのは mp4、mov、webm、mkv \
             ファイルです。"
                .to_string(),
            Some(line),
        );
    }
    Ok(path)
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
        "start_video" => &["loop"],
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
        "start_video" => {
            let path = check_video_path(&to_text(&arg0), line)?;
            let loop_flag = opt("loop")
                .map(|value| value.truthy())
                .unwrap_or(false);
            Ok(vec![(
                voice_record(
                    name,
                    guild_id,
                    Value::Null,
                    vec![Value::Str(path)],
                    Value::object(vec![(
                        "loop".to_string(),
                        Value::Bool(loop_flag),
                    )]),
                ),
                Value::Null,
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
    // 💡 文字起こしは最長録音でも終わるまで待つ
    let long_running = payload
        .map(|value| {
            matches!(
                str_field(value, "name").as_str(),
                "transcribe_file" | "stop_recording"
            )
        })
        .unwrap_or(false);
    let timeout = Some(std::time::Duration::from_secs(
        if long_running { 660 } else { 120 },
    ));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let request = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\n\
         Authorization: Bearer {}\r\n\
         User-Agent: SabaLang/0.40.0\r\n\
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

// 📌 メディア生成・加工（make_image / process_image 等）
// 💡 dry-run / テストは決定的な記述子、実接続はホスト境界が担う
// 💡 （Python版ir_vm._media_builtin・Go版media.goと同じ寸法計算）

// 💡 メディア組み込みかどうか
fn is_media_builtin(name: &str) -> bool {
    matches!(
        name,
        "make_image"
            | "process_image"
            | "overlay_image"
            | "frame_image"
            | "make_quote_image"
            | "image_info"
    )
}

// 💡 オプション引数を取り出す
fn media_options(args: &[Value], index: usize) -> Value {
    match args.get(index) {
        Some(value) if value.is_object() => value.clone(),
        _ => Value::empty_object(),
    }
}

// 💡 値を整数として読む（JSのNumber()相当から切り捨てる）
fn media_int(value: &Value) -> i64 {
    let number = js_number(value);
    if number.is_finite() {
        number.trunc() as i64
    } else {
        0
    }
}

// 💡 対象の寸法（記述子の width / height、無ければ合成PNGの64x64）
fn media_source_dims(source: &Value) -> (i64, i64) {
    if source.is_object() {
        let width = media_int(&field(source, "width"));
        let height = media_int(&field(source, "height"));
        if width > 0 && height > 0 {
            return (width, height);
        }
        let mut label = str_field(source, "filename");
        if label.is_empty() {
            label = str_field(source, "path");
        }
        if label.to_lowercase().ends_with(".png") {
            return (64, 64);
        }
        return (0, 0);
    }
    if to_text(source).to_lowercase().ends_with(".png") {
        return (64, 64);
    }
    (0, 0)
}

// 💡 Python round と同じ偶数丸め
fn media_round(value: f64) -> i64 {
    value.round_ties_even() as i64
}

// 💡 ファイル記述子を作る（Python版 ir_vm._media_builtin と同じ形）
fn media_file_descriptor(
    path: &str,
    width: i64,
    height: i64,
    options: &Value,
) -> Value {
    let normalized = path.replace('\\', "/");
    let mut filename = normalized
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|part| !part.is_empty())
        .unwrap_or("file")
        .to_string();
    let spoiler =
        matches!(field(options, "spoiler"), Value::Bool(true));
    if spoiler && !filename.starts_with("SPOILER_") {
        filename = format!("SPOILER_{}", filename);
    }
    let extension = match filename.rfind('.') {
        Some(pos) => filename[pos + 1..].to_lowercase(),
        None => String::new(),
    };
    let content_type = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        _ => "application/octet-stream",
    };
    Value::object(vec![
        ("id".to_string(), Value::Str("dry-run-attachment".to_string())),
        ("name".to_string(), Value::Str(filename.clone())),
        ("filename".to_string(), Value::Str(filename)),
        ("url".to_string(), Value::Str(path.to_string())),
        ("size".to_string(), Value::Num(0.0)),
        ("spoiler".to_string(), Value::Bool(spoiler)),
        ("path".to_string(), Value::Str(path.to_string())),
        ("width".to_string(), Value::Num(width as f64)),
        ("height".to_string(), Value::Num(height as f64)),
        (
            "content_type".to_string(),
            Value::Str(content_type.to_string()),
        ),
    ])
}

// 💡 額縁の総寸法（media.frame_image_bytes の寸法計算と同じ）
fn frame_dims(
    inner_w: i64,
    inner_h: i64,
    options: &Value,
) -> VmResult<(i64, i64)> {
    let mut style = str_field(options, "style").to_lowercase();
    if style.is_empty() {
        style = "gold".to_string();
    }
    if !matches!(
        style.as_str(),
        "gold" | "wood" | "black" | "white" | "silver" | "金"
            | "木" | "黒" | "白" | "銀"
    ) {
        return fail(
            "frame_image の style は gold（金）、wood（木）、\
             black（黒）、white（白）、silver（銀）の\
             どれかです。"
                .to_string(),
        );
    }
    let (mut inner_w, mut inner_h) = (inner_w, inner_h);
    let target_w = media_int(&field(options, "width"));
    if target_w > 0 && inner_w > 0 && target_w != inner_w {
        inner_h = media_round(
            inner_h as f64 * target_w as f64 / inner_w as f64,
        )
        .max(1);
        inner_w = target_w;
    }
    let mut frame_w = media_int(&field(options, "frame_width"));
    if frame_w == 0 {
        frame_w = media_round(inner_w as f64 * 0.062).clamp(20, 76);
    }
    let mat = media_round(frame_w as f64 * 0.55).max(10);
    let scale = (inner_w as f64 / 800.0).max(0.5);
    let plate_lines = ["title", "author"]
        .iter()
        .filter(|key| !str_field(options, key).is_empty())
        .count();
    let mut bottom_w = frame_w;
    if plate_lines > 0 {
        let plate = if plate_lines > 1 { 64.0 } else { 52.0 };
        bottom_w = bottom_w.max(media_round(plate * scale));
    }
    // 💡 shadowは明示的にfalseのときだけ影なし（Go版と同じ）
    let pad = if matches!(field(options, "shadow"), Value::Bool(false))
    {
        0
    } else {
        media_round(frame_w as f64 * 0.95)
    };
    let total_w = pad * 2 + frame_w * 2 + mat * 2 + inner_w;
    let total_h = pad * 2 + frame_w + bottom_w + mat * 2 + inner_h;
    Ok((total_w, total_h))
}

// 💡 dry-run / テストの決定的な記述子
fn media_descriptor(name: &str, args: &[Value]) -> VmResult<Value> {
    match name {
        "make_image" => {
            let Some(dest) = args.first() else {
                return fail(
                    "make_image には出力先のパスが必要です。"
                        .to_string(),
                );
            };
            let options = media_options(args, 1);
            let mut width = media_int(&field(&options, "width"));
            if width == 0 {
                width = 800;
            }
            let mut height = media_int(&field(&options, "height"));
            if height == 0 {
                height = 450;
            }
            if !(16..=4000).contains(&width)
                || !(16..=4000).contains(&height)
            {
                return fail(
                    "画像の幅と高さは16〜4000にしてください。"
                        .to_string(),
                );
            }
            Ok(media_file_descriptor(
                &to_text(dest),
                width,
                height,
                &options,
            ))
        }
        "image_info" => {
            let source = args.first().cloned().unwrap_or(Value::Null);
            let (width, height) = media_source_dims(&source);
            let label = if source.is_object() {
                let filename = str_field(&source, "filename");
                if filename.is_empty() {
                    str_field(&source, "path")
                } else {
                    filename
                }
            } else {
                to_text(&source)
            };
            let record = media_file_descriptor(
                &label,
                width,
                height,
                &Value::empty_object(),
            );
            let filename = str_field(&record, "filename");
            let extension = match filename.rfind('.') {
                Some(pos) => filename[pos + 1..].to_lowercase(),
                None => String::new(),
            };
            Ok(Value::object(vec![
                ("filename".to_string(), Value::Str(filename)),
                (
                    "extension".to_string(),
                    Value::Str(extension.clone()),
                ),
                ("format".to_string(), Value::Str(extension)),
                ("size".to_string(), Value::Num(0.0)),
                ("width".to_string(), Value::Num(width as f64)),
                ("height".to_string(), Value::Num(height as f64)),
                (
                    "content_type".to_string(),
                    field(&record, "content_type"),
                ),
            ]))
        }
        "process_image" => {
            if args.len() < 2 {
                return fail(
                    "process_image には対象と出力先が必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 2);
            let (mut width, mut height) =
                media_source_dims(&args[0]);
            let crop_w = media_int(&field(&options, "crop_width"));
            let crop_h = media_int(&field(&options, "crop_height"));
            if crop_w > 0 || crop_h > 0 {
                if crop_w > 0 {
                    width = crop_w;
                } else {
                    width -= media_int(&field(&options, "crop_x"));
                }
                if crop_h > 0 {
                    height = crop_h;
                } else {
                    height -= media_int(&field(&options, "crop_y"));
                }
            }
            let rotate =
                media_int(&field(&options, "rotate")).rem_euclid(360);
            if rotate == 90 || rotate == 270 {
                std::mem::swap(&mut width, &mut height);
            }
            let mut target_w = media_int(&field(&options, "width"));
            let mut target_h =
                media_int(&field(&options, "height"));
            if target_w > 0 || target_h > 0 {
                if target_w == 0 {
                    target_w = if height > 0 {
                        media_round(
                            width as f64 * target_h as f64
                                / height as f64,
                        )
                        .max(1)
                    } else {
                        1
                    };
                }
                if target_h == 0 {
                    target_h = if width > 0 {
                        media_round(
                            height as f64 * target_w as f64
                                / width as f64,
                        )
                        .max(1)
                    } else {
                        1
                    };
                }
                width = target_w;
                height = target_h;
            }
            Ok(media_file_descriptor(
                &to_text(&args[1]),
                width,
                height,
                &options,
            ))
        }
        "overlay_image" => {
            if args.len() < 3 {
                return fail(
                    "overlay_image には対象・重ね画像・出力先が\
                     必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 3);
            let (width, height) = media_source_dims(&args[0]);
            Ok(media_file_descriptor(
                &to_text(&args[2]),
                width,
                height,
                &options,
            ))
        }
        "frame_image" => {
            if args.len() < 2 {
                return fail(
                    "frame_image には対象と出力先が必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 2);
            let (inner_w, inner_h) = media_source_dims(&args[0]);
            let (total_w, total_h) =
                frame_dims(inner_w, inner_h, &options)?;
            Ok(media_file_descriptor(
                &to_text(&args[1]),
                total_w,
                total_h,
                &options,
            ))
        }
        "make_quote_image" => {
            if args.len() < 2 {
                return fail(
                    "make_quote_image にはアバターと出力先が\
                     必要です。"
                        .to_string(),
                );
            }
            let options = media_options(args, 2);
            if str_field(&options, "text").trim().is_empty() {
                return fail(
                    "make_quote_image には text が必要です。"
                        .to_string(),
                );
            }
            Ok(media_file_descriptor(
                &to_text(&args[1]),
                1200,
                675,
                &options,
            ))
        }
        _ => fail(format!("{} に対応していません。", name)),
    }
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
            ("channel_id".to_string(), channel_id.clone()),
            ("embeds".to_string(), embeds),
            ("attachments".to_string(), attachments),
        ]);
        if self.test_fake {
            // 🧪 偽Discordの履歴へ載せる形にそろえる（fake.py
            // 🧪 _sent_message。ephemeralは履歴へ入れない）
            if matches!(channel_id, Value::Null) {
                record.set(
                    "channel_id",
                    Value::Str(self.fake_channel_id.clone()),
                );
            }
            record.set("author", self.fake_bot.clone());
            record.set("deleted", Value::Bool(false));
            record.set("reactions", Value::list(Vec::new()));
            record.set("reaction_count", Value::Num(0.0));
            record.set(
                "layout",
                action.get("layout").unwrap_or(Value::Null),
            );
            let poll = match action.get("poll") {
                Some(raw_poll) if raw_poll.is_object() => {
                    let mut answers: Vec<Value> = Vec::new();
                    for (index, answer) in
                        list_field(&raw_poll, "answers")
                            .iter()
                            .enumerate()
                    {
                        answers.push(Value::object(vec![
                            (
                                "text".to_string(),
                                field(answer, "text"),
                            ),
                            (
                                "emoji".to_string(),
                                field(answer, "emoji"),
                            ),
                            ("votes".to_string(), Value::Num(0.0)),
                            (
                                "id".to_string(),
                                Value::Num((index + 1) as f64),
                            ),
                        ]));
                    }
                    let mut duration = field(
                        &raw_poll,
                        "duration_hours",
                    )
                    .as_num()
                    .unwrap_or(0.0);
                    if duration == 0.0 {
                        duration = 24.0;
                    }
                    let answer_count = answers.len() as f64;
                    Value::object(vec![
                        (
                            "question".to_string(),
                            field(&raw_poll, "question"),
                        ),
                        (
                            "answers".to_string(),
                            Value::list(answers),
                        ),
                        (
                            "multiple".to_string(),
                            Value::Bool(bool_field(
                                &raw_poll, "multiple",
                            )),
                        ),
                        (
                            "duration_hours".to_string(),
                            Value::Num(duration),
                        ),
                        (
                            "expires_at".to_string(),
                            Value::Str(String::new()),
                        ),
                        (
                            "finalized".to_string(),
                            Value::Bool(false),
                        ),
                        (
                            "total_votes".to_string(),
                            Value::Num(0.0),
                        ),
                        (
                            "answer_count".to_string(),
                            Value::Num(answer_count),
                        ),
                        (
                            "victor".to_string(),
                            Value::Str(String::new()),
                        ),
                    ])
                }
                _ => Value::Null,
            };
            record.set("poll", poll);
            if str_field(&action, "kind") != "update"
                && !bool_field(&action, "ephemeral")
            {
                self.fake_history.push(record.clone());
            }
        }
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
        if self.test_fake {
            self.apply_fake_action(&name, &args, &options);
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

    // 🧪 saba test の偽状態へ操作文を反映する（fake.py と同じ範囲）
    fn apply_fake_action(
        &mut self,
        name: &str,
        args: &[Value],
        options: &Value,
    ) {
        let target = |index: usize| -> Option<Value> {
            match args.get(index) {
                Some(value) if value.is_object() => {
                    Some(value.clone())
                }
                _ => None,
            }
        };
        match name {
            "add_reaction" | "remove_reaction"
            | "clear_reaction" => {
                let Some(message) = target(0) else {
                    return;
                };
                if args.len() < 2 {
                    return;
                }
                let emoji = fake_emoji_key(&args[1]);
                let users = match message.get("reaction_users") {
                    Some(value) if value.is_object() => value,
                    _ => {
                        let value = Value::empty_object();
                        message.set("reaction_users", value.clone());
                        value
                    }
                };
                let mut reactions =
                    list_field(&message, "reactions");
                let bot_id = str_field(&self.fake_bot, "id");
                if name == "add_reaction" {
                    if !reactions
                        .iter()
                        .any(|item| to_text(item) == emoji)
                    {
                        reactions
                            .push(Value::Str(emoji.clone()));
                    }
                    let mut rows =
                        list_field(&users, &emoji);
                    let present = rows.iter().any(|user| {
                        user.is_object()
                            && str_field(user, "id") == bot_id
                    });
                    if !present {
                        rows.push(self.fake_bot.clone());
                    }
                    users.set(&emoji, Value::list(rows));
                } else {
                    // 🧪 remove / clear はBot分を取り除く
                    let kept: Vec<Value> =
                        list_field(&users, &emoji)
                            .into_iter()
                            .filter(|user| {
                                !user.is_object()
                                    || str_field(user, "id")
                                        != bot_id
                            })
                            .collect();
                    if kept.is_empty() {
                        reactions.retain(|item| {
                            to_text(item) != emoji
                        });
                    }
                    users.set(&emoji, Value::list(kept));
                }
                message.set(
                    "reactions",
                    Value::list(reactions),
                );
                let total: usize = users
                    .entries()
                    .iter()
                    .map(|(_, rows)| rows.items().len())
                    .sum();
                message.set(
                    "reaction_count",
                    Value::Num(total as f64),
                );
            }
            "clear_reactions" => {
                if let Some(message) = target(0) {
                    message.set(
                        "reactions",
                        Value::list(Vec::new()),
                    );
                    message.set(
                        "reaction_users",
                        Value::empty_object(),
                    );
                    message.set(
                        "reaction_count",
                        Value::Num(0.0),
                    );
                }
            }
            "end_poll" => {
                if let Some(message) = target(0) {
                    let poll = field(&message, "poll");
                    if poll.is_object() {
                        poll.set("finalized", Value::Bool(true));
                    }
                }
            }
            "edit_channel_overwrite" => {
                let Some(channel) = target(0) else {
                    return;
                };
                if args.len() < 2 {
                    return;
                }
                let subject = &args[1];
                let (target_id, target_name) =
                    if subject.is_object() {
                        (
                            str_field(subject, "id"),
                            str_field(subject, "name"),
                        )
                    } else {
                        (String::new(), String::new())
                    };
                let mut overwrites =
                    list_field(&channel, "overwrites");
                let entry = match overwrites.iter().find(|item| {
                    item.is_object()
                        && str_field(item, "target_id")
                            == target_id
                }) {
                    Some(entry) => entry.clone(),
                    None => {
                        let entry = Value::object(vec![
                            (
                                "id".to_string(),
                                Value::Str(target_id.clone()),
                            ),
                            (
                                "target_id".to_string(),
                                Value::Str(target_id.clone()),
                            ),
                            (
                                "target_name".to_string(),
                                Value::Str(target_name),
                            ),
                            (
                                "allow".to_string(),
                                Value::list(Vec::new()),
                            ),
                            (
                                "deny".to_string(),
                                Value::list(Vec::new()),
                            ),
                        ]);
                        overwrites.push(entry.clone());
                        entry
                    }
                };
                let mut allow: Vec<String> =
                    list_field(&entry, "allow")
                        .iter()
                        .map(to_text)
                        .collect();
                let mut deny: Vec<String> =
                    list_field(&entry, "deny")
                        .iter()
                        .map(to_text)
                        .collect();
                for item in list_field(options, "allow") {
                    let text = to_text(&item);
                    if !allow.contains(&text) {
                        allow.push(text.clone());
                    }
                    deny.retain(|name| name != &text);
                }
                for item in list_field(options, "deny") {
                    let text = to_text(&item);
                    if !deny.contains(&text) {
                        deny.push(text.clone());
                    }
                    allow.retain(|name| name != &text);
                }
                for item in list_field(options, "neutral") {
                    let text = to_text(&item);
                    allow.retain(|name| name != &text);
                    deny.retain(|name| name != &text);
                }
                allow.sort();
                deny.sort();
                entry.set(
                    "allow",
                    Value::list(
                        allow
                            .into_iter()
                            .map(Value::Str)
                            .collect(),
                    ),
                );
                entry.set(
                    "deny",
                    Value::list(
                        deny.into_iter()
                            .map(Value::Str)
                            .collect(),
                    ),
                );
                channel.set(
                    "overwrites",
                    Value::list(overwrites),
                );
            }
            "sync_channel_permissions" => {
                let Some(channel) = target(0) else {
                    return;
                };
                let mut category = field(&channel, "category");
                if !category.is_object() {
                    category = field(&channel, "parent");
                }
                if category.is_object() {
                    channel.set(
                        "overwrites",
                        field(&category, "overwrites")
                            .deep_clone(),
                    );
                }
            }
            "edit_forum_tag" | "edit_channel" | "edit_role" => {
                if let Some(record) = target(0) {
                    for (key, value) in options.entries() {
                        if key != "reason" {
                            record.set(&key, value);
                        }
                    }
                }
            }
            "set_thread_tags" | "add_thread_tags"
            | "remove_thread_tags" => {
                let Some(thread) = target(0) else {
                    return;
                };
                if args.len() < 2 {
                    return;
                }
                let mut names: Vec<Value> =
                    if name == "set_thread_tags" {
                        Vec::new()
                    } else {
                        list_field(&thread, "tag_names")
                    };
                for item in args[1].items() {
                    let tag_name = if item.is_object() {
                        str_field(&item, "name")
                    } else {
                        to_text(&item)
                    };
                    if name == "remove_thread_tags" {
                        names.retain(|existing| {
                            to_text(existing) != tag_name
                        });
                        continue;
                    }
                    if !names.iter().any(|existing| {
                        to_text(existing) == tag_name
                    }) {
                        names.push(Value::Str(tag_name));
                    }
                }
                thread.set(
                    "tag_names",
                    Value::list(names.clone()),
                );
                thread.set(
                    "applied_tags",
                    Value::list(names),
                );
            }
            _ => {}
        }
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

    // 💡 env上書き状態を都度読む（無ければ空状態）
    // 💡 他プロセスの変更を再起動なしで見るため、写しは使わない
    fn env_state(&self, name: &str) -> VmResult<Value> {
        if !self
            .bot_string_list("env_override")
            .iter()
            .any(|allowed| allowed == name)
        {
            return Ok(normalize_env_state(&Value::Null));
        }
        if let Some(path) = self.sqlite_path_for(true) {
            let row =
                sqlite_get_row(&path, "env_override", name, "state")?;
            return Ok(match row {
                Some(value) => normalize_env_state(&value),
                None => normalize_env_state(&Value::Null),
            });
        }
        if let Some(path) = self.json_path_for(true) {
            let data = load_json_store(&path).map_err(flow_error)?;
            let overrides = field(&data, "__env_override__");
            return Ok(normalize_env_state(&field(&overrides, name)));
        }
        let overrides = field(&self.shared_data, "__env_override__");
        Ok(normalize_env_state(&field(&overrides, name)))
    }

    // 💡 env上書きの変更を現在の状態へ適用する
    fn apply_env_mutation(
        &self,
        name: &str,
        args: &[Value],
        state: &Value,
    ) -> VmResult<Value> {
        let mut state = normalize_env_state(state);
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
        Ok(normalize_env_state(&state))
    }

    // 💡 env上書き状態を原子的に書き換える
    // 💡 （Python版mutate_env_override相当。読み取り・変更・保存を
    // 💡 即時取引の中で行い、同時変更で上書きが消えない）
    fn mutate_env_state(
        &mut self,
        env_name: &str,
        name: &str,
        args: &[Value],
    ) -> VmResult<()> {
        if !self
            .bot_string_list("env_override")
            .iter()
            .any(|allowed| allowed == env_name)
        {
            return fail(format!(
                "環境変数 {} は上書きが許可されていません。",
                env_name
            ));
        }
        if self.host.is_some() && self.shared_store_path.is_none() {
            return fail(
                "環境変数の上書きには SABA_SHARED_STORE_PATH の\
                 指定が必要です。"
                    .to_string(),
            );
        }
        if let Some(path) = self.sqlite_path_for(true) {
            return self.mutate_env_state_sqlite(
                &path, env_name, name, args,
            );
        }
        if let Some(path) = self.json_path_for(true) {
            // 💡 JSONは読み直して対象だけ差し替える
            let data = load_json_store(&path).map_err(flow_error)?;
            let overrides = match data.get("__env_override__") {
                Some(value) if value.is_object() => value,
                _ => {
                    let value = Value::empty_object();
                    data.set("__env_override__", value.clone());
                    value
                }
            };
            let current =
                normalize_env_state(&field(&overrides, env_name));
            let updated =
                self.apply_env_mutation(name, args, &current)?;
            overrides.set(env_name, updated.clone());
            save_json_store(&path, &data)?;
            self.shared_data.set("__env_override__", overrides);
            return Ok(());
        }
        let current = self.env_state(env_name)?;
        let updated = self.apply_env_mutation(name, args, &current)?;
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
        overrides.set(env_name, updated);
        Ok(())
    }

    // 💡 env上書きのSQLite原子更新
    #[cfg(any(unix, windows))]
    fn mutate_env_state_sqlite(
        &self,
        path: &Path,
        env_name: &str,
        name: &str,
        args: &[Value],
    ) -> VmResult<()> {
        let conn = sqlite_conn(path)?;
        conn.exec("BEGIN IMMEDIATE")?;
        let inner = (|| -> VmResult<()> {
            let rows = conn.query(
                "SELECT value FROM sabalang_store \
                 WHERE scope=? AND scope_id=? AND field=?",
                &[
                    SqlParam::Text("env_override".to_string()),
                    SqlParam::Text(env_name.to_string()),
                    SqlParam::Text("state".to_string()),
                ],
            )?;
            let current = match rows.first() {
                Some(row) => match &row[0] {
                    Some(raw) => normalize_env_state(
                        &JsonParser::parse(raw).map_err(|_| {
                            flow_error(format!(
                                "環境変数 {} の上書き状態が\
                                 壊れています。共有storeの内容を\
                                 確認してください\
                                 （値は表示しません）。",
                                env_name
                            ))
                        })?,
                    ),
                    None => normalize_env_state(&Value::Null),
                },
                None => normalize_env_state(&Value::Null),
            };
            let updated =
                self.apply_env_mutation(name, args, &current)?;
            conn.execute(
                "INSERT INTO sabalang_store \
                 (scope, scope_id, field, value) \
                 VALUES (?, ?, ?, ?) \
                 ON CONFLICT(scope, scope_id, field) \
                 DO UPDATE SET value=excluded.value, \
                 updated_at=CURRENT_TIMESTAMP",
                &[
                    SqlParam::Text("env_override".to_string()),
                    SqlParam::Text(env_name.to_string()),
                    SqlParam::Text("state".to_string()),
                    SqlParam::Text(
                        to_json(&updated).map_err(flow_error)?,
                    ),
                ],
            )?;
            Ok(())
        })();
        match inner {
            Ok(()) => conn.exec("COMMIT"),
            Err(flow) => {
                let _ = conn.exec("ROLLBACK");
                Err(flow)
            }
        }
    }

    // 💡 SQLiteが使えない環境ではSQLite上書きを使えない旨を明示する
    #[cfg(not(any(unix, windows)))]
    fn mutate_env_state_sqlite(
        &self,
        _path: &Path,
        _env_name: &str,
        _name: &str,
        _args: &[Value],
    ) -> VmResult<()> {
        fail(
            "SQLite storeはこのビルドでは使えません。JSON保存先を\
             使ってください。（黙ってJSONへは切り替えません）"
                .to_string(),
        )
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
                let state = self.env_state(&env_name)?;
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
                let state = self.env_state(&env_name)?;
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
        self.mutate_env_state(&env_name, name, args)?;
        Ok(Value::Null)
    }

    // 💡 session入れ物を読む（JSON・メモリ保存時の実体）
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

    // 💡 session記録の形へそろえる（旧Rust版の生値も読める）
    // 💡 Python版と同じ {value, expires_at, updated_at}
    fn session_record_of(raw: &Value) -> Value {
        if raw.is_object()
            && raw.get("value").is_some()
            && (raw.get("expires_at").is_some()
                || raw.get("updated_at").is_some())
        {
            return raw.deep_clone();
        }
        Value::object(vec![
            ("value".to_string(), raw.deep_clone()),
            ("expires_at".to_string(), Value::Null),
            ("updated_at".to_string(), Value::Num(0.0)),
        ])
    }

    // 💡 session全件を都度読む
    fn session_entries(&self) -> VmResult<Vec<(String, Value)>> {
        if let Some(path) = self.sqlite_path_for(false) {
            let rows = sqlite_entries(&path, "__session", "state")?;
            return Ok(rows
                .into_iter()
                .map(|(key, value)| {
                    (key, Self::session_record_of(&value))
                })
                .collect());
        }
        if let Some(path) = self.json_path_for(false) {
            let data = load_json_store(&path).map_err(flow_error)?;
            let map = field(&data, "__sessions__");
            return Ok(map
                .entries()
                .into_iter()
                .map(|(key, value)| {
                    (key, Self::session_record_of(&value))
                })
                .collect());
        }
        Ok(self
            .sessions()
            .entries()
            .into_iter()
            .map(|(key, value)| {
                (key, Self::session_record_of(&value))
            })
            .collect())
    }

    // 💡 session1件を都度書く（Noneは削除）
    fn session_write(
        &self,
        key: &str,
        record: Option<&Value>,
    ) -> VmResult<()> {
        if let Some(path) = self.sqlite_path_for(false) {
            return match record {
                Some(record) => sqlite_set_row(
                    &path, "__session", key, "state", record,
                ),
                None => {
                    sqlite_delete_row(&path, "__session", key, "state")
                }
            };
        }
        if let Some(path) = self.json_path_for(false) {
            let data = load_json_store(&path).map_err(flow_error)?;
            let map = match data.get("__sessions__") {
                Some(value) if value.is_object() => value,
                _ => {
                    let value = Value::empty_object();
                    data.set("__sessions__", value.clone());
                    value
                }
            };
            match record {
                Some(record) => {
                    map.set(key, record.deep_clone())
                }
                None => {
                    map.remove(key);
                }
            }
            save_json_store(&path, &data)?;
            self.store_data.set("__sessions__", map);
            return Ok(());
        }
        match record {
            Some(record) => {
                self.sessions().set(key, record.deep_clone())
            }
            None => {
                self.sessions().remove(key);
            }
        }
        Ok(())
    }

    // 💡 期限切れsessionを落とす（Python版_session_prune相当）
    fn session_prune(&self) -> VmResult<Vec<(String, Value)>> {
        let now = self.store_now();
        let entries = self.session_entries()?;
        let mut kept: Vec<(String, Value)> = Vec::new();
        for (key, record) in entries {
            let expires = field(&record, "expires_at").as_num();
            if let Some(expires) = expires {
                if expires <= now {
                    self.session_write(&key, None)?;
                    continue;
                }
            }
            kept.push((key, record));
        }
        Ok(kept)
    }

    // 💡 sessionキーを検査する（Python版と同じ条件）
    fn session_key(
        &self,
        name: &str,
        args: &[Value],
    ) -> VmResult<String> {
        let key = args
            .first()
            .map(|value| to_text(value).trim().to_string())
            .unwrap_or_default();
        if key.is_empty()
            || key.chars().count() > 200
            || key.contains('\0')
        {
            return fail(format!(
                "{} のキーは1〜200文字にしてください\
                 （例: \"panel:\" + sent.id）。",
                name
            ));
        }
        Ok(key)
    }

    // 📌 session組み込み（再起動後も残る。Python版互換）
    fn session_builtin(
        &mut self,
        name: &str,
        args: &[Value],
    ) -> VmResult<Value> {
        match name {
            "session_set" => {
                if args.len() < 2 {
                    return fail(
                        "session_set にはキーと値が必要です。"
                            .to_string(),
                    );
                }
                let key = self.session_key(name, args)?;
                let value = args[1].deep_clone();
                // 💡 ttl_seconds（既定86400、0は期限なし、最大30日）
                let mut ttl: i64 = 86400;
                if let Some(options) = args.get(2) {
                    if !matches!(options, Value::Null) {
                        if !options.is_object() {
                            return fail(
                                "session_set のオプションはレコードに\
                                 してください。"
                                    .to_string(),
                            );
                        }
                        for (option_name, _) in options.entries() {
                            if option_name != "ttl_seconds" {
                                return fail(format!(
                                    "session_set に {} は書けません。\
                                     使えるのは ttl_seconds です。",
                                    option_name
                                ));
                            }
                        }
                        if let Some(raw) =
                            options.get("ttl_seconds")
                        {
                            match raw.as_num() {
                                Some(number)
                                    if number.fract() == 0.0
                                        && (0.0..=2592000.0)
                                            .contains(&number) =>
                                {
                                    ttl = number as i64;
                                }
                                _ => {
                                    return fail(
                                        "session_set の ttl_seconds は\
                                         0〜2592000（30日）の整数に\
                                         してください（0は期限なし、\
                                         既定は86400）。"
                                            .to_string(),
                                    );
                                }
                            }
                        }
                    }
                }
                let encoded = to_json(&value).map_err(|_| {
                    flow_error(
                        "session_set の値には文字列・数値・真偽値・\
                         none・リスト・辞書だけ入れられます。"
                            .to_string(),
                    )
                })?;
                if encoded.chars().count() > 16384 {
                    return fail(
                        "session_set の値は16384文字分以内に\
                         してください。"
                            .to_string(),
                    );
                }
                let entries = self.session_prune()?;
                if entries.len() >= 10000
                    && !entries.iter().any(|(saved, _)| saved == &key)
                {
                    return fail(
                        "セッションは10000件までです。\
                         session_delete で破棄してください。"
                            .to_string(),
                    );
                }
                let now = self.store_now();
                let record = Value::object(vec![
                    ("value".to_string(), value.clone()),
                    (
                        "expires_at".to_string(),
                        if ttl == 0 {
                            Value::Null
                        } else {
                            Value::Num(now + ttl as f64)
                        },
                    ),
                    ("updated_at".to_string(), Value::Num(now)),
                ]);
                self.session_write(&key, Some(&record))?;
                Ok(value)
            }
            "session_get" | "session_exists" | "session_delete" => {
                let key = self.session_key(name, args)?;
                let entries = self.session_prune()?;
                let record = entries
                    .iter()
                    .find(|(saved, _)| saved == &key)
                    .map(|(_, record)| record.clone());
                if name == "session_delete" {
                    let existed = record.is_some();
                    self.session_write(&key, None)?;
                    return Ok(Value::Bool(existed));
                }
                if name == "session_exists" {
                    return Ok(Value::Bool(record.is_some()));
                }
                match record {
                    Some(record) => {
                        Ok(field(&record, "value").deep_clone())
                    }
                    None => Ok(args
                        .get(1)
                        .map(|value| value.deep_clone())
                        .unwrap_or(Value::Null)),
                }
            }
            "session_keys" => {
                let prefix = args
                    .first()
                    .map(|value| to_text(value))
                    .unwrap_or_default();
                let entries = self.session_prune()?;
                let mut keys: Vec<String> = entries
                    .into_iter()
                    .map(|(key, _)| key)
                    .filter(|key| key.starts_with(&prefix))
                    .collect();
                keys.sort();
                keys.truncate(1000);
                Ok(Value::list(
                    keys.into_iter().map(Value::Str).collect(),
                ))
            }
            _ => fail(format!("{} は呼び出せません。", name)),
        }
    }

    // 💡 文脈からIDを読む（無ければ空文字）
    fn context_id(context: &Value, owners: &[&str]) -> String {
        for owner in owners {
            let id = field(&field(context, owner), "id");
            if !matches!(id, Value::Null) {
                let text = to_text(&id);
                if !text.is_empty() {
                    return text;
                }
            }
        }
        String::new()
    }

    // 💡 履歴宣言を探す
    fn history_decl(&self, name: &str) -> VmResult<Value> {
        self.section("histories")
            .into_iter()
            .find(|history| str_field(history, "name") == name)
            .ok_or_else(|| {
                flow_error(format!(
                    "履歴 {} が宣言されていません。",
                    name
                ))
            })
    }

    // 💡 履歴の保存先が共有側かどうか（未指定は明示エラー）
    fn history_shared(&self, decl: &Value) -> VmResult<bool> {
        let shared = bool_field(decl, "shared");
        if shared && self.host.is_some()
            && self.shared_store_path.is_none()
        {
            return fail(format!(
                "共有履歴 {} の保存先が指定されていません。\
                 環境変数 SABA_SHARED_STORE_PATH で、共有するBot\
                 全員に同じSQLiteファイルを指定してください。",
                str_field(decl, "name")
            ));
        }
        Ok(shared)
    }

    // 💡 旧Rust版の履歴記録 {member_id, record} をPython版の形へ
    fn history_record_of(raw: &Value, position: usize) -> Value {
        if raw.is_object()
            && raw.get("record").is_some()
            && raw.get("id").is_none()
        {
            let record = Value::empty_object();
            for (key, value) in field(raw, "record").entries() {
                record.set(&key, value);
            }
            record.set("id", Value::Num((position + 1) as f64));
            record.set("guild_id", Value::Str(String::new()));
            record.set(
                "member_id",
                Value::Str(to_text(&field(raw, "member_id"))),
            );
            record.set("created_at", Value::Str(String::new()));
            return record;
        }
        raw.deep_clone()
    }

    // 💡 JSON・メモリ保存時の履歴一覧（古い順）
    fn history_memory_records(
        &self,
        shared: bool,
        name: &str,
    ) -> VmResult<Vec<Value>> {
        let data = if let Some(path) = self.json_path_for(shared) {
            load_json_store(&path).map_err(flow_error)?
        } else {
            self.memory_data(shared)
        };
        let map = field(&data, "__histories__");
        Ok(field(&map, name)
            .items()
            .into_iter()
            .enumerate()
            .map(|(index, raw)| Self::history_record_of(&raw, index))
            .collect())
    }

    // 💡 JSON・メモリ保存時の履歴一覧を書き戻す
    fn history_memory_write(
        &self,
        shared: bool,
        name: &str,
        records: &[Value],
    ) -> VmResult<()> {
        if let Some(path) = self.json_path_for(shared) {
            let data = load_json_store(&path).map_err(flow_error)?;
            let map = match data.get("__histories__") {
                Some(value) if value.is_object() => value,
                _ => {
                    let value = Value::empty_object();
                    data.set("__histories__", value.clone());
                    value
                }
            };
            map.set(name, Value::list(records.to_vec()));
            save_json_store(&path, &data)?;
            self.memory_data(shared).set("__histories__", map);
            return Ok(());
        }
        let histories = match self
            .memory_data(shared)
            .get("__histories__")
        {
            Some(value) if value.is_object() => value,
            _ => {
                let value = Value::empty_object();
                self.memory_data(shared)
                    .set("__histories__", value.clone());
                value
            }
        };
        histories.set(name, Value::list(records.to_vec()));
        Ok(())
    }

    // 📌 履歴へ1件追記する（Python版append_history相当）
    // 💡 専用テーブルへ追記し、保持上限を超えた古い分を落とす
    fn history_append(
        &self,
        decl: &Value,
        guild_id: &str,
        member_id: &str,
        data: &Value,
    ) -> VmResult<Value> {
        let name = str_field(decl, "name");
        let shared = self.history_shared(decl)?;
        let mut limit =
            field(decl, "limit").as_num().unwrap_or(0.0) as i64;
        if limit <= 0 {
            limit = 10000;
        }
        let created_at = store_iso8601_utc(self.store_now());
        if let Some(path) = self.sqlite_path_for(shared) {
            return sqlite_append_history(
                &path,
                &name,
                guild_id,
                member_id,
                data,
                limit,
                &created_at,
            );
        }
        let mut records =
            self.history_memory_records(shared, &name)?;
        let next_id = records
            .iter()
            .map(|record| {
                field(record, "id").as_num().unwrap_or(0.0) as i64
            })
            .max()
            .unwrap_or(0)
            + 1;
        let record = Value::empty_object();
        for (key, value) in data.entries() {
            record.set(&key, value.deep_clone());
        }
        record.set("id", Value::Num(next_id as f64));
        record.set("guild_id", Value::Str(guild_id.to_string()));
        record.set("member_id", Value::Str(member_id.to_string()));
        record.set("created_at", Value::Str(created_at));
        records.push(record.clone());
        // 💡 同じサーバーの分だけ上限で間引く（Python版と同じ）
        let same_count = records
            .iter()
            .filter(|saved| {
                str_field(saved, "guild_id") == guild_id
            })
            .count();
        let mut excess =
            same_count.saturating_sub(limit as usize);
        if excess > 0 {
            records.retain(|saved| {
                if excess > 0
                    && str_field(saved, "guild_id") == guild_id
                {
                    excess -= 1;
                    false
                } else {
                    true
                }
            });
        }
        self.history_memory_write(shared, &name, &records)?;
        Ok(record)
    }

    // 💡 履歴を新しい順に読む（Python版list_history相当）
    fn history_list(
        &self,
        decl: &Value,
        guild_id: &str,
        member_id: Option<&str>,
        limit: i64,
    ) -> VmResult<Vec<Value>> {
        let name = str_field(decl, "name");
        let shared = self.history_shared(decl)?;
        if let Some(path) = self.sqlite_path_for(shared) {
            return sqlite_list_history(
                &path, &name, guild_id, member_id, limit,
            );
        }
        let records = self.history_memory_records(shared, &name)?;
        let mut rows: Vec<Value> = records
            .into_iter()
            .filter(|record| {
                str_field(record, "guild_id") == guild_id
                    && member_id.map_or(true, |want| {
                        str_field(record, "member_id") == want
                    })
            })
            .collect();
        rows.reverse();
        rows.truncate(limit.max(0) as usize);
        Ok(rows)
    }

    // 💡 履歴の件数を数える（Python版count_history相当）
    fn history_count(
        &self,
        decl: &Value,
        guild_id: &str,
        member_id: Option<&str>,
    ) -> VmResult<i64> {
        let name = str_field(decl, "name");
        let shared = self.history_shared(decl)?;
        if let Some(path) = self.sqlite_path_for(shared) {
            return sqlite_count_history(
                &path, &name, guild_id, member_id,
            );
        }
        let records = self.history_memory_records(shared, &name)?;
        Ok(records
            .iter()
            .filter(|record| {
                str_field(record, "guild_id") == guild_id
                    && member_id.map_or(true, |want| {
                        str_field(record, "member_id") == want
                    })
            })
            .count() as i64)
    }

    // 💡 リマインダー宣言を探す
    fn reminder_decl(&self, name: &str) -> VmResult<Value> {
        self.section("reminders")
            .into_iter()
            .find(|reminder| str_field(reminder, "name") == name)
            .ok_or_else(|| {
                flow_error(format!(
                    "reminder {} が宣言されていません。\
                     reminder {} {{ ... }} のように宣言してください。",
                    name, name
                ))
            })
    }

    // 💡 保存済みリマインダーを未実行一覧の形へそろえる
    fn reminder_pending_record(&self, row: &Value) -> Value {
        let name = str_field(row, "name");
        let payload = field(row, "payload");
        let args: Vec<Value> = self
            .section("reminders")
            .into_iter()
            .find(|decl| str_field(decl, "name") == name)
            .map(|decl| {
                list_field(&decl, "params")
                    .iter()
                    .map(|param| {
                        payload
                            .get(&to_text(param))
                            .unwrap_or(Value::Null)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let due_at = field(row, "due_at").as_num().unwrap_or(0.0);
        let record = Value::empty_object();
        record.set("id", Value::Str(str_field(row, "id")));
        record.set("name", Value::Str(name));
        record.set("args", Value::list(args));
        record.set(
            "delay_seconds",
            Value::Num((due_at - self.store_now()).max(0.0)),
        );
        // 💡 実接続側が期限を正確に読めるようISO表記も持たせる
        record.set(
            "at_text",
            if due_at > 0.0 {
                Value::Str(store_iso8601_utc(due_at))
            } else {
                Value::Null
            },
        );
        record.set("due_at", Value::Num(due_at));
        for key in [
            "guild_id",
            "channel_id",
            "member_id",
            "guild_name",
            "channel_name",
            "member_name",
            "status",
            "created_at",
        ] {
            record.set(key, Value::Str(str_field(row, key)));
        }
        record.set("payload", payload.deep_clone());
        record
    }

    // 💡 起動時に未実行リマインダーを読み戻す
    // 💡 reminder_restart skip のときは期限切れを実行しない
    fn load_pending_reminders(&self) -> VmResult<()> {
        if let Some(path) = self.sqlite_path_for(false) {
            let bot = field(&self.ir, "bot");
            if str_field(&bot, "reminder_restart") == "skip" {
                sqlite_drop_overdue_reminders(
                    &path,
                    self.store_now(),
                )?;
            }
            let rows = sqlite_list_reminders(&path)?;
            let records: Vec<Value> = rows
                .iter()
                .map(|row| self.reminder_pending_record(row))
                .collect();
            *self.known_reminder_ids.borrow_mut() = records
                .iter()
                .map(|record| str_field(record, "id"))
                .collect();
            self.set_pending_reminders(Value::list(records));
            return Ok(());
        }
        // 💡 JSON・メモリは読み込み済み一覧を把握済みにする
        let pending = self.pending_reminders().items();
        *self.known_reminder_ids.borrow_mut() = pending
            .iter()
            .map(|record| str_field(record, "id"))
            .collect();
        Ok(())
    }

    // 📌 リマインダーを予約して保存する（Python版互換の表へ）
    fn schedule_reminder_record(
        &self,
        name: &str,
        values: &[Value],
        delay_seconds: Option<f64>,
        at_text: Option<&Value>,
        context: &Value,
    ) -> VmResult<Value> {
        let decl = self.reminder_decl(name)?;
        let params = list_field(&decl, "params");
        let payload = Value::empty_object();
        for (index, param) in params.iter().enumerate() {
            payload.set(
                &to_text(param),
                values
                    .get(index)
                    .map(|value| value.deep_clone())
                    .unwrap_or(Value::Null),
            );
        }
        let now = self.store_now();
        let due_at = match at_text {
            Some(value)
                if !matches!(value, Value::Null)
                    && !to_text(value).trim().is_empty() =>
            {
                let bot = field(&self.ir, "bot");
                let zone = str_field(&bot, "timezone");
                let zone = if zone.is_empty() {
                    "Asia/Tokyo".to_string()
                } else {
                    zone
                };
                parse_moment(value, &zone)?
            }
            _ => now + delay_seconds.unwrap_or(0.0),
        };
        let guild_id = Self::context_id(context, &["guild"]);
        let channel_id = Self::context_id(context, &["channel"]);
        let member_id =
            Self::context_id(context, &["member", "author"]);
        let name_of = |owner: &str| -> String {
            let record = field(context, owner);
            let display = str_field(&record, "display_name");
            if display.is_empty() {
                str_field(&record, "name")
            } else {
                display
            }
        };
        let row = Value::empty_object();
        row.set("name", Value::Str(name.to_string()));
        row.set("due_at", Value::Num(due_at));
        row.set("guild_id", Value::Str(guild_id));
        row.set("channel_id", Value::Str(channel_id));
        row.set("member_id", Value::Str(member_id));
        row.set("guild_name", Value::Str(name_of("guild")));
        row.set("channel_name", Value::Str(name_of("channel")));
        let member_name = {
            let display = name_of("member");
            if display.is_empty() {
                name_of("author")
            } else {
                display
            }
        };
        row.set("member_name", Value::Str(member_name));
        row.set("payload", payload);
        row.set("status", Value::Str("pending".to_string()));
        row.set(
            "created_at",
            Value::Str(store_iso8601_utc(now)),
        );
        if let Some(path) = self.sqlite_path_for(false) {
            let id = sqlite_insert_reminder(&path, &row)?;
            row.set("id", Value::Str(id));
            let record = self.reminder_pending_record(&row);
            // 💡 未実行一覧へ反映する（表との突き合わせでも入る）
            let pending = self.pending_reminders();
            if !pending.items().iter().any(|saved| {
                str_field(saved, "id") == str_field(&record, "id")
            }) {
                if let Value::List(items) = &pending {
                    items.borrow_mut().push(record.clone());
                }
            }
            return Ok(record);
        }
        let pending = self.pending_reminders();
        let next_id = pending
            .items()
            .iter()
            .map(|record| {
                str_field(record, "id").parse::<i64>().unwrap_or(0)
            })
            .max()
            .unwrap_or(0)
            + 1;
        row.set("id", Value::Str(next_id.to_string()));
        let record = self.reminder_pending_record(&row);
        if let Value::List(items) = &pending {
            items.borrow_mut().push(record.clone());
        }
        self.known_reminder_ids
            .borrow_mut()
            .push(next_id.to_string());
        self.sync_reminders_to_store()?;
        Ok(record)
    }

    // 💡 リマインダーの絞り込み条件（現在のサーバー・本人）
    fn reminder_scope(
        context: &Value,
    ) -> (Option<String>, Option<String>) {
        let guild_id = Self::context_id(context, &["guild"]);
        let member_id =
            Self::context_id(context, &["member", "author"]);
        (
            if guild_id.is_empty() {
                None
            } else {
                Some(guild_id)
            },
            if member_id.is_empty() {
                None
            } else {
                Some(member_id)
            },
        )
    }

    // 💡 リマインダーを取り消す（Python版cancel_reminder相当）
    fn cancel_reminder_record(
        &self,
        reminder_id: &str,
        context: &Value,
    ) -> VmResult<bool> {
        let (guild_id, member_id) = Self::reminder_scope(context);
        let changed = if let Some(path) = self.sqlite_path_for(false)
        {
            sqlite_cancel_reminder(
                &path,
                reminder_id,
                guild_id.as_deref(),
                member_id.as_deref(),
            )?
        } else {
            self.pending_reminders()
                .items()
                .iter()
                .any(|record| {
                    str_field(record, "id") == reminder_id
                        && guild_id.as_ref().map_or(true, |want| {
                            str_field(record, "guild_id") == *want
                                || str_field(record, "guild_id")
                                    .is_empty()
                        })
                        && member_id.as_ref().map_or(true, |want| {
                            str_field(record, "member_id") == *want
                                || str_field(record, "member_id")
                                    .is_empty()
                        })
                })
        };
        if changed {
            let kept: Vec<Value> = self
                .pending_reminders()
                .items()
                .into_iter()
                .filter(|record| {
                    str_field(record, "id") != reminder_id
                })
                .collect();
            self.set_pending_reminders(Value::list(kept));
            self.sync_reminders_to_store()?;
        }
        Ok(changed)
    }

    // 💡 未実行リマインダーを都度読む（絞り込み付き）
    fn list_reminder_records(
        &self,
        context: &Value,
        limit: usize,
    ) -> VmResult<Vec<Value>> {
        let (guild_id, member_id) = Self::reminder_scope(context);
        let mut records: Vec<Value> =
            self.pending_reminders().items();
        records.retain(|record| {
            guild_id.as_ref().map_or(true, |want| {
                str_field(record, "guild_id") == *want
            }) && member_id.as_ref().map_or(true, |want| {
                str_field(record, "member_id") == *want
            })
        });
        records.sort_by(|a, b| {
            let due_a = field(a, "due_at").as_num().unwrap_or(0.0);
            let due_b = field(b, "due_at").as_num().unwrap_or(0.0);
            due_a
                .partial_cmp(&due_b)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        records.truncate(limit);
        Ok(records
            .into_iter()
            .map(|record| {
                let public = record.deep_clone();
                // 💡 due_atはPython版と同じISO表記で返す
                let due_at =
                    field(&public, "due_at").as_num().unwrap_or(0.0);
                public.set("due_epoch", Value::Num(due_at));
                public.set(
                    "due_at",
                    Value::Str(store_iso8601_utc(due_at)),
                );
                public
            })
            .collect())
    }

    // 💡 未実行一覧の差分を保存先へ反映する
    // 💡 把握済みIDが一覧から消えた分は実行済みにする
    // 💡 （他プロセスが足した分は消さない）
    fn sync_reminders_to_store(&self) -> VmResult<()> {
        let pending = match self.store_data.get("__reminders__") {
            Some(value) if value.is_list() => value.items(),
            _ => Vec::new(),
        };
        let pending_ids: Vec<String> = pending
            .iter()
            .map(|record| str_field(record, "id"))
            .collect();
        if let Some(path) = self.sqlite_path_for(false) {
            let finished: Vec<String> = self
                .known_reminder_ids
                .borrow()
                .iter()
                .filter(|id| !pending_ids.contains(id))
                .cloned()
                .collect();
            if !finished.is_empty() {
                sqlite_finish_reminders(&path, &finished)?;
            }
            *self.known_reminder_ids.borrow_mut() = pending_ids;
            return Ok(());
        }
        if let Some(path) = self.json_path_for(false) {
            let data = load_json_store(&path).map_err(flow_error)?;
            let current = field(&data, "__reminders__");
            if value_json(&current)
                != value_json(&Value::list(pending.clone()))
            {
                data.set(
                    "__reminders__",
                    Value::list(pending).deep_clone(),
                );
                save_json_store(&path, &data)?;
            }
        }
        *self.known_reminder_ids.borrow_mut() = pending_ids;
        Ok(())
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
    // 💡 shared振り分け・現在サーバー絞り込みを行う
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
        // 💡 集計も保存先の現在値を都度読む（写しでは数えない）
        let shared = bool_field(&field_decl, "shared");
        if shared && self.host.is_some()
            && self.shared_store_path.is_none()
        {
            return Err(flow_error(format!(
                "共有store {}.{} の保存先が指定されていません。\
                 環境変数 SABA_SHARED_STORE_PATH で指定してください。",
                scope_name, field_name
            )));
        }
        // 💡 自分の未保存変更（辞書の入れ子等）を先に反映する
        self.flush_dirty_buckets()?;
        let entries = self.store_entries_fresh(
            shared,
            &scope_name,
            &field_name,
        )?;
        let guild = field(context, "guild");
        let guild_id = str_field(&guild, "id");
        struct Row {
            id: String,
            guild_id: String,
            member_id: String,
            value: Value,
        }
        let mut rows: Vec<Row> = Vec::new();
        for (scope_id, value) in entries {
            match scope_name.as_str() {
                "member" => {
                    let (saved_guild, member_id) =
                        match scope_id.split_once(':') {
                            Some((g, m)) =>
                                (g.to_string(), m.to_string()),
                            None => (scope_id.clone(), String::new()),
                        };
                    if !guild_id.is_empty()
                        && saved_guild != guild_id
                    {
                        continue;
                    }
                    rows.push(Row {
                        id: scope_id,
                        guild_id: saved_guild,
                        member_id,
                        value,
                    });
                }
                "guild" => {
                    rows.push(Row {
                        guild_id: scope_id.clone(),
                        id: scope_id,
                        member_id: String::new(),
                        value,
                    });
                }
                _ => {
                    rows.push(Row {
                        id: scope_id,
                        guild_id: String::new(),
                        member_id: String::new(),
                        value,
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

    // 📌 外部コマンドを実行する（dry-run / テストでは実実行しない）
    // 🔐 bot宣言のexternal_commands許可リストだけが対象で、
    // 🔐 実実行はホスト境界へ委譲する（Go版external.goの検証と同じ）
    fn run_external_builtin(
        &mut self,
        args: &[Value],
        context: &Value,
    ) -> VmResult<Value> {
        let name = args.first().map(to_text).unwrap_or_default();
        let bot = field(&self.ir, "bot");
        let decl = list_field(&bot, "external_commands")
            .into_iter()
            .find(|item| str_field(item, "name") == name);
        let Some(decl) = decl else {
            return fail(format!(
                "外部コマンド {} は bot 宣言の \
                 external_commands で許可されていません。\
                 明示opt-inが必要です。",
                name
            ));
        };
        if let Some(raw) = args.get(1) {
            if !matches!(raw, Value::Null) {
                if !raw.is_list() {
                    return fail(
                        "run_external の2番目は引数のリストに\
                         してください。"
                            .to_string(),
                    );
                }
                let items = raw.items();
                if items.len() > 32 {
                    return fail(
                        "run_external の引数は32件までです。"
                            .to_string(),
                    );
                }
                for item in &items {
                    if !matches!(
                        item,
                        Value::Str(_) | Value::Num(_)
                    ) {
                        return fail(
                            "run_external の引数は文字列か数値の\
                             リストにしてください。"
                                .to_string(),
                        );
                    }
                    let text = to_text(item);
                    if text.chars().count() > 4000
                        || text.contains('\0')
                    {
                        return fail(
                            "run_external の引数が長すぎるか、\
                             使えない文字が入っています。"
                                .to_string(),
                        );
                    }
                }
            }
        }
        let options = media_options(args, 2);
        let input = to_text(&field(&options, "input"));
        let mut max_input =
            media_int(&field(&decl, "max_input_bytes"));
        if max_input == 0 {
            max_input = 65536;
        }
        if input.len() as i64 > max_input {
            return fail(format!(
                "run_external の入力は{}バイト以内にしてください。",
                max_input
            ));
        }
        if self.host.is_none() || self.dry_run {
            // 💡 偽Discordと同じくdry-run / テストでは実実行しない
            return fail(format!(
                "外部コマンド {} は dry-run / テストでは\
                 実行しません。偽Discordの external_stubs へ\
                 結果を用意してください。",
                name
            ));
        }
        let host = self.host.clone().unwrap();
        self.flush_host()?;
        if let Some(value) =
            host.borrow_mut()
                .host_call(self, "run_external", args, context)?
        {
            return Ok(value);
        }
        fail(
            "run_external はこの実行系の実接続では未対応です。\
             Python版ではそのまま実行できます。"
                .to_string(),
        )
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
        // 💡 メディア生成・加工は実接続ではホスト境界へ委譲し、
        // 💡 dry-run / テストでは決定的な記述子を返す
        if is_media_builtin(name) {
            if self.host.is_some() && !self.dry_run {
                let host = self.host.clone().unwrap();
                self.flush_host()?;
                if let Some(value) = host
                    .borrow_mut()
                    .host_call(self, name, args, context)?
                {
                    return Ok(value);
                }
                return fail(format!(
                    "{} はこの実行系の実接続では未対応です。\
                     Python版ではそのまま実行できます。",
                    name
                ));
            }
            return media_descriptor(name, args);
        }
        if name == "run_external" {
            return self.run_external_builtin(args, context);
        }
        if name == "emoji_mention" {
            let Some(first) = args.first() else {
                return Ok(Value::Str(String::new()));
            };
            if first.is_object() {
                let mention = str_field(first, "mention");
                if !mention.is_empty() {
                    return Ok(Value::Str(mention));
                }
                let animated = if matches!(
                    field(first, "animated"),
                    Value::Bool(true)
                ) {
                    "a"
                } else {
                    ""
                };
                return Ok(Value::Str(format!(
                    "<{}:{}:{}>",
                    animated,
                    str_field(first, "name"),
                    str_field(first, "id")
                )));
            }
            return Ok(Value::Str(to_text(first)));
        }
        if name.starts_with("env") {
            return self.env_builtin(name, args);
        }
        if name.starts_with("http_") {
            return self.http_builtin(name, args);
        }
        match name {
            "session_set" | "session_get" | "session_exists"
            | "session_delete" | "session_keys" => {
                return self.session_builtin(name, args);
            }
            "invite_snapshot" | "invite_join" | "invite_leave"
            | "invite_stats" | "invite_stats_for"
            | "list_channel_overwrites" | "channel_overwrite"
                if self.host.is_some() =>
            {
                // 💡 実接続ではhost側の実実装へ委譲する
                let host = self.host.clone().unwrap();
                self.flush_host()?;
                if let Some(value) =
                    host.borrow_mut().host_call(self, name, args, context)?
                {
                    return Ok(value);
                }
                return Ok(Value::Null);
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
                if self.test_fake
                    && name == "download_attachment"
                    && args.len() > 1
                {
                    // 🧪 偽Discordでは保存先の名前で返る（fake.py
                    // 🧪 download_attachment の LocalFile）
                    let record =
                        dry_attachment(name, &args[1]);
                    record.set(
                        "path",
                        Value::Str(to_text(&args[1])),
                    );
                    if args[0].is_object() {
                        record.set(
                            "size",
                            field(&args[0], "size"),
                        );
                    }
                    return Ok(record);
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
        if self.test_fake && name == "list_forum_tags" {
            if !args.is_empty() && args[0].is_object() {
                return Ok(Value::list(
                    field(&args[0], "available_tags").items(),
                ));
            }
            return Ok(Value::list(Vec::new()));
        }
        if self.test_fake
            && (name == "reaction_users"
                || name == "list_reaction_users")
        {
            if args.len() >= 2 && args[0].is_object() {
                let users = field(&args[0], "reaction_users");
                let mut rows =
                    list_field(&users, &fake_emoji_key(&args[1]));
                if args.len() > 2 {
                    if let Some(limit) = args[2].as_num() {
                        let limit = limit as i64;
                        if limit >= 0
                            && (limit as usize) < rows.len()
                        {
                            rows.truncate(limit as usize);
                        }
                    }
                }
                return Ok(Value::list(rows));
            }
            return Ok(Value::list(Vec::new()));
        }
        if self.test_fake && name == "purge_messages" {
            // 🧪 偽Discordの履歴から条件に合う分を消して件数を返す
            let mut channel_id = self.fake_channel_id.clone();
            let mut limit: i64 = 100;
            let mut contains = String::new();
            if !args.is_empty() && args[0].is_object() {
                channel_id = str_field(&args[0], "id");
            }
            if args.len() > 1 {
                if args[1].is_object()
                    && !matches!(
                        field(&args[1], "limit"),
                        Value::Null
                    )
                {
                    limit = field(&args[1], "limit")
                        .as_num()
                        .unwrap_or(100.0)
                        as i64;
                } else if !args[1].is_object() {
                    limit =
                        args[1].as_num().unwrap_or(100.0) as i64;
                }
            }
            if args.len() > 2 && args[2].is_object() {
                contains = str_field(&args[2], "contains");
                if !matches!(
                    field(&args[2], "limit"),
                    Value::Null
                ) {
                    limit = field(&args[2], "limit")
                        .as_num()
                        .unwrap_or(100.0)
                        as i64;
                }
            }
            let mut deleted = 0i64;
            let mut scanned = 0i64;
            for message in self.fake_history.iter().rev() {
                if scanned >= limit {
                    break;
                }
                if str_field(message, "channel_id") != channel_id
                    || bool_field(message, "deleted")
                {
                    continue;
                }
                scanned += 1;
                if !contains.is_empty()
                    && !str_field(message, "content")
                        .contains(&contains)
                {
                    continue;
                }
                message.set("deleted", Value::Bool(true));
                deleted += 1;
            }
            return Ok(Value::Num(deleted as f64));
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
            if self.test_fake {
                // 🧪 偽Discordの履歴を新しい順に返す（fake.py
                // 🧪 fetch_messages）。履歴が無ければ文脈の
                // 🧪 メッセージ1件（従来のdry-run形）
                let mut channel_id =
                    self.fake_channel_id.clone();
                let mut limit: i64 = 100;
                if !args.is_empty() && args[0].is_object() {
                    channel_id = str_field(&args[0], "id");
                }
                if args.len() > 1 {
                    limit =
                        args[1].as_num().unwrap_or(100.0) as i64;
                }
                let mut rows: Vec<Value> = Vec::new();
                for message in self.fake_history.iter().rev() {
                    if str_field(message, "channel_id")
                        != channel_id
                        || bool_field(message, "deleted")
                    {
                        continue;
                    }
                    rows.push(message.clone());
                    if limit > 0
                        && rows.len() as i64 >= limit
                    {
                        break;
                    }
                }
                if rows.is_empty() {
                    rows = vec![field(context, "message")];
                }
                return Ok(Value::list(rows));
            }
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
        if self.test_fake {
            if let Some(record) =
                self.fake_host_record(name, args)
            {
                self.actions.push(Value::object(vec![
                    (
                        "kind".to_string(),
                        Value::Str("host_call".to_string()),
                    ),
                    (
                        "name".to_string(),
                        Value::Str(name.to_string()),
                    ),
                    (
                        "args".to_string(),
                        host_summary(&Value::list(
                            args.to_vec(),
                        )),
                    ),
                ]));
                return Ok(record);
            }
        }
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

    // 🧪 saba test の偽レコード（fake.py の create系戻り値にそろえる）
    // 🧪 対応しない名前はNoneで、汎用の決定的レコードへ落とす
    fn fake_host_record(
        &self,
        name: &str,
        args: &[Value],
    ) -> Option<Value> {
        let id = format!("dry-run-{}-{}", name, self.host_counter);
        let text = |index: usize| -> String {
            match args.get(index) {
                Some(Value::Str(value)) => value.clone(),
                _ => String::new(),
            }
        };
        let options = args
            .iter()
            .rev()
            .find(|value| value.is_object())
            .cloned();
        let pair = |key: &str, value: Value| {
            (key.to_string(), value)
        };
        let str_pair = |key: &str, value: &str| {
            (key.to_string(), Value::Str(value.to_string()))
        };
        match name {
            "create_channel" => {
                let record = Value::object(vec![
                    str_pair("id", &id),
                    str_pair("name", &text(0)),
                    str_pair("type", &text(1)),
                    str_pair("topic", ""),
                    str_pair("mention", &format!("<#{}>", id)),
                    pair("overwrites", Value::list(Vec::new())),
                    pair(
                        "available_tags",
                        Value::list(Vec::new()),
                    ),
                    pair("applied_tags", Value::list(Vec::new())),
                    pair("threads", Value::list(Vec::new())),
                    pair("messages", Value::list(Vec::new())),
                    pair("category", Value::Null),
                    pair("parent", Value::Null),
                    str_pair("category_id", ""),
                    pair("guild", Value::Null),
                ]);
                if let Some(options) = options {
                    for (key, value) in options.entries() {
                        if key == "category" {
                            record.set("category", value.clone());
                            record.set("parent", value.clone());
                            if value.is_object() {
                                record.set(
                                    "category_id",
                                    Value::Str(str_field(
                                        &value, "id",
                                    )),
                                );
                            }
                            continue;
                        }
                        record.set(&key, value);
                    }
                }
                Some(record)
            }
            "create_forum_tag" => {
                let tag = Value::object(vec![
                    str_pair("id", &id),
                    str_pair("name", &text(1)),
                    str_pair("emoji", ""),
                    pair("moderated", Value::Bool(false)),
                    pair("deleted", Value::Bool(false)),
                ]);
                if let Some(options) = &options {
                    if !matches!(
                        field(options, "emoji"),
                        Value::Null
                    ) {
                        tag.set(
                            "emoji",
                            Value::Str(to_text(&field(
                                options, "emoji",
                            ))),
                        );
                    }
                    tag.set(
                        "moderated",
                        Value::Bool(bool_field(
                            options,
                            "moderated",
                        )),
                    );
                }
                if let Some(forum) = args.first() {
                    if forum.is_object() {
                        let mut tags = list_field(
                            forum,
                            "available_tags",
                        );
                        tags.push(tag.clone());
                        forum.set(
                            "available_tags",
                            Value::list(tags),
                        );
                    }
                }
                Some(tag)
            }
            "create_forum_post" => {
                let mut tag_names: Vec<Value> = Vec::new();
                if let Some(options) = &options {
                    for item in list_field(options, "tags") {
                        if item.is_object() {
                            tag_names.push(Value::Str(
                                str_field(&item, "name"),
                            ));
                        } else {
                            tag_names.push(Value::Str(
                                to_text(&item),
                            ));
                        }
                    }
                }
                let parent_id = match args.first() {
                    Some(forum) if forum.is_object() => {
                        str_field(forum, "id")
                    }
                    _ => String::new(),
                };
                Some(Value::object(vec![
                    str_pair("id", &id),
                    str_pair("name", &text(1)),
                    str_pair("type", "public_thread"),
                    str_pair("mention", &format!("<#{}>", id)),
                    str_pair("parent_id", &parent_id),
                    pair(
                        "tag_names",
                        Value::list(tag_names.clone()),
                    ),
                    pair(
                        "applied_tags",
                        Value::list(tag_names),
                    ),
                    pair("message_count", Value::Num(1.0)),
                    str_pair("content", &text(2)),
                ]))
            }
            "create_thread" => {
                let thread_name = if text(1).is_empty() {
                    text(0)
                } else {
                    text(1)
                };
                Some(Value::object(vec![
                    str_pair("id", &id),
                    str_pair("name", &thread_name),
                    str_pair("type", "public_thread"),
                    str_pair("mention", &format!("<#{}>", id)),
                    pair("tag_names", Value::list(Vec::new())),
                    pair(
                        "applied_tags",
                        Value::list(Vec::new()),
                    ),
                ]))
            }
            "create_emoji" => Some(Value::object(vec![
                str_pair("id", &id),
                str_pair("name", &text(0)),
                str_pair(
                    "mention",
                    &format!("<:{}:{}>", text(0), id),
                ),
                pair("animated", Value::Bool(false)),
                str_pair(
                    "url",
                    &format!(
                        "https://cdn.discordapp.com/emojis/{}.png",
                        id
                    ),
                ),
            ])),
            "create_sticker" => {
                let record = Value::object(vec![
                    str_pair("id", &id),
                    str_pair("name", &text(0)),
                    str_pair("description", ""),
                    str_pair("emoji", ""),
                    str_pair(
                        "url",
                        &format!(
                            "https://cdn.discordapp.com/stickers/{}.png",
                            id
                        ),
                    ),
                ]);
                if let Some(options) = &options {
                    if !matches!(
                        field(options, "description"),
                        Value::Null
                    ) {
                        record.set(
                            "description",
                            Value::Str(to_text(&field(
                                options,
                                "description",
                            ))),
                        );
                    }
                    if !matches!(
                        field(options, "emoji"),
                        Value::Null
                    ) {
                        record.set(
                            "emoji",
                            Value::Str(to_text(&field(
                                options, "emoji",
                            ))),
                        );
                    }
                }
                Some(record)
            }
            "create_role" => Some(Value::object(vec![
                str_pair("id", &id),
                str_pair("name", &text(0)),
                str_pair("mention", &format!("<@&{}>", id)),
                str_pair("color", "#99AAB5"),
                pair("position", Value::Num(1.0)),
                pair("permissions", Value::list(Vec::new())),
                pair("members", Value::list(Vec::new())),
            ])),
            "create_invite" => {
                let code =
                    format!("dry-run-{}", self.host_counter);
                Some(Value::object(vec![
                    str_pair("id", &id),
                    str_pair("code", &code),
                    str_pair(
                        "url",
                        &format!("https://discord.gg/{}", code),
                    ),
                ]))
            }
            "start_stage" => {
                let channel_id = match args.first() {
                    Some(channel) if channel.is_object() => {
                        str_field(channel, "id")
                    }
                    _ => String::new(),
                };
                Some(Value::object(vec![
                    str_pair("id", &id),
                    str_pair("topic", &text(1)),
                    str_pair("channel_id", &channel_id),
                ]))
            }
            _ => None,
        }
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
        if self.test_fake {
            // 🧪 偽Discordのスタブ未登録応答（fake.py http_request）
            // 🧪 dry-runの決定的200とは分ける
            return Ok(Value::object(vec![
                ("status".to_string(), Value::Num(404.0)),
                ("ok".to_string(), Value::Bool(false)),
                ("headers".to_string(), Value::empty_object()),
                ("text".to_string(), Value::Str(String::new())),
                ("json".to_string(), Value::Null),
                ("url".to_string(), Value::Str(url)),
                ("bytes".to_string(), Value::Num(0.0)),
            ]));
        }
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

// 💡 ワイルドカード照合（Python版fnmatchcaseと同じ意味論）
// 💡 * は任意列、? は任意の1文字、[seq] / [!seq] は文字集合
fn glob_match(text: &str, pattern: &str) -> bool {
    // 💡 パターンをトークン列へ分解する
    enum Token {
        Star,
        AnyOne,
        Literal(char),
        Class { negated: bool, ranges: Vec<(char, char)> },
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut tokens: Vec<Token> = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        match chars[index] {
            '*' => {
                tokens.push(Token::Star);
                index += 1;
            }
            '?' => {
                tokens.push(Token::AnyOne);
                index += 1;
            }
            '[' => {
                // 💡 閉じ括弧が無ければただの文字として扱う
                let mut cursor = index + 1;
                let negated = cursor < chars.len()
                    && chars[cursor] == '!';
                if negated {
                    cursor += 1;
                }
                let start = cursor;
                if cursor < chars.len() && chars[cursor] == ']' {
                    cursor += 1;
                }
                while cursor < chars.len() && chars[cursor] != ']' {
                    cursor += 1;
                }
                if cursor >= chars.len() {
                    tokens.push(Token::Literal('['));
                    index += 1;
                    continue;
                }
                let inner = &chars[start..cursor];
                let mut ranges: Vec<(char, char)> = Vec::new();
                let mut pos = 0;
                while pos < inner.len() {
                    if pos + 2 < inner.len() && inner[pos + 1] == '-'
                    {
                        ranges.push((inner[pos], inner[pos + 2]));
                        pos += 3;
                    } else {
                        ranges.push((inner[pos], inner[pos]));
                        pos += 1;
                    }
                }
                tokens.push(Token::Class { negated, ranges });
                index = cursor + 1;
            }
            ch => {
                tokens.push(Token::Literal(ch));
                index += 1;
            }
        }
    }
    // 💡 動的計画法で照合する（* の組み合わせ爆発を避ける）
    let target: Vec<char> = text.chars().collect();
    let mut dp = vec![vec![false; target.len() + 1]; tokens.len() + 1];
    dp[0][0] = true;
    for (row, token) in tokens.iter().enumerate() {
        for col in 0..=target.len() {
            if !dp[row][col] {
                continue;
            }
            match token {
                Token::Star => {
                    for next in col..=target.len() {
                        dp[row + 1][next] = true;
                    }
                }
                Token::AnyOne => {
                    if col < target.len() {
                        dp[row + 1][col + 1] = true;
                    }
                }
                Token::Literal(ch) => {
                    if col < target.len() && target[col] == *ch {
                        dp[row + 1][col + 1] = true;
                    }
                }
                Token::Class { negated, ranges } => {
                    if col < target.len() {
                        let inside = ranges.iter().any(|(low, high)| {
                            *low <= target[col] && target[col] <= *high
                        });
                        if inside != *negated {
                            dp[row + 1][col + 1] = true;
                        }
                    }
                }
            }
        }
    }
    dp[tokens.len()][target.len()]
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
        test_fake: false,
        fake_history: Vec::new(),
        fake_channel_id: String::new(),
        fake_bot: Value::Null,
        host: None,
        host_counter: 0,
        message_counter: 0,
        last_message: Value::Null,
        rng_state: 42,
        voice_statuses: Rc::new(RefCell::new(HashMap::new())),
        voice_queues: Rc::new(RefCell::new(HashMap::new())),
        known_reminder_ids: Rc::new(RefCell::new(Vec::new())),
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
        "matches" if args.len() == 2 => {
            // 💡 ワイルドカード照合（runtime.pyのfnmatchcaseと同じ）
            let pattern = t(&args[1]);
            if pattern.chars().count() > 200 {
                return fail(
                    "matches のパターンは200文字までです。"
                        .to_string(),
                );
            }
            Value::Bool(glob_match(&t(&args[0]), &pattern))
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
        "replace_dict" | "apply_dictionary" if args.len() == 2 => {
            // 💡 最長一致で置換し、置換結果は再置換しない
            // 💡 （extras.replace_dict と同じ）
            if !args[1].is_object() {
                return fail(format!(
                    "{} の引数が正しくありません。",
                    name
                ));
            }
            let mut entries: Vec<(Vec<char>, String)> = args[1]
                .entries()
                .into_iter()
                .filter(|(key, _)| !key.is_empty())
                .map(|(key, value)| {
                    (key.chars().collect(), t(&value))
                })
                .collect();
            if entries.len() > 1000 {
                return fail(
                    "replace_dict の辞書は1000件までです。"
                        .to_string(),
                );
            }
            // 💡 長いキーから試す（最長一致）。同じ長さは宣言順
            entries.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
            let source: Vec<char> = t(&args[0]).chars().collect();
            let mut out = String::new();
            let mut index = 0;
            while index < source.len() {
                let matched = entries.iter().find(|(key, _)| {
                    source[index..].starts_with(key)
                });
                match matched {
                    Some((key, value)) => {
                        out.push_str(value);
                        index += key.len();
                    }
                    None => {
                        out.push(source[index]);
                        index += 1;
                    }
                }
            }
            Value::Str(out)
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
                self.sync_bucket_field(&args[0], &t(&args[1]))?;
            }
            args[0].clone()
        }
        "dict_remove" | "remove_key" | "delete_key"
            if args.len() == 2 =>
        {
            let removed =
                args[0].remove(&t(&args[1])).unwrap_or(Value::Null);
            self.sync_bucket_field(&args[0], &t(&args[1]))?;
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

// 💡 UNIX秒をISO8601 UTC表記へ（Python版isoformat互換）
fn store_iso8601_utc(epoch: f64) -> String {
    let secs = epoch.floor() as i64;
    let micros =
        ((epoch - secs as f64) * 1_000_000.0).round() as i64;
    let (secs, micros) = if micros >= 1_000_000 {
        (secs + 1, micros - 1_000_000)
    } else {
        (secs, micros)
    };
    let days = secs.div_euclid(86400);
    let rest = secs.rem_euclid(86400);
    let (year, month, day) = civil_from_days(days);
    let (hour, minute, second) =
        (rest / 3600, (rest % 3600) / 60, rest % 60);
    if micros > 0 {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}+00:00",
            year, month, day, hour, minute, second, micros
        )
    } else {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}+00:00",
            year, month, day, hour, minute, second
        )
    }
}

// 💡 値のJSON写し（変更検出用。書けない値は空文字）
fn value_json(value: &Value) -> String {
    to_json(value).unwrap_or_default()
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

// 💡 保存先を読む（SQLiteは表を用意するだけ。全件は読まない）
// 💡 項目は使うときに都度読むので、他プロセスの変更が見える
fn load_store_path(
    _ir: &Value,
    path: &Option<PathBuf>,
) -> Result<Value, String> {
    let Some(path) = path else {
        return Ok(Value::empty_object());
    };
    if is_sqlite_path(path) {
        sqlite_prepare(path)
            .map_err(|flow| flow_message(&flow))?;
        return Ok(Value::empty_object());
    }
    load_json_store(path)
}

// 📌 SQLite（システムのlibsqlite3を動的に読み、依存を増やさない）
// 🔐 純Rustのファイル形式writerは作らない。B-tree・freelist・
// 🔐 WAL/journal・libsqlite3互換ロックまで再現しないと、共有
// 🔐 storeを他プロセス（Python版等）と同時に書くときに既存DBを
// 🔐 壊す恐れがあるため、書き込みは本物のlibsqlite3に任せる
// 💡 表の形はPython版store.pyの_create_tablesと完全互換にする
// 💡 （既存Python DBを開け、Rust新規DBをPython版でも開ける）
#[cfg(any(unix, windows))]
mod sqlite_ffi {
    use std::ffi::{c_char, c_int, c_void, CString};

    // 💡 dlopen/dlsymの宣言（Unix）
    #[cfg(unix)]
    extern "C" {
        fn dlopen(filename: *const c_char, flag: c_int)
            -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char)
            -> *mut c_void;
    }

    // 💡 LoadLibraryA/GetProcAddressの宣言（Windows）
    // 💡 winsqlite3.dllはWindows 10以降に標準で入っている
    #[cfg(windows)]
    extern "system" {
        fn LoadLibraryA(filename: *const c_char) -> *mut c_void;
        fn GetProcAddress(
            handle: *mut c_void,
            symbol: *const c_char,
        ) -> *mut c_void;
    }

    // 💡 ライブラリを開く（OSごとの名前を順に試す）
    unsafe fn open_library() -> *mut c_void {
        #[cfg(unix)]
        {
            for name in [
                "libsqlite3.so.0",
                "libsqlite3.so",
                "libsqlite3.dylib",
            ] {
                if let Ok(c_name) = CString::new(name) {
                    let handle = dlopen(c_name.as_ptr(), 2);
                    if !handle.is_null() {
                        return handle;
                    }
                }
            }
            std::ptr::null_mut()
        }
        #[cfg(windows)]
        {
            for name in ["winsqlite3.dll", "sqlite3.dll"] {
                if let Ok(c_name) = CString::new(name) {
                    let handle = LoadLibraryA(c_name.as_ptr());
                    if !handle.is_null() {
                        return handle;
                    }
                }
            }
            std::ptr::null_mut()
        }
    }

    // 💡 ライブラリから記号を引く
    unsafe fn lookup(
        handle: *mut c_void,
        symbol: *const c_char,
    ) -> *mut c_void {
        #[cfg(unix)]
        {
            dlsym(handle, symbol)
        }
        #[cfg(windows)]
        {
            GetProcAddress(handle, symbol)
        }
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
    pub type BindIntFn =
        unsafe extern "C" fn(*mut c_void, c_int, i64) -> c_int;
    pub type BindDoubleFn =
        unsafe extern "C" fn(*mut c_void, c_int, f64) -> c_int;
    pub type ColumnTextFn =
        unsafe extern "C" fn(*mut c_void, c_int) -> *const u8;
    pub type ColumnCountFn =
        unsafe extern "C" fn(*mut c_void) -> c_int;
    pub type ErrmsgFn =
        unsafe extern "C" fn(*mut c_void) -> *const c_char;
    pub type FreeFn = unsafe extern "C" fn(*mut c_void);
    pub type ChangesFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    pub type LastIdFn = unsafe extern "C" fn(*mut c_void) -> i64;

    // 💡 読み込んだ関数表
    pub struct Sqlite {
        pub open: OpenFn,
        pub close: CloseFn,
        pub exec: ExecFn,
        pub prepare: PrepareFn,
        pub step: StepFn,
        pub finalize: FinalizeFn,
        pub bind_text: BindTextFn,
        pub bind_int: BindIntFn,
        pub bind_double: BindDoubleFn,
        pub column_text: ColumnTextFn,
        pub column_count: ColumnCountFn,
        pub errmsg: ErrmsgFn,
        pub free: FreeFn,
        pub changes: ChangesFn,
        pub last_id: LastIdFn,
    }

    // 🔐 libsqlite3を読み込む（無ければ明示エラー）
    pub fn load() -> Result<Sqlite, String> {
        unsafe {
            let handle = open_library();
            if handle.is_null() {
                return Err(
                    "SQLite storeにはシステムのlibsqlite3\
                     （Windowsではwinsqlite3.dll）が必要です。\
                     JSON保存先を使うか、libsqlite3を入れてください。\
                     （黙ってJSONへは切り替えません）"
                        .to_string(),
                );
            }
            macro_rules! sym {
                ($name:literal, $ty:ty) => {{
                    let c_name = CString::new($name).unwrap();
                    let ptr = lookup(handle, c_name.as_ptr());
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
                bind_int: sym!("sqlite3_bind_int64", BindIntFn),
                bind_double: sym!(
                    "sqlite3_bind_double",
                    BindDoubleFn
                ),
                column_text: sym!(
                    "sqlite3_column_text",
                    ColumnTextFn
                ),
                column_count: sym!(
                    "sqlite3_column_count",
                    ColumnCountFn
                ),
                errmsg: sym!("sqlite3_errmsg", ErrmsgFn),
                free: sym!("sqlite3_free", FreeFn),
                changes: sym!("sqlite3_changes", ChangesFn),
                last_id: sym!(
                    "sqlite3_last_insert_rowid",
                    LastIdFn
                ),
            })
        }
    }
}

// 💡 SQLiteへ渡す値
enum SqlParam {
    Text(String),
    Int(i64),
    Real(f64),
}

// 💡 SQLite接続（開くたびにPython版と同じ表を用意する）
#[cfg(any(unix, windows))]
struct SqliteConn {
    sqlite: sqlite_ffi::Sqlite,
    db: *mut std::ffi::c_void,
}

#[cfg(any(unix, windows))]
impl Drop for SqliteConn {
    // 💡 接続を閉じる（WALの後始末はSQLite側に任せる）
    fn drop(&mut self) {
        if !self.db.is_null() {
            unsafe { (self.sqlite.close)(self.db) };
            self.db = std::ptr::null_mut();
        }
    }
}

#[cfg(any(unix, windows))]
impl SqliteConn {
    // 💡 接続を開き、Python版store.pyと同じ表と索引を用意する
    fn open(path: &Path) -> VmResult<SqliteConn> {
        use std::ffi::CString;
        // 💡 中身のある既存DBかどうか（新規・空ファイルと分ける）
        let existed = fs::metadata(path)
            .map(|info| info.len() > 0)
            .unwrap_or(false);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let sqlite = sqlite_ffi::load().map_err(flow_error)?;
        let c_path =
            CString::new(path.to_string_lossy().as_bytes())
                .map_err(|_| {
                    flow_error(
                        "store保存先のパスが不正です。".to_string(),
                    )
                })?;
        let mut db: *mut std::ffi::c_void = std::ptr::null_mut();
        let rc = unsafe { (sqlite.open)(c_path.as_ptr(), &mut db) };
        if rc != 0 || db.is_null() {
            if !db.is_null() {
                unsafe { (sqlite.close)(db) };
            }
            return fail(format!(
                "SQLite storeを開けません: {}。\
                 書き込める場所を指定してください。",
                path.display()
            ));
        }
        let conn = SqliteConn { sqlite, db };
        conn.exec("PRAGMA busy_timeout=5000")?;
        // 🔐 既存DBは書き込む前に整合性を確かめる。壊れていたら
        // 🔐 表の作成やWAL化もせず、そのまま止める
        if existed {
            conn.integrity_check(path)?;
        }
        // 💡 複数プロセスで同じファイルを使う前提の設定
        // 💡 （Python版と同じWAL＋busy_timeout 5秒）
        conn.exec("PRAGMA journal_mode=WAL")?;
        // 🔐 既存DBの形を変える場合だけ、先に退避コピーを取る
        if existed && conn.schema_needs_change()? {
            conn.backup_before_migration(path)?;
        }
        conn.create_tables_in_transaction()?;
        // 💡 保存内容を他人に読まれにくくする（WAL側も含める）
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
        Ok(conn)
    }

    // 🔐 既存DBの整合性を確かめる（壊れていたら書き込まず止める）
    fn integrity_check(&self, path: &Path) -> VmResult<()> {
        let rows = self
            .query("PRAGMA integrity_check(1)", &[])
            .map_err(|_| {
                flow_error(format!(
                    "SQLite store {} を読めません。ファイルが\
                     壊れているか、SQLite形式ではありません。\
                     上書きせずに止めるので、退避してから\
                     再実行してください。",
                    path.display()
                ))
            })?;
        let first = rows
            .first()
            .and_then(|row| row.first().cloned().flatten())
            .unwrap_or_default();
        if first == "ok" {
            return Ok(());
        }
        fail(format!(
            "SQLite store {} の整合性検査に失敗しました: {}。\
             上書きせずに止めるので、ファイルを退避してから\
             再実行してください。",
            path.display(),
            first
        ))
    }

    // 💡 既存DBの形を変える必要があるか（表・列・索引の不足）
    fn schema_needs_change(&self) -> VmResult<bool> {
        let wanted: [(&str, &[&str]); 4] = [
            (
                "sabalang_store",
                &["scope", "scope_id", "field", "value", "updated_at"],
            ),
            (
                "sabalang_shared_schema",
                &["scope", "field", "type_name", "default_value"],
            ),
            (
                "sabalang_history",
                &[
                    "id",
                    "name",
                    "guild_id",
                    "member_id",
                    "data",
                    "created_at",
                ],
            ),
            (
                "sabalang_reminders",
                &[
                    "id",
                    "name",
                    "due_at",
                    "guild_id",
                    "channel_id",
                    "member_id",
                    "guild_name",
                    "channel_name",
                    "member_name",
                    "payload",
                    "status",
                    "created_at",
                ],
            ),
        ];
        for (table, columns) in wanted {
            let existing = self.table_columns(table)?;
            if existing.is_empty()
                || columns.iter().any(|name| {
                    !existing.iter().any(|saved| saved == name)
                })
            {
                return Ok(true);
            }
        }
        let indexes = self.query(
            "SELECT name FROM sqlite_master WHERE type='index'",
            &[],
        )?;
        let names: Vec<String> = indexes
            .iter()
            .filter_map(|row| row.first().cloned().flatten())
            .collect();
        Ok(!names
            .iter()
            .any(|name| name == "sabalang_history_lookup")
            || !names
                .iter()
                .any(|name| name == "sabalang_reminders_due"))
    }

    // 🔐 形を変える前に退避コピーを取る（VACUUM INTO・上書きなし）
    fn backup_before_migration(
        &self,
        path: &Path,
    ) -> VmResult<()> {
        let secs = now_seconds().floor() as i64;
        let days = secs.div_euclid(86400);
        let rest = secs.rem_euclid(86400);
        let (year, month, day) = civil_from_days(days);
        let stamp = format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            year,
            month,
            day,
            rest / 3600,
            (rest % 3600) / 60,
            rest % 60
        );
        let mut dest = format!("{}.bak-{}", path.display(), stamp);
        let mut counter = 2;
        while fs::metadata(&dest).is_ok() {
            dest = format!(
                "{}.bak-{}-{}",
                path.display(),
                stamp,
                counter
            );
            counter += 1;
        }
        // 💡 パスは文字列リテラルとして埋め込むため引用符を逃がす
        let escaped = dest.replace('\'', "''");
        self.exec(&format!("VACUUM INTO '{}'", escaped))
            .map_err(|_| {
                flow_error(format!(
                    "SQLite store {} の退避コピー {} を作れません。\
                     形を変えずに止めます。",
                    path.display(),
                    dest
                ))
            })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(
                &dest,
                fs::Permissions::from_mode(0o600),
            );
        }
        Ok(())
    }

    // 💡 表の用意は1つの取引で行う（途中失敗で半端な形を残さない）
    fn create_tables_in_transaction(&self) -> VmResult<()> {
        self.exec("BEGIN IMMEDIATE")?;
        match self.create_tables() {
            Ok(()) => self.exec("COMMIT"),
            Err(flow) => {
                let _ = self.exec("ROLLBACK");
                Err(flow)
            }
        }
    }

    // 💡 Python版_create_tablesと完全互換の表を作る
    fn create_tables(&self) -> VmResult<()> {
        self.exec(
            "CREATE TABLE IF NOT EXISTS sabalang_store (\
             scope TEXT NOT NULL, scope_id TEXT NOT NULL, \
             field TEXT NOT NULL, value TEXT NOT NULL, \
             updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, \
             PRIMARY KEY (scope, scope_id, field))",
        )?;
        self.exec(
            "CREATE TABLE IF NOT EXISTS sabalang_shared_schema (\
             scope TEXT NOT NULL, field TEXT NOT NULL, \
             type_name TEXT NOT NULL, default_value TEXT NOT NULL, \
             PRIMARY KEY (scope, field))",
        )?;
        // 💡 旧Rust版の形（履歴・リマインダー）で空の表が残って
        // 💡 いたら作り直す。データがあれば消さずに明示エラー
        self.drop_legacy_table(
            "sabalang_history",
            &[
                "id",
                "name",
                "guild_id",
                "member_id",
                "data",
                "created_at",
            ],
        )?;
        self.drop_legacy_table(
            "sabalang_reminders",
            &[
                "id",
                "name",
                "due_at",
                "guild_id",
                "channel_id",
                "member_id",
                "guild_name",
                "channel_name",
                "member_name",
                "payload",
                "status",
                "created_at",
            ],
        )?;
        self.exec(
            "CREATE TABLE IF NOT EXISTS sabalang_history (\
             id INTEGER PRIMARY KEY AUTOINCREMENT, \
             name TEXT NOT NULL, guild_id TEXT NOT NULL, \
             member_id TEXT NOT NULL, data TEXT NOT NULL, \
             created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)",
        )?;
        self.exec(
            "CREATE TABLE IF NOT EXISTS sabalang_reminders (\
             id INTEGER PRIMARY KEY AUTOINCREMENT, \
             name TEXT NOT NULL, due_at REAL NOT NULL, \
             guild_id TEXT NOT NULL DEFAULT '', \
             channel_id TEXT NOT NULL DEFAULT '', \
             member_id TEXT NOT NULL DEFAULT '', \
             guild_name TEXT NOT NULL DEFAULT '', \
             channel_name TEXT NOT NULL DEFAULT '', \
             member_name TEXT NOT NULL DEFAULT '', \
             payload TEXT NOT NULL DEFAULT '{}', \
             status TEXT NOT NULL DEFAULT 'pending', \
             created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)",
        )?;
        self.ensure_columns()?;
        // 💡 索引は列追加の後で作る（旧版DBの列不足で失敗させない）
        self.exec(
            "CREATE INDEX IF NOT EXISTS sabalang_history_lookup \
             ON sabalang_history (name, guild_id, member_id, id)",
        )?;
        self.exec(
            "CREATE INDEX IF NOT EXISTS sabalang_reminders_due \
             ON sabalang_reminders (status, due_at, id)",
        )?;
        Ok(())
    }

    // 💡 表の列名一覧を読む
    fn table_columns(
        &self,
        table: &str,
    ) -> VmResult<Vec<String>> {
        let rows =
            self.query(&format!("PRAGMA table_info({})", table), &[])?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get(1).cloned().flatten())
            .collect())
    }

    // 💡 Python版と形が違う空表だけ作り直す
    fn drop_legacy_table(
        &self,
        table: &str,
        required: &[&str],
    ) -> VmResult<()> {
        let columns = self.table_columns(table)?;
        if columns.is_empty()
            || required
                .iter()
                .all(|name| columns.iter().any(|saved| saved == name))
        {
            return Ok(());
        }
        // 💡 列追加で足りる不足（旧Python版）は残して足す
        let addable = [
            "updated_at",
            "created_at",
            "guild_id",
            "channel_id",
            "member_id",
            "guild_name",
            "channel_name",
            "member_name",
            "payload",
            "status",
        ];
        if required.iter().all(|name| {
            columns.iter().any(|saved| saved == name)
                || addable.contains(name)
        }) {
            return Ok(());
        }
        let rows = self.query(
            &format!("SELECT COUNT(*) FROM {}", table),
            &[],
        )?;
        let count: i64 = rows
            .first()
            .and_then(|row| row.first().cloned().flatten())
            .and_then(|text| text.parse().ok())
            .unwrap_or(0);
        if count > 0 {
            return fail(format!(
                "storeの表 {} がPython版と違う形で、データが{}件\
                 残っています。消さずに止めるので、ファイルを退避\
                 してから再実行してください。",
                table, count
            ));
        }
        self.exec(&format!("DROP TABLE {}", table))
    }

    // 💡 旧版DBへの列追加（Python版_ensure_columns相当）
    fn ensure_columns(&self) -> VmResult<()> {
        let wanted: [(&str, &[(&str, &str)]); 3] = [
            (
                "sabalang_store",
                &[("updated_at", "TEXT NOT NULL DEFAULT ''")],
            ),
            (
                "sabalang_history",
                &[("created_at", "TEXT NOT NULL DEFAULT ''")],
            ),
            (
                "sabalang_reminders",
                &[
                    ("guild_id", "TEXT NOT NULL DEFAULT ''"),
                    ("channel_id", "TEXT NOT NULL DEFAULT ''"),
                    ("member_id", "TEXT NOT NULL DEFAULT ''"),
                    ("guild_name", "TEXT NOT NULL DEFAULT ''"),
                    ("channel_name", "TEXT NOT NULL DEFAULT ''"),
                    ("member_name", "TEXT NOT NULL DEFAULT ''"),
                    ("payload", "TEXT NOT NULL DEFAULT '{}'"),
                    ("status", "TEXT NOT NULL DEFAULT 'pending'"),
                    ("created_at", "TEXT NOT NULL DEFAULT ''"),
                ],
            ),
        ];
        for (table, columns) in wanted {
            let existing = self.table_columns(table)?;
            for (name, definition) in columns {
                if !existing.iter().any(|saved| saved == name) {
                    self.exec(&format!(
                        "ALTER TABLE {} ADD COLUMN {} {}",
                        table, name, definition
                    ))?;
                }
            }
        }
        Ok(())
    }

    // 💡 SQLiteのエラー文を読む（値は含めない）
    fn error_text(
        &self,
        err: *mut std::ffi::c_char,
    ) -> String {
        unsafe {
            let ptr = if !err.is_null() {
                err
            } else {
                (self.sqlite.errmsg)(self.db)
            };
            let text = if ptr.is_null() {
                "不明なエラー".to_string()
            } else {
                std::ffi::CStr::from_ptr(ptr)
                    .to_string_lossy()
                    .into_owned()
            };
            if !err.is_null() {
                (self.sqlite.free)(err as *mut std::ffi::c_void);
            }
            format!("SQLite storeの操作に失敗しました: {}", text)
        }
    }

    // 💡 競合（locked/busy）かどうか
    fn is_locked(rc: i32) -> bool {
        rc == 5 || rc == 6
    }

    // 💡 SQLを実行する（競合時は少し待って再試行）
    fn exec(&self, sql: &str) -> VmResult<()> {
        use std::ffi::CString;
        let c_sql = CString::new(sql).map_err(|_| {
            flow_error("storeの操作が不正です。".to_string())
        })?;
        let mut delay_ms = 20u64;
        for attempt in 0..12 {
            let mut err: *mut std::ffi::c_char =
                std::ptr::null_mut();
            let rc = unsafe {
                (self.sqlite.exec)(
                    self.db,
                    c_sql.as_ptr(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &mut err,
                )
            };
            if rc == 0 {
                return Ok(());
            }
            let message = self.error_text(err);
            if !Self::is_locked(rc) || attempt == 11 {
                return fail(message);
            }
            std::thread::sleep(std::time::Duration::from_millis(
                delay_ms,
            ));
            delay_ms = (delay_ms * 2).min(500);
        }
        unreachable!()
    }

    // 💡 値をバインドする
    fn bind(
        &self,
        stmt: *mut std::ffi::c_void,
        params: &[SqlParam],
    ) -> Result<(), i32> {
        for (index, param) in params.iter().enumerate() {
            let pos = (index + 1) as i32;
            let rc = unsafe {
                match param {
                    SqlParam::Text(text) => (self.sqlite.bind_text)(
                        stmt,
                        pos,
                        text.as_ptr() as *const std::ffi::c_char,
                        text.len() as i32,
                        (-1isize) as *mut std::ffi::c_void,
                    ),
                    SqlParam::Int(number) => {
                        (self.sqlite.bind_int)(stmt, pos, *number)
                    }
                    SqlParam::Real(number) => {
                        (self.sqlite.bind_double)(stmt, pos, *number)
                    }
                }
            };
            if rc != 0 {
                return Err(rc);
            }
        }
        Ok(())
    }

    // 💡 文を用意して1回実行し、行と変更件数を返す
    fn run(
        &self,
        sql: &str,
        params: &[SqlParam],
    ) -> VmResult<(Vec<Vec<Option<String>>>, i64)> {
        use std::ffi::CString;
        let c_sql = CString::new(sql).map_err(|_| {
            flow_error("storeの操作が不正です。".to_string())
        })?;
        let mut delay_ms = 20u64;
        for attempt in 0..12 {
            let mut stmt: *mut std::ffi::c_void =
                std::ptr::null_mut();
            let rc = unsafe {
                (self.sqlite.prepare)(
                    self.db,
                    c_sql.as_ptr(),
                    -1,
                    &mut stmt,
                    std::ptr::null_mut(),
                )
            };
            if rc != 0 {
                if Self::is_locked(rc) && attempt < 11 {
                    std::thread::sleep(
                        std::time::Duration::from_millis(delay_ms),
                    );
                    delay_ms = (delay_ms * 2).min(500);
                    continue;
                }
                return fail(self.error_text(std::ptr::null_mut()));
            }
            if let Err(rc) = self.bind(stmt, params) {
                unsafe { (self.sqlite.finalize)(stmt) };
                if Self::is_locked(rc) && attempt < 11 {
                    std::thread::sleep(
                        std::time::Duration::from_millis(delay_ms),
                    );
                    delay_ms = (delay_ms * 2).min(500);
                    continue;
                }
                return fail(self.error_text(std::ptr::null_mut()));
            }
            let mut rows: Vec<Vec<Option<String>>> = Vec::new();
            let mut failure: Option<i32> = None;
            loop {
                let rc = unsafe { (self.sqlite.step)(stmt) };
                if rc == 101 {
                    break;
                }
                if rc != 100 {
                    failure = Some(rc);
                    break;
                }
                let count =
                    unsafe { (self.sqlite.column_count)(stmt) };
                let mut row: Vec<Option<String>> = Vec::new();
                for index in 0..count {
                    let ptr = unsafe {
                        (self.sqlite.column_text)(stmt, index)
                    };
                    if ptr.is_null() {
                        row.push(None);
                    } else {
                        row.push(Some(unsafe {
                            std::ffi::CStr::from_ptr(
                                ptr as *const std::ffi::c_char,
                            )
                            .to_string_lossy()
                            .into_owned()
                        }));
                    }
                }
                rows.push(row);
            }
            let changes =
                unsafe { (self.sqlite.changes)(self.db) } as i64;
            unsafe { (self.sqlite.finalize)(stmt) };
            match failure {
                None => return Ok((rows, changes)),
                Some(rc) if Self::is_locked(rc) && attempt < 11 => {
                    std::thread::sleep(
                        std::time::Duration::from_millis(delay_ms),
                    );
                    delay_ms = (delay_ms * 2).min(500);
                }
                Some(_) => {
                    return fail(
                        self.error_text(std::ptr::null_mut()),
                    );
                }
            }
        }
        unreachable!()
    }

    // 💡 行を読む
    fn query(
        &self,
        sql: &str,
        params: &[SqlParam],
    ) -> VmResult<Vec<Vec<Option<String>>>> {
        Ok(self.run(sql, params)?.0)
    }

    // 💡 書き込んで変更件数を返す
    fn execute(
        &self,
        sql: &str,
        params: &[SqlParam],
    ) -> VmResult<i64> {
        Ok(self.run(sql, params)?.1)
    }

    // 💡 直前に挿入した行のID
    fn last_id(&self) -> i64 {
        unsafe { (self.sqlite.last_id)(self.db) }
    }
}

// 💡 接続はプロセス内で使い回す（項目ごとの開閉とDDL競合を避ける）
// 💡 読み書きは都度行うので他プロセスの変更はそのまま見える
#[cfg(any(unix, windows))]
thread_local! {
    static SQLITE_CONNS: RefCell<HashMap<PathBuf, Rc<SqliteConn>>> =
        RefCell::new(HashMap::new());
}

// 💡 キャッシュ済み接続を返す（無ければ開いて表を用意する）
#[cfg(any(unix, windows))]
fn sqlite_conn(path: &Path) -> VmResult<Rc<SqliteConn>> {
    if let Some(conn) = SQLITE_CONNS.with(|conns| {
        conns.borrow().get(path).cloned()
    }) {
        return Ok(conn);
    }
    let conn = Rc::new(SqliteConn::open(path)?);
    SQLITE_CONNS.with(|conns| {
        conns
            .borrow_mut()
            .insert(path.to_path_buf(), conn.clone());
    });
    Ok(conn)
}

// 💡 SQLite保存先の表を用意する（起動時確認）
#[cfg(any(unix, windows))]
fn sqlite_prepare(path: &Path) -> VmResult<()> {
    sqlite_conn(path).map(|_| ())
}

// 💡 store項目を1件読む（Python版get相当）
#[cfg(any(unix, windows))]
fn sqlite_get_row(
    path: &Path,
    scope: &str,
    scope_id: &str,
    field_name: &str,
) -> VmResult<Option<Value>> {
    let conn = sqlite_conn(path)?;
    let rows = conn.query(
        "SELECT value FROM sabalang_store \
         WHERE scope=? AND scope_id=? AND field=?",
        &[
            SqlParam::Text(scope.to_string()),
            SqlParam::Text(scope_id.to_string()),
            SqlParam::Text(field_name.to_string()),
        ],
    )?;
    match rows.first() {
        Some(row) => match &row[0] {
            Some(raw) => JsonParser::parse(raw).map(Some).map_err(
                |_| {
                    flow_error(format!(
                        "store の保存内容が壊れています。（{}.{}）",
                        scope, field_name
                    ))
                },
            ),
            None => Ok(None),
        },
        None => Ok(None),
    }
}

// 💡 store項目を1件書く（Python版set相当）
#[cfg(any(unix, windows))]
fn sqlite_set_row(
    path: &Path,
    scope: &str,
    scope_id: &str,
    field_name: &str,
    value: &Value,
) -> VmResult<()> {
    let conn = sqlite_conn(path)?;
    conn.execute(
        "INSERT INTO sabalang_store (scope, scope_id, field, value) \
         VALUES (?, ?, ?, ?) \
         ON CONFLICT(scope, scope_id, field) \
         DO UPDATE SET value=excluded.value, \
         updated_at=CURRENT_TIMESTAMP",
        &[
            SqlParam::Text(scope.to_string()),
            SqlParam::Text(scope_id.to_string()),
            SqlParam::Text(field_name.to_string()),
            SqlParam::Text(to_json(value).map_err(flow_error)?),
        ],
    )?;
    Ok(())
}

// 💡 store項目を1件消す（Python版delete相当）
#[cfg(any(unix, windows))]
fn sqlite_delete_row(
    path: &Path,
    scope: &str,
    scope_id: &str,
    field_name: &str,
) -> VmResult<()> {
    let conn = sqlite_conn(path)?;
    conn.execute(
        "DELETE FROM sabalang_store \
         WHERE scope=? AND scope_id=? AND field=?",
        &[
            SqlParam::Text(scope.to_string()),
            SqlParam::Text(scope_id.to_string()),
            SqlParam::Text(field_name.to_string()),
        ],
    )?;
    Ok(())
}

// 💡 保存済み項目を列挙する（Python版entries相当）
#[cfg(any(unix, windows))]
fn sqlite_entries(
    path: &Path,
    scope: &str,
    field_name: &str,
) -> VmResult<Vec<(String, Value)>> {
    let conn = sqlite_conn(path)?;
    let rows = conn.query(
        "SELECT scope_id, value FROM sabalang_store \
         WHERE scope=? AND field=?",
        &[
            SqlParam::Text(scope.to_string()),
            SqlParam::Text(field_name.to_string()),
        ],
    )?;
    let mut result: Vec<(String, Value)> = Vec::new();
    for row in rows {
        let scope_id = row[0].clone().unwrap_or_default();
        let raw = row[1].clone().unwrap_or_default();
        let value = JsonParser::parse(&raw).map_err(|_| {
            flow_error(format!(
                "store の保存内容が壊れています。（{}.{}）",
                scope, field_name
            ))
        })?;
        result.push((scope_id, value));
    }
    Ok(result)
}

// 💡 共有storeの定義を登録し、食い違いを弾く
// 💡 （Python版register_shared_schema相当。登録と検査は同じ取引）
#[cfg(any(unix, windows))]
fn sqlite_register_shared_schema(
    ir: &Value,
    path: &Path,
) -> VmResult<()> {
    let conn = sqlite_conn(path)?;
    conn.exec("BEGIN IMMEDIATE")?;
    let inner = (|| -> VmResult<()> {
        for history in list_field(ir, "histories") {
            if !bool_field(&history, "shared") {
                continue;
            }
            let name = str_field(&history, "name");
            let limit =
                field(&history, "limit").as_num().unwrap_or(0.0);
            let rows = conn.query(
                "SELECT type_name, default_value \
                 FROM sabalang_shared_schema \
                 WHERE scope=? AND field=?",
                &[
                    SqlParam::Text("history".to_string()),
                    SqlParam::Text(name.clone()),
                ],
            )?;
            match rows.first() {
                None => {
                    conn.execute(
                        "INSERT INTO sabalang_shared_schema \
                         (scope, field, type_name, default_value) \
                         VALUES (?, ?, ?, ?)",
                        &[
                            SqlParam::Text("history".to_string()),
                            SqlParam::Text(name),
                            SqlParam::Text("history".to_string()),
                            SqlParam::Text(format_number(limit)),
                        ],
                    )?;
                }
                Some(row) => {
                    let registered_type =
                        row[0].clone().unwrap_or_default();
                    let registered_limit: f64 = row[1]
                        .clone()
                        .unwrap_or_default()
                        .parse()
                        .map_err(|_| {
                            flow_error(format!(
                                "共有履歴の登録済み定義が\
                                 壊れています。（{}）",
                                name
                            ))
                        })?;
                    if registered_type != "history"
                        || registered_limit != limit
                    {
                        return fail(format!(
                            "共有履歴 {} の limit が、共有先に登録済みの\
                             定義と合いません（登録済み: limit {} / \
                             このBot: limit {}）。共有するBot同士で \
                             limit をそろえてください。",
                            name,
                            format_number(registered_limit),
                            format_number(limit)
                        ));
                    }
                }
            }
        }
        for def in store_field_defs(ir) {
            if !bool_field(&def, "shared") {
                continue;
            }
            let scope = str_field(&def, "scope");
            let name = str_field(&def, "name");
            let type_name = str_field(&def, "type");
            let default = field(&def, "default");
            let rows = conn.query(
                "SELECT type_name, default_value \
                 FROM sabalang_shared_schema \
                 WHERE scope=? AND field=?",
                &[
                    SqlParam::Text(scope.clone()),
                    SqlParam::Text(name.clone()),
                ],
            )?;
            match rows.first() {
                None => {
                    conn.execute(
                        "INSERT INTO sabalang_shared_schema \
                         (scope, field, type_name, default_value) \
                         VALUES (?, ?, ?, ?)",
                        &[
                            SqlParam::Text(scope),
                            SqlParam::Text(name),
                            SqlParam::Text(type_name),
                            SqlParam::Text(
                                to_json(&default)
                                    .map_err(flow_error)?,
                            ),
                        ],
                    )?;
                }
                Some(row) => {
                    let registered_type =
                        row[0].clone().unwrap_or_default();
                    let registered_default = JsonParser::parse(
                        &row[1].clone().unwrap_or_default(),
                    )
                    .map_err(|_| {
                        flow_error(format!(
                            "共有storeの登録済み定義が\
                             壊れています。（{}.{}）",
                            scope, name
                        ))
                    })?;
                    if registered_type != type_name
                        || !registered_default.deep_eq(&default)
                    {
                        return fail(format!(
                            "共有store {}.{} の定義が、共有先に\
                             登録済みの定義と合いません（登録済み: {} \
                             default {} / このBot: {} default {}）。\
                             共有するBot同士で型と default を\
                             そろえてください。",
                            scope,
                            name,
                            registered_type,
                            to_json(&registered_default)
                                .unwrap_or_default(),
                            type_name,
                            to_json(&default).unwrap_or_default()
                        ));
                    }
                }
            }
        }
        Ok(())
    })();
    match inner {
        Ok(()) => conn.exec("COMMIT"),
        Err(flow) => {
            let _ = conn.exec("ROLLBACK");
            Err(flow)
        }
    }
}

// 💡 履歴へ追記して間引く（Python版append_history相当）
#[cfg(any(unix, windows))]
fn sqlite_append_history(
    path: &Path,
    name: &str,
    guild_id: &str,
    member_id: &str,
    data: &Value,
    limit: i64,
    created_at: &str,
) -> VmResult<Value> {
    let conn = sqlite_conn(path)?;
    conn.exec("BEGIN IMMEDIATE")?;
    let inner = (|| -> VmResult<i64> {
        conn.execute(
            "INSERT INTO sabalang_history \
             (name, guild_id, member_id, data, created_at) \
             VALUES (?, ?, ?, ?, ?)",
            &[
                SqlParam::Text(name.to_string()),
                SqlParam::Text(guild_id.to_string()),
                SqlParam::Text(member_id.to_string()),
                SqlParam::Text(
                    to_json(data).map_err(flow_error)?,
                ),
                SqlParam::Text(created_at.to_string()),
            ],
        )?;
        let record_id = conn.last_id();
        conn.execute(
            "DELETE FROM sabalang_history WHERE name=? \
             AND guild_id=? AND id NOT IN (\
             SELECT id FROM sabalang_history WHERE name=? \
             AND guild_id=? ORDER BY id DESC LIMIT ?)",
            &[
                SqlParam::Text(name.to_string()),
                SqlParam::Text(guild_id.to_string()),
                SqlParam::Text(name.to_string()),
                SqlParam::Text(guild_id.to_string()),
                SqlParam::Int(limit),
            ],
        )?;
        Ok(record_id)
    })();
    let record_id = match inner {
        Ok(id) => {
            conn.exec("COMMIT")?;
            id
        }
        Err(flow) => {
            let _ = conn.exec("ROLLBACK");
            return Err(flow);
        }
    };
    let record = Value::empty_object();
    for (key, value) in data.entries() {
        record.set(&key, value.deep_clone());
    }
    record.set("id", Value::Num(record_id as f64));
    record.set("guild_id", Value::Str(guild_id.to_string()));
    record.set("member_id", Value::Str(member_id.to_string()));
    record.set("created_at", Value::Str(created_at.to_string()));
    Ok(record)
}

// 💡 履歴を新しい順に読む（Python版list_history相当）
#[cfg(any(unix, windows))]
fn sqlite_list_history(
    path: &Path,
    name: &str,
    guild_id: &str,
    member_id: Option<&str>,
    limit: i64,
) -> VmResult<Vec<Value>> {
    let conn = sqlite_conn(path)?;
    let mut sql = "SELECT id, guild_id, member_id, data, created_at \
                   FROM sabalang_history WHERE name=? AND guild_id=?"
        .to_string();
    let mut params = vec![
        SqlParam::Text(name.to_string()),
        SqlParam::Text(guild_id.to_string()),
    ];
    if let Some(member_id) = member_id {
        sql.push_str(" AND member_id=?");
        params.push(SqlParam::Text(member_id.to_string()));
    }
    sql.push_str(" ORDER BY id DESC LIMIT ?");
    params.push(SqlParam::Int(limit));
    let rows = conn.query(&sql, &params)?;
    let mut result: Vec<Value> = Vec::new();
    for row in rows {
        let data = JsonParser::parse(
            &row[3].clone().unwrap_or_default(),
        )
        .map_err(|_| {
            flow_error(format!(
                "履歴 {} の保存内容が壊れています。",
                name
            ))
        })?;
        let record = Value::empty_object();
        for (key, value) in data.entries() {
            record.set(&key, value);
        }
        let id: f64 = row[0]
            .clone()
            .unwrap_or_default()
            .parse()
            .unwrap_or(0.0);
        record.set("id", Value::Num(id));
        record.set(
            "guild_id",
            Value::Str(row[1].clone().unwrap_or_default()),
        );
        record.set(
            "member_id",
            Value::Str(row[2].clone().unwrap_or_default()),
        );
        record.set(
            "created_at",
            Value::Str(row[4].clone().unwrap_or_default()),
        );
        result.push(record);
    }
    Ok(result)
}

// 💡 履歴の件数を数える（Python版count_history相当）
#[cfg(any(unix, windows))]
fn sqlite_count_history(
    path: &Path,
    name: &str,
    guild_id: &str,
    member_id: Option<&str>,
) -> VmResult<i64> {
    let conn = sqlite_conn(path)?;
    let mut sql = "SELECT COUNT(*) FROM sabalang_history \
                   WHERE name=? AND guild_id=?"
        .to_string();
    let mut params = vec![
        SqlParam::Text(name.to_string()),
        SqlParam::Text(guild_id.to_string()),
    ];
    if let Some(member_id) = member_id {
        sql.push_str(" AND member_id=?");
        params.push(SqlParam::Text(member_id.to_string()));
    }
    let rows = conn.query(&sql, &params)?;
    Ok(rows
        .first()
        .and_then(|row| row.first().cloned().flatten())
        .and_then(|text| text.parse().ok())
        .unwrap_or(0))
}

// 💡 リマインダー行をレコードへそろえる
#[cfg(any(unix, windows))]
fn reminder_row_record(row: &[Option<String>]) -> Value {
    let text = |index: usize| -> String {
        row.get(index).cloned().flatten().unwrap_or_default()
    };
    let payload = JsonParser::parse(&text(9))
        .unwrap_or_else(|_| Value::empty_object());
    let record = Value::empty_object();
    record.set("id", Value::Str(text(0)));
    record.set("name", Value::Str(text(1)));
    record.set(
        "due_at",
        Value::Num(text(2).parse().unwrap_or(0.0)),
    );
    record.set("guild_id", Value::Str(text(3)));
    record.set("channel_id", Value::Str(text(4)));
    record.set("member_id", Value::Str(text(5)));
    record.set("guild_name", Value::Str(text(6)));
    record.set("channel_name", Value::Str(text(7)));
    record.set("member_name", Value::Str(text(8)));
    record.set(
        "payload",
        if payload.is_object() {
            payload
        } else {
            Value::empty_object()
        },
    );
    record.set("status", Value::Str(text(10)));
    record.set("created_at", Value::Str(text(11)));
    record
}

// 💡 未実行リマインダーを読む（Python版list_reminders相当）
#[cfg(any(unix, windows))]
fn sqlite_list_reminders(path: &Path) -> VmResult<Vec<Value>> {
    let conn = sqlite_conn(path)?;
    let rows = conn.query(
        "SELECT id, name, due_at, guild_id, channel_id, member_id, \
         guild_name, channel_name, member_name, payload, status, \
         created_at FROM sabalang_reminders \
         WHERE status='pending' ORDER BY due_at, id",
        &[],
    )?;
    Ok(rows.iter().map(|row| reminder_row_record(row)).collect())
}

// 💡 リマインダーを1件入れる（Python版schedule_reminder相当）
#[cfg(any(unix, windows))]
fn sqlite_insert_reminder(
    path: &Path,
    row: &Value,
) -> VmResult<String> {
    let conn = sqlite_conn(path)?;
    conn.execute(
        "INSERT INTO sabalang_reminders (name, due_at, guild_id, \
         channel_id, member_id, guild_name, channel_name, \
         member_name, payload, status, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending', ?)",
        &[
            SqlParam::Text(str_field(row, "name")),
            SqlParam::Real(
                field(row, "due_at").as_num().unwrap_or(0.0),
            ),
            SqlParam::Text(str_field(row, "guild_id")),
            SqlParam::Text(str_field(row, "channel_id")),
            SqlParam::Text(str_field(row, "member_id")),
            SqlParam::Text(str_field(row, "guild_name")),
            SqlParam::Text(str_field(row, "channel_name")),
            SqlParam::Text(str_field(row, "member_name")),
            SqlParam::Text(
                to_json(&field(row, "payload"))
                    .map_err(flow_error)?,
            ),
            SqlParam::Text(str_field(row, "created_at")),
        ],
    )?;
    Ok(conn.last_id().to_string())
}

// 💡 リマインダーを取り消す（Python版cancel_reminder相当）
#[cfg(any(unix, windows))]
fn sqlite_cancel_reminder(
    path: &Path,
    reminder_id: &str,
    guild_id: Option<&str>,
    member_id: Option<&str>,
) -> VmResult<bool> {
    let conn = sqlite_conn(path)?;
    let mut sql = "UPDATE sabalang_reminders \
                   SET status='cancelled' \
                   WHERE id=? AND status='pending'"
        .to_string();
    let mut params = vec![match reminder_id.parse::<i64>() {
        Ok(id) => SqlParam::Int(id),
        Err(_) => SqlParam::Text(reminder_id.to_string()),
    }];
    if let Some(guild_id) = guild_id {
        sql.push_str(" AND guild_id=?");
        params.push(SqlParam::Text(guild_id.to_string()));
    }
    if let Some(member_id) = member_id {
        sql.push_str(" AND member_id=?");
        params.push(SqlParam::Text(member_id.to_string()));
    }
    Ok(conn.execute(&sql, &params)? > 0)
}

// 💡 実行済みリマインダーを落とす（未実行の分だけ）
#[cfg(any(unix, windows))]
fn sqlite_finish_reminders(
    path: &Path,
    ids: &[String],
) -> VmResult<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let conn = sqlite_conn(path)?;
    let placeholders = ids
        .iter()
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(",");
    let params: Vec<SqlParam> = ids
        .iter()
        .map(|id| match id.parse::<i64>() {
            Ok(number) => SqlParam::Int(number),
            Err(_) => SqlParam::Text(id.clone()),
        })
        .collect();
    // 💡 完了付けと掃除は1つの取引で行う
    conn.exec("BEGIN IMMEDIATE")?;
    let inner = (|| -> VmResult<()> {
        conn.execute(
            &format!(
                "UPDATE sabalang_reminders SET status='done' \
                 WHERE status='pending' AND id IN ({})",
                placeholders
            ),
            &params,
        )?;
        // 💡 古い実行済み・取消済みは掃除する（Python版claim相当）
        conn.execute(
            "DELETE FROM sabalang_reminders \
             WHERE status!='pending' AND due_at<?",
            &[SqlParam::Real(now_seconds() - 7.0 * 86400.0)],
        )?;
        Ok(())
    })();
    match inner {
        Ok(()) => conn.exec("COMMIT"),
        Err(flow) => {
            let _ = conn.exec("ROLLBACK");
            Err(flow)
        }
    }
}

// 💡 期限切れを落とす（Python版drop_overdue_reminders相当）
#[cfg(any(unix, windows))]
fn sqlite_drop_overdue_reminders(
    path: &Path,
    now: f64,
) -> VmResult<()> {
    let conn = sqlite_conn(path)?;
    conn.execute(
        "UPDATE sabalang_reminders SET status='skipped' \
         WHERE status='pending' AND due_at<=?",
        &[SqlParam::Real(now)],
    )?;
    Ok(())
}

// 💡 SQLiteが使えない環境ではSQLiteを使えない旨を明示する
#[cfg(not(any(unix, windows)))]
fn sqlite_unavailable<T>() -> VmResult<T> {
    fail(
        "SQLite storeはこのビルドでは使えません。JSON保存先を\
         使ってください。（黙ってJSONへは切り替えません）"
            .to_string(),
    )
}

// 💡 SQLiteが使えない環境向けの受け口（表の用意）
#[cfg(not(any(unix, windows)))]
fn sqlite_prepare(_path: &Path) -> VmResult<()> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（項目の読み取り）
#[cfg(not(any(unix, windows)))]
fn sqlite_get_row(
    _path: &Path,
    _scope: &str,
    _scope_id: &str,
    _field_name: &str,
) -> VmResult<Option<Value>> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（項目の書き込み）
#[cfg(not(any(unix, windows)))]
fn sqlite_set_row(
    _path: &Path,
    _scope: &str,
    _scope_id: &str,
    _field_name: &str,
    _value: &Value,
) -> VmResult<()> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（項目の削除）
#[cfg(not(any(unix, windows)))]
fn sqlite_delete_row(
    _path: &Path,
    _scope: &str,
    _scope_id: &str,
    _field_name: &str,
) -> VmResult<()> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（項目の列挙）
#[cfg(not(any(unix, windows)))]
fn sqlite_entries(
    _path: &Path,
    _scope: &str,
    _field_name: &str,
) -> VmResult<Vec<(String, Value)>> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（共有定義の登録）
#[cfg(not(any(unix, windows)))]
fn sqlite_register_shared_schema(
    _ir: &Value,
    _path: &Path,
) -> VmResult<()> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（履歴の追記）
#[cfg(not(any(unix, windows)))]
fn sqlite_append_history(
    _path: &Path,
    _name: &str,
    _guild_id: &str,
    _member_id: &str,
    _data: &Value,
    _limit: i64,
    _created_at: &str,
) -> VmResult<Value> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（履歴の読み取り）
#[cfg(not(any(unix, windows)))]
fn sqlite_list_history(
    _path: &Path,
    _name: &str,
    _guild_id: &str,
    _member_id: Option<&str>,
    _limit: i64,
) -> VmResult<Vec<Value>> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（履歴の件数）
#[cfg(not(any(unix, windows)))]
fn sqlite_count_history(
    _path: &Path,
    _name: &str,
    _guild_id: &str,
    _member_id: Option<&str>,
) -> VmResult<i64> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（リマインダーの読み取り）
#[cfg(not(any(unix, windows)))]
fn sqlite_list_reminders(_path: &Path) -> VmResult<Vec<Value>> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（リマインダーの追加）
#[cfg(not(any(unix, windows)))]
fn sqlite_insert_reminder(
    _path: &Path,
    _row: &Value,
) -> VmResult<String> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（リマインダーの取消）
#[cfg(not(any(unix, windows)))]
fn sqlite_cancel_reminder(
    _path: &Path,
    _reminder_id: &str,
    _guild_id: Option<&str>,
    _member_id: Option<&str>,
) -> VmResult<bool> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（リマインダーの完了）
#[cfg(not(any(unix, windows)))]
fn sqlite_finish_reminders(
    _path: &Path,
    _ids: &[String],
) -> VmResult<()> {
    sqlite_unavailable()
}

// 💡 SQLiteが使えない環境向けの受け口（期限切れの破棄）
#[cfg(not(any(unix, windows)))]
fn sqlite_drop_overdue_reminders(
    _path: &Path,
    _now: f64,
) -> VmResult<()> {
    sqlite_unavailable()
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
// 💡 宣言した型どおりのダミー値にする（偽Discordの
// 💡 dummyOptionsと同じ。数値へ文字列を渡して落ちないように）
fn dry_run_options(command: &Value, context: &Value) -> Value {
    let options = Value::empty_object();
    for option in list_field(command, "options") {
        if !bool_field(&option, "required") {
            continue;
        }
        let choices = list_field(&option, "choices");
        let value = if let Some(choice) = choices.first() {
            field(choice, "value")
        } else {
            match str_field(&option, "type").as_str() {
                "string" => {
                    let mut text = "テスト".to_string();
                    if let Some(minimum) =
                        field(&option, "min_length").as_num()
                    {
                        while (text.chars().count() as f64) < minimum
                        {
                            text.push('あ');
                        }
                    }
                    if let Some(maximum) =
                        field(&option, "max_length").as_num()
                    {
                        text = text
                            .chars()
                            .take(maximum.max(0.0) as usize)
                            .collect();
                    }
                    Value::Str(text)
                }
                "number" | "integer" => {
                    let mut number = 1.0;
                    if let Some(minimum) =
                        field(&option, "minimum").as_num()
                    {
                        number = minimum;
                    }
                    if let Some(maximum) =
                        field(&option, "maximum").as_num()
                    {
                        if number > maximum {
                            number = maximum;
                        }
                    }
                    if str_field(&option, "type") == "integer" {
                        number = number.trunc();
                    }
                    Value::Num(number)
                }
                "boolean" => Value::Bool(false),
                "channel" | "text_channel" => {
                    field(context, "channel")
                }
                "voice_channel" => {
                    field(&field(context, "member"), "voice_channel")
                }
                "role" => list_field(&field(context, "guild"), "roles")
                    .into_iter()
                    .next()
                    .unwrap_or(Value::Null),
                "mentionable" => {
                    let member = field(context, "member");
                    Value::object(vec![
                        ("id".to_string(), field(&member, "id")),
                        ("name".to_string(), field(&member, "name")),
                        (
                            "mention".to_string(),
                            field(&member, "mention"),
                        ),
                        (
                            "kind".to_string(),
                            Value::Str("member".to_string()),
                        ),
                        ("target".to_string(), member),
                    ])
                }
                "attachment" => {
                    let extensions =
                        list_field(&option, "extensions");
                    let extension = extensions
                        .first()
                        .map(to_text)
                        .filter(|ext| !ext.is_empty())
                        .unwrap_or_else(|| "png".to_string());
                    let mut size = 1024.0;
                    if let Some(maximum) =
                        field(&option, "max_size").as_num()
                    {
                        if size > maximum {
                            size = maximum;
                        }
                    }
                    let filename = format!("test.{}", extension);
                    Value::object(vec![
                        (
                            "id".to_string(),
                            Value::Str(
                                "dry-run-attachment".to_string(),
                            ),
                        ),
                        (
                            "name".to_string(),
                            Value::Str(filename.clone()),
                        ),
                        ("filename".to_string(), Value::Str(filename)),
                        ("url".to_string(), Value::Str(String::new())),
                        ("size".to_string(), Value::Num(size)),
                        ("spoiler".to_string(), Value::Bool(false)),
                    ])
                }
                // 💡 member / user は文脈のメンバーを渡す
                _ => field(context, "member"),
            }
        };
        options.set(&str_field(&option, "name"), value);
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
        // 💡 選択件数・一覧・IDも偽Discordと同じ形で渡す
        component_context
            .set("selected_count", Value::Num(1.0));
        component_context.set(
            "selected_items",
            Value::list(vec![Value::Str("テスト".to_string())]),
        );
        component_context.set(
            "selected_ids",
            Value::list(vec![Value::Str("テスト".to_string())]),
        );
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
            let kind = str_field(&modal_field, "kind");
            if kind.is_empty() || kind == "text" {
                let value = if [
                    "capacity", "count", "number", "amount",
                ]
                .iter()
                .any(|suffix| name.ends_with(suffix))
                {
                    "1"
                } else {
                    "テスト"
                };
                values.set(&name, Value::Str(value.to_string()));
                continue;
            }
            // 💡 選択・ファイル系は偽Discordと同じく
            // 💡 <名前>_values の一覧と単体値の両方を渡す
            let item = match kind.as_str() {
                "select" => list_field(&modal_field, "options")
                    .first()
                    .map(|option| {
                        field(&field(option, "value"), "value")
                    })
                    .filter(|value| {
                        !matches!(value, Value::Null)
                    })
                    .unwrap_or_else(|| {
                        Value::Str("テスト".to_string())
                    }),
                "user_select" => field(&context, "member"),
                "role_select" => {
                    list_field(&field(&context, "guild"), "roles")
                        .into_iter()
                        .next()
                        .unwrap_or(Value::Null)
                }
                "channel_select" => field(&context, "channel"),
                "mentionable_select" => {
                    let member = field(&context, "member");
                    Value::object(vec![
                        ("id".to_string(), field(&member, "id")),
                        ("name".to_string(), field(&member, "name")),
                        (
                            "mention".to_string(),
                            field(&member, "mention"),
                        ),
                        (
                            "kind".to_string(),
                            Value::Str("member".to_string()),
                        ),
                        ("target".to_string(), member),
                    ])
                }
                "file_upload" => {
                    let extensions =
                        list_field(&modal_field, "extensions");
                    let extension = extensions
                        .first()
                        .map(to_text)
                        .filter(|ext| !ext.is_empty())
                        .unwrap_or_else(|| "png".to_string());
                    let filename = format!("test.{}", extension);
                    Value::object(vec![
                        (
                            "id".to_string(),
                            Value::Str(
                                "dry-run-attachment".to_string(),
                            ),
                        ),
                        (
                            "name".to_string(),
                            Value::Str(filename.clone()),
                        ),
                        ("filename".to_string(), Value::Str(filename)),
                        ("url".to_string(), Value::Str(String::new())),
                        ("size".to_string(), Value::Num(1024.0)),
                        ("spoiler".to_string(), Value::Bool(false)),
                    ])
                }
                _ => Value::Str("テスト".to_string()),
            };
            let max_values = field(&modal_field, "max_values")
                .as_num()
                .unwrap_or(1.0);
            values.set(
                &format!("{}_values", name),
                Value::list(vec![item.clone()]),
            );
            if max_values == 1.0 {
                values.set(&name, item);
            } else {
                values.set(&name, Value::list(vec![item]));
            }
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

// 📌 store系P0の回帰テスト
// 🧪 Python版DB互換・共有store競合・session/history永続化
#[cfg(all(test, unix))]
mod store_p0_tests {
    use super::*;

    // 🧪 テスト用の一時フォルダを作る
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "saba-store-p0-{}-{}-{}",
            name,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("一時フォルダを作れる");
        dir
    }

    // 🧪 テスト用IRを作る（コマンドは名前と本文の組）
    fn make_ir(
        commands: &[(&str, &str)],
        stores: &str,
        histories: &str,
        reminders: &str,
    ) -> Value {
        let command_json: Vec<String> = commands
            .iter()
            .map(|(name, body)| {
                format!(
                    "{{\"name\":\"{}\",\"path\":[\"{}\"],\
                     \"options\":[],\"body\":{}}}",
                    name, name, body
                )
            })
            .collect();
        JsonParser::parse(&format!(
            "{{\"format\":\"sabalang-ir\",\"version\":5,\
             \"bot\":{{\"name\":\"t\",\"intents\":[\"guilds\"],\
             \"timezone\":\"Asia/Tokyo\",\
             \"reminder_restart\":\"fire\",\
             \"env_allow\":[\"TEST_IDS\"],\
             \"env_override\":[\"TEST_IDS\"]}},\
             \"handlers\":[],\"commands\":[{}],\"stores\":{},\
             \"command_groups\":[],\"schedules\":[],\"modals\":[],\
             \"context_menus\":[],\"prefix_commands\":[],\
             \"reminders\":{},\"histories\":{},\"functions\":[]}}",
            command_json.join(","),
            stores,
            reminders,
            histories
        ))
        .expect("テストIRを読める")
    }

    // 🧪 ログ出力の文字列一覧を取り出す
    fn log_texts(vm: &Vm) -> Vec<String> {
        vm.actions
            .iter()
            .filter(|action| str_field(action, "kind") == "log")
            .map(|action| str_field(action, "text"))
            .collect()
    }

    // 🧪 guild_store項目への代入文を作る
    fn assign(field_name: &str, op: &str, value: &str) -> String {
        format!(
            "{{\"op\":\"assign_property\",\"target\":\
             {{\"kind\":\"var\",\"name\":\"guild_store\"}},\
             \"name\":\"{}\",\"assign_op\":\"{}\",\"value\":\
             {{\"kind\":\"literal\",\"value\":{}}}}}",
            field_name, op, value
        )
    }

    // 🧪 guild_store項目のログ文を作る
    fn log_field(field_name: &str) -> String {
        format!(
            "{{\"op\":\"log\",\"value\":{{\"kind\":\"template\",\
             \"parts\":[{{\"kind\":\"property\",\"name\":\"{}\",\
             \"target\":{{\"kind\":\"var\",\
             \"name\":\"guild_store\"}}}}]}}}}",
            field_name
        )
    }

    const STORES: &str = "[{\"scope\":\"guild\",\"fields\":[\
        {\"name\":\"counter\",\"type\":\"number\",\"default\":0,\
         \"has_default\":true,\"shared\":false},\
        {\"name\":\"shared_a\",\"type\":\"number\",\"default\":0,\
         \"has_default\":true,\"shared\":true},\
        {\"name\":\"shared_b\",\"type\":\"number\",\"default\":0,\
         \"has_default\":true,\"shared\":true}]}]";

    // 🧪 Python版が作った形のDBを開けて、書き戻しも互換なこと
    #[test]
    fn python_db_compat() {
        let dir = temp_dir("python-compat");
        let private = dir.join("private.db");
        let shared = dir.join("shared.db");
        // 🧪 Python版store.pyのDDLで既存DBを用意する
        for path in [&private, &shared] {
            let conn = SqliteConn::open(path).expect("開ける");
            conn.exec(
                "INSERT INTO sabalang_store \
                 (scope, scope_id, field, value) VALUES \
                 ('guild', 'dry-run-guild', 'counter', '41')",
            )
            .expect("入る");
        }
        {
            let conn = SqliteConn::open(&shared).expect("開ける");
            conn.execute(
                "INSERT INTO sabalang_store \
                 (scope, scope_id, field, value) VALUES \
                 (?, ?, ?, ?)",
                &[
                    SqlParam::Text("guild".to_string()),
                    SqlParam::Text("dry-run-guild".to_string()),
                    SqlParam::Text("shared_a".to_string()),
                    SqlParam::Text("7".to_string()),
                ],
            )
            .expect("入る");
            conn.execute(
                "INSERT INTO sabalang_history \
                 (name, guild_id, member_id, data, created_at) \
                 VALUES (?, ?, ?, ?, ?)",
                &[
                    SqlParam::Text("game_logs".to_string()),
                    SqlParam::Text("dry-run-guild".to_string()),
                    SqlParam::Text("dry-run-member".to_string()),
                    SqlParam::Text(
                        "{\"game\":\"dice\",\"score\":3}"
                            .to_string(),
                    ),
                    SqlParam::Text(
                        "2026-01-01T00:00:00+00:00".to_string(),
                    ),
                ],
            )
            .expect("入る");
            conn.execute(
                "INSERT INTO sabalang_shared_schema \
                 (scope, field, type_name, default_value) \
                 VALUES (?, ?, ?, ?)",
                &[
                    SqlParam::Text("guild".to_string()),
                    SqlParam::Text("shared_a".to_string()),
                    SqlParam::Text("number".to_string()),
                    SqlParam::Text("0".to_string()),
                ],
            )
            .expect("入る");
        }
        let body = format!(
            "[{},{},{},\
             {{\"op\":\"expr\",\"value\":{{\"kind\":\"call\",\
              \"name\":\"append_record\",\"args\":[\
              {{\"kind\":\"literal\",\"value\":\"game_logs\"}},\
              {{\"kind\":\"var\",\"name\":\"member\"}},\
              {{\"kind\":\"record\",\"items\":\
               [[\"game\",{{\"kind\":\"literal\",\
                 \"value\":\"slot\"}}]]}}]}}}}]",
            log_field("counter"),
            assign("counter", "+=", "1"),
            log_field("shared_a")
        );
        let ir = make_ir(
            &[("test", &body)],
            STORES,
            "[{\"name\":\"game_logs\",\"limit\":100,\
              \"shared\":true}]",
            "[]",
        );
        let mut vm = Vm::new_with_shared(
            ir,
            Some(private.clone()),
            Some(shared.clone()),
        )
        .expect("Python版DBを開ける");
        vm.run_command(
            "test",
            &Value::empty_object(),
            &dry_run_context(),
        )
        .expect("実行できる");
        assert_eq!(log_texts(&vm), vec!["41", "7"]);
        // 🧪 書き戻しがPython版の表・列のままであること
        let counter = sqlite_get_row(
            &private,
            "guild",
            "dry-run-guild",
            "counter",
        )
        .expect("読める")
        .expect("ある");
        assert_eq!(counter.as_num(), Some(42.0));
        let history = sqlite_list_history(
            &shared,
            "game_logs",
            "dry-run-guild",
            None,
            5,
        )
        .expect("履歴を読める");
        assert_eq!(history.len(), 2);
        assert_eq!(str_field(&history[0], "game"), "slot");
        assert_eq!(str_field(&history[1], "game"), "dice");
        assert_eq!(
            str_field(&history[1], "created_at"),
            "2026-01-01T00:00:00+00:00"
        );
        // 🧪 表の列がPython版と一致すること
        let conn = SqliteConn::open(&shared).expect("開ける");
        assert_eq!(
            conn.table_columns("sabalang_history")
                .expect("列を読める"),
            vec![
                "id",
                "name",
                "guild_id",
                "member_id",
                "data",
                "created_at"
            ]
        );
        assert_eq!(
            conn.table_columns("sabalang_reminders")
                .expect("列を読める"),
            vec![
                "id",
                "name",
                "due_at",
                "guild_id",
                "channel_id",
                "member_id",
                "guild_name",
                "channel_name",
                "member_name",
                "payload",
                "status",
                "created_at"
            ]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    // 🧪 旧Rust版の空表が残っていても起動できること
    #[test]
    fn legacy_rust_tables_recreated() {
        let dir = temp_dir("legacy");
        let private = dir.join("private.db");
        {
            let conn = SqliteConn::open(&private).expect("開ける");
            conn.exec("DROP TABLE sabalang_history")
                .expect("落とせる");
            conn.exec(
                "CREATE TABLE sabalang_history(\
                 id INTEGER PRIMARY KEY AUTOINCREMENT, \
                 scope TEXT NOT NULL, scope_id TEXT NOT NULL, \
                 field TEXT NOT NULL, value TEXT NOT NULL, \
                 created_at TEXT NOT NULL \
                 DEFAULT CURRENT_TIMESTAMP)",
            )
            .expect("旧形を作れる");
            conn.exec("DROP TABLE sabalang_reminders")
                .expect("落とせる");
            conn.exec(
                "CREATE TABLE sabalang_reminders(\
                 id TEXT PRIMARY KEY, name TEXT NOT NULL, \
                 args TEXT NOT NULL, due_at TEXT NOT NULL, \
                 context TEXT NOT NULL, \
                 created_at TEXT NOT NULL \
                 DEFAULT CURRENT_TIMESTAMP)",
            )
            .expect("旧形を作れる");
        }
        let ir = make_ir(&[("test", "[]")], STORES, "[]", "[]");
        let _vm = Vm::new_with_shared(ir, Some(private.clone()), None)
            .expect("旧形の空表でも開ける");
        let conn = SqliteConn::open(&private).expect("開ける");
        assert!(conn
            .table_columns("sabalang_history")
            .expect("列を読める")
            .contains(&"data".to_string()));
        assert!(conn
            .table_columns("sabalang_reminders")
            .expect("列を読める")
            .contains(&"payload".to_string()));
        let _ = fs::remove_dir_all(&dir);
    }

    // 🧪 共有storeで古い値の上書きが起きず、変更が見えること
    #[test]
    fn shared_store_no_stale_overwrite() {
        let dir = temp_dir("shared");
        let shared = dir.join("shared.db");
        let commands: Vec<(&str, String)> = vec![
            ("set_a", format!("[{}]", assign("shared_a", "=", "1"))),
            ("set_b", format!("[{}]", assign("shared_b", "=", "2"))),
            (
                "read",
                format!(
                    "[{},{},\
                     {{\"op\":\"log\",\"value\":\
                      {{\"kind\":\"template\",\"parts\":\
                       [{{\"kind\":\"call\",\"name\":\"env_list\",\
                         \"args\":[{{\"kind\":\"literal\",\
                          \"value\":\"TEST_IDS\"}}]}}]}}}}]",
                    log_field("shared_a"),
                    log_field("shared_b")
                ),
            ),
            (
                "env_add",
                "[{\"op\":\"expr\",\"value\":{\"kind\":\"call\",\
                  \"name\":\"env_list_add\",\"args\":[\
                  {\"kind\":\"literal\",\"value\":\"TEST_IDS\"},\
                  {\"kind\":\"literal\",\"value\":\"from-a\"}]}}]"
                    .to_string(),
            ),
            (
                "env_add_b",
                "[{\"op\":\"expr\",\"value\":{\"kind\":\"call\",\
                  \"name\":\"env_list_add\",\"args\":[\
                  {\"kind\":\"literal\",\"value\":\"TEST_IDS\"},\
                  {\"kind\":\"literal\",\"value\":\"from-b\"}]}}]"
                    .to_string(),
            ),
        ];
        let command_refs: Vec<(&str, &str)> = commands
            .iter()
            .map(|(name, body)| (*name, body.as_str()))
            .collect();
        // 🧪 2プロセス相当を同時に生かしたまま交互に書く
        let mut vm_a = Vm::new_with_shared(
            make_ir(&command_refs, STORES, "[]", "[]"),
            Some(dir.join("a.db")),
            Some(shared.clone()),
        )
        .expect("Aを開ける");
        let mut vm_b = Vm::new_with_shared(
            make_ir(&command_refs, STORES, "[]", "[]"),
            Some(dir.join("b.db")),
            Some(shared.clone()),
        )
        .expect("Bを開ける");
        let context = dry_run_context();
        let options = Value::empty_object();
        vm_a.run_command("set_a", &options, &context)
            .expect("Aが書ける");
        vm_b.run_command("set_b", &options, &context)
            .expect("Bが書ける");
        vm_a.run_command("env_add", &options, &context)
            .expect("Aがenvを足せる");
        vm_b.run_command("env_add_b", &options, &context)
            .expect("Bがenvを足せる");
        // 🧪 どちらから読んでも両方の変更が見えること
        vm_a.actions.clear();
        vm_a.run_command("read", &options, &context)
            .expect("Aが読める");
        assert_eq!(
            log_texts(&vm_a),
            vec!["1", "2", "from-a,from-b"]
        );
        vm_b.actions.clear();
        vm_b.run_command("read", &options, &context)
            .expect("Bが読める");
        assert_eq!(
            log_texts(&vm_b),
            vec!["1", "2", "from-a,from-b"]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    // 🧪 共有定義の食い違いを起動時に弾くこと
    #[test]
    fn shared_schema_mismatch_rejected() {
        let dir = temp_dir("schema");
        let shared = dir.join("shared.db");
        let _vm = Vm::new_with_shared(
            make_ir(&[("test", "[]")], STORES, "[]", "[]"),
            Some(dir.join("a.db")),
            Some(shared.clone()),
        )
        .expect("先に登録できる");
        let other_stores = "[{\"scope\":\"guild\",\"fields\":[\
            {\"name\":\"shared_a\",\"type\":\"number\",\
             \"default\":99,\"has_default\":true,\
             \"shared\":true}]}]";
        let result = Vm::new_with_shared(
            make_ir(&[("test", "[]")], other_stores, "[]", "[]"),
            Some(dir.join("b.db")),
            Some(shared.clone()),
        );
        assert!(result.is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    // 🧪 sessionと履歴とリマインダーが再起動後も残ること
    #[test]
    fn session_history_reminder_restart() {
        let dir = temp_dir("restart");
        let private = dir.join("private.db");
        let shared = dir.join("shared.db");
        let histories = "[{\"name\":\"game_logs\",\"limit\":100,\
            \"shared\":true},{\"name\":\"invite_joins\",\
            \"limit\":100,\"shared\":false}]";
        let reminders = "[{\"name\":\"later\",\
            \"params\":[\"text\"],\"param_types\":[\"string\"],\
            \"body\":[]}]";
        let write_body = "[\
            {\"op\":\"expr\",\"value\":{\"kind\":\"call\",\
             \"name\":\"session_set\",\"args\":[\
             {\"kind\":\"literal\",\"value\":\"panel:1\"},\
             {\"kind\":\"record\",\"items\":[[\"role\",\
              {\"kind\":\"literal\",\"value\":\"r1\"}]]},\
             {\"kind\":\"record\",\"items\":[[\"ttl_seconds\",\
              {\"kind\":\"literal\",\"value\":3600}]]}]}},\
            {\"op\":\"expr\",\"value\":{\"kind\":\"call\",\
             \"name\":\"append_record\",\"args\":[\
             {\"kind\":\"literal\",\"value\":\"game_logs\"},\
             {\"kind\":\"var\",\"name\":\"member\"},\
             {\"kind\":\"record\",\"items\":[[\"game\",\
              {\"kind\":\"literal\",\"value\":\"dice\"}]]}]}},\
            {\"op\":\"expr\",\"value\":{\"kind\":\"call\",\
             \"name\":\"append_record\",\"args\":[\
             {\"kind\":\"literal\",\"value\":\"invite_joins\"},\
             {\"kind\":\"var\",\"name\":\"member\"},\
             {\"kind\":\"record\",\"items\":[[\"code\",\
              {\"kind\":\"literal\",\"value\":\"abc\"}]]}]}},\
            {\"op\":\"expr\",\"value\":{\"kind\":\"call\",\
             \"name\":\"schedule_reminder\",\"args\":[\
             {\"kind\":\"literal\",\"value\":\"later\"},\
             {\"kind\":\"literal\",\"value\":7200},\
             {\"kind\":\"record\",\"items\":[[\"text\",\
              {\"kind\":\"literal\",\"value\":\"hello\"}]]}]}}]";
        let read_body = "[\
            {\"op\":\"log\",\"value\":{\"kind\":\"template\",\
             \"parts\":[{\"kind\":\"property\",\"name\":\"role\",\
              \"target\":{\"kind\":\"call\",\
               \"name\":\"session_get\",\"args\":[\
               {\"kind\":\"literal\",\
                \"value\":\"panel:1\"}]}}]}},\
            {\"op\":\"log\",\"value\":{\"kind\":\"template\",\
             \"parts\":[{\"kind\":\"call\",\
              \"name\":\"count_records\",\"args\":[\
              {\"kind\":\"literal\",\
               \"value\":\"game_logs\"}]}]}},\
            {\"op\":\"log\",\"value\":{\"kind\":\"template\",\
             \"parts\":[{\"kind\":\"call\",\
              \"name\":\"count_records\",\"args\":[\
              {\"kind\":\"literal\",\
               \"value\":\"invite_joins\"}]}]}},\
            {\"op\":\"log\",\"value\":{\"kind\":\"template\",\
             \"parts\":[{\"kind\":\"call\",\
              \"name\":\"reminder_count\",\"args\":[]}]}}]";
        let context = dry_run_context();
        let options = Value::empty_object();
        {
            let mut vm = Vm::new_with_shared(
                make_ir(
                    &[("write", write_body)],
                    STORES,
                    histories,
                    reminders,
                ),
                Some(private.clone()),
                Some(shared.clone()),
            )
            .expect("開ける");
            vm.run_command("write", &options, &context)
                .expect("書ける");
        }
        // 🧪 作り直してもロールパネル状態・履歴・予約が残る
        let mut vm = Vm::new_with_shared(
            make_ir(
                &[("read", read_body)],
                STORES,
                histories,
                reminders,
            ),
            Some(private.clone()),
            Some(shared.clone()),
        )
        .expect("再起動できる");
        vm.run_command("read", &options, &context)
            .expect("読める");
        assert_eq!(log_texts(&vm), vec!["r1", "1", "1", "1"]);
        let pending = vm.pending_reminders().items();
        assert_eq!(pending.len(), 1);
        assert_eq!(
            str_field(&field(&pending[0], "payload"), "text"),
            "hello"
        );
        // 🧪 期限切れsessionは消えて既定値へ戻ること
        let expired = Value::object(vec![
            ("value".to_string(), Value::Str("old".to_string())),
            ("expires_at".to_string(), Value::Num(1.0)),
            ("updated_at".to_string(), Value::Num(1.0)),
        ]);
        sqlite_set_row(
            &private,
            "__session",
            "panel:old",
            "state",
            &expired,
        )
        .expect("期限切れを置ける");
        let got = vm
            .session_builtin(
                "session_get",
                &[
                    Value::Str("panel:old".to_string()),
                    Value::Str("fallback".to_string()),
                ],
            )
            .expect("読める");
        assert_eq!(to_text(&got), "fallback");
        assert!(sqlite_get_row(
            &private,
            "__session",
            "panel:old",
            "state"
        )
        .expect("読める")
        .is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}

// 📌 組み込み補完の回帰テスト
// 🧪 メディア記述子・辞書置換・ワイルドカード・外部コマンド・
// 🧪 dry-runダミー値がPython版・Go版とそろうこと
#[cfg(test)]
mod builtin_parity_tests {
    use super::*;

    // 🧪 レコード値を短く作る
    fn record(pairs: Vec<(&str, Value)>) -> Value {
        Value::object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    // 🧪 メディア記述子の寸法がPython版_media_builtinと一致すること
    #[test]
    fn media_descriptor_dims() {
        let card = media_descriptor(
            "make_image",
            &[
                Value::Str("generated/card.png".to_string()),
                record(vec![
                    ("width".into(), Value::Num(800.0)),
                    ("height".into(), Value::Num(450.0)),
                ]),
            ],
        )
        .expect("カードを作れる");
        assert_eq!(str_field(&card, "filename"), "card.png");
        assert_eq!(field(&card, "width").as_num(), Some(800.0));
        let small = media_descriptor(
            "process_image",
            &[
                card,
                Value::Str("generated/card-small.png".to_string()),
                record(vec![("width".into(), Value::Num(400.0))]),
            ],
        )
        .expect("縮小できる");
        assert_eq!(field(&small, "height").as_num(), Some(225.0));
        let framed = media_descriptor(
            "frame_image",
            &[
                small,
                Value::Str("generated/card-framed.png".to_string()),
                record(vec![
                    ("width".into(), Value::Num(400.0)),
                    ("style".into(), Value::Str("gold".to_string())),
                    ("shadow".into(), Value::Bool(true)),
                    ("title".into(), Value::Str("SabaLang".to_string())),
                ]),
            ],
        )
        .expect("額縁を付けられる");
        // 💡 Python版の計算結果は526x352
        assert_eq!(field(&framed, "width").as_num(), Some(526.0));
        assert_eq!(field(&framed, "height").as_num(), Some(352.0));
        let info = media_descriptor("image_info", &[framed])
            .expect("情報を読める");
        assert_eq!(str_field(&info, "extension"), "png");
        assert_eq!(
            str_field(&info, "content_type"),
            "image/png"
        );
        // 🧪 寸法の範囲外と未知のstyleは日本語エラーになること
        let bad = media_descriptor(
            "make_image",
            &[
                Value::Str("a.png".to_string()),
                record(vec![("width".into(), Value::Num(8.0))]),
            ],
        );
        assert!(matches!(bad, Err(Flow::Error { .. })));
        let bad_style = media_descriptor(
            "frame_image",
            &[
                Value::Str("a.png".to_string()),
                Value::Str("b.png".to_string()),
                record(vec![(
                    "style".into(),
                    Value::Str("rainbow".to_string()),
                )]),
            ],
        );
        assert!(matches!(bad_style, Err(Flow::Error { .. })));
    }

    // 🧪 辞書置換が最長一致で、置換結果を再置換しないこと
    #[test]
    fn replace_dict_longest_match() {
        let mapping = record(vec![
            ("ずんだもん".into(), Value::Str("ずんだ".to_string())),
            ("ずん".into(), Value::Str("X".to_string())),
        ]);
        let replaced = pure_builtin(
            "replace_dict",
            &[
                Value::Str("ずんだもんと四国めたん".to_string()),
                mapping,
            ],
        )
        .expect("置換できる")
        .expect("対応している");
        assert_eq!(to_text(&replaced), "ずんだと四国めたん");
        let chain = record(vec![
            ("a".into(), Value::Str("b".to_string())),
            ("b".into(), Value::Str("c".to_string())),
        ]);
        let once = pure_builtin(
            "apply_dictionary",
            &[Value::Str("a".to_string()), chain],
        )
        .expect("置換できる")
        .expect("対応している");
        assert_eq!(to_text(&once), "b");
    }

    // 🧪 ワイルドカード照合がfnmatchcaseと同じこと
    #[test]
    fn matches_glob() {
        assert!(glob_match("report-2026.txt", "report-*.txt"));
        assert!(glob_match("abc", "a?c"));
        assert!(glob_match("b", "[abc]"));
        assert!(!glob_match("d", "[abc]"));
        assert!(glob_match("d", "[!abc]"));
        assert!(glob_match("5", "[0-9]"));
        assert!(!glob_match("report-2026.txt", "report-*.png"));
        assert!(glob_match("[", "["));
        assert!(glob_match("]", "[]]"));
    }

    // 🧪 外部コマンドは許可宣言とdry-run未実行を守ること
    #[test]
    fn run_external_dry_run() {
        let ir = JsonParser::parse(
            "{\"format\":\"sabalang-ir\",\"version\":5,\
             \"bot\":{\"name\":\"t\",\"external_commands\":[\
             {\"name\":\"frame\",\"command\":\"/path/to/frame\",\
             \"timeout_seconds\":10,\"max_input_bytes\":65536,\
             \"max_output_bytes\":65536}]},\
             \"handlers\":[],\"commands\":[],\"stores\":[],\
             \"functions\":[]}",
        )
        .expect("テストIRを読める");
        let mut vm =
            Vm::new_with_shared(ir, None, None).expect("作れる");
        let context = dry_run_context();
        // 💡 許可済みでもdry-runでは実実行せずエラーになる
        let denied = vm.host_builtin(
            "run_external",
            &[
                Value::Str("frame".to_string()),
                Value::list(vec![Value::Str("--help".to_string())]),
            ],
            &context,
        );
        match denied {
            Err(Flow::Error { message, .. }) => {
                assert!(message.contains("dry-run"), "{}", message);
            }
            _ => panic!("dry-runでは未実行エラーになるはず"),
        }
        // 💡 宣言に無い名前は許可エラーになる
        let unknown = vm.host_builtin(
            "run_external",
            &[Value::Str("nope".to_string())],
            &context,
        );
        match unknown {
            Err(Flow::Error { message, .. }) => {
                assert!(
                    message.contains("許可されていません"),
                    "{}",
                    message
                );
            }
            _ => panic!("許可エラーになるはず"),
        }
    }

    // 🧪 dry-runの必須オプションが宣言型どおりの値になること
    #[test]
    fn dry_run_typed_options() {
        let command = record(vec![(
            "options".into(),
            Value::list(vec![
                record(vec![
                    ("name".into(), Value::Str("a".to_string())),
                    ("type".into(), Value::Str("number".to_string())),
                    ("required".into(), Value::Bool(true)),
                ]),
                record(vec![
                    ("name".into(), Value::Str("fruit".to_string())),
                    ("type".into(), Value::Str("string".to_string())),
                    ("required".into(), Value::Bool(true)),
                    (
                        "choices".into(),
                        Value::list(vec![record(vec![(
                            "value".into(),
                            Value::Str("apple".to_string()),
                        )])]),
                    ),
                ]),
            ]),
        )]);
        let options = dry_run_options(&command, &dry_run_context());
        assert_eq!(field(&options, "a").as_num(), Some(1.0));
        assert_eq!(str_field(&options, "fruit"), "apple");
    }
}

// 🧪 数値の正準表記（実行系間一致）の回帰テスト
#[cfg(test)]
mod numjson_tests {
    use super::*;

    // 🧪 正準表記のベクタ（Python/Goのテストと同じ値）
    #[test]
    fn canonical_number_text() {
        let vectors: &[(f64, &str)] = &[
            (1.0, "1"),
            (-0.0, "0"),
            (0.5, "0.5"),
            (0.0001, "0.0001"),
            (0.00001, "0.00001"),
            (0.000001, "0.000001"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (-1.5e-7, "-1.5e-7"),
            (123456789.123, "123456789.123"),
            (1e15, "1000000000000000"),
            (1e16, "10000000000000000"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1.23e21, "1.23e+21"),
            (5e-324, "5e-324"),
            (0.1 + 0.2, "0.30000000000000004"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (value, expected) in vectors {
            assert_eq!(format_number(*value), *expected);
            assert_eq!(to_text(&Value::Num(*value)), *expected);
        }
    }

    // 🧪 JSON書き出しは数値だけ正準表記で有限でなければnull
    #[test]
    fn canonical_json_value() {
        let value = Value::object(vec![
            ("rate".to_string(), Value::Num(1.0)),
            ("volume".to_string(), Value::Num(-0.0)),
            (
                "items".to_string(),
                Value::list(vec![
                    Value::Num(2.0),
                    Value::Num(1e-7),
                    Value::Num(f64::NAN),
                    Value::Num(f64::INFINITY),
                ]),
            ),
        ]);
        assert_eq!(
            to_json(&value).unwrap(),
            "{\"rate\":1,\"volume\":0,\
             \"items\":[2,1e-7,null,null]}"
        );
    }
}

// 📌 SQLite書き込みの安全策テスト
#[cfg(all(test, any(unix, windows)))]
mod sqlite_safety_tests {
    use super::*;

    // 🧪 一時フォルダを作る（libsqlite3が無い環境ではNone）
    fn temp_dir(name: &str) -> Option<PathBuf> {
        if sqlite_ffi::load().is_err() {
            return None;
        }
        let dir = env::temp_dir().join(format!(
            "saba-rust-sqlite-safety-{}-{}",
            name,
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Some(dir)
    }

    // 🧪 退避コピーの一覧
    fn backups(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| {
                path.to_string_lossy().contains(".bak-")
            })
            .collect()
    }

    // 🧪 壊れた既存DBは上書きせず明示エラーになること
    #[test]
    fn corrupt_db_is_rejected_unchanged() {
        let Some(dir) = temp_dir("corrupt") else {
            return;
        };
        let path = dir.join("store.db");
        let garbage = b"not a sqlite database at all".to_vec();
        fs::write(&path, &garbage).unwrap();
        assert!(SqliteConn::open(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), garbage);
        assert!(backups(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    // 🧪 形を変える前に退避コピーを取り、既存行を残すこと
    #[test]
    fn migration_takes_backup_and_keeps_rows() {
        let Some(dir) = temp_dir("migrate") else {
            return;
        };
        let path = dir.join("store.db");
        {
            let conn = SqliteConn::open(&path).unwrap();
            // 🧪 新規作成では退避コピーを作らない
            assert!(backups(&dir).is_empty());
            conn.execute(
                "INSERT INTO sabalang_store \
                 (scope, scope_id, field, value) \
                 VALUES ('global', 'global', 'count', '3')",
                &[],
            )
            .unwrap();
            // 🧪 旧版の形（updated_atなし）を再現する
            conn.exec(
                "ALTER TABLE sabalang_store \
                 DROP COLUMN updated_at",
            )
            .unwrap();
        }
        let conn = SqliteConn::open(&path).unwrap();
        assert_eq!(backups(&dir).len(), 1);
        let rows = conn
            .query(
                "SELECT value FROM sabalang_store \
                 WHERE scope='global' AND field='count'",
                &[],
            )
            .unwrap();
        assert_eq!(
            rows[0][0].clone().unwrap_or_default(),
            "3"
        );
        assert!(conn
            .table_columns("sabalang_store")
            .unwrap()
            .iter()
            .any(|name| name == "updated_at"));
        drop(conn);
        // 🧪 形がそろった後は退避コピーを増やさない
        let conn = SqliteConn::open(&path).unwrap();
        drop(conn);
        assert_eq!(backups(&dir).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    // 🧪 store・履歴・リマインダーの往復
    #[test]
    fn store_history_reminder_round_trip() {
        let Some(dir) = temp_dir("roundtrip") else {
            return;
        };
        let path = dir.join("store.db");
        sqlite_set_row(
            &path,
            "global",
            "global",
            "greeting",
            &Value::Str("こんにちは".to_string()),
        )
        .unwrap();
        let loaded =
            sqlite_get_row(&path, "global", "global", "greeting")
                .unwrap()
                .unwrap();
        assert!(matches!(&loaded, Value::Str(text) if text == "こんにちは"));
        let data = Value::object(vec![(
            "text".to_string(),
            Value::Str("メモ".to_string()),
        )]);
        sqlite_append_history(
            &path,
            "notes",
            "guild-1",
            "member-1",
            &data,
            10,
            "2026-12-31T00:00:00+00:00",
        )
        .unwrap();
        let history = sqlite_list_history(
            &path,
            "notes",
            "guild-1",
            None,
            10,
        )
        .unwrap();
        assert_eq!(history.len(), 1);
        let row = Value::object(vec![
            ("name".to_string(), Value::Str("wake".to_string())),
            ("due_at".to_string(), Value::Num(9999999999.0)),
        ]);
        let id = sqlite_insert_reminder(&path, &row).unwrap();
        assert_eq!(sqlite_list_reminders(&path).unwrap().len(), 1);
        sqlite_finish_reminders(&path, &[id]).unwrap();
        assert!(sqlite_list_reminders(&path).unwrap().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    // 💡 実フィールド size/length/count を優先し、無い場合だけ要素数を返すこと
    #[test]
    fn property_size_precedence() {
        let ir = Value::object(vec![
            ("format".to_string(), Value::Str(IR_FORMAT.to_string())),
            ("version".to_string(), Value::Num(5.0)),
            (
                "bot".to_string(),
                Value::object(vec![
                    ("name".to_string(), Value::Str("t".to_string())),
                    ("intents".to_string(), Value::list(vec![Value::Str("guilds".to_string())])),
                ]),
            ),
            ("handlers".to_string(), Value::list(vec![])),
            ("commands".to_string(), Value::list(vec![])),
        ]);
        let mut vm = Vm::new(ir, None).expect("vm");
        let mut att_fields = Vec::with_capacity(19);
        for i in 0..18 {
            att_fields.push((format!("k{}", i), Value::Num(i as f64)));
        }
        att_fields.push(("size".to_string(), Value::Num(123456.0)));
        let mut scope: Scope = vec![
            ("att".to_string(), Value::object(att_fields)),
            (
                "with_null".to_string(),
                Value::object(vec![
                    ("size".to_string(), Value::Null),
                    ("a".to_string(), Value::Num(1.0)),
                ]),
            ),
            (
                "with_length".to_string(),
                Value::object(vec![
                    ("length".to_string(), Value::Num(42.0)),
                    ("a".to_string(), Value::Num(1.0)),
                ]),
            ),
            (
                "with_count".to_string(),
                Value::object(vec![
                    ("count".to_string(), Value::Num(0.0)),
                    ("a".to_string(), Value::Num(1.0)),
                ]),
            ),
            (
                "plain".to_string(),
                Value::object(vec![
                    ("a".to_string(), Value::Num(1.0)),
                    ("b".to_string(), Value::Num(2.0)),
                    ("c".to_string(), Value::Num(3.0)),
                ]),
            ),
            (
                "items".to_string(),
                Value::list(vec![
                    Value::Num(10.0),
                    Value::Num(20.0),
                    Value::Num(30.0),
                    Value::Num(40.0),
                ]),
            ),
            ("text".to_string(), Value::Str("あ\u{10b77}い".to_string())),
        ];
        let prop = |vm: &mut Vm, scope: &mut Scope, target: &str, name: &str| -> Value {
            let expr = Value::object(vec![
                ("kind".to_string(), Value::Str("property".to_string())),
                (
                    "target".to_string(),
                    Value::object(vec![
                        ("kind".to_string(), Value::Str("var".to_string())),
                        ("name".to_string(), Value::Str(target.to_string())),
                    ]),
                ),
                ("name".to_string(), Value::Str(name.to_string())),
            ]);
            vm.expr(&expr, scope).expect("expr")
        };
        assert_eq!(prop(&mut vm, &mut scope, "att", "size").as_num(), Some(123456.0));
        assert!(matches!(prop(&mut vm, &mut scope, "with_null", "size"), Value::Null));
        assert_eq!(prop(&mut vm, &mut scope, "with_length", "length").as_num(), Some(42.0));
        assert_eq!(prop(&mut vm, &mut scope, "with_count", "count").as_num(), Some(0.0));
        for field in ["size", "length", "count"] {
            assert_eq!(prop(&mut vm, &mut scope, "plain", field).as_num(), Some(3.0));
            assert_eq!(prop(&mut vm, &mut scope, "items", field).as_num(), Some(4.0));
            assert_eq!(prop(&mut vm, &mut scope, "text", field).as_num(), Some(3.0));
        }
    }
}
