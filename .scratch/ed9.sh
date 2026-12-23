set -e
perl -0pi -e 's/        if !xacts\.contains\(&r\.xact\) \{/        if ctx.o.has("pivot") || !xacts.contains(&r.xact) {/' /work/rust/src/cmd/print.rs
