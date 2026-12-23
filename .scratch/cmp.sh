#!/usr/bin/env bash
# runs inside docker: cmp.sh <journal> args...   -> diff of original vs rust (stdout, stderr, code)
J=$1; shift
cd /work/.scratch
env -i TZ=UTC HOME=/tmp /work/build/abacus -f "$J" "$@" >/tmp/o.out 2>/tmp/o.err; echo $? >/tmp/o.code
env -i TZ=UTC HOME=/tmp /work/rust/target/release/abacus -f "$J" "$@" >/tmp/r.out 2>/tmp/r.err; echo $? >/tmp/r.code
ok=1
for k in out err code; do
  if ! cmp -s /tmp/o.$k /tmp/r.$k; then ok=0; echo "== DIFF $k (< orig, > rust)"; diff /tmp/o.$k /tmp/r.$k | head -${LINES_MAX:-25}; fi
done
[ $ok = 1 ] && echo "SAME ($(wc -l </tmp/o.out) lines, code $(cat /tmp/o.code))"
if [ -n "$SHOW" ]; then echo "--- orig out"; head -${SHOW} /tmp/o.out; echo "--- orig err"; head -5 /tmp/o.err; fi
