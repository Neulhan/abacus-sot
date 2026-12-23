#!/usr/bin/env bash
# 사용법: ./dev bash .scratch/diffcmds.sh <명령줄 파일>
# 파일의 각 줄은 abacus 인자들(셸 문법). 원본과 Rust 의 출력·종료 코드가 다르면 보인다.
cd /work/.scratch || exit 1
n=0; bad=0
while IFS= read -r line; do
  [ -z "$line" ] && continue
  [ -n "${2:-}" ] && line=${line//b.dat/$2}
  n=$((n+1))
  eval "/work/build/abacus $line" >o.out 2>o.err; oc=$?
  eval "/work/rust/target/release/abacus $line" >r.out 2>r.err; rc=$?
  if ! cmp -s o.out r.out || ! cmp -s o.err r.err || [ $oc != $rc ]; then
    bad=$((bad+1))
    echo "### DIFF: $line (code $oc vs $rc)"
    diff o.out r.out | head -${LINES_MAX:-6}
    diff o.err r.err | head -4
  fi
done <"$1"
echo "checked $n, differ $bad"
