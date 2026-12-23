set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/fn register_grouped\(ctx: &Ctx, rps: Vec<RP>, expr_text: &str\) -> Out<String> \{\n/pub fn split_groups(ctx: &Ctx, rps: Vec<RP>, expr_text: &str) -> Out<Vec<(Value, Vec<RP>)>> {\n/; s/(            groups\.insert\(at, \(key, vec!\[r\]\)\);\n        \}\n    \}\n)(    let mut out = String::new\(\);\n    let mut first_title = true;\n    for \(key, grp\) in groups \{)/$1    Ok(groups)\n}\n\nfn register_grouped(ctx: &Ctx, rps: Vec<RP>, expr_text: &str) -> Out<String> {\n    let groups = split_groups(ctx, rps, expr_text)?;\n$2/' $f
