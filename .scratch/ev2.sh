A=${A:-/work/build/abacus}
for e in 'abs()' 'abs' 'abs + 1' 'set_commodity_price()' 'account_prefix()' 'format_date()' 'format_date'; do
  echo "== $e"; $A eval "$e" 2>&1 | head -8
done
