cd /work/.scratch
A=${A:-/work/build/abacus}
printf '2024/01/01 x\n    A   90m\n    B   1,234.50 EUR\n    C   -2.5h\n    D  $-10.00\n    E   $10\n    F\n' > /tmp/o.dat
for o in "--time-colon bal" "--decimal-comma bal" "--base bal" "bal --base" "reg --time-colon" "--decimal-comma print" "--base print" "--time-colon print" "bal -X EUR" "bal --lots" "bal --no-total" "reg --prepend-width 3"; do
  echo "== $o"; $A -f /tmp/o.dat $o 2>&1 | head -12
done
printf '2024/01/01 x\n    A   1.234,50 EUR\n    B\n' > /tmp/o2.dat
echo "== dc input"; $A --decimal-comma -f /tmp/o2.dat bal 2>&1 | head; $A --decimal-comma -f /tmp/o2.dat print 2>&1 | head
