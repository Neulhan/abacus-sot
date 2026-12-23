// Query language: parsing of report query words and per-post matching.
use crate::journal::*;
use crate::regex::Regex;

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

pub fn q_match(q: &Q, j: &Journal, p: &Post) -> bool {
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

