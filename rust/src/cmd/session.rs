// REPL and session commands (global.cc, main.cc): no command => REPL; `reload`, `source`, `script`.
use crate::err::*;
use crate::opts::Opts;

/// Read-eval-print loop on stdin (`abacus` with a journal and no command).
pub fn run_repl(_o: &Opts, _out: &mut String) -> Out<()> {
    not_yet("cmd::repl")
}

pub fn run_reload(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::reload")
}

/// `source FILE`: run each line of FILE as a command line.
pub fn run_source(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::source")
}

/// `script FILE` / `--script`.
pub fn run_script(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::script")
}
