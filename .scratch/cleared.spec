basic|"$ABACUS" -f a.dat cleared|a.dat
rich|"$ABACUS" -f c.dat cleared|c.dat
query|"$ABACUS" -f c.dat cleared Expenses|c.dat
assets|"$ABACUS" -f c.dat cleared Assets|c.dat
flat|"$ABACUS" -f c.dat cleared --flat|c.dat
no-total|"$ABACUS" -f c.dat cleared --no-total|c.dat
depth|"$ABACUS" -f c.dat cleared --depth 1|c.dat
date-format|"$ABACUS" -f c.dat cleared --date-format %Y/%m/%d|c.dat
period-empty|"$ABACUS" -f c.dat cleared -p 2024/02|c.dat
market|"$ABACUS" -f c.dat cleared -V|c.dat
nomatch|"$ABACUS" -f c.dat cleared Nothing|c.dat
bad-option|"$ABACUS" -f c.dat cleared --tree|c.dat
