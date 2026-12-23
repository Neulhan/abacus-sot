#!/bin/bash
# usage: scratch/ev.sh [-r] expr...   run original (or rust with -r) eval on each expression
cd "$(dirname "$0")/.."
BIN=build/abacus
if [ "$1" = "-r" ]; then BIN=rust/target/release/abacus; shift; fi
for e in "$@"; do
  echo "## $e"
  ./dev $BIN eval "$e" 2>&1
  echo "[rc=$?]"
done
