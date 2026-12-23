// `tags` (output.cc report_tags): every metadata tag of the selected posts and their transactions
use crate::err::*;
use crate::report::{collect, Ctx};
use std::collections::BTreeMap;

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let j = ctx.j;
    let o = ctx.o;
    let rps = collect(ctx, args, false)?;
    let values = o.has("values");
    let mut tags: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
    let mut gather = |list: &[(String, String)]| {
        for (k, v) in list {
            let mut t = k.clone();
            if values && !v.is_empty() {
                t.push_str(": ");
                t.push_str(v);
            }
            *tags.entry(t.into_bytes()).or_insert(0) += 1;
        }
    };
    for r in &rps {
        let p = &j.posts[r.post];
        gather(&j.xacts[p.xact].tags);
        gather(&p.tags);
    }
    for (t, n) in tags {
        if o.has("count") {
            out.push_str(&format!("{} ", n));
        }
        out.push_str(&String::from_utf8_lossy(&t));
        out.push('\n');
    }
    Ok(())
}
