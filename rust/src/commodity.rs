// commodity.cc / annotate.cc: commodity display style, `commodity` directive details, lot annotations.
use crate::amount::*;
use crate::err::*;
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Default)]
struct Extras {
    notes: BTreeMap<CommId, String>,
    value_exprs: BTreeMap<CommId, String>,
}

thread_local! {
    static EXTRAS: RefCell<Extras> = RefCell::new(Extras::default());
}

/// Text of a `note` sub-directive of the commodity, if any.
pub fn commodity_note(comm: CommId) -> Option<String> {
    let b = comm_base(comm);
    EXTRAS.with(|e| e.borrow().notes.get(&b).cloned())
}

/// Text of a `value` sub-directive (valuation expression) of the commodity, if any.
pub fn commodity_value_expr(comm: CommId) -> Option<String> {
    let b = comm_base(comm);
    EXTRAS.with(|e| e.borrow().value_exprs.get(&b).cloned())
}

/// Give the commodity a valuation expression (`value` sub-directive, or a `P` line with a
/// multi-commodity expression).
pub fn set_value_expr(comm: CommId, text: &str) {
    let b = comm_base(comm);
    EXTRAS.with(|e| {
        e.borrow_mut().value_exprs.insert(b, text.to_string());
    });
}

/// Apply a `commodity X` sub-directive: `format`, `nomarket`, `note`, `default`, `alias`, `value`.
/// `arg` is the text after the keyword (empty when there is none). An unknown keyword is ignored.
/// Errors are the parse errors of the original (the caller adds the "While parsing file" lines).
pub fn apply_commodity_subdirective(comm: CommId, keyword: &str, arg: &str) -> Out<()> {
    let comm = comm_base(comm);
    if arg.is_empty() && keyword != "nomarket" && keyword != "default" {
        return fail_msg(&format!("Commodity directive '{}' requires an argument", keyword));
    }
    match keyword {
        "alias" => {
            let mut alias = arg.trim().to_string();
            if alias.len() > 2 && alias.starts_with('"') && alias.ends_with('"') {
                alias = alias[1..alias.len() - 1].to_string();
            }
            with_pool(|p| {
                p.by_name.insert(alias, comm);
            });
        }
        "value" => {
            // the expression is parsed right away (which also creates the commodities it names)
            if let Err(e) = crate::expr::parse(arg) {
                return fail_expr(e);
            }
            EXTRAS.with(|e| {
                e.borrow_mut().value_exprs.insert(comm, arg.to_string());
            });
        }
        "format" => {
            let format = arg.trim();
            let (amt, used) = match Amount::parse(format, PARSE_NO_REDUCE) {
                Ok(x) => x,
                Err(m) => return fail_msg(&m),
            };
            let rest = format.get(used..).unwrap_or("");
            if let Some(trailing) = rest.split_whitespace().next() {
                return fail_msg(&format!("unexpected characters '{}' after commodity symbol in format directive", trailing));
            }
            if amt.comm != comm {
                return fail_msg(&format!(
                    "commodity directive symbol {} and format directive symbol {} should be the same",
                    comm_symbol(comm),
                    comm_symbol(amt.comm)
                ));
            }
            // a format directive is authoritative: it sets the precision exactly
            set_comm_precision(amt.comm, amt.prec);
            add_comm_flags(amt.comm, F_NO_MIGRATE);
        }
        "nomarket" => {
            add_comm_flags(comm, F_NOMARKET);
        }
        "default" => {
            with_pool(|p| p.default_comm = Some(comm));
        }
        "note" => {
            EXTRAS.with(|e| {
                e.borrow_mut().notes.insert(comm, arg.to_string());
            });
        }
        _ => {}
    }
    Ok(())
}

/// `D $1,000.00` default commodity: sets style (precision, flags) of the commodity of `a`.
/// `a` is the amount as parsed (parsing already taught the commodity its style); this makes it
/// the default commodity, known, and locks the style against later observation.
pub fn set_default_commodity(a: &Amount) -> Out<()> {
    let c = a.comm;
    if c == 0 {
        // bare `D 1.000,00`: the precision goes to the null commodity
        if a.prec > comm_precision(0) {
            set_comm_precision(0, a.prec);
        }
    }
    with_pool(|p| p.default_comm = Some(c));
    add_comm_flags(c, F_KNOWN);
    add_comm_flags(c, F_NO_MIGRATE);
    Ok(())
}

/// Does `ann` match the lot selector in `selector` (`{...}`, `[...]`, `(...)` as in `--lot-matching`)?
///
/// This is `commodity_pool_t::find_annotation_fuzzy`: an existing lot annotation `ann` matches a
/// looked-up one when they differ only in whether the price was calculated, and the prices are
/// equal once rounded to the smaller of their two precisions.
pub fn annotation_matches(ann: &Annotation, selector: &Annotation) -> bool {
    let (existing, details) = (ann, selector);
    let (dp, ep) = match (&details.price, &existing.price) {
        (Some(d), Some(e)) if d.has_commodity() && e.has_commodity() => (d, e),
        _ => return false,
    };
    let lookup_is_calc = details.flags & A_PRICE_CALCULATED != 0;
    if ep.comm != dp.comm {
        return false;
    }
    if existing.date != details.date || existing.tag != details.tag {
        return false;
    }
    if existing.value_expr != details.value_expr {
        return false;
    }
    if (existing.flags & A_PRICE_FIXATED) != (details.flags & A_PRICE_FIXATED) {
        return false;
    }
    if (existing.flags & A_PRICE_CALCULATED != 0) == lookup_is_calc {
        return false;
    }
    let min_prec = dp.prec.min(ep.prec) as i32;
    let mut rl = (**dp).clone();
    rl.roundto(min_prec);
    let mut re = (**ep).clone();
    re.roundto(min_prec);
    rl == re
}
