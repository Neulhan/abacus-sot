cd /work/.scratch/cv
A=${A:-/work/build/abacus}
echo "--- plain"
$A -f j.dat convert d.csv --input-date-format "%m/%d/%Y"; echo "rc=$?"
echo "--- rich"
$A -f j.dat convert d.csv --input-date-format "%m/%d/%Y" --invert --account Assets:MyBank --rich-data --now=2012/01/13; echo "rc=$?"
echo "--- nojournal"
$A convert d.csv --input-date-format "%m/%d/%Y"; echo "rc=$?"
echo "--- nodateformat"
$A -f j.dat convert d.csv; echo "rc=$?"
echo "--- missing file"
$A -f j.dat convert nope.csv; echo "rc=$?"
echo "--- noarg"
$A -f j.dat convert; echo "rc=$?"
