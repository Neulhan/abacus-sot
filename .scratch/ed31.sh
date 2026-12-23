set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/                if !diff\.is_realzero\(\) \{\n                    out\.push\(RP \{\n                        post: usize::MAX,\n                        xact: r\.xact,/                if !diff.is_zero() {\n                    out.push(RP {\n                        post: usize::MAX,\n                        xact: r.xact,/' $f
