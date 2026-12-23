cd /work/.scratch
A=${A:-/work/build/abacus}
while IFS= read -r e; do
  [ -z "$e" ] && continue
  echo "== $e"
  $A -f sel.dat reg --limit "$e" 2>&1 | head -5
done <<'EOF'
tag("trip") == "A"
has_tag("food")
has_tag(/trip/)
meta("trip")
account =~ /Food/
payee == "Landlord"
code == "101"
cleared
pending
real
depth > 2
account_depth > 2
amount > 40
abs(amount) > 40
cost > 40
note =~ /food/
comment
status == 1
filename
beg_line > 8
seq > 3
index > 2
count > 2
n > 2
xact
date > [2024/02/01]
d < [2024/02/01]
aux_date
datetime
magnitude(amount) > 40
primary
virtual
calculated
has_cost
price
commodity == "$"
commodity(amount) == "$"
display_account =~ /Food/
account_base == "Dining"
payee_changed
EOF
while IFS= read -r e; do
  [ -z "$e" ] && continue
  echo "== fmt $e"
  $A -f sel.dat reg Food --format "%($e)|\n" 2>&1 | head -3
done <<'EOF'
tag("trip")
has_tag("food")
payee
code
note
cost
depth
display_account
display_amount
display_total
format_date(date, "%d/%m")
justify(payee, 10)
truncated(payee, 5)
account_base
index
count
xact
status
cleared ? "C" : "-"
abs(amount)
amount * 2
total
total_expr
amount_expr
commodity
filename
EOF
