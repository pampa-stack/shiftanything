#!/bin/bash
# One W2 cycle in VM A: cycle.sh <apps/config.json> <out-dir> <run-tag>
# Writes the app's three jobs and release JSON files, sends them to the relay one after the other (the guest runs jobs
# in name order, so each waits for the previous output), stops at the first step that fails, and collects the logs and
# the guest's window captures in <out-dir>. Needs the relay's files/jobs/out/up folders (ACL for the user) and the
# verifier build and w2common.ps1 already in the guest.
set -u
CFG=$1; OUT=$2; TAG=$3
R=/var/tmp/shift-win-ax42.QUvioO8u/relay; D=$(cd "$(dirname "$0")" && pwd)
ID=$(python3 -c "import json,sys;print(json.load(open('$CFG'))['id'])")
J=$(mktemp -d); mkdir -p "$OUT"; python3 "$D/make-jobs.py" "$CFG" "$J"
# the release JSON files go to the guest first
for f in "$J"/*.json; do cp "$f" "$R/files/w2-rel-$(basename "$f" | tr -c 'A-Za-z0-9.\n-' '_')"; done
{ echo '$ProgressPreference="SilentlyContinue"; $ErrorActionPreference="Stop"; New-Item -ItemType Directory -Force C:\sq\w2\releases | Out-Null'; for f in "$J"/*.json; do b=$(basename "$f"); u=w2-rel-$(echo "$b" | tr -c 'A-Za-z0-9.\n-' '_'); echo "Invoke-WebRequest http://10.0.2.2:8765/f/$u -OutFile 'C:\\sq\\w2\\releases\\$b' -UseBasicParsing"; done; } > "$R/jobs/w2-$TAG-0.ps1"
wait_out() { for i in $(seq 1 400); do [ -f "$R/out/$1" ] && return 0; sleep 3; done; return 1; }
wait_out "w2-$TAG-0" || { echo TIMEOUT setup; exit 1; }
: > "$OUT/cycle.log"
for step in r a b c; do
  cp "$J/$ID-$step.ps1" "$R/jobs/w2-$TAG-$step.ps1"
  wait_out "w2-$TAG-$step" || { echo "TIMEOUT $step" | tee -a "$OUT/cycle.log"; exit 1; }
  echo "##### step $step $(date -u +%FT%TZ)" >> "$OUT/cycle.log"; cat "$R/out/w2-$TAG-$step" >> "$OUT/cycle.log"
  # the whole output of the step is read for a failure, not its first lines (#443)
  if ! python3 -I "$D/controlla-ciclo.py" step "$R/out/w2-$TAG-$step" 2>> "$OUT/cycle.log"; then echo "CYCLE_STOPPED $ID at $step" | tee -a "$OUT/cycle.log"; exit 1; fi
done
# Every cycle log says where the verifier comes from (#430): each of the steps a, b and c holds exactly one BUILT-FROM line, the three are identical and are the
# line the host recorded for this build (built-from-<N>.txt); no step holds an error anywhere (#443). Without that the cycle is not a proof.
BUILD=$(python3 -c "import json,sys;print(json.load(open('$CFG'))['build'])")
if ! python3 -I "$D/controlla-ciclo.py" log "$OUT/cycle.log" --expect "$D/../built-from-$BUILD.txt" 2>> "$OUT/cycle.log"; then echo "CYCLE_REFUSED $ID: the log does not pass the check (see the lines above)" | tee -a "$OUT/cycle.log"; exit 1; fi
for f in open-old open-new; do [ -f "$R/up/$ID-$f.png" ] && cp "$R/up/$ID-$f.png" "$OUT/$f.png"; done
echo "CYCLE_DONE $ID" | tee -a "$OUT/cycle.log"
