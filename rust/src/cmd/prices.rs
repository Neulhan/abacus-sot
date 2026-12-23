// `prices`, `pricedb`/`pricesdb`, `pricemap` (report.cc + pool.cc/history.cc)
use crate::err::*;
use crate::report::Ctx;

pub fn run_prices(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::prices")
}

pub fn run_pricedb(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::pricedb")
}

pub fn run_pricemap(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::pricemap")
}
