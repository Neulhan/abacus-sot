// `csv` (format.cc csv_format_ over the posts report)
use crate::amount::*;
use crate::cmds::{amt_of, date_format, register_rest, render_fmt, FmtScope};
use crate::err::*;
use crate::journal::*;
use crate::report::{collect, Ctx, RP};
use crate::times::*;
use crate::value::*;

fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\\\""))
}

fn joined(s: &str) -> String {
    s.replace('\n', "\\n")
}

/// payee, account, code, note, state for one report row (grouped rows have no post).
fn row_parts(ctx: &Ctx, r: &RP) -> (String, String, String, String, State, bool) {
    let j = ctx.j;
    if r.post == usize::MAX {
        let (acct, payee) = match r.acct_name.as_ref() {
            Some(a) => match a.split_once('\0') {
                Some((x, y)) => (x.to_string(), Some(y.to_string())),
                None => (a.clone(), None),
            },
            None => (j.accounts[r.account].full.clone(), None),
        };
        let payee = match (payee, r.label) {
            (Some(p), _) => p,
            (None, Some((_, e))) => format!("- {}", strftime(&date_format(ctx), e, 0)),
            _ => String::new(),
        };
        return (payee, acct, String::new(), String::new(), State::Uncleared, false);
    }
    let p = &j.posts[r.post];
    let x = &j.xacts[p.xact];
    let acct = match &r.acct_name {
        Some(a) => a.split('\0').next().unwrap_or("").to_string(),
        None => {
            let a = j.accounts[p.account].full.clone();
            match p.virt {
                1 => format!("({})", a),
                2 => format!("[{}]", a),
                _ => a,
            }
        }
    };
    let note = match (p.note.is_empty(), x.note.is_empty()) {
        (false, false) => format!("{}\n{}", p.note, x.note),
        (false, true) => p.note.clone(),
        (true, _) => x.note.clone(),
    };
    (crate::scope::post_payee_of(ctx.j, p), acct, x.code.clone(), note, p.state.unwrap_or(x.state), true)
}

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let o = ctx.o;
    let rps = collect(ctx, args, false)?;
    let mut rps = register_rest(ctx, rps)?;
    if !o.has("empty") {
        rps.retain(|r| !amt_of(&r.amount).is_zero());
    }
    let custom = o.get("format").or_else(|| o.get("csv_format")).cloned();
    for r in &rps {
        let (payee, acct, code, note, state, _) = row_parts(ctx, r);
        let date = match o.get("date_format") {
            Some(f) => strftime(f, r.date, 0),
            None => format_date_written(r.date),
        };
        let bal = amt_of(&r.amount);
        let (comm, qty) = if let Value::Amount(a) = &r.amount {
            let a = a.strip_with(false, false, false);
            (comm_base_symbol(a.comm), a.number_string())
        } else if bal.amounts.len() == 1 {
            let a = bal.amounts[0].strip_with(false, false, false);
            (comm_base_symbol(a.comm), a.number_string())
        } else {
            (String::new(), "0".to_string())
        };
        let mark = match state {
            State::Cleared => "*",
            State::Pending => "!",
            State::Uncleared => "",
        };
        match &custom {
            None => {
                out.push_str(&format!(
                    "{},{},{},{},{},{},{},{}\n",
                    quoted(&date),
                    quoted(&code),
                    quoted(&payee),
                    quoted(&acct),
                    quoted(&comm),
                    quoted(&qty),
                    quoted(mark),
                    quoted(&joined(&note))
                ));
            }
            Some(f) => {
                let av = Value::Balance(bal.clone());
                let av = match &av {
                    Value::Balance(b) if b.amounts.len() == 1 => Value::Amount(b.amounts[0].clone()),
                    Value::Balance(b) if b.amounts.is_empty() => Value::Int(0),
                    _ => av,
                };
                let sc = FmtScope {
                    vars: vec![
                        ("date", Value::Str(date.clone())),
                        ("code", Value::Str(code.clone())),
                        ("payee", Value::Str(payee.clone())),
                        ("account", Value::Str(acct.trim_matches(|c| c == '(' || c == ')' || c == '[' || c == ']').to_string())),
                        ("display_account", Value::Str(acct.clone())),
                        ("amount", av.clone()),
                        ("display_amount", av.clone()),
                        ("note", Value::Str(note.clone())),
                        ("cleared", Value::Bool(state == State::Cleared)),
                        ("pending", Value::Bool(state == State::Pending)),
                    ],
                    post: None,
                };
                let letter = |c: char| -> Option<Value> {
                    Some(match c {
                        'd' | 'D' => Value::Str(date.clone()),
                        'P' => Value::Str(payee.clone()),
                        'a' | 'A' => Value::Str(acct.clone()),
                        't' | 'T' => av.clone(),
                        'N' => Value::Str(note.clone()),
                        'C' => Value::Str(if code.is_empty() { String::new() } else { format!("({}) ", code) }),
                        _ => return None,
                    })
                };
                out.push_str(&render_fmt(f, &letter, &sc, "While handling posting from streamed input:\n")?);
            }
        }
    }
    Ok(())
}
