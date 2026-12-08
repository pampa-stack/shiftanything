#!/bin/bash
# One Windows C cycle in VM A: cycle.sh <apps/config.json> <out-dir> <run-tag>
# Writes the app's three jobs and release JSON files, sends them to the relay one after the other (the guest runs jobs
# in name order, so each waits for the previous output), stops at the first step that fails, and collects the logs and
# the guest's window captures in <out-dir>. Needs the relay's files/jobs/out/up folders (ACL for the user) and the
# verifier build and c363common.ps1 already in the guest.
set -u
CFG=$1; OUT=$2; TAG=$3
R=/var/tmp/shift-win-ax42.QUvioO8u/relay; D=$(cd "$(dirname "$0")" && pwd)
ID=$(python3 -c "import json,sys;print(json.load(open('$CFG'))['id'])")
J=$(mktemp -d); MARK="$J/.start"; : > "$MARK"; mkdir -p "$OUT"; python3 "$D/make-jobs.py" "$CFG" "$J"
# the release JSON files go to the guest first
for f in "$J"/*.json; do cp "$f" "$R/files/c363-rel-$(basename "$f" | tr -c 'A-Za-z0-9.\n-' '_')"; done
{ echo '$ProgressPreference="SilentlyContinue"; $ErrorActionPreference="Stop"; New-Item -ItemType Directory -Force C:\sq\ct363\releases | Out-Null'; for f in "$J"/*.json; do b=$(basename "$f"); u=c363-rel-$(echo "$b" | tr -c 'A-Za-z0-9.\n-' '_'); echo "Invoke-WebRequest http://10.0.2.2:8765/f/$u -OutFile 'C:\\sq\\ct363\\releases\\$b' -UseBasicParsing"; done; } > "$R/jobs/c363-$TAG-0.ps1"
wait_out() { for i in $(seq 1 1200); do [ -f "$R/out/$1" ] && return 0; sleep 3; done; return 1; }
wait_out "c363-$TAG-0" || { echo TIMEOUT setup; exit 1; }
[ -z "${STEPS:-}" ] && : > "$OUT/cycle.log"
for step in ${STEPS:-r a b c}; do
  cp "$J/$ID-$step.ps1" "$R/jobs/c363-$TAG-$step.ps1"
  wait_out "c363-$TAG-$step" || { echo "TIMEOUT $step" | tee -a "$OUT/cycle.log"; exit 1; }
  echo "##### step $step $(date -u +%FT%TZ)" >> "$OUT/cycle.log"; cat "$R/out/c363-$TAG-$step" >> "$OUT/cycle.log"
  if grep -q '^ERROR\|STEP_FAILED\|FullyQualifiedErrorId' "$R/out/c363-$TAG-$step"; then echo "CYCLE_STOPPED $ID at $step" | tee -a "$OUT/cycle.log"; exit 1; fi
done
for f in "$R/up/$ID"-*.png; do [ -f "$f" ] && [ "$f" -nt "$MARK" ] && cp "$f" "$OUT/$(basename "$f" | sed "s/^$ID-//")"; done
echo "CYCLE_DONE $ID" | tee -a "$OUT/cycle.log"
