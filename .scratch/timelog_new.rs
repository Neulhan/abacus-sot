// timelog.cc: `i`/`o`/`h`/`b`/`D` timelog lines become xacts.
use crate::amount::*;
use crate::err::*;
use crate::journal::*;
use crate::times::*;
use std::cell::RefCell;

/// One open check-in (time_xact_t).
#[derive(Clone)]
struct TimeXact {
    checkin: DateTime,
    completed: bool,
    account: Option<usize>,
    desc: String,
    note: String,
    pos: SourcePos,
}

thread_local! {
    /// One list of open check-ins per file being parsed (the first is the top-level file's).
    static LOGS: RefCell<Vec<Vec<TimeXact>>> = RefCell::new(vec![Vec::new()]);
}

/// An included file gets its own list of open check-ins.
pub fn push_file() {
    LOGS.with(|l| l.borrow_mut().push(Vec::new()));
}

pub fn pop_file() {
    LOGS.with(|l| {
        let mut l = l.borrow_mut();
        if l.len() > 1 {
            l.pop();
        }
    });
}

fn take_list() -> Vec<TimeXact> {
    LOGS.with(|l| l.borrow_mut().last_mut().map(std::mem::take).unwrap_or_default())
}

fn put_list(v: Vec<TimeXact>) {
    LOGS.with(|l| {
        if let Some(t) = l.borrow_mut().last_mut() {
            *t = v;
        }
    });
}

fn is_ws(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

/// The C string starting at `buf[from]` (up to the first NUL, or the end).
fn cstr_end(buf: &[u8], from: usize) -> usize {
    let mut e = from;
    while e < buf.len() && buf[e] != 0 {
        e += 1;
    }
    e
}

fn skip_ws_at(buf: &[u8], mut p: usize) -> usize {
    while p < buf.len() && is_ws(buf[p]) {
        p += 1;
    }
    p
}

/// next_element(buf + p, variable=true): returns the start of the next element, writing a NUL
/// over the separator exactly as the original does.
fn next_element_var(buf: &mut Vec<u8>, p: usize) -> Option<usize> {
    let mut q = p;
    while q < buf.len() && buf[q] != 0 {
        if is_ws(buf[q]) {
            if buf[q] == b'\t' {
                buf[q] = 0;
                return Some(skip_ws_at(buf, q + 1));
            } else if q + 1 < buf.len() && buf[q + 1] == b' ' {
                buf[q] = 0;
                return Some(skip_ws_at(buf, q + 2));
            }
        }
        q += 1;
    }
    None
}

struct Parsed {
    datetime: String,
    account: String,
    desc: String,
    note: String,
}

/// clock_in_directive / clock_out_directive argument splitting, done on a NUL-terminated byte
/// buffer like the original (`line` starts at `base`). Bytes past the end of a short line are
/// whatever the previous lines left in the buffer, which is why the buffer is passed in.
fn split_clock(buf: &mut Vec<u8>, base: usize) -> Result<Parsed, String> {
    if buf.len() < base + 64 {
        buf.resize(base + 64, 0);
    }
    let line_len = cstr_end(buf, base) - base;
    if line_len < 21 {
        return Err("Clock-in/out directive is too short".to_string());
    }
    let dt = String::from_utf8_lossy(&buf[base + 2..base + 21]).to_string();
    let p = skip_ws_at(buf, base + 22);
    let n = next_element_var(buf, p);
    let end = match n {
        Some(n) => next_element_var(buf, n),
        None => None,
    };
    let text = |buf: &Vec<u8>, at: usize| -> String { String::from_utf8_lossy(&buf[at..cstr_end(buf, at)]).to_string() };
    let end = match end {
        Some(e) if e < buf.len() && buf[e] == b';' => Some(skip_ws_at(buf, e + 1)),
        _ => None,
    };
    Ok(Parsed {
        datetime: dt,
        account: text(buf, p),
        desc: n.map(|n| text(buf, n)).unwrap_or_default(),
        note: end.map(|e| text(buf, e)).unwrap_or_default(),
    })
}

/// Reproduce the parser's line buffer just before line `idx` of the file is read: every line
/// overwrites the front of the buffer and leaves the tail of longer earlier lines behind.
fn stale_buffer(lines: &[&str], idx: usize) -> Vec<u8> {
    // a fresh line buffer: what the allocator left there reads as the program name
    let mut buf: Vec<u8> = vec![0; 64];
    // only the recent lines can matter (a line longer than 22 bytes overwrites what lies beyond)
    let from = idx.saturating_sub(300);
    if from == 0 {
        buf[22..28].copy_from_slice(b"abacus");
    }
    for k in from..idx {
        let raw = lines[k].as_bytes();
        let need = raw.len() + 2;
        if buf.len() < need {
            buf.resize(need + 16, 0);
        }
        buf[..raw.len()].copy_from_slice(raw);
        buf[raw.len()] = 0;
        // trailing whitespace is stripped by NUL-terminating earlier
        let mut len = raw.len();
        while len > 0 && (raw[len - 1] as char).is_ascii_whitespace() {
            len -= 1;
        }
        buf[len] = 0;
        // timelog lines also split the buffer in place
        let mut base = 0;
        if len > 0 && (raw[0] == b'!' || raw[0] == b'@') {
            base = 1;
        }
        if len > base && matches!(raw[base], b'i' | b'I' | b'o' | b'O') && len > base + 1 && is_ws(raw[base + 1]) {
            let _ = split_clock(&mut buf, base);
        }
    }
    buf
}

pub struct ClockCtx<'a> {
    pub path: &'a str,
    /// 1-based line number of the clock line
    pub line_no: usize,
    pub lines: &'a [&'a str],
    pub index: usize,
}

/// Handle one `i`/`I`/`o`/`O` line. `line` is the line text without trailing whitespace and
/// without a leading `!`/`@`. Errors are the bare messages (the caller adds the file context).
pub fn clock_line(j: &mut Journal, line: &str, ctx: &ClockCtx) -> Result<(), String> {
    let capitalized = line.starts_with('I') || line.starts_with('O');
    let is_in = line.starts_with('i') || line.starts_with('I');
    let raw = ctx.lines.get(ctx.index).copied().unwrap_or("").as_bytes();
    let rawlen = raw.len();
    let mut short = rawlen;
    while short > 0 && (raw[short - 1] as char).is_ascii_whitespace() {
        short -= 1;
    }
    // the previous lines only show through a line too short to reach the account column
    let mut buf = if short < 23 { stale_buffer(ctx.lines, ctx.index) } else { vec![0; 64] };
    if buf.len() < rawlen + 2 {
        buf.resize(rawlen + 2, 0);
    }
    buf[..rawlen].copy_from_slice(raw);
    buf[rawlen] = 0;
    let mut stripped = rawlen;
    while stripped > 0 && (raw[stripped - 1] as char).is_ascii_whitespace() {
        stripped -= 1;
    }
    buf[stripped] = 0;
    let _ = line;
    let base = if rawlen > 0 && (raw[0] == b'!' || raw[0] == b'@') { 1 } else { 0 };
    let parsed = split_clock(&mut buf, base)?;
    let pos = SourcePos { path: ctx.path.to_string(), line: ctx.line_no, end_line: ctx.line_no };
    let when = parse_datetime(&parsed.datetime)
        .or_else(|e| parse_datetime(&parsed.datetime.replace('\t', " ")).map_err(|_| e))?;
    let prefix = crate::directives::top_prefix();
    let full = if prefix.is_empty() { parsed.account.clone() } else { format!("{}:{}", prefix, parsed.account) };
    let account = crate::directives::find_checked(j, &full, false)?;
    let ev = TimeXact { checkin: when, completed: capitalized, account: Some(account), desc: parsed.desc, note: parsed.note, pos };
    if is_in {
        let mut list = take_list();
        let dup = list.iter().any(|t| t.account == ev.account);
        if dup {
            put_list(list);
            return Err("Cannot double check-in to the same account".to_string());
        }
        list.push(ev);
        put_list(list);
        Ok(())
    } else {
        let mut list = take_list();
        if list.is_empty() {
            put_list(list);
            return Err("Timelog check-out event without a check-in".to_string());
        }
        let r = clock_out_from(&mut list, ev, j);
        put_list(list);
        r.map(|_| ())
    }
}

fn seconds_between(a: DateTime, b: DateTime) -> i64 {
    (b.date.0 as i64 - a.date.0 as i64) * 86400 + (b.secs as i64 - a.secs as i64)
}

fn clock_out_from(list: &mut Vec<TimeXact>, out: TimeXact, j: &mut Journal) -> Result<usize, String> {
    let mut event: TimeXact;
    let mut out = out;
    if list.len() == 1 {
        event = list.remove(0);
    } else if list.is_empty() {
        return Err("Timelog check-out event without a check-in".to_string());
    } else if out.account.is_none() {
        return Err("When multiple check-ins are active, checking out requires an account".to_string());
    } else {
        match list.iter().position(|t| t.account == out.account) {
            Some(k) => event = list.remove(k),
            None => return Err("Timelog check-out event does not match any current check-ins".to_string()),
        }
    }
    if out.checkin < event.checkin {
        return Err("Timelog check-out date less than corresponding check-in".to_string());
    }
    if !out.desc.is_empty() && event.desc.is_empty() {
        event.desc = std::mem::take(&mut out.desc);
    }
    if !out.note.is_empty() && event.note.is_empty() {
        event.note = out.note.clone();
    }
    if !j.day_break {
        create_xact(j, &event, &out)?;
        Ok(1)
    } else {
        let mut begin = event.clone();
        let mut count = 0;
        while begin.checkin < out.checkin {
            let days_end = DateTime { date: begin.checkin.date.add_days(1), secs: 0 };
            if out.checkin <= days_end {
                create_xact(j, &begin, &out)?;
                count += 1;
                break;
            } else {
                let mut end = out.clone();
                end.checkin = days_end;
                create_xact(j, &begin, &end)?;
                count += 1;
                begin.checkin = end.checkin;
            }
        }
        Ok(count)
    }
}

fn create_xact(j: &mut Journal, inn: &TimeXact, out: &TimeXact) -> Result<(), String> {
    let mut secs = seconds_between(inn.checkin, out.checkin);
    if j.time_round > 0 && secs > 0 {
        let r = j.time_round;
        secs = ((secs + r - 1) / r) * r;
    }
    let (amt, _) = Amount::parse(&format!("{}s", secs), 0)?;
    let state = if out.completed { State::Cleared } else { State::Uncleared };
    let xi = j.xacts.len();
    let mut xact = Xact {
        date: inn.checkin.date,
        aux: None,
        state: State::Uncleared,
        code: out.desc.clone(),
        payee: inn.desc.clone(),
        note: String::new(),
        tags: vec![],
        posts: vec![],
        ext: XactExt::default(),
    };
    xact.ext.code_present = true;
    xact.ext.pos = Some(inn.pos.clone());
    if !inn.note.is_empty() {
        xact.note = inn.note.clone();
        parse_tags(&inn.note, &mut xact.tags);
    }
    let name = inn.account.map(|a| j.accounts[a].full.clone()).unwrap_or_default();
    let name = j.expand_alias(&name);
    let ai = crate::directives::find_checked(j, &name, false)?;
    let mut pids = vec![];
    let mut ext = PostExt::default();
    ext.pos = Some(inn.pos.clone());
    ext.checkin = Some(inn.checkin);
    ext.checkout = Some(out.checkin);
    let pid = j.posts.len();
    j.posts.push(Post {
        xact: xi,
        account: ai,
        amount: Some(amt.clone()),
        cost: None,
        state: Some(state),
        virt: 0,
        date: None,
        aux: None,
        note: String::new(),
        tags: vec![],
        generated: false,
        cost_calculated: false,
        ext,
    });
    j.accounts[ai].posts.push(pid);
    pids.push(pid);
    if let Some(b) = j.bucket.clone() {
        let bi = crate::directives::find_checked(j, &b, false)?;
        let bid = j.posts.len();
        j.posts.push(Post {
            xact: xi,
            account: bi,
            amount: Some(amt.neg()),
            cost: None,
            state: Some(state),
            virt: 0,
            date: None,
            aux: None,
            note: String::new(),
            tags: vec![],
            generated: false,
            cost_calculated: false,
            ext: PostExt::default(),
        });
        j.accounts[bi].posts.push(bid);
        pids.push(bid);
    }
    xact.posts = pids;
    j.xacts.push(xact);
    Ok(())
}

/// Handle one timelog line (`i 2012/01/01 09:00:00 Account  payee` etc.). `line` has its leading letter.
/// (No file context: use `clock_line` from the parser.)
pub fn handle_timelog_line(j: &mut Journal, line: &str) -> Out<()> {
    let lines = [line];
    let ctx = ClockCtx { path: "", line_no: 1, lines: &lines, index: 0 };
    match clock_line(j, line, &ctx) {
        Ok(()) => Ok(()),
        Err(m) => fail_msg(&m),
    }
}

/// End of input: close any entry still checked in.
pub fn finish_timelog(j: &mut Journal) -> Out<()> {
    let now = current_time();
    let mut list = take_list();
    list.retain(|t| !(now < t.checkin));
    let accounts: Vec<Option<usize>> = list.iter().map(|t| t.account).collect();
    let mut res = Ok(());
    for a in accounts {
        let out = TimeXact { checkin: now, completed: false, account: a, desc: String::new(), note: String::new(), pos: SourcePos::default() };
        if let Err(m) = clock_out_from(&mut list, out, j) {
            res = fail_msg(&m);
            break;
        }
    }
    put_list(Vec::new());
    res
}
