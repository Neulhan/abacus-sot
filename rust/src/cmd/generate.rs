// `generate` (generate.cc): random journal for testing. Precommand: needs no journal.
use crate::err::*;
use crate::opts::Opts;

pub fn run(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::generate")
}
