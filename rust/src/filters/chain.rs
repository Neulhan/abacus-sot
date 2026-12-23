// chain.cc: build the handler chain a report needs from its options.
use super::Handler;
use crate::err::*;
use crate::report::Ctx;

/// Handlers that run first (--limit, --anon, --related ...). Wraps `base`.
pub fn chain_pre_post_handlers<'a>(_ctx: &'a Ctx, _base: Handler<'a>) -> Out<Handler<'a>> {
    not_yet("filters::chain::chain_pre_post_handlers")
}

/// Full chain for a posts-based report (print, register, balance, ...): sort, collapse,
/// subtotal, interval, revalue, truncate, ... in the original order. `report_handler` is the sink.
pub fn chain_post_handlers<'a>(_ctx: &'a Ctx, _base: Handler<'a>, _only_preliminaries: bool) -> Out<Handler<'a>> {
    not_yet("filters::chain::chain_post_handlers")
}
