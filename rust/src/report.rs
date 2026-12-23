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

pub use crate::err::*;

pub use crate::query::*;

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

/// `--pivot TAG` (transfer_details SET_ACCOUNT): every posting moves under `TAG:<value>:<old account>`.
/// The value is the tag's value or, failing that, the built-in property of that name (payee, code, ...).
pub fn pivot_journal(j: &Journal, tag: &str) -> Journal {
    let mut nj = j.clone();
    for pid in 0..nj.posts.len() {
        let (value, old) = {
            let p = &nj.posts[pid];
            let x = &nj.xacts[p.xact];
            let mut v = p.tags.iter().chain(x.tags.iter()).find(|(k, _)| k.eq_ignore_ascii_case(tag)).map(|(_, v)| v.clone()).unwrap_or_default();
            if v.is_empty() {
                v = match tag {
                    "payee" | "desc" => x.payee.clone(),
                    "code" => x.code.clone(),
                    "note" => {
                        if p.note.is_empty() {
                            x.note.clone()
                        } else {
                            p.note.clone()
                        }
                    }
                    "account" => nj.accounts[p.account].full.clone(),
                    "amount" | "a" => p.amount.as_ref().map(|a| a.to_string()).unwrap_or_default(),
                    _ => String::new(),
                };
            }
            (v, p.account)
        };
        if value.is_empty() || value.ends_with(':') {
            continue;
        }
        let name = format!("{}:{}:{}", tag, value, nj.accounts[old].full);
        let idx = nj.find_account(&name, false);
        nj.accounts[old].posts.retain(|&x| x != pid);
        nj.accounts[idx].posts.push(pid);
        nj.posts[pid].account = idx;
    }
    nj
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
            "payee" => Some(Value::Str(crate::scope::post_payee_of(self.j, p))),
            "desc" => Some(Value::Str(self.j.xacts[p.xact].payee.clone())),
            "date" => Some(Value::Date(self.date)),
            "depth" => self.depth.map(Value::Int),
            "cleared" => Some(Value::Bool(p.state.unwrap_or(self.j.xacts[p.xact].state) == State::Cleared)),
            "pending" => Some(Value::Bool(p.state.unwrap_or(self.j.xacts[p.xact].state) == State::Pending)),
            "real" => Some(Value::Bool(p.virt == 0)),
            "actual" => Some(Value::Bool(!p.generated)),
            "today" => Some(Value::Date(today())),
            "now" => Some(Value::DateTime(current_time())),
            "code" => Some(Value::Str(self.j.xacts[p.xact].code.clone())),
            "note" => Some(Value::Str(p.note.clone())),
            "cost" => Some(Value::Amount(p.cost.clone().or_else(|| p.amount.clone()).unwrap_or_else(Amount::zero))),
            _ => {
                let i = self.index()?;
                crate::functions::with_current_opts(|o| crate::scope::PostScope2 { j: self.j, o, post: i }.lookup(name))
            }
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if let Some(i) = self.index() {
            return crate::functions::with_current_opts(|o| crate::scope::PostScope2 { j: self.j, o, post: i }.call(name, args));
        }
        generic_call(name, args)
    }
}

impl<'a> PostScope<'a> {
    /// The index of `p` in `j.posts` (None for a post that was made up for the report).
    fn index(&self) -> Option<usize> {
        let base = self.j.posts.as_ptr() as usize;
        let at = self.p as *const Post as usize;
        let size = std::mem::size_of::<Post>();
        if at >= base && (at - base) % size == 0 && (at - base) / size < self.j.posts.len() {
            Some((at - base) / size)
        } else {
            None
        }
    }
}

pub fn generic_call(name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    crate::functions::call_builtin(name, args)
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
    crate::compare::lt_gt(a, b).unwrap_or((false, false))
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
    // the price graph search (history.cc) lives in pool.rs
    let moment = when.map(|d| DateTime { date: d, secs: 0 });
    match crate::pool::value_of(a, target, moment) {
        Ok(Some(v)) => v,
        _ => a.clone(),
    }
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

/// report_t::what_to_keep: which lot annotation parts survive display (price, date, tag).
pub fn lot_keep(o: &Opts) -> (bool, bool, bool) {
    let lots = o.has("lots") || o.has("lots_actual");
    let ordered = o.has("lots_fifo") || o.has("lots_lifo");
    (
        lots || o.has("lot_prices") || o.has("average_lot_prices") || ordered,
        lots || o.has("lot_dates") || ordered,
        lots || o.has("lot_notes"),
    )
}

fn value_of_post(ctx: &Ctx, p: &Post) -> Amount {
    value_of_post_with(ctx, p, None)
}

/// Like `value_of_post`, but with explicit lot-detail retention (`Some((true, true, true))`
/// keeps every annotation when no valuation is requested).
pub fn value_of_post_with(ctx: &Ctx, p: &Post, keep: Option<(bool, bool, bool)>) -> Amount {
    let o = ctx.o;
    let base: Amount = p.amount.clone().unwrap_or_else(Amount::zero);
    let mut a = base.clone();
    if o.has("price") && !o.has("basis") {
        // -I: amount_ is "price" (post.cc get_price)
        a = match (&p.amount, base.annotation()) {
            (None, _) => Amount::zero(),
            (Some(_), Some(ann)) if ann.price.is_some() => {
                if p.ext.given_cost.is_some() && ann.flags & A_PRICE_CALCULATED == 0 {
                    p.ext.given_cost.clone().unwrap()
                } else if p.cost.is_some() && ann.flags & A_PRICE_CALCULATED != 0 {
                    p.cost.clone().unwrap()
                } else {
                    let pr = ann.price.unwrap();
                    let mut v = pr.mul(&base);
                    v.set_comm(pr.comm);
                    v
                }
            }
            _ => match &p.cost {
                Some(c) => c.clone(),
                None => base.clone(),
            },
        };
    }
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
    if o.has("market") || o.has("exchange") || o.has("historical") {
        // a fixated price (`{=$1.50}`) is what the valuation uses
        let fixated = a.annotation().map_or(false, |an| an.price.is_some() && an.flags & A_PRICE_FIXATED != 0);
        if !fixated {
            a = a.strip_annotations();
        }
    } else {
        // A posting with a cost (`@`/`@@`) carries a computed lot annotation: per-unit
        // price and the transaction date.
        if !o.has("basis") && !a.has_annotation() && a.has_commodity() {
            if let Some(c) = &p.cost {
                if c.comm != a.comm && !a.is_realzero() {
                    if let Ok(unit) = c.abs().div(&a.abs()) {
                        let mut unit = unit;
                        unit.set_comm(c.comm);
                        let max_prec = a.prec + comm_precision(c.comm) + EXTEND;
                        if unit.prec > max_prec {
                            unit.prec = max_prec;
                        }
                        let ann = Annotation {
                            price: Some(Box::new(unit)),
                            date: Some(ctx.j.xacts[p.xact].date),
                            tag: None,
                            value_expr: None,
                            flags: A_PRICE_CALCULATED | A_DATE_CALCULATED,
                        };
                        a = a.annotate(&ann);
                    }
                }
            }
        }
        let (kp, kd, kt) = keep.unwrap_or_else(|| lot_keep(o));
        a = a.strip_with(kp, kd, kt);
    }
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
        Err(m) => return Err(query_error(m)),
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
        if o.has("actual") && p.generated {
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
            match q_eval(q, j, p) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(e) => return fail_expr(e),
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
        let amt = if o.has("gain") {
            // -G: market value at the posting date minus its cost (report.h display_amount_)
            let base = p.amount.clone().unwrap_or_else(Amount::zero);
            let cost = p.cost.clone().unwrap_or_else(|| base.clone());
            let mut b = Balance::new();
            let _ = b.add_amount(&market_value(&base, None, if o.has("period") || o.has("monthly") || o.has("weekly") || o.has("yearly") || o.has("quarterly") || o.has("daily") { Some(post_date(ctx.j, o, p)) } else { None }));
            let _ = b.add_amount(&cost.neg());
            Value::Balance(b)
        } else {
            Value::Amount(value_of_post(ctx, p))
        };
        res.push(RP { post: pid, xact: p.xact, account: p.account, date: d, amount: amt, total: Value::Void, label: None, acct_name: None });
    }
    Ok(res)
}

// ---------- accounts ----------

pub fn cmd_accounts(ctx: &Ctx, query: &[String]) -> Out<String> {
    let j = ctx.j;
    // query: the usual query words, matched against the account name
    let acct_query = match build_query(query) {
        Ok(q) => q,
        Err(m) => return Err(query_error(m)),
    };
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
        if acct_query.as_ref().map_or(true, |q| q_match_account(q, &n)) {
            out.push_str(&n);
            out.push('\n');
        }
    }
    Ok(out)
}
