// `xml` (ptree.cc): XML output of the journal.
use crate::err::*;
use crate::report::Ctx;

pub fn run(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::xml")
}
