set -e
f=/work/rust/src/cmd/select.rs
perl -0pi -e 's/(        let mut shown: Vec<\(RP, Value\)> = vec!\[\];\n        for \(r, t\) in rows \{\n            let mut keep = true;\n)/$1            \/\/ display_filter_posts: a posting whose display amount is zero stays out unless --empty\n            if !o.has("empty") \&\& r.amount.to_balance().map_or(false, |b| b.is_zero()) {\n                keep = false;\n            }\n/' $f
