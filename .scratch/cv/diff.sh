# usage: diff.sh script.sh   — run script with original and rust, diff outputs
S=$1
A=/work/build/abacus bash /work/.scratch/cv/$S > /tmp/o.txt 2>&1
A=/work/rust/target/release/abacus bash /work/.scratch/cv/$S > /tmp/r.txt 2>&1
diff /tmp/o.txt /tmp/r.txt && echo SAME
