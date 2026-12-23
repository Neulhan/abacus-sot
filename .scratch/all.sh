cd /work/.scratch
for f in t2 t3 t4 t5 t6 t7 t8 t9 t10 t11 t12; do
  [ -f $f.txt ] || continue
  echo "== $f"; bash diffcmds.sh /work/.scratch/$f.txt 2>&1 | grep -E "^###|checked"
done
