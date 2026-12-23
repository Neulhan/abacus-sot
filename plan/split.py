import os
os.chdir('/Users/neulhan/sot-hackathon/work/plan-1/rust/src')
r = open('report.rs').read().split('\n')
v = open('value.rs').read().split('\n')
q = ['// Query language: parsing of report query words and per-post matching.',
     'use crate::journal::*;', 'use crate::regex::Regex;', '']
q += [l.replace('fn q_match', 'pub fn q_match', 1) if l.startswith('fn q_match') else l for l in r[32:144]]
open('query.rs', 'w').write('\n'.join(q) + '\n')
r2 = r[:30] + ['pub use crate::query::*;', ''] + r[144:]
open('report.rs', 'w').write('\n'.join(r2))
b = ['// Balance: multi-commodity amount set.', 'use crate::amount::*;', 'use crate::times::*;',
     'use std::cmp::Ordering;', '', 'pub type Res<T> = Result<T, String>;', ''] + v[7:145]
open('balance.rs', 'w').write('\n'.join(b) + '\n')
v2 = v[:5] + ['pub use crate::balance::*;', ''] + v[5:7] + v[145:]
open('value.rs', 'w').write('\n'.join(v2))
