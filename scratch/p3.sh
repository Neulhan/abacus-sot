cd /work/scratch
A=${A:-/work/build/abacus}
run() { echo "### $*"; "$@" 2>&1 | head -${N:-12}; echo "rc=${PIPESTATUS[0]}"; }
export TZ=UTC
run $A -f a.dat -b garbage bal
run $A -f a.dat -e garbage bal
run $A -f a.dat --begin=2024/01/03 bal
run $A -f a.dat -p garbage bal
run $A -f a.dat --account-rewrite x bal
run $A -f a.dat --lot-matching x bal
run $A -f a.dat --hashes x bal
run $A -f a.dat --time-round x bal
run $A -f a.dat --date-format %x bal
run $A -f a.dat -y %Y reg
run $A -f a.dat --depth 1 bal
run $A -f a.dat -F '%(amount)\n' reg
run $A -f a.dat --price-exp=1 bal
run $A -f a.dat -g x bal
run $A -f a.dat --g x bal
run $A -f a.dat --f a.dat bal
run $A -f a.dat --v bal
run $A -fa.dat bal
run $A -Mfa.dat bal
run $A -MC -f a.dat bal
run $A -f a.dat -- bal
run $A -f a.dat bal -- -x
run $A -f a.dat -
run $A -f a.dat bal -
run $A -f a.dat --no-pager bal
run $A -f a.dat --pager=cat bal
run $A -f a.dat --output=out.txt bal
run $A -f a.dat --verbose bal
run $A -f a.dat --debug x bal
run $A -f a.dat --trace 1 bal
run $A -f a.dat --verify bal
run $A -f a.dat --master-account=Foo bal
run $A -f a.dat --seed=1 bal
run $A -f a.dat --columns=40 reg
run $A -f a.dat --columns=0 reg
run $A -f a.dat --columns=-5 reg
run $A -f a.dat --help-me
run $A -f a.dat --price-db=nothere bal
run $A -f a.dat --now=2024/02/01 reg
run $A -f a.dat --now=2024/02/01 --now=garbage reg
run $A -f a.dat --now= reg
run $A -f a.dat --now=2024/02 reg
run $A -f a.dat --pending bal
run $A -f a.dat --total=x bal
run $A -f a.dat --total=amount bal
run $A -f a.dat --sort=bogus bal
run $A -f a.dat --sort-all=bogus bal
