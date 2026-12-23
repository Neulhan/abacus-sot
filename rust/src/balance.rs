// Balance: multi-commodity amount set.
use crate::amount::*;
use crate::times::*;
use crate::width::justify_into;
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub type Res<T> = Result<T, String>;

#[derive(Clone, Debug, Default)]
pub struct Balance {
    pub amounts: Vec<Amount>,
    /// 0 = by commodity, 1 = fifo, 2 = lifo (balance_t::lot_sort_order)
    pub lot_order: u8,
}

pub const LOT_BY_COMMODITY: u8 = 0;
pub const LOT_FIFO: u8 = 1;
pub const LOT_LIFO: u8 = 2;

impl Balance {
    pub fn new() -> Balance {
        Balance { amounts: vec![], lot_order: LOT_BY_COMMODITY }
    }
    fn find(&self, comm: CommId) -> Option<usize> {
        // Commodities are interned, so pointer identity and find_by_name agree: same id.
        self.amounts.iter().position(|a| a.comm == comm)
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
        if self.lot_order == LOT_FIFO || self.lot_order == LOT_LIFO {
            let asc = self.lot_order == LOT_FIFO;
            v.sort_by(|a, b| {
                if lot_less(a, b, asc) {
                    Ordering::Less
                } else if lot_less(b, a, asc) {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            });
        } else {
            v.sort_by(|a, b| commodity_order(a, b));
        }
        v
    }
    pub fn neg(&self) -> Balance {
        Balance { amounts: self.amounts.iter().map(|a| a.neg()).collect(), lot_order: self.lot_order }
    }
    pub fn strip_with(&self, kp: bool, kd: bool, kt: bool) -> Balance {
        let mut b = Balance::new();
        b.lot_order = self.lot_order;
        for a in &self.amounts {
            let _ = b.add_amount(&a.strip_with(kp, kd, kt));
        }
        b
    }
    /// balance_t::operator*=
    pub fn mul_amount(&mut self, amt: &Amount) -> Res<()> {
        if self.is_realzero() {
        } else if amt.is_realzero() {
            self.amounts = vec![amt.clone()];
        } else if amt.comm == 0 {
            for a in self.amounts.iter_mut() {
                *a = a.mul(amt);
            }
        } else if self.amounts.len() == 1 {
            if self.amounts[0].comm == amt.comm {
                self.amounts[0] = self.amounts[0].mul(amt);
            } else {
                return Err("Cannot multiply a balance with annotated commodities by a commoditized amount".into());
            }
        } else {
            return Err("Cannot multiply a multi-commodity balance by a commoditized amount".into());
        }
        Ok(())
    }
    /// balance_t::operator/=
    pub fn div_amount(&mut self, amt: &Amount) -> Res<()> {
        if self.is_realzero() {
        } else if amt.is_realzero() {
            return Err("Divide by zero".into());
        } else if amt.comm == 0 {
            for a in self.amounts.iter_mut() {
                *a = a.div(amt)?;
            }
        } else if self.amounts.len() == 1 {
            if self.amounts[0].comm == amt.comm {
                self.amounts[0] = self.amounts[0].div(amt)?;
            } else {
                return Err("Cannot divide a balance with annotated commodities by a commoditized amount".into());
            }
        } else {
            return Err("Cannot divide a multi-commodity balance by a commoditized amount".into());
        }
        Ok(())
    }
    /// balance_t::value: reprice each amount with `f` (None = no price known, amount kept).
    /// Returns None when no amount could be repriced.
    pub fn value_with(&self, f: &dyn Fn(&Amount) -> Option<Amount>) -> Res<Option<Balance>> {
        let mut t = Balance::new();
        let mut resolved = false;
        for a in &self.amounts {
            match f(a) {
                Some(v) => {
                    t.add_amount(&v)?;
                    resolved = true;
                }
                None => t.add_amount(a)?,
            }
        }
        Ok(if resolved { Some(t) } else { None })
    }
    /// commodity_amount with the original's error for an ambiguous multi-commodity balance.
    pub fn commodity_amount_checked(&self, comm: CommId) -> Res<Option<Amount>> {
        if comm == 0 {
            if self.amounts.len() == 1 {
                return Ok(Some(self.amounts[0].clone()));
            }
            if self.amounts.len() > 1 {
                let t = self.strip_with(false, false, false);
                if t.amounts.len() == 1 {
                    return Ok(Some(t.amounts[0].clone()));
                }
                return Err(format!("Requested amount of a balance with multiple commodities: {}", t.to_string()));
            }
            return Ok(None);
        }
        Ok(self.amounts.iter().find(|a| a.comm == comm).cloned())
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
    /// report_t::display_value for a balance: every amount in its largest time unit.
    pub fn unreduced_display(&self) -> Balance {
        let mut b = Balance::new();
        b.lot_order = self.lot_order;
        for a in &self.amounts {
            let _ = b.add_amount(&a.unreduced());
        }
        b
    }
    pub fn print_fit(&self, out: &mut String, first_width: i32, latter_width: i32, right: bool, fit: bool) {
        if crate::value::display_unreduce() {
            let u = self.unreduced_display();
            crate::value::set_display_unreduce(false);
            u.print_fit(out, first_width, latter_width, right, fit);
            crate::value::set_display_unreduce(true);
            return;
        }
        let mut ef = first_width;
        let mut el = if latter_width < 0 { first_width } else { latter_width };
        if first_width > 0 && right && fit {
            let mut widest = 0;
            for a in self.sorted() {
                if skip_zero(a) {
                    continue;
                }
                let w = crate::width::display_width(&strip_ansi(&a.to_string())) as i32;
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
            if skip_zero(a) {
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

thread_local! {
    static PRINT_EMPTY: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

/// `--empty`: amounts that merely round to zero are still printed (only real zeros are dropped)
pub fn set_print_empty(on: bool) {
    PRINT_EMPTY.with(|c| c.set(on));
}

fn skip_zero(a: &Amount) -> bool {
    if PRINT_EMPTY.with(|c| c.get()) {
        a.is_realzero()
    } else {
        a.is_zero()
    }
}

fn strip_ansi(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == 0x1b && i + 1 < b.len() && b[i + 1] == b'[' {
            i += 2;
            while i < b.len() && !(0x40..=0x7e).contains(&b[i]) {
                i += 1;
            }
            i += 1;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The fifo/lifo comparator of balance_t::sorted_amounts ("less than").
fn lot_less(l: &Amount, r: &Amount, ascending: bool) -> bool {
    let c = comm_base_symbol(l.comm).cmp(&comm_base_symbol(r.comm));
    if c != Ordering::Equal {
        return c == Ordering::Less;
    }
    let (la, ra) = (comm_annotation(l.comm), comm_annotation(r.comm));
    let (la, ra) = match (la, ra) {
        (None, Some(_)) => return true,
        (Some(_), None) | (None, None) => return false,
        (Some(x), Some(y)) => (x, y),
    };
    match (la.date, ra.date) {
        (None, Some(_)) => return ascending,
        (Some(_), None) => return !ascending,
        (Some(x), Some(y)) if x != y => return if ascending { x < y } else { x > y },
        _ => {}
    }
    commodity_order(l, r) == Ordering::Less
}

pub fn fifo_lot_prices(b: &Balance) -> Balance {
    let mut r = b.clone();
    r.lot_order = LOT_FIFO;
    r
}

pub fn lifo_lot_prices(b: &Balance) -> Balance {
    let mut r = b.clone();
    r.lot_order = LOT_LIFO;
    r
}

/// balance.cc average_lot_prices: one weighted-average-priced entry per commodity.
pub fn average_lot_prices(bal: &Balance) -> Res<Balance> {
    let mut by: BTreeMap<String, (Amount, Annotation)> = BTreeMap::new();
    for pair in &bal.amounts {
        let sym = comm_base_symbol(pair.comm);
        let quant = pair.strip_annotations();
        let e = match by.get_mut(&sym) {
            Some(e) => {
                e.0 = e.0.add(&quant)?;
                e
            }
            None => by.entry(sym).or_insert((quant.clone(), Annotation::default())),
        };
        if let Some(ann) = comm_annotation(pair.comm) {
            if let Some(p) = &ann.price {
                let cost = p.mul(&quant);
                e.1.price = Some(Box::new(match &e.1.price {
                    Some(old) => old.add(&cost)?,
                    None => cost,
                }));
            }
            if let Some(d) = ann.date {
                if e.1.date.map_or(true, |x| d < x) {
                    e.1.date = Some(d);
                }
            }
        }
    }
    let mut result = Balance::new();
    for (_, (mut amt, mut ann)) in by {
        if !amt.is_realzero() {
            if let Some(p) = ann.price.take() {
                ann.price = Some(Box::new(p.div(&amt)?));
            }
            let c = find_or_create_annotated(amt.comm, &ann);
            amt.set_comm(c);
            result.add_amount(&amt)?;
        }
    }
    Ok(result)
}
