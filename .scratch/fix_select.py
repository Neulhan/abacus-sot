p = 'rust/src/cmd/select.rs'
s = open(p).read()
a = s.index('fn split_clauses')
b = s.index('// ---', a)
new = r'''fn kw_at(cs: &[char], i: usize) -> Option<(String, usize)> {
    let lower: Vec<char> = cs[i..].iter().map(|c| c.to_ascii_lowercase()).collect();
    let try_word = |w: &str| -> Option<usize> {
        let wc: Vec<char> = w.chars().collect();
        if lower.len() >= wc.len() && lower[..wc.len()] == wc[..] { Some(wc.len()) } else { None }
    };
    for w in ["select", "from", "where", "display", "collect"] {
        if let Some(n) = try_word(w) {
            return Some((w.to_string(), n));
        }
    }
    if let Some(n) = try_word("group") {
        let mut k = n;
        while k < lower.len() && lower[k].is_whitespace() {
            k += 1;
        }
        if k > n && lower.len() >= k + 2 && lower[k] == 'b' && lower[k + 1] == 'y' {
            return Some(("group by".to_string(), k + 2));
        }
    }
    if let Some(n) = try_word("style") {
        return Some(("style".to_string(), n));
    }
    None
}

fn split_clauses(text: &str) -> Out<Vec<Clause>> {
    let cs: Vec<char> = text.chars().collect();
    let n = cs.len();
    let mut out = vec![];
    let mut i = 0usize;
    while i < n {
        let (kw, klen) = match kw_at(&cs, i) {
            Some(k) => k,
            None => {
                i += 1;
                continue;
            }
        };
        let mut a = i + klen;
        let ws0 = a;
        while a < n && cs[a].is_whitespace() {
            a += 1;
        }
        if a == ws0 || a >= n {
            i += 1;
            continue;
        }
        // lazy argument: shortest run (>= 1 char, no newline) followed by `\s+ keyword \s+` or the end
        let mut e = a + 1;
        let mut found = None;
        while e <= n {
            if cs[e - 1] == '\n' {
                break;
            }
            let mut ok = e == n;
            if !ok && cs[e].is_whitespace() {
                let mut k = e;
                while k < n && cs[k].is_whitespace() {
                    k += 1;
                }
                if let Some((_, l)) = kw_at(&cs, k) {
                    let m = k + l;
                    if m < n && cs[m].is_whitespace() {
                        ok = true;
                    }
                }
            }
            if ok {
                found = Some(e);
                break;
            }
            e += 1;
        }
        match found {
            Some(e) => {
                out.push(Clause { keyword: kw, arg: cs[a..e].iter().collect() });
                i = e;
            }
            None => i += 1,
        }
    }
    Ok(out)
}

'''
s = s[:a] + new + s[b:]
a = s.index('/// The last of date')
b = s.index('/// Split `text`')
new2 = r'''/// The last of date/aux_date/payee/account/amount/total met reading the expression left to right.
fn principal(n: &Node, ident: &mut Ident) {
    let cs: Vec<char> = n.text().chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' || c == '\'' {
            i += 1;
            while i < cs.len() && cs[i] != c {
                i += 1;
            }
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            let st = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                i += 1;
            }
            let name: String = cs[st..i].iter().collect();
            match name.as_str() {
                "date" | "aux_date" => *ident = Ident::Date,
                "payee" => *ident = Ident::Payee,
                "account" => *ident = Ident::Account,
                "amount" => *ident = Ident::Amount,
                "total" => *ident = Ident::Total,
                _ => {}
            }
        } else {
            i += 1;
        }
    }
}

'''
s = s[:a] + new2 + s[b:]
s = s.replace('use crate::expr::{self, Kind, Node, Scope};', 'use crate::expr::{self, Node, Scope};').replace('use crate::regex::Regex;\n', '')
s = s.replace('const CLAUSE_RE', '#[allow(dead_code)]\nconst CLAUSE_RE')
open(p, 'w').write(s)
