#!/usr/bin/env bash
# inside container: gen.sh <abs item dir>  -> writes expected.* from the original
item=$1
TMP=$(mktemp -d); work=$TMP/w; mkdir -p $work
cp -R "$item"/. $work/
rm -f $work/expected.*
( cd $work && env -i PATH="$PATH" ABACUS=/work/build/abacus TZ=UTC HOME=$work timeout 10 bash ./cmd >$TMP/o 2>$TMP/e; echo $? >$TMP/c )
cp $TMP/o $item/expected.out; cp $TMP/e $item/expected.err; cp $TMP/c $item/expected.code
rm -rf $TMP
