// Journal data model, text parser and transaction finalizer.
use crate::amount::*;
use crate::times::*;
use crate::value::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Uncleared,
    Cleared,
    Pending,
}

#[derive(Clone, Debug)]
pub struct Post {
    pub xact: usize,
    pub account: usize,
    pub amount: Option<Amount>,
    pub cost: Option<Amount>,
    pub state: Option<State>,
    pub virt: u8, // 0 real, 1 virtual, 2 balanced virtual
    pub date: Option<Date>,
    pub aux: Option<Date>,
    pub note: String,
    pub tags: Vec<(String, String)>,
    pub generated: bool,
    pub cost_calculated: bool,
    /// Extra per-post data. Fields may only be ADDED (with a Default value), never renamed.
    pub ext: PostExt,
}

/// Where an item came from (for error context and `--debug`/`xact`/source lookups).
#[derive(Clone, Debug, Default)]
pub struct SourcePos {
    pub path: String,
    pub line: usize,
    pub end_line: usize,
}

#[derive(Clone, Debug, Default)]
pub struct PostExt {
    pub pos: Option<SourcePos>,
    /// `= AMOUNT` balance assignment / assertion amount
    pub assigned: Option<Amount>,
    pub assertion: Option<Amount>,
    /// automated-transaction origin (xact.cc), `--related`/`generated` support
    pub from_auto: bool,
    /// timelog entry (`i`/`o`) data
    pub checkin: Option<DateTime>,
    pub checkout: Option<DateTime>,
    /// the amount was inferred (POST_CALCULATED): `print` leaves it out
    pub calculated: bool,
    /// the cost was written `@@ total` (POST_COST_IN_FULL)
    pub cost_in_full: bool,
    /// the note came from its own line after the posting (ITEM_NOTE_ON_NEXT_LINE)
    pub note_on_next_line: bool,
    /// The amount was written as a parenthesised value expression: its text (including the parens).
    /// In an automated/periodic xact the expression is kept unevaluated and `amount` is None.
    pub amount_expr: Option<String>,
    /// `@ (…)` / `@@ (…)`: the cost was a value expression, its text
    pub cost_expr: Option<String>,
    /// the cost as written, before the xact balancing may change `cost` (POST_COST_VIRTUAL etc.)
    pub given_cost: Option<Amount>,
    /// `(@)` / `(@@)`: virtual cost (POST_COST_VIRTUAL)
    pub cost_virtual: bool,
    /// `@ =COST`: fixated cost (POST_COST_FIXATED)
    pub cost_fixated: bool,
    /// the amount carried its own lot annotation (POST_AMOUNT_USER_ANNOTATED / _USER_DATE)
    pub amount_user_annotated: bool,
    pub amount_user_date: bool,
    /// payee set by a `Payee:` tag on the posting
    pub payee: Option<String>,
    /// `<Account>` (POST_DEFERRED)
    pub deferred: bool,
    /// tag keys that were not written in a note (added by `apply tag`); `print` skips the others
    pub plain_tags: Vec<String>,
    /// sequence number of the item within the parse (position_t::sequence)
    pub sequence: usize,
}

#[derive(Clone, Debug, Default)]
pub struct XactExt {
    /// the note came from its own line after the header (ITEM_NOTE_ON_NEXT_LINE)
    pub note_on_next_line: bool,
    pub pos: Option<SourcePos>,
    /// `Y`/`apply` context in effect when parsed: apply account prefix, tag, etc.
    pub applied_account: Option<String>,
    /// texts of the `apply tag` entries in effect (most recent first)
    pub applied_tags: Vec<String>,
    /// the code is set even though it is empty (timelog xacts print `()`)
    pub code_present: bool,
    /// tag keys not written in a note (added by `apply tag`)
    pub plain_tags: Vec<String>,
    pub sequence: usize,
}

/// `= PREDICATE` automated transaction: template posts get added to matching xacts.
/// Template posts keep an unevaluated `(expr)` amount in `ext.amount_expr` (amount None).
#[derive(Clone, Debug, Default)]
pub struct AutoXact {
    pub predicate: String,
    pub posts: Vec<Post>,
    pub note: String,
    pub tags: Vec<(String, String)>,
    pub pos: Option<SourcePos>,
    /// `= NAME :: predicate`
    pub name: Option<String>,
    /// `= NAME disable` was seen (default false = enabled)
    pub disabled: bool,
    /// indented `assert`/`check`/`expr`/`eval` lines: (expression text, 'a' | 'c' | 'e')
    pub check_exprs: Vec<(String, char)>,
    pub note_on_next_line: bool,
    /// note lines (deferred tags): (template post the line followed, or None for the header, text)
    pub deferred: Vec<(Option<usize>, String)>,
    /// the source lines of the definition (for error context)
    pub src: Vec<String>,
}

/// `~ PERIOD` periodic transaction (used by --budget and --forecast).
#[derive(Clone, Debug, Default)]
pub struct PeriodXact {
    pub period: String,
    pub payee: String,
    pub posts: Vec<Post>,
    pub note: String,
    pub tags: Vec<(String, String)>,
    pub pos: Option<SourcePos>,
}

/// Declarations attached to an account by the `account` directive.
#[derive(Clone, Debug, Default)]
pub struct AccountDecl {
    pub note: Option<String>,
    pub aliases: Vec<String>,
    pub payee_masks: Vec<String>,
    pub default: bool,
    pub assert_exprs: Vec<String>,
    pub check_exprs: Vec<String>,
    pub eval_exprs: Vec<String>,
    pub tags: Vec<(String, String)>,
}

/// `apply ...` scope entries active during parsing (account prefix, tag, fixed, rate...).
#[derive(Clone, Debug)]
pub enum ApplyScope {
    Account(String),
    Tag(String),
    Year(i32),
    Other(String, String),
}

#[derive(Clone, Debug)]
pub struct Xact {
    pub date: Date,
    pub aux: Option<Date>,
    pub state: State,
    pub code: String,
    pub payee: String,
    pub note: String,
    pub tags: Vec<(String, String)>,
    pub posts: Vec<usize>,
    /// Extra per-xact data. Fields may only be ADDED (with a Default value).
    pub ext: XactExt,
}

#[derive(Clone, Debug)]
pub struct Account {
    pub name: String,
    pub full: String,
    pub parent: Option<usize>,
    pub declared: bool,
    pub posts: Vec<usize>,
    pub children: Vec<usize>,
}

#[derive(Default, Clone)]
pub struct Journal {
    pub accounts: Vec<Account>,
    pub acct_map: HashMap<String, usize>,
    pub xacts: Vec<Xact>,
    pub posts: Vec<Post>,
    pub aliases: Vec<(String, String)>,
    pub payees_declared: Vec<String>,
    pub commodities_declared: Vec<String>,
    pub errors: Vec<String>,
    pub permissive: bool,
    pub pedantic: bool,
    pub strict: bool,
    // ---- Shared, pre-declared state. Fields may only be ADDED (with a Default value). ----
    pub auto_xacts: Vec<AutoXact>,
    pub period_xacts: Vec<PeriodXact>,
    pub account_decls: HashMap<String, AccountDecl>,
    pub tag_decls: Vec<String>,
    /// `define NAME=EXPR` / `eval` bindings
    pub defines: Vec<(String, String)>,
    /// payee alias rules from the `payee` directive: (alias regex, canonical payee)
    pub payee_aliases: Vec<(String, String)>,
    /// `bucket ACCOUNT` / `A ACCOUNT` default balancing account
    pub bucket: Option<String>,
    /// `N`/`D` directives: default commodity text for `D`
    pub default_commodity: Option<String>,
    /// source files read, in order (for `stats`)
    pub sources: Vec<String>,
    // ---- filled by directives.rs / timelog.rs ----
    /// `payee X` + `uuid U`: (uuid, payee)
    pub payee_uuids: Vec<(String, String)>,
    /// `payee-rewrite PATTERN REPLACEMENT` / `account-rewrite PATTERN REPLACEMENT`
    pub payee_rewrites: Vec<(String, String)>,
    pub account_rewrites: Vec<(String, String)>,
    /// `tag NAME` + `assert EXPR` / `check EXPR`: (tag, expression, is_assert)
    pub tag_checks: Vec<(String, String, bool)>,
    /// `--time-round` in seconds (0 = off) and `--day-break` for timelog entries
    pub time_round: i64,
    pub day_break: bool,
    /// `apply account/tag/year/...` entries in effect, outermost first (the parser reads them)
    pub apply_stack: Vec<ApplyScope>,
    /// files being parsed (outermost first): (path, line now being read), for `In file included from`
    pub file_stack: Vec<(String, usize)>,
    /// warnings printed while parsing: (number of `errors` that existed then, full text)
    pub warnings: Vec<(usize, String)>,
    /// running position_t::sequence counter
    pub sequence: usize,
}

pub fn line_context(line: &str, pos: usize, end_pos: usize) -> String {
    let mut s = format!("  {}\n", line);
    if pos != 0 {
        s.push_str("  ");
        for _ in 0..pos {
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
    s
}

struct PErr {
    ctx: String,
    msg: String,
    line: usize,
}

impl Journal {
    pub fn find_account(&mut self, name: &str, declared: bool) -> usize {
        if let Some(&i) = self.acct_map.get(name) {
            if declared {
                self.accounts[i].declared = true;
            }
            return i;
        }
        let (parent, short) = match name.rfind(':') {
            Some(p) => (Some(self.find_account(&name[..p], false)), name[p + 1..].to_string()),
            None => (None, name.to_string()),
        };
        let idx = self.accounts.len();
        self.accounts.push(Account { name: short, full: name.to_string(), parent, declared, posts: vec![], children: vec![] });
        self.acct_map.insert(name.to_string(), idx);
        if let Some(p) = parent {
            self.accounts[p].children.push(idx);
        }
        idx
    }

    pub fn expand_alias(&self, name: &str) -> String {
        for (k, v) in &self.aliases {
            if k == name {
                return v.clone();
            }
        }
        if let Some(p) = name.find(':') {
            for (k, v) in &self.aliases {
                if k == &name[..p] {
                    return format!("{}{}", v, &name[p..]);
                }
            }
        }
        name.to_string()
    }
    /// Warnings and errors in the order the original printed them.
    pub fn diag_text(&self) -> String {
        let mut s = String::new();
        let mut wi = 0;
        for (i, e) in self.errors.iter().enumerate() {
            while wi < self.warnings.len() && self.warnings[wi].0 <= i {
                s.push_str(&self.warnings[wi].1);
                wi += 1;
            }
            s.push_str(e);
        }
        while wi < self.warnings.len() {
            s.push_str(&self.warnings[wi].1);
            wi += 1;
        }
        s
    }

    /// Warning text of `context.warning(...)`: `Warning: "path", line N: message`.
    pub fn warn_at(&mut self, path: &str, line: usize, msg: &str) {
        let t = format!("Warning: \"{}\", line {}: {}\n", path, line, msg);
        self.warnings.push((self.errors.len(), t));
    }

    /// `top_account()`: the account prefix the `apply account` stack gives.
    fn top_prefix(&self) -> String {
        let mut s = String::new();
        s.push_str(&crate::directives::top_prefix());
        s
    }

    fn push_parse_error(&mut self, rd: &Rd, e: Pe) {
        let mut s = String::new();
        let n = self.file_stack.len();
        for (k, (pp, ll)) in self.file_stack.iter().enumerate() {
            if k + 1 < n {
                s.push_str(&format!("In file included from \"{}\", line {}:\n", pp, ll));
            }
        }
        s.push_str(&format!("While parsing file \"{}\", line {}:\n", rd.path, rd.next));
        s.push_str(&e.ctx);
        s.push_str(&format!("Error: {}\n", e.msg));
        self.errors.push(s);
    }

    /// textual.cc `instance_t::parse`: read `text` (the file `path`) line by line.
    pub fn parse_file_text(&mut self, text: &str, path: &str, depth: usize) {
        let mut raw: Vec<&str> = text.split('\n').collect();
        let final_newline = raw.last() == Some(&"");
        if final_newline {
            raw.pop();
        }
        let mut rd = Rd { raw, next: 0, path: path.to_string(), final_newline };
        self.file_stack.push((path.to_string(), 0));
        let mut error_flag = false;
        while rd.next < rd.raw.len() && !rd.raw[rd.next].starts_with('^') {
            if let Some(top) = self.file_stack.last_mut() {
                top.1 = rd.next;
            }
            if let Err(e) = self.read_next_directive(&mut rd, &mut error_flag, depth) {
                error_flag = true;
                self.push_parse_error(&rd, e);
            }
        }
        crate::directives::finish_file(self);
        self.file_stack.pop();
    }

    fn read_next_directive(&mut self, rd: &mut Rd, error_flag: &mut bool, depth: usize) -> Result<(), Pe> {
        let line_idx = rd.next;
        let line = rd.read();
        if let Some(top) = self.file_stack.last_mut() {
            top.1 = rd.next;
        }
        if line.is_empty() {
            return Ok(());
        }
        let c = match line.chars().next() {
            Some(c) => c,
            None => return Ok(()),
        };
        if !(c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\x0b' || c == '\x0c') {
            *error_flag = false;
        }
        match c {
            ' ' | '\t' => {
                if !*error_flag {
                    return Err(Pe::msg("Unexpected whitespace at beginning of line"));
                }
                Ok(())
            }
            ';' | '#' | '%' | '*' | '|' => Ok(()),
            '0'..='9' => self.xact_directive(rd, &line, line_idx),
            '=' => self.automated_xact_directive(rd, &line, line_idx),
            '~' => self.period_xact_directive(rd, &line, line_idx),
            _ => {
                let mut j = rd.next;
                let mut subs: Vec<&str> = vec![];
                while j < rd.raw.len() && (rd.raw[j].starts_with(' ') || rd.raw[j].starts_with('\t')) {
                    subs.push(rd.raw[j]);
                    j += 1;
                }
                let (word, arg) = match line.find(|c: char| c == ' ' || c == '\t') {
                    Some(p) => (&line[..p], line[p..].trim()),
                    None => (&line[..], ""),
                };
                let word = word.trim_start_matches(|c| c == '!' || c == '@');
                let lines: Vec<&str> = rd.raw.clone();
                let path = rd.path.clone();
                let err = self.handle_directive(&line, c, word, arg, &subs, &lines, line_idx, &mut j, &path, depth);
                let consumed_to = j.max(line_idx + 1);
                if let Some(m) = err {
                    // the error is reported at the line the directive was on
                    let saved = rd.next;
                    rd.next = line_idx + 1;
                    let pe = Pe::msg(&m);
                    self.push_parse_error(rd, pe);
                    rd.next = saved;
                    *error_flag = true;
                }
                rd.next = consumed_to.max(rd.next);
                Ok(())
            }
        }
    }

    pub fn parse_price(&mut self, arg: &str) -> Result<(), String> {
        // date [time] symbol price (commodity pool owns the details)
        crate::pool::parse_price_line(arg)
    }

    // ---- notes, tags -----------------------------------------------------------------------

    /// `metadata_t::set_tag`: keys compare case-insensitively; an existing key keeps its value
    /// unless `overwrite`.
    fn set_tag(tags: &mut Vec<(String, String)>, key: &str, val: &str, overwrite: bool) {
        for t in tags.iter_mut() {
            if t.0.eq_ignore_ascii_case(key) {
                if overwrite {
                    t.1 = val.to_string();
                }
                return;
            }
        }
        tags.push((key.to_string(), val.to_string()));
    }

    /// `metadata_t::parse_metadata_tags`
    fn parse_metadata_tags(p: &str, overwrite: bool, tags: &mut Vec<(String, String)>) {
        let p = p.trim_start_matches(|c| c == ' ' || c == '\t' || c == ';');
        if !p.contains(':') {
            return;
        }
        let b = p.as_bytes();
        let mut pos = 0usize;
        let mut first = true;
        while pos < b.len() {
            while pos < b.len() && (b[pos] == b' ' || b[pos] == b'\t') {
                pos += 1;
            }
            if pos >= b.len() {
                break;
            }
            let mut end = pos;
            while end < b.len() && b[end] != b' ' && b[end] != b'\t' {
                end += 1;
            }
            let token = &p[pos..end];
            let tb = token.as_bytes();
            if tb.len() < 2 {
                pos = end;
                continue;
            }
            if tb[0] == b':' && tb[tb.len() - 1] == b':' {
                for name in token[1..token.len() - 1].split(':') {
                    if !name.is_empty() {
                        Journal::set_tag(tags, name, "", overwrite);
                    }
                }
            } else if first && tb[tb.len() - 1] == b':' {
                let mut index = 1;
                let mut by_value = false;
                if tb[tb.len() - 2] == b':' {
                    by_value = true;
                    index = 2;
                }
                let tag = &token[..token.len() - index];
                let field = p[end..].trim_matches(|c| c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\x0b' || c == '\x0c');
                let mut val = field.to_string();
                if by_value {
                    // `Key:: expression`: the value is the expression's result
                    if let Ok(n) = crate::expr::parse(field) {
                        struct S;
                        impl crate::expr::Scope for S {
                            fn lookup(&self, _n: &str) -> Option<Value> {
                                None
                            }
                            fn call(&self, n: &str, a: &[Value]) -> Option<Result<Value, String>> {
                                crate::functions::call_builtin(n, a)
                            }
                        }
                        if let Ok(v) = crate::expr::evaluate(&n, &S) {
                            val = v.to_str();
                        }
                    }
                }
                Journal::set_tag(tags, tag, &val, overwrite);
                break;
            }
            first = false;
            pos = end;
        }
    }

    /// `item_t::parse_tags`: `[date]` / `[=auxdate]` plus the metadata tags. Dates found are
    /// returned as (date, aux); the caller stores them.
    fn item_parse_tags(p: &str, overwrite: bool, tags: &mut Vec<(String, String)>) -> Result<(Option<Date>, Option<Date>), String> {
        let mut date = None;
        let mut aux = None;
        let d = p.trim_start_matches(|c| c == ' ' || c == '\t' || c == ';');
        if let Some(bi) = d.find('[') {
            let after = d.as_bytes().get(bi + 1).copied();
            if (matches!(after, Some(c) if c.is_ascii_digit()) || after == Some(b'=')) && !d[..bi].contains(':') {
                if let Some(ei) = d[bi..].find(']') {
                    let inner = &d[bi + 1..bi + ei];
                    if inner.len() < 256 {
                        let mut first = inner;
                        if let Some(eq) = inner.find('=') {
                            first = &inner[..eq];
                            aux = Some(parse_date(&inner[eq + 1..])?);
                        }
                        if !first.is_empty() {
                            date = Some(parse_date(first)?);
                        }
                    }
                }
            }
        }
        Journal::parse_metadata_tags(p, overwrite, tags);
        Ok((date, aux))
    }

    /// `item_t::append_note` for the transaction `x`.
    fn xact_append_note(x: &mut Xact, p: &str, overwrite: bool) -> Result<(), String> {
        if !x.note.is_empty() {
            x.note.push('\n');
        }
        x.note.push_str(p);
        let (d, a) = Journal::item_parse_tags(p, overwrite, &mut x.tags)?;
        if let Some(a) = a {
            x.aux = Some(a);
        }
        if let Some(d) = d {
            x.date = d;
        }
        Ok(())
    }

    fn post_append_note(po: &mut Post, p: &str, overwrite: bool) -> Result<(), String> {
        if !po.note.is_empty() {
            po.note.push('\n');
        }
        po.note.push_str(p);
        let (d, a) = Journal::item_parse_tags(p, overwrite, &mut po.tags)?;
        if let Some(a) = a {
            po.aux = Some(a);
        }
        if let Some(d) = d {
            po.date = Some(d);
        }
        Ok(())
    }

    // ---- registering things the parser sees --------------------------------------------------

    /// `journal_t::register_account` (+ the `apply account` prefix). Err = pedantic failure.
    fn register_account(&mut self, name: &str, path: &str, line: usize) -> Result<usize, String> {
        // account_t::find_account: no empty component (a single trailing `:` is ignored)
        let mut rest = name;
        loop {
            let (first, tail) = match rest.find(':') {
                Some(i) => (&rest[..i], &rest[i + 1..]),
                None => (rest, ""),
            };
            if first.is_empty() {
                return Err("Account name contains an empty sub-account name".to_string());
            }
            if tail.is_empty() {
                break;
            }
            rest = tail;
        }
        let name = name.strip_suffix(':').unwrap_or(name);
        let expanded = self.expand_alias(name);
        let full = if expanded != name {
            expanded
        } else {
            let pre = self.top_prefix();
            if pre.is_empty() {
                name.to_string()
            } else {
                format!("{}:{}", pre, name)
            }
        };
        if self.pedantic || self.strict {
            let known = self.acct_map.get(&full).map_or(false, |&i| self.accounts[i].declared);
            if !known {
                let fb = full.as_bytes();
                let mut tmpl = full.contains("%(");
                if !tmpl {
                    for i in 0..fb.len().saturating_sub(1) {
                        if fb[i] == b'$' && (fb[i + 1].is_ascii_alphabetic() || fb[i + 1] == b'_') {
                            tmpl = true;
                            break;
                        }
                    }
                }
                if !tmpl {
                    if self.pedantic {
                        return Err(format!("Unknown account '{}'", full));
                    }
                    self.warn_at(path, line, &format!("Unknown account '{}'", full));
                }
            }
        }
        Ok(self.find_account(&full, false))
    }

    /// `journal_t::validate_payee` / `translate_payee_name`
    fn translate_payee(&self, name: &str) -> String {
        for (pat, to) in &self.payee_aliases {
            if let Ok(r) = crate::regex::Regex::new(pat, true) {
                if r.is_match(name) {
                    if !to.is_empty() {
                        return to.clone();
                    }
                    break;
                }
            }
        }
        name.to_string()
    }

    fn post_date(&self, pid: usize) -> Date {
        let p = &self.posts[pid];
        p.date.unwrap_or_else(|| self.xacts.get(p.xact).map(|x| x.date).unwrap_or(Date(0)))
    }

    // ---- xact_directive ------------------------------------------------------------------------

    fn xact_directive(&mut self, rd: &mut Rd, header: &str, line_idx: usize) -> Result<(), Pe> {
        let xi = self.xacts.len();
        let first_post = self.posts.len();
        let r = self.parse_xact(rd, header, line_idx, xi);
        let (mut xact, post_ids) = match r {
            Ok(v) => v,
            Err(e) => {
                self.posts.truncate(first_post);
                return Err(e);
            }
        };
        xact.posts = post_ids;
        self.xacts.push(xact);
        if let Err(e) = self.add_xact(rd, xi, line_idx) {
            self.rollback(xi, first_post);
            return Err(e);
        }
        Ok(())
    }

    /// `journal_t::add_xact`: balance, apply automated xacts, check metadata, register posts.
    fn add_xact(&mut self, rd: &Rd, xi: usize, line_idx: usize) -> Result<(), Pe> {
        let line0 = line_idx + 1;
        self.fin(rd, xi, line_idx)?;
        if !self.auto_xacts.is_empty() {
            self.extend_xact_auto(rd, xi, line_idx)?;
        }
        // check_all_metadata: unknown tags under --strict / --pedantic
        if self.strict || self.pedantic {
            let mut items: Vec<(usize, Vec<String>)> = vec![];
            let x = &self.xacts[xi];
            items.push((x.ext.pos.as_ref().map_or(line0, |p| p.line), x.tags.iter().map(|t| t.0.clone()).collect()));
            for &pid in &x.posts {
                let p = &self.posts[pid];
                items.push((p.ext.pos.as_ref().map_or(line0, |q| q.line), p.tags.iter().map(|t| t.0.clone()).collect()));
            }
            for (ln, mut keys) in items {
                keys.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()));
                for k in keys {
                    // journal_t::journal_t pre-registers these built-in tags
                    if !self.tag_decls.iter().any(|d| *d == k) && !["Payee", "payee", "UUID", "Value", "Hash"].contains(&k.as_str()) {
                        if self.pedantic {
                            return Err(Pe::msg(&format!("Unknown metadata tag '{}'", k)));
                        }
                        self.warn_at(&rd.path, ln, &format!("Unknown metadata tag '{}'", k));
                    }
                }
            }
        }
        let pids = self.xacts[xi].posts.clone();
        for pid in pids {
            let ai = self.posts[pid].account;
            self.accounts[ai].posts.push(pid);
        }
        Ok(())
    }

    /// `journal_t::extend_xact`: posting-generating automated xacts first, then assertion-only ones.
    fn extend_xact_auto(&mut self, rd: &Rd, xi: usize, line_idx: usize) -> Result<(), Pe> {
        let autos = self.auto_xacts.clone();
        for generating in [true, false] {
            for ae in &autos {
                if ae.posts.is_empty() == generating {
                    continue;
                }
                if let Err(mut e) = self.extend_one_auto(ae, xi) {
                    // "While applying automated transaction" / "While extending transaction"
                    let block = |what: &str, path: &str, a: usize, b: usize, lines: &[String]| -> String {
                        let mut s = if a != b {
                            format!("While {} from \"{}\", lines {}-{}:\n", what, path, a, b)
                        } else {
                            format!("While {} from \"{}\", line {}:\n", what, path, a)
                        };
                        for l in lines {
                            s.push_str(&format!("> {}\n", l));
                        }
                        s
                    };
                    if let Some(p) = &ae.pos {
                        e.ctx.push_str(&block("applying automated transaction", &p.path, p.line, p.end_line, &ae.src));
                    }
                    let xl = rd.src_lines(line_idx, rd.next);
                    e.ctx.push_str(&block("extending transaction", &rd.path, line_idx + 1, rd.next, &xl));
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    /// `auto_xact_t::extend_xact`
    fn extend_one_auto(&mut self, ae: &AutoXact, xi: usize) -> Result<(), Pe> {
        if ae.disabled {
            return Ok(());
        }
        // a single string: whitespace separates the terms (multiple_args = false)
        let q = match crate::query::parse_query(&[ae.predicate.clone()], false) {
            Ok(qq) => match qq.limit {
                Some(q) => q,
                None => return Ok(()),
            },
            Err(_) => return Ok(()),
        };
        let expr_err = |e: crate::expr::ExprError| Pe { ctx: e.context, msg: e.msg };
        let assertion_only = ae.posts.is_empty();
        let initial: Vec<usize> = self.xacts[xi].posts.clone();
        let xstate = self.xacts[xi].state;
        let mut new_posts: Vec<Post> = vec![];
        // header-level note lines are appended to every matched posting
        let mut note_updates: Vec<(usize, String)> = vec![];
        for &ip in &initial {
            let ipost = self.posts[ip].clone();
            if ipost.generated && !ipost.ext.calculated && !assertion_only {
                continue;
            }
            let matched = crate::query::q_eval(&q, self, &self.posts[ip]).map_err(expr_err)?;
            if !matched {
                continue;
            }
            for (k, text) in &ae.deferred {
                if k.is_none() {
                    note_updates.push((ip, text.clone()));
                }
            }
            let date = ipost.date.unwrap_or(self.xacts[xi].date);
            for (text, kind) in &ae.check_exprs {
                let node = crate::expr::parse(text).map_err(expr_err)?;
                let sc = crate::report::PostScope { j: self, p: &self.posts[ip], date, depth: None };
                let v = crate::expr::evaluate(&node, &sc).map_err(expr_err)?;
                if *kind == 'e' {
                    continue;
                }
                if !v.to_bool().unwrap_or(false) {
                    if *kind == 'a' {
                        return Err(Pe::msg(&format!("Transaction assertion failed: {}", text)));
                    }
                    let (xp, xl) = match &self.xacts[xi].ext.pos {
                        Some(p) => (p.path.clone(), p.line),
                        None => (String::new(), 0),
                    };
                    let tail = match &ae.pos {
                        Some(p) => format!("\n  (check expression at \"{}\", line {})", p.path, p.line),
                        None => String::new(),
                    };
                    self.warn_at(&xp, xl, &format!("Transaction check failed: {}{}", text, tail));
                }
            }
            for (ti, tpost) in ae.posts.iter().enumerate() {
                let post_amount: Amount = match &tpost.amount {
                    Some(a) => a.clone(),
                    None => {
                        let text = match &tpost.ext.amount_expr {
                            Some(t) => t.clone(),
                            None => return Err(Pe::msg("Automated transaction's posting has no amount")),
                        };
                        let node = crate::expr::parse(&text).map_err(expr_err)?;
                        let sc = crate::report::PostScope { j: self, p: &self.posts[ip], date, depth: None };
                        match crate::expr::evaluate(&node, &sc).map_err(expr_err)? {
                            Value::Int(n) => Amount::from_i64(n),
                            Value::Amount(a) => a,
                            _ => return Err(Pe::msg("Amount expressions must result in a simple amount")),
                        }
                    }
                };
                let amt = if post_amount.comm == 0 {
                    ipost.amount.clone().unwrap_or_else(Amount::zero).mul(&post_amount)
                } else {
                    post_amount
                };
                let mut np = tpost.clone();
                np.xact = xi;
                np.amount = Some(amt.clone());
                if np.date.is_none() && ipost.date.is_some() {
                    np.date = ipost.date;
                }
                if np.aux.is_none() && ipost.aux.is_some() {
                    np.aux = ipost.aux;
                }
                if np.cost.is_none() && ipost.cost.is_some() {
                    if let Some(price) = amt.annotation().and_then(|an| an.price) {
                        let mut c = price.unrounded();
                        let per_unit = amt.annotation().map_or(true, |an| an.flags & A_PRICE_NOT_PER_UNIT == 0);
                        if per_unit {
                            let cc = c.comm;
                            c = c.mul(&amt);
                            c.set_comm(cc);
                        } else if amt.sign() < 0 {
                            c = c.neg();
                        }
                        np.cost = Some(c);
                        np.cost_calculated = true;
                    }
                }
                match xstate {
                    State::Cleared => np.state = Some(State::Cleared),
                    State::Pending => np.state = Some(State::Pending),
                    State::Uncleared => {}
                }
                np.generated = true;
                np.ext.from_auto = true;
                np.ext.amount_expr = None;
                // apply_to_post is null (header lines) or this template posting
                for (k, text) in &ae.deferred {
                    if k.is_none() || *k == Some(ti) {
                        if np.note.is_empty() {
                            np.note = text.clone();
                        } else {
                            np.note.push('\n');
                            np.note.push_str(text);
                        }
                        let _ = Journal::item_parse_tags(text, true, &mut np.tags);
                    }
                }
                new_posts.push(np);
            }
        }
        for (ip, text) in note_updates {
            let p = &mut self.posts[ip];
            if p.note.is_empty() {
                p.note = text.clone();
            } else {
                p.note.push('\n');
                p.note.push_str(&text);
            }
            let mut tags = std::mem::take(&mut p.tags);
            let _ = Journal::item_parse_tags(&text, true, &mut tags);
            self.posts[ip].tags = tags;
        }
        for np in new_posts {
            let id = self.posts.len();
            self.posts.push(np);
            self.xacts[xi].posts.push(id);
        }
        Ok(())
    }

    fn rollback(&mut self, xi: usize, first_post: usize) {
        self.xacts.truncate(xi);
        self.posts.truncate(first_post);
    }

    fn next_seq(&mut self) -> usize {
        let s = self.sequence;
        self.sequence += 1;
        s
    }

    /// Context for an error thrown while the transaction (lines `line_idx..rd.next`) is being read.
    fn xact_ctx(rd: &Rd, line_idx: usize, what: &str) -> String {
        format!("While parsing {}:\n{}\n", what, rd.src_ctx(line_idx, rd.next))
    }

    /// textual_xacts.cc `parse_xact`: returns the xact (without `posts` filled) and its post ids.
    fn parse_xact(&mut self, rd: &mut Rd, header: &str, line_idx: usize, xi: usize) -> Result<(Xact, Vec<usize>), Pe> {
        let seq = self.next_seq();
        let line0 = line_idx + 1;
        let hb = header.as_bytes();
        let mut x = Xact {
            date: Date(0),
            aux: None,
            state: State::Uncleared,
            code: String::new(),
            payee: String::new(),
            note: String::new(),
            tags: vec![],
            posts: vec![],
            ext: XactExt::default(),
        };
        x.ext.sequence = seq;
        let mut post_ids: Vec<usize> = vec![];
        let hctx = |rd: &Rd| Journal::xact_ctx(rd, line_idx, "transaction");
        let herr = |rd: &Rd, m: String| Pe { ctx: hctx(rd), msg: m };

        // Phase 1: date (and `=auxdate`)
        let mut tok_end = hb.len();
        for (i, &c) in hb.iter().enumerate() {
            if c == b' ' || c == b'\t' {
                tok_end = i;
                break;
            }
        }
        let mut next: Option<usize> = if tok_end < hb.len() { Some(skip_ws_idx(hb, tok_end + 1)) } else { None };
        let first = &header[..tok_end];
        let (dpart, apart) = match first.find('=') {
            Some(e) => (&first[..e], Some(&first[e + 1..])),
            None => (first, None),
        };
        if let Some(a) = apart {
            x.aux = Some(parse_date(a).map_err(|m| herr(rd, m))?);
        }
        x.date = parse_date(dpart).map_err(|m| herr(rd, m))?;

        // Phase 2/3/3b: state, code, state
        let eat_state = |next: &mut Option<usize>, state: &mut State| {
            if let Some(n) = *next {
                match hb.get(n) {
                    Some(b'*') => {
                        *state = State::Cleared;
                        *next = Some(skip_ws_idx(hb, n + 1));
                    }
                    Some(b'!') => {
                        *state = State::Pending;
                        *next = Some(skip_ws_idx(hb, n + 1));
                    }
                    _ => {}
                }
            }
        };
        eat_state(&mut next, &mut x.state);
        if let Some(n) = next {
            if hb.get(n) == Some(&b'(') {
                if let Some(off) = header[n..].find(')') {
                    x.code = header[n + 1..n + off].to_string();
                    next = Some(skip_ws_idx(hb, n + off + 1));
                } else {
                    next = Some(n + 1);
                }
            }
        }
        if x.state == State::Uncleared {
            eat_state(&mut next, &mut x.state);
        }

        // Phase 4: payee, up to a note separator
        let mut note_at: Option<usize> = None;
        match next {
            Some(n) if n < hb.len() => {
                let mut p = n;
                let (mut spaces, mut tabs) = (0usize, 0usize);
                let mut pay_end = hb.len();
                while p < hb.len() {
                    let c = hb[p];
                    if c == b' ' {
                        spaces += 1;
                    } else if c == b'\t' {
                        tabs += 1;
                    } else if c == b';' && (tabs > 0 || spaces > 1) {
                        let mut q = p - 1;
                        while q > n && is_space_b(hb[q]) {
                            q -= 1;
                        }
                        pay_end = q + 1;
                        note_at = Some(p);
                        break;
                    } else {
                        spaces = 0;
                        tabs = 0;
                    }
                    p += 1;
                }
                let name = &header[n..pay_end];
                x.payee = self.translate_payee(name);
            }
            _ => x.payee = "<Unspecified payee>".to_string(),
        }

        // Phase 5: inline note
        if let Some(p) = note_at {
            Journal::xact_append_note(&mut x, &header[p + 1..], false).map_err(|m| herr(rd, m))?;
        }
        x.ext.pos = Some(SourcePos { path: rd.path.clone(), line: line0, end_line: 0 });

        // Phase 6: continuation lines
        let mut last_post: Option<usize> = None; // index into post_ids
        while rd.peek_ws() {
            let line = rd.read();
            let p = skip_ws_str(&line);
            if p.is_empty() {
                break;
            }
            let lead = line.len() - p.len();
            let _ = lead;
            if p.starts_with(';') {
                // trailing note, goes to the last posting, else the xact
                match last_post {
                    Some(k) => {
                        let pid = post_ids[k];
                        let po = &mut self.posts[pid];
                        Journal::post_append_note(po, &p[1..], true).map_err(|m| herr(rd, m))?;
                        po.ext.note_on_next_line = true;
                        if let Some(ps) = po.ext.pos.as_mut() {
                            ps.end_line += 1;
                        }
                    }
                    None => {
                        Journal::xact_append_note(&mut x, &p[1..], true).map_err(|m| herr(rd, m))?;
                        x.ext.note_on_next_line = true;
                    }
                }
            } else if let Some((kind, rest)) = check_line(p) {
                // `assert EXPR`, `check EXPR`, `expr EXPR`: evaluated when the expression needs no names
                if kind != 'e' {
                    if let Some(false) = eval_simple_bool(rest) {
                        if kind == 'a' {
                            return Err(herr(rd, format!("Transaction assertion failed: {}", rest)));
                        } else {
                            let (path, ln) = (rd.path.clone(), rd.next);
                            self.warn_at(&path, ln, &format!("Transaction check failed: {}", rest));
                        }
                    }
                }
            } else {
                let res = self.parse_post(rd, p, Some((xi, x.state, x.date)), &post_ids, false);
                match res {
                    Ok(post) => {
                        let pid = self.posts.len();
                        self.posts.push(post);
                        post_ids.push(pid);
                        last_post = Some(post_ids.len() - 1);
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        if let Some(ps) = x.ext.pos.as_mut() {
            ps.end_line = rd.next;
        }

        // Phase 7: `apply tag`
        let tags: Vec<String> = crate::directives::applied_tags();
        for t in tags {
            let before: Vec<String> = x.tags.iter().map(|k| k.0.to_ascii_lowercase()).collect();
            let (d, a) = Journal::item_parse_tags(&t, false, &mut x.tags).map_err(|m| herr(rd, m))?;
            if let Some(a) = a {
                x.aux = Some(a);
            }
            if let Some(d) = d {
                x.date = d;
            }
            for k in &x.tags {
                if !before.contains(&k.0.to_ascii_lowercase()) {
                    x.ext.plain_tags.push(k.0.clone());
                }
            }
        }
        Ok((x, post_ids))
    }
}

/// Reader over the lines of one file (the parts of `instance_t`/`parse_context_t` we need).
pub struct Rd<'a> {
    raw: Vec<&'a str>,
    /// number of lines read so far = `context.linenum`
    pub next: usize,
    pub path: String,
    final_newline: bool,
}

fn is_space_b(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' || c == 0x0b || c == 0x0c
}

fn skip_ws_idx(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}

fn skip_ws_str(s: &str) -> &str {
    s.trim_start_matches(|c| c == ' ' || c == '\t')
}

fn is_unicode_ws(c: char) -> bool {
    matches!(
        c as u32,
        0x0085 | 0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000
    )
}

/// `assert`/`check`/`expr`/`eval` lines inside an xact: (kind, expression text)
fn check_line(p: &str) -> Option<(char, &str)> {
    let b = p.as_bytes();
    let sp = |i: usize| b.get(i).map_or(false, |c| is_space_b(*c));
    let (kind, n) = if b.len() > 7 && p.starts_with("assert") && sp(6) {
        ('a', 6)
    } else if b.len() > 6 && p.starts_with("check") && sp(5) {
        ('c', 5)
    } else if b.len() > 5 && p.starts_with("expr") && sp(4) {
        ('e', 4)
    } else {
        return None;
    };
    Some((kind, skip_ws_str(&p[n..])))
}

/// Evaluate an expression that does not need any item data; None if it can't be evaluated here.
fn eval_simple_bool(text: &str) -> Option<bool> {
    struct S;
    impl crate::expr::Scope for S {
        fn lookup(&self, _n: &str) -> Option<Value> {
            None
        }
        fn call(&self, n: &str, a: &[Value]) -> Option<Result<Value, String>> {
            crate::functions::call_builtin(n, a)
        }
    }
    let n = crate::expr::parse(text).ok()?;
    let v = crate::expr::evaluate(&n, &S).ok()?;
    v.to_bool().ok()
}

impl<'a> Rd<'a> {
    /// `read_line`: next line with trailing whitespace stripped (and the BOM on line 1).
    fn read(&mut self) -> String {
        let mut s: &str = self.raw[self.next];
        if self.next == 0 {
            if let Some(t) = s.strip_prefix('\u{feff}') {
                s = t;
            }
        }
        self.next += 1;
        let s = s.trim_end_matches(|c| c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\x0b' || c == '\x0c');
        let s = s.trim_end_matches(is_unicode_ws);
        s.to_string()
    }

    fn peek_ws(&self) -> bool {
        self.next < self.raw.len() && (self.raw[self.next].starts_with(' ') || self.raw[self.next].starts_with('\t'))
    }

    /// The lines `from..to` (0-based, `to` exclusive) as `source_context` shows them (no prefix).
    fn src_lines(&self, from: usize, to: usize) -> Vec<String> {
        let mut content = String::new();
        let to = to.min(self.raw.len());
        for i in from..to {
            content.push_str(self.raw[i]);
            if i + 1 < self.raw.len() || self.final_newline {
                content.push('\n');
            }
        }
        let mut bytes = content.into_bytes();
        let mut truncated = false;
        if bytes.len() > 4096 {
            bytes.truncate(4096);
            truncated = true;
        }
        let content = String::from_utf8_lossy(&bytes).to_string();
        let mut out: Vec<String> = content.split(|c| c == '\r' || c == '\n').filter(|l| !l.is_empty()).map(|l| l.to_string()).collect();
        if truncated {
            out.push("...(context truncated)".to_string());
        }
        out
    }

    /// `source_context(path, beg, end, "> ")`
    fn src_ctx(&self, from: usize, to: usize) -> String {
        if self.path.is_empty() || from >= to {
            return "<no source context>".to_string();
        }
        let l = self.src_lines(from, to);
        if l.is_empty() {
            return "<no source context>".to_string();
        }
        l.iter().map(|s| format!("> {}", s)).collect::<Vec<_>>().join("\n")
    }
}

/// A parse error: the context lines (already ending in `\n`) and the message.
pub struct Pe {
    pub ctx: String,
    pub msg: String,
}

impl Pe {
    fn msg(m: &str) -> Pe {
        Pe { ctx: String::new(), msg: m.to_string() }
    }
}

/// Index just past the `)` that closes the `(` at `start` (quotes are skipped).
fn paren_end(b: &[u8], start: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = start;
    while i < b.len() {
        match b[i] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Evaluate a `(…)` amount expression: Ok(amount) or Err((message, context lines)).
fn eval_amount_expr(text: &str) -> Result<Amount, (String, String)> {
    struct S;
    impl crate::expr::Scope for S {
        fn lookup(&self, _n: &str) -> Option<Value> {
            None
        }
        fn call(&self, n: &str, a: &[Value]) -> Option<Result<Value, String>> {
            crate::functions::call_builtin(n, a)
        }
    }
    // a partial parse (the expression is only part of the line) adds no context lines
    let node = crate::expr::parse(text).map_err(|e| (e.msg, String::new()))?;
    let v = crate::expr::evaluate(&node, &S).map_err(|e| (e.msg, e.context))?;
    v.to_amount().map_err(|m| (m, String::new()))
}

#[derive(Clone, Copy, PartialEq)]
enum QTok {
    Term,
    LParen,
    RParen,
    And,
    Or,
    Not,
    Payee,
    Code,
    Note,
    Meta,
    Expr,
    Other,
}

/// A small part of `query_t::parse_args` for an automated xact's predicate: the lexer's pattern
/// errors and the "`X` operator not followed by argument" family. Err = message;
/// Ok(false) = empty predicate.
fn validate_predicate(q: &str) -> Result<bool, String> {
    let cs: Vec<char> = q.chars().collect();
    let mut toks: Vec<QTok> = vec![];
    let mut terms: Vec<String> = vec![];
    let mut i = 0usize;
    while i < cs.len() {
        let c = cs[i];
        match c {
            ' ' | '\t' | '\r' | '\n' => {
                i += 1;
            }
            '\'' | '"' | '/' => {
                let closing = c;
                let mut found = false;
                let mut pat = String::new();
                i += 1;
                while i < cs.len() {
                    if cs[i] == '\\' {
                        i += 1;
                        if i >= cs.len() {
                            return Err("Unexpected '\\' at end of pattern".to_string());
                        }
                        if closing == '/' && cs[i] != '/' && cs[i] != '\\' {
                            pat.push('\\');
                        }
                    } else if cs[i] == closing {
                        i += 1;
                        found = true;
                        break;
                    }
                    pat.push(cs[i]);
                    i += 1;
                }
                if !found {
                    return Err(format!("Expected '{}' at end of pattern", closing));
                }
                if pat.is_empty() {
                    return Err("Match pattern is empty".to_string());
                }
                if closing == '/' {
                    terms.push(pat);
                }
                toks.push(QTok::Term);
            }
            '(' => {
                toks.push(QTok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(QTok::RParen);
                i += 1;
            }
            '&' => {
                toks.push(QTok::And);
                i += 1;
            }
            '|' => {
                toks.push(QTok::Or);
                i += 1;
            }
            '!' => {
                toks.push(QTok::Not);
                i += 1;
            }
            '@' => {
                toks.push(QTok::Payee);
                i += 1;
            }
            '#' => {
                toks.push(QTok::Code);
                i += 1;
            }
            '%' => {
                toks.push(QTok::Meta);
                i += 1;
            }
            '=' => {
                if i == 0 {
                    toks.push(QTok::Note);
                } else {
                    toks.push(QTok::Other);
                }
                i += 1;
                if i < cs.len() && cs[i] == '=' && !matches!(toks.last(), Some(QTok::Note)) {
                    i += 1;
                }
            }
            _ => {
                let mut consume_next = false;
                if c == '\\' {
                    consume_next = true;
                    i += 1;
                }
                let mut ident = String::new();
                while i < cs.len() {
                    let d = cs[i];
                    if matches!(d, ' ' | '\t' | '\r' | '\n') {
                        break;
                    }
                    if d == ')' && !consume_next {
                        break;
                    }
                    if matches!(d, '(' | '&' | '|' | '!' | '@' | '#' | '%' | '=') && !consume_next && toks.last() != Some(&QTok::Expr) {
                        break;
                    }
                    ident.push(d);
                    i += 1;
                }
                toks.push(match ident.as_str() {
                    "and" => QTok::And,
                    "or" => QTok::Or,
                    "not" => QTok::Not,
                    "code" => QTok::Code,
                    "desc" | "payee" => QTok::Payee,
                    "note" => QTok::Note,
                    "tag" | "meta" | "data" => QTok::Meta,
                    "show" | "only" | "bold" | "for" | "since" | "until" => QTok::Other,
                    "expr" => QTok::Expr,
                    _ => {
                        terms.push(ident.clone());
                        QTok::Term
                    }
                });
            }
        }
    }
    if toks.is_empty() {
        return Ok(false);
    }
    if matches!(toks[0], QTok::And | QTok::Or) {
        return Ok(false);
    }
    let sym = |t: QTok| match t {
        QTok::Not => "not",
        QTok::And => "and",
        QTok::Or => "or",
        QTok::Payee => "payee",
        QTok::Code => "code",
        QTok::Note => "note",
        QTok::Meta => "meta",
        _ => "expr",
    };
    for k in 0..toks.len() {
        let t = toks[k];
        let nxt = toks.get(k + 1).copied();
        match t {
            QTok::Payee | QTok::Code | QTok::Note | QTok::Meta | QTok::Expr => {
                if nxt != Some(QTok::Term) && nxt != Some(QTok::LParen) {
                    return Err(format!("{} operator not followed by argument", sym(t)));
                }
            }
            QTok::Not => {
                if matches!(nxt, None | Some(QTok::And) | Some(QTok::Or) | Some(QTok::RParen)) {
                    return Err(format!("{} operator not followed by argument", sym(t)));
                }
            }
            QTok::And | QTok::Or => {
                if matches!(nxt, None | Some(QTok::RParen)) {
                    return Err(format!("{} operator not followed by argument", sym(t)));
                }
            }
            _ => {}
        }
    }
    let lp = toks.iter().filter(|t| **t == QTok::LParen).count();
    let rp = toks.iter().filter(|t| **t == QTok::RParen).count();
    if lp > rp && toks.len() > 1 {
        return Err("Missing ')'".to_string());
    }
    if toks == [QTok::LParen] {
        terms.push("(".to_string());
    }
    for t in &terms {
        // a pattern that does not compile has no context lines
        if let Err(m) = crate::regex::Regex::new(t, true) {
            let m = if m == "Missing ')'" {
                format!("Unmatched marking parenthesis ( or \\(.  The error occurred while parsing the regular expression: '{}>>>HERE>>>'.", t)
            } else {
                m
            };
            return Err(format!("\u{1}{}", m));
        }
    }
    Ok(true)
}

/// One failure inside `parse_post`: message, `beg` column for the caret line, extra context first.
struct PI {
    msg: String,
    beg: usize,
    pre: String,
}

fn balance_to_amount(b: &Balance) -> Result<Amount, String> {
    match b.amounts.len() {
        0 => Ok(Amount::zero()),
        1 => Ok(b.amounts[0].clone()),
        _ => Err("Cannot convert a balance with multiple commodities to an amount".to_string()),
    }
}

impl Journal {
    /// textual_xacts.cc `compute_balance_diff`
    fn compute_balance_diff(&self, amt: &Amount, account: usize, virt: u8, cutoff: Date, prev: &[usize], strip: bool) -> Balance {
        let mut real_only = false;
        if virt == 0 {
            for &p in &self.accounts[account].posts {
                if self.posts[p].virt == 0 {
                    real_only = true;
                    break;
                }
            }
        }
        let mut total = Balance::new();
        let mut seen: Vec<usize> = vec![];
        for &p in &self.accounts[account].posts {
            if seen.contains(&p) {
                continue;
            }
            seen.push(p);
            let po = &self.posts[p];
            if real_only && po.virt != 0 {
                continue;
            }
            if let Some(a) = &po.amount {
                if self.post_date(p) <= cutoff {
                    let _ = total.add_amount(a);
                }
            }
        }
        if strip {
            total = total.strip_with(false, false, false);
        }
        let mut diff = Balance::new();
        let _ = diff.add_amount(amt);
        let _ = diff.sub_balance(&total);
        for &p in prev {
            let po = &self.posts[p];
            if po.account == account {
                if let Some(a) = &po.amount {
                    if !real_only || po.virt == 0 {
                        let pa = if strip { a.strip_with(false, false, false) } else { a.clone() };
                        let _ = diff.sub_amount(&pa);
                    }
                }
            }
        }
        diff
    }

    /// textual_xacts.cc `parse_post`. `text` starts at the first non-blank for xact postings (and
    /// includes the indentation for periodic xacts). `xctx` = (xact index, its state, its date) for
    /// postings of a real xact.
    fn parse_post(&mut self, rd: &Rd, text: &str, xctx: Option<(usize, State, Date)>, prev: &[usize], defer_expr: bool) -> Result<Post, Pe> {
        let seq = self.next_seq();
        let mut beg = 0usize;
        match self.parse_post_inner(rd, text, xctx, prev, defer_expr, seq, &mut beg) {
            Ok(p) => Ok(p),
            Err(pi) => {
                let mut ctx = pi.pre;
                ctx.push_str(&format!("While parsing posting:\n{}\n", line_context(text, pi.beg, text.len())));
                Err(Pe { ctx, msg: pi.msg })
            }
        }
    }

    fn parse_post_inner(
        &mut self,
        rd: &Rd,
        text: &str,
        xctx: Option<(usize, State, Date)>,
        prev: &[usize],
        defer_expr: bool,
        seq: usize,
        beg_out: &mut usize,
    ) -> Result<Post, PI> {
        let b = text.as_bytes();
        let len = b.len();
        let mut beg = 0usize;
        macro_rules! bail {
            ($m:expr) => {{
                return Err(PI { msg: $m, beg, pre: String::new() });
            }};
        }
        let _ = &beg_out;
        let line_no = rd.next;
        let mut post = Post {
            xact: xctx.map_or(usize::MAX, |c| c.0),
            account: 0,
            amount: None,
            cost: None,
            state: None,
            virt: 0,
            date: None,
            aux: None,
            note: String::new(),
            tags: vec![],
            generated: false,
            cost_calculated: false,
            ext: PostExt::default(),
        };
        post.ext.sequence = seq;
        post.ext.pos = Some(SourcePos { path: rd.path.clone(), line: line_no, end_line: line_no });

        // Step 1: state flag
        let mut p = skip_ws_idx(b, 0);
        if p < len && b[p] == b'*' {
            post.state = Some(State::Cleared);
            p = skip_ws_idx(b, p + 1);
        } else if p < len && b[p] == b'!' {
            post.state = Some(State::Pending);
            p = skip_ws_idx(b, p + 1);
        }

        // Step 2: account name
        if p >= len || b[p] == b';' {
            bail!("Posting has no account".to_string());
        }
        let mut next: Option<usize> = None;
        let mut acct_end = len;
        let mut i = p;
        while i < len {
            let c = b[i];
            if c != b' ' && c != b'\t' {
                i += 1;
                continue;
            }
            if c == b'\t' {
                acct_end = i;
                next = Some(skip_ws_idx(b, i + 1));
                break;
            } else if i + 1 < len && b[i + 1] == b' ' {
                acct_end = i;
                next = Some(skip_ws_idx(b, i + 2));
                break;
            }
            i += 1;
        }
        let mut e = acct_end;
        while e > p && is_space_b(b[e - 1]) {
            e -= 1;
        }
        let mut ns = p;
        let mut ne = e;
        if e > p + 0 && ((b[p] == b'[' && b[e - 1] == b']') || (b[p] == b'(' && b[e - 1] == b')')) {
            post.virt = if b[p] == b'[' { 2 } else { 1 };
            ns += 1;
            ne = ne.saturating_sub(1);
        } else if e > p && b[p] == b'<' && b[e - 1] == b'>' {
            post.ext.deferred = true;
            ns += 1;
            ne = ne.saturating_sub(1);
        }
        let name = if ns <= ne { &text[ns..ne] } else { "" };
        post.account = match self.register_account(name, &rd.path, line_no) {
            Ok(a) => a,
            Err(m) => bail!(m),
        };

        // Step 3: amount
        if let Some(n) = next {
            if n < len && b[n] != b';' && b[n] != b'=' {
                beg = n;
                let used;
                if b[n] != b'(' {
                    match Amount::parse_bytes(&b[n..], PARSE_NO_REDUCE) {
                        Ok((a, u)) => {
                            post.amount = Some(crate::directives::apply_fixed(a));
                            used = n + u;
                        }
                        Err(m) => bail!(m),
                    }
                } else {
                    let end = match paren_end(b, n) {
                        Some(e) => e,
                        None => {
                            let m = match crate::expr::parse(&text[n..]) {
                                Err(e) => return Err(PI { msg: e.msg, beg, pre: String::new() }),
                                Ok(_) => "Invalid token".to_string(),
                            };
                            bail!(m)
                        }
                    };
                    let etext = &text[n..end];
                    post.ext.amount_expr = Some(etext.to_string());
                    if !defer_expr {
                        match eval_amount_expr(etext) {
                            Ok(a) => post.amount = Some(a),
                            Err((m, c)) => return Err(PI { msg: m, beg, pre: c }),
                        }
                    }
                    used = end;
                }
                if let Some(a) = post.amount.clone() {
                    if a.has_commodity() {
                        if let Some(an) = a.annotation() {
                            post.ext.amount_user_annotated = true;
                            if an.date.is_some() {
                                post.ext.amount_user_date = true;
                            }
                        }
                        let base = comm_base(a.comm);
                        if post.ext.amount_expr.is_none() && comm_flags(base) & F_NO_MIGRATE != 0 && a.prec > comm_precision(base) {
                            let m = format!(
                                "Amount for commodity '{}' has {} decimal places but declared format only shows {}",
                                comm_base_symbol(a.comm),
                                a.prec,
                                comm_precision(base)
                            );
                            if self.pedantic {
                                bail!(m);
                            } else if self.strict {
                                self.warn_at(&rd.path, line_no, &m);
                            }
                        }
                        if (self.strict || self.pedantic)
                            && comm_flags(base) & F_KNOWN == 0
                            && !self.commodities_declared.iter().any(|s| *s == comm_base_symbol(a.comm))
                        {
                            let m = format!("Unknown commodity '{}'", comm_base_symbol(a.comm));
                            if self.pedantic {
                                bail!(m);
                            }
                            self.warn_at(&rd.path, line_no, &m);
                        }
                    }
                }
                next = if used >= len { None } else { Some(skip_ws_idx(b, used)) };

                // Step 4: cost
                if let Some(mut nx) = next {
                    if nx < len && (b[nx] == b'@' || (b[nx] == b'(' && b.get(nx + 1) == Some(&b'@'))) {
                        if b[nx] == b'(' {
                            post.ext.cost_virtual = true;
                            nx += 1;
                        }
                        nx += 1;
                        let mut per_unit = true;
                        if b.get(nx) == Some(&b'@') {
                            per_unit = false;
                            post.ext.cost_in_full = true;
                            nx += 1;
                        }
                        if post.ext.cost_virtual && b.get(nx) == Some(&b')') {
                            nx += 1;
                        }
                        let mut cp = skip_ws_idx(b, nx);
                        if cp < len {
                            let mut fixed = false;
                            if b[cp] == b'=' {
                                cp += 1;
                                fixed = true;
                                if cp >= len {
                                    bail!("Posting is missing a cost amount".to_string());
                                }
                            }
                            beg = cp;
                            let mut cost: Amount;
                            let cused;
                            if b[cp] != b'(' {
                                match Amount::parse_bytes(&b[cp..], PARSE_NO_MIGRATE) {
                                    Ok((a, u)) => {
                                        cost = a;
                                        cused = cp + u;
                                    }
                                    Err(m) => bail!(m),
                                }
                            } else {
                                let end = match paren_end(b, cp) {
                                    Some(e) => e,
                                    None => {
                                        let m = match crate::expr::parse(&text[cp..]) {
                                            Err(e) => return Err(PI { msg: e.msg, beg, pre: String::new() }),
                                            Ok(_) => "Invalid token".to_string(),
                                        };
                                        bail!(m)
                                    }
                                };
                                post.ext.cost_expr = Some(text[cp..end].to_string());
                                match eval_amount_expr(&text[cp..end]) {
                                    Ok(a) => cost = a,
                                    Err((m, c)) => return Err(PI { msg: m, beg, pre: c }),
                                }
                                cused = end;
                            }
                            if cost.sign() < 0 {
                                bail!("A posting's cost may not be negative".to_string());
                            }
                            cost = cost.unrounded();
                            let am = post.amount.clone().unwrap_or_else(Amount::zero);
                            if per_unit {
                                let cc = cost.comm;
                                cost = cost.mul(&am);
                                cost.set_comm(cc);
                            } else if am.sign() < 0 {
                                cost = cost.neg();
                            }
                            if fixed {
                                post.ext.cost_fixated = true;
                            }
                            post.ext.given_cost = Some(cost.clone());
                            post.cost = Some(cost);
                            next = if cused >= len { None } else { Some(skip_ws_idx(b, cused)) };
                        } else {
                            bail!("Expected a cost amount".to_string());
                        }
                    }
                }
            }
        }

        // Step 5: balance assignment / assertion
        if let (Some((xi, _, xdate)), Some(nx)) = (xctx, next) {
            if nx < len && b[nx] == b'=' {
                let after = nx + 1;
                beg = after;
                let p2 = skip_ws_idx(b, after);
                if p2 < len {
                    beg = p2;
                    let amt: Amount;
                    let used;
                    if b[p2] != b'(' {
                        match Amount::parse_bytes(&b[p2..], 0) {
                            Ok((a, u)) => {
                                amt = a;
                                used = p2 + u;
                            }
                            Err(m) => bail!(m),
                        }
                    } else {
                        let end = match paren_end(b, p2) {
                            Some(e) => e,
                            None => {
                                let m = match crate::expr::parse(&text[p2..]) {
                                    Err(e) => return Err(PI { msg: e.msg, beg, pre: String::new() }),
                                    Ok(_) => "Invalid token".to_string(),
                                };
                                bail!(m)
                            }
                        };
                        match eval_amount_expr(&text[p2..end]) {
                            Ok(a) => amt = a,
                            Err((m, c)) => return Err(PI { msg: m, beg, pre: c }),
                        }
                        used = end;
                    }
                    let strip = !amt.has_annotation();
                    let cutoff = post.date.unwrap_or(xdate);
                    let _ = xi;
                    let mut diff = self.compute_balance_diff(&amt, post.account, post.virt, cutoff, prev, strip);
                    if amt.has_commodity() {
                        diff = match diff.commodity_amount(amt.comm) {
                            None => {
                                let mut z = Balance::new();
                                let _ = z.add_amount(&amt.sub(&amt).unwrap_or_else(|_| Amount::zero()));
                                z
                            }
                            Some(w) => {
                                let mut z = Balance::new();
                                let _ = z.add_amount(&w);
                                z
                            }
                        };
                    }
                    if post.amount.is_none() {
                        if !diff.is_zero() {
                            let na = if strip {
                                let ann = self.compute_balance_diff(&amt, post.account, post.virt, cutoff, prev, false);
                                match balance_to_amount(&ann) {
                                    Ok(a) => a,
                                    Err(_) => match balance_to_amount(&diff) {
                                        Ok(a) => a,
                                        Err(m) => bail!(m),
                                    },
                                }
                            } else {
                                match balance_to_amount(&diff) {
                                    Ok(a) => a,
                                    Err(_) => match balance_to_amount(&diff.strip_with(false, false, false)) {
                                        Ok(a) => a,
                                        Err(m) => bail!(m),
                                    },
                                }
                            };
                            post.amount = Some(na);
                        } else {
                            post.amount = Some(amt.sub(&amt).unwrap_or_else(|_| Amount::zero()));
                        }
                        post.ext.calculated = true;
                        post.ext.assigned = Some(amt.clone());
                    } else {
                        let pa = post.amount.clone().unwrap_or_else(Amount::zero);
                        let pa = if strip { pa.strip_with(false, false, false) } else { pa };
                        let _ = diff.sub_amount(&pa);
                        if !self.permissive && !diff.is_zero() {
                            let mut tot = diff.neg();
                            let _ = tot.add_amount(&amt);
                            if strip {
                                tot = tot.strip_with(false, false, false);
                            }
                            bail!(format!("Balance assertion off by {} (expected to see {})", diff.to_string(), tot.to_string()));
                        }
                        post.ext.assertion = Some(amt.clone());
                    }
                    next = if used >= len { None } else { Some(skip_ws_idx(b, used)) };
                } else {
                    bail!("Expected an balance assignment/assertion amount".to_string());
                }
            }
        }

        // Step 6: trailing note
        if let Some(nx) = next {
            if nx < len && b[nx] == b';' {
                if let Err(m) = Journal::post_append_note(&mut post, &text[nx + 1..], true) {
                    bail!(m);
                }
                next = None;
            }
        }

        // Step 7: nothing may be left
        if let Some(nx) = next {
            if nx < len {
                let ch = text[nx..].chars().next().unwrap_or(' ');
                bail!(format!("Unexpected char '{}' (Note: inline math requires parentheses)", ch));
            }
        }
        if let Some(ps) = post.ext.pos.as_mut() {
            ps.end_line = rd.next;
        }
        // `Payee:` tag
        if let Some((_, v)) = post.tags.iter().find(|t| t.0.eq_ignore_ascii_case("Payee")) {
            if !v.is_empty() {
                post.ext.payee = Some(self.translate_payee(v));
            }
        }
        Ok(post)
    }

    // ---- automated (`=`) and periodic (`~`) transactions -------------------------------------

    fn automated_xact_directive(&mut self, rd: &mut Rd, line: &str, line_idx: usize) -> Result<(), Pe> {
        let seq = self.next_seq();
        let b = line.as_bytes();
        let actx = |rd: &Rd| Journal::xact_ctx(rd, line_idx, "automated transaction");
        // Phase 1: the name / pattern
        let mut p = skip_ws_idx(b, 1);
        let mut name = String::new();
        if p < b.len() && (b[p] == b'\'' || b[p] == b'"' || b[p] == b'/') {
            let closing = b[p];
            let mut found = false;
            let mut bytes: Vec<u8> = vec![];
            p += 1;
            while p < b.len() {
                if b[p] == b'\\' {
                    p += 1;
                    if p >= b.len() {
                        return Err(Pe::msg("Unexpected '\\' at end of pattern"));
                    }
                } else if b[p] == closing {
                    p += 1;
                    found = true;
                    break;
                }
                bytes.push(b[p]);
                p += 1;
            }
            name = String::from_utf8_lossy(&bytes).to_string();
            if !found {
                return Err(Pe::msg(&format!("Expected '{}' at end of pattern", closing as char)));
            }
            if name.is_empty() {
                return Err(Pe::msg("Match pattern is empty"));
            }
        } else {
            while p < b.len() && b[p] != b' ' && b[p] != b'\t' {
                p += 1;
            }
            name = line[skip_ws_idx(b, 1)..p].to_string();
        }
        // Phase 2: command word
        p = skip_ws_idx(b, p);
        let cstart = p;
        while p < b.len() && b[p] != b' ' && b[p] != b'\t' {
            p += 1;
        }
        let command = line[cstart..p].to_string();
        let name_re = crate::regex::Regex::new(&name, true).ok();
        let mut has_match = false;
        if command == "enable" || command == "disable" || command == "delete" {
            let enable = command == "enable";
            if command == "delete" {
                let mut keep = vec![];
                for a in std::mem::take(&mut self.auto_xacts) {
                    let m = match (&a.name, &name_re) {
                        (Some(n), Some(r)) => r.is_match(n),
                        _ => false,
                    };
                    if m {
                        has_match = true;
                    } else {
                        keep.push(a);
                    }
                }
                self.auto_xacts = keep;
            } else {
                for a in self.auto_xacts.iter_mut() {
                    if let (Some(n), Some(r)) = (&a.name, &name_re) {
                        if r.is_match(n) {
                            a.disabled = !enable;
                            has_match = true;
                        }
                    }
                }
            }
            if !has_match {
                let (path, ln) = (rd.path.clone(), rd.next);
                self.warn_at(
                    &path,
                    ln,
                    &format!("Automated transaction command '{}' with mask '{}' didn't match any automated transaction.", command, name),
                );
            }
            return Ok(());
        }
        // Phase 4: the predicate
        let mut xact_name: Option<String> = None;
        let mut qs = 1usize;
        if command == "::" {
            qs = p;
            xact_name = Some(name.clone());
        }
        let qs = skip_ws_idx(b, qs);
        let query = &line[qs..];
        if query.starts_with('=') {
            let rest = query.trim_start_matches('=').trim_start_matches(|c| c == ' ' || c == '\t');
            if rest.is_empty() || rest.starts_with(';') {
                return Err(Pe {
                    ctx: actx(rd),
                    msg: "Lines beginning with '=' are automated transactions, not dividers; for a comment or divider line, use ';' instead".to_string(),
                });
            }
        }
        // query.parse_args(string_value(query).to_sequence(), keeper, false, true)
        let parsed = match crate::query::parse_query(&[query.to_string()], false) {
            Ok(qq) => Ok(qq.limit.is_some()),
            Err(m) => Err(m),
        };
        let _ = validate_predicate;
        match parsed {
            Err(m) => {
                return Err(match m.strip_prefix('\u{1}') {
                    Some(r) => Pe::msg(r),
                    None => Pe { ctx: actx(rd), msg: m },
                })
            }
            Ok(false) => return Err(Pe { ctx: actx(rd), msg: "Expected predicate after '='".to_string() }),
            Ok(true) => {}
        }
        if let Some(xn) = &xact_name {
            if self.auto_xacts.iter().any(|a| a.name.as_deref() == Some(xn.as_str())) {
                return Err(Pe { ctx: actx(rd), msg: format!("Automated transaction with name '{}' already exists", xn) });
            }
        }
        let mut ae = AutoXact { predicate: query.to_string(), name: xact_name, ..AutoXact::default() };
        ae.pos = Some(SourcePos { path: rd.path.clone(), line: line_idx + 1, end_line: 0 });
        let _ = seq;
        // Phase 5: continuation lines
        let mut last_post: Option<usize> = None;
        while rd.peek_ws() {
            let l = rd.read();
            let p = skip_ws_str(&l);
            if p.is_empty() {
                break;
            }
            let mut tmp_err = |this: &mut Journal, rd: &Rd, m: String| -> Pe {
                let _ = this;
                Pe { ctx: actx(rd), msg: m }
            };
            if p.starts_with(';') {
                let body = &p[1..];
                if !ae.note.is_empty() {
                    ae.note.push('\n');
                }
                ae.note.push_str(body.trim_start());
                ae.deferred.push((last_post, body.to_string()));
                match Journal::item_parse_tags(body, true, &mut ae.tags) {
                    Ok(_) => {}
                    Err(m) => return Err(tmp_err(self, rd, m)),
                }
                match last_post {
                    Some(k) => {
                        ae.posts[k].ext.note_on_next_line = true;
                        if let Some(ps) = ae.posts[k].ext.pos.as_mut() {
                            ps.end_line += 1;
                        }
                    }
                    None => ae.note_on_next_line = true,
                }
            } else if let Some((kind, rest)) = {
                let b = p.as_bytes();
                let sp = |i: usize| b.get(i).map_or(false, |c| is_space_b(*c));
                if b.len() > 7 && p.starts_with("assert") && sp(6) {
                    Some(('a', skip_ws_str(&p[6..])))
                } else if b.len() > 6 && p.starts_with("check") && sp(5) {
                    Some(('c', skip_ws_str(&p[5..])))
                } else if b.len() > 5 && ((p.starts_with("expr") && sp(4)) || (p.starts_with("eval") && sp(4))) {
                    Some(('e', skip_ws_str(&p[4..])))
                } else {
                    None
                }
            } {
                ae.check_exprs.push((rest.to_string(), kind));
            } else {
                let post = self.parse_post(rd, p, None, &[], true)?;
                ae.posts.push(post);
                last_post = Some(ae.posts.len() - 1);
            }
        }
        if let Some(ps) = ae.pos.as_mut() {
            ps.end_line = rd.next;
        }
        ae.src = rd.src_lines(line_idx, rd.next);
        self.auto_xacts.push(ae);
        Ok(())
    }

    fn period_xact_directive(&mut self, rd: &mut Rd, line: &str, line_idx: usize) -> Result<(), Pe> {
        let _ = self.next_seq();
        let pctx = |rd: &Rd| Journal::xact_ctx(rd, line_idx, "periodic transaction");
        let period = skip_ws_str(&line[1..]).to_string();
        if let Err(m) = parse_period(&period) {
            return Err(Pe { ctx: pctx(rd), msg: m });
        }
        let mut pe = PeriodXact { period: period.clone(), payee: period, ..PeriodXact::default() };
        pe.pos = Some(SourcePos { path: rd.path.clone(), line: line_idx + 1, end_line: 0 });
        // parse_posts: notes are skipped, every other line is a posting (with its indentation)
        let mut posts: Vec<Post> = vec![];
        while rd.peek_ws() {
            let l = rd.read();
            let p = skip_ws_str(&l);
            if p.is_empty() {
                break;
            }
            if !p.starts_with(';') {
                let post = self.parse_post(rd, &l, None, &[], false)?;
                posts.push(post);
            }
        }
        if posts.is_empty() {
            return Ok(());
        }
        // balance it like an ordinary xact, then take the posts back out
        let xi = self.xacts.len();
        let first_post = self.posts.len();
        let mut ids = vec![];
        for mut p in posts {
            p.xact = xi;
            ids.push(self.posts.len());
            self.posts.push(p);
        }
        let x = Xact {
            date: Date(0),
            aux: None,
            state: State::Uncleared,
            code: String::new(),
            payee: pe.payee.clone(),
            note: String::new(),
            tags: vec![],
            posts: ids,
            ext: XactExt::default(),
        };
        self.xacts.push(x);
        let res = self.fin(rd, xi, line_idx);
        let all: Vec<usize> = self.xacts[xi].posts.clone();
        let out: Vec<Post> = all.iter().map(|&i| self.posts[i].clone()).collect();
        self.rollback(xi, first_post);
        if let Err(e) = res {
            // only the "Unbalanced remainder" lines, then the periodic xact's own context
            let keep = match e.ctx.find("Unbalanced remainder is:") {
                Some(k) => e.ctx[k..].to_string(),
                None => String::new(),
            };
            return Err(Pe { ctx: format!("{}{}", keep, pctx(rd)), msg: e.msg });
        }
        pe.posts = out;
        if let Some(ps) = pe.pos.as_mut() {
            ps.end_line = rd.next;
        }
        self.period_xacts.push(pe);
        Ok(())
    }
}

impl Journal {
    /// Run the balancing code on xact `xi` (lines `line_idx..rd.next` of `rd`).
    fn fin(&mut self, rd: &Rd, xi: usize, line_idx: usize) -> Result<(), Pe> {
        let lines = rd.src_lines(line_idx, rd.next);
        let lr: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        self.finalize_xact(xi, &rd.path, line_idx + 1, rd.next, &lr).map_err(|e| Pe { ctx: e.ctx, msg: e.msg })
    }
    fn item_ctx(&self, path: &str, line0: usize, last: usize, blk: &[&str]) -> String {
        if path.is_empty() {
            return "While balancing transaction from streamed input:\n".to_string();
        }
        let mut s = String::new();
        let end_line = last;
        if line0 != end_line {
            s.push_str(&format!("While balancing transaction from \"{}\", lines {}-{}:\n", path, line0, end_line));
        } else {
            s.push_str(&format!("While balancing transaction from \"{}\", line {}:\n", path, line0));
        }
        for l in blk {
            s.push_str(&format!("> {}\n", l));
        }
        s
    }

    /// Balance a transaction made by `xact`/`draft`: Err is the complete stderr text.
    pub fn finalize_draft(&mut self, xi: usize) -> Result<(), String> {
        self.finalize_xact(xi, "", 0, 0, &[]).map_err(|e| {
            let c = e.ctx.strip_prefix("While balancing transaction from streamed input:\n").unwrap_or(&e.ctx).to_string();
            format!("{}Error: {}\n", c, e.msg)
        })
    }

    fn finalize_xact(&mut self, xi: usize, path: &str, line0: usize, last: usize, blk: &[&str]) -> Result<(), PErr> {
        let mut pids = self.xacts[xi].posts.clone();
        let mk_err = |this: &Journal, msg: String, ln: usize| PErr { ctx: this.item_ctx(path, line0, last, blk), msg, line: ln };
        let _ = &mk_err;
        let mut balance = Balance::new();
        let mut vbalance = Balance::new();
        let mut null_post: Option<usize> = None;
        let mut vnull_post: Option<usize> = None;
        let mut any_amount = false;
        let mut first_zero: Option<Amount> = None;
        let mut vfirst_zero: Option<Amount> = None;
        for &pid in &pids {
            let p = &self.posts[pid];
            if p.virt == 1 {
                if p.amount.is_some() {
                    any_amount = true;
                }
                continue;
            }
            let bal_virt = p.virt == 2;
            let v: Option<Amount> = p.cost.clone().or_else(|| p.amount.clone()).map(|a| a.reduced());
            match v {
                Some(a) => {
                    any_amount = true;
                    let a = if a.keep { a.rounded() } else { a };
                    let zero_of = Amount::from_ratio(crate::bigint::BigInt::zero(), crate::bigint::BigInt::from_i64(1), a.prec, a.comm);
                    if bal_virt {
                        if vfirst_zero.is_none() {
                            vfirst_zero = Some(zero_of);
                        }
                    } else if first_zero.is_none() {
                        first_zero = Some(zero_of);
                    }
                    if bal_virt {
                        vbalance.add_amount(&a).map_err(|m| mk_err(self, m, last))?;
                    } else {
                        balance.add_amount(&a).map_err(|m| mk_err(self, m, last))?;
                    }
                }
                None => {
                    let slot = if bal_virt { &mut vnull_post } else { &mut null_post };
                    if let Some(prev) = *slot {
                        let special = |name: &str| name.chars().last().map_or(false, |c| c.is_ascii_digit() || c == ')' || c == '}' || c == ']');
                        let cur = self.accounts[self.posts[pid].account].full.clone();
                        let old = self.accounts[self.posts[prev].account].full.clone();
                        let msg = if special(&cur) {
                            format!("Posting with null amount's account may be misspelled:\n  \"{}\"", cur)
                        } else if special(&old) {
                            format!("Posting with null amount's account may be misspelled:\n  \"{}\"", old)
                        } else {
                            "Only one posting with null amount allowed per transaction".to_string()
                        };
                        return Err(PErr { ctx: String::new(), msg, line: last });
                    }
                    *slot = Some(pid);
                }
            }
        }
        let _ = any_amount;
        // Phase 2: a lone posting is balanced against the `bucket` account
        if null_post.is_none() && pids.len() == 1 && first_zero.is_some() {
            if let Some(b) = self.bucket.clone() {
                let acct = self.find_account(&b, false);
                let state = self.posts[pids[0]].state;
                let mut np = self.posts[pids[0]].clone();
                np.account = acct;
                np.amount = None;
                np.cost = None;
                np.state = state;
                np.virt = 0;
                np.note = String::new();
                np.tags = vec![];
                np.ext = PostExt::default();
                np.generated = false;
                np.cost_calculated = false;
                let id = self.posts.len();
                self.posts.push(np);
                self.xacts[xi].posts.push(id);
                pids.push(id);
                null_post = Some(id);
            }
        }
        // Phase 3: two-commodity price inference
        if null_post.is_none() && balance.amounts.len() == 2 {
            let mut saw_cost = false;
            let mut top: Option<usize> = None;
            for &pid in &pids {
                let p = &self.posts[pid];
                if let Some(a) = &p.amount {
                    if p.virt != 1 {
                        if a.has_annotation() {
                            top = Some(pid);
                        } else if top.is_none() {
                            top = Some(pid);
                        }
                    }
                }
                if p.cost.is_some() && !p.cost_calculated {
                    saw_cost = true;
                    break;
                }
            }
            if !saw_cost {
                if let Some(tp) = top {
                    let sorted: Vec<Amount> = balance.sorted().into_iter().cloned().collect();
                    let (mut x, mut y) = (sorted[0].clone(), sorted[1].clone());
                    if !x.is_realzero() && !y.is_realzero() {
                        let tc = self.posts[tp].amount.as_ref().unwrap().comm;
                        if x.comm != tc {
                            std::mem::swap(&mut x, &mut y);
                        }
                        let xp = comm_flags(comm_base(x.comm)) & F_PRIMARY != 0;
                        let yp = comm_flags(comm_base(y.comm)) & F_PRIMARY != 0;
                        if xp && !yp {
                            std::mem::swap(&mut x, &mut y);
                        }
                        let x_lot = x.annotation().map_or(false, |a| a.price.is_some());
                        let y_lot = y.annotation().map_or(false, |a| a.price.is_some());
                        let same_base = comm_base(x.comm) == comm_base(y.comm);
                        if !(same_base && x_lot && !y_lot) {
                            let comm = x.comm;
                            let per_unit = y.div(&x).map_err(|m| mk_err(self, m, last))?.abs().unrounded();
                            for &pid in &pids {
                                let p = &self.posts[pid];
                                if p.virt == 1 {
                                    continue;
                                }
                                if let Some(amt) = p.amount.clone() {
                                    if amt.comm == comm && p.virt == 0 {
                                        balance.sub_amount(&amt).ok();
                                        let c = per_unit.mul(&amt);
                                        balance.add_amount(&c).ok();
                                        let pm = &mut self.posts[pid];
                                        pm.cost = Some(c);
                                        pm.cost_calculated = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // exchange: record prices
        let date = self.xacts[xi].date;
        for &pid in &pids {
            let p = self.posts[pid].clone();
            if let (Some(a), Some(c)) = (&p.amount, &p.cost) {
                if a.comm == c.comm {
                    return Err(PErr { ctx: String::new(), msg: "A posting's cost must be of a different commodity than its amount".into(), line: last });
                }
                if !a.is_realzero() && a.has_commodity() && !p.ext.cost_virtual {
                    if let Ok(unit) = c.div(a) {
                        let mut unit = unit.abs();
                        // pool.cc exchange: a per-unit price that keeps its precision is rounded to
                        // quantity precision + cost commodity precision + extend_by_digits
                        if unit.keep && unit.has_commodity() {
                            let rp = a.prec as i32 + comm_precision(unit.comm) as i32 + EXTEND as i32;
                            unit.roundto(rp);
                        }
                        add_price(a.comm, DateTime { date: p.date.unwrap_or(date), secs: 0 }, unit);
                    }
                }
                // xact.cc phase 6: a sale against a lot price books the gain/loss
                // (lot basis - final cost) into the balance and the posting's cost
                if let Some(lot) = a.annotation().and_then(|an| an.price) {
                    if lot.comm == c.comm {
                        let mut basis = lot.mul(a);
                        basis.set_comm(lot.comm);
                        let basis = basis.unrounded();
                        if let Ok(mut gain) = basis.sub(c) {
                            if !gain.is_zero() {
                                if gain.has_commodity() {
                                    gain.roundto(comm_precision(gain.comm) as i32 + a.prec as i32);
                                }
                                let gain = gain.rounded();
                                if p.virt != 1 {
                                    balance.add_amount(&gain.reduced()).ok();
                                }
                                if let Ok(nc) = c.add(&gain) {
                                    self.posts[pid].cost = Some(nc);
                                }
                            }
                        }
                    }
                }
            }
        }
        // infer null posts
        if let Some(np) = null_post {
            self.posts[np].ext.calculated = true;
            let amts: Vec<Amount> = balance.sorted().into_iter().cloned().collect();
            if !balance.is_realzero() {
                let mut first = true;
                for a in amts {
                    let neg = a.neg();
                    if first {
                        self.posts[np].amount = Some(neg);
                        first = false;
                    } else {
                        let mut np2 = self.posts[np].clone();
                        np2.amount = Some(neg);
                        np2.generated = true;
                        let id = self.posts.len();
                        self.posts.push(np2);
                        self.xacts[xi].posts.push(id);
                    }
                }
                if first {
                    self.posts[np].amount = Some(first_zero.clone().unwrap_or_else(Amount::zero));
                }
            } else {
                self.posts[np].amount = Some(first_zero.clone().unwrap_or_else(Amount::zero));
            }
            balance = Balance::new();
        }
        if let Some(np) = vnull_post {
            self.posts[np].ext.calculated = true;
            let amts: Vec<Amount> = vbalance.sorted().into_iter().cloned().collect();
            let mut first = true;
            for a in amts {
                let neg = a.neg();
                if first {
                    self.posts[np].amount = Some(neg);
                    first = false;
                } else {
                    let mut np2 = self.posts[np].clone();
                    np2.amount = Some(neg);
                    np2.generated = true;
                    let id = self.posts.len();
                    self.posts.push(np2);
                    self.xacts[xi].posts.push(id);
                }
            }
            if first {
                self.posts[np].amount = Some(vfirst_zero.clone().unwrap_or_else(Amount::zero));
            }
            vbalance = Balance::new();
        }
        let _ = vbalance.is_zero();
        if !balance.is_zero() {
            let mag = self.magnitude(xi);
            return Err(unbalanced(self, &balance, &mag, path, line0, last, blk));
        }
        if !vbalance.is_zero() {
            let mag = self.magnitude(xi);
            return Err(unbalanced(self, &vbalance, &mag, path, line0, last, blk));
        }
        // xact_t::finalize phase 9: every posting amount is reduced (90m -> 5400s)
        let pids = self.xacts[xi].posts.clone();
        for pid in pids {
            if let Some(a) = self.posts[pid].amount.as_mut() {
                a.reduce();
            }
        }
        Ok(())
    }

    fn magnitude(&self, xi: usize) -> Balance {
        let mut b = Balance::new();
        for &pid in &self.xacts[xi].posts {
            let p = &self.posts[pid];
            if let Some(a) = p.cost.as_ref().or(p.amount.as_ref()) {
                if a.sign() > 0 {
                    let _ = b.add_amount(a);
                }
            }
        }
        b
    }
}

fn unbalanced(this: &Journal, bal: &Balance, mag: &Balance, path: &str, line0: usize, last: usize, blk: &[&str]) -> PErr {
    let mut ctx = this.item_ctx(path, line0, last, blk);
    ctx.push_str("Unbalanced remainder is:\n");
    ctx.push_str(&value_ctx(bal));
    ctx.push_str("Amount to balance against:\n");
    ctx.push_str(&value_ctx(mag));
    PErr { ctx, msg: "Transaction does not balance".into(), line: last }
}

fn value_ctx(b: &Balance) -> String {
    let mut s = String::new();
    b.print(&mut s, 20, 20, true);
    s.push('\n');
    s
}

/// `parse_tags` of a note: the metadata tags it declares (kept for other modules).
pub fn parse_tags(note: &str, out: &mut Vec<(String, String)>) {
    let _ = Journal::item_parse_tags(note, false, out);
}
