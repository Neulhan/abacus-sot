// Minimal arbitrary-precision integer (sign + magnitude, base 2^32).
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigInt {
    pub neg: bool,
    pub mag: Vec<u32>, // little endian, no trailing zeros; empty = 0
}

fn trim(v: &mut Vec<u32>) {
    while let Some(&0) = v.last() {
        v.pop();
    }
}

pub fn cmp_mag(a: &[u32], b: &[u32]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

fn add_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut r = Vec::with_capacity(a.len() + 1);
    let mut carry = 0u64;
    for i in 0..a.len() {
        let s = a[i] as u64 + if i < b.len() { b[i] as u64 } else { 0 } + carry;
        r.push(s as u32);
        carry = s >> 32;
    }
    if carry > 0 {
        r.push(carry as u32);
    }
    r
}

// a >= b required
fn sub_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut r = Vec::with_capacity(a.len());
    let mut borrow = 0i64;
    for i in 0..a.len() {
        let mut d = a[i] as i64 - borrow - if i < b.len() { b[i] as i64 } else { 0 };
        if d < 0 {
            d += 1 << 32;
            borrow = 1;
        } else {
            borrow = 0;
        }
        r.push(d as u32);
    }
    trim(&mut r);
    r
}

fn mul_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![0u32; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0u64;
        for j in 0..b.len() {
            let t = a[i] as u64 * b[j] as u64 + r[i + j] as u64 + carry;
            r[i + j] = t as u32;
            carry = t >> 32;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let t = r[k] as u64 + carry;
            r[k] = t as u32;
            carry = t >> 32;
            k += 1;
        }
    }
    trim(&mut r);
    r
}

fn shl_mag(a: &[u32], n: usize) -> Vec<u32> {
    if a.is_empty() {
        return vec![];
    }
    let words = n / 32;
    let bits = n % 32;
    let mut r = vec![0u32; words];
    if bits == 0 {
        r.extend_from_slice(a);
    } else {
        let mut carry = 0u32;
        for &x in a {
            r.push((x << bits) | carry);
            carry = x >> (32 - bits);
        }
        if carry > 0 {
            r.push(carry);
        }
    }
    r
}

fn shr_mag(a: &[u32], n: usize) -> Vec<u32> {
    let words = n / 32;
    let bits = n % 32;
    if words >= a.len() {
        return vec![];
    }
    let mut r = Vec::new();
    for i in words..a.len() {
        let lo = a[i] >> bits;
        let hi = if bits > 0 && i + 1 < a.len() { a[i + 1] << (32 - bits) } else { 0 };
        r.push(lo | hi);
    }
    trim(&mut r);
    r
}

fn divrem_small(a: &[u32], d: u32) -> (Vec<u32>, u32) {
    let mut q = vec![0u32; a.len()];
    let mut rem = 0u64;
    for i in (0..a.len()).rev() {
        let cur = (rem << 32) | a[i] as u64;
        q[i] = (cur / d as u64) as u32;
        rem = cur % d as u64;
    }
    trim(&mut q);
    (q, rem as u32)
}

// Knuth algorithm D
fn divrem_mag(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if cmp_mag(a, b) == Ordering::Less {
        return (vec![], a.to_vec());
    }
    if b.len() == 1 {
        let (q, r) = divrem_small(a, b[0]);
        return (q, if r == 0 { vec![] } else { vec![r] });
    }
    let s = b[b.len() - 1].leading_zeros() as usize;
    let v = shl_mag(b, s);
    let mut u = shl_mag(a, s);
    if u.len() == a.len() {
        u.push(0);
    }
    while u.len() < a.len() + 1 {
        u.push(0);
    }
    let n = v.len();
    let m = u.len() - n - 1;
    let mut q = vec![0u32; m + 1];
    let base: u64 = 1 << 32;
    for j in (0..=m).rev() {
        let num = ((u[j + n] as u64) << 32) | u[j + n - 1] as u64;
        let mut qhat = num / v[n - 1] as u64;
        let mut rhat = num % v[n - 1] as u64;
        while qhat >= base || qhat * v[n - 2] as u64 > ((rhat << 32) | u[j + n - 2] as u64) {
            qhat -= 1;
            rhat += v[n - 1] as u64;
            if rhat >= base {
                break;
            }
        }
        let mut borrow: i64 = 0;
        let mut carry: u64 = 0;
        for i in 0..n {
            let p = qhat * v[i] as u64 + carry;
            carry = p >> 32;
            let t = u[i + j] as i64 - borrow - (p & 0xffff_ffff) as i64;
            if t < 0 {
                u[i + j] = (t + (1 << 32)) as u32;
                borrow = 1;
            } else {
                u[i + j] = t as u32;
                borrow = 0;
            }
        }
        let t = u[j + n] as i64 - borrow - carry as i64;
        if t < 0 {
            u[j + n] = (t + (1 << 32)) as u32;
            // add back
            qhat -= 1;
            let mut c = 0u64;
            for i in 0..n {
                let s2 = u[i + j] as u64 + v[i] as u64 + c;
                u[i + j] = s2 as u32;
                c = s2 >> 32;
            }
            u[j + n] = (u[j + n] as u64 + c) as u32;
        } else {
            u[j + n] = t as u32;
        }
        q[j] = qhat as u32;
    }
    trim(&mut q);
    u.truncate(n);
    trim(&mut u);
    let r = shr_mag(&u, s);
    (q, r)
}

impl BigInt {
    pub fn zero() -> BigInt {
        BigInt { neg: false, mag: vec![] }
    }
    pub fn from_i64(v: i64) -> BigInt {
        let neg = v < 0;
        let mut m = v.unsigned_abs();
        let mut mag = vec![];
        while m > 0 {
            mag.push(m as u32);
            m >>= 32;
        }
        BigInt { neg, mag }
    }
    pub fn from_u64(mut m: u64) -> BigInt {
        let mut mag = vec![];
        while m > 0 {
            mag.push(m as u32);
            m >>= 32;
        }
        BigInt { neg: false, mag }
    }
    pub fn is_zero(&self) -> bool {
        self.mag.is_empty()
    }
    pub fn sign(&self) -> i32 {
        if self.mag.is_empty() {
            0
        } else if self.neg {
            -1
        } else {
            1
        }
    }
    fn norm(mut self) -> BigInt {
        trim(&mut self.mag);
        if self.mag.is_empty() {
            self.neg = false;
        }
        self
    }
    pub fn neg(&self) -> BigInt {
        BigInt { neg: !self.neg && !self.mag.is_empty(), mag: self.mag.clone() }
    }
    pub fn abs(&self) -> BigInt {
        BigInt { neg: false, mag: self.mag.clone() }
    }
    pub fn bits(&self) -> usize {
        if self.mag.is_empty() {
            0
        } else {
            self.mag.len() * 32 - self.mag[self.mag.len() - 1].leading_zeros() as usize
        }
    }
    pub fn add(&self, o: &BigInt) -> BigInt {
        if self.neg == o.neg {
            return BigInt { neg: self.neg, mag: add_mag(&self.mag, &o.mag) }.norm();
        }
        match cmp_mag(&self.mag, &o.mag) {
            Ordering::Equal => BigInt::zero(),
            Ordering::Greater => BigInt { neg: self.neg, mag: sub_mag(&self.mag, &o.mag) }.norm(),
            Ordering::Less => BigInt { neg: o.neg, mag: sub_mag(&o.mag, &self.mag) }.norm(),
        }
    }
    pub fn sub(&self, o: &BigInt) -> BigInt {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &BigInt) -> BigInt {
        BigInt { neg: self.neg != o.neg, mag: mul_mag(&self.mag, &o.mag) }.norm()
    }
    // truncating division
    pub fn divrem(&self, o: &BigInt) -> (BigInt, BigInt) {
        let (q, r) = divrem_mag(&self.mag, &o.mag);
        (
            BigInt { neg: self.neg != o.neg, mag: q }.norm(),
            BigInt { neg: self.neg, mag: r }.norm(),
        )
    }
    pub fn shl(&self, n: usize) -> BigInt {
        BigInt { neg: self.neg, mag: shl_mag(&self.mag, n) }.norm()
    }
    pub fn cmp(&self, o: &BigInt) -> Ordering {
        match (self.sign(), o.sign()) {
            (a, b) if a != b => a.cmp(&b),
            (0, _) => Ordering::Equal,
            (1, _) => cmp_mag(&self.mag, &o.mag),
            _ => cmp_mag(&o.mag, &self.mag),
        }
    }
    pub fn pow10(n: usize) -> BigInt {
        let mut r = BigInt::from_i64(1);
        let ten = BigInt::from_i64(10);
        for _ in 0..n {
            r = r.mul(&ten);
        }
        r
    }
    pub fn gcd(&self, o: &BigInt) -> BigInt {
        let mut a = self.abs();
        let mut b = o.abs();
        while !b.is_zero() {
            let (_, r) = a.divrem(&b);
            a = b;
            b = r;
        }
        a
    }
    pub fn parse(s: &str) -> Option<BigInt> {
        let (neg, digits) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s.strip_prefix('+').unwrap_or(s)),
        };
        if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let mut mag: Vec<u32> = vec![];
        for c in digits.bytes() {
            // mag = mag*10 + d
            let mut carry = (c - b'0') as u64;
            for w in mag.iter_mut() {
                let t = *w as u64 * 10 + carry;
                *w = t as u32;
                carry = t >> 32;
            }
            if carry > 0 {
                mag.push(carry as u32);
            }
        }
        Some(BigInt { neg, mag }.norm())
    }
    pub fn to_string(&self) -> String {
        if self.mag.is_empty() {
            return "0".into();
        }
        let mut parts: Vec<u32> = vec![];
        let mut cur = self.mag.clone();
        while !cur.is_empty() {
            let (q, r) = divrem_small(&cur, 1_000_000_000);
            parts.push(r);
            cur = q;
        }
        let mut s = String::new();
        if self.neg {
            s.push('-');
        }
        s.push_str(&format!("{}", parts[parts.len() - 1]));
        for p in parts.iter().rev().skip(1) {
            s.push_str(&format!("{:09}", p));
        }
        s
    }
    pub fn to_f64(&self) -> f64 {
        let mut r = 0f64;
        for &w in self.mag.iter().rev() {
            r = r * 4294967296.0 + w as f64;
        }
        if self.neg {
            -r
        } else {
            r
        }
    }
    pub fn to_i64(&self) -> Option<i64> {
        if self.mag.len() > 2 {
            return None;
        }
        let mut v: u64 = 0;
        for (i, &w) in self.mag.iter().enumerate() {
            v |= (w as u64) << (32 * i);
        }
        if self.neg {
            if v > (1u64 << 63) {
                None
            } else {
                Some((v as i64).wrapping_neg())
            }
        } else if v > i64::MAX as u64 {
            None
        } else {
            Some(v as i64)
        }
    }
    pub fn is_odd(&self) -> bool {
        !self.mag.is_empty() && self.mag[0] & 1 == 1
    }
    pub fn shr_mag(&self, n: usize) -> BigInt {
        BigInt { neg: false, mag: shr_mag(&self.mag, n) }
    }
}

/// Emulates mpfr_asprintf("%.*RNf") of the correctly rounded (to P bits)
/// quotient n/d, where P = bits(n)+bits(d)+2*extend*64.  Returns digits
/// string with `prec` fractional digits (sign included for negatives).
pub fn format_ratio(n: &BigInt, d: &BigInt, prec: usize, extend_bits: usize) -> String {
    let neg = n.neg && !n.is_zero();
    let nb = n.bits().max(1);
    let db = d.bits().max(1);
    let np = (nb + extend_bits).max(2);
    let dp = (db + extend_bits).max(2);
    let p = np + dp;
    let na = n.abs();
    let mut result_int: BigInt;
    if na.is_zero() {
        result_int = BigInt::zero();
    } else {
        // x = RN_p(na/d) = m * 2^-s with m having exactly p bits
        // choose s so that floor(na*2^s/d) has >= p+2 bits
        let s: i64 = p as i64 + 2 - (nb as i64 - db as i64) + 1;
        let s = if s < 0 { 0 } else { s as usize };
        let num = na.shl(s);
        let (q, r) = num.divrem(d);
        let qb = q.bits();
        // reduce q to p bits with nearest rounding considering remainder
        let extra = qb as i64 - p as i64;
        // value = (q + r/d) * 2^-s
        let (m, shift_s): (BigInt, i64);
        if extra > 0 {
            let ex = extra as usize;
            let low_mask_bits = ex;
            // low part of q
            let qhi = q.shr_mag(ex);
            let qlo = q.sub(&qhi.shl(ex));
            let half = BigInt::from_i64(1).shl(low_mask_bits - 1);
            let c = qlo.cmp(&half);
            let round_up = match c {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => {
                    if !r.is_zero() {
                        true
                    } else {
                        qhi.is_odd()
                    }
                }
            };
            let mut mm = qhi;
            if round_up {
                mm = mm.add(&BigInt::from_i64(1));
            }
            m = mm;
            shift_s = s as i64 - extra;
        } else {
            m = q;
            shift_s = s as i64;
        }
        // value = m * 2^-shift_s ; round to prec decimals
        let scaled = m.mul(&BigInt::pow10(prec));
        if shift_s >= 0 {
            let sh = shift_s as usize;
            let qi = scaled.shr_mag(sh);
            let rem = scaled.sub(&qi.shl(sh));
            let half = if sh == 0 { BigInt::zero() } else { BigInt::from_i64(1).shl(sh - 1) };
            let c = if sh == 0 { Ordering::Less } else { rem.cmp(&half) };
            let up = match c {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => qi.is_odd(),
            };
            result_int = if up { qi.add(&BigInt::from_i64(1)) } else { qi };
        } else {
            result_int = scaled.shl((-shift_s) as usize);
        }
    }
    let digits = result_int.to_string();
    let mut out = String::new();
    if neg && !result_int.is_zero() {
        out.push('-');
    } else if neg {
        // mpfr prints "-0.00" for negative values rounding to zero
        out.push('-');
    }
    if prec == 0 {
        out.push_str(&digits);
    } else {
        let digits = if digits.len() <= prec { format!("{}{}", "0".repeat(prec + 1 - digits.len()), digits) } else { digits };
        let (ip, fp) = digits.split_at(digits.len() - prec);
        out.push_str(ip);
        out.push('.');
        out.push_str(fp);
    }
    result_int = BigInt::zero();
    let _ = result_int;
    out
}
