cd /work/scratch
A=${A:-/work/build/abacus}
t() { echo "### $1 :: ${@:2}"; printf -- "$1" | timeout 5 "${@:2}" 2>&1 | head -${N:-30} | cut -c1-100; echo "rc=${PIPESTATUS[1]}"; }
export TZ=UTC
t 'bal\nquit\n' $A -f a.dat
t 'bal\n' $A -f a.dat
t 'bal' $A -f a.dat
t '  bal --no-total  \n# c\n\n\nreg\n' $A -f a.dat
t 'bal\n' $A -f a.dat --no-total
t 'bal --depth 1\nbal\n' $A -f a.dat
t 'bal "Assets\nbal\n' $A -f a.dat
t 'bal Assets\\\nbal\n' $A -f a.dat
t 'quitter\nbal\n' $A -f a.dat
t 'q\nbal\n' $A -f a.dat
t 'exit\nbal\n' $A -f a.dat
t '!bal\nbal\n' $A -f a.dat
t 'bal !x\nbal\n' $A -f a.dat
t 'eval 1+2\neval 3*4\n' $A --args-only
t 'echo hi\nreload\nbal\n' $A -f a.dat
t 'source a.dat\nbal\n' $A -f a.dat
t '-f a.dat bal\nbal\n' $A -f a.dat
t '--now=2024/01/03 reg\n' $A -f a.dat
t 'push\nbal\npop\nbal\n' $A -f a.dat
t 'pop\nbal\n' $A -f a.dat
t '--no-total\nbal\n' $A -f a.dat
t '-f\nbal\n' $A -f a.dat
t 'bal -f nothere\nbal\n' $A -f a.dat
t 'bal\nbal\n' $A -f nothere
t 'bal\n' $A
t 'bal\n' $A --args-only
t 'bal\n' $A --version
t 'version\nbal\n' $A -f a.dat
t 'bal\n' $A -f a.dat --options
t 'bal' $A -f a.dat --script /dev/stdin
printf 'bal\n\n# c\nreg\nbogus\nbal\n' > s1
printf 'bal\n  # x\n\neval 1+1\n' > s2
t '' $A -f a.dat --script s1
t '' $A -f a.dat --script=s2
t '' $A -f a.dat script s2
t '' $A --args-only script s2
t '' $A -f a.dat --script s2 bal
t 'bal\neval 5\n' $A -f a.dat script
t 'bal\neval 5\n' $A -f a.dat script -
t 'bal\n' $A -f a.dat source s2
