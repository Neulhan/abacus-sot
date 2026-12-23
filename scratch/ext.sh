cd /work/src
for f in global.cc session.cc report.cc; do
  echo "== $f"
  grep -o "OPT[A-Z_]*([a-z_0-9, ]*)" $f | tr '\n' ' '
  echo
done
