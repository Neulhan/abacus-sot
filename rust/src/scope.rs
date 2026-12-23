// scope.cc / lookup.cc / item.cc,post.cc,xact.cc,account.cc `lookup`: expression scopes that answer
// names like `amount`, `payee`, `account`, `date`, `tag("x")` for a post / xact / account.
//
// Each scope answers its own members first (post.cc, xact.cc, account.cc, then the item.cc names
// post and xact share), then the report-level functions and option names of functions.rs.
use crate::amount::*;
use crate::err::*;
use crate::expr::{self, Scope};
use crate::functions;
use crate::journal::*;
use crate::opts::Opts;
use crate::regex::Regex;
use crate::times::*;
use crate::value::*;

type CallResult = Result<Value, String>;

/// Evaluate `text` (a value expression) in `scope`.
pub fn eval_in(text: &str, scope: &dyn Scope) -> Out<Value> {
    let n = crate::report::parse_expr_full(text)?;
    match expr::evaluate(&n, scope) {
        Ok(v) => Ok(v),
        Err(e) => fail_expr(e),
    }
}

// ---------- tags (metadata.cc) ----------

type Tags<'a> = Vec<Vec<&'a (String, String)>>;

fn sorted_layer<'a>(tags: &'a [(String, String)]) -> Vec<&'a (String, String)> {
    let mut v: Vec<&(String, String)> = tags.iter().collect();
    v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    v
}

fn tag_value(t: &(String, String)) -> Value {
    if t.1.is_empty() {
        Value::Void
    } else {
        Value::Str(t.1.clone())
    }
}

fn mask_match(pat: &str, text: &str) -> bool {
    match Regex::new(pat, false) {
        Ok(r) => r.is_match(text),
        Err(_) => false,
    }
}

/// has_tag / meta: `get` picks `tag(...)` semantics (the value) over `has_tag(...)` (a flag).
fn tag_call(name: &str, args: &[Value], layers: &Tags, get: bool) -> CallResult {
    let err = |msg: String| functions::call_error(name, args, &[], &msg);
    let found: Option<Value> = match args.len() {
        1 => match &args[0] {
            Value::Str(s) => layers
                .iter()
                .find_map(|l| l.iter().find(|t| t.0.eq_ignore_ascii_case(s)).map(|t| tag_value(t))),
            Value::Mask(m) => layers.iter().find_map(|l| {
                l.iter().find(|t| mask_match(m, &t.0)).map(|t| tag_value(t))
            }),
            other => {
                return Err(err(format!("Expected string or mask for argument 1, but received {}", other.label())))
            }
        },
        2 => match (&args[0], &args[1]) {
            (Value::Mask(k), Value::Mask(v)) => layers.iter().find_map(|l| {
                l.iter()
                    .find(|t| mask_match(k, &t.0))
                    .and_then(|t| if !t.1.is_empty() && mask_match(v, &t.1) { Some(tag_value(t)) } else { None })
            }),
            (a, b) => {
                return Err(err(format!(
                    "Expected masks for arguments 1 and 2, but received {} and {}",
                    a.label(),
                    b.label()
                )))
            }
        },
        0 => return Err(err("Too few arguments to function".to_string())),
        _ => return Err(err("Too many arguments to function".to_string())),
    };
    if get {
        return Ok(found.unwrap_or(Value::Void));
    }
    // has_tag: presence, even when the tag has no value
    Ok(Value::Bool(has_any(args, layers)))
}

fn has_any(args: &[Value], layers: &Tags) -> bool {
    layers.iter().any(|l| match args {
        [Value::Str(s)] => l.iter().any(|t| t.0.eq_ignore_ascii_case(s)),
        [Value::Mask(m)] => l.iter().any(|t| mask_match(m, &t.0)),
        [Value::Mask(k), Value::Mask(v)] => l
            .iter()
            .find(|t| mask_match(k, &t.0))
            .map_or(false, |t| !t.1.is_empty() && mask_match(v, &t.1)),
        _ => false,
    })
}

// ---------- shared item.cc names ----------

struct Item<'a> {
    o: &'a Opts,
    date: Date,
    primary: Date,
    aux: Option<Date>,
    state: State,
    generated: bool,
    note: Option<String>,
    /// the item's own note (post: without the transaction's), which `comment` uses
    own_note: Option<String>,
    seq: i64,
    layers: Tags<'a>,
    pos: Option<&'a SourcePos>,
}

fn state_long(s: State) -> i64 {
    match s {
        State::Uncleared => 0,
        State::Cleared => 1,
        State::Pending => 2,
    }
}

/// The original keeps the text after `;` as written, so a note starts with the space that
/// followed the semicolon; the parsed model drops it, so put one back on every line.
fn raw_note(n: &str) -> String {
    if n.is_empty() {
        return String::new();
    }
    format!(" {}", n.replace('\n', "\n "))
}

fn comment_text(note: &Option<String>) -> String {
    match note {
        None => String::new(),
        Some(n) => {
            let mut buf = String::from(if n.chars().count() > 15 { "\n    ;" } else { "  ;" });
            let mut need_sep = false;
            for ch in n.chars() {
                if ch == '\n' {
                    need_sep = true;
                } else {
                    if need_sep {
                        buf.push_str("\n    ;");
                        need_sep = false;
                    }
                    buf.push(ch);
                }
            }
            buf
        }
    }
}

fn base_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

fn dir_name(path: &str) -> String {
    match path.rfind('/') {
        Some(0) => "/".to_string(),
        Some(i) => path[..i].to_string(),
        None => String::new(),
    }
}

/// item_t::lookup (names without a post/xact/account of their own).
fn item_member(it: &Item, name: &str, args: &[Value]) -> Option<CallResult> {
    let date_v = |d: Date| Ok(Value::Date(d));
    Some(match name {
        "actual" => Ok(Value::Bool(!it.generated)),
        "actual_date" | "primary_date" => date_v(it.primary),
        "addr" => Ok(Value::Int(0)),
        "aux_date" | "effective_date" => Ok(it.aux.map(Value::Date).unwrap_or(Value::Void)),
        "beg_line" => Ok(Value::Int(it.pos.map_or(0, |p| p.line as i64))),
        "beg_pos" | "end_pos" => Ok(Value::Int(0)),
        "end_line" => Ok(Value::Int(it.pos.map_or(0, |p| p.end_line as i64))),
        "cleared" => Ok(Value::Bool(it.state == State::Cleared)),
        "comment" => Ok(Value::Str(comment_text(&it.own_note))),
        "d" | "date" | "value_date" => date_v(it.date),
        "depth" => Ok(Value::Int(0)),
        "filename" => Ok(it.pos.map(|p| Value::Str(p.path.clone())).unwrap_or(Value::Void)),
        "filebase" => Ok(it.pos.map(|p| Value::Str(base_name(&p.path))).unwrap_or(Value::Void)),
        "filepath" => Ok(it.pos.map(|p| Value::Str(dir_name(&p.path))).unwrap_or(Value::Void)),
        "has_tag" | "has_meta" => tag_call(name, args, &it.layers, false),
        "is_account" | "parent" => Ok(Value::Bool(false)),
        "id" | "uuid" => Ok(Value::Str(match tag_lookup(&it.layers, "UUID") {
            Some(v) => v,
            None => it.seq.to_string(),
        })),
        "meta" | "tag" => tag_call(name, args, &it.layers, true),
        "note" => Ok(it.note.clone().map(Value::Str).unwrap_or(Value::Void)),
        "pending" => Ok(Value::Bool(it.state == State::Pending)),
        "status" | "state" => Ok(Value::Int(state_long(it.state))),
        "seq" => Ok(Value::Int(it.seq)),
        "uncleared" => Ok(Value::Bool(it.state == State::Uncleared)),
        _ => return None,
    })
}

fn tag_lookup(layers: &Tags, key: &str) -> Option<String> {
    layers.iter().find_map(|l| l.iter().find(|t| t.0.eq_ignore_ascii_case(key)).map(|t| t.1.clone()))
}

// ---------- report-level fallbacks ----------

fn option_expr(o: &Opts, which: &str) -> String {
    let dflt = |opt: &str, d: &str| o.get(opt).filter(|s| !s.is_empty() && s.as_str() != which).cloned().unwrap_or_else(|| d.to_string());
    match which {
        "amount_expr" => dflt("amount", "amount"),
        "total_expr" => dflt("total", "total"),
        "display_amount" | "t" => dflt("display_amount", "amount_expr"),
        "display_total" | "T" => dflt("display_total", "total_expr"),
        _ => dflt("display_account", "account"),
    }
}

fn eval_text(scope: &dyn Scope, text: &str) -> CallResult {
    match eval_in(text, scope) {
        Ok(v) => Ok(v),
        Err(Failure::Msg(m)) => {
            let msg = m.rsplit("Error: ").next().unwrap_or(&m).trim_end_matches('\n').to_string();
            Err(msg)
        }
    }
}

/// What report_t answers for any scope: option-expression functions, `format`, then functions.rs.
fn report_level(scope: &dyn Scope, o: &Opts, name: &str, args: &[Value]) -> Option<CallResult> {
    match name {
        "amount_expr" | "total_expr" | "display_amount" | "display_total" | "display_account" | "t" | "T" => {
            Some(eval_text(scope, &option_expr(o, name)))
        }
        "should_bold" => Some(match o.get("bold_if") {
            Some(t) if !t.is_empty() => eval_text(scope, t),
            _ => Ok(Value::Bool(false)),
        }),
        _ => functions::call_builtin_with(name, args, Some(o)),
    }
}

// ---------- post ----------

/// Scope for one post (index into `j.posts`). `o` answers option lookups (`--foo` names).
pub struct PostScope2<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
    pub post: usize,
}

fn depth_of(j: &Journal, a: usize) -> i64 {
    let mut d = 0;
    let mut cur = Some(a);
    while let Some(c) = cur {
        if j.accounts[c].parent.is_none() && j.accounts[c].name.is_empty() {
            break;
        }
        d += 1;
        cur = j.accounts[c].parent;
    }
    d
}

/// Parse-order sequence numbers count every transaction and every post, in file order.
fn xact_base(j: &Journal, xact: usize) -> i64 {
    j.xacts[..xact].iter().map(|x| 1 + x.posts.len() as i64).sum()
}

fn post_index(j: &Journal, xact: usize, post: usize) -> usize {
    j.xacts[xact].posts.iter().position(|&q| q == post).unwrap_or(0)
}

fn amount_or_zero(a: &Option<Amount>) -> Value {
    match a {
        Some(a) => Value::Amount(a.clone()),
        None => Value::Int(0),
    }
}

/// post_t::payee(): a `Payee` tag (own or inherited from the xact) or else the xact payee.
pub fn post_payee(j: &Journal, pid: usize) -> String {
    post_payee_of(j, &j.posts[pid])
}

pub fn post_payee_of(j: &Journal, p: &Post) -> String {
    match tag_lookup(&tags_of_post(j, p), "Payee") {
        Some(s) if !s.is_empty() => s,
        _ => j.xacts[p.xact].payee.clone(),
    }
}

fn tags_of_post<'a>(j: &'a Journal, p: &'a Post) -> Tags<'a> {
    vec![sorted_layer(&p.tags), sorted_layer(&j.xacts[p.xact].tags)]
}

impl<'a> PostScope2<'a> {
    fn item(&self) -> Item<'a> {
        let p = &self.j.posts[self.post];
        let x = &self.j.xacts[p.xact];
        let primary = p.date.unwrap_or(x.date);
        let aux = p.aux.or(x.aux);
        let (pn, xn) = (raw_note(&p.note), raw_note(&x.note));
        let note = if pn.is_empty() && xn.is_empty() {
            None
        } else if xn.is_empty() {
            Some(pn)
        } else if pn.is_empty() {
            Some(xn)
        } else {
            Some(format!("{}\n{}", pn, xn))
        };
        Item {
            o: self.o,
            date: crate::report::post_date(self.j, self.o, p),
            primary,
            aux,
            state: p.state.unwrap_or(x.state),
            generated: p.generated,
            note,
            own_note: if p.note.is_empty() { None } else { Some(raw_note(&p.note)) },
            seq: xact_base(self.j, p.xact) + 1 + post_index(self.j, p.xact, self.post) as i64 + 1,
            layers: tags_of_post(self.j, p),
            pos: p.ext.pos.as_ref(),
        }
    }

    fn payee(&self) -> String {
        let p = &self.j.posts[self.post];
        match tag_lookup(&tags_of_post(self.j, p), "Payee") {
            Some(s) if !s.is_empty() => s,
            _ => self.j.xacts[p.xact].payee.clone(),
        }
    }

    fn cost_value(&self) -> Value {
        let p = &self.j.posts[self.post];
        match (&p.cost, &p.amount) {
            (Some(c), _) => Value::Amount(c.clone()),
            (None, Some(a)) => match a.annotation().and_then(|an| an.price) {
                Some(price) => Value::Amount(a.mul(&price)),
                None => Value::Amount(a.clone()),
            },
            (None, None) => Value::Int(0),
        }
    }

    fn member(&self, name: &str, args: &[Value]) -> Option<CallResult> {
        let p = &self.j.posts[self.post];
        let x = &self.j.xacts[p.xact];
        let acct = &self.j.accounts[p.account];
        Some(match name {
            "a" | "amount" | "total" | "O" => Ok(amount_or_zero(&p.amount)),
            "account" => match args.first() {
                None => Ok(Value::Str(acct.full.clone())),
                Some(v) if v.is_null() => Ok(Value::Str(acct.full.clone())),
                // a width (a true integer, not an amount literal): shorten the name to fit
                Some(Value::Int(n)) => {
                    let n = *n;
                    Ok(Value::Str(if n > 2 {
                        functions::truncate_string(&acct.full, (n - 2) as usize, 2)
                    } else {
                        acct.full.clone()
                    }))
                }
                // another account by name: a scope value, which expressions here cannot hold
                Some(Value::Str(_)) | Some(Value::Mask(_)) => Ok(Value::Void),
                Some(other) => Err(functions::call_error(
                    name,
                    args,
                    &[],
                    &format!("Expected string or mask for argument 1, but received {}", other.label()),
                )),
            },
            "account_base" => Ok(Value::Str(acct.name.clone())),
            "account_id" => Ok(Value::Int(1 + acct.posts.iter().position(|&q| q == self.post).unwrap_or(0) as i64)),
            "b" | "cost" => Ok(self.cost_value()),
            "code" => Ok(if x.code.is_empty() { Value::Void } else { Value::Str(x.code.clone()) }),
            "capital_gain" => Ok(Value::Int(0)),
            "cost_calculated" => Ok(Value::Bool(p.cost_calculated)),
            "count" | "n" | "N" | "index" => Ok(Value::Int(1)),
            "calculated" => Ok(Value::Bool(false)),
            "commodity" => match args.first() {
                Some(v) if !v.is_null() => match v {
                    Value::Balance(b) if b.amounts.len() == 1 => Ok(Value::Str(comm_base_symbol(b.amounts[0].comm))),
                    Value::Balance(_) => Ok(Value::Str(String::new())),
                    other => other
                        .to_amount()
                        .map(|a| Value::Str(comm_base_symbol(a.comm)))
                        .map_err(|m| functions::call_error(name, args, &[], &m)),
                },
                _ => Ok(Value::Str(p.amount.as_ref().map_or(String::new(), |a| comm_base_symbol(a.comm)))),
            },
            "checkin" => Ok(p.ext.checkin.map(Value::DateTime).unwrap_or(Value::Void)),
            "checkout" => Ok(p.ext.checkout.map(Value::DateTime).unwrap_or(Value::Void)),
            "display_account" => {
                let base = match eval_text(self, &option_expr(self.o, "display_account")) {
                    Ok(v) => v,
                    Err(m) => return Some(Err(m)),
                };
                match (base, p.virt) {
                    (Value::Str(s), 1) => Ok(Value::Str(format!("({})", s))),
                    (Value::Str(s), 2) => Ok(Value::Str(format!("[{}]", s))),
                    (v, _) => Ok(v),
                }
            }
            "depth" => Ok(Value::Int(depth_of(self.j, p.account))),
            "datetime" => Ok(Value::DateTime(p.ext.checkin.unwrap_or(DateTime { date: self.item().date, secs: 0 }))),
            "has_cost" => Ok(Value::Bool(
                p.cost.is_some() || p.amount.as_ref().map_or(false, |a| a.annotation().map_or(false, |an| an.price.is_some())),
            )),
            "magnitude" => Ok(xact_magnitude(self.j, p.xact)),
            "note" => Ok(self.item().note.map(Value::Str).unwrap_or(Value::Void)),
            "post" | "parent" | "xact" => Ok(Value::Void),
            "payee" => Ok(Value::Str(self.payee())),
            "payee_changed" => Ok(Value::Bool(false)),
            "primary" => Ok(Value::Bool(p.amount.as_ref().map_or(false, |a| comm_flags(a.comm) & F_PRIMARY != 0))),
            "price" => Ok(match (&p.cost, &p.amount) {
                (Some(c), _) => Value::Amount(c.clone()),
                _ => self.cost_value(),
            }),
            "real" | "R" => Ok(Value::Bool(p.virt == 0)),
            "use_direct_amount" => Ok(Value::Bool(false)),
            "virtual" => Ok(Value::Bool(p.virt != 0)),
            "xact_id" => Ok(Value::Int(1 + post_index(self.j, p.xact, self.post) as i64)),
            _ => return item_member(&self.item(), name, args),
        })
    }
}

/// xact_t::magnitude: the positive side of the transaction, as one value.
fn xact_magnitude(j: &Journal, xact: usize) -> Value {
    let mut b = Balance::new();
    for &pid in &j.xacts[xact].posts {
        let p = &j.posts[pid];
        if p.virt != 0 {
            continue;
        }
        if let Some(a) = p.cost.as_ref().or(p.amount.as_ref()) {
            if a.sign() > 0 {
                let _ = b.add_amount(a);
            }
        }
    }
    Value::Balance(b).simplify()
}

impl<'a> Scope for PostScope2<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match self.member(name, &[]) {
            Some(Ok(v)) => Some(v),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if let Some(r) = self.member(name, args) {
            return Some(r);
        }
        report_level(self, self.o, name, args)
    }
}

// ---------- account ----------

/// Scope for one account (index into `j.accounts`).
pub struct AccountScope<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
    pub account: usize,
}

fn family_posts(j: &Journal, a: usize, out: &mut Vec<usize>) {
    out.extend(j.accounts[a].posts.iter().copied());
    for &c in &j.accounts[a].children {
        family_posts(j, c, out);
    }
}

fn posts_value(j: &Journal, posts: &[usize]) -> Value {
    let mut b = Balance::new();
    for &pid in posts {
        if let Some(a) = &j.posts[pid].amount {
            let _ = b.add_amount(a);
        }
    }
    Value::Balance(b).simplify()
}

impl<'a> AccountScope<'a> {
    fn layers(&self) -> Tags<'a> {
        // the account's own tags, then each parent's (this model has no master account to stop at)
        let mut out = vec![];
        let mut cur = Some(self.account);
        while let Some(c) = cur {
            if let Some(d) = self.j.account_decls.get(&self.j.accounts[c].full) {
                out.push(sorted_layer(&d.tags));
            }
            cur = self.j.accounts[c].parent;
        }
        out
    }

    fn member(&self, name: &str, args: &[Value]) -> Option<CallResult> {
        let j = self.j;
        let a = &j.accounts[self.account];
        let own: Vec<usize> = a.posts.clone();
        let mut fam = vec![];
        family_posts(j, self.account, &mut fam);
        Some(match name {
            "a" | "amount" => Ok(posts_value(j, &own)),
            "total" | "O" => Ok(posts_value(j, &fam)),
            "account" => match args.first() {
                Some(Value::Str(_)) | Some(Value::Mask(_)) => Ok(Value::Void),
                Some(v) if !v.is_null() => Ok(Value::Void),
                _ => Ok(Value::Str(a.full.clone())),
            },
            "account_base" => Ok(Value::Str(a.name.clone())),
            "addr" => Ok(Value::Int(0)),
            "count" | "N" => Ok(Value::Int(fam.len() as i64)),
            "subcount" | "n" | "is_index" => Ok(Value::Int(own.len() as i64)),
            "cost" => Err(functions::call_error(name, args, &[], "An account does not have a 'cost' value")),
            "d" | "date" => {
                let latest = fam.iter().map(|&p| crate::report::post_date(j, self.o, &j.posts[p])).max();
                Ok(latest.map(Value::Date).unwrap_or(Value::Void))
            }
            "depth" | "l" => Ok(Value::Int(depth_of(j, self.account))),
            "depth_parent" => Ok(Value::Int(display_depth(j, self.account))),
            "depth_spacer" => Ok(Value::Str("  ".repeat(display_depth(j, self.account) as usize))),
            "display_parent" | "parent" => Ok(Value::Void),
            "earliest" => Ok(fam
                .iter()
                .map(|&p| crate::report::post_date(j, self.o, &j.posts[p]))
                .min()
                .map(Value::Date)
                .unwrap_or(Value::Void)),
            "latest" => Ok(own
                .iter()
                .map(|&p| crate::report::post_date(j, self.o, &j.posts[p]))
                .max()
                .map(Value::Date)
                .unwrap_or(Value::Void)),
            "has_children_to_display" => Ok(Value::Bool(!a.children.is_empty())),
            "has_tag" | "has_meta" => tag_call(name, args, &self.layers(), false),
            "meta" | "tag" => tag_call(name, args, &self.layers(), true),
            "is_account" => Ok(Value::Bool(true)),
            "note" => Ok(j
                .account_decls
                .get(&a.full)
                .and_then(|d| d.note.clone())
                .map(Value::Str)
                .unwrap_or(Value::Void)),
            "partial_account" => {
                let flat = args.first().map_or(false, |v| v.to_bool().unwrap_or(false));
                Ok(Value::Str(partial_name(j, self.account, flat)))
            }
            "use_direct_amount" => Ok(Value::Bool(false)),
            _ => return None,
        })
    }
}

/// Ancestors (below the master account) that a tree report would show: those that branch or carry
/// postings of their own. An ancestor with one child and no postings is folded away.
fn display_depth(j: &Journal, a: usize) -> i64 {
    let mut d = 0;
    let mut cur = j.accounts[a].parent;
    while let Some(c) = cur {
        if j.accounts[c].children.len() > 1 || !j.accounts[c].posts.is_empty() {
            d += 1;
        }
        cur = j.accounts[c].parent;
    }
    d
}

/// account_t::partial_name: without --flat, climb while the parent has a single child.
fn partial_name(j: &Journal, a: usize, flat: bool) -> String {
    let mut pname = j.accounts[a].name.clone();
    let mut cur = j.accounts[a].parent;
    while let Some(c) = cur {
        if !flat && j.accounts[c].children.len() > 1 {
            break;
        }
        pname = format!("{}:{}", j.accounts[c].name, pname);
        cur = j.accounts[c].parent;
    }
    pname
}

impl<'a> Scope for AccountScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match self.member(name, &[]) {
            Some(Ok(v)) => Some(v),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if let Some(r) = self.member(name, args) {
            return Some(r);
        }
        report_level(self, self.o, name, args)
    }
}

#[cfg(test)]
#[path = "scope_tests.rs"]
mod tests;

// ---------- xact ----------

/// Scope for one transaction.
pub struct XactScope<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
    pub xact: usize,
}

impl<'a> XactScope<'a> {
    fn item(&self) -> Item<'a> {
        let x = &self.j.xacts[self.xact];
        Item {
            o: self.o,
            date: if self.o.has("aux_date") { x.aux.unwrap_or(x.date) } else { x.date },
            primary: x.date,
            aux: x.aux,
            state: x.state,
            generated: false,
            note: if x.note.is_empty() { None } else { Some(raw_note(&x.note)) },
            own_note: if x.note.is_empty() { None } else { Some(raw_note(&x.note)) },
            seq: xact_base(self.j, self.xact) + 1,
            layers: vec![sorted_layer(&x.tags)],
            pos: x.ext.pos.as_ref(),
        }
    }

    fn member(&self, name: &str, args: &[Value]) -> Option<CallResult> {
        let x = &self.j.xacts[self.xact];
        Some(match name {
            "code" => Ok(if x.code.is_empty() { Value::Void } else { Value::Str(x.code.clone()) }),
            "magnitude" => Ok(xact_magnitude(self.j, self.xact)),
            "p" | "payee" => Ok(Value::Str(x.payee.clone())),
            _ => return item_member(&self.item(), name, args),
        })
    }
}

impl<'a> Scope for XactScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match self.member(name, &[]) {
            Some(Ok(v)) => Some(v),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if let Some(r) = self.member(name, args) {
            return Some(r);
        }
        report_level(self, self.o, name, args)
    }
}
