set -e
perl -0pi -e 's/fn rounding_enabled\(o: &Opts\)/fn rounding_enabled(o: &crate::opts::Opts)/' /work/rust/src/cmds.rs
