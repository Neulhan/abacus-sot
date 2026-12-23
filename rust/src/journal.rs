// Journal data model, text parser and transaction finalizer.
use crate::amount::*;
use crate::times::*;
use crate::value::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Uncleared,
    Cleared,
    Pending,
}

#[derive(Clone, Debug)]
pub struct Post {
    pub xact: usize,
    pub account: usize,
    pub amount: Option<Amount>,
    pub cost: Option<Amount>,
    pub state: Option<State>,
    pub virt: u8, // 0 real, 1 virtual, 2 balanced virtual
    pub date: Option<Date>,
    pub aux: Option<Date>,
    pub note: String,
    pub tags: Vec<(String, String)>,
    pub generated: bool,
    pub cost_calculated: bool,
}

#[derive(Clone, Debug)]
pub struct Xact {
    pub date: Date,
    pub aux: Option<Date>,
    pub state: State,
    pub code: String,
    pub payee: String,
    pub note: String,
    pub tags: Vec<(String, String)>,
    pub posts: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Account {
    pub name: String,
    pub full: String,
    pub parent: Option<usize>,
    pub declared: bool,
    pub posts: Vec<usize>,
    pub children: Vec<usize>,
}

#[derive(Default)]
pub struct Journal {
    pub accounts: Vec<Account>,
    pub acct_map: HashMap<String, usize>,
    pub xacts: Vec<Xact>,
    pub posts: Vec<Post>,
    pub aliases: Vec<(String, String)>,
    pub payees_declared: Vec<String>,
    pub commodities_declared: Vec<String>,
    pub errors: Vec<String>,
    pub permissive: bool,
    pub pedantic: bool,
    pub strict: bool,
}

pub fn line_context(line: &str, pos: usize, end_pos: usize) -> String {
    let mut s = format!("  {}\n", line);
    if pos != 0 {
        s.push_str("  ");
        for _ in 0..pos {
            s.push(' ');
        }
        if end_pos == 0 {
            s.push('^');
        } else {
            for _ in pos..end_pos {
                s.push('^');
            }
        }
    }
    s
}

struct PErr {
    ctx: String,
    msg: String,
    line: usize,
}

impl Journal {
    pub fn find_account(&mut self, name: &str, declared: bool) -> usize {
        if let Some(&i) = self.acct_map.get(name) {
            if declared {
                self.accounts[i].declared = true;
            }
            return i;
        }
        let (parent, short) = match name.rfind(':') {
            Some(p) => (Some(self.find_account(&name[..p], false)), name[p + 1..].to_string()),
            None => (None, name.to_string()),
        };
        let idx = self.accounts.len();
        self.accounts.push(Account { name: short, full: name.to_string(), parent, declared, posts: vec![], children: vec![] });
        self.acct_map.insert(name.to_string(), idx);
        if let Some(p) = parent {
            self.accounts[p].children.push(idx);
        }
        idx
    }

    fn expand_alias(&self, name: &str) -> String {
        for (k, v) in &self.aliases {
            if k == name {
                return v.clone();
            }
        }
        if let Some(p) = name.find(':') {
            for (k, v) in &self.aliases {
                if k == &name[..p] {
                    return format!("{}{}", v, &name[p..]);
                }
            }
        }
        name.to_string()
    }

    pub fn parse_file_text(&mut self, text: &str, path: &str, depth: usize) {
        let mut lines: Vec<&str> = text.split('\n').collect();
        if lines.last() == Some(&"") {
            lines.pop();
        }
        let mut i = 0usize;
        let abs = path.to_string();
        while i < lines.len() {
            let raw = lines[i].trim_end_matches('\r');
            let ln = i + 1;
            let first = raw.chars().next();
            let c = match first {
                None => {
                    i += 1;
                    continue;
                }
                Some(c) => c,
            };
            if c == ' ' || c == '\t' {
                // stray indented line at top level: comment-ish; ignore if blank
                i += 1;
                continue;
            }
            if c.is_ascii_digit() {
                // transaction
                let start = i;
                let mut j = i + 1;
                while j < lines.len() {
                    let l = lines[j];
                    if l.starts_with(' ') || l.starts_with('\t') {
                        if l.trim().is_empty() {
                            break;
                        }
                        j += 1;
                    } else {
                        break;
                    }
                }
                let blk: Vec<&str> = lines[start..j].iter().map(|l| l.trim_end_matches('\r')).collect();
                if let Err(e) = self.parse_xact(&blk, start + 1, &abs) {
                    let mut s = format!("While parsing file \"{}\", line {}:\n", abs, e.line);
                    s.push_str(&e.ctx);
                    s.push_str(&format!("Error: {}\n", e.msg));
                    self.errors.push(s);
                }
                i = j;
                continue;
            }
            match c {
                ';' | '#' | '%' | '|' | '*' => {
                    i += 1;
                    continue;
                }
                '=' | '~' => {
                    // automated / periodic xact: skip its body (automated ones register accounts)
                    let mut j = i + 1;
                    while j < lines.len() && (lines[j].starts_with(' ') || lines[j].starts_with('\t')) {
                        if c == '=' {
                            let t = lines[j].trim();
                            if !t.is_empty() && !t.starts_with(';') {
                                let t = t.trim_start_matches(|ch| ch == '*' || ch == '!').trim_start();
                                let mut e = 0;
                                let tb = t.as_bytes();
                                while e < tb.len() && !(tb[e] == b'\t' || (tb[e] == b' ' && e + 1 < tb.len() && tb[e + 1] == b' ')) {
                                    e += 1;
                                }
                                let mut nm = &t[..e];
                                if (nm.starts_with('(') && nm.ends_with(')')) || (nm.starts_with('[') && nm.ends_with(']')) {
                                    nm = &nm[1..nm.len() - 1];
                                }
                                let nm = self.expand_alias(nm);
                                self.find_account(&nm, true);
                            }
                        }
                        j += 1;
                    }
                    i = j;
                    continue;
                }
                _ => {}
            }
            // directive
            let line = raw;
            let mut j = i + 1;
            let mut subs: Vec<&str> = vec![];
            while j < lines.len() && (lines[j].starts_with(' ') || lines[j].starts_with('\t')) {
                subs.push(lines[j]);
                j += 1;
            }
            let (word, arg) = match line.find(|c: char| c == ' ' || c == '\t') {
                Some(p) => (&line[..p], line[p..].trim()),
                None => (line, ""),
            };
            let word = word.trim_start_matches(|c| c == '!' || c == '@');
            let mut err: Option<String> = None;
            let need = |a: &str| -> Option<String> {
                if a.is_empty() {
                    Some(format!("Directive '{}' requires an argument", word))
                } else {
                    None
                }
            };
            match word {
                "account" => {
                    err = need(arg);
                    if err.is_none() {
                        let name = self.expand_alias(arg.split(";").next().unwrap().trim());
                        self.find_account(&name, true);
                        for s in &subs {
                            let t = s.trim();
                            if let Some(rest) = t.strip_prefix("alias ") {
                                let _ = rest;
                            }
                        }
                    }
                }
                "alias" => {
                    err = need(arg);
                    if err.is_none() {
                        if let Some(p) = arg.find('=') {
                            self.aliases.push((arg[..p].trim().to_string(), arg[p + 1..].trim().to_string()));
                        }
                    }
                }
                "payee" => {
                    err = need(arg);
                    if err.is_none() {
                        self.payees_declared.push(arg.to_string());
                    }
                }
                "commodity" => {
                    err = need(arg);
                    if err.is_none() {
                        let mut sym = arg.to_string();
                        if let Ok((a, _)) = Amount::parse(arg, PARSE_SOFT_FAIL) {
                            if a.has_commodity() {
                                sym = comm_base_symbol(a.comm);
                            }
                        }
                        let sym = sym.trim_matches('"').to_string();
                        let id = find_or_create_comm(&sym);
                        for s in &subs {
                            let t = s.trim();
                            if let Some(f) = t.strip_prefix("format ") {
                                if let Ok((a, _)) = Amount::parse(f.trim(), 0) {
                                    add_comm_flags(comm_base(a.comm), F_NO_MIGRATE);
                                    let _ = id;
                                }
                            }
                        }
                        self.commodities_declared.push(sym);
                    }
                }
                "define" | "def" => {
                    err = need(arg);
                }
                "include" => {
                    err = need(arg);
                    if err.is_none() && depth < 20 {
                        let base = std::path::Path::new(path).parent().map(|p| p.to_path_buf()).unwrap_or_default();
                        let target = if arg.starts_with('/') { std::path::PathBuf::from(arg) } else { base.join(arg) };
                        match std::fs::read(&target) {
                            Ok(bytes) => {
                                let t = String::from_utf8_lossy(&bytes).to_string();
                                let p = target.to_string_lossy().to_string();
                                self.parse_file_text(&t, &p, depth + 1);
                            }
                            Err(_) => {
                                err = Some(format!("File to include was not found: {}", target.to_string_lossy()));
                            }
                        }
                    }
                }
                "year" | "Y" => {
                    err = need(arg);
                    if err.is_none() {
                        if let Ok(y) = arg.parse::<i32>() {
                            YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = Some(y));
                        }
                    }
                }
                "P" => {
                    err = need(arg);
                    if err.is_none() {
                        if let Err(m) = self.parse_price(arg) {
                            err = Some(m);
                        }
                    }
                }
                "end" | "apply" | "tag" | "bucket" | "check" | "assert" | "N" | "D" | "comment" | "test" | "value" | "expr" | "eval" | "python" | "import" | "exchange" => {
                    if word == "comment" {
                        // skip to "end comment"
                        let mut k = i + 1;
                        while k < lines.len() && lines[k].trim() != "end comment" {
                            k += 1;
                        }
                        j = k + 1;
                    }
                }
                _ => {
                    if line.starts_with('Y') && line.len() > 1 && line[1..].trim().chars().all(|c| c.is_ascii_digit()) {
                        if let Ok(y) = line[1..].trim().parse::<i32>() {
                            YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = Some(y));
                        }
                    } else if line.starts_with('P') {
                        if let Err(m) = self.parse_price(line[1..].trim()) {
                            err = Some(m);
                        }
                    } else if matches!(c, 'A' | 'C' | 'D' | 'N' | 'Y') {
                    } else {
                        err = Some(format!("Unrecognized source line '{}'", line));
                    }
                }
            }
            if let Some(m) = err {
                self.errors.push(format!("While parsing file \"{}\", line {}:\nError: {}\n", abs, ln, m));
            }
            i = j.max(i + 1);
        }
    }

    fn parse_price(&mut self, arg: &str) -> Result<(), String> {
        // date [time] symbol price
        let mut parts = arg.splitn(2, char::is_whitespace);
        let d = parts.next().unwrap_or("");
        let mut rest = parts.next().unwrap_or("").trim_start();
        let date = parse_date(d).map_err(|_| "Pricing entry failed to parse".to_string())?;
        if rest.is_empty() {
            return Err("Pricing entry failed to parse".into());
        }
        let mut secs = 0;
        if rest.as_bytes().first().map_or(false, |c| c.is_ascii_digit()) && rest.split_whitespace().next().map_or(false, |t| t.contains(':')) {
            let t = rest.split_whitespace().next().unwrap();
            let ps: Vec<i32> = t.split(':').filter_map(|x| x.parse().ok()).collect();
            if ps.len() >= 2 {
                secs = ps[0] * 3600 + ps[1] * 60 + ps.get(2).copied().unwrap_or(0);
            }
            rest = rest[t.len()..].trim_start();
        }
        let b = rest.as_bytes();
        let mut i = 0;
        let sym = parse_symbol_at(b, &mut i)?;
        let rest2 = rest[i..].trim_start();
        if rest2.is_empty() {
            return Err("No quantity specified for amount".into());
        }
        let (price, _) = Amount::parse(rest2, 0)?;
        let c = find_or_create_comm(&sym);
        add_price(c, DateTime { date, secs }, price);
        Ok(())
    }

    fn parse_xact(&mut self, blk: &[&str], line0: usize, path: &str) -> Result<(), PErr> {
        let header = blk[0];
        let ctx_parse = |this: &Journal| -> String {
            let _ = this;
            if path.is_empty() {
                "While parsing transaction:\n<no source context>\n".to_string()
            } else {
                format!("While parsing transaction:\n> {}\n", header)
            }
        };
        let herr = |this: &Journal, msg: String| PErr { ctx: ctx_parse(this), msg, line: line0 };
        // date
        let hb = header.as_bytes();
        let mut p = 0;
        while p < hb.len() && !(hb[p] == b' ' || hb[p] == b'\t') && hb[p] != b'=' {
            p += 1;
        }
        let dstr = &header[..p];
        let date = parse_date(dstr).map_err(|m| herr(self, m))?;
        let mut aux = None;
        if p < hb.len() && hb[p] == b'=' {
            let s = p + 1;
            let mut q = s;
            while q < hb.len() && !(hb[q] == b' ' || hb[q] == b'\t') {
                q += 1;
            }
            aux = Some(parse_date(&header[s..q]).map_err(|m| herr(self, m))?);
            p = q;
        }
        let mut rest = header[p..].trim_start();
        let mut state = State::Uncleared;
        let mut code = String::new();
        let eat_state = |rest: &mut &str, state: &mut State| {
            if rest.starts_with('*') {
                *state = State::Cleared;
                *rest = rest[1..].trim_start();
            } else if rest.starts_with('!') {
                *state = State::Pending;
                *rest = rest[1..].trim_start();
            }
        };
        eat_state(&mut rest, &mut state);
        if rest.starts_with('(') {
            if let Some(e) = rest.find(')') {
                code = rest[1..e].to_string();
                rest = rest[e + 1..].trim_start();
            }
        }
        eat_state(&mut rest, &mut state);
        // payee / note
        let mut payee_end = rest.len();
        let rb = rest.as_bytes();
        let mut k = 0;
        while k < rb.len() {
            if rb[k] == b';' && k > 0 && (rb[k - 1] == b'\t' || (k > 1 && rb[k - 1] == b' ' && rb[k - 2] == b' ')) {
                payee_end = k;
                break;
            }
            if rb[k] == b'\t' && k + 1 < rb.len() && rb[k + 1] == b';' {
                payee_end = k + 1;
                break;
            }
            k += 1;
        }
        let mut payee = rest[..payee_end].trim_end().to_string();
        let note_text = if payee_end < rest.len() { rest[payee_end + 1..].trim().to_string() } else { String::new() };
        if payee.is_empty() {
            payee = "<Unspecified payee>".to_string();
        }
        let xi = self.xacts.len();
        let mut xact = Xact { date, aux, state, code, payee, note: note_text.clone(), tags: vec![], posts: vec![] };
        parse_tags(&note_text, &mut xact.tags);
        let mut cur_note_target: Option<usize> = None; // None => xact
        let mut post_ids: Vec<usize> = vec![];
        let mut last_post_line = line0;
        let mut assertions: Vec<(usize, Amount, usize, usize, String, usize)> = vec![]; // post, amount, pos, end, line text, line number
        let first_post_idx = self.posts.len();
        let _ = first_post_idx;
        for (off, l) in blk.iter().enumerate().skip(1) {
            let ln = line0 + off;
            let t = l.trim_start();
            if t.is_empty() {
                continue;
            }
            if t.starts_with(';') || t.starts_with('#') || t.starts_with('%') || t.starts_with('|') || t.starts_with('*') {
                if t.starts_with(';') {
                    let note = t[1..].trim();
                    match cur_note_target {
                        None => {
                            if !xact.note.is_empty() {
                                xact.note.push('\n');
                            }
                            xact.note.push_str(note);
                            parse_tags(note, &mut xact.tags);
                        }
                        Some(pi) => {
                            let po = &mut self.posts[pi];
                            if !po.note.is_empty() {
                                po.note.push('\n');
                            }
                            po.note.push_str(note);
                            let mut tg = vec![];
                            parse_tags(note, &mut tg);
                            self.posts[pi].tags.extend(tg);
                        }
                    }
                }
                continue;
            }
            last_post_line = ln;
            let pctx = |msg: String, pos: usize, end: usize| PErr {
                ctx: format!("While parsing posting:\n{}\n", line_context(t, pos, end)),
                msg,
                line: ln,
            };
            // posting
            let mut s = t;
            let mut pstate: Option<State> = None;
            if s.starts_with('*') {
                pstate = Some(State::Cleared);
                s = s[1..].trim_start();
            } else if s.starts_with('!') {
                pstate = Some(State::Pending);
                s = s[1..].trim_start();
            }
            let base_off = t.len() - s.len();
            let sb = s.as_bytes();
            // account end
            let mut e = 0;
            while e < sb.len() {
                if sb[e] == b'\t' || (sb[e] == b' ' && e + 1 < sb.len() && sb[e + 1] == b' ') {
                    break;
                }
                e += 1;
            }
            let mut acct = s[..e].to_string();
            let mut virt = 0u8;
            if acct.starts_with('(') && acct.ends_with(')') && acct.len() >= 2 {
                virt = 1;
                acct = acct[1..acct.len() - 1].to_string();
            } else if acct.starts_with('[') && acct.ends_with(']') && acct.len() >= 2 {
                virt = 2;
                acct = acct[1..acct.len() - 1].to_string();
            }
            let acct = self.expand_alias(&acct);
            if (self.pedantic || self.strict) && !self.acct_map.get(&acct).map_or(false, |&i| self.accounts[i].declared) {
                return Err(pctx(format!("Unknown account '{}'", acct), 0, 0));
            }
            let rest = &s[e..];
            let rest_trim = rest.trim_start();
            let rest_off = base_off + e + (rest.len() - rest_trim.len());
            // split note
            let (body, note) = match rest_trim.find(';') {
                Some(p) => (&rest_trim[..p], Some(rest_trim[p + 1..].trim().to_string())),
                None => (rest_trim, None),
            };
            let body_trim_end = body.trim_end();
            let mut amount: Option<Amount> = None;
            let mut cost: Option<Amount> = None;
            let mut assertion: Option<(Amount, usize, usize)> = None;
            let mut cost_in_full = false;
            if !body_trim_end.is_empty() {
                let bb = body_trim_end.as_bytes();
                let (a, used) = Amount::parse_bytes(bb, PARSE_NO_REDUCE).map_err(|m| pctx(m, rest_off, rest_off + bb.len()))?;
                amount = Some(a);
                let mut pos = used;
                let skip = |pos: &mut usize| {
                    while *pos < bb.len() && (bb[*pos] == b' ' || bb[*pos] == b'\t') {
                        *pos += 1;
                    }
                };
                skip(&mut pos);
                if pos < bb.len() && (bb[pos] == b'@' || (bb[pos] == b'(' && pos + 1 < bb.len() && bb[pos + 1] == b'@')) {
                    let mut vp = false;
                    if bb[pos] == b'(' {
                        vp = true;
                        pos += 1;
                    }
                    let _ = vp;
                    pos += 1;
                    if pos < bb.len() && bb[pos] == b'@' {
                        cost_in_full = true;
                        pos += 1;
                    }
                    if vp && pos < bb.len() && bb[pos] == b')' {
                        pos += 1;
                    }
                    skip(&mut pos);
                    let (c, u2) = Amount::parse_bytes(&bb[pos..], PARSE_NO_MIGRATE).map_err(|m| pctx(m, 0, 0))?;
                    pos += u2;
                    let am = amount.as_ref().unwrap();
                    let mut c = c;
                    if cost_in_full {
                        if am.sign() < 0 {
                            c = c.neg();
                        }
                    } else {
                        c = c.mul(am);
                    }
                    cost = Some(c);
                    skip(&mut pos);
                }
                if pos < bb.len() && bb[pos] == b'=' {
                    pos += 1;
                    if pos < bb.len() && (bb[pos] == b'=' || bb[pos] == b'*' || bb[pos] == b'~') {
                        pos += 1;
                    }
                    skip(&mut pos);
                    let st = pos;
                    let (a2, u3) = Amount::parse_bytes(&bb[pos..], PARSE_NO_REDUCE).map_err(|m| pctx(m, 0, 0))?;
                    pos += u3;
                    assertion = Some((a2, rest_off + st, rest_off + pos));
                    skip(&mut pos);
                }
                if pos < bb.len() {
                    let ch = body_trim_end[pos..].chars().next().unwrap();
                    return Err(pctx(
                        format!("Unexpected char '{}' (Note: inline math requires parentheses)", ch),
                        rest_off,
                        rest_off + body_trim_end.len(),
                    ));
                }
            } else if let Some(_) = None::<()> {
            }
            let _ = cost_in_full;
            let ai = self.find_account(&acct, false);
            let mut post = Post {
                xact: xi,
                account: ai,
                amount,
                cost,
                state: pstate,
                virt,
                date: None,
                aux: None,
                note: note.clone().unwrap_or_default(),
                tags: vec![],
                generated: false,
                cost_calculated: false,
            };
            if let Some(n) = &note {
                parse_tags(n, &mut post.tags);
            }
            let pid = self.posts.len();
            self.posts.push(post);
            post_ids.push(pid);
            cur_note_target = Some(pid);
            if let Some((a, ps, pe)) = assertion {
                assertions.push((pid, a, ps, pe, t.to_string(), ln));
            }
        }
        xact.posts = post_ids.clone();
        self.xacts.push(xact);
        // finalize
        let res = self.finalize_xact(xi, path, line0, last_post_line, blk);
        if let Err(e) = res {
            // roll back
            self.rollback(xi, first_post_idx);
            return Err(e);
        }
        // register posts with accounts and check assertions
        let pids = self.xacts[xi].posts.clone();
        for pid in pids {
            let ai = self.posts[pid].account;
            self.accounts[ai].posts.push(pid);
            // assertions
            for (apid, a, ps, pe, text, ln) in &assertions {
                if *apid == pid && !self.permissive {
                    let total = self.account_total_upto(ai, pid, a.comm);
                    let diff = a.sub(&total).unwrap_or_else(|_| Amount::zero());
                    if !diff.is_zero() {
                        let _ = text;
                        return Err(PErr {
                            ctx: format!("While parsing posting:\n{}\n", line_context(text, *ps, *pe)),
                            msg: format!("Balance assertion off by {} (expected to see {})", diff, total),
                            line: *ln,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    fn rollback(&mut self, xi: usize, first_post: usize) {
        self.xacts.truncate(xi);
        self.posts.truncate(first_post);
    }

    fn account_total_upto(&self, ai: usize, upto: usize, comm: CommId) -> Amount {
        let mut tot = Amount::zero();
        let mut tot_c = Amount::from_ratio(crate::bigint::BigInt::zero(), crate::bigint::BigInt::from_i64(1), 0, comm);
        let _ = &mut tot;
        for &p in &self.accounts[ai].posts {
            if p > upto {
                break;
            }
            if let Some(a) = &self.posts[p].amount {
                if a.comm == comm || comm_base(a.comm) == comm_base(comm) {
                    tot_c = tot_c.add(a).unwrap_or(tot_c.clone());
                }
            }
        }
        tot_c
    }

    fn item_ctx(&self, path: &str, line0: usize, last: usize, blk: &[&str]) -> String {
        if path.is_empty() {
            return "While balancing transaction from streamed input:\n".to_string();
        }
        let mut s = String::new();
        let end_line = line0 + blk.len() - 1;
        let _ = last;
        if line0 != end_line {
            s.push_str(&format!("While balancing transaction from \"{}\", lines {}-{}:\n", path, line0, end_line));
        } else {
            s.push_str(&format!("While balancing transaction from \"{}\", line {}:\n", path, line0));
        }
        for l in blk {
            s.push_str(&format!("> {}\n", l));
        }
        s
    }

    fn finalize_xact(&mut self, xi: usize, path: &str, line0: usize, last: usize, blk: &[&str]) -> Result<(), PErr> {
        let pids = self.xacts[xi].posts.clone();
        let mk_err = |this: &Journal, msg: String, ln: usize| PErr { ctx: this.item_ctx(path, line0, last, blk), msg, line: ln };
        let _ = &mk_err;
        let mut balance = Balance::new();
        let mut vbalance = Balance::new();
        let mut null_post: Option<usize> = None;
        let mut vnull_post: Option<usize> = None;
        let mut any_amount = false;
        let mut first_zero: Option<Amount> = None;
        let mut vfirst_zero: Option<Amount> = None;
        for &pid in &pids {
            let p = &self.posts[pid];
            if p.virt == 1 {
                if p.amount.is_some() {
                    any_amount = true;
                }
                continue;
            }
            let bal_virt = p.virt == 2;
            let v: Option<Amount> = p.cost.clone().or_else(|| p.amount.clone());
            match v {
                Some(a) => {
                    any_amount = true;
                    let a = if a.keep { a.rounded() } else { a };
                    let zero_of = Amount::from_ratio(crate::bigint::BigInt::zero(), crate::bigint::BigInt::from_i64(1), a.prec, a.comm);
                    if bal_virt {
                        if vfirst_zero.is_none() {
                            vfirst_zero = Some(zero_of);
                        }
                    } else if first_zero.is_none() {
                        first_zero = Some(zero_of);
                    }
                    if bal_virt {
                        vbalance.add_amount(&a).map_err(|m| mk_err(self, m, last))?;
                    } else {
                        balance.add_amount(&a).map_err(|m| mk_err(self, m, last))?;
                    }
                }
                None => {
                    let slot = if bal_virt { &mut vnull_post } else { &mut null_post };
                    if slot.is_some() {
                        return Err(PErr {
                            ctx: String::new(),
                            msg: "Only one posting with null amount allowed per transaction".into(),
                            line: last,
                        });
                    }
                    *slot = Some(pid);
                }
            }
        }
        let _ = any_amount;
        // Phase 3: two-commodity price inference
        if null_post.is_none() && balance.amounts.len() == 2 {
            let mut saw_cost = false;
            let mut top: Option<usize> = None;
            for &pid in &pids {
                let p = &self.posts[pid];
                if let Some(a) = &p.amount {
                    if p.virt != 1 {
                        if a.has_annotation() {
                            top = Some(pid);
                        } else if top.is_none() {
                            top = Some(pid);
                        }
                    }
                }
                if p.cost.is_some() && !p.cost_calculated {
                    saw_cost = true;
                    break;
                }
            }
            if !saw_cost {
                if let Some(tp) = top {
                    let sorted: Vec<Amount> = balance.sorted().into_iter().cloned().collect();
                    let (mut x, mut y) = (sorted[0].clone(), sorted[1].clone());
                    if !x.is_realzero() && !y.is_realzero() {
                        let tc = self.posts[tp].amount.as_ref().unwrap().comm;
                        if x.comm != tc {
                            std::mem::swap(&mut x, &mut y);
                        }
                        let xp = comm_flags(comm_base(x.comm)) & F_PRIMARY != 0;
                        let yp = comm_flags(comm_base(y.comm)) & F_PRIMARY != 0;
                        if xp && !yp {
                            std::mem::swap(&mut x, &mut y);
                        }
                        let x_lot = x.annotation().map_or(false, |a| a.price.is_some());
                        let y_lot = y.annotation().map_or(false, |a| a.price.is_some());
                        let same_base = comm_base(x.comm) == comm_base(y.comm);
                        if !(same_base && x_lot && !y_lot) {
                            let comm = x.comm;
                            let per_unit = y.div(&x).map_err(|m| mk_err(self, m, last))?.abs().unrounded();
                            for &pid in &pids {
                                let p = &self.posts[pid];
                                if p.virt == 1 {
                                    continue;
                                }
                                if let Some(amt) = p.amount.clone() {
                                    if amt.comm == comm && p.virt == 0 {
                                        balance.sub_amount(&amt).ok();
                                        let c = per_unit.mul(&amt);
                                        balance.add_amount(&c).ok();
                                        let pm = &mut self.posts[pid];
                                        pm.cost = Some(c);
                                        pm.cost_calculated = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // exchange: record prices
        let date = self.xacts[xi].date;
        for &pid in &pids {
            let p = self.posts[pid].clone();
            if let (Some(a), Some(c)) = (&p.amount, &p.cost) {
                if a.comm == c.comm {
                    return Err(PErr { ctx: String::new(), msg: "A posting's cost must be of a different commodity than its amount".into(), line: last });
                }
                if !a.is_realzero() && a.has_commodity() {
                    if let Ok(unit) = c.div(a) {
                        let unit = unit.abs();
                        add_price(a.comm, DateTime { date: p.date.unwrap_or(date), secs: 0 }, unit);
                    }
                }
            }
        }
        // infer null posts
        if let Some(np) = null_post {
            let amts: Vec<Amount> = balance.sorted().into_iter().cloned().collect();
            if !balance.is_realzero() {
                let mut first = true;
                for a in amts {
                    let neg = a.neg();
                    if first {
                        self.posts[np].amount = Some(neg);
                        first = false;
                    } else {
                        let mut np2 = self.posts[np].clone();
                        np2.amount = Some(neg);
                        np2.generated = true;
                        let id = self.posts.len();
                        self.posts.push(np2);
                        self.xacts[xi].posts.push(id);
                    }
                }
                if first {
                    self.posts[np].amount = Some(first_zero.clone().unwrap_or_else(Amount::zero));
                }
            } else {
                self.posts[np].amount = Some(first_zero.clone().unwrap_or_else(Amount::zero));
            }
            balance = Balance::new();
        }
        if let Some(np) = vnull_post {
            let amts: Vec<Amount> = vbalance.sorted().into_iter().cloned().collect();
            let mut first = true;
            for a in amts {
                let neg = a.neg();
                if first {
                    self.posts[np].amount = Some(neg);
                    first = false;
                } else {
                    let mut np2 = self.posts[np].clone();
                    np2.amount = Some(neg);
                    np2.generated = true;
                    let id = self.posts.len();
                    self.posts.push(np2);
                    self.xacts[xi].posts.push(id);
                }
            }
            if first {
                self.posts[np].amount = Some(vfirst_zero.clone().unwrap_or_else(Amount::zero));
            }
            vbalance = Balance::new();
        }
        let _ = vbalance.is_zero();
        if !balance.is_zero() {
            let mag = self.magnitude(xi);
            return Err(unbalanced(self, &balance, &mag, path, line0, last, blk));
        }
        if !vbalance.is_zero() {
            let mag = self.magnitude(xi);
            return Err(unbalanced(self, &vbalance, &mag, path, line0, last, blk));
        }
        // all-null xact etc: fine
        Ok(())
    }

    fn magnitude(&self, xi: usize) -> Balance {
        let mut b = Balance::new();
        for &pid in &self.xacts[xi].posts {
            let p = &self.posts[pid];
            if let Some(a) = p.cost.as_ref().or(p.amount.as_ref()) {
                if a.sign() > 0 {
                    let _ = b.add_amount(a);
                }
            }
        }
        b
    }
}

fn unbalanced(this: &Journal, bal: &Balance, mag: &Balance, path: &str, line0: usize, last: usize, blk: &[&str]) -> PErr {
    let mut ctx = this.item_ctx(path, line0, last, blk);
    ctx.push_str("Unbalanced remainder is:\n");
    ctx.push_str(&value_ctx(bal));
    ctx.push_str("Amount to balance against:\n");
    ctx.push_str(&value_ctx(mag));
    PErr { ctx, msg: "Transaction does not balance".into(), line: last }
}

fn value_ctx(b: &Balance) -> String {
    let mut s = String::new();
    b.print(&mut s, 20, 20, true);
    s.push('\n');
    s
}

pub fn parse_tags(note: &str, out: &mut Vec<(String, String)>) {
    // :tag1:tag2: form
    let n = note.trim();
    let words: Vec<&str> = n.split_whitespace().collect();
    for w in &words {
        if w.len() > 2 && w.starts_with(':') && w.ends_with(':') {
            for t in w.split(':').filter(|s| !s.is_empty()) {
                out.push((t.to_string(), String::new()));
            }
        }
    }
    // key: value
    if let Some(p) = n.find(':') {
        let key = &n[..p];
        if !key.is_empty() && !key.contains(char::is_whitespace) && !n[..p].starts_with(':') {
            let val = n[p + 1..].trim();
            if !val.is_empty() || true {
                out.push((key.to_string(), val.to_string()));
            }
        }
    }
}
