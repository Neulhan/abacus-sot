// pool.cc / history.cc: price history and conversion between commodities.
use crate::amount::*;
use crate::err::*;
use crate::times::*;

/// Latest price of `comm` known at `when` (None = latest of all), in terms of `in_terms_of` if given.
pub fn price_at(_comm: CommId, _when: Option<DateTime>, _in_terms_of: Option<CommId>) -> Out<Option<(DateTime, Amount)>> {
    not_yet("pool::price_at")
}

/// Convert `a` to `target` (or to the home commodity when None) using prices at `when`.
pub fn exchange(_a: &Amount, _target: Option<CommId>, _when: Option<DateTime>) -> Out<Amount> {
    not_yet("pool::exchange")
}

/// Read a price-db file (`--price-db`): `P` lines only.
pub fn load_price_db(_path: &str) -> Out<()> {
    not_yet("pool::load_price_db")
}

/// All known (commodity, date, price) triples sorted for `prices`/`pricedb` output.
pub fn all_prices() -> Vec<(CommId, DateTime, Amount)> {
    vec![]
}
