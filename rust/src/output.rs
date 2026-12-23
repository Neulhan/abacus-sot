// output.cc: report sinks that print: format_posts, format_accounts, report_accounts/payees/tags/commodities.
use crate::err::*;
use crate::filters::{Handler, OutBuf};
use crate::report::Ctx;

/// Print each post with `fmt` (`first_fmt` for the first post of each xact, `last_fmt` ...).
/// Registers use this as their sink.
pub fn format_posts<'a>(_ctx: &'a Ctx, _out: OutBuf, _fmt: &str, _first_fmt: Option<&str>, _prepend_width: usize) -> Out<Handler<'a>> {
    not_yet("output::format_posts")
}

/// Print the account tree of a balance report; `total_line` is the `--no-total`-aware footer.
pub fn format_accounts<'a>(_ctx: &'a Ctx, _out: OutBuf, _fmt: &str, _total_fmt: Option<&str>) -> Out<Handler<'a>> {
    not_yet("output::format_accounts")
}

/// `accounts` command sink: one account name per line.
pub fn report_accounts<'a>(_ctx: &'a Ctx, _out: OutBuf) -> Out<Handler<'a>> {
    not_yet("output::report_accounts")
}

/// `payees` command sink.
pub fn report_payees<'a>(_ctx: &'a Ctx, _out: OutBuf) -> Out<Handler<'a>> {
    not_yet("output::report_payees")
}

/// `tags` command sink (`--values` lists values too).
pub fn report_tags<'a>(_ctx: &'a Ctx, _out: OutBuf, _values: bool) -> Out<Handler<'a>> {
    not_yet("output::report_tags")
}

/// `commodities` command sink.
pub fn report_commodities<'a>(_ctx: &'a Ctx, _out: OutBuf) -> Out<Handler<'a>> {
    not_yet("output::report_commodities")
}
