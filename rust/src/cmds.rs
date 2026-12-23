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
    if v.is_null() {
        return Ok(String::new());
    }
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
    // payees_report: post_t::payee() of every posting
    let mut v: Vec<String> = (0..ctx.j.posts.len()).map(|i| crate::scope::post_payee(ctx.j, i)).collect();
    v.extend(ctx.j.xacts.iter().filter(|x| x.posts.is_empty()).map(|x| x.payee.clone()));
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
    let mut date_w = display_width(&strftime(&fmt, today(), 0)) as i64;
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

pub fn just(s: &str, w: i32, right: bool) -> String {
    let mut o = String::new();
    justify_into(&mut o, s, w, right);
    o
}

pub use crate::cmd::balance::*;

// ---------- register ----------

fn amount_balance(v: &Value) -> Balance {
    v.to_balance().unwrap_or_default()
}

pub fn amt_of(v: &Value) -> Balance {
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
    let bflags = crate::cmd::balance::budget_flags(o);
    let mut rps = if bflags != 0 { crate::cmd::balance::budget_entries(ctx, query, bflags)? } else { collect(ctx, query, true)? };
    rps = apply_related(ctx, rps);
    if let Some(g) = o.get("group_by") {
        return register_grouped(ctx, rps, g);
    }
    DEFER_TAIL.with(|d| d.set(true));
    let rest = register_rest(ctx, rps);
    DEFER_TAIL.with(|d| d.set(false));
    render_register(ctx, rest?)
}

/// `--related` / `--related-all`: the posts of the matched transactions that were not
/// themselves matched (or all of them).
pub fn apply_related(ctx: &Ctx, rps: Vec<RP>) -> Vec<RP> {
    let j = ctx.j;
    let o = ctx.o;
    if !o.has("related") && !o.has("related_all") {
        return rps;
    }
    let matched: std::collections::HashSet<usize> = rps.iter().map(|r| r.post).collect();
    let xacts: std::collections::HashSet<usize> = rps.iter().map(|r| r.xact).collect();
    let mut out = vec![];
    for pid in 0..j.posts.len() {
        let p = &j.posts[pid];
        if xacts.contains(&p.xact) && (o.has("related_all") || !matched.contains(&pid)) {
            let a = value_amount(ctx, p);
            out.push(RP { post: pid, xact: p.xact, account: p.account, date: post_date(j, o, p), amount: Value::Amount(a), total: Value::Void, label: None, acct_name: None });
        }
    }
    out
}

pub fn revalue_rows(ctx: &Ctx, rps: Vec<RP>) -> Vec<RP> {
    let j = ctx.j;
    // price-change dates of the commodities in the (valued) running total: the prices of those
    // commodities and the prices quoted in them (output_intermediate_prices, map_prices)
    let n = with_pool(|p| p.comms.len());
    let dates_for = |set: &[CommId]| -> Vec<Date> {
        let mut v: Vec<Date> = vec![];
        for id in 1..n {
            if comm_base(id) != id {
                continue;
            }
            for (d, a) in get_prices(id) {
                if set.contains(&id) || set.contains(&comm_base(a.comm)) {
                    v.push(d.date);
                }
            }
        }
        v.sort();
        v.dedup();
        v
    };
    // -X COMM: value into COMM instead of the primary commodity
    let target = ctx.o.get("exchange").filter(|s| !s.is_empty()).map(|s| find_or_create_comm(s.split('=').next().unwrap()));
    let gain = ctx.o.has("gain");
    let mut costs = Balance::new();
    TRUE_TOTALS.with(|m| m.borrow_mut().clear());
    let val = |b: &Balance, at: Date, costs: &Balance| -> Balance {
        let mut r = Balance::new();
        for a in &b.amounts {
            let _ = r.add_amount(&market_value(a, target, Some(at)));
        }
        if gain {
            let _ = r.sub_balance(costs);
        }
        r
    };
    let mut out = vec![];
    let mut holdings = Balance::new();
    let mut last_val = Balance::new();
    // commodities that ever entered the valued running total (a balance keeps zero entries)
    let mut seen: Vec<CommId> = vec![];
    let mut prev: Option<Date> = None;
    let mut counter = 0usize;
    for r in rps {
        // a subtotal row of an interval report (-M): raw holdings valued at the period's last day
        let grouped = r.post >= j.posts.len() && r.label.is_some();
        let vdate = if grouped { r.label.unwrap().1 } else { r.date };
        let raws: Vec<Amount> = if grouped {
            amt_of(&r.amount).amounts.clone()
        } else {
            let p = &j.posts[r.post];
            let raw0 = p.amount.clone().unwrap_or_else(Amount::zero);
            let fixated = raw0.annotation().map_or(false, |an| an.price.is_some() && an.flags & A_PRICE_FIXATED != 0);
            vec![if fixated { raw0 } else { raw0.strip_annotations() }]
        };
        let raw = raws.get(0).cloned().unwrap_or_else(Amount::zero);
        if let Some(pd) = prev {
            let pdates = dates_for(&seen);
            for &pt in pdates.iter().filter(|&&x| x > pd && x <= vdate) {
                let now = val(&holdings, pt, &costs);
                let mut diff = now.clone();
                let _ = diff.sub_balance(&last_val);
                if !diff.is_zero() {
                    counter += 1;
                    TRUE_TOTALS.with(|m| m.borrow_mut().insert(usize::MAX - 10 - counter, now.clone()));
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
                for a in &holdings.amounts {
                    seen.push(comm_base(market_value(a, target, Some(pt)).comm));
                }
                last_val = now;
            }
        }
        let v = market_value(&raw, target, Some(vdate));
        let mut r2 = r.clone();
        let mut vb = Balance::new();
        if grouped {
            for a in &raws {
                let _ = vb.add_amount(&market_value(a, target, Some(vdate)));
            }
            r2.amount = Value::Balance(vb.clone());
        } else {
            let _ = vb.add_amount(&v);
        }
        if grouped {
        } else if gain {
            let p = &j.posts[r.post];
            let c = p.cost.clone().unwrap_or_else(|| raw.clone());
            let _ = vb.add_amount(&c.neg());
            let _ = costs.add_amount(&c);
            r2.amount = Value::Balance(vb.clone());
        } else {
            r2.amount = Value::Amount(v.clone());
        }
        out.push(r2);
        for a in &raws {
            let _ = holdings.add_amount(a);
        }
        {
            let t = val(&holdings, vdate, &costs);
            let key = if grouped { group_key(&r) } else { r.post };
            TRUE_TOTALS.with(|m| m.borrow_mut().insert(key, t.clone()));
            last_val = t;
        }
        for a in &vb.amounts {
            seen.push(comm_base(a.comm));
        }
        prev = Some(vdate);
    }
    // flush(): revalue up to the report's terminus (--end, the period's end, or today)
    let mut terminus = today();
    if let Some(e) = ctx.o.get("end") {
        if let Some(d) = parse_period(e).ok().and_then(|iv| iv.begin()) {
            terminus = d;
        }
    }
    if let Some(pd) = prev {
        if pd <= terminus {
            let pdates = dates_for(&seen);
            let mut pts: Vec<Date> = pdates.iter().copied().filter(|&x| x > pd && x <= terminus).collect();
            if pts.last() != Some(&terminus) && terminus > pd {
                pts.push(terminus);
            }
            for pt in pts {
                let now = val(&holdings, pt, &costs);
                let mut diff = now.clone();
                let _ = diff.sub_balance(&last_val);
                if !diff.is_zero() {
                    counter += 1;
                    TRUE_TOTALS.with(|m| m.borrow_mut().insert(usize::MAX - 10 - counter, now.clone()));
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
    }
    out
}

pub fn register_rest(ctx: &Ctx, mut rps: Vec<RP>) -> Out<Vec<RP>> {
    let j = ctx.j;
    let o = ctx.o;
    if (o.has("market") || o.has("exchange") || o.has("gain")) && !o.get("period").map_or(false, |p| has_duration(p)) && !o.has("subtotal") {
        rps = revalue_rows(ctx, rps);
    }
    if o.has("dow") || o.has("by_payee") {
        // by_payee_posts / day_of_week_posts: one subtotal group per payee (sorted by name) or weekday
        let dow = o.has("dow");
        let mut keys: Vec<(String, Vec<usize>)> = vec![];
        for (i, r) in rps.iter().enumerate() {
            let k = if dow {
                let d = r.date.dow();
                format!("{}", d)
            } else if r.post < j.posts.len() {
                crate::scope::post_payee(j, r.post)
            } else {
                j.xacts[r.xact].payee.clone()
            };
            match keys.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1.push(i),
                None => keys.push((k, vec![i])),
            }
        }
        if dow {
            keys.sort_by_key(|g| g.0.parse::<u32>().unwrap_or(0));
        } else {
            keys.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        }
        let mut out = vec![];
        for (gi, (k, idxs)) in keys.into_iter().enumerate() {
            let start = idxs.iter().map(|&i| rps[i].date).min().unwrap();
            let label = if dow { format!("{}s", strftime("%A", Date::new(2024, 1, 7).add_days(k.parse::<i32>().unwrap_or(0)), 0)) } else { k };
            let mut g = BTreeMapAcc::default();
            for &i in &idxs {
                let r = &rps[i];
                let virt = if r.post != usize::MAX { j.posts[r.post].virt } else { 0 };
                g.add_v(r.account, &r.amount, virt);
            }
            for (acct, amt, name) in g.sorted(j) {
                out.push(RP { post: usize::MAX, xact: usize::MAX - 2 - gi, account: acct, date: start, amount: amt, total: Value::Void, label: None, acct_name: Some(format!("{}\0{}", name, label)) });
            }
        }
        return finish_register(ctx, out);
    }
    let has_dur = ctx.o.get("period").map_or(false, |p| has_duration(p));
    if has_dur || o.has("subtotal") {
        // interval grouping
        rps.sort_by(|a, b| a.date.cmp(&b.date));
        let valuing = has_dur && (o.has("market") || o.has("exchange")) && !o.has("gain");
        if valuing {
            // the subtotals hold raw amounts; they are valued at the period's last day below
            for r in rps.iter_mut() {
                if r.post < j.posts.len() {
                    let raw0 = j.posts[r.post].amount.clone().unwrap_or_else(Amount::zero);
                    let fixated = raw0.annotation().map_or(false, |an| an.price.is_some() && an.flags & A_PRICE_FIXATED != 0);
                    r.amount = Value::Amount(if fixated { raw0 } else { raw0.strip_annotations() });
                }
            }
        }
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
            for (acct, amt, name) in g.sorted_by(j, depth.is_some()) {
                out.push(RP { post: usize::MAX, xact: usize::MAX - 1, account: acct, date: key.0, amount: amt, total: Value::Void, label: Some(key), acct_name: Some(name) });
            }
        }
        let out = if valuing { revalue_rows(ctx, out) } else { out };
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
                // collapse_posts makes a new xact with the xact's payee (the posting's Payee tag is gone)
                r.acct_name = Some(format!("{}\0{}", j.accounts[a].full, j.xacts[r.xact].payee));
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
                r.acct_name = Some(format!("<Total>\0{}", j.xacts[r.xact].payee));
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
        self.sorted_by(j, false)
    }
    /// `by_index`: collapse_posts keeps its totals in a map keyed by the account pointer, i.e. in creation order
    fn sorted_by(self, j: &Journal, by_index: bool) -> Vec<(usize, Value, String)> {
        let virts = self.virts;
        let mut v: Vec<(usize, Value, String)> = self.items.into_iter().map(|(a, v)| (a, v, j.accounts[a].full.clone())).collect();
        if by_index {
            v.sort_by(|x, y| x.0.cmp(&y.0));
        } else {
            v.sort_by(|x, y| x.2.cmp(&y.2));
        }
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

pub fn finish_register(ctx: &Ctx, rps: Vec<RP>) -> Out<Vec<RP>> {
    let o = ctx.o;
    let mut rps = rps;
    if let Some(se) = o.get("sort_xacts").filter(|s| !s.is_empty()) {
        // --sort-xacts EXPR: sort the postings within each transaction
        let mut out: Vec<RP> = vec![];
        let mut group: Vec<RP> = vec![];
        for r in rps.drain(..) {
            if group.last().map_or(false, |g| g.xact != r.xact) {
                out.extend(sort_rps(ctx, std::mem::take(&mut group), se)?);
            }
            group.push(r);
        }
        out.extend(sort_rps(ctx, group, se)?);
        rps = out;
    }
    if let Some(se) = o.get("sort") {
        rps = sort_rps(ctx, rps, se)?;
    }
    if DEFER_TAIL.with(|d| d.get()) {
        // register: --head/--tail/--display/--only apply after the running totals
        return Ok(rps);
    }
    finish_register_tail(ctx, rps)
}

thread_local! {
    static DEFER_TAIL: std::cell::Cell<bool> = std::cell::Cell::new(false);
    /// post id -> the whole holdings valued at that post's date (the value of `total` under -V/-X)
    static TRUE_TOTALS: std::cell::RefCell<std::collections::HashMap<usize, Balance>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// `--display` / `--only`: hide the postings that do not match, keeping their totals.
/// Rows made by interval grouping (no real posting) are kept.
fn display_filter(ctx: &Ctx, rps: Vec<RP>) -> Out<Vec<RP>> {
    let mut rps = rps;
    for key in ["display", "only"] {
        if let Some(e) = ctx.o.get(key) {
            let n = parse_expr_full(e)?;
            let mut keep = Vec::with_capacity(rps.len());
            for r in rps.into_iter() {
                if r.post == usize::MAX {
                    keep.push(r);
                    continue;
                }
                let p = &ctx.j.posts[r.post];
                let sc = RegScope { j: ctx.j, p, r: &r };
                match expr::evaluate(&n, &sc) {
                    Ok(v) => {
                        if v.to_bool().unwrap_or(false) {
                            keep.push(r);
                        }
                    }
                    Err(e) => return fail_expr(e),
                }
            }
            rps = keep;
        }
    }
    Ok(rps)
}

fn sort_rps(ctx: &Ctx, rps: Vec<RP>, se: &str) -> Out<Vec<RP>> {
    let j = ctx.j;
    let o = ctx.o;
    {
        let mut rps = rps;
        let ns = parse_sort(se)?;
        let mut keyed: Vec<(Vec<(Value, bool)>, RP)> = vec![];
        for r in rps.drain(..) {
            if r.post == usize::MAX {
                keyed.push((vec![], r));
                continue;
            }
            let p = &j.posts[r.post];
            // sort keys see the lot annotations even when the display strips them
            let mut rr = r.clone();
            if let Value::Amount(shown) = &r.amount {
                let (kp, kd, kt) = crate::report::lot_keep(o);
                let raw = crate::report::value_of_post_with(ctx, p, Some((true, true, true)));
                if raw.strip_with(kp, kd, kt) == *shown {
                    rr.amount = Value::Amount(raw);
                }
            }
            let sc = RegScope { j, p, r: &rr };
            let mut ks = vec![];
            for (n, inv) in &ns {
                match expr::evaluate(n, &sc) {
                    Ok(v) => ks.push((v.simplify(), *inv)),
                    Err(e) => return fail_expr(e),
                }
            }
            keyed.push((ks, r));
        }
        stable_sort_emul(&mut keyed, &|a: &(Vec<(Value, bool)>, RP), b: &(Vec<(Value, bool)>, RP)| {
            crate::report::sort_keys_lt(&a.0, &b.0)
        });
        Ok(keyed.into_iter().map(|x| x.1).collect())
    }
}

fn finish_register_tail(ctx: &Ctx, rps: Vec<RP>) -> Out<Vec<RP>> {
    let o = ctx.o;
    let mut rps = rps;
    if (o.has("tail") || o.has("head")) && !o.has("empty") {
        rps.retain(|r| !amt_of(&r.amount).is_zero());
    }
    let head: i64 = o.get("head").and_then(|h| h.trim().parse().ok()).unwrap_or(0);
    let tail: i64 = o.get("tail").and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    if head != 0 || tail != 0 {
        // truncate_xacts::flush: a group is a run of postings of the same xact
        let mut idx: Vec<i64> = Vec::with_capacity(rps.len());
        let mut i: i64 = 0;
        for (k, r) in rps.iter().enumerate() {
            if k > 0 && rps[k - 1].xact != r.xact {
                i += 1;
            }
            idx.push(i);
        }
        let l: i64 = if rps.is_empty() { 0 } else { i + 1 };
        let mut n = 0;
        rps.retain(|_| {
            let i = idx[n];
            n += 1;
            let mut print = false;
            if (head > 0 && i < head) || (head < 0 && i >= -head) {
                print = true;
            }
            if !print && ((tail > 0 && l - i <= tail) || (tail < 0 && l - i > -tail)) {
                print = true;
            }
            print
        });
    }
    Ok(rps)
}

fn render_register_inner(ctx: &Ctx, rps: Vec<RP>, j: &Journal, o: &crate::opts::Opts) -> Out<String> {
    crate::balance::set_print_empty(o.has("empty"));
    let r = render_register_inner2(ctx, rps, j, o);
    crate::balance::set_print_empty(false);
    r
}

fn render_register_inner2(ctx: &Ctx, rps: Vec<RP>, j: &Journal, o: &crate::opts::Opts) -> Out<String> {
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
    // -j/-J: the running total keeps the type of a value_t (amount until a second commodity comes)
    let mut qt: (Balance, bool) = (Balance::new(), false);
    for r in &rps {
        let ab = amt_of(&r.amount);
        for a in &ab.amounts {
            if !qt.1 && !qt.0.amounts.is_empty() && qt.0.amounts[0].comm != a.comm && !a.is_realzero() {
                qt.0.amounts.retain(|x| !x.is_realzero());
                qt.1 = true;
            }
            let _ = qt.0.add_amount(a);
        }
        if !empty && ab.is_zero() {
            continue;
        }
        let tb = amt_of(&r.total);
        let key = (r.xact, r.label);
        // --pivot makes a temporary transaction for every posting
        let first = last_key != Some(key) || o.has("pivot");
        last_key = Some(key);
        if let Some(f) = o.get("format") {
            out.push_str(&fmt_register_row(ctx, f, r, first, &tb, &ab)?);
            continue;
        }
        let single_amt = if ab.amounts.len() == 1 { Some(ab.amounts[0].clone()) } else { None };
        if o.has("amount_data") || o.has("total_data") {
            let b = if o.has("amount_data") { &ab } else { &tb };
            let nz: Vec<&Amount> = if o.has("amount_data") {
                b.amounts.iter().filter(|a| !a.is_realzero()).collect()
            } else if qt.0.amounts.len() == 1 {
                b.amounts.iter().filter(|a| !a.is_realzero()).collect()
            } else {
                vec![]
            };
            let v = if nz.len() == 1 {
                Value::Amount(Amount::from_ratio(nz[0].num.clone(), nz[0].den.clone(), nz[0].prec, 0))
            } else {
                // fn_quantity: a balance of several commodities has no quantity
                Value::Int(0)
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
                    None => (strftime(&fmt, r.date, 0), if r.post < j.posts.len() { crate::scope::post_payee(j, r.post) } else { j.xacts[r.xact].payee.clone() }),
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
    let average = o.has("average");
    let mut count = 0i64;
    for r in rps.iter_mut() {
        let _ = run.add_balance(&amt_of(&r.amount));
        count += 1;
        if average {
            // display_total = count>0 ? display_total/count : 0
            let mut avg = Balance::new();
            for a in &run.amounts {
                if let Ok(q) = a.div(&Amount::from_i64(count)) {
                    let _ = avg.add_amount(&q);
                }
            }
            r.total = Value::Balance(avg);
        } else if let Some(t) = TRUE_TOTALS.with(|m| m.borrow().get(&if r.post == usize::MAX && r.label.is_some() { group_key(r) } else if r.post == usize::MAX { r.xact } else { r.post }).cloned()) {
            r.total = Value::Balance(t);
        } else {
            r.total = Value::Balance(run.clone());
        }
    }
    let rps = if rounding_enabled(o) { add_rounding(j, rps) } else { rps };
    let rps = display_filter(ctx, rps)?;
    let rps = finish_register_tail(ctx, rps)?;
    let mut rps = rps;
    if let Some(te) = o.get("total") {
        // -T/--total EXPR: the running-total column is the expression (total = the running total)
        let node = parse_expr_full(te)?;
        for r in rps.iter_mut() {
            if r.post >= j.posts.len() {
                continue;
            }
            let p = &j.posts[r.post];
            let sc = TotScope { inner: RegScope { j, p, r }, total: r.total.clone() };
            match expr::evaluate(&node, &sc) {
                Ok(v) => r.total = v,
                Err(e) => return Err(Failure::Msg(format!("{}{}Error: {}\n", e.context, post_source_context(j, r.post), e.msg))),
            }
        }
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
    /// the post this row shows: names not in `vars` are looked up in it (tag, index, cost, ...)
    pub post: Option<(&'a Journal, usize)>,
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
            _ => {
                let (j, i) = self.post?;
                crate::functions::with_current_opts(|o| crate::scope::PostScope2 { j, o, post: i }.lookup(name))
            }
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if let Some((j, i)) = self.post {
            return crate::functions::with_current_opts(|o| crate::scope::PostScope2 { j, o, post: i }.call(name, args));
        }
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
            // a format element writes a boolean as a word (`eval` shows 1 / 0)
            let mut s = match v {
                Value::Bool(b) => (if *b { "true" } else { "false" }).to_string(),
                _ => v.print(-1, -1, false),
            };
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
        (crate::scope::post_payee(j, r.post), x.code.clone(), if p.note.is_empty() { x.note.clone() } else { p.note.clone() }, p.state.unwrap_or(x.state) == State::Cleared, x.aux)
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
                Some(a) => Value::Str(format!("{}={}", strftime(&date_format(ctx), r.date, 0), strftime(&date_format(ctx), a, 0))),
                None => Value::Str(strftime(&date_format(ctx), r.date, 0)),
            },
            'P' => Value::Str(payee.clone()),
            'A' | 'a' => Value::Str(acct.clone()),
            't' => av.clone(),
            'T' => tv.clone(),
            'N' => Value::Str(note.clone()),
            'C' => Value::Str(if code.is_empty() { String::new() } else { format!("({}) ", code) }),
            'X' | 'Y' => Value::Str(if state_cleared { "* ".to_string() } else { String::new() }),
            'S' | 'b' | 'e' => {
                let pos = if r.post != usize::MAX { j.posts[r.post].ext.pos.as_ref() } else { None };
                match (c, pos) {
                    ('S', Some(p)) => Value::Str(p.path.clone()),
                    ('b', Some(p)) => Value::Int(p.line as i64),
                    ('e', Some(p)) => Value::Int(p.end_line as i64),
                    ('S', None) => Value::Str(String::new()),
                    _ => Value::Int(0),
                }
            }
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
        post: if r.post != usize::MAX { Some((j, r.post)) } else { None },
    };
    render_fmt(fmt, &letter, &sc, "While handling posting from streamed input:\n")
}

pub trait SimplifyPub {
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
struct TotScope<'a> {
    inner: RegScope<'a>,
    total: Value,
}
impl<'a> expr::Scope for TotScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "total" | "display_total" | "total_expr" => Some(self.total.clone()),
            _ => self.inner.lookup(name),
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        self.inner.call(name, args)
    }
}
impl<'a> expr::Scope for RegScope<'a> {
    fn lookup(&self, name: &str) -> Option<Value> {
        match name {
            "amount" => Some(self.r.amount.clone()),
            "payee" => Some(Value::Str(crate::scope::post_payee_of(self.j, self.p))),
            "account" => Some(Value::Str(self.j.accounts[self.p.account].full.clone())),
            "date" => Some(Value::Date(self.r.date)),
            "code" => Some(Value::Str(self.j.xacts[self.p.xact].code.clone())),
            "note" => Some(Value::Str(self.p.note.clone())),
            "today" => Some(Value::Date(today())),
            // before the running total is computed a post's total is its own amount
            "total" | "display_amount" | "display_total" | "total_expr" | "amount_expr" => Some(self.r.amount.clone()),
            _ => {
                let ps = PostScope { j: self.j, p: self.p, date: self.r.date, depth: None };
                ps.lookup(name)
            }
        }
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        generic_call(name, args)
    }
}

/// display_filter_posts' `show_rounding`: only while the display expressions are the plain
/// running total (or under a revaluing option) is the total tracked for rounding gaps.
fn rounding_enabled(o: &crate::opts::Opts) -> bool {
    if o.has("no_rounding") {
        return false;
    }
    if o.has("revalued") {
        return true;
    }
    !["average", "deviation", "total", "display_total", "display_amount", "amount", "price", "basis", "by_payee", "dow", "percent", "gain"].iter().any(|k| o.has(k))
}

/// TRUE_TOTALS key of a subtotal row: unique per (period end, account)
fn group_key(r: &RP) -> usize {
    let e = r.label.map(|l| l.1).unwrap_or(r.date);
    let d: usize = strftime("%Y%m%d", e, 0).parse().unwrap_or(0);
    (1usize << 62) + d * 1_000_000 + r.account
}

fn display_rounded(b: &Balance) -> Balance {
    let mut r = Balance::new();
    for a in &b.amounts {
        let mut x = a.clone();
        let d = x.display_precision();
        x.roundto(d as i32);
        x.keep = false;
        let _ = r.add_amount(&x);
    }
    r
}

/// display_filter_posts::output_rounding: when the displayed (rounded) total drifts from the
/// previous total, a synthetic `<Adjustment>` posting carries the difference.
fn add_rounding(j: &Journal, rps: Vec<RP>) -> Vec<RP> {
    let mut out = Vec::with_capacity(rps.len());
    let mut last: Option<Balance> = None;
    for r in rps {
        let new_total = amt_of(&r.total);
        let revalued = r.post >= j.posts.len() && r.acct_name.as_deref().map_or(false, |n| n.starts_with("<Revalued>"));
        if revalued {
            last = Some(new_total);
            out.push(r);
            continue;
        }
        if (r.post >= j.posts.len() && r.label.is_none()) || !matches!(r.amount, Value::Amount(_) | Value::Balance(_)) {
            out.push(r);
            continue;
        }
        let repriced = amt_of(&r.amount);
        if !repriced.is_zero() {
            if let Some(l) = &last {
                let mut precise = display_rounded(&new_total);
                let _ = precise.sub_balance(&display_rounded(&repriced));
                let mut diff = precise.clone();
                let _ = diff.sub_balance(l);
                if !diff.is_zero() {
                    out.push(RP {
                        post: usize::MAX,
                        xact: r.xact,
                        account: 0,
                        date: r.date,
                        amount: Value::Balance(diff),
                        total: Value::Balance(precise),
                        label: r.label,
                        acct_name: if r.post < j.posts.len() { Some(format!("<Adjustment>\0{}", crate::scope::post_payee(j, r.post))) } else { Some("<Adjustment>".to_string()) },
                    });
                }
            }
            last = Some(new_total);
        }
        out.push(r);
    }
    out
}

/// "While handling posting from FILE, line N:\n> source line\n" (error context of a posting)
pub fn post_source_context(j: &Journal, pid: usize) -> String {
    match &j.posts[pid].ext.pos {
        Some(pos) => {
            let text = std::fs::read_to_string(&pos.path)
                .ok()
                .and_then(|s| s.lines().nth(pos.line.saturating_sub(1)).map(|l| l.to_string()))
                .unwrap_or_default();
            format!("While handling posting from \"{}\", line {}:\n> {}\n", pos.path, pos.line, text)
        }
        None => String::new(),
    }
}

/// `--group-by EXPR` (post_splitter): the posts are bucketed by the value of the expression,
/// buckets in value order; every bucket goes through the rest of the chain on its own.
pub fn split_groups(ctx: &Ctx, rps: Vec<RP>, expr_text: &str) -> Out<Vec<(Value, Vec<RP>)>> {
    let j = ctx.j;
    let node = parse_expr_full(expr_text)?;
    let mut groups: Vec<(Value, Vec<RP>)> = vec![];
    for r in rps {
        if r.post >= j.posts.len() {
            continue;
        }
        let key = {
            let sc = crate::report::PostScope { j, p: &j.posts[r.post], date: r.date, depth: None };
            match expr::evaluate(&node, &sc) {
                Ok(v) => v,
                Err(e) => return Err(Failure::Msg(format!("{}{}Error: {}\n", e.context, post_source_context(j, r.post), e.msg))),
            }
        };
        if key.is_null() {
            continue;
        }
        let mut at = groups.len();
        let mut found = false;
        for (idx, (k, _)) in groups.iter().enumerate() {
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
            groups.insert(at, (key, vec![r]));
        }
    }
    Ok(groups)
}

fn register_grouped(ctx: &Ctx, rps: Vec<RP>, expr_text: &str) -> Out<String> {
    let groups = split_groups(ctx, rps, expr_text)?;
    let mut out = String::new();
    let mut first_title = true;
    for (key, grp) in groups {
        DEFER_TAIL.with(|d| d.set(true));
        let rest = register_rest(ctx, grp);
        DEFER_TAIL.with(|d| d.set(false));
        let text = render_register(ctx, rest?)?;
        if text.is_empty() {
            continue;
        }
        crate::cmd::select::print_title(ctx.o, &mut out, &mut first_title, &key.print(-1, -1, false));
        out.push_str(&text);
    }
    Ok(out)
}
