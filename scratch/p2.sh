cd /work/scratch
A=${A:-/work/build/abacus}
run() { echo "### $*"; "$@" 2>&1 | head -${N:-40}; echo "rc=${PIPESTATUS[0]}"; }
export TZ=UTC
run $A -f a.dat echo hi there
run $A -f a.dat echo
run $A -f a.dat echo -- hi
run $A --args-only -f a.dat echo
run $A -f a.dat --bogus bal
run $A -f a.dat --file
run $A -f
run $A -f a.dat -b
run $A -f a.dat --columns=abc bal
run $A -f a.dat --columns bal
run $A -f a.dat --colu=80 bal
run $A -f a.dat --no-total bal
run $A -f a.dat --now=garbage bal
run $A -f a.dat --now bal
run $A -f a.dat -X
run $A -f a.dat -Z
run $A -f a.dat --version
run $A --version bogus
run $A -f a.dat -ZZ bal
run $A -f a.dat -Mx bal
run $A -f a.dat --options bal
run $A -f a.dat --init-file
run $A -f a.dat --file=a.dat --file=a.dat bal
run $A -f a.dat reload
run $A -f a.dat source
run $A -f a.dat source a.dat
run $A -f a.dat source nothere
run $A -f a.dat reload x
run $A -f a.dat script
run $A -f a.dat bal --depth abc
run $A -f a.dat bal --depth=1x
