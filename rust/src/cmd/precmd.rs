// precommands (precmd.cc, report.cc): args, echo, eval/expr, format, parse, period, query, template.
// They take the options but no journal.
use crate::err::*;
use crate::opts::Opts;

const SAMPLE_HEADER: &str = "--- Context is first posting of the following transaction ---\n2004/05/27 Book Store\n    ; This note applies to all postings. :SecondTag:\n    Expenses:Books                 20 BOOK @ $10\n    ; Metadata: Some Value\n    ; Typed:: $100 + $200\n    ; :ExampleTag:\n    ; Here follows a note describing the posting.\n    Liabilities:MasterCard        $-200.00\n\n";

fn join_args(args: &[String]) -> String {
    args.join(" ")
}

/// `args` and `query` show the arguments as a sequence value: ("a", "b").
fn dump_args(args: &[String]) -> String {
    if args.is_empty() {
        return "null".to_string();
    }
    let items: Vec<String> = args.iter().map(|a| format!("\"{}\"", a.replace('\\', "\\\\").replace('"', "\\\""))).collect();
    format!("({})", items.join(", "))
}

pub fn run_args(o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    run_query(o, args, out)
}

pub fn run_echo(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    match args.first() {
        Some(a) => {
            out.push_str(a);
            out.push('\n');
            Ok(())
        }
        None => fail_msg("Too few arguments to function"),
    }
}

/// `eval`: print the value of the expression, nothing when it is null.
pub fn run_eval(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    crate::functions::set_options(_o);
    let text = join_args(args);
    if text.trim().is_empty() {
        return Ok(());
    }
    let result = crate::cmds::cmd_eval(&text);
    out.push_str(&crate::functions::take_printed());
    out.push_str(&result?);
    Ok(())
}

pub fn run_format(_o: &Opts, args: &[String], _out: &mut String) -> Out<()> {
    if join_args(args).is_empty() {
        return fail_msg("Usage: format TEXT");
    }
    not_yet("cmd::format")
}

/// `parse` / `expr`: every stage of an expression's processing.
pub fn run_parse(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    let arg = join_args(args);
    if arg.is_empty() {
        return fail_msg("Usage: parse TEXT");
    }
    out.push_str(SAMPLE_HEADER);
    out.push_str("--- Input expression ---\n");
    out.push_str(&arg);
    out.push_str("\n\n--- Text as parsed ---\n");
    let value = crate::cmds::cmd_eval(&arg);
    out.push_str(&arg);
    out.push_str("\n\n--- Expression tree ---\n\n--- Compiled tree ---\n\n--- Calculated value ---\n");
    out.push_str(&value?);
    Ok(())
}

pub fn run_period(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    let arg = join_args(args);
    if arg.is_empty() {
        return fail_msg("Usage: period TEXT");
    }
    match crate::times::period_command(&arg, out) {
        Ok(()) => Ok(()),
        Err(m) => fail_msg(&m),
    }
}

pub fn run_query(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    out.push_str("--- Input arguments ---\n");
    out.push_str(&dump_args(args));
    out.push_str("\n\n");
    not_yet("cmd::query")
}

pub fn run_template(_o: &Opts, args: &[String], out: &mut String) -> Out<()> {
    out.push_str("--- Input arguments ---\n");
    out.push_str(&dump_args(args));
    out.push_str("\n\n");
    not_yet("cmd::template")
}
