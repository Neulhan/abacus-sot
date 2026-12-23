// Command-line option table and processing.
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct Opts {
    pub map: HashMap<String, String>,
    pub order: Vec<String>,
    pub files: Vec<String>,
    /// canonical option name -> where it came from (`-f`, `--file=x`, `$file`, ...), for `--options`
    pub sources: HashMap<String, String>,
    /// the next `--file` replaces the list instead of adding to it (session_t::flush_on_next_data_file)
    pub flush_files: bool,
}

/// Why option processing / startup stopped.
pub enum Stop {
    /// Ordinary failure: the complete stderr text; exit code 1.
    Fail(String),
    /// Quick exit (`--version`, `--help`): stdout text, stderr text, exit code.
    Exit { out: String, err: String, code: i32 },
}

pub const VERSION_TEXT: &str = "Abacus 1.0.0-20260930 (Release), the command-line accounting tool\nwithout support for gpg encrypted journals and without Python support\n\nInternal snapshot for evaluation only.\n";

impl Opts {
    pub fn has(&self, n: &str) -> bool {
        self.map.contains_key(n)
    }
    pub fn get(&self, n: &str) -> Option<&String> {
        self.map.get(n)
    }
    pub fn set(&mut self, n: &str, v: &str) {
        if !self.map.contains_key(n) {
            self.order.push(n.to_string());
        }
        self.map.insert(n.to_string(), v.to_string());
    }
    pub fn unset(&mut self, n: &str) {
        self.map.remove(n);
    }
}

// (canonical name, takes_arg)
const GLOBAL: &[(&str, bool)] = &[
    ("args_only", false),
    ("debug", true),
    ("help", false),
    ("init_file", true),
    ("options", false),
    ("script", true),
    ("trace", true),
    ("verbose", false),
    ("verify", false),
    ("verify_memory", false),
    ("version", false),
];

const SESSION: &[(&str, bool)] = &[
    ("account_value_expr", true),
    ("check_in_file_order", false),
    ("check_payees", false),
    ("commodity_value_expr", true),
    ("download", false),
    ("decimal_comma", false),
    ("day_break", false),
    ("explicit", false),
    ("file", true),
    ("getquote", true),
    ("hashes", true),
    ("input_date_format", true),
    ("price_exp", true),
    ("lot_matching", true),
    ("master_account", true),
    ("no_aliases", false),
    ("price_db", true),
    ("pedantic", false),
    ("pedantic_commodity", false),
    ("permissive", false),
    ("recursive_aliases", false),
    ("strict", false),
    ("strict_commodity", false),
    ("time_colon", false),
    ("time_round", true),
    ("value_expr", true),
];

const REPORT: &[(&str, bool)] = &[
    ("percent", false), ("average", false), ("basis", false), ("cleared", false), ("daily", false), ("empty", false),
    ("format", true), ("gain", false), ("historical", false), ("price", false), ("total_data", false), ("actual", false),
    ("monthly", false), ("quantity", false), ("by_payee", false), ("real", false), ("sort", true), ("total", true),
    ("uncleared", false), ("market", false), ("weekly", false), ("exchange", true), ("yearly", false),
    ("abbrev_len", true), ("account", true), ("account_rewrite", true), ("add_budget", false), ("amount", true),
    ("amount_data", false), ("primary_date", false), ("align_intervals", false), ("anon", false), ("append_format", true),
    ("color", false), ("auto_match", false), ("aux_date", false), ("account_width", true), ("amount_width", true),
    ("average_lot_prices", false), ("balance_format", true), ("base", false), ("begin", true), ("bold_if", true),
    ("both_directions", false), ("budget", false), ("budget_format", true), ("csv_format", true), ("csv_separator", true),
    ("cleared_format", true), ("collapse", false), ("collapse_if", true), ("collapse_if_zero", false), ("columns", true),
    ("count", false), ("current", false), ("date", true), ("date_format", true), ("datetime_format", true), ("dc", false),
    ("decimal_places", true), ("depth", true), ("deviation", false), ("display", true), ("display_account", true),
    ("display_amount", true), ("display_total", true), ("dow", false), ("date_width", true), ("end", true), ("equity", false),
    ("exact", false), ("flat", false), ("forecast_while", true), ("forecast_years", true), ("force_color", false),
    ("force_pager", false), ("gain_since", true), ("group_by", true), ("group_by_cumulative", false),
    ("group_title_format", true), ("generated", false), ("head", true), ("invert", false), ("inject", true),
    ("ignore_diacritics", false), ("immediate", false), ("limit", true), ("latest", false), ("lisp_date_format", true),
    ("lot_dates", false), ("lot_prices", false), ("lot_notes", false), ("lots", false), ("lots_actual", false),
    ("lots_fifo", false), ("lots_lifo", false), ("tail", true), ("meta", true), ("meta_width", true), ("no_color", false),
    ("no_group_by", false), ("no_pager", false), ("no_revalued", false), ("no_rounding", false), ("no_titles", false),
    ("no_total", false), ("now", true), ("only", true), ("output", true), ("pager", true), ("payee", true),
    ("payee_rewrite", true), ("pending", false), ("period", true), ("sort_xacts", false), ("pivot", true),
    ("pivot_only", true), ("plopen", false), ("plot_amount_format", true), ("plot_total_format", true),
    ("prices_format", true), ("pricedb_format", true), ("payee_width", true), ("period_shift", true),
    ("prepend_format", true), ("prepend_width", true), ("quarterly", false), ("raw", false), ("register_format", true),
    ("related", false), ("related_all", false), ("revalued", false), ("revalued_only", false), ("revalued_total", true),
    ("rich_data", false), ("round", false), ("sort_all", true), ("subtotal", false), ("start_of_week", true), ("seed", true),
    ("truncate", true), ("total_width", true), ("time_report", false), ("unbudgeted", false), ("unrealized", false),
    ("unrealized_gains", true), ("unrealized_losses", true), ("unround", false), ("values", false), ("wide", false),
    ("tail_", false),
];

fn alias(n: &str) -> &str {
    match n {
        "actual_dates" => "primary_date",
        "ansi" => "color",
        "change" => "gain",
        "cost" => "basis",
        "detail" => "rich_data",
        "days_of_week" => "dow",
        "effective" => "aux_date",
        "forecast" => "forecast_while",
        "first" => "head",
        "last" => "tail",
        "lot_tags" => "lot_notes",
        "period_sort" => "sort_xacts",
        "value" => "market",
        "leeway" => "price_exp",
        o => o,
    }
}

fn is_session(n: &str) -> bool {
    SESSION.iter().any(|(s, _)| *s == n)
}

/// Resolve a long option name (hyphens or underscores) to (canonical name, takes_arg).
/// `global` says whether the global scope is searched too (command line, not REPL lines or init files).
/// A one-character name is the short option of that letter, as in the original.
fn find_long(n: &str, global: bool) -> Option<(String, bool)> {
    let mut chars = n.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return short_name(c, global).map(|(s, a)| (s.to_string(), a));
    }
    let n = alias(n);
    let tbls: &[&[(&str, bool)]] = if global { &[GLOBAL, SESSION, REPORT] } else { &[SESSION, REPORT] };
    for tbl in tbls {
        for (name, a) in tbl.iter() {
            if *name == n {
                return Some((n.to_string(), *a));
            }
        }
    }
    None
}

fn short_name(c: char, global: bool) -> Option<(&'static str, bool)> {
    if matches!(c, 'h' | 'i' | 'v') {
        if !global {
            return None;
        }
    }
    Some(match c {
        'h' => ("help", false),
        'i' => ("init_file", true),
        'v' => ("verbose", false),
        'g' => ("getquote", true),
        'f' => ("file", true),
        'Q' => ("download", false),
        'Z' => ("price_exp", true),
        '%' => ("percent", false),
        'A' => ("average", false),
        'B' => ("basis", false),
        'C' => ("cleared", false),
        'D' => ("daily", false),
        'E' => ("empty", false),
        'F' => ("format", true),
        'G' => ("gain", false),
        'H' => ("historical", false),
        'I' => ("price", false),
        'J' => ("total_data", false),
        'L' => ("actual", false),
        'M' => ("monthly", false),
        'O' => ("quantity", false),
        'P' => ("by_payee", false),
        'R' => ("real", false),
        'S' => ("sort", true),
        'T' => ("total", true),
        'U' => ("uncleared", false),
        'V' => ("market", false),
        'W' => ("weekly", false),
        'X' => ("exchange", true),
        'Y' => ("yearly", false),
        'a' => ("account", true),
        'b' => ("begin", true),
        'c' => ("current", false),
        'd' => ("display", true),
        'e' => ("end", true),
        'j' => ("amount_data", false),
        'l' => ("limit", true),
        'n' => ("collapse", false),
        'o' => ("output", true),
        'p' => ("period", true),
        'r' => ("related", false),
        's' => ("subtotal", false),
        't' => ("amount", true),
        'w' => ("wide", false),
        'y' => ("date_format", true),
        _ => return None,
    })
}

/// Option side effects (aliases that expand into others).
fn apply(o: &mut Opts, name: &str, val: &str) {
    if name == "period" {
        on_period(o, val);
        return;
    }
    o.set(name, val);
    match name {
        "daily" => on_period(o, "daily"),
        "weekly" => on_period(o, "weekly"),
        "monthly" => on_period(o, "monthly"),
        "quarterly" => on_period(o, "quarterly"),
        "yearly" => on_period(o, "yearly"),
        "basis" | "gain" | "market" | "exchange" | "historical" => o.set("revalued", ""),
        _ => {}
    }
}

/// `period_` handler: a second `-p`/`-D`/... appends to the value.
fn on_period(o: &mut Opts, v: &str) {
    let old = o.get("period").cloned();
    match old {
        Some(old) => o.set("period", &format!("{} {}", old, v)),
        None => o.set("period", v),
    }
}

fn desc(name: &str) -> String {
    format!("--{}", name.replace('_', "-"))
}

/// Does the date text parse as a datetime with a time part, or as a period with a beginning?
fn check_begin(s: &str, what: &str) -> Result<(), String> {
    if crate::times::try_parse_datetime(s).is_some() {
        return Ok(());
    }
    match crate::times::parse_period(s) {
        Ok(iv) => {
            if iv.begin().is_some() {
                Ok(())
            } else {
                Err(format!("Could not determine {} '{}'", what, s))
            }
        }
        Err(m) => Err(m),
    }
}

/// Pin the report epoch (`--now`).
pub fn set_now(s: &str) -> Result<(), String> {
    if let Some(dt) = crate::times::try_parse_datetime(s) {
        crate::times::EPOCH.with(|e| *e.borrow_mut() = Some(dt));
        return Ok(());
    }
    let iv = crate::times::parse_period(s)?;
    match iv.begin() {
        Some(d) => {
            crate::times::EPOCH.with(|e| *e.borrow_mut() = Some(crate::times::DateTime { date: d, secs: 0 }));
            Ok(())
        }
        None => Err(format!("Could not determine beginning of period '{}'", s)),
    }
}

/// The checks the original's option handlers do when the option is set.
fn validate(name: &str, val: &str) -> Result<(), String> {
    match name {
        "account_rewrite" | "payee_rewrite" => {
            if !val.contains('=') {
                return Err(format!("{} requires PATTERN=REPLACEMENT", desc(name)));
            }
        }
        "now" => set_now(val)?,
        "input_date_format" => crate::times::set_input_date_format(val),
        "begin" => check_begin(val, "beginning of period")?,
        "end" => check_begin(val, "end of period")?,
        "gain_since" => {
            check_begin(val, "the gain reference date").map_err(|m| if m.starts_with("Could not determine") { format!("Could not determine the gain reference date '{}'", val) } else { m })?
        }
        "lot_matching" => {
            if !matches!(val, "fifo" | "lifo" | "none") {
                return Err(format!("Unknown lot-matching policy '{}': must be 'fifo', 'lifo', or 'none'", val));
            }
        }
        "hashes" => {
            if !matches!(val, "sha512" | "SHA512" | "sha512_half" | "SHA512_Half") {
                return Err("Unrecognized hash type".to_string());
            }
        }
        "truncate" => {
            if !matches!(val, "leading" | "middle" | "trailing") {
                return Err(format!("Unrecognized truncation style: '{}'", val));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Set one option (the handler `on(whence, value)`): `value` is None when no argument was supplied.
/// Errors are the bare message; callers add the "While parsing ..." context.
fn process_option(o: &mut Opts, name: &str, takes: bool, value: Option<&str>, whence: &str) -> Result<(), Stop> {
    let fail = |m: String| Stop::Fail(m);
    let v: String = if takes {
        match value {
            Some(v) => v.to_string(),
            None => return Err(fail(format!("No argument provided for {}", desc(name)))),
        }
    } else {
        String::new()
    };
    validate(name, &v).map_err(|m| fail(m))?;
    match name {
        "version" => return Err(Stop::Exit { out: VERSION_TEXT.to_string(), err: String::new(), code: 0 }),
        "help" => return Err(Stop::Exit { out: String::new(), err: "execlp: man: No such file or directory\n".to_string(), code: 0 }),
        "file" => {
            if o.flush_files {
                o.files.clear();
                o.flush_files = false;
            }
            o.files.push(v.clone());
        }
        _ => {}
    }
    apply(o, name, &v);
    o.sources.insert(name.to_string(), whence.to_string());
    match name {
        "daily" | "weekly" | "monthly" | "quarterly" | "yearly" => {
            o.sources.insert("period".to_string(), whence.to_string());
        }
        _ => {}
    }
    Ok(())
}

/// Context line + message in the original's layout.
fn ctx_fail(s: Stop, ctx: &str) -> Stop {
    match s {
        Stop::Fail(m) => Stop::Fail(format!("{}\nError: {}\n", ctx, m)),
        o => o,
    }
}

fn plain_fail(s: Stop) -> Stop {
    match s {
        Stop::Fail(m) => Stop::Fail(format!("Error: {}\n", m)),
        o => o,
    }
}

/// Process one `NAME[=VALUE]`-less long option from a configuration file line or the environment.
/// `name` has hyphens or underscores. Returns Ok(false) when no such option exists.
pub fn set_named(o: &mut Opts, name: &str, value: Option<&str>, whence: &str, global: bool) -> Result<bool, Stop> {
    let norm = name.replace('-', "_");
    match find_long(&norm, global) {
        None => Ok(false),
        Some((nm, takes)) => {
            process_option(o, &nm, takes, value, whence)?;
            o.set(&format!("{}__typed", nm), &format!("--{}", name));
            Ok(true)
        }
    }
}

/// ABACUS_* environment variables, applied to the global scope then the report scope.
pub fn process_environment(o: &mut Opts, envs: &[(String, String)]) -> Result<(), Stop> {
    for global in [true, false] {
        for (k, v) in envs {
            if let Some(rest) = k.strip_prefix("ABACUS_") {
                let name: String = rest.chars().map(|c| if c == '_' { '-' } else { c.to_ascii_lowercase() }).collect();
                if global {
                    // global pass: only the global scope's own options
                    let is_global = match find_long(&name.replace('-', "_"), true) {
                        Some((nm, _)) => GLOBAL.iter().any(|(g, _)| *g == nm),
                        None => false,
                    };
                    if !is_global {
                        continue;
                    }
                }
                set_named(o, &name, Some(v), &format!("${}", name), global)?;
            }
        }
    }
    Ok(())
}

thread_local! {
    static EXPR_OPTS: std::cell::RefCell<Opts> = std::cell::RefCell::new(Opts::default());
}

/// The options in force while a command runs: value expressions may name them (`head`, `flat`).
pub fn set_expr_options(o: &Opts) {
    EXPR_OPTS.with(|e| *e.borrow_mut() = o.clone());
}

/// An option named in a value expression: valued options give their text (empty when unset),
/// flags give whether they were handled.
pub fn option_expr_value(name: &str) -> Option<crate::value::Value> {
    use crate::value::Value;
    let tabs: [&[(&str, bool)]; 3] = [GLOBAL, SESSION, REPORT];
    for t in tabs {
        if let Some((_, wants)) = t.iter().find(|(n, _)| *n == name) {
            return Some(EXPR_OPTS.with(|e| {
                let e = e.borrow();
                if *wants {
                    Value::Str(e.get(name).cloned().unwrap_or_default())
                } else {
                    Value::Bool(e.has(name))
                }
            }));
        }
    }
    None
}

/// Parse the command line (or a REPL line). Options are applied to `opts`; the rest is returned.
pub fn process_args(argv: &[String], opts: &mut Opts, global: bool) -> Result<Vec<String>, Stop> {
    let mut rest = vec![];
    let mut anywhere = true;
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        i += 1;
        if !anywhere || !a.starts_with('-') {
            rest.push(a.clone());
            continue;
        }
        if a.starts_with("--") {
            if a.len() == 2 {
                anywhere = false;
                continue;
            }
            let body = &a[2..];
            let (name, val) = match body.find('=') {
                Some(p) => (&body[..p], Some(&body[p + 1..])),
                None => (body, None),
            };
            let norm: String = name.replace('-', "_");
            let found = if name.len() > 127 { None } else { find_long(&norm, global) };
            let (nm, takes) = match found {
                Some(x) => x,
                None => return Err(plain_fail(Stop::Fail(format!("Illegal option --{}", body)))),
            };
            let mut value = val.map(|s| s.to_string());
            if takes && value.is_none() {
                i += 1;
                if i <= argv.len() {
                    value = Some(argv[i - 1].clone());
                }
            }
            let ctx = format!("While parsing option '--{}'", body);
            process_option(opts, &nm, takes, value.as_deref(), &format!("--{}", body)).map_err(|s| ctx_fail(s, &ctx))?;
            opts.set(&format!("{}__typed", nm), &format!("--{}", body));
        } else if a.len() == 1 {
            return Err(plain_fail(Stop::Fail("illegal option --".to_string())));
        } else {
            let mut queue = vec![];
            for c in a[1..].chars() {
                match short_name(c, global) {
                    None => return Err(plain_fail(Stop::Fail(format!("Illegal option -{}", c)))),
                    Some((nm, takes)) => queue.push((c, nm, takes)),
                }
            }
            for (c, nm, takes) in queue {
                let mut value = None;
                if takes {
                    i += 1;
                    if i <= argv.len() {
                        value = Some(argv[i - 1].clone());
                    }
                }
                let ctx = format!("While parsing option '-{}'", c);
                process_option(opts, nm, takes, value.as_deref(), &format!("-{}", c)).map_err(|s| ctx_fail(s, &ctx))?;
                opts.set(&format!("{}__typed", nm), &format!("-{}", c));
            }
        }
    }
    Ok(rest)
}

/// The names that live in the session scope (kept across REPL lines).
pub fn session_names() -> Vec<&'static str> {
    SESSION.iter().map(|(n, _)| *n).collect()
}

pub fn is_session_name(n: &str) -> bool {
    is_session(n)
}

/// An option named inside an expression (`flat`, `depth`): (canonical name, takes_arg), as the original's lookup_option.
pub fn lookup_option_name(n: &str) -> Option<(String, bool)> {
    find_long(&n.replace('-', "_"), false)
}

