#!/usr/bin/env bash
# (run inside the container)  mk.sh <command> <item> <datafile|-> '<cmd line>' [lines]
cd /work
d=compare/full/$1/$2
mkdir -p $d
[ "$3" != "-" ] && cp "$3" $d/
printf '%s\n' "$4" > $d/cmd
bash /work/.scratch/gen.sh /work/$d
echo "== $1/$2: rc=$(cat $d/expected.code)"; head -${5:-8} $d/expected.out; head -4 $d/expected.err
