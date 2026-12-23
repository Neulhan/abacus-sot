set -e
perl -0pi -e 's/    if \(ctx\.o\.has\("market"\) \|\| ctx\.o\.has\("exchange"\)\) && !ctx\.o\.has\("period"\) \{\n        rps = crate::cmds::revalue_rows\(ctx, rps\);\n    \}\n/    rps = crate::cmds::register_rest(ctx, rps)?;\n/' /work/rust/src/cmd/print.rs
