// filters.cc part 2: changed_value_posts (-V/-X/--gain), subtotal_posts, interval_posts,
// posts_as_equity, by_payee_posts, transfer_details, day_of_week_posts.
use super::Handler;
use crate::err::*;
use crate::report::Ctx;

/// `-V`, `-X COMMODITY`, `-B`, `-G`, `--unrealized`: revalue posts at the date of each post.
pub fn changed_value_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _total_expr: &str, _display_total_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::changed_value_posts")
}

/// `--subtotal`/`-s`: group posts by account.
pub fn subtotal_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _amount_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::subtotal_posts")
}

/// `--period`, `-M`, `-W`, `-Y`, `--daily`...: group posts by interval; `generate_empty` = `--empty`.
pub fn interval_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _period: &str, _exact_periods: bool, _generate_empty: bool) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::interval_posts")
}

/// `equity` command grouping.
pub fn posts_as_equity<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _amount_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::posts_as_equity")
}

/// `--by-payee`.
pub fn by_payee_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _amount_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::by_payee_posts")
}

/// `--pivot`, `--payee-rewrite`-style detail rewriting.
pub fn transfer_details<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _pivot_tag: &str) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::transfer_details")
}

/// `--dow`.
pub fn day_of_week_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _amount_expr: &str) -> Out<Handler<'a>> {
    not_yet("filters::subtotal::day_of_week_posts")
}
