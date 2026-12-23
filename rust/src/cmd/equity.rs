// `equity` (filters.cc posts_as_equity, printed with the print formatter)
use crate::amount::*;
use crate::cmd::print::print_xact_with;
use crate::err::*;
use crate::journal::*;
use crate::report::{collect, lot_keep, value_of_post_with, Ctx};
use crate::times::*;
use crate::value::*;

pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()> {
    let j = ctx.j;
    let o = ctx.o;
    let mut rps = collect(ctx, args, false)?;
    rps = crate::cmds::finish_register(ctx, rps)?;
    if rps.is_empty() {
        return Ok(());
    }
    // the equity filter sits before any valuation; --invert is applied by value_of_post_with
    let mut o2 = o.clone();
    for k in ["market", "exchange", "historical"] {
        o2.map.remove(k);
    }
    let vctx = Ctx { j, o: &o2 };
    let (kp, kd, kt) = lot_keep(o);
    // values per (account name, virtual kind), in name order
    let mut vals: Vec<(String, usize, u8, Balance)> = vec![];
    let mut finish: Option<Date> = None;
    for r in &rps {
        let p = &j.posts[r.post];
        if finish.map_or(true, |f| r.date > f) {
            finish = Some(r.date);
        }
        let a = value_of_post_with(&vctx, p, Some((true, true, true)));
        let name = j.accounts[p.account].full.clone();
        match vals.iter_mut().find(|v| v.0 == name && v.2 == p.virt) {
            Some(v) => {
                let _ = v.3.add_amount(&a);
            }
            None => {
                let mut b = Balance::new();
                let _ = b.add_amount(&a);
                vals.push((name, p.account, p.virt, b));
            }
        }
    }
    vals.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
    let mut nj = j.clone();
    let xi = nj.xacts.len();
    let bal_acct = nj.find_account("Equity:Opening Balances", false);
    let mut post_ids = vec![];
    let mut total = Balance::new();
    let mut mk = |nj: &mut Journal, acct: usize, amt: Amount, virt: u8| {
        let pid = nj.posts.len();
        nj.posts.push(Post {
            xact: xi,
            account: acct,
            amount: Some(amt),
            cost: None,
            state: None,
            virt,
            date: None,
            aux: None,
            note: String::new(),
            tags: vec![],
            generated: true,
            cost_calculated: false,
            ext: PostExt::default(),
        });
        post_ids.push(pid);
    };
    for (_, acct, virt, bal) in &vals {
        let v = bal.strip_with(kp, kd, kt);
        if !v.is_zero() {
            for a in v.sorted() {
                if !a.is_zero() {
                    mk(&mut nj, *acct, a.clone(), *virt);
                }
            }
        }
        if *virt != 1 {
            let _ = total.add_balance(&v);
        }
    }
    if !total.is_zero() {
        for a in total.sorted() {
            if !a.is_zero() {
                mk(&mut nj, bal_acct, a.neg(), 0);
            }
        }
    }
    nj.xacts.push(Xact {
        date: finish.unwrap(),
        aux: None,
        state: State::Uncleared,
        code: String::new(),
        payee: "Opening Balances".to_string(),
        note: String::new(),
        tags: vec![],
        posts: post_ids,
        ext: XactExt::default(),
    });
    let nctx = Ctx { j: &nj, o };
    print_xact_with(&nctx, xi, out, true)
}
