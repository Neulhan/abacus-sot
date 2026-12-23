set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/\(o\.has\("market"\) \|\| o\.has\("exchange"\)\) && !o\.has\("period"\)/(o.has("market") || o.has("exchange") || o.has("gain")) \&\& !o.has("period")/' $f
perl -0pi -e 's/market_value\(&a, None, Some\(post_date\(ctx\.j, o, p\)\)\)/X/' /work/rust/src/report.rs
perl -0pi -e 's/market_value\(&base, None, Some\(post_date\(ctx\.j, o, p\)\)\)/market_value(&base, None, None)/' /work/rust/src/report.rs
