set -e
perl -0pi -e 's/(    let count = x\.posts\.len\(\);\n    let mut account_width)/    if o.has("pivot") {\n        \/\/ transfer_details: the temporary transaction of a pivoted posting owns no postings\n        return Ok(());\n    }\n$1/' /work/rust/src/cmd/print.rs
