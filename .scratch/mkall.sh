#!/usr/bin/env bash
# inside docker: mkall.sh <command-name> <specfile in /work/.scratch>; lines: name|cmd text|files
C=$1
while IFS='|' read -r name cmd files; do
  [ -z "$name" ] && continue
  # shellcheck disable=SC2086
  bash /work/.scratch/mk.sh "$C" "$name" "$cmd" $files
done < "/work/.scratch/$2"
