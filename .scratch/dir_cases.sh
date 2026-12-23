#!/usr/bin/env bash
M="bash /work/.scratch/mk.sh"
$M directives apply-account - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
apply account Home
2024/01/01 Opening
    Assets:Cash     $100
    Equity
end apply account
2024/01/02 Outside
    Assets:Cash     $5
    Equity
EOF'
$M directives apply-tag - '"$ABACUS" -f - print <<'"'"'EOF'"'"'
apply tag batch
2024/01/02 Tagged
    Expenses:Food     $5
    Assets:Cash
end apply tag
apply tag kind: fresh
2024/01/03 Tagged2
    Expenses:Food     $6
    Assets:Cash
end apply tag
EOF'
$M directives apply-year - '"$ABACUS" -f - reg <<'"'"'EOF'"'"'
apply year 2020
01/05 A
    Expenses:Food     $7
    Assets:Cash
end apply year
03/05 B
    Expenses:Food     $9
    Assets:Cash
EOF'
$M directives year-Y - '"$ABACUS" -f - reg <<'"'"'EOF'"'"'
Y 2019
06/01 A
    Expenses:Food     $7
    Assets:Cash
EOF'
$M directives alias - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
alias Chk=Assets:Bank:Checking
2024/01/01 Opening
    Chk     $100
    Equity
EOF'
$M directives account-alias - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
account Expenses:Food
  alias Fd
2024/01/01 X
    Fd     $10
    Assets:Cash
EOF'
$M directives bucket - '"$ABACUS" -f - reg <<'"'"'EOF'"'"'
bucket Assets:Cash
2024/01/01 Single
    Expenses:Food     $10
EOF'
$M directives assert-fail - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
assert 1 == 2
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives check-warn - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
check 1 == 2
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives end-no-apply - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
end apply
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives missing-arg - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
alias
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives comment-block - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
comment
2024/01/01 Hidden
    Expenses:Food     $99
    Assets:Cash
end comment
2024/01/02 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives default-commodity - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
D $1,000.00
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives payee-alias - '"$ABACUS" -f - reg <<'"'"'EOF'"'"'
payee Grocery Store
  alias ^GROC.*
2024/01/01 GROCERY #44
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives apply-fixed - '"$ABACUS" -f - bal -V <<'"'"'EOF'"'"'
apply fixed EUR $1.50
2024/01/01 X
    Expenses:Food     10 EUR
    Assets:Cash     -10 EUR
end apply fixed
EOF'
$M directives commodity-fmt - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
commodity $
  format $1,000.000
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives option-line - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
--flat
2024/01/01 X
    Expenses:Food:Dining     $10
    Assets:Cash
EOF'
$M directives strict-account - '"$ABACUS" -f - --strict bal <<'"'"'EOF'"'"'
account Assets:Cash
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives include-missing - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
include nonexistent.dat
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives python-import - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
import os
2024/01/01 X
    Expenses:Food     $10
    Assets:Cash
EOF'
$M directives nested-apply - '"$ABACUS" -f - bal <<'"'"'EOF'"'"'
apply account A
apply account B
2024/01/01 X
    Food     $10
    Cash
end apply account
2024/01/02 Y
    Food     $1
    Cash
end apply account
EOF'
