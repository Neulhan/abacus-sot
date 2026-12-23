set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/fn render_register_inner\(ctx: &Ctx, rps: Vec<RP>, j: &Journal, o: &crate::opts::Opts\) -> Out<String> \{\n/fn render_register_inner(ctx: &Ctx, rps: Vec<RP>, j: &Journal, o: &crate::opts::Opts) -> Out<String> {\n    crate::balance::set_print_empty(o.has("empty"));\n    let r = render_register_inner2(ctx, rps, j, o);\n    crate::balance::set_print_empty(false);\n    r\n}\n\nfn render_register_inner2(ctx: &Ctx, rps: Vec<RP>, j: &Journal, o: &crate::opts::Opts) -> Out<String> {\n/' $f
