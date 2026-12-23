cd /work/scratch
A=${A:-/work/build/abacus}
run() { echo "### $*"; "$@" 2>&1 | head -${N:-12}; echo "rc=${PIPESTATUS[0]}"; }
export TZ=UTC
unset ABACUS
rm -rf h1 h2 h3 h4 h5
mkdir -p h1 h2/.config/abacus h3 h4/x/abacus h5
printf -- '--file a.dat\n--no-total\n' > h1/.abacusrc
printf -- '--file /work/scratch/a.dat\n--depth 1\n' > h2/.config/abacus/abacusrc
cp a.dat h3/.abacus
printf 'P 2024/01/01 EUR $2\n' > h3/.pricedb
printf -- '--file /work/scratch/a.dat\n' > h4/x/abacus/abacusrc
printf -- '--file /work/scratch/a.dat\n--now 2024/01/03\n' > h5/.abacusrc
printf -- '--no-total\n' > .abacusrc
run env HOME=/work/scratch/h1 $A bal
run env HOME=/work/scratch/h2 $A bal
run env HOME=/work/scratch/h3 $A bal
run env HOME=/work/scratch/h3 $A prices
run env HOME=/work/scratch/h5 $A reg
run env HOME=/work/scratch/h5 XDG_CONFIG_HOME=/work/scratch/h4/x $A bal
run env HOME=/work/scratch/h2 XDG_CONFIG_HOME=/work/scratch/h4/x $A -f a.dat bal
run env HOME=/work/scratch/h1 $A --args-only -f a.dat bal
run env HOME=/work/scratch/h1 $A -f a.dat bal
run env HOME=/work/scratch/zz $A -f a.dat bal
run env HOME=/work/scratch/zz $A --price-db a.dat -f a.dat bal
run env HOME=/work/scratch/zz $A --price-db=/work/scratch/a.dat -f a.dat bal
run env HOME=/work/scratch/zz $A -f - -f - bal < a.dat
run env HOME=/work/scratch/zz $A -f a.dat -f - bal < a.dat
printf 'bal\n' | env HOME=/work/scratch/zz $A -f -
run env HOME=/work/scratch/zz $A -f a.dat --time-round 0 bal
run env HOME=/work/scratch/zz $A -f a.dat --time-round 15 bal
run env HOME=/work/scratch/zz $A -f a.dat --strict bal
run env HOME=/work/scratch/zz $A -f a.dat --pedantic --permissive bal
run env HOME=/work/scratch/zz $A -f a.dat --decimal-comma bal
run env HOME=/work/scratch/zz $A -f a.dat --seed=3 reg
run env HOME=/work/scratch/zz $A -f a.dat --output=o.txt bal
cat o.txt
run env HOME=/work/scratch/zz $A -f a.dat --output=/nonexistent/o.txt bal
run env HOME=/work/scratch/zz $A -f a.dat --pager=cat bal
rm -f .abacusrc o.txt
