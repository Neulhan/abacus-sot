#!/usr/bin/env bash
# d.sh <journal> <args...>  : show diff original vs rust
cd /work/.scratch
A=/work/build/abacus
R=/work/rust/target/release/abacus
j=$1; shift
$A -f $j --now=2024/06/15 "$@" > /tmp/o.txt 2>&1; echo "rc=$?" >> /tmp/o.txt
$R -f $j --now=2024/06/15 "$@" > /tmp/r.txt 2>&1; echo "rc=$?" >> /tmp/r.txt
diff /tmp/o.txt /tmp/r.txt | head -${LINES_MAX:-14}
