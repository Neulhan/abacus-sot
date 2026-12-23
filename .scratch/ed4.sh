set -e
perl -0pi -e 's/market_value\(&base, None, None\)/market_value(&base, None, if o.has("period") || o.has("monthly") || o.has("weekly") || o.has("yearly") || o.has("quarterly") || o.has("daily") { Some(post_date(ctx.j, o, p)) } else { None })/' /work/rust/src/report.rs
