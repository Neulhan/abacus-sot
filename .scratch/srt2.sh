cd /work/sot/cases/reg-sort-amount
A=${A:-/work/build/abacus}
echo "== -E"; $A -f a.dat reg --sort -amount -E 2>&1 | cut -c1-110 | head -8
echo "== head"; $A -f a.dat reg --sort -amount Savings Opening 2>&1 | cut -c1-110 | head -8
echo "== EUR"; $A -f a.dat reg --sort -amount EUR 2>&1 | cut -c1-110 | head -8
echo "== -S"; $A -f a.dat reg -S -amount Assets:Bank:Savings Equity 2>&1 | cut -c1-110 | head -8
