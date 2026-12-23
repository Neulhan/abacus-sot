#!/usr/bin/env bash
# 컨테이너 안에서: bash .scratch/gen.sh <명령> <항목>
# compare/full/<명령>/<항목>/ 의 cmd 를 build/abacus 로 돌려 expected.* 를 (다시) 만든다.
set -u
dir=/work/compare/full/$1/$2
work=$(mktemp -d)
cp -R "$dir"/. "$work"/
( cd "$work" && env -i PATH="$PATH" ABACUS=/work/build/abacus TZ=UTC HOME="$work" \
    timeout 10 bash ./cmd >"$dir/expected.out" 2>"$dir/expected.err"; echo $? >"$dir/expected.code" )
rm -rf "$work"
echo "$1/$2: code $(cat "$dir/expected.code") out $(wc -c <"$dir/expected.out") err $(wc -c <"$dir/expected.err")"
