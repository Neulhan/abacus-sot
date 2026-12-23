// `draft`, `entry`, `xact` (draft.cc): build a new transaction from words.
use crate::amount::*;
use crate::err::*;
use crate::journal::*;
use crate::regex::Regex;
use crate::report::Ctx;
use crate::times::*;
use std::collections::HashMap;

#[derive(Clone, Default)]
pub struct PostTmpl {
    pub account_mask: Option<String>,
    pub from: bool,
    pub amount: Option<Amount>,
    pub cost: Option<Amount>,
    pub cost_operator: Option<String>,
}

#[derive(Clone, Default)]
pub struct Tmpl {
    pub date: Option<Date>,
    pub date_string: Option<String>,
    pub code: Option<String>,
    pub note: Option<String>,
    pub payee_mask: String,
    pub posts: Vec<PostTmpl>,
}

const BAD_ARGS: &str = "Invalid xact command arguments";

/// `^([0-9]+(?:[-/.][0-9]+)?(?:[-/.][0-9]+))?$` — the whole argument must match.
fn date_mask_matches(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    let b = s.as_bytes();
    let digits = |i: &mut usize| {
        let st = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i > st
    };
    let sep = |c: u8| c == b'-' || c == b'/' || c == b'.';
    let mut i = 0;
    if !digits(&mut i) {
        return false;
    }
    // groups: digits (sep digits)? (sep digits) -> two or three numbers
    let mut n = 1;
    while i < b.len() && sep(b[i]) {
        i += 1;
        if !digits(&mut i) {
            return false;
        }
        n += 1;
    }
    i == b.len() && (n == 2 || n == 3)
}

fn day_of_week(s: &str) -> Option<u32> {
    Some(match s {
        "sun" | "sunday" | "0" => 0,
        "mon" | "monday" | "1" => 1,
        "tue" | "tuesday" | "2" => 2,
        "wed" | "wednesday" | "3" => 3,
        "thu" | "thursday" | "4" => 4,
        "fri" | "friday" | "5" => 5,
        "sat" | "saturday" | "6" => 6,
        _ => return None,
    })
}

fn relative_date(s: &str) -> Option<Date> {
    match s {
        "today" | "tday" => Some(today()),
        "yesterday" | "yday" => Some(today().add_days(-1)),
        "tomorrow" | "tmrw" => Some(today().add_days(1)),
        _ => None,
    }
}

/// Soft-fail amount parse: Ok(None) = "not an amount".
fn soft_amount(arg: &str) -> Out<Option<Amount>> {
    match Amount::parse(arg, PARSE_SOFT_FAIL | PARSE_NO_MIGRATE) {
        Ok((a, _)) => Ok(Some(a)),
        Err(m) if m.is_empty() => Ok(None),
        Err(m) => fail_msg(&m),
    }
}

pub fn parse_args(args: &[String]) -> Out<Tmpl> {
    let mut t = Tmpl::default();
    let mut check_for_date = true;
    let mut cur: Option<usize> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        i += 1;
        if check_for_date && date_mask_matches(arg) {
            t.date_string = Some(arg.to_string());
            check_for_date = false;
            continue;
        }
        if check_for_date {
            if let Some(d) = relative_date(arg) {
                t.date = Some(d);
                check_for_date = false;
                continue;
            }
            if let Some(w) = day_of_week(arg) {
                let mut d = current_date().add_days(-1);
                while d.dow() != w {
                    d = d.add_days(-1);
                }
                t.date = Some(d);
                check_for_date = false;
                continue;
            }
        }
        let mut next = |i: &mut usize| -> Out<String> {
            if *i >= args.len() {
                return fail_msg(BAD_ARGS);
            }
            *i += 1;
            Ok(args[*i - 1].clone())
        };
        match arg {
            "at" => t.payee_mask = next(&mut i)?,
            "to" | "from" => {
                if cur.is_none() || t.posts[cur.unwrap()].account_mask.is_some() {
                    t.posts.push(PostTmpl::default());
                    cur = Some(t.posts.len() - 1);
                }
                let v = next(&mut i)?;
                let p = &mut t.posts[cur.unwrap()];
                p.account_mask = Some(v);
                p.from = arg == "from";
            }
            "on" => {
                t.date_string = Some(next(&mut i)?);
                check_for_date = false;
            }
            "code" => t.code = Some(next(&mut i)?),
            "note" => t.note = Some(next(&mut i)?),
            "rest" => {}
            "@" | "@@" => {
                let c = match cur {
                    Some(c) => c,
                    None => return fail_msg("Segmentation fault"),
                };
                t.posts[c].cost_operator = Some(arg.to_string());
                let v = next(&mut i)?;
                match soft_amount(&v)? {
                    Some(a) => t.posts[c].cost = Some(a),
                    None => return fail_msg(BAD_ARGS),
                }
            }
            _ => {
                if t.payee_mask.is_empty() {
                    t.payee_mask = arg.to_string();
                } else {
                    let amt = soft_amount(arg)?;
                    let mut account: Option<String> = None;
                    if amt.is_none() {
                        if let Some(last) = t.posts.last_mut() {
                            if let Some(la) = last.amount.as_mut() {
                                if !la.has_commodity() {
                                    if let Some(c) = find_comm(arg) {
                                        la.set_comm(c);
                                        continue;
                                    }
                                }
                            }
                        }
                        account = Some(arg.to_string());
                    }
                    let need_new = match cur {
                        None => true,
                        Some(c) => {
                            (account.is_some() && t.posts[c].account_mask.is_some())
                                || (account.is_none() && t.posts[c].amount.is_some())
                        }
                    };
                    if need_new {
                        t.posts.push(PostTmpl::default());
                        cur = Some(t.posts.len() - 1);
                    }
                    let c = cur.unwrap();
                    if let Some(a) = account {
                        t.posts[c].account_mask = Some(a);
                    } else {
                        t.posts[c].amount = amt;
                        cur = None;
                    }
                }
            }
        }
    }
    if !t.posts.is_empty() {
        let mut only_from = true;
        let mut only_to = true;
        let n = t.posts.len();
        if n > 1 && t.posts[n - 1].account_mask.is_some() && t.posts[n - 1].amount.is_none() {
            t.posts[n - 1].from = true;
        }
        for p in &t.posts {
            if p.from {
                only_to = false;
            } else {
                only_from = false;
            }
        }
        if only_from {
            t.posts.insert(0, PostTmpl::default());
        } else if only_to {
            t.posts.push(PostTmpl { from: true, ..Default::default() });
        }
    }
    Ok(t)
}

// ---- fuzzy payee lookup (lookup.cc: lookup_probable_account, first = best transaction) ----

fn post_payee_tag(p: &Post) -> String {
    if let Some(v) = &p.ext.payee {
        return v.clone();
    }
    p.tags.iter().find(|t| t.0.eq_ignore_ascii_case("Payee")).map(|t| t.1.clone()).unwrap_or_default()
}

pub fn score_payee(lident: &[char], cand: &str) -> i32 {
    let value: Vec<char> = cand.chars().map(|c| c.to_ascii_lowercase()).collect();
    let value_len = value.len();
    let find = |ch: char, from: usize| -> Option<usize> { (from..value_len).find(|&k| value[k] == ch) };
    let mut last_match_pos: Option<usize> = None;
    let mut bonus: i32 = 0;
    let mut score: i32 = 0;
    let mut positions: HashMap<char, usize> = HashMap::new();
    for (index, &ch) in lident.iter().enumerate() {
        let mut addend: i32 = 0;
        let mut added_bonus = false;
        let mut pos = find(ch, 0);
        if let Some(&pp) = positions.get(&ch) {
            while let Some(p) = pos {
                if p <= pp && pp + 1 < value_len {
                    pos = find(ch, pp + 1);
                } else {
                    break;
                }
            }
        }
        match pos {
            Some(pos) => {
                positions.insert(ch, pos);
                let in_seq = match last_match_pos {
                    None => index == 0 && pos == 0,
                    Some(l) => pos == l + 1,
                };
                if in_seq {
                    addend += 10;
                    if bonus > 2 {
                        addend += bonus - 2;
                    }
                    bonus += 1;
                    added_bonus = true;
                    last_match_pos = Some(pos);
                } else {
                    let in_order = matches!(last_match_pos, Some(l) if pos > l);
                    if pos < index {
                        addend += 1;
                    } else {
                        addend += 5;
                    }
                    if in_order && pos >= index && pos - index < 3 {
                        addend += 1;
                    }
                    last_match_pos = Some(pos);
                }
            }
            None => {
                last_match_pos = None;
                addend -= 1;
            }
        }
        if index / 5 + 1 > 1 {
            addend = (addend as f64 / (index / 5 + 1) as f64) as i32;
        }
        score += addend;
        if !added_bonus {
            bonus = 0;
        }
    }
    score
}

pub fn probable_xact(j: &Journal, ident: &str) -> Option<usize> {
    let lident: Vec<char> = ident.chars().map(|c| c.to_ascii_lowercase()).collect();
    let mut scores: Vec<(usize, i32)> = vec![];
    for xi in (0..j.xacts.len()).rev() {
        let x = &j.xacts[xi];
        let mut cands = vec![x.payee.clone()];
        for &pid in &x.posts {
            let t = post_payee_tag(&j.posts[pid]);
            if !t.is_empty() && t != x.payee {
                cands.push(t);
            }
        }
        let mut best = 0;
        let mut exact = false;
        for c in &cands {
            if ident == c {
                best = 100;
                exact = true;
                break;
            }
            best = best.max(score_payee(&lident, c));
        }
        if best >= 30 {
            scores.push((xi, best));
        }
        if exact {
            break;
        }
    }
    scores.sort_by(|a, b| b.1.cmp(&a.1));
    scores.first().map(|s| s.0)
}

fn strip_uuid_lines(note: &str) -> String {
    if note.is_empty() {
        return String::new();
    }
    let body = note.strip_suffix('\n').unwrap_or(note);
    let kept: Vec<&str> = body.split('\n').filter(|l| !l.trim_start_matches(|c| c == ' ' || c == '\t').starts_with("UUID:")).collect();
    if kept.len() == body.split('\n').count() {
        return note.to_string();
    }
    kept.join("\n")
}

/// `find_account_re`: depth-first, children in name order.
fn find_account_re(j: &Journal, pat: &str) -> Out<Option<usize>> {
    let re = match Regex::new(pat, true) {
        Ok(r) => r,
        Err(m) => return fail_msg(&m),
    };
    fn walk(j: &Journal, re: &Regex, a: usize) -> Option<usize> {
        if re.is_match(&j.accounts[a].full) {
            return Some(a);
        }
        let mut kids = j.accounts[a].children.clone();
        kids.sort_by(|x, y| j.accounts[*x].name.cmp(&j.accounts[*y].name));
        for k in kids {
            if let Some(r) = walk(j, re, k) {
                return Some(r);
            }
        }
        None
    }
    let mut tops: Vec<usize> = (0..j.accounts.len()).filter(|&i| j.accounts[i].parent.is_none()).collect();
    tops.sort_by(|x, y| j.accounts[*x].name.cmp(&j.accounts[*y].name));
    for t in tops {
        if let Some(r) = walk(j, &re, t) {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

fn blank_post(account: usize) -> Post {
    Post {
        xact: 0,
        account,
        amount: None,
        cost: None,
        state: None,
        virt: 0,
        date: None,
        aux: None,
        note: String::new(),
        tags: vec![],
        generated: false,
        cost_calculated: false,
        ext: PostExt::default(),
    }
}

fn must_balance(p: &Post) -> bool {
    p.virt != 1
}

/// Build the transaction in a copy of the journal that holds only that transaction.
fn insert(ctx: &Ctx, t: &Tmpl) -> Out<Journal> {
    let j = ctx.j;
    if t.payee_mask.is_empty() {
        return fail_msg("'xact' command requires at least a payee");
    }
    let mask = match Regex::new(&t.payee_mask, true) {
        Ok(r) => r,
        Err(m) => return fail_msg(&m),
    };
    let mut matching: Option<usize> = probable_xact(j, &t.payee_mask);
    if matching.is_none() {
        'outer: for xi in (0..j.xacts.len()).rev() {
            let x = &j.xacts[xi];
            if mask.is_match(&x.payee) {
                matching = Some(xi);
                break;
            }
            for &pid in &x.posts {
                let tp = post_payee_tag(&j.posts[pid]);
                if !tp.is_empty() && mask.is_match(&tp) {
                    matching = Some(xi);
                    break 'outer;
                }
            }
        }
    }
    let mut j3 = j.clone();
    j3.xacts.clear();
    j3.posts.clear();
    for a in j3.accounts.iter_mut() {
        a.posts.clear();
    }

    let date = if t.date.is_none() && t.date_string.is_none() {
        current_date()
    } else if let Some(d) = t.date {
        d
    } else {
        let ds: String = t.date_string.as_ref().unwrap().chars().map(|c| if c == '-' || c == '.' { '/' } else { c }).collect();
        match parse_date(&ds) {
            Ok(d) => d,
            Err(_) => match parse_period(&ds) {
                Ok(iv) => match iv.begin() {
                    Some(d) => d,
                    None => return fail_msg(&format!("Invalid date: {}", ds)),
                },
                Err(m) => return fail_msg(&m),
            },
        }
    };
    let mut x = Xact {
        date,
        aux: None,
        state: State::Uncleared,
        code: String::new(),
        payee: String::new(),
        note: String::new(),
        tags: vec![],
        posts: vec![],
        ext: XactExt::default(),
    };
    if let Some(m) = matching {
        let mx = &j.xacts[m];
        x.payee = mx.payee.clone();
        x.code = mx.code.clone();
        x.note = strip_uuid_lines(&mx.note);
        if !x.note.is_empty() && mx.ext.note_on_next_line {
            x.ext.note_on_next_line = true;
        }
        x.tags = mx.tags.iter().filter(|t| t.0 != "UUID").cloned().collect();
        x.ext.plain_tags = mx.ext.plain_tags.clone();
    } else {
        x.payee = t.payee_mask.clone();
    }
    if let Some(c) = &t.code {
        x.code = c.clone();
    }
    if let Some(n) = &t.note {
        x.note = n.clone();
    }

    let mut new_posts: Vec<Post> = vec![];
    if t.posts.is_empty() {
        match matching {
            Some(m) => {
                for &pid in &j.xacts[m].posts {
                    let mut p = j.posts[pid].clone();
                    p.state = None;
                    new_posts.push(p);
                }
            }
            None => return fail_msg(&format!("No accounts, and no past transaction matching '{}'", t.payee_mask)),
        }
    } else {
        let mut any_post_has_amount = t.posts.iter().any(|p| p.amount.is_some());
        for pt in &t.posts {
            let mut np: Option<Post> = None;
            if let Some(m) = matching {
                let mposts = &j.xacts[m].posts;
                if let Some(mk) = &pt.account_mask {
                    let re = match Regex::new(mk, true) {
                        Ok(r) => r,
                        Err(e) => return fail_msg(&e),
                    };
                    for &pid in mposts {
                        let px = &j.posts[pid];
                        if re.is_match(&j.accounts[px.account].full) {
                            np = Some(px.clone());
                            break;
                        }
                    }
                } else if pt.from {
                    for &pid in mposts.iter().rev() {
                        if must_balance(&j.posts[pid]) {
                            np = Some(j.posts[pid].clone());
                            break;
                        }
                    }
                } else {
                    for &pid in mposts.iter() {
                        if must_balance(&j.posts[pid]) {
                            np = Some(j.posts[pid].clone());
                            break;
                        }
                    }
                }
            }
            let mut p = match np {
                Some(p) => p,
                None => {
                    let acct = match &pt.account_mask {
                        Some(mk) => {
                            let a = match find_account_re(&j3, mk)? {
                                Some(a) => a,
                                None => j3.find_account(mk, false),
                            };
                            // default style: the first-ever posting of that account with an amount
                            let mut base = blank_post(a);
                            'h: for xi in (0..j.xacts.len()).rev() {
                                for &pid in &j.xacts[xi].posts {
                                    let px = &j.posts[pid];
                                    if px.account == a && px.amount.is_some() {
                                        base = px.clone();
                                        continue 'h;
                                    }
                                }
                            }
                            base.account = a;
                            base
                        }
                        None => {
                            let name = if pt.from { "Liabilities:Unknown" } else { "Expenses:Unknown" };
                            let a = j3.find_account(name, false);
                            blank_post(a)
                        }
                    };
                    acct
                }
            };
            p.state = None;
            let mut found_commodity: Option<CommId> = None;
            if let Some(a) = &p.amount {
                found_commodity = Some(a.comm);
                if any_post_has_amount {
                    p.amount = None;
                } else {
                    any_post_has_amount = true;
                }
            }
            if let Some(a) = &pt.amount {
                p.amount = Some(if pt.from { a.neg() } else { a.clone() });
            }
            if let Some(c) = &pt.cost {
                let mut cost = c.clone();
                if cost.sign() < 0 {
                    return fail_msg("A posting's cost may not be negative");
                }
                cost = cost.unrounded();
                if pt.cost_operator.as_deref() == Some("@") {
                    let cc = cost.comm;
                    if let Some(am) = &p.amount {
                        cost = cost.mul(am);
                    }
                    cost.set_comm(cc);
                } else if p.amount.as_ref().map_or(false, |a| a.sign() < 0) {
                    cost = cost.neg();
                }
                p.cost = Some(cost);
            }
            if let (Some(fc), Some(a)) = (found_commodity, p.amount.as_mut()) {
                if !a.has_commodity() {
                    a.set_comm(fc);
                    *a = a.rounded();
                }
            }
            if let Some(a) = p.amount.as_mut() {
                if !a.has_commodity() {
                    if let Some(dc) = with_pool(|pl| pl.default_comm) {
                        if dc != 0 {
                            a.set_comm(dc);
                            *a = a.rounded();
                        }
                    }
                }
            }
            new_posts.push(p);
        }
    }
    let mut ids = vec![];
    for mut p in new_posts {
        p.xact = 0;
        ids.push(j3.posts.len());
        j3.posts.push(p);
    }
    x.posts = ids;
    j3.xacts.push(x);
    if let Err(m) = j3.finalize_draft(0) {
        return fail_raw(m);
    }
    Ok(j3)
}

pub fn run_draft(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    if args.is_empty() {
        return Ok(());
    }
    let t = parse_args(args)?;
    let j3 = insert(ctx, &t)?;
    let mut o = ctx.o.clone();
    o.set("limit", "actual");
    let c2 = Ctx { j: &j3, o: &o };
    crate::cmd::print::run(&c2, &[], out)
}

pub fn run_xact(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    run_draft(ctx, args, out)
}
