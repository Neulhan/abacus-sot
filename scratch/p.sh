cd /work/scratch
A=${A:-/work/build/abacus}
run() { echo "### $*"; "$@" 2>&1 | head -${N:-40}; echo "rc=${PIPESTATUS[0]}"; }
export TZ=UTC
run $A --args-only echo hi
run $A -f a.dat echo hi there
run $A -f a.dat echo
run $A args foo bar
run $A args
run $A eval '1+2'
run $A eval
run $A expr '1+2'
run $A parse '1+2'
run $A parse
run $A period 'monthly from 2024/01'
run $A period
run $A format '%(account)\n'
run $A query foo and bar
run $A template 2024/01/01 foo
