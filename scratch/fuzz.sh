#!/usr/bin/env bash
# usage (inside ./dev): bash scratch/fuzz.sh SEED COUNT
RANDOM=$1
count=$2
orig=/work/build/abacus
rust=/work/rust/target/release/abacus
toks=('1' '2' '0' '3.5' '$4' 'x' 'y' 'foo' 'abc' '(' ')' '(' ')' '+' '-' '*' '/' '==' '!=' '<' '>=' '&' '|' 'and' 'or' 'not' '!' '?' ':' ',' ';' '=' '->' '=~' '!~' '"s"' "'t'" '/r/' '[2024/01/01]' 'if' 'else' 'div' 'true' 'false' 'abs' 'today' '{1}' '.' 'x=1' 'foo(x)=x' 'f(' 'g(1' '"' "'" '[' ']' '{' '}' '#' '%' '@')
bad=0
for ((i = 0; i < count; i++)); do
  n=$((RANDOM % 8 + 1))
  e=""
  for ((j = 0; j < n; j++)); do
    t=${toks[$((RANDOM % ${#toks[@]}))]}
    if ((RANDOM % 3 == 0)); then e="$e$t"; else e="$e $t"; fi
  done
  e=${e# }
  case "$e" in -*) e="1 $e" ;; esac
  o=$(cd /tmp && timeout 5 "$orig" eval "$e" 2>&1 | head -n 30; echo "rc=${PIPESTATUS[0]}")
  r=$(cd /tmp && timeout 5 "$rust" eval "$e" 2>&1 | head -n 30; echo "rc=${PIPESTATUS[0]}")
  if [ "$o" != "$r" ]; then
    bad=$((bad + 1))
    echo "=== DIFF: $e"
    echo "--- orig"
    echo "$o" | head -n 8
    echo "--- rust"
    echo "$r" | head -n 8
  fi
done
echo "bad $bad/$count"
