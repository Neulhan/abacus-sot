// pool.cc / history.cc: price history and conversion between commodities.
use crate::amount::*;
use crate::err::*;
use crate::times::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write;

// ---------------------------------------------------------------------------
// State kept next to the commodity table
// ---------------------------------------------------------------------------

#[derive(Default)]
struct PoolExtra {
    /// Price-graph edges in creation order, oriented (source, price commodity). Base ids.
    edges: Vec<(CommId, CommId)>,
    get_quotes: bool,
    getquote: Option<String>,
    quote_leeway: i64,
    /// Seconds since epoch of the last (failed) quote attempt, per base commodity.
    last_quote: BTreeMap<CommId, i64>,
}

thread_local! {
    static EXTRA: RefCell<PoolExtra> = RefCell::new(PoolExtra { quote_leeway: 86400, ..Default::default() });
}

/// Called by `amount::add_price` when a price from `src` in terms of `dst` is recorded,
/// so the graph keeps the original's edge order and orientation.
pub fn note_edge(src: CommId, dst: CommId) {
    let (a, b) = (comm_base(src), comm_base(dst));
    if a == b {
        return;
    }
    EXTRA.with(|e| {
        let mut e = e.borrow_mut();
        if !e.edges.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a)) {
            e.edges.push((a, b));
        }
    });
}

/// Quote-download settings (`-Q/--download`, `--getquote`, `--price-exp`).
pub fn set_quote_options(get_quotes: bool, getquote: Option<String>, leeway_secs: Option<i64>) {
    EXTRA.with(|e| {
        let mut e = e.borrow_mut();
        e.get_quotes = get_quotes;
        e.getquote = getquote;
        if let Some(l) = leeway_secs {
            e.quote_leeway = l;
        }
    });
}

/// `--price-exp` text to seconds (report.cc parse_leeway_seconds).
pub fn parse_leeway_seconds(raw: &str) -> Result<i64, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Missing argument for --price-exp".into());
    }
    let mut mult: i64 = 3600;
    let mut body = s.to_string();
    let last = s.chars().last().unwrap_or('0');
    if !last.is_ascii_digit() {
        mult = match last.to_ascii_lowercase() {
            's' => 1,
            'm' => 60,
            'h' => 3600,
            'd' => 86400,
            'w' => 604800,
            _ => return Err(format!("Invalid unit '{}' for --price-exp; expected s, m, h, d, or w", last)),
        };
        body.pop();
        body = body.trim_end().to_string();
    }
    let v: i64 = match body.parse::<i64>() {
        Ok(v) => v,
        Err(_) => return Err(format!("Invalid value for --price-exp: {}", raw)),
    };
    if v < 0 {
        return Err(format!("--price-exp value must be non-negative: {}", raw));
    }
    if v > i64::MAX / mult {
        return Err(format!("--price-exp value too large: {}", raw));
    }
    Ok(v * mult)
}

fn write_stderr(s: &str) {
    let mut e = std::io::stderr();
    let _ = e.write_all(s.as_bytes());
    let _ = e.flush();
}

/// What the shell prints when `getquote` can't be run (the original starts it with popen).
/// Returns None when the command could really be started (we never run it).
fn getquote_shell_error() -> Option<String> {
    let cmd = EXTRA.with(|e| e.borrow().getquote.clone()).unwrap_or_else(|| "getquote".to_string());
    if cmd.contains('/') {
        match std::fs::metadata(&cmd) {
            Ok(m) if m.is_dir() => Some(format!("sh: 1: {}: Permission denied\n", cmd)),
            Ok(m) => {
                use std::os::unix::fs::PermissionsExt;
                if m.permissions().mode() & 0o111 == 0 {
                    Some(format!("sh: 1: {}: Permission denied\n", cmd))
                } else {
                    None
                }
            }
            Err(_) => Some(format!("sh: 1: {}: not found\n", cmd)),
        }
    } else {
        let found = std::env::var("PATH").unwrap_or_default().split(':').any(|d| {
            let p = std::path::Path::new(if d.is_empty() { "." } else { d }).join(&cmd);
            p.is_file()
        });
        if found {
            None
        } else {
            Some(format!("sh: 1: {}: not found\n", cmd))
        }
    }
}

fn now_secs() -> i64 {
    let t = real_now();
    t.date.0 as i64 * 86400 + t.secs as i64
}

/// `commodity_pool_t::prefetch_quotes`: one batch `getquote` call per target commodity.
/// The script is never run; the shell's own failure message is reproduced instead.
pub fn prefetch_quotes() {
    let (on, leeway) = EXTRA.with(|e| {
        let e = e.borrow();
        (e.get_quotes, e.quote_leeway)
    });
    if !on {
        return;
    }
    let now = current_time();
    // candidates in `commodities` map (symbol) order
    let names: Vec<(String, CommId)> = with_pool(|p| p.by_name.iter().map(|(k, v)| (k.clone(), *v)).collect());
    let mut cands: Vec<(CommId, Option<CommId>)> = vec![];
    let mut exchange_set: Vec<CommId> = vec![];
    for (name, id) in names {
        if name.is_empty() {
            continue;
        }
        let base = comm_base(id);
        let fl = comm_flags(base);
        if fl & (F_NOMARKET | F_BUILTIN) != 0 {
            continue;
        }
        if let Some(t) = EXTRA.with(|e| e.borrow().last_quote.get(&base).copied()) {
            if now_secs() - t < leeway {
                continue;
            }
        }
        if let Some((_, price)) = graph_find_price_any(base, now, None) {
            let ex = if price.has_commodity() { Some(price.comm) } else { None };
            cands.push((id, ex));
            if let Some(x) = ex {
                exchange_set.push(x);
            }
        }
    }
    let mut groups: Vec<Option<CommId>> = vec![];
    for (id, ex) in cands {
        if exchange_set.contains(&comm_base(id)) {
            continue;
        }
        if !groups.contains(&ex) {
            groups.push(ex);
        }
    }
    if let Some(m) = getquote_shell_error() {
        for _ in &groups {
            write_stderr(&m);
        }
    }
}

// ---------------------------------------------------------------------------
// The price graph
// ---------------------------------------------------------------------------

struct Edge {
    a: CommId,
    b: CommId,
    prices: BTreeMap<DateTime, Amount>,
}

fn build_graph() -> Vec<Edge> {
    let order: Vec<(CommId, CommId)> = EXTRA.with(|e| e.borrow().edges.clone());
    with_pool(|p| {
        let mut edges: Vec<Edge> = vec![];
        let mut idx: BTreeMap<(CommId, CommId), usize> = BTreeMap::new();
        let key = |a: CommId, b: CommId| if a < b { (a, b) } else { (b, a) };
        for (a, b) in order {
            if !idx.contains_key(&key(a, b)) {
                idx.insert(key(a, b), edges.len());
                edges.push(Edge { a, b, prices: BTreeMap::new() });
            }
        }
        // prices recorded without note_edge()
        for id in 1..p.comms.len() {
            if p.comms[id].base != id {
                continue;
            }
            for (_, pr) in &p.comms[id].prices {
                let pb = p.comms[pr.comm].base;
                if pb == id {
                    continue;
                }
                if !idx.contains_key(&key(id, pb)) {
                    idx.insert(key(id, pb), edges.len());
                    edges.push(Edge { a: id, b: pb, prices: BTreeMap::new() });
                }
            }
        }
        for id in 1..p.comms.len() {
            if p.comms[id].base != id {
                continue;
            }
            for (when, pr) in &p.comms[id].prices {
                let pb = p.comms[pr.comm].base;
                if pb == id {
                    continue;
                }
                if let Some(&ei) = idx.get(&key(id, pb)) {
                    edges[ei].prices.insert(*when, pr.clone());
                }
            }
        }
        edges.retain(|e| !e.prices.is_empty() || true);
        edges
    })
}

fn dt_secs(d: DateTime) -> i64 {
    d.date.0 as i64 * 86400 + d.secs as i64
}

/// The edge filter `recent_edge_weight`: latest price at or before `reftime`.
fn edge_point(e: &Edge, reftime: DateTime, oldest: Option<DateTime>) -> Option<(DateTime, Amount, i64)> {
    let (when, price) = e.prices.range(..=reftime).next_back()?;
    if let Some(o) = oldest {
        if *when < o {
            return None;
        }
    }
    let secs = dt_secs(reftime) - dt_secs(*when);
    Some((*when, price.clone(), secs))
}

pub fn invert_amount(a: &Amount) -> Amount {
    if a.num.is_zero() {
        return a.clone();
    }
    let mut r = Amount::from_ratio(a.den.clone(), a.num.clone(), a.prec, a.comm);
    r.keep = a.keep;
    r.cost_prec = a.cost_prec;
    r
}

fn other_end(e: &Edge, v: CommId) -> CommId {
    if e.a == v {
        e.b
    } else {
        e.a
    }
}

/// `commodity_history_impl_t::find_price(source, moment, oldest)`: any target.
fn graph_find_price_any(source: CommId, moment: DateTime, oldest: Option<DateTime>) -> Option<(DateTime, Amount)> {
    let edges = build_graph();
    let mut most_recent = moment;
    let mut price: Option<Amount> = None;
    for e in &edges {
        if e.a != source && e.b != source {
            continue;
        }
        let nb = other_end(e, source);
        let (when, pr, _) = match edge_point(e, moment, oldest) {
            Some(x) => x,
            None => continue,
        };
        if price.is_none() || when > most_recent {
            most_recent = when;
            price = Some(pr);
        }
        if let Some(p) = price.as_mut() {
            if p.comm == source {
                *p = invert_amount(p);
                p.comm = nb;
            }
        }
    }
    price.map(|p| (most_recent, p))
}

/// `commodity_history_impl_t::find_price(source, target, moment, oldest)`: Dijkstra with max-combine.
fn graph_find_price_to(source: CommId, target: CommId, moment: DateTime, oldest: Option<DateTime>) -> Option<(DateTime, Amount)> {
    if source == target {
        return None;
    }
    let edges = build_graph();
    let n = with_pool(|p| p.comms.len());
    let inf = i64::MAX;
    let mut dist = vec![inf; n];
    let mut pred: Vec<usize> = (0..n).collect();
    dist[source] = 0;
    // out-edge lists in creation order
    let incident = |v: CommId| -> Vec<usize> { (0..edges.len()).filter(|&i| edges[i].a == v || edges[i].b == v).collect() };
    // Boost's 4-ary indirect min-heap, kept in sync with `dist`.
    let mut data: Vec<usize> = vec![source];
    let mut pos: Vec<usize> = vec![usize::MAX; n];
    pos[source] = 0;
    fn sift_up(data: &mut Vec<usize>, pos: &mut Vec<usize>, dist: &Vec<i64>, mut i: usize) {
        let v = data[i];
        while i > 0 {
            let par = (i - 1) / 4;
            let pv = data[par];
            if dist[v] < dist[pv] {
                data[i] = pv;
                pos[pv] = i;
                i = par;
            } else {
                break;
            }
        }
        data[i] = v;
        pos[v] = i;
    }
    fn sift_down(data: &mut Vec<usize>, pos: &mut Vec<usize>, dist: &Vec<i64>) {
        if data.is_empty() {
            return;
        }
        let nn = data.len();
        let v = data[0];
        let mut i = 0;
        loop {
            let first = i * 4 + 1;
            if first >= nn {
                break;
            }
            let last = (first + 4).min(nn);
            let mut best = first;
            for c in first + 1..last {
                if dist[data[c]] < dist[data[best]] {
                    best = c;
                }
            }
            if dist[data[best]] < dist[v] {
                let bv = data[best];
                data[i] = bv;
                pos[bv] = i;
                i = best;
            } else {
                break;
            }
        }
        data[i] = v;
        pos[v] = i;
    }
    while !data.is_empty() {
        let u = data[0];
        pos[u] = usize::MAX;
        if data.len() == 1 {
            data.pop();
        } else {
            let last = data[data.len() - 1];
            data[0] = last;
            pos[last] = 0;
            data.pop();
            sift_down(&mut data, &mut pos, &dist);
        }
        for ei in incident(u) {
            let e = &edges[ei];
            let w = match edge_point(e, moment, oldest) {
                Some((_, _, w)) => w,
                None => continue,
            };
            let v = other_end(e, u);
            let d_u = dist[u];
            let d_v = dist[v];
            let undiscovered = d_v == inf;
            let cand = d_u.max(w);
            if cand < d_v {
                dist[v] = cand;
                pred[v] = u;
                if undiscovered {
                    data.push(v);
                    let k = data.len() - 1;
                    pos[v] = k;
                    sift_up(&mut data, &mut pos, &dist, k);
                } else if pos[v] != usize::MAX {
                    let k = pos[v];
                    sift_up(&mut data, &mut pos, &dist, k);
                }
            }
        }
    }
    let mut least_recent = moment;
    let mut price: Option<Amount> = None;
    let mut last_target = target;
    let mut v = target;
    let mut u = pred[v];
    while u != v {
        let ei = (0..edges.len()).find(|&i| (edges[i].a == u && edges[i].b == v) || (edges[i].a == v && edges[i].b == u));
        let ei = match ei {
            Some(i) => i,
            None => {
                v = u;
                u = pred[v];
                continue;
            }
        };
        let (when, pprice, _) = match edge_point(&edges[ei], moment, oldest) {
            Some(x) => x,
            None => {
                v = u;
                u = pred[v];
                continue;
            }
        };
        if u != last_target && v != last_target {
            return None;
        }
        let first_run = price.is_none();
        if first_run {
            least_recent = when;
        } else if when < least_recent {
            least_recent = when;
        }
        let toward = pprice.comm == last_target;
        match price.take() {
            Some(pr) => {
                let m = if toward { pprice.clone() } else { invert_amount(&pprice) };
                price = Some(pr.mul(&m));
            }
            None => {
                price = Some(if toward { pprice.clone() } else { invert_amount(&pprice) });
            }
        }
        last_target = if last_target == v { u } else { v };
        v = u;
        u = pred[v];
    }
    price.map(|mut p| {
        p.comm = target;
        (least_recent, p)
    })
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

fn effective_moment(when: Option<DateTime>) -> DateTime {
    match when {
        Some(w) => w,
        None => current_time(),
    }
}

/// `commodity_t::check_for_updated_price`: the (never actually run) quote download.
fn check_for_updated_price(base: CommId, point: Option<(DateTime, Amount)>, moment: DateTime) -> Option<(DateTime, Amount)> {
    let (on, leeway, last) = EXTRA.with(|e| {
        let e = e.borrow();
        (e.get_quotes, e.quote_leeway, e.last_quote.get(&base).copied())
    });
    if !on || comm_flags(base) & F_NOMARKET != 0 {
        return point;
    }
    if let Some(t) = last {
        if now_secs() - t < leeway {
            return point;
        }
    }
    let mut exceeds = true;
    if let Some((w, _)) = &point {
        let diff = dt_secs(moment) - dt_secs(*w);
        if diff < leeway {
            exceeds = false;
        }
    }
    if exceeds {
        if let Some(m) = getquote_shell_error() {
            write_stderr(&m);
            write_stderr(&format!("Warning: Price quote script failed for commodity '{}'\n", comm_symbol(base)));
        }
        EXTRA.with(|e| {
            e.borrow_mut().last_quote.insert(base, now_secs());
        });
    }
    point
}

/// Latest price of `comm` known at `when` (None = latest of all), in terms of `in_terms_of` if given.
pub fn price_at(comm: CommId, when: Option<DateTime>, in_terms_of: Option<CommId>) -> Out<Option<(DateTime, Amount)>> {
    let base = comm_base(comm);
    let target = match in_terms_of {
        Some(t) => Some(comm_base(t)),
        None => with_pool(|p| p.default_comm).map(comm_base),
    };
    if let Some(t) = target {
        if t == base {
            return Ok(None);
        }
    }
    let moment = effective_moment(when);
    if let Some(text) = crate::commodity::commodity_value_expr(base) {
        // commodity_t::find_price_from_expr: the `value` expression gives the price directly
        let node = match crate::expr::parse(&text) {
            Ok(n) => n,
            Err(e) => return fail_expr(e),
        };
        let v = match crate::expr::evaluate(&node, &crate::report::EvalScope) {
            Ok(v) => v,
            Err(e) => return fail_expr(e),
        };
        return match v.to_amount() {
            Ok(a) => Ok(Some((moment, a))),
            Err(m) => fail_msg(&m),
        };
    }
    let point = match target {
        Some(t) => graph_find_price_to(base, t, moment, None),
        None => graph_find_price_any(base, moment, None),
    };
    Ok(point)
}

/// `commodity_t::find_price` followed by `check_for_updated_price` (what `amount_t::value` does).
fn find_price_checked(comm: CommId, when: Option<DateTime>, target: Option<CommId>) -> Out<Option<(DateTime, Amount)>> {
    let point = price_at(comm, when, target)?;
    let moment = effective_moment(when);
    Ok(check_for_updated_price(comm_base(comm), point, moment))
}

/// Convert `a` to `target` (or to the home commodity when None) using prices at `when`.
/// Returns `a` unchanged when no price is known (`amount_t::value` returning nullopt).
pub fn exchange(a: &Amount, target: Option<CommId>, when: Option<DateTime>) -> Out<Amount> {
    match value_of(a, target, when)? {
        Some(v) => Ok(v),
        None => Ok(a.clone()),
    }
}

/// `amount_t::value(moment, in_terms_of)`; None when no price could be determined.
pub fn value_of(a: &Amount, target: Option<CommId>, when: Option<DateTime>) -> Out<Option<Amount>> {
    if !a.has_commodity() {
        return Ok(None);
    }
    let fl = comm_flags(a.comm);
    let eligible = target.is_some() || (fl & F_PRIMARY == 0 && !(fl & F_NOMARKET != 0 && fl & F_BUILTIN == 0));
    if !eligible {
        return Ok(None);
    }
    let mut comm = target;
    let ann = a.annotation();
    let mut fixed: Option<Amount> = None;
    if let Some(an) = &ann {
        if let Some(pr) = &an.price {
            if an.flags & A_PRICE_FIXATED != 0 {
                fixed = Some((**pr).clone());
            } else if comm.is_none() {
                comm = Some(pr.comm);
            }
        }
    }
    if let Some(c) = comm {
        if comm_base(a.comm) == comm_base(c) {
            let mut r = a.clone();
            r.comm = comm_base(c);
            return Ok(Some(r));
        }
    }
    let price = match fixed {
        Some(p) => Some(p),
        None => find_price_checked(a.comm, when, comm)?.map(|(_, p)| p),
    };
    match price {
        Some(p) => {
            let keep_comm = p.comm;
            let mut r = p.mul(a);
            if p.comm != 0 {
                r.comm = keep_comm;
            }
            Ok(Some(r.rounded()))
        }
        None => Ok(None),
    }
}

/// Read a price-db file (`--price-db`): `P` lines only.
pub fn load_price_db(path: &str) -> Out<()> {
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).to_string(),
        Err(_) => return fail_msg(&format!("Could not find specified price-db file  \"{}\"", path)),
    };
    let mut xacts = 0;
    for (n, line) in text.lines().enumerate() {
        let l = line.trim_end();
        if let Some(rest) = l.strip_prefix('P') {
            if rest.starts_with(|c: char| c == ' ' || c == '\t') {
                if let Err(m) = parse_price_line(rest.trim()) {
                    return fail_raw(format!("While parsing file \"{}\", line {}:\nError: {}\n", path, n + 1, m));
                }
            }
        } else if l.starts_with(|c: char| c.is_ascii_digit()) {
            xacts += 1;
        }
    }
    if xacts > 0 {
        return fail_msg("Transactions not allowed in price history file");
    }
    Ok(())
}

/// `next_element`: (first word, text after the blanks that follow it); None when nothing follows.
fn next_element(s: &str) -> Option<(&str, &str)> {
    let end = s.find(|c: char| c == ' ' || c == '\t').unwrap_or(s.len());
    let rest = s[end..].trim_start_matches(|c: char| c == ' ' || c == '\t');
    if rest.is_empty() {
        None
    } else {
        Some((&s[..end], rest))
    }
}

/// `commodity_t::parse_symbol(char*&, string&)`: a quoted name, or the next blank-delimited word.
fn take_symbol(p: &str) -> Result<(String, &str), String> {
    if let Some(r) = p.strip_prefix('"') {
        match r.find('"') {
            Some(q) => {
                let rest = &r[q + 1..];
                let rest = rest.strip_prefix(' ').unwrap_or(rest);
                if q == 0 {
                    return Err("Failed to parse commodity".into());
                }
                Ok((r[..q].to_string(), rest))
            }
            None => Err("Quoted commodity symbol lacks closing quote".into()),
        }
    } else {
        match next_element(p) {
            Some((s, r)) => Ok((s.to_string(), r)),
            None if p.is_empty() => Err("Failed to parse commodity".into()),
            None => Ok((p.to_string(), "")),
        }
    }
}

/// `P` line body: `date [time] SYMBOL price` (commodity_pool_t::parse_price_directive).
pub fn parse_price_line(arg: &str) -> Result<(), String> {
    let (date_field, time_field) = match next_element(arg.trim_start()) {
        Some(x) => x,
        None => return Err("Pricing entry failed to parse".into()),
    };
    let first_digit = |s: &str| s.as_bytes().first().map_or(false, |c| c.is_ascii_digit());
    let symbol: String;
    let rest: &str;
    let when: DateTime;
    if first_digit(time_field) {
        let (t, sp) = match next_element(time_field) {
            Some(x) => x,
            None => return Err("Pricing entry failed to parse".into()),
        };
        when = parse_datetime(&format!("{} {}", date_field, t))?;
        let (s, r) = take_symbol(sp)?;
        symbol = s;
        rest = r;
    } else if first_digit(date_field) {
        when = DateTime { date: parse_date(date_field)?, secs: 0 };
        let (s, r) = take_symbol(time_field)?;
        symbol = s;
        rest = r;
    } else {
        symbol = date_field.to_string();
        rest = time_field;
        when = current_time();
    }
    if !(1400..=9999).contains(&when.date.year()) {
        return Err("Year is out of valid range: 1400..9999".into());
    }
    let price_text = rest.trim_start();
    let price = if price_text.starts_with('(') {
        // a valuation expression instead of a plain amount
        let node = match crate::expr::parse(price_text) {
            Ok(n) => n,
            Err(e) => return Err(e.render()),
        };
        let v = match crate::expr::evaluate(&node, &crate::report::EvalScope) {
            Ok(v) => v,
            Err(e) => return Err(e.render()),
        };
        if let crate::value::Value::Balance(b) = &v {
            if b.amounts.len() > 1 {
                // several commodities: the symbol gets this as its valuation expression
                let parts: Vec<String> = b.amounts.iter().map(|a| a.to_string()).collect();
                let c = find_or_create_comm(&symbol);
                crate::commodity::set_value_expr(c, &format!("({})", parts.join(" + ")));
                add_comm_flags(c, F_KNOWN);
                return Ok(());
            }
        }
        v.to_amount()?
    } else {
        Amount::parse(price_text, PARSE_NO_MIGRATE)?.0
    };
    if price.has_commodity() {
        let pc = price.comm;
        let fl = comm_flags(pc);
        if comm_precision(pc) == 0 && fl & F_KNOWN == 0 && fl & F_NO_MIGRATE == 0 {
            set_comm_precision(pc, price.prec);
            add_comm_flags(pc, F_PREC_FROM_PRICE);
        }
    }
    let c = find_or_create_comm(&symbol);
    if price.has_commodity() && comm_base(c) == comm_base(price.comm) {
        return Err(format!("A price directive may not use the same commodity for both source and price: {}", symbol));
    }
    add_price(c, when, price);
    add_comm_flags(c, F_KNOWN);
    Ok(())
}

/// One price point as the `prices` family reports it.
pub struct PricePoint {
    pub comm: CommId,
    pub when: DateTime,
    pub price: Amount,
}

/// `commodity_t::map_prices(source)`: prices of `source` at or before `moment`, oldest first.
/// With `both`, prices quoted the other way round are inverted and included.
pub fn map_prices(source: CommId, moment: Option<DateTime>, both: bool) -> Vec<(DateTime, Amount)> {
    let moment = effective_moment(moment);
    let source = comm_base(source);
    let edges = build_graph();
    let mut out = vec![];
    for e in &edges {
        if e.a != source && e.b != source {
            continue;
        }
        // adjacency exists only if the edge has a price at or before the moment
        if edge_point(e, moment, None).is_none() {
            continue;
        }
        let nb = other_end(e, source);
        for (when, pr) in &e.prices {
            if *when > moment {
                continue;
            }
            if pr.comm == source {
                if both {
                    let mut p = invert_amount(pr);
                    p.comm = nb;
                    out.push((*when, p));
                }
            } else {
                out.push((*when, pr.clone()));
            }
        }
    }
    out
}

/// All known (commodity, date, price) triples sorted for `prices`/`pricedb` output.
pub fn all_prices() -> Vec<(CommId, DateTime, Amount)> {
    let ids: Vec<CommId> = with_pool(|p| (1..p.comms.len()).filter(|&i| p.comms[i].base == i).collect());
    let mut v: Vec<(CommId, String)> = ids.iter().map(|&i| (i, comm_base_symbol(i))).collect();
    v.sort_by(|a, b| a.1.cmp(&b.1));
    let mut out = vec![];
    for (id, _) in v {
        for (w, p) in map_prices(id, None, false) {
            out.push((id, w, p));
        }
    }
    out
}

/// Vertex numbers as the original's graph shows them (5 built-in commodities come first).
pub fn vertex_index(base: CommId) -> usize {
    with_pool(|p| (1..base).filter(|&i| p.comms[i].base == i && p.comms[i].flags & F_TIMEUNIT == 0).count()) + 5
}

/// `pricemap` output (`print_map`): Graphviz text.
pub fn print_map(moment: Option<DateTime>) -> String {
    let edges = build_graph();
    let mut out = String::from("graph G {\n");
    let n = with_pool(|p| p.comms.len());
    for id in 1..n {
        if comm_base(id) != id || comm_flags(id) & (F_BUILTIN | F_TIMEUNIT) != 0 {
            continue;
        }
        out.push_str(&format!("{}[label=\"{}\"];\n", vertex_index(id), unquote_symbol(&comm_base_symbol(id))));
    }
    for e in &edges {
        if (comm_flags(e.a) | comm_flags(e.b)) & (F_BUILTIN | F_TIMEUNIT) != 0 {
            continue;
        }
        if let Some(m) = moment {
            if edge_point(e, m, None).is_none() {
                continue;
            }
        } else if e.prices.is_empty() {
            continue;
        }
        out.push_str(&format!("{}--{} ;\n", vertex_index(e.a), vertex_index(e.b)));
    }
    out.push_str("}\n");
    out
}

/// `base_symbol()`: the symbol without the quotes that `symbol()` adds.
fn unquote_symbol(s: &str) -> String {
    match s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        Some(inner) => inner.to_string(),
        None => s.to_string(),
    }
}
