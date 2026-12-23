cd /work/.scratch
A=${A:-/work/build/abacus}
$A -f tl.dat pricemap
printf '2024/01/01 x\n    A   90m\n    B   2 EUR\n    C  -2 EUR\n    D\n' > /tmp/h3.dat
$A -f /tmp/h3.dat pricemap
$A -f /tmp/h3.dat commodities
$A -f /tmp/h3.dat bal
