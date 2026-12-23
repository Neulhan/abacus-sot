A=${A:-/work/build/abacus}
while IFS= read -r e; do
  [ -z "$e" ] && continue
  echo "== $e"
  $A eval "$e" 2>&1 | head -6
done <<'EOF'
abs(-5)
abs($-5.50)
ceiling(3.2)
ceiling($3.20)
floor(3.8)
floor($-3.80)
round(3.5)
round($3.456)
roundto(3.14159, 2)
rounded($3.456)
unrounded($3.456)
unround($3.456)
truncated("hello world", 5)
truncated("hello world", 8, 2)
truncate("hello world", 5)
trim("  hi  ")
join("a")
quoted("a b")
quoted_rfc("a\"b")
format_date(today)
format_date([2024/03/05], "%Y-%m-%d")
format_datetime([2024/03/05 10:11:12], "%H:%M")
to_int("42")
to_int(3.9)
to_string(42)
to_boolean("")
to_boolean("x")
to_date("2024/03/05")
to_datetime("2024/03/05 10:00:00")
to_amount("$5.00")
to_balance($5)
to_mask("a.*b")
to_sequence(1)
is_seq(1)
strip($5)
null
null("x")
percent(5, 20)
commodity($5)
commodity_price($5)
clear_commodity($5)
quantity($5.25)
top_amount($5)
get_at((1,2,3), 1)
set_commodity_price
justify("abc", 6)
justify("abc", 6, 10, true)
justify("abc", 6, -1, false, true)
ansify_if("x", red)
red
bold("x")
nail_down($5)
should_bold
amount_expr
total_expr
t
T
now
today
market($5)
market(5 EUR, [2024/01/01], $)
value_date
options
account_prefix
display_amount
scrub($5.50)
scrub(5)
amount
date
EOF
