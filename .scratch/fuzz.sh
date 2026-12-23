#!/usr/bin/env bash
# usage: fuzz.sh "<journals>" "<cmds>"   (inside container, cwd /work/.scratch)
cd /work/.scratch
A=/work/build/abacus
R=/work/rust/target/release/abacus
OPTS=(
"" "-M" "-W" "-Y" "-Q" "-D" "--weekly" "--quarterly" "-E" "-B" "-V" "-X EUR" "-X \$" "-H" "--cleared" "--pending" "--uncleared" "--real"
"--flat" "--tree" "--depth 1" "--depth 2" "-n" "--no-total" "--percent" "-s" "-S amount" "-S -date" "-S payee" "-S account" "--average" "--count" "--collapse"
"-G" "--lots" "--lot-prices" "--lot-dates" "--lot-tags" "--basis" "--invert" "--pivot payee" "--head 2" "--tail 2"
"--display amount>5" "--limit amount>5" "--only amount>5" "--date-format %m/%d" "--anon" "--by-payee" "--dow" "--unrounded" "--truncate leading" "--unbudgeted"
"-M -E" "-M --average" "-Y -E" "-W -s" "-M --flat" "-M -V" "-M -X EUR" "-V -E" "-B -E" "--historical" "--market --lots" "--exchange EUR"
"--period 2024/02" "-p monthly" "-p weekly" "-p 'every 2 weeks'" "--begin 2024/02/01" "--end 2024/02/01" "-b 2024/01/10 -e 2024/03/01" "--now 2024/02/15 -p 'this month'"
"--sort-all amount" "--sort-xacts date" "--payee Grocer" "--account Food" "--format %a\\n" "--columns 60" "--wide" "-w" "--no-rounding" "--meta kind"
"--related" "--related-all" "--zero" "--generated" "--raw" "--daily --average" "-D --subtotal" "-M --depth 1" "--quantity" "-O" "--total-data" "--revalued" "--gain" "--unrealized"
"Food" "Expenses" "not Food" "@Grocer" "Assets and Food" "payee Grocery" "%kind" "expr amount>10"
)
for j in $1; do
  for c in $2; do
    for o in "${OPTS[@]}"; do
      eval "$A -f $j --now=2024/06/15 $c $o" > /tmp/fo.txt 2>/tmp/fe.txt; ec=$?
      eval "$R -f $j --now=2024/06/15 $c $o" > /tmp/fr.txt 2>/tmp/frr.txt; rc=$?
      if ! cmp -s /tmp/fo.txt /tmp/fr.txt || ! cmp -s /tmp/fe.txt /tmp/frr.txt || [ $ec != $rc ]; then
        echo "DIFF $j $c $o (rc $ec/$rc)"
      fi
    done
  done
done
echo FUZZDONE
