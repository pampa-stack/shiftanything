#!/bin/bash
# One cycle of the AX42 lot: job a (install old, open), capture, job b (update, open), capture, job c
# (remove, check). Needs root for the relay and the QMP socket: sudo ./cycle-ax42.sh <app> <out-dir>
set -u
APP=$1; E=$2; ROOT=/var/tmp/shift-win-ax42.QUvioO8u; R=$ROOT/relay; D=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$E"; : > "$E/cycle.log"
run() {
  local id="sax42-$APP-$1-$(date +%s)"
  cp "$D/jobs/$APP-$1.ps1" "$R/jobs/$id.ps1"
  for i in $(seq 1 1500); do [ -f "$R/out/$id" ] && break; sleep 3; done
  [ -f "$R/out/$id" ] || { echo "TIMEOUT $id" | tee -a "$E/cycle.log"; exit 1; }
  cp "$R/out/$id" "$E/last.out"; cat "$R/out/$id" >> "$E/cycle.log"
  if grep -q STEP_FAILED "$E/last.out"; then echo "CYCLE_STOPPED $APP at $1" | tee -a "$E/cycle.log"; exit 1; fi
}
shot() { echo "### capture $1 $(date -u +%FT%TZ)" >> "$E/shot.log"; python3 "$D/qmpshot-ax42.py" "$ROOT" "$E/$1" "$E/last.out" >> "$E/shot.log" 2>&1; }
run a; shot open-old.png; run b; shot open-new.png; run c
rm -f "$E/last.out"; echo "CYCLE_DONE $APP"
