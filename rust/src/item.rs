// item.cc / metadata.cc: tags and metadata on xacts and posts, state flags, dates of an item.
use crate::err::*;
use crate::journal::*;
use crate::times::Date;

/// Parse `; :tag1:tag2: key: value` note text into (tag, value) pairs (appended to `out`).
pub fn parse_note_tags(_note: &str, _out: &mut Vec<(String, String)>) {}

/// Value of tag `name` for post `p`, falling back to its xact. `inherit=false` = post only.
pub fn get_tag(_j: &Journal, _p: usize, _name: &str, _inherit: bool) -> Option<String> {
    None
}

/// `true` if the post or its xact has tag `name`.
pub fn has_tag(_j: &Journal, _p: usize, _name: &str) -> bool {
    false
}

/// Effective date of a post: its own date, else its xact's (or the auxiliary date with `--aux-date`).
pub fn post_effective_date(_j: &Journal, _p: usize, _aux: bool) -> Out<Date> {
    not_yet("item::post_effective_date")
}

/// State of a post: its own, else its xact's.
pub fn post_state(_j: &Journal, _p: usize) -> State {
    State::Uncleared
}
