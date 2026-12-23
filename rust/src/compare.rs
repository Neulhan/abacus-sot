// compare.cc: ordering of values used by --sort and sort_by expressions.
use crate::amount::commodity_order;
use crate::err::*;
use crate::value::Value;
use std::cmp::Ordering;

/// `(a < b, a > b)` as the original evaluates the two operators for one sort key.
/// Balances are never compared. Two amounts of different commodities are "less" by
/// commodity order (and "greater" likewise); equal commodities compare by quantity.
pub fn lt_gt(a: &Value, b: &Value) -> Result<(bool, bool), String> {
    if matches!(a, Value::Balance(_)) || matches!(b, Value::Balance(_)) {
        return Ok((false, false));
    }
    if let (Value::Amount(x), Value::Amount(y)) = (a, b) {
        if x.has_commodity() && y.has_commodity() && x.comm != y.comm {
            let o = commodity_order(x, y);
            return Ok((o == Ordering::Less, o == Ordering::Greater));
        }
    }
    match a.compare(b)? {
        Ordering::Less => Ok((true, false)),
        Ordering::Greater => Ok((false, true)),
        Ordering::Equal => Ok((false, false)),
    }
}

/// Total order of two sort keys, with `descending` per key. Matches the original comparison.
///
/// Keys are compared left to right; the first key that is not equal decides. A key whose
/// value is a balance on either side is skipped (balances have no natural order).
/// `descending` flips that key's result.
pub fn compare_keys(a: &[(Value, bool)], b: &[(Value, bool)]) -> Out<Ordering> {
    for ((lv, linv), (rv, _)) in a.iter().zip(b.iter()) {
        let (lt, gt) = match lt_gt(lv, rv) {
            Ok(x) => x,
            Err(e) => return fail_msg(&e),
        };
        if lt {
            return Ok(if *linv { Ordering::Greater } else { Ordering::Less });
        } else if gt {
            return Ok(if *linv { Ordering::Less } else { Ordering::Greater });
        }
    }
    Ok(Ordering::Equal)
}
