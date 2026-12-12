#!/bin/bash
# usage: vmjob.sh <id> <file.ps1> [wait-secs]
set -u
if [[ $# -lt 2 || $# -gt 3 || ! $1 =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,120}$ || $1 == *..* || ! ${3:-120} =~ ^[1-9][0-9]*$ ]]; then
  echo 'usage: vmjob.sh <id> <file.ps1> [positive wait-secs]; id must not contain ..' >&2
  exit 2
fi
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
id=$1
if [[ ! -d "$R/jobs" || -L "$R/jobs" || ! -d "$R/out" || -L "$R/out" ]]; then
  echo "invalid relay directories: $R" >&2
  exit 1
fi
if [[ -e "$R/out/$id" || -L "$R/out/$id" || -e "$R/jobs/$id.ps1" || -L "$R/jobs/$id.ps1" ]]; then
  echo "job id already used: $id" >&2
  exit 1
fi
# Reserve the ID for the lifetime of the relay, including while a job runs.
mkdir -- "$R/jobs/.vmjob-$id.lock" 2>/dev/null || { echo "job id already used: $id" >&2; exit 1; }
# noclobber also protects files created by other relay clients.
(set -o noclobber; cat -- "$2" > "$R/jobs/$id.ps1") || exit 1
# The relay publishes out/<id> only after writing .<id>.part and renaming it.
remaining=${3:-120}
while (( remaining > 0 )); do
  if [[ -L "$R/out/$id" ]]; then
    echo "invalid output link: $id" >&2
    exit 1
  fi
  if [[ -f "$R/out/$id" ]]; then
    cat -- "$R/out/$id" || exit 1
    exit 0
  fi
  sleep 1
  ((remaining -= 1)) || true
done
echo 'no output in time' >&2
exit 1
