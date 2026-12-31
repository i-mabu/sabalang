// 📌 コンパイラ移植の実行時基盤
// 💡 Python版コンパイラ（lexer・parser・checker・IR生成）をRustへ
// 💡 忠実に移植するための動的な値と演算。生成コードはこの基盤の
// 💡 上でPython版と同じ手順を踏む。外部クレートなし（stdのみ）
// 💡 値は PyValue の各バリアントで表し、Pythonの真偽・等価・
// 💡 順序の意味にそろえる。例外は panic_any(PyValue) で投げ、
// 💡 py_try が catch_unwind で受ける

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

// 💡 SipHashは短いキーでは重いため、FxHash系の高速ハッシャを使う
#[derive(Default)]
pub struct PyHasher {
    hash: u64,
}

impl PyHasher {
    // 💡 1語分を取り込む
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(5) ^ word)
            .wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

impl Hasher for PyHasher {
    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for chunk in &mut chunks {
            self.add(u64::from_le_bytes(chunk.try_into().unwrap()));
        }
        let rest = chunks.remainder();
        if !rest.is_empty() {
            let mut tail = [0u8; 8];
            tail[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(tail));
        }
        self.add(bytes.len() as u64);
    }

    fn write_u8(&mut self, value: u8) {
        self.add(value as u64);
    }

    fn write_u64(&mut self, value: u64) {
        self.add(value);
    }

    fn write_usize(&mut self, value: usize) {
        self.add(value as u64);
    }

    fn finish(&self) -> u64 {
        self.hash
    }
}

pub type PyHashMap<K, V> =
    HashMap<K, V, BuildHasherDefault<PyHasher>>;
pub type PyHashSet<T> = HashSet<T, BuildHasherDefault<PyHasher>>;

// 📌 文字列値（静的リテラルは割り当てなしで運ぶ）
// 💡 生成コードの文字列定数は Lit のまま複製でき、
// 💡 参照カウントの増減も割り当ても起きない
#[derive(Clone)]
pub enum PyStr {
    Lit(&'static str),
    Owned(Rc<str>),
}

impl PyStr {
    // 💡 文字列として読む
    pub fn as_str(&self) -> &str {
        match self {
            PyStr::Lit(text) => text,
            PyStr::Owned(text) => text,
        }
    }

    // 💡 動的な文字列から作る
    pub fn owned(text: &str) -> PyStr {
        PyStr::Owned(Rc::from(text))
    }
}

impl std::ops::Deref for PyStr {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for PyStr {
    fn eq(&self, other: &PyStr) -> bool {
        // 💡 同じ実体なら内容比較を省く
        match (self, other) {
            (PyStr::Lit(a), PyStr::Lit(b)) => {
                std::ptr::eq(a.as_ptr(), b.as_ptr()) && a.len() == b.len()
                    || a == b
            }
            (PyStr::Owned(a), PyStr::Owned(b)) => {
                Rc::ptr_eq(a, b) || a == b
            }
            _ => self.as_str() == other.as_str(),
        }
    }
}

impl Eq for PyStr {}

impl PartialEq<str> for PyStr {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for PyStr {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl std::hash::Hash for PyStr {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl std::fmt::Display for PyStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Debug for PyStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

impl std::borrow::Borrow<str> for PyStr {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

// 📌 Pythonの値
#[derive(Clone)]
pub enum PyValue {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(PyStr),
    List(Rc<RefCell<Vec<PyValue>>>),
    Tuple(Rc<Vec<PyValue>>),
    Dict(Rc<RefCell<PyDict>>),
    Set(Rc<RefCell<PySet>>),
    Node(Rc<RefCell<PyNode>>),
    Func(Rc<PyFunc>),
    Class(Rc<PyClass>),
    Type(PyStr),
    Module(PyStr),
    // 💡 組み込み関数は名前だけで運ぶ（割り当てなし）
    Builtin(&'static str),
    // 💡 キーワード引数の並び（辞書を作らずに渡す）
    Kw(Rc<[(&'static str, PyValue)]>),
    Regex(Rc<PyRegex>),
    Match(Rc<PyMatch>),
    Exc(Rc<PyExc>),
    SabaError(Rc<RefCell<PySabaError>>),
    Star(Box<PyValue>),
}

// 💡 Debugは型名と概要だけの簡易表示（入れ子の再帰を避ける）
impl std::fmt::Debug for PyValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PyValue::Nil => write!(f, "Nil"),
            PyValue::Bool(v) => write!(f, "Bool({v})"),
            PyValue::Int(v) => write!(f, "Int({v})"),
            PyValue::Float(v) => write!(f, "Float({v})"),
            PyValue::Str(v) => write!(f, "Str({v:?})"),
            PyValue::List(v) => write!(f, "List(len={})", v.borrow().len()),
            PyValue::Tuple(v) => write!(f, "Tuple(len={})", v.len()),
            PyValue::Dict(v) => write!(f, "Dict(len={})", v.borrow().keys.len()),
            PyValue::Set(v) => write!(f, "Set(len={})", v.borrow().items.len()),
            PyValue::Node(v) => write!(f, "Node({})", v.borrow().kind),
            PyValue::Func(v) => write!(f, "Func({})", v.name),
            PyValue::Class(v) => write!(f, "Class({})", v.name),
            PyValue::Type(v) => write!(f, "Type({v})"),
            PyValue::Module(v) => write!(f, "Module({v})"),
            PyValue::Builtin(v) => write!(f, "Builtin({v})"),
            PyValue::Kw(v) => write!(f, "Kw(len={})", v.len()),
            PyValue::Regex(v) => write!(f, "Regex({:?})", v.pattern),
            PyValue::Match(_) => write!(f, "Match"),
            PyValue::Exc(v) => write!(f, "Exc({})", v.type_name),
            PyValue::SabaError(v) => write!(f, "SabaError({:?})", v.borrow().message),
            PyValue::Star(_) => write!(f, "Star"),
        }
    }
}

// 📌 辞書と集合（挿入順を保つ）
// 💡 小さい辞書・集合はmapを作らず並びの線形探索で済ませる
// 💡 （集合リテラルやキーワード引数が評価のたびに作られるため）
pub struct PyDict {
    pub keys: Vec<PyValue>,
    pub values: Vec<PyValue>,
    index: Option<PyHashMap<PyKey, usize>>,
}

pub struct PySet {
    pub items: Vec<PyValue>,
    seen: Option<PyHashSet<PyKey>>,
}

// 💡 mapへ切り替える要素数
const PY_CONTAINER_MAP_THRESHOLD: usize = 24;

// 💡 辞書・集合のキー（等価な値同士で同一視する。数値の型違いも含む）
#[derive(PartialEq, Eq, Hash)]
enum PyKey {
    Nil,
    // 💡 数値は f64 のビット列（-0.0 は 0.0 へそろえる）
    Num(u64),
    Str(PyStr),
    // 💡 タプルは型タグ＋長さ付きで符号化し、要素境界の衝突を避ける
    Tuple(String),
    // 💡 ノード等は同一性（Rcのポインタ）で区別する
    Ptr(usize),
}

// 💡 値からキーを作る
fn py_key_of(value: &PyValue) -> PyKey {
    match value {
        PyValue::Nil => PyKey::Nil,
        PyValue::Bool(v) => PyKey::Num(if *v { 1.0f64 } else { 0.0 }.to_bits()),
        PyValue::Int(v) => PyKey::Num((*v as f64).to_bits()),
        PyValue::Float(v) => PyKey::Num(if *v == 0.0 { 0.0f64 } else { *v }.to_bits()),
        PyValue::Str(v) => PyKey::Str(v.clone()),
        PyValue::Tuple(items) => {
            let mut out = String::from("\0tuple\0");
            for item in items.iter() {
                py_write_key_part(&mut out, &py_key_of(item));
            }
            PyKey::Tuple(out)
        }
        // 💡 型とモジュールは名前で同一視する（接頭辞で文字列キーと分ける）
        PyValue::Type(name) => PyKey::Tuple(format!("\0type\0{name}")),
        PyValue::Module(name) => PyKey::Tuple(format!("\0module\0{name}")),
        PyValue::List(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Dict(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Set(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Node(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Func(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Class(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Regex(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Match(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Exc(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::SabaError(v) => PyKey::Ptr(Rc::as_ptr(v) as usize),
        PyValue::Builtin(name) => {
            PyKey::Tuple(format!("\0builtin\0{name}"))
        }
        PyValue::Kw(v) => {
            PyKey::Ptr(Rc::as_ptr(v) as *const () as usize)
        }
        PyValue::Star(v) => py_key_of(v),
    }
}

// 💡 タプルキーの1要素分を書く
fn py_write_key_part(out: &mut String, key: &PyKey) {
    match key {
        PyKey::Nil => out.push_str("n;"),
        PyKey::Num(bits) => {
            out.push('f');
            out.push_str(&format!("{}", f64::from_bits(*bits)));
            out.push(';');
        }
        PyKey::Str(v) => {
            out.push('s');
            out.push_str(&v.len().to_string());
            out.push(':');
            out.push_str(v);
            out.push(';');
        }
        PyKey::Tuple(v) => {
            out.push('t');
            out.push_str(&v.len().to_string());
            out.push(':');
            out.push_str(v);
            out.push(';');
        }
        PyKey::Ptr(v) => {
            out.push('p');
            out.push_str(&v.to_string());
            out.push(';');
        }
    }
}

// 💡 キーとして等しいか（PyKeyを作らず直接比べる）
fn py_key_eq(left: &PyValue, right: &PyValue) -> bool {
    match (left, right) {
        (PyValue::Str(a), PyValue::Str(b)) => a == b,
        (PyValue::Nil, PyValue::Nil) => true,
        _ => {
            if let (Some(a), Some(b)) = (py_number(left), py_number(right))
            {
                return a == b;
            }
            py_key_of(left) == py_key_of(right)
        }
    }
}

impl PyDict {
    // 💡 空の辞書を作る
    pub fn new() -> PyDict {
        PyDict { keys: Vec::new(), values: Vec::new(), index: None }
    }

    // 💡 容量を指定して辞書を作る
    pub fn with_capacity(capacity: usize) -> PyDict {
        PyDict {
            keys: Vec::with_capacity(capacity),
            values: Vec::with_capacity(capacity),
            index: None,
        }
    }

    // 💡 キーの位置を探す。無ければ None
    pub fn find(&self, key: &PyValue) -> Option<usize> {
        if let Some(index) = &self.index {
            return index.get(&py_key_of(key)).copied();
        }
        self.keys.iter().position(|existing| py_key_eq(existing, key))
    }

    // 💡 値を引く。無ければ None
    pub fn get(&self, key: &PyValue) -> Option<PyValue> {
        self.find(key).map(|at| self.values[at].clone())
    }

    // 💡 文字列キーで値を引く（キー値を割り当てない）
    pub fn get_str(&self, key: &str) -> Option<PyValue> {
        if let Some(index) = &self.index {
            let probe = PyKey::Str(PyStr::owned(key));
            return index.get(&probe).map(|at| self.values[*at].clone());
        }
        self.keys
            .iter()
            .position(|existing| {
                matches!(existing, PyValue::Str(text) if &**text == key)
            })
            .map(|at| self.values[at].clone())
    }

    // 💡 挿入順を保って入れる
    pub fn set(&mut self, key: PyValue, value: PyValue) {
        if let Some(at) = self.find(&key) {
            self.values[at] = value;
            return;
        }
        if let Some(index) = &mut self.index {
            index.insert(py_key_of(&key), self.keys.len());
        }
        self.keys.push(key);
        self.values.push(value);
        if self.index.is_none() && self.keys.len() > PY_CONTAINER_MAP_THRESHOLD {
            self.rebuild_index();
        }
    }

    // 💡 キーを消す
    pub fn del(&mut self, key: &PyValue) {
        let Some(at) = self.find(key) else {
            py_panic_exc("KeyError", vec![key.clone()]);
        };
        self.keys.remove(at);
        self.values.remove(at);
        if self.index.is_some() {
            // 💡 位置がずれるので索引を作り直す（削除はまれ）
            self.rebuild_index();
        }
    }

    // 💡 索引を作り直す
    fn rebuild_index(&mut self) {
        let mut index = PyHashMap::with_capacity_and_hasher(
            self.keys.len() * 2,
            Default::default(),
        );
        for (i, existing) in self.keys.iter().enumerate() {
            index.insert(py_key_of(existing), i);
        }
        self.index = Some(index);
    }

    // 💡 全て消す
    pub fn clear(&mut self) {
        self.keys.clear();
        self.values.clear();
        self.index = None;
    }
}

impl PySet {
    // 💡 空の集合を作る
    pub fn new() -> PySet {
        PySet { items: Vec::new(), seen: None }
    }

    // 💡 容量を指定して集合を作る
    pub fn with_capacity(capacity: usize) -> PySet {
        PySet { items: Vec::with_capacity(capacity), seen: None }
    }

    // 💡 集合へ足す（重複は無視）
    pub fn add(&mut self, value: PyValue) {
        if self.has(&value) {
            return;
        }
        if let Some(seen) = &mut self.seen {
            seen.insert(py_key_of(&value));
        }
        self.items.push(value);
        if self.seen.is_none() && self.items.len() > PY_CONTAINER_MAP_THRESHOLD {
            let mut seen = PyHashSet::with_capacity_and_hasher(
                self.items.len() * 2,
                Default::default(),
            );
            for item in &self.items {
                seen.insert(py_key_of(item));
            }
            self.seen = Some(seen);
        }
    }

    // 💡 集合に含まれるか
    pub fn has(&self, value: &PyValue) -> bool {
        if let Some(seen) = &self.seen {
            return seen.contains(&py_key_of(value));
        }
        self.items.iter().any(|item| py_key_eq(item, value))
    }

    // 💡 集合から消す（無ければ false）
    pub fn remove(&mut self, value: &PyValue) -> bool {
        if !self.has(value) {
            return false;
        }
        if let Some(seen) = &mut self.seen {
            seen.remove(&py_key_of(value));
        }
        if let Some(at) = self.items.iter().position(|item| py_key_eq(item, value)) {
            self.items.remove(at);
        }
        true
    }

    // 💡 全て消す
    pub fn clear(&mut self) {
        self.items.clear();
        self.seen = None;
    }
}

// 📌 構文木ノードとクラス・関数・型の値
// 💡 項目は数が少ないため、ハッシュ表ではなく並びの線形探索で引く
// 💡 （項目名は静的リテラルで、割り当てもハッシュも起きない）
pub struct PyNode {
    pub kind: PyStr,
    pub fields: Vec<(PyStr, PyValue)>,
    pub filename: PyValue,
    pub ext_name: String,
    pub bound: Vec<(PyStr, PyValue)>,
}

impl PyNode {
    // 💡 項目を引く。無ければ None
    pub fn field(&self, name: &str) -> Option<&PyValue> {
        self.fields
            .iter()
            .find(|(key, _)| &**key == name)
            .map(|(_, value)| value)
    }

    // 💡 項目があるか
    pub fn has_field(&self, name: &str) -> bool {
        self.field(name).is_some()
    }

    // 💡 項目へ入れる（既存は上書き、新規は末尾へ足す）
    pub fn set_field(&mut self, name: &str, value: PyValue) {
        if let Some((_, slot)) =
            self.fields.iter_mut().find(|(key, _)| &**key == name)
        {
            *slot = value;
            return;
        }
        self.fields.push((PyStr::owned(name), value));
    }

    // 💡 静的な項目名で入れる（生成・構築用、割り当てなし）
    pub fn set_field_lit(&mut self, name: &'static str, value: PyValue) {
        if let Some((_, slot)) =
            self.fields.iter_mut().find(|(key, _)| &**key == name)
        {
            *slot = value;
            return;
        }
        self.fields.push((PyStr::Lit(name), value));
    }

    // 💡 束縛メソッドの使い回しを引く
    pub fn bound_method(&self, name: &str) -> Option<PyValue> {
        self.bound
            .iter()
            .find(|(key, _)| &**key == name)
            .map(|(_, value)| value.clone())
    }

    // 💡 束縛メソッドを覚える
    pub fn set_bound(&mut self, name: &str, value: PyValue) {
        if let Some((_, slot)) =
            self.bound.iter_mut().find(|(key, _)| &**key == name)
        {
            *slot = value;
            return;
        }
        self.bound.push((PyStr::owned(name), value));
    }
}

// 💡 self_ は束縛メソッドの受け手（通常の関数では Nil）。
// 💡 呼び出しのたびに引数用の構造体や self 差し込み用の
// 💡 並びを確保しないための呼び出し規約。kw は Nil または Dict
pub struct PyFunc {
    pub name: PyStr,
    pub self_: PyValue,
    pub f: Rc<dyn Fn(PyValue, &[PyValue], &PyValue) -> PyValue>,
}

pub struct PyClass {
    pub name: PyStr,
    pub methods: Vec<(PyStr, PyValue)>,
}

impl PyClass {
    // 💡 メソッドを引く。無ければ None
    pub fn method(&self, name: &str) -> Option<&PyValue> {
        self.methods
            .iter()
            .find(|(key, _)| &**key == name)
            .map(|(_, value)| value)
    }
}

pub struct PyRegex {
    pub pattern: String,
    prog: Rc<ReProg>,
}

pub struct PyMatch {
    pub text: String,
    // 💡 groups[0] が全体、以降が捕捉グループ（未参加は空文字列）
    pub groups: Vec<String>,
}

// 📌 Python例外の値（raiseとexceptの照合に使う）
pub struct PyExc {
    pub type_name: String,
    pub args: Vec<PyValue>,
}

// 📌 行番号付き日本語エラー（Python版SabaErrorと同じ形）
pub struct PySabaError {
    pub message: String,
    pub line: PyValue,
    pub filename: PyValue,
}

impl PySabaError {
    // 💡 場所が分かる場合はファイル名と行番号を先頭へ付ける
    pub fn format(&self) -> String {
        if py_truthy(&self.filename) && !matches!(self.line, PyValue::Nil) {
            return format!(
                "{}:{}: {}",
                py_str_of(self.filename.clone()),
                py_str_of(self.line.clone()),
                self.message
            );
        }
        if !matches!(self.line, PyValue::Nil) {
            return format!("{}行目: {}", py_str_of(self.line.clone()), self.message);
        }
        if py_truthy(&self.filename) {
            return format!("{}: {}", py_str_of(self.filename.clone()), self.message);
        }
        self.message.clone()
    }
}

// 📌 構築ヘルパ
pub fn py_nil() -> PyValue {
    PyValue::Nil
}

pub fn py_bool(value: bool) -> PyValue {
    PyValue::Bool(value)
}

pub fn py_int(value: i64) -> PyValue {
    PyValue::Int(value)
}

pub fn py_float(value: f64) -> PyValue {
    PyValue::Float(value)
}

pub fn py_str(value: &str) -> PyValue {
    PyValue::Str(PyStr::owned(value))
}

// 💡 静的リテラル文字列（割り当てなし。生成コードの定数用）
pub fn py_str_lit(value: &'static str) -> PyValue {
    PyValue::Str(PyStr::Lit(value))
}

pub fn py_string(value: String) -> PyValue {
    // 💡 Stringの確保をそのままRc<str>へ移し、写し直さない
    PyValue::Str(PyStr::Owned(Rc::from(value.into_boxed_str())))
}

// 💡 文字列値へそろえる（既に文字列ならそのまま返す）
pub fn py_to_str_value(value: PyValue) -> PyValue {
    if matches!(value, PyValue::Str(_)) {
        return value;
    }
    py_string(py_str_of(value))
}

// 💡 短い文字列の使い回し（識別子・1文字など繰り返し現れるもの）
// 💡 上限を超えたら新規登録を止め、際限なく溜めない
thread_local! {
    static PY_INTERNED: RefCell<PyHashMap<Rc<str>, PyValue>> =
        RefCell::new(PyHashMap::default());
}

const PY_INTERN_MAX: usize = 8192;
const PY_INTERN_LEN: usize = 64;

pub fn py_intern_str(text: &str) -> PyValue {
    if text.len() > PY_INTERN_LEN {
        return py_str(text);
    }
    PY_INTERNED.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(value) = cache.get(text) {
            return value.clone();
        }
        let value = py_str(text);
        if cache.len() < PY_INTERN_MAX {
            if let PyValue::Str(PyStr::Owned(key)) = &value {
                cache.insert(key.clone(), value.clone());
            }
        }
        value
    })
}

// 💡 1文字の値（ASCIIは静的表、それ以外は使い回し）
pub fn py_char_value(r: char) -> PyValue {
    if r.is_ascii_graphic() || matches!(r, ' ' | '\t' | '\n' | '\r' | '\0')
    {
        return py_str_lit(py_ascii_str(r as u8));
    }
    let mut buf = [0u8; 4];
    py_intern_str(r.encode_utf8(&mut buf))
}

// 💡 ASCII1文字の静的文字列
fn py_ascii_str(byte: u8) -> &'static str {
    // 💡 制御文字は表で、それ以外は1文字リテラルの並びから引く
    const PRINTABLE: &str = concat!(
        " !\"#$%&'()*+,-./0123456789:;<=>?@",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`",
        "abcdefghijklmnopqrstuvwxyz{|}~",
    );
    match byte {
        0 => "\0",
        b'\t' => "\t",
        b'\n' => "\n",
        b'\r' => "\r",
        0x20..=0x7e => {
            &PRINTABLE[(byte - 0x20) as usize..(byte - 0x20) as usize + 1]
        }
        _ => "?",
    }
}

// 💡 必須引数の目印
pub fn py_missing() -> PyValue {
    PyValue::Type(PyStr::Lit("<missing>"))
}

// 💡 目印かどうか
fn py_is_missing(value: &PyValue) -> bool {
    matches!(value, PyValue::Type(name) if &**name == "<missing>")
}

// 💡 文字列として読む（文字列でなければ None）
pub fn py_as_str(value: &PyValue) -> Option<&str> {
    match value {
        PyValue::Str(v) => Some(v.as_str()),
        _ => None,
    }
}

// 📌 変数セル（クロージャが捕捉する変数）
#[derive(Clone)]
pub struct PyCell(Rc<RefCell<PyValue>>);

impl PyCell {
    pub fn new(value: PyValue) -> PyCell {
        PyCell(Rc::new(RefCell::new(value)))
    }

    pub fn get(&self) -> PyValue {
        self.0.borrow().clone()
    }

    pub fn set(&self, value: PyValue) {
        *self.0.borrow_mut() = value;
    }
}

// 📌 関数とクラスの構築
// 💡 通常の関数は関数ポインタごとに使い回す
// 💡 （名前参照のたびに割り当てない）
thread_local! {
    static PY_FUNC_VALUES: RefCell<PyHashMap<usize, PyValue>> =
        RefCell::new(PyHashMap::default());
}

pub fn py_func(
    name: &'static str,
    f: fn(PyValue, &[PyValue], &PyValue) -> PyValue,
) -> PyValue {
    PY_FUNC_VALUES.with(|values| {
        let mut values = values.borrow_mut();
        values
            .entry(f as usize)
            .or_insert_with(|| {
                PyValue::Func(Rc::new(PyFunc {
                    name: PyStr::Lit(name),
                    self_: PyValue::Nil,
                    f: Rc::new(f),
                }))
            })
            .clone()
    })
}

// 💡 クロージャ（捕捉変数を持つ関数）
pub fn py_func_closure(
    name: &str,
    f: Rc<dyn Fn(PyValue, &[PyValue], &PyValue) -> PyValue>,
) -> PyValue {
    PyValue::Func(Rc::new(PyFunc {
        name: PyStr::owned(name),
        self_: PyValue::Nil,
        f,
    }))
}

// 💡 self を差し替えた束縛メソッドを作る
pub fn py_bound(func: &PyValue, self_: PyValue) -> PyValue {
    match func {
        PyValue::Func(f) => PyValue::Func(Rc::new(PyFunc {
            name: f.name.clone(),
            self_,
            f: f.f.clone(),
        })),
        _ => func.clone(),
    }
}

// 💡 クラス値を作る（メソッドは名前と関数の組）
pub fn py_class(name: &str, methods: Vec<(&str, PyValue)>) -> PyValue {
    PyValue::Class(Rc::new(PyClass {
        name: PyStr::owned(name),
        methods: methods
            .into_iter()
            .map(|(method_name, func)| {
                (PyStr::owned(method_name), func)
            })
            .collect(),
    }))
}

// 💡 クラス登録表（生成コードがモジュール初期化で埋める）
thread_local! {
    static PY_CLASSES: RefCell<PyHashMap<String, PyValue>> =
        RefCell::new(PyHashMap::default());
}

// 💡 クラスを登録する
pub fn py_register_class(name: &str, class: PyValue) {
    PY_CLASSES.with(|classes| {
        classes.borrow_mut().insert(name.to_string(), class);
    });
}

// 💡 登録済みクラスを引く
// 💡 ast_nodes のクラスは登録されず、生成はフィールド表で行う
// 💡 （Go版 pyClasses と同じ扱い）ため、未登録でも空クラスを返す
pub fn py_class_value(name: &'static str) -> PyValue {
    if let Some(class) = py_registered_class(name) {
        return class;
    }
    // 💡 未登録クラス（ast_nodes等）も名前ごとに使い回す
    PY_CLASS_VALUES.with(|values| {
        let mut values = values.borrow_mut();
        values
            .entry(name)
            .or_insert_with(|| py_class(name, Vec::new()))
            .clone()
    })
}

thread_local! {
    static PY_CLASS_VALUES: RefCell<PyHashMap<&'static str, PyValue>> =
        RefCell::new(PyHashMap::default());
}

// 💡 登録済みクラスを引く（未登録は None）
fn py_registered_class(name: &str) -> Option<PyValue> {
    PY_CLASSES.with(|classes| classes.borrow().get(name).cloned())
}

// 💡 構文木ノードを作る
pub fn py_node(kind: &str) -> PyValue {
    py_node_with_capacity(PyStr::owned(kind), 0)
}

// 💡 静的な種別名でノードを作る（項目の容量も先に確保する）
pub fn py_node_lit(kind: &'static str, capacity: usize) -> PyValue {
    py_node_with_capacity(PyStr::Lit(kind), capacity)
}

fn py_node_with_capacity(kind: PyStr, capacity: usize) -> PyValue {
    PyValue::Node(Rc::new(RefCell::new(PyNode {
        kind,
        fields: Vec::with_capacity(capacity),
        filename: PyValue::Nil,
        ext_name: String::new(),
        bound: Vec::new(),
    })))
}

// 💡 例外値を作る
pub fn py_exc(type_name: &str, args: Vec<PyValue>) -> PyValue {
    PyValue::Exc(Rc::new(PyExc { type_name: type_name.to_string(), args }))
}

// 💡 例外の運搬用ラッパー。panic_any は Send を要求するが
// 💡 PyValue は Rc を含み Send でない。catch_unwind は同一
// 💡 スレッドで受ける前提で Send を名乗る（単一スレッド実行）
pub struct PyPanic(pub PyValue);

unsafe impl Send for PyPanic {}

// 💡 例外値を panic で投げる
pub fn py_throw(value: PyValue) -> ! {
    std::panic::panic_any(PyPanic(value))
}

// 💡 例外を投げる（PyValue::Exc を運ぶ）
pub fn py_raise_exc(type_name: &str, message: String) -> ! {
    py_throw(py_exc(type_name, vec![py_string(message)]))
}

// 💡 例外を投げる（引数つき、内部用）
fn py_panic_exc(type_name: &str, args: Vec<PyValue>) -> ! {
    py_throw(py_exc(type_name, args))
}

// 💡 行番号付きエラーを作る
pub fn py_saba_error(message: String, line: PyValue, filename: PyValue) -> PyValue {
    PyValue::SabaError(Rc::new(RefCell::new(PySabaError { message, line, filename })))
}

// 📌 引数の受け渡し
// 💡 キーワード引数の並びを作る（空なら Nil）
pub fn py_kw_pairs(pairs: &[(&'static str, PyValue)]) -> PyValue {
    if pairs.is_empty() {
        return PyValue::Nil;
    }
    PyValue::Kw(Rc::from(pairs))
}

// 💡 kw から名前で引く（Kw並び・Dictのどちらでも引ける）
pub fn py_kw_get(kw: &PyValue, name: &str) -> Option<PyValue> {
    match kw {
        PyValue::Kw(pairs) => pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.clone()),
        PyValue::Dict(dict) => dict.borrow().get_str(name),
        _ => None,
    }
}

// 💡 kw の全項目を順に渡す（Kw並び・Dict共通）
pub fn py_kw_each<F: FnMut(&str, &PyValue)>(kw: &PyValue, mut f: F) {
    match kw {
        PyValue::Kw(pairs) => {
            for (key, value) in pairs.iter() {
                f(key, value);
            }
        }
        PyValue::Dict(dict) => {
            let dict = dict.borrow();
            for (i, key) in dict.keys.iter().enumerate() {
                if let PyValue::Str(name) = key {
                    f(name, &dict.values[i]);
                }
            }
        }
        _ => {}
    }
}

// 💡 位置引数を取り出す（キーワード指定も拾う）
pub fn py_pos(
    pos: &[PyValue],
    kw: &PyValue,
    index: usize,
    name: &str,
    def: PyValue,
) -> PyValue {
    if index < pos.len() {
        return pos[index].clone();
    }
    if let Some(value) = py_kw_get(kw, name) {
        return value;
    }
    if py_is_missing(&def) {
        py_raise_exc("TypeError", format!("missing argument: {name}"));
    }
    def
}

// 💡 キーワード専用引数を取り出す
pub fn py_kw(kw: &PyValue, name: &str, def: PyValue) -> PyValue {
    if let Some(value) = py_kw_get(kw, name) {
        return value;
    }
    if py_is_missing(&def) {
        py_raise_exc("TypeError", format!("missing argument: {name}"));
    }
    def
}

// 💡 可変長位置引数をタプルで返す
pub fn py_varargs(pos: &[PyValue], from: usize) -> PyValue {
    if from >= pos.len() {
        return py_tuple_of(vec![]);
    }
    py_tuple_of(pos[from..].to_vec())
}

// 💡 残りのキーワード引数を辞書で返す
pub fn py_kwargs(kw: &PyValue, known: &[&str]) -> PyValue {
    let out = Rc::new(RefCell::new(PyDict::new()));
    py_kw_each(kw, |name, value| {
        if !known.contains(&name) {
            out.borrow_mut()
                .set(py_intern_str(name), value.clone());
        }
    });
    PyValue::Dict(out)
}

// 📌 反復と長さ
// 💡 リスト・タプル・辞書・集合・文字列を反復用に開く
pub fn py_iter(value: &PyValue) -> Vec<PyValue> {
    match value {
        PyValue::List(items) => items.borrow().clone(),
        PyValue::Tuple(items) => (**items).clone(),
        PyValue::Dict(dict) => dict.borrow().keys.clone(),
        PyValue::Set(set) => set.borrow().items.clone(),
        PyValue::Str(text) => text.chars().map(py_char_value).collect(),
        _ => py_raise_exc(
            "TypeError",
            format!("反復できない値です: {}", py_type_name(value)),
        ),
    }
}

// 📌 ループ用反復子
// 💡 for文・内包表記は並び全体を複製せず、添字で1つずつ読む
// 💡 （Pythonと同じく、反復中の追加は後続で見える）
pub struct PyIterOf {
    value: PyValue,
    index: usize,
}

pub fn py_iter_of(value: &PyValue) -> PyIterOf {
    match value {
        PyValue::List(_)
        | PyValue::Tuple(_)
        | PyValue::Dict(_)
        | PyValue::Set(_)
        | PyValue::Str(_) => PyIterOf {
            value: value.clone(),
            index: 0,
        },
        _ => py_raise_exc(
            "TypeError",
            format!("反復できない値です: {}", py_type_name(value)),
        ),
    }
}

// 💡 内包表記の容量見積もり（要素数が分かるものだけ）
pub fn py_len_hint(value: &PyValue) -> usize {
    match value {
        PyValue::List(items) => items.borrow().len(),
        PyValue::Tuple(items) => items.len(),
        PyValue::Dict(dict) => dict.borrow().keys.len(),
        PyValue::Set(set) => set.borrow().items.len(),
        _ => 0,
    }
}

impl Iterator for PyIterOf {
    type Item = PyValue;

    fn next(&mut self) -> Option<PyValue> {
        let index = self.index;
        let item = match &self.value {
            PyValue::List(items) => {
                items.borrow().get(index).cloned()
            }
            PyValue::Tuple(items) => items.get(index).cloned(),
            PyValue::Dict(dict) => {
                dict.borrow().keys.get(index).cloned()
            }
            PyValue::Set(set) => set.borrow().items.get(index).cloned(),
            PyValue::Str(text) => {
                // 💡 文字列は文字位置表で引く（全文走査を繰り返さない）
                let text = text.clone();
                return py_char_at(&text, index).map(|item| {
                    self.index += 1;
                    item
                });
            }
            _ => None,
        };
        if item.is_some() {
            self.index += 1;
        }
        item
    }
}

// 💡 長さ（文字列は文字数）
pub fn py_len(value: PyValue) -> PyValue {
    let len = match &value {
        PyValue::Str(text) => py_char_len(text),
        PyValue::List(items) => items.borrow().len(),
        PyValue::Tuple(items) => items.len(),
        PyValue::Dict(dict) => dict.borrow().keys.len(),
        PyValue::Set(set) => set.borrow().items.len(),
        _ => py_raise_exc(
            "TypeError",
            format!("長さを持たない値です: {}", py_type_name(&value)),
        ),
    };
    py_int(len as i64)
}

// 💡 Pythonの真偽判定
pub fn py_truthy(value: &PyValue) -> bool {
    match value {
        PyValue::Nil => false,
        PyValue::Bool(v) => *v,
        PyValue::Int(v) => *v != 0,
        PyValue::Float(v) => *v != 0.0,
        PyValue::Str(v) => !v.is_empty(),
        PyValue::List(v) => !v.borrow().is_empty(),
        PyValue::Tuple(v) => !v.is_empty(),
        PyValue::Dict(v) => !v.borrow().keys.is_empty(),
        PyValue::Set(v) => !v.borrow().items.is_empty(),
        _ => true,
    }
}

// 💡 型名（isinstanceとエラー表示用）
pub fn py_type_name(value: &PyValue) -> String {
    match value {
        PyValue::Nil => "NoneType".to_string(),
        PyValue::Bool(_) => "bool".to_string(),
        PyValue::Int(_) => "int".to_string(),
        PyValue::Float(_) => "float".to_string(),
        PyValue::Str(_) => "str".to_string(),
        PyValue::List(_) => "list".to_string(),
        PyValue::Tuple(_) => "tuple".to_string(),
        PyValue::Dict(_) => "dict".to_string(),
        PyValue::Set(_) => "set".to_string(),
        PyValue::Node(node) => node.borrow().kind.to_string(),
        PyValue::SabaError(_) => "SabaError".to_string(),
        PyValue::Exc(exc) => exc.type_name.clone(),
        PyValue::Func(_) | PyValue::Builtin(_) => {
            "function".to_string()
        }
        PyValue::Kw(_) => "dict".to_string(),
        PyValue::Class(_) | PyValue::Type(_) => "type".to_string(),
        PyValue::Module(_) => "module".to_string(),
        PyValue::Regex(_) => "Pattern".to_string(),
        PyValue::Match(_) => "Match".to_string(),
        PyValue::Star(inner) => py_type_name(inner),
    }
}

// 💡 数値として読む（boolは 0/1）
fn py_number(value: &PyValue) -> Option<f64> {
    match value {
        PyValue::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
        PyValue::Int(v) => Some(*v as f64),
        PyValue::Float(v) => Some(*v),
        _ => None,
    }
}

// 💡 整数として読む
fn py_int_value(value: &PyValue) -> Option<i64> {
    match value {
        PyValue::Bool(v) => Some(if *v { 1 } else { 0 }),
        PyValue::Int(v) => Some(*v),
        _ => None,
    }
}

// 📌 等価判定（Pythonの ==）
pub fn py_eq(left: PyValue, right: PyValue) -> bool {
    py_eq_ref(&left, &right)
}

// 💡 参照のまま比べる（複製を避ける）
pub fn py_eq_ref(left: &PyValue, right: &PyValue) -> bool {
    if matches!(left, PyValue::Nil) || matches!(right, PyValue::Nil) {
        return matches!(left, PyValue::Nil)
            && matches!(right, PyValue::Nil);
    }
    if let Some(ln) = py_number(left) {
        return py_number(right).map_or(false, |rn| ln == rn);
    }
    match (left, right) {
        (PyValue::Str(l), PyValue::Str(r)) => l == r,
        (PyValue::List(l), PyValue::List(r)) => {
            py_items_eq(&l.borrow(), &r.borrow())
        }
        (PyValue::Tuple(l), PyValue::Tuple(r)) => py_items_eq(l, r),
        (PyValue::Dict(l), PyValue::Dict(r)) => {
            let l = l.borrow();
            let r = r.borrow();
            if l.keys.len() != r.keys.len() {
                return false;
            }
            l.keys.iter().enumerate().all(|(i, key)| {
                r.get(key)
                    .map_or(false, |rv| py_eq_ref(&l.values[i], &rv))
            })
        }
        (PyValue::Set(l), PyValue::Set(r)) => {
            let l = l.borrow();
            let r = r.borrow();
            l.items.len() == r.items.len()
                && l.items.iter().all(|item| r.has(item))
        }
        (PyValue::Node(l), PyValue::Node(r)) => {
            if Rc::ptr_eq(l, r) {
                return true;
            }
            let l = l.borrow();
            let r = r.borrow();
            if l.kind != r.kind {
                return false;
            }
            // 💡 構文木ノードは項目の等価で比べる（Python版と同じ）
            match ast_node_fields(&l.kind) {
                Some(fields) => fields.iter().all(|name| {
                    let nil = PyValue::Nil;
                    py_eq_ref(
                        l.field(name).unwrap_or(&nil),
                        r.field(name).unwrap_or(&nil),
                    )
                }),
                None => false,
            }
        }
        (PyValue::Type(l), PyValue::Type(r)) => l == r,
        (PyValue::Module(l), PyValue::Module(r)) => l == r,
        (PyValue::Builtin(l), PyValue::Builtin(r)) => l == r,
        _ => py_is_ref(left, right),
    }
}

// 💡 並びの等価判定
fn py_items_eq(left: &[PyValue], right: &[PyValue]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right.iter())
            .all(|(l, r)| py_eq_ref(l, r))
}

// 💡 同一性（Pythonの is）。小さい整数と真偽値と文字列は値で比べる
pub fn py_is(left: PyValue, right: PyValue) -> bool {
    py_is_ref(&left, &right)
}

// 💡 参照のまま同一性を比べる
pub fn py_is_ref(left: &PyValue, right: &PyValue) -> bool {
    match (left, right) {
        (PyValue::Nil, PyValue::Nil) => true,
        (PyValue::Bool(l), PyValue::Bool(r)) => l == r,
        (PyValue::Int(l), PyValue::Int(r)) => l == r,
        (PyValue::Float(l), PyValue::Float(r)) => l == r,
        (PyValue::Str(l), PyValue::Str(r)) => l == r,
        (PyValue::List(l), PyValue::List(r)) => Rc::ptr_eq(l, r),
        (PyValue::Tuple(l), PyValue::Tuple(r)) => Rc::ptr_eq(l, r),
        (PyValue::Dict(l), PyValue::Dict(r)) => Rc::ptr_eq(l, r),
        (PyValue::Set(l), PyValue::Set(r)) => Rc::ptr_eq(l, r),
        (PyValue::Node(l), PyValue::Node(r)) => Rc::ptr_eq(l, r),
        (PyValue::Func(l), PyValue::Func(r)) => Rc::ptr_eq(l, r),
        (PyValue::Class(l), PyValue::Class(r)) => Rc::ptr_eq(l, r),
        (PyValue::Type(l), PyValue::Type(r)) => l == r,
        (PyValue::Module(l), PyValue::Module(r)) => l == r,
        (PyValue::Builtin(l), PyValue::Builtin(r)) => l == r,
        (PyValue::Kw(l), PyValue::Kw(r)) => Rc::ptr_eq(l, r),
        (PyValue::Regex(l), PyValue::Regex(r)) => Rc::ptr_eq(l, r),
        (PyValue::Match(l), PyValue::Match(r)) => Rc::ptr_eq(l, r),
        (PyValue::Exc(l), PyValue::Exc(r)) => Rc::ptr_eq(l, r),
        (PyValue::SabaError(l), PyValue::SabaError(r)) => Rc::ptr_eq(l, r),
        _ => false,
    }
}

// 📌 順序比較（Pythonの < など）。比べられなければ例外
pub fn py_compare(left: PyValue, right: PyValue) -> i64 {
    py_compare_ref(&left, &right)
}

// 💡 参照のまま比べる
pub fn py_compare_ref(left: &PyValue, right: &PyValue) -> i64 {
    if let (Some(ln), Some(rn)) = (py_number(left), py_number(right)) {
        return if ln < rn {
            -1
        } else if ln > rn {
            1
        } else {
            0
        };
    }
    if let (PyValue::Str(l), PyValue::Str(r)) = (left, right) {
        return match l.as_str().cmp(r.as_str()) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
    }
    if let (PyValue::Tuple(l), PyValue::Tuple(r)) = (left, right) {
        return py_items_compare(l, r);
    }
    if let (PyValue::List(l), PyValue::List(r)) = (left, right) {
        // 💡 同じリスト同士でも共有借用で比べられる
        return py_items_compare(&l.borrow(), &r.borrow());
    }
    py_raise_exc(
        "TypeError",
        format!(
            "比べられない値です: {} と {}",
            py_type_name(left),
            py_type_name(right)
        ),
    )
}

// 💡 並び同士の辞書式比較
fn py_items_compare(left: &[PyValue], right: &[PyValue]) -> i64 {
    for i in 0..left.len().min(right.len()) {
        if !py_eq_ref(&left[i], &right[i]) {
            return py_compare_ref(&left[i], &right[i]);
        }
    }
    match left.len().cmp(&right.len()) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

// 💡 含まれるか（Pythonの in）
pub fn py_in(item: PyValue, container: PyValue) -> bool {
    match &container {
        PyValue::Str(text) => match &item {
            PyValue::Str(sub) => text.contains(&**sub),
            _ => false,
        },
        PyValue::List(items) => items
            .borrow()
            .iter()
            .any(|entry| py_eq_ref(entry, &item)),
        PyValue::Tuple(items) => {
            items.iter().any(|entry| py_eq_ref(entry, &item))
        }
        PyValue::Dict(dict) => dict.borrow().find(&item).is_some(),
        PyValue::Set(set) => set.borrow().has(&item),
        _ => py_raise_exc("TypeError", "in の右辺に使えない値です".to_string()),
    }
}

// 💡 文字列定数の並びへの所属（集合リテラルを作らない）
pub fn py_in_strs(item: PyValue, candidates: &[&str]) -> bool {
    match &item {
        PyValue::Str(text) => {
            candidates.iter().any(|candidate| &**text == *candidate)
        }
        _ => false,
    }
}

// 💡 整数定数の並びへの所属
pub fn py_in_ints(item: PyValue, candidates: &[i64]) -> bool {
    match py_number(&item) {
        Some(number) => candidates
            .iter()
            .any(|candidate| number == *candidate as f64),
        None => false,
    }
}

// 📌 四則演算（Pythonの意味にそろえる）
// 💡 演算子は生成コードが渡す番号で受ける
// 💡 （0:+ 1:- 2:* 3:/ 4:// 5:% 6:** 7:& 8:| 9:^ 10:<< 11:>>）
const PY_OP_SYMBOLS: [&str; 12] = [
    "+", "-", "*", "/", "//", "%", "**", "&", "|", "^", "<<", ">>",
];

pub fn py_bin_op(op: u8, left: PyValue, right: PyValue) -> PyValue {
    match op {
        0 => {
            if let (PyValue::Str(l), PyValue::Str(r)) = (&left, &right) {
                if l.is_empty() {
                    return right.clone();
                }
                if r.is_empty() {
                    return left.clone();
                }
                let mut out = String::with_capacity(l.len() + r.len());
                out.push_str(l);
                out.push_str(r);
                return py_string(out);
            }
            if let (PyValue::List(l), PyValue::List(r)) = (&left, &right) {
                let mut out = l.borrow().clone();
                out.extend(r.borrow().iter().cloned());
                return PyValue::List(Rc::new(RefCell::new(out)));
            }
            if let (PyValue::Tuple(l), PyValue::Tuple(r)) = (&left, &right) {
                let mut out = (**l).clone();
                out.extend(r.iter().cloned());
                return PyValue::Tuple(Rc::new(out));
            }
        }
        2 => {
            if let PyValue::Str(text) = &left {
                if let Some(n) = py_int_value(&right) {
                    if n <= 0 {
                        return py_str_lit("");
                    }
                    return py_string(text.repeat(n as usize));
                }
            }
            if let PyValue::List(items) = &left {
                if let Some(n) = py_int_value(&right) {
                    let mut out = Vec::with_capacity(
                        items.borrow().len() * n.max(0) as usize,
                    );
                    for _ in 0..n {
                        out.extend(items.borrow().iter().cloned());
                    }
                    return PyValue::List(Rc::new(RefCell::new(out)));
                }
            }
        }
        5 => {
            if let PyValue::Str(format) = &left {
                return py_string(py_percent_format(format, &right));
            }
        }
        8 => {
            if let (PyValue::Set(l), PyValue::Set(r)) = (&left, &right) {
                let out = Rc::new(RefCell::new(PySet::new()));
                for item in l.borrow().items.iter().chain(r.borrow().items.iter()) {
                    out.borrow_mut().add(item.clone());
                }
                return PyValue::Set(out);
            }
            if let (PyValue::Dict(l), PyValue::Dict(r)) = (&left, &right) {
                let out = Rc::new(RefCell::new(PyDict::new()));
                for dict in [l, r] {
                    let dict = dict.borrow();
                    for (i, key) in dict.keys.iter().enumerate() {
                        out.borrow_mut().set(key.clone(), dict.values[i].clone());
                    }
                }
                return PyValue::Dict(out);
            }
        }
        7 => {
            if let (PyValue::Set(l), PyValue::Set(r)) = (&left, &right) {
                let out = Rc::new(RefCell::new(PySet::new()));
                for item in &l.borrow().items {
                    if r.borrow().has(item) {
                        out.borrow_mut().add(item.clone());
                    }
                }
                return PyValue::Set(out);
            }
        }
        1 => {
            if let (PyValue::Set(l), PyValue::Set(r)) = (&left, &right) {
                let out = Rc::new(RefCell::new(PySet::new()));
                for item in &l.borrow().items {
                    if !r.borrow().has(item) {
                        out.borrow_mut().add(item.clone());
                    }
                }
                return PyValue::Set(out);
            }
        }
        _ => {}
    }
    let (Some(ln), Some(rn)) = (py_number(&left), py_number(&right)) else {
        py_raise_exc(
            "TypeError",
            format!(
                "演算できない値です: {} {} {}",
                py_type_name(&left),
                PY_OP_SYMBOLS[op as usize],
                py_type_name(&right)
            ),
        );
    };
    let li = py_int_value(&left);
    let ri = py_int_value(&right);
    let both_int = li.is_some() && ri.is_some();
    let (li, ri) = (li.unwrap_or(0), ri.unwrap_or(0));
    match op {
        0 => {
            if both_int { py_int(li.wrapping_add(ri)) } else { py_float(ln + rn) }
        }
        1 => {
            if both_int { py_int(li.wrapping_sub(ri)) } else { py_float(ln - rn) }
        }
        2 => {
            if both_int { py_int(li.wrapping_mul(ri)) } else { py_float(ln * rn) }
        }
        3 => {
            if rn == 0.0 {
                py_raise_exc("ZeroDivisionError", "division by zero".to_string());
            }
            py_float(ln / rn)
        }
        4 => {
            if rn == 0.0 {
                py_raise_exc("ZeroDivisionError", "division by zero".to_string());
            }
            if both_int {
                let mut q = li.wrapping_div(ri);
                if li.wrapping_rem(ri) != 0 && ((li < 0) != (ri < 0)) {
                    q -= 1;
                }
                py_int(q)
            } else {
                py_float((ln / rn).floor())
            }
        }
        5 => {
            if rn == 0.0 {
                py_raise_exc("ZeroDivisionError", "modulo by zero".to_string());
            }
            if both_int {
                let mut r = li.wrapping_rem(ri);
                if r != 0 && ((r < 0) != (ri < 0)) {
                    r += ri;
                }
                py_int(r)
            } else {
                py_float(ln - (ln / rn).floor() * rn)
            }
        }
        6 => {
            if both_int && ri >= 0 {
                py_int((li as f64).powf(ri as f64) as i64)
            } else {
                py_float(ln.powf(rn))
            }
        }
        7 if both_int => py_int(li & ri),
        8 if both_int => py_int(li | ri),
        9 if both_int => py_int(li ^ ri),
        10 if both_int => {
            // 💡 Go版と同じく、範囲外のシフト量は 0 になる
            if !(0..64).contains(&ri) { py_int(0) } else { py_int(li << ri) }
        }
        11 if both_int => {
            if ri < 0 {
                py_int(0)
            } else if ri >= 64 {
                py_int(if li < 0 { -1 } else { 0 })
            } else {
                py_int(li >> ri)
            }
        }
        _ => py_raise_exc(
            "TypeError",
            format!("演算できない値です: {}", PY_OP_SYMBOLS[op as usize]),
        ),
    }
}

// 💡 文字列の % 書式（%s・%d・%r 程度）
fn py_percent_format(format: &str, right: &PyValue) -> String {
    let values: Vec<PyValue> = match right {
        PyValue::Tuple(items) => (**items).clone(),
        _ => vec![right.clone()],
    };
    let bytes = format.as_bytes();
    let mut out = String::new();
    let mut index = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' || i + 1 >= bytes.len() {
            // 💡 マルチバイト文字を壊さないよう1文字ずつ写す
            let ch_len = format[i..].chars().next().unwrap().len_utf8();
            out.push_str(&format[i..i + ch_len]);
            i += ch_len;
            continue;
        }
        let verb = bytes[i + 1];
        i += 2;
        if verb == b'%' {
            out.push('%');
            continue;
        }
        let value = values.get(index).cloned().unwrap_or(PyValue::Nil);
        index += 1;
        match verb {
            b's' => out.push_str(&py_str_of(value)),
            b'r' => out.push_str(&py_repr(value)),
            b'd' | b'i' => {
                let n = py_number(&value).unwrap_or(0.0);
                out.push_str(&(n as i64).to_string());
            }
            _ => {
                out.push('%');
                out.push(verb as char);
            }
        }
    }
    out
}

// 💡 単項演算（0:not 1:- 2:+ 3:~）
pub fn py_unary_op(op: u8, value: PyValue) -> PyValue {
    match op {
        0 => return py_bool(!py_truthy(&value)),
        1 => {
            if let Some(n) = py_int_value(&value) {
                return py_int(n.wrapping_neg());
            }
            if let Some(f) = py_number(&value) {
                return py_float(-f);
            }
        }
        2 => {
            if let Some(n) = py_int_value(&value) {
                return py_int(n);
            }
            if let Some(f) = py_number(&value) {
                return py_float(f);
            }
        }
        3 => {
            if let Some(n) = py_int_value(&value) {
                return py_int(!n);
            }
        }
        _ => {}
    }
    py_raise_exc("TypeError", "単項演算できない値です".to_string())
}

// 💡 複合代入（リストの += はその場で伸ばす。番号は二項演算と同じ）
pub fn py_aug_op(op: u8, current: PyValue, value: PyValue) -> PyValue {
    if op == 0 {
        if let PyValue::List(items) = &current {
            items.borrow_mut().extend(py_iter(&value));
            return current;
        }
    }
    if op == 8 {
        if let PyValue::Set(set) = &current {
            for item in py_iter(&value) {
                set.borrow_mut().add(item);
            }
            return current;
        }
        if let (PyValue::Dict(dict), PyValue::Dict(other)) =
            (&current, &value)
        {
            // 💡 同じ辞書同士でも借用が衝突しないよう先に写す
            let entries: Vec<(PyValue, PyValue)> = {
                let other = other.borrow();
                other
                    .keys
                    .iter()
                    .cloned()
                    .zip(other.values.iter().cloned())
                    .collect()
            };
            for (key, entry) in entries {
                dict.borrow_mut().set(key, entry);
            }
            return current;
        }
    }
    py_bin_op(op, current, value)
}


// 📌 大きい文字列の文字位置キャッシュ
// 💡 字句解析はソース全文へ1文字ずつ添字・スライスで触るため、
// 💡 毎回全文を走査すると二乗になる。文字のバイト位置表を
// 💡 文字列ごとに1回だけ作って使い回す。表は文字列本体への
// 💡 参照を保持するので、同じ先頭ポインタ＋長さは同じ内容を指す
// 💡 直近に使ったものを末尾に置き、探索は末尾から行う
thread_local! {
    static PY_STRING_CACHE: RefCell<Vec<(PyStr, Vec<usize>)>> =
        RefCell::new(Vec::new());
}

// 💡 キャッシュ対象にする最小バイト数（小さい文字列はその場で数える）
const PY_STRING_CACHE_MIN: usize = 512;

// 💡 文字列の同一性キー（先頭ポインタ＋長さ）
fn py_str_identity(text: &PyStr) -> (usize, usize) {
    (text.as_ptr() as usize, text.len())
}

// 💡 文字位置表を借りて使う（表自体の複製はしない）
fn py_with_offsets<T, F: FnOnce(&[usize]) -> T>(text: &PyStr, f: F) -> T {
    let identity = py_str_identity(text);
    PY_STRING_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((cached, offsets)) = cache.last() {
            if py_str_identity(cached) == identity {
                return f(offsets);
            }
        }
        if let Some(at) = cache
            .iter()
            .rposition(|(cached, _)| py_str_identity(cached) == identity)
        {
            // 💡 直近使用を末尾へ寄せ、次回は先頭の比較で当てる
            let entry = cache.remove(at);
            cache.push(entry);
            return f(&cache.last().unwrap().1);
        }
        let mut offsets: Vec<usize> =
            text.char_indices().map(|(at, _)| at).collect();
        offsets.push(text.len());
        if cache.len() >= 4 {
            cache.remove(0);
        }
        cache.push((text.clone(), offsets));
        f(&cache.last().unwrap().1)
    })
}

// 💡 文字数（大きい文字列は位置表で数える）
pub fn py_char_len(text: &PyStr) -> usize {
    if text.len() < PY_STRING_CACHE_MIN {
        return text.chars().count();
    }
    py_with_offsets(text, |offsets| offsets.len() - 1)
}

// 💡 添字の文字を引く。範囲外は None
pub fn py_char_at(text: &PyStr, index: usize) -> Option<PyValue> {
    if text.len() < PY_STRING_CACHE_MIN {
        return text.chars().nth(index).map(py_char_value);
    }
    let range = py_with_offsets(text, |offsets| {
        if index + 1 >= offsets.len() {
            None
        } else {
            Some((offsets[index], offsets[index + 1]))
        }
    })?;
    text[range.0..range.1]
        .chars()
        .next()
        .map(py_char_value)
}

// 📌 添字アクセス
pub fn py_index(container: PyValue, index: PyValue) -> PyValue {
    match &container {
        PyValue::Str(text) => {
            let Some(n) = py_int_value(&index) else {
                py_raise_exc(
                    "TypeError",
                    "添字は整数にしてください".to_string(),
                );
            };
            if text.len() < PY_STRING_CACHE_MIN {
                let found = if n >= 0 {
                    text.chars().nth(n as usize)
                } else {
                    text.chars().rev().nth((-n - 1) as usize)
                };
                return match found {
                    Some(r) => py_char_value(r),
                    None => py_raise_exc(
                        "IndexError",
                        "index out of range".to_string(),
                    ),
                };
            }
            let range = py_with_offsets(text, |offsets| {
                let at = py_index_int(&index, offsets.len() - 1);
                (offsets[at], offsets[at + 1])
            });
            text[range.0..range.1]
                .chars()
                .next()
                .map(py_char_value)
                .unwrap_or_else(|| py_str_lit(""))
        }
        PyValue::List(items) => {
            let items = items.borrow();
            items[py_index_int(&index, items.len())].clone()
        }
        PyValue::Tuple(items) => {
            items[py_index_int(&index, items.len())].clone()
        }
        PyValue::Dict(dict) => match dict.borrow().get(&index) {
            Some(value) => value,
            None => py_panic_exc("KeyError", vec![index]),
        },
        _ => py_raise_exc(
            "TypeError",
            format!("添字で読めない値です: {}", py_type_name(&container)),
        ),
    }
}

// 💡 添字を範囲内へそろえる（負数は末尾から）
fn py_index_int(index: &PyValue, size: usize) -> usize {
    let Some(mut n) = py_int_value(index) else {
        py_raise_exc("TypeError", "添字は整数にしてください".to_string());
    };
    if n < 0 {
        n += size as i64;
    }
    if n < 0 || n >= size as i64 {
        py_raise_exc("IndexError", "index out of range".to_string());
    }
    n as usize
}

// 💡 スライスの範囲をPythonの規則でそろえる
fn py_slice_bounds(
    size: i64,
    lo: &PyValue,
    hi: &PyValue,
    stride: i64,
) -> (i64, i64) {
    let bound = |value: &PyValue, def: i64| -> i64 {
        if matches!(value, PyValue::Nil) {
            return def;
        }
        let Some(mut n) = py_int_value(value) else {
            py_raise_exc("TypeError", "スライスは整数にしてください".to_string());
        };
        if n < 0 {
            n += size;
        }
        if stride > 0 {
            n.clamp(0, size)
        } else {
            n.clamp(-1, size - 1)
        }
    };
    if stride > 0 {
        (bound(lo, 0), bound(hi, size))
    } else {
        (bound(lo, size - 1), bound(hi, -1))
    }
}

// 💡 スライス（文字列・リスト・タプル）
pub fn py_slice(
    container: PyValue,
    lo: PyValue,
    hi: PyValue,
    step: PyValue,
) -> PyValue {
    let mut stride = 1i64;
    if !matches!(step, PyValue::Nil) {
        match py_int_value(&step) {
            Some(s) if s != 0 => stride = s,
            _ => py_raise_exc(
                "ValueError",
                "slice step cannot be zero".to_string(),
            ),
        }
    }
    if let PyValue::Str(text) = &container {
        let size = py_char_len(text) as i64;
        let (start, stop) = py_slice_bounds(size, &lo, &hi, stride);
        if stride == 1 {
            if start >= stop {
                return py_str_lit("");
            }
            // 💡 文字位置をバイト位置へ直す（大きい文字列は位置表）
            let byte_at = |at: i64| -> usize {
                if text.len() < PY_STRING_CACHE_MIN {
                    if at >= size {
                        text.len()
                    } else {
                        text.char_indices()
                            .nth(at as usize)
                            .map(|(byte, _)| byte)
                            .unwrap_or(text.len())
                    }
                } else {
                    py_with_offsets(text, |offsets| offsets[at as usize])
                }
            };
            let slice = &text[byte_at(start)..byte_at(stop)];
            // 💡 識別子など短い切り出しは使い回す
            return py_intern_str(slice);
        }
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut i = start;
        if stride > 0 {
            while i < stop {
                out.push(chars[i as usize]);
                i += stride;
            }
        } else {
            while i > stop {
                out.push(chars[i as usize]);
                i += stride;
            }
        }
        return py_string(out);
    }
    let is_tuple = matches!(container, PyValue::Tuple(_));
    let items = py_iter(&container);
    let (start, stop) = py_slice_bounds(items.len() as i64, &lo, &hi, stride);
    let mut out = Vec::new();
    let mut i = start;
    if stride > 0 {
        while i < stop {
            out.push(items[i as usize].clone());
            i += stride;
        }
    } else {
        while i > stop {
            out.push(items[i as usize].clone());
            i += stride;
        }
    }
    if is_tuple {
        py_tuple_of(out)
    } else {
        py_list_of(out)
    }
}

// 💡 添字への代入
pub fn py_set_index(container: PyValue, index: PyValue, value: PyValue) {
    match &container {
        PyValue::List(items) => {
            let at = py_index_int(&index, items.borrow().len());
            items.borrow_mut()[at] = value;
        }
        PyValue::Dict(dict) => dict.borrow_mut().set(index, value),
        _ => py_raise_exc("TypeError", "添字へ代入できない値です".to_string()),
    }
}

// 💡 添字の削除
pub fn py_del_index(container: PyValue, index: PyValue) {
    match &container {
        PyValue::Dict(dict) => dict.borrow_mut().del(&index),
        PyValue::List(items) => {
            let at = py_index_int(&index, items.borrow().len());
            items.borrow_mut().remove(at);
        }
        _ => py_raise_exc("TypeError", "添字を消せない値です".to_string()),
    }
}

// 💡 スライスの削除
pub fn py_del_slice(
    container: PyValue,
    lo: PyValue,
    hi: PyValue,
    _step: PyValue,
) {
    let PyValue::List(items) = &container else {
        py_raise_exc("TypeError", "スライスを消せない値です".to_string());
    };
    let size = items.borrow().len() as i64;
    let bound = |value: &PyValue, def: i64| -> i64 {
        if matches!(value, PyValue::Nil) {
            return def;
        }
        let mut n = py_int_value(value).unwrap_or(0);
        if n < 0 {
            n += size;
        }
        n.clamp(0, size)
    };
    let start = bound(&lo, 0);
    let stop = bound(&hi, size);
    if start < stop {
        items.borrow_mut().drain(start as usize..stop as usize);
    }
}

// 📌 文字列化（Pythonの str）
pub fn py_str_of(value: PyValue) -> String {
    match &value {
        PyValue::Nil => "None".to_string(),
        PyValue::Bool(v) => if *v { "True" } else { "False" }.to_string(),
        PyValue::Int(v) => v.to_string(),
        PyValue::Float(v) => py_float_str(*v),
        PyValue::Str(v) => v.to_string(),
        PyValue::SabaError(error) => error.borrow().format(),
        PyValue::Exc(exc) => {
            if exc.args.len() == 1 {
                py_str_of(exc.args[0].clone())
            } else {
                py_repr(value)
            }
        }
        PyValue::Type(name) => format!("<class '{name}'>"),
        PyValue::Class(class) => format!("<class '{}'>", class.name),
        PyValue::Builtin(name) => {
            format!("<built-in function {name}>")
        }
        PyValue::Kw(_) => "{}".to_string(),
        _ => py_repr(value),
    }
}

// 💡 文字列として借りる（文字列でなければ文字列化して所有する）
pub fn py_str_cow<'a>(value: &'a PyValue) -> std::borrow::Cow<'a, str> {
    match value {
        PyValue::Str(text) => std::borrow::Cow::Borrowed(text.as_str()),
        _ => std::borrow::Cow::Owned(py_str_of(value.clone())),
    }
}

// 💡 文字列化して直接書き込む（中間のStringを作らない）
pub fn py_push_str_of(out: &mut String, value: &PyValue) {
    use std::fmt::Write as _;
    match value {
        PyValue::Str(text) => out.push_str(text),
        PyValue::Nil => out.push_str("None"),
        PyValue::Bool(v) => {
            out.push_str(if *v { "True" } else { "False" })
        }
        PyValue::Int(v) => {
            let _ = write!(out, "{v}");
        }
        _ => out.push_str(&py_str_of(value.clone())),
    }
}

// 💡 小数の表示（Pythonの repr と同じ最短形、整数値でも .0 を付ける）
fn py_float_str(value: f64) -> String {
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    if value.is_nan() {
        return "nan".to_string();
    }
    if value == 0.0 {
        return if value.is_sign_negative() { "-0.0" } else { "0.0" }.to_string();
    }
    // 💡 指数表記から10進指数を取り出し、Pythonの表記規則で選ぶ
    // 💡 （指数が -4 以上 16 未満なら固定表記、それ以外は指数表記）
    let sci = format!("{value:e}");
    let (mantissa, exp_text) = sci.split_once('e').unwrap();
    let exp: i32 = exp_text.parse().unwrap_or(0);
    if (-4..16).contains(&exp) {
        let text = format!("{value}");
        if text.contains('.') {
            text
        } else {
            format!("{text}.0")
        }
    } else {
        let sign = if exp < 0 { "-" } else { "+" };
        format!("{mantissa}e{sign}{:02}", exp.abs())
    }
}

// 📌 表現文字列（Pythonの repr）
pub fn py_repr(value: PyValue) -> String {
    match &value {
        PyValue::Str(text) => py_repr_string(text),
        PyValue::List(items) => {
            let parts: Vec<String> =
                items.borrow().iter().map(|item| py_repr(item.clone())).collect();
            format!("[{}]", parts.join(", "))
        }
        PyValue::Tuple(items) => {
            let parts: Vec<String> =
                items.iter().map(|item| py_repr(item.clone())).collect();
            if parts.len() == 1 {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        PyValue::Dict(dict) => {
            let dict = dict.borrow();
            let parts: Vec<String> = dict
                .keys
                .iter()
                .enumerate()
                .map(|(i, key)| {
                    format!("{}: {}", py_repr(key.clone()), py_repr(dict.values[i].clone()))
                })
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        PyValue::Set(set) => {
            let set = set.borrow();
            if set.items.is_empty() {
                return "set()".to_string();
            }
            let parts: Vec<String> =
                set.items.iter().map(|item| py_repr(item.clone())).collect();
            format!("{{{}}}", parts.join(", "))
        }
        PyValue::Node(node) => {
            let node = node.borrow();
            match ast_node_fields(&node.kind) {
                Some(fields) => {
                    let parts: Vec<String> = fields
                        .iter()
                        .map(|name| {
                            format!(
                                "{name}={}",
                                py_repr(
                                    node.field(name)
                                        .cloned()
                                        .unwrap_or(PyValue::Nil)
                                )
                            )
                        })
                        .collect();
                    format!("{}({})", node.kind, parts.join(", "))
                }
                None => format!("<{}>", node.kind),
            }
        }
        _ => py_str_of(value),
    }
}

// 💡 文字列の repr（引用符とエスケープは Python 形式）
fn py_repr_string(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for r in text.chars() {
        match r {
            _ if r == quote || r == '\\' => {
                out.push('\\');
                out.push(r);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ if (r as u32) < 0x20 || r as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", r as u32));
            }
            // 💡 制御文字以外の非表示文字は近似で逃がす
            _ if r.is_control() => {
                if (r as u32) <= 0xffff {
                    out.push_str(&format!("\\u{:04x}", r as u32));
                } else {
                    out.push_str(&format!("\\U{:08x}", r as u32));
                }
            }
            _ => out.push(r),
        }
    }
    out.push(quote);
    out
}

// 💡 並べ替え（Pythonの sorted。安定ソート）
fn py_sorted(
    items: Vec<PyValue>,
    key_fn: Option<PyValue>,
    reverse: bool,
) -> Vec<PyValue> {
    if key_fn.is_none() {
        let mut items = items;
        items.sort_by(|a, b| {
            let ordering = py_compare_ref(a, b).cmp(&0);
            if reverse { ordering.reverse() } else { ordering }
        });
        return items;
    }
    let key_fn = key_fn.unwrap();
    let mut entries: Vec<(PyValue, PyValue)> = items
        .into_iter()
        .map(|item| {
            let key = py_call(
                key_fn.clone(),
                std::slice::from_ref(&item),
                &PyValue::Nil,
            );
            (item, key)
        })
        .collect();
    entries.sort_by(|a, b| {
        let ordering = py_compare_ref(&a.1, &b.1).cmp(&0);
        if reverse { ordering.reverse() } else { ordering }
    });
    entries.into_iter().map(|(item, _)| item).collect()
}

// 💡 オブジェクトの識別子（Pythonの id）
pub fn py_id(value: PyValue) -> PyValue {
    let id = match &value {
        PyValue::Str(v) => v.as_ptr() as usize,
        PyValue::List(v) => Rc::as_ptr(v) as usize,
        PyValue::Tuple(v) => Rc::as_ptr(v) as usize,
        PyValue::Dict(v) => Rc::as_ptr(v) as usize,
        PyValue::Set(v) => Rc::as_ptr(v) as usize,
        PyValue::Node(v) => Rc::as_ptr(v) as usize,
        PyValue::Func(v) => Rc::as_ptr(v) as usize,
        PyValue::Class(v) => Rc::as_ptr(v) as usize,
        PyValue::Type(v) => v.as_ptr() as usize,
        PyValue::Module(v) => v.as_ptr() as usize,
        PyValue::Builtin(v) => v.as_ptr() as usize,
        PyValue::Kw(v) => Rc::as_ptr(v) as *const () as usize,
        PyValue::Regex(v) => Rc::as_ptr(v) as usize,
        PyValue::Match(v) => Rc::as_ptr(v) as usize,
        PyValue::Exc(v) => Rc::as_ptr(v) as usize,
        PyValue::SabaError(v) => Rc::as_ptr(v) as usize,
        // 💡 値型は内容から安定した番号を作る
        PyValue::Nil => 0x1000,
        PyValue::Bool(v) => if *v { 0x1001 } else { 0x1002 },
        PyValue::Int(v) => (*v as usize).wrapping_mul(2).wrapping_add(0x2000),
        PyValue::Float(v) => (v.to_bits() as usize) ^ 0x3000,
        PyValue::Star(inner) => return py_id((**inner).clone()),
    };
    py_int(id as i64)
}

// 📌 生成コード用の入れ物生成
// 💡 リストリテラル（Star展開を含む）
pub fn py_list_of(items: Vec<PyValue>) -> PyValue {
    // 💡 Star展開が無ければ並びをそのまま使う
    if !items.iter().any(|item| matches!(item, PyValue::Star(_))) {
        return PyValue::List(Rc::new(RefCell::new(items)));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            PyValue::Star(inner) => out.extend(py_iter(&inner)),
            _ => out.push(item),
        }
    }
    PyValue::List(Rc::new(RefCell::new(out)))
}

// 💡 タプルリテラル（Star展開を含む）
pub fn py_tuple_of(items: Vec<PyValue>) -> PyValue {
    if !items.iter().any(|item| matches!(item, PyValue::Star(_))) {
        return PyValue::Tuple(Rc::new(items));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            PyValue::Star(inner) => out.extend(py_iter(&inner)),
            _ => out.push(item),
        }
    }
    PyValue::Tuple(Rc::new(out))
}

// 💡 集合リテラル（Star展開を含む）
pub fn py_set_of(items: Vec<PyValue>) -> PyValue {
    let out =
        Rc::new(RefCell::new(PySet::with_capacity(items.len())));
    for item in items {
        match item {
            PyValue::Star(inner) => {
                for entry in py_iter(&inner) {
                    out.borrow_mut().add(entry);
                }
            }
            _ => out.borrow_mut().add(item),
        }
    }
    PyValue::Set(out)
}

// 💡 辞書リテラル（キーと値の交互、**展開は Star で渡す）
pub fn py_dict_of(pairs: Vec<PyValue>) -> PyValue {
    let out = Rc::new(RefCell::new(PyDict::with_capacity(
        pairs.len() / 2,
    )));
    let mut i = 0;
    while i < pairs.len() {
        match &pairs[i] {
            PyValue::Star(inner) => {
                if let PyValue::Dict(dict) = &**inner {
                    let dict = dict.borrow();
                    for (j, key) in dict.keys.iter().enumerate() {
                        out.borrow_mut()
                            .set(key.clone(), dict.values[j].clone());
                    }
                }
                i += 1;
            }
            _ => {
                out.borrow_mut().set(pairs[i].clone(), pairs[i + 1].clone());
                i += 2;
            }
        }
    }
    PyValue::Dict(out)
}

// 💡 キーワード引数の辞書（空なら Nil）
pub fn py_kw_dict(pairs: Vec<PyValue>) -> PyValue {
    if pairs.is_empty() {
        return PyValue::Nil;
    }
    py_dict_of(pairs)
}

// 💡 呼び出し引数のStar展開（無ければ並びをそのまま使う）
pub fn py_expand_args(pos: &[PyValue]) -> Vec<PyValue> {
    if !pos.iter().any(|item| matches!(item, PyValue::Star(_))) {
        return pos.to_vec();
    }
    let mut out = Vec::with_capacity(pos.len());
    for item in pos {
        match item {
            PyValue::Star(inner) => out.extend(py_iter(inner)),
            _ => out.push(item.clone()),
        }
    }
    out
}

// 💡 キーワード展開を混ぜる
pub fn py_merge_kw(kw: PyValue, extra: PyValue) -> PyValue {
    let out = Rc::new(RefCell::new(PyDict::new()));
    py_kw_each(&kw, |name, value| {
        out.borrow_mut().set(py_intern_str(name), value.clone());
    });
    if let PyValue::Dict(dict) = &extra {
        let dict = dict.borrow();
        for (i, key) in dict.keys.iter().enumerate() {
            out.borrow_mut().set(key.clone(), dict.values[i].clone());
        }
    } else {
        py_kw_each(&extra, |name, value| {
            out.borrow_mut().set(py_intern_str(name), value.clone());
        });
    }
    PyValue::Dict(out)
}

// 💡 Star展開の目印を作る
pub fn py_star(value: PyValue) -> PyValue {
    PyValue::Star(Box::new(value))
}

// 📌 例外の送出と捕捉
// 💡 raise 文。例外でない値は TypeError にする
fn py_raise(value: PyValue) -> ! {
    match value {
        PyValue::SabaError(_) | PyValue::Exc(_) => py_throw(value),
        _ => py_raise_exc(
            "TypeError",
            "例外でない値を raise できません".to_string(),
        ),
    }
}

// 💡 raise 文の値形式（必ず panic する）
pub fn py_raise_value(value: PyValue) -> PyValue {
    py_raise(value)
}

// 💡 例外の型名（例外でなければ空）
fn py_exc_type_name(value: &PyValue) -> String {
    match value {
        PyValue::SabaError(_) => "SabaError".to_string(),
        PyValue::Exc(exc) => exc.type_name.clone(),
        _ => String::new(),
    }
}

// 💡 except の型指定に合うか
fn py_exc_matches(value: &PyValue, types: &[String]) -> bool {
    if types.is_empty() {
        return true;
    }
    let name = py_exc_type_name(value);
    types.iter().any(|typ| {
        typ == &name
            || typ == "Exception"
            || typ == "BaseException"
            // 💡 LookupError は KeyError / IndexError の親
            || (typ == "LookupError"
                && (name == "KeyError" || name == "IndexError"))
    })
}

// 📌 try 文の実行（return/break/continue は流れとして返す）
// 💡 handler は例外値を受けて (flow, value) を返す。
// 💡 types が空なら全ての例外を捕捉する
pub struct PyHandler {
    pub types: Vec<String>,
    pub body: Rc<dyn Fn(PyValue) -> (String, PyValue)>,
}

// 💡 本体・ハンドラ・finally を Python の順序で実行する
pub fn py_try(
    body: impl FnOnce() -> (String, PyValue),
    handlers: Vec<PyHandler>,
    finally: Option<Rc<dyn Fn()>>,
) -> (String, PyValue) {
    let (mut flow, mut value, mut pending) = py_run_catching(body);
    if let Some(exc) = pending.take() {
        let mut matched = false;
        for handler in &handlers {
            if py_exc_matches(&exc, &handler.types) {
                let body = handler.body.clone();
                let exc = exc.clone();
                let (f, v, p) = py_run_catching(move || body(exc));
                flow = f;
                value = v;
                pending = p;
                matched = true;
                break;
            }
        }
        if !matched {
            pending = Some(exc);
        }
    }
    if let Some(finally) = finally {
        // 💡 finally 内の例外はそのまま伝播する
        finally();
    }
    if let Some(exc) = pending {
        py_throw(exc);
    }
    (flow, value)
}

// 💡 例外を捕まえて流れと一緒に返す
fn py_run_catching(
    body: impl FnOnce() -> (String, PyValue),
) -> (String, PyValue, Option<PyValue>) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok((flow, value)) => (flow, value, None),
        Err(payload) => match payload.downcast::<PyPanic>() {
            Ok(exc) => {
                if py_exc_type_name(&exc.0).is_empty() {
                    py_throw(exc.0);
                }
                (String::new(), PyValue::Nil, Some(exc.0))
            }
            // 💡 PyValue でない panic はそのまま伝播する
            Err(payload) => std::panic::resume_unwind(payload),
        },
    }
}

// 💡 タプル展開の要素数検査
pub fn py_unpack(value: PyValue, count: usize) -> Vec<PyValue> {
    let items = py_iter(&value);
    if items.len() != count {
        py_raise_exc("ValueError", "展開する要素数が合いません".to_string());
    }
    items
}

// 💡 f文字列の書式指定（.2f・,・% 程度）
pub fn py_format_spec(value: PyValue, spec: &str) -> String {
    if spec.is_empty() {
        return py_str_of(value);
    }
    let Some(mut number) = py_number(&value) else {
        return py_str_of(value);
    };
    // 💡 例: .2f / ,.0f / .1% / 05d
    let percent = spec.ends_with('%');
    let trimmed = spec.strip_suffix('%').unwrap_or(spec);
    let comma = trimmed.contains(',');
    let trimmed = trimmed.replace(',', "");
    let mut verb = b'f';
    let mut trimmed = trimmed.as_str();
    if let Some(last) = trimmed.bytes().last() {
        if matches!(last, b'f' | b'd' | b'g' | b'e') {
            verb = last;
            trimmed = &trimmed[..trimmed.len() - 1];
        }
    }
    let mut precision: i64 = -1;
    let mut width: usize = 0;
    let mut zero_pad = false;
    if let Some(dot) = trimmed.find('.') {
        precision = trimmed[dot + 1..].parse().unwrap_or(-1);
        trimmed = &trimmed[..dot];
    }
    if !trimmed.is_empty() {
        if trimmed.starts_with('0') && trimmed.len() > 1 {
            zero_pad = true;
        }
        width = trimmed.parse().unwrap_or(0);
    }
    if percent {
        number *= 100.0;
    }
    let precision = if precision < 0 { 6 } else { precision as usize };
    let mut text = match verb {
        b'd' => (number as i64).to_string(),
        b'g' => py_format_g(number, precision),
        b'e' => format!("{number:.precision$e}"),
        _ => format!("{number:.precision$}"),
    };
    if comma {
        text = py_add_commas(&text);
    }
    if percent {
        text.push('%');
    }
    while text.len() < width {
        if zero_pad && !text.starts_with('-') {
            text = format!("0{text}");
        } else if zero_pad {
            text = format!("-0{}", &text[1..]);
        } else {
            text = format!(" {text}");
        }
    }
    text
}

// 💡 %g 相当（有効桁数で丸め、末尾の0を落とす）
fn py_format_g(number: f64, precision: usize) -> String {
    if number == 0.0 {
        return "0".to_string();
    }
    let precision = precision.max(1);
    let exp = number.abs().log10().floor() as i32;
    if exp < -4 || exp >= precision as i32 {
        // 💡 指数表記（仮数は有効桁数-1桁の小数）
        let text = format!("{number:.prec$e}", prec = precision - 1);
        let (mantissa, exp_text) = text.split_once('e').unwrap();
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        let exp: i32 = exp_text.parse().unwrap_or(0);
        let sign = if exp < 0 { "-" } else { "+" };
        format!("{mantissa}e{sign}{:02}", exp.abs())
    } else {
        let decimals = (precision as i32 - 1 - exp).max(0) as usize;
        let text = format!("{number:.decimals$}");
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        }
    }
}

// 💡 整数部へ3桁区切りを入れる
fn py_add_commas(text: &str) -> String {
    let (sign, text) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    };
    let (int_part, rest) = match text.find('.') {
        Some(dot) => (&text[..dot], &text[dot..]),
        None => (text, ""),
    };
    let mut out = String::from(sign);
    for (i, r) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(r);
    }
    out.push_str(rest);
    out
}

// 📌 Python版と同じJSON書き出し
// 💡 saba compile の出力（json.dumps(..., ensure_ascii=False,
// 💡 indent=2)）とバイト単位でそろえるための書き出し
// 💡 Pythonの json.dumps 既定（区切りは ", " と ": "）
pub fn py_json_text(value: PyValue) -> String {
    let mut out = String::with_capacity(4096);
    py_write_json(&mut out, &value, -1, 0);
    out
}

// 💡 Pythonの json.dumps(indent=2) と同じ形
pub fn py_json_indent(value: PyValue) -> String {
    let mut out = String::with_capacity(65536);
    py_write_json(&mut out, &value, 2, 0);
    out
}

// 💡 値をJSONへ書き出す。indent が負なら1行
fn py_write_json(out: &mut String, value: &PyValue, indent: i64, depth: i64) {
    match value {
        PyValue::Nil => out.push_str("null"),
        PyValue::Bool(v) => out.push_str(if *v { "true" } else { "false" }),
        PyValue::Int(v) => out.push_str(&v.to_string()),
        PyValue::Float(v) => out.push_str(&py_float_str(*v)),
        PyValue::Str(v) => py_write_json_string(out, v),
        PyValue::List(items) => {
            py_write_json_array(out, &items.borrow(), indent, depth)
        }
        PyValue::Tuple(items) => py_write_json_array(out, items, indent, depth),
        PyValue::Dict(dict) => {
            let dict = dict.borrow();
            if dict.keys.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, key) in dict.keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if indent >= 0 {
                    out.push('\n');
                    py_write_indent(out, indent * (depth + 1));
                } else if i > 0 {
                    out.push(' ');
                }
                match key {
                    PyValue::Str(text) => {
                        py_write_json_string(out, text)
                    }
                    _ => py_write_json_string(
                        out,
                        &py_str_of(key.clone()),
                    ),
                }
                out.push_str(": ");
                py_write_json(out, &dict.values[i], indent, depth + 1);
            }
            if indent >= 0 {
                out.push('\n');
                py_write_indent(out, indent * depth);
            }
            out.push('}');
        }
        _ => py_raise_exc(
            "TypeError",
            format!("JSONへ変換できない値です: {}", py_type_name(value)),
        ),
    }
}

// 💡 配列をJSONへ書き出す
fn py_write_json_array(
    out: &mut String,
    items: &[PyValue],
    indent: i64,
    depth: i64,
) {
    if items.is_empty() {
        out.push_str("[]");
        return;
    }
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if indent >= 0 {
            out.push('\n');
            py_write_indent(out, indent * (depth + 1));
        } else if i > 0 {
            out.push(' ');
        }
        py_write_json(out, item, indent, depth + 1);
    }
    if indent >= 0 {
        out.push('\n');
        py_write_indent(out, indent * depth);
    }
    out.push(']');
}

// 💡 字下げを書き込む（確保なし）
fn py_write_indent(out: &mut String, width: i64) {
    const SPACES: &str = "                                ";
    let mut rest = width.max(0) as usize;
    while rest > 0 {
        let take = rest.min(SPACES.len());
        out.push_str(&SPACES[..take]);
        rest -= take;
    }
}

// 💡 文字列をJSON文字列へ（ensure_ascii=False と同じ逃がし方）
fn py_write_json_string(out: &mut String, text: &str) {
    out.push('"');
    // 💡 逃がしが要らない区間はまとめて写す
    let bytes = text.as_bytes();
    let mut start = 0;
    for (at, byte) in bytes.iter().enumerate() {
        let escape = match byte {
            b'"' => "\\\"",
            b'\\' => "\\\\",
            b'\n' => "\\n",
            b'\r' => "\\r",
            b'\t' => "\\t",
            0x08 => "\\b",
            0x0c => "\\f",
            0x00..=0x1f => {
                out.push_str(&text[start..at]);
                out.push_str(&format!("\\u{:04x}", byte));
                start = at + 1;
                continue;
            }
            _ => continue,
        };
        out.push_str(&text[start..at]);
        out.push_str(escape);
        start = at + 1;
    }
    out.push_str(&text[start..]);
    out.push('"');
}
// 📌 構文木ノードの項目と既定値
// 💡 Python版 ast_nodes.py の _fields / 既定値をそのまま写した表
// 💡 ノード種別ごとの項目名（順序つき）
// 💡 ノード種別名の静的文字列（生成時の割り当て回避）
fn ast_node_kind_name(name: &str) -> Option<&'static str> {
    match name {
        "ActionStmt" => Some("ActionStmt"),
        "Assign" => Some("Assign"),
        "Binary" => Some("Binary"),
        "BotDecl" => Some("BotDecl"),
        "Break" => Some("Break"),
        "ButtonDecl" => Some("ButtonDecl"),
        "Call" => Some("Call"),
        "ChoiceDecl" => Some("ChoiceDecl"),
        "Command" => Some("Command"),
        "CommandGroup" => Some("CommandGroup"),
        "Continue" => Some("Continue"),
        "Defer" => Some("Defer"),
        "DisableComponents" => Some("DisableComponents"),
        "EditMessage" => Some("EditMessage"),
        "EmbedDecl" => Some("EmbedDecl"),
        "EmbedField" => Some("EmbedField"),
        "ExprStmt" => Some("ExprStmt"),
        "ExternalCommandDecl" => Some("ExternalCommandDecl"),
        "Followup" => Some("Followup"),
        "For" => Some("For"),
        "FunctionDecl" => Some("FunctionDecl"),
        "Handler" => Some("Handler"),
        "HistoryDecl" => Some("HistoryDecl"),
        "If" => Some("If"),
        "Index" => Some("Index"),
        "LayoutDecl" => Some("LayoutDecl"),
        "LayoutItem" => Some("LayoutItem"),
        "Let" => Some("Let"),
        "ListLiteral" => Some("ListLiteral"),
        "Literal" => Some("Literal"),
        "Log" => Some("Log"),
        "ModalDecl" => Some("ModalDecl"),
        "ModalField" => Some("ModalField"),
        "Option" => Some("Option"),
        "PageDecl" => Some("PageDecl"),
        "PayloadDecl" => Some("PayloadDecl"),
        "PollDecl" => Some("PollDecl"),
        "Program" => Some("Program"),
        "Property" => Some("Property"),
        "PurgeMessages" => Some("PurgeMessages"),
        "RecordLiteral" => Some("RecordLiteral"),
        "Remind" => Some("Remind"),
        "ReminderDecl" => Some("ReminderDecl"),
        "Reply" => Some("Reply"),
        "Reset" => Some("Reset"),
        "Return" => Some("Return"),
        "ScheduleDecl" => Some("ScheduleDecl"),
        "SelectDecl" => Some("SelectDecl"),
        "SelectOptionDecl" => Some("SelectOptionDecl"),
        "Send" => Some("Send"),
        "ShowModal" => Some("ShowModal"),
        "Stop" => Some("Stop"),
        "StoreDecl" => Some("StoreDecl"),
        "StoreField" => Some("StoreField"),
        "StringTemplate" => Some("StringTemplate"),
        "Throw" => Some("Throw"),
        "Try" => Some("Try"),
        "Typing" => Some("Typing"),
        "Unary" => Some("Unary"),
        "Update" => Some("Update"),
        "Var" => Some("Var"),
        "While" => Some("While"),
        _ => None,
    }
}

fn ast_node_fields(kind: &str) -> Option<&'static [&'static str]> {
    Some(match kind {
        "ActionStmt" => &["kind", "args", "line", "options", "payload"],
        "Assign" => &["target", "value", "line", "op"],
        "Binary" => &["op", "left", "right", "line"],
        "BotDecl" => &["name", "intents", "line", "prefix", "sync_mode", "sync_guild_ids", "presence_status", "presence_activity", "presence_text", "presence_url", "voice_recording", "timezone_name", "shard_mode", "shard_count", "shard_ids", "log_level", "log_format", "http_allow_hosts", "http_allow_local", "http_allow_http", "http_timeout", "http_max_bytes", "reminder_restart", "env_allow", "env_override", "guild_leave", "owner_ids", "owner_env", "speech_max_chars", "speech_on_exceed", "execution_log", "external_commands"],
        "Break" => &["line"],
        "ButtonDecl" => &["id", "label", "line", "style", "url", "emoji", "disabled", "persistent"],
        "Call" => &["func", "args", "line"],
        "ChoiceDecl" => &["name", "value", "line", "name_localizations"],
        "Command" => &["name", "line", "description", "options", "body", "permissions", "bot_permissions", "bot_owner_only", "guild_only", "kind", "path", "contexts", "installs", "guild_ids", "cooldown_seconds", "cooldown_scope", "cooldown_rate", "name_localizations", "description_localizations", "aliases", "prefix", "channel_ids", "channel_env"],
        "CommandGroup" => &["name", "line", "description", "commands", "groups", "permissions", "bot_permissions", "bot_owner_only", "guild_only", "contexts", "installs", "guild_ids", "cooldown_seconds", "cooldown_scope", "cooldown_rate", "name_localizations", "description_localizations", "path", "channel_ids", "channel_env"],
        "Continue" => &["line"],
        "Defer" => &["line", "ephemeral", "thinking"],
        "DisableComponents" => &["line"],
        "EditMessage" => &["target", "value", "line", "payload", "options"],
        "EmbedDecl" => &["items", "fields", "line"],
        "EmbedField" => &["name", "value", "line", "inline"],
        "ExprStmt" => &["value", "line"],
        "ExternalCommandDecl" => &["name", "command", "line", "timeout_seconds", "max_output_bytes", "max_input_bytes"],
        "Followup" => &["value", "ephemeral", "line", "payload", "options"],
        "For" => &["name", "iterable", "body", "line", "value_name"],
        "FunctionDecl" => &["name", "params", "body", "line", "permissions", "bot_permissions", "bot_owner_only", "guild_only"],
        "Handler" => &["event", "body", "line", "target_id", "permissions", "bot_permissions", "bot_owner_only", "guild_only"],
        "HistoryDecl" => &["name", "line", "limit", "shared"],
        "If" => &["condition", "then_body", "else_body", "line"],
        "Index" => &["target", "index", "line"],
        "LayoutDecl" => &["line", "items"],
        "LayoutItem" => &["kind", "line", "value", "children", "buttons", "selects", "accessory", "options"],
        "Let" => &["name", "value", "line"],
        "ListLiteral" => &["items", "line"],
        "Literal" => &["value", "line"],
        "Log" => &["value", "line", "level"],
        "ModalDecl" => &["id", "line", "title", "fields"],
        "ModalField" => &["name", "line", "label", "style", "required", "placeholder", "default", "min_length", "max_length", "kind", "description", "options", "min_values", "max_values", "channel_types", "default_expr", "max_size", "extensions"],
        "Option" => &["name", "type_name", "line", "description", "required", "default", "has_default", "minimum", "maximum", "min_length", "max_length", "choices", "autocomplete", "max_size", "extensions", "name_localizations", "description_localizations"],
        "PageDecl" => &["line", "content", "embeds"],
        "PayloadDecl" => &["line", "content", "embeds", "buttons", "selects", "pages", "timeout", "owner_only", "layout", "poll", "allow_mentions", "allow_targets", "reference", "attachments", "stickers", "media_urls", "clear_attachments", "silent"],
        "PollDecl" => &["line", "question", "answers", "duration_hours", "multiple"],
        "Program" => &["bot", "handlers", "commands", "modals", "stores", "schedules", "functions", "histories", "filename", "command_groups", "context_menus", "prefix_commands", "reminders", "extensions", "imports", "source_files", "entry_file"],
        "Property" => &["target", "name", "line"],
        "PurgeMessages" => &["channel", "line", "options"],
        "RecordLiteral" => &["items", "line"],
        "Remind" => &["name", "args", "line", "delay_seconds", "at_text"],
        "ReminderDecl" => &["name", "params", "body", "line", "permissions", "bot_permissions", "bot_owner_only", "guild_only"],
        "Reply" => &["value", "ephemeral", "line", "payload", "options"],
        "Reset" => &["target", "line"],
        "Return" => &["value", "line"],
        "ScheduleDecl" => &["name", "line", "kind", "time_text", "timezone_name", "interval_seconds", "per_guild", "permissions", "bot_permissions", "bot_owner_only", "body"],
        "SelectDecl" => &["id", "placeholder", "line", "options", "min_values", "max_values", "disabled", "persistent", "kind", "channel_types", "default"],
        "SelectOptionDecl" => &["value", "label", "line", "description", "emoji", "default"],
        "Send" => &["channel", "value", "line", "payload", "options"],
        "ShowModal" => &["modal_id", "line", "defaults"],
        "Stop" => &["line"],
        "StoreDecl" => &["scope", "line", "fields", "shared"],
        "StoreField" => &["name", "type_name", "line", "default", "has_default", "shared"],
        "StringTemplate" => &["parts", "line"],
        "Throw" => &["value", "line"],
        "Try" => &["body", "line", "catch_name", "catch_body", "finally_body", "has_catch"],
        "Typing" => &["line", "channel"],
        "Unary" => &["op", "operand", "line"],
        "Update" => &["value", "line", "payload", "options"],
        "Var" => &["name", "line"],
        "While" => &["condition", "body", "line"],
        _ => return None,
    })
}

// 💡 ノード種別ごとの既定値（list/dict/tuple は生成のたびに新しく作る）
fn ast_node_default(kind: &str, name: &str) -> Option<PyValue> {
    Some(match (kind, name) {
        ("ActionStmt", "options") => py_dict_of(vec![]),
        ("ActionStmt", "payload") => py_nil(),
        ("Assign", "op") => py_str_lit("="),
        ("BotDecl", "prefix") => py_nil(),
        ("BotDecl", "sync_mode") => py_str_lit("global"),
        ("BotDecl", "sync_guild_ids") => py_list_of(vec![]),
        ("BotDecl", "presence_status") => py_str_lit(""),
        ("BotDecl", "presence_activity") => py_str_lit(""),
        ("BotDecl", "presence_text") => py_str_lit(""),
        ("BotDecl", "presence_url") => py_str_lit(""),
        ("BotDecl", "voice_recording") => py_bool(false),
        ("BotDecl", "timezone_name") => py_str_lit("Asia/Tokyo"),
        ("BotDecl", "shard_mode") => py_str_lit(""),
        ("BotDecl", "shard_count") => py_nil(),
        ("BotDecl", "shard_ids") => py_list_of(vec![]),
        ("BotDecl", "log_level") => py_str_lit("info"),
        ("BotDecl", "log_format") => py_str_lit("text"),
        ("BotDecl", "http_allow_hosts") => py_list_of(vec![]),
        ("BotDecl", "http_allow_local") => py_list_of(vec![]),
        ("BotDecl", "http_allow_http") => py_bool(false),
        ("BotDecl", "http_timeout") => py_float(5.0),
        ("BotDecl", "http_max_bytes") => py_int(262144),
        ("BotDecl", "reminder_restart") => py_str_lit("fire"),
        ("BotDecl", "env_allow") => py_list_of(vec![]),
        ("BotDecl", "env_override") => py_list_of(vec![]),
        ("BotDecl", "guild_leave") => py_bool(false),
        ("BotDecl", "owner_ids") => py_list_of(vec![]),
        ("BotDecl", "owner_env") => py_str_lit(""),
        ("BotDecl", "speech_max_chars") => py_int(200),
        ("BotDecl", "speech_on_exceed") => py_str_lit("error"),
        ("BotDecl", "execution_log") => py_bool(false),
        ("BotDecl", "external_commands") => py_list_of(vec![]),
        ("ButtonDecl", "style") => py_str_lit("primary"),
        ("ButtonDecl", "url") => py_nil(),
        ("ButtonDecl", "emoji") => py_nil(),
        ("ButtonDecl", "disabled") => py_bool(false),
        ("ButtonDecl", "persistent") => py_bool(false),
        ("ChoiceDecl", "name_localizations") => py_dict_of(vec![]),
        ("Command", "description") => py_str_lit(""),
        ("Command", "options") => py_list_of(vec![]),
        ("Command", "body") => py_list_of(vec![]),
        ("Command", "permissions") => py_list_of(vec![]),
        ("Command", "bot_permissions") => py_list_of(vec![]),
        ("Command", "bot_owner_only") => py_bool(false),
        ("Command", "guild_only") => py_bool(false),
        ("Command", "kind") => py_str_lit("slash"),
        ("Command", "path") => py_tuple_of(vec![]),
        ("Command", "contexts") => py_nil(),
        ("Command", "installs") => py_nil(),
        ("Command", "guild_ids") => py_list_of(vec![]),
        ("Command", "cooldown_seconds") => py_nil(),
        ("Command", "cooldown_scope") => py_str_lit("user"),
        ("Command", "cooldown_rate") => py_int(1),
        ("Command", "name_localizations") => py_dict_of(vec![]),
        ("Command", "description_localizations") => py_dict_of(vec![]),
        ("Command", "aliases") => py_list_of(vec![]),
        ("Command", "prefix") => py_nil(),
        ("Command", "channel_ids") => py_list_of(vec![]),
        ("Command", "channel_env") => py_str_lit(""),
        ("CommandGroup", "description") => py_str_lit(""),
        ("CommandGroup", "commands") => py_list_of(vec![]),
        ("CommandGroup", "groups") => py_list_of(vec![]),
        ("CommandGroup", "permissions") => py_list_of(vec![]),
        ("CommandGroup", "bot_permissions") => py_list_of(vec![]),
        ("CommandGroup", "bot_owner_only") => py_bool(false),
        ("CommandGroup", "guild_only") => py_bool(false),
        ("CommandGroup", "contexts") => py_nil(),
        ("CommandGroup", "installs") => py_nil(),
        ("CommandGroup", "guild_ids") => py_list_of(vec![]),
        ("CommandGroup", "cooldown_seconds") => py_nil(),
        ("CommandGroup", "cooldown_scope") => py_str_lit("user"),
        ("CommandGroup", "cooldown_rate") => py_int(1),
        ("CommandGroup", "name_localizations") => py_dict_of(vec![]),
        ("CommandGroup", "description_localizations") => py_dict_of(vec![]),
        ("CommandGroup", "path") => py_tuple_of(vec![]),
        ("CommandGroup", "channel_ids") => py_list_of(vec![]),
        ("CommandGroup", "channel_env") => py_str_lit(""),
        ("Defer", "ephemeral") => py_bool(false),
        ("Defer", "thinking") => py_bool(false),
        ("EditMessage", "payload") => py_nil(),
        ("EditMessage", "options") => py_dict_of(vec![]),
        ("EmbedDecl", "items") => py_list_of(vec![]),
        ("EmbedDecl", "fields") => py_list_of(vec![]),
        ("EmbedDecl", "line") => py_int(1),
        ("EmbedField", "inline") => py_bool(false),
        ("ExternalCommandDecl", "timeout_seconds") => py_float(10.0),
        ("ExternalCommandDecl", "max_output_bytes") => py_int(65536),
        ("ExternalCommandDecl", "max_input_bytes") => py_int(65536),
        ("Followup", "payload") => py_nil(),
        ("Followup", "options") => py_dict_of(vec![]),
        ("For", "value_name") => py_nil(),
        ("FunctionDecl", "permissions") => py_list_of(vec![]),
        ("FunctionDecl", "bot_permissions") => py_list_of(vec![]),
        ("FunctionDecl", "bot_owner_only") => py_bool(false),
        ("FunctionDecl", "guild_only") => py_bool(false),
        ("Handler", "target_id") => py_nil(),
        ("Handler", "permissions") => py_list_of(vec![]),
        ("Handler", "bot_permissions") => py_list_of(vec![]),
        ("Handler", "bot_owner_only") => py_bool(false),
        ("Handler", "guild_only") => py_bool(false),
        ("HistoryDecl", "limit") => py_int(10000),
        ("HistoryDecl", "shared") => py_bool(false),
        ("LayoutDecl", "items") => py_list_of(vec![]),
        ("LayoutItem", "value") => py_nil(),
        ("LayoutItem", "children") => py_list_of(vec![]),
        ("LayoutItem", "buttons") => py_list_of(vec![]),
        ("LayoutItem", "selects") => py_list_of(vec![]),
        ("LayoutItem", "accessory") => py_nil(),
        ("LayoutItem", "options") => py_dict_of(vec![]),
        ("Log", "level") => py_str_lit("info"),
        ("ModalDecl", "title") => py_str_lit(""),
        ("ModalDecl", "fields") => py_list_of(vec![]),
        ("ModalField", "label") => py_str_lit(""),
        ("ModalField", "style") => py_str_lit("short"),
        ("ModalField", "required") => py_bool(false),
        ("ModalField", "placeholder") => py_str_lit(""),
        ("ModalField", "default") => py_str_lit(""),
        ("ModalField", "min_length") => py_nil(),
        ("ModalField", "max_length") => py_nil(),
        ("ModalField", "kind") => py_str_lit("text"),
        ("ModalField", "description") => py_str_lit(""),
        ("ModalField", "options") => py_list_of(vec![]),
        ("ModalField", "min_values") => py_nil(),
        ("ModalField", "max_values") => py_nil(),
        ("ModalField", "channel_types") => py_list_of(vec![]),
        ("ModalField", "default_expr") => py_nil(),
        ("ModalField", "max_size") => py_nil(),
        ("ModalField", "extensions") => py_list_of(vec![]),
        ("Option", "description") => py_str_lit(""),
        ("Option", "required") => py_bool(false),
        ("Option", "default") => py_nil(),
        ("Option", "has_default") => py_bool(false),
        ("Option", "minimum") => py_nil(),
        ("Option", "maximum") => py_nil(),
        ("Option", "min_length") => py_nil(),
        ("Option", "max_length") => py_nil(),
        ("Option", "choices") => py_list_of(vec![]),
        ("Option", "autocomplete") => py_nil(),
        ("Option", "max_size") => py_nil(),
        ("Option", "extensions") => py_list_of(vec![]),
        ("Option", "name_localizations") => py_dict_of(vec![]),
        ("Option", "description_localizations") => py_dict_of(vec![]),
        ("PageDecl", "content") => py_nil(),
        ("PageDecl", "embeds") => py_list_of(vec![]),
        ("PayloadDecl", "content") => py_nil(),
        ("PayloadDecl", "embeds") => py_list_of(vec![]),
        ("PayloadDecl", "buttons") => py_list_of(vec![]),
        ("PayloadDecl", "selects") => py_list_of(vec![]),
        ("PayloadDecl", "pages") => py_list_of(vec![]),
        ("PayloadDecl", "timeout") => py_nil(),
        ("PayloadDecl", "owner_only") => py_bool(false),
        ("PayloadDecl", "layout") => py_nil(),
        ("PayloadDecl", "poll") => py_nil(),
        ("PayloadDecl", "allow_mentions") => py_list_of(vec![]),
        ("PayloadDecl", "allow_targets") => py_list_of(vec![]),
        ("PayloadDecl", "reference") => py_nil(),
        ("PayloadDecl", "attachments") => py_list_of(vec![]),
        ("PayloadDecl", "stickers") => py_list_of(vec![]),
        ("PayloadDecl", "media_urls") => py_list_of(vec![]),
        ("PayloadDecl", "clear_attachments") => py_bool(false),
        ("PayloadDecl", "silent") => py_bool(false),
        ("PollDecl", "question") => py_nil(),
        ("PollDecl", "answers") => py_list_of(vec![]),
        ("PollDecl", "duration_hours") => py_nil(),
        ("PollDecl", "multiple") => py_bool(false),
        ("Program", "handlers") => py_list_of(vec![]),
        ("Program", "commands") => py_list_of(vec![]),
        ("Program", "modals") => py_list_of(vec![]),
        ("Program", "stores") => py_list_of(vec![]),
        ("Program", "schedules") => py_list_of(vec![]),
        ("Program", "functions") => py_list_of(vec![]),
        ("Program", "histories") => py_list_of(vec![]),
        ("Program", "filename") => py_nil(),
        ("Program", "command_groups") => py_list_of(vec![]),
        ("Program", "context_menus") => py_list_of(vec![]),
        ("Program", "prefix_commands") => py_list_of(vec![]),
        ("Program", "reminders") => py_list_of(vec![]),
        ("Program", "extensions") => py_list_of(vec![]),
        ("Program", "imports") => py_list_of(vec![]),
        ("Program", "source_files") => py_list_of(vec![]),
        ("Program", "entry_file") => py_nil(),
        ("PurgeMessages", "options") => py_dict_of(vec![]),
        ("Remind", "delay_seconds") => py_nil(),
        ("Remind", "at_text") => py_nil(),
        ("ReminderDecl", "permissions") => py_list_of(vec![]),
        ("ReminderDecl", "bot_permissions") => py_list_of(vec![]),
        ("ReminderDecl", "bot_owner_only") => py_bool(false),
        ("ReminderDecl", "guild_only") => py_bool(false),
        ("Reply", "payload") => py_nil(),
        ("Reply", "options") => py_dict_of(vec![]),
        ("ScheduleDecl", "kind") => py_str_lit("interval"),
        ("ScheduleDecl", "time_text") => py_str_lit(""),
        ("ScheduleDecl", "timezone_name") => py_str_lit("Asia/Tokyo"),
        ("ScheduleDecl", "interval_seconds") => py_int(0),
        ("ScheduleDecl", "per_guild") => py_bool(true),
        ("ScheduleDecl", "permissions") => py_list_of(vec![]),
        ("ScheduleDecl", "bot_permissions") => py_list_of(vec![]),
        ("ScheduleDecl", "bot_owner_only") => py_bool(false),
        ("ScheduleDecl", "body") => py_list_of(vec![]),
        ("SelectDecl", "options") => py_list_of(vec![]),
        ("SelectDecl", "min_values") => py_int(1),
        ("SelectDecl", "max_values") => py_int(1),
        ("SelectDecl", "disabled") => py_bool(false),
        ("SelectDecl", "persistent") => py_bool(false),
        ("SelectDecl", "kind") => py_str_lit("string"),
        ("SelectDecl", "channel_types") => py_list_of(vec![]),
        ("SelectDecl", "default") => py_nil(),
        ("SelectOptionDecl", "description") => py_nil(),
        ("SelectOptionDecl", "emoji") => py_nil(),
        ("SelectOptionDecl", "default") => py_bool(false),
        ("Send", "payload") => py_nil(),
        ("Send", "options") => py_dict_of(vec![]),
        ("ShowModal", "defaults") => py_nil(),
        ("StoreDecl", "fields") => py_list_of(vec![]),
        ("StoreDecl", "shared") => py_bool(false),
        ("StoreField", "default") => py_nil(),
        ("StoreField", "has_default") => py_bool(false),
        ("StoreField", "shared") => py_bool(false),
        ("Try", "catch_name") => py_nil(),
        ("Try", "catch_body") => py_list_of(vec![]),
        ("Try", "finally_body") => py_list_of(vec![]),
        ("Try", "has_catch") => py_bool(false),
        ("Typing", "channel") => py_nil(),
        ("Update", "payload") => py_nil(),
        ("Update", "options") => py_dict_of(vec![]),
        _ => return None,
    })
}
