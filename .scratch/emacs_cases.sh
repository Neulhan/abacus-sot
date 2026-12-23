#!/usr/bin/env bash
M="bash /work/.scratch/mk.sh"
S=/work/.scratch
$M emacs basic $S/c.dat '"$ABACUS" -f - emacs < c.dat' 30
$M emacs lisp-alias $S/c.dat '"$ABACUS" -f - lisp < c.dat' 30
$M emacs query $S/c.dat '"$ABACUS" -f - emacs Food < c.dat' 30
$M emacs date-format $S/c.dat '"$ABACUS" -f - emacs --lisp-date-format %Y-%m-%d < c.dat' 30
$M emacs date-epoch $S/c.dat '"$ABACUS" -f - emacs --lisp-date-format epoch < c.dat' 30
$M emacs empty-result $S/c.dat '"$ABACUS" -f - emacs Nothing < c.dat' 30
$M emacs sorted $S/c.dat '"$ABACUS" -f - emacs -S amount < c.dat' 30
$M emacs period $S/c.dat '"$ABACUS" -f - emacs -b 2024/02/01 < c.dat' 30
$M emacs cost $S/a.dat '"$ABACUS" -f - emacs < a.dat' 40
$M emacs payee-query $S/c.dat '"$ABACUS" -f - emacs @Grocery < c.dat' 30
$M emacs tz-ny $S/c.dat 'TZ=America/New_York "$ABACUS" -f - emacs < c.dat' 30
$M emacs tz-tokyo $S/c.dat 'TZ=Asia/Tokyo "$ABACUS" -f - emacs < c.dat' 30
$M emacs cleared $S/c.dat '"$ABACUS" -f - emacs --cleared < c.dat' 30
$M emacs uncleared $S/c.dat '"$ABACUS" -f - emacs --uncleared < c.dat' 30
$M emacs related $S/c.dat '"$ABACUS" -f - emacs --related Food < c.dat' 30
$M emacs head $S/c.dat '"$ABACUS" -f - emacs --head 3 < c.dat' 30
$M emacs special-chars - '"$ABACUS" -f - emacs <<'"'"'EOF'"'"'
2024/01/01 Say "hi" \ there
    Expenses:Food     $10  ; a "note"
    Assets:Cash
EOF' 30
$M emacs no-file - '"$ABACUS" -f /dev/null emacs' 30
$M emacs virtual $S/a.dat '"$ABACUS" -f - emacs Budget < a.dat' 30
$M emacs invert $S/c.dat '"$ABACUS" -f - emacs --invert < c.dat' 30
