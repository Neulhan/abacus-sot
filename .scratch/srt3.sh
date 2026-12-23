cd /work/sot/cases/reg-sort-amount
A=${A:-/work/build/abacus}
echo "== -E"; $A -f a.dat reg -E 2>&1 | cut -c1-110 | tail -6
echo "== plain"; $A -f a.dat reg 2>&1 | cut -c1-110 | tail -4
echo "== sort amount -E"; $A -f a.dat reg --sort amount -E 2>&1 | cut -c1-110 | head -12
