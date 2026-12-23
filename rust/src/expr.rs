// Value expression language: tokenizer, parser, evaluator.
use crate::amount::*;
use crate::times::*;
use crate::value::*;

#[derive(Clone, Debug)]
pub enum Kind {
    Lit(Value),
    Ident(String),
    Un(&'static str, Box<Node>),
    Bin(&'static str, Box<Node>, Box<Node>),
    Call(Box<Node>, Vec<Node>),
    Cond(Box<Node>, Box<Node>, Box<Node>),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    pub text: String, // source text for terminals
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Lit(Value2),
    Ident(String),
    Op(&'static str),
    Eof,
}

// Value is not PartialEq; wrap as string for token comparisons.
#[derive(Clone, Debug)]
struct Value2(Value, String);
impl PartialEq for Value2 {
    fn eq(&self, o: &Value2) -> bool {
        self.1 == o.1
    }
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

struct Parser<'a> {
    src: &'a str,
    b: &'a [u8],
    pos: usize,
    tok: Tok,
    tstart: usize,
    tend: usize,
    prev_end: usize,
}

fn line_context(line: &str, pos: usize, end_pos: usize) -> String {
    let mut s = format!("  {}\n", line);
    if pos != 0 {
        s.push_str("  ");
        let n = pos;
        for _ in 0..n {
            s.push(' ');
        }
        if end_pos == 0 {
            s.push('^');
        } else {
            for _ in pos..end_pos {
                s.push('^');
            }
        }
    }
    s.push('\n');
    s
}

impl<'a> Parser<'a> {
    fn err_at<T>(&self, msg: String) -> Result<T, ExprError> {
        let end = self.tend;
        let pos = self.tstart;
        let mut ctx = String::from("While parsing value expression:\n");
        let p = if matches!(self.tok, Tok::Eof) { 0 } else { pos };
        ctx.push_str(&line_context(self.src, p, end));
        Err(ExprError { msg, context: ctx })
    }
    fn next(&mut self) -> Result<(), ExprError> {
        self.prev_end = self.tend;
        let b = self.b;
        while self.pos < b.len() && (b[self.pos] as char).is_whitespace() {
            self.pos += 1;
        }
        self.tstart = self.pos;
        if self.pos >= b.len() {
            self.tok = Tok::Eof;
            self.tend = self.pos;
            return Ok(());
        }
        let c = b[self.pos];
        let rest = &self.src[self.pos..];
        // multi-char operators
        for op in ["==~", "!~", "=~", "<=", ">=", "==", "!=", "->", "&&", "||"] {
            if rest.starts_with(op) {
                self.pos += op.len();
                self.tend = self.pos;
                self.tok = Tok::Op(op_static(op));
                return Ok(());
            }
        }
        if c == b'[' {
            if let Some(e) = rest.find(']') {
                let inner = &rest[1..e];
                let d = parse_datetime(inner).map(Value::DateTime).or_else(|_| parse_date(inner).map(Value::Date));
                match d {
                    Ok(v) => {
                        self.pos += e + 1;
                        self.tend = self.pos;
                        let canon = match &v {
                            Value::Date(d) => format!("[{}]", format_date_written(*d)),
                            Value::DateTime(d) => format!("[{}]", format_datetime_written(*d)),
                            _ => rest[..e + 1].to_string(),
                        };
                        self.tok = Tok::Lit(Value2(v, canon));
                        return Ok(());
                    }
                    Err(m) => {
                        self.tend = self.pos + e + 1;
                        return self.err_at(m);
                    }
                }
            }
        }
        if c == b'"' || c == b'\'' {
            let q = c;
            let mut i = self.pos + 1;
            let mut s = Vec::new();
            while i < b.len() && b[i] != q {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                }
                s.push(b[i]);
                i += 1;
            }
            if i >= b.len() {
                self.tend = self.pos;
                self.tok = Tok::Eof;
                return self.err_at(format!("Expected '{}' at end of string", q as char));
            }
            self.pos = i + 1;
            self.tend = self.pos;
            let st = String::from_utf8_lossy(&s).to_string();
            self.tok = Tok::Lit(Value2(Value::Str(st.clone()), format!("\"{}\"", st)));
            return Ok(());
        }
        let single: Option<&'static str> = match c {
            b'+' => Some("+"),
            b'-' => Some("-"),
            b'*' => Some("*"),
            b'/' => Some("/"),
            b'(' => Some("("),
            b')' => Some(")"),
            b',' => Some(","),
            b'?' => Some("?"),
            b':' => Some(":"),
            b'<' => Some("<"),
            b'>' => Some(">"),
            b'!' => Some("!"),
            b'=' => Some("="),
            b'&' => Some("&"),
            b'|' => Some("|"),
            b';' => Some(";"),
            b'.' if !(self.pos + 1 < b.len() && b[self.pos + 1].is_ascii_digit()) => Some("."),
            _ => None,
        };
        let is_alpha = (c as char).is_ascii_alphabetic() || c == b'_' || c >= 0x80;
        if !(single.is_some() && !(c == b'-' && false)) || is_alpha {
            // try amount
            if let Ok((amt, used)) = Amount::parse_bytes(&b[self.pos..], PARSE_SOFT_FAIL) {
                if used > 0 {
                    let txt = self.src[self.pos..self.pos + used].to_string();
                    self.pos += used;
                    self.tend = self.pos;
                    self.tok = Tok::Lit(Value2(Value::Amount(amt), txt));
                    return Ok(());
                }
            }
        }
        if let Some(op) = single {
            self.pos += 1;
            self.tend = self.pos;
            self.tok = Tok::Op(op);
            return Ok(());
        }
        if is_alpha {
            let mut i = self.pos;
            while i < b.len() && ((b[i] as char).is_ascii_alphabetic() || b[i] == b'_') {
                i += 1;
            }
            let id = self.src[self.pos..i].to_string();
            self.pos = i;
            self.tend = i;
            self.tok = Tok::Ident(id);
            return Ok(());
        }
        // invalid char
        let ch = self.src[self.pos..].chars().next().unwrap();
        self.pos += ch.len_utf8();
        self.tend = self.pos;
        self.err_at(format!("Invalid char '{}'", ch))
    }

    fn is_op(&self, o: &str) -> bool {
        matches!(&self.tok, Tok::Op(x) if *x == o)
    }
    fn is_ident(&self, o: &str) -> bool {
        matches!(&self.tok, Tok::Ident(x) if x == o)
    }

    fn parse_expr(&mut self) -> Result<Node, ExprError> {
        self.parse_cond()
    }

    fn mk(&self, kind: Kind) -> Node {
        Node { kind, text: String::new() }
    }

    fn parse_cond(&mut self) -> Result<Node, ExprError> {
        let c = self.parse_or()?;
        if self.is_op("?") {
            self.next()?;
            let a = self.parse_cond()?;
            if !self.is_op(":") {
                return self.err_at("? operator not followed by argument".into());
            }
            self.next()?;
            let b = self.parse_cond()?;
            return Ok(self.mk(Kind::Cond(Box::new(c), Box::new(a), Box::new(b))));
        }
        Ok(c)
    }
    fn parse_or(&mut self) -> Result<Node, ExprError> {
        let mut l = self.parse_and()?;
        loop {
            let op = if self.is_op("|") || self.is_op("||") || self.is_ident("or") { "|" } else { break };
            self.next()?;
            if self.at_end_arg() {
                return self.err_at("| operator not followed by argument".into());
            }
            let r = self.parse_and()?;
            l = self.mk(Kind::Bin(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }
    fn at_end_arg(&self) -> bool {
        matches!(self.tok, Tok::Eof) || self.is_op(")")
    }
    fn parse_and(&mut self) -> Result<Node, ExprError> {
        let mut l = self.parse_cmp()?;
        loop {
            let op = if self.is_op("&") || self.is_op("&&") || self.is_ident("and") { "&" } else { break };
            self.next()?;
            if self.at_end_arg() {
                return self.err_at("& operator not followed by argument".into());
            }
            let r = self.parse_cmp()?;
            l = self.mk(Kind::Bin(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }
    fn parse_cmp(&mut self) -> Result<Node, ExprError> {
        let mut l = self.parse_add()?;
        loop {
            let op = match &self.tok {
                Tok::Op(o) if ["<", "<=", ">", ">=", "==", "!=", "=", "=~", "!~", "==~"].contains(o) => *o,
                _ => break,
            };
            self.next()?;
            if self.at_end_arg() {
                return self.err_at(format!("{} operator not followed by argument", op));
            }
            let r = self.parse_add()?;
            l = self.mk(Kind::Bin(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }
    fn parse_add(&mut self) -> Result<Node, ExprError> {
        let mut l = self.parse_mul()?;
        loop {
            let op = match &self.tok {
                Tok::Op(o) if *o == "+" || *o == "-" => *o,
                _ => break,
            };
            self.next()?;
            if self.at_end_arg() {
                return self.err_at(format!("{} operator not followed by argument", op));
            }
            let r = self.parse_mul()?;
            l = self.mk(Kind::Bin(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }
    fn parse_mul(&mut self) -> Result<Node, ExprError> {
        let mut l = self.parse_unary()?;
        loop {
            let op = match &self.tok {
                Tok::Op(o) if *o == "*" || *o == "/" => *o,
                _ => break,
            };
            self.next()?;
            if self.at_end_arg() {
                return self.err_at(format!("{} operator not followed by argument", op));
            }
            let r = self.parse_unary()?;
            l = self.mk(Kind::Bin(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }
    fn parse_unary(&mut self) -> Result<Node, ExprError> {
        if self.is_op("!") || self.is_op("-") || self.is_ident("not") {
            let op = if self.is_op("-") { "-" } else { "!" };
            self.next()?;
            if self.at_end_arg() {
                return self.err_at(format!("{} operator not followed by argument", op));
            }
            let a = self.parse_unary()?;
            return Ok(self.mk(Kind::Un(op, Box::new(a))));
        }
        self.parse_postfix()
    }
    fn parse_postfix(&mut self) -> Result<Node, ExprError> {
        let mut n = self.parse_primary()?;
        loop {
            if self.is_op("(") {
                self.next()?;
                let mut args = vec![];
                if !self.is_op(")") {
                    loop {
                        args.push(self.parse_expr()?);
                        if self.is_op(",") {
                            self.next()?;
                            continue;
                        }
                        break;
                    }
                }
                if !self.is_op(")") {
                    let t = if matches!(self.tok, Tok::Eof) { "<end of input>".to_string() } else { self.src[self.tstart..self.tend].to_string() };
                    return self.err_at(format!("Invalid token '{}' (wanted ')')", t));
                }
                self.next()?;
                n = self.mk(Kind::Call(Box::new(n), args));
            } else {
                break;
            }
        }
        Ok(n)
    }
    fn parse_primary(&mut self) -> Result<Node, ExprError> {
        match self.tok.clone() {
            Tok::Lit(v) => {
                self.next()?;
                Ok(Node { kind: Kind::Lit(v.0), text: v.1 })
            }
            Tok::Ident(s) => {
                self.next()?;
                Ok(Node { kind: Kind::Ident(s.clone()), text: s })
            }
            Tok::Op("(") => {
                self.next()?;
                let e = self.parse_expr()?;
                if !self.is_op(")") {
                    let t = if matches!(self.tok, Tok::Eof) { "<end of input>".to_string() } else { self.src[self.tstart..self.tend].to_string() };
                    return self.err_at(format!("Invalid token '{}' (wanted ')')", t));
                }
                self.next()?;
                Ok(e)
            }
            Tok::Eof => Err(ExprError { msg: "Unexpected end of expression".into(), context: String::new() }),
            Tok::Op(o) if o != ")" => self.err_at(format!("{} operator not followed by argument", o)),
            _ => self.err_at(format!("Unexpected expression token '{}'", &self.src[self.tstart..self.tend])),
        }
    }
}

fn op_static(s: &str) -> &'static str {
    match s {
        "==~" => "==~",
        "!~" => "!~",
        "=~" => "=~",
        "<=" => "<=",
        ">=" => ">=",
        "==" => "==",
        "!=" => "!=",
        "->" => "->",
        "&&" => "&&",
        _ => "||",
    }
}

pub fn parse(src: &str) -> Result<Node, ExprError> {
    let mut p = Parser { src, b: src.as_bytes(), pos: 0, tok: Tok::Eof, tstart: 0, tend: 0, prev_end: 0 };
    p.next()?;
    let n = p.parse_expr()?;
    if !matches!(p.tok, Tok::Eof) {
        return p.err_at(format!("Unexpected expression token '{}'", &p.src[p.tstart..p.tend]));
    }
    Ok(n)
}

// ---- printing with spans ----

fn print_node(n: &Node, out: &mut String, spans: &mut Vec<(*const Node, usize, usize)>, top: bool) {
    let start = out.len();
    match &n.kind {
        Kind::Lit(_) | Kind::Ident(_) => out.push_str(&n.text),
        Kind::Un(op, a) => {
            out.push_str(op);
            print_node(a, out, spans, false);
        }
        Kind::Bin(op, a, b) => {
            if !top {
                out.push('(');
            }
            print_node(a, out, spans, false);
            out.push(' ');
            out.push_str(op);
            out.push(' ');
            print_node(b, out, spans, false);
            if !top {
                out.push(')');
            }
        }
        Kind::Call(f, args) => {
            print_node(f, out, spans, false);
            out.push('(');
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                print_node(a, out, spans, true);
            }
            out.push(')');
        }
        Kind::Cond(c, a, b) => {
            if !top {
                out.push('(');
            }
            print_node(c, out, spans, false);
            out.push_str(" ? ");
            print_node(a, out, spans, false);
            out.push_str(" : ");
            print_node(b, out, spans, false);
            if !top {
                out.push(')');
            }
        }
    }
    spans.push((n as *const Node, start, out.len()));
}

pub trait Scope {
    fn lookup(&self, name: &str) -> Option<Value>;
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>>;
}

pub struct Eval<'a> {
    pub scope: &'a dyn Scope,
}

enum EvErr {
    At(*const Node, String),
}

impl<'a> Eval<'a> {
    fn ev(&self, n: &Node) -> Result<Value, EvErr> {
        let at = |m: String| EvErr::At(n as *const Node, m);
        match &n.kind {
            Kind::Lit(v) => Ok(v.clone()),
            Kind::Ident(s) => match self.scope.lookup(s) {
                Some(v) => Ok(v),
                None => match self.scope.call(s, &[]) {
                    Some(r) => r.map_err(at),
                    None => Err(at(format!("Unknown identifier '{}'", s))),
                },
            },
            Kind::Un(op, a) => {
                let v = self.ev(a)?;
                match *op {
                    "-" => v.neg().map_err(at),
                    _ => v.not().map_err(at),
                }
            }
            Kind::Cond(c, a, b) => {
                let cv = self.ev(c)?;
                if cv.to_bool().map_err(at)? {
                    self.ev(a)
                } else {
                    self.ev(b)
                }
            }
            Kind::Call(f, args) => {
                let name = match &f.kind {
                    Kind::Ident(s) => s.clone(),
                    _ => return Err(at("Calling non-function".into())),
                };
                let mut vals = vec![];
                for a in args {
                    vals.push(self.ev(a)?);
                }
                match self.scope.call(&name, &vals) {
                    Some(r) => r.map_err(at),
                    None => {
                        Err(EvErr::At(n as *const Node, format!("Unknown identifier '{}'", name)))
                    }
                }
            }
            Kind::Bin(op, a, b) => {
                if *op == "&" || *op == "|" {
                    let l = self.ev(a)?;
                    let lb = l.to_bool().map_err(at)?;
                    if *op == "&" && !lb {
                        return Ok(l);
                    }
                    if *op == "|" && lb {
                        return Ok(l);
                    }
                    return self.ev(b);
                }
                let r = self.ev(b)?;
                let l = self.ev(a)?;
                match *op {
                    "+" => l.add(&r).map_err(at),
                    "-" => l.sub(&r).map_err(at),
                    "*" => l.mul(&r).map_err(at),
                    "/" => l.div(&r).map_err(at),
                    "<" => Ok(Value::Bool(l.compare(&r).map_err(at)? == std::cmp::Ordering::Less)),
                    "<=" => Ok(Value::Bool(l.compare(&r).map_err(at)? != std::cmp::Ordering::Greater)),
                    ">" => Ok(Value::Bool(l.compare(&r).map_err(at)? == std::cmp::Ordering::Greater)),
                    ">=" => Ok(Value::Bool(l.compare(&r).map_err(at)? != std::cmp::Ordering::Less)),
                    "==" | "=" => Ok(Value::Bool(l.is_equal(&r).map_err(at)?)),
                    "!=" => Ok(Value::Bool(!l.is_equal(&r).map_err(at)?)),
                    _ => Err(at(format!("Unsupported operator '{}'", op))),
                }
            }
        }
    }
}

pub fn evaluate(n: &Node, scope: &dyn Scope) -> Result<Value, ExprError> {
    let ev = Eval { scope };
    match ev.ev(n) {
        Ok(v) => Ok(v),
        Err(EvErr::At(p, msg)) => {
            let mut out = String::new();
            let mut spans = vec![];
            print_node(n, &mut out, &mut spans, false);
            let mut ctx = String::from("While evaluating value expression:\n");
            ctx.push_str("  ");
            ctx.push_str(&out);
            ctx.push('\n');
            if let Some((_, s, e)) = spans.iter().find(|(q, _, _)| *q == p) {
                ctx.push_str("  ");
                for _ in 0..*s {
                    ctx.push(' ');
                }
                for _ in *s..*e {
                    ctx.push('^');
                }
                ctx.push('\n');
            }
            let (extra, msg) = match msg.split_once('\u{1}') {
                Some((a, b)) => (a.to_string(), b.to_string()),
                None => (String::new(), msg),
            };
            ctx.push_str(&extra);
            Err(ExprError { msg, context: ctx })
        }
    }
}
