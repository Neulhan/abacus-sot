// `balance`, `cleared`, `budget` commands.
use crate::amount::*;
use crate::balance::{average_lot_prices, fifo_lot_prices, lifo_lot_prices};
use crate::cmds::*;
use crate::expr;
use crate::journal::*;
use crate::report::*;
use crate::times::*;
use crate::value::*;

// ---------- balance ----------

pub struct AcctInfo {
    own: Balance,
    visited: bool,
    total: Balance,
    to_display: bool,
    zero: Option<Amount>,
    /// `cleared` report: cleared-only amounts (own, with children) and the latest cleared post date
    cl_own: Balance,
    cl_total: Balance,
    latest: Option<Date>,
    /// latest date of any post accumulated into this account (the `date` of an account)
    latest_all: Option<Date>,
    /// --flat: no child line is shown, so the line carries the whole subtree (`total`)
    flat_sub: bool,
}

pub fn sorted_children(j: &Journal, a: Option<usize>) -> Vec<usize> {
    let mut v: Vec<usize> = match a {
        Some(i) => j.accounts[i].children.clone(),
        None => (0..j.accounts.len()).filter(|&i| j.accounts[i].parent.is_none()).collect(),
    };
    v.sort_by(|&x, &y| j.accounts[x].name.cmp(&j.accounts[y].name));
    v
}

pub fn compute_total(j: &Journal, infos: &mut Vec<AcctInfo>, a: usize, flat: bool) {
    let kids = j.accounts[a].children.clone();
    let mut t = infos[a].own.clone();
    let mut c = infos[a].cl_own.clone();
    for k in kids {
        compute_total(j, infos, k, flat);
        if !flat {
            let kt = infos[k].total.clone();
            let _ = t.add_balance(&kt);
            let kc = infos[k].cl_total.clone();
            let _ = c.add_balance(&kc);
        }
    }
    infos[a].total = t;
    infos[a].cl_total = c;
}

pub fn depth_of(j: &Journal, a: usize) -> i64 {
    let mut d = 1;
    let mut cur = a;
    while let Some(p) = j.accounts[cur].parent {
        d += 1;
        cur = p;
    }
    d
}

pub struct DepthScope {
    depth: i64,
    total: Balance,
}
impl expr::Scope for DepthScope {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "depth" => Some(Value::Int(self.depth)),
            "display_total" | "total" => Some(Value::Balance(self.total.clone())),
            "today" => Some(Value::Date(today())),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}

pub fn mark(
    ctx: &Ctx,
    infos: &mut Vec<AcctInfo>,
    a: usize,
    flat: bool,
    disp: &Option<expr::Node>,
    empty: bool,
) -> Out<(usize, usize)> {
    let j = ctx.j;
    let mut visited = 0;
    let mut to_display = 0;
    for k in sorted_children(j, Some(a)) {
        let (v, t) = mark(ctx, infos, k, flat, disp, empty)?;
        visited += v;
        to_display += t;
    }
    let own_visited = infos[a].visited;
    let known = empty && j.accounts[a].declared;
    if own_visited || (!flat && visited > 0) || (flat && visited > 0 && to_display == 0) || known {
        if flat && visited > 0 && to_display == 0 {
            // flat_total_expr: no child is displayed (--depth), so the line shows the whole subtree
            let mut t = infos[a].own.clone();
            let mut c = infos[a].cl_own.clone();
            fn sub(j: &Journal, infos: &Vec<AcctInfo>, a: usize, t: &mut Balance, c: &mut Balance) {
                for &k in &j.accounts[a].children {
                    let _ = t.add_balance(&infos[k].own);
                    let _ = c.add_balance(&infos[k].cl_own);
                    sub(j, infos, k, t, c);
                }
            }
            sub(j, infos, a, &mut t, &mut c);
            infos[a].total = t;
            infos[a].cl_total = c;
            infos[a].flat_sub = true;
        }
        let cond1 = !flat && to_display > 1;
        let cond2 = !flat && to_display == 1 && !j.accounts[a].posts.is_empty();
        let mut cond3 = false;
        if !(cond1 || cond2) && (flat || to_display != 1 || own_visited) {
            let nonzero = empty || !infos[a].total.is_zero() || !infos[a].cl_total.is_zero();
            if nonzero {
                cond3 = match disp {
                    Some(n) => {
                        let redirect = !infos[a].visited && !j.accounts[a].children.is_empty();
                        let own = if redirect { infos[a].total.clone() } else { infos[a].own.clone() };
                        let sc = AcctScope { j, a, total: infos[a].total.clone(), own, latest: infos[a].latest_all };
                        match expr::evaluate(n, &sc) {
                            Ok(v) => v.to_bool().unwrap_or(false),
                            Err(e) => return fail_expr(e),
                        }
                    }
                    None => true,
                };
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

pub fn partial_name(j: &Journal, infos: &[AcctInfo], a: usize, flat: bool) -> String {
    let mut name = j.accounts[a].name.clone();
    let mut cur = j.accounts[a].parent;
    while let Some(p) = cur {
        if !flat {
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

pub fn display_ancestors(j: &Journal, infos: &[AcctInfo], a: usize) -> usize {
    let mut n = 0;
    let mut cur = j.accounts[a].parent;
    while let Some(p) = cur {
        if infos[p].to_display {
            n += 1;
        }
        cur = j.accounts[p].parent;
    }
    n
}

pub fn format_literal(fmt: &str) -> Vec<(String, bool)> {
    // returns pieces: (text, is_spec) where spec text is e.g. "A" with flags
    let mut out = vec![];
    let cs: Vec<char> = fmt.chars().collect();
    let mut i = 0;
    let mut lit = String::new();
    while i < cs.len() {
        let c = cs[i];
        if c == '\\' && i + 1 < cs.len() {
            i += 1;
            lit.push(match cs[i] {
                'n' => '\n',
                't' => '\t',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'r' => '\r',
                'v' => '\u{b}',
                o => o,
            });
            i += 1;
        } else if c == '%' {
            if !lit.is_empty() {
                out.push((std::mem::take(&mut lit), false));
            }
            i += 1;
            let mut spec = String::new();
            while i < cs.len() && (cs[i] == '-' || cs[i].is_ascii_digit() || cs[i] == '.') {
                spec.push(cs[i]);
                i += 1;
            }
            if i < cs.len() && (cs[i] == '(' || cs[i] == '{') {
                let open = cs[i];
                let close = if open == '(' { ')' } else { '}' };
                let mut depth = 0;
                let mut e = String::new();
                while i < cs.len() {
                    if cs[i] == open {
                        depth += 1;
                    } else if cs[i] == close {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    e.push(cs[i]);
                    i += 1;
                }
                out.push((format!("{}{}", spec, e.chars().skip(1).collect::<String>()), true));
                let last = out.len() - 1;
                out[last].0.insert(spec.len(), '(');
            } else if i < cs.len() {
                spec.push(cs[i]);
                i += 1;
                out.push((spec, true));
            }
        } else {
            lit.push(c);
            i += 1;
        }
    }
    if !lit.is_empty() {
        out.push((lit, false));
    }
    out
}

pub fn parse_spec(spec: &str) -> (bool, usize, usize, String) {
    // flags/min/max then body
    let cs: Vec<char> = spec.chars().collect();
    let mut i = 0;
    let mut left = false;
    while i < cs.len() && cs[i] == '-' {
        left = true;
        i += 1;
    }
    let mut min = 0usize;
    while i < cs.len() && cs[i].is_ascii_digit() {
        min = min * 10 + cs[i].to_digit(10).unwrap() as usize;
        i += 1;
    }
    let mut max = 0usize;
    if i < cs.len() && cs[i] == '.' {
        i += 1;
        while i < cs.len() && cs[i].is_ascii_digit() {
            max = max * 10 + cs[i].to_digit(10).unwrap() as usize;
            i += 1;
        }
        if min == 0 {
            min = max;
        }
    }
    (left, min, max, cs[i..].iter().collect())
}

pub fn account_format2(fmt: &str, acct: &str, partial: &str, spacer: &str, depth: i64, total: &Balance, amount: &Balance) -> Out<String> {
    let tv = Value::Balance(total.clone()).simplify_zero_pub();
    let av = Value::Balance(amount.clone()).simplify_zero_pub();
    let letter = |c: char| -> Option<Value> {
        Some(match c {
            'A' | 'a' => Value::Str(acct.to_string()),
            'T' => tv.clone(),
            't' => av.clone(),
            _ => return None,
        })
    };
    let sc = FmtScope {
        vars: vec![
            ("account", Value::Str(acct.to_string())),
            ("partial_account", Value::Str(partial.to_string())),
            ("depth_spacer", Value::Str(spacer.to_string())),
            ("depth", Value::Int(depth)),
            ("total", tv.clone()),
            ("display_total", tv.clone()),
            ("amount", av.clone()),
            ("display_amount", av.clone()),
        ],
        post: None,
    };
    render_fmt(fmt, &letter, &sc, "")
}

#[allow(dead_code)]
pub fn account_format(ctx: &Ctx, fmt: &str, acct: &str, total: &Balance, amount: &Balance) -> Out<String> {
    let mut out = String::new();
    for (txt, is_spec) in format_literal(fmt) {
        if !is_spec {
            out.push_str(&txt);
            continue;
        }
        let (left, min, max, body) = parse_spec(&txt);
        let val: String = match body.as_str() {
            "A" | "a" => acct.to_string(),
            "T" => {
                let mut s = String::new();
                total.print(&mut s, -1, -1, !left);
                s
            }
            "t" => {
                let mut s = String::new();
                amount.print(&mut s, -1, -1, !left);
                s
            }
            b if b.starts_with('(') => {
                let e = &b[1..];
                let n = match expr::parse(e) {
                    Ok(n) => n,
                    Err(er) => {
                        return Err(Failure::Msg(format!("While calculating format expression:\n  {}\n{}", e, er.render() + "\n")));
                    }
                };
                let sc = DepthScope { depth: 1, total: total.clone() };
                match expr::evaluate(&n, &sc) {
                    Ok(v) => v.print(-1, -1, false),
                    Err(er) => {
                        return Err(Failure::Msg(format!("While calculating format expression:\n  {}\n{}Error: {}\n", e, er.context, er.msg)));
                    }
                }
            }
            other => {
                let c = other.chars().next().unwrap_or(' ');
                return fail_msg(&format!("Unrecognized formatting character: {}", c));
            }
        };
        let _ = ctx;
        let mut v = val;
        if max > 0 {
            v = truncate(&v, max, 0);
        }
        if min > 0 {
            v = just(&v, min as i32, !left);
        }
        out.push_str(&v);
    }
    Ok(out)
}

const BUDGETED: u8 = 1;
const UNBUDGETED: u8 = 2;

pub fn budget_flags(o: &crate::opts::Opts) -> u8 {
    let mut f = 0;
    if o.has("budget") {
        f |= BUDGETED;
    }
    if o.has("add_budget") {
        f |= BUDGETED | UNBUDGETED;
    }
    if o.has("unbudgeted") {
        f |= UNBUDGETED;
    }
    f
}

fn query_matches_account(q: &Q, name: &str) -> bool {
    match q {
        Q::Account(r) => r.is_match(name),
        Q::And(a, b) => query_matches_account(a, name) && query_matches_account(b, name),
        Q::Or(a, b) => query_matches_account(a, name) || query_matches_account(b, name),
        Q::Not(a) => !query_matches_account(a, name),
        _ => true,
    }
}

/// budget_posts (filters.cc): the real posts of budgeted accounts, rolled up to the budgeted
/// account, with generated "Budget transaction" posts (negated period-xact amounts) in between.
pub fn budget_entries(ctx: &Ctx, query: &[String], flags: u8) -> Out<Vec<RP>> {
    let j = ctx.j;
    let o = ctx.o;
    let mut real = collect(ctx, query, false)?;
    real.sort_by(|a, b| a.date.cmp(&b.date));
    let q = match build_query(query) {
        Ok(q) => q,
        Err(m) => return Err(query_error(m)),
    };
    let mut begin: Option<Date> = None;
    let mut end: Option<Date> = None;
    if let Some(p) = o.get("period") {
        if let Ok(iv) = parse_period(p) {
            begin = iv.range_begin();
            end = iv.range_end();
        }
    }
    if let Some(b) = o.get("begin") {
        if let Ok(iv) = parse_period(b) {
            begin = iv.begin().or(begin);
        }
    }
    if let Some(e) = o.get("end") {
        if let Ok(iv) = parse_period(e) {
            end = iv.begin().or(end);
        }
    }
    let origin = begin;
    let terminus = match end {
        Some(e) => e.add_days(-1),
        None => today(),
    };
    // pending periodic posts
    struct Pending {
        iv: Interval,
        acct: usize,
        amount: Option<Amount>,
    }
    let mut pending: Vec<Pending> = vec![];
    for px in &j.period_xacts {
        for p in &px.posts {
            if p.generated && !p.ext.calculated {
                continue;
            }
            let mut iv = match parse_period(&px.period) {
                Ok(i) => i,
                Err(m) => return fail_msg(&m),
            };
            if iv.duration.is_none() {
                iv.duration = Some(Duration { q: Quantum::Months, len: 1 });
            }
            pending.push(Pending { iv, acct: p.account, amount: p.amount.clone() });
        }
    }
    let mut out: Vec<RP> = vec![];
    let mut seq = 0usize;
    let mut report_items = |pending: &mut Vec<Pending>, date: Date, out: &mut Vec<RP>| -> Out<()> {
        pending.retain(|p| !(p.iv.finish.is_some() && p.iv.start.is_none() && p.iv.finish.unwrap() < date));
        if pending.is_empty() {
            return Ok(());
        }
        loop {
            let mut reported = false;
            for p in pending.iter_mut() {
                if p.iv.finish.is_some() && p.iv.start.is_none() {
                    continue;
                }
                let b = match p.iv.start {
                    Some(b) => b,
                    None => {
                        let at = p.iv.range_begin().or(origin).unwrap_or(date);
                        match p.iv.find_period(at, false, true) {
                            Ok(true) => {}
                            Ok(false) => continue,
                            Err(m) => return fail_msg(&m),
                        }
                        match p.iv.start {
                            Some(b) => b,
                            None => return fail_msg("Failed to find period for periodic transaction"),
                        }
                    }
                };
                if b <= date && p.iv.finish.map_or(true, |f| b < f) {
                    if let Err(m) = p.iv.inc() {
                        return fail_msg(&m);
                    }
                    reported = true;
                    let name = &j.accounts[p.acct].full;
                    let in_query = q.as_ref().map_or(true, |q| query_matches_account(q, name));
                    let in_range = begin.map_or(true, |x| b >= x) && end.map_or(true, |x| b < x);
                    if in_query && in_range {
                        if let Some(a) = &p.amount {
                            seq += 1;
                            out.push(RP {
                                post: usize::MAX,
                                xact: usize::MAX - 1 - seq,
                                account: p.acct,
                                date: b,
                                amount: Value::Amount(a.neg()),
                                total: Value::Void,
                                label: None,
                                acct_name: Some(format!("{}\0Budget transaction", name)),
                            });
                        }
                    }
                }
            }
            if !reported {
                break;
            }
        }
        Ok(())
    };
    for mut r in real {
        // is the post's account (or an ancestor) a budgeted account?
        let mut found: Option<usize> = None;
        'outer: for p in &pending {
            let mut cur = Some(r.account);
            while let Some(a) = cur {
                if a == p.acct {
                    found = Some(a);
                    break 'outer;
                }
                cur = j.accounts[a].parent;
            }
        }
        match found {
            Some(a) => {
                if flags & BUDGETED != 0 {
                    r.account = a;
                    report_items(&mut pending, r.date, &mut out)?;
                    out.push(r);
                }
            }
            None => {
                if flags & UNBUDGETED != 0 {
                    out.push(r);
                }
            }
        }
    }
    if flags & BUDGETED != 0 {
        report_items(&mut pending, terminus, &mut out)?;
    }
    Ok(out)
}

/// The three amount cells of the budget format (actual, budget, remaining) joined by single
/// spaces, and the percentage text of the fourth cell.
fn budget_cells(actual: &Balance, budget: &Balance, w: i32) -> (String, String) {
    let mut s = String::new();
    actual.print_fit(&mut s, w, -1, true, false);
    s.push(' ');
    let mut neg = Balance::new();
    for a in &budget.amounts {
        let _ = neg.add_amount(&a.neg());
    }
    neg.print_fit(&mut s, w, w + 1 + w, true, false);
    s.push(' ');
    let mut sum = Balance::new();
    let _ = sum.add_balance(budget);
    let _ = sum.add_balance(actual);
    sum.print_fit(&mut s, w, w + 1 + w + 1 + w, true, false);
    // (budget and quantity(budget)) ? (100% * quantity(actual)) / -quantity(budget) : 0
    let single = |b: &Balance| -> Option<Amount> {
        if b.amounts.len() == 1 {
            let mut a = b.amounts[0].clone();
            a.set_comm(0);
            Some(a)
        } else {
            None
        }
    };
    let pct = match single(budget) {
        Some(q1) if !q1.is_zero() => {
            let q0 = single(actual).unwrap_or_else(Amount::zero);
            if q0.is_zero() {
                return (s, "0".to_string());
            }
            match Amount::parse("100%", 0) {
                Ok((h, _)) => match h.mul(&q0).div(&q1.neg()) {
                    Ok(r) => r.to_string(),
                    Err(_) => "0".to_string(),
                },
                Err(_) => "0".to_string(),
            }
        }
        _ => "0".to_string(),
    };
    (s, pct)
}

/// The `percent(scrub(total), scrub(display_parent.total))` of `--percent`, as a balance.
fn percent_of(row: &Balance, parent: &Balance) -> Out<Balance> {
    if parent.is_zero() {
        return Ok(Balance::new());
    }
    fn to_amount(b: &Balance) -> Result<Amount, String> {
        match b.amounts.len() {
            0 => Ok(Amount::zero()),
            1 => Ok(b.amounts[0].clone()),
            _ => {
                let mut s = String::new();
                b.print(&mut s, -1, -1, false);
                Err(s)
            }
        }
    }
    let line = |bad: &str, parent: &Balance| {
        let mut p = String::new();
        parent.print(&mut p, -1, -1, false);
        Failure::Msg(format!(
            "While converting {} to an amount:\nWhile calling function 'percent (<#EXPR scrub(total)>, {})':\nError: Cannot convert a balance with multiple commodities to an amount\n",
            bad, p
        ))
    };
    let a0 = match to_amount(row) {
        Ok(a) => a,
        Err(s) => return Err(line(&s, parent)),
    };
    let a1 = match to_amount(parent) {
        Ok(a) => a,
        Err(s) => return Err(line(&s, parent)),
    };
    let mut q = match a0.div(&a1) {
        Ok(q) => q,
        Err(m) => return fail_msg(&m),
    };
    q.set_comm(0);
    let pct = match Amount::parse("100.00%", 0) {
        Ok((a, _)) => a,
        Err(m) => return fail_msg(&m),
    };
    let mut b = Balance::new();
    let _ = b.add_amount(&pct.mul(&q));
    Ok(b)
}

pub fn cmd_balance(ctx: &Ctx, query: &[String]) -> Out<String> {
    balance_report(ctx, query, Mode::Plain)
}

/// filters.cc uses_cost_baseline: the accounts report values every holding from its cost.
fn unrealized_applies(o: &crate::opts::Opts) -> bool {
    o.has("unrealized")
        && (o.has("market") || o.has("exchange"))
        && o.get("exchange").map_or(true, |e| !e.contains(|c| c == ',' || c == '=' || c == ':'))
        && !["historical", "immediate", "gain", "plopen", "percent", "average", "deviation", "period", "dow", "by_payee", "forecast_while", "anon", "pivot", "pivot_only", "account", "payee", "date", "inject", "price", "basis", "amount", "total", "display_total", "subtotal", "monthly", "weekly", "daily", "yearly", "quarterly"]
            .iter()
            .any(|k| o.has(k))
}

/// `--unrealized` under -V/-X: the market value of the whole journal less its value at cost
/// (each posting's cost, valued on its transaction's date) goes to `Equity:Unrealized Gains`
/// (or `Losses`) with the opposite sign.  Returns the journal with that account and the rows.
fn unrealized_rows(ctx: &Ctx, rps: &[RP]) -> Option<(Journal, Vec<RP>)> {
    let j = ctx.j;
    let o = ctx.o;
    let target = o.get("exchange").filter(|s| !s.is_empty()).map(|s| find_or_create_comm(s.split('=').next().unwrap()));
    let mut valued = Balance::new();
    let mut baseline = Balance::new();
    let mut last: Option<usize> = None;
    for r in rps {
        if r.post >= j.posts.len() {
            continue;
        }
        let p = &j.posts[r.post];
        let _ = valued.add_balance(&amt_of(&r.amount));
        let c = p.cost.clone().or_else(|| p.amount.clone()).unwrap_or_else(Amount::zero);
        let raw = c.strip_annotations();
        let _ = baseline.add_amount(&market_value(&raw, target, Some(j.xacts[p.xact].date)));
        last = Some(r.post);
    }
    let last = last?;
    let mut diff = valued.clone();
    let _ = diff.sub_balance(&baseline);
    if diff.is_zero() {
        return None;
    }
    let negative = diff.amounts.iter().find(|a| !a.is_zero()).map_or(false, |a| a.sign() < 0);
    let name = if negative {
        o.get("unrealized_losses").cloned().unwrap_or_else(|| "Equity:Unrealized Losses".to_string())
    } else {
        o.get("unrealized_gains").cloned().unwrap_or_else(|| "Equity:Unrealized Gains".to_string())
    };
    let mut nj = j.clone();
    let acct = nj.find_account(&name, false);
    let mut rows = vec![];
    for a in diff.neg().amounts.iter().filter(|a| !a.is_zero()) {
        let mut p = nj.posts[last].clone();
        p.account = acct;
        p.amount = Some(a.clone());
        p.cost = None;
        p.virt = 0;
        p.generated = true;
        p.state = Some(State::Uncleared);
        p.tags.clear();
        let pid = nj.posts.len();
        nj.posts.push(p);
        nj.accounts[acct].posts.push(pid);
        let src = rps.iter().rev().find(|r| r.post == last).unwrap();
        rows.push(RP { post: pid, xact: src.xact, account: acct, date: src.date, amount: Value::Amount(a.clone()), total: Value::Void, label: None, acct_name: None });
    }
    Some((nj, rows))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Plain,
    Cleared,
    Budget,
}

pub fn balance_report(ctx: &Ctx, query: &[String], mode: Mode) -> Out<String> {
    let o = ctx.o;
    if o.has("by_payee") {
        // by_payee_posts hands the accounts report nothing it can total
        return Ok(String::new());
    }
    let budget_mode = mode == Mode::Budget;
    let bflags = if budget_mode { budget_flags(o) | if budget_flags(o) == 0 { BUDGETED } else { 0 } } else { budget_flags(o) };
    let rps = if bflags != 0 { budget_entries(ctx, query, bflags)? } else { collect(ctx, query, false)? };
    let rps = crate::cmds::apply_related(ctx, rps);
    if mode != Mode::Budget && bflags == 0 && unrealized_applies(o) {
        if let Some((nj, extra)) = unrealized_rows(ctx, &rps) {
            let ctx2 = Ctx { j: &nj, o };
            let mut all = rps;
            all.extend(extra);
            return balance_report_rps(&ctx2, mode, all);
        }
    }
    if let (Some(g), Mode::Plain) = (o.get("group_by"), mode) {
        let mut out = String::new();
        let mut first_title = true;
        for (key, grp) in crate::cmds::split_groups(ctx, rps, g)? {
            let text = balance_report_rps(ctx, mode, grp)?;
            if text.is_empty() {
                continue;
            }
            crate::cmd::select::print_title(o, &mut out, &mut first_title, &key.print(-1, -1, false));
            out.push_str(&text);
        }
        return Ok(out);
    }
    balance_report_rps(ctx, mode, rps)
}

fn balance_report_rps(ctx: &Ctx, mode: Mode, rps: Vec<RP>) -> Out<String> {
    let j = ctx.j;
    let o = ctx.o;
    let cleared_mode = mode == Mode::Cleared;
    let budget_mode = mode == Mode::Budget;
    let flat = o.has("flat");
    let empty = o.has("empty");
    if let Some(t) = o.get("total") {
        let _ = t;
    }
    let mut infos: Vec<AcctInfo> = (0..j.accounts.len())
        .map(|_| AcctInfo {
            own: Balance::new(),
            visited: false,
            total: Balance::new(),
            to_display: false,
            zero: None,
            cl_own: Balance::new(),
            cl_total: Balance::new(),
            latest: None,
            latest_all: None,
            flat_sub: false,
        })
        .collect();
    let mut grand = Balance::new();
    let mut grand_cl = Balance::new();
    let (kp, kd, kt) = lot_keep(o);
    for rp in &rps {
        // Totals keep every lot annotation (sort keys see them); display strips them later.
        let full = if rp.post < j.posts.len() && o.has("gain") {
            rp.amount.clone()
        } else if rp.post < j.posts.len() {
            Value::Amount(value_of_post_with(ctx, &j.posts[rp.post], Some((true, true, true))))
        } else {
            rp.amount.clone()
        };
        let amts: Vec<Amount> = match &full {
            Value::Amount(a) => vec![a.clone()],
            Value::Balance(b) if o.has("gain") => b.amounts.clone(),
            _ => vec![],
        };
        for a in &amts {
            let a = a;
            if budget_mode && rp.post == usize::MAX {
                // generated budget post: the second column
                let _ = infos[rp.account].cl_own.add_amount(a);
                let _ = grand_cl.add_amount(a);
                infos[rp.account].visited = true;
                continue;
            }
            if infos[rp.account].own.add_amount(a).is_err() {
                continue;
            }
            if infos[rp.account].latest_all.map_or(true, |d| rp.date > d) {
                infos[rp.account].latest_all = Some(rp.date);
            }
            let _ = grand.add_amount(a);
            if cleared_mode && rp.post < j.posts.len() {
                let p = &j.posts[rp.post];
                if p.state.unwrap_or(j.xacts[p.xact].state) == State::Cleared {
                    let _ = infos[rp.account].cl_own.add_amount(a);
                    let _ = grand_cl.add_amount(a);
                    if infos[rp.account].latest.map_or(true, |d| rp.date > d) {
                        infos[rp.account].latest = Some(rp.date);
                    }
                }
            }
        }
        infos[rp.account].visited = true;
        if let Value::Amount(a) = &rp.amount {
            if a.has_commodity() && (a.is_realzero() || infos[rp.account].zero.is_none()) {
                infos[rp.account].zero = Some(Amount::from_ratio(crate::bigint::BigInt::zero(), crate::bigint::BigInt::from_i64(1), a.prec, a.comm));
            }
        }
    }
    // display_total: averaged/fifo/lifo ordering first, then strip to the kept details
    let disp_bal = |b: &Balance| -> Balance {
        let mut r = b.clone();
        if o.has("average_lot_prices") {
            if let Ok(x) = average_lot_prices(&r) {
                r = x;
            }
        }
        if o.has("lots_fifo") {
            r = fifo_lot_prices(&r);
        } else if o.has("lots_lifo") {
            r = lifo_lot_prices(&r);
        }
        r.strip_with(kp, kd, kt)
    };
    let roots = sorted_children(j, None);
    for &r in &roots {
        compute_total(j, &mut infos, r, flat);
    }
    let disp = match o.get("depth") {
        Some(d) => Some(parse_expr_full(&format!("depth<={}", d))?),
        // -n/--collapse: display predicate "post|depth<=1"; an account has no `post`
        None if o.has("collapse") && o.get("display").is_none() => Some(parse_expr_full("depth<=1")?),
        None => None,
    };
    let disp = match (disp, o.get("display")) {
        (d, None) => d,
        (_, Some(e)) => Some(parse_expr_full(e)?),
    };
    for &r in &roots {
        mark(ctx, &mut infos, r, flat, &disp, empty)?;
    }
    // order: DFS sorted
    let mut order: Vec<usize> = vec![];
    fn dfs(j: &Journal, a: usize, out: &mut Vec<usize>, sort: &dyn Fn(&mut Vec<usize>)) {
        out.push(a);
        let mut ks = j.accounts[a].children.clone();
        ks.sort_by(|&x, &y| j.accounts[x].name.cmp(&j.accounts[y].name));
        sort(&mut ks);
        for k in ks {
            dfs(j, k, out, sort);
        }
    }
    let sort_expr = o.get("sort").cloned();
    let sorter = |v: &mut Vec<usize>| {
        if let Some(se) = &sort_expr {
            let _ = se;
            let _ = v;
        }
    };
    let mut rs = roots.clone();
    sorter(&mut rs);
    for r in rs {
        dfs(j, r, &mut order, &sorter);
    }
    if let Some(se) = &sort_expr {
        sort_accounts(ctx, &mut order, &infos, se)?;
    }
    let fmt = o.get("format").cloned();
    let mut out = String::new();
    let mut displayed = 0;
    let wd = widths(ctx);
    let width = wd.amount.max(20);
    let latter = width + wd.prepend;
    let prepend_fmt = o.get("prepend_format").cloned();
    // out.width(prepend_width); out << prepend_format(scope)
    let prepend_text = |acct: &str, part: &str, spacer: &str, depth: i64, total: &Balance, own: &Balance| -> Out<String> {
        match &prepend_fmt {
            Some(f) => {
                let s = account_format2(f, acct, part, spacer, depth, total, own)?;
                let w = wd.prepend.max(0) as usize;
                let n = crate::width::display_width(&s);
                Ok(format!("{}{}", " ".repeat(w.saturating_sub(n)), s))
            }
            None => Ok(String::new()),
        }
    };
    for &a in &order {
        if !infos[a].to_display {
            continue;
        }
        displayed += 1;
        if budget_mode {
            let (t, c) = if flat && !infos[a].flat_sub { (infos[a].own.clone(), infos[a].cl_own.clone()) } else { (infos[a].total.clone(), infos[a].cl_total.clone()) };
            let w = widths(ctx).amount;
            let (cells, pct) = budget_cells(&disp_bal(&t), &disp_bal(&c), w);
            out.push_str(&cells);
            out.push(' ');
            out.push_str(&just(&pct, 5, true));
            out.push_str("  ");
            if !flat {
                for _ in 0..display_ancestors(j, &infos, a) {
                    out.push_str("  ");
                }
            }
            out.push_str(&partial_name(j, &infos, a, flat));
            out.push('\n');
            continue;
        }
        if cleared_mode {
            let dw = widths(ctx).date;
            let (t, c) = if flat && !infos[a].flat_sub { (infos[a].own.clone(), infos[a].cl_own.clone()) } else { (infos[a].total.clone(), infos[a].cl_total.clone()) };
            disp_bal(&t).print_fit(&mut out, 16, 16, true, false);
            out.push_str("  ");
            disp_bal(&c).print_fit(&mut out, 18, 36, true, false);
            out.push_str("    ");
            let ds = match infos[a].latest {
                Some(d) => strftime(&date_format(ctx), d, 0),
                None => String::new(),
            };
            out.push_str(&just(&ds, dw, false));
            out.push_str("    ");
            if !flat {
                for _ in 0..display_ancestors(j, &infos, a) {
                    out.push_str("  ");
                }
            }
            out.push_str(&partial_name(j, &infos, a, flat));
            out.push('\n');
            continue;
        }
        let mut total = disp_bal(&if flat && !infos[a].flat_sub { infos[a].own.clone() } else { infos[a].total.clone() });
        let percent = o.has("percent") && !flat;
        if percent {
            let parent = match j.accounts[a].parent {
                Some(p) => disp_bal(&infos[p].total),
                None => disp_bal(&grand),
            };
            total = percent_of(&total, &parent)?;
        }
        {
            let part0 = partial_name(j, &infos, a, flat);
            let spacer0 = if flat { String::new() } else { "  ".repeat(display_ancestors(j, &infos, a)) };
            out.push_str(&prepend_text(&j.accounts[a].full, &part0, &spacer0, depth_of(j, a), &total, &disp_bal(&infos[a].own))?);
        }
        match &fmt {
            Some(f) => {
                let spacer = if flat { String::new() } else { "  ".repeat(display_ancestors(j, &infos, a)) };
                let part = partial_name(j, &infos, a, flat);
                out.push_str(&account_format2(f, &j.accounts[a].full, &part, &spacer, depth_of(j, a), &total, &disp_bal(&infos[a].own))?);
            }
            None => {
                match (&infos[a].zero, total.is_zero() && !percent) {
                    (Some(z), true) =>out.push_str(&just(&z.to_string(), width, true)),
                    _ => total.print_fit(&mut out, width, latter, true, true),
                }
                out.push_str("  ");
                if !flat {
                    for _ in 0..display_ancestors(j, &infos, a) {
                        out.push_str("  ");
                    }
                }
                out.push_str(&partial_name(j, &infos, a, flat));
                out.push('\n');
            }
        }
    }
    if budget_mode && displayed > 1 && !o.has("no_total") {
        let w = widths(ctx).amount;
        let d = "-".repeat(w.max(0) as usize);
        out.push_str(&format!("{} {} {} -----\n", d, d, d));
        let (cells, pct) = budget_cells(&disp_bal(&grand), &disp_bal(&grand_cl), w);
        out.push_str(&cells);
        out.push(' ');
        out.push_str(&just(&pct, 5, true));
        out.push('\n');
    } else if cleared_mode && displayed > 1 && !o.has("no_total") {
        let dw = widths(ctx).date;
        out.push_str(&format!("----------------  ------------------    {}\n", "-".repeat(dw.max(0) as usize)));
        disp_bal(&grand).print_fit(&mut out, 16, 16, true, false);
        out.push_str("  ");
        disp_bal(&grand_cl).print_fit(&mut out, 18, 36, true, false);
        out.push_str("    ");
        out.push_str(&just("", dw, false));
        out.push('\n');
    } else if displayed > 1 && !o.has("no_total") && !o.has("percent") && !cleared_mode && !budget_mode {
        match &fmt {
            Some(f) => {
                if !f.contains("%/") {
                    out.push_str(&account_format2(f, "", "", "", 0, &disp_bal(&grand), &disp_bal(&grand))?);
                }
            }
            None => {
                out.push_str(&" ".repeat(wd.prepend.max(0) as usize));
                out.push_str(&"-".repeat(width as usize));
                out.push('\n');
                let g = disp_bal(&grand);
                out.push_str(&prepend_text("", "", "", 0, &g, &g)?);
                g.print_fit(&mut out, width, latter, true, true);
                out.push('\n');
            }
        }
    }
    Ok(out)
}

pub fn sort_accounts(ctx: &Ctx, order: &mut Vec<usize>, infos: &[AcctInfo], se: &str) -> Out<()> {
    // sorting applies among siblings; implemented by a keyed stable sort at each level
    let j = ctx.j;
    let ns = parse_sort(se)?;
    let mut keys: Vec<Option<Vec<(Value, bool)>>> = vec![None; j.accounts.len()];
    for &a in order.iter() {
        let total = infos[a].total.clone();
        let redirect = !infos[a].visited && !j.accounts[a].children.is_empty();
        let own = if redirect { infos[a].total.clone() } else { infos[a].own.clone() };
        let mut latest: Option<Date> = None;
        let mut stack = vec![a];
        while let Some(x) = stack.pop() {
            if let Some(d) = infos[x].latest_all {
                if latest.map_or(true, |l| d > l) {
                    latest = Some(d);
                }
            }
            stack.extend(j.accounts[x].children.iter().copied());
        }
        let sc = AcctScope { j, a, total, own, latest };
        let mut ks = vec![];
        for (n, inv) in &ns {
            match expr::evaluate(n, &sc) {
                Ok(v) => ks.push((v, *inv)),
                Err(e) => return fail_expr(e),
            }
        }
        keys[a] = Some(ks);
    }
    // rebuild order by tree
    let mut out = vec![];
    fn rec(j: &Journal, a: Option<usize>, keys: &Vec<Option<Vec<(Value, bool)>>>, out: &mut Vec<usize>) {
        let mut ks: Vec<usize> = match a {
            Some(i) => j.accounts[i].children.clone(),
            None => (0..j.accounts.len()).filter(|&i| j.accounts[i].parent.is_none()).collect(),
        };
        ks.sort_by(|&x, &y| j.accounts[x].name.cmp(&j.accounts[y].name));
        stable_sort_emul(&mut ks, &|&x: &usize, &y: &usize| match (&keys[x], &keys[y]) {
            (Some(a), Some(b)) => sort_keys_lt(a, b),
            _ => false,
        });
        for k in ks {
            out.push(k);
            rec(j, Some(k), keys, out);
        }
    }
    rec(j, None, &keys, &mut out);
    *order = out;
    Ok(())
}

pub struct AcctScope<'a> {
    j: &'a Journal,
    a: usize,
    total: Balance,
    own: Balance,
    latest: Option<Date>,
}
impl<'a> expr::Scope for AcctScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "date" | "d" => Some(self.latest.map_or(Value::Void, Value::Date)),
            "account" | "name" => Some(Value::Str(self.j.accounts[self.a].full.clone())),
            "amount" => Some(Value::Balance(self.own.clone()).simplify_zero()),
            "total" | "display_total" => Some(Value::Balance(self.total.clone()).simplify_zero()),
            "depth" => Some(Value::Int(depth_of(self.j, self.a))),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}

pub trait SimplifyZero {
    fn simplify_zero(self) -> Value;
}
impl SimplifyZero for Value {
    fn simplify_zero(self) -> Value {
        if let Value::Balance(b) = &self {
            if b.amounts.is_empty() {
                return Value::Int(0);
            }
            if b.amounts.len() == 1 {
                return Value::Amount(b.amounts[0].clone());
            }
        }
        self
    }
}

/// `budget`: balance with budget posts (original sets budget flags, then runs the balance report).
pub fn run_budget(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    out.push_str(&balance_report(ctx, args, Mode::Budget)?);
    Ok(())
}

/// `cleared`: cleared/uncleared balance report.
pub fn run_cleared(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    out.push_str(&balance_report(ctx, args, Mode::Cleared)?);
    Ok(())
}

