cd /work
EXCL=" echo-after-dashdash repl-eof-no-newline repl-quit-prefix format-usage period-usage repl-no-journal opt-no-abbrev env-args-only reload-cmd "
OUT=/work/compare/full/cli-core
rm -rf $OUT
mkdir -p $OUT
n=0
while IFS=$'\t' read -r name cmd; do
  [ -z "$name" ] && continue
  case "$EXCL" in *" $name "*) continue;; esac
  d=$OUT/$name
  mkdir -p $d
  cp /work/scratch/a.dat $d/a.dat
  printf -- '--file a.dat\n--no-total\n' > $d/rc1
  printf 'bal\n\n# c\nreg\nbogus\nbal\n' > $d/s2
  printf 'bal --no-total\n# comment\n\neval 1+1\n' > $d/s1
  printf '; comment\n1 + 2\nx = 5\nx * 2\n' > $d/e1
  printf '%s\n' "$cmd" > $d/cmd
  w=$(mktemp -d)
  cp -R $d/. $w/
  rm -f $w/expected.*
  ( cd $w && env -i PATH="$PATH" ABACUS=/work/build/abacus TZ=UTC HOME="$w" timeout 10 bash ./cmd >$d/expected.out 2>$d/expected.err; echo $? >$d/expected.code )
  rm -rf $w
  n=$((n+1))
done < /work/scratch/cases.txt
echo "generated $n"
