set -e
perl -0pi -e 's/r\.acct_name = Some\("<Total>"\.to_string\(\)\);/r.acct_name = Some(format!("<Total>\\0{}", j.xacts[r.xact].payee));/' /work/rust/src/cmds.rs
