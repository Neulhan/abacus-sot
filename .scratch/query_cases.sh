#!/usr/bin/env bash
M="bash /work/.scratch/mk.sh"
S=/work/.scratch
C=$S/c.dat
$M query and-not $C '"$ABACUS" -f c.dat reg Expenses and not Food' 20
$M query or $C '"$ABACUS" -f c.dat bal Rent or Utilities' 20
$M query amp-pipe $C '"$ABACUS" -f c.dat reg "Expenses&Food|Rent"' 20
$M query parens $C '"$ABACUS" -f c.dat reg "(Food or Rent) and Assets"' 20
$M query payee-at $C '"$ABACUS" -f c.dat reg @Grocery' 20
$M query payee-word $C '"$ABACUS" -f c.dat reg payee Landlord' 20
$M query code-hash $C '"$ABACUS" -f c.dat reg "#B2"' 20
$M query code-word $C '"$ABACUS" -f c.dat print code A1' 20
$M query note-eq $C '"$ABACUS" -f c.dat reg =shopping' 20
$M query tag-pct $C '"$ABACUS" -f c.dat reg %kind' 20
$M query tag-value $C '"$ABACUS" -f c.dat reg %kind=fresh' 20
$M query tag-eqeq $C '"$ABACUS" -f c.dat reg tag kind == frozen' 20
$M query expr-amount $C '"$ABACUS" -f c.dat reg expr "amount > 50"' 20
$M query expr-account $C '"$ABACUS" -f c.dat bal expr "account =~ /Food/"' 20
$M query regex-slash $C '"$ABACUS" -f c.dat reg "/^Expenses:Food$/"' 20
$M query quoted $C '"$ABACUS" -f c.dat reg "Cafe Nero"' 20
$M query accounts-query $C '"$ABACUS" -f c.dat accounts Food or Cash' 20
$M query unbalanced-paren $C '"$ABACUS" -f c.dat reg "(Food"' 20
$M query bad-regex $C '"$ABACUS" -f c.dat reg "Foo(bar"' 20
$M query not-dangling $C '"$ABACUS" -f c.dat reg not' 20
