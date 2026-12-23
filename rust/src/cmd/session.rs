// Session and REPL (global.cc, session.cc, main.cc): no command => REPL; `reload`, `source`, `script`.
// `Shell` is the whole lifetime of one invocation: options in force, the loaded journal, the report stack.
use crate::err::*;
use crate::journal::Journal;
use crate::opts::{self, Opts, Stop, VERSION_TEXT};
use crate::report::Ctx;
use std::io::{Read, Write};

pub fn write_out(s: &str) {
    let mut so = std::io::stdout();
    let _ = so.write_all(s.as_bytes());
    let _ = so.flush();
}

pub fn write_err(s: &str) {
    let mut e = std::io::stderr();
    let _ = e.write_all(s.as_bytes());
    let _ = e.flush();
}

fn fail_stop(f: Failure) -> Stop {
    match f {
        Failure::Msg(m) => Stop::Fail(m),
    }
}

fn skip_ws(s: &str) -> &str {
    s.trim_start_matches(|c: char| c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\x0b' || c == '\x0c')
}

/// utils.cc split_arguments: whitespace splits, quotes group, backslash escapes.
pub fn split_arguments(line: &str) -> Result<Vec<String>, Stop> {
    let mut args = vec![];
    let mut cur = String::new();
    let mut in_cur = false;
    let mut quote = '\0';
    let mut it = line.chars();
    while let Some(c) = it.next() {
        if quote == '\0' && c.is_ascii_whitespace() {
            if in_cur {
                args.push(std::mem::take(&mut cur));
                in_cur = false;
            }
        } else if quote != '\'' && c == '\\' {
            match it.next() {
                None => return Err(Stop::Fail("Error: Invalid use of backslash\n".to_string())),
                Some(n) => {
                    cur.push(n);
                    in_cur = true;
                }
            }
        } else if quote != '"' && c == '\'' {
            quote = if quote == '\'' { '\0' } else { '\'' };
        } else if quote != '\'' && c == '"' {
            quote = if quote == '"' { '\0' } else { '"' };
        } else {
            cur.push(c);
            in_cur = true;
        }
    }
    if quote != '\0' {
        return Err(Stop::Fail(format!("Error: Unterminated string, expected '{}'\n", quote)));
    }
    if in_cur {
        args.push(cur);
    }
    Ok(args)
}

fn abs_path(p: &str) -> String {
    if p.starts_with('/') {
        p.to_string()
    } else {
        std::env::current_dir().unwrap_or_default().join(p).to_string_lossy().to_string()
    }
}

fn exists(p: &str) -> bool {
    !p.is_empty() && std::path::Path::new(p).exists()
}

/// `--price-exp` text to seconds (report.cc parse_leeway_seconds); only the checks matter here.
fn check_price_exp(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Missing argument for --price-exp".to_string());
    }
    let mut s = s.to_string();
    let mut mult: i128 = 3600;
    let last = s.chars().last().unwrap_or('0');
    if !last.is_ascii_digit() {
        mult = match last.to_ascii_lowercase() {
            's' => 1,
            'm' => 60,
            'h' => 3600,
            'd' => 86400,
            'w' => 604800,
            _ => return Err(format!("Invalid unit '{}' for --price-exp; expected s, m, h, d, or w", last)),
        };
        s.pop();
        s = s.trim_end().to_string();
    }
    let v: i128 = match s.parse::<i64>() {
        Ok(v) => v as i128,
        Err(_) => return Err(format!("Invalid value for --price-exp: {}", raw)),
    };
    if v < 0 {
        return Err(format!("--price-exp value must be non-negative: {}", raw));
    }
    if v > (i64::MAX as i128) / mult {
        return Err(format!("--price-exp value too large: {}", raw));
    }
    Ok(())
}

/// The parts of report_t::normalize_options that can fail before the command runs.
fn normalize_checks(o: &Opts) -> Result<(), Stop> {
    if let Some(v) = o.get("price_exp") {
        check_price_exp(v).map_err(|m| Stop::Fail(format!("Error: {}\n", m)))?;
    }
    if let Some(v) = o.get("decimal_places") {
        if v.trim().parse::<i32>().is_err() {
            return Err(Stop::Fail("Error: bad lexical cast: source type value could not be interpreted as target\n".to_string()));
        }
    }
    // report_t::normalize_options: date formats, start of week, period shift (times.rs)
    if let Some(v) = o.get("date_format") {
        crate::times::set_date_format(v);
    }
    if let Some(v) = o.get("datetime_format") {
        crate::times::set_datetime_format(v);
    }
    if let Some(v) = o.get("start_of_week") {
        crate::times::set_start_of_week(v);
    }
    if let Some(v) = o.get("period_shift") {
        crate::times::set_period_shift(v).map_err(|m| Stop::Fail(format!("Error: {}\n", m)))?;
    }
    Ok(())
}

const GLOBAL_ORDER: &[&str] = &["args_only", "debug", "init_file", "script", "trace", "verbose", "verify", "verify_memory"];
const SESSION_ORDER: &[&str] = &[
    "account_value_expr", "check_in_file_order", "check_payees", "commodity_value_expr", "day_break", "time_round", "download",
    "decimal_comma", "time_colon", "file", "hashes", "input_date_format", "explicit", "master_account", "pedantic",
    "pedantic_commodity", "permissive", "price_db", "price_exp", "recursive_aliases", "no_aliases", "strict", "strict_commodity",
    "value_expr", "lot_matching",
];
const REPORT_ORDER: &[&str] = &[
    "abbrev_len", "account", "account_rewrite", "actual", "add_budget", "align_intervals", "amount", "amount_data", "anon", "append_format",
    "auto_match", "aux_date", "average", "balance_format", "base", "basis", "begin", "both_directions", "budget", "budget_format",
    "by_payee", "cleared", "cleared_format", "color", "collapse", "collapse_if", "collapse_if_zero", "columns", "csv_format",
    "csv_separator", "current", "daily", "date", "date_format", "datetime_format", "dc", "decimal_places", "depth", "deviation",
    "display", "display_account", "display_amount", "display_total", "dow", "empty", "end", "equity", "exact", "exchange", "flat",
    "force_color", "force_pager", "forecast_while", "forecast_years", "format", "gain", "gain_since", "generated", "group_by",
    "group_by_cumulative", "group_title_format", "head", "immediate", "inject", "invert", "latest", "limit", "lisp_date_format",
    "lot_dates", "lot_prices", "average_lot_prices", "lots_fifo", "lots_lifo", "lot_notes", "lots", "lots_actual", "market", "meta",
    "monthly", "no_group_by", "no_pager", "no_rounding", "no_titles", "no_total", "now", "only", "output", "pager", "payee",
    "payee_rewrite", "pending", "percent", "period", "period_shift", "pivot", "pivot_only", "plot_amount_format", "plot_total_format",
    "prepend_format", "prepend_width", "price", "prices_format", "pricedb_format", "primary_date", "quantity", "quarterly", "raw",
    "real", "register_format", "related", "related_all", "revalued", "revalued_only", "revalued_total", "rich_data", "round", "seed",
    "sort", "sort_all", "sort_xacts", "start_of_week", "subtotal", "tail", "time_report", "total", "total_data", "truncate",
    "unbudgeted", "uncleared", "unrealized", "unrealized_gains", "unrealized_losses", "unround", "weekly", "wide", "yearly",
    "meta_width", "date_width", "payee_width", "account_width", "amount_width", "total_width", "values",
];

/// Names of options that take an argument, for the `--options` listing.
fn takes_arg(n: &str) -> bool {
    matches!(
        n,
        "debug" | "init_file" | "script" | "trace" | "account_value_expr" | "commodity_value_expr" | "time_round" | "file" | "hashes"
            | "input_date_format" | "master_account" | "price_db" | "price_exp" | "value_expr" | "lot_matching" | "abbrev_len" | "account"
            | "account_rewrite" | "amount" | "append_format" | "balance_format" | "begin" | "bold_if" | "budget_format" | "columns"
            | "csv_format" | "csv_separator" | "date" | "date_format" | "datetime_format" | "decimal_places" | "depth" | "display"
            | "display_account" | "display_amount" | "display_total" | "end" | "exchange" | "forecast_while" | "forecast_years"
            | "format" | "gain_since" | "group_by" | "group_title_format" | "head" | "inject" | "limit" | "lisp_date_format" | "meta"
            | "now" | "only" | "output" | "pager" | "payee" | "payee_rewrite" | "period" | "period_shift" | "pivot" | "pivot_only"
            | "plot_amount_format" | "plot_total_format" | "prepend_format" | "prepend_width" | "prices_format" | "pricedb_format"
            | "register_format" | "revalued_total" | "seed" | "sort" | "sort_all" | "start_of_week" | "tail" | "total" | "truncate"
            | "unrealized_gains" | "unrealized_losses" | "meta_width" | "date_width" | "payee_width" | "account_width"
            | "amount_width" | "total_width" | "cleared_format" | "collapse_if" | "group_by_cumulative_" | "register_format_"
    )
}

fn report_options_text(o: &Opts, verb: &str) -> String {
    let mut sources = o.sources.clone();
    let mut map = o.map.clone();
    if !verb.is_empty() && !verb.starts_with('b') && !verb.starts_with('r') {
        sources.insert("base".to_string(), "?normalize".to_string());
    }
    if matches!(verb, "print" | "xact" | "dump") {
        sources.insert("related_all".to_string(), "?normalize".to_string());
    } else if verb == "equity" {
        sources.insert("equity".to_string(), "?normalize".to_string());
    }
    map.entry("file".to_string()).or_insert_with(String::new);
    let mut out = String::new();
    let line = |out: &mut String, n: &str| {
        if let Some(src) = sources.get(n) {
            let d = format!("--{}", n.replace('_', "-"));
            out.push_str(&format!("{:>24}", d));
            if takes_arg(n) {
                out.push_str(" = ");
                out.push_str(&format!("{:<42}", map.get(n).cloned().unwrap_or_default()));
            } else {
                out.push_str(&" ".repeat(45));
            }
            out.push_str(src);
            out.push('\n');
        }
    };
    let bar = "===============================================================================\n";
    out.push_str(bar);
    out.push_str("[Global scope options]\n");
    for n in GLOBAL_ORDER {
        line(&mut out, n);
    }
    out.push_str("\n[Session scope options]\n");
    for n in SESSION_ORDER {
        line(&mut out, n);
    }
    out.push_str("\n[Report scope options]\n");
    for n in REPORT_ORDER {
        line(&mut out, n);
    }
    out.push_str(bar);
    out
}

const PRECOMMANDS: &[&str] = &["args", "eval", "expr", "format", "generate", "parse", "period", "query", "script", "source", "template", "push", "pop"];

pub fn is_precommand(verb: &str) -> bool {
    PRECOMMANDS.contains(&verb)
}

const POP_ASSERT: &str = "Error: Assertion failed in \"/work/src/global.h\", line 125:void abacus::global_scope_t::pop_report(): !report_stack.empty()\n";

/// History expansion as libedit's history_expand would do for a non-interactive line:
/// returns Err(()) when a `!` event cannot be resolved.
fn history_check(line: &str, history: &[String]) -> Result<(), ()> {
    let b: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut in_single = false;
    while i < b.len() {
        let c = b[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == '\'' {
            in_single = !in_single;
        } else if c == '!' && !in_single {
            let n = b.get(i + 1).copied();
            match n {
                None | Some(' ') | Some('\t') | Some('\n') | Some('=') | Some('(') => {}
                Some('!') => {
                    if history.is_empty() {
                        return Err(());
                    }
                    i += 1;
                }
                Some('#') => {
                    i += 1;
                }
                Some(_) => {
                    let mut j = i + 1;
                    let mut word = String::new();
                    while j < b.len() && !" \t\n:;&()|<>".contains(b[j]) {
                        word.push(b[j]);
                        j += 1;
                    }
                    let found = if let Some(num) = word.strip_prefix('-').and_then(|w| w.parse::<usize>().ok()) {
                        num >= 1 && num <= history.len()
                    } else if let Ok(num) = word.parse::<usize>() {
                        num >= 1 && num <= history.len()
                    } else if let Some(w) = word.strip_prefix('?') {
                        let w = w.trim_end_matches('?');
                        history.iter().any(|h| h.contains(w))
                    } else {
                        history.iter().any(|h| h.starts_with(&word))
                    };
                    if !found {
                        return Err(());
                    }
                    i = j - 1;
                }
            }
        }
        i += 1;
    }
    if line.starts_with('^') {
        return Err(());
    }
    Ok(())
}

pub struct Shell {
    pub args_only: bool,
    /// report stack kept between REPL lines; element 0 is the default report
    pub stack: Vec<Opts>,
    pub files: Vec<String>,
    pub flush_files: bool,
    pub journal: Option<Journal>,
    /// (absolute path, text with the option lines blanked) of the init file
    init: Option<(String, String)>,
}

impl Shell {
    pub fn new(args_only: bool) -> Shell {
        Shell { args_only, stack: vec![Opts::default()], files: vec![], flush_files: true, journal: None, init: None }
    }

    pub fn base(&mut self) -> &mut Opts {
        &mut self.stack[0]
    }

    /// The options a command line starts from (copy of the top report).
    fn line_opts(&self) -> Opts {
        let mut o = self.stack.last().cloned().unwrap_or_default();
        o.files = self.files.clone();
        o.flush_files = self.flush_files;
        o
    }

    /// Keep the session-level parts of a finished line's options.
    fn commit_session(&mut self, o: &Opts) {
        self.files = o.files.clone();
        self.flush_files = o.flush_files;
        for n in opts::session_names() {
            if o.has(n) {
                for e in self.stack.iter_mut() {
                    e.map.insert(n.to_string(), o.map.get(n).cloned().unwrap_or_default());
                    if let Some(s) = o.sources.get(n) {
                        e.sources.insert(n.to_string(), s.clone());
                    }
                }
            }
        }
    }

    /// global_scope_t::read_command_arguments: the `--now` pre-scan, then every option on the command line.
    /// Returns the words left over (the command and its arguments).
    pub fn parse_cmdline(&mut self, argv: &[String]) -> Result<Vec<String>, Stop> {
        for (k, a) in argv.iter().enumerate() {
            if !a.starts_with("--") {
                continue;
            }
            let body = &a[2..];
            let value = if body == "now" {
                argv.get(k + 1).cloned()
            } else {
                body.strip_prefix("now=").map(|s| s.to_string())
            };
            if let Some(v) = value {
                match crate::times::parse_period(&v) {
                    Ok(iv) => {
                        if let Some(d) = iv.begin() {
                            crate::times::EPOCH.with(|e| *e.borrow_mut() = Some(crate::times::DateTime { date: d, secs: 0 }));
                        }
                    }
                    Err(m) => return Err(Stop::Fail(format!("Error: {}\n", m))),
                }
                break;
            }
        }
        self.flush_files = true;
        let mut o = self.line_opts();
        let r = opts::process_args(argv, &mut o, true);
        self.commit_session(&o);
        let mut base = o;
        base.files = self.files.clone();
        base.flush_files = self.flush_files;
        self.stack[0] = base;
        r
    }

    // ---- startup: environment and init file ----

    /// global_scope_t constructor: ABACUS_* variables, then the init file. Errors are the text after
    /// "Exception during initialization: " or, for init-file parse errors, complete stderr text.
    pub fn startup(&mut self, early_init: Option<String>) -> Result<(), Stop> {
        if let Some(i) = early_init {
            self.stack[0].set("init_file", &i);
        }
        if self.args_only {
            return Ok(());
        }
        let envs: Vec<(String, String)> = std::env::vars().collect();
        let has = |k: &str| envs.iter().any(|(n, _)| n == k);
        let get = |k: &str| envs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        self.stack[0].files = vec![];
        self.stack[0].flush_files = true;
        let init_err = |s: Stop| match s {
            Stop::Fail(m) => Stop::Fail(format!("Exception during initialization: {}\n", m)),
            o => o,
        };
        opts::process_environment(&mut self.stack[0], &envs).map_err(init_err)?;
        if let Some(p) = get("ABACUS") {
            if !has("ABACUS_FILE") {
                opts::set_named(&mut self.stack[0], "file", Some(&p), "environ", false).map_err(init_err)?;
            }
        }
        if let Some(p) = get("ABACUS_INIT") {
            if !has("ABACUS_INIT_FILE") {
                opts::set_named(&mut self.stack[0], "init-file", Some(&p), "environ", true).map_err(init_err)?;
            }
        }
        if let Some(p) = get("PRICE_HIST") {
            if !has("ABACUS_PRICE_DB") {
                opts::set_named(&mut self.stack[0], "price-db", Some(&p), "environ", false).map_err(init_err)?;
            }
        }
        if let Some(p) = get("PRICE_EXP") {
            if !has("ABACUS_PRICE_EXP") {
                opts::set_named(&mut self.stack[0], "price-exp", Some(&p), "environ", false).map_err(init_err)?;
            }
        }
        self.files = self.stack[0].files.clone();
        self.flush_files = true;
        self.stack[0].flush_files = true;
        self.read_init()?;
        Ok(())
    }

    fn read_init(&mut self) -> Result<(), Stop> {
        let shown: String;
        let mut path = String::new();
        if let Some(p) = self.stack[0].get("init_file").cloned() {
            if !exists(&p) {
                return Err(Stop::Fail(format!("Exception during initialization: Could not find specified init file \"{}\"\n", p)));
            }
            shown = p.clone();
            path = p;
        } else {
            if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
                path = format!("{}/abacus/abacusrc", x);
            }
            if !exists(&path) {
                if let Ok(h) = std::env::var("HOME") {
                    path = format!("{}/.config/abacus/abacusrc", h);
                    if !exists(&path) {
                        path = format!("{}/.abacusrc", h);
                    }
                }
                if !exists(&path) {
                    path = "./.abacusrc".to_string();
                }
            }
            shown = path.clone();
            if !exists(&path) {
                return Ok(());
            }
        }
        if !exists(&path) {
            return Ok(());
        }
        self.parse_init(&shown, &path)
    }

    fn parse_init(&mut self, shown: &str, path: &str) -> Result<(), Stop> {
        let text = match std::fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(_) => return Ok(()),
        };
        let abs = abs_path(path);
        let mut errors: Vec<String> = vec![];
        let mut blanked = String::new();
        let mut prev_option = true;
        for (idx, raw) in text.split('\n').enumerate() {
            let n = idx + 1;
            let l = raw.trim_end_matches(|c| c == ' ' || c == '\t' || c == '\r');
            let indented = l.starts_with(' ') || l.starts_with('\t');
            if indented && !l.trim().is_empty() && prev_option {
                errors.push(format!("While parsing file \"{}\", line {}:\nError: Unexpected whitespace at beginning of line\n", abs, n));
                blanked.push('\n');
                continue;
            }
            if !l.trim().is_empty() {
                prev_option = l.starts_with('-');
            }
            if !l.starts_with('-') {
                blanked.push_str(raw);
                blanked.push('\n');
                continue;
            }
            blanked.push('\n');
            let head = format!("While parsing file \"{}\", line {}:\n", abs, n);
            if !l.starts_with("--") {
                errors.push(format!(
                    "{}Error: Short options (e.g., -S) are not supported in configuration files. Please use long options (e.g., --sort) instead\n",
                    head
                ));
                continue;
            }
            let (tok, mut val): (String, Option<String>) = match l.find(|c| c == ' ' || c == '\t') {
                Some(i) => (l[..i].to_string(), Some(skip_ws(&l[i + 1..]).to_string())),
                None => match l.find('=') {
                    Some(i) => (l[..i].to_string(), Some(l[i + 1..].to_string())),
                    None => (l.to_string(), None),
                },
            };
            if let Some(v) = &val {
                if let Some(rest) = v.strip_prefix('"') {
                    let mut s = String::new();
                    let cs: Vec<char> = rest.chars().collect();
                    let mut k = 0;
                    while k < cs.len() && cs[k] != '"' {
                        if cs[k] == '\\' && k + 1 < cs.len() && (cs[k + 1] == '"' || cs[k + 1] == '\\') {
                            s.push(cs[k + 1]);
                            k += 2;
                        } else {
                            s.push(cs[k]);
                            k += 1;
                        }
                    }
                    val = Some(s);
                } else if let Some(rest) = v.strip_prefix('\'') {
                    val = Some(rest.chars().take_while(|c| *c != '\'').collect());
                }
            }
            let name = tok[2..].to_string();
            let mut o = self.line_opts();
            match opts::set_named(&mut o, &name, val.as_deref(), &abs, false) {
                Ok(true) => {
                    self.commit_session(&o);
                    for e in self.stack.iter_mut() {
                        for (k, v) in o.map.iter() {
                            if !opts::is_session_name(k) {
                                e.map.insert(k.clone(), v.clone());
                            }
                        }
                        for (k, v) in o.sources.iter() {
                            e.sources.insert(k.clone(), v.clone());
                        }
                    }
                }
                Ok(false) => errors.push(format!("{}Error: Illegal option --{}\n", head, name)),
                Err(Stop::Fail(m)) => errors.push(format!("{}While parsing option '{}'\nError: {}\n", head, tok, m)),
                Err(s) => return Err(s),
            }
        }
        let mut j = Journal::default();
        j.parse_file_text(&blanked, &abs, 0);
        errors.extend(j.errors.iter().cloned());
        if !errors.is_empty() {
            return Err(Stop::Exit { out: String::new(), err: errors.concat(), code: (errors.len() % 256) as i32 });
        }
        if !j.posts.is_empty() || !j.auto_xacts.is_empty() || !j.period_xacts.is_empty() {
            return Err(Stop::Fail(format!("Exception during initialization: Transactions found in initialization file '\"{}\"'\n", shown)));
        }
        self.init = Some((abs, blanked));
        Ok(())
    }

    // ---- journal ----

    fn new_journal(&self) -> Journal {
        let mut j = Journal::default();
        if let Some((p, t)) = &self.init {
            j.parse_file_text(t, p, 0);
            j.errors.clear();
            j.sources.clear();
        }
        j
    }

    /// session_t::read_data: read the price database and every journal file into `j`.
    fn read_data(&mut self, o: &Opts, j: &mut Journal) -> Result<(), Stop> {
        let mut files = self.files.clone();
        if files.is_empty() {
            let h = std::env::var("HOME").unwrap_or_default();
            let f = format!("{}/.abacus", h);
            if !h.is_empty() && exists(&f) {
                files.push(f);
            } else {
                return Err(Stop::Fail("Error: No journal file was specified (please use -f)\n".to_string()));
            }
        }
        let mut price_db: Option<String> = None;
        if let Some(p) = o.get("price_db") {
            if !exists(p) {
                return Err(Stop::Fail(format!("Error: Could not find specified price-db file  \"{}\"\n", p)));
            }
            price_db = Some(p.clone());
        } else if let Ok(h) = std::env::var("HOME") {
            let p = format!("{}/.pricedb", h);
            if exists(&p) {
                price_db = Some(p);
            }
        }
        if let Some(v) = o.get("time_round") {
            let t = v.trim_start();
            let digits: String = t.chars().enumerate().take_while(|(i, c)| c.is_ascii_digit() || (*i == 0 && (*c == '-' || *c == '+'))).map(|(_, c)| c).collect();
            match digits.parse::<i32>() {
                Err(_) => return Err(Stop::Fail("Error: stoi\n".to_string())),
                Ok(m) => {
                    if !(m > 0 && m <= i32::MAX / 60) {
                        return Err(Stop::Fail("Error: time_round value too large\n".to_string()));
                    }
                }
            }
        }
        j.day_break = o.has("day_break");
        j.time_round = o.get("time_round").and_then(|v| v.trim().parse::<i64>().ok()).map_or(0, |m| m * 60);
        j.permissive = o.has("permissive");
        j.pedantic = !j.permissive && o.has("pedantic");
        j.strict = !j.permissive && !j.pedantic && o.has("strict");
        if o.has("decimal_comma") {
            crate::amount::with_pool(|p| p.decimal_comma_default = true);
        }
        if o.has("time_colon") {
            crate::amount::with_pool(|p| p.time_colon_default = true);
        }
        if let Some(p) = price_db {
            if let Ok(b) = std::fs::read(&p) {
                let t = String::from_utf8_lossy(&b).to_string();
                let before = j.xacts.len();
                j.parse_file_text(&t, &abs_path(&p), 0);
                if j.xacts.len() > before {
                    return Err(Stop::Fail("Error: Transactions not allowed in price history file\n".to_string()));
                }
            }
        }
        for f in &files {
            if f == "-" || f == "/dev/stdin" {
                let mut buf = Vec::new();
                let _ = std::io::stdin().read_to_end(&mut buf);
                let t = String::from_utf8_lossy(&buf).to_string();
                j.parse_file_text(&t, "", 0);
            } else {
                let path = abs_path(f);
                match std::fs::read(&path) {
                    Ok(b) => {
                        let t = String::from_utf8_lossy(&b).to_string();
                        j.parse_file_text(&t, &path, 0);
                    }
                    Err(_) => return Err(Stop::Fail(format!("Error: Cannot read journal file \"{}\"\n", path))),
                }
            }
        }
        if !j.errors.is_empty() {
            let n = j.errors.len();
            return Err(Stop::Exit { out: String::new(), err: j.diag_text(), code: (n % 256) as i32 });
        }
        if !j.warnings.is_empty() {
            write_err(&j.diag_text());
            j.warnings.clear();
        }
        Ok(())
    }

    /// session_t::read_journal_files
    pub fn read_journal_files(&mut self, o: &Opts) -> Result<(), Stop> {
        let mut j = match self.journal.take() {
            Some(j) => j,
            None => self.new_journal(),
        };
        let r = self.read_data(o, &mut j);
        self.journal = Some(j);
        r
    }

    // ---- commands ----

    /// Run the arguments left over after option processing. `o` holds this line's options.
    fn dispatch(&mut self, args: &[String], o: &Opts, at_repl: bool, out: &mut String) -> Result<(), Stop> {
        let verb = args[0].clone();
        let rest: Vec<String> = args[1..].to_vec();
        crate::opts::set_expr_options(o);
        if is_precommand(&verb) {
            if o.has("options") {
                out.push_str(&report_options_text(o, ""));
            }
            return match verb.as_str() {
                "push" => {
                    self.stack.push(o.clone());
                    Ok(())
                }
                "pop" => {
                    if self.stack.len() < 2 {
                        Err(Stop::Exit { out: String::new(), err: POP_ASSERT.to_string(), code: 1 })
                    } else {
                        self.stack.pop();
                        Ok(())
                    }
                }
                "source" => self.source(&rest, o),
                "script" => run_script(o, &rest, out).map_err(fail_stop),
                "expr" | "parse" => crate::cmd::precmd::run_parse(o, &rest, out).map_err(fail_stop),
                _ => match crate::cmd::lookup(&verb) {
                    Some(crate::cmd::Cmd::Pre(f)) => f(o, &rest, out).map_err(fail_stop),
                    _ => Err(Stop::Fail(format!("Error: Unrecognized command '{}'\n", verb))),
                },
            };
        }
        if !at_repl || self.journal.is_none() {
            if self.journal.is_none() {
                self.read_journal_files(o)?;
            }
        }
        normalize_checks(o)?;
        // quote download settings (-Q, --getquote, --price-exp) and the batch prefetch, via pool.rs
        let leeway = match o.get("price_exp") {
            Some(v) => match crate::pool::parse_leeway_seconds(v) {
                Ok(n) => Some(n),
                Err(m) => return Err(Stop::Fail(format!("Error: {}\n", m))),
            },
            None => None,
        };
        crate::pool::set_quote_options(o.has("download"), o.get("getquote").cloned(), leeway);
        crate::pool::prefetch_quotes();
        let is_known = matches!(verb.as_str(), "echo" | "reload") || matches!(crate::cmd::lookup(&verb), Some(crate::cmd::Cmd::Report(_)));
        if !is_known {
            return Err(Stop::Fail(format!("Error: Unrecognized command '{}'\n", verb)));
        }
        if let Some(c) = o.get("columns") {
            if c.trim().parse::<i64>().is_err() {
                return Err(Stop::Fail("Error: bad lexical cast: source type value could not be interpreted as target\n".to_string()));
            }
        }
        if o.has("options") {
            out.push_str(&report_options_text(o, &verb));
        }
        match verb.as_str() {
            "echo" => match rest.first() {
                Some(a) => {
                    out.push_str(a);
                    out.push('\n');
                    Ok(())
                }
                None => Err(Stop::Fail("Error: Too few arguments to function\n".to_string())),
            },
            "reload" => {
                self.journal = None;
                self.read_journal_files(o)
            }
            _ => {
                let j = match self.journal.as_ref() {
                    Some(j) => j,
                    None => return Err(Stop::Fail("Error: No journal file was specified (please use -f)\n".to_string())),
                };
                let pivoted;
                let j = match o.get("pivot") {
                    Some(tag) if !o.has("account") => {
                        pivoted = crate::report::pivot_journal(j, tag);
                        &pivoted
                    }
                    _ => j,
                };
                let ctx = Ctx { j, o };
                match crate::cmd::lookup(&verb) {
                    Some(crate::cmd::Cmd::Report(f)) => {
                        crate::functions::set_options(ctx.o);
                        f(&ctx, &rest, out).map_err(fail_stop)
                    }
                    _ => Err(Stop::Fail(format!("Error: Unrecognized command '{}'\n", verb))),
                }
            }
        }
    }

    fn source(&mut self, rest: &[String], o: &Opts) -> Result<(), Stop> {
        if let Some(p) = rest.first() {
            self.journal = Some(self.new_journal());
            self.files = vec![p.clone()];
            self.flush_files = false;
        }
        self.read_journal_files(o)
    }

    /// global_scope_t::execute_command_wrapper (+ execute_command). `rest` is only used in batch mode,
    /// where the options were already taken from the command line into the default report.
    pub fn execute(&mut self, argv: Vec<String>, at_repl: bool) -> Result<(), Stop> {
        self.flush_files = true;
        let mut o = self.line_opts();
        let args = if at_repl {
            let r = opts::process_args(&argv, &mut o, false);
            match r {
                Ok(a) => {
                    self.commit_session(&o);
                    if a.is_empty() {
                        return Ok(());
                    }
                    a
                }
                Err(e) => {
                    self.commit_session(&o);
                    return Err(e);
                }
            }
        } else {
            argv
        };
        let mut out = String::new();
        let r = self.dispatch(&args, &o, at_repl, &mut out);
        self.commit_session(&o);
        // stdout first, as the original flushes pending output before an error
        if let Some(path) = o.get("output") {
            if path != "-" {
                let _ = std::fs::write(path, out.as_bytes());
                out.clear();
            }
        }
        write_out(&out);
        r
    }

    /// Print what a failed command says and tell whether the loop may go on.
    fn report(&self, e: Stop) -> Option<i32> {
        match e {
            Stop::Fail(m) => {
                write_err(&m);
                None
            }
            Stop::Exit { out, err, code } => {
                write_out(&out);
                write_err(&err);
                Some(code)
            }
        }
    }

    /// `--script FILE` mode.
    pub fn run_script_file(&mut self, path: &str, o: &Opts) -> i32 {
        if let Err(e) = self.read_journal_files(o) {
            return self.report(e).unwrap_or(1);
        }
        let text = match std::fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(_) => return 0,
        };
        let mut status = 0;
        for raw in text.split('\n') {
            if status != 0 {
                break;
            }
            let line: String = raw.chars().take(1023).collect();
            let p = skip_ws(&line);
            if p.is_empty() || p.starts_with('#') {
                continue;
            }
            let args = match split_arguments(p) {
                Ok(a) => a,
                Err(e) => {
                    let _ = self.report(e);
                    return status;
                }
            };
            match self.execute(args, true) {
                Ok(()) => {}
                Err(e) => match self.report(e) {
                    None => status = 1,
                    Some(c) => return c,
                },
            }
        }
        status
    }

    /// REPL: banner, journal, then one command per stdin line.
    pub fn run_repl(&mut self, o: &Opts) -> i32 {
        write_out(VERSION_TEXT);
        if let Err(e) = self.read_journal_files(o) {
            return self.report(e).unwrap_or(1);
        }
        let mut input = Vec::new();
        let _ = std::io::stdin().read_to_end(&mut input);
        let text = String::from_utf8_lossy(&input).to_string();
        let mut lines: Vec<&str> = text.split('\n').collect();
        if lines.last() == Some(&"") {
            lines.pop();
        }
        let mut history: Vec<String> = vec![];
        for raw in lines {
            let raw = raw.trim_end_matches('\r');
            if history_check(skip_ws(raw), &history).is_err() {
                write_err(&format!("Error: Failed to expand history reference '{}'\n", raw));
                return 1;
            }
            history.push(skip_ws(raw).to_string());
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            if raw.starts_with("quit") {
                break;
            }
            let args = match split_arguments(raw) {
                Ok(a) => a,
                Err(e) => {
                    let _ = self.report(e);
                    return 1;
                }
            };
            if let Err(e) = self.execute(args, true) {
                if let Some(c) = self.report(e) {
                    return c;
                }
            }
        }
        0
    }
}

// ---- precommand entry points kept for the command table ----

/// `reload`: needs the session; `Shell::dispatch` handles it. Standalone use does nothing.
pub fn run_reload(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    Ok(())
}

/// `source FILE`: handled by `Shell::dispatch`.
pub fn run_source(_o: &Opts, _args: &[String], _out: &mut String) -> Out<()> {
    Ok(())
}

/// `script FILE`: evaluate each line as a value expression, silently (expr.cc script_command).
pub fn run_script(_o: &Opts, args: &[String], _out: &mut String) -> Out<()> {
    let text = match args.first() {
        Some(p) => match std::fs::read(p) {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(_) => return Ok(()),
        },
        None => {
            let mut buf = Vec::new();
            let _ = std::io::stdin().read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).to_string()
        }
    };
    for raw in text.split('\n') {
        let line: String = raw.chars().take(4094).collect();
        let p = skip_ws(&line);
        if !p.is_empty() && !p.starts_with(';') {
            // errors are swallowed by the original
            let _ = crate::cmds::cmd_eval(p);
        }
    }
    Ok(())
}

/// Not used: the REPL lives in `Shell::run_repl`.
pub fn run_repl(_o: &Opts, _out: &mut String) -> Out<()> {
    Ok(())
}
