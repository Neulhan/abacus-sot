#!/usr/bin/env bash
# inside docker: batch.sh <journal> <file-with-one-arglist-per-line>
J=$1
while IFS= read -r line; do
  [ -z "$line" ] && continue
  echo "## $line"
  eval "set -- $line"
  LINES_MAX=${LINES_MAX:-8} bash /work/.scratch/cmp.sh "$J" "$@" 2>&1 | head -${HEAD_MAX:-12}
done < "$2"
