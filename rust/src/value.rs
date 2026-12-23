// Dynamic values and balances.
use crate::amount::*;
use crate::times::*;
use std::cmp::Ordering;

pub type Res<T> = Result<T, String>;

#[derive(Clone, Debug, Default)]
pub struct Balance {
    pub amounts: Vec<Amount>,
}

impl Balance {
    pub fn new() -> Balance {
        Balance { amounts: vec![] }
    }
    fn find(&self, comm: CommId) -> Option<usize> {
        if comm_has_annotation(comm) {
            let b = comm_base(comm);
            for (i, a) in self.amounts.iter().enumerate() {
                if a.comm == comm || (comm_base(a.comm) == b && a.comm == comm) {
                    return Some(i);
                }
            }
            None
        } else {
            self.amounts.iter().position(|a| a.comm == comm)
        }
    }
    pub fn add_amount(&mut self, amt: &Amount) -> Res<()> {
        if amt.is_realzero() {
            return Ok(());
        }
        match self.find(amt.comm) {
            Some(i) => {
                self.amounts[i] = self.amounts[i].add(amt)?;
            }
            None => self.amounts.push(amt.clone()),
        }
        Ok(())
    }
    pub fn sub_amount(&mut self, amt: &Amount) -> Res<()> {
        if amt.is_realzero() {
            return Ok(());
        }
        match self.find(amt.comm) {
            Some(i) => {
                self.amounts[i] = self.amounts[i].sub(amt)?;
                if self.amounts[i].is_realzero() {
                    self.amounts.remove(i);
                }
            }
            None => self.amounts.push(amt.neg()),
        }
        Ok(())
    }
    pub fn add_balance(&mut self, o: &Balance) -> Res<()> {
        for a in &o.amounts {
            self.add_amount(a)?;
        }
        Ok(())
    }
    pub fn sub_balance(&mut self, o: &Balance) -> Res<()> {
        for a in &o.amounts {
            self.sub_amount(a)?;
        }
        Ok(())
    }
    pub fn is_realzero(&self) -> bool {
        self.amounts.iter().all(|a| a.is_realzero())
    }
    pub fn is_zero(&self) -> bool {
        self.amounts.iter().all(|a| a.is_zero())
    }
    pub fn sorted(&self) -> Vec<&Amount> {
        let mut v: Vec<&Amount> = self.amounts.iter().collect();
        v.sort_by(|a, b| commodity_order(a, b));
        v
    }
    pub fn neg(&self) -> Balance {
        Balance { amounts: self.amounts.iter().map(|a| a.neg()).collect() }
    }
    pub fn strip_with(&self, kp: bool, kd: bool, kt: bool) -> Balance {
        let mut b = Balance::new();
        for a in &self.amounts {
            let _ = b.add_amount(&a.strip_with(kp, kd, kt));
        }
        b
    }
    pub fn commodity_amount(&self, comm: CommId) -> Option<Amount> {
        if comm == 0 {
            if self.amounts.len() == 1 {
                return Some(self.amounts[0].clone());
            }
            return None;
        }
        self.amounts.iter().find(|a| a.comm == comm).cloned()
    }
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        self.print(&mut s, -1, -1, false);
        s
    }
    /// print per balance_t::print
    pub fn print(&self, out: &mut String, first_width: i32, latter_width: i32, right: bool) {
        self.print_fit(out, first_width, latter_width, right, false)
    }
    pub fn print_fit(&self, out: &mut String, first_width: i32, latter_width: i32, right: bool, fit: bool) {
        let mut ef = first_width;
        let mut el = if latter_width < 0 { first_width } else { latter_width };
        if first_width > 0 && right && fit {
            let mut widest = 0;
            for a in self.sorted() {
                if a.is_zero() {
                    continue;
                }
                let w = a.to_string().chars().count() as i32;
                if w > widest {
                    widest = w;
                }
            }
            let extra = (widest - first_width).max(0);
            ef += extra;
            el += extra;
        }
        let mut first = true;
        for a in self.sorted() {
            if a.is_zero() {
                continue;
            }
            let width;
            if !first {
                out.push('\n');
                width = el;
            } else {
                first = false;
                width = ef;
            }
            justify_into(out, &a.to_string(), width, right);
        }
        if first {
            justify_into(out, "0", ef, right);
        }
    }
}

pub fn display_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

pub fn char_width(c: char) -> usize {
    let u = c as u32;
    if u == 0 {
        return 0;
    }
    if (0x300..=0x36f).contains(&u) || (0x200b..=0x200f).contains(&u) || u == 0xfe0f {
        return 0;
    }
    if (0x1100..=0x115f).contains(&u)
        || (0x2e80..=0x303e).contains(&u)
        || (0x3041..=0x33ff).contains(&u)
        || (0x3400..=0x4dbf).contains(&u)
        || (0x4e00..=0x9fff).contains(&u)
        || (0xa000..=0xa4cf).contains(&u)
        || (0xac00..=0xd7a3).contains(&u)
        || (0xf900..=0xfaff).contains(&u)
        || (0xfe30..=0xfe6f).contains(&u)
        || (0xff00..=0xff60).contains(&u)
        || (0xffe0..=0xffe6).contains(&u)
        || (0x1f300..=0x1f64f).contains(&u)
        || (0x1f900..=0x1f9ff).contains(&u)
        || (0x20000..=0x3fffd).contains(&u)
    {
        return 2;
    }
    1
}

pub fn justify_into(out: &mut String, s: &str, width: i32, right: bool) {
    let w = display_width(s) as i32;
    if width > 0 && w < width {
        let pad = " ".repeat((width - w) as usize);
        if right {
            out.push_str(&pad);
            out.push_str(s);
        } else {
            out.push_str(s);
            out.push_str(&pad);
        }
    } else {
        out.push_str(s);
    }
}

#[derive(Clone, Debug)]
pub enum Value {
    Void,
    Bool(bool),
    Int(i64),
    Amount(Amount),
    Balance(Balance),
    Str(String),
    Date(Date),
    DateTime(DateTime),
    Mask(String),
    Seq(Vec<Value>),
}

impl Value {
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Void)
    }
    pub fn label(&self) -> &'static str {
        match self {
            Value::Void => "an uninitialized value",
            Value::Bool(_) => "a boolean",
            Value::Int(_) => "an integer",
            Value::Amount(_) => "an amount",
            Value::Balance(_) => "a balance",
            Value::Str(_) => "a string",
            Value::Date(_) => "a date",
            Value::DateTime(_) => "a date/time",
            Value::Mask(_) => "a regexp",
            Value::Seq(_) => "a sequence",
        }
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Void => "a void",
            Value::Bool(_) => "a boolean",
            Value::Int(_) => "an integer",
            Value::Amount(_) => "an amount",
            Value::Balance(_) => "a balance",
            Value::Str(_) => "a string",
            Value::Date(_) => "a date",
            Value::DateTime(_) => "a date/time",
            Value::Mask(_) => "a regexp",
            Value::Seq(_) => "a sequence",
        }
    }
    pub fn to_bool(&self) -> Res<bool> {
        Ok(match self {
            Value::Void => false,
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Amount(a) => !a.is_zero(),
            Value::Balance(b) => !b.is_zero(),
            Value::Str(s) => !s.is_empty(),
            Value::Date(_) | Value::DateTime(_) => true,
            Value::Mask(_) => return Err("Cannot convert a regexp to a boolean".into()),
            Value::Seq(s) => !s.is_empty(),
        })
    }
    pub fn to_int(&self) -> Res<i64> {
        Ok(match self {
            Value::Int(i) => *i,
            Value::Bool(b) => *b as i64,
            Value::Amount(a) => {
                let t = a.clone();
                let tr = Amount { comm: 0, ..t.truncated_to_int() };
                tr.num.to_i64().unwrap_or(0)
            }
            Value::Str(s) => s.trim().parse::<i64>().map_err(|_| format!("Cannot convert string '{}' to an integer", s))?,
            Value::Void => return Err("Cannot convert an uninitialized value to an integer".into()),
            other => return Err(format!("Cannot convert {} to an integer", other.label())),
        })
    }
    pub fn to_amount(&self) -> Res<Amount> {
        Ok(match self {
            Value::Amount(a) => a.clone(),
            Value::Int(i) => Amount::from_i64(*i),
            Value::Bool(b) => Amount::from_i64(*b as i64),
            Value::Balance(b) => {
                if b.amounts.len() == 1 {
                    b.amounts[0].clone()
                } else if b.amounts.is_empty() {
                    Amount::zero()
                } else {
                    return Err("Cannot convert a balance with multiple commodities to an amount".into());
                }
            }
            Value::Str(s) => Amount::parse(s, 0)?.0,
            other => return Err(format!("Cannot convert {} to an amount", other.label())),
        })
    }
    pub fn to_balance(&self) -> Res<Balance> {
        Ok(match self {
            Value::Balance(b) => b.clone(),
            Value::Amount(a) => {
                let mut b = Balance::new();
                b.add_amount(a)?;
                b
            }
            Value::Int(i) => {
                let mut b = Balance::new();
                b.add_amount(&Amount::from_i64(*i))?;
                b
            }
            Value::Void => Balance::new(),
            other => return Err(format!("Cannot convert {} to a balance", other.label())),
        })
    }
    pub fn to_str(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            Value::Void => String::new(),
            other => other.print(-1, -1, false),
        }
    }
    pub fn is_realzero(&self) -> bool {
        match self {
            Value::Void => true,
            Value::Bool(b) => !*b,
            Value::Int(i) => *i == 0,
            Value::Amount(a) => a.is_realzero(),
            Value::Balance(b) => b.is_realzero(),
            Value::Str(s) => s.is_empty(),
            Value::Seq(s) => s.iter().all(|v| v.is_realzero()),
            _ => false,
        }
    }
    pub fn is_zero(&self) -> bool {
        match self {
            Value::Amount(a) => a.is_zero(),
            Value::Balance(b) => b.is_zero(),
            Value::Seq(s) => s.iter().all(|v| v.is_zero()),
            other => other.is_realzero(),
        }
    }
    pub fn simplify(self) -> Value {
        if self.is_null() {
            return self;
        }
        if self.is_realzero() {
            return Value::Int(0);
        }
        if let Value::Balance(b) = &self {
            if b.amounts.len() == 1 {
                return Value::Amount(b.amounts[0].clone());
            }
        }
        self
    }
    pub fn neg(&self) -> Res<Value> {
        Ok(match self {
            Value::Int(i) => Value::Int(-i),
            Value::Amount(a) => Value::Amount(a.neg()),
            Value::Balance(b) => Value::Balance(b.neg()),
            Value::Bool(b) => Value::Int(-(*b as i64)),
            Value::Seq(s) => {
                let mut v = vec![];
                for x in s {
                    v.push(x.neg()?);
                }
                Value::Seq(v)
            }
            Value::Void => Value::Void,
            other => return Err(format!("Cannot negate {}", other.label())),
        })
    }
    pub fn not(&self) -> Res<Value> {
        Ok(Value::Bool(!self.to_bool()?))
    }
    pub fn abs(&self) -> Res<Value> {
        Ok(match self {
            Value::Int(i) => Value::Int(i.abs()),
            Value::Amount(a) => Value::Amount(a.abs()),
            Value::Balance(b) => {
                let mut r = Balance::new();
                for a in &b.amounts {
                    r.add_amount(&a.abs())?;
                }
                Value::Balance(r)
            }
            other => return Err(format!("Cannot abs {}", other.label())),
        })
    }
    pub fn add(&self, o: &Value) -> Res<Value> {
        if o.is_null() {
            return Ok(self.clone());
        }
        match (self, o) {
            (Value::Void, _) => Ok(o.clone()),
            (Value::Str(a), _) => Ok(Value::Str(format!("{}{}", a, o.to_str()))),
            (Value::Seq(a), Value::Seq(b)) => {
                if a.len() != b.len() {
                    return Err("Cannot add sequences of different lengths".into());
                }
                let mut v = vec![];
                for (x, y) in a.iter().zip(b.iter()) {
                    v.push(x.add(y)?);
                }
                Ok(Value::Seq(v))
            }
            (Value::Seq(a), _) => {
                let mut v = a.clone();
                v.push(o.clone());
                Ok(Value::Seq(v))
            }
            (Value::Date(d), Value::Int(i)) => Ok(Value::Date(d.add_days(*i as i32))),
            (Value::Date(d), Value::Amount(a)) => Ok(Value::Date(d.add_days(a.num.to_i64().unwrap_or(0) as i32))),
            (Value::DateTime(d), Value::Int(i)) => Ok(Value::DateTime(DateTime { date: d.date.add_days((d.secs as i64 + i).div_euclid(86400) as i32), secs: (d.secs as i64 + i).rem_euclid(86400) as i32 })),
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
            (Value::Int(_), _) | (Value::Bool(_), _) => {
                let a = self.to_amount()?;
                Value::Amount(a).add(o)
            }
            (Value::Amount(a), Value::Int(_)) | (Value::Amount(a), Value::Bool(_)) => {
                let b = o.to_amount()?;
                if a.has_commodity() && b.is_realzero() {
                    return Ok(self.clone());
                }
                if a.has_commodity() {
                    let mut bal = Balance::new();
                    bal.add_amount(a)?;
                    bal.add_amount(&b)?;
                    return Ok(Value::Balance(bal));
                }
                Ok(Value::Amount(a.add(&b)?))
            }
            (Value::Amount(a), Value::Amount(b)) => {
                if a.comm == b.comm || a.comm == 0 && b.comm == 0 {
                    return Ok(Value::Amount(a.add(b)?));
                }
                // different commodities (an uncommoditized zero counts as same)
                let mut bal = Balance::new();
                bal.add_amount(a)?;
                bal.add_amount(b)?;
                Ok(Value::Balance(bal))
            }
            (Value::Amount(a), Value::Balance(b)) => {
                let mut bal = b.clone();
                bal.add_amount(a)?;
                Ok(Value::Balance(bal))
            }
            (Value::Balance(a), _) => {
                let mut bal = a.clone();
                match o {
                    Value::Balance(b) => bal.add_balance(b)?,
                    Value::Amount(b) => bal.add_amount(b)?,
                    Value::Int(i) => bal.add_amount(&Amount::from_i64(*i))?,
                    other => return Err(format!("Cannot add {} to a balance", other.label())),
                }
                Ok(Value::Balance(bal))
            }
            _ => Err(format!("Cannot add {} to {}", o.label(), self.label())),
        }
    }
    pub fn sub(&self, o: &Value) -> Res<Value> {
        if o.is_null() {
            return Ok(self.clone());
        }
        let r = match (self, o) {
            (Value::Void, _) => o.neg()?,
            (Value::Date(a), Value::Date(b)) => {
                return Err(format!(
                    "While subtracting {} from {}:\n\u{1}Cannot subtract a date from a date",
                    format_date_written(*b),
                    format_date_written(*a)
                ))
            }
            (Value::Date(d), Value::Int(i)) => Value::Date(d.add_days(-(*i as i32))),
            (Value::Int(a), Value::Int(b)) => Value::Int(a - b),
            (Value::Int(_), _) | (Value::Bool(_), _) => {
                let a = self.to_amount()?;
                return Value::Amount(a).sub(o);
            }
            (Value::Amount(a), Value::Int(_)) | (Value::Amount(a), Value::Bool(_)) => {
                let b = o.to_amount()?;
                if a.has_commodity() {
                    let mut bal = Balance::new();
                    bal.add_amount(a)?;
                    bal.sub_amount(&b)?;
                    Value::Balance(bal)
                } else {
                    Value::Amount(a.sub(&b)?)
                }
            }
            (Value::Amount(a), Value::Amount(b)) => {
                if a.comm == b.comm {
                    Value::Amount(a.sub(b)?)
                } else {
                    let mut bal = Balance::new();
                    bal.add_amount(a)?;
                    bal.sub_amount(b)?;
                    Value::Balance(bal)
                }
            }
            (Value::Amount(a), Value::Balance(b)) => {
                let mut bal = Balance::new();
                bal.add_amount(a)?;
                bal.sub_balance(b)?;
                Value::Balance(bal)
            }
            (Value::Balance(a), _) => {
                let mut bal = a.clone();
                match o {
                    Value::Balance(b) => bal.sub_balance(b)?,
                    Value::Amount(b) => bal.sub_amount(b)?,
                    Value::Int(i) => bal.sub_amount(&Amount::from_i64(*i))?,
                    other => return Err(format!("Cannot subtract {} from a balance", other.label())),
                }
                Value::Balance(bal)
            }
            _ => return Err(format!("Cannot subtract {} from {}", o.label(), self.label())),
        };
        Ok(r.simplify())
    }
    pub fn mul(&self, o: &Value) -> Res<Value> {
        match (self, o) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
            (Value::Int(a), Value::Amount(b)) => {
                let x = Amount::from_i64(*a);
                Ok(Value::Amount(x.mul(b)))
            }
            (Value::Amount(a), Value::Int(b)) => Ok(Value::Amount(a.mul(&Amount::from_i64(*b)))),
            (Value::Amount(a), Value::Amount(b)) => Ok(Value::Amount(a.mul(b))),
            (Value::Balance(a), Value::Int(_)) | (Value::Balance(a), Value::Amount(_)) => {
                let b = o.to_amount()?;
                let mut r = Balance::new();
                if a.is_realzero() {
                    return Ok(self.clone());
                }
                if b.is_realzero() {
                    return Ok(Value::Amount(b));
                }
                if !b.has_commodity() {
                    for x in &a.amounts {
                        r.add_amount(&x.mul(&b))?;
                    }
                } else if a.amounts.len() == 1 {
                    if comm_base(a.amounts[0].comm) == comm_base(b.comm) {
                        r.add_amount(&a.amounts[0].mul(&b))?;
                    } else {
                        return Err("Cannot multiply a balance with annotated commodities by a commoditized amount".into());
                    }
                } else {
                    return Err("Cannot multiply a multi-commodity balance by a commoditized amount".into());
                }
                Ok(Value::Balance(r).simplify_keep())
            }
            (Value::Str(s), Value::Int(n)) => Ok(Value::Str(s.repeat((*n).max(0) as usize))),
            (Value::Void, _) | (_, Value::Void) => Ok(Value::Void),
            _ => Err(format!("Cannot multiply {} with {}", self.label(), o.label())),
        }
    }
    fn simplify_keep(self) -> Value {
        if let Value::Balance(b) = &self {
            if b.amounts.len() == 1 {
                return Value::Amount(b.amounts[0].clone());
            }
        }
        self
    }
    pub fn div(&self, o: &Value) -> Res<Value> {
        match (self, o) {
            (Value::Int(a), Value::Int(b)) => {
                if *b == 0 {
                    return Err("Divide by zero".into());
                }
                Ok(Value::Amount(Amount::from_i64(*a).div(&Amount::from_i64(*b))?))
            }
            (Value::Int(a), Value::Amount(b)) => Ok(Value::Amount(Amount::from_i64(*a).div(b)?)),
            (Value::Amount(a), Value::Int(b)) => Ok(Value::Amount(a.div(&Amount::from_i64(*b))?)),
            (Value::Amount(a), Value::Amount(b)) => Ok(Value::Amount(a.div(b)?)),
            (Value::Balance(a), Value::Int(_)) | (Value::Balance(a), Value::Amount(_)) => {
                let b = o.to_amount()?;
                if a.is_realzero() {
                    return Ok(self.clone());
                }
                if b.is_realzero() {
                    return Err("Divide by zero".into());
                }
                let mut r = Balance::new();
                if !b.has_commodity() {
                    for x in &a.amounts {
                        r.add_amount(&x.div(&b)?)?;
                    }
                } else if a.amounts.len() == 1 {
                    r.add_amount(&a.amounts[0].div(&b)?)?;
                } else {
                    return Err("Cannot divide a multi-commodity balance by a commoditized amount".into());
                }
                Ok(Value::Balance(r).simplify_keep())
            }
            (Value::Void, _) | (_, Value::Void) => Ok(Value::Void),
            _ => Err(format!("Cannot divide {} by {}", self.label(), o.label())),
        }
    }
    pub fn compare(&self, o: &Value) -> Res<Ordering> {
        match (self, o) {
            (Value::Int(a), Value::Int(b)) => Ok(a.cmp(b)),
            (Value::Date(a), Value::Date(b)) => Ok(a.cmp(b)),
            (Value::DateTime(a), Value::DateTime(b)) => Ok(a.cmp(b)),
            (Value::Date(a), Value::DateTime(b)) => Ok(DateTime { date: *a, secs: 0 }.cmp(b)),
            (Value::DateTime(a), Value::Date(b)) => Ok(a.cmp(&DateTime { date: *b, secs: 0 })),
            (Value::Str(a), Value::Str(b)) => Ok(a.cmp(b)),
            (Value::Bool(a), Value::Bool(b)) => Ok(a.cmp(b)),
            (Value::Amount(a), Value::Amount(b)) => {
                if a.comm != b.comm && a.comm != 0 && b.comm != 0 {
                    let o = commodity_order(a, b);
                    if o != Ordering::Equal {
                        return Ok(o);
                    }
                }
                a.compare(&Amount { comm: a.comm, ..b.clone() }).or_else(|_| Ok(Ordering::Equal))
            }
            (Value::Amount(_), Value::Int(_)) | (Value::Int(_), Value::Amount(_)) | (Value::Bool(_), _) | (_, Value::Bool(_)) => {
                let a = self.to_amount()?;
                let b = o.to_amount()?;
                a.compare(&Amount { comm: a.comm, ..b })
            }
            (Value::Balance(_), _) | (_, Value::Balance(_)) => {
                let a = self.to_balance()?;
                let b = o.to_balance()?;
                if a.amounts.len() == 1 && b.amounts.len() == 1 {
                    return Value::Amount(a.amounts[0].clone()).compare(&Value::Amount(b.amounts[0].clone()));
                }
                Err(format!("Cannot compare {} to {}", self.label(), o.label()))
            }
            (Value::Void, Value::Void) => Ok(Ordering::Equal),
            (Value::Void, _) => Ok(Ordering::Less),
            (_, Value::Void) => Ok(Ordering::Greater),
            _ => Err(format!("Cannot compare {} to {}", self.label(), o.label())),
        }
    }
    pub fn is_equal(&self, o: &Value) -> Res<bool> {
        match (self, o) {
            (Value::Str(a), Value::Str(b)) => Ok(a == b),
            (Value::Void, Value::Void) => Ok(true),
            (Value::Void, _) | (_, Value::Void) => Ok(false),
            (Value::Amount(a), Value::Amount(b)) => Ok(a.comm == b.comm && a.num.mul(&b.den) == b.num.mul(&a.den)),
            (Value::Balance(a), Value::Balance(b)) => {
                if a.amounts.len() != b.amounts.len() {
                    return Ok(false);
                }
                for x in &a.amounts {
                    match b.amounts.iter().find(|y| y.comm == x.comm) {
                        Some(y) if y == x => {}
                        _ => return Ok(false),
                    }
                }
                Ok(true)
            }
            (Value::Str(_), _) | (_, Value::Str(_)) => Err(format!("Cannot compare {} to {}", self.label(), o.label())),
            _ => Ok(self.compare(o)? == Ordering::Equal),
        }
    }
    pub fn strip_with(&self, kp: bool, kd: bool, kt: bool) -> Value {
        match self {
            Value::Amount(a) => Value::Amount(a.strip_with(kp, kd, kt)),
            Value::Balance(b) => Value::Balance(b.strip_with(kp, kd, kt)),
            Value::Seq(s) => Value::Seq(s.iter().map(|v| v.strip_with(kp, kd, kt)).collect()),
            other => other.clone(),
        }
    }
    pub fn print(&self, first_width: i32, latter_width: i32, right: bool) -> String {
        let mut out = String::new();
        match self {
            Value::Void => {}
            Value::Bool(b) => justify_scalar(&mut out, if *b { "1" } else { "0" }, first_width, right),
            Value::Int(i) => justify_scalar(&mut out, &format!("{}", i), first_width, right),
            Value::Date(d) => justify_scalar(&mut out, &format_date_written(*d), first_width, right),
            Value::DateTime(d) => justify_scalar(&mut out, &format_datetime_written(*d), first_width, right),
            Value::Amount(a) => {
                if a.is_zero() {
                    justify_scalar(&mut out, "0", first_width, right);
                } else {
                    justify_into(&mut out, &a.to_string(), first_width, right);
                }
            }
            Value::Balance(b) => b.print(&mut out, first_width, latter_width, right),
            Value::Str(s) => {
                if first_width > 0 {
                    justify_into(&mut out, s, first_width, right)
                } else {
                    out.push_str(s)
                }
            }
            Value::Mask(m) => out.push_str(&format!("/{}/", m)),
            Value::Seq(s) => {
                out.push('(');
                for (i, v) in s.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&v.print(first_width, latter_width, right));
                }
                out.push(')');
            }
        }
        out
    }
    pub fn dump(&self, relaxed: bool) -> String {
        match self {
            Value::Void => "null".into(),
            Value::Bool(b) => if *b { "true".into() } else { "false".into() },
            Value::Int(i) => format!("{}", i),
            Value::Amount(a) => {
                if relaxed {
                    a.to_string()
                } else {
                    format!("{{{}}}", a)
                }
            }
            Value::Balance(b) => b.to_string(),
            Value::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
            Value::Date(d) => format!("[{}]", format_date_written(*d)),
            Value::DateTime(d) => format!("[{}]", format_datetime_written(*d)),
            Value::Mask(m) => format!("/{}/", m),
            Value::Seq(s) => {
                let parts: Vec<String> = s.iter().map(|v| v.dump(relaxed)).collect();
                format!("({})", parts.join(", "))
            }
        }
    }
}

fn justify_scalar(out: &mut String, s: &str, width: i32, right: bool) {
    justify_into(out, s, width, right);
}

impl Amount {
    pub fn truncated_to_int(&self) -> Amount {
        let (q, _) = self.num.divrem(&self.den);
        Amount::from_ratio(q, crate::bigint::BigInt::from_i64(1), 0, self.comm)
    }
}
