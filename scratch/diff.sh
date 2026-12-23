#!/usr/bin/env bash
# usage (inside ./dev): bash scratch/diff.sh FILE [extra abacus options...]
# FILE has one expression per line; each is run through `eval` on the original and on the Rust build.
file=$1
shift
orig=/work/build/abacus
rust=/work/rust/target/release/abacus
n=0
bad=0
while IFS= read -r line || [ -n "$line" ]; do
  [ -z "$line" ] && continue
  n=$((n + 1))
  o=$(cd /tmp && "$orig" "$@" eval "$line" 2>&1 | head -n 12; echo "rc=${PIPESTATUS[0]}")
  r=$(cd /tmp && "$rust" "$@" eval "$line" 2>&1 | head -n 12; echo "rc=${PIPESTATUS[0]}")
  if [ "$o" != "$r" ]; then
    bad=$((bad + 1))
    echo "=== DIFF: $line"
    echo "--- orig"
    echo "$o"
    echo "--- rust"
    echo "$r"
  fi
done <"$file"
echo "same $((n - bad))/$n"
