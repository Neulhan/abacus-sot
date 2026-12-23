// Expression function library: the report.cc `lookup` table (abs, round, format_date, justify,
// commodity, market, to_*, ...) plus option-name lookups (`options`, --foo as a value).
//
// Every function sees its arguments the way call_scope_t does: lazily.  The original evaluates an
// argument only when the function touches it, and the error context prints the arguments that were
// never touched as `<#EXPR ...>`.  `Call` records which arguments were touched so the
// "While calling function 'NAME ARGS':" line comes out the same.
use crate::amount::*;
use crate::bigint::BigInt;
use crate::opts::Opts;
use crate::times::*;
use crate::value::*;
use crate::width::{char_width, display_width, justify_into};
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;

thread_local! {
    static OPTS: RefCell<Option<Opts>> = RefCell::new(None);
    static PRINTED: RefCell<String> = RefCell::new(String::new());
}

/// What `print(...)` calls wrote since the last call to this; the caller puts it on stdout
/// ahead of the expression's value, as the original does while evaluating.
pub fn take_printed() -> String {
    PRINTED.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

/// Make `o` the option set that option-name lookups (`flat`, `depth`, ...) and option-driven
/// functions (`strip`, `scrub`, `truncated`) read when the caller has no scope of its own.
pub fn set_options(o: &Opts) {
    OPTS.with(|c| *c.borrow_mut() = Some(o.clone()));
}

fn with_opts<R>(o: Option<&Opts>, f: impl FnOnce(Option<&Opts>) -> R) -> R {
    match o {
        Some(o) => f(Some(o)),
        None => OPTS.with(|c| f(c.borrow().as_ref())),
    }
}

// ---------- failures with context lines ----------

struct Fail {
    pre: Vec<String>,
    msg: String,
}
type R<T> = Result<T, Fail>;

fn fail<T>(msg: &str) -> R<T> {
    Err(Fail { pre: vec![], msg: msg.to_string() })
}
fn failc<T>(pre: String, msg: String) -> R<T> {
    Err(Fail { pre: vec![pre], msg })
}
fn pr(v: &Value) -> String {
    v.print(-1, -1, false)
}

/// The text `evaluate` splits at \u{1}: context lines first, then the message.
fn render(c: &Call, f: Fail) -> String {
    let mut s = String::new();
    for l in &f.pre {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str(&format!("While calling function '{} {}':\n", c.name, c.describe()));
    s.push('\u{1}');
    s.push_str(&f.msg);
    s
}

/// The error text a failed call hands back to the evaluator (context lines, then the message),
/// for callers outside this file whose arguments were all read.
pub fn call_error(name: &str, args: &[Value], pre: &[String], msg: &str) -> String {
    let c = Call { name, args, seen: Cell::new(u64::MAX), o: None };
    render(&c, Fail { pre: pre.to_vec(), msg: msg.to_string() })
}

// ---------- lazy argument access ----------

struct Call<'a> {
    name: &'a str,
    args: &'a [Value],
    seen: Cell<u64>,
    o: Option<&'a Opts>,
}

impl<'a> Call<'a> {
    fn arg(&self, i: usize) -> R<&'a Value> {
        match self.args.get(i) {
            Some(v) => {
                self.seen.set(self.seen.get() | (1u64 << (i.min(63))));
                Ok(v)
            }
            None => fail("Too few arguments to function"),
        }
    }
    /// `args.has<T>(i)`: present and not null.
    fn has(&self, i: usize) -> bool {
        match self.arg(i) {
            Ok(v) => !v.is_null(),
            Err(_) => false,
        }
    }
    /// `args.value()`: every argument resolved; one argument is itself, none is void.
    fn all(&self) -> Value {
        for i in 0..self.args.len() {
            let _ = self.arg(i);
        }
        match self.args.len() {
            0 => Value::Void,
            1 => self.args[0].clone(),
            _ => Value::Seq(self.args.to_vec()),
        }
    }
    fn long(&self, i: usize) -> R<i64> {
        cast_long(self.arg(i)?)
    }
    fn amount(&self, i: usize) -> R<Amount> {
        cast_amount(self.arg(i)?)
    }
    fn string(&self, i: usize) -> R<String> {
        cast_string(self.arg(i)?)
    }
    fn describe(&self) -> String {
        let parts: Vec<String> = self
            .args
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if self.seen.get() & (1u64 << i.min(63)) != 0 {
                    pr(v)
                } else {
                    unresolved(v)
                }
            })
            .collect();
        match parts.len() {
            0 => String::new(),
            1 => parts[0].clone(),
            _ => format!("({})", parts.join(", ")),
        }
    }
}

/// How an argument nobody looked at prints: `<#EXPR text>`.
fn unresolved(v: &Value) -> String {
    match v {
        Value::Int(i) => format!("<#EXPR {{{}}}>", i),
        other => format!("<#EXPR {}>", other.dump(false)),
    }
}

// ---------- conversions (value_t::in_place_cast) ----------

fn conv_err<T>(v: &Value, target: &str) -> R<T> {
    failc(format!("While converting {}:", pr(v)), format!("Cannot convert {} to {}", v.label(), target))
}

fn ratio_to_long(a: &Amount) -> i64 {
    let (q, r) = a.num.divrem(&a.den);
    let twice = r.abs().shl(1);
    let mut q = q;
    let away = match twice.cmp(&a.den) {
        Ordering::Greater => true,
        Ordering::Equal => q.is_odd(),
        Ordering::Less => false,
    };
    if away {
        q = if a.num.sign() < 0 { q.sub(&BigInt::from_i64(1)) } else { q.add(&BigInt::from_i64(1)) };
    }
    q.to_i64().unwrap_or(0)
}

fn cast_long(v: &Value) -> R<i64> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Void => Ok(0),
        Value::Bool(b) => Ok(*b as i64),
        Value::Amount(a) => Ok(ratio_to_long(a)),
        Value::Str(s) if s.chars().all(|c| c == '-' || c.is_ascii_digit()) => s
            .parse::<i64>()
            .or_else(|_| fail("bad lexical cast: source type value could not be interpreted as target")),
        other => conv_err(other, "an integer"),
    }
}

fn cast_amount(v: &Value) -> R<Amount> {
    match v {
        Value::Amount(a) => Ok(a.clone()),
        Value::Int(i) => Ok(Amount::from_i64(*i)),
        Value::Void => Ok(Amount::zero()),
        Value::Bool(b) => Ok(Amount::from_i64(*b as i64)),
        Value::Balance(b) => match b.amounts.len() {
            0 => Ok(Amount::zero()),
            1 => Ok(b.amounts[0].clone()),
            _ => failc(
                format!("While converting {} to an amount:", pr(v)),
                "Cannot convert a balance with multiple commodities to an amount".to_string(),
            ),
        },
        Value::Str(s) => match Amount::parse(s, 0) {
            Ok((a, _)) => Ok(a),
            Err(m) => fail(&m),
        },
        other => conv_err(other, "an amount"),
    }
}

fn cast_balance(v: &Value) -> R<Balance> {
    let mut b = Balance::new();
    match v {
        Value::Balance(x) => return Ok(x.clone()),
        Value::Amount(a) => {
            if let Err(m) = b.add_amount(a) {
                return fail(&m);
            }
        }
        Value::Int(i) => {
            if let Err(m) = b.add_amount(&Amount::from_i64(*i)) {
                return fail(&m);
            }
        }
        other => return conv_err(other, "a balance"),
    }
    Ok(b)
}

fn cast_string(v: &Value) -> R<String> {
    Ok(match v {
        Value::Str(s) => s.clone(),
        Value::Void => String::new(),
        Value::Bool(b) => (if *b { "true" } else { "false" }).to_string(),
        Value::Int(i) => i.to_string(),
        Value::Amount(a) => a.to_string(),
        Value::Balance(b) => {
            if b.amounts.is_empty() {
                String::new()
            } else {
                b.to_string()
            }
        }
        Value::Date(d) => format_date_written(*d),
        Value::DateTime(t) => format_datetime_written(*t),
        Value::Mask(m) => m.clone(),
        Value::Seq(_) => pr(v),
    })
}

fn cast_bool(v: &Value) -> R<bool> {
    match v {
        Value::Mask(m) => fail(&format!("Cannot determine truth of a regexp (did you mean 'account =~ /{}/'?)", m)),
        other => other.to_bool().or_else(|m| fail(&m)),
    }
}

fn cast_date(v: &Value) -> R<Date> {
    match v {
        Value::Date(d) => Ok(*d),
        Value::DateTime(t) => Ok(t.date),
        Value::Str(s) => parse_date(s).or_else(|m| fail(&m)),
        other => conv_err(other, "a date"),
    }
}

fn cast_datetime(v: &Value) -> R<DateTime> {
    match v {
        Value::DateTime(t) => Ok(*t),
        Value::Date(d) => Ok(DateTime { date: *d, secs: 0 }),
        Value::Str(s) => parse_datetime(s).or_else(|m| fail(&m)),
        other => conv_err(other, "a date/time"),
    }
}

fn cast_mask(v: &Value) -> R<Value> {
    match v {
        Value::Mask(_) => Ok(v.clone()),
        Value::Str(s) => Ok(Value::Mask(s.clone())),
        other => conv_err(other, "a regexp"),
    }
}

fn cast_seq(v: &Value) -> Value {
    match v {
        Value::Seq(_) => v.clone(),
        Value::Void => Value::Seq(vec![]),
        other => Value::Seq(vec![other.clone()]),
    }
}

// ---------- numeric families (round, floor, ...) ----------

fn int_floor(a: &Amount, ceil: bool) -> Amount {
    let (q, r) = a.num.divrem(&a.den);
    let one = BigInt::from_i64(1);
    let q = if !r.is_zero() && !ceil && a.num.sign() < 0 {
        q.sub(&one)
    } else if !r.is_zero() && ceil && a.num.sign() > 0 {
        q.add(&one)
    } else {
        q
    };
    let mut x = Amount::from_ratio(q, one, a.prec, a.comm);
    x.keep = a.keep;
    x
}

fn round_to_commodity(a: &Amount) -> Amount {
    let mut a = a.clone();
    if a.has_commodity() {
        let cp = comm_precision(a.comm);
        if cp > 0 && a.prec > cp {
            a.roundto(cp as i32);
            a.keep = false;
            return a;
        }
        if cp == 0 && a.keep && a.prec > 0 {
            return a;
        }
    }
    a.keep = false;
    a
}

type Names = fn(&Value) -> (String, String);

/// Apply `f` to every amount in `v` (integers pass through, sequences recurse).
fn map_num(v: &Value, f: &dyn Fn(&Amount) -> Amount, names: Option<Names>) -> R<Value> {
    match v {
        Value::Int(_) => Ok(v.clone()),
        Value::Amount(a) => Ok(Value::Amount(f(a))),
        Value::Balance(b) => {
            let mut r = Balance::new();
            for a in &b.amounts {
                if let Err(m) = r.add_amount(&f(a)) {
                    return fail(&m);
                }
            }
            Ok(Value::Balance(r))
        }
        Value::Seq(s) => {
            let mut out = vec![];
            for x in s {
                out.push(map_num(x, f, names)?);
            }
            Ok(Value::Seq(out))
        }
        other => match names {
            None => Ok(other.clone()),
            Some(n) => {
                let (pre, msg) = n(other);
                failc(pre, msg)
            }
        },
    }
}

fn nm_round(v: &Value) -> (String, String) {
    (format!("While rounding {}:", pr(v)), format!("Cannot set rounding for {}", v.label()))
}
fn nm_trunc(v: &Value) -> (String, String) {
    (format!("While truncating {}:", pr(v)), format!("Cannot truncate {}", v.label()))
}
fn nm_floor(v: &Value) -> (String, String) {
    (format!("While flooring {}:", pr(v)), format!("Cannot floor {}", v.label()))
}
fn nm_ceil(v: &Value) -> (String, String) {
    (format!("While ceiling {}:", pr(v)), format!("Cannot ceiling {}", v.label()))
}
fn nm_unround(v: &Value) -> (String, String) {
    (format!("While unrounding {}:", pr(v)), format!("Cannot unround {}", v.label()))
}
fn nm_round_comm(v: &Value) -> (String, String) {
    (
        format!("While rounding {} to commodity precision:", pr(v)),
        format!("Cannot round {} to commodity precision", v.label()),
    )
}

fn value_rounded(v: &Value) -> R<Value> {
    map_num(v, &|a| a.rounded(), Some(nm_round))
}

// ---------- text helpers ----------

/// unistring::extract_by_width: a wide character cut by the boundary becomes `.` filler.
fn take_by_width(s: &str, begin: usize, len: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let total = display_width(s);
    let len = if begin + len > total { total.saturating_sub(begin) } else { len };
    let (mut pos, mut head, mut tail) = (0usize, 0usize, 0usize);
    let (mut begin_idx, mut end_idx) = (0usize, 0usize);
    for (idx, ch) in chars.iter().enumerate() {
        let w = char_width(*ch);
        if pos < begin {
            if pos + w >= begin {
                head = (pos + w).min(begin + len) - begin;
                begin_idx = idx + 1;
            }
        } else if pos < begin + len {
            if pos + w > begin + len {
                tail = begin + len - pos;
                end_idx = idx;
            }
            if pos + w == begin + len {
                tail = 0;
                end_idx = idx + 1;
            }
        }
        pos += w;
    }
    let mut out = ".".repeat(head);
    if begin_idx < end_idx {
        out.extend(chars[begin_idx..end_idx].iter());
    }
    out.push_str(&".".repeat(tail));
    out
}

/// format_t::truncate
fn truncate_text(s: &str, width: usize, abbrev: usize, style: &str, style_changed: bool) -> String {
    let len = display_width(s);
    if width == 0 || len <= width {
        return s.to_string();
    }
    if width < 3 {
        return take_by_width(s, 0, width);
    }
    let style = if abbrev > 0 && !style_changed { "abbreviate" } else { style };
    match style {
        "leading" => format!("..{}", take_by_width(s, len - (width - 2), width - 2)),
        "middle" => {
            let half = (width - 2) / 2;
            let rest = half + (width - 2) % 2;
            format!("{}..{}", take_by_width(s, 0, half), take_by_width(s, len - rest, rest))
        }
        "abbreviate" if abbrev > 0 => {
            let parts: Vec<&str> = s.split(':').collect();
            let mut lens: Vec<usize> = parts.iter().map(|p| display_width(p)).collect();
            let mut overflow = len - width;
            let mut iteration = 1usize;
            let len_minus_last = len - lens[lens.len() - 1];
            while overflow > 0 {
                let start = overflow;
                let mut counter = lens.len();
                for idx in 0..lens.len() {
                    counter -= 1;
                    if counter == 0 || overflow == 0 {
                        break;
                    }
                    let li = lens[idx];
                    let mut adjust = if overflow == 1 {
                        1
                    } else {
                        let denom = len_minus_last as f64 - counter as f64;
                        (overflow as f64 * (((li + counter * 3) as f64 * iteration as f64) / denom)).ceil() as usize
                    };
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
                        let bytes = parts[idx].as_bytes();
                        while li > adjust && bytes.get(li - adjust - 1).map_or(false, |b| b.is_ascii_whitespace()) && adjust < li {
                            adjust += 1;
                        }
                        lens[idx] -= adjust;
                        overflow = overflow.saturating_sub(adjust);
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
                    result.push_str(&take_by_width(p, 0, lens[i]));
                } else {
                    result.push_str(p);
                }
                result.push(':');
            }
            if overflow > 0 {
                let w = display_width(&result);
                format!("..{}", take_by_width(&result, w.saturating_sub(width - 2), width - 2))
            } else {
                result
            }
        }
        _ => format!("{}..", take_by_width(s, 0, width - 2)),
    }
}

fn truncation_style(o: Option<&Opts>) -> (String, bool) {
    match o.and_then(|o| o.get("truncate")) {
        Some(s) => (s.clone(), true),
        None => ("trailing".to_string(), false),
    }
}

/// Public so the format/scope code can share the original's truncation.
pub fn truncate_string(s: &str, width: usize, abbrev: usize) -> String {
    with_opts(None, |o| {
        let (st, ch) = truncation_style(o);
        truncate_text(s, width, abbrev, &st, ch)
    })
}

fn split_account(name: &str) -> Vec<&str> {
    name.split(':').collect()
}

fn account_fn(c: &Call, which: u8) -> R<Value> {
    let name = c.string(0)?;
    let n = c.long(1)?;
    let n = if n < 0 { 0 } else { n as usize };
    let parts = split_account(&name);
    let n = n.min(parts.len());
    let (b, e) = match which {
        0 => (0, n),
        1 => (parts.len() - n, parts.len()),
        2 => (n, parts.len()),
        _ => (0, parts.len() - n),
    };
    Ok(Value::Str(parts[b..e].join(":")))
}

// ---------- annotations ----------

fn keep_flags(o: Option<&Opts>) -> (bool, bool, bool) {
    match o {
        None => (false, false, false),
        Some(o) => {
            let lots = o.has("lots") || o.has("lots_actual");
            (lots || o.has("lot_prices"), lots || o.has("lot_dates"), lots || o.has("lot_notes"))
        }
    }
}

fn strip_value(v: &Value, o: Option<&Opts>) -> Value {
    let (p, d, t) = keep_flags(o);
    if p && d && t {
        return v.clone();
    }
    v.strip_with(p, d, t)
}

// ---------- market ----------

fn market_of(a: &Amount, target: Option<CommId>, when: Option<Date>) -> Amount {
    crate::report::market_value(a, target, when)
}

fn market_value_of(v: &Value, target: Option<CommId>, when: Option<Date>) -> R<Value> {
    Ok(match v {
        Value::Amount(a) => Value::Amount(market_of(a, target, when)),
        Value::Balance(b) => {
            let mut r = Balance::new();
            for a in &b.amounts {
                if let Err(m) = r.add_amount(&market_of(a, target, when)) {
                    return fail(&m);
                }
            }
            Value::Balance(r)
        }
        Value::Seq(s) => {
            let mut out = vec![];
            for x in s {
                out.push(market_value_of(x, target, when)?);
            }
            Value::Seq(out)
        }
        other => other.clone(),
    })
}

fn f_market(c: &Call) -> R<Value> {
    let mut arg0 = c.arg(0)?.clone();
    let mut when = None;
    if c.has(1) {
        when = Some(cast_datetime(c.arg(1)?)?.date);
    }
    if let Value::Str(s) = &arg0 {
        let id = find_or_create_comm(s);
        let mut a = Amount::from_i64(1);
        a.set_comm(id);
        arg0 = Value::Amount(a);
    }
    let mut target = None;
    if c.has(2) {
        let t = c.string(2)?;
        if !t.is_empty() {
            target = Some(find_or_create_comm(&t));
        }
    }
    market_value_of(&arg0, target, when)
}

// ---------- options as values ----------

/// A name that is an option: its value as an expression sees it (flag = 0/1, with-argument = text).
pub fn option_value(name: &str, o: Option<&Opts>) -> Option<Value> {
    let (canon, takes) = crate::opts::lookup_option_name(name)?;
    with_opts(o, |o| {
        let int_opt = matches!(
            canon.as_str(),
            "prepend_width" | "date_width" | "payee_width" | "account_width" | "amount_width" | "total_width"
        );
        let text = o.and_then(|o| o.get(&canon).cloned());
        Some(if takes {
            if int_opt {
                match text {
                    Some(t) if !t.is_empty() => Value::Int(t.trim().parse::<i64>().unwrap_or(0)),
                    _ => Value::Int(0),
                }
            } else {
                Value::Str(text.unwrap_or_default())
            }
        } else {
            Value::Bool(text.is_some())
        })
    })
}

// ---------- the function table ----------

fn f_justify(c: &Call) -> R<Value> {
    let right = c.has(3) && cast_bool(c.arg(3)?)?;
    let colorize = c.has(4) && cast_bool(c.arg(4)?)?;
    let fit = c.has(5) && cast_bool(c.arg(5)?)?;
    let v = c.arg(0)?;
    let first = c.long(1)? as i32;
    let latter = if c.has(2) { c.long(2)? as i32 } else { -1 };
    let mut out = String::new();
    match v {
        Value::Amount(a) if colorize && a.sign() < 0 && !a.is_zero() => {
            let text = a.to_string();
            let pad = if first > 0 { (first as usize).saturating_sub(display_width(&text)) } else { 0 };
            if right {
                out.push_str(&" ".repeat(pad));
            }
            out.push_str("\u{1b}[31m");
            out.push_str(&text);
            out.push_str("\u{1b}[0m");
            if !right {
                out.push_str(&" ".repeat(pad));
            }
        }
        Value::Balance(b) => b.print_fit(&mut out, first, latter, right, fit),
        other => out.push_str(&print_scalar(other, first, latter, right, fit)),
    }
    Ok(Value::Str(out))
}

/// value_t::print for the types that do not justify themselves: the stream width lands on the
/// first character written (`(` of a sequence, `/` of a mask), or on the whole text.
fn print_scalar(v: &Value, first: i32, latter: i32, right: bool, fit: bool) -> String {
    let mut out = String::new();
    match v {
        Value::Seq(s) => {
            justify_into(&mut out, "(", first, right);
            for (i, x) in s.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                match x {
                    Value::Balance(b) => b.print_fit(&mut out, first, latter, right, fit),
                    other => out.push_str(&print_scalar(other, first, latter, right, fit)),
                }
            }
            out.push(')');
        }
        Value::Mask(m) => {
            justify_into(&mut out, "/", first, right);
            out.push_str(m);
            out.push('/');
        }
        Value::Void => justify_into(&mut out, "", first, right),
        other => out.push_str(&other.print(first, latter, right)),
    }
    out
}

fn f_truncated(c: &Call) -> R<Value> {
    let v = c.arg(0)?;
    if !c.has(1) {
        if matches!(v, Value::Amount(_) | Value::Balance(_) | Value::Int(_)) {
            return map_num(v, &|a| a.truncated(), Some(nm_trunc));
        }
    }
    let w = if c.has(1) { c.long(1)? } else { 0 };
    let ab = if c.has(2) { c.long(2)? } else { 0 };
    let text = cast_string(v)?;
    let w = if c.args.len() > 1 && w > 0 { w as usize } else { 0 };
    let ab = if ab > 0 { ab as usize } else { 0 };
    Ok(Value::Str(with_opts(c.o, |o| {
        let (st, ch) = truncation_style(o);
        truncate_text(&text, w, ab, &st, ch)
    })))
}

fn f_percent(c: &Call) -> R<Value> {
    let b = c.amount(1)?;
    let a = c.amount(0)?;
    let q = a.div(&b).or_else(|m| fail(&m))?;
    let number = Amount::from_ratio(q.num.clone(), q.den.clone(), q.prec, 0);
    let (hundred, _) = Amount::parse("100.00%", 0).or_else(|m| fail(&m))?;
    Ok(Value::Amount(hundred.mul(&number)))
}

fn f_commodity(c: &Call) -> R<Value> {
    let v = c.arg(0)?;
    if let Value::Balance(b) = v {
        if b.amounts.len() == 1 {
            return Ok(Value::Str(comm_base_symbol(b.amounts[0].comm)));
        }
        return Ok(Value::Str(String::new()));
    }
    let a = cast_amount(v)?;
    Ok(Value::Str(comm_base_symbol(a.comm)))
}

fn f_quantity(c: &Call) -> R<Value> {
    let v = c.arg(0)?;
    if let Value::Balance(b) = v {
        if b.amounts.len() == 1 {
            let a = &b.amounts[0];
            return Ok(Value::Amount(Amount::from_ratio(a.num.clone(), a.den.clone(), a.prec, 0)));
        }
        return Ok(Value::Int(0));
    }
    let a = cast_amount(v)?;
    Ok(Value::Amount(Amount::from_ratio(a.num.clone(), a.den.clone(), a.prec, 0)))
}

fn f_ansify_if(c: &Call) -> R<Value> {
    if c.has(1) {
        let color = c.string(1)?;
        let code = match color.as_str() {
            "black" => "\u{1b}[30m",
            "red" => "\u{1b}[31m",
            "green" => "\u{1b}[32m",
            "yellow" => "\u{1b}[33m",
            "blue" => "\u{1b}[34m",
            "magenta" => "\u{1b}[35m",
            "cyan" => "\u{1b}[36m",
            "white" => "\u{1b}[37m",
            "bold" => "\u{1b}[1m",
            "underline" => "\u{1b}[4m",
            "blink" => "\u{1b}[5m",
            _ => "",
        };
        return Ok(Value::Str(format!("{}{}\u{1b}[0m", code, pr(c.arg(0)?))));
    }
    Ok(c.arg(0)?.clone())
}

fn f_top_amount(v: &Value) -> Value {
    match v {
        // the original's map is unordered; its first entry is the one added last
        Value::Balance(b) => match b.amounts.last() {
            Some(a) => Value::Amount(a.clone()),
            None => Value::Void,
        },
        Value::Seq(s) => match s.first() {
            Some(x) => f_top_amount(x),
            None => Value::Void,
        },
        other => other.clone(),
    }
}

fn f_get_at(c: &Call) -> R<Value> {
    let idx = c.long(1)?;
    let v = c.arg(0)?;
    let idx = idx as u64 as usize;
    match v {
        Value::Seq(s) => Ok(s.get(idx).cloned().unwrap_or(Value::Void)),
        other => Ok(if idx == 0 { other.clone() } else { Value::Void }),
    }
}

fn f_min_max(c: &Call, max: bool) -> R<Value> {
    let a = c.arg(0)?;
    if a.is_null() {
        return Ok(c.arg(1)?.clone());
    }
    let b = c.arg(1)?;
    if b.is_null() {
        return Ok(a.clone());
    }
    let b_less = b.compare(a).or_else(|m| fail(&m))? == Ordering::Less;
    Ok(if max {
        if b_less { a.clone() } else { b.clone() }
    } else if b_less {
        b.clone()
    } else {
        a.clone()
    })
}

fn f_nail_down(c: &Call) -> R<Value> {
    let a0 = c.arg(0)?;
    c.arg(1)?;
    match a0 {
        Value::Amount(_) | Value::Balance(_) | Value::Seq(_) => Ok(a0.clone()),
        other => fail(&format!("Attempting to nail down {}", other.label())),
    }
}

fn lot_amount(c: &Call) -> R<Amount> {
    if !c.args.is_empty() {
        return cast_amount(c.arg(0)?);
    }
    // no argument: the scope's `amount`; with no scope that is the (empty) option text
    fail("No quantity specified for amount")
}

fn f_lot(c: &Call, what: u8) -> R<Value> {
    let a = lot_amount(c)?;
    Ok(match a.annotation() {
        Some(an) => match what {
            0 => an.price.map(|p| Value::Amount(*p)).unwrap_or(Value::Void),
            1 => an.date.map(Value::Date).unwrap_or(Value::Void),
            _ => an.tag.map(Value::Str).unwrap_or(Value::Void),
        },
        None => Value::Void,
    })
}

fn f_commodity_price(c: &Call) -> R<Value> {
    // the original reads the date argument first
    let when = cast_datetime(c.arg(1)?)?;
    let a = c.amount(0)?;
    let mut best: Option<(DateTime, Amount)> = None;
    for (d, p) in get_prices(a.comm) {
        if d <= when {
            match &best {
                Some((bd, _)) if *bd > d => {}
                _ => best = Some((d, p)),
            }
        }
    }
    Ok(match best {
        Some((_, p)) => Value::Amount(p),
        None => Value::Void,
    })
}

fn f_set_commodity_price(c: &Call) -> R<Value> {
    let a = c.amount(0)?;
    let when = cast_datetime(c.arg(1)?)?;
    let p = c.amount(2)?;
    add_price(a.comm, when, p);
    Ok(Value::Void)
}

fn f_format_date(c: &Call, time: bool) -> R<Value> {
    if time {
        let t = cast_datetime(c.arg(0)?);
        // has<string>(1) is asked first in the original only after the date is read
        let t = t?;
        if c.has(1) {
            let f = c.string(1)?;
            return Ok(Value::Str(strftime(&f, t.date, t.secs)));
        }
        return Ok(Value::Str(strftime("%y-%b-%d %H:%M:%S", t.date, t.secs)));
    }
    if c.has(1) {
        let f = c.string(1)?;
        let d = cast_date(c.arg(0)?)?;
        return Ok(Value::Str(strftime(&f, d, 0)));
    }
    let d = cast_date(c.arg(0)?)?;
    Ok(Value::Str(strftime("%y-%b-%d", d, 0)))
}

fn color_name(name: &str) -> Option<Value> {
    match name {
        "black" | "blink" | "blue" | "bold" | "cyan" | "green" | "magenta" | "red" | "underline" | "white" | "yellow" => {
            Some(Value::Str(name.to_string()))
        }
        _ => None,
    }
}

/// Names the single-letter legacy table answers with an error.
fn legacy_letter(name: &str) -> Option<&'static str> {
    match name {
        "i" => Some("The i value expression variable is no longer supported"),
        "A" => Some("The A value expression variable is no longer supported"),
        "v" | "V" => Some("The V and v value expression variables are no longer supported"),
        "I" | "B" => Some("The I and B value expression variables are no longer supported"),
        "G" => Some("The G and g value expression variables are no longer supported"),
        _ => None,
    }
}

struct NoScope<'a>(Option<&'a Opts>);

impl<'a> crate::expr::Scope for NoScope<'a> {
    fn lookup(&self, _name: &str) -> Option<Value> {
        None
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        call_builtin_with(name, args, self.0)
    }
}

fn f_format(c: &Call) -> R<Value> {
    use crate::err::Failure;
    let text = c.string(0)?;
    let unwrap = |f: Failure| {
        let Failure::Msg(m) = f;
        let m = m.strip_prefix("Error: ").unwrap_or(&m).trim_end_matches('\n').to_string();
        Fail { pre: vec![], msg: m }
    };
    let fmt = crate::format::Format::parse(&text).map_err(unwrap)?;
    let s = fmt.calc(&NoScope(c.o)).map_err(unwrap)?;
    Ok(Value::Str(s))
}

fn dispatch(c: &Call) -> Option<R<Value>> {
    let name = c.name;
    Some(match name {
        "abs" | "U" => (|| {
            let v = c.arg(0)?;
            match v {
                Value::Void => Ok(Value::Void),
                Value::Int(_) | Value::Amount(_) | Value::Balance(_) => v.abs().or_else(|m| fail(&m)),
                other => failc(format!("While taking abs of {}:", pr(other)), format!("Cannot abs {}", other.label())),
            }
        })(),
        "round" => (|| {
            let v = c.arg(0)?;
            if c.has(1) {
                let n = c.long(1)? as i32;
                return map_num(v, &|a| { let mut x = a.clone(); x.roundto(n); x }, None);
            }
            value_rounded(v)
        })(),
        "roundto" => (|| {
            let v = c.arg(0)?;
            let n = c.long(1)? as i32;
            map_num(v, &|a| { let mut x = a.clone(); x.roundto(n); x }, None)
        })(),
        "rounded" => (|| {
            let v = c.all();
            if let Value::Amount(a) = &v {
                if a.has_commodity() && comm_precision(a.comm) == 0 && a.prec > 0 {
                    return Ok(v);
                }
            }
            value_rounded(&v)
        })(),
        "roundto_commodity" => map_num(&c.all(), &round_to_commodity, Some(nm_round_comm)),
        "unround" | "unrounded" => (|| {
            let v = if name == "unround" { c.arg(0)?.clone() } else { c.all() };
            map_num(&v, &|a| a.unrounded(), Some(nm_unround))
        })(),
        "truncate" => (|| map_num(c.arg(0)?, &|a| a.truncated(), Some(nm_trunc)))(),
        "floor" => (|| map_num(c.arg(0)?, &|a| int_floor(a, false), Some(nm_floor)))(),
        "ceiling" => (|| map_num(c.arg(0)?, &|a| int_floor(a, true), Some(nm_ceil)))(),
        "truncated" => f_truncated(c),
        "quantity" => f_quantity(c),
        "commodity" => f_commodity(c),
        "percent" => f_percent(c),
        "market" | "P" => f_market(c),
        "justify" => f_justify(c),
        "quoted" | "quoted_rfc" => (|| {
            let s = c.string(0)?;
            let mut out = String::from("\"");
            for ch in s.chars() {
                if ch == '"' {
                    out.push_str(if name == "quoted" { "\\\"" } else { "\"\"" });
                } else {
                    out.push(ch);
                }
            }
            out.push('"');
            Ok(Value::Str(out))
        })(),
        "join" => (|| Ok(Value::Str(c.string(0)?.replace('\n', "\\n"))))(),
        "account_prefix" => account_fn(c, 0),
        "account_suffix" => account_fn(c, 1),
        "account_skip_prefix" => account_fn(c, 2),
        "account_skip_suffix" => account_fn(c, 3),
        "format_date" => f_format_date(c, false),
        "format_datetime" => f_format_date(c, true),
        "ansify_if" => f_ansify_if(c),
        "strip" | "S" => Ok(strip_value(&c.all(), c.o)),
        "scrub" => Ok(strip_value(&c.all(), c.o)),
        "trim" => (|| {
            let s = cast_string(&c.all())?;
            Ok(Value::Str(s.trim_matches(|ch| matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{0c}' | '\u{0b}')).to_string()))
        })(),
        "top_amount" => (|| Ok(f_top_amount(c.arg(0)?)))(),
        "get_at" => f_get_at(c),
        "is_seq" => Ok(Value::Bool(matches!(c.all(), Value::Seq(_)))),
        "to_boolean" => (|| Ok(Value::Bool(cast_bool(c.arg(0)?)?)))(),
        "to_int" | "int" => (|| Ok(Value::Int(cast_long(c.arg(0)?)?)))(),
        "to_datetime" => (|| Ok(Value::DateTime(cast_datetime(c.arg(0)?)?)))(),
        "to_date" => (|| Ok(Value::Date(cast_date(c.arg(0)?)?)))(),
        "to_amount" => (|| Ok(Value::Amount(cast_amount(c.arg(0)?)?)))(),
        "to_balance" => (|| Ok(Value::Balance(cast_balance(c.arg(0)?)?)))(),
        "to_string" => (|| Ok(Value::Str(cast_string(c.arg(0)?)?)))(),
        "str" => (|| Ok(Value::Str(cast_string(c.arg(0)?)?)))(),
        "to_mask" => (|| cast_mask(c.arg(0)?))(),
        "to_sequence" => (|| Ok(cast_seq(c.arg(0)?)))(),
        "min" => f_min_max(c, false),
        "max" => f_min_max(c, true),
        "nail_down" => f_nail_down(c),
        "clear_commodity" => (|| {
            let mut a = c.amount(0)?;
            a.set_comm(0);
            Ok(Value::Amount(a))
        })(),
        "commodity_price" => f_commodity_price(c),
        "set_commodity_price" => f_set_commodity_price(c),
        "lot_price" => f_lot(c, 0),
        "lot_date" => f_lot(c, 1),
        "lot_tag" => f_lot(c, 2),
        "averaged_lots" | "fifo_lots" | "lifo_lots" => (|| Ok(c.arg(0)?.clone()))(),
        "today" | "date" => Ok(Value::Date(today())),
        "now" | "d" | "m" | "value_date" => Ok(Value::DateTime(current_time())),
        "null" => Ok(Value::Void),
        "true" => Ok(Value::Bool(true)),
        "false" | "post" => Ok(Value::Bool(false)),
        "should_bold" => Ok(Value::Bool(false)),
        "options" => Ok(Value::Str("<#SCOPE>".to_string())),
        // Without a post/account in scope these evaluate their option expression, which bottoms
        // out in the `amount_`/`total_` option text (empty unless given).
        "display_amount" | "amount_expr" | "t" => Ok(option_value("amount", c.o).unwrap_or(Value::Void)),
        "display_total" | "total_expr" | "T" => Ok(option_value("total", c.o).unwrap_or(Value::Void)),
        "display_account" | "account" => c.arg(0).map(|_| Value::Void),
        "format" => f_format(c),
        "print" => {
            let mut text = String::new();
            for i in 0..c.args.len() {
                match c.arg(i) {
                    Ok(v) => text.push_str(&pr(v)),
                    Err(f) => return Some(Err(f)),
                }
            }
            text.push('\n');
            PRINTED.with(|p| p.borrow_mut().push_str(&text));
            Ok(Value::Bool(true))
        }
        _ => {
            if let Some(v) = color_name(name) {
                return Some(Ok(v));
            }
            return None;
        }
    })
}

/// Call the context-free builtin `name`. None = no such function (caller tries other scopes).
/// Err(msg) = the call failed (msg becomes the "Error: ..." text, no prefix).
pub fn call_builtin(name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    call_builtin_with(name, args, None)
}

/// Like `call_builtin`, with the option set the caller is running under.
pub fn call_builtin_with(name: &str, args: &[Value], o: Option<&Opts>) -> Option<Result<Value, String>> {
    if let Some(msg) = legacy_letter(name) {
        return Some(Err(msg.to_string()));
    }
    let c = Call { name, args, seen: Cell::new(0), o };
    match dispatch(&c) {
        Some(Ok(v)) => Some(Ok(v)),
        Some(Err(f)) => Some(Err(render(&c, f))),
        None => {
            // the session answers four one-letter option names before the report's legacy table
            let long = match name {
                "Q" => Some("download"),
                "Z" => Some("price_exp"),
                "g" => Some("getquote"),
                "f" => {
                    let file = with_opts(o, |o| o.and_then(|o| o.files.last().cloned()));
                    return Some(Ok(Value::Str(file.unwrap_or_default())));
                }
                _ => None,
            };
            if let Some(l) = long {
                return option_value(l, o).map(Ok);
            }
            if name.len() > 1 {
                if let Some(v) = option_value(name, o) {
                    return Some(Ok(if args.is_empty() { v } else { Value::Bool(true) }));
                }
            }
            None
        }
    }
}

/// Names of every builtin function this module answers (for `--debug`/`parse` diagnostics).
pub fn builtin_names() -> &'static [&'static str] {
    &[
        "abs", "account_prefix", "account_skip_prefix", "account_skip_suffix", "account_suffix", "ansify_if",
        "averaged_lots", "ceiling", "clear_commodity", "commodity", "commodity_price", "date", "fifo_lots",
        "floor", "format_date", "format_datetime", "get_at", "int", "is_seq", "join", "justify", "lifo_lots",
        "lot_date", "lot_price", "lot_tag", "market", "max", "min", "nail_down", "now", "null", "percent",
        "quantity", "quoted", "quoted_rfc", "round", "rounded", "roundto", "roundto_commodity", "scrub",
        "set_commodity_price", "should_bold", "str", "strip", "to_amount", "to_balance", "to_boolean",
        "to_date", "to_datetime", "to_int", "to_mask", "to_sequence", "to_string", "today", "top_amount",
        "trim", "truncate", "truncated", "unround", "unrounded", "value_date",
    ]
}

/// Run `f` with the option set of the command that is running (`set_options`), or an empty one.
pub fn with_current_opts<R>(f: impl FnOnce(&Opts) -> R) -> R {
    OPTS.with(|c| match c.borrow().as_ref() {
        Some(o) => f(o),
        None => f(&Opts::default()),
    })
}
