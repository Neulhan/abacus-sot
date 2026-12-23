// `tags` (report_tags in output.cc)
use crate::err::*;
use crate::report::Ctx;

pub fn run(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::tags")
}
