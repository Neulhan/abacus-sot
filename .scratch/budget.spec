basic|"$ABACUS" -f bud.dat --now 2024/12/15 budget|bud.dat
monthly|"$ABACUS" -f bud.dat --now 2024/12/15 budget -M|bud.dat
periods|"$ABACUS" -f bud2.dat --now 2024/12/15 budget|bud2.dat
query|"$ABACUS" -f bud2.dat --now 2024/12/15 budget Expenses:Fun|bud2.dat
query-food|"$ABACUS" -f bud2.dat --now 2024/12/15 budget Food|bud2.dat
period-feb|"$ABACUS" -f bud2.dat --now 2024/12/15 budget -p 2024/02|bud2.dat
begin-end|"$ABACUS" -f bud2.dat --now 2024/12/15 budget -b 2024/02 -e 2024/04|bud2.dat
begin-only|"$ABACUS" -f bud.dat --now 2024/12/15 budget -b 2024/02|bud.dat
flat|"$ABACUS" -f bud2.dat --now 2024/12/15 budget --flat|bud2.dat
depth|"$ABACUS" -f bud.dat --now 2024/12/15 budget --depth 1|bud.dat
no-total|"$ABACUS" -f bud.dat --now 2024/12/15 budget --no-total|bud.dat
now-mid|"$ABACUS" -f bud.dat budget -p 2024/01 --now 2024/06/01|bud.dat
bal-budget|"$ABACUS" -f bud2.dat --now 2024/12/15 bal --budget|bud2.dat
bal-add-budget|"$ABACUS" -f bud2.dat --now 2024/12/15 bal --add-budget|bud2.dat
bal-unbudgeted|"$ABACUS" -f bud2.dat --now 2024/12/15 bal --unbudgeted|bud2.dat
bal-budget-period|"$ABACUS" -f bud2.dat bal --budget -p 2024/02|bud2.dat
reg-budget-period|"$ABACUS" -f bud2.dat reg --budget -p 2024/01|bud2.dat
reg-budget|"$ABACUS" -f bud.dat reg --budget -e 2024/04|bud.dat
market|"$ABACUS" -f bud.dat --now 2024/12/15 budget -V|bud.dat
no-periods|"$ABACUS" -f a.dat budget|a.dat
