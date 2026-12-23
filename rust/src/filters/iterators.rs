// iterators.cc: orderings of journal posts, xacts and accounts used as report sources.
use crate::err::*;
use crate::report::{Ctx, RP};

/// All posts of the journal in file order (xact order, then posting order), as report posts.
pub fn journal_posts(_ctx: &Ctx) -> Out<Vec<RP>> {
    not_yet("filters::iterators::journal_posts")
}

/// Posts of one transaction.
pub fn xact_posts(_ctx: &Ctx, _xact: usize) -> Out<Vec<RP>> {
    not_yet("filters::iterators::xact_posts")
}

/// Accounts in display order: depth-first, children sorted by name (or by `--sort`).
pub fn sorted_accounts(_ctx: &Ctx, _sort_expr: &str) -> Out<Vec<usize>> {
    not_yet("filters::iterators::sorted_accounts")
}
