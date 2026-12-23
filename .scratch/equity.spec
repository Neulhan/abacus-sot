all|"$ABACUS" -f a.dat equity|a.dat
savings|"$ABACUS" -f a.dat equity Savings|a.dat
expenses|"$ABACUS" -f a.dat equity Expenses|a.dat
assets|"$ABACUS" -f a.dat equity Assets:Bank|a.dat
invert|"$ABACUS" -f a.dat equity --invert Expenses|a.dat
begin|"$ABACUS" -f a.dat equity -b 2024/02/01|a.dat
nomatch|"$ABACUS" -f a.dat equity Nothing|a.dat
virtual-only|"$ABACUS" -f a.dat equity Budget|a.dat
exchange|"$ABACUS" -f a.dat equity -X EUR|a.dat
lots|"$ABACUS" -f c.dat equity --lots|c.dat
rich|"$ABACUS" -f c.dat equity|c.dat
rich-assets|"$ABACUS" -f c.dat equity Assets|c.dat
two-commodity|"$ABACUS" -f m.dat equity|m.dat
period|"$ABACUS" -f c.dat equity -p 2024/01/04|c.dat
market|"$ABACUS" -f c.dat equity -V|c.dat
stdin|"$ABACUS" -f - equity < a.dat|a.dat
error-file|"$ABACUS" -f - equity < e.dat|e.dat
