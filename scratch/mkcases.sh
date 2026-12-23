#!/usr/bin/env bash
# usage (inside ./dev): bash scratch/mkcases.sh
# Creates compare/full/expr-engine/<name>/{cmd,a.dat?,expected.*}; expected.* come from build/abacus.
root=/work/compare/full/expr-engine
orig=/work/build/abacus
rm -rf "$root"
mkdir -p "$root"

JOURNAL='2024/01/05 Grocery Store
    Expenses:Food                $42.50
    Assets:Cash

2024/01/09 Rent
    Expenses:Rent               $800.00
    Assets:Bank

2024/02/03 Coffee
    Expenses:Food                 $4.25
    Assets:Cash
'

add() {
  # add NAME CMDLINE [journal]
  local name=$1 cmdline=$2 journal=$3
  local d=$root/$name
  mkdir -p "$d"
  printf '%s\n' "$cmdline" >"$d/cmd"
  if [ -n "$journal" ]; then printf '%s' "$JOURNAL" >"$d/a.dat"; fi
  local w
  w=$(mktemp -d)
  cp -R "$d"/. "$w"/
  (cd "$w" && env -i PATH="$PATH" ABACUS="$orig" TZ=UTC HOME="$w" timeout 10 bash ./cmd >"$w/.out" 2>"$w/.err"; echo $? >"$w/.code")
  cp "$w/.out" "$d/expected.out"
  cp "$w/.err" "$d/expected.err"
  cp "$w/.code" "$d/expected.code"
  rm -rf "$w"
}

add arith-prec '"$ABACUS" eval "1+2*3-4/2"'
add arith-paren '"$ABACUS" eval "(1+2)*(3+4)"'
add amount-thousands '"$ABACUS" eval "\$1,234.50 * 2"'
add mixed-commodity '"$ABACUS" eval "5 EUR + 3 USD"'
add logic-chain '"$ABACUS" eval "1 < 2 & 2 < 3 | 0"'
add ternary '"$ABACUS" eval "5 > 3 ? 100 : 200"'
add ternary-chain '"$ABACUS" eval "1 ? 2 : 3 ? 4 : 5"'
add postfix-if '"$ABACUS" eval "42 if 0 else 7"'
add define-use '"$ABACUS" eval "x=3; y=x*4; x+y"'
add func-def '"$ABACUS" eval "sq(n)=n*n; sq(7)"'
add lambda-call '"$ABACUS" eval "((a,b)->a*b+1)(6,7)"'
add lambda-value '"$ABACUS" eval "(x,y)->x+y"'
add lambda-closure '"$ABACUS" eval "mk(a)=(b)->a+b; mk(1)(2)"'
add fn-recursion '"$ABACUS" eval "fact(n)=n<=1?1:n*fact(n-1); fact(10)"'
add fn-extra-args '"$ABACUS" eval "foo(x)=x; foo(1, 2, 3)"'
add string-concat '"$ABACUS" eval "\"abc\" + '"'"'def'"'"'"'
add string-escape '"$ABACUS" eval "'"'"'a\tb'"'"' + \"c\\\"d\""'
add regex-match '"$ABACUS" eval "\"Expenses:Food\" =~ /food\$/"'
add regex-nomatch '"$ABACUS" eval "\"abc\" !~ /^b/"'
add regex-literal '"$ABACUS" eval "/a\/b/"'
add date-literal '"$ABACUS" eval "[2024/03/15] + 20"'
add date-compare '"$ABACUS" eval "[2024/03/15] < [2024/04/01]"'
add date-bad '"$ABACUS" eval "[2024/13/45]"'
add date-period-word '"$ABACUS" eval "[foo]"'
add sequence-value '"$ABACUS" eval "(1, 2, 3)"'
add null-result '"$ABACUS" eval "x=1;"'
add err-unknown-right '"$ABACUS" eval "abc + def"'
add err-div-zero '"$ABACUS" eval "10 / (5 - 5)"'
add err-paren-eof '"$ABACUS" eval "(1 + 2"'
add err-bad-char '"$ABACUS" eval "1 + 2 @ 3"'
add err-missing-operand '"$ABACUS" eval "1 *"'
add err-nested-call '"$ABACUS" eval "foo(x)=x+abc; 1 + foo(2)"'
add err-call-arg '"$ABACUS" eval "abs(abc)"'
add err-open-string '"$ABACUS" eval "\"abc + 1"'
add err-brace-amount '"$ABACUS" eval "{\$5 x"'
add args-only-eval '"$ABACUS" --args-only eval "7 * 6"'
add eval-joined-args '"$ABACUS" eval 1 + 2 "*" 3'
add now-today '"$ABACUS" --now 2024-07-04 eval "today + 30"'
add journal-format-expr '"$ABACUS" -f a.dat reg --format "%(amount * 2) %(account)\n" Food' journal
add journal-limit-expr '"$ABACUS" -f a.dat bal --limit "amount > \$10 & account =~ /Expenses/"' journal
add journal-bad-expr '"$ABACUS" -f a.dat reg --limit "amount >"' journal
ls "$root" | wc -l
