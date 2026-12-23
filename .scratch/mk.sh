#!/usr/bin/env bash
# 컨테이너 안에서: bash .scratch/mk.sh <명령> <항목> <데이터 파일(/work 기준)> '<abacus 인자들>'
# compare/full/<명령>/<항목>/ 에 a.dat, cmd 를 만들고 build/abacus 로 expected.* 를 얻는다.
set -u
cmdname=$1; item=$2; data=$3; args=$4
dir=/work/compare/full/$cmdname/$item
mkdir -p "$dir"
cp "$data" "$dir/a.dat"
printf '"$ABACUS" %s\n' "$args" > "$dir/cmd"
work=$(mktemp -d)
cp -R "$dir"/. "$work"/
( cd "$work" && env -i PATH="$PATH" ABACUS=/work/build/abacus TZ=UTC HOME="$work" \
    timeout 10 bash ./cmd >"$dir/expected.out" 2>"$dir/expected.err"; echo $? >"$dir/expected.code" )
rm -rf "$work"
echo "$cmdname/$item: code $(cat "$dir/expected.code") out $(wc -c <"$dir/expected.out") err $(wc -c <"$dir/expected.err")"
