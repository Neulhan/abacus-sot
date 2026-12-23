// balance, register, eval, commodities, payees.
use crate::amount::*;
use crate::expr;
use crate::journal::*;
use crate::report::*;
use crate::times::*;
use crate::value::*;

pub fn cmd_eval(text: &str) -> Out<String> {
    let n = parse_expr_full(text)?;
    let v = match expr::evaluate(&n, &EvalScope) {
        Ok(v) => v,
        Err(e) => return fail_expr(e),
    };
    let mut s = v.print(-1, -1, false);
    s.push('\n');
    Ok(s)
}

pub fn cmd_commodities(ctx: &Ctx) -> Out<String> {
    let mut names: Vec<String> = vec![];
    let n = with_pool(|p| p.comms.len());
    for id in 1..n {
        if comm_base(id) != id {
            continue;
        }
        let s = comm_base_symbol(id);
        if s.is_empty() {
            continue;
        }
        let used = ctx.j.posts.iter().any(|p| {
            p.amount.as_ref().map_or(false, |a| comm_base(a.comm) == id) || p.cost.as_ref().map_or(false, |a| comm_base(a.comm) == id)
        }) || ctx.j.commodities_declared.contains(&s);
        if used {
            names.push(if symbol_needs_quotes(&s) { format!("\"{}\"", s) } else { s });
        }
    }
    names.sort();
    names.dedup();
    Ok(names.iter().map(|s| format!("{}\n", s)).collect())
}

pub fn cmd_payees(ctx: &Ctx) -> Out<String> {
    let mut v: Vec<String> = ctx.j.xacts.iter().map(|x| x.payee.clone()).collect();
    v.extend(ctx.j.payees_declared.iter().cloned());
    v.sort();
    v.dedup();
    Ok(v.iter().map(|s| format!("{}\n", s)).collect())
}

// ---------- layout ----------

pub struct Widths {
    pub date: i32,
    pub payee: i32,
    pub account: i32,
    pub amount: i32,
    pub total: i32,
    pub prepend: i32,
}

fn opt_i32(ctx: &Ctx, n: &str) -> Option<i32> {
    ctx.o.get(n).and_then(|s| s.trim().parse::<i32>().ok())
}

pub fn date_format(ctx: &Ctx) -> String {
    ctx.o.get("date_format").cloned().unwrap_or_else(|| "%y-%b-%d".to_string())
}

pub fn widths(ctx: &Ctx) -> Widths {
    let cols: i64 = match ctx.o.get("columns") {
        Some(c) => c.trim().parse().unwrap_or(0),
        None => {
            if ctx.o.has("wide") {
                132
            } else {
                match std::env::var("COLUMNS") {
                    Ok(c) => c.trim().parse().unwrap_or(0),
                    Err(_) => 80,
                }
            }
        }
    };
    let fmt = date_format(ctx);
    let mut date_w = display_width(&strftime(&fmt, Date::new(2024, 1, 5), 0)) as i64;
    if let Some(d) = opt_i32(ctx, "date_width") {
        date_w = d as i64;
    }
    let colsf = cols as f64;
    let mut payee_w = match opt_i32(ctx, "payee_width") {
        Some(p) => p as i64,
        None => {
            if ctx.o.get("period").map_or(false, |p| has_duration(p)) {
                date_w + 3
            } else {
                (colsf * 0.263157) as i64
            }
        }
    };
    let mut acct_w = opt_i32(ctx, "account_width").map(|x| x as i64).unwrap_or((colsf * 0.302631) as i64);
    let amount_w = opt_i32(ctx, "amount_width").map(|x| x as i64).unwrap_or((colsf * 0.157894) as i64);
    let total_w = opt_i32(ctx, "total_width").map(|x| x as i64).unwrap_or(amount_w);
    let any = ctx.o.has("date_width") || ctx.o.has("payee_width") || ctx.o.has("account_width") || ctx.o.has("amount_width") || ctx.o.has("total_width");
    if cols > 0 && !any {
        let mut total = 4 + date_w + payee_w + acct_w + amount_w + total_w + if ctx.o.has("dc") { 1 + amount_w } else { 0 };
        while total > cols && acct_w > 5 && payee_w > 5 {
            if total > cols {
                acct_w -= 1;
                total -= 1;
                if total > cols {
                    acct_w -= 1;
                    total -= 1;
                }
            }
            if total > cols {
                payee_w -= 1;
                total -= 1;
            }
        }
    }
    let prepend = opt_i32(ctx, "prepend_width").unwrap_or(0);
    Widths { date: date_w as i32, payee: payee_w as i32, account: acct_w as i32, amount: amount_w as i32, total: total_w as i32, prepend }
}

fn extract_by_width(s: &str, start: usize, width: usize) -> String {
    let mut out = String::new();
    let mut pos = 0usize;
    let mut used = 0usize;
    for c in s.chars() {
        let w = char_width(c);
        if pos >= start {
            if used + w > width {
                break;
            }
            out.push(c);
            used += w;
        }
        pos += w;
        if pos < start {
            continue;
        }
    }
    out
}

pub fn truncate(s: &str, width: usize, abbrev: usize) -> String {
    let len = display_width(s);
    if width == 0 || len <= width {
        return s.to_string();
    }
    if width < 3 {
        return extract_by_width(s, 0, width);
    }
    if abbrev > 0 {
        let parts: Vec<String> = s.split(':').map(|x| x.to_string()).collect();
        let mut lens: Vec<usize> = parts.iter().map(|p| display_width(p)).collect();
        let mut overflow = len - width;
        let mut iteration = 1usize;
        let len_minus_last = len - *lens.last().unwrap();
        while overflow > 0 {
            let start = overflow;
            let mut counter = lens.len();
            for idx in 0..lens.len() {
                counter -= 1;
                if counter == 0 || overflow == 0 {
                    break;
                }
                let li = lens[idx];
                let mut adjust: usize;
                if overflow == 1 {
                    adjust = 1;
                } else {
                    adjust = ((overflow as f64) * (((li + counter * 3) as f64 * iteration as f64) / (len_minus_last as f64 - counter as f64))).ceil() as usize;
                }
                if adjust == 0 {
                    adjust = 1;
                } else if adjust > overflow {
                    adjust = overflow;
                }
                let slack = li - li.min(abbrev);
                if adjust > slack {
                    adjust = slack;
                }
                if adjust > 0 {
                    let chars: Vec<char> = parts[idx].chars().collect();
                    while li > adjust && li - adjust >= 1 && chars.get(li - adjust - 1).map_or(false, |c| c.is_whitespace()) && adjust < li {
                        adjust += 1;
                    }
                    lens[idx] -= adjust;
                    if adjust > overflow {
                        overflow = 0;
                    } else {
                        overflow -= adjust;
                    }
                }
            }
            if overflow == start {
                break;
            }
            iteration += 1;
        }
        let mut result = String::new();
        for (i, p) in parts.iter().enumerate() {
            if i + 1 == parts.len() {
                result.push_str(p);
                break;
            }
            if display_width(p) > lens[i] {
                result.push_str(&extract_by_width(p, 0, lens[i]));
            } else {
                result.push_str(p);
            }
            result.push(':');
        }
        if overflow > 0 {
            let w = display_width(&result);
            return format!("..{}", extract_by_width(&result, w - (width - 2), width - 2));
        }
        return result;
    }
    format!("{}..", extract_by_width(s, 0, width - 2))
}

fn just(s: &str, w: i32, right: bool) -> String {
    let mut o = String::new();
    justify_into(&mut o, s, w, right);
    o
}

// ---------- balance ----------

struct AcctInfo {
    own: Balance,
    visited: bool,
    total: Balance,
    to_display: bool,
    zero: Option<Amount>,
}

fn sorted_children(j: &Journal, a: Option<usize>) -> Vec<usize> {
    let mut v: Vec<usize> = match a {
        Some(i) => j.accounts[i].children.clone(),
        None => (0..j.accounts.len()).filter(|&i| j.accounts[i].parent.is_none()).collect(),
    };
    v.sort_by(|&x, &y| j.accounts[x].name.cmp(&j.accounts[y].name));
    v
}

fn compute_total(j: &Journal, infos: &mut Vec<AcctInfo>, a: usize, flat: bool) {
    let kids = j.accounts[a].children.clone();
    let mut t = infos[a].own.clone();
    for k in kids {
        compute_total(j, infos, k, flat);
        if !flat {
            let kt = infos[k].total.clone();
            let _ = t.add_balance(&kt);
        }
    }
    infos[a].total = t;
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

struct DepthScope {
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

fn mark(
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
        let cond1 = !flat && to_display > 1;
        let cond2 = !flat && to_display == 1 && !j.accounts[a].posts.is_empty();
        let mut cond3 = false;
        if !(cond1 || cond2) && (flat || to_display != 1 || own_visited) {
            let nonzero = empty || !infos[a].total.is_zero();
            if nonzero {
                cond3 = match disp {
                    Some(n) => {
                        let sc = DepthScope { depth: depth_of(j, a), total: infos[a].total.clone() };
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

fn partial_name(j: &Journal, infos: &[AcctInfo], a: usize, flat: bool) -> String {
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

fn display_ancestors(j: &Journal, infos: &[AcctInfo], a: usize) -> usize {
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

fn parse_spec(spec: &str) -> (bool, usize, usize, String) {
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

fn account_format2(fmt: &str, acct: &str, partial: &str, spacer: &str, depth: i64, total: &Balance, amount: &Balance) -> Out<String> {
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
    };
    render_fmt(fmt, &letter, &sc, "")
}

#[allow(dead_code)]
fn account_format(ctx: &Ctx, fmt: &str, acct: &str, total: &Balance, amount: &Balance) -> Out<String> {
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

pub fn cmd_balance(ctx: &Ctx, query: &[String]) -> Out<String> {
    let j = ctx.j;
    let o = ctx.o;
    if o.has("budget") {
        return Ok(String::new());
    }
    let rps = collect(ctx, query, false)?;
    let flat = o.has("flat");
    let empty = o.has("empty");
    if let Some(t) = o.get("total") {
        let _ = t;
    }
    let mut infos: Vec<AcctInfo> =
        (0..j.accounts.len()).map(|_| AcctInfo { own: Balance::new(), visited: false, total: Balance::new(), to_display: false, zero: None }).collect();
    let mut grand = Balance::new();
    for rp in &rps {
        if let Value::Amount(a) = &rp.amount {
            if infos[rp.account].own.add_amount(a).is_err() {
                continue;
            }
            let _ = grand.add_amount(a);
        }
        infos[rp.account].visited = true;
        if let Value::Amount(a) = &rp.amount {
            if a.has_commodity() && (a.is_realzero() || infos[rp.account].zero.is_none()) {
                infos[rp.account].zero = Some(Amount::from_ratio(crate::bigint::BigInt::zero(), crate::bigint::BigInt::from_i64(1), a.prec, a.comm));
            }
        }
    }
    let roots = sorted_children(j, None);
    for &r in &roots {
        compute_total(j, &mut infos, r, flat);
    }
    let disp = match o.get("depth") {
        Some(d) => Some(parse_expr_full(&format!("depth<={}", d))?),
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
    let width = 20;
    for &a in &order {
        if !infos[a].to_display {
            continue;
        }
        displayed += 1;
        let total = if flat { infos[a].own.clone() } else { infos[a].total.clone() };
        match &fmt {
            Some(f) => {
                let spacer = if flat { String::new() } else { "  ".repeat(display_ancestors(j, &infos, a)) };
                let part = partial_name(j, &infos, a, flat);
                out.push_str(&account_format2(f, &j.accounts[a].full, &part, &spacer, depth_of(j, a), &total, &infos[a].own)?);
            }
            None => {
                match (&infos[a].zero, total.is_zero()) {
                    (Some(z), true) => out.push_str(&just(&z.to_string(), width, true)),
                    _ => total.print(&mut out, width, width, true),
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
    if displayed > 1 && !o.has("no_total") && !o.has("percent") {
        match &fmt {
            Some(f) => {
                if !f.contains("%/") {
                    out.push_str(&account_format2(f, "", "", "", 0, &grand, &grand)?);
                }
            }
            None => {
                out.push_str(&"-".repeat(width as usize));
                out.push('\n');
                grand.print(&mut out, width, width, true);
                out.push('\n');
            }
        }
    }
    Ok(out)
}

fn sort_accounts(ctx: &Ctx, order: &mut Vec<usize>, infos: &[AcctInfo], se: &str) -> Out<()> {
    // sorting applies among siblings; implemented by a keyed stable sort at each level
    let j = ctx.j;
    let ns = parse_sort(se)?;
    let mut keys: Vec<Option<Vec<(Value, bool)>>> = vec![None; j.accounts.len()];
    for &a in order.iter() {
        let total = infos[a].total.clone();
        let redirect = !infos[a].visited && !j.accounts[a].children.is_empty();
        let own = if redirect { infos[a].total.clone() } else { infos[a].own.clone() };
        let sc = AcctScope { j, a, total, own };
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

struct AcctScope<'a> {
    j: &'a Journal,
    a: usize,
    total: Balance,
    own: Balance,
}
impl<'a> expr::Scope for AcctScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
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

trait SimplifyZero {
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

// ---------- register ----------

fn amount_balance(v: &Value) -> Balance {
    v.to_balance().unwrap_or_default()
}

fn amt_of(v: &Value) -> Balance {
    v.to_balance().unwrap_or_default()
}

fn trunc_account(j: &Journal, a: usize, depth: usize) -> usize {
    let mut chain = vec![a];
    let mut cur = a;
    while let Some(p) = j.accounts[cur].parent {
        chain.push(p);
        cur = p;
    }
    chain.reverse();
    if chain.len() > depth {
        chain[depth - 1]
    } else {
        a
    }
}

pub fn cmd_register(ctx: &Ctx, query: &[String]) -> Out<String> {
    let j = ctx.j;
    let o = ctx.o;
    let mut rps = collect(ctx, query, true)?;
    if o.has("related") {
        // posts of matched xacts that were not themselves matched
        let all: Vec<usize> = (0..j.posts.len()).collect();
        let matched: Vec<usize> = rps.iter().map(|r| r.post).collect();
        let xacts: Vec<usize> = rps.iter().map(|r| r.xact).collect();
        let mut out = vec![];
        for pid in all {
            let p = &j.posts[pid];
            if xacts.contains(&p.xact) && (o.has("related_all") || !matched.contains(&pid)) {
                let a = value_amount(ctx, p);
                out.push(RP { post: pid, xact: p.xact, account: p.account, date: post_date(j, o, p), amount: Value::Amount(a), total: Value::Void, label: None, acct_name: None });
            }
        }
        rps = out;
    } else if o.has("related_all") {
        let xacts: Vec<usize> = rps.iter().map(|r| r.xact).collect();
        let mut out = vec![];
        for pid in 0..j.posts.len() {
            let p = &j.posts[pid];
            if xacts.contains(&p.xact) {
                let a = value_amount(ctx, p);
                out.push(RP { post: pid, xact: p.xact, account: p.account, date: post_date(j, o, p), amount: Value::Amount(a), total: Value::Void, label: None, acct_name: None });
            }
        }
        rps = out;
    }
    rps = register_rest(ctx, rps)?;
    render_register(ctx, rps)
}

fn revalue_rows(ctx: &Ctx, rps: Vec<RP>) -> Vec<RP> {
    let j = ctx.j;
    // all price-change dates
    let mut pdates: Vec<Date> = vec![];
    let n = with_pool(|p| p.comms.len());
    for id in 1..n {
        if comm_base(id) != id {
            continue;
        }
        for (d, _) in get_prices(id) {
            pdates.push(d.date);
        }
    }
    pdates.sort();
    pdates.dedup();
    let val = |b: &Balance, at: Date| -> Balance {
        let mut r = Balance::new();
        for a in &b.amounts {
            let _ = r.add_amount(&market_value(a, None, Some(at)));
        }
        r
    };
    let mut out = vec![];
    let mut holdings = Balance::new();
    let mut last_val = Balance::new();
    let mut prev: Option<Date> = None;
    let mut counter = 0usize;
    for r in rps {
        let p = &j.posts[r.post];
        let raw = p.amount.clone().unwrap_or_else(Amount::zero).strip_annotations();
        if let Some(pd) = prev {
            for &pt in pdates.iter().filter(|&&x| x > pd && x <= r.date) {
                let now = val(&holdings, pt);
                let mut diff = now.clone();
                let _ = diff.sub_balance(&last_val);
                if !diff.is_zero() {
                    counter += 1;
                    out.push(RP {
                        post: usize::MAX,
                        xact: usize::MAX - 10 - counter,
                        account: 0,
                        date: pt,
                        amount: Value::Balance(diff),
                        total: Value::Void,
                        label: None,
                        acct_name: Some("<Revalued>\0Commodities revalued".to_string()),
                    });
                }
                last_val = now;
            }
        }
        let v = market_value(&raw, None, Some(r.date));
        let mut r2 = r.clone();
        r2.amount = Value::Amount(v.clone());
        out.push(r2);
        let _ = holdings.add_amount(&raw);
        let _ = last_val.add_amount(&v);
        prev = Some(r.date);
    }
    out
}

fn register_rest(ctx: &Ctx, mut rps: Vec<RP>) -> Out<Vec<RP>> {
    let j = ctx.j;
    let o = ctx.o;
    if o.has("market") && !o.has("exchange") && !o.has("period") {
        rps = revalue_rows(ctx, rps);
    }
    let has_dur = ctx.o.get("period").map_or(false, |p| has_duration(p));
    if has_dur || o.has("subtotal") {
        // interval grouping
        rps.sort_by(|a, b| a.date.cmp(&b.date));
        let mut iv = if has_dur {
            match parse_period(o.get("period").unwrap()) {
                Ok(i) => Some(i),
                Err(m) => return fail_msg(&m),
            }
        } else {
            None
        };
        let depth = o.get("depth").and_then(|d| d.trim().parse::<usize>().ok());
        let mut groups: Vec<((Date, Date), BTreeMapAcc)> = vec![];
        let whole = if rps.is_empty() { None } else { Some((rps[0].date, rps[rps.len() - 1].date)) };
        for r in &rps {
            let key = match iv.as_mut() {
                Some(iv) => {
                    let ok = iv.find_period(r.date, iv.range_begin().is_none(), true).unwrap_or(false);
                    if !ok {
                        continue;
                    }
                    (iv.start.unwrap(), iv.end_of_duration.unwrap().add_days(-1))
                }
                None => whole.unwrap(),
            };
            if groups.last().map_or(true, |g| g.0 != key) {
                groups.push((key, BTreeMapAcc::default()));
            }
            let acct = match depth {
                Some(d) => trunc_account(j, r.account, d),
                None => r.account,
            };
            let virt = if r.post != usize::MAX && acct == r.account { j.posts[r.post].virt } else { 0 };
            groups.last_mut().unwrap().1.add_v(acct, &r.amount, virt);
        }
        let mut out = vec![];
        for (key, g) in groups {
            for (acct, amt, name) in g.sorted(j) {
                out.push(RP { post: usize::MAX, xact: usize::MAX - 1, account: acct, date: key.0, amount: amt, total: Value::Void, label: Some(key), acct_name: Some(name) });
            }
        }
        return finish_register(ctx, out);
    }
    if let Some(d) = o.get("depth").and_then(|d| d.trim().parse::<usize>().ok()) {
        // collapse per xact by truncated account
        let mut out: Vec<RP> = vec![];
        let mut i = 0;
        let sorted = rps.clone();
        while i < sorted.len() {
            let mut k = i;
            while k < sorted.len() && sorted[k].xact == sorted[i].xact {
                k += 1;
            }
            let mut g = BTreeMapAcc::default();
            for r in &sorted[i..k] {
                g.add(j, trunc_account(j, r.account, d), &r.amount);
            }
            let mut keys: Vec<(usize, Value)> = g.items.iter().map(|(a, v)| (*a, v.clone())).collect();
            keys.sort_by_key(|x| x.0);
            for (a, v) in keys {
                let mut r = sorted[i].clone();
                r.account = a;
                r.amount = v;
                r.acct_name = Some(j.accounts[a].full.clone());
                out.push(r);
            }
            i = k;
        }
        rps = out;
    }
    finish_register(ctx, rps_after(ctx, rps)?)
}

fn rps_after(ctx: &Ctx, rps: Vec<RP>) -> Out<Vec<RP>> {
    let j = ctx.j;
    let o = ctx.o;
    let mut rps = rps;
    if o.has("collapse") {
        let mut out = vec![];
        let mut i = 0;
        while i < rps.len() {
            let mut k = i;
            while k < rps.len() && rps[k].xact == rps[i].xact {
                k += 1;
            }
            if k - i == 1 {
                out.push(rps[i].clone());
            } else {
                let mut bal = Balance::new();
                for r in &rps[i..k] {
                    let _ = bal.add_balance(&amt_of(&r.amount));
                }
                let mut r = rps[i].clone();
                r.amount = Value::Balance(bal);
                r.acct_name = Some("<Total>".to_string());
                out.push(r);
            }
            i = k;
        }
        rps = out;
    }
    let _ = j;
    Ok(rps)
}

fn has_duration(p: &str) -> bool {
    match parse_period(p) {
        Ok(iv) => iv.duration.is_some(),
        Err(_) => false,
    }
}

#[derive(Default)]
struct BTreeMapAcc {
    items: Vec<(usize, Value)>,
    virts: Vec<(usize, u8)>,
}
impl BTreeMapAcc {
    fn add_v(&mut self, a: usize, v: &Value, virt: u8) {
        if !self.virts.iter().any(|x| x.0 == a) {
            self.virts.push((a, virt));
        }
        for it in self.items.iter_mut() {
            if it.0 == a {
                it.1 = it.1.add(v).unwrap_or(it.1.clone());
                return;
            }
        }
        self.items.push((a, v.clone()));
    }
    fn add(&mut self, _j: &Journal, a: usize, v: &Value) {
        for it in self.items.iter_mut() {
            if it.0 == a {
                it.1 = it.1.add(v).unwrap_or(it.1.clone());
                return;
            }
        }
        self.items.push((a, v.clone()));
    }
    fn sorted(self, j: &Journal) -> Vec<(usize, Value, String)> {
        let virts = self.virts;
        let mut v: Vec<(usize, Value, String)> = self.items.into_iter().map(|(a, v)| (a, v, j.accounts[a].full.clone())).collect();
        v.sort_by(|x, y| x.2.cmp(&y.2));
        for it in v.iter_mut() {
            match virts.iter().find(|x| x.0 == it.0).map(|x| x.1) {
                Some(1) => it.2 = format!("({})", it.2),
                Some(2) => it.2 = format!("[{}]", it.2),
                _ => {}
            }
        }
        v
    }
}

fn value_amount(ctx: &Ctx, p: &Post) -> Amount {
    // reuse report valuation for a single post
    crate::report::value_of_post_pub(ctx, p)
}

fn finish_register(ctx: &Ctx, rps: Vec<RP>) -> Out<Vec<RP>> {
    let j = ctx.j;
    let o = ctx.o;
    let mut rps = rps;
    if let Some(se) = o.get("sort") {
        let ns = parse_sort(se)?;
        let mut keyed: Vec<(Vec<(Value, bool)>, RP)> = vec![];
        for r in rps.drain(..) {
            if r.post == usize::MAX {
                keyed.push((vec![], r));
                continue;
            }
            let p = &j.posts[r.post];
            let sc = RegScope { j, p, r: &r };
            let mut ks = vec![];
            for (n, inv) in &ns {
                match expr::evaluate(n, &sc) {
                    Ok(v) => ks.push((v, *inv)),
                    Err(e) => return fail_expr(e),
                }
            }
            keyed.push((ks, r));
        }
        stable_sort_emul(&mut keyed, &|a: &(Vec<(Value, bool)>, RP), b: &(Vec<(Value, bool)>, RP)| {
            for (x, y) in a.0.iter().zip(b.0.iter()) {
                let c = x.0.compare(&y.0).unwrap_or(std::cmp::Ordering::Equal);
                if c != std::cmp::Ordering::Equal {
                    return (c == std::cmp::Ordering::Less) != x.1;
                }
            }
            false
        });
        rps = keyed.into_iter().map(|x| x.1).collect();
    }
    if (o.has("tail") || o.has("head")) && !o.has("empty") {
        rps.retain(|r| !amt_of(&r.amount).is_zero());
    }
    if let Some(t) = o.get("tail") {
        if let Ok(n) = t.trim().parse::<usize>() {
            let mut xs: Vec<usize> = vec![];
            for r in &rps {
                if !xs.contains(&r.xact) {
                    xs.push(r.xact);
                }
            }
            let skip = xs.len().saturating_sub(n);
            let keep: Vec<usize> = xs[skip..].to_vec();
            rps.retain(|r| keep.contains(&r.xact));
        }
    }
    if let Some(h) = o.get("head") {
        if let Ok(n) = h.trim().parse::<usize>() {
            let mut seen = vec![];
            let mut keep = vec![];
            for r in rps.into_iter() {
                if !seen.contains(&r.xact) {
                    seen.push(r.xact);
                }
                if seen.len() <= n {
                    keep.push(r);
                }
            }
            rps = keep;
        }
    }
    Ok(rps)
}

fn render_register_inner(ctx: &Ctx, rps: Vec<RP>, j: &Journal, o: &crate::opts::Opts) -> Out<String> {
    let w = widths(ctx);
    let fmt = date_format(ctx);
    let abbrev = opt_i32(ctx, "abbrev_len").unwrap_or(2) as usize;
    let empty = o.has("empty");
    let dc = o.has("dc");
    let mut out = String::new();
    let mut last_key: Option<(usize, Option<(Date, Date)>)> = None;
    let amount_latter = 3 + w.date + w.payee + w.account + w.amount + w.prepend;
    let total_latter = 4 + w.date + w.payee + w.account + w.amount + w.total + w.prepend;
    let prepend = o.get("prepend_format").cloned();
    for r in &rps {
        let ab = amt_of(&r.amount);
        if !empty && ab.is_zero() {
            continue;
        }
        let tb = amt_of(&r.total);
        let key = (r.xact, r.label);
        let first = last_key != Some(key);
        last_key = Some(key);
        if let Some(f) = o.get("format") {
            out.push_str(&fmt_register_row(ctx, f, r, first, &tb, &ab)?);
            continue;
        }
        let single_amt = if ab.amounts.len() == 1 { Some(ab.amounts[0].clone()) } else { None };
        if o.has("amount_data") || o.has("total_data") {
            let b = if o.has("amount_data") { &ab } else { &tb };
            let v = if b.amounts.len() == 1 {
                Value::Amount(Amount::from_ratio(b.amounts[0].num.clone(), b.amounts[0].den.clone(), b.amounts[0].prec, 0))
            } else if b.amounts.is_empty() {
                Value::Int(0)
            } else {
                Value::Balance(b.clone())
            };
            out.push_str(&format!("{} {}\n", strftime("%Y-%m-%d", r.date, 0), v.print(-1, -1, false)));
            continue;
        }
        let mut line = String::new();
        if let Some(p) = &prepend {
            line.push_str(&just(p, w.prepend, true));
        }
        let (date_s, payee_s) = if first {
            match r.label {
                Some((s, e)) => (strftime(&fmt, s, 0), format!("- {}", strftime(&fmt, e, 0))),
                None => match r.acct_name.as_ref().and_then(|a| a.split_once('\0')) {
                    Some((_, payee)) => (strftime(&fmt, r.date, 0), payee.to_string()),
                    None => (strftime(&fmt, r.date, 0), j.xacts[r.xact].payee.clone()),
                },
            }
        } else {
            (String::new(), " ".to_string())
        };
        line.push_str(&just(&date_s, w.date, false));
        line.push(' ');
        line.push_str(&just(&truncate(&payee_s, w.payee as usize, 0), w.payee, false));
        line.push(' ');
        let acct = match &r.acct_name {
            Some(a) => a.split('\0').next().unwrap_or("").to_string(),
            None => {
                let a = j.accounts[r.account].full.clone();
                match j.posts[r.post].virt {
                    1 => format!("({})", a),
                    2 => format!("[{}]", a),
                    _ => a,
                }
            }
        };
        line.push_str(&just(&truncate(&acct, w.account as usize, abbrev), w.account, false));
        line.push(' ');
        if dc {
            let (deb, cred) = match &single_amt {
                Some(a) if a.sign() < 0 => (Value::Int(0), Value::Amount(a.abs())),
                Some(a) => (Value::Amount(a.clone()), Value::Int(0)),
                None => (Value::Balance(ab.clone()), Value::Int(0)),
            };
            line.push_str(&deb.print(w.amount, amount_latter, true));
            line.push(' ');
            line.push_str(&cred.print(w.amount, amount_latter + 1 + w.amount, true));
            line.push(' ');
        } else {
            let mut s = String::new();
            ab.print(&mut s, w.amount, amount_latter, true);
            line.push_str(&s);
            line.push(' ');
        }
        let mut s = String::new();
        let tl = if dc { total_latter + 1 + w.amount } else { total_latter };
        tb.print(&mut s, w.total, tl, true);
        line.push_str(&s);
        line.push('\n');
        out.push_str(&line);
    }
    Ok(out)
}

fn render_register(ctx: &Ctx, mut rps: Vec<RP>) -> Out<String> {
    let j = ctx.j;
    let o = ctx.o;
    let mut run = Balance::new();
    for r in rps.iter_mut() {
        let _ = run.add_balance(&amt_of(&r.amount));
        r.total = Value::Balance(run.clone());
    }
    render_register_inner(ctx, rps, j, o)
}

#[allow(dead_code)]
pub fn cmd_register_old(ctx: &Ctx, query: &[String]) -> Out<String> {
    let j = ctx.j;
    let o = ctx.o;
    let mut rps = collect(ctx, query, true)?;
    if let Some(se) = o.get("sort") {
        let n = parse_expr_full(se)?;
        let mut keyed: Vec<(Value, RP)> = vec![];
        for r in rps.drain(..) {
            let p = &j.posts[r.post];
            let sc = RegScope { j, p, r: &r };
            match expr::evaluate(&n, &sc) {
                Ok(v) => keyed.push((v, r)),
                Err(e) => return fail_expr(e),
            }
        }
        keyed.sort_by(|a, b| a.0.compare(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        rps = keyed.into_iter().map(|x| x.1).collect();
    }
    if let Some(h) = o.get("head") {
        if let Ok(n) = h.trim().parse::<usize>() {
            // limit by transactions
            let mut seen = vec![];
            let mut keep = vec![];
            for r in rps.into_iter() {
                if !seen.contains(&r.xact) {
                    seen.push(r.xact);
                }
                if seen.len() <= n {
                    keep.push(r);
                }
            }
            rps = keep;
        }
    }
    // running totals
    let mut run = Balance::new();
    for r in rps.iter_mut() {
        if let Value::Amount(a) = &r.amount {
            let _ = run.add_amount(a);
        }
        r.total = Value::Balance(run.clone());
    }
    let w = widths(ctx);
    let fmt = date_format(ctx);
    let abbrev = opt_i32(ctx, "abbrev_len").unwrap_or(2) as usize;
    let empty = o.has("empty");
    let mut out = String::new();
    let mut last_xact: Option<usize> = None;
    let total_line_w = 4 + w.date + w.payee + w.account + w.amount + w.total + w.prepend;
    let amount_latter = 3 + w.date + w.payee + w.account + w.amount + w.prepend;
    let _ = amount_latter;
    for r in &rps {
        let amt = match &r.amount {
            Value::Amount(a) => a.clone(),
            _ => Amount::zero(),
        };
        if !empty && amt.is_zero() {
            continue;
        }
        let x = &j.xacts[r.xact];
        let first = last_xact != Some(r.xact);
        last_xact = Some(r.xact);
        let tb = amount_balance(&r.total);
        if let Some(f) = o.get("format") {
            // custom formats: only literals & simple specs supported
            let _ = f;
            let _ = (f, r);
            return Ok(String::new());
        }
        if o.has("amount_data") {
            let q = Amount::from_ratio(amt.num.clone(), amt.den.clone(), amt.prec, 0);
            let s = Value::Amount(q).print(-1, -1, false);
            out.push_str(&format!("{} {}\n", strftime("%Y-%m-%d", r.date, 0), s));
            continue;
        }
        if o.has("total_data") {
            let mut s = String::new();
            let q: Vec<Amount> = tb.amounts.clone();
            let v = if q.len() == 1 { Value::Amount(Amount::from_ratio(q[0].num.clone(), q[0].den.clone(), q[0].prec, 0)) } else { Value::Balance(tb.clone()) };
            s.push_str(&v.print(-1, -1, false));
            out.push_str(&format!("{} {}\n", strftime("%Y-%m-%d", r.date, 0), s));
            continue;
        }
        let prepend = match o.get("prepend_format") {
            Some(p) => p.clone(),
            None => String::new(),
        };
        let pw = w.prepend as usize;
        let mut line = String::new();
        let pre = just(&prepend, w.prepend, false);
        let _ = pw;
        line.push_str(&pre);
        if first {
            line.push_str(&just(&strftime(&fmt, r.date, 0), w.date, true));
            line.push(' ');
            let payee = truncate(&x.payee, w.payee as usize, 0);
            line.push_str(&just(&payee, w.payee, true));
        } else {
            line.push_str(&" ".repeat(w.date as usize));
            line.push(' ');
            line.push_str(&just(" ", w.payee, true));
        }
        // note: payee/date are left-aligned in ledger (justify default left)
        let line = fix_left(line, &fmt, r.date, w.date, w.payee, &x.payee, first, w.prepend, &prepend);
        let mut line = line;
        line.push(' ');
        let acct = j.accounts[r.account].full.clone();
        let acct = match r.acct_name.as_ref() {
            Some(a) => a.clone(),
            None => acct,
        };
        let acct_disp = if j.posts[r.post].virt == 1 {
            format!("({})", acct)
        } else if j.posts[r.post].virt == 2 {
            format!("[{}]", acct)
        } else {
            acct
        };
        let t = truncate(&acct_disp, w.account as usize, abbrev);
        line.push_str(&just(&t, w.account, false));
        line.push(' ');
        let mut a_s = String::new();
        let amount_val = Value::Amount(amt.clone());
        let av = amount_val.print(w.amount, total_line_w - 0, true);
        a_s.push_str(&av);
        line.push_str(&a_s);
        line.push(' ');
        let mut t_s = String::new();
        tb.print(&mut t_s, w.total, total_line_w, true);
        line.push_str(&t_s);
        line.push('\n');
        out.push_str(&line);
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn fix_left(_line: String, fmt: &str, date: Date, dw: i32, pw: i32, payee: &str, first: bool, prepw: i32, prepend: &str) -> String {
    let mut l = String::new();
    l.push_str(&just(prepend, prepw, false));
    if first {
        l.push_str(&just(&strftime(fmt, date, 0), dw, false));
        l.push(' ');
        l.push_str(&just(&truncate(payee, pw as usize, 0), pw, false));
    } else {
        l.push_str(&" ".repeat(dw as usize));
        l.push(' ');
        l.push_str(&just(" ", pw, false));
    }
    l
}

pub struct FmtScope<'a> {
    pub vars: Vec<(&'a str, Value)>,
}
impl<'a> expr::Scope for FmtScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        for (k, v) in &self.vars {
            if *k == name {
                return Some(v.clone());
            }
        }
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

fn print_val(v: &Value, min: usize, max: usize, left: bool) -> String {
    match v {
        Value::Balance(_) | Value::Amount(_) => {
            let w = if min > 0 { min as i32 } else { -1 };
            v.print(w, w, !left)
        }
        _ => {
            let mut s = v.print(-1, -1, false);
            if max > 0 {
                s = truncate(&s, max, 0);
            }
            if min > 0 {
                s = just(&s, min as i32, !left);
            }
            s
        }
    }
}

pub fn render_fmt(fmt: &str, letter: &dyn Fn(char) -> Option<Value>, sc: &dyn expr::Scope, handling: &str) -> Out<String> {
    let mut out = String::new();
    for (txt, is_spec) in format_literal(fmt) {
        if !is_spec {
            out.push_str(&txt);
            continue;
        }
        let (left, min, max, body) = parse_spec(&txt);
        if let Some(e) = body.strip_prefix('(') {
            let n = match expr::parse(e) {
                Ok(n) => n,
                Err(er) => return Err(Failure::Msg(format!("While calculating format expression:\n  {}\n{}", e, er.render() + "\n"))),
            };
            match expr::evaluate(&n, sc) {
                Ok(v) => out.push_str(&print_val(&v, min, max, left)),
                Err(er) => {
                    return Err(Failure::Msg(format!("While calculating format expression:\n  {}\n{}{}Error: {}\n", e, er.context, handling, er.msg)));
                }
            }
            continue;
        }
        let c = body.chars().next().unwrap_or(' ');
        match letter(c) {
            Some(v) => out.push_str(&print_val(&v, min, max, left)),
            None => return fail_msg(&format!("Unrecognized formatting character: {}", c)),
        }
    }
    Ok(out)
}

fn fmt_register_row(ctx: &Ctx, f: &str, r: &RP, first: bool, tb: &Balance, ab: &Balance) -> Out<String> {
    let j = ctx.j;
    let (f1, f2) = match f.split_once("%/") {
        Some((a, b)) => (a, Some(b)),
        None => (f, None),
    };
    let fmt = if first { f1 } else { f2.unwrap_or(f1) };
    let (payee, code, note, state_cleared, aux) = if r.post != usize::MAX {
        let x = &j.xacts[r.xact];
        let p = &j.posts[r.post];
        (x.payee.clone(), x.code.clone(), if p.note.is_empty() { x.note.clone() } else { p.note.clone() }, p.state.unwrap_or(x.state) == State::Cleared, x.aux)
    } else {
        (String::new(), String::new(), String::new(), false, None)
    };
    let acct = match &r.acct_name {
        Some(a) => a.split('\0').next().unwrap_or("").to_string(),
        None => j.accounts[r.account].full.clone(),
    };
    let tv = Value::Balance(tb.clone()).simplify_zero_pub();
    let av = Value::Balance(ab.clone()).simplify_zero_pub();
    let datev = Value::Date(r.date);
    let letter = |c: char| -> Option<Value> {
        Some(match c {
            'D' => datev.clone(),
            'd' => match aux {
                Some(a) => Value::Str(format!("{}={}", format_date_written(r.date), format_date_written(a))),
                None => Value::Str(format_date_written(r.date)),
            },
            'P' => Value::Str(payee.clone()),
            'A' | 'a' => Value::Str(acct.clone()),
            't' => av.clone(),
            'T' => tv.clone(),
            'N' => Value::Str(note.clone()),
            'C' => Value::Str(if code.is_empty() { String::new() } else { format!("({}) ", code) }),
            'X' | 'Y' => Value::Str(if state_cleared { "* ".to_string() } else { String::new() }),
            _ => return None,
        })
    };
    let sc = FmtScope {
        vars: vec![
            ("date", datev.clone()),
            ("payee", Value::Str(payee.clone())),
            ("account", Value::Str(acct.clone())),
            ("display_account", Value::Str(acct.clone())),
            ("amount", av.clone()),
            ("display_amount", av.clone()),
            ("total", tv.clone()),
            ("display_total", tv.clone()),
            ("code", Value::Str(code.clone())),
            ("note", Value::Str(note.clone())),
            ("cleared", Value::Bool(state_cleared)),
        ],
    };
    render_fmt(fmt, &letter, &sc, "While handling posting from streamed input:\n")
}

trait SimplifyPub {
    fn simplify_zero_pub(self) -> Value;
}
impl SimplifyPub for Value {
    fn simplify_zero_pub(self) -> Value {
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

struct RegScope<'a> {
    j: &'a Journal,
    p: &'a Post,
    r: &'a RP,
}
impl<'a> expr::Scope for RegScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "amount" => Some(self.r.amount.clone()),
            "payee" => Some(Value::Str(self.j.xacts[self.p.xact].payee.clone())),
            "account" => Some(Value::Str(self.j.accounts[self.p.account].full.clone())),
            "date" => Some(Value::Date(self.r.date)),
            "code" => Some(Value::Str(self.j.xacts[self.p.xact].code.clone())),
            "note" => Some(Value::Str(self.p.note.clone())),
            "today" => Some(Value::Date(today())),
            _ => None,
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}
