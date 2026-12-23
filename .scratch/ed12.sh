set -e
perl -0pi -e 's/^fn print_title/pub(crate) fn print_title/m' /work/rust/src/cmd/select.rs
perl -0pi -e 's/    rps = apply_related\(ctx, rps\);\n    DEFER_TAIL/    rps = apply_related(ctx, rps);\n    if let Some(g) = o.get("group_by") {\n        return register_grouped(ctx, rps, g);\n    }\n    DEFER_TAIL/' /work/rust/src/cmds.rs
cat >> /work/rust/src/cmds.rs <<'EOT'

/// `--group-by EXPR` (post_splitter): the posts are bucketed by the value of the expression,
/// buckets in value order; every bucket goes through the rest of the chain on its own.
fn register_grouped(ctx: &Ctx, rps: Vec<RP>, expr_text: &str) -> Out<String> {
    let j = ctx.j;
    let node = parse_expr_full(expr_text)?;
    let mut groups: Vec<(Value, Vec<RP>)> = vec![];
    for r in rps {
        if r.post >= j.posts.len() {
            continue;
        }
        let key = {
            let sc = crate::report::PostScope { j, p: &j.posts[r.post], date: r.date, depth: None };
            match expr::evaluate(&node, &sc) {
                Ok(v) => v,
                Err(e) => return fail_expr(e),
            }
        };
        if key.is_null() {
            continue;
        }
        let mut at = groups.len();
        let mut found = false;
        for (idx, (k, _)) in groups.iter().enumerate() {
            let (lt, gt) = crate::compare::lt_gt(&key, k).unwrap_or((false, false));
            if !lt && !gt {
                at = idx;
                found = true;
                break;
            }
            if lt {
                at = idx;
                break;
            }
        }
        if found {
            groups[at].1.push(r);
        } else {
            groups.insert(at, (key, vec![r]));
        }
    }
    let mut out = String::new();
    let mut first_title = true;
    for (key, grp) in groups {
        DEFER_TAIL.with(|d| d.set(true));
        let rest = register_rest(ctx, grp);
        DEFER_TAIL.with(|d| d.set(false));
        let text = render_register(ctx, rest?)?;
        if text.is_empty() {
            continue;
        }
        crate::cmd::select::print_title(ctx.o, &mut out, &mut first_title, &key.print(-1, -1, false));
        out.push_str(&text);
    }
    Ok(out)
}
EOT
