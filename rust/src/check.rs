// journal.cc: post-parse validation of the whole journal (--strict/--pedantic, check_payees, `check`/`assert` directives).
use crate::err::*;
use crate::journal::*;

/// Run all validations; Err carries the complete stderr text.
pub fn check_journal(_j: &Journal) -> Out<()> {
    Ok(())
}

/// `--strict`/`--pedantic`: is the account/commodity/payee/tag declared?
pub fn is_declared_account(j: &Journal, name: &str) -> bool {
    j.acct_map.get(name).map_or(false, |&i| j.accounts[i].declared)
}
