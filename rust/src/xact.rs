// xact.cc: transaction finalization (balancing, inferred amount, costs), automated and periodic xacts.
use crate::err::*;
use crate::journal::*;

/// Balance transaction `xi` (fill the one missing amount, check it sums to zero, compute costs).
/// Err text is the full "While ...\nError: ..." message minus file/line prefix, which the parser adds.
pub fn finalize_xact(_j: &mut Journal, _xi: usize) -> Result<(), String> {
    Err("아직 안 됨: xact::finalize_xact".to_string())
}

/// Apply every automated xact of `j` that matches post `p` of xact `xi`; returns indexes of new posts.
pub fn apply_automated(_j: &mut Journal, _xi: usize) -> Result<Vec<usize>, String> {
    Err("아직 안 됨: xact::apply_automated".to_string())
}

/// Dates of the generated occurrences of a periodic xact (`~ monthly`) within [from, to).
pub fn period_occurrences(_px: &PeriodXact, _from: crate::times::Date, _to: crate::times::Date) -> Result<Vec<crate::times::Date>, String> {
    Err("아직 안 됨: xact::period_occurrences".to_string())
}
