// Journal directives: account, alias, payee, commodity, define, include, Y, P, ... (textual_directives.cc)
use crate::amount::*;
use crate::journal::*;
use crate::times::*;
use std::cell::RefCell;

// ---------------------------------------------------------------------------------------------
// `apply` stack
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
enum Val {
    Account(String),
    Tag(String),
    /// the year directive in effect before `apply year`
    Year(Option<i32>),
    Fixed(CommId, Amount),
}

#[derive(Clone)]
struct Apply {
    label: &'static str,
    val: Val,
}

thread_local! {
    /// Entries of every file being parsed, outermost first. Each file starts at `BASES.last()`.
    static STACK: RefCell<Vec<Apply>> = RefCell::new(Vec::new());
    static BASES: RefCell<Vec<usize>> = RefCell::new(Vec::new());
}

#[derive(Default)]
struct Conv {
    smaller: std::collections::HashMap<CommId, Amount>,
    larger: std::collections::HashMap<CommId, Amount>,
}

thread_local! {
    /// unit links made by `C` directives (commodity_t::smaller()/larger())
    static CONV: RefCell<Conv> = RefCell::new(Conv::default());
}

/// `commodity->smaller()`: the amount of the next smaller unit that makes up one of `comm`.
pub fn commodity_smaller(comm: CommId) -> Option<Amount> {
    CONV.with(|c| c.borrow().smaller.get(&comm_base(comm)).cloned())
}

/// `commodity->larger()`.
pub fn commodity_larger(comm: CommId) -> Option<Amount> {
    CONV.with(|c| c.borrow().larger.get(&comm_base(comm)).cloned())
}

/// session.cc set_session_context: `1.0m = 60s` and `1.00h = 60m` are always known, so time
/// amounts reduce to seconds when read and show in the largest unit when reported.
pub fn init_time_conversions() {
    for (l, s) in [("1.0m", "60s"), ("1.00h", "60m")] {
        if let (Ok((larger, _)), Ok((smaller, _))) = (Amount::parse(l, PARSE_NO_REDUCE), Amount::parse(s, PARSE_NO_REDUCE)) {
            let (lc, sc) = (larger.comm, smaller.comm);
            let _ = link_conversion(larger, smaller);
            add_comm_flags(lc, F_TIMEUNIT);
            add_comm_flags(sc, F_TIMEUNIT);
        }
    }
}

/// amount_t::parse_conversion on two parsed amounts.
fn link_conversion(larger: Amount, smaller: Amount) -> Result<(), String> {
    let number = |a: &Amount| {
        let mut n = a.clone();
        n.set_comm(0);
        n
    };
    let (mut larger, mut smaller) = (larger, smaller);
    if !larger.is_realzero() {
        let n = number(&larger);
        if let (Ok(s), Ok(l)) = (smaller.div(&n), larger.div(&n)) {
            smaller = s;
            larger = l;
        }
    }
    larger = larger.mul(&number(&smaller));
    if larger.has_commodity() && smaller.has_commodity() {
        let (lc, sc) = (larger.comm, smaller.comm);
        let (links_small, links_large) = CONV.with(|c| {
            let c = c.borrow();
            (c.smaller.clone(), c.larger.clone())
        });
        let mut cur = sc;
        while let Some(s) = links_small.get(&cur) {
            if s.comm == lc {
                return Err("Commodity conversion would create a cycle".to_string());
            }
            cur = s.comm;
        }
        let mut cur = lc;
        while let Some(l) = links_large.get(&cur) {
            if l.comm == sc {
                return Err("Commodity conversion would create a cycle".to_string());
            }
            cur = l.comm;
        }
    }
    if larger.has_commodity() {
        add_comm_flags(larger.comm, comm_flags(smaller.comm) | F_NOMARKET);
        CONV.with(|c| c.borrow_mut().smaller.insert(larger.comm, smaller.clone()));
    }
    if smaller.has_commodity() {
        CONV.with(|c| c.borrow_mut().larger.insert(smaller.comm, larger.clone()));
    }
    Ok(())
}

fn base() -> usize {
    BASES.with(|b| b.borrow().last().copied().unwrap_or(0))
}

/// Full name of the innermost `apply account` (empty = none).
pub fn top_prefix() -> String {
    STACK.with(|s| {
        for a in s.borrow().iter().rev() {
            if let Val::Account(n) = &a.val {
                return n.clone();
            }
        }
        String::new()
    })
}

/// Texts of the `apply tag` entries in effect, most recent first.
pub fn applied_tags() -> Vec<String> {
    STACK.with(|s| {
        s.borrow()
            .iter()
            .rev()
            .filter_map(|a| if let Val::Tag(t) = &a.val { Some(t.clone()) } else { None })
            .collect()
    })
}

/// The per-unit price of `comm` fixed by an `apply fixed`/`apply rate` in effect (most recent first).
pub fn applied_fixed(comm: CommId) -> Option<Amount> {
    STACK.with(|s| {
        for a in s.borrow().iter().rev() {
            if let Val::Fixed(c, p) = &a.val {
                if *c == comm {
                    return Some(p.clone());
                }
            }
        }
        None
    })
}

/// A posting amount without a lot annotation takes the price of an `apply fixed` in effect.
pub fn apply_fixed(a: Amount) -> Amount {
    if a.has_commodity() && !a.has_annotation() {
        if let Some(price) = applied_fixed(a.comm) {
            let ann = Annotation { price: Some(Box::new(price)), flags: A_PRICE_FIXATED, ..Annotation::default() };
            return a.annotate(&ann);
        }
    }
    a
}

fn join_name(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{}:{}", prefix, name)
    }
}

/// Account name of a posting: an alias wins, otherwise the name lives under the `apply account`.
pub fn resolve_account(j: &Journal, name: &str) -> String {
    let e = j.expand_alias(name);
    if e != name {
        return e;
    }
    join_name(&top_prefix(), name)
}

/// Find or create account `full` (account_t::find_account): an empty component is an error,
/// after the components before it have been created.
pub fn find_checked(j: &mut Journal, full: &str, declared: bool) -> Result<usize, String> {
    if let Some(&i) = j.acct_map.get(full) {
        if declared {
            j.accounts[i].declared = true;
        }
        return Ok(i);
    }
    let comps: Vec<&str> = full.split(':').collect();
    let mut cur = String::new();
    let mut last = 0;
    for (k, c) in comps.iter().enumerate() {
        if c.is_empty() {
            return Err("Account name contains an empty sub-account name".to_string());
        }
        if k > 0 {
            cur.push(':');
        }
        cur.push_str(c);
        last = j.find_account(&cur, declared && k + 1 == comps.len());
    }
    Ok(last)
}

/// Things done to a transaction once it is read: `apply tag` tags and payee aliases.
pub fn decorate_xact(j: &Journal, x: &mut Xact) {
    let tags = applied_tags();
    if !tags.is_empty() {
        for t in &tags {
            parse_tags(t, &mut x.tags);
        }
        x.ext.applied_tags = tags;
    }
    if x.payee != "<Unspecified payee>" {
        for (pat, to) in &j.payee_aliases {
            if let Ok(re) = crate::regex::Regex::new(pat, true) {
                if re.is_match(&x.payee) {
                    x.payee = to.clone();
                    break;
                }
            }
        }
    }
}

/// End of one file: its `apply` entries go away, open timelog entries are closed.
pub fn finish_file(j: &mut Journal) {
    let b = base();
    let top_year = STACK.with(|s| {
        let s = s.borrow();
        if s.len() > b {
            if let Some(Apply { val: Val::Year(y), .. }) = s.last() {
                return Some(*y);
            }
        }
        None
    });
    if let Some(y) = top_year {
        YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = y);
    }
    STACK.with(|s| s.borrow_mut().truncate(b));
    if let Err(crate::err::Failure::Msg(m)) = crate::timelog::finish_timelog(j) {
        j.errors.push(m);
    }
}

// ---------------------------------------------------------------------------------------------
// small text helpers (char* handling of the original)
// ---------------------------------------------------------------------------------------------

fn is_sp(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c')
}

fn rtrim(s: &str) -> &str {
    s.trim_end_matches(is_sp)
}

fn skip_ws(s: &str) -> &str {
    s.trim_start_matches(|c| c == ' ' || c == '\t' || c == '\n')
}

/// next_element: the first token, and what follows the first blank (leading blanks skipped).
fn split_elem(s: &str) -> (&str, Option<&str>) {
    match s.find(|c| c == ' ' || c == '\t') {
        Some(p) => (&s[..p], Some(skip_ws(&s[p + 1..]))),
        None => (s, None),
    }
}

/// next_element(.., variable=true): split at a tab or two spaces.
fn split_var(s: &str) -> (&str, Option<&str>) {
    let b = s.as_bytes();
    let mut k = 0;
    while k < b.len() {
        if b[k] == b'\t' {
            return (&s[..k], Some(skip_ws(&s[k + 1..])));
        }
        if b[k] == b' ' && k + 1 < b.len() && b[k + 1] == b' ' {
            return (&s[..k], Some(skip_ws(&s[k + 2..])));
        }
        k += 1;
    }
    (s, None)
}

struct D {
    line: usize,
    body: String,
}

fn de(line: usize, msg: &str) -> D {
    D { line, body: format!("Error: {}\n", msg) }
}

fn dx(line: usize, body: String) -> D {
    D { line, body }
}

type R = Result<(), D>;

/// Parse and evaluate a value expression; the Err text is what follows "While parsing file".
fn calc(text: &str) -> Result<crate::value::Value, String> {
    let n = match crate::expr::parse(text) {
        Ok(n) => n,
        Err(e) => return Err(e.render() + "\n"),
    };
    match crate::expr::evaluate(&n, &crate::report::EvalScope) {
        Ok(v) => Ok(v),
        Err(e) => Err(e.render() + "\n"),
    }
}

fn parse_only(text: &str) -> Result<(), String> {
    match crate::expr::parse(text) {
        Ok(_) => Ok(()),
        Err(e) => Err(e.render() + "\n"),
    }
}

/// lexical_cast<unsigned short>
fn parse_year(s: &str) -> Option<i32> {
    let (neg, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let m: u32 = digits.parse().ok()?;
    if m > 65535 {
        return None;
    }
    Some(if neg { ((65536 - m) % 65536) as i32 } else { m as i32 })
}

// ---------------------------------------------------------------------------------------------
// paths
// ---------------------------------------------------------------------------------------------

fn lexically_normal(p: &str) -> String {
    if p.is_empty() {
        return String::new();
    }
    let abs = p.starts_with('/');
    let mut out: Vec<&str> = vec![];
    for c in p.split('/') {
        match c {
            "" | "." => {}
            ".." => {
                if matches!(out.last(), Some(l) if *l != "..") {
                    out.pop();
                } else if !abs {
                    out.push("..");
                }
            }
            _ => out.push(c),
        }
    }
    let mut s = String::new();
    if abs {
        s.push('/');
    }
    s.push_str(&out.join("/"));
    if s.is_empty() {
        s.push('.');
    } else if p.ends_with('/') && !s.ends_with('/') {
        s.push('/');
    }
    s
}

fn glob_match(pat: &str, name: &str) -> bool {
    // mask_t::assign_glob, anchored
    #[derive(Debug)]
    enum T {
        Any,
        Star,
        Class(Vec<char>, bool),
        Lit(char),
    }
    let pc: Vec<char> = pat.chars().collect();
    let mut toks: Vec<T> = vec![];
    let mut i = 0;
    while i < pc.len() {
        match pc[i] {
            '?' => toks.push(T::Any),
            '*' => toks.push(T::Star),
            '[' => {
                let mut body = vec![];
                i += 1;
                while i < pc.len() && pc[i] != ']' {
                    body.push(pc[i]);
                    i += 1;
                }
                let mut neg = false;
                if body.first() == Some(&'^') {
                    neg = true;
                    body.remove(0);
                }
                toks.push(T::Class(body, neg));
            }
            '\\' if i + 1 < pc.len() => {
                i += 1;
                toks.push(T::Lit(pc[i]));
            }
            c => toks.push(T::Lit(c)),
        }
        i += 1;
    }
    let nc: Vec<char> = name.chars().collect();
    fn class_has(body: &[char], c: char) -> bool {
        let mut k = 0;
        while k < body.len() {
            if k + 2 < body.len() && body[k + 1] == '-' {
                if body[k] <= c && c <= body[k + 2] {
                    return true;
                }
                k += 3;
            } else {
                if body[k] == c {
                    return true;
                }
                k += 1;
            }
        }
        false
    }
    fn go(t: &[T], n: &[char]) -> bool {
        match t.first() {
            None => n.is_empty(),
            Some(T::Star) => (0..=n.len()).any(|k| go(&t[1..], &n[k..])),
            Some(T::Any) => !n.is_empty() && go(&t[1..], &n[1..]),
            Some(T::Lit(c)) => n.first() == Some(c) && go(&t[1..], &n[1..]),
            Some(T::Class(b, neg)) => !n.is_empty() && (class_has(b, n[0]) != *neg) && go(&t[1..], &n[1..]),
        }
    }
    go(&toks, &nc)
}

fn expand_glob(base: &str, comps: &[String], index: usize, out: &mut Vec<String>) {
    if index == comps.len() {
        return;
    }
    let bp = std::path::Path::new(base);
    if !bp.is_dir() {
        return;
    }
    let comp = &comps[index];
    let mut names: Vec<(String, std::path::PathBuf)> = vec![];
    if let Ok(rd) = std::fs::read_dir(bp) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                names.push((n.to_string(), e.path()));
            }
        }
    }
    names.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let is_last = index + 1 == comps.len();
    for (n, p) in names {
        if !glob_match(comp, &n) {
            continue;
        }
        let ps = join_path(base, &n);
        if is_last {
            if p.metadata().map(|m| m.is_file()).unwrap_or(false) {
                out.push(ps);
            }
        } else if p.metadata().map(|m| m.is_dir()).unwrap_or(false) {
            expand_glob(&ps, comps, index + 1, out);
        }
    }
}

fn join_path(base: &str, name: &str) -> String {
    if base.ends_with('/') {
        format!("{}{}", base, name)
    } else {
        format!("{}/{}", base, name)
    }
}

// ---------------------------------------------------------------------------------------------
// the directives
// ---------------------------------------------------------------------------------------------

impl Journal {
    fn dir_emit(&mut self, path: &str, line: usize, body: &str) {
        self.errors.push(format!("While parsing file \"{}\", line {}:\n{}", path, line, body));
    }

    /// A warning is not an error (it does not count): it goes out at once unless errors are
    /// waiting to be printed, in which case it follows the last of them to keep the order.
    fn dir_warn(&mut self, path: &str, line: usize, msg: &str) {
        let text = format!("Warning: \"{}\", line {}: {}\n", path, line, msg);
        if let Some(last) = self.errors.last_mut() {
            last.push_str(&text);
        } else {
            use std::io::Write;
            let mut e = std::io::stderr();
            let _ = e.write_all(text.as_bytes());
            let _ = e.flush();
        }
    }

    /// journal_t::register_account: aliases first, else `name` under `master`.
    fn reg_account(&mut self, name: &str, master: &str, declared: bool) -> Result<(usize, String), String> {
        let e = self.expand_alias(name);
        let full = if e != name { e } else { join_name(master, name) };
        let idx = find_checked(self, &full, declared)?;
        Ok((idx, full))
    }

    fn set_alias(&mut self, alias: &str, full: &str) {
        if let Some(e) = self.aliases.iter_mut().find(|(k, _)| k == alias) {
            e.1 = full.to_string();
        } else {
            self.aliases.push((alias.to_string(), full.to_string()));
        }
    }

    fn add_tag_decl(&mut self, name: &str) {
        if !self.tag_decls.iter().any(|t| t == name) {
            self.tag_decls.push(name.to_string());
        }
    }

    /// Handle one directive line `line` (first char `c`, directive word `word`, argument text `arg`,
    /// indented sub-lines `subs`). `lines` is the whole file, `i` the index of the directive line,
    /// `j` the index of the next unconsumed line (set it past what the directive consumed).
    /// All errors are recorded here (with the "While parsing file ..." prefix); the result is always None.
    pub fn handle_directive(
        &mut self,
        line: &str,
        c: char,
        word: &str,
        arg: &str,
        subs: &[&str],
        lines: &[&str],
        i: usize,
        j: &mut usize,
        path: &str,
        depth: usize,
    ) -> Option<String> {
        let _ = (c, word, arg, subs);
        let l = rtrim(line);
        *j = i + 1;
        let r = if l.starts_with('-') {
            self.option_directive(l, i + 1)
        } else {
            let l2 = l.strip_prefix(|ch| ch == '@' || ch == '!').unwrap_or(l);
            self.dispatch(l2, lines, i, j, path, depth)
        };
        match r {
            Err(d) => self.dir_emit(path, d.line, &d.body),
            Ok(()) => {
                // an indented line the directive did not consume
                let mut k = *j;
                let mut reported = false;
                while k < lines.len() && (lines[k].starts_with(' ') || lines[k].starts_with('\t') || rtrim(lines[k]).is_empty()) {
                    if !reported && !rtrim(lines[k]).is_empty() {
                        reported = true;
                        self.dir_emit(path, k + 1, "Error: Unexpected whitespace at beginning of line\n");
                    }
                    k += 1;
                }
                *j = k;
            }
        }
        // after an error the remaining indented lines are skipped silently
        let mut k = *j;
        while k < lines.len() && (lines[k].starts_with(' ') || lines[k].starts_with('\t') || rtrim(lines[k]).is_empty()) {
            k += 1;
        }
        *j = k;
        None
    }

    fn option_directive(&mut self, l: &str, dl: usize) -> R {
        if l.as_bytes().get(1) != Some(&b'-') {
            return Err(de(
                dl,
                "Short options (e.g., -S) are not supported in configuration files. Please use long options (e.g., --sort) instead",
            ));
        }
        let (tok, mut val): (&str, Option<String>) = match split_elem(l) {
            (t, Some(v)) => (t, Some(v.to_string())),
            (t, None) => match t.find('=') {
                Some(p) => (&t[..p], Some(t[p + 1..].to_string())),
                None => (t, None),
            },
        };
        if let Some(v) = val.clone() {
            if let Some(rest) = v.strip_prefix('"') {
                let cs: Vec<char> = rest.chars().collect();
                let mut s = String::new();
                let mut k = 0;
                while k < cs.len() && cs[k] != '"' {
                    if cs[k] == '\\' && k + 1 < cs.len() && (cs[k + 1] == '"' || cs[k + 1] == '\\') {
                        s.push(cs[k + 1]);
                        k += 2;
                    } else {
                        s.push(cs[k]);
                        k += 1;
                    }
                }
                val = Some(s);
            } else if let Some(rest) = v.strip_prefix('\'') {
                val = Some(rest.chars().take_while(|c| *c != '\'').collect());
            }
        }
        let name = &tok[2..];
        let mut o = crate::opts::Opts::default();
        match crate::opts::set_named(&mut o, name, val.as_deref(), "", false) {
            Ok(true) => {
                // options with an immediate effect on the journal being read
                match name.replace('-', "_").as_str() {
                    "strict" => {
                        self.strict = true;
                        self.pedantic = false;
                        self.permissive = false;
                    }
                    "pedantic" => {
                        self.strict = false;
                        self.pedantic = true;
                        self.permissive = false;
                    }
                    "permissive" => {
                        self.strict = false;
                        self.pedantic = false;
                        self.permissive = true;
                    }
                    "day_break" => self.day_break = true,
                    _ => {}
                }
                Ok(())
            }
            Ok(false) => Err(de(dl, &format!("Illegal option --{}", name))),
            Err(crate::opts::Stop::Fail(m)) => Err(dx(dl, format!("While parsing option '{}'\nError: {}\n", tok, m))),
            Err(_) => Ok(()),
        }
    }

    fn dispatch(&mut self, l: &str, lines: &[&str], i: usize, j: &mut usize, path: &str, depth: usize) -> R {
        let dl = i + 1;
        let (w0, arg) = split_elem(l);
        let w = w0.strip_prefix(|ch| ch == '@' || ch == '!').unwrap_or(w0);
        if arg.is_none() && !matches!(w, "comment" | "end" | "python" | "test") && !w.starts_with('Y') {
            return Err(de(dl, &format!("Directive '{}' requires an argument", w)));
        }
        let a = arg.unwrap_or("");
        match w {
            "account" => {
                let master = top_prefix();
                let mut k = i + 1;
                let r = self.account_body(a, &master, 0, lines, &mut k, dl);
                *j = k;
                return r;
            }
            "account-rewrite" | "payee-rewrite" => {
                let (pat, repl) = split_var(a);
                match repl {
                    None => {
                        return Err(de(dl, &format!("{} directive requires a pattern and a replacement", w)));
                    }
                    Some(r) => {
                        let e = (pat.trim().to_string(), r.trim().to_string());
                        if w == "payee-rewrite" {
                            self.payee_rewrites.push(e);
                        } else {
                            self.account_rewrites.push(e);
                        }
                    }
                }
                return Ok(());
            }
            "alias" => return self.alias_directive(a, dl),
            "apply" => return self.apply_directive(a, dl),
            "assert" => {
                let v = calc(a).map_err(|b| dx(dl, b))?;
                match v.to_bool() {
                    Ok(true) => {}
                    Ok(false) => return Err(de(dl, &format!("Assertion failed: {}", a))),
                    Err(m) => return Err(de(dl, &m)),
                }
                return Ok(());
            }
            "bucket" => return self.bucket_directive(a, dl),
            "check" => {
                let v = calc(a).map_err(|b| dx(dl, b))?;
                match v.to_bool() {
                    Ok(true) => {}
                    Ok(false) => self.dir_warn(path, dl, &format!("Check failed: {}", a)),
                    Err(m) => return Err(de(dl, &m)),
                }
                return Ok(());
            }
            "comment" | "test" => {
                let mut k = i + 1;
                while k < lines.len() {
                    let t = rtrim(lines[k]);
                    k += 1;
                    if t.starts_with("end comment") || t.starts_with("end test") {
                        break;
                    }
                }
                *j = k;
                return Ok(());
            }
            "commodity" => {
                let mut k = i + 1;
                let r = self.commodity_directive(a, lines, &mut k, dl);
                *j = k;
                return r;
            }
            "def" | "define" | "expr" | "eval" => {
                calc(a).map_err(|b| dx(dl, b))?;
                return Ok(());
            }
            "end" => return self.end_directive(arg, dl),
            "include" => return self.include_directive(a, path, depth, dl),
            "import" => return Err(de(dl, "'import' directive seen, but Python support is missing")),
            "python" => return Err(de(dl, "'python' directive seen, but Python support is missing")),
            "payee" => {
                let mut k = i + 1;
                let r = self.payee_directive(a, lines, &mut k);
                *j = k;
                return r;
            }
            "tag" => {
                let mut k = i + 1;
                let r = self.tag_directive(a, lines, &mut k);
                *j = k;
                return r;
            }
            "value" => {
                parse_only(a).map_err(|b| dx(dl, b))?;
                return Ok(());
            }
            "year" => return self.year_directive(a, dl),
            _ => {}
        }
        // legacy single-character directives
        let rest = l.get(1..).unwrap_or("");
        match l.chars().next() {
            Some('i') | Some('I') | Some('o') | Some('O') => {
                let ctx = crate::timelog::ClockCtx { path, line_no: dl, lines, index: i };
                crate::timelog::clock_line(self, l, &ctx).map_err(|m| de(dl, &m))
            }
            Some('h') | Some('b') => Ok(()),
            Some('A') => self.bucket_directive(skip_ws(rest), dl),
            Some('C') => self.conversion_directive(l, dl),
            Some('D') => {
                let t = skip_ws(rest);
                match Amount::parse(t, 0) {
                    Ok((amt, used)) => {
                        if !amt.has_commodity() {
                            // PARSE_APPLY_STYLE_TO_BARE: the separators of a bare amount go to the null commodity.
                            // Read them off a throw-away commodity that learns the style from the same text.
                            let number = t.get(..used).unwrap_or(t).trim_end();
                            if let Ok((probe, _)) = Amount::parse(&format!("{} \u{7}style", number), 0) {
                                let numeric = F_THOUSANDS | F_DECIMAL_COMMA | F_APOSTROPHE;
                                add_comm_flags(0, comm_flags(probe.comm) & numeric);
                                // forget the throw-away commodity again
                                with_pool(|p| {
                                    if p.comms.len() == probe.comm + 1 {
                                        p.comms.pop();
                                        p.by_name.remove("\u{7}style");
                                    }
                                });
                            }
                        }
                        let _ = crate::commodity::set_default_commodity(&amt);
                        Ok(())
                    }
                    Err(m) => Err(de(dl, &m)),
                }
            }
            Some('N') => {
                let t = skip_ws(rest);
                let mut p = 0;
                let sym = parse_symbol_at(t.as_bytes(), &mut p).map_err(|m| de(dl, &m))?;
                let id = find_or_create_comm(&sym);
                add_comm_flags(id, F_NOMARKET | F_KNOWN);
                Ok(())
            }
            Some('P') => match self.parse_price(skip_ws(rest)) {
                Ok(()) => Ok(()),
                Err(m) => Err(de(dl, &m)),
            },
            Some('Y') => {
                if rest.is_empty() {
                    return Err(de(dl, "Directive 'Y' requires an argument"));
                }
                self.year_directive(rest, dl)
            }
            _ => Err(de(dl, &format!("Unrecognized source line '{}'", l))),
        }
    }

    fn year_directive(&mut self, text: &str, dl: usize) -> R {
        let t = skip_ws(text);
        match parse_year(t) {
            Some(y) => {
                YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = Some(y));
                Ok(())
            }
            None => Err(de(dl, &format!("Argument '{}' not a valid year", t))),
        }
    }

    fn bucket_directive(&mut self, text: &str, dl: usize) -> R {
        let master = top_prefix();
        let (_, full) = self.reg_account(skip_ws(text), &master, true).map_err(|m| de(dl, &m))?;
        self.bucket = Some(full);
        Ok(())
    }

    fn conversion_directive(&mut self, l: &str, dl: usize) -> R {
        let rest = &l[1..];
        if let Some(p) = rest.find('=') {
            let (ls, rs) = (&rest[..p], &rest[p + 1..]);
            let (larger, _) = Amount::parse(ls, PARSE_NO_REDUCE).map_err(|m| de(dl, &m))?;
            let (smaller, _) = Amount::parse(rs, PARSE_NO_REDUCE).map_err(|m| de(dl, &m))?;
            let number = |a: &Amount| {
                let mut n = a.clone();
                n.set_comm(0);
                n
            };
            if larger.has_commodity() && smaller.has_commodity() {
                if let Ok(per_unit) = smaller.div(&number(&larger)) {
                    add_price(larger.comm, DateTime { date: Date::new(1970, 1, 1), secs: 0 }, per_unit);
                }
            }
            // amount_t::parse_conversion
            let (mut larger, mut smaller) = (larger, smaller);
            if !larger.is_realzero() {
                let n = number(&larger);
                if let (Ok(s), Ok(l)) = (smaller.div(&n), larger.div(&n)) {
                    smaller = s;
                    larger = l;
                }
            }
            larger = larger.mul(&number(&smaller));
            if larger.has_commodity() && smaller.has_commodity() {
                let (lc, sc) = (larger.comm, smaller.comm);
                let (links_small, links_large) = CONV.with(|c| {
                    let c = c.borrow();
                    (c.smaller.clone(), c.larger.clone())
                });
                let mut cur = sc;
                while let Some(s) = links_small.get(&cur) {
                    if s.comm == lc {
                        return Err(de(dl, "Commodity conversion would create a cycle"));
                    }
                    cur = s.comm;
                }
                let mut cur = lc;
                while let Some(l) = links_large.get(&cur) {
                    if l.comm == sc {
                        return Err(de(dl, "Commodity conversion would create a cycle"));
                    }
                    cur = l.comm;
                }
            }
            if larger.has_commodity() {
                add_comm_flags(larger.comm, comm_flags(smaller.comm) | F_NOMARKET);
                CONV.with(|c| c.borrow_mut().smaller.insert(larger.comm, smaller.clone()));
            }
            if smaller.has_commodity() {
                CONV.with(|c| c.borrow_mut().larger.insert(smaller.comm, larger.clone()));
            }
        }
        Ok(())
    }

    fn alias_directive(&mut self, a: &str, dl: usize) -> R {
        if let Some(p) = a.find('=') {
            let name = a[..p].trim_end_matches(is_sp);
            let target = skip_ws(&a[p + 1..]);
            let master = top_prefix();
            let full = join_name(&master, target);
            find_checked(self, &full, true).map_err(|m| de(dl, &m))?;
            self.account_alias(name, &full, dl)?;
        }
        Ok(())
    }

    fn account_alias(&mut self, alias: &str, full: &str, dl: usize) -> R {
        let alias = alias.trim();
        if alias == full {
            return Err(de(dl, &format!("Illegal alias {}={}", alias, full)));
        }
        self.set_alias(alias, full);
        Ok(())
    }

    fn account_body(&mut self, name: &str, master: &str, outer: usize, lines: &[&str], k: &mut usize, dl: usize) -> R {
        let (_, full) = self.reg_account(skip_ws(name), master, true).map_err(|m| de(dl, &m))?;
        self.account_decls.entry(full.clone()).or_default();
        let mut exprs: Vec<(String, bool)> = vec![];
        loop {
            let raw = match lines.get(*k) {
                Some(r) => *r,
                None => break,
            };
            let ind = raw.bytes().take_while(|b| *b == b' ' || *b == b'\t').count();
            if ind == 0 || ind <= outer {
                break;
            }
            *k += 1;
            let ln = *k;
            let q = skip_ws(rtrim(raw));
            if q.is_empty() {
                break;
            }
            if q.starts_with(|ch| matches!(ch, ';' | '#' | '*' | '|')) {
                let body = skip_ws(&q[1..]);
                let mut tags = vec![];
                parse_tags(body, &mut tags);
                self.account_decls.entry(full.clone()).or_default().tags.extend(tags);
                continue;
            }
            let (kw, b) = split_elem(q);
            if b.is_none() && kw != "default" {
                return Err(de(ln, &format!("Account directive '{}' requires an argument", kw)));
            }
            let b = b.unwrap_or("");
            match kw {
                "alias" => {
                    self.account_alias(b, &full, ln)?;
                    self.account_decls.entry(full.clone()).or_default().aliases.push(b.trim().to_string());
                }
                "payee" => {
                    self.account_decls.entry(full.clone()).or_default().payee_masks.push(b.trim().to_string());
                }
                "value" => {
                    parse_only(b).map_err(|t| dx(ln, t))?;
                }
                "default" => {
                    self.account_decls.entry(full.clone()).or_default().default = true;
                    self.bucket = Some(full.clone());
                }
                "account" => {
                    self.account_body(b, &full, ind, lines, k, ln)?;
                }
                "assert" | "check" => {
                    parse_only(b).map_err(|t| dx(ln, t))?;
                    exprs.push((b.to_string(), kw == "assert"));
                }
                "eval" | "expr" => {
                    calc(b).map_err(|t| dx(ln, t))?;
                }
                "note" => {
                    self.account_decls.entry(full.clone()).or_default().note = Some(b.to_string());
                }
                _ => {}
            }
        }
        if !exprs.is_empty() {
            let d = self.account_decls.entry(full.clone()).or_default();
            for (e, is_assert) in exprs {
                if is_assert {
                    d.assert_exprs.push(e);
                } else {
                    d.check_exprs.push(e);
                }
            }
        }
        Ok(())
    }

    fn payee_directive(&mut self, a: &str, lines: &[&str], k: &mut usize) -> R {
        let payee = a.to_string();
        while let Some(raw) = lines.get(*k) {
            if !(raw.starts_with(' ') || raw.starts_with('\t')) {
                break;
            }
            *k += 1;
            let ln = *k;
            let q = skip_ws(rtrim(raw));
            if q.is_empty() {
                break;
            }
            let (kw, b) = split_elem(q);
            let b = match b {
                Some(b) => b,
                None => return Err(de(ln, &format!("Payee directive '{}' requires an argument", kw))),
            };
            match kw {
                "alias" => self.payee_aliases.push((b.trim().to_string(), payee.clone())),
                "uuid" => {
                    let u = b.trim().to_string();
                    if let Some(e) = self.payee_uuids.iter_mut().find(|(k2, _)| *k2 == u) {
                        e.1 = payee.clone();
                    } else {
                        self.payee_uuids.push((u, payee.clone()));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn commodity_directive(&mut self, a: &str, lines: &[&str], k: &mut usize, dl: usize) -> R {
        let mut p = 0;
        let sym = parse_symbol_at(skip_ws(a).as_bytes(), &mut p).map_err(|m| de(dl, &m))?;
        let id = find_or_create_comm(&sym);
        if self.strict || self.pedantic {
            add_comm_flags(id, F_KNOWN);
        }
        while let Some(raw) = lines.get(*k) {
            if !(raw.starts_with(' ') || raw.starts_with('\t')) {
                break;
            }
            *k += 1;
            let ln = *k;
            let q = skip_ws(rtrim(raw));
            if q.is_empty() {
                break;
            }
            let (kw, b) = split_elem(q);
            if b.is_none() && kw != "nomarket" && kw != "default" {
                return Err(de(ln, &format!("Commodity directive '{}' requires an argument", kw)));
            }
            if let Err(crate::err::Failure::Msg(m)) = crate::commodity::apply_commodity_subdirective(id, kw, b.unwrap_or("")) {
                return Err(dx(ln, m));
            }
        }
        Ok(())
    }

    fn tag_directive(&mut self, a: &str, lines: &[&str], k: &mut usize) -> R {
        self.add_tag_decl(a);
        while let Some(raw) = lines.get(*k) {
            if !(raw.starts_with(' ') || raw.starts_with('\t')) {
                break;
            }
            *k += 1;
            let ln = *k;
            let q = skip_ws(rtrim(raw));
            if q.is_empty() {
                break;
            }
            let (kw, b) = split_elem(q);
            if kw == "assert" || kw == "check" {
                let b = match b {
                    Some(b) => b,
                    None => return Err(de(ln, "basic_string: construction from null is not valid")),
                };
                parse_only(b).map_err(|t| dx(ln, t))?;
                self.tag_checks.push((a.to_string(), b.to_string(), kw == "assert"));
            }
        }
        Ok(())
    }

    fn apply_directive(&mut self, a: &str, dl: usize) -> R {
        let (kw, b) = split_elem(a);
        let b = match b {
            Some(b) => b,
            None => return Err(de(dl, &format!("Directive 'apply {}' requires an argument", kw))),
        };
        match kw {
            "account" => {
                let master = top_prefix();
                let full = join_name(&master, b);
                find_checked(self, &full, false).map_err(|m| de(dl, &m))?;
                STACK.with(|s| s.borrow_mut().push(Apply { label: "account", val: Val::Account(full) }));
            }
            "tag" => {
                let mut tag = b.trim().to_string();
                if !tag.contains(':') {
                    self.add_tag_decl(&tag);
                    tag = format!(":{}:", tag);
                } else if tag.starts_with(':') {
                    let mut inner = tag[1..].to_string();
                    if inner.ends_with(':') {
                        inner.pop();
                    }
                    for n in inner.split(':') {
                        let n = n.trim();
                        if !n.is_empty() {
                            self.add_tag_decl(n);
                        }
                    }
                } else {
                    let name = tag[..tag.find(':').unwrap_or(tag.len())].trim().to_string();
                    if !name.is_empty() {
                        self.add_tag_decl(&name);
                    }
                }
                STACK.with(|s| s.borrow_mut().push(Apply { label: "tag", val: Val::Tag(tag) }));
            }
            "fixed" | "rate" => {
                let t = b.trim();
                let (symbol, price_text) = match split_elem(t) {
                    (s, Some(p)) => (s, p),
                    _ => return Err(de(dl, "Error in fixed directive")),
                };
                let (price, _) = Amount::parse(price_text, PARSE_NO_MIGRATE).map_err(|m| de(dl, &m))?;
                if price.has_commodity() {
                    // the price's commodity learns its precision from the price when nothing else set it
                    let pc = price.comm;
                    if comm_precision(pc) == 0 && comm_flags(pc) & (F_KNOWN | F_NO_MIGRATE) == 0 {
                        set_comm_precision(pc, price.prec);
                        add_comm_flags(pc, F_PREC_FROM_PRICE);
                    }
                }
                let id = find_or_create_comm(symbol);
                if price.has_commodity() && comm_base(price.comm) == comm_base(id) {
                    return Err(de(dl, &format!("A price directive may not use the same commodity for both source and price: {}", symbol)));
                }
                add_comm_flags(id, F_KNOWN);
                STACK.with(|s| s.borrow_mut().push(Apply { label: "fixed", val: Val::Fixed(id, price) }));
            }
            "year" => {
                let t = skip_ws(b);
                match parse_year(t) {
                    Some(y) => {
                        let saved = YEAR_DIRECTIVE.with(|v| *v.borrow());
                        STACK.with(|s| s.borrow_mut().push(Apply { label: "year", val: Val::Year(saved) }));
                        YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = Some(y));
                    }
                    None => return Err(de(dl, &format!("Argument '{}' not a valid year", t))),
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn end_directive(&mut self, arg: Option<&str>, dl: usize) -> R {
        let name = match arg {
            Some(k) => split_elem(k).1.unwrap_or("").to_string(),
            None => String::new(),
        };
        let b = base();
        let top: Option<Apply> = STACK.with(|s| {
            let s = s.borrow();
            if s.len() > b {
                s.last().cloned()
            } else {
                None
            }
        });
        let top = match top {
            Some(t) => t,
            None => {
                return Err(if name.is_empty() {
                    de(dl, "'end' or 'end apply' found, but no enclosing 'apply' directive")
                } else {
                    de(dl, &format!("'end apply {}' found, but no enclosing 'apply' directive", name))
                });
            }
        };
        if !name.is_empty() && name != top.label {
            return Err(de(dl, &format!("'end apply {}' directive does not match 'apply {}' directive", name, top.label)));
        }
        if let Val::Year(y) = top.val {
            YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = y);
        }
        STACK.with(|s| {
            s.borrow_mut().pop();
        });
        Ok(())
    }

    fn include_directive(&mut self, a: &str, path: &str, depth: usize, dl: usize) -> R {
        if depth > 100 {
            return Err(de(dl, "Maximum include depth exceeded (100)"));
        }
        let mut line = a;
        if line.len() >= 2 && (line.starts_with('"') || line.starts_with('\'')) && line.as_bytes()[line.len() - 1] == line.as_bytes()[0] {
            line = &line[1..line.len() - 1];
        }
        let cwd = std::env::current_dir().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let filename = if line.starts_with('/') || line.starts_with('\\') || line.starts_with('~') {
            line.to_string()
        } else {
            let parent = match path.rfind('/') {
                Some(0) => "/".to_string(),
                Some(p) => path[..p].to_string(),
                None => String::new(),
            };
            if parent.is_empty() {
                join_path(&cwd, line)
            } else {
                join_path(&parent, line)
            }
        };
        let mut filename = filename;
        if filename.starts_with('~') {
            let home = std::env::var("HOME").unwrap_or_default();
            if filename == "~" || filename.starts_with("~/") {
                filename = format!("{}{}", home, &filename[1..]);
            }
        }
        let filename = lexically_normal(&filename);
        let (basedir, comps): (String, Vec<String>) = if let Some(rel) = filename.strip_prefix('/') {
            ("/".to_string(), rel.split('/').map(|s| s.to_string()).collect())
        } else {
            (".".to_string(), filename.split('/').map(|s| s.to_string()).collect())
        };
        let mut matched: Vec<String> = vec![];
        expand_glob(&basedir, &comps, 0, &mut matched);
        let mut found = false;
        for m in matched {
            let m = if basedir == "." { m.strip_prefix("./").unwrap_or(&m).to_string() } else { m };
            if m == path {
                continue;
            }
            let text = match std::fs::read(&m) {
                Ok(b) => String::from_utf8_lossy(&b).to_string(),
                Err(_) => {
                    found = true;
                    continue;
                }
            };
            let before = self.errors.len();
            let saved_year = YEAR_DIRECTIVE.with(|v| *v.borrow());
            let len = STACK.with(|s| s.borrow().len());
            BASES.with(|b| b.borrow_mut().push(len));
            crate::timelog::push_file();
            self.parse_file_text(&text, &m, depth + 1);
            crate::timelog::pop_file();
            BASES.with(|b| {
                b.borrow_mut().pop();
            });
            STACK.with(|s| s.borrow_mut().truncate(len));
            YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = saved_year);
            for e in self.errors.iter_mut().skip(before) {
                *e = format!("In file included from \"{}\", line {}:\n{}", path, dl, e);
            }
            found = true;
        }
        if !found {
            return Err(de(dl, &format!("File to include was not found: {}", filename)));
        }
        Ok(())
    }
}
