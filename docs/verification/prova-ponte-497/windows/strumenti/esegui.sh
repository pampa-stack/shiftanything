#!/bin/bash
# Runs the eight scripts in order through the relay of VM A and keeps what each printed in ../log/ (and the two captures in ../):
# esegui.sh <setup25.exe> <w7common.ps1>   (the setup is the one of the v0.25.0 release; its SHA-256 is checked in 1-installa, in the guest)
set -euo pipefail
SETUP=$1; COMMON=$2; D=$(cd "$(dirname "$0")" && pwd); LOG=$(dirname "$D")/log; mkdir -p "$LOG"
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}; TAG=${3:-r2}
sudo -n cp "$COMMON" "$R/files/w7-common.ps1"; sudo -n cp "$SETUP" "$R/files/p497-setup25.exe"
for f in "$D"/[0-7]-*.ps1; do
  b=$(basename "$f" .ps1); id="p497-$TAG-${b%%-*}"
  sudo -n cp "$f" "$R/jobs/$id.ps1"
  for i in $(seq 1 400); do sudo -n test -f "$R/out/$id" && break; sleep 3; done
  sudo -n cat "$R/out/$id" | tr -d '\r' > "$LOG/$b.log"; sudo -n rm -f -- "$R/out/$id"
  echo "== $b: $(grep -c . "$LOG/$b.log") lines; $(grep -m1 -E 'NOT_VM_A|MISMATCH|NOT_OUR|ERROR:' "$LOG/$b.log" || echo ok)"
  case $b in 4-*|2-*|5-*) ;; esac
done
for n in p497-a.png p497-up.png p497-final.png; do sudo -n test -f "$R/up/$n" && { sudo -n cp "$R/up/$n" "$(dirname "$D")/$n"; sudo -n chown "$(id -u)" "$(dirname "$D")/$n"; sudo -n rm -f -- "$R/up/$n"; }; done
sudo -n rm -f -- "$R/files/w7-common.ps1" "$R/files/p497-setup25.exe"
