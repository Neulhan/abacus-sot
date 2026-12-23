cd /work/scratch
A=${A:-/work/build/abacus}
run() { echo "### $*"; "$@" 2>&1 | head -${N:-12}; echo "rc=${PIPESTATUS[0]}"; }
export TZ=UTC
unset ABACUS
printf -- '--file a.dat\n--no-total\n' > rc1
printf -- '; comment\n--file a.dat\n--depth 1\n' > rc2
printf -- '--bogus\n' > rc3
printf -- '2024/01/01 x\n  A  $1\n  B\n' > rc4
printf -- 'account Foo\n--file a.dat\n' > rc5
printf -- '--file=a.dat\n-M\n' > rc6
run env ABACUS_FILE=a.dat $A bal
run env ABACUS_FILE=a.dat ABACUS_NO_TOTAL=1 $A bal
run env ABACUS_FILE=a.dat ABACUS_DEPTH=1 $A bal
run env ABACUS_FILE=a.dat ABACUS_DEPTH= $A bal
run env ABACUS_FILE=a.dat ABACUS_BOGUS=1 $A bal
run env ABACUS_FILE=a.dat ABACUS_COLUMNS=x $A bal
run env ABACUS_FILE=a.dat ABACUS_BEGIN=garbage $A bal
run env ABACUS_FILE=a.dat ABACUS_NOW=2024/01/09 $A reg
run env ABACUS_FILE=a.dat ABACUS_VERSION=1 $A bal
run env ABACUS_FILE=a.dat ABACUS_ARGS_ONLY=1 $A bal
run env ABACUS_INIT_FILE=rc1 $A bal
run env ABACUS_INIT=rc1 $A bal
run env ABACUS=a.dat ABACUS_FILE=a.dat $A --args-only bal
run env PRICE_HIST=nothere ABACUS_FILE=a.dat $A bal
run env PRICE_EXP=zz ABACUS_FILE=a.dat $A bal
run env ABACUS_PRICE_DB=nothere ABACUS_FILE=a.dat $A bal
run $A --init-file rc1 bal
run $A --init-file=rc1 bal
run $A -i rc1 bal
run $A --init-file rc2 bal
run $A --init-file rc3 bal
run $A --init-file rc4 bal
run $A --init-file rc5 bal
run $A --init-file rc6 bal
run $A --init-file rc1 -f a.dat bal
run $A --init-file rc1 --args-only bal
run $A --init-file rc1 --args-only -f a.dat bal
run $A --init-file nothere --args-only -f a.dat bal
run $A --init-file nothere eval 1
run $A --init-file rc3 eval 1
run env HOME=/work/scratch/h $A -f a.dat bal
