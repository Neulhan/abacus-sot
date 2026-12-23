// precommands (precmd.cc, report.cc): args, echo, eval/expr, format, parse, period, query, template.
// They take the options but no journal.
use crate::err::*;
use crate::opts::Opts;

pub fn run_args(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::args")
}

pub fn run_echo(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::echo")
}

/// `eval` / `expr`. (A working version is `crate::cmds::cmd_eval`; fold it in here.)
pub fn run_eval(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    let text = args.join(" ");
    out.push_str(&crate::cmds::cmd_eval(&text)?);
    Ok(())
}

pub fn run_format(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::format")
}

pub fn run_parse(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::parse")
}

pub fn run_period(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::period")
}

pub fn run_query(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::query")
}

pub fn run_template(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    not_yet("cmd::template")
}
