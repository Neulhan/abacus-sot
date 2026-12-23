set -e
f=/work/rust/src/cmds.rs
perl -0pi -e 's/    if let Some\(p\) = ctx\.o\.get\("period"\) \{\n        if let Some\(e\) = parse_period\(p\)\.ok\(\)\.and_then\(\|iv\| iv\.range_end\(\)\) \{\n            terminus = e;\n        \}\n    \}\n//' $f
