plain|"$ABACUS" -f a.dat csv|a.dat
rich|"$ABACUS" -f c.dat csv|c.dat
query|"$ABACUS" -f c.dat csv Food|c.dat
assets|"$ABACUS" -f c.dat csv Assets|c.dat
date-format|"$ABACUS" -f c.dat csv --date-format %d/%m|c.dat
csv-format|"$ABACUS" -f c.dat csv --csv-format '%(quoted(account))\n'|c.dat
format|"$ABACUS" -f c.dat csv --format '%(quoted(account)),%(quoted(payee))\n'|c.dat
monthly|"$ABACUS" -f c.dat csv -M|c.dat
by-payee|"$ABACUS" -f c.dat csv --by-payee|c.dat
dow|"$ABACUS" -f c.dat csv --dow|c.dat
empty|"$ABACUS" -f a.dat csv -E|a.dat
zero-hidden|"$ABACUS" -f a.dat csv Misc|a.dat
market|"$ABACUS" -f c.dat csv -V|c.dat
cleared|"$ABACUS" -f c.dat csv --cleared|c.dat
sort|"$ABACUS" -f c.dat csv --sort -amount|c.dat
head|"$ABACUS" -f c.dat csv --head 3|c.dat
period|"$ABACUS" -f c.dat csv -p 2024/01/05|c.dat
stdin-error|"$ABACUS" -f - csv < e.dat|e.dat
