// `generate` (generate.cc): random journal for testing. Precommand: needs no journal.
//
// The original draws from a Boost mt19937 through uniform_int / uniform_real
// variate generators that all share one engine, so the draw order matters.
// Each generated transaction is parsed and then printed by `print` before the next one
// is generated (precisions learned while parsing show in later transactions).
use crate::err::*;
use crate::amount::*;
use crate::journal::{Journal, State};
use crate::width::justify_into;
use crate::opts::Opts;
use crate::report::Ctx;
use crate::times::*;

struct Mt {
    st: [u32; 624],
    idx: usize,
}

impl Mt {
    fn new(seed: u32) -> Mt {
        let mut st = [0u32; 624];
        st[0] = seed;
        for i in 1..624 {
            st[i] = 1812433253u32.wrapping_mul(st[i - 1] ^ (st[i - 1] >> 30)).wrapping_add(i as u32);
        }
        Mt { st, idx: 624 }
    }
    fn next(&mut self) -> u32 {
        if self.idx >= 624 {
            for i in 0..624 {
                let y = (self.st[i] & 0x8000_0000) | (self.st[(i + 1) % 624] & 0x7fff_ffff);
                let mut v = self.st[(i + 397) % 624] ^ (y >> 1);
                if y & 1 != 0 {
                    v ^= 0x9908_b0df;
                }
                self.st[i] = v;
            }
            self.idx = 0;
        }
        let mut y = self.st[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }
    /// uniform_int over [lo, hi] (Boost's bucket rejection method on a 32-bit engine)
    fn int(&mut self, lo: i64, hi: i64) -> i64 {
        let range = (hi - lo) as u64;
        if range == 0 {
            return lo;
        }
        let brange: u64 = 0xffff_ffff;
        if range >= brange {
            return lo + self.next() as i64;
        }
        let mut bucket = brange / (range + 1);
        if brange % (range + 1) == range {
            bucket += 1;
        }
        loop {
            let r = self.next() as u64 / bucket;
            if r <= range {
                return lo + r as i64;
            }
        }
    }
    /// uniform_real over [lo, hi)
    fn real(&mut self, lo: f64, hi: f64) -> f64 {
        let u = self.next() as f64 / (4294967295.0 + 1.0);
        u * (hi - lo) + lo
    }
}

fn fmt_double(v: f64) -> String {
    fmt_g(v, 6)
}

/// `%g` with `p` significant digits (an ostream double with precision p; 6 by default).
pub fn fmt_g(v: f64, p: usize) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let p = p.max(1);
    let e = format!("{:.*e}", p - 1, v);
    let (mant, exp) = match e.split_once('e') {
        Some((m, x)) => (m.to_string(), x.parse::<i32>().unwrap_or(0)),
        None => (e.clone(), 0),
    };
    if exp < -4 || exp >= p as i32 {
        let m = if mant.contains('.') { mant.trim_end_matches('0').trim_end_matches('.').to_string() } else { mant };
        let sign = if exp < 0 { '-' } else { '+' };
        return format!("{}e{}{:02}", m, sign, exp.abs());
    }
    let prec = (p as i32 - 1 - exp).max(0) as usize;
    let s = format!("{:.*}", prec, v);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

struct Gen {
    r: Mt,
    next_date: Date,
    next_aux_date: Date,
}

impl Gen {
    fn truth(&mut self) -> i64 {
        self.r.int(0, 1)
    }
    fn three(&mut self) -> i64 {
        self.r.int(1, 3)
    }
    fn six(&mut self) -> i64 {
        self.r.int(1, 6)
    }
    fn strlen(&mut self) -> i64 {
        self.r.int(1, 40)
    }
    fn pos(&mut self) -> f64 {
        self.r.real(1.0, 10000.0)
    }
    fn neg(&mut self) -> f64 {
        self.r.real(-10000.0, -1.0)
    }

    fn date(&mut self, out: &mut String) {
        let y = self.r.int(1900, 2300);
        let m = self.r.int(1, 12);
        let d = self.r.int(1, 28);
        out.push_str(&format!("{:04}/{:02}/{:02}", y, m, d));
    }

    fn string(&mut self, out: &mut String, len: i64, only_alpha: bool) {
        let mut last = -1;
        let mut first = true;
        let mut i = 0i64;
        while i < len {
            let next = if only_alpha { 3 } else { self.three() };
            let mut output = true;
            match next {
                1 => {
                    if !first && last == 3 && self.strlen() % 10 == 0 && i + 1 != len {
                        out.push(':');
                    } else {
                        i -= 1;
                        output = false;
                    }
                }
                2 => {
                    if !first && last == 3 && self.strlen() % 20 == 0 && i + 1 != len {
                        out.push(' ');
                    } else {
                        i -= 1;
                        output = false;
                    }
                }
                3 => {
                    let kind = self.three();
                    if kind == 1 {
                        out.push(self.r.int('A' as i64, 'Z' as i64) as u8 as char);
                    } else if kind == 2 {
                        out.push(self.r.int('a' as i64, 'z' as i64) as u8 as char);
                    } else if kind == 3 {
                        if !only_alpha && !first {
                            out.push(self.r.int('0' as i64, '9' as i64) as u8 as char);
                        } else {
                            i -= 1;
                            output = false;
                        }
                    }
                }
                _ => {}
            }
            if output {
                last = next;
                first = false;
            }
            i += 1;
        }
    }

    /// Returns (must_balance, is_virtual)
    fn account(&mut self, out: &mut String, no_virtual: bool) -> (bool, bool) {
        let mut must_balance = true;
        let mut is_virtual = false;
        if !no_virtual {
            match self.three() {
                1 => {
                    out.push('[');
                    is_virtual = true;
                }
                2 => {
                    out.push('(');
                    must_balance = false;
                    is_virtual = true;
                }
                _ => {}
            }
        }
        let n = self.strlen();
        self.string(out, n, false);
        if is_virtual {
            out.push(if must_balance { ']' } else { ')' });
        }
        (must_balance, is_virtual)
    }

    fn commodity(&mut self, out: &mut String, exclude: &str) -> String {
        const BAD: [&str; 13] = ["h", "m", "s", "and", "any", "all", "div", "false", "or", "not", "true", "if", "else"];
        loop {
            let mut buf = String::new();
            let n = self.six();
            self.string(&mut buf, n, true);
            if buf == exclude || BAD.contains(&buf.as_str()) {
                continue;
            }
            out.push_str(&buf);
            return buf;
        }
    }

    /// Returns (text, commodity symbol)
    fn amount(&mut self, out: &mut String, no_negative: bool, exclude: &str) -> (String, String) {
        let mut buf = String::new();
        let comm;
        if self.truth() != 0 {
            comm = self.commodity(&mut buf, exclude);
            if self.truth() != 0 {
                buf.push(' ');
            }
            if no_negative || self.truth() != 0 {
                let v = self.pos();
                buf.push_str(&fmt_double(v));
            } else {
                let v = self.neg();
                buf.push_str(&fmt_double(v));
            }
        } else {
            if no_negative || self.truth() != 0 {
                let v = self.pos();
                buf.push_str(&fmt_double(v));
            } else {
                let v = self.neg();
                buf.push_str(&fmt_double(v));
            }
            if self.truth() != 0 {
                buf.push(' ');
            }
            comm = self.commodity(&mut buf, exclude);
        }
        if !no_negative && self.three() == 1 {
            if self.three() == 1 {
                buf.push_str(" {");
                let mut t = String::new();
                self.amount(&mut t, true, "");
                buf.push_str(&t);
                buf.push('}');
            }
            if self.six() == 1 {
                buf.push_str(" [");
                self.date(&mut buf);
                buf.push(']');
            }
            if self.six() == 1 {
                buf.push_str(" (");
                let n = self.six();
                self.string(&mut buf, n, false);
                buf.push(')');
            }
        }
        out.push_str(&buf);
        (buf, comm)
    }

    fn note(&mut self, out: &mut String) {
        out.push_str("\n    ; ");
        let n = self.strlen();
        self.string(out, n, false);
    }

    fn post(&mut self, out: &mut String, no_amount: bool) -> (bool, bool) {
        out.push_str("    ");
        let (must_balance, is_virtual) = self.account(out, no_amount);
        out.push_str("  ");
        if !no_amount {
            let (text, comm) = self.amount(out, false, "");
            // The original reads the generated amount back as a value, which teaches the
            // commodity its display style and precision before the transaction is parsed.
            let _ = Amount::parse(&text, 0);
            if self.truth() != 0 {
                let mut buf = String::new();
                buf.push_str(if self.truth() != 0 { " @ " } else { " @@ " });
                let (t, _) = self.amount(&mut buf, true, &comm);
                let _ = Amount::parse(&t, 0);
                if !t.is_empty() {
                    out.push_str(&buf);
                }
            }
        }
        if self.truth() != 0 {
            self.note(out);
        }
        out.push('\n');
        (must_balance, is_virtual)
    }

    fn xact(&mut self) -> String {
        let mut out = String::new();
        out.push_str(&format_date_written(self.next_date));
        let n = self.six();
        self.next_date = self.next_date.add_days(n as i32);
        if self.truth() != 0 {
            out.push('=');
            out.push_str(&format_date_written(self.next_aux_date));
            let n = self.six();
            self.next_aux_date = self.next_aux_date.add_days(n as i32);
        }
        out.push(' ');
        match self.three() {
            1 => out.push_str("* "),
            2 => out.push_str("! "),
            _ => {}
        }
        out.push('(');
        let n = self.six();
        self.string(&mut out, n, false);
        out.push_str(") ");
        let n = self.strlen();
        self.string(&mut out, n, false);
        if self.truth() != 0 {
            self.note(&mut out);
        }
        out.push('\n');

        let count = self.three() * 2;
        let mut real_mb = false;
        let mut virt_mb = false;
        for _ in 0..count {
            let (mb, virt) = self.post(&mut out, false);
            if mb {
                if virt {
                    virt_mb = true;
                } else {
                    real_mb = true;
                }
            }
        }
        if real_mb {
            self.post(&mut out, true);
        }
        if virt_mb {
            out.push_str("    [");
            let n = self.strlen();
            self.string(&mut out, n, false);
            out.push_str("]\n");
        }
        out.push('\n');
        out
    }
}

fn new_gen(seed: u32) -> Gen {
    let mut g = Gen { r: Mt::new(seed), next_date: Date(0), next_aux_date: Date(0) };
    let mut b = String::new();
    g.date(&mut b);
    g.next_date = parse_date(&b).unwrap_or(Date(0));
    let mut b = String::new();
    g.date(&mut b);
    g.next_aux_date = parse_date(&b).unwrap_or(Date(0));
    g
}

/// The text of the first `quantity` generated transactions for `seed` (no parsing).
pub fn generate_texts(seed: u32, quantity: u32) -> Vec<String> {
    let mut g = new_gen(seed);
    (0..quantity).map(|_| g.xact()).collect()
}

/// boost::lexical_cast<unsigned int>: a leading '-' wraps around.
fn lex_uint(s: &str) -> Out<u32> {
    let t = s.trim_start_matches('+');
    let (neg, digits) = match t.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, t),
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return fail_msg("bad lexical cast: source type value could not be interpreted as target");
    }
    match digits.parse::<u64>() {
        Ok(v) if v <= u32::MAX as u64 => Ok(if neg { (v as u32).wrapping_neg() } else { v as u32 }),
        _ => fail_msg("bad lexical cast: source type value could not be interpreted as target"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn first_xact_seed_1() {
        let t = super::generate_texts(1, 1);
        assert!(t[0].starts_with("2067/12/21=2273/01/04 * (y) ifl9Cw804I4zD2HC4P5kqj\n    ; j5d3m6 1b2o\n"));
    }
}

pub fn run(o: &Opts, _args: &[String], out: &mut String) -> Out<()> {
    let mut seed = match o.get("seed") {
        Some(s) => lex_uint(s)?,
        None => 0,
    };
    let quantity = match o.get("head") {
        Some(s) => lex_uint(s)?,
        None => 50,
    };
    if seed == 0 {
        // std::time(nullptr): the real clock, not --now
        let t = real_now();
        seed = (t.date.0 as i64 * 86400 + t.secs as i64) as u32;
    }
    let mut po = o.clone();
    po.unset("head");
    po.unset("seed");
    let mut g = new_gen(seed);
    // The original parses each transaction as it goes, but `print` only collects the
    // transactions and writes them when the run ends, so parse everything first.
    let mut j = Journal::default();
    for _ in 0..quantity {
        let text = g.xact();
        let before = j.errors.len();
        j.parse_file_text(&text, "", 0);
        if j.errors.len() > before {
            let mut m: String = j.errors[before..].concat();
            m.push_str(&format!("While parsing generated transaction (seed {}):\n{}", seed, text));
            return fail_raw(m);
        }
    }
    print_xacts(&j, &po, out);
    Ok(())
}

fn print_note(out: &mut String, note: &str, next_line: bool, columns: usize, prior: usize) {
    if next_line || (columns > 0 && (columns <= prior + 3 || note.chars().count() > columns - (prior + 3))) {
        out.push_str("\n    ;");
    } else {
        out.push_str("  ;");
    }
    // the stored note has its leading blank trimmed; the original keeps it
    out.push(' ');
    let mut sep = false;
    for c in note.chars() {
        if c == '\n' {
            sep = true;
        } else {
            if sep {
                out.push_str("\n    ; ");
                sep = false;
            }
            out.push(c);
        }
    }
}

/// print.cc `print_xacts` for the transactions of `j`, in order, separated by a blank line.
fn print_xacts(j: &Journal, o: &Opts, out: &mut String) {
    let columns: usize = o.get("columns").and_then(|s| s.trim().parse().ok()).unwrap_or(80);
    let account_width0: usize = o.get("account_width").and_then(|s| s.trim().parse().ok()).unwrap_or(36);
    let amount_width: i32 = o.get("amount_width").and_then(|s| s.trim().parse().ok()).unwrap_or(12);
    let fmt = |d: Date| match o.get("date_format") {
        Some(f) => strftime(f, d, 0),
        None => format_date_written(d),
    };
    for (xi, x) in j.xacts.iter().enumerate() {
        if xi > 0 {
            out.push('\n');
        }
        let mut leader = fmt(x.date);
        if let Some(a) = x.aux {
            leader.push('=');
            leader.push_str(&fmt(a));
        }
        leader.push(' ');
        leader.push_str(match x.state {
            State::Cleared => "* ",
            State::Pending => "! ",
            _ => "",
        });
        if !x.code.is_empty() {
            leader.push_str(&format!("({}) ", x.code));
        }
        leader.push_str(&x.payee);
        out.push_str(&leader);
        if !x.note.is_empty() {
            print_note(out, &x.note, x.ext.note_on_next_line, columns, leader.chars().count());
        }
        out.push('\n');

        let pids: Vec<usize> = x.posts.clone();
        let name_of = |pid: usize| -> String {
            let p = &j.posts[pid];
            let mut s = String::new();
            if x.state == State::Uncleared {
                match p.state {
                    Some(State::Cleared) => s.push_str("* "),
                    Some(State::Pending) => s.push_str("! "),
                    _ => {}
                }
            }
            let full = &j.accounts[p.account].full;
            match p.virt {
                2 => s.push_str(&format!("[{}]", full)),
                1 => s.push_str(&format!("({})", full)),
                _ => s.push_str(full),
            }
            s
        };
        let mut account_width = account_width0;
        for &pid in &pids {
            account_width = account_width.max(name_of(pid).chars().count());
        }
        for &pid in &pids {
            let p = &j.posts[pid];
            if p.generated {
                continue;
            }
            out.push_str("    ");
            let name = name_of(pid);
            if p.ext.calculated {
                out.push_str(&name);
            } else {
                out.push_str(&name);
                let slip = account_width - name.chars().count();
                let mut amt = String::new();
                let mut shown: Option<Amount> = None;
                if let Some(a) = &p.amount {
                    let mut a = a.clone();
                    // Cost plus a user tag: the lot price and date are filled in and shown.
                    if let (Some(cost), Some(ann)) = (&p.cost, a.annotation()) {
                        if ann.tag.is_some() && ann.price.is_none() && !a.is_realzero() {
                            let mut ann = ann.clone();
                            if let Ok(mut unit) = cost.div(&a) {
                                unit = unit.abs();
                                let round = a.prec as i32 + comm_precision(cost.comm) as i32 + EXTEND as i32;
                                unit.roundto(round);
                                ann.price = Some(Box::new(unit));
                            }
                            if ann.date.is_none() {
                                ann.date = Some(p.date.unwrap_or(x.date));
                            }
                            ann.flags = 0;
                            a = a.annotate(&ann);
                        }
                    }
                    let text = a.print_flags(true);
                    justify_into(&mut amt, &text, amount_width, true);
                    shown = Some(a);
                }
                let lead = amt.len() - amt.trim_start().len();
                let mut trailer = String::new();
                if slip + lead < 2 {
                    trailer.push_str(&" ".repeat(2 - (slip + lead)));
                }
                trailer.push_str(&amt);
                if let (Some(cost), Some(a)) = (&p.cost, &shown) {
                    if !p.cost_calculated {
                        let op = if p.ext.cost_in_full { "@@" } else { "@" };
                        let v = if p.ext.cost_in_full { Some(cost.abs()) } else { cost.div(a).ok().map(|u| u.abs()) };
                        if let Some(v) = v {
                            trailer.push_str(&format!(" {} {}", op, v));
                        }
                    }
                }
                if !trailer.is_empty() {
                    if slip > 0 {
                        out.push_str(&" ".repeat(slip));
                    }
                    out.push_str(&trailer);
                }
            }
            if !p.note.is_empty() {
                print_note(out, &p.note, p.ext.note_on_next_line, columns, 4 + account_width);
            }
            out.push('\n');
        }
    }
}
