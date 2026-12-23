set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/(    let rps = display_filter\(ctx, rps\)\?;\n    let rps = finish_register_tail\(ctx, rps\)\?;\n    let mut rps = rps;)/    let rps = if rounding_enabled(o) { add_rounding(j, rps) } else { rps };\n$1/' $f
