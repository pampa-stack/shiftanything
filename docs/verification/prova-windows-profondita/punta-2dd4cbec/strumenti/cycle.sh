#!/bin/bash
# One proof of the generic install in VM A: cycle.sh <config.json> <out-dir> <run-tag>
# Three jobs one after the other (the guest runs them in name order, each waiting for the previous output): a installs, b removes, c looks for what is left.
# The log must pass controlla-ciclo.py (one BUILT-FROM line per step, the same, as the build recorded, no error anywhere).
set -u
CFG=$1; OUT=$2; TAG=$3
R=/var/tmp/shift-win-ax42.QUvioO8u/relay; D=$(cd "$(dirname "$0")" && pwd)
ID=$(python3 -c "import json,sys;print(json.load(open('$CFG'))['id'])")
J=$(mktemp -d); mkdir -p "$OUT"; python3 "$D/make-jobs.py" "$CFG" "$J" || exit 1
# the entry and the release JSON go to the guest through the relay
for f in "$J"/*.json; do cp "$f" "$R/files/w7-$(basename "$f")"; done
wait_out() { for i in $(seq 1 400); do [ -f "$R/out/$1" ] && return 0; sleep 3; done; return 1; }
: > "$OUT/cycle.log"
for step in a b c; do
  cp "$J/$ID-$step.ps1" "$R/jobs/w7-$TAG-$step.ps1"
  wait_out "w7-$TAG-$step" || { echo "TIMEOUT $step" | tee -a "$OUT/cycle.log"; exit 1; }
  echo "##### step $step $(date -u +%FT%TZ)" >> "$OUT/cycle.log"; cat "$R/out/w7-$TAG-$step" >> "$OUT/cycle.log"
  if ! python3 -I "$D/controlla-ciclo.py" step "$R/out/w7-$TAG-$step" 2>> "$OUT/cycle.log"; then echo "CYCLE_STOPPED $ID at $step" | tee -a "$OUT/cycle.log"; exit 1; fi
done
BUILD=$(python3 -c "import json,sys;print(json.load(open('$CFG'))['build'])")
if ! python3 -I "$D/controlla-ciclo.py" log "$OUT/cycle.log" --expect "$D/../built-from-$BUILD.txt" 2>> "$OUT/cycle.log"; then echo "CYCLE_REFUSED $ID: the log does not pass the check" | tee -a "$OUT/cycle.log"; exit 1; fi
echo "CYCLE_DONE $ID" | tee -a "$OUT/cycle.log"
