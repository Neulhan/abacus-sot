// `convert` (convert.cc + csv.cc): read a CSV file, print it as transactions.
//
// The first (non-comment) line names the columns; every later line becomes one transaction made of
// an "expense" post (account taken from `account ... payee` rules, `--auto-match`, or
// Expenses:Unknown) and a balancing post on the bucket account (`--account`, default
// Equity:Unknown).  The transactions are put into a copy of the journal that holds nothing else and
// printed all together once the file has been read.
use crate::amount::*;
use crate::err::*;
use crate::journal::*;
use crate::regex::Regex;
use crate::report::Ctx;
use crate::times::*;

// ---------------------------------------------------------------------------------------------
// SHA-1 (the UUID of an imported line)

fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

// ---------------------------------------------------------------------------------------------
// reading fields (csv_reader::read_field, with the stream's eof/fail behaviour)

struct Rd {
    cs: Vec<char>,
    pos: usize,
    eof: bool,
}

impl Rd {
    fn new(line: &str) -> Rd {
        Rd { cs: line.chars().collect(), pos: 0, eof: false }
    }
    /// istream::get(char&): on failure `x` keeps its old value
    fn get_into(&mut self, x: &mut char) -> bool {
        if self.pos < self.cs.len() {
            *x = self.cs[self.pos];
            self.pos += 1;
            true
        } else {
            self.eof = true;
            false
        }
    }
    fn peek(&mut self) -> Option<char> {
        if self.pos < self.cs.len() {
            Some(self.cs[self.pos])
        } else {
            self.eof = true;
            None
        }
    }
}

fn read_field(rd: &mut Rd, sep: char) -> String {
    let mut field = String::new();
    let pk = rd.peek();
    if pk == Some('"') || pk == Some('|') {
        let mut c = '\0';
        rd.get_into(&mut c);
        let mut x = '\0';
        while !rd.eof {
            rd.get_into(&mut x);
            if x == '\\' {
                rd.get_into(&mut x);
            } else if x == '"' && rd.peek() == Some('"') {
                rd.get_into(&mut x);
            } else if x == c {
                if x == '|' {
                    if rd.pos > 0 {
                        rd.pos -= 1;
                    }
                } else if rd.peek() == Some(sep) {
                    let mut t = '\0';
                    rd.get_into(&mut t);
                }
                break;
            }
            if x != '\0' {
                field.push(x);
            }
        }
    } else {
        while !rd.eof {
            let mut c = '\0';
            if rd.get_into(&mut c) {
                if c == sep {
                    break;
                }
                if c != '\0' {
                    field.push(c);
                }
            }
        }
    }
    field.trim().to_string()
}

#[derive(Clone, Copy, PartialEq)]
enum Fld {
    Date,
    DateAux,
    Code,
    Payee,
    Credit,
    Debit,
    Cost,
    Total,
    Note,
    Unknown,
}

fn header_masks() -> Vec<(Regex, Fld)> {
    let defs: [(&str, Fld); 10] = [
        ("^(aux([_ ]?date)?|posted( ?date)?)$", Fld::DateAux),
        ("date", Fld::Date),
        ("code", Fld::Code),
        ("(payee|desc(ription)?|title)", Fld::Payee),
        ("credit|amount", Fld::Credit),
        ("debit", Fld::Debit),
        ("cost", Fld::Cost),
        ("total", Fld::Total),
        ("note", Fld::Note),
        ("", Fld::Unknown),
    ];
    defs.iter().map(|(p, f)| (Regex::new(p, true).unwrap(), *f)).collect()
}

struct Row {
    date: Date,
    aux: Option<Date>,
    code: String,
    payee: String,
    note: String,
    tags: Vec<(String, String)>,
    amount: Option<Amount>,
    cost: Option<Amount>,
    bal_amount: Option<Amount>,
    assigned: Option<Amount>,
}

fn set_tag(tags: &mut Vec<(String, String)>, k: &str, v: &str) {
    if let Some(t) = tags.iter_mut().find(|t| t.0 == k) {
        t.1 = v.to_string();
    } else {
        tags.push((k.to_string(), v.to_string()));
    }
}

fn default_comm() -> Option<CommId> {
    with_pool(|p| p.default_comm).filter(|c| *c != 0)
}

fn parse_amt(field: &str) -> Result<Amount, String> {
    let (mut a, _) = Amount::parse(field, PARSE_NO_REDUCE)?;
    if !a.has_commodity() {
        if let Some(dc) = default_comm() {
            a.set_comm(dc);
        }
    }
    Ok(a)
}

fn read_row(line: &str, index: &[Fld], names: &[String], sep: char, rich: bool) -> Result<Row, String> {
    let mut rd = Rd::new(line);
    let mut row = Row {
        date: Date(0),
        aux: None,
        code: String::new(),
        payee: String::new(),
        note: String::new(),
        tags: vec![],
        amount: None,
        cost: None,
        bal_amount: None,
        assigned: None,
    };
    let mut have_date = false;
    let mut amt: Option<Amount> = None;
    let mut total = String::new();
    let mut n = 0;
    while !rd.eof && n < index.len() {
        let field = read_field(&mut rd, sep);
        match index[n] {
            Fld::Date => {
                if !field.is_empty() {
                    row.date = parse_date(&field)?;
                    have_date = true;
                }
            }
            Fld::DateAux => {
                if !field.is_empty() {
                    row.aux = Some(parse_date(&field)?);
                }
            }
            Fld::Code => {
                if !field.is_empty() {
                    row.code = field;
                }
            }
            Fld::Payee => row.payee = field,
            Fld::Debit | Fld::Credit => {
                if !field.is_empty() {
                    let mut a = parse_amt(&field)?;
                    if index[n] == Fld::Debit && a.sign() > 0 {
                        a = a.neg();
                    }
                    if row.amount.is_some() {
                        return Err("Only one of credit, debit, or amount may have a value per transaction".to_string());
                    }
                    row.amount = Some(a.clone());
                    amt = Some(a);
                }
            }
            Fld::Cost => {
                if !field.is_empty() {
                    let a = parse_amt(&field)?;
                    row.cost = Some(a.clone());
                    amt = Some(a);
                }
            }
            Fld::Total => total = field,
            Fld::Note => {
                if !field.is_empty() {
                    row.note = field;
                }
            }
            Fld::Unknown => {
                if !names[n].is_empty() && !field.is_empty() {
                    set_tag(&mut row.tags, &names[n], &field);
                }
            }
        }
        n += 1;
    }
    if !have_date {
        return Err("CSV line is missing a date field".to_string());
    }
    if let (Some(c), Some(a)) = (&row.cost, &row.amount) {
        if a.comm == c.comm {
            row.cost = None;
            amt = Some(a.clone());
        }
    }
    if rich {
        set_tag(&mut row.tags, "Imported", &format_date_written(current_date()));
        set_tag(&mut row.tags, "CSV", line);
    }
    if let Some(a) = &amt {
        row.bal_amount = Some(a.neg());
    }
    if !total.is_empty() {
        row.assigned = Some(parse_amt(&total)?);
    }
    Ok(row)
}

// ---------------------------------------------------------------------------------------------
// account lookup

/// `account` directives with a `payee` rule, in the order the accounts were created.
fn payee_rules(j: &Journal) -> Vec<(Regex, usize)> {
    let mut v: Vec<(usize, Vec<String>)> = vec![];
    for (name, d) in j.account_decls.iter() {
        if d.payee_masks.is_empty() {
            continue;
        }
        if let Some(&i) = j.acct_map.get(name) {
            v.push((i, d.payee_masks.clone()));
        }
    }
    v.sort_by_key(|x| x.0);
    let mut out = vec![];
    for (i, masks) in v {
        for m in masks {
            if let Ok(re) = Regex::new(&m, true) {
                out.push((re, i));
            }
        }
    }
    out
}

fn rule_account(rules: &[(Regex, usize)], payee: &str) -> Option<usize> {
    rules.iter().find(|(re, _)| re.is_match(payee)).map(|r| r.1)
}

fn payee_tag(p: &Post) -> String {
    if let Some(v) = &p.ext.payee {
        return v.clone();
    }
    p.tags.iter().find(|t| t.0.eq_ignore_ascii_case("Payee")).map(|t| t.1.clone()).unwrap_or_default()
}

/// lookup.cc `lookup_probable_account`: the account used most among the five best payee matches.
fn probable_account(j: &Journal, ident: &str, bucket: Option<usize>) -> Option<usize> {
    let lident: Vec<char> = ident.chars().map(|c| c.to_ascii_lowercase()).collect();
    let mut scores: Vec<(usize, i32)> = vec![];
    for xi in (0..j.xacts.len()).rev() {
        let x = &j.xacts[xi];
        let mut cands = vec![x.payee.clone()];
        for &pid in &x.posts {
            let t = payee_tag(&j.posts[pid]);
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
            best = best.max(crate::cmd::draft::score_payee(&lident, c));
        }
        if best >= 30 {
            scores.push((xi, best));
        }
        if exact {
            break;
        }
    }
    scores.sort_by(|a, b| b.1.cmp(&a.1));
    let mut usage: Vec<(usize, i32)> = vec![];
    let mut decay = 0;
    for (xi, sc) in scores.iter().take(5) {
        for &pid in &j.xacts[*xi].posts {
            let p = &j.posts[pid];
            if !p.generated && Some(p.account) != bucket {
                if let Some(u) = usage.iter_mut().find(|u| u.0 == p.account) {
                    u.1 += sc - decay;
                } else {
                    usage.push((p.account, sc - decay));
                }
            }
            decay += 1;
        }
    }
    usage.sort_by_key(|u| u.0);
    let mut best: Option<(usize, i32)> = None;
    for u in usage {
        if best.is_none_or(|b| u.1 > b.1) {
            best = Some(u);
        }
    }
    best.map(|b| b.0)
}

// ---------------------------------------------------------------------------------------------

fn blank_post(account: usize, xact: usize) -> Post {
    Post {
        xact,
        account,
        amount: None,
        cost: None,
        state: Some(State::Cleared),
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

fn abs_path(p: &str) -> String {
    if p.starts_with('/') {
        return p.to_string();
    }
    match std::env::current_dir() {
        Ok(d) => format!("{}/{}", d.to_string_lossy(), p),
        Err(_) => p.to_string(),
    }
}

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let o = ctx.o;
    let j = ctx.j;
    let bucket_name = match o.get("account") {
        Some(a) => a.clone(),
        None => "Equity:Unknown".to_string(),
    };
    let first = match args.first() {
        Some(a) => a.clone(),
        None => return fail_msg("Too few arguments to function"),
    };
    let path = abs_path(&first);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(_) => return fail_msg(&format!("Cannot read journal file \"{}\"", path)),
    };
    let text = String::from_utf8_lossy(&bytes).to_string();
    let mut sep = ',';
    if let Some(s) = o.get("csv_separator") {
        if s == "\\t" || s == "tab" {
            sep = '\t';
        } else if let Some(c) = s.chars().next() {
            sep = c;
        }
    }
    let rich = o.has("rich_data");
    let invert = o.has("invert");
    let auto_match = o.has("auto_match");

    // lines as getline would return them
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let mut next = 0usize;
    let mut next_line = || -> Option<String> {
        while next < lines.len() && lines[next].starts_with('#') {
            next += 1;
        }
        if next >= lines.len() {
            return None;
        }
        let l = lines[next].to_string();
        next += 1;
        Some(l)
    };

    let masks = header_masks();
    let mut index: Vec<Fld> = vec![];
    let mut names: Vec<String> = vec![];
    if let Some(h) = next_line() {
        let mut rd = Rd::new(&h);
        while !rd.eof {
            let field = read_field(&mut rd, sep);
            names.push(field.clone());
            for (re, f) in &masks {
                if re.is_match(&field) {
                    index.push(*f);
                    break;
                }
            }
        }
    }

    let rules = payee_rules(j);
    let mut j3 = j.clone();
    j3.xacts.clear();
    j3.posts.clear();
    for a in j3.accounts.iter_mut() {
        a.posts.clear();
    }
    let bucket = j3.find_account(&bucket_name, false);
    let unknown = j3.find_account("Expenses:Unknown", false);
    let bucket_in_j = j.acct_map.get(&bucket_name).copied();

    let mut linenum = 0usize;
    let mut printed: Vec<usize> = vec![];
    loop {
        if index.is_empty() {
            break;
        }
        let line = match next_line() {
            Some(l) => l,
            None => break,
        };
        linenum += 1;
        let fail = |msg: &str| -> Out<()> {
            fail_raw(format!("While parsing file \"{}\", line {}:\nWhile parsing CSV line:\n  {}\n\nError: {}\n", path, linenum, line, msg))
        };
        let mut row = match read_row(&line, &index, &names, sep, rich) {
            Ok(r) => r,
            Err(m) => return fail(&m),
        };
        // payee aliases
        let mut payee = row.payee.clone();
        for (pat, to) in &j.payee_aliases {
            if let Ok(re) = Regex::new(pat, true) {
                if re.is_match(&row.payee) {
                    payee = to.clone();
                    break;
                }
            }
        }
        row.payee = payee;
        let mut acct: Option<usize> = rule_account(&rules, &row.payee).map(|i| {
            let n = j.accounts[i].full.clone();
            n
        }).map(|n| j3.find_account(&n, false));

        if invert {
            row.amount = row.amount.take().map(|a| a.neg());
            row.bal_amount = row.bal_amount.take().map(|a| a.neg());
            row.cost = row.cost.take().map(|a| a.neg());
        }
        let ref_id = match row.tags.iter().find(|t| t.0 == "UUID") {
            Some(t) => t.1.clone(),
            None => sha1_hex(line.as_bytes()),
        };
        let known = j.xacts.iter().any(|x| x.tags.iter().any(|t| t.0 == "UUID" && t.1 == ref_id));
        if known {
            continue;
        }
        if rich && !row.tags.iter().any(|t| t.0 == "UUID") {
            set_tag(&mut row.tags, "UUID", &ref_id);
        }
        if let Some((_, mapped)) = j.payee_uuids.iter().find(|(u, _)| *u == ref_id) {
            row.payee = mapped.clone();
            if acct.is_none() {
                acct = rule_account(&rules, &row.payee).map(|i| {
                    let n = j.accounts[i].full.clone();
                    n
                }).map(|n| j3.find_account(&n, false));
            }
        }
        let acct = match acct {
            Some(a) => a,
            None => {
                let found = if auto_match { probable_account(j, &row.payee, bucket_in_j) } else { None };
                match found {
                    Some(i) => {
                        let n = j.accounts[i].full.clone();
                        j3.find_account(&n, false)
                    }
                    None => unknown,
                }
            }
        };

        let xi = j3.xacts.len();
        let mut x = Xact {
            date: row.date,
            aux: row.aux,
            state: State::Cleared,
            code: row.code.clone(),
            payee: row.payee.clone(),
            note: row.note.clone(),
            tags: row.tags.clone(),
            posts: vec![],
            ext: XactExt::default(),
        };
        x.ext.plain_tags = row.tags.iter().map(|t| t.0.clone()).collect();
        x.ext.sequence = j3.sequence;
        let mut p1 = blank_post(acct, xi);
        p1.amount = row.amount.clone();
        if let Some(c) = &row.cost {
            p1.cost = Some(c.clone());
            p1.ext.given_cost = Some(c.clone());
            p1.ext.cost_in_full = true;
        }
        let mut p2 = blank_post(bucket, xi);
        p2.amount = row.bal_amount.clone();
        p2.ext.assigned = row.assigned.clone();
        let pid = j3.posts.len();
        j3.posts.push(p1);
        j3.posts.push(p2);
        x.posts = vec![pid, pid + 1];
        j3.xacts.push(x);
        if let Err(m) = j3.finalize_draft(xi) {
            let msg = match m.rfind("Error: ") {
                Some(p) => m[p + 7..].trim_end_matches('\n').to_string(),
                None => m,
            };
            return fail(&msg);
        }
        printed.push(xi);
    }

    let c3 = Ctx { j: &j3, o };
    let mut firstx = true;
    for xi in printed {
        if !firstx {
            out.push('\n');
        }
        firstx = false;
        crate::cmd::print::print_xact_with(&c3, xi, out, false)?;
    }
    Ok(())
}
