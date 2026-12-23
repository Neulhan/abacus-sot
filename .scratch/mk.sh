#!/usr/bin/env bash
# usage (inside ./dev): mk.sh <command-name> <data-file> <cases-file>
# cases-file lines: name|arguments after "$ABACUS" (data file is a.dat)
set -u
cmdname=$1; data=$2; cases=$3
root=/work/compare/full/$cmdname
mkdir -p "$root"
n=0
while IFS='|' read -r name args; do
  [ -z "$name" ] && continue
  n=$((n+1))
  d=$root/$name
  rm -rf "$d"; mkdir -p "$d"
  if [ -d "$data" ]; then cp -R "$data"/. "$d"/; rm -f "$d/cases.txt"; else cp "$data" "$d/a.dat"; fi
  printf '%s\n' "\"\$ABACUS\" $args" > "$d/cmd"
  w=$(mktemp -d); cp -R "$d"/. "$w"/
  ( cd "$w" && env -i PATH="$PATH" ABACUS=/work/build/abacus TZ=UTC HOME="$w" timeout 10 bash ./cmd >"$d/expected.out" 2>"$d/expected.err"; echo $? >"$d/expected.code" )
  rm -rf "$w"
done < "$cases"
echo "made $n"
