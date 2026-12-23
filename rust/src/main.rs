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

use std::io::{Read, Write};

const VERSION_TEXT: &str = "Abacus 1.0.0-20260930 (Release), the command-line accounting tool\nwithout support for gpg encrypted journals and without Python support\n\nInternal snapshot for evaluation only.\n";

fn die(msg: &str) -> ! {
    let _ = std::io::stdout().flush();
    let mut e = std::io::stderr();
    if msg.starts_with("While ") || msg.starts_with("Error:") {
        let _ = e.write_all(msg.as_bytes());
    } else {
        let _ = e.write_all(format!("Error: {}", msg).as_bytes());
    }
    if !msg.ends_with('\n') {
        let _ = e.write_all(b"\n");
    }
    std::process::exit(1);
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut o = opts::Opts::default();
    // environment options ABACUS_*
    let args_only = argv.iter().take_while(|a| *a != "--").any(|a| a == "--args-only");
    let rest = match opts::process_args(&argv, &mut o) {
        Ok(r) => r,
        Err(m) => die(&m),
    };
    let _ = args_only;
    // --now
    if let Some(v) = o.get("now").cloned() {
        match times::parse_period(&v) {
            Ok(iv) => match iv.begin() {
                Some(d) => {
                    times::EPOCH.with(|e| *e.borrow_mut() = Some(times::DateTime { date: d, secs: 0 }));
                }
                None => die(&format!("While parsing option '--now'\nError: Could not determine beginning of period '{}'", v)),
            },
            Err(m) => die(&m),
        }
    }
    if o.has("version") {
        print!("{}", VERSION_TEXT);
        return;
    }
    let cmd = rest.get(0).cloned().unwrap_or_default();
    let qargs: Vec<String> = if rest.is_empty() { vec![] } else { rest[1..].to_vec() };
    if cmd == "eval" || cmd == "expr" || cmd == "e" {
        let text = qargs.join(" ");
        let out = cmds::cmd_eval(&text);
        match out {
            Ok(s) => {
                print!("{}", s);
                return;
            }
            Err(report::Failure::Msg(m)) => die(&m),
        }
    }
    if cmd == "version" {
        print!("{}", VERSION_TEXT);
        return;
    }
    // load journal
    let mut files = o.files.clone();
    if files.is_empty() && !o.has("args_only") {
        if let Ok(f) = std::env::var("ABACUS") {
            files.push(f);
        }
    }
    if files.is_empty() {
        if let Ok(h) = std::env::var("HOME") {
            let p = format!("{}/.abacus", h);
            if std::path::Path::new(&p).exists() {
                files.push(p);
            }
        }
    }
    if files.is_empty() {
        if rest.is_empty() {
            print!("{}", VERSION_TEXT);
        }
        die("No journal file was specified (please use -f)");
    }
    // quote download settings and the price database (session.cc / report.cc), via pool.rs
    {
        let leeway = match o.get("price_exp") {
            Some(v) => match pool::parse_leeway_seconds(v) {
                Ok(n) => Some(n),
                Err(m) => die(&m),
            },
            None => None,
        };
        pool::set_quote_options(o.has("download"), o.get("getquote").cloned(), leeway);
        let db = match o.get("price_db") {
            Some(p) => Some(p.clone()),
            None => std::env::var("HOME").ok().map(|h| format!("{}/.pricedb", h)).filter(|p| std::path::Path::new(p).exists()),
        };
        if let Some(p) = db {
            if let Err(report::Failure::Msg(m)) = pool::load_price_db(&p) {
                die(&m);
            }
        }
    }
    let mut j = journal::Journal::default();
    j.permissive = o.has("permissive");
    j.pedantic = o.has("pedantic");
    j.strict = false;
    for f in &files {
        if f == "-" {
            let mut buf = Vec::new();
            let _ = std::io::stdin().read_to_end(&mut buf);
            let t = String::from_utf8_lossy(&buf).to_string();
            j.parse_file_text(&t, "", 0);
        } else {
            let path = if f.starts_with('/') {
                std::path::PathBuf::from(f)
            } else {
                std::env::current_dir().unwrap_or_default().join(f)
            };
            match std::fs::read(&path) {
                Ok(b) => {
                    let t = String::from_utf8_lossy(&b).to_string();
                    let ps = path.to_string_lossy().to_string();
                    j.parse_file_text(&t, &ps, 0);
                }
                Err(_) => {
                    die(&format!("Cannot read journal file \"{}\"", path.to_string_lossy()));
                }
            }
        }
    }
    if !j.errors.is_empty() {
        let mut e = std::io::stderr();
        for m in &j.errors {
            let _ = e.write_all(m.as_bytes());
        }
        std::process::exit((j.errors.len() % 256) as i32);
    }
    if rest.is_empty() {
        print!("{}", VERSION_TEXT);
        return;
    }
    if let Some(c) = o.get("columns") {
        if c.trim().parse::<i64>().is_err() {
            die("bad lexical cast: source type value could not be interpreted as target");
        }
    }
    if !matches!(cmd::lookup(cmd.as_str()), Some(cmd::Cmd::Pre(_))) {
        pool::prefetch_quotes();
    }
    let ctx = report::Ctx { j: &j, o: &o };
    let mut out = String::new();
    let res = match cmd::lookup(cmd.as_str()) {
        Some(cmd::Cmd::Report(f)) => f(&ctx, &qargs, &mut out),
        Some(cmd::Cmd::Pre(f)) => f(&o, &qargs, &mut out),
        None => Err(report::Failure::Msg(format!("Error: Unrecognized command '{}'\n", cmd))),
    };
    // Output produced before a failure is still written, as in the original.
    let mut so = std::io::stdout();
    let _ = so.write_all(out.as_bytes());
    let _ = so.flush();
    if let Err(report::Failure::Msg(m)) = res {
        die(&m);
    }
}
