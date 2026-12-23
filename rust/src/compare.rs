// compare.cc: ordering of values used by --sort and sort_by expressions.
use crate::err::*;
use crate::value::Value;
use std::cmp::Ordering;

/// Total order of two sort keys, with `descending` per key. Matches the original comparison.
pub fn compare_keys(_a: &[(Value, bool)], _b: &[(Value, bool)]) -> Out<Ordering> {
    not_yet("compare::compare_keys")
}
