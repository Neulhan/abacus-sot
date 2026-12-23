// timelog.cc: `i`/`o`/`h`/`b`/`D` timelog lines become xacts.
use crate::err::*;
use crate::journal::*;

/// Handle one timelog line (`i 2012/01/01 09:00:00 Account  payee` etc.). `line` has its leading letter.
pub fn handle_timelog_line(_j: &mut Journal, _line: &str) -> Out<()> {
    not_yet("timelog::handle_timelog_line")
}

/// End of input: close any entry still checked in.
pub fn finish_timelog(_j: &mut Journal) -> Out<()> {
    Ok(())
}
