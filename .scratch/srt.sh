cd /work/.scratch
for s in amount -amount; do
  echo "=== sort $s"
  ${A:-/work/build/abacus} -f srt.dat reg --sort "$s" Assets 2>&1 | head -20
done
