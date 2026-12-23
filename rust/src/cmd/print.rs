// `print` (print.cc: print_xacts)
use crate::amount::*;
use crate::cmds::{amt_of, finish_register, just};
use crate::err::*;
use crate::journal::*;
use crate::report::{collect, Ctx};
use crate::times::*;

fn fmt_date(ctx: &Ctx, d: Date) -> String {
    match ctx.o.get("date_format") {
        Some(f) => strftime(f, d, 0),
        None => format_date_written(d),
    }
}

/// rewrite_note_dates: bracketed dates in a note are rewritten from the item's own dates.
fn rewrite_note_dates(ctx: &Ctx, note: &str, date: Option<Date>, aux: Option<Date>) -> String {
    let b = match note.find('[') {
        Some(b) => b,
        None => return note.to_string(),
    };
    let nb = note.as_bytes();
    if b + 1 >= nb.len() || (!nb[b + 1].is_ascii_digit() && nb[b + 1] != b'=') {
        return note.to_string();
    }
    let e = match note[b..].find(']') {
        Some(e) => b + e,
        None => return note.to_string(),
    };
    let mut result = note[..b].to_string();
    result.push('[');
    let content = &note[b + 1..e];
    let eq = content.find('=');
    if content.starts_with('=') {
        result.push('=');
        match aux {
            Some(a) => result.push_str(&fmt_date(ctx, a)),
            None => result.push_str(&content[1..]),
        }
    } else if let Some(eq) = eq {
        match date {
            Some(d) => result.push_str(&fmt_date(ctx, d)),
            None => result.push_str(&content[..eq]),
        }
        result.push('=');
        match aux {
            Some(a) => result.push_str(&fmt_date(ctx, a)),
            None => result.push_str(&content[eq + 1..]),
        }
    } else {
        match date {
            Some(d) => result.push_str(&fmt_date(ctx, d)),
            None => result.push_str(content),
        }
    }
    result.push(']');
    result.push_str(&note[e + 1..]);
    result
}

fn post_has_simple_amount(p: &Post) -> bool {
    if p.ext.calculated {
        return false;
    }
    if p.amount.is_none() {
        return false;
    }
    if p.ext.amount_expr.is_some() {
        return false;
    }
    if asg(p).is_some() {
        return false;
    }
    if p.cost.is_some() && !p.cost_calculated {
        return false;
    }
    true
}

fn asg(p: &Post) -> Option<&Amount> {
    p.ext.assigned.as_ref().or(p.ext.assertion.as_ref())
}

fn must_balance(p: &Post) -> bool {
    p.virt != 1
}

fn print_note(out: &mut String, note: &str, on_next_line: bool, columns: usize, prior: usize) {
    let len = note.chars().count();
    if on_next_line || (columns > 0 && (columns <= prior + 3 || len > columns - (prior + 3))) {
        out.push_str("\n    ;");
    } else {
        out.push_str("  ;");
    }
    let mut need_sep = false;
    for c in note.chars() {
        if c == '\n' {
            need_sep = true;
        } else {
            if need_sep {
                out.push_str("\n    ;");
                need_sep = false;
            }
            out.push(c);
        }
    }
}

fn account_name(j: &Journal, x: &Xact, p: &Post) -> String {
    let mut s = String::new();
    if x.state == State::Uncleared {
        match p.state.unwrap_or(State::Uncleared) {
            State::Cleared => s.push_str("* "),
            State::Pending => s.push_str("! "),
            _ => {}
        }
    }
    let (l, r) = if p.virt == 0 {
        ("", "")
    } else if p.virt == 2 {
        ("[", "]")
    } else {
        ("(", ")")
    };
    s.push_str(l);
    s.push_str(&j.accounts[p.account].full);
    s.push_str(r);
    s
}

fn opt_usize(ctx: &Ctx, n: &str, default: usize) -> Out<usize> {
    match ctx.o.get(n) {
        Some(v) => match v.trim().parse::<usize>() {
            Ok(n) => Ok(n),
            Err(_) => fail_msg("Could not parse number"),
        },
        None => Ok(default),
    }
}

fn print_xact(ctx: &Ctx, xi: usize, out: &mut String) -> Out<()> {
    print_xact_with(ctx, xi, out, false)
}

/// print_xact; `force_generated` is the `--generated` option switched on by the command (equity).
pub fn print_xact_with(ctx: &Ctx, xi: usize, out: &mut String, force_generated: bool) -> Out<()> {
    let j = ctx.j;
    let o = ctx.o;
    let x = &j.xacts[xi];
    let aux_mode = o.has("aux_date");
    let mut leader = String::new();
    let d = if aux_mode { x.aux.unwrap_or(x.date) } else { x.date };
    leader.push_str(&fmt_date(ctx, d));
    if !aux_mode {
        if let Some(a) = x.aux {
            leader.push('=');
            leader.push_str(&fmt_date(ctx, a));
        }
    }
    leader.push(' ');
    match x.state {
        State::Cleared => leader.push_str("* "),
        State::Pending => leader.push_str("! "),
        _ => {}
    }
    if !x.code.is_empty() || x.ext.code_present {
        leader.push('(');
        leader.push_str(&x.code);
        leader.push_str(") ");
    }
    leader.push_str(&x.payee);
    out.push_str(&leader);
    let columns = opt_usize(ctx, "columns", 80)?;
    if !x.note.is_empty() {
        let n = rewrite_note_dates(ctx, &x.note, Some(x.date), x.aux);
        print_note(out, &n, x.ext.note_on_next_line, columns, leader.chars().count());
    }
    out.push('\n');

    // tags that did not come from a note (`apply tag`)
    if !x.ext.plain_tags.is_empty() {
        let mut ts: Vec<&(String, String)> = x.tags.iter().filter(|t| x.ext.plain_tags.contains(&t.0)).collect();
        ts.sort_by_key(|t| t.0.to_lowercase());
        ts.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
        for t in ts {
            if t.1.is_empty() {
                out.push_str(&format!("    ; :{}:\n", t.0));
            } else {
                out.push_str(&format!("    ; {}: {}\n", t.0, t.1));
            }
        }
    }

    if o.has("pivot") {
        // transfer_details: the temporary transaction of a pivoted posting owns no postings
        return Ok(());
    }
    let count = x.posts.len();
    let mut account_width = opt_usize(ctx, "account_width", 36)?;
    for &pid in &x.posts {
        let n = account_name(j, x, &j.posts[pid]).chars().count();
        if account_width < n {
            account_width = n;
        }
    }
    let amount_width = opt_usize(ctx, "amount_width", 12)?;
    let generated_opt = o.has("generated") || force_generated;
    let first = x.posts.first().map(|&p| &j.posts[p]);
    for (i, &pid) in x.posts.iter().enumerate() {
        let index = i + 1;
        let p = &j.posts[pid];
        if !generated_opt && p.generated {
            continue;
        }
        out.push_str("    ");
        let name = account_name(j, x, p);
        let nlen = name.chars().count();
        let is_assign = p.ext.calculated && asg(p).is_some();
        if !p.ext.calculated || is_assign || generated_opt {
            out.push_str(&name);
            let slip = account_width - nlen;
            let zero = Amount::zero();
            let pamt = p.amount.as_ref().unwrap_or(&zero);
            let mut amt = String::new();
            if is_assign {
                let s = format!(" = {}", asg(p).unwrap().print_flags(false));
                let l = s.chars().count();
                if l < amount_width {
                    amt = " ".repeat(amount_width - l) + &s;
                } else {
                    amt = s;
                }
            } else if let Some(e) = &p.ext.amount_expr {
                amt = just(e, amount_width as i32, true);
            } else if count == 2
                && index == 2
                && post_has_simple_amount(p)
                && first.map_or(false, post_has_simple_amount)
                && must_balance(p)
                && first.map_or(false, must_balance)
                && first.and_then(|f| f.amount.as_ref()).map(|a| a.comm) == Some(pamt.comm)
            {
                // second amount of a plain two-post transaction is left out
            } else {
                let suppress = !generated_opt && !p.ext.amount_user_annotated;
                let s = if generated_opt {
                    // computed lot annotations (cost -> {price} [date]) are shown
                    let mut o2 = o.clone();
                    for k in ["market", "exchange", "historical", "invert", "basis"] {
                        o2.map.remove(k);
                    }
                    let vctx = Ctx { j, o: &o2 };
                    crate::report::value_of_post_with(&vctx, p, Some((true, true, true))).print_flags(false)
                } else {
                    pamt.print_flags(suppress)
                };
                amt = just(&s, amount_width as i32, true);
            }
            let trimmed = amt.trim_start_matches(' ');
            let amt_slip = amt.chars().count() - trimmed.chars().count();
            let mut trailer = String::new();
            if slip + amt_slip < 2 {
                trailer.push_str(&" ".repeat(2 - (slip + amt_slip)));
            }
            trailer.push_str(&amt);
            if let Some(gc) = &p.ext.given_cost {
                if !p.ext.calculated && !p.cost_calculated {
                    let mut op = if p.ext.cost_in_full { "@@".to_string() } else { "@".to_string() };
                    if p.ext.cost_virtual {
                        op = format!("({})", op);
                    }
                    if p.ext.cost_fixated {
                        op.push('=');
                    }
                    if p.ext.cost_in_full {
                        trailer.push_str(&format!(" {} {}", op, gc.abs()));
                    } else {
                        match gc.div(pamt) {
                            Ok(u) => trailer.push_str(&format!(" {} {}", op, u.abs())),
                            Err(m) => return fail_msg(&m),
                        }
                    }
                }
            }
            if let Some(a) = asg(p) {
                if !is_assign {
                    trailer.push_str(&format!(" = {}", a));
                }
            }
            if !trailer.is_empty() {
                out.push_str(&" ".repeat(slip));
                out.push_str(&trailer);
            }
        } else {
            out.push_str(&name);
        }
        if !p.note.is_empty() {
            let pd = p.date;
            let n = rewrite_note_dates(ctx, &p.note, pd, p.aux);
            print_note(out, &n, p.ext.note_on_next_line, columns, 4 + account_width);
        }
        out.push('\n');
    }
    Ok(())
}

fn print_raw(x: &Xact, out: &mut String) {
    let pos = match &x.ext.pos {
        Some(p) => p,
        None => return,
    };
    if pos.path.is_empty() {
        return;
    }
    let data = match std::fs::read(&pos.path) {
        Ok(d) => d,
        Err(_) => return,
    };
    let mut line = 1usize;
    let mut beg = None;
    let mut end = data.len();
    for (i, &c) in data.iter().enumerate() {
        if line == pos.line && beg.is_none() {
            beg = Some(i);
        }
        if c == b'\n' {
            line += 1;
            if line == pos.end_line + 1 {
                end = i + 1;
                break;
            }
        }
    }
    let beg = match beg {
        Some(b) => b,
        None => return,
    };
    let mut end = end.max(beg);
    while end > beg && (data[end - 1] == b'\n' || data[end - 1] == b'\r') {
        end -= 1;
    }
    out.push_str(&String::from_utf8_lossy(&data[beg..end]));
}

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let mut rps = collect(ctx, args, false)?;
    rps = crate::cmds::register_rest(ctx, rps)?;
    let mut rps = finish_register(ctx, rps)?;
    if !ctx.o.has("empty") {
        rps.retain(|r| !amt_of(&r.amount).is_zero());
    }
    if let Some(only) = ctx.o.get("only") {
        let node = crate::report::parse_expr_full(only)?;
        let mut keep = vec![];
        for r in rps.drain(..) {
            if r.post >= ctx.j.posts.len() {
                keep.push(r);
                continue;
            }
            let p = &ctx.j.posts[r.post];
            let sc = crate::report::PostScope { j: ctx.j, p, date: r.date, depth: None };
            match crate::expr::evaluate(&node, &sc) {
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
    if rps.iter().any(|r| r.label.is_some()) {
        // subtotal_posts makes temporary transactions that own no postings: only the header shows
        let mut last: Option<(Date, Date)> = None;
        let mut first = true;
        for r in &rps {
            if r.label == last {
                continue;
            }
            last = r.label;
            if let Some((s, e)) = r.label {
                if !first {
                    out.push('\n');
                }
                first = false;
                let (sd, ed) = match ctx.o.get("date_format") {
                    Some(f) => (strftime(f, s, 0), strftime(f, e, 0)),
                    None => (format_date_written(s), strftime("%y-%b-%d", e, 0)),
                };
                out.push_str(&format!("{} - {}\n", sd, ed));
            }
        }
        return Ok(());
    }
    let mut xacts: Vec<usize> = vec![];
    for r in &rps {
        if ctx.o.has("pivot") || !xacts.contains(&r.xact) {
            xacts.push(r.xact);
        }
    }
    let raw = ctx.o.has("raw");
    let mut first = true;
    for xi in xacts {
        if !first {
            out.push('\n');
        }
        first = false;
        if xi >= ctx.j.xacts.len() {
            let d = rps.iter().find(|r| r.xact == xi).map(|r| r.date).unwrap();
            out.push_str(&format!("{} Commodities revalued\n", fmt_date(ctx, d)));
        } else if raw {
            print_raw(&ctx.j.xacts[xi], out);
            out.push('\n');
        } else {
            print_xact(ctx, xi, out)?;
        }
    }
    Ok(())
}
