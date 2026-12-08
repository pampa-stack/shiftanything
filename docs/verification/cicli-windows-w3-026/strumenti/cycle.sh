#!/bin/bash
# One W3 cycle in VM A: cycle.sh <apps/config.json> <out-dir> <run-tag>
# Writes the app's three jobs and release JSON files, sends them to the relay one after the other (the guest runs jobs
# in name order, so each waits for the previous output), stops at the first step that fails, and collects the logs and
# the guest's window captures in <out-dir>. Needs the relay's files/jobs/out/up folders (ACL for the user) and the
# verifier build and w3common.ps1 already in the guest.
set -u
CFG=$1; OUT=$2; TAG=$3
R=/var/tmp/shift-win-ax42.QUvioO8u/relay; D=$(cd "$(dirname "$0")" && pwd)
ID=$(python3 -c "import json,sys;print(json.load(open('$CFG'))['id'])")
J=$(mktemp -d); mkdir -p "$OUT"; python3 "$D/make-jobs.py" "$CFG" "$J"
# the release JSON files go to the guest first
for f in "$J"/*.json; do cp "$f" "$R/files/w3-rel-$(basename "$f" | tr -c 'A-Za-z0-9.\n-' '_')"; done
{ echo '$ProgressPreference="SilentlyContinue"; $ErrorActionPreference="Stop"; New-Item -ItemType Directory -Force C:\sq\w3\releases | Out-Null'; for f in "$J"/*.json; do b=$(basename "$f"); u=w3-rel-$(echo "$b" | tr -c 'A-Za-z0-9.\n-' '_'); echo "Invoke-WebRequest http://10.0.2.2:8765/f/$u -OutFile 'C:\\sq\\w3\\releases\\$b' -UseBasicParsing"; done; } > "$R/jobs/w3-$TAG-0.ps1"
wait_out() { for i in $(seq 1 400); do [ -f "$R/out/$1" ] && return 0; sleep 3; done; return 1; }
wait_out "w3-$TAG-0" || { echo TIMEOUT setup; exit 1; }
: > "$OUT/cycle.log"
for step in r a b c; do
  cp "$J/$ID-$step.ps1" "$R/jobs/w3-$TAG-$step.ps1"
  wait_out "w3-$TAG-$step" || { echo "TIMEOUT $step" | tee -a "$OUT/cycle.log"; exit 1; }
  echo "##### step $step $(date -u +%FT%TZ)" >> "$OUT/cycle.log"; cat "$R/out/w3-$TAG-$step" >> "$OUT/cycle.log"
  if head -3 "$R/out/w3-$TAG-$step" | grep -q '^ERROR\|STEP_FAILED'; then echo "CYCLE_STOPPED $ID at $step" | tee -a "$OUT/cycle.log"; exit 1; fi
done
# Every cycle log says where the verifier comes from (#430): the three steps each print BUILT-FROM; without them the cycle is not a proof.
# (the guest's lines end with CR LF: the carriage returns go before the lines are matched)
if [ "$(tr -d '\r' < "$OUT/cycle.log" | grep -c '^BUILT-FROM commit=[0-9a-f]\{40\} launcher-binary-sha256=[0-9a-f]\{64\}$')" -lt 3 ]; then echo "CYCLE_REFUSED $ID: the log has no BUILT-FROM line in each of the three steps" | tee -a "$OUT/cycle.log"; exit 1; fi
for f in open-old open-new; do [ -f "$R/up/$ID-$f.png" ] && cp "$R/up/$ID-$f.png" "$OUT/$f.png"; done
echo "CYCLE_DONE $ID" | tee -a "$OUT/cycle.log"
