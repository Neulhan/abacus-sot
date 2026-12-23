#!/usr/bin/env bash
M="bash /work/.scratch/mk.sh"
S=/work/.scratch
N='--now=2024/06/15'
$M stats basic $S/b.dat '"$ABACUS" -f - '$N' stats < b.dat' 30
$M stats multi $S/a.dat '"$ABACUS" -f - '$N' stats < a.dat' 30
$M stats query $S/b.dat '"$ABACUS" -f - '$N' stats Expenses < b.dat' 30
$M stats payee-query $S/b.dat '"$ABACUS" -f - '$N' stats payee Grocery < b.dat' 30
$M stats period $S/b.dat '"$ABACUS" -f - '$N' stats -p 2024/01 < b.dat' 30
$M stats begin-end $S/b.dat '"$ABACUS" -f - '$N' stats -b 2024/01/10 -e 2024/01/25 < b.dat' 30
$M stats empty-query $S/b.dat '"$ABACUS" -f - '$N' stats Nothing < b.dat' 30
$M stats now-late $S/b.dat '"$ABACUS" -f - --now=2024/02/02 stats < b.dat' 30
$M stats now-early $S/b.dat '"$ABACUS" -f - --now=2024/01/12 stats < b.dat' 30
$M stats cleared $S/a.dat '"$ABACUS" -f - '$N' stats --cleared < a.dat' 30
$M stats uncleared $S/a.dat '"$ABACUS" -f - '$N' stats --uncleared < a.dat' 30
$M stats real $S/a.dat '"$ABACUS" -f - '$N' stats --real < a.dat' 30
$M stats not-account $S/a.dat '"$ABACUS" -f - '$N' stats not Expenses < a.dat' 30
$M stats stat-alias $S/a.dat '"$ABACUS" -f - '$N' stat < a.dat' 30
$M stats empty-file - 'printf "" | "$ABACUS" -f - '$N' stats' 30
$M stats two-files $S/b.dat '"$ABACUS" -f b.dat -f a.dat '$N' stats | sed "s#^    .*/##"' 30
$M stats code-query $S/a.dat '"$ABACUS" -f - '$N' stats code 7 < a.dat' 30
$M stats market-flag $S/a.dat '"$ABACUS" -f - '$N' stats -V < a.dat' 30
$M stats bad-query $S/a.dat '"$ABACUS" -f - '$N' stats expr "(" < a.dat' 30
$M stats file-missing - '"$ABACUS" -f nonexistent.dat '$N' stats' 30
