// `stats`, `stat` (stats.cc)
use crate::err::*;
use crate::filters::chain::chain_post_handlers;
use crate::filters::iterators::journal_posts;
use crate::filters::{feed, Handler, PostHandler};
use crate::journal::State;
use crate::report::{Ctx, RP};
use crate::times::*;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

#[derive(Default)]
struct Stats {
    posts_count: usize,
    cleared: usize,
    earliest: Option<Date>,
    latest: Option<Date>,
    latest_past: Option<Date>,
    last7: usize,
    last30: usize,
    this_month: usize,
    files: BTreeSet<String>,
    accounts: BTreeSet<String>,
    payees: BTreeSet<String>,
}

fn update(st: &mut Stats, ctx: &Ctx, p: &RP, today: Date) {
    let j = ctx.j;
    let post = &j.posts[p.post];
    let xact = &j.xacts[post.xact];
    st.posts_count += 1;
    let path = post.ext.pos.as_ref().or(xact.ext.pos.as_ref()).map(|s| s.path.clone());
    if let Some(path) = path {
        if !path.is_empty() {
            st.files.insert(path);
        }
    }
    let date = p.date;
    if date <= today {
        let (ty, tm, _) = today.ymd();
        let (dy, dm, _) = date.ymd();
        if dy == ty && dm == tm {
            st.this_month += 1;
        }
        let diff = today.0 - date.0;
        if diff <= 30 {
            st.last30 += 1;
        }
        if diff <= 7 {
            st.last7 += 1;
        }
        if st.latest_past.map_or(true, |x| date > x) {
            st.latest_past = Some(date);
        }
    }
    if st.earliest.map_or(true, |x| date < x) {
        st.earliest = Some(date);
    }
    if st.latest.map_or(true, |x| date > x) {
        st.latest = Some(date);
    }
    if post.state.unwrap_or(xact.state) == State::Cleared {
        st.cleared += 1;
    }
    st.accounts.insert(j.accounts[post.account].full.clone());
    let payee = post
        .tags
        .iter()
        .chain(xact.tags.iter())
        .find(|(k, _)| k == "Payee")
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| xact.payee.clone());
    st.payees.insert(payee);
}

struct StatsHandler<'a> {
    ctx: &'a Ctx<'a>,
    st: Rc<RefCell<Stats>>,
    today: Date,
}

impl<'a> PostHandler for StatsHandler<'a> {
    fn post(&mut self, p: RP) -> Out<()> {
        update(&mut self.st.borrow_mut(), self.ctx, &p, self.today);
        Ok(())
    }
}

fn is_not_yet(f: &Failure) -> bool {
    let Failure::Msg(m) = f;
    m.starts_with("Error: 아직 안 됨")
}

pub fn run(ctx: &Ctx, _args: &[String], out: &mut String) -> Out<()> {
    let today = today();
    let st = Rc::new(RefCell::new(Stats::default()));
    // Preferred path: the real posting iterator and filter chain. Until those exist,
    // fall back to the plain collector.
    let via_chain = (|| -> Out<()> {
        let posts = journal_posts(ctx)?;
        let base: Handler = Box::new(StatsHandler { ctx, st: st.clone(), today });
        let mut h = chain_post_handlers(ctx, base, false)?;
        feed(h.as_mut(), posts)
    })();
    match via_chain {
        Ok(()) => {}
        Err(f) if is_not_yet(&f) => {
            *st.borrow_mut() = Stats::default();
            let posts = crate::report::collect(ctx, _args, true)?;
            let mut h = StatsHandler { ctx, st: st.clone(), today };
            for p in posts {
                h.post(p)?;
            }
        }
        Err(f) => return Err(f),
    }
    let mut s = st.borrow_mut();
    let (earliest, latest) = match (s.earliest, s.latest) {
        (Some(a), Some(b)) => (a, b),
        _ => return Ok(()),
    };
    if s.files.is_empty() {
        // Posts carry no source position yet: fall back to the files given with -f.
        let cwd = std::env::current_dir().unwrap_or_default();
        for f in &ctx.o.files {
            if f != "-" {
                let p = if f.starts_with('/') { std::path::PathBuf::from(f) } else { cwd.join(f) };
                s.files.insert(p.to_string_lossy().to_string());
            }
        }
    }
    let fmt = crate::cmds::date_format(ctx);
    let days = (latest.0 - earliest.0) as i64 + 1;
    out.push_str(&format!(
        "Time period: {} to {} ({} days)\n\n",
        strftime(&fmt, earliest, 0),
        strftime(&fmt, latest, 0),
        days
    ));
    out.push_str("  Files these postings came from:\n");
    for f in &s.files {
        out.push_str(&format!("    {}\n", f));
    }
    out.push('\n');
    out.push_str(&format!("  Unique payees:          {:>6}\n", s.payees.len()));
    out.push_str(&format!("  Unique accounts:        {:>6}\n", s.accounts.len()));
    out.push('\n');
    out.push_str(&format!(
        "  Number of postings:     {:>6} ({} per day)\n",
        s.posts_count,
        super::generate::fmt_g(s.posts_count as f64 / days as f64, 2)
    ));
    out.push_str(&format!("  Uncleared postings:     {:>6}\n", s.posts_count - s.cleared));
    out.push('\n');
    let last = s.latest_past.unwrap_or(latest);
    out.push_str(&format!("  Days since last post:   {:>6}\n", today.0 - last.0));
    out.push_str(&format!("  Posts in last 7 days:   {:>6}\n", s.last7));
    out.push_str(&format!("  Posts in last 30 days:  {:>6}\n", s.last30));
    out.push_str(&format!("  Posts seen this month:  {:>6}\n", s.this_month));
    Ok(())
}
