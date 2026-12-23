// Command table. This file is FIXED: no task edits it. A task replaces the body of its
// command's `run` function (in its own file) and never touches this table.
pub mod balance;
pub mod convert;
pub mod csv;
pub mod draft;
pub mod emacs;
pub mod equity;
pub mod generate;
pub mod precmd;
pub mod prices;
pub mod print;
pub mod select;
pub mod session;
pub mod stats;
pub mod tags;
pub mod xml;

use crate::err::*;
use crate::opts::Opts;
use crate::report::Ctx;

/// Command that needs the loaded journal.
pub type ReportFn = fn(&Ctx, &[String], &mut String) -> Out<()>;
/// Command that runs without a journal (precommand).
pub type PreFn = fn(&Opts, &[String], &mut String) -> Out<()>;

pub enum Cmd {
    Report(ReportFn),
    Pre(PreFn),
}

fn wrap(r: Out<String>, out: &mut String) -> Out<()> {
    out.push_str(&r?);
    Ok(())
}

fn accounts(c: &Ctx, a: &[String], o: &mut String) -> Out<()> {
    wrap(crate::report::cmd_accounts(c, a), o)
}
/// Run a report whose amounts go through display_value (time amounts in the largest unit).
fn displayed(c: &Ctx, f: impl FnOnce() -> Out<()>) -> Out<()> {
    let on = !(c.o.has("base") || c.o.has("exchange"));
    crate::value::set_display_unreduce(on);
    let r = f();
    crate::value::set_display_unreduce(false);
    r
}
fn balance(c: &Ctx, a: &[String], o: &mut String) -> Out<()> {
    displayed(c, || wrap(balance::cmd_balance(c, a), o))
}
fn register(c: &Ctx, a: &[String], o: &mut String) -> Out<()> {
    displayed(c, || wrap(crate::cmds::cmd_register(c, a), o))
}
fn budget(c: &Ctx, a: &[String], o: &mut String) -> Out<()> {
    displayed(c, || balance::run_budget(c, a, o))
}
fn cleared(c: &Ctx, a: &[String], o: &mut String) -> Out<()> {
    displayed(c, || balance::run_cleared(c, a, o))
}
fn commodities(c: &Ctx, _a: &[String], o: &mut String) -> Out<()> {
    wrap(crate::cmds::cmd_commodities(c), o)
}
fn payees(c: &Ctx, _a: &[String], o: &mut String) -> Out<()> {
    wrap(crate::cmds::cmd_payees(c), o)
}

/// Find a command by the exact word the user typed. Single letters follow the original:
/// `b` balance, `p` print, `r` register.
pub fn lookup(word: &str) -> Option<Cmd> {
    use Cmd::*;
    Some(match word {
        "accounts" => Report(accounts),
        "b" | "bal" | "balance" => Report(balance),
        "budget" => Report(budget),
        "cleared" => Report(cleared),
        "csv" => Report(csv::run),
        "convert" => Report(convert::run),
        "commodities" => Report(commodities),
        "draft" | "entry" => Report(draft::run_draft),
        "xact" => Report(draft::run_xact),
        "equity" => Report(equity::run),
        "emacs" | "lisp" => Report(emacs::run),
        "p" | "print" => Report(print::run),
        "prices" => Report(prices::run_prices),
        "pricedb" | "pricesdb" => Report(prices::run_pricedb),
        "pricemap" => Report(prices::run_pricemap),
        "payees" => Report(payees),
        "r" | "reg" | "register" => Report(register),
        "stats" | "stat" => Report(stats::run),
        "select" => Report(select::run),
        "tags" => Report(tags::run),
        "xml" => Report(xml::run),
        // precommands
        "args" => Pre(precmd::run_args),
        "echo" => Pre(precmd::run_echo),
        "eval" | "expr" => Pre(precmd::run_eval),
        "format" => Pre(precmd::run_format),
        "generate" => Pre(generate::run),
        "parse" => Pre(precmd::run_parse),
        "period" => Pre(precmd::run_period),
        "query" => Pre(precmd::run_query),
        "script" => Pre(session::run_script),
        "source" => Pre(session::run_source),
        "template" => Pre(precmd::run_template),
        "reload" => Pre(session::run_reload),
        _ => return None,
    })
}
