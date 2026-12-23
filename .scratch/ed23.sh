set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/            TRUE_TOTALS\.with\(\|m\| m\.borrow_mut\(\)\.insert\(r\.post, t\)\);\n        \}\n        let _ = last_val\.add_balance\(&vb\);\n/            TRUE_TOTALS.with(|m| m.borrow_mut().insert(r.post, t.clone()));\n            last_val = t;\n        }\n/' $f
