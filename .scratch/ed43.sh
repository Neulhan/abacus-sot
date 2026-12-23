set -e
perl -0pi -e 's/\(x\.payee\.clone\(\), x\.code\.clone\(\), if p\.note\.is_empty\(\)/(crate::scope::post_payee(j, r.post), x.code.clone(), if p.note.is_empty()/' /work/rust/src/cmds.rs
