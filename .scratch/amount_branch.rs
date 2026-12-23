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
pub const F_TIME_COLON: u32 = 0x1000;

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
    pub smaller: Option<Box<Amount>>,
    pub larger: Option<Box<Amount>>,
}

pub struct Pool {
    pub comms: Vec<Commodity>,
    pub by_name: BTreeMap<String, CommId>,
    pub annotated: Vec<CommId>,
    pub default_comm: Option<CommId>,
    pub decimal_comma_default: bool,
    pub time_colon_default: bool,
    pub keep_base: bool,
}

thread_local! {
    pub static POOL: RefCell<Pool> = RefCell::new(Pool::new());
    static BUILTINS_DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Pool {
    fn new() -> Pool {
        let null = Commodity { symbol: String::new(), precision: 0, flags: F_BUILTIN, base: 0, ann: None, prices: vec![], nomarket: false, smaller: None, larger: None };
        Pool { comms: vec![null], by_name: BTreeMap::new(), annotated: vec![], default_comm: None, decimal_comma_default: false, time_colon_default: false, keep_base: false }
    }
}

pub fn with_pool<R>(f: impl FnOnce(&mut Pool) -> R) -> R {
    init_builtins();
    POOL.with(|p| f(&mut p.borrow_mut()))
}

/// `--decimal-comma`, `--time-colon`, `--base` (commodity_t::decimal_comma_by_default etc.).
pub fn set_style_options(decimal_comma: bool, time_colon: bool, keep_base: bool) {
    with_pool(|p| {
        if decimal_comma {
            p.decimal_comma_default = true;
        }
        if time_colon {
            p.time_colon_default = true;
        }
        if keep_base {
            p.keep_base = true;
        }
    });
}

/// amount_t::initialize + session start: the builtin `s` and `%` commodities and
/// the time conversions 1.0m = 60s, 1.00h = 60m.
fn init_builtins() {
    if BUILTINS_DONE.with(|d| d.replace(true)) {
        return;
    }
    POOL.with(|p| {
        let mut p = p.borrow_mut();
        for sym in ["s", "%"] {
            let id = p.comms.len();
            p.comms.push(Commodity { symbol: sym.to_string(), precision: 0, flags: F_BUILTIN | F_NOMARKET, base: id, ann: None, prices: vec![], nomarket: false, smaller: None, larger: None });
            p.by_name.insert(sym.to_string(), id);
        }
    });
    let _ = Amount::parse_conversion("1.0m", "60s");
    let _ = Amount::parse_conversion("1.00h", "60m");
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
        p.comms.push(Commodity { symbol: disp, precision: 0, flags, base: id, ann: None, prices: vec![], nomarket: false, smaller: None, larger: None });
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
/// The symbol without the display quotes (commodity_t::base_symbol).
pub fn comm_raw_symbol(id: CommId) -> String {
    let s = comm_base_symbol(id);
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1].to_string()
    } else {
        s
    }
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
    with_pool(|p| {
        for &id in &p.annotated {
            let c = &p.comms[id];
            if c.base == base && ann_equal(c.ann.as_ref().unwrap(), ann) {
                return id;
            }
        }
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
        self.multiply(o, false)
    }
    /// amount_t::multiply (`ignore_commodity` leaves a bare left side bare).
    pub fn multiply(&self, o: &Amount, ignore_commodity: bool) -> Amount {
        let n = self.num.mul(&o.num);
        let mut d = self.den.mul(&o.den);
        let mut prec = self.prec.wrapping_add(o.prec);
        let mut comm = self.comm;
        if o.comm != 0 && comm_base_symbol(o.comm) == "%" {
            d = d.mul(&BigInt::from_i64(100));
            prec = prec.wrapping_add(2);
            if self.comm == 0 && !ignore_commodity {
                comm = o.comm;
            }
        } else if self.comm == 0 && !ignore_commodity {
            comm = o.comm;
        }
        let mut a = Amount::from_ratio(n, d, prec, comm);
        a.keep = self.keep;
        a.cost_prec = self.cost_prec;
        if a.comm != 0 && !a.keep {
            let cp = comm_precision(a.comm);
            if a.prec > cp.wrapping_add(EXTEND) {
                a.prec = cp.wrapping_add(EXTEND);
            }
        }
        a
    }
    pub fn div(&self, o: &Amount) -> Result<Amount, String> {
        if o.is_realzero() {
            return Err("Divide by zero".into());
        }
        let mut n = self.num.mul(&o.den);
        let d = self.den.mul(&o.num);
        let prec = self.prec.wrapping_add(o.prec).wrapping_add(EXTEND);
        let mut comm = self.comm;
        if o.comm != 0 && comm_base_symbol(o.comm) == "%" {
            n = n.mul(&BigInt::from_i64(100));
        } else if self.comm == 0 {
            comm = o.comm;
        }
        let mut a = Amount::from_ratio(n, d, prec, comm);
        a.keep = self.keep;
        a.cost_prec = self.cost_prec;
        if a.comm != 0 && !a.keep {
            let cp = comm_precision(a.comm);
            if a.prec > cp.wrapping_add(EXTEND) {
                a.prec = cp.wrapping_add(EXTEND);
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
        a.cost_prec = self.cost_prec;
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
        self.print_ex(no_computed_annotations, false)
    }

    /// amount_t::print with AMOUNT_PRINT_NO_COMPUTED_ANNOTATIONS / AMOUNT_PRINT_ELIDE_COMMODITY_QUOTES.
    pub fn print_ex(&self, no_computed_annotations: bool, elide_quotes: bool) -> String {
        self.print_full(no_computed_annotations, elide_quotes, false)
    }

    /// Adds AMOUNT_PRINT_PRESERVE_TOTAL_COST (`{{total}}` for per-lot totals).
    pub fn print_full(&self, no_computed_annotations: bool, elide_quotes: bool, preserve_total_cost: bool) -> String {
        let comm = self.comm;
        let (symbol, flags, cprec) = with_pool(|p| {
            let c = &p.comms[comm];
            let b = &p.comms[c.base];
            (b.symbol.clone(), b.flags, b.precision)
        });
        let shown = if elide_quotes && flags & F_SEPARATED != 0 && symbol.starts_with('"') && symbol.len() >= 2 {
            let sub = &symbol[1..symbol.len() - 1];
            if sub.bytes().all(|c| c.is_ascii_digit()) {
                symbol.clone()
            } else {
                sub.to_string()
            }
        } else {
            symbol.clone()
        };
        let mut out = String::new();
        if comm != 0 && flags & F_SUFFIXED == 0 {
            out.push_str(&shown);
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
            out.push_str(&shown);
        }
        if let Some(ann) = self.annotation() {
            out.push_str(&annotation_string_ex(&ann, no_computed_annotations, Some(self), preserve_total_cost));
        }
        out
    }
}

pub fn annotation_string(ann: &Annotation, no_computed: bool, qty: Option<&Amount>) -> String {
    annotation_string_ex(ann, no_computed, qty, false)
}

pub fn annotation_string_ex(ann: &Annotation, no_computed: bool, qty: Option<&Amount>, preserve_total_cost: bool) -> String {
    let mut out = String::new();
    let keep_base = with_pool(|p| p.keep_base);
    let shown = |a: &Amount| if keep_base { a.to_string() } else { a.unreduced_units().to_string() };
    if let Some(price) = &ann.price {
        if !no_computed || ann.flags & A_PRICE_CALCULATED == 0 {
            let fixed = if ann.flags & A_PRICE_FIXATED != 0 { "=" } else { "" };
            match qty {
                Some(q) if ann.flags & A_PRICE_NOT_PER_UNIT != 0 && preserve_total_cost => {
                    let total = price.mul(&q.abs());
                    out.push_str(&format!(" {{{{{}{}}}}}", fixed, shown(&total)));
                }
                _ => out.push_str(&format!(" {{{}{}}}", fixed, shown(price))),
            }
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
    // The null commodity carries style flags too (D directive), so it is treated like any other.
    let _ = comm;
    let (dc_default, tc_default) = with_pool(|p| (p.decimal_comma_default, p.time_colon_default));
    let decimal_comma = flags & F_DECIMAL_COMMA != 0 || dc_default;
    let time_colon = (symbol == "h" || symbol == "m") && (tc_default || flags & F_TIME_COLON != 0);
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
    let bytes = buf.as_bytes();
    let mut out = String::new();
    let mut k = 0;
    while k < bytes.len() {
        let c = bytes[k] as char;
        if c == '.' {
            if time_colon {
                out.push(':');
                let mut frac_val: i64 = 0;
                let mut divisor: i64 = 1;
                let mut num_digits = 0usize;
                let mut q = k + 1;
                while q < bytes.len() && bytes[q].is_ascii_digit() {
                    frac_val = frac_val.wrapping_mul(10).wrapping_add((bytes[q] - b'0') as i64);
                    divisor = divisor.wrapping_mul(10);
                    num_digits += 1;
                    q += 1;
                }
                let minutes = if divisor == 0 { 0 } else { frac_val.wrapping_mul(60).wrapping_add(divisor / 2) / divisor };
                let min_width = if minutes == 0 { 1 } else if minutes >= 10 { 2 } else { 1 };
                let width = num_digits.max(min_width);
                out.push_str(&format!("{:0>w$}", minutes, w = width));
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
        k += 1;
    }
    out
}

// ---- parsing ----

pub const PARSE_NO_MIGRATE: u32 = 1;
pub const PARSE_NO_REDUCE: u32 = 2;
pub const PARSE_SOFT_FAIL: u32 = 4;
pub const PARSE_NO_ANNOT: u32 = 8;
pub const PARSE_APPLY_STYLE_TO_BARE: u32 = 16;

fn parse_quantity(s: &[u8], i: &mut usize) -> String {
    let mut out = String::new();
    while *i < s.len() && is_space_b(s[*i]) {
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

/// C isspace: space, \t, \n, \v, \f, \r.
fn is_space_b(c: u8) -> bool {
    matches!(c, b' ' | 0x09..=0x0d)
}

fn skip_ws_b(s: &[u8], i: &mut usize) {
    while *i < s.len() && is_space_b(s[*i]) {
        *i += 1;
    }
}

pub fn parse_symbol_at(s: &[u8], i: &mut usize) -> Result<String, String> {
    let pos0 = *i;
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
    }
    if sym.is_empty() {
        *i = pos0;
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
                if is_space_b(n) {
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
                if is_space_b(s[i]) {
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
        } else if comm == 0 && !no_migrate_style && flags & PARSE_APPLY_STYLE_TO_BARE != 0 {
            let numeric = F_THOUSANDS | F_DECIMAL_COMMA | F_APOSTROPHE;
            add_comm_flags(0, comm_flags & numeric);
            if prec > comm_precision(0) {
                set_comm_precision(0, prec);
            }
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
    comm_flags(c)
}

// ---- remaining amount_t operations ----

fn comm_smaller(id: CommId) -> Option<Amount> {
    with_pool(|p| p.comms[p.comms[id].base].smaller.as_ref().map(|b| (**b).clone()))
}

fn comm_larger(id: CommId) -> Option<Amount> {
    with_pool(|p| p.comms[p.comms[id].base].larger.as_ref().map(|b| (**b).clone()))
}

/// Round num/den to a 53-bit significand (mpfr_set_q with the default 53-bit
/// temporary), returning (magnitude significand, exponent): |value| = m * 2^e.
fn round53(num: &BigInt, den: &BigInt) -> (BigInt, i64) {
    let n = num.abs();
    if n.is_zero() {
        return (BigInt::zero(), 0);
    }
    let nb = n.bits() as i64;
    let db = den.bits() as i64;
    let s = (56 - nb + db).max(0);
    let (q, r) = n.shl(s as usize).divrem(den);
    let extra = q.bits() as i64 - 53;
    if extra <= 0 {
        return (q, -s);
    }
    let ex = extra as usize;
    let hi = q.shr_mag(ex);
    let lo = q.sub(&hi.shl(ex));
    let half = BigInt::from_i64(1).shl(ex - 1);
    let up = match lo.cmp(&half) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => !r.is_zero() || hi.is_odd(),
    };
    let m = if up { hi.add(&BigInt::from_i64(1)) } else { hi };
    (m, extra - s)
}

impl Amount {
    pub fn precision(&self) -> u16 {
        self.prec
    }
    pub fn keep_precision(&self) -> bool {
        self.keep
    }
    pub fn set_keep_precision(&mut self, keep: bool) {
        self.keep = keep;
    }
    pub fn is_nonzero(&self) -> bool {
        !self.is_zero()
    }
    pub fn negated(&self) -> Amount {
        self.neg()
    }
    /// Parse the whole of `s` as an amount (amount_t(const string&)).
    pub fn from_str_amount(s: &str) -> Result<Amount, String> {
        Amount::parse(s, 0).map(|r| r.0)
    }
    /// amount_t::exact: parsed with PARSE_NO_MIGRATE, so the commodity style
    /// is untouched and the full precision is kept.
    pub fn exact(s: &str) -> Result<Amount, String> {
        Amount::parse(s, PARSE_NO_MIGRATE).map(|r| r.0)
    }
    /// amount_t(double): exact binary fraction, precision `EXTEND`.
    pub fn from_f64(v: f64) -> Amount {
        if !v.is_finite() || v == 0.0 {
            let mut a = Amount::zero();
            a.prec = EXTEND;
            return a;
        }
        let bits = v.to_bits();
        let neg = bits >> 63 != 0;
        let exp = ((bits >> 52) & 0x7ff) as i64;
        let frac = bits & ((1u64 << 52) - 1);
        let (mant, e) = if exp == 0 { (frac, -1074) } else { (frac | (1u64 << 52), exp - 1075) };
        let mut num = BigInt::from_u64(mant);
        let mut den = BigInt::from_i64(1);
        if e >= 0 {
            num = num.shl(e as usize);
        } else {
            den = den.shl((-e) as usize);
        }
        if neg {
            num = num.neg();
        }
        Amount::from_ratio(num, den, EXTEND, 0)
    }
    /// The quantity without commodity (amount_t::number).
    pub fn number(&self) -> Amount {
        let mut a = self.clone();
        a.comm = 0;
        a
    }
    pub fn to_fullstring(&self) -> String {
        self.unrounded().to_string()
    }
    pub fn quantity_string(&self) -> String {
        self.number().to_string()
    }
    pub fn set_cost_precision(&mut self, prec: u16) {
        self.roundto(prec as i32);
        self.prec = prec;
        self.cost_prec = true;
    }
    pub fn invert(&self) -> Amount {
        let mut a = self.clone();
        if !a.num.is_zero() {
            let (n, d) = normalize(a.den.clone(), a.num.clone());
            a.num = n;
            a.den = d;
        }
        a
    }
    pub fn floor(&self) -> Amount {
        let (mut q, r) = self.num.divrem(&self.den);
        if !r.is_zero() && self.num.sign() < 0 {
            q = q.sub(&BigInt::from_i64(1));
        }
        let mut a = self.clone();
        a.num = q;
        a.den = BigInt::from_i64(1);
        a
    }
    pub fn ceiling(&self) -> Amount {
        let (mut q, r) = self.num.divrem(&self.den);
        if !r.is_zero() && self.num.sign() > 0 {
            q = q.add(&BigInt::from_i64(1));
        }
        let mut a = self.clone();
        a.num = q;
        a.den = BigInt::from_i64(1);
        a
    }
    /// in_place_round_to_commodity_precision
    pub fn round_to_commodity_precision(&mut self) {
        if self.comm != 0 {
            let cp = comm_precision(self.comm);
            if cp > 0 && self.prec > cp {
                self.roundto(cp as i32);
                self.keep = false;
                return;
            }
            if cp == 0 && self.keep && self.prec > 0 {
                return;
            }
        }
        if self.keep {
            self.keep = false;
        }
    }
    fn rounded_to_integer(&self) -> BigInt {
        let (m, e) = round53(&self.num, &self.den);
        let mag = if e >= 0 {
            if e > 128 && !m.is_zero() {
                m.shl(128)
            } else {
                m.shl(e as usize)
            }
        } else {
            let sh = (-e) as usize;
            let qi = m.shr_mag(sh);
            let rem = m.sub(&qi.shl(sh));
            let half = BigInt::from_i64(1).shl(sh - 1);
            let up = match rem.cmp(&half) {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => qi.is_odd(),
            };
            if up {
                qi.add(&BigInt::from_i64(1))
            } else {
                qi
            }
        };
        if self.num.sign() < 0 {
            mag.neg()
        } else {
            mag
        }
    }
    /// amount_t::display_rounded: rounded (half away from zero) to the display precision.
    pub fn display_rounded(&self) -> Amount {
        let mut a = self.clone();
        a.roundto(self.display_precision() as i32);
        a
    }
    /// amount_t::roundto(places) returning a copy.
    pub fn rounded_to(&self, places: i32) -> Amount {
        let mut a = self.clone();
        a.roundto(places);
        a
    }
    pub fn floored(&self) -> Amount {
        self.floor()
    }
    pub fn ceilinged(&self) -> Amount {
        self.ceiling()
    }
    pub fn fits_in_long(&self) -> bool {
        self.rounded_to_integer().to_i64().is_some()
    }
    /// amount_t::to_long (mpfr_get_si: nearest, saturating).
    pub fn to_long(&self) -> i64 {
        let i = self.rounded_to_integer();
        match i.to_i64() {
            Some(v) => v,
            None => {
                if i.sign() < 0 {
                    i64::MIN
                } else {
                    i64::MAX
                }
            }
        }
    }

    /// in_place_reduce: walk the `smaller` chain (hours -> minutes -> seconds).
    pub fn reduce(&mut self) {
        let original = self.comm;
        let mut scale = Amount::from_i64(1);
        let mut scaled = false;
        let mut depth = 0;
        while self.comm != 0 {
            let sm = match comm_smaller(self.comm) {
                Some(s) => s,
                None => break,
            };
            depth += 1;
            if depth > 100 {
                break;
            }
            let step = sm.number();
            *self = self.multiply(&step, false);
            scale = scale.multiply(&step, false);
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
            let lg = match comm_larger(comm) {
                Some(l) => l,
                None => break,
            };
            depth += 1;
            if depth > 100 {
                break;
            }
            let step = lg.number();
            let next = match tmp.div(&step) {
                Ok(n) => n,
                Err(_) => break,
            };
            if next.abs().num.mul(&one.den).cmp(&one.num.mul(&next.den)) == Ordering::Less {
                break;
            }
            tmp = next;
            scale = scale.multiply(&step, false);
            comm = lg.comm;
            shifted = true;
        }
        if shifted {
            *self = tmp;
            if self.comm != 0 && comm_has_annotation(self.comm) {
                if let Some(mut details) = comm_annotation(self.comm) {
                    if let Some(p) = details.price.clone() {
                        details.price = Some(Box::new(p.multiply(&scale, false)));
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
    pub fn unreduced_units(&self) -> Amount {
        self.unreduced()
    }

    /// amount_t::parse_conversion("1.0m", "60s").  Errors carry the message text.
    pub fn parse_conversion(larger_str: &str, smaller_str: &str) -> Result<(), String> {
        let mut larger = Amount::parse(larger_str, PARSE_NO_REDUCE)?.0;
        let mut smaller = Amount::parse(smaller_str, PARSE_NO_REDUCE)?.0;
        if !larger.number().is_realzero() {
            let ln = larger.number();
            smaller = smaller.div(&ln)?;
            larger = larger.div(&ln)?;
        }
        larger = larger.multiply(&smaller.number(), false);
        if larger.comm != 0 && smaller.comm != 0 {
            let lbase = comm_base(larger.comm);
            let sbase = comm_base(smaller.comm);
            let mut c = smaller.comm;
            let mut guard = 0;
            while let Some(sm) = comm_smaller(c) {
                if comm_base(sm.comm) == lbase {
                    return Err("Commodity conversion would create a cycle".into());
                }
                c = sm.comm;
                guard += 1;
                if guard > 1000 {
                    break;
                }
            }
            let mut c = larger.comm;
            let mut guard = 0;
            while let Some(lg) = comm_larger(c) {
                if comm_base(lg.comm) == sbase {
                    return Err("Commodity conversion would create a cycle".into());
                }
                c = lg.comm;
                guard += 1;
                if guard > 1000 {
                    break;
                }
            }
        }
        if larger.comm != 0 {
            let sflags = comm_flags(smaller.comm);
            with_pool(|p| {
                let b = p.comms[larger.comm].base;
                p.comms[b].smaller = Some(Box::new(smaller.clone()));
                p.comms[b].flags |= sflags | F_NOMARKET;
            });
        }
        if smaller.comm != 0 {
            with_pool(|p| {
                let b = p.comms[smaller.comm].base;
                p.comms[b].larger = Some(Box::new(larger.clone()));
            });
        }
        Ok(())
    }
}

// ---- price history ----

pub fn add_price(comm: CommId, when: DateTime, price: Amount) {
    let base = comm_base(comm);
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
    let sa = comm_raw_symbol(a.comm);
    let sb = comm_raw_symbol(b.comm);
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
