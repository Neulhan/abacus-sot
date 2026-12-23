// Balance: multi-commodity amount set.
use crate::amount::*;
use crate::times::*;
use crate::width::justify_into;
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
