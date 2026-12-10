#!/bin/bash
# Prova viva canali terzi (f/canali-terzi-hash): 2 app Windows installate dal
# launcher nella VM A come utente standard W7Std, una sessione alla volta.
# Uso: flock ~/lavori/vm-a.lock docs/verification/canali-terzi/strumenti/run.sh
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); LOG=$(dirname "$D")/log; mkdir -p "$LOG"
RELAY=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
EXE=${1:-target/x86_64-pc-windows-gnu/release/examples/verify_windows_standard.exe}
test -f "$EXE" || { echo "manca l'esempio Windows: $EXE"; exit 1; }
sudo -n cp "$EXE" "$RELAY/files/terzi-vws.exe"
for job in ${JOBS:-openttd librepcb}; do
  case $job in
    openttd) A=openttd; R=rel-openttd-full;;
    librepcb) A=librepcb; R=rel-librepcb-full;;
    cloudcompare) A=cloudcompare; R=rel-cloudcompare-full;;
    aionui) A=aionui; R=rel-aionui-full;;
    portmaster) A=portmaster; R=rel-portmaster-full;;
    *) echo "job sconosciuto: $job"; exit 1;;
  esac
  sudo -n cp /tmp/entry-$A.json "$RELAY/files/terzi-entry-$job.json"
  sudo -n cp /tmp/$R.json "$RELAY/files/terzi-rel-$job.json"
done
for job in ${JOBS:-openttd librepcb}; do
  id="terzi-$job"
  sudo -n rm -f -- "$RELAY/out/$id"
  sudo -n cp "$D/job-$job.ps1" "$RELAY/jobs/$id.ps1"
  for i in $(seq 1 500); do sudo -n test -f "$RELAY/out/$id" && break; sleep 3; done
  sudo -n cat "$RELAY/out/$id" | tr -d '\r' > "$LOG/job-$job.log" || true
  sudo -n rm -f -- "$RELAY/out/$id"
  echo "== job-$job: $(grep -c . "$LOG/job-$job.log" 2>/dev/null || echo 0) righe; $(grep -m1 -E 'NOT_VM_A|MISMATCH|ERROR:|error' "$LOG/job-$job.log" 2>/dev/null || echo ok)"
done
for job in ${JOBS:-openttd librepcb}; do
  sudo -n rm -f -- "$RELAY/files/terzi-entry-$job.json" "$RELAY/files/terzi-rel-$job.json"
done
sudo -n rm -f -- "$RELAY/files/terzi-vws.exe"
