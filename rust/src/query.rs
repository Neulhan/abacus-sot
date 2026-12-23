// Query language (query.cc): lexer + recursive-descent parser for report query words, and the
// per-post match of the resulting predicate tree.
use crate::err::Failure;
use crate::expr;
use crate::journal::*;
use crate::regex::Regex;
use crate::value::Value;

#[derive(Debug)]
pub enum Q {
    Account(Regex),
    Payee(Regex),
    Desc(Regex),
    Note(Regex),
    Code(Regex),
    /// `has_tag(/name/)` or `has_tag(/name/, /value/)`
    Tag(Regex, Option<Regex>),
    And(Box<Q>, Box<Q>),
    Or(Box<Q>, Box<Q>),
    Not(Box<Q>),
    /// `tag(/name/) == "value"`
    TagEq(Regex, String),
    /// A raw value expression (`expr ...` terms and `d>[date]` comparisons): tree and its source.
    Expr(expr::Node, String),
}

/// The pieces a query splits into: the limit predicate and the `show`/`only`/`bold`/`for` sections.
#[derive(Debug, Default)]
pub struct Query {
    pub limit: Option<Q>,
    pub show: Option<Q>,
    pub only: Option<Q>,
    pub bold: Option<Q>,
    /// text after `for`/`since`/`until` (e.g. `since 2024-01 until 2024-02`)
    pub period: Option<String>,
}

/// Parse the query words. Only the limit predicate is returned; see `parse_query` for the sections.
pub fn build_query(args: &[String]) -> Result<Option<Q>, String> {
    Ok(parse_query(args, true)?.limit)
}

/// Turn an error string from `build_query`/`parse_query` into the failure to report.
pub fn query_error(m: String) -> Failure {
    match m.strip_prefix('\u{1}') {
        Some(raw) => Failure::Msg(raw.to_string()),
        None => Failure::Msg(format!("Error: {}\n", m)),
    }
}

// ---------------------------------------------------------------------------------------------
// lexer

#[derive(Clone, Debug, PartialEq)]
enum T {
    Unknown,
    LParen,
    RParen,
    Not,
    And,
    Or,
    Eq,
    EqEq,
    Code,
    Payee,
    Note,
    Account,
    Meta,
    Expr,
    Show,
    Only,
    Bold,
    For,
    Since,
    Until,
    Term(String),
    End,
}

impl T {
    fn symbol(&self) -> &'static str {
        match self {
            T::LParen => "(",
            T::RParen => ")",
            T::Not => "not",
            T::And => "and",
            T::Or => "or",
            T::Eq => "=",
            T::EqEq => "==",
            T::Code => "code",
            T::Payee => "payee",
            T::Note => "note",
            T::Account => "account",
            T::Meta => "meta",
            T::Expr => "expr",
            T::Show => "show",
            T::Only => "only",
            T::Bold => "bold",
            T::For => "for",
            T::Since => "since",
            T::Until => "until",
            T::End => "<EOF>",
            _ => "<UNKNOWN>",
        }
    }
}

struct Lexer {
    args: Vec<Vec<char>>,
    begin: usize,
    arg_i: usize,
    arg_end: usize,
    prev_arg_i: usize,
    consume_whitespace: bool,
    consume_next_arg: bool,
    multiple_args: bool,
    cache: T,
}

fn unbalanced_braces(s: &[char]) -> bool {
    let mut balance = 0i32;
    for c in s {
        if *c == '(' {
            balance += 1;
        } else if *c == ')' {
            balance -= 1;
            if balance < 0 {
                return true;
            }
        }
    }
    balance != 0
}

fn is_ws(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n' || c == '\r'
}

impl Lexer {
    fn new(args: &[String], multiple_args: bool) -> Lexer {
        let a: Vec<Vec<char>> = args.iter().map(|s| s.chars().collect()).collect();
        let end = a.first().map(|x| x.len()).unwrap_or(0);
        Lexer { args: a, begin: 0, arg_i: 0, arg_end: end, prev_arg_i: 0, consume_whitespace: false, consume_next_arg: false, multiple_args, cache: T::Unknown }
    }

    fn cur(&self) -> char {
        self.args.get(self.begin).and_then(|a| a.get(self.arg_i)).copied().unwrap_or('\0')
    }

    fn push(&mut self, t: T) {
        self.cache = t;
    }

    fn peek(&mut self, ctx: &T) -> Result<T, String> {
        if self.cache == T::Unknown {
            self.cache = self.next(ctx)?;
        }
        Ok(self.cache.clone())
    }

    fn scan_quoted(&mut self) -> Result<T, String> {
        let closing = self.cur();
        let is_regex = closing == '/';
        let mut pat = String::new();
        let mut found = false;
        self.arg_i += 1;
        while self.arg_i != self.arg_end {
            let c = self.args[self.begin][self.arg_i];
            if c == '\\' {
                self.arg_i += 1;
                if self.arg_i == self.arg_end {
                    return Err("Unexpected '\\' at end of pattern".into());
                }
                let e = self.args[self.begin][self.arg_i];
                if is_regex && e == '\\' {
                } else if is_regex && e != closing {
                    pat.push('\\');
                }
            } else if c == closing {
                self.arg_i += 1;
                found = true;
                break;
            }
            pat.push(self.args[self.begin][self.arg_i]);
            self.arg_i += 1;
        }
        if !found {
            return Err(format!("Expected '{}' at end of pattern", closing));
        }
        if pat.is_empty() {
            return Err("Match pattern is empty".into());
        }
        Ok(T::Term(pat))
    }

    fn scan_identifier(&mut self, ctx: &T, mut consume_next: bool) -> (Vec<char>, bool) {
        let mut ident: Vec<char> = vec![];
        let mut hit = false;
        while self.arg_i != self.arg_end {
            let c = self.args[self.begin][self.arg_i];
            match c {
                ' ' | '\t' | '\n' | '\r' => {
                    if !self.multiple_args && !self.consume_whitespace && !self.consume_next_arg {
                        hit = true;
                    } else {
                        ident.push(c);
                    }
                }
                ')' => {
                    if unbalanced_braces(&ident) {
                        consume_next = true;
                    }
                    if !consume_next {
                        hit = true;
                    } else {
                        ident.push(c);
                    }
                }
                '(' | '&' | '|' | '!' | '@' | '#' | '%' | '=' => {
                    if !consume_next && *ctx != T::Expr {
                        hit = true;
                    } else {
                        ident.push(c);
                    }
                }
                _ => ident.push(c),
            }
            if hit {
                break;
            }
            self.arg_i += 1;
        }
        if !hit {
            self.consume_whitespace = false;
        }
        while let Some(&l) = ident.last() {
            if is_ws(l) {
                ident.pop();
            } else {
                break;
            }
        }
        (ident, hit)
    }

    fn match_keyword(&mut self, ident: &[char], ident_start: usize) -> T {
        if self.multiple_args && ident.len() > 4 && ident[..4] == ['e', 'x', 'p', 'r'] && (ident[4] == ' ' || ident[4] == '\t') {
            self.arg_i = ident_start + 4;
            self.consume_next_arg = true;
            return T::Expr;
        }
        let s: String = ident.iter().collect();
        match s.as_str() {
            "and" => T::And,
            "or" => T::Or,
            "not" => T::Not,
            "code" => T::Code,
            "desc" | "payee" => T::Payee,
            "note" => T::Note,
            "tag" | "meta" | "data" => T::Meta,
            "show" => T::Show,
            "only" => T::Only,
            "bold" => T::Bold,
            "for" => T::For,
            "since" => T::Since,
            "until" => T::Until,
            "expr" => {
                self.consume_next_arg = true;
                T::Expr
            }
            _ => T::Term(s),
        }
    }

    fn next(&mut self, ctx: &T) -> Result<T, String> {
        if self.cache != T::Unknown {
            return Ok(std::mem::replace(&mut self.cache, T::Unknown));
        }
        loop {
            if self.arg_i == self.arg_end {
                if self.begin >= self.args.len() {
                    return Ok(T::End);
                }
                self.begin += 1;
                if self.begin >= self.args.len() {
                    return Ok(T::End);
                }
                self.arg_i = 0;
                self.arg_end = self.args[self.begin].len();
            }
            let c = self.cur();
            if c == '\'' || c == '"' || c == '/' {
                return self.scan_quoted();
            }
            if self.multiple_args && self.consume_next_arg {
                self.consume_next_arg = false;
                let rest: String = self.args[self.begin][self.arg_i..self.arg_end].iter().collect();
                self.prev_arg_i = self.arg_i;
                self.arg_i = self.arg_end;
                return Ok(T::Term(rest));
            }
            let mut consume_next = false;
            match c {
                ' ' | '\t' | '\r' | '\n' => {
                    self.arg_i += 1;
                    continue;
                }
                '(' => {
                    self.arg_i += 1;
                    if *ctx == T::Expr {
                        self.consume_whitespace = true;
                    }
                    return Ok(T::LParen);
                }
                ')' => {
                    self.arg_i += 1;
                    if *ctx == T::Expr {
                        self.consume_whitespace = false;
                    }
                    return Ok(T::RParen);
                }
                '&' => {
                    self.arg_i += 1;
                    return Ok(T::And);
                }
                '|' => {
                    self.arg_i += 1;
                    return Ok(T::Or);
                }
                '!' => {
                    self.arg_i += 1;
                    return Ok(T::Not);
                }
                '@' => {
                    self.arg_i += 1;
                    return Ok(T::Payee);
                }
                '#' => {
                    self.arg_i += 1;
                    return Ok(T::Code);
                }
                '%' => {
                    self.arg_i += 1;
                    return Ok(T::Meta);
                }
                '=' => {
                    if self.arg_i == 0 {
                        self.arg_i += 1;
                        return Ok(T::Note);
                    }
                    self.arg_i += 1;
                    if self.arg_i != self.arg_end && self.args[self.begin][self.arg_i] == '=' {
                        self.arg_i += 1;
                        return Ok(T::EqEq);
                    }
                    return Ok(T::Eq);
                }
                '\\' => {
                    consume_next = true;
                    self.arg_i += 1;
                }
                _ => {}
            }
            let start = self.arg_i;
            let (ident, _hit) = self.scan_identifier(ctx, consume_next);
            return Ok(self.match_keyword(&ident, start));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// parser

const MAX_PARSE_DEPTH: usize = 256;

struct Parser {
    lx: Lexer,
    depth: usize,
    q: Query,
}

fn expr_error(e: expr::ExprError) -> String {
    format!("\u{1}{}\n", e.render())
}

fn or_node(l: Option<Q>, r: Q) -> Q {
    match l {
        None => r,
        Some(l) => Q::Or(Box::new(l), Box::new(r)),
    }
}

impl Parser {
    fn expected_rparen<X>() -> Result<X, String> {
        Err("Missing ')'".into())
    }

    fn make_meta(&mut self, tag_pattern: &str, ctx: &T) -> Result<Q, String> {
        let name = Regex::new(tag_pattern, true)?;
        let tok = self.lx.peek(ctx)?;
        if tok == T::EqEq {
            self.lx.next(ctx)?;
            let v = match self.lx.next(ctx)? {
                T::Term(s) => s,
                _ => return Err("Metadata equality operator not followed by term".into()),
            };
            return Ok(Q::TagEq(name, v));
        }
        if tok == T::Eq {
            self.lx.next(ctx)?;
            let v = match self.lx.next(ctx)? {
                T::Term(s) => s,
                _ => return Err("Metadata equality operator not followed by term".into()),
            };
            let vm = Regex::new(&v, true)?;
            return Ok(Q::Tag(name, Some(vm)));
        }
        Ok(Q::Tag(name, None))
    }

    fn try_comparison(&mut self, term: &str, ctx: &T) -> Result<Option<Q>, String> {
        let ends_with_cmp = term.ends_with('>') || term.ends_with('<');
        if ends_with_cmp && self.lx.peek(ctx)? == T::Eq {
            self.lx.next(ctx)?;
            if let T::Term(rhs) = self.lx.next(ctx)? {
                let text = format!("{}={}", term, rhs);
                return Ok(expr::parse(&text).ok().map(|n| Q::Expr(n, text)));
            }
        } else if !ends_with_cmp && (term.contains(">[") || term.contains("<[")) {
            return Ok(expr::parse(term).ok().map(|n| Q::Expr(n, term.to_string())));
        }
        Ok(None)
    }

    fn make_match(&mut self, ctx: &T, pattern: &str) -> Result<Q, String> {
        let re = Regex::new(pattern, true)?;
        Ok(match ctx {
            T::Payee => Q::Payee(re),
            T::Code => Q::Code(re),
            T::Note => Q::Note(re),
            _ => Q::Account(re),
        })
    }

    fn term(&mut self, ctx: &T) -> Result<Option<Q>, String> {
        let tok = self.lx.next(ctx)?;
        match tok {
            T::Show | T::Only | T::Bold | T::For | T::Since | T::Until | T::End => {
                self.lx.push(tok);
                Ok(None)
            }
            T::Code | T::Payee | T::Note | T::Account | T::Meta | T::Expr => match self.term(&tok)? {
                Some(n) => Ok(Some(n)),
                None => Err(format!("{} operator not followed by argument", tok.symbol())),
            },
            T::Term(s) => match ctx {
                T::Expr => match expr::parse(&s) {
                    Ok(n) => Ok(Some(Q::Expr(n, s))),
                    Err(e) => Err(expr_error(e)),
                },
                T::Meta => Ok(Some(self.make_meta(&s, ctx)?)),
                _ => match self.try_comparison(&s, ctx)? {
                    Some(n) => Ok(Some(n)),
                    None => Ok(Some(self.make_match(ctx, &s)?)),
                },
            },
            T::LParen => {
                self.depth += 1;
                if self.depth > MAX_PARSE_DEPTH {
                    return Err("Query expression nested too deeply".into());
                }
                let node;
                if *ctx == T::Meta {
                    let name = match self.lx.next(ctx)? {
                        T::Term(s) => s,
                        _ => return Err("Expected metadata tag name inside parentheses".into()),
                    };
                    if self.lx.next(ctx)? != T::RParen {
                        return Self::expected_rparen();
                    }
                    node = Some(self.make_meta(&name, ctx)?);
                } else {
                    node = self.query_expr(ctx, true)?;
                    if self.lx.next(ctx)? != T::RParen {
                        return Self::expected_rparen();
                    }
                }
                self.depth -= 1;
                Ok(node)
            }
            _ => {
                self.lx.push(tok);
                Ok(None)
            }
        }
    }

    fn unary(&mut self, ctx: &T) -> Result<Option<Q>, String> {
        let tok = self.lx.next(ctx)?;
        if tok == T::Not {
            return match self.term(ctx)? {
                Some(t) => Ok(Some(Q::Not(Box::new(t)))),
                None => Err(format!("{} operator not followed by argument", tok.symbol())),
            };
        }
        self.lx.push(tok);
        self.term(ctx)
    }

    fn and_expr(&mut self, ctx: &T) -> Result<Option<Q>, String> {
        let mut node = match self.unary(ctx)? {
            Some(n) => n,
            None => return Ok(None),
        };
        loop {
            let tok = self.lx.next(ctx)?;
            if tok == T::And {
                match self.unary(ctx)? {
                    Some(r) => node = Q::And(Box::new(node), Box::new(r)),
                    None => return Err(format!("{} operator not followed by argument", tok.symbol())),
                }
            } else {
                self.lx.push(tok);
                break;
            }
        }
        Ok(Some(node))
    }

    fn or_expr(&mut self, ctx: &T) -> Result<Option<Q>, String> {
        let mut node = match self.and_expr(ctx)? {
            Some(n) => n,
            None => return Ok(None),
        };
        loop {
            let tok = self.lx.next(ctx)?;
            if tok == T::Or {
                match self.and_expr(ctx)? {
                    Some(r) => node = Q::Or(Box::new(node), Box::new(r)),
                    None => return Err(format!("{} operator not followed by argument", tok.symbol())),
                }
            } else {
                self.lx.push(tok);
                break;
            }
        }
        Ok(Some(node))
    }

    fn query_expr(&mut self, ctx: &T, subexpression: bool) -> Result<Option<Q>, String> {
        let mut limiter: Option<Q> = None;
        while let Some(next) = self.or_expr(ctx)? {
            limiter = Some(or_node(limiter, next));
        }
        if subexpression {
            return Ok(limiter);
        }
        let mut done = false;
        let mut tok = self.lx.peek(ctx)?;
        while tok != T::End && !done {
            match tok.clone() {
                T::Show | T::Only | T::Bold => {
                    self.lx.next(ctx)?;
                    let mut node: Option<Q> = None;
                    while let Some(next) = self.or_expr(ctx)? {
                        node = Some(or_node(node, next));
                    }
                    if let Some(n) = node {
                        let slot = match tok {
                            T::Show => &mut self.q.show,
                            T::Only => &mut self.q.only,
                            _ => &mut self.q.bold,
                        };
                        if slot.is_none() {
                            *slot = Some(n);
                        }
                    }
                }
                T::For | T::Since | T::Until => {
                    let t = self.lx.next(ctx)?;
                    let mut text = match t {
                        T::Since => "since".to_string(),
                        T::Until => "until".to_string(),
                        _ => String::new(),
                    };
                    self.lx.consume_next_arg = true;
                    let mut t = self.lx.peek(ctx)?;
                    while t != T::End {
                        t = self.lx.next(ctx)?;
                        let v = match t {
                            T::Term(v) => v,
                            _ => return Err("Unexpected token in date range expression".into()),
                        };
                        if v == "show" || v == "bold" || v == "for" || v == "since" || v == "until" {
                            self.lx.cache = T::Unknown;
                            self.lx.arg_i = self.lx.prev_arg_i.min(self.lx.arg_end);
                            self.lx.consume_next_arg = false;
                            break;
                        }
                        if !text.is_empty() {
                            text.push(' ');
                        }
                        text.push_str(&v);
                        self.lx.consume_next_arg = true;
                        t = self.lx.peek(ctx)?;
                    }
                    if !text.is_empty() && self.q.period.is_none() {
                        self.q.period = Some(text);
                    }
                }
                _ => done = true,
            }
            if !done {
                tok = self.lx.peek(ctx)?;
            }
        }
        Ok(limiter)
    }
}

/// Parse all query words. `multiple_args` is true when the words are separate command-line
/// arguments (whitespace then stays inside a word).
pub fn parse_query(args: &[String], multiple_args: bool) -> Result<Query, String> {
    if args.is_empty() {
        return Ok(Query::default());
    }
    let mut p = Parser { lx: Lexer::new(args, multiple_args), depth: 0, q: Query::default() };
    let limit = p.query_expr(&T::Account, false)?;
    let mut q = p.q;
    q.limit = limit;
    Ok(q)
}

// ---------------------------------------------------------------------------------------------
// text form (what `query` prints as the predicate)

fn pat_text(re: &Regex) -> String {
    let mut s = String::from("/");
    for c in re.source().chars() {
        if c == '\\' || c == '/' {
            s.push('\\');
        }
        s.push(c);
    }
    s.push('/');
    s
}

/// The predicate as the original prints it, e.g. `((account =~ /foo/) | (payee =~ /bar/))`.
pub fn q_text(q: &Q) -> String {
    match q {
        Q::Account(r) => format!("(account =~ {})", pat_text(r)),
        Q::Payee(r) | Q::Desc(r) => format!("(payee =~ {})", pat_text(r)),
        Q::Note(r) => format!("(note =~ {})", pat_text(r)),
        Q::Code(r) => format!("(code =~ {})", pat_text(r)),
        Q::Tag(n, None) => format!("has_tag({})", pat_text(n)),
        Q::Tag(n, Some(v)) => format!("has_tag({}, {})", pat_text(n), pat_text(v)),
        Q::TagEq(n, v) => format!("(tag({}) == \"{}\")", pat_text(n), v),
        Q::And(a, b) => format!("({} & {})", q_text(a), q_text(b)),
        Q::Or(a, b) => format!("({} | {})", q_text(a), q_text(b)),
        Q::Not(a) => format!("(! {})", q_text(a)),
        Q::Expr(_, s) => s.clone(),
    }
}

// ---------------------------------------------------------------------------------------------
// matching

fn sorted_tags(tags: &[(String, String)]) -> Vec<&(String, String)> {
    let mut v: Vec<&(String, String)> = tags.iter().collect();
    v.sort_by_key(|t| t.0.to_lowercase());
    v
}

fn find_tag<'a>(name: &Regex, value: Option<&Regex>, tags: &'a [(String, String)]) -> Option<&'a str> {
    for (k, v) in sorted_tags(tags) {
        if name.is_match(k) && value.is_none_or(|vm| !v.is_empty() && vm.is_match(v)) {
            return Some(v.as_str());
        }
    }
    None
}

fn tag_lookup<'a>(name: &Regex, value: Option<&Regex>, j: &'a Journal, p: &'a Post) -> Option<&'a str> {
    find_tag(name, value, &p.tags).or_else(|| find_tag(name, value, &j.xacts[p.xact].tags))
}

/// Does the post satisfy the predicate? Expression errors count as "no match";
/// use `q_eval` to see them.
pub fn q_match(q: &Q, j: &Journal, p: &Post) -> bool {
    q_eval(q, j, p).unwrap_or(false)
}

/// Match a query against a bare account name (the `accounts` command): only account terms
/// can match there.
pub fn q_match_account(q: &Q, name: &str) -> bool {
    match q {
        Q::Account(r) => r.is_match(name),
        Q::And(a, b) => q_match_account(a, name) && q_match_account(b, name),
        Q::Or(a, b) => q_match_account(a, name) || q_match_account(b, name),
        Q::Not(a) => !q_match_account(a, name),
        _ => false,
    }
}

/// Like `q_match`, but an error raised while evaluating an `expr` term is returned.
pub fn q_eval(q: &Q, j: &Journal, p: &Post) -> Result<bool, expr::ExprError> {
    Ok(match q {
        Q::Account(r) => r.is_match(&j.accounts[p.account].full),
        Q::Payee(r) | Q::Desc(r) => r.is_match(&j.xacts[p.xact].payee),
        Q::Note(r) => r.is_match(&p.note) || r.is_match(&j.xacts[p.xact].note),
        Q::Code(r) => r.is_match(&j.xacts[p.xact].code),
        Q::Tag(n, v) => tag_lookup(n, v.as_ref(), j, p).is_some(),
        Q::TagEq(n, want) => match tag_lookup(n, None, j, p) {
            Some(v) => !v.is_empty() && v == want,
            None => false,
        },
        Q::And(a, b) => q_eval(a, j, p)? && q_eval(b, j, p)?,
        Q::Or(a, b) => q_eval(a, j, p)? || q_eval(b, j, p)?,
        Q::Not(a) => !q_eval(a, j, p)?,
        Q::Expr(n, _) => {
            let date = p.date.unwrap_or(j.xacts[p.xact].date);
            let sc = crate::report::PostScope { j, p, date, depth: None };
            let v: Value = expr::evaluate(n, &sc)?;
            v.to_bool().unwrap_or(false)
        }
    })
}
