cd /work/scratch
S=${1:-p2.sh}
A=/work/build/abacus bash $S > /tmp/o.txt 2>&1
A=/work/rust/target/release/abacus bash $S > /tmp/r.txt 2>&1
sed -i 's#/work/build/abacus#ABACUS#; s#/work/rust/target/release/abacus#ABACUS#' /tmp/o.txt /tmp/r.txt
diff /tmp/o.txt /tmp/r.txt | head -${N:-120}
