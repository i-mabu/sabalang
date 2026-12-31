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

// 📌 Pythonの値
#[derive(Clone)]
pub enum PyValue {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    List(Rc<RefCell<Vec<PyValue>>>),
    Tuple(Rc<Vec<PyValue>>),
    Dict(Rc<RefCell<PyDict>>),
    Set(Rc<RefCell<PySet>>),
    Node(Rc<RefCell<PyNode>>),
    Func(Rc<PyFunc>),
    Class(Rc<PyClass>),
    Type(Rc<str>),
    Module(Rc<str>),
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
    Str(Rc<str>),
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

impl PyDict {
    // 💡 空の辞書を作る
    pub fn new() -> PyDict {
        PyDict { keys: Vec::new(), values: Vec::new(), index: None }
    }

    // 💡 キーの位置を探す。無ければ None
    pub fn find(&self, key: &PyValue) -> Option<usize> {
        let k = py_key_of(key);
        if let Some(index) = &self.index {
            return index.get(&k).copied();
        }
        self.keys.iter().position(|existing| py_key_of(existing) == k)
    }

    // 💡 値を引く。無ければ None
    pub fn get(&self, key: &PyValue) -> Option<PyValue> {
        self.find(key).map(|at| self.values[at].clone())
    }

    // 💡 文字列キーで値を引く
    pub fn get_str(&self, key: &str) -> Option<PyValue> {
        self.get(&py_str(key))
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
        let k = py_key_of(value);
        if let Some(seen) = &self.seen {
            return seen.contains(&k);
        }
        self.items.iter().any(|item| py_key_of(item) == k)
    }

    // 💡 集合から消す（無ければ false）
    pub fn remove(&mut self, value: &PyValue) -> bool {
        if !self.has(value) {
            return false;
        }
        if let Some(seen) = &mut self.seen {
            seen.remove(&py_key_of(value));
        }
        if let Some(at) = self.items.iter().position(|item| py_eq(item.clone(), value.clone())) {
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
pub struct PyNode {
    pub kind: String,
    pub fields: PyHashMap<String, PyValue>,
    pub filename: PyValue,
    pub ext_name: String,
    pub bound: PyHashMap<String, PyValue>,
}

// 💡 self_ は束縛メソッドの受け手（通常の関数では Nil）。
// 💡 呼び出しのたびに引数用の構造体や self 差し込み用の
// 💡 並びを確保しないための呼び出し規約。kw は Nil または Dict
pub struct PyFunc {
    pub name: String,
    pub self_: PyValue,
    pub f: Rc<dyn Fn(PyValue, &[PyValue], &PyValue) -> PyValue>,
}

pub struct PyClass {
    pub name: String,
    pub methods: PyHashMap<String, PyValue>,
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
    PyValue::Str(Rc::from(value))
}

pub fn py_string(value: String) -> PyValue {
    PyValue::Str(Rc::from(value.as_str()))
}

// 💡 必須引数の目印
pub fn py_missing() -> PyValue {
    PyValue::Type(Rc::from("<missing>"))
}

// 💡 目印かどうか
fn py_is_missing(value: &PyValue) -> bool {
    matches!(value, PyValue::Type(name) if &**name == "<missing>")
}

// 💡 文字列として読む（文字列でなければ None）
pub fn py_as_str(value: &PyValue) -> Option<&str> {
    match value {
        PyValue::Str(v) => Some(v),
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
// 💡 通常の関数（生成コードの関数定義）
pub fn py_func(
    name: &str,
    f: fn(PyValue, &[PyValue], &PyValue) -> PyValue,
) -> PyValue {
    PyValue::Func(Rc::new(PyFunc {
        name: name.to_string(),
        self_: PyValue::Nil,
        f: Rc::new(f),
    }))
}

// 💡 クロージャ（捕捉変数を持つ関数）
pub fn py_func_closure(
    name: &str,
    f: Rc<dyn Fn(PyValue, &[PyValue], &PyValue) -> PyValue>,
) -> PyValue {
    PyValue::Func(Rc::new(PyFunc {
        name: name.to_string(),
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
        name: name.to_string(),
        methods: methods
            .into_iter()
            .map(|(method_name, func)| (method_name.to_string(), func))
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
pub fn py_class_value(name: &str) -> PyValue {
    py_registered_class(name)
        .unwrap_or_else(|| py_class(name, Vec::new()))
}

// 💡 登録済みクラスを引く（未登録は None）
fn py_registered_class(name: &str) -> Option<PyValue> {
    PY_CLASSES.with(|classes| classes.borrow().get(name).cloned())
}

// 💡 構文木ノードを作る
pub fn py_node(kind: &str) -> PyValue {
    PyValue::Node(Rc::new(RefCell::new(PyNode {
        kind: kind.to_string(),
        fields: PyHashMap::default(),
        filename: PyValue::Nil,
        ext_name: String::new(),
        bound: PyHashMap::default(),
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
// 💡 kw から名前で引く（kw が Dict でなければ None）
fn py_kw_get(kw: &PyValue, name: &str) -> Option<PyValue> {
    match kw {
        PyValue::Dict(dict) => dict.borrow().get_str(name),
        _ => None,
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
    if let PyValue::Dict(dict) = kw {
        let dict = dict.borrow();
        for (i, key) in dict.keys.iter().enumerate() {
            if let PyValue::Str(name) = key {
                if known.contains(&&**name) {
                    continue;
                }
            }
            out.borrow_mut().set(key.clone(), dict.values[i].clone());
        }
    }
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
        PyValue::Str(text) => text.chars().map(|c| py_string(c.to_string())).collect(),
        _ => py_raise_exc(
            "TypeError",
            format!("反復できない値です: {}", py_type_name(value)),
        ),
    }
}

// 💡 長さ（文字列は文字数）
pub fn py_len(value: PyValue) -> PyValue {
    let len = match &value {
        PyValue::Str(text) => text.chars().count(),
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
        PyValue::Node(node) => node.borrow().kind.clone(),
        PyValue::SabaError(_) => "SabaError".to_string(),
        PyValue::Exc(exc) => exc.type_name.clone(),
        PyValue::Func(_) => "function".to_string(),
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
    if matches!(left, PyValue::Nil) || matches!(right, PyValue::Nil) {
        return matches!(left, PyValue::Nil) && matches!(right, PyValue::Nil);
    }
    if let Some(ln) = py_number(&left) {
        return py_number(&right).map_or(false, |rn| ln == rn);
    }
    match (&left, &right) {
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
                r.get(key).map_or(false, |rv| py_eq(l.values[i].clone(), rv))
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
                    py_eq(
                        l.fields.get(*name).cloned().unwrap_or(PyValue::Nil),
                        r.fields.get(*name).cloned().unwrap_or(PyValue::Nil),
                    )
                }),
                None => false,
            }
        }
        (PyValue::Type(l), PyValue::Type(r)) => l == r,
        (PyValue::Module(l), PyValue::Module(r)) => l == r,
        _ => py_is(left, right),
    }
}

// 💡 並びの等価判定
fn py_items_eq(left: &[PyValue], right: &[PyValue]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right.iter())
            .all(|(l, r)| py_eq(l.clone(), r.clone()))
}

// 💡 同一性（Pythonの is）。小さい整数と真偽値と文字列は値で比べる
pub fn py_is(left: PyValue, right: PyValue) -> bool {
    match (&left, &right) {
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
        (PyValue::Type(l), PyValue::Type(r)) => Rc::ptr_eq(l, r),
        (PyValue::Module(l), PyValue::Module(r)) => Rc::ptr_eq(l, r),
        (PyValue::Regex(l), PyValue::Regex(r)) => Rc::ptr_eq(l, r),
        (PyValue::Match(l), PyValue::Match(r)) => Rc::ptr_eq(l, r),
        (PyValue::Exc(l), PyValue::Exc(r)) => Rc::ptr_eq(l, r),
        (PyValue::SabaError(l), PyValue::SabaError(r)) => Rc::ptr_eq(l, r),
        _ => false,
    }
}

// 📌 順序比較（Pythonの < など）。比べられなければ例外
pub fn py_compare(left: PyValue, right: PyValue) -> i64 {
    if let (Some(ln), Some(rn)) = (py_number(&left), py_number(&right)) {
        return if ln < rn {
            -1
        } else if ln > rn {
            1
        } else {
            0
        };
    }
    if let (PyValue::Str(l), PyValue::Str(r)) = (&left, &right) {
        return match l.cmp(r) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
    }
    if let (PyValue::Tuple(l), PyValue::Tuple(r)) = (&left, &right) {
        return py_items_compare(l, r);
    }
    if let (PyValue::List(l), PyValue::List(r)) = (&left, &right) {
        return py_items_compare(&l.borrow().clone(), &r.borrow().clone());
    }
    py_raise_exc(
        "TypeError",
        format!(
            "比べられない値です: {} と {}",
            py_type_name(&left),
            py_type_name(&right)
        ),
    )
}

// 💡 並び同士の辞書式比較
fn py_items_compare(left: &[PyValue], right: &[PyValue]) -> i64 {
    for i in 0..left.len().min(right.len()) {
        if !py_eq(left[i].clone(), right[i].clone()) {
            return py_compare(left[i].clone(), right[i].clone());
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
            .any(|entry| py_eq(entry.clone(), item.clone())),
        PyValue::Tuple(items) => items
            .iter()
            .any(|entry| py_eq(entry.clone(), item.clone())),
        PyValue::Dict(dict) => dict.borrow().get(&item).is_some(),
        PyValue::Set(set) => set.borrow().has(&item),
        _ => py_raise_exc("TypeError", "in の右辺に使えない値です".to_string()),
    }
}

// 📌 四則演算（Pythonの意味にそろえる）
pub fn py_bin_op(op: &str, left: PyValue, right: PyValue) -> PyValue {
    match op {
        "+" => {
            if let (PyValue::Str(l), PyValue::Str(r)) = (&left, &right) {
                return py_string(format!("{l}{r}"));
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
        "*" => {
            if let PyValue::Str(text) = &left {
                if let Some(n) = py_int_value(&right) {
                    if n <= 0 {
                        return py_str("");
                    }
                    return py_string(text.repeat(n as usize));
                }
            }
            if let PyValue::List(items) = &left {
                if let Some(n) = py_int_value(&right) {
                    let mut out = Vec::new();
                    for _ in 0..n {
                        out.extend(items.borrow().iter().cloned());
                    }
                    return PyValue::List(Rc::new(RefCell::new(out)));
                }
            }
        }
        "%" => {
            if let PyValue::Str(format) = &left {
                return py_string(py_percent_format(format, &right));
            }
        }
        "|" => {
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
        "&" => {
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
        "-" => {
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
                op,
                py_type_name(&right)
            ),
        );
    };
    let li = py_int_value(&left);
    let ri = py_int_value(&right);
    let both_int = li.is_some() && ri.is_some();
    let (li, ri) = (li.unwrap_or(0), ri.unwrap_or(0));
    match op {
        "+" => {
            if both_int { py_int(li.wrapping_add(ri)) } else { py_float(ln + rn) }
        }
        "-" => {
            if both_int { py_int(li.wrapping_sub(ri)) } else { py_float(ln - rn) }
        }
        "*" => {
            if both_int { py_int(li.wrapping_mul(ri)) } else { py_float(ln * rn) }
        }
        "/" => {
            if rn == 0.0 {
                py_raise_exc("ZeroDivisionError", "division by zero".to_string());
            }
            py_float(ln / rn)
        }
        "//" => {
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
        "%" => {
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
        "**" => {
            if both_int && ri >= 0 {
                py_int((li as f64).powf(ri as f64) as i64)
            } else {
                py_float(ln.powf(rn))
            }
        }
        "&" if both_int => py_int(li & ri),
        "|" if both_int => py_int(li | ri),
        "^" if both_int => py_int(li ^ ri),
        "<<" if both_int => {
            // 💡 Go版と同じく、範囲外のシフト量は 0 になる
            if ri < 0 || ri >= 64 { py_int(0) } else { py_int(li << ri) }
        }
        ">>" if both_int => {
            if ri < 0 {
                py_int(0)
            } else if ri >= 64 {
                py_int(if li < 0 { -1 } else { 0 })
            } else {
                py_int(li >> ri)
            }
        }
        _ => py_raise_exc("TypeError", format!("演算できない値です: {op}")),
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

// 💡 単項演算
pub fn py_unary_op(op: &str, value: PyValue) -> PyValue {
    match op {
        "not" => return py_bool(!py_truthy(&value)),
        "-" => {
            if let Some(n) = py_int_value(&value) {
                return py_int(n.wrapping_neg());
            }
            if let Some(f) = py_number(&value) {
                return py_float(-f);
            }
        }
        "+" => {
            if let Some(n) = py_int_value(&value) {
                return py_int(n);
            }
            if let Some(f) = py_number(&value) {
                return py_float(f);
            }
        }
        "~" => {
            if let Some(n) = py_int_value(&value) {
                return py_int(!n);
            }
        }
        _ => {}
    }
    py_raise_exc("TypeError", format!("単項演算できない値です: {op}"))
}

// 💡 複合代入（リストの += はその場で伸ばす）
pub fn py_aug_op(op: &str, current: PyValue, value: PyValue) -> PyValue {
    if op == "+=" {
        if let PyValue::List(items) = &current {
            items.borrow_mut().extend(py_iter(&value));
            return current;
        }
    }
    if op == "|=" {
        if let PyValue::Set(set) = &current {
            for item in py_iter(&value) {
                set.borrow_mut().add(item);
            }
            return current;
        }
        if let (PyValue::Dict(dict), PyValue::Dict(other)) = (&current, &value) {
            let other = other.borrow();
            for (i, key) in other.keys.iter().enumerate() {
                dict.borrow_mut().set(key.clone(), other.values[i].clone());
            }
            return current;
        }
    }
    py_bin_op(op.strip_suffix('=').unwrap_or(op), current, value)
}


// 📌 大きい文字列の文字位置キャッシュ
// 💡 字句解析はソース全文へ1文字ずつ添字・スライスで触るため、
// 💡 毎回全文を走査すると二乗になる。文字のバイト位置表を
// 💡 文字列ごとに1回だけ作って使い回す。表は文字列本体への
// 💡 参照を保持するので、同じ先頭ポインタ＋長さは同じ内容を指す
thread_local! {
    static PY_STRING_CACHE: RefCell<Vec<(Rc<str>, Rc<Vec<usize>>)>> =
        RefCell::new(Vec::new());
}

// 💡 キャッシュ対象にする最小バイト数（小さい文字列はその場で作る）
const PY_STRING_CACHE_MIN: usize = 512;

// 💡 文字位置表を引く
fn py_char_offsets(text: &Rc<str>) -> Rc<Vec<usize>> {
    if text.len() >= PY_STRING_CACHE_MIN {
        let found = PY_STRING_CACHE.with(|cache| {
            cache
                .borrow()
                .iter()
                .find(|(cached, _)| {
                    cached.len() == text.len()
                        && Rc::as_ptr(cached) as *const u8
                            == Rc::as_ptr(text) as *const u8
                })
                .map(|(_, offsets)| offsets.clone())
        });
        if let Some(offsets) = found {
            return offsets;
        }
    }
    let mut offsets: Vec<usize> =
        text.char_indices().map(|(at, _)| at).collect();
    offsets.push(text.len());
    let offsets = Rc::new(offsets);
    if text.len() >= PY_STRING_CACHE_MIN {
        PY_STRING_CACHE.with(|cache| {
            let mut cache = cache.borrow_mut();
            if cache.len() >= 4 {
                cache.remove(0);
            }
            cache.push((text.clone(), offsets.clone()));
        });
    }
    offsets
}

// 📌 添字アクセス
pub fn py_index(container: PyValue, index: PyValue) -> PyValue {
    match &container {
        PyValue::Str(text) => {
            let offsets = py_char_offsets(text);
            let at = py_index_int(&index, offsets.len() - 1);
            py_str(&text[offsets[at]..offsets[at + 1]])
        }
        PyValue::List(items) => {
            let items = items.borrow();
            items[py_index_int(&index, items.len())].clone()
        }
        PyValue::Tuple(items) => items[py_index_int(&index, items.len())].clone(),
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
        let offsets = py_char_offsets(text);
        let (start, stop) =
            py_slice_bounds((offsets.len() - 1) as i64, &lo, &hi, stride);
        if stride == 1 {
            if start >= stop {
                return py_str("");
            }
            return py_str(&text[offsets[start as usize]..offsets[stop as usize]]);
        }
        let mut out = String::new();
        let mut i = start;
        if stride > 0 {
            while i < stop {
                out.push_str(&text[offsets[i as usize]..offsets[i as usize + 1]]);
                i += stride;
            }
        } else {
            while i > stop {
                out.push_str(&text[offsets[i as usize]..offsets[i as usize + 1]]);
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
        _ => py_repr(value),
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
                                    node.fields
                                        .get(*name)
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
    let mut entries: Vec<(PyValue, PyValue)> = items
        .into_iter()
        .map(|item| {
            let key = match &key_fn {
                Some(func) => {
                    py_call(func.clone(), &[item.clone()], &PyValue::Nil)
                }
                None => item.clone(),
            };
            (item, key)
        })
        .collect();
    entries.sort_by(|a, b| {
        let cmp = py_compare(a.1.clone(), b.1.clone());
        let ordering = cmp.cmp(&0);
        if reverse { ordering.reverse() } else { ordering }
    });
    entries.into_iter().map(|(item, _)| item).collect()
}

// 💡 オブジェクトの識別子（Pythonの id）
pub fn py_id(value: PyValue) -> PyValue {
    let id = match &value {
        PyValue::Str(v) => Rc::as_ptr(v) as *const u8 as usize,
        PyValue::List(v) => Rc::as_ptr(v) as usize,
        PyValue::Tuple(v) => Rc::as_ptr(v) as usize,
        PyValue::Dict(v) => Rc::as_ptr(v) as usize,
        PyValue::Set(v) => Rc::as_ptr(v) as usize,
        PyValue::Node(v) => Rc::as_ptr(v) as usize,
        PyValue::Func(v) => Rc::as_ptr(v) as usize,
        PyValue::Class(v) => Rc::as_ptr(v) as usize,
        PyValue::Type(v) => Rc::as_ptr(v) as *const u8 as usize,
        PyValue::Module(v) => Rc::as_ptr(v) as *const u8 as usize,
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
    let out = Rc::new(RefCell::new(PySet::new()));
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
    let out = Rc::new(RefCell::new(PyDict::new()));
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
    let out = match kw {
        PyValue::Dict(dict) => dict,
        _ => Rc::new(RefCell::new(PyDict::new())),
    };
    if let PyValue::Dict(dict) = &extra {
        let dict = dict.borrow();
        for (i, key) in dict.keys.iter().enumerate() {
            out.borrow_mut().set(key.clone(), dict.values[i].clone());
        }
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
    let mut out = String::new();
    py_write_json(&mut out, &value, -1, 0);
    out
}

// 💡 Pythonの json.dumps(indent=2) と同じ形
pub fn py_json_indent(value: PyValue) -> String {
    let mut out = String::new();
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
        PyValue::Str(v) => out.push_str(&py_json_string(v)),
        PyValue::List(items) => {
            py_write_json_array(out, &items.borrow().clone(), indent, depth)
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
                    out.push_str(&" ".repeat((indent * (depth + 1)) as usize));
                } else if i > 0 {
                    out.push(' ');
                }
                out.push_str(&py_json_string(&py_str_of(key.clone())));
                out.push_str(": ");
                py_write_json(out, &dict.values[i], indent, depth + 1);
            }
            if indent >= 0 {
                out.push('\n');
                out.push_str(&" ".repeat((indent * depth) as usize));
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
            out.push_str(&" ".repeat((indent * (depth + 1)) as usize));
        } else if i > 0 {
            out.push(' ');
        }
        py_write_json(out, item, indent, depth + 1);
    }
    if indent >= 0 {
        out.push('\n');
        out.push_str(&" ".repeat((indent * depth) as usize));
    }
    out.push(']');
}

// 💡 文字列をJSON文字列へ（ensure_ascii=False と同じ逃がし方）
fn py_json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for r in text.chars() {
        match r {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            _ if (r as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", r as u32));
            }
            _ => out.push(r),
        }
    }
    out.push('"');
    out
}
// 📌 構文木ノードの項目と既定値
// 💡 Python版 ast_nodes.py の _fields / 既定値をそのまま写した表
// 💡 ノード種別ごとの項目名（順序つき）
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
        ("Assign", "op") => py_str("="),
        ("BotDecl", "prefix") => py_nil(),
        ("BotDecl", "sync_mode") => py_str("global"),
        ("BotDecl", "sync_guild_ids") => py_list_of(vec![]),
        ("BotDecl", "presence_status") => py_str(""),
        ("BotDecl", "presence_activity") => py_str(""),
        ("BotDecl", "presence_text") => py_str(""),
        ("BotDecl", "presence_url") => py_str(""),
        ("BotDecl", "voice_recording") => py_bool(false),
        ("BotDecl", "timezone_name") => py_str("Asia/Tokyo"),
        ("BotDecl", "shard_mode") => py_str(""),
        ("BotDecl", "shard_count") => py_nil(),
        ("BotDecl", "shard_ids") => py_list_of(vec![]),
        ("BotDecl", "log_level") => py_str("info"),
        ("BotDecl", "log_format") => py_str("text"),
        ("BotDecl", "http_allow_hosts") => py_list_of(vec![]),
        ("BotDecl", "http_allow_local") => py_list_of(vec![]),
        ("BotDecl", "http_allow_http") => py_bool(false),
        ("BotDecl", "http_timeout") => py_float(5.0),
        ("BotDecl", "http_max_bytes") => py_int(262144),
        ("BotDecl", "reminder_restart") => py_str("fire"),
        ("BotDecl", "env_allow") => py_list_of(vec![]),
        ("BotDecl", "env_override") => py_list_of(vec![]),
        ("BotDecl", "guild_leave") => py_bool(false),
        ("BotDecl", "owner_ids") => py_list_of(vec![]),
        ("BotDecl", "owner_env") => py_str(""),
        ("BotDecl", "speech_max_chars") => py_int(200),
        ("BotDecl", "speech_on_exceed") => py_str("error"),
        ("BotDecl", "execution_log") => py_bool(false),
        ("BotDecl", "external_commands") => py_list_of(vec![]),
        ("ButtonDecl", "style") => py_str("primary"),
        ("ButtonDecl", "url") => py_nil(),
        ("ButtonDecl", "emoji") => py_nil(),
        ("ButtonDecl", "disabled") => py_bool(false),
        ("ButtonDecl", "persistent") => py_bool(false),
        ("ChoiceDecl", "name_localizations") => py_dict_of(vec![]),
        ("Command", "description") => py_str(""),
        ("Command", "options") => py_list_of(vec![]),
        ("Command", "body") => py_list_of(vec![]),
        ("Command", "permissions") => py_list_of(vec![]),
        ("Command", "bot_permissions") => py_list_of(vec![]),
        ("Command", "bot_owner_only") => py_bool(false),
        ("Command", "guild_only") => py_bool(false),
        ("Command", "kind") => py_str("slash"),
        ("Command", "path") => py_tuple_of(vec![]),
        ("Command", "contexts") => py_nil(),
        ("Command", "installs") => py_nil(),
        ("Command", "guild_ids") => py_list_of(vec![]),
        ("Command", "cooldown_seconds") => py_nil(),
        ("Command", "cooldown_scope") => py_str("user"),
        ("Command", "cooldown_rate") => py_int(1),
        ("Command", "name_localizations") => py_dict_of(vec![]),
        ("Command", "description_localizations") => py_dict_of(vec![]),
        ("Command", "aliases") => py_list_of(vec![]),
        ("Command", "prefix") => py_nil(),
        ("Command", "channel_ids") => py_list_of(vec![]),
        ("Command", "channel_env") => py_str(""),
        ("CommandGroup", "description") => py_str(""),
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
        ("CommandGroup", "cooldown_scope") => py_str("user"),
        ("CommandGroup", "cooldown_rate") => py_int(1),
        ("CommandGroup", "name_localizations") => py_dict_of(vec![]),
        ("CommandGroup", "description_localizations") => py_dict_of(vec![]),
        ("CommandGroup", "path") => py_tuple_of(vec![]),
        ("CommandGroup", "channel_ids") => py_list_of(vec![]),
        ("CommandGroup", "channel_env") => py_str(""),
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
        ("Log", "level") => py_str("info"),
        ("ModalDecl", "title") => py_str(""),
        ("ModalDecl", "fields") => py_list_of(vec![]),
        ("ModalField", "label") => py_str(""),
        ("ModalField", "style") => py_str("short"),
        ("ModalField", "required") => py_bool(false),
        ("ModalField", "placeholder") => py_str(""),
        ("ModalField", "default") => py_str(""),
        ("ModalField", "min_length") => py_nil(),
        ("ModalField", "max_length") => py_nil(),
        ("ModalField", "kind") => py_str("text"),
        ("ModalField", "description") => py_str(""),
        ("ModalField", "options") => py_list_of(vec![]),
        ("ModalField", "min_values") => py_nil(),
        ("ModalField", "max_values") => py_nil(),
        ("ModalField", "channel_types") => py_list_of(vec![]),
        ("ModalField", "default_expr") => py_nil(),
        ("ModalField", "max_size") => py_nil(),
        ("ModalField", "extensions") => py_list_of(vec![]),
        ("Option", "description") => py_str(""),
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
        ("ScheduleDecl", "kind") => py_str("interval"),
        ("ScheduleDecl", "time_text") => py_str(""),
        ("ScheduleDecl", "timezone_name") => py_str("Asia/Tokyo"),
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
        ("SelectDecl", "kind") => py_str("string"),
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
