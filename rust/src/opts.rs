// Command-line option table and processing.
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct Opts {
    pub map: HashMap<String, String>,
    pub order: Vec<String>,
    pub files: Vec<String>,
}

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

fn find_long(n: &str) -> Option<(String, bool)> {
    let n = alias(n);
    for tbl in [GLOBAL, SESSION, REPORT] {
        for (name, a) in tbl.iter() {
            if *name == n {
                return Some((n.to_string(), *a));
            }
        }
    }
    None
}

fn short_name(c: char) -> Option<(&'static str, bool)> {
    Some(match c {
        'h' => ("help", false),
        'i' => ("init_file", true),
        'v' => ("verbose", false),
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
    o.set(name, val);
    match name {
        "daily" => o.set("period", "daily"),
        "weekly" => o.set("period", "weekly"),
        "monthly" => o.set("period", "monthly"),
        "quarterly" => o.set("period", "quarterly"),
        "yearly" => o.set("period", "yearly"),
        "basis" | "gain" | "market" | "exchange" => o.set("revalued", ""),
        _ => {}
    }
}

pub struct ParseResult {
    pub opts: Opts,
    pub args: Vec<String>,
}

pub fn process_args(argv: &[String], opts: &mut Opts) -> Result<Vec<String>, String> {
    let mut rest = vec![];
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        i += 1;
        if a == "--" {
            while i < argv.len() {
                rest.push(argv[i].clone());
                i += 1;
            }
            break;
        }
        if a.starts_with("--") && a.len() > 2 {
            let body = &a[2..];
            let (name, val) = match body.find('=') {
                Some(p) => (&body[..p], Some(body[p + 1..].to_string())),
                None => (body, None),
            };
            let norm: String = name.replace('-', "_");
            let (nm, takes) = match find_long(&norm) {
                Some(x) => x,
                None => {
                    // --no-xxx / unknown
                    return Err(format!("Illegal option --{}", body));
                }
            };
            let v = if takes {
                match val {
                    Some(v) => v,
                    None => {
                        if i < argv.len() {
                            i += 1;
                            argv[i - 1].clone()
                        } else {
                            return Err(format!("While parsing option '--{}'\nError: Missing option argument", name));
                        }
                    }
                }
            } else {
                val.unwrap_or_default()
            };
            if nm == "file" {
                opts.files.push(v.clone());
            }
            apply(opts, &nm, &v);
            opts.set(&format!("{}__typed", nm), &format!("--{}", name));
        } else if a.starts_with('-') && a.len() > 1 {
            let chars: Vec<char> = a[1..].chars().collect();
            let mut k = 0;
            while k < chars.len() {
                let c = chars[k];
                k += 1;
                match short_name(c) {
                    None => {
                        if a.len() == 1 + c.len_utf8() {
                            return Err(format!("Illegal option -{}", c));
                        }
                        return Err(format!("Illegal option -{}", c));
                    }
                    Some((nm, takes)) => {
                        let v = if takes {
                            if k < chars.len() {
                                let s: String = chars[k..].iter().collect();
                                k = chars.len();
                                s
                            } else if i < argv.len() {
                                i += 1;
                                argv[i - 1].clone()
                            } else {
                                return Err(format!("While parsing option '-{}'\nError: No argument provided for --{}", c, nm));
                            }
                        } else {
                            String::new()
                        };
                        if nm == "file" {
                            opts.files.push(v.clone());
                        }
                        apply(opts, nm, &v);
                        opts.set(&format!("{}__typed", nm), &format!("-{}", c));
                    }
                }
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok(rest)
}
