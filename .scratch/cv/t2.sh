cd /work/.scratch/cv
A=${A:-/work/build/abacus}
$A -f j.dat convert d4.csv; echo "rc=$?"
