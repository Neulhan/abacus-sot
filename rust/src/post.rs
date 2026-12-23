// post.cc: posting-level helpers: amounts, costs, virtual-ness, display of a post's fields.
use crate::amount::Amount;
use crate::err::*;
use crate::journal::*;
use crate::report::Ctx;

/// Amount of post `p` as the report sees it (honours --amount-data, -B/-V/-X, --lots).
pub fn report_amount(_ctx: &Ctx, _p: usize) -> Out<Amount> {
    not_yet("post::report_amount")
}

/// Cost of the post (`@`/`@@`), if any.
pub fn cost_of(j: &Journal, p: usize) -> Option<Amount> {
    j.posts[p].cost.clone()
}

/// `true` for real (non-virtual) posts.
pub fn is_real(j: &Journal, p: usize) -> bool {
    j.posts[p].virt == 0
}

/// Account display name of a post with the `(` `)` / `[` `]` virtual markers applied.
pub fn account_with_marks(_ctx: &Ctx, _p: usize) -> String {
    String::new()
}
