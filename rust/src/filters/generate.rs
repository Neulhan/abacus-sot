// filters.cc part 3: generate_posts, budget_posts, forecast_posts, inject_posts, rewrite_posts,
// pass_down_accounts.
use super::Handler;
use crate::err::*;
use crate::report::Ctx;

/// `--budget`: add generated budget posts from the journal's periodic (`~`) transactions.
pub fn budget_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _flags: u32) -> Out<Handler<'a>> {
    not_yet("filters::generate::budget_posts")
}

/// `--forecast`/`--forecast-while`: generate future posts from periodic transactions.
pub fn forecast_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _forecast_while: &str, _years: i32) -> Out<Handler<'a>> {
    not_yet("filters::generate::forecast_posts")
}

/// Append posts that carry `tag` values from automated transactions.
pub fn inject_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>, _tag_list: &str) -> Out<Handler<'a>> {
    not_yet("filters::generate::inject_posts")
}

/// Apply automated transactions (`=`) to each xact as it passes.
pub fn rewrite_posts<'a>(_ctx: &'a Ctx, _next: Handler<'a>) -> Out<Handler<'a>> {
    not_yet("filters::generate::rewrite_posts")
}
