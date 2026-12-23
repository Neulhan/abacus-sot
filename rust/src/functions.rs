// Expression function library: the report.cc `lookup` table (abs, round, format_date, justify,
// commodity, market, to_*, ...) plus option-name lookups (`options`, --foo as a value).
use crate::amount::*;
use crate::times::*;
use crate::value::*;

/// Call the context-free builtin `name`. None = no such function (caller tries other scopes).
/// Err(msg) = the call failed (msg becomes the "Error: ..." text, no prefix).
pub fn call_builtin(name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    let few = || "Too few arguments to function".to_string();
    match name {
        "abs" | "abs_amount" => Some(args.get(0).ok_or_else(few).and_then(|v| v.abs())),
        "today" => Some(Ok(Value::Date(today()))),
        "now" => Some(Ok(Value::DateTime(current_time()))),
        "quantity" => Some(args.get(0).ok_or_else(few).and_then(|v| {
            let a = v.to_amount()?;
            Ok(Value::Amount(Amount::from_ratio(a.num.clone(), a.den.clone(), a.prec, 0)))
        })),
        "int" => Some(args.get(0).ok_or_else(few).and_then(|v| v.to_int().map(Value::Int))),
        "str" | "to_string" => Some(args.get(0).map(|v| Value::Str(v.to_str())).ok_or_else(few)),
        "quoted" | "quoted_rfc" => Some(args.get(0).map(|v| {
            let s = v.to_str();
            let esc = if name == "quoted" { "\\\"" } else { "\"\"" };
            Value::Str(format!("\"{}\"", s.replace('"', esc)))
        }).ok_or_else(few)),
        "join" => Some(args.get(0).map(|v| Value::Str(v.to_str().replace('\n', "\\n"))).ok_or_else(few)),
        "commodity" => Some(args.get(0).ok_or_else(few).and_then(|v| match v {
            Value::Balance(b) => Ok(Value::Str(if b.amounts.len() == 1 { comm_base_symbol(b.amounts[0].comm) } else { String::new() })),
            other => {
                let a = other.to_amount()?;
                Ok(Value::Str(comm_base_symbol(a.comm)))
            }
        })),
        "scrub" => Some(args.get(0).map(|v| v.strip_with(false, false, false)).ok_or_else(few)),
        "length" => Some(args.get(0).map(|v| Value::Int(v.to_str().chars().count() as i64)).ok_or_else(few)),
        _ => None,
    }
}

/// Names of every builtin function this module answers (for `--debug`/`parse` diagnostics).
pub fn builtin_names() -> &'static [&'static str] {
    &["abs", "abs_amount", "today", "now", "quantity", "int", "str", "to_string", "length"]
}
