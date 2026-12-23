// `prices`, `pricedb`/`pricesdb`, `pricemap` (report.cc + pool.cc/history.cc + iterators.cc)
use crate::amount::*;
use crate::balance::Balance;
use crate::err::*;
use crate::pool;
use crate::query::*;
use crate::report::Ctx;
use crate::times::*;
use crate::width::justify_into;
use std::collections::BTreeMap;

/// One synthetic posting of the price report (posts_commodities_iterator).
#[derive(Clone)]
struct PRow {
    account: String,
    payee: String,
    date: Date,
    when: DateTime,
    amount: Balance,
    xact: usize,
}

fn comm_sym(id: CommId) -> String {
    comm_symbol(id)
}

/// Base commodities that take part in the report, ordered by their (quoted) symbol.
fn report_commodities() -> Vec<CommId> {
    let ids: Vec<CommId> = with_pool(|p| (1..p.comms.len()).filter(|&i| p.comms[i].base == i).collect());
    let mut v: Vec<(String, CommId)> = vec![];
    for id in ids {
        let s = comm_sym(id);
        if s.is_empty() || comm_flags(id) & F_NOMARKET != 0 {
            continue;
        }
        v.push((s, id));
    }
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

fn has_duration(iv: &Interval) -> bool {
    iv.duration.is_some()
}


/// Phase 1-3 of `posts_commodities_iterator::reset`.
fn build_rows(latest: bool, interval: &Option<Interval>, both: bool) -> Vec<PRow> {
    let comms = report_commodities();
    // (xact date, xact id, rows)
    let mut xacts: Vec<(Date, Vec<PRow>)> = vec![];
    if latest {
        for &c in &comms {
            let mut best: Option<(DateTime, Amount)> = None;
            for (w, p) in pool::map_prices(c, None, both) {
                best = Some((w, p));
            }
            let (w, p) = match best {
                Some(x) => x,
                None => continue,
            };
            xacts.push((
                w.date,
                vec![PRow { account: comm_sym(c), payee: comm_sym(p.comm), date: w.date, when: w, amount: single(&p), xact: 0 }],
            ));
        }
    } else if let Some(iv) = interval {
        for &c in &comms {
            let mut period_prices: BTreeMap<Date, (DateTime, Amount)> = BTreeMap::new();
            for (w, p) in pool::map_prices(c, None, false) {
                let mut probe = iv.clone();
                if let Ok(true) = probe.find_period(w.date, probe.range_begin().is_none(), true) {
                    if let Some(s) = probe.start {
                        period_prices.insert(s, (w, p));
                    }
                }
            }
            for (_, (w, p)) in period_prices {
                xacts.push((
                    w.date,
                    vec![PRow { account: comm_sym(c), payee: comm_sym(p.comm), date: w.date, when: w, amount: single(&p), xact: 0 }],
                ));
            }
        }
    } else {
        for &c in &comms {
            let mut by_comm: BTreeMap<String, usize> = BTreeMap::new();
            let mut seen: BTreeMap<String, BTreeMap<Date, Vec<Amount>>> = BTreeMap::new();
            for (w, p) in pool::map_prices(c, None, both) {
                let sym = comm_sym(p.comm);
                let d = w.date;
                let xi = match by_comm.get(&sym) {
                    Some(&i) => i,
                    None => {
                        xacts.push((d, vec![]));
                        by_comm.insert(sym.clone(), xacts.len() - 1);
                        xacts.len() - 1
                    }
                };
                let list = seen.entry(sym.clone()).or_default().entry(d).or_default();
                if list.iter().any(|a| *a == p) {
                    continue;
                }
                list.push(p.clone());
                xacts[xi].1.push(PRow { account: comm_sym(c), payee: sym, date: d, when: w, amount: single(&p), xact: 0 });
            }
        }
    }
    // stable sort of the temporary xacts by date
    xacts.sort_by(|a, b| a.0.cmp(&b.0));
    let mut rows = vec![];
    for (i, (_, rs)) in xacts.into_iter().enumerate() {
        for mut r in rs {
            r.xact = i;
            rows.push(r);
        }
    }
    rows
}

fn single(a: &Amount) -> Balance {
    let mut b = Balance::new();
    b.amounts.push(a.clone());
    b
}

fn q_row(q: &Q, r: &PRow) -> bool {
    match q {
        Q::Account(re) => re.is_match(&r.account),
        Q::Payee(re) | Q::Desc(re) => re.is_match(&r.payee),
        Q::Note(re) | Q::Code(re) => re.is_match(""),
        Q::Tag(_, _) | Q::TagEq(_, _) | Q::Expr(_, _) => false,
        Q::And(a, b) => q_row(a, r) && q_row(b, r),
        Q::Or(a, b) => q_row(a, r) || q_row(b, r),
        Q::Not(a) => !q_row(a, r),
    }
}

fn fmt_bal(b: &Balance, first: i32, latter: i32) -> String {
    let mut s = String::new();
    b.print(&mut s, first, latter, true);
    s
}

fn date_text(ctx: &Ctx, d: Date) -> String {
    match ctx.o.get("date_format") {
        Some(f) => strftime(f, d, 0),
        None => strftime("%Y/%m/%d", d, 0),
    }
}

/// A `--begin` / `--end` bound: a whole day, or an instant when a time of day was given.
#[derive(Clone, Copy)]
enum Bound {
    Day(Date),
    Instant(DateTime),
}

/// `-b` / `-e` argument as report.h reads it (`short` is the option spelling for the error).
fn parse_bound(s: &str, begin: bool) -> Out<Bound> {
    let name = if begin { "-b" } else { "-e" };
    let with_ctx = |m: &str| -> Out<Bound> { fail_raw(format!("While parsing option '{}'\nError: {}\n", name, m)) };
    if s.contains(':') || s.contains('@') {
        if let Ok(dt) = parse_datetime(&s.replace('@', " ")) {
            return Ok(Bound::Instant(dt));
        }
    }
    let iv = match parse_period(s) {
        Ok(iv) => iv,
        Err(m) => return with_ctx(&m),
    };
    match iv.begin() {
        Some(mut d) => {
            if begin && !iv.begin_has_year() && d > current_date() {
                d = d.add_years(-1);
            }
            Ok(Bound::Day(d))
        }
        None => with_ctx(&format!("Could not determine {} of period '{}'", if begin { "beginning" } else { "end" }, s)),
    }
}

fn count_arg(o: &crate::opts::Opts, key: &str) -> Out<Option<i64>> {
    match o.get(key) {
        Some(t) => match t.trim().parse::<i32>() {
            Ok(n) => Ok(Some(n as i64)),
            Err(_) => fail_msg("bad lexical cast: source type value could not be interpreted as target"),
        },
        None => Ok(None),
    }
}

/// Run the report chain over the synthetic postings.
fn collect_rows(ctx: &Ctx, args: &[String]) -> Out<Vec<PRow>> {
    let o = ctx.o;
    count_arg(o, "head")?;
    count_arg(o, "tail")?;
    let interval = match o.get("period") {
        Some(p) => match parse_period(p) {
            Ok(iv) => Some(iv),
            Err(m) => return fail_msg(&m),
        },
        None => None,
    };
    let dur_iv = interval.clone().filter(has_duration);
    let mut rows = build_rows(o.has("latest"), &dur_iv, o.has("both_directions"));

    // limit: query words, --begin/--end and the period's own range
    let query = match build_query(args) {
        Ok(q) => q,
        Err(m) => return Err(query_error(m)),
    };
    let mut lo: Option<Date> = None;
    let mut hi: Option<Date> = None;
    let mut lo_t: Option<DateTime> = None;
    let mut hi_t: Option<DateTime> = None;
    if let Some(b) = o.get("begin") {
        match parse_bound(b, true)? {
            Bound::Day(d) => lo = Some(d),
            Bound::Instant(t) => lo_t = Some(t),
        }
    }
    if let Some(e) = o.get("end") {
        match parse_bound(e, false)? {
            Bound::Day(d) => hi = Some(d),
            Bound::Instant(t) => hi_t = Some(t),
        }
    }
    if let Some(iv) = &interval {
        if let Some(b) = iv.range_begin() {
            lo = Some(lo.map_or(b, |x| x.max(b)));
        }
        if let Some(e) = iv.range_end() {
            hi = Some(hi.map_or(e, |x| x.min(e)));
        }
    }
    rows.retain(|r| {
        if let Some(l) = lo {
            if r.date < l {
                return false;
            }
        }
        if let Some(h) = hi {
            if r.date >= h {
                return false;
            }
        }
        if let Some(l) = lo_t {
            if r.when < l {
                return false;
            }
        }
        if let Some(h) = hi_t {
            if r.when >= h {
                return false;
            }
        }
        match &query {
            Some(q) => q_row(q, r),
            None => true,
        }
    });

    // interval grouping (interval_posts + subtotal_posts)
    if let Some(mut iv) = dur_iv {
        let mut out: Vec<PRow> = vec![];
        let mut cur: Option<(Date, BTreeMap<String, (Balance, PRow)>)> = None;
        let mut gi = 0usize;
        let flush = |cur: &mut Option<(Date, BTreeMap<String, (Balance, PRow)>)>, out: &mut Vec<PRow>, gi: &mut usize| {
            if let Some((start, accts)) = cur.take() {
                for (_, (bal, mut r)) in accts {
                    r.amount = bal;
                    r.date = start;
                    r.when = DateTime { date: start, secs: 0 };
                    r.xact = *gi;
                    out.push(r);
                }
                *gi += 1;
            }
        };
        let mut sorted = rows.clone();
        sorted.sort_by(|a, b| a.date.cmp(&b.date));
        for r in sorted {
            let ok = iv.find_period(r.date, iv.range_begin().is_none(), true).unwrap_or(false);
            if !ok {
                continue;
            }
            let start = match iv.start {
                Some(s) => s,
                None => continue,
            };
            if cur.as_ref().map_or(true, |c| c.0 != start) {
                flush(&mut cur, &mut out, &mut gi);
                cur = Some((start, BTreeMap::new()));
            }
            if let Some((_, accts)) = cur.as_mut() {
                let e = accts.entry(r.account.clone()).or_insert_with(|| (Balance::new(), r.clone()));
                for a in &r.amount.amounts {
                    let _ = e.0.add_amount(a);
                }
            }
        }
        flush(&mut cur, &mut out, &mut gi);
        rows = out;
    }

    // subtotal (--subtotal, without a period): one row per account, dated at the earliest post
    if o.has("subtotal") {
        let mut accts: BTreeMap<String, (Balance, PRow)> = BTreeMap::new();
        let mut earliest: Option<Date> = None;
        for r in &rows {
            earliest = Some(earliest.map_or(r.date, |e| e.min(r.date)));
            let e = accts.entry(r.account.clone()).or_insert_with(|| (Balance::new(), r.clone()));
            for a in &r.amount.amounts {
                let _ = e.0.add_amount(a);
            }
        }
        rows = accts
            .into_iter()
            .map(|(_, (bal, mut r))| {
                r.amount = bal;
                let d = earliest.unwrap_or(r.date);
                r.date = d;
                r.when = DateTime { date: d, secs: 0 };
                r.xact = 0;
                r
            })
            .collect();
    } else if o.has("collapse") {
        let mut out: Vec<PRow> = vec![];
        let mut i = 0;
        while i < rows.len() {
            let mut k = i;
            while k < rows.len() && rows[k].xact == rows[i].xact {
                k += 1;
            }
            if k - i == 1 {
                out.push(rows[i].clone());
            } else {
                let mut bal = Balance::new();
                let mut earliest = rows[i].date;
                for r in &rows[i..k] {
                    earliest = earliest.min(r.date);
                    for a in &r.amount.amounts {
                        let _ = bal.add_amount(a);
                    }
                }
                let mut r = rows[i].clone();
                r.account = "<Total>".to_string();
                r.amount = bal;
                r.date = earliest;
                r.when = DateTime { date: earliest, secs: 0 };
                out.push(r);
            }
            i = k;
        }
        rows = out;
    }

    // sort
    if let Some(se) = o.get("sort") {
        let keys: Vec<(bool, String)> = se
            .split(',')
            .map(|k| {
                let k = k.trim();
                match k.strip_prefix('-') {
                    Some(r) => (true, r.trim().to_string()),
                    None => (false, k.to_string()),
                }
            })
            .collect();
        rows.sort_by(|a, b| {
            for (rev, k) in &keys {
                let mut ord = match k.as_str() {
                    "date" | "d" => a.date.cmp(&b.date),
                    "account" | "account_base" => a.account.cmp(&b.account),
                    "payee" | "desc" => a.payee.cmp(&b.payee),
                    "amount" | "a" | "total" | "t" | "display_amount" => match (a.amount.amounts.first(), b.amount.amounts.first()) {
                        (Some(x), Some(y)) => {
                            if x.comm != y.comm {
                                commodity_order(x, y)
                            } else {
                                x.compare(y).unwrap_or(std::cmp::Ordering::Equal)
                            }
                        }
                        _ => std::cmp::Ordering::Equal,
                    },
                    _ => std::cmp::Ordering::Equal,
                };
                if *rev {
                    ord = ord.reverse();
                }
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            std::cmp::Ordering::Equal
        });
    }

    // the display predicate: zero amounts are hidden unless --empty
    if !o.has("empty") {
        rows.retain(|r| !r.amount.is_zero());
    }

    // head / tail count transactions
    let nx = |rows: &Vec<PRow>| -> Vec<usize> {
        // index of the xact group each row belongs to (consecutive runs)
        let mut g = vec![];
        let mut n = 0usize;
        let mut last: Option<usize> = None;
        for r in rows {
            if last != Some(r.xact) {
                n += 1;
                last = Some(r.xact);
            }
            g.push(n);
        }
        g
    };
    if let Some(t) = o.get("tail") {
        if let Ok(n) = t.trim().parse::<i64>() {
            let g = nx(&rows);
            let total = g.last().copied().unwrap_or(0) as i64;
            let keep_from = (total - n).max(0);
            let mut i = 0;
            rows.retain(|_| {
                let k = g[i] as i64 > keep_from;
                i += 1;
                k
            });
        }
    }
    if let Some(h) = o.get("head") {
        if let Ok(n) = h.trim().parse::<i64>() {
            let g = nx(&rows);
            let mut i = 0;
            rows.retain(|_| {
                let k = (g[i] as i64) <= n;
                i += 1;
                k
            });
        }
    }
    Ok(rows)
}

fn one(ctx: &Ctx, args: &[String], out: &mut String, pricedb: bool) -> Out<()> {
    let rows = collect_rows(ctx, args)?;
    let custom = ctx
        .o
        .get("format")
        .or_else(|| ctx.o.get(if pricedb { "pricedb_format" } else { "prices_format" }))
        .cloned();
    let mut total = Balance::new();
    for r in &rows {
        for a in &r.amount.amounts {
            let _ = total.add_amount(a);
        }
        match &custom {
            Some(f) => render_custom(ctx, f, r, &total, out)?,
            None => {
                if pricedb {
                    out.push_str(&format!("P {} {} {}\n", strftime("%Y/%m/%d %H:%M:%S", r.when.date, r.when.secs), r.account, scrub(&r.amount)));
                } else {
                    out.push_str(&date_text(ctx, r.date));
                    out.push(' ');
                    justify_into(out, &r.account, 8, false);
                    out.push(' ');
                    out.push_str(&fmt_bal(if ctx.o.has("average") || ctx.o.has("deviation") { &total } else { &r.amount }, 12, 2 + 9 + 8 + 12));
                    out.push('\n');
                }
            }
        }
    }
    Ok(())
}

fn scrub(b: &Balance) -> String {
    if b.amounts.len() == 1 {
        return b.amounts[0].to_string();
    }
    let mut s = String::new();
    b.print(&mut s, -1, -1, false);
    s
}

// ---- a small `--format` interpreter for the pieces the price reports can show ----

enum Val {
    S(String),
    N(i64),
    B(bool),
    Bal(Balance),
}

fn val_text(v: &Val) -> String {
    match v {
        Val::S(s) => s.clone(),
        Val::N(n) => n.to_string(),
        Val::B(b) => (if *b { "true" } else { "false" }).to_string(),
        Val::Bal(b) => scrub(b),
    }
}

fn split_args(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn eval_fmt(ctx: &Ctx, e: &str, r: &PRow, total: &Balance) -> Out<Val> {
    let e = e.trim();
    if let Ok(n) = e.parse::<i64>() {
        return Ok(Val::N(n));
    }
    if e == "true" || e == "false" {
        return Ok(Val::B(e == "true"));
    }
    if let Some(p) = e.find('(') {
        if e.ends_with(')') {
            let name = e[..p].trim();
            let inner = &e[p + 1..e.len() - 1];
            let args = split_args(inner);
            match name {
                "scrub" | "strip" | "truncated" => {
                    let v = eval_fmt(ctx, &args[0], r, total)?;
                    return Ok(match v {
                        Val::Bal(b) => Val::S(scrub(&b)),
                        o => o,
                    });
                }
                "justify" => {
                    let v = eval_fmt(ctx, &args[0], r, total)?;
                    let first = match args.get(1) {
                        Some(a) => match eval_fmt(ctx, a, r, total)? {
                            Val::N(n) => n as i32,
                            _ => -1,
                        },
                        None => -1,
                    };
                    let latter = match args.get(2) {
                        Some(a) => match eval_fmt(ctx, a, r, total)? {
                            Val::N(n) => n as i32,
                            _ => -1,
                        },
                        None => -1,
                    };
                    let right = match args.get(3) {
                        Some(a) => matches!(eval_fmt(ctx, a, r, total)?, Val::B(true)),
                        None => false,
                    };
                    return Ok(match v {
                        Val::Bal(b) => {
                            let mut s = String::new();
                            b.print(&mut s, first, latter, right);
                            Val::S(s)
                        }
                        o => {
                            let mut s = String::new();
                            justify_into(&mut s, &val_text(&o), first, right);
                            Val::S(s)
                        }
                    });
                }
                "format_date" => {
                    let _ = inner;
                    return Ok(Val::S(date_text(ctx, r.date)));
                }
                _ => {}
            }
        }
    }
    Ok(match e {
        "date" => Val::S(date_text(ctx, r.date)),
        "datetime" => Val::S(strftime("%Y/%m/%d %H:%M:%S", r.when.date, r.when.secs)),
        "account" | "display_account" | "account_base" => Val::S(r.account.clone()),
        "payee" | "desc" => Val::S(r.payee.clone()),
        "amount" | "display_amount" | "amount_expr" => Val::Bal(r.amount.clone()),
        "total" | "display_total" | "total_expr" => Val::Bal(total.clone()),
        _ => return fail_msg(&format!("Unknown identifier '{}'", e)),
    })
}

fn render_custom(ctx: &Ctx, f: &str, r: &PRow, total: &Balance, out: &mut String) -> Out<()> {
    let cs: Vec<char> = f.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '\\' && i + 1 < cs.len() {
            match cs[i + 1] {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                o => out.push(o),
            }
            i += 2;
        } else if c == '%' && i + 1 < cs.len() {
            i += 1;
            if cs[i] == '%' {
                out.push('%');
                i += 1;
                continue;
            }
            let mut left = false;
            if cs[i] == '-' {
                left = true;
                i += 1;
            }
            let mut w = String::new();
            while i < cs.len() && cs[i].is_ascii_digit() {
                w.push(cs[i]);
                i += 1;
            }
            let mut maxw = String::new();
            if i < cs.len() && cs[i] == '.' {
                i += 1;
                while i < cs.len() && cs[i].is_ascii_digit() {
                    maxw.push(cs[i]);
                    i += 1;
                }
            }
            if i < cs.len() && cs[i] == '(' {
                let mut depth = 0;
                let st = i + 1;
                while i < cs.len() {
                    if cs[i] == '(' {
                        depth += 1;
                    } else if cs[i] == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    i += 1;
                }
                let expr: String = cs[st..i.min(cs.len())].iter().collect();
                i += 1;
                let v = eval_fmt(ctx, &expr, r, total)?;
                let mut s = val_text(&v);
                if let Ok(m) = maxw.parse::<usize>() {
                    s = s.chars().take(m).collect();
                }
                let width: i32 = w.parse().unwrap_or(0);
                justify_into(out, &s, width, !left);
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    Ok(())
}

pub fn run_prices(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    one(ctx, args, out, false)
}

pub fn run_pricedb(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    one(ctx, args, out, true)
}

pub fn run_pricemap(_ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let moment = match args.first() {
        Some(a) => match parse_date(a) {
            Ok(d) => Some(DateTime { date: d, secs: 0 }),
            Err(m) => return fail_msg(&m),
        },
        None => None,
    };
    out.push_str(&pool::print_map(moment));
    Ok(())
}
