// `emacs`, `lisp` (emacs.cc): lisp-style output.
use crate::amount::*;
use crate::cmds::finish_register;
use crate::err::*;
use crate::journal::*;
use crate::report::{collect, Ctx};
use crate::times::*;

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_xact(ctx: &Ctx, x: &Xact, out: &mut String) {
    match &x.ext.pos {
        Some(p) => out.push_str(&format!("\"{}\" {} ", escape(&p.path), p.line)),
        None => out.push_str("\"\" -1 "),
    }
    let epoch = mktime_date(x.date);
    match ctx.o.get("lisp_date_format") {
        Some(f) => {
            if f == "epoch" || f == "seconds" {
                out.push_str(&format!("{} ", epoch));
            } else {
                out.push_str(&format!("\"{}\" ", strftime(f, x.date, 0)));
            }
        }
        None => out.push_str(&format!("({} {} 0) ", epoch / 65536, epoch % 65536)),
    }
    if x.code.is_empty() && !x.ext.code_present {
        out.push_str("nil ");
    } else {
        out.push_str(&format!("\"{}\" ", escape(&x.code)));
    }
    if x.payee.is_empty() {
        out.push_str("nil");
    } else {
        out.push_str(&format!("\"{}\"", escape(&x.payee)));
    }
    out.push('\n');
}

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let rps = collect(ctx, args, false)?;
    let rps = crate::cmds::apply_related(ctx, rps);
    let mut rps = finish_register(ctx, rps)?;
    if !ctx.o.has("empty") {
        rps.retain(|r| !crate::cmds::amt_of(&r.amount).is_zero());
    }
    let j = ctx.j;
    let mut last: Option<usize> = None;
    let mut seen: Vec<usize> = vec![];
    for r in &rps {
        if seen.contains(&r.post) {
            continue;
        }
        seen.push(r.post);
        let p = &j.posts[r.post];
        let x = &j.xacts[p.xact];
        match last {
            None => {
                out.push_str("((");
                write_xact(ctx, x, out);
            }
            Some(l) if l != p.xact => {
                out.push_str(")\n (");
                write_xact(ctx, x, out);
            }
            _ => out.push('\n'),
        }
        match &p.ext.pos {
            Some(ps) => out.push_str(&format!("  ({} ", ps.line)),
            None => out.push_str("  (-1 "),
        }
        let amt = p
            .amount
            .as_ref()
            .map(|a| {
                let mut a = a.clone();
                // a posting with a cost carries the computed lot annotation (price and date)
                if !a.has_annotation() && a.has_commodity() && !a.is_realzero() {
                    if let Some(c) = &p.cost {
                        if c.comm != a.comm {
                            if let Ok(mut unit) = c.abs().div(&a.abs()) {
                                unit.set_comm(c.comm);
                                let max_prec = a.prec + comm_precision(c.comm) + EXTEND;
                                if unit.prec > max_prec {
                                    unit.prec = max_prec;
                                }
                                let ann = Annotation {
                                    price: Some(Box::new(unit)),
                                    date: Some(x.date),
                                    tag: None,
                                    value_expr: None,
                                    flags: A_PRICE_CALCULATED | A_DATE_CALCULATED,
                                };
                                a = a.annotate(&ann);
                            }
                        }
                    }
                }
                a.to_string()
            })
            .unwrap_or_default();
        out.push_str(&format!("\"{}\" \"{}\"", escape(&j.accounts[p.account].full), escape(&amt)));
        match p.state.unwrap_or(x.state) {
            State::Uncleared => out.push_str(" nil"),
            State::Cleared => out.push_str(" t"),
            State::Pending => out.push_str(" pending"),
        }
        if let Some(c) = &p.cost {
            out.push_str(&format!(" \"{}\"", escape(&c.to_string())));
        }
        if !p.note.is_empty() {
            out.push_str(&format!(" \"{}\"", escape(&p.note)));
        }
        out.push(')');
        last = Some(p.xact);
    }
    if last.is_some() {
        out.push_str("))\n");
    }
    Ok(())
}
