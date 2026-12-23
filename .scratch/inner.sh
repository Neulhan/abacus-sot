#!/usr/bin/env bash
# 컨테이너 안에서: 모든 compare/full/* 묶음을 돌려 통과 수와 실패 항목을 보인다.
cd /work || exit 1
for d in compare/full/*; do
  r=$(bash compare/run.sh /work/rust/target/release/abacus "/work/$d" 2>&1)
  echo "$d: $(echo "$r" | tail -1)"
  echo "$r" | grep '^FAIL' | head -5
done
