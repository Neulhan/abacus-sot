#!/usr/bin/env bash
# 원본(build/abacus)으로 기대값을 다시 만든다. 사용: ./dev bash sot/cases/regen.sh
# 항목 형식과 실행 조건은 compare/run.sh 와 같다(env -i, TZ=UTC, HOME=작업 폴더, ABACUS=실행 파일).
# 항목 폴더 구성: cmd, a.dat(저널이 있으면), expected.out/err/code
cd /work/sot/cases || exit 2
ABACUS_BIN=/work/build/abacus
TMP=$(mktemp -d)
while IFS='|' read -r name journal cmd; do
  [ -n "$name" ] || continue
  d=$name
  rm -rf "$d"; mkdir "$d"
  [ -n "$journal" ] && cp "_src/$journal.dat" "$d/a.dat"
  printf '%s\n' "$cmd" > "$d/cmd"
  rm -rf "$TMP/w"; mkdir "$TMP/w"; cp -R "$d"/. "$TMP/w"/
  ( cd "$TMP/w" && env -i PATH="$PATH" ABACUS="$ABACUS_BIN" TZ=UTC HOME="$TMP/w" \
      timeout 10 bash ./cmd >"$TMP/o" 2>"$TMP/e"; echo $? >"$TMP/c" )
  cp "$TMP/o" "$d/expected.out"; cp "$TMP/e" "$d/expected.err"; cp "$TMP/c" "$d/expected.code"
done < specs.txt
rm -rf "$TMP"
