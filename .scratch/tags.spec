plain|"$ABACUS" -f t.dat tags|t.dat
values|"$ABACUS" -f t.dat tags --values|t.dat
count|"$ABACUS" -f t.dat tags --count|t.dat
count-values|"$ABACUS" -f t.dat tags --count --values|t.dat
query-account|"$ABACUS" -f t.dat tags Food|t.dat
query-expenses|"$ABACUS" -f t.dat tags Expenses|t.dat
period|"$ABACUS" -f t.dat tags -p 2024/01/02|t.dat
period-none|"$ABACUS" -f t.dat tags -p 2024/01/03|t.dat
begin-none|"$ABACUS" -f t.dat tags -b 2024/02/01|t.dat
tag-query|"$ABACUS" -f t.dat tags %food|t.dat
payee-query|"$ABACUS" -f t.dat tags @Rent|t.dat
no-tags|"$ABACUS" -f a.dat tags|a.dat
sot-tags|"$ABACUS" -f c.dat tags --values|c.dat
stdin|"$ABACUS" -f - tags --count < t.dat|t.dat
empty-journal|"$ABACUS" -f /dev/null tags|
error|"$ABACUS" -f - tags < e.dat|e.dat
