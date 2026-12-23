// Value expression language: tokenizer, parser, compiler, evaluator (token.cc, parser.cc, op.cc, expr.cc).
//
// The structure follows the original on purpose: a tree of `Op` nodes, a one-token-lookahead
// parser that tracks the stream position the way std::istream did (so the `^` context line is the
// same), a compile pass that resolves identifiers and folds constants, and a tree walker that
// evaluates the right operand before the left one.
use crate::amount::*;
use crate::times::*;
use crate::value::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

// ---------------------------------------------------------------------------------------------
// public surface
// ---------------------------------------------------------------------------------------------

pub trait Scope {
    fn lookup(&self, name: &str) -> Option<Value>;
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>>;
}

pub struct ExprError {
    pub msg: String,
    pub context: String,
}

impl ExprError {
    pub fn render(&self) -> String {
        format!("{}Error: {}", self.context, self.msg)
    }
}

static SHOW_INFO: AtomicBool = AtomicBool::new(false);

/// `--verbose` (log level INFO) makes evaluation errors print the expression tree too.
pub fn set_show_info(on: bool) {
    SHOW_INFO.store(on, AtomicOrdering::Relaxed);
}

/// A parsed expression. Cloning shares the compiled tree and the accumulator scope.
#[derive(Clone)]
pub struct Node {
    root: Option<P>,
    text: String,
    compiled: Rc<RefCell<Option<P>>>,
    acc: Tab,
}

impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node({})", self.text)
    }
}

impl Node {
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}

// ---------------------------------------------------------------------------------------------
// tree
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum K {
    // terminals
    Plug,
    Value,
    Ident,
    Scope,
    // unary
    Not,
    Neg,
    // binary
    Eq,
    Lt,
    Lte,
    Gt,
    Gte,
    And,
    Or,
    Add,
    Sub,
    Mul,
    Div,
    Query,
    Colon,
    Cons,
    Seq,
    Define,
    Lookup,
    Lambda,
    Call,
    Match,
    EMatch,
}

impl K {
    fn is_term(self) -> bool {
        self < K::Not
    }
    fn is_binary(self) -> bool {
        self >= K::Eq
    }
}

type P = Rc<Op>;
type Tab = Rc<RefCell<HashMap<String, P>>>;

#[derive(Clone, Debug)]
enum RV {
    V(Value),
    Lam(P),
}

#[derive(Debug)]
struct Op {
    id: usize,
    kind: K,
    left: Option<P>,
    right: Option<P>,
    val: Option<RV>,
    name: String,
    scope: RefCell<Option<Tab>>,
}

thread_local! {
    static NEXT_ID: Cell<usize> = Cell::new(1);
    static GLOBAL: Tab = Rc::new(RefCell::new(HashMap::new()));
}

fn next_id() -> usize {
    NEXT_ID.with(|c| {
        let v = c.get();
        c.set(v + 1);
        v
    })
}

fn new_tab() -> Tab {
    Rc::new(RefCell::new(HashMap::new()))
}

fn mk(kind: K, left: Option<P>, right: Option<P>) -> P {
    Rc::new(Op { id: next_id(), kind, left, right, val: None, name: String::new(), scope: RefCell::new(None) })
}

fn val_op(v: RV) -> P {
    Rc::new(Op { id: next_id(), kind: K::Value, left: None, right: None, val: Some(v), name: String::new(), scope: RefCell::new(None) })
}

fn ident_op(name: &str) -> P {
    Rc::new(Op { id: next_id(), kind: K::Ident, left: None, right: None, val: None, name: name.to_string(), scope: RefCell::new(None) })
}

fn copy_op(op: &Op, left: Option<P>, right: Option<P>) -> P {
    let terminal = op.kind.is_term();
    Rc::new(Op {
        id: next_id(),
        kind: op.kind,
        left,
        right,
        val: if terminal { op.val.clone() } else { None },
        name: if terminal { op.name.clone() } else { String::new() },
        scope: RefCell::new(if terminal { op.scope.borrow().clone() } else { None }),
    })
}

fn has_right(op: &Op) -> bool {
    !op.kind.is_term() && op.right.is_some()
}

fn same(a: &P, b: &Option<P>) -> bool {
    match b {
        Some(b) => Rc::ptr_eq(a, b),
        None => false,
    }
}

// ---------------------------------------------------------------------------------------------
// stream emulation (std::istream state bits and positions)
// ---------------------------------------------------------------------------------------------

struct St {
    b: Vec<u8>,
    pos: usize,
    eof: bool,
    fail: bool,
}

impl St {
    fn good(&self) -> bool {
        !self.eof && !self.fail
    }
    fn peek(&mut self) -> i32 {
        if !self.good() {
            self.fail = true;
            return -1;
        }
        if self.pos >= self.b.len() {
            self.eof = true;
            return -1;
        }
        self.b[self.pos] as i32
    }
    fn get(&mut self) -> i32 {
        if !self.good() {
            self.fail = true;
            return -1;
        }
        if self.pos >= self.b.len() {
            self.eof = true;
            self.fail = true;
            return -1;
        }
        let c = self.b[self.pos];
        self.pos += 1;
        c as i32
    }
    fn clear(&mut self) {
        self.eof = false;
        self.fail = false;
    }
    fn seekg(&mut self, p: usize) {
        self.eof = false;
        if !self.fail {
            self.pos = p;
        }
    }
}

fn is_space(c: i32) -> bool {
    matches!(c, 32 | 9 | 10 | 11 | 12 | 13)
}
fn is_alpha(c: i32) -> bool {
    (c >= 'a' as i32 && c <= 'z' as i32) || (c >= 'A' as i32 && c <= 'Z' as i32)
}

fn peek_next_nonws(st: &mut St) -> i32 {
    let mut c = st.peek();
    while st.good() && !st.eof && is_space(c) {
        st.get();
        c = st.peek();
    }
    c
}

/// READ_INTO_: read while `cond` holds, handling backslash escapes; returns the last peeked char.
fn read_into(st: &mut St, out: &mut Vec<u8>, length: &mut usize, cond: &dyn Fn(i32) -> bool) -> i32 {
    let mut c = st.peek();
    while st.good() && !st.eof && c != '\n' as i32 && cond(c) {
        c = st.get();
        if st.eof {
            break;
        }
        *length += 1;
        if c == '\\' as i32 {
            c = st.get();
            if st.eof {
                break;
            }
            c = match c as u8 {
                b'b' => 8,
                b'f' => 12,
                b'n' => 10,
                b'r' => 13,
                b't' => 9,
                b'v' => 11,
                _ => c,
            };
            *length += 1;
        }
        out.push(c as u8);
        c = st.peek();
    }
    c
}

// ---------------------------------------------------------------------------------------------
// tokens
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum T {
    Error,
    Value,
    Ident,
    LParen,
    RParen,
    Equal,
    NEqual,
    Less,
    LessEq,
    Greater,
    GreaterEq,
    Assign,
    Match,
    NMatch,
    EMatch,
    Minus,
    Plus,
    Star,
    Slash,
    Arrow,
    KwDiv,
    Exclam,
    KwAnd,
    KwOr,
    KwIf,
    KwElse,
    Query,
    Colon,
    Dot,
    Comma,
    Semi,
    Eof,
    Unknown,
}

fn kind_text(k: T) -> &'static str {
    match k {
        T::Error => "<error token>",
        T::Value => "<value>",
        T::Ident => "<identifier>",
        T::LParen => "(",
        T::RParen => ")",
        T::Equal => "==",
        T::NEqual => "!=",
        T::Less => "<",
        T::LessEq => "<=",
        T::Greater => ">",
        T::GreaterEq => ">=",
        T::Assign => "=",
        T::Match => "=~",
        T::NMatch => "!~",
        T::EMatch => "==~",
        T::Minus => "-",
        T::Plus => "+",
        T::Star => "*",
        T::Slash => "/",
        T::Arrow => "->",
        T::KwDiv => "div",
        T::Exclam => "!",
        T::KwAnd => "and",
        T::KwOr => "or",
        T::KwIf => "if",
        T::KwElse => "else",
        T::Query => "?",
        T::Colon => ":",
        T::Dot => ".",
        T::Comma => ",",
        T::Semi => ";",
        T::Eof => "<end of input>",
        T::Unknown => "<unknown>",
    }
}

struct Tok {
    kind: T,
    symbol: Vec<u8>,
    value: Value,
    length: usize,
}

impl Tok {
    fn new() -> Tok {
        Tok { kind: T::Unknown, symbol: vec![], value: Value::Void, length: 0 }
    }
    fn symbol_str(&self) -> String {
        String::from_utf8_lossy(&self.symbol).to_string()
    }
    fn display(&self) -> String {
        match self.kind {
            T::Value => format!("<value '{}'>", self.value.print(-1, -1, false)),
            T::Ident => format!("<ident '{}'>", self.value.print(-1, -1, false)),
            k => kind_text(k).to_string(),
        }
    }
}

fn expected_ch(wanted: u8, c: i32) -> String {
    if c == -1 {
        if wanted == 0 {
            "Unexpected end".to_string()
        } else {
            format!("Missing '{}'", wanted as char)
        }
    } else {
        let ch = String::from_utf8_lossy(&[c as u8]).to_string();
        if wanted == 0 {
            format!("Invalid char '{}'", ch)
        } else {
            format!("Invalid char '{}' (wanted '{}')", ch, wanted as char)
        }
    }
}

fn cstr(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

// ---------------------------------------------------------------------------------------------
// parser
// ---------------------------------------------------------------------------------------------

const MAX_PARSE_DEPTH: usize = 128;

struct Parser {
    st: St,
    look: Tok,
    use_look: bool,
    depth: usize,
}

type PR<T> = Result<T, String>;

impl Parser {
    // ---- tokenizer ----

    fn amount_at(&mut self, flags: u32) -> PR<Option<Amount>> {
        let start = self.st.pos;
        match Amount::parse_bytes(&self.st.b[start..], flags) {
            Ok((a, used)) => {
                // whitespace is only consumed together with a commodity symbol that follows it
                let mut used = used;
                while used > 0 && matches!(self.st.b[start + used - 1], b' ' | b'\t' | b'\n' | b'\r') {
                    used -= 1;
                }
                self.st.pos = start + used;
                self.st.clear();
                Ok(Some(a))
            }
            Err(m) if m.is_empty() => Ok(None),
            Err(m) => {
                // what had been read before the failure was noticed: sign, quantity or symbol
                let rest = &self.st.b[start..];
                let skip_ws = |i: &mut usize| {
                    while *i < rest.len() && matches!(rest[*i], b' ' | b'\t' | b'\n' | b'\r') {
                        *i += 1;
                    }
                };
                // parse_quantity: whitespace, a sign, then digits/`.`/`,`/`'`; trailing non-digits and a
                // sign without digits are given back
                let quantity_end = |mut i: usize| -> usize {
                    while i < rest.len() && matches!(rest[i], b' ' | b'\t' | b'\n' | b'\r') {
                        i += 1;
                    }
                    let before_sign = i;
                    if i < rest.len() && (rest[i] == b'-' || rest[i] == b'+') {
                        i += 1;
                    }
                    let st = i;
                    let mut j = i;
                    while j < rest.len() && (rest[j].is_ascii_digit() || matches!(rest[j], b',' | b'.' | b'\'')) {
                        j += 1;
                    }
                    while j > st && !rest[j - 1].is_ascii_digit() {
                        j -= 1;
                    }
                    if j == st {
                        return before_sign;
                    }
                    if j < rest.len() && rest[j] == b'.' {
                        j += 1;
                    }
                    j
                };
                let mut i = 0;
                skip_ws(&mut i);
                if i < rest.len() && (rest[i] == b'-' || rest[i] == b'+') {
                    i += 1;
                    skip_ws(&mut i);
                }
                if i < rest.len() && (rest[i].is_ascii_digit() || rest[i] == b'.') {
                    i = quantity_end(i);
                } else {
                    let mut j = i;
                    if let Ok(sym) = parse_symbol_at(rest, &mut j) {
                        if !sym.is_empty() {
                            i = quantity_end(j);
                        }
                    }
                }
                // a quoted symbol without its closing quote (or a trailing backslash) is read to the end
                let at_end = i >= rest.len()
                    || m.starts_with("Quoted commodity symbol lacks closing quote")
                    || m.starts_with("Backslash at end of commodity name");
                if at_end {
                    i = rest.len();
                }
                self.st.pos = start + i;
                self.st.clear();
                if at_end {
                    self.st.eof = true;
                }
                Err(m)
            }
        }
    }

    fn parse_reserved_word(&mut self) -> i32 {
        let c = self.st.peek();
        if c < 0 || !b"adeifont".contains(&(c as u8)) {
            return -1;
        }
        self.look.length = 0;
        let mut buf = Vec::new();
        let mut len = 0usize;
        read_into(&mut self.st, &mut buf, &mut len, &|c| is_alpha(c));
        self.look.length = len;
        let word = cstr(&buf);
        let (sym, kind, val): (&str, T, Option<bool>) = match word.as_str() {
            "and" => ("&", T::KwAnd, None),
            "div" => ("/", T::KwDiv, None),
            "else" => ("else", T::KwElse, None),
            "false" => ("false", T::Value, Some(false)),
            "if" => ("if", T::KwIf, None),
            "or" => ("|", T::KwOr, None),
            "not" => ("!", T::Exclam, None),
            "true" => ("true", T::Value, Some(true)),
            _ => return 0,
        };
        self.look.symbol = sym.as_bytes().to_vec();
        self.look.kind = kind;
        if let Some(b) = val {
            self.look.value = Value::Bool(b);
        }
        1
    }

    fn tok_next(&mut self, op_ctx: bool) -> PR<()> {
        if self.st.eof {
            self.look.kind = T::Eof;
            return Ok(());
        }
        if !self.st.good() {
            return Err("Input stream no longer valid".into());
        }
        let c = peek_next_nonws(&mut self.st);
        if self.st.eof {
            self.look.kind = T::Eof;
            return Ok(());
        }
        if !self.st.good() {
            return Err("Input stream no longer valid".into());
        }
        self.look.symbol = vec![c as u8];
        self.look.length = 1;
        let cb = c as u8;
        match cb {
            b'&' => {
                self.st.get();
                if self.st.peek() == '&' as i32 {
                    self.st.get();
                    self.look.length = 2;
                }
                self.look.kind = T::KwAnd;
            }
            b'|' => {
                self.st.get();
                if self.st.peek() == '|' as i32 {
                    self.st.get();
                    self.look.length = 2;
                }
                self.look.kind = T::KwOr;
            }
            b'(' => {
                self.st.get();
                self.look.kind = T::LParen;
            }
            b')' => {
                self.st.get();
                self.look.kind = T::RParen;
            }
            b'[' => {
                self.st.get();
                let mut buf = Vec::new();
                let mut len = self.look.length;
                let c2 = read_into(&mut self.st, &mut buf, &mut len, &|c| c != ']' as i32);
                self.look.length = len;
                if c2 != ']' as i32 {
                    return Err(expected_ch(b']', c2));
                }
                self.st.get();
                self.look.length += 1;
                let text = cstr(&buf);
                let iv = parse_period(&text)?;
                match iv.begin() {
                    None => return Err("Date specifier does not refer to a starting date".into()),
                    Some(d) => {
                        self.look.kind = T::Value;
                        self.look.value = Value::Date(d);
                    }
                }
            }
            b'\'' => {
                let delim = self.st.get();
                let mut buf = Vec::new();
                let mut len = self.look.length;
                let c2 = read_into(&mut self.st, &mut buf, &mut len, &|c| c != delim);
                self.look.length = len;
                if c2 != delim {
                    return Err(expected_ch(delim as u8, c2));
                }
                self.st.get();
                self.look.length += 1;
                self.look.kind = T::Value;
                self.look.value = Value::Str(cstr(&buf));
            }
            b'"' => {
                let pos = self.st.pos;
                // phase 1: a quoted commodity amount
                let r = self.amount_at(PARSE_NO_ANNOT | PARSE_SOFT_FAIL);
                if let Ok(Some(a)) = r {
                    self.look.kind = T::Value;
                    self.look.value = Value::Amount(a);
                    self.look.length = self.st.pos - pos;
                } else {
                    self.st.clear();
                    self.st.seekg(pos);
                    let delim = self.st.get();
                    let mut buf = Vec::new();
                    let mut len = self.look.length;
                    let c2 = read_into(&mut self.st, &mut buf, &mut len, &|c| c != delim);
                    self.look.length = len;
                    if c2 != delim {
                        return Err(expected_ch(delim as u8, c2));
                    }
                    self.st.get();
                    self.look.length += 1;
                    self.look.kind = T::Value;
                    self.look.value = Value::Str(cstr(&buf));
                }
            }
            b'{' => {
                self.st.get();
                let a = match self.amount_at(PARSE_NO_MIGRATE) {
                    Ok(Some(a)) => a,
                    Ok(None) => return Err("No quantity specified for amount".into()),
                    Err(m) => return Err(m),
                };
                let c2 = self.st.get();
                if c2 != '}' as i32 {
                    return Err(expected_ch(b'}', c2));
                }
                self.look.length += 1;
                self.look.kind = T::Value;
                self.look.value = Value::Amount(a);
            }
            b'!' => {
                self.st.get();
                let c2 = self.st.peek();
                if c2 == '=' as i32 {
                    self.st.get();
                    self.look.symbol = b"!=".to_vec();
                    self.look.kind = T::NEqual;
                    self.look.length = 2;
                } else if c2 == '~' as i32 {
                    self.st.get();
                    self.look.symbol = b"!~".to_vec();
                    self.look.kind = T::NMatch;
                    self.look.length = 2;
                } else {
                    self.look.kind = T::Exclam;
                }
            }
            b'-' => {
                self.st.get();
                if self.st.peek() == '>' as i32 {
                    self.st.get();
                    self.look.symbol = b"->".to_vec();
                    self.look.kind = T::Arrow;
                    self.look.length = 2;
                } else {
                    self.look.kind = T::Minus;
                }
            }
            b'+' => {
                self.st.get();
                self.look.kind = T::Plus;
            }
            b'*' => {
                self.st.get();
                self.look.kind = T::Star;
            }
            b'?' => {
                self.st.get();
                self.look.kind = T::Query;
            }
            b':' => {
                self.st.get();
                self.look.kind = T::Colon;
            }
            b'/' => {
                self.st.get();
                if op_ctx {
                    self.look.kind = T::Slash;
                } else {
                    let mut pat: Vec<u8> = Vec::new();
                    let mut found = false;
                    let mut cc: i32 = c;
                    while self.st.good() && !self.st.eof {
                        cc = self.st.get();
                        if self.st.eof {
                            break;
                        }
                        self.look.length += 1;
                        if cc == '\\' as i32 {
                            let next = self.st.peek();
                            if next == '/' as i32 {
                                self.st.get();
                                self.look.length += 1;
                                pat.push(b'/');
                            } else if next == '\\' as i32 {
                                self.st.get();
                                self.look.length += 1;
                                pat.push(b'\\');
                            } else {
                                pat.push(b'\\');
                            }
                        } else if cc == '/' as i32 {
                            found = true;
                            break;
                        } else {
                            pat.push(cc as u8);
                        }
                    }
                    if !found {
                        return Err(expected_ch(b'/', cc));
                    }
                    self.look.kind = T::Value;
                    let p = cstr(&pat);
                    if let Err(m) = crate::regex::Regex::new(&p, true) {
                        return Err(m);
                    }
                    self.look.value = Value::Mask(p);
                }
            }
            b'=' => {
                self.st.get();
                let c2 = self.st.peek();
                if c2 == '~' as i32 {
                    self.st.get();
                    self.look.symbol = b"=~".to_vec();
                    self.look.kind = T::Match;
                    self.look.length = 2;
                } else if c2 == '=' as i32 {
                    self.st.get();
                    let c3 = self.st.peek();
                    if c3 == '~' as i32 {
                        self.st.get();
                        self.look.symbol = b"==~".to_vec();
                        self.look.kind = T::EMatch;
                        self.look.length = 3;
                    } else {
                        self.look.symbol = b"==".to_vec();
                        self.look.kind = T::Equal;
                        self.look.length = 2;
                    }
                } else {
                    self.look.kind = T::Assign;
                }
            }
            b'<' => {
                self.st.get();
                if self.st.peek() == '=' as i32 {
                    self.st.get();
                    self.look.symbol = b"<=".to_vec();
                    self.look.kind = T::LessEq;
                    self.look.length = 2;
                } else {
                    self.look.kind = T::Less;
                }
            }
            b'>' => {
                self.st.get();
                if self.st.peek() == '=' as i32 {
                    self.st.get();
                    self.look.symbol = b">=".to_vec();
                    self.look.kind = T::GreaterEq;
                    self.look.length = 2;
                } else {
                    self.look.kind = T::Greater;
                }
            }
            b'.' => {
                self.st.get();
                self.look.kind = T::Dot;
            }
            b',' => {
                self.st.get();
                self.look.kind = T::Comma;
            }
            b';' => {
                self.st.get();
                self.look.kind = T::Semi;
            }
            _ => {
                let pos = self.st.pos;
                let result = self.parse_reserved_word();
                if is_alpha(c) && result == 1 {
                    return Ok(());
                }
                if result == 0 || !self.st.good() {
                    self.st.clear();
                    self.st.seekg(pos);
                }
                match self.amount_at(PARSE_NO_ANNOT | PARSE_SOFT_FAIL) {
                    Err(m) => {
                        self.look.kind = T::Error;
                        self.look.length = self.st.pos - pos;
                        return Err(m);
                    }
                    Ok(None) => {
                        self.st.clear();
                        self.st.seekg(pos);
                        let c2 = self.st.peek();
                        if c2 != -1 {
                            if !is_alpha(c2) && c2 != '_' as i32 {
                                self.look.kind = T::Error;
                                self.look.length = self.st.pos - pos;
                                return Err(expected_ch(0, c2));
                            }
                            // parse_ident
                            self.look.kind = T::Ident;
                            let mut buf = Vec::new();
                            let mut len = 0usize;
                            read_into(&mut self.st, &mut buf, &mut len, &|c| is_alpha(c) || c == '_' as i32);
                            self.look.length = len;
                            self.look.value = Value::Str(cstr(&buf));
                        } else {
                            self.look.kind = T::Error;
                            self.look.length = self.st.pos - pos;
                            return Err("Unexpected EOF".into());
                        }
                    }
                    Ok(Some(a)) => {
                        self.look.kind = T::Value;
                        self.look.value = Value::Amount(a);
                        self.look.length = self.st.pos - pos;
                    }
                }
            }
        }
        Ok(())
    }

    fn next_token(&mut self, op_ctx: bool, expecting: Option<T>) -> PR<()> {
        if self.use_look {
            self.use_look = false;
        } else {
            self.tok_next(op_ctx)?;
        }
        if let Some(w) = expecting {
            if self.look.kind != w {
                let msg = if w == T::Error || w == T::Unknown {
                    format!("Invalid token '{}'", self.look.display())
                } else {
                    format!("Invalid token '{}' (wanted '{}')", self.look.display(), kind_text(w))
                };
                self.look.kind = T::Error;
                return Err(msg);
            }
        }
        Ok(())
    }

    fn push_token(&mut self) {
        self.use_look = true;
    }

    fn not_followed(&self) -> String {
        format!("{} operator not followed by argument", self.look.symbol_str())
    }

    // ---- grammar ----

    fn parse_value_term(&mut self) -> PR<Option<P>> {
        self.next_token(false, None)?;
        match self.look.kind {
            T::Value => Ok(Some(val_op(RV::V(self.look.value.clone())))),
            T::Ident => {
                let name = self.look.value.to_str();
                Ok(Some(ident_op(&name)))
            }
            T::LParen => {
                self.depth += 1;
                if self.depth > MAX_PARSE_DEPTH {
                    return Err("Expression nesting depth limit exceeded".into());
                }
                let node = self.parse_value_expr(false)?;
                self.depth -= 1;
                self.next_token(false, Some(T::RParen))?;
                Ok(node)
            }
            _ => {
                self.push_token();
                Ok(None)
            }
        }
    }

    fn parse_call_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_value_term()?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                if self.look.kind == T::LParen {
                    let prev = node.take();
                    self.push_token();
                    let right = self.parse_value_expr(true)?;
                    node = Some(mk(K::Call, prev, right));
                } else {
                    self.push_token();
                    break;
                }
            }
        }
        Ok(node)
    }

    fn parse_dot_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_call_expr(single)?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                if self.look.kind == T::Dot {
                    let prev = node.take();
                    let right = self.parse_call_expr(single)?;
                    if right.is_none() {
                        return Err(self.not_followed());
                    }
                    node = Some(mk(K::Lookup, prev, right));
                } else {
                    self.push_token();
                    break;
                }
            }
        }
        Ok(node)
    }

    fn parse_unary_expr(&mut self, single: bool) -> PR<Option<P>> {
        self.next_token(false, None)?;
        match self.look.kind {
            T::Exclam | T::Minus => {
                let neg = self.look.kind == T::Minus;
                let term = self.parse_dot_expr(single)?;
                let term = match term {
                    Some(t) => t,
                    None => return Err(self.not_followed()),
                };
                if term.kind == K::Value {
                    let v = match &term.val {
                        Some(RV::V(v)) => v.clone(),
                        _ => Value::Void,
                    };
                    let r = if neg { v.neg() } else { v.not() };
                    let r = r.map_err(|m| split_msg(m).1)?;
                    Ok(Some(val_op(RV::V(r))))
                } else {
                    Ok(Some(mk(if neg { K::Neg } else { K::Not }, Some(term), None)))
                }
            }
            _ => {
                self.push_token();
                self.parse_dot_expr(single)
            }
        }
    }

    fn parse_mul_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_unary_expr(single)?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                let k = self.look.kind;
                if k == T::Star || k == T::Slash || k == T::KwDiv {
                    let prev = node.take();
                    let right = self.parse_unary_expr(single)?;
                    if right.is_none() {
                        return Err(self.not_followed());
                    }
                    node = Some(mk(if k == T::Star { K::Mul } else { K::Div }, prev, right));
                } else {
                    self.push_token();
                    break;
                }
            }
        }
        Ok(node)
    }

    fn parse_add_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_mul_expr(single)?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                let k = self.look.kind;
                if k == T::Plus || k == T::Minus {
                    let prev = node.take();
                    let right = self.parse_mul_expr(single)?;
                    if right.is_none() {
                        return Err(self.not_followed());
                    }
                    node = Some(mk(if k == T::Plus { K::Add } else { K::Sub }, prev, right));
                } else {
                    self.push_token();
                    break;
                }
            }
        }
        Ok(node)
    }

    fn parse_logic_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_add_expr(single)?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                let mut negate = false;
                let kind = match self.look.kind {
                    T::Equal => K::Eq,
                    T::NEqual => {
                        negate = true;
                        K::Eq
                    }
                    T::Match => K::Match,
                    T::NMatch => {
                        negate = true;
                        K::Match
                    }
                    T::EMatch => K::EMatch,
                    T::Less => K::Lt,
                    T::LessEq => K::Lte,
                    T::Greater => K::Gt,
                    T::GreaterEq => K::Gte,
                    _ => {
                        self.push_token();
                        break;
                    }
                };
                let prev = node.take();
                let right = self.parse_add_expr(single)?;
                if right.is_none() {
                    return Err(self.not_followed());
                }
                let mut n = mk(kind, prev, right);
                if negate {
                    n = mk(K::Not, Some(n), None);
                }
                node = Some(n);
            }
        }
        Ok(node)
    }

    fn parse_and_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_logic_expr(single)?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                if self.look.kind == T::KwAnd {
                    let prev = node.take();
                    let right = self.parse_logic_expr(single)?;
                    if right.is_none() {
                        return Err(self.not_followed());
                    }
                    node = Some(mk(K::And, prev, right));
                } else {
                    self.push_token();
                    break;
                }
            }
        }
        Ok(node)
    }

    fn parse_or_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_and_expr(single)?;
        if node.is_some() && !single {
            loop {
                self.next_token(true, None)?;
                if self.look.kind == T::KwOr {
                    let prev = node.take();
                    let right = self.parse_and_expr(single)?;
                    if right.is_none() {
                        return Err(self.not_followed());
                    }
                    node = Some(mk(K::Or, prev, right));
                } else {
                    self.push_token();
                    break;
                }
            }
        }
        Ok(node)
    }

    fn parse_querycolon_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_or_expr(single)?;
        if node.is_some() && !single {
            self.next_token(true, None)?;
            if self.look.kind == T::Query {
                let prev = node.take();
                let then = self.parse_or_expr(single)?;
                if then.is_none() {
                    return Err(self.not_followed());
                }
                self.next_token(true, Some(T::Colon))?;
                let els = self.parse_or_expr(single)?;
                if els.is_none() {
                    return Err(self.not_followed());
                }
                node = Some(mk(K::Query, prev, Some(mk(K::Colon, then, els))));
            } else if self.look.kind == T::KwIf {
                let if_op = self.parse_or_expr(single)?;
                if if_op.is_none() {
                    return Err("'if' keyword not followed by argument".into());
                }
                self.next_token(true, None)?;
                if self.look.kind == T::KwElse {
                    let else_op = self.parse_or_expr(single)?;
                    if else_op.is_none() {
                        return Err("'else' keyword not followed by argument".into());
                    }
                    let sub = mk(K::Colon, node.take(), else_op);
                    node = Some(mk(K::Query, if_op, Some(sub)));
                } else {
                    let null_node = val_op(RV::V(Value::Void));
                    let sub = mk(K::Colon, node.take(), Some(null_node));
                    node = Some(mk(K::Query, if_op, Some(sub)));
                    self.push_token();
                }
            } else {
                self.push_token();
            }
        }
        Ok(node)
    }

    fn parse_comma_expr(&mut self, single: bool) -> PR<Option<P>> {
        let first = self.parse_querycolon_expr(single)?;
        if first.is_none() || single {
            return Ok(first);
        }
        let mut items: Vec<Option<P>> = vec![];
        let mut saw_comma = false;
        loop {
            self.next_token(true, None)?;
            if self.look.kind == T::Comma {
                saw_comma = true;
                self.next_token(false, None)?;
                self.push_token();
                if self.look.kind == T::RParen {
                    break;
                }
                let it = self.parse_querycolon_expr(single)?;
                items.push(it);
            } else {
                self.push_token();
                break;
            }
        }
        if !saw_comma {
            return Ok(first);
        }
        // CONS(a, CONS(b, CONS(c)))
        let mut all: Vec<Option<P>> = vec![first];
        all.extend(items);
        let mut acc: Option<P> = None;
        for it in all.into_iter().rev() {
            acc = Some(mk(K::Cons, it, acc));
        }
        Ok(acc)
    }

    fn parse_lambda_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_comma_expr(single)?;
        if node.is_some() && !single {
            self.next_token(true, None)?;
            if self.look.kind == T::Arrow {
                let prev = node.take();
                let body = self.parse_querycolon_expr(single)?;
                let scope = mk(K::Scope, body, None);
                node = Some(mk(K::Lambda, prev, Some(scope)));
            } else {
                self.push_token();
            }
        }
        Ok(node)
    }

    fn parse_assign_expr(&mut self, single: bool) -> PR<Option<P>> {
        let mut node = self.parse_lambda_expr(single)?;
        if node.is_some() && !single {
            self.next_token(true, None)?;
            if self.look.kind == T::Assign {
                let prev = node.take();
                let body = self.parse_lambda_expr(single)?;
                let scope = mk(K::Scope, body, None);
                node = Some(mk(K::Define, prev, Some(scope)));
            } else {
                self.push_token();
            }
        }
        Ok(node)
    }

    fn parse_value_expr(&mut self, single: bool) -> PR<Option<P>> {
        let first = self.parse_assign_expr(single)?;
        if first.is_none() || single {
            return Ok(first);
        }
        let mut items: Vec<Option<P>> = vec![first];
        loop {
            self.next_token(true, None)?;
            if self.look.kind == T::Semi {
                let it = self.parse_assign_expr(single)?;
                items.push(it);
            } else {
                self.push_token();
                break;
            }
        }
        if items.len() == 1 {
            return Ok(items.pop().unwrap_or(None));
        }
        let mut acc: Option<P> = items.pop().unwrap_or(None);
        while let Some(it) = items.pop() {
            // an empty statement in the middle is only caught by the compile pass
            acc = Some(mk(K::Seq, it, acc));
        }
        Ok(acc)
    }
}

fn line_context(line: &str, pos: usize, end_pos: usize) -> String {
    let mut s = format!("  {}\n", line);
    if pos != 0 {
        s.push_str("  ");
        if end_pos == 0 {
            for _ in 0..pos {
                s.push(' ');
            }
            s.push('^');
        } else {
            for i in 0..end_pos {
                s.push(if i >= pos { '^' } else { ' ' });
            }
        }
    }
    s
}

pub fn parse(src: &str) -> Result<Node, ExprError> {
    let acc = new_tab();
    if src.is_empty() {
        return Ok(Node { root: None, text: String::new(), compiled: Rc::new(RefCell::new(None)), acc });
    }
    let mut p = Parser { st: St { b: src.as_bytes().to_vec(), pos: 0, eof: false, fail: false }, look: Tok::new(), use_look: false, depth: 0 };
    match p.parse_value_expr(false) {
        Ok(root) => Ok(Node { root, text: src.to_string(), compiled: Rc::new(RefCell::new(None)), acc }),
        Err(msg) => {
            let end_pos: i64 = if p.st.good() { p.st.pos as i64 } else { 0 };
            let mut pos = end_pos;
            if pos > 0 {
                pos = pos.wrapping_sub(p.look.length as i64);
            }
            // a negative position is a huge size_t in the original: spaces only
            let posu: usize = if pos < 0 { usize::MAX } else { pos as usize };
            let mut ctx = String::from("While parsing value expression:\n");
            ctx.push_str(&line_context(src, posu, end_pos as usize));
            ctx.push('\n');
            Err(ExprError { msg, context: ctx })
        }
    }
}

// ---------------------------------------------------------------------------------------------
// error plumbing
// ---------------------------------------------------------------------------------------------

/// A value-operation error string may carry context lines before a \u{1} separator.
fn split_msg(s: String) -> (Vec<String>, String) {
    match s.split_once('\u{1}') {
        Some((a, b)) => (a.trim_end_matches('\n').split('\n').filter(|l| !l.is_empty()).map(|l| l.to_string()).collect(), b.to_string()),
        None => (vec![], s),
    }
}

struct CE {
    msg: String,
    ctx: Vec<String>,
}

fn ce(msg: &str) -> CE {
    CE { msg: msg.to_string(), ctx: vec![] }
}

fn from_res(s: String) -> CE {
    let (ctx, msg) = split_msg(s);
    CE { msg, ctx }
}

type CR<T> = Result<T, CE>;

// ---------------------------------------------------------------------------------------------
// scopes
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
struct CS(Vec<Tab>);

fn is_global(t: &Tab) -> bool {
    GLOBAL.with(|g| Rc::ptr_eq(g, t))
}

/// Names the surrounding scope answers (session/report functions and options) win over
/// definitions made by the expression itself.
fn ext_knows(ext: &dyn Scope, name: &str) -> bool {
    ext.lookup(name).is_some() || ext.call(name, &[]).is_some()
}

impl CS {
    fn lookup(&self, name: &str, ext: &dyn Scope) -> Option<P> {
        for t in &self.0 {
            if let Some(d) = t.borrow().get(name) {
                if is_global(t) && ext_knows(ext, name) {
                    return None;
                }
                return Some(d.clone());
            }
        }
        None
    }
    fn define(&self, name: &str, def: P) {
        if let Some(t) = self.0.first() {
            t.borrow_mut().insert(name.to_string(), def);
        }
    }
    fn with(&self, t: Tab) -> CS {
        let mut v = vec![t];
        v.extend(self.0.iter().cloned());
        CS(v)
    }
}

fn global_cs() -> CS {
    CS(vec![GLOBAL.with(|g| g.clone())])
}

#[derive(Clone)]
struct Env<'a> {
    frames: Vec<Tab>,
    ext: &'a dyn Scope,
}

impl<'a> Env<'a> {
    fn lookup(&self, name: &str) -> Option<P> {
        for t in &self.frames {
            if let Some(d) = t.borrow().get(name) {
                return Some(d.clone());
            }
        }
        None
    }
    fn define(&self, name: &str, def: P) {
        for t in &self.frames {
            t.borrow_mut().insert(name.to_string(), def.clone());
        }
    }
    fn with(&self, t: Tab) -> Env<'a> {
        let mut v = vec![t];
        v.extend(self.frames.iter().cloned());
        Env { frames: v, ext: self.ext }
    }
}

// ---------------------------------------------------------------------------------------------
// compile
// ---------------------------------------------------------------------------------------------

fn op_contains_ident(op: &Option<P>, name: &str) -> bool {
    let op = match op {
        Some(o) => o,
        None => return false,
    };
    if op.kind == K::Ident && op.left.is_none() && op.name == name {
        return true;
    }
    if op.kind == K::Scope {
        return op_contains_ident(&op.left, name);
    }
    if !op.kind.is_term() {
        if op_contains_ident(&op.left, name) {
            return true;
        }
        if has_right(op) && op_contains_ident(&op.right, name) {
            return true;
        }
    }
    false
}

fn dump_of(op: &P) -> String {
    let mut s = String::new();
    dump_op(op, &mut s, 0);
    s
}

fn compile_op(op: &P, scope: &CS, depth: usize, param: Option<&CS>, ext: &dyn Scope) -> CR<P> {
    let mut scope_ptr = scope.clone();
    let mut result: Option<P> = None;

    if op.kind == K::Ident {
        let mut def: Option<P> = None;
        let mut from_param = false;
        if let Some(p) = param {
            def = p.lookup(&op.name, ext);
            if def.is_some() {
                from_param = true;
            }
        }
        if def.is_none() {
            def = scope_ptr.lookup(&op.name, ext);
        }
        match def {
            Some(d) if d.kind != K::Plug => {
                if from_param || param.is_none() {
                    result = Some(copy_op(op, Some(d), None));
                } else {
                    result = Some(op.clone());
                }
            }
            _ => {
                if op.left.is_some() {
                    result = Some(copy_op(op, None, None));
                } else {
                    result = Some(op.clone());
                }
            }
        }
    } else if op.kind == K::Scope {
        let sub = new_tab();
        *op.scope.borrow_mut() = Some(sub.clone());
        scope_ptr = scope.with(sub);
    } else if op.kind.is_term() {
        result = Some(op.clone());
    } else if op.kind == K::Define {
        let l = op.left.clone().ok_or_else(|| ce("Syntax error"))?;
        let r = op.right.clone().ok_or_else(|| ce("Syntax error"))?;
        match l.kind {
            K::Ident => {
                let rhs = compile_op(&r, &scope_ptr, depth + 1, param, ext)?;
                let var = l.name.clone();
                if op_contains_ident(&Some(rhs.clone()), &var) {
                    scope_ptr.define(&var, mk(K::Plug, None, None));
                    result = Some(copy_op(op, Some(l.clone()), Some(rhs)));
                } else {
                    scope_ptr.define(&var, rhs);
                }
            }
            K::Call if l.left.as_ref().map_or(false, |x| x.kind == K::Ident) => {
                let lam = mk(K::Lambda, l.right.clone(), Some(r));
                let lam = compile_op(&lam, &scope_ptr, depth + 1, param, ext)?;
                let fname = l.left.as_ref().map(|x| x.name.clone()).unwrap_or_default();
                scope_ptr.define(&fname, lam);
            }
            _ => return Err(ce("Invalid function definition")),
        }
        if result.is_none() {
            result = Some(val_op(RV::V(Value::Void)));
        }
    } else if op.kind == K::Lambda {
        let params_tab = new_tab();
        let mut params = match param {
            Some(p) => p.with(params_tab.clone()),
            None => CS(vec![params_tab.clone()]),
        };
        let mut sym = op.left.clone();
        while let Some(s) = sym {
            let varname = if s.kind == K::Cons { s.left.clone() } else { Some(s.clone()) };
            match varname {
                Some(v) if v.kind == K::Ident => {
                    params_tab.borrow_mut().insert(v.name.clone(), mk(K::Plug, None, None));
                }
                Some(v) => {
                    return Err(ce(&format!("Invalid function or lambda parameter: {}", dump_of(&v))));
                }
                None => return Err(ce("Invalid function or lambda parameter: ")),
            }
            sym = if has_right(&s) { s.right.clone() } else { None };
        }
        let r = op.right.clone().ok_or_else(|| ce("Syntax error"))?;
        let rhs = compile_op(&r, &scope_ptr, depth + 1, Some(&params), ext)?;
        params.0.clear();
        if Rc::ptr_eq(&rhs, &r) {
            result = Some(op.clone());
        } else {
            result = Some(copy_op(op, op.left.clone(), Some(rhs)));
        }
    }

    if let Some(r) = result {
        return Ok(r);
    }

    let left = op.left.clone().ok_or_else(|| ce("Syntax error"))?;
    let lhs = compile_op(&left, &scope_ptr, depth + 1, param, ext)?;
    let rhs: Option<P> = if op.kind.is_binary() && has_right(op) {
        let r = op.right.clone().unwrap_or_else(|| left.clone());
        if op.kind == K::Lookup {
            Some(r)
        } else {
            Some(compile_op(&r, &scope_ptr, depth + 1, param, ext)?)
        }
    } else {
        None
    };
    let unchanged = Rc::ptr_eq(&lhs, &left) && (rhs.is_none() || same(rhs.as_ref().unwrap_or(&left), &op.right));
    if unchanged {
        return Ok(op.clone());
    }
    let inter = copy_op(op, Some(lhs.clone()), rhs.clone());
    if lhs.kind == K::Value && rhs.as_ref().map_or(true, |r| r.kind == K::Value) {
        let env = Env { frames: scope_ptr.0.iter().filter(|t| !is_global(t)).cloned().collect(), ext };
        let locus: RefCell<Option<P>> = RefCell::new(None);
        let v = calc(&inter, &env, &locus, depth + 1)?;
        return Ok(val_op(v));
    }
    Ok(inter)
}

// ---------------------------------------------------------------------------------------------
// calc
// ---------------------------------------------------------------------------------------------

type Locus = RefCell<Option<P>>;

fn lam_text(p: &P) -> String {
    let mut out = String::new();
    let mut cx = PCtx { find: None, start: 0, end: 0, relaxed: false };
    print_op(p, &mut out, &mut cx);
    out
}

fn rv_value(rv: RV) -> Value {
    match rv {
        RV::V(v) => v,
        RV::Lam(p) => Value::Str(format!("<#EXPR {}>", lam_text(&p))),
    }
}

fn rv_print(rv: &RV) -> String {
    match rv {
        RV::V(v) => v.print(-1, -1, false),
        RV::Lam(p) => format!("<#EXPR {}>", lam_text(p)),
    }
}

fn truthy(rv: &RV) -> CR<bool> {
    match rv {
        RV::V(v) => v.to_bool().map_err(from_res),
        RV::Lam(_) => Ok(true),
    }
}

enum Def {
    Op(P),
    Ext(String),
}

fn lookup_ident(op: &P, env: &Env, for_call: bool) -> Def {
    let mut def = op.left.clone();
    if def.as_ref().map_or(true, |d| d.kind == K::Plug) {
        def = env.lookup(&op.name);
    }
    if let Some(d) = def {
        if d.kind == K::Plug {
            return Def::Op(val_op(RV::V(Value::Void)));
        }
        return Def::Op(d);
    }
    if !for_call {
        if let Some(v) = env.ext.lookup(&op.name) {
            return Def::Op(val_op(RV::V(v)));
        }
    }
    // definitions made by expressions live in the session scope, behind its own names
    let g = GLOBAL.with(|g| g.borrow().get(&op.name).cloned());
    if let Some(g) = g {
        if !ext_knows(env.ext, &op.name) {
            return Def::Op(g);
        }
    }
    Def::Ext(op.name.clone())
}

fn calc(op: &P, env: &Env, locus: &Locus, depth: usize) -> CR<RV> {
    if depth > 1024 {
        return Err(ce("Expression evaluation depth limit exceeded"));
    }
    match calc_inner(op, env, locus, depth) {
        Ok(v) => Ok(v),
        Err(e) => {
            if locus.borrow().is_none() {
                *locus.borrow_mut() = Some(op.clone());
            }
            Err(e)
        }
    }
}

fn child(op: &Op, right: bool) -> CR<&P> {
    let c = if right { op.right.as_ref() } else { op.left.as_ref() };
    c.ok_or_else(|| ce("Syntax error"))
}

fn calc_val(op: &P, env: &Env, locus: &Locus, depth: usize) -> CR<Value> {
    Ok(rv_value(calc(op, env, locus, depth)?))
}

fn calc_inner(op: &P, env: &Env, locus: &Locus, depth: usize) -> CR<RV> {
    let d1 = depth + 1;
    match op.kind {
        K::Plug => Ok(RV::V(Value::Void)),
        K::Value => Ok(op.val.clone().unwrap_or(RV::V(Value::Void))),
        K::Define => {
            let l = child(op, false)?;
            if l.kind == K::Ident {
                let rhs = calc(child(op, true)?, env, locus, d1)?;
                env.define(&l.name, val_op(rhs));
            }
            Ok(RV::V(Value::Void))
        }
        K::Ident => match lookup_ident(op, env, false) {
            Def::Op(d) => calc(&d, env, locus, d1),
            Def::Ext(name) => {
                if let Some(v) = env.ext.lookup(&name) {
                    return Ok(RV::V(v));
                }
                match env.ext.call(&name, &[]) {
                    Some(Ok(v)) => Ok(RV::V(v)),
                    Some(Err(m)) => {
                        // the failing node is the function definition, which is not part of the printed tree
                        if locus.borrow().is_none() {
                            *locus.borrow_mut() = Some(mk(K::Plug, None, None));
                        }
                        // a bare name is not an O_CALL: no "While calling function" line
                        let mut ce = from_res(m);
                        let own = format!("While calling function '{} ", name);
                        ce.ctx.retain(|l| !l.starts_with(&own));
                        Err(ce)
                    }
                    None => {
                        if name == "date" {
                            return Ok(RV::V(Value::Date(crate::times::today())));
                        }
                        if let Some(v) = crate::opts::option_expr_value(&name) {
                            return Ok(RV::V(v));
                        }
                        Err(CE { msg: format!("Unknown identifier '{}'", name), ctx: vec![] })
                    }
                }
            }
        },
        K::Scope => {
            let l = child(op, false)?;
            let tab = op.scope.borrow().clone();
            match tab {
                Some(t) => calc(l, &env.with(t), locus, d1),
                None => calc(l, &env.with(new_tab()), locus, d1),
            }
        }
        K::Lookup => {
            // the left side is evaluated where only a scope is acceptable, and this engine has no
            // scope values: whatever it yields is the wrong kind
            let l = child(op, false)?;
            let v = calc_val(l, env, locus, d1)?;
            let expected = format!("Expected return of a scope, but received {}", v.label());
            match l.kind {
                K::Ident => {
                    let internal = l.left.is_some() || env.lookup(&l.name).is_some() || !ext_knows(env.ext, &l.name);
                    if !internal {
                        // the failing node is a function definition, which is not part of the printed tree
                        *locus.borrow_mut() = Some(mk(K::Plug, None, None));
                    } else {
                        *locus.borrow_mut() = Some(l.clone());
                    }
                    Err(ce(&expected))
                }
                K::Call => {
                    *locus.borrow_mut() = Some(l.clone());
                    Err(ce(&expected))
                }
                _ => Err(ce("Left operand does not evaluate to an object")),
            }
        }
        K::Call => calc_call(op, env, locus, depth),
        K::Lambda => Ok(RV::Lam(op.clone())),
        K::Match => {
            let m = calc_val(child(op, true)?, env, locus, d1)?;
            let pat = match m {
                Value::Mask(p) => p,
                _ => return Err(ce("std::get: wrong index for variant")),
            };
            let text = calc_val(child(op, false)?, env, locus, d1)?.to_str();
            let re = crate::regex::Regex::new(&pat, true).map_err(|m| ce(&m))?;
            Ok(RV::V(Value::Bool(re.is_match(&text))))
        }
        K::EMatch => {
            let m = calc_val(child(op, true)?, env, locus, d1)?;
            let pat = match m {
                Value::Mask(p) => p,
                _ => return Err(ce("std::get: wrong index for variant")),
            };
            let text = calc_val(child(op, false)?, env, locus, d1)?.to_str();
            Ok(RV::V(ematch(&pat, &text).map_err(|m| ce(&m))?))
        }
        K::Eq | K::Lt | K::Lte | K::Gt | K::Gte | K::Add | K::Sub | K::Mul | K::Div => {
            let r = calc_val(child(op, true)?, env, locus, d1)?;
            let l = calc_val(child(op, false)?, env, locus, d1)?;
            let v = match op.kind {
                K::Eq => Value::Bool(l.is_equal(&r).map_err(from_res)?),
                K::Lt => Value::Bool(l.compare(&r).map_err(from_res)? == std::cmp::Ordering::Less),
                K::Lte => Value::Bool(l.compare(&r).map_err(from_res)? != std::cmp::Ordering::Greater),
                K::Gt => Value::Bool(l.compare(&r).map_err(from_res)? == std::cmp::Ordering::Greater),
                K::Gte => Value::Bool(l.compare(&r).map_err(from_res)? != std::cmp::Ordering::Less),
                K::Add => l.add(&r).map_err(from_res)?,
                K::Sub => l.sub(&r).map_err(from_res)?,
                K::Mul => l.mul(&r).map_err(from_res)?,
                _ => l.div(&r).map_err(from_res)?,
            };
            Ok(RV::V(v))
        }
        K::Neg => {
            let v = calc_val(child(op, false)?, env, locus, d1)?;
            Ok(RV::V(v.neg().map_err(from_res)?))
        }
        K::Not => {
            let v = calc_val(child(op, false)?, env, locus, d1)?;
            Ok(RV::V(v.not().map_err(from_res)?))
        }
        K::And => {
            let l = calc(child(op, false)?, env, locus, d1)?;
            if truthy(&l)? {
                calc(child(op, true)?, env, locus, d1)
            } else {
                Ok(RV::V(Value::Bool(false)))
            }
        }
        K::Or => {
            let l = calc(child(op, false)?, env, locus, d1)?;
            if truthy(&l)? {
                Ok(l)
            } else {
                calc(child(op, true)?, env, locus, d1)
            }
        }
        K::Query => {
            let r = child(op, true)?;
            let c = calc(child(op, false)?, env, locus, d1)?;
            if truthy(&c)? {
                calc(child(r, false)?, env, locus, d1)
            } else {
                calc(child(r, true)?, env, locus, d1)
            }
        }
        K::Colon => Err(ce("Unexpected expr node ''")),
        K::Cons => {
            let first = calc(child(op, false)?, env, locus, d1)?;
            if !has_right(op) {
                return Ok(first);
            }
            let mut items = vec![rv_value(first)];
            let mut next = op.right.clone();
            while let Some(n) = next {
                let value_op;
                if n.kind == K::Cons {
                    value_op = n.left.clone();
                    next = if has_right(&n) { n.right.clone() } else { None };
                } else {
                    value_op = Some(n.clone());
                    next = None;
                }
                let vo = value_op.ok_or_else(|| ce("Syntax error"))?;
                items.push(calc_val(&vo, env, locus, d1)?);
            }
            Ok(RV::V(Value::Seq(items)))
        }
        K::Seq => {
            let mut result = calc(child(op, false)?, env, locus, d1)?;
            if has_right(op) {
                let mut next = op.right.clone();
                while let Some(n) = next {
                    let value_op;
                    if n.kind == K::Seq {
                        value_op = n.left.clone();
                        next = n.right.clone();
                    } else {
                        value_op = Some(n.clone());
                        next = None;
                    }
                    let vo = value_op.ok_or_else(|| ce("Syntax error"))?;
                    result = calc(&vo, env, locus, d1)?;
                }
            }
            Ok(result)
        }
    }
}

// ---- a small capturing matcher, used only by `==~` (the shared engine only answers yes/no) ----

#[derive(Clone, Debug)]
enum RN {
    Char(char),
    Any,
    Class(Vec<(char, char)>, bool),
    Start,
    End,
    WordB(bool),
    Group(Option<usize>, Vec<Vec<RItem>>),
}

#[derive(Clone, Debug)]
struct RItem {
    n: RN,
    min: usize,
    max: usize,
    greedy: bool,
}

struct RParser<'a> {
    c: &'a [char],
    i: usize,
    groups: usize,
}

fn class_escape(c: char) -> Option<(Vec<(char, char)>, bool)> {
    match c {
        'd' => Some((vec![('0', '9')], false)),
        'D' => Some((vec![('0', '9')], true)),
        'w' => Some((vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], false)),
        'W' => Some((vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], true)),
        's' => Some((vec![(' ', ' '), ('\t', '\r')], false)),
        'S' => Some((vec![(' ', ' '), ('\t', '\r')], true)),
        _ => None,
    }
}

fn simple_escape(c: char) -> char {
    match c {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'f' => '\x0c',
        'v' => '\x0b',
        other => other,
    }
}

impl<'a> RParser<'a> {
    fn alt(&mut self) -> Option<Vec<Vec<RItem>>> {
        let mut alts = vec![self.seq()?];
        while self.i < self.c.len() && self.c[self.i] == '|' {
            self.i += 1;
            alts.push(self.seq()?);
        }
        Some(alts)
    }
    fn seq(&mut self) -> Option<Vec<RItem>> {
        let mut v = vec![];
        while self.i < self.c.len() && self.c[self.i] != '|' && self.c[self.i] != ')' {
            let n = self.atom()?;
            let (mut min, mut max, mut greedy) = (1usize, 1usize, true);
            if self.i < self.c.len() {
                let q = self.c[self.i];
                let mut quant = true;
                match q {
                    '*' => {
                        min = 0;
                        max = usize::MAX;
                    }
                    '+' => {
                        min = 1;
                        max = usize::MAX;
                    }
                    '?' => {
                        min = 0;
                        max = 1;
                    }
                    '{' => {
                        let mut j = self.i + 1;
                        let mut a = String::new();
                        while j < self.c.len() && self.c[j].is_ascii_digit() {
                            a.push(self.c[j]);
                            j += 1;
                        }
                        let mut b: Option<String> = None;
                        if j < self.c.len() && self.c[j] == ',' {
                            j += 1;
                            let mut s = String::new();
                            while j < self.c.len() && self.c[j].is_ascii_digit() {
                                s.push(self.c[j]);
                                j += 1;
                            }
                            b = Some(s);
                        }
                        if !a.is_empty() && j < self.c.len() && self.c[j] == '}' {
                            min = a.parse().ok()?;
                            max = match &b {
                                None => min,
                                Some(s) if s.is_empty() => usize::MAX,
                                Some(s) => s.parse().ok()?,
                            };
                            self.i = j;
                        } else {
                            quant = false;
                        }
                    }
                    _ => quant = false,
                }
                if quant {
                    self.i += 1;
                    if self.i < self.c.len() && self.c[self.i] == '?' {
                        greedy = false;
                        self.i += 1;
                    } else if self.i < self.c.len() && self.c[self.i] == '+' {
                        return None;
                    }
                }
            }
            v.push(RItem { n, min, max, greedy });
        }
        Some(v)
    }
    fn atom(&mut self) -> Option<RN> {
        let c = self.c[self.i];
        self.i += 1;
        match c {
            '(' => {
                let mut idx = None;
                if self.i < self.c.len() && self.c[self.i] == '?' {
                    if self.i + 1 < self.c.len() && self.c[self.i + 1] == ':' {
                        self.i += 2;
                    } else {
                        return None;
                    }
                } else {
                    self.groups += 1;
                    idx = Some(self.groups);
                }
                let alts = self.alt()?;
                if self.i >= self.c.len() || self.c[self.i] != ')' {
                    return None;
                }
                self.i += 1;
                Some(RN::Group(idx, alts))
            }
            '[' => {
                let mut neg = false;
                if self.i < self.c.len() && self.c[self.i] == '^' {
                    neg = true;
                    self.i += 1;
                }
                let mut ranges: Vec<(char, char)> = vec![];
                let mut first = true;
                loop {
                    if self.i >= self.c.len() {
                        return None;
                    }
                    let ch = self.c[self.i];
                    if ch == ']' && !first {
                        self.i += 1;
                        break;
                    }
                    first = false;
                    if ch == '[' && self.i + 1 < self.c.len() && matches!(self.c[self.i + 1], ':' | '.' | '=') {
                        return None;
                    }
                    let lo;
                    if ch == '\\' {
                        self.i += 1;
                        if self.i >= self.c.len() {
                            return None;
                        }
                        let e = self.c[self.i];
                        if let Some((r, n)) = class_escape(e) {
                            if n {
                                return None;
                            }
                            ranges.extend(r);
                            self.i += 1;
                            continue;
                        }
                        lo = simple_escape(e);
                    } else {
                        lo = ch;
                    }
                    self.i += 1;
                    if self.i + 1 < self.c.len() && self.c[self.i] == '-' && self.c[self.i + 1] != ']' {
                        let mut hi = self.c[self.i + 1];
                        self.i += 2;
                        if hi == '\\' {
                            if self.i >= self.c.len() {
                                return None;
                            }
                            hi = simple_escape(self.c[self.i]);
                            self.i += 1;
                        }
                        ranges.push((lo, hi));
                    } else {
                        ranges.push((lo, lo));
                    }
                }
                Some(RN::Class(ranges, neg))
            }
            '.' => Some(RN::Any),
            '^' => Some(RN::Start),
            '$' => Some(RN::End),
            '*' | '+' | '?' => None,
            '\\' => {
                if self.i >= self.c.len() {
                    return None;
                }
                let e = self.c[self.i];
                self.i += 1;
                if let Some((r, n)) = class_escape(e) {
                    return Some(RN::Class(r, n));
                }
                match e {
                    'b' => Some(RN::WordB(true)),
                    'B' => Some(RN::WordB(false)),
                    '1'..='9' | 'A' | 'Z' | 'z' | 'G' | 'x' | 'u' | 'p' | 'P' | 'k' | 'Q' | 'E' => None,
                    other => Some(RN::Char(simple_escape(other))),
                }
            }
            other => Some(RN::Char(other)),
        }
    }
}

type Caps = Vec<Option<(usize, usize)>>;

struct Matcher<'a> {
    text: &'a [char],
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn same_char(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

impl<'a> Matcher<'a> {
    fn alt(&self, alts: &[Vec<RItem>], pos: usize, caps: &mut Caps, k: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        for a in alts {
            if self.seq(a, pos, caps, k) {
                return true;
            }
        }
        false
    }
    fn seq(&self, items: &[RItem], pos: usize, caps: &mut Caps, k: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        match items.split_first() {
            None => k(pos, caps),
            Some((it, rest)) => self.rep(it, 0, pos, caps, &mut |p, c| self.seq(rest, p, c, k)),
        }
    }
    fn rep(&self, it: &RItem, count: usize, pos: usize, caps: &mut Caps, k: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        if it.greedy {
            if count < it.max && self.atom(&it.n, pos, caps, &mut |p, c| (p != pos || count < it.min) && self.rep(it, count + 1, p, c, k)) {
                return true;
            }
            count >= it.min && k(pos, caps)
        } else {
            if count >= it.min && k(pos, caps) {
                return true;
            }
            count < it.max && self.atom(&it.n, pos, caps, &mut |p, c| (p != pos || count < it.min) && self.rep(it, count + 1, p, c, k))
        }
    }
    fn atom(&self, n: &RN, pos: usize, caps: &mut Caps, k: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        let t = self.text;
        match n {
            RN::Char(c) => pos < t.len() && same_char(t[pos], *c) && k(pos + 1, caps),
            RN::Any => pos < t.len() && k(pos + 1, caps),
            RN::Class(r, neg) => {
                if pos >= t.len() {
                    return false;
                }
                let ch = t[pos];
                let lower: Vec<char> = ch.to_lowercase().collect();
                let upper: Vec<char> = ch.to_uppercase().collect();
                let hit = r.iter().any(|(a, b)| {
                    (*a <= ch && ch <= *b) || lower.iter().any(|x| *a <= *x && *x <= *b) || upper.iter().any(|x| *a <= *x && *x <= *b)
                });
                hit != *neg && k(pos + 1, caps)
            }
            RN::Start => (pos == 0 || t[pos - 1] == '\n') && k(pos, caps),
            RN::End => (pos == t.len() || t[pos] == '\n') && k(pos, caps),
            RN::WordB(want) => {
                let before = pos > 0 && is_word(t[pos - 1]);
                let after = pos < t.len() && is_word(t[pos]);
                ((before != after) == *want) && k(pos, caps)
            }
            RN::Group(idx, alts) => {
                let idx = *idx;
                let saved = idx.and_then(|i| caps[i]);
                let ok = self.alt(alts, pos, caps, &mut |p, c| {
                    let old = idx.and_then(|i| c[i]);
                    if let Some(i) = idx {
                        c[i] = Some((pos, p));
                    }
                    if k(p, c) {
                        true
                    } else {
                        if let Some(i) = idx {
                            c[i] = old;
                        }
                        false
                    }
                });
                if !ok {
                    if let Some(i) = idx {
                        caps[i] = saved;
                    }
                }
                ok
            }
        }
    }
}

/// Whole match and capture groups of the leftmost match, or None when there is none (or the
/// pattern uses syntax this small matcher does not know: then the caller falls back).
fn capture_match(pat: &str, text: &str) -> Option<Option<Vec<String>>> {
    let pc: Vec<char> = pat.chars().collect();
    let mut p = RParser { c: &pc, i: 0, groups: 0 };
    let alts = p.alt()?;
    if p.i != pc.len() {
        return None;
    }
    let tc: Vec<char> = text.chars().collect();
    let m = Matcher { text: &tc };
    for start in 0..=tc.len() {
        let mut caps: Caps = vec![None; p.groups + 1];
        let mut end = 0usize;
        if m.alt(&alts, start, &mut caps, &mut |e, _c| {
            end = e;
            true
        }) {
            let mut out = vec![tc[start..end].iter().collect::<String>()];
            for g in 1..=p.groups {
                out.push(match caps[g] {
                    Some((a, b)) => tc[a..b].iter().collect(),
                    None => String::new(),
                });
            }
            return Some(Some(out));
        }
    }
    Some(None)
}

/// `expr ==~ /re/`: the whole match, or the whole match followed by each capture group.
fn ematch(pat: &str, text: &str) -> Result<Value, String> {
    let re = crate::regex::Regex::new(pat, true)?;
    if let Some(r) = capture_match(pat, text) {
        return Ok(match r {
            None => Value::Bool(false),
            Some(v) if v.len() == 1 => Value::Str(v[0].clone()),
            Some(v) => Value::Seq(v.into_iter().map(Value::Str).collect()),
        });
    }
    if !re.is_match(text) {
        return Ok(Value::Bool(false));
    }
    // find the leftmost match, preferring the longest, by trying anchored sub-matches
    let anchored = crate::regex::Regex::new(&format!("^(?:{})$", pat), true)?;
    let idx: Vec<usize> = text.char_indices().map(|(i, _)| i).chain(std::iter::once(text.len())).collect();
    for &s in &idx {
        for &e in idx.iter().rev() {
            if e < s {
                continue;
            }
            if anchored.is_match(&text[s..e]) {
                return Ok(Value::Str(text[s..e].to_string()));
            }
        }
    }
    Ok(Value::Str(String::new()))
}

struct Args {
    ops: Vec<P>,
    vals: Vec<Option<RV>>,
}

impl Args {
    fn len(&self) -> usize {
        self.ops.len()
    }
    fn resolve(&mut self, i: usize, env: &Env, locus: &Locus, depth: usize) -> CR<RV> {
        if i >= self.ops.len() {
            return Err(ce("Too few arguments to function"));
        }
        if self.vals[i].is_none() {
            let v = calc(&self.ops[i], env, locus, depth)?;
            self.vals[i] = Some(v);
        }
        Ok(self.vals[i].clone().unwrap_or(RV::V(Value::Void)))
    }
    fn text(&self) -> String {
        let items: Vec<String> = self
            .ops
            .iter()
            .zip(self.vals.iter())
            .map(|(o, v)| match v {
                Some(rv) => rv_print(rv),
                None => format!("<#EXPR {}>", lam_text(o)),
            })
            .collect();
        match items.len() {
            0 => String::new(),
            1 => items[0].clone(),
            _ => format!("({})", items.join(", ")),
        }
    }
}

fn split_cons(op: &P) -> Vec<P> {
    let mut out = vec![];
    if op.kind == K::Cons {
        if let Some(l) = &op.left {
            out.push(l.clone());
        }
        let mut next = op.right.clone();
        while let Some(n) = next {
            let value_op;
            if n.kind == K::Cons {
                value_op = n.left.clone();
                next = if has_right(&n) { n.right.clone() } else { None };
            } else {
                value_op = Some(n.clone());
                next = None;
            }
            if let Some(v) = value_op {
                out.push(v);
            }
        }
    } else {
        out.push(op.clone());
    }
    out
}

fn find_definition(op: &P, env: &Env, locus: &Locus, depth: usize, rec: usize) -> CR<Def> {
    if op.kind == K::Lambda {
        return Ok(Def::Op(op.clone()));
    }
    if rec > 256 {
        return Err(ce("Function recursion_depth too deep (> 256)"));
    }
    if op.kind == K::Ident {
        return match lookup_ident(op, env, true) {
            Def::Ext(n) => Ok(Def::Ext(n)),
            Def::Op(d) => find_definition(&d, env, locus, depth, rec + 1),
        };
    }
    if op.kind == K::Value {
        return match &op.val {
            Some(RV::Lam(p)) => find_definition(p, env, locus, depth, rec + 1),
            Some(RV::V(v)) => Err(CE { msg: format!("Cannot call {} as a function", v.label()), ctx: vec![] }),
            None => Err(ce("Cannot call an uninitialized value as a function")),
        };
    }
    let v = calc(op, env, locus, depth + 1)?;
    find_definition(&val_op(v), env, locus, depth + 1, rec + 1)
}

fn calc_call(op: &P, env: &Env, locus: &Locus, depth: usize) -> CR<RV> {
    let func = child(op, false)?.clone();
    let name = if func.kind == K::Ident { func.name.clone() } else { "<value expr>".to_string() };
    let def = find_definition(&func, env, locus, depth, 0)?;
    let ops: Vec<P> = if has_right(op) { split_cons(op.right.as_ref().unwrap_or(&func)) } else { vec![] };
    let n = ops.len();
    let mut args = Args { ops, vals: vec![None; n] };
    let d1 = depth + 1;

    let r: CR<RV> = match def {
        Def::Op(lam) => call_lambda(&lam, env, &mut args, locus, d1),
        Def::Ext(ename) => {
            // The original evaluates arguments lazily, when the function asks for them. Emulate that:
            // stop at the first failing argument and let the function decide whether it needed it.
            let mut vals = vec![];
            let mut err: Option<CE> = None;
            let saved = locus.borrow().clone();
            for i in 0..n {
                match args.resolve(i, env, locus, d1) {
                    Ok(v) => vals.push(rv_value(v)),
                    Err(e) => {
                        err = Some(e);
                        break;
                    }
                }
            }
            match env.ext.call(&ename, &vals) {
                None => {
                    // an unknown callee is reported before any argument is looked at
                    *locus.borrow_mut() = Some(op.clone());
                    if let Some(v) = env.ext.lookup(&ename) {
                        return Err(CE { msg: format!("Cannot call {} as a function", v.label()), ctx: vec![] });
                    }
                    return Err(CE { msg: format!("Unknown identifier '{}'", ename), ctx: vec![] });
                }
                Some(Ok(v)) => {
                    if err.is_some() {
                        *locus.borrow_mut() = saved;
                    }
                    Ok(RV::V(v))
                }
                Some(Err(m)) => match err {
                    Some(e) if split_msg(m.clone()).1.starts_with("Too few arguments to function") => Err(e),
                    _ => Err(from_res(m)),
                },
            }
        }
    };
    match r {
        Ok(v) => Ok(v),
        Err(mut e) => {
            // the function library already added its own line (it knows which arguments it touched)
            let own = format!("While calling function '{} ", name);
            if !e.ctx.last().map_or(false, |l| l.starts_with(&own)) {
                e.ctx.push(format!("While calling function '{} {}':", name, args.text()));
            }
            Err(e)
        }
    }
}

fn call_lambda(func: &P, env: &Env, args: &mut Args, locus: &Locus, depth: usize) -> CR<RV> {
    let count = args.len();
    let mut index = 0usize;
    let args_tab = new_tab();
    let mut sym = func.left.clone();
    while let Some(s) = sym {
        let varname = if s.kind == K::Cons { s.left.clone() } else { Some(s.clone()) };
        match varname {
            Some(v) if v.kind == K::Ident => {
                if index == count {
                    args_tab.borrow_mut().insert(v.name.clone(), val_op(RV::V(Value::Void)));
                } else {
                    let a = args.resolve(index, env, locus, depth)?;
                    index += 1;
                    args_tab.borrow_mut().insert(v.name.clone(), val_op(a));
                }
            }
            _ => return Err(ce("Invalid function definition")),
        }
        sym = if has_right(&s) { s.right.clone() } else { None };
    }
    if index < count {
        return Err(ce(&format!("Too few arguments in function call (saw {}, wanted {})", count, index)));
    }
    let right = child(func, true)?;
    if right.kind == K::Scope {
        let sub = right.scope.borrow().clone().unwrap_or_else(new_tab);
        let bound = env.with(sub).with(args_tab);
        calc(child(right, false)?, &bound, locus, depth)
    } else {
        let bound = env.with(args_tab);
        calc(right, &bound, locus, depth)
    }
}

// ---------------------------------------------------------------------------------------------
// printing
// ---------------------------------------------------------------------------------------------

struct PCtx {
    find: Option<usize>,
    start: i64,
    end: i64,
    relaxed: bool,
}

fn print_cons(op: &P, out: &mut String, cx: &mut PCtx) -> bool {
    let mut found = false;
    if let Some(l) = &op.left {
        if print_op(l, out, cx) {
            found = true;
        }
    }
    if has_right(op) {
        out.push_str(", ");
        if let Some(r) = &op.right {
            if r.kind == K::Cons {
                found = print_cons(r, out, cx);
            } else if print_op(r, out, cx) {
                found = true;
            }
        }
    }
    found
}

fn print_seq(op: &P, out: &mut String, cx: &mut PCtx) -> bool {
    let mut found = false;
    if let Some(l) = &op.left {
        if print_op(l, out, cx) {
            found = true;
        }
    }
    if has_right(op) {
        out.push_str("; ");
        if let Some(r) = &op.right {
            if r.kind == K::Seq {
                found = print_seq(r, out, cx);
            } else if print_op(r, out, cx) {
                found = true;
            }
        }
    }
    found
}

fn print_op(op: &P, out: &mut String, cx: &mut PCtx) -> bool {
    let mut found = false;
    if cx.find == Some(op.id) {
        cx.start = out.len() as i64 - 1;
        found = true;
    }
    let paren = !op.kind.is_term() && op.kind != K::Call && op.kind != K::Define;
    if paren {
        out.push('(');
    }
    let bin = |sym: &str, out: &mut String, cx: &mut PCtx, found: &mut bool| {
        if let Some(l) = &op.left {
            if print_op(l, out, cx) {
                *found = true;
            }
        }
        out.push_str(sym);
        if has_right(op) {
            if let Some(r) = &op.right {
                if print_op(r, out, cx) {
                    *found = true;
                }
            }
        }
    };
    match op.kind {
        K::Value => match &op.val {
            Some(RV::V(v)) => out.push_str(&v.dump(cx.relaxed)),
            Some(RV::Lam(p)) => {
                out.push_str("<#EXPR ");
                out.push_str(&lam_text(p));
                out.push('>');
            }
            None => {}
        },
        K::Ident => out.push_str(&op.name),
        K::Scope => {
            if let Some(l) = &op.left {
                if print_op(l, out, cx) {
                    found = true;
                }
            }
        }
        K::Not | K::Neg => {
            out.push_str(if op.kind == K::Not { "! " } else { "- " });
            if let Some(l) = &op.left {
                if print_op(l, out, cx) {
                    found = true;
                }
            }
        }
        K::Add => bin(" + ", out, cx, &mut found),
        K::Sub => bin(" - ", out, cx, &mut found),
        K::Mul => bin(" * ", out, cx, &mut found),
        K::Div => bin(" / ", out, cx, &mut found),
        K::Eq => bin(" == ", out, cx, &mut found),
        K::Lt => bin(" < ", out, cx, &mut found),
        K::Lte => bin(" <= ", out, cx, &mut found),
        K::Gt => bin(" > ", out, cx, &mut found),
        K::Gte => bin(" >= ", out, cx, &mut found),
        K::And => bin(" & ", out, cx, &mut found),
        K::Or => bin(" | ", out, cx, &mut found),
        K::Query => bin(" ? ", out, cx, &mut found),
        K::Colon => bin(" : ", out, cx, &mut found),
        K::Cons => found = print_cons(op, out, cx),
        K::Seq => found = print_seq(op, out, cx),
        K::Define => bin(" = ", out, cx, &mut found),
        K::Lookup => bin(".", out, cx, &mut found),
        K::Lambda => bin(" -> ", out, cx, &mut found),
        K::Call => {
            if let Some(l) = &op.left {
                if print_op(l, out, cx) {
                    found = true;
                }
            }
            if has_right(op) {
                if let Some(r) = &op.right {
                    if r.kind == K::Cons {
                        if print_op(r, out, cx) {
                            found = true;
                        }
                    } else {
                        out.push('(');
                        if print_op(r, out, cx) {
                            found = true;
                        }
                        out.push(')');
                    }
                }
            } else {
                out.push_str("()");
            }
        }
        K::Match => bin(" =~ ", out, cx, &mut found),
        K::EMatch => bin(" ==~ ", out, cx, &mut found),
        K::Plug => {}
    }
    if paren {
        out.push(')');
    }
    if cx.find == Some(op.id) {
        cx.end = out.len() as i64 - 1;
    }
    found
}

fn op_context(op: &P, locus: Option<&P>) -> String {
    let mut out = String::from("  ");
    let mut cx = PCtx { find: locus.map(|l| l.id), start: 0, end: 0, relaxed: true };
    if print_op(op, &mut out, &mut cx) {
        out.push('\n');
        let mut i = 0i64;
        while i <= cx.end {
            out.push(if i > cx.start { '^' } else { ' ' });
            i += 1;
        }
    }
    out
}

fn fake_addr(op: &Op) -> String {
    format!("{:#x}", 0x5555_5561_5000usize + op.id * 0x50)
}

fn dump_op(op: &P, out: &mut String, depth: usize) {
    out.push_str(&format!("{:<18}", fake_addr(op)));
    for _ in 0..depth {
        out.push(' ');
    }
    match op.kind {
        K::Plug => out.push_str("PLUG"),
        K::Value => {
            out.push_str("VALUE: ");
            match &op.val {
                Some(RV::V(v)) => out.push_str(&v.dump(true)),
                Some(RV::Lam(p)) => out.push_str(&format!("<#EXPR {}>", lam_text(p))),
                None => {}
            }
        }
        K::Ident => out.push_str(&format!("IDENT: {}", op.name)),
        K::Scope => {
            out.push_str("SCOPE: ");
            match &*op.scope.borrow() {
                None => out.push_str("null"),
                Some(t) => out.push_str(&format!("{:#x}", 0x5555_5561_8000usize + (Rc::as_ptr(t) as usize & 0xfff0))),
            }
        }
        K::Define => out.push_str("O_DEFINE"),
        K::Lookup => out.push_str("O_LOOKUP"),
        K::Lambda => out.push_str("O_LAMBDA"),
        K::Call => out.push_str("O_CALL"),
        K::Match => out.push_str("O_MATCH"),
        K::EMatch => out.push_str("O_EMATCH"),
        K::Not => out.push_str("O_NOT"),
        K::Neg => out.push_str("O_NEG"),
        K::Add => out.push_str("O_ADD"),
        K::Sub => out.push_str("O_SUB"),
        K::Mul => out.push_str("O_MUL"),
        K::Div => out.push_str("O_DIV"),
        K::Eq => out.push_str("O_EQ"),
        K::Lt => out.push_str("O_LT"),
        K::Lte => out.push_str("O_LTE"),
        K::Gt => out.push_str("O_GT"),
        K::Gte => out.push_str("O_GTE"),
        K::And => out.push_str("O_AND"),
        K::Or => out.push_str("O_OR"),
        K::Query => out.push_str("O_QUERY"),
        K::Colon => out.push_str("O_COLON"),
        K::Cons => out.push_str("O_CONS"),
        K::Seq => out.push_str("O_SEQ"),
    }
    out.push_str(&format!(" ({})\n", Rc::strong_count(op).saturating_sub(1).max(1)));
    if !op.kind.is_term() || op.kind == K::Scope || op.kind == K::Ident {
        if let Some(l) = &op.left {
            dump_op(l, out, depth + 1);
            if op.kind.is_binary() && has_right(op) {
                if let Some(r) = &op.right {
                    dump_op(r, out, depth + 1);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// evaluation entry points
// ---------------------------------------------------------------------------------------------

fn ctx_text(lines: &[String]) -> String {
    let mut s = String::new();
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}

fn compiled_root(n: &Node, scope: &dyn Scope) -> Result<Option<P>, ExprError> {
    let root = match &n.root {
        Some(r) => r.clone(),
        None => return Ok(None),
    };
    if let Some(c) = n.compiled.borrow().as_ref() {
        return Ok(Some(c.clone()));
    }
    match compile_op(&root, &global_cs(), 0, None, scope) {
        Ok(c) => {
            *n.compiled.borrow_mut() = Some(c.clone());
            Ok(Some(c))
        }
        Err(e) => Err(ExprError { msg: e.msg, context: ctx_text(&e.ctx) }),
    }
}

pub fn evaluate(n: &Node, scope: &dyn Scope) -> Result<Value, ExprError> {
    let root = match compiled_root(n, scope)? {
        Some(r) => r,
        None => return Ok(Value::Void),
    };
    let env = Env { frames: vec![n.acc.clone()], ext: scope };
    let locus: Locus = RefCell::new(None);
    match calc(&root, &env, &locus, 0) {
        Ok(v) => Ok(rv_value(v)),
        Err(e) => {
            let mut lines: Vec<String> = vec!["While evaluating value expression:".to_string()];
            let l = locus.borrow().clone();
            lines.push(op_context(&root, l.as_ref()));
            if SHOW_INFO.load(AtomicOrdering::Relaxed) {
                lines.push("The value expression tree was:".to_string());
                let dump = dump_of(&root);
                let mut tree = Vec::new();
                for line in dump.split('\n') {
                    if !line.is_empty() {
                        tree.push(format!("  {}", line));
                    }
                }
                lines.push(tree.join("\n"));
            }
            lines.extend(e.ctx);
            Err(ExprError { msg: e.msg, context: ctx_text(&lines) })
        }
    }
}

/// `Text as parsed` of the `parse` command: the expression printed without the relaxed value form.
pub fn print_text(n: &Node) -> String {
    match &n.root {
        Some(r) => {
            let mut out = String::new();
            let mut cx = PCtx { find: None, start: 0, end: 0, relaxed: false };
            print_op(r, &mut out, &mut cx);
            out
        }
        None => String::new(),
    }
}

/// `Expression tree` of the `parse` command (node addresses are made up).
pub fn dump_tree(n: &Node) -> String {
    match &n.root {
        Some(r) => dump_of(r),
        None => String::new(),
    }
}

/// `Compiled tree` of the `parse` command.
pub fn dump_compiled(n: &Node, scope: &dyn Scope) -> Result<String, ExprError> {
    Ok(match compiled_root(n, scope)? {
        Some(r) => dump_of(&r),
        None => String::new(),
    })
}
