#!/bin/bash
# usage: vmjob.sh <id> <file.ps1> [wait-secs]
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
cp "$2" "$R/jobs/$1.ps1" || exit 1
remaining=${3:-120}
while (( remaining > 0 )); do
  if test -f "$R/out/$1"; then cat "$R/out/$1"; exit 0; fi
  sleep 1
  ((remaining -= 1)) || true
done; echo "no output in time"; exit 1
