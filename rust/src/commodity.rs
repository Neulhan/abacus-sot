// commodity.cc / annotate.cc: commodity display style, `commodity` directive details, lot annotations.
use crate::amount::*;
use crate::err::*;

/// Apply a `commodity X` sub-directive: `format`, `nomarket`, `note`, `default`, `alias`, `value`.
pub fn apply_commodity_subdirective(_comm: CommId, _keyword: &str, _arg: &str) -> Out<()> {
    not_yet("commodity::apply_commodity_subdirective")
}

/// `D $1,000.00` default commodity: sets style (precision, flags) of the commodity of `a`.
pub fn set_default_commodity(_a: &Amount) -> Out<()> {
    not_yet("commodity::set_default_commodity")
}

/// Does `ann` match the lot selector in `selector` (`{...}`, `[...]`, `(...)` as in `--lot-matching`)?
pub fn annotation_matches(_ann: &Annotation, _selector: &Annotation) -> bool {
    false
}
