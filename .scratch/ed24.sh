set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/TRUE_TOTALS\.with\(\|m\| m\.borrow\(\)\.get\(&r\.post\)\.cloned\(\)\)/TRUE_TOTALS.with(|m| m.borrow().get(if r.post == usize::MAX { &r.xact } else { &r.post }).cloned())/; s/(                if !diff\.is_zero\(\) \{\n                    counter \+= 1;\n)/$1                    TRUE_TOTALS.with(|m| m.borrow_mut().insert(usize::MAX - 10 - counter, now.clone()));\n/' $f
