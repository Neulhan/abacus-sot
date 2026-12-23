// `draft`, `entry`, `xact` (draft.cc): build a new transaction from words.
use crate::err::*;
use crate::report::Ctx;

pub fn run_draft(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::draft")
}

pub fn run_xact(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::xact")
}
