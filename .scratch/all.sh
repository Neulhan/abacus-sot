cd /work
for d in compare/full/*/; do
  n=${d%/}
  printf '%s ' "$n"
  bash compare/run.sh /work/rust/target/release/abacus /work/$n 2>&1 | tail -3 | tr '\n' ' '
  echo
done
