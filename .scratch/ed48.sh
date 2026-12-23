set -e
f=/work/rust/src/cmd/balance.rs
perl -0pi -e 's/if mode == Mode::Plain && bflags == 0 && unrealized_applies\(o\)/if mode != Mode::Budget \&\& bflags == 0 \&\& unrealized_applies(o)/; s/        p\.generated = true;\n        p\.tags\.clear\(\);/        p.generated = true;\n        p.state = Some(State::Uncleared);\n        p.tags.clear();/' $f
