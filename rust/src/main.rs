// Module list is FIXED (every file below exists from the start). Only the cli-core task edits main.rs.
mod account;
mod amount;
mod balance;
mod bigint;
mod check;
mod cmd;
mod cmds;
mod commodity;
mod compare;
mod directives;
mod err;
mod expr;
mod filters;
mod format;
mod functions;
mod item;
mod journal;
mod opts;
mod output;
mod pool;
mod post;
mod query;
mod regex;
mod report;
mod scope;
mod timelog;
mod times;
mod value;
mod width;
mod xact;

use cmd::session::{write_err, write_out, Shell};
use opts::Stop;

/// Show what a stopped run says; returns the exit code.
fn finish(e: Stop) -> i32 {
    match e {
        Stop::Fail(m) => {
            write_err(&m);
            1
        }
        Stop::Exit { out, err, code } => {
            write_out(&out);
            write_err(&err);
            code
        }
    }
}

/// handle_debug_options: the few options that must be known before anything else is set up.
fn early_scan(argv: &[String]) -> (bool, Option<String>) {
    let mut args_only = false;
    let mut init_file = None;
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        if a.starts_with('-') {
            if a == "--args-only" {
                args_only = true;
            } else if i + 1 < argv.len() && a == "--init-file" {
                init_file = Some(argv[i + 1].clone());
                i += 1;
            }
        }
        i += 1;
    }
    (args_only, init_file)
}

fn real_main(argv: Vec<String>) -> i32 {
    directives::init_time_conversions();
    let (args_only, init_file) = early_scan(&argv);
    let mut sh = Shell::new(args_only);
    if let Err(e) = sh.startup(init_file) {
        return finish(e);
    }
    let rest = match sh.parse_cmdline(&argv) {
        Ok(r) => r,
        Err(e) => return finish(e),
    };
    let base = sh.stack[0].clone();
    if let Some(script) = base.get("script").cloned() {
        return sh.run_script_file(&script, &base);
    }
    if !rest.is_empty() {
        return match sh.execute(rest, false) {
            Ok(()) => 0,
            Err(e) => finish(e),
        };
    }
    sh.run_repl(&base)
}

fn main() {
    let argv: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().to_string()).collect();
    let code = real_main(argv);
    std::process::exit(code)
}
