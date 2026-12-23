set -e
perl -0pi -e 's/Ok\(v\) => ks\.push\(\(v, \*inv\)\),/Ok(v) => ks.push((v.simplify(), *inv)),/' /work/rust/src/cmds.rs
