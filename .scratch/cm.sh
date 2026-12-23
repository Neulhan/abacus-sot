cd /work/.scratch
A=${A:-/work/build/abacus}
echo "== commodities"; $A -f sel.dat commodities
echo "== commodities tl"; $A -f tl.dat commodities
echo "== stats"; $A -f sel.dat stats | head -20
echo "== eval"; $A eval '1h' 2>&1; $A eval '90m' 2>&1; $A eval '3600s' 2>&1; $A eval '1.5h + 30m' 2>&1
printf '2024/01/01 x\n    A   90m\n    B\n' > /tmp/h.dat
echo "== bal 90m"; $A -f /tmp/h.dat bal 2>&1; $A -f /tmp/h.dat reg 2>&1; $A -f /tmp/h.dat print 2>&1
printf '2024/01/01 x\n    A   7200s\n    B   1h\n    C   -1.5h\n    D\n' > /tmp/h2.dat
echo "== h2"; $A -f /tmp/h2.dat bal 2>&1; $A -f /tmp/h2.dat reg 2>&1; $A -f /tmp/h2.dat bal --base 2>&1
