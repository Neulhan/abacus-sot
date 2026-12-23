A=${A:-/work/build/abacus}
for e in '$1 > 1 EUR' '1 EUR > $1' '$1 < 1 EUR' '1 EUR < $1'; do
  echo "== $e"; $A eval "$e" 2>&1 | head -5
done
