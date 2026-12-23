set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/        let _ = r\.add_amount\(&a\.rounded\(\)\);/        let mut x = a.clone();\n        let d = x.display_precision();\n        x.roundto(d as i32);\n        x.keep = false;\n        let _ = r.add_amount(\&x);/; s/        if std::env::var\("ABDBG"\)\.is_ok\(\) \{\n.*?\n        \}\n//s' $f
