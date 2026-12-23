mod amount;
mod bigint;
mod cmds;
mod expr;
mod journal;
mod opts;
mod regex;
mod report;
mod times;
mod value;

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
    let ctx = report::Ctx { j: &j, o: &o };
    let res = match cmd.as_str() {
        "accounts" => report::cmd_accounts(&ctx, &qargs),
        "balance" | "bal" | "b" => cmds::cmd_balance(&ctx, &qargs),
        "register" | "reg" | "r" => cmds::cmd_register(&ctx, &qargs),
        "commodities" => cmds::cmd_commodities(&ctx),
        "payees" => cmds::cmd_payees(&ctx),
        _ => Err(report::Failure::Msg(format!("Error: Unrecognized command '{}'\n", cmd))),
    };
    match res {
        Ok(s) => {
            let mut so = std::io::stdout();
            let _ = so.write_all(s.as_bytes());
            let _ = so.flush();
        }
        Err(report::Failure::Msg(m)) => die(&m),
    }
}
