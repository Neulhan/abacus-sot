// Commodities and amounts.
use crate::bigint::{format_ratio, BigInt};
use crate::times::*;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub const F_SUFFIXED: u32 = 0x001;
pub const F_SEPARATED: u32 = 0x002;
pub const F_DECIMAL_COMMA: u32 = 0x004;
pub const F_THOUSANDS: u32 = 0x008;
pub const F_NOMARKET: u32 = 0x010;
pub const F_BUILTIN: u32 = 0x020;
pub const F_KNOWN: u32 = 0x080;
pub const F_PRIMARY: u32 = 0x100;
pub const F_SAW_ANNOTATED: u32 = 0x200;
pub const F_NO_MIGRATE: u32 = 0x2000;
pub const F_APOSTROPHE: u32 = 0x4000;
pub const F_PREC_FROM_PRICE: u32 = 0x8000;
/// h / m / s made by the startup time conversions: `pricemap` leaves them out
pub const F_TIMEUNIT: u32 = 0x10000;

pub const A_PRICE_CALCULATED: u32 = 0x01;
pub const A_PRICE_FIXATED: u32 = 0x02;
pub const A_PRICE_NOT_PER_UNIT: u32 = 0x04;
pub const A_DATE_CALCULATED: u32 = 0x08;
pub const A_TAG_CALCULATED: u32 = 0x10;
pub const A_VALUE_EXPR_CALCULATED: u32 = 0x20;

pub type CommId = usize;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Annotation {
    pub price: Option<Box<Amount>>,
    pub date: Option<Date>,
    pub tag: Option<String>,
    pub value_expr: Option<String>,
    pub flags: u32,
}

impl Annotation {
    pub fn is_empty(&self) -> bool {
        self.price.is_none() && self.date.is_none() && self.tag.is_none() && self.value_expr.is_none()
    }
}

#[derive(Clone, Debug)]
pub struct Commodity {
    pub symbol: String, // base symbol (quotes included if needed)
    pub precision: u16,
    pub flags: u32,
    pub base: CommId,             // referent (self for plain)
    pub ann: Option<Annotation>, // annotated?
    pub prices: Vec<(DateTime, Amount)>,
    pub nomarket: bool,
}

pub struct Pool {
    pub comms: Vec<Commodity>,
    pub by_name: BTreeMap<String, CommId>,
    pub annotated: Vec<CommId>,
    pub default_comm: Option<CommId>,
    pub decimal_comma_default: bool,
    pub time_colon_default: bool,
}

thread_local! {
    pub static POOL: RefCell<Pool> = RefCell::new(Pool::new());
}

impl Pool {
    fn new() -> Pool {
        let null = Commodity { symbol: String::new(), precision: 0, flags: F_BUILTIN, base: 0, ann: None, prices: vec![], nomarket: false };
        Pool { comms: vec![null], by_name: BTreeMap::new(), annotated: vec![], default_comm: None, decimal_comma_default: false, time_colon_default: false }
    }
}

pub fn with_pool<R>(f: impl FnOnce(&mut Pool) -> R) -> R {
    POOL.with(|p| f(&mut p.borrow_mut()))
}

pub fn symbol_needs_quotes(s: &str) -> bool {
    for b in s.bytes() {
        if invalid_char(b) {
            return true;
        }
    }
    false
}

pub fn invalid_char(b: u8) -> bool {
    matches!(b, 0x09 | 0x0a | 0x0d | 0x20 | 0x21 | 0x26 | 0x28..=0x2f | 0x30..=0x3f | 0x40 | 0x5b | 0x5d | 0x5e | 0x7b..=0x7f)
}

pub fn find_comm(sym: &str) -> Option<CommId> {
    with_pool(|p| p.by_name.get(sym).copied())
}

pub fn find_or_create_comm(sym: &str) -> CommId {
    with_pool(|p| {
        if let Some(&id) = p.by_name.get(sym) {
            return id;
        }
        let disp = if symbol_needs_quotes(sym) { format!("\"{}\"", sym) } else { sym.to_string() };
        let id = p.comms.len();
        let mut flags = 0;
        if p.decimal_comma_default {
            flags |= F_DECIMAL_COMMA;
        }
        p.comms.push(Commodity { symbol: disp, precision: 0, flags, base: id, ann: None, prices: vec![], nomarket: false });
        p.by_name.insert(sym.to_string(), id);
        id
    })
}

pub fn comm_base(id: CommId) -> CommId {
    with_pool(|p| p.comms[id].base)
}
pub fn comm_symbol(id: CommId) -> String {
    with_pool(|p| p.comms[id].symbol.clone())
}
pub fn comm_base_symbol(id: CommId) -> String {
    with_pool(|p| p.comms[p.comms[id].base].symbol.clone())
}
pub fn comm_precision(id: CommId) -> u16 {
    with_pool(|p| p.comms[p.comms[id].base].precision)
}
pub fn comm_flags(id: CommId) -> u32 {
    with_pool(|p| p.comms[p.comms[id].base].flags)
}
pub fn comm_annotation(id: CommId) -> Option<Annotation> {
    with_pool(|p| p.comms[id].ann.clone())
}
pub fn comm_has_annotation(id: CommId) -> bool {
    with_pool(|p| p.comms[id].ann.is_some())
}
pub fn set_comm_precision(id: CommId, prec: u16) {
    with_pool(|p| {
        let b = p.comms[id].base;
        p.comms[b].precision = prec;
    })
}
pub fn add_comm_flags(id: CommId, f: u32) {
    with_pool(|p| {
        let b = p.comms[id].base;
        p.comms[b].flags |= f;
    })
}
pub fn drop_comm_flags(id: CommId, f: u32) {
    with_pool(|p| {
        let b = p.comms[id].base;
        p.comms[b].flags &= !f;
    })
}

fn ann_equal(a: &Annotation, b: &Annotation) -> bool {
    a.price == b.price && a.date == b.date && a.tag == b.tag && a.value_expr == b.value_expr && (a.flags & 0x02) == (b.flags & 0x02)
}

pub fn find_or_create_annotated(base: CommId, ann: &Annotation) -> CommId {
    if ann.is_empty() {
        return comm_base(base);
    }
    let base = comm_base(base);
    let exact = with_pool(|p| p.annotated.iter().copied().find(|&id| p.comms[id].base == base && ann_equal(p.comms[id].ann.as_ref().unwrap(), ann)));
    if let Some(id) = exact {
        return id;
    }
    // commodity_pool_t::find_annotation_fuzzy: a unique near-identical lot annotation is reused
    let cands: Vec<(CommId, Annotation)> =
        with_pool(|p| p.annotated.iter().copied().filter(|&id| p.comms[id].base == base).map(|id| (id, p.comms[id].ann.clone().unwrap())).collect());
    let mut found: Option<CommId> = None;
    let mut ambiguous = false;
    for (id, a) in &cands {
        if crate::commodity::annotation_matches(a, ann) {
            if found.is_some() {
                ambiguous = true;
                break;
            }
            found = Some(*id);
        }
    }
    if !ambiguous {
        if let Some(id) = found {
            return id;
        }
    }
    with_pool(|p| {
        let id = p.comms.len();
        let mut c = p.comms[base].clone();
        c.base = base;
        c.ann = Some(ann.clone());
        c.prices = vec![];
        p.comms.push(c);
        p.annotated.push(id);
        p.comms[base].flags |= F_SAW_ANNOTATED;
        id
    })
}

#[derive(Clone, Debug)]
pub struct Amount {
    pub num: BigInt,
    pub den: BigInt,
    pub prec: u16,
    pub keep: bool,
    pub cost_prec: bool,
    pub comm: CommId,
}

pub const EXTEND: u16 = 6;

impl PartialEq for Amount {
    fn eq(&self, o: &Amount) -> bool {
        self.comm == o.comm && self.num == o.num && self.den == o.den
    }
}

fn normalize(num: BigInt, den: BigInt) -> (BigInt, BigInt) {
    if num.is_zero() {
        return (BigInt::zero(), BigInt::from_i64(1));
    }
    let g = num.gcd(&den);
    let one = BigInt::from_i64(1);
    let (mut n, mut d) = if g == one { (num, den) } else { (num.divrem(&g).0, den.divrem(&g).0) };
    if d.neg {
        n = n.neg();
        d = d.neg();
    }
    (n, d)
}

impl Amount {
    pub fn from_i64(v: i64) -> Amount {
        Amount { num: BigInt::from_i64(v), den: BigInt::from_i64(1), prec: 0, keep: false, cost_prec: false, comm: 0 }
    }
    pub fn zero() -> Amount {
        Amount::from_i64(0)
    }
    pub fn from_ratio(num: BigInt, den: BigInt, prec: u16, comm: CommId) -> Amount {
        let (n, d) = normalize(num, den);
        Amount { num: n, den: d, prec, keep: false, cost_prec: false, comm }
    }
    pub fn has_commodity(&self) -> bool {
        self.comm != 0
    }
    pub fn commodity_precision(&self) -> u16 {
        comm_precision(self.comm)
    }
    pub fn has_annotation(&self) -> bool {
        comm_has_annotation(self.comm)
    }
    pub fn annotation(&self) -> Option<Annotation> {
        comm_annotation(self.comm)
    }
    pub fn sign(&self) -> i32 {
        self.num.sign()
    }
    pub fn is_realzero(&self) -> bool {
        self.num.is_zero()
    }
    pub fn neg(&self) -> Amount {
        let mut a = self.clone();
        a.num = a.num.neg();
        a
    }
    pub fn abs(&self) -> Amount {
        let mut a = self.clone();
        a.num = a.num.abs();
        a
    }
    pub fn display_precision(&self) -> u16 {
        if self.comm != 0 && !self.keep {
            comm_precision(self.comm)
        } else if self.comm != 0 {
            self.prec.max(comm_precision(self.comm))
        } else {
            self.prec
        }
    }
    pub fn is_zero(&self) -> bool {
        if self.comm != 0 {
            let mut check_prec = comm_precision(self.comm);
            if self.cost_prec && self.prec > check_prec {
                if check_prec == 0 {
                    check_prec = self.prec;
                } else {
                    let mut r = self.clone();
                    r.roundto(check_prec as i32);
                    if r.is_realzero() {
                        check_prec = self.prec;
                    }
                }
            }
            if self.keep || self.prec <= check_prec {
                return self.is_realzero();
            } else if self.is_realzero() {
                return true;
            } else if self.num.abs().cmp(&self.den) == Ordering::Greater {
                return false;
            } else {
                let s = format_ratio(&self.num, &self.den, check_prec as usize, 384);
                return s.bytes().all(|c| c == b'0' || c == b'.' || c == b'-');
            }
        }
        self.is_realzero()
    }
    pub fn add(&self, o: &Amount) -> Result<Amount, String> {
        if self.comm != 0 && o.comm != 0 && self.comm != o.comm {
            return Err(format!("Adding amounts with different commodities: '{}' != '{}'", comm_full(self.comm), comm_full(o.comm)));
        }
        let n = self.num.mul(&o.den).add(&o.num.mul(&self.den));
        let d = self.den.mul(&o.den);
        let mut a = Amount::from_ratio(n, d, self.prec, self.comm);
        a.keep = self.keep;
        if (self.comm != 0) == (o.comm != 0) && a.prec < o.prec {
            a.prec = o.prec;
        }
        if self.comm == 0 && o.comm != 0 {
            a.comm = self.comm; // keeps commodity of left (ledger: only if has_commodity equal)
        }
        a.cost_prec = false;
        Ok(a)
    }
    pub fn sub(&self, o: &Amount) -> Result<Amount, String> {
        if self.comm != 0 && o.comm != 0 && self.comm != o.comm {
            return Err(format!("Subtracting amounts with different commodities: '{}' != '{}'", comm_full(self.comm), comm_full(o.comm)));
        }
        self.add(&o.neg()).map(|mut a| {
            a.prec = self.prec;
            if (self.comm != 0) == (o.comm != 0) && a.prec < o.prec {
                a.prec = o.prec;
            }
            a
        })
    }
    pub fn mul(&self, o: &Amount) -> Amount {
        let n = self.num.mul(&o.num);
        let d = self.den.mul(&o.den);
        let mut a = Amount::from_ratio(n, d, self.prec + o.prec, self.comm);
        a.keep = self.keep;
        if o.comm != 0 && comm_base_symbol(o.comm) == "%" {
            a.num = a.num;
            a = Amount::from_ratio(a.num.clone(), a.den.mul(&BigInt::from_i64(100)), a.prec + 2, a.comm);
            if self.comm == 0 {
                a.comm = o.comm;
            }
        } else if self.comm == 0 {
            a.comm = o.comm;
        }
        if a.comm != 0 && !a.keep {
            let cp = comm_precision(a.comm);
            if a.prec > cp + EXTEND {
                a.prec = cp + EXTEND;
            }
        }
        a
    }
    pub fn div(&self, o: &Amount) -> Result<Amount, String> {
        if o.is_realzero() {
            return Err("Divide by zero".into());
        }
        let n = self.num.mul(&o.den);
        let d = self.den.mul(&o.num);
        let mut a = Amount::from_ratio(n, d, self.prec + o.prec + EXTEND, self.comm);
        a.keep = self.keep;
        if o.comm != 0 && comm_base_symbol(o.comm) == "%" {
            a = Amount::from_ratio(a.num.mul(&BigInt::from_i64(100)), a.den.clone(), a.prec, a.comm);
        } else if self.comm == 0 {
            a.comm = o.comm;
        }
        if a.comm != 0 && !a.keep {
            let cp = comm_precision(a.comm);
            if a.prec > cp + EXTEND {
                a.prec = cp + EXTEND;
            }
        }
        Ok(a)
    }
    pub fn compare(&self, o: &Amount) -> Result<Ordering, String> {
        if self.comm != 0 && o.comm != 0 && self.comm != o.comm {
            return Err(format!("Cannot compare amounts with different commodities: '{}' and '{}'", comm_full(self.comm), comm_full(o.comm)));
        }
        Ok(self.num.mul(&o.den).cmp(&o.num.mul(&self.den)))
    }
    /// in_place_reduce: walk the `smaller` chain (hours -> minutes -> seconds).
    pub fn reduce(&mut self) {
        let original = self.comm;
        let mut scale = Amount::from_i64(1);
        let mut scaled = false;
        let mut depth = 0;
        while self.comm != 0 {
            let sm = match crate::directives::commodity_smaller(self.comm) {
                Some(s) => s,
                None => break,
            };
            depth += 1;
            if depth > 100 {
                break;
            }
            let mut step = sm.clone();
            step.comm = 0;
            let c = self.comm;
            *self = self.mul(&step);
            self.comm = c;
            scale = scale.mul(&step);
            scaled = true;
            self.comm = sm.comm;
        }
        if original != 0 && original != self.comm && self.comm != 0 && comm_has_annotation(original) {
            if let Some(mut details) = comm_annotation(original) {
                if scaled {
                    if let Some(p) = details.price.clone() {
                        if let Ok(np) = p.div(&scale) {
                            details.price = Some(Box::new(np));
                        }
                    }
                }
                self.comm = find_or_create_annotated(self.comm, &details);
            }
        }
    }
    pub fn reduced(&self) -> Amount {
        let mut a = self.clone();
        a.reduce();
        a
    }
    /// in_place_unreduce: walk the `larger` chain while the value stays >= 1.
    pub fn unreduce(&mut self) {
        let mut tmp = self.clone();
        let mut comm = self.comm;
        let mut shifted = false;
        let mut scale = Amount::from_i64(1);
        let mut depth = 0;
        let one = Amount::from_i64(1);
        while comm != 0 {
            let lg = match crate::directives::commodity_larger(comm) {
                Some(l) => l,
                None => break,
            };
            depth += 1;
            if depth > 100 {
                break;
            }
            let mut step = lg.clone();
            step.comm = 0;
            let next = match tmp.div(&step) {
                Ok(n) => n,
                Err(_) => break,
            };
            if next.abs().num.mul(&one.den).cmp(&one.num.mul(&next.den)) == std::cmp::Ordering::Less {
                break;
            }
            tmp = next;
            scale = scale.mul(&step);
            comm = lg.comm;
            shifted = true;
        }
        if shifted {
            *self = tmp;
            if self.comm != 0 && comm_has_annotation(self.comm) {
                if let Some(mut details) = comm_annotation(self.comm) {
                    if let Some(p) = details.price.clone() {
                        details.price = Some(Box::new(p.mul(&scale)));
                    }
                    self.comm = find_or_create_annotated(comm, &details);
                }
            } else {
                self.comm = comm;
            }
        }
    }
    pub fn unreduced(&self) -> Amount {
        let mut a = self.clone();
        a.unreduce();
        a
    }
    pub fn roundto(&mut self, places: i32) {
        let scale = BigInt::pow10(places.unsigned_abs() as usize);
        let (mut n, mut d) = (self.num.clone(), self.den.clone());
        if places > 0 {
            n = n.mul(&scale);
        } else if places < 0 {
            d = d.mul(&scale);
        }
        let (q, r) = n.divrem(&d);
        let r2 = r.shl(1).abs();
        let mut whole = q;
        if r2.cmp(&d) != Ordering::Less {
            if n.sign() >= 0 {
                whole = whole.add(&BigInt::from_i64(1));
            } else {
                whole = whole.sub(&BigInt::from_i64(1));
            }
        }
        let (nn, dd) = if places > 0 {
            (whole, scale)
        } else if places == 0 {
            (whole, BigInt::from_i64(1))
        } else {
            (whole.mul(&scale), BigInt::from_i64(1))
        };
        let (nn, dd) = normalize(nn, dd);
        self.num = nn;
        self.den = dd;
    }
    pub fn rounded(&self) -> Amount {
        let mut a = self.clone();
        a.keep = false;
        a
    }
    pub fn unrounded(&self) -> Amount {
        let mut a = self.clone();
        a.keep = true;
        a
    }
    pub fn truncated(&self) -> Amount {
        let places = self.display_precision() as usize;
        let scale = BigInt::pow10(places);
        let n = self.num.mul(&scale);
        let (w, _) = n.divrem(&self.den);
        let mut a = Amount::from_ratio(w, scale, self.prec, self.comm);
        a.keep = self.keep;
        a
    }
    pub fn strip_annotations(&self) -> Amount {
        if !self.has_annotation() {
            return self.clone();
        }
        let mut a = self.clone();
        a.comm = comm_base(self.comm);
        a
    }
    pub fn strip_with(&self, keep_price: bool, keep_date: bool, keep_tag: bool) -> Amount {
        if !self.has_annotation() {
            return self.clone();
        }
        if keep_price && keep_date && keep_tag {
            return self.clone();
        }
        let ann = self.annotation().unwrap();
        let mut na = Annotation::default();
        if keep_price {
            na.price = ann.price.clone();
            na.flags |= ann.flags & (A_PRICE_FIXATED | A_PRICE_CALCULATED | A_PRICE_NOT_PER_UNIT);
        }
        if keep_date {
            na.date = ann.date;
        }
        if keep_tag {
            na.tag = ann.tag.clone();
        }
        let mut a = self.clone();
        a.comm = find_or_create_annotated(comm_base(self.comm), &na);
        a
    }
    pub fn annotate(&self, ann: &Annotation) -> Amount {
        let mut a = self.clone();
        a.comm = find_or_create_annotated(self.comm, ann);
        a
    }
    pub fn set_comm(&mut self, c: CommId) {
        self.comm = c;
    }
    pub fn to_f64(&self) -> f64 {
        self.num.to_f64() / self.den.to_f64()
    }
    pub fn number_string(&self) -> String {
        // quantity without commodity
        let mut a = self.clone();
        a.comm = 0;
        a.to_string()
    }

    pub fn print_flags(&self, no_computed_annotations: bool) -> String {
        let comm = self.comm;
        let (symbol, flags, cprec) = with_pool(|p| {
            let c = &p.comms[comm];
            let b = &p.comms[c.base];
            (b.symbol.clone(), b.flags, b.precision)
        });
        let mut out = String::new();
        if comm != 0 && flags & F_SUFFIXED == 0 {
            out.push_str(&symbol);
            if flags & F_SEPARATED != 0 {
                out.push(' ');
            }
        }
        let mut disp_prec = self.display_precision();
        let mut zeros_prec: i32 = if comm != 0 { cprec as i32 } else { 0 };
        if comm != 0 && self.cost_prec && self.prec > cprec {
            let widen = if cprec == 0 {
                true
            } else {
                let mut r = self.clone();
                r.roundto(cprec as i32);
                r.is_realzero()
            };
            if widen {
                disp_prec = self.prec;
                zeros_prec = self.prec as i32;
            }
        }
        out.push_str(&stream_out(&self.num, &self.den, disp_prec as usize, zeros_prec, comm, flags, &symbol));
        if comm != 0 && flags & F_SUFFIXED != 0 {
            if flags & F_SEPARATED != 0 {
                out.push(' ');
            }
            out.push_str(&symbol);
        }
        if let Some(ann) = self.annotation() {
            out.push_str(&annotation_string(&ann, no_computed_annotations, Some(self)));
        }
        out
    }
}

pub fn annotation_string(ann: &Annotation, no_computed: bool, _qty: Option<&Amount>) -> String {
    let mut out = String::new();
    if let Some(price) = &ann.price {
        if !no_computed || ann.flags & A_PRICE_CALCULATED == 0 {
            out.push_str(" {");
            if ann.flags & A_PRICE_FIXATED != 0 {
                out.push('=');
            }
            out.push_str(&price.to_string());
            out.push('}');
        }
    }
    if let Some(d) = ann.date {
        if !no_computed || ann.flags & A_DATE_CALCULATED == 0 {
            out.push_str(&format!(" [{}]", format_date_written(d)));
        }
    }
    if let Some(t) = &ann.tag {
        if !no_computed || ann.flags & A_TAG_CALCULATED == 0 {
            out.push_str(&format!(" ({})", t));
        }
    }
    if let Some(v) = &ann.value_expr {
        if ann.flags & A_VALUE_EXPR_CALCULATED == 0 {
            out.push_str(&format!(" (({}))", v));
        }
    }
    out
}

impl std::fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.print_flags(false))
    }
}

pub fn comm_full(id: CommId) -> String {
    let s = comm_base_symbol(id);
    match comm_annotation(id) {
        Some(a) => format!("{}{}", s, annotation_string(&a, false, None)),
        None => s,
    }
}

fn stream_out(num: &BigInt, den: &BigInt, precision: usize, zeros_prec: i32, comm: CommId, flags: u32, symbol: &str) -> String {
    let mut buf = format_ratio(num, den, precision, 384);
    if zeros_prec >= 0 {
        if let Some(point) = buf.find('.') {
            let mut bytes: Vec<u8> = buf.into_bytes();
            let mut index = bytes.len() as isize;
            loop {
                index -= 1;
                if index >= (point as isize + 1 + zeros_prec as isize) && bytes[index as usize] == b'0' {
                    bytes.truncate(index as usize);
                } else {
                    break;
                }
            }
            if index >= (point as isize + zeros_prec as isize) && (index as usize) < bytes.len() && bytes[index as usize] == b'.' {
                bytes.truncate(index as usize);
            }
            buf = String::from_utf8(bytes).unwrap();
        }
    }
    if comm == 0 {
        // commodity-less: still no thousands marks
        return buf;
    }
    let decimal_comma = flags & F_DECIMAL_COMMA != 0 || with_pool(|p| p.decimal_comma_default);
    let mut integer_digits = 0;
    if flags & F_THOUSANDS != 0 {
        for c in buf.chars() {
            if c == '.' {
                break;
            } else if c != '-' {
                integer_digits += 1;
            }
        }
    }
    let time_colon = (symbol == "h" || symbol == "m") && with_pool(|p| p.time_colon_default);
    let mut out = String::new();
    let bytes = buf.as_bytes();
    for (k, c) in buf.chars().enumerate() {
        if c == '.' {
            if time_colon {
                out.push(':');
                let (mut fv, mut dv, mut nd) = (0i64, 1i64, 0usize);
                for &b in &bytes[k + 1..] {
                    if !b.is_ascii_digit() {
                        break;
                    }
                    fv = fv.wrapping_mul(10).wrapping_add((b - b'0') as i64);
                    dv = dv.wrapping_mul(10);
                    nd += 1;
                }
                let minutes = if dv == 0 { 0 } else { fv.wrapping_mul(60).wrapping_add(dv / 2) / dv };
                let mw = if minutes >= 10 { 2 } else { 1 };
                out.push_str(&format!("{:0>w$}", minutes, w = nd.max(mw)));
                break;
            } else if decimal_comma {
                out.push(',');
            } else {
                out.push('.');
            }
        } else if c == '-' {
            out.push('-');
        } else {
            out.push(c);
            if integer_digits > 3 {
                integer_digits -= 1;
                if integer_digits % 3 == 0 {
                    if time_colon {
                        out.push(':');
                    } else if flags & F_APOSTROPHE != 0 {
                        out.push('\'');
                    } else if decimal_comma {
                        out.push('.');
                    } else {
                        out.push(',');
                    }
                }
            }
        }
    }
    out
}

// ---- parsing ----

pub const PARSE_NO_MIGRATE: u32 = 1;
pub const PARSE_NO_REDUCE: u32 = 2;
pub const PARSE_SOFT_FAIL: u32 = 4;
pub const PARSE_NO_ANNOT: u32 = 8;

fn parse_quantity(s: &[u8], i: &mut usize) -> String {
    let mut out = String::new();
    while *i < s.len() && (s[*i] == b' ' || s[*i] == b'\t') {
        *i += 1;
    }
    if *i < s.len() && s[*i] == b'-' {
        out.push('-');
        *i += 1;
    } else if *i < s.len() && s[*i] == b'+' {
        *i += 1;
    }
    while *i < s.len() && (s[*i].is_ascii_digit() || s[*i] == b'.' || s[*i] == b',' || s[*i] == b'\'') {
        out.push(s[*i] as char);
        *i += 1;
    }
    while !out.is_empty() && !out.as_bytes()[out.len() - 1].is_ascii_digit() {
        out.pop();
        *i -= 1;
    }
    if !out.is_empty() && out.as_bytes()[out.len() - 1].is_ascii_digit() && *i < s.len() && s[*i] == b'.' {
        *i += 1;
        out.push('.');
    }
    out
}

#[allow(dead_code)]
fn parse_quantity_old(s: &[u8], i: &mut usize) -> String {
    let mut out = String::new();
    let mut last_special = false;
    while *i < s.len() {
        let c = s[*i];
        if c.is_ascii_digit() || (c == b'-' && out.is_empty()) {
            out.push(c as char);
            last_special = false;
        } else if (c == b'.' || c == b',' || c == b'\'') && true {
            // separators are only part of the number when followed by a digit or at end
            if *i + 1 < s.len() && s[*i + 1].is_ascii_digit() || (c == b'.' && !last_special) {
                out.push(c as char);
                last_special = true;
            } else {
                break;
            }
        } else {
            break;
        }
        *i += 1;
    }
    // trailing period/comma without digits: drop
    while out.ends_with(|c| c == '.' || c == ',' || c == '\'') {
        out.pop();
        *i -= 1;
    }
    out
}

fn skip_ws_b(s: &[u8], i: &mut usize) {
    while *i < s.len() && (s[*i] == b' ' || s[*i] == b'\t') {
        *i += 1;
    }
}

pub fn parse_symbol_at(s: &[u8], i: &mut usize) -> Result<String, String> {
    skip_ws_b(s, i);
    let mut sym = String::new();
    if *i < s.len() && s[*i] == b'"' {
        *i += 1;
        let st = *i;
        while *i < s.len() && s[*i] != b'"' {
            *i += 1;
        }
        if *i < s.len() {
            sym = String::from_utf8_lossy(&s[st..*i]).to_string();
            *i += 1;
        } else {
            return Err("Quoted commodity symbol lacks closing quote".into());
        }
    } else {
        let st = *i;
        let mut bytes = vec![];
        while *i < s.len() && !invalid_char(s[*i]) {
            let mut c = s[*i];
            *i += 1;
            if c == b'\\' {
                if *i >= s.len() {
                    return Err("Backslash at end of commodity name".into());
                }
                c = s[*i];
                *i += 1;
            }
            bytes.push(c);
        }
        sym = String::from_utf8_lossy(&bytes).to_string();
        if matches!(sym.as_str(), "and" | "div" | "else" | "false" | "if" | "or" | "not" | "true") {
            sym.clear();
        }
        if sym.is_empty() {
            *i = st;
        }
    }
    Ok(sym)
}

pub fn parse_annotation(s: &[u8], i: &mut usize) -> Result<Annotation, String> {
    let mut ann = Annotation::default();
    loop {
        let pos = *i;
        skip_ws_b(s, i);
        if *i >= s.len() {
            *i = pos;
            break;
        }
        let c = s[*i];
        if c == b'{' {
            if ann.price.is_some() {
                return Err("Commodity specifies more than one price".into());
            }
            *i += 1;
            if *i < s.len() && s[*i] == b'{' {
                *i += 1;
                ann.flags |= A_PRICE_NOT_PER_UNIT;
            }
            skip_ws_b(s, i);
            if *i < s.len() && s[*i] == b'=' {
                *i += 1;
                ann.flags |= A_PRICE_FIXATED;
            }
            let st = *i;
            while *i < s.len() && s[*i] != b'}' {
                *i += 1;
            }
            if *i >= s.len() {
                return Err("Commodity lot price lacks closing brace".into());
            }
            let buf = String::from_utf8_lossy(&s[st..*i]).to_string();
            *i += 1;
            if ann.flags & A_PRICE_NOT_PER_UNIT != 0 {
                if *i < s.len() && s[*i] == b'}' {
                    *i += 1;
                } else {
                    return Err("Commodity lot price lacks double closing brace".into());
                }
            }
            let (a, _) = Amount::parse(&buf, PARSE_NO_MIGRATE)?;
            ann.price = Some(Box::new(a));
        } else if c == b'[' {
            if ann.date.is_some() {
                return Err("Commodity specifies more than one date".into());
            }
            *i += 1;
            let st = *i;
            while *i < s.len() && s[*i] != b']' {
                *i += 1;
            }
            if *i >= s.len() {
                return Err("Commodity date lacks closing bracket".into());
            }
            let buf = String::from_utf8_lossy(&s[st..*i]).to_string();
            *i += 1;
            ann.date = Some(parse_date(&buf)?);
        } else if c == b'(' {
            *i += 1;
            if *i < s.len() && s[*i] == b'@' {
                *i = pos;
                break;
            } else if *i < s.len() && s[*i] == b'(' {
                *i += 1;
                let mut depth = 0;
                let st = *i;
                while *i < s.len() {
                    if s[*i] == b')' && depth == 0 {
                        break;
                    }
                    if s[*i] == b'(' {
                        depth += 1;
                    } else if s[*i] == b')' {
                        depth -= 1;
                    }
                    *i += 1;
                }
                let buf = String::from_utf8_lossy(&s[st..*i]).to_string();
                if *i < s.len() && s[*i] == b')' {
                    *i += 1;
                    if *i < s.len() && s[*i] == b')' {
                        *i += 1;
                    } else {
                        return Err("Commodity valuation expression lacks closing parentheses".into());
                    }
                } else {
                    return Err("Commodity valuation expression lacks closing parentheses".into());
                }
                ann.value_expr = Some(buf);
            } else {
                if ann.tag.is_some() {
                    return Err("Commodity specifies more than one tag".into());
                }
                let st = *i;
                while *i < s.len() && s[*i] != b')' {
                    *i += 1;
                }
                if *i >= s.len() {
                    return Err("Commodity tag lacks closing parenthesis".into());
                }
                ann.tag = Some(String::from_utf8_lossy(&s[st..*i]).to_string());
                *i += 1;
            }
        } else {
            *i = pos;
            break;
        }
    }
    Ok(ann)
}

impl Amount {
    /// Parse an amount from the string.  Returns (amount, bytes consumed).
    pub fn parse(text: &str, flags: u32) -> Result<(Amount, usize), String> {
        Amount::parse_bytes(text.as_bytes(), flags)
    }

    pub fn parse_bytes(s: &[u8], flags: u32) -> Result<(Amount, usize), String> {
        let mut i = 0usize;
        skip_ws_b(s, &mut i);
        let mut negative = false;
        if i < s.len() && s[i] == b'-' {
            negative = true;
            i += 1;
            skip_ws_b(s, &mut i);
        } else if i < s.len() && s[i] == b'+' {
            i += 1;
            skip_ws_b(s, &mut i);
        }
        let mut comm_flags: u32 = 0;
        let mut symbol = String::new();
        let mut quant = String::new();
        let mut details = Annotation::default();
        let c = if i < s.len() { s[i] } else { b'\n' };
        if c.is_ascii_digit() || c == b'.' {
            quant = parse_quantity(s, &mut i);
            let n = if i < s.len() { s[i] } else { b'\n' };
            if i < s.len() && n != b'\n' {
                if n.is_ascii_whitespace() {
                    comm_flags |= F_SEPARATED;
                }
                symbol = parse_symbol_at(s, &mut i)?;
                if !symbol.is_empty() {
                    comm_flags |= F_SUFFIXED;
                }
                if flags & PARSE_NO_ANNOT == 0 && i < s.len() && s[i] != b'\n' {
                    details = parse_annotation(s, &mut i)?;
                }
            }
        } else {
            let st = i;
            symbol = parse_symbol_at(s, &mut i)?;
            let _ = st;
            if i < s.len() && s[i] != b'\n' {
                if s[i].is_ascii_whitespace() {
                    comm_flags |= F_SEPARATED;
                }
                quant = parse_quantity(s, &mut i);
                if flags & PARSE_NO_ANNOT == 0 && !quant.is_empty() && i < s.len() && s[i] != b'\n' {
                    details = parse_annotation(s, &mut i)?;
                }
            }
        }
        if quant.is_empty() {
            if flags & PARSE_SOFT_FAIL != 0 {
                return Err(String::new());
            }
            return Err("No quantity specified for amount".into());
        }
        let comm = if symbol.is_empty() { 0 } else { find_or_create_comm(&symbol) };
        let qb: Vec<u8> = quant.bytes().collect();
        let mut decimal_offset: u16 = 0;
        let mut string_index = qb.len();
        let mut last_comma: Option<usize> = None;
        let mut last_period: Option<usize> = None;
        let mut last_apostrophe: Option<usize> = None;
        let mut no_more_commas = false;
        let mut no_more_periods = false;
        let no_migrate_style = comm_flags_of(comm) & F_NO_MIGRATE != 0;
        let mut decimal_comma_style = with_pool(|p| p.decimal_comma_default) || comm_flags_of(comm) & F_DECIMAL_COMMA != 0;
        let mut prec: u16 = 0;
        for &ch in qb.iter().rev() {
            string_index -= 1;
            if ch == b'.' {
                if no_more_periods {
                    return Err("Too many periods in amount".into());
                }
                if decimal_comma_style {
                    if decimal_offset % 3 != 0 {
                        return Err("Incorrect use of thousand-mark period".into());
                    }
                    comm_flags |= F_THOUSANDS;
                    no_more_commas = true;
                } else if let Some(lc) = last_comma {
                    decimal_comma_style = true;
                    prec = (qb.len() - 1 - lc) as u16;
                    if decimal_offset % 3 != 0 {
                        return Err("Incorrect use of thousand-mark period".into());
                    }
                    comm_flags |= F_THOUSANDS;
                    no_more_commas = true;
                } else {
                    no_more_periods = true;
                    prec = decimal_offset;
                    decimal_offset = 0;
                }
                if last_period.is_none() {
                    last_period = Some(string_index);
                }
            } else if ch == b',' {
                if no_more_commas {
                    return Err("Too many commas in amount".into());
                }
                if decimal_comma_style {
                    if last_period.is_some() {
                        return Err("Incorrect use of decimal comma".into());
                    } else {
                        no_more_commas = true;
                        prec = decimal_offset;
                        decimal_offset = 0;
                    }
                } else {
                    let mut integer_part_is_zero = false;
                    if last_comma.is_none() && string_index > 0 {
                        let mut all_zeros = true;
                        for k in 0..string_index {
                            if qb[k] != b'0' && !(k == 0 && qb[k] == b'-') {
                                all_zeros = false;
                                break;
                            }
                        }
                        integer_part_is_zero = all_zeros;
                    }
                    if decimal_offset % 3 != 0 || (last_comma.is_none() && decimal_offset > 3) || integer_part_is_zero {
                        if last_comma.is_some() || last_period.is_some() {
                            return Err("Incorrect use of thousand-mark comma".into());
                        } else {
                            decimal_comma_style = true;
                            no_more_commas = true;
                            prec = decimal_offset;
                            decimal_offset = 0;
                        }
                    } else {
                        comm_flags |= F_THOUSANDS;
                        if last_comma.is_some() {
                            no_more_periods = true;
                        }
                    }
                }
                if last_comma.is_none() {
                    last_comma = Some(string_index);
                }
            } else if ch == b'\'' {
                if decimal_offset % 3 != 0 {
                    return Err("Incorrect use of thousand-mark apostrophe".into());
                }
                comm_flags |= F_THOUSANDS | F_APOSTROPHE;
                if last_apostrophe.is_none() {
                    last_apostrophe = Some(string_index);
                }
            } else {
                decimal_offset += 1;
            }
        }
        if decimal_comma_style {
            comm_flags |= F_DECIMAL_COMMA;
        }
        let mut keep = false;
        if flags & PARSE_NO_MIGRATE != 0 {
            keep = true;
        } else if comm != 0 && !no_migrate_style {
            add_comm_flags(comm, comm_flags);
            if comm_flags_of(comm) & F_PREC_FROM_PRICE != 0 && prec > 0 {
                set_comm_precision(comm, prec);
                drop_comm_flags(comm, F_PREC_FROM_PRICE);
            } else if prec > comm_precision(comm) {
                set_comm_precision(comm, prec);
            }
        }
        let digits: String = quant.chars().filter(|c| *c != ',' && *c != '.' && *c != '\'').collect();
        let mut num = BigInt::parse(&digits).ok_or_else(|| "Invalid number".to_string())?;
        let den = if last_comma.is_some() || last_period.is_some() || last_apostrophe.is_some() { BigInt::pow10(prec as usize) } else { BigInt::from_i64(1) };
        if negative {
            num = num.neg();
        }
        let mut a = Amount::from_ratio(num, den, prec, comm);
        a.keep = keep;
        if flags & PARSE_NO_REDUCE == 0 {
            a.reduce();
        }
        if comm != 0 && !details.is_empty() {
            if details.flags & A_PRICE_NOT_PER_UNIT != 0 {
                if let Some(p) = details.price.clone() {
                    let mut np = p.div(&a.abs())?;
                    if np.has_commodity() && np.keep {
                        let rp = a.prec as i32 + comm_precision(np.comm) as i32 + EXTEND as i32;
                        np.roundto(rp);
                    }
                    details.price = Some(Box::new(np));
                }
            }
            a.comm = find_or_create_annotated(comm, &details);
        }
        Ok((a, i))
    }
}

fn comm_flags_of(c: CommId) -> u32 {
    if c == 0 {
        return 0;
    }
    comm_flags(c)
}

// ---- price history ----

pub fn add_price(comm: CommId, when: DateTime, price: Amount) {
    let base = comm_base(comm);
    crate::pool::note_edge(base, price.comm);
    with_pool(|p| {
        let pcomm = price.comm;
        let c = &mut p.comms[base];
        if let Some(e) = c.prices.iter_mut().find(|(w, a)| *w == when && a.comm == pcomm) {
            e.1 = price;
        } else {
            c.prices.push((when, price.clone()));
        }
        let pc = comm_base_of(p, pcomm);
        p.comms[pc].flags |= F_PRIMARY;
    });
}

fn comm_base_of(p: &Pool, id: CommId) -> CommId {
    p.comms[id].base
}

pub fn get_prices(comm: CommId) -> Vec<(DateTime, Amount)> {
    let base = comm_base(comm);
    with_pool(|p| p.comms[base].prices.clone())
}

pub fn commodity_order(a: &Amount, b: &Amount) -> Ordering {
    let sa = comm_base_symbol(a.comm);
    let sb = comm_base_symbol(b.comm);
    match sa.cmp(&sb) {
        Ordering::Equal => {}
        o => return o,
    }
    let aa = comm_annotation(a.comm);
    let ab = comm_annotation(b.comm);
    match (&aa, &ab) {
        (None, None) => return Ordering::Equal,
        (None, Some(_)) => return Ordering::Less,
        (Some(_), None) => return Ordering::Greater,
        _ => {}
    }
    let (aa, ab) = (aa.unwrap(), ab.unwrap());
    match (&aa.price, &ab.price) {
        (None, Some(_)) => return Ordering::Less,
        (Some(_), None) => return Ordering::Greater,
        (Some(pa), Some(pb)) => {
            if pa.comm != pb.comm {
                let mut na = (**pa).clone();
                let mut nb = (**pb).clone();
                na.comm = 0;
                nb.comm = 0;
                let o = commodity_order(&na, &nb);
                if o != Ordering::Equal {
                    return o;
                }
                return commodity_order(pa, pb);
            } else {
                match pa.compare(pb) {
                    Ok(Ordering::Equal) => {}
                    Ok(o) => return o,
                    _ => {}
                }
            }
        }
        _ => {}
    }
    match (&aa.date, &ab.date) {
        (None, Some(_)) => return Ordering::Less,
        (Some(_), None) => return Ordering::Greater,
        (Some(x), Some(y)) if x != y => return x.cmp(y),
        _ => {}
    }
    match (&aa.tag, &ab.tag) {
        (None, Some(_)) => return Ordering::Less,
        (Some(_), None) => return Ordering::Greater,
        (Some(x), Some(y)) if x != y => return x.cmp(y),
        _ => {}
    }
    Ordering::Equal
}
