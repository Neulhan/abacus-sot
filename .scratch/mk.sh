#!/usr/bin/env bash
# inside docker: mk.sh <command-name> <item-name> '<cmd text>' <files from /work/.scratch ...>
C=$1; N=$2; CMD=$3; shift 3
D=/work/compare/full/$C/$N
rm -rf "$D"; mkdir -p "$D"
for f in "$@"; do cp "/work/.scratch/$f" "$D/$f"; done
printf '%s\n' "$CMD" > "$D/cmd"
W=$(mktemp -d)
cp -R "$D"/. "$W"/
( cd "$W" && env -i PATH="$PATH" ABACUS=/work/build/abacus TZ=UTC HOME="$W" timeout 10 bash ./cmd >"$D/expected.out" 2>"$D/expected.err"; echo $? >"$D/expected.code" )
rm -rf "$W"
echo "$C/$N: code $(cat $D/expected.code), out $(wc -l <$D/expected.out) lines, err $(wc -l <$D/expected.err) lines"
