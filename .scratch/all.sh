#!/usr/bin/env bash
# inside docker: run every compare directory, print failures + totals
R=/work/rust/target/release/abacus
for d in /work/compare/cases /work/sot/cases /work/compare/full/*; do
  res=$(bash /work/compare/run.sh $R $d 2>&1 | tail -40)
  echo "$(basename $d): $(echo "$res" | tail -1)"
  echo "$res" | grep '^FAIL' | head -${FAILS:-5}
done
