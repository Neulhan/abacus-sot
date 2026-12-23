// Report engine: query filters, valuation, balance / register / accounts etc.
use crate::amount::*;
use crate::expr;
use crate::journal::*;
use crate::opts::Opts;
use crate::regex::Regex;
use crate::times::*;
use crate::value::*;
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub struct Ctx<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
}

pub enum Failure {
    Msg(String), // full text to stderr (already contains "Error: ...\n")
}

pub type Out<T> = Result<T, Failure>;

pub fn fail_msg<T>(m: &str) -> Out<T> {
    Err(Failure::Msg(format!("Error: {}\n", m)))
}

pub fn fail_expr<T>(e: expr::ExprError) -> Out<T> {
    Err(Failure::Msg(e.render() + "\n"))
}

// ---------- query ----------

#[derive(Debug)]
pub enum Q {
    Account(Regex),
    Payee(Regex),
    Desc(Regex),
    Note(Regex),
    Code(Regex),
    Tag(Regex, Option<Regex>),
    And(Box<Q>, Box<Q>),
    Or(Box<Q>, Box<Q>),
    Not(Box<Q>),
}

pub fn build_query(args: &[String]) -> Result<Option<Q>, String> {
    // tokens
    let mut items: Vec<String> = vec![];
    for a in args {
        items.push(a.clone());
    }
    let mut pos = 0;
    // default term kind: account
    fn term(items: &[String], pos: &mut usize, kind: &str) -> Result<Option<Q>, String> {
        if *pos >= items.len() {
            return Ok(None);
        }
        let mut w = items[*pos].clone();
        *pos += 1;
        if w == "not" {
            return Ok(term(items, pos, kind)?.map(|q| Q::Not(Box::new(q))));
        }
        let mut kind = kind.to_string();
        let mut explicit = false;
        match w.as_str() {
            "payee" | "desc" | "note" | "code" | "tag" | "meta" | "account" => {
                kind = if w == "meta" { "tag".to_string() } else { w.clone() };
                explicit = true;
                if *pos >= items.len() {
                    return Ok(None);
                }
                w = items[*pos].clone();
                *pos += 1;
            }
            _ => {}
        }
        let _ = explicit;
        if w.starts_with('@') {
            kind = "payee".into();
            w = w[1..].to_string();
        } else if w.starts_with('%') {
            kind = "tag".into();
            w = w[1..].to_string();
        } else if w.starts_with('=') {
            kind = "note".into();
            w = w[1..].to_string();
        }
        if w.starts_with('\\') {
            w = w[1..].to_string();
        }
        let re = Regex::new(&w, true)?;
        Ok(Some(match kind.as_str() {
            "payee" => Q::Payee(re),
            "desc" => Q::Desc(re),
            "note" => Q::Note(re),
            "code" => Q::Code(re),
            "tag" => Q::Tag(re, None),
            _ => Q::Account(re),
        }))
    }
    fn and_expr(items: &[String], pos: &mut usize) -> Result<Option<Q>, String> {
        let mut l = term(items, pos, "account")?;
        while *pos < items.len() && (items[*pos] == "and") {
            *pos += 1;
            let r = term(items, pos, "account")?;
            l = match (l, r) {
                (Some(a), Some(b)) => Some(Q::And(Box::new(a), Box::new(b))),
                (a, None) => a,
                (None, b) => b,
            };
        }
        Ok(l)
    }
    let mut cur: Option<Q> = None;
    while pos < items.len() {
        if items[pos] == "or" {
            pos += 1;
            continue;
        }
        let t = and_expr(&items, &mut pos)?;
        cur = match (cur, t) {
            (Some(a), Some(b)) => Some(Q::Or(Box::new(a), Box::new(b))),
            (a, None) => a,
            (None, b) => b,
        };
    }
    items.clear();
    Ok(cur)
}

fn q_match(q: &Q, j: &Journal, p: &Post) -> bool {
    match q {
        Q::Account(r) => r.is_match(&j.accounts[p.account].full),
        Q::Payee(r) => r.is_match(&j.xacts[p.xact].payee),
        Q::Desc(r) => r.is_match(&j.xacts[p.xact].payee),
        Q::Note(r) => r.is_match(&p.note) || r.is_match(&j.xacts[p.xact].note),
        Q::Code(r) => r.is_match(&j.xacts[p.xact].code),
        Q::Tag(r, _) => p.tags.iter().chain(j.xacts[p.xact].tags.iter()).any(|(k, _)| r.is_match(k)),
        Q::And(a, b) => q_match(a, j, p) && q_match(b, j, p),
        Q::Or(a, b) => q_match(a, j, p) || q_match(b, j, p),
        Q::Not(a) => !q_match(a, j, p),
    }
}

// ---------- report posts ----------

#[derive(Clone)]
pub struct RP {
    pub post: usize,
    pub xact: usize,
    pub account: usize,
    pub date: Date,
    pub amount: Value,
    pub total: Value,
    pub label: Option<(Date, Date)>,
    pub acct_name: Option<String>,
}

pub fn post_date(j: &Journal, o: &Opts, p: &Post) -> Date {
    if o.has("aux_date") {
        if let Some(a) = p.aux.or(j.xacts[p.xact].aux) {
            return a;
        }
    }
    p.date.unwrap_or(j.xacts[p.xact].date)
}

pub struct PostScope<'a> {
    pub j: &'a Journal,
    pub p: &'a Post,
    pub date: Date,
    pub depth: Option<i64>,
}

impl<'a> expr::Scope for PostScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        let p = self.p;
        match name {
            "amount" => Some(Value::Amount(p.amount.clone().unwrap_or_else(Amount::zero))),
            "account" => Some(Value::Str(self.j.accounts[p.account].full.clone())),
            "payee" | "desc" => Some(Value::Str(self.j.xacts[p.xact].payee.clone())),
            "date" => Some(Value::Date(self.date)),
            "depth" => self.depth.map(Value::Int),
            "cleared" => Some(Value::Bool(p.state.unwrap_or(self.j.xacts[p.xact].state) == State::Cleared)),
            "pending" => Some(Value::Bool(p.state.unwrap_or(self.j.xacts[p.xact].state) == State::Pending)),
            "real" => Some(Value::Bool(p.virt == 0)),
            "actual" => Some(Value::Bool(true)),
            "today" => Some(Value::Date(today())),
            "now" => Some(Value::DateTime(current_time())),
            "code" => Some(Value::Str(self.j.xacts[p.xact].code.clone())),
            "note" => Some(Value::Str(p.note.clone())),
            "cost" => Some(Value::Amount(p.cost.clone().or_else(|| p.amount.clone()).unwrap_or_else(Amount::zero))),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}

pub fn generic_call(name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    match name {
        "abs" | "abs_amount" => Some(args.get(0).ok_or("Too few arguments to function".to_string()).and_then(|v| v.abs())),
        "today" => Some(Ok(Value::Date(today()))),
        "now" => Some(Ok(Value::DateTime(current_time()))),
        "quantity" => Some(args.get(0).ok_or("Too few arguments to function".to_string()).and_then(|v| {
            let a = v.to_amount()?;
            Ok(Value::Amount(Amount::from_ratio(a.num.clone(), a.den.clone(), a.prec, 0)))
        })),
        "int" => Some(args.get(0).ok_or("Too few arguments to function".to_string()).and_then(|v| v.to_int().map(Value::Int))),
        "str" | "to_string" => Some(args.get(0).map(|v| Value::Str(v.to_str())).ok_or("Too few arguments to function".to_string())),
        "length" => Some(args.get(0).map(|v| Value::Int(v.to_str().chars().count() as i64)).ok_or("Too few arguments to function".to_string())),
        _ => None,
    }
}

pub struct EvalScope;
impl expr::Scope for EvalScope {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "today" => Some(Value::Date(today())),
            "now" => Some(Value::DateTime(current_time())),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}

pub fn parse_sort(text: &str) -> Out<Vec<(expr::Node, bool)>> {
    let mut parts: Vec<String> = vec![];
    let mut depth = 0;
    let mut cur = String::new();
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    parts.push(cur);
    let mut out = vec![];
    for p in parts {
        let t = p.trim();
        let (inv, body) = match t.strip_prefix('-') {
            Some(r) => (true, r.trim()),
            None => (false, t),
        };
        out.push((parse_expr_full(body)?, inv));
    }
    Ok(out)
}

fn val_lt_gt(a: &Value, b: &Value) -> (bool, bool) {
    if matches!(a, Value::Balance(_)) || matches!(b, Value::Balance(_)) {
        return (false, false);
    }
    if let (Value::Amount(x), Value::Amount(y)) = (a, b) {
        if x.has_commodity() && y.has_commodity() && x.comm != y.comm {
            return (commodity_order(x, y) == Ordering::Less, false);
        }
    }
    match a.compare(b) {
        Ok(Ordering::Less) => (true, false),
        Ok(Ordering::Greater) => (false, true),
        _ => (false, false),
    }
}

fn sort_lt(a: &[(Value, bool)], b: &[(Value, bool)]) -> bool {
    for (x, y) in a.iter().zip(b.iter()) {
        let (lt, gt) = val_lt_gt(&x.0, &y.0);
        if lt {
            return !x.1;
        } else if gt {
            return x.1;
        }
    }
    false
}

pub fn sort_keys_lt(a: &[(Value, bool)], b: &[(Value, bool)]) -> bool {
    sort_lt(a, b)
}

fn insertion_sort<T: Clone>(v: &mut [T], less: &dyn Fn(&T, &T) -> bool) {
    for i in 1..v.len() {
        if less(&v[i], &v[0]) {
            let x = v[i].clone();
            let mut k = i;
            while k > 0 {
                v[k] = v[k - 1].clone();
                k -= 1;
            }
            v[0] = x;
        } else {
            let x = v[i].clone();
            let mut k = i;
            while k > 0 && less(&x, &v[k - 1]) {
                v[k] = v[k - 1].clone();
                k -= 1;
            }
            v[k] = x;
        }
    }
}

fn move_merge<T: Clone>(a: &[T], b: &[T], out: &mut Vec<T>, less: &dyn Fn(&T, &T) -> bool) {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if less(&b[j], &a[i]) {
            out.push(b[j].clone());
            j += 1;
        } else {
            out.push(a[i].clone());
            i += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
}

fn merge_sort_with_buffer<T: Clone>(v: &mut Vec<T>, less: &dyn Fn(&T, &T) -> bool) {
    let len = v.len();
    let mut step = 7usize;
    for c in v.chunks_mut(7) {
        insertion_sort(c, less);
    }
    let mut src_is_v = true;
    let mut buf: Vec<T> = v.clone();
    while step < len {
        let (src, dst): (&Vec<T>, &mut Vec<T>) = if src_is_v { (&*v, &mut buf) } else { (&buf, &mut *v) };
        // merge pass
        let mut out: Vec<T> = Vec::with_capacity(len);
        let mut first = 0;
        let two = step * 2;
        while len - first >= two {
            move_merge(&src[first..first + step], &src[first + step..first + two], &mut out, less);
            first += two;
        }
        let s = step.min(len - first);
        move_merge(&src[first..first + s], &src[first + s..len], &mut out, less);
        *dst = out;
        src_is_v = !src_is_v;
        step *= 2;
    }
    if !src_is_v {
        *v = buf;
    }
}

/// Emulation of libstdc++'s std::stable_sort (buffer available).
pub fn stable_sort_emul<T: Clone>(v: &mut Vec<T>, less: &dyn Fn(&T, &T) -> bool) {
    let n = v.len();
    if n < 2 {
        return;
    }
    let len1 = (n + 1) / 2;
    let mut a: Vec<T> = v[..len1].to_vec();
    let mut b: Vec<T> = v[len1..].to_vec();
    merge_sort_with_buffer(&mut a, less);
    merge_sort_with_buffer(&mut b, less);
    let len2 = n - len1;
    if len1 <= len2 {
        let mut out = vec![];
        move_merge(&a, &b, &mut out, less);
        *v = out;
    } else {
        // backward merge: first half in place (a), second half in buffer (b)
        let mut res: Vec<Option<T>> = vec![None; n];
        let mut r = n;
        if b.is_empty() {
            *v = a;
            return;
        }
        let mut i1 = a.len() as isize - 1;
        let mut i2 = b.len() as isize - 1;
        loop {
            if less(&b[i2 as usize], &a[i1 as usize]) {
                r -= 1;
                res[r] = Some(a[i1 as usize].clone());
                if i1 == 0 {
                    for k in (0..=i2 as usize).rev() {
                        r -= 1;
                        res[r] = Some(b[k].clone());
                    }
                    break;
                }
                i1 -= 1;
            } else {
                r -= 1;
                res[r] = Some(b[i2 as usize].clone());
                if i2 == 0 {
                    for k in (0..=i1 as usize).rev() {
                        r -= 1;
                        res[r] = Some(a[k].clone());
                    }
                    break;
                }
                i2 -= 1;
            }
        }
        *v = res.into_iter().map(|x| x.unwrap()).collect();
    }
}

pub fn sort_less(a: &[(Value, bool)], b: &[(Value, bool)]) -> Ordering {
    if sort_lt(a, b) {
        Ordering::Less
    } else if sort_lt(b, a) {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

pub fn parse_expr_full(text: &str) -> Out<expr::Node> {
    match expr::parse(text) {
        Ok(n) => Ok(n),
        Err(e) => fail_expr(e),
    }
}

// ---------- valuation ----------

fn latest_price(c: CommId, target: Option<CommId>, when: Option<Date>) -> Option<(DateTime, Amount)> {
    let prices = get_prices(c);
    let mut best: Option<(DateTime, Amount)> = None;
    for (d, a) in prices {
        if let Some(t) = target {
            if comm_base(a.comm) != comm_base(t) {
                continue;
            }
        }
        if let Some(w) = when {
            if d.date > w {
                continue;
            }
        }
        match &best {
            Some((bd, _)) if *bd > d => {}
            _ => best = Some((d, a)),
        }
    }
    best
}

pub fn market_value(a: &Amount, target: Option<CommId>, when: Option<Date>) -> Amount {
    if !a.has_commodity() || a.is_realzero() {
        return a.clone();
    }
    let base = comm_base(a.comm);
    if let Some(t) = target {
        if comm_base(t) == base {
            return a.strip_annotations();
        }
    }
    // direct
    if let Some((_, p)) = latest_price(base, target, when) {
        return a.strip_annotations().mul(&p).with_comm(p.comm);
    }
    // inverse
    if let Some(t) = target {
        if let Some((_, p)) = latest_price(comm_base(t), Some(base), when) {
            if let Ok(inv) = Amount::from_i64(1).div(&p) {
                let r = a.strip_annotations().mul(&inv).with_comm(t);
                return r;
            }
        }
        // two-hop through any intermediate
        let n = with_pool(|p| p.comms.len());
        for mid in 1..n {
            if comm_base(mid) != mid {
                continue;
            }
            if let Some((_, p1)) = latest_price(base, Some(mid), when) {
                let step = a.strip_annotations().mul(&p1).with_comm(p1.comm);
                let r = market_value(&step, Some(t), when);
                if comm_base(r.comm) == comm_base(t) {
                    return r;
                }
            }
        }
        return a.strip_annotations();
    }
    a.clone()
}

trait WithComm {
    fn with_comm(self, c: CommId) -> Amount;
}
impl WithComm for Amount {
    fn with_comm(mut self, c: CommId) -> Amount {
        self.set_comm(c);
        self
    }
}

pub fn value_of_post_pub(ctx: &Ctx, p: &Post) -> Amount {
    value_of_post(ctx, p)
}

fn value_of_post(ctx: &Ctx, p: &Post) -> Amount {
    let o = ctx.o;
    let base: Amount = p.amount.clone().unwrap_or_else(Amount::zero);
    let mut a = base.clone();
    if o.has("basis") {
        if let Some(c) = &p.cost {
            a = c.clone();
        } else if let Some(ann) = base.annotation() {
            if let Some(pr) = ann.price {
                let mut v = pr.mul(&base);
                v.set_comm(pr.comm);
                a = v;
            }
        }
    }
    a = a.strip_annotations();
    if o.has("market") || o.has("exchange") {
        let target = o.get("exchange").filter(|s| !s.is_empty()).map(|s| find_or_create_comm(s.split('=').next().unwrap()));
        a = market_value(&a, target, None);
    } else if o.has("historical") {
        let d = post_date(ctx.j, o, p);
        a = market_value(&a, None, Some(d));
    }
    if o.has("invert") {
        a = a.neg();
    }
    a
}

// ---------- collection ----------

pub fn collect(ctx: &Ctx, query: &[String], need_dates: bool) -> Out<Vec<RP>> {
    let _ = need_dates;
    let j = ctx.j;
    let o = ctx.o;
    let q = match build_query(query) {
        Ok(q) => q,
        Err(m) => return fail_msg(&m),
    };
    let mut begin: Option<Date> = None;
    let mut end: Option<Date> = None;
    if let Some(p) = o.get("period") {
        let iv = match parse_period(p) {
            Ok(i) => i,
            Err(m) => return fail_msg(&m),
        };
        begin = iv.range_begin();
        end = iv.range_end();
    }
    if let Some(b) = o.get("begin") {
        match parse_period(b) {
            Ok(iv) => begin = iv.begin().or(begin),
            Err(m) => {
                let t = o.get("begin__typed").cloned().unwrap_or_default();
                return Err(Failure::Msg(format!("While parsing option '{}'\nError: {}\n", t, m)));
            }
        }
    }
    if let Some(e) = o.get("end") {
        match parse_period(e) {
            Ok(iv) => end = iv.begin().or(end),
            Err(m) => {
                let t = o.get("end__typed").cloned().unwrap_or_default();
                return Err(Failure::Msg(format!("While parsing option '{}'\nError: {}\n", t, m)));
            }
        }
    }
    let limit = match o.get("limit") {
        Some(l) => Some(parse_expr_full(l)?),
        None => None,
    };
    let mut res = vec![];
    for (pid, p) in j.posts.iter().enumerate() {
        let x = &j.xacts[p.xact];
        let st = p.state.unwrap_or(x.state);
        let d = post_date(j, o, p);
        if let Some(b) = begin {
            if d < b {
                continue;
            }
        }
        if let Some(e) = end {
            if d >= e {
                continue;
            }
        }
        if o.has("real") && p.virt != 0 {
            continue;
        }
        if o.has("cleared") && st != State::Cleared {
            continue;
        }
        if o.has("uncleared") && st == State::Cleared {
            continue;
        }
        if o.has("pending") && st != State::Pending {
            continue;
        }
        if let Some(q) = &q {
            if !q_match(q, j, p) {
                continue;
            }
        }
        if let Some(l) = &limit {
            let sc = PostScope { j, p, date: d, depth: None };
            match expr::evaluate(l, &sc) {
                Ok(v) => {
                    if !v.to_bool().unwrap_or(false) {
                        continue;
                    }
                }
                Err(e) => return fail_expr(e),
            }
        }
        let amt = value_of_post(ctx, p);
        res.push(RP { post: pid, xact: p.xact, account: p.account, date: d, amount: Value::Amount(amt), total: Value::Void, label: None, acct_name: None });
    }
    Ok(res)
}

// ---------- accounts ----------

pub fn cmd_accounts(ctx: &Ctx, query: &[String]) -> Out<String> {
    let j = ctx.j;
    // query: regexes on account name
    let mut res = Vec::new();
    for w in query {
        let mut w = w.clone();
        if w.starts_with('\\') {
            w = w[1..].to_string();
        }
        match Regex::new(&w, true) {
            Ok(r) => res.push(r),
            Err(m) => return fail_msg(&m),
        }
    }
    let filtered = ctx.o.has("begin") || ctx.o.has("end") || ctx.o.has("period") || ctx.o.has("cleared") || ctx.o.has("uncleared") || ctx.o.has("real") || ctx.o.has("pending") || ctx.o.has("limit");
    let mut names: Vec<String> = vec![];
    if filtered {
        let rps = collect(ctx, &[], false)?;
        for r in rps {
            names.push(j.accounts[r.account].full.clone());
        }
        if ctx.o.has("empty") {
            for a in &j.accounts {
                if a.declared {
                    names.push(a.full.clone());
                }
            }
        }
    } else {
        for a in &j.accounts {
            if a.declared || !a.posts.is_empty() {
                names.push(a.full.clone());
            }
        }
    }
    names.sort();
    names.dedup();
    let mut out = String::new();
    for n in names {
        if res.is_empty() || res.iter().any(|r| r.is_match(&n)) {
            out.push_str(&n);
            out.push('\n');
        }
    }
    Ok(out)
}
