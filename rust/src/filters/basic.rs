// filters.cc part 1: post_splitter, ignore/collect/pass_down, truncate_xacts, sort_posts, sort_xacts,
// filter_posts, anonymize_posts, calc_posts, collapse_posts, related_posts, display_filter_posts.
use super::Handler;
use crate::err::*;
use crate::report::Ctx;

/// `--head`/`--tail`: keep the first `head` / last `tail` xacts (0 = no limit on that side).
pub fn truncate_xacts<'a>(_next: Handler<'a>, _head: i32, _tail: i32) -> Out<Handler<'a>> {
    not_yet("filters::basic::truncate_xacts")
}

/// `--sort`: sort posts by the comma-separated sort expression (`-` prefix = descending).
pub fn sort_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _sort_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::basic::sort_posts")
}

/// `--sort-xacts`/`--sort-all`: sort whole transactions.
pub fn sort_xacts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _sort_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::basic::sort_xacts")
}

/// `--limit`/`-l`, `--only`: pass only posts for which `predicate` (value expression) is true.
pub fn filter_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _predicate: &str) -> Out<Handler<'a>> {
    not_yet("filters::basic::filter_posts")
}

/// `--anon`.
pub fn anonymize_posts<'a>(_next: Handler<'a>) -> Out<Handler<'a>> {
    not_yet("filters::basic::anonymize_posts")
}

/// Compute running `total` (and `amount`) per post: `--amount-expr` / `--total-expr`.
pub fn calc_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _amount_expr: &str, _calc_running_total: bool) -> Out<Handler<'a>> {
    not_yet("filters::basic::calc_posts")
}

/// `--collapse`.
pub fn collapse_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _collapse_if_zero: bool, _only_predicate: &str) -> Out<Handler<'a>> {
    not_yet("filters::basic::collapse_posts")
}

/// `--related` (`also_matching` = `--related-all`).
pub fn related_posts<'a>(_next: Handler<'a>, _also_matching: bool) -> Out<Handler<'a>> {
    not_yet("filters::basic::related_posts")
}

/// `--display`/`-d`.
pub fn display_filter_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _display_predicate: &str, _show_rounding: bool) -> Out<Handler<'a>> {
    not_yet("filters::basic::display_filter_posts")
}
