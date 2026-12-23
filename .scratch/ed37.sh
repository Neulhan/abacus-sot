set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/for &pt in pdates\.iter\(\)\.filter\(\|&&x\| x > pd && x <= terminus\) \{/let mut pts: Vec<Date> = pdates.iter().copied().filter(|\&x| x > pd \&\& x <= terminus).collect();\n            if pts.last() != Some(\&terminus) \&\& terminus > pd {\n                pts.push(terminus);\n            }\n            for pt in pts {/' $f
