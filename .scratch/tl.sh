cd /work/.scratch
A=${A:-/work/build/abacus}
for c in "print" "bal" "reg" "bal -E" "reg --daily" "print --raw" "bal --flat Proj:Dev" "csv" "reg -V" "equity"; do
  echo "== $c"; $A -f tl.dat $c 2>&1 | head -16
done
