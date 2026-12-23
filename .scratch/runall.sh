#!/usr/bin/env bash
# 모든 비교 묶음을 돌려 한 줄씩 보인다.
cd "$(dirname "$0")/.." || exit 1
for d in compare/cases sot/cases compare/full/*; do
  r=$(./dev bash compare/run.sh /work/rust/target/release/abacus "/work/$d" 2>&1 | tail -1)
  echo "$d: $r"
done
