// `csv` (report.cc csv_format): posts as CSV.
use crate::err::*;
use crate::report::Ctx;

pub fn run(_ctx: &Ctx, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::csv")
}
