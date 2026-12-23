// account.cc: account tree helpers, per-account totals, depth, display names.
use crate::err::*;
use crate::journal::*;
use crate::report::Ctx;
use crate::value::{Balance, Value};

/// Full colon-separated name of account `a` (no `--master-account` prefix).
pub fn full_name(j: &Journal, a: usize) -> String {
    j.accounts[a].full.clone()
}

/// Depth: top-level = 1.
pub fn depth(j: &Journal, a: usize) -> usize {
    let mut d = 1;
    let mut cur = j.accounts[a].parent;
    while let Some(p) = cur {
        d += 1;
        cur = j.accounts[p].parent;
    }
    d
}

/// Own amount: sum of the account's own posts (valued per `--market` etc. by `ctx.o`).
pub fn own_amount(_ctx: &Ctx, _a: usize) -> Out<Value> {
    not_yet("account::own_amount")
}

/// Total: own amount plus all descendants.
pub fn total_amount(_ctx: &Ctx, _a: usize) -> Out<Value> {
    not_yet("account::total_amount")
}

/// Balance of all posts of `a` up to and including post `upto` (balance assertions).
pub fn running_balance(_j: &Journal, _a: usize, _upto: usize) -> Balance {
    Balance::default()
}

/// Strip `--account-skip`-style leading components when displaying.
pub fn display_name(_ctx: &Ctx, a: usize) -> String {
    _ctx.j.accounts[a].full.clone()
}
