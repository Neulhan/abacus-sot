// compare.cc: ordering of values used by --sort and sort_by expressions.
use crate::err::*;
use crate::value::Value;
use std::cmp::Ordering;

/// Total order of two sort keys, with `descending` per key. Matches the original comparison.
///
/// Keys are compared left to right; the first key that is not equal decides. A key whose
/// value is a balance on either side is skipped (balances have no natural order).
/// `descending` flips that key's result.
pub fn compare_keys(a: &[(Value, bool)], b: &[(Value, bool)]) -> Out<Ordering> {
    for ((lv, linv), (rv, _)) in a.iter().zip(b.iter()) {
        if matches!(lv, Value::Balance(_)) || matches!(rv, Value::Balance(_)) {
            continue;
        }
        let o = match lv.compare(rv) {
            Ok(o) => o,
            Err(e) => return fail_msg(&e),
        };
        match o {
            Ordering::Less => return Ok(if *linv { Ordering::Greater } else { Ordering::Less }),
            Ordering::Greater => return Ok(if *linv { Ordering::Less } else { Ordering::Greater }),
            Ordering::Equal => {}
        }
    }
    Ok(Ordering::Equal)
}
