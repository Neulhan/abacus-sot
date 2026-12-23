fn kw_at(cs: &[char], i: usize) -> Option<(String, usize)> {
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

