cd /work/scratch
A=${A:-/work/build/abacus}
run() { echo "### $*"; "$@" 2>&1 | head -${N:-12}; echo "rc=${PIPESTATUS[0]}"; }
export TZ=UTC
unset ABACUS
printf -- '--lot-matching x\n' > rc7
printf -- '--depth\n--file a.dat\n' > rc8
printf -- '--file "a.dat"\n--now 2024/01/03\n' > rc9
printf -- 'alias Bank=Assets:Bank\n--file a.dat\n' > rc10
printf -- '--file a.dat\n  --depth 1\n' > rc11
printf -- '--file a.dat   \n--depth\t1\n' > rc12
printf -- '--file a.dat\n2024/01/01 x\n' > rc13
printf -- 'P 2024/01/01 EUR $2\n--file a.dat\n--auto\n' > rc14
printf -- 'bogus directive\n--file a.dat\n' > rc15
run $A --init-file rc7 bal
run $A --init-file rc8 bal
run $A --init-file rc9 reg
run $A --init-file rc10 bal
run $A --init-file rc11 bal
run $A --init-file rc12 bal
run $A --init-file rc13 bal
run $A --init-file rc14 bal
run $A --init-file rc15 bal
run $A --init-file rc1 --init-file rc2 bal
run $A --init-file rc1 --version
run $A --verbose --version
run $A --help
run $A -h
run $A -f a.dat --version --bogus
run $A -f a.dat --bogus --version
run $A -f a.dat --options eval 1
run $A -f a.dat echo --options x
run $A --bogus
run $A -f a.dat -f a.dat bal
run $A bal --args-only -f a.dat
run $A -f a.dat bal -- --args-only
run $A -f a.dat reg --columns=30 -M
run $A -f a.dat -Z 1x bal
run $A -f a.dat --decimal-places=x bal
run $A -f a.dat --period-shift=x bal
run $A -f a.dat --start-of-week=x bal
run $A -f a.dat --price-exp= bal
run $A -f a.dat --price-exp=-1 bal
run $A -f a.dat --price-exp=1w bal
