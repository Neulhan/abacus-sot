cd /work/.scratch/cv
A=${A:-/work/build/abacus}
t() {
  printf 'date,payee,amount,note\n2011/12/13,P,%s,\n' "$1" > p.csv
  echo "=== [$1]"
  $A -f j.dat convert p.csv 2>&1 | head -8
}
t 'abc'
t '1.2.3'
t '+5'
t '5 USD extra'
t '(5)'
t '5-'
t '1,5'
t '-$5.00'
t '$-5.00'
t '5.0000000 BTC'
t '"5 000"'
t '1e3'
t '.5'
t '5.'
t '€5,00'
t '5 "A B"'
t '- 5'
t ' '
