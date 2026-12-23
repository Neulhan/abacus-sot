// `select` (select.cc): SQL-like front end over the posts / xacts / accounts reports.
//
//   select COLUMNS [from posts|xacts|accounts|commodities] [where EXPR] [display EXPR]
//          [collect EXPR] [group by EXPR] [style STYLE]
//
// The text after `select` is cut into clauses by one regular expression (the keywords are not
// anchored, `from posts limit 2` is just an unknown `from` argument); each column becomes one
// field of the output line.
use crate::balance::Balance;
use crate::cmds::{date_format, truncate};
use crate::err::*;
use crate::expr::{self, Node, Scope};
use crate::journal::*;
use crate::report::*;
use crate::times::*;
use crate::value::Value;
use crate::width::{display_width, justify_into};

// ---------------------------------------------------------------------------------------------
// clause splitting

#[allow(dead_code)]
const CLAUSE_RE: &str = "(select|from|where|display|collect|group\\s+by|style)\\s+(.+?)(?=(\\s+(from|where|display|collect|group\\s+by|style)\\s+|$))";

struct Clause {
    keyword: String,
    arg: String,
}

fn kw_at(cs: &[char], i: usize) -> Option<(String, usize)> {
    let lower: Vec<char> = cs[i..].iter().map(|c| c.to_ascii_lowercase()).collect();
    let try_word = |w: &str| -> Option<usize> {
        let wc: Vec<char> = w.chars().collect();
        if lower.len() >= wc.len() && lower[..wc.len()] == wc[..] { Some(wc.len()) } else { None }
    };
    for w in ["select", "from", "where", "display", "collect"] {
        if let Some(n) = try_word(w) {
            return Some((w.to_string(), n));
        }
    }
    if let Some(n) = try_word("group") {
        let mut k = n;
        while k < lower.len() && lower[k].is_whitespace() {
            k += 1;
        }
        if k > n && lower.len() >= k + 2 && lower[k] == 'b' && lower[k + 1] == 'y' {
            return Some(("group by".to_string(), k + 2));
        }
    }
    if let Some(n) = try_word("style") {
        return Some(("style".to_string(), n));
    }
    None
}

fn split_clauses(text: &str) -> Out<Vec<Clause>> {
    let cs: Vec<char> = text.chars().collect();
    let n = cs.len();
    let mut out = vec![];
    let mut i = 0usize;
    while i < n {
        let (kw, klen) = match kw_at(&cs, i) {
            Some(k) => k,
            None => {
                i += 1;
                continue;
            }
        };
        let mut a = i + klen;
        let ws0 = a;
        while a < n && cs[a].is_whitespace() {
            a += 1;
        }
        if a == ws0 || a >= n {
            i += 1;
            continue;
        }
        // lazy argument: shortest run (>= 1 char, no newline) followed by `\s+ keyword \s+` or the end
        let mut e = a + 1;
        let mut found = None;
        while e <= n {
            if cs[e - 1] == '\n' {
                break;
            }
            let mut ok = e == n;
            if !ok && cs[e].is_whitespace() {
                let mut k = e;
                while k < n && cs[k].is_whitespace() {
                    k += 1;
                }
                if let Some((_, l)) = kw_at(&cs, k) {
                    let m = k + l;
                    if m < n && cs[m].is_whitespace() {
                        ok = true;
                    }
                }
            }
            if ok {
                found = Some(e);
                break;
            }
            e += 1;
        }
        match found {
            Some(e) => {
                out.push(Clause { keyword: kw, arg: cs[a..e].iter().collect() });
                i = e;
            }
            None => i += 1,
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// columns

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ident {
    None,
    Date,
    Payee,
    Account,
    Amount,
    Total,
}

/// The last of date/aux_date/payee/account/amount/total met reading the expression left to right.
fn principal(n: &Node, ident: &mut Ident) {
    let cs: Vec<char> = n.text().chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' || c == '\'' {
            i += 1;
            while i < cs.len() && cs[i] != c {
                i += 1;
            }
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            let st = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                i += 1;
            }
            let name: String = cs[st..i].iter().collect();
            match name.as_str() {
                "date" | "aux_date" => *ident = Ident::Date,
                "payee" => *ident = Ident::Payee,
                "account" => *ident = Ident::Account,
                "amount" => *ident = Ident::Amount,
                "total" => *ident = Ident::Total,
                _ => {}
            }
        } else {
            i += 1;
        }
    }
}

/// `account` in a column becomes `display_account` (select.cc get_principal_identifiers)
fn display_idents(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' || c == '\'' {
            out.push(c);
            i += 1;
            while i < cs.len() && cs[i] != c {
                out.push(cs[i]);
                i += 1;
            }
            if i < cs.len() {
                out.push(cs[i]);
                i += 1;
            }
        } else if c.is_alphabetic() || c == '_' {
            let st = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                i += 1;
            }
            let name: String = cs[st..i].iter().collect();
            if name == "account" {
                out.push_str("display_account");
            } else {
                out.push_str(&name);
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Split `text` at commas that are not inside brackets or quotes.
fn split_columns(text: &str) -> Vec<String> {
    let mut parts = vec![];
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut prev = '\0';
    for c in text.chars() {
        if let Some(q) = quote {
            cur.push(c);
            if c == q && prev != '\\' {
                quote = None;
            }
            prev = c;
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => parts.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
        prev = c;
    }
    parts.push(cur);
    parts
}

struct Column {
    node: Node,
    ident: Ident,
}

struct Widths {
    date: usize,
    payee: usize,
    account: usize,
    amount: usize,
    total: usize,
    meta: usize,
}

fn opt_usize(o: &crate::opts::Opts, name: &str) -> Option<usize> {
    o.get(name).and_then(|s| s.trim().parse::<usize>().ok())
}

fn terminal_columns(o: &crate::opts::Opts) -> usize {
    if let Some(c) = opt_usize(o, "columns") {
        return c;
    }
    if o.has("wide") {
        return 132;
    }
    if let Ok(c) = std::env::var("COLUMNS") {
        if let Ok(n) = c.trim().parse::<usize>() {
            return n;
        }
    }
    80
}

fn compute_widths(o: &crate::opts::Opts, cols: &[Column], fmt: &str) -> Widths {
    let cols_n = terminal_columns(o);
    let date_width = opt_usize(o, "date_width").unwrap_or_else(|| display_width(&strftime(fmt, today(), 0)));
    let colsf = cols_n as f64;
    let mut payee_width = match opt_usize(o, "payee_width") {
        Some(w) => w,
        None => {
            if o.has("period") {
                date_width + 3
            } else {
                (colsf * 0.263157) as usize
            }
        }
    };
    let mut account_width = opt_usize(o, "account_width").unwrap_or((colsf * 0.302631) as usize);
    let amount_width = opt_usize(o, "amount_width").unwrap_or((colsf * 0.157894) as usize);
    let total_width = opt_usize(o, "total_width").unwrap_or(amount_width);
    let meta_width = opt_usize(o, "meta_width").unwrap_or(10);

    let mut saw_payee = false;
    let mut saw_account = false;
    let mut needed = 0usize;
    for c in cols {
        match c.ident {
            Ident::Date => needed += date_width + 1,
            Ident::Payee => {
                needed += payee_width + 1;
                saw_payee = true;
            }
            Ident::Account => {
                needed += account_width + 1;
                saw_account = true;
            }
            Ident::Amount => needed += amount_width + 1,
            Ident::Total => needed += total_width + 1,
            Ident::None => needed += meta_width + 1,
        }
    }
    let grow_payee = saw_payee && !o.has("period");
    while (saw_account || grow_payee) && needed < cols_n {
        if saw_account && needed < cols_n {
            account_width += 1;
            needed += 1;
            if needed < cols_n {
                account_width += 1;
                needed += 1;
            }
        }
        if grow_payee && needed < cols_n {
            payee_width += 1;
            needed += 1;
        }
    }
    while (saw_account || saw_payee) && needed > cols_n && account_width > 5 && payee_width > 5 {
        if saw_account && needed > cols_n {
            account_width -= 1;
            needed -= 1;
            if needed > cols_n {
                account_width -= 1;
                needed -= 1;
            }
        }
        if saw_payee && needed > cols_n {
            payee_width -= 1;
            needed -= 1;
        }
    }
    // Widths given as options win over the fitted ones (the original stores the fitted value
    // only when the option was not given).
    Widths {
        date: date_width,
        payee: opt_usize(o, "payee_width").unwrap_or(payee_width),
        account: opt_usize(o, "account_width").unwrap_or(account_width),
        amount: amount_width,
        total: total_width,
        meta: meta_width,
    }
}

// ---------------------------------------------------------------------------------------------
// evaluation scope: the post plus the running amount/total of the report

struct SelScope<'a> {
    inner: PostScope<'a>,
    amount: Value,
    total: Value,
}

impl<'a> Scope for SelScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "amount" | "display_amount" => Some(self.amount.clone()),
            "total" | "display_total" => Some(self.total.clone()),
            "display_account" => {
                let name = self.inner.j.accounts[self.inner.p.account].full.clone();
                Some(Value::Str(match self.inner.p.virt {
                    1 => format!("({})", name),
                    2 => format!("[{}]", name),
                    _ => name,
                }))
            }
            "aux_date" => Some(Value::Date(self.inner.p.aux.or(self.inner.j.xacts[self.inner.p.xact].aux).unwrap_or(self.inner.date))),
            _ => self.inner.lookup(name),
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if matches!(name, "tag" | "meta" | "has_tag" | "has_meta") {
            let key = args.first().map(|v| v.to_str()).unwrap_or_default();
            let found = self.inner.p.tags.iter().find(|(k, _)| *k == key);
            return Some(Ok(match name {
                "has_tag" | "has_meta" => Value::Bool(found.is_some()),
                _ => match found {
                    Some((_, v)) if !v.is_empty() => Value::Str(v.clone()),
                    _ => Value::Str(String::new()),
                },
            }));
        }
        self.inner.call(name, args)
    }
}

fn scope_for<'a>(ctx: &'a Ctx, r: &RP, total: Value) -> SelScope<'a> {
    let p = &ctx.j.posts[r.post];
    SelScope { inner: PostScope { j: ctx.j, p, date: r.date, depth: None }, amount: r.amount.clone(), total }
}

fn eval_in(n: &Node, sc: &dyn Scope) -> Out<Value> {
    match expr::evaluate(n, sc) {
        Ok(v) => Ok(v),
        Err(e) => fail_expr(e),
    }
}

fn truthy(v: &Value) -> bool {
    v.to_bool().unwrap_or(false)
}

// ---------------------------------------------------------------------------------------------
// posts

fn display_value(o: &crate::opts::Opts, v: &Value) -> Value {
    let (kp, kd, kt) = lot_keep(o);
    v.strip_with(kp, kd, kt)
}

fn render_column(ctx: &Ctx, w: &Widths, c: &Column, sc: &dyn Scope, thus_far: &mut usize, fmt: &str, partial: Option<&str>) -> Out<String> {
    let o = ctx.o;
    if let (Ident::Account, Some(p)) = (c.ident, partial) {
        // accounts report: the partial account name, as is
        return Ok(p.to_string());
    }
    let v = eval_in(&c.node, sc)?;
    let mut out = String::new();
    match c.ident {
        Ident::Date => {
            let s = match &v {
                Value::Date(d) => strftime(fmt, *d, 0),
                Value::DateTime(t) => strftime(fmt, t.date, t.secs),
                other => other.to_str(),
            };
            justify_into(&mut out, &s, w.date as i32, false);
            *thus_far += w.date + 1;
        }
        Ident::Payee => {
            let s = truncate(&v.to_str(), w.payee, 0);
            justify_into(&mut out, &s, w.payee as i32, false);
            *thus_far += w.payee + 1;
        }
        Ident::Account => {
            let abbrev = opt_usize(o, "abbrev_len").unwrap_or(2);
            let s = truncate(&v.to_str(), w.account, abbrev);
            justify_into(&mut out, &s, w.account as i32, false);
            *thus_far += w.account + 1;
        }
        Ident::Amount | Ident::Total => {
            let width = if c.ident == Ident::Amount { w.amount } else { w.total };
            let latter = *thus_far + width;
            let shown = display_value(o, &v);
            out = shown.print(width as i32, latter as i32, true);
            *thus_far = latter + 1;
        }
        Ident::None => {
            let text = match &v {
                Value::Bool(b) => (if *b { "true" } else { "false" }).to_string(),
                other => other.to_str(),
            };
            let s = truncate(&text, w.meta, 0);
            justify_into(&mut out, &s, w.meta as i32, false);
            *thus_far += w.meta + 1;
        }
    }
    Ok(out)
}

fn render_row(ctx: &Ctx, w: &Widths, cols: &[Column], sc: &dyn Scope, fmt: &str, partial: Option<&str>) -> Out<String> {
    let mut line = String::new();
    let mut thus_far = 0usize;
    for (i, c) in cols.iter().enumerate() {
        if i > 0 {
            line.push(' ');
        }
        line.push_str(&render_column(ctx, w, c, sc, &mut thus_far, fmt, partial)?);
    }
    line.push('\n');
    Ok(line)
}

fn parse_opt_expr(ctx: &Ctx, name: &str) -> Out<Option<Node>> {
    match ctx.o.get(name) {
        Some(t) => Ok(Some(parse_expr_full(t)?)),
        None => Ok(None),
    }
}

fn sort_rps(ctx: &Ctx, rps: &mut Vec<RP>, text: &str) -> Out<()> {
    let keys_src = parse_sort(text)?;
    let mut keyed: Vec<(Vec<(Value, bool)>, RP)> = vec![];
    for r in rps.drain(..) {
        let sc = scope_for(ctx, &r, Value::Void);
        let mut ks = vec![];
        for (n, inv) in &keys_src {
            ks.push((eval_in(n, &sc)?, *inv));
        }
        keyed.push((ks, r));
    }
    keyed.sort_by(|a, b| {
        if sort_keys_lt(&a.0, &b.0) {
            std::cmp::Ordering::Less
        } else if sort_keys_lt(&b.0, &a.0) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    rps.extend(keyed.into_iter().map(|k| k.1));
    Ok(())
}

fn related_posts(ctx: &Ctx, rps: Vec<RP>) -> Vec<RP> {
    let j = ctx.j;
    let o = ctx.o;
    let matched: Vec<usize> = rps.iter().map(|r| r.post).collect();
    let xacts: Vec<usize> = rps.iter().map(|r| r.xact).collect();
    let all = o.has("related_all");
    let mut out = vec![];
    for (pid, p) in j.posts.iter().enumerate() {
        if xacts.contains(&p.xact) && (all || !matched.contains(&pid)) {
            let a = value_of_post_pub(ctx, p);
            out.push(RP { post: pid, xact: p.xact, account: p.account, date: post_date(j, o, p), amount: Value::Amount(a), total: Value::Void, label: None, acct_name: None });
        }
    }
    out
}

fn head_tail(rps: Vec<(RP, Value)>, head: i64, tail: i64) -> Vec<(RP, Value)> {
    if rps.is_empty() || (head == 0 && tail == 0) {
        return rps;
    }
    let mut l = 0i64;
    let mut x = rps[0].0.xact;
    for r in &rps {
        if r.0.xact != x {
            l += 1;
            x = r.0.xact;
        }
    }
    l += 1;
    let mut x = rps[0].0.xact;
    let mut i = 0i64;
    let mut out = vec![];
    for r in rps {
        if r.0.xact != x {
            x = r.0.xact;
            i += 1;
        }
        let mut print = false;
        if head != 0 {
            if head > 0 && i < head {
                print = true;
            } else if head < 0 && i >= -head {
                print = true;
            }
        }
        if !print && tail != 0 {
            if tail > 0 && l - i <= tail {
                print = true;
            } else if tail < 0 && l - i > -tail {
                print = true;
            }
        }
        if print {
            out.push(r);
        }
    }
    out
}

type Groups = Vec<(Option<Value>, Vec<RP>)>;

/// `group by`: bucket the posts by the value of the expression, buckets in value order.
fn group_rps(ctx: &Ctx, rps: Vec<RP>, group_by: &Option<Node>) -> Out<Groups> {
    let mut groups: Groups = vec![];
    let n = match group_by {
        None => {
            groups.push((None, rps));
            return Ok(groups);
        }
        Some(n) => n,
    };
    for r in rps {
        let key = {
            let sc = scope_for(ctx, &r, Value::Void);
            eval_in(n, &sc)?
        };
        if key.is_null() {
            continue;
        }
        let mut at = groups.len();
        let mut found = false;
        for (idx, (k, _)) in groups.iter().enumerate() {
            let k = match k {
                Some(k) => k,
                None => continue,
            };
            let (lt, gt) = crate::compare::lt_gt(&key, k).unwrap_or((false, false));
            if !lt && !gt {
                at = idx;
                found = true;
                break;
            }
            if lt {
                at = idx;
                break;
            }
        }
        if found {
            groups[at].1.push(r);
        } else {
            groups.insert(at, (Some(key), vec![r]));
        }
    }
    Ok(groups)
}

pub(crate) fn print_title(o: &crate::opts::Opts, out: &mut String, first_title: &mut bool, title: &str) {
    if o.has("no_titles") {
        return;
    }
    if *first_title {
        *first_title = false;
    } else {
        out.push('\n');
    }
    match o.get("group_title_format") {
        Some(f) => out.push_str(&f.replace("%(value)", title).replace("\\n", "\n")),
        None => {
            out.push_str(title);
            out.push('\n');
        }
    }
}

struct PostsReport<'a> {
    cols: Vec<Column>,
    group_by: Option<Node>,
    collect: Option<Node>,
    display: Option<Node>,
    only: Option<Node>,
    ctx: &'a Ctx<'a>,
}

fn run_posts(ctx: &Ctx, cols: Vec<Column>, group_by: Option<Node>, collect_expr: Option<Node>, out: &mut String) -> Out<()> {
    let o = ctx.o;
    let rep = PostsReport { cols, group_by, collect: collect_expr, display: parse_opt_expr(ctx, "display")?, only: parse_opt_expr(ctx, "only")?, ctx };
    let fmt = date_format(ctx);
    let w = compute_widths(o, &rep.cols, &fmt);

    let mut rps = collect(ctx, &[], false)?;
    if o.has("related") || o.has("related_all") {
        rps = related_posts(ctx, rps);
    }
    // `collect` replaces the post amount
    if let Some(n) = &rep.collect {
        for r in rps.iter_mut() {
            let v = {
                let sc = scope_for(ctx, r, Value::Void);
                eval_in(n, &sc)?
            };
            r.amount = v;
        }
    }
    let groups = group_rps(ctx, rps, &rep.group_by)?;

    let head = o.get("head").and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0);
    let tail = o.get("tail").and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0);
    let mut first_title = true;
    for (key, mut grp) in groups {
        if let Some(s) = o.get("sort") {
            sort_rps(ctx, &mut grp, s)?;
        }
        // running totals over every post of the group
        let mut run = Balance::new();
        let mut rows: Vec<(RP, Value)> = vec![];
        for r in grp {
            if let Ok(b) = r.amount.to_balance() {
                let _ = run.add_balance(&b);
            }
            let total = Value::Balance(run.clone()).simplify();
            rows.push((r, total));
        }
        // only / display hide posts without changing the totals
        let mut shown: Vec<(RP, Value)> = vec![];
        for (r, t) in rows {
            let mut keep = true;
            // display_filter_posts: a posting whose display amount is zero stays out unless --empty
            if !o.has("empty") && r.amount.to_balance().map_or(false, |b| b.is_zero()) {
                keep = false;
            }
            for pred in [&rep.only, &rep.display].into_iter().flatten() {
                let sc = scope_for(ctx, &r, t.clone());
                if !truthy(&eval_in(pred, &sc)?) {
                    keep = false;
                    break;
                }
            }
            if keep {
                shown.push((r, t));
            }
        }
        let shown = head_tail(shown, head, tail);
        let mut title = key.map(|k| k.print(-1, -1, false));
        for (r, t) in shown {
            if let Some(tt) = title.take() {
                print_title(o, out, &mut first_title, &tt);
            }
            let sc = scope_for(ctx, &r, t);
            out.push_str(&render_row(ctx, &w, &rep.cols, &sc, &fmt, None)?);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// accounts

struct AInfo {
    own: Balance,
    visited: bool,
    total: Balance,
    to_display: bool,
    last: Option<Date>,
}

struct AcctSel<'a> {
    j: &'a Journal,
    account: Option<usize>,
    own: Balance,
    total: Balance,
    depth: i64,
    last: Option<Date>,
}

impl<'a> Scope for AcctSel<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "account" | "display_account" => Some(Value::Str(self.account.map(|a| self.j.accounts[a].full.clone()).unwrap_or_default())),
            "amount" | "display_amount" => Some(Value::Balance(self.own.clone()).simplify()),
            "total" | "display_total" => Some(Value::Balance(self.total.clone()).simplify()),
            "depth" => Some(Value::Int(self.depth)),
            "date" | "aux_date" => Some(self.last.map(Value::Date).unwrap_or(Value::Void)),
            "payee" => Some(Value::Str(String::new())),
            "today" => Some(Value::Date(today())),
            "now" => Some(Value::DateTime(current_time())),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}

fn depth_of(j: &Journal, a: usize) -> i64 {
    let mut d = 1;
    let mut cur = a;
    while let Some(p) = j.accounts[cur].parent {
        d += 1;
        cur = p;
    }
    d
}

fn sorted_kids(ctx: &Ctx, infos: &[AInfo], parent: Option<usize>, sort: &Option<Vec<(Node, bool)>>) -> Out<Vec<usize>> {
    let j = ctx.j;
    let mut v: Vec<usize> = match parent {
        Some(i) => j.accounts[i].children.clone(),
        None => (0..j.accounts.len()).filter(|&i| j.accounts[i].parent.is_none()).collect(),
    };
    match sort {
        None => v.sort_by(|&x, &y| j.accounts[x].name.cmp(&j.accounts[y].name)),
        Some(keys_src) => {
            let mut keyed: Vec<(Vec<(Value, bool)>, usize)> = vec![];
            for a in v.drain(..) {
                let sc = AcctSel { j, account: Some(a), own: infos[a].own.clone(), total: infos[a].total.clone(), depth: depth_of(j, a), last: infos[a].last };
                let mut ks = vec![];
                for (n, inv) in keys_src {
                    ks.push((eval_in(n, &sc)?, *inv));
                }
                keyed.push((ks, a));
            }
            keyed.sort_by(|a, b| {
                if sort_keys_lt(&a.0, &b.0) {
                    std::cmp::Ordering::Less
                } else if sort_keys_lt(&b.0, &a.0) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            v = keyed.into_iter().map(|k| k.1).collect();
        }
    }
    Ok(v)
}

struct Marker<'a> {
    ctx: &'a Ctx<'a>,
    flat: bool,
    empty: bool,
    disp: Option<Node>,
    depth_limit: Option<i64>,
    sort: Option<Vec<(Node, bool)>>,
}

impl<'a> Marker<'a> {
    fn sc<'b>(&self, infos: &[AInfo], a: usize) -> AcctSel<'b>
    where
        'a: 'b,
    {
        AcctSel { j: self.ctx.j, account: Some(a), own: infos[a].own.clone(), total: infos[a].total.clone(), depth: depth_of(self.ctx.j, a), last: infos[a].last }
    }

    fn mark(&self, infos: &mut Vec<AInfo>, a: usize) -> Out<(usize, usize)> {
        let j = self.ctx.j;
        let mut visited = 0;
        let mut to_display = 0;
        for k in sorted_kids(self.ctx, infos, Some(a), &None)? {
            let (v, t) = self.mark(infos, k)?;
            visited += v;
            to_display += t;
        }
        let own_visited = infos[a].visited;
        let known = self.empty && j.accounts[a].declared;
        if own_visited || (!self.flat && visited > 0) || (self.flat && visited > 0 && to_display == 0) || known {
            let cond1 = !self.flat && to_display > 1;
            let cond2 = !self.flat && to_display == 1 && !j.accounts[a].posts.is_empty();
            let mut cond3 = false;
            if !(cond1 || cond2) && (self.flat || to_display != 1 || own_visited) {
                let nonzero = self.empty || !infos[a].total.is_zero();
                if nonzero {
                    let mut ok = true;
                    if let Some(n) = &self.disp {
                        let sc = self.sc(infos, a);
                        ok = truthy(&eval_in(n, &sc)?);
                    }
                    if ok {
                        if let Some(dl) = self.depth_limit {
                            ok = depth_of(j, a) <= dl;
                        }
                    }
                    cond3 = ok;
                }
            }
            if cond1 || cond2 || cond3 {
                infos[a].to_display = true;
                to_display = 1;
            }
            visited = 1;
        }
        Ok((visited, to_display))
    }

    fn partial(&self, infos: &[AInfo], a: usize) -> String {
        let j = self.ctx.j;
        let mut name = j.accounts[a].name.clone();
        let mut cur = j.accounts[a].parent;
        while let Some(p) = cur {
            if !self.flat {
                let count = j.accounts[p].children.iter().filter(|&&c| infos[c].to_display).count();
                if count > 1 || infos[p].to_display {
                    break;
                }
            }
            name = format!("{}:{}", j.accounts[p].name, name);
            cur = j.accounts[p].parent;
        }
        name
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_account(
    ctx: &Ctx,
    mk: &Marker,
    infos: &[AInfo],
    shown: &mut Vec<bool>,
    a: usize,
    cols: &[Column],
    w: &Widths,
    fmt: &str,
    out: &mut String,
    title: &mut Option<(String, bool)>,
    first_title: &mut bool,
) -> Out<usize> {
    let j = ctx.j;
    let mut n = 0;
    if !mk.flat {
        if let Some(p) = j.accounts[a].parent {
            n += emit_account(ctx, mk, infos, shown, p, cols, w, fmt, out, title, first_title)?;
        }
    }
    if infos[a].to_display && !shown[a] {
        shown[a] = true;
        if let Some((t, _)) = title.take() {
            print_title(ctx.o, out, first_title, &t);
        }
        let partial = mk.partial(infos, a);
        let sc = mk.sc(infos, a);
        out.push_str(&render_row(ctx, w, cols, &sc, fmt, Some(&partial))?);
        n += 1;
    }
    Ok(n)
}

fn run_accounts(ctx: &Ctx, cols: Vec<Column>, group_by: Option<Node>, collect_expr: Option<Node>, out: &mut String) -> Out<()> {
    let o = ctx.o;
    let j = ctx.j;
    let fmt = date_format(ctx);
    let w = compute_widths(o, &cols, &fmt);
    let mut rps = collect(ctx, &[], false)?;
    if let Some(n) = &collect_expr {
        for r in rps.iter_mut() {
            let v = {
                let sc = scope_for(ctx, r, Value::Void);
                eval_in(n, &sc)?
            };
            r.amount = v;
        }
    }
    let groups = group_rps(ctx, rps, &group_by)?;
    let disp = parse_opt_expr(ctx, "display")?;
    let sort = match o.get("sort") {
        Some(s) => Some(parse_sort(s)?),
        None => None,
    };
    let mk = Marker {
        ctx,
        flat: o.has("flat"),
        empty: o.has("empty"),
        disp,
        depth_limit: o.get("depth").and_then(|d| d.trim().parse::<i64>().ok()),
        sort,
    };
    let mut first_title = true;
    for (key, grp) in groups {
        let mut infos: Vec<AInfo> = (0..j.accounts.len()).map(|_| AInfo { own: Balance::new(), visited: false, total: Balance::new(), to_display: false, last: None }).collect();
        let mut all_last: Option<Date> = None;
        let mut grand = Balance::new();
        for r in &grp {
            if let Ok(b) = r.amount.to_balance() {
                let _ = infos[r.account].own.add_balance(&b);
                let _ = grand.add_balance(&b);
            }
            infos[r.account].visited = true;
            if infos[r.account].last.is_none_or(|d| r.date > d) {
                infos[r.account].last = Some(r.date);
            }
            if all_last.is_none_or(|d| r.date > d) {
                all_last = Some(r.date);
            }
        }
        // totals and latest dates over the subtrees
        fn roll(j: &Journal, infos: &mut Vec<AInfo>, a: usize, flat: bool) {
            let kids = j.accounts[a].children.clone();
            let mut t = infos[a].own.clone();
            let mut last = infos[a].last;
            for k in kids {
                roll(j, infos, k, flat);
                if !flat {
                    let kt = infos[k].total.clone();
                    let _ = t.add_balance(&kt);
                    if let Some(kl) = infos[k].last {
                        if last.is_none_or(|d| kl > d) {
                            last = Some(kl);
                        }
                    }
                }
            }
            infos[a].total = t;
            infos[a].last = last;
        }
        let tops: Vec<usize> = (0..j.accounts.len()).filter(|&i| j.accounts[i].parent.is_none()).collect();
        for &t in &tops {
            roll(j, &mut infos, t, mk.flat);
        }
        for &t in &tops {
            mk.mark(&mut infos, t)?;
        }
        // display order: depth first through the sorted tree
        let mut order: Vec<usize> = vec![];
        fn walk(ctx: &Ctx, infos: &[AInfo], sort: &Option<Vec<(Node, bool)>>, parent: Option<usize>, order: &mut Vec<usize>) -> Out<()> {
            for k in sorted_kids(ctx, infos, parent, sort)? {
                order.push(k);
                walk(ctx, infos, sort, Some(k), order)?;
            }
            Ok(())
        }
        walk(ctx, &infos, &mk.sort, None, &mut order)?;
        let mut shown = vec![false; j.accounts.len()];
        let mut title = key.map(|k| (k.print(-1, -1, false), true));
        let mut displayed = 0;
        for a in order {
            displayed += emit_account(ctx, &mk, &infos, &mut shown, a, &cols, &w, &fmt, out, &mut title, &mut first_title)?;
        }
        if displayed > 1 && !o.has("no_total") && !o.has("percent") {
            let sc = AcctSel { j, account: None, own: Balance::new(), total: grand, depth: 0, last: all_last };
            out.push_str(&render_row(ctx, &w, &cols, &sc, &fmt, Some(""))?);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// command

#[derive(PartialEq)]
enum From {
    Posts,
    Xacts,
    Accounts,
    Commodities,
}

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let text = format!("select {}", args.join(" "));
    let clauses = split_clauses(&text)?;

    let mut opts = ctx.o.clone();
    let mut from = From::Posts;
    let mut select_text: Option<String> = None;
    let mut group_by: Option<String> = None;
    let mut collect_text: Option<String> = None;
    for c in &clauses {
        match c.keyword.as_str() {
            "select" => select_text = Some(c.arg.clone()),
            "from" => match c.arg.as_str() {
                "xacts" | "txns" | "transactions" => from = From::Xacts,
                "posts" | "postings" => from = From::Posts,
                "accounts" => from = From::Accounts,
                "commodities" => from = From::Commodities,
                _ => {}
            },
            "where" => opts.set("limit", &c.arg),
            "display" => opts.set("display", &c.arg),
            "collect" => collect_text = Some(c.arg.clone()),
            "group by" => group_by = Some(c.arg.clone()),
            _ => {}
        }
    }
    // `group by` may be written with any amount of white space
    for c in &clauses {
        if c.keyword.to_lowercase().starts_with("group") && c.keyword != "group by" {
            // the original compares the keyword text exactly, so these are ignored
            let _ = c;
        }
    }
    let ctx2 = Ctx { j: ctx.j, o: &opts };

    match from {
        From::Xacts => return crate::cmd::print::run(&ctx2, &[], out),
        From::Commodities => return Ok(()),
        From::Accounts | From::Posts => {}
    }
    let accounts_mode = from == From::Accounts;

    let mut cols: Vec<Column> = vec![];
    if let Some(t) = &select_text {
        // the original parses the whole list first, so a syntax error quotes all of it
        parse_expr_full(t)?;
        for part in split_columns(t) {
            let node = parse_expr_full(&part)?;
            let mut ident = Ident::None;
            principal(&node, &mut ident);
            let node = parse_expr_full(&display_idents(&part)).unwrap_or(node);
            cols.push(Column { node, ident });
        }
    }
    let group_node = match &group_by {
        Some(t) => Some(parse_expr_full(t)?),
        None => None,
    };
    let collect_node = match &collect_text {
        Some(t) => Some(parse_expr_full(t)?),
        None => None,
    };
    if cols.is_empty() {
        // no select clause: nothing to print per post, but the report still runs
        let _ = collect(&ctx2, &[], false)?;
        return Ok(());
    }
    if accounts_mode {
        return run_accounts(&ctx2, cols, group_node, collect_node, out);
    }
    run_posts(&ctx2, cols, group_node, collect_node, out)
}
