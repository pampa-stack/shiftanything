#!/bin/bash
# Submits the #504 staging job to VM A and collects its log: run-504.sh.
# The log must hold the BUILT-FROM line the host recorded for the generic binary.
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
N=${1:-4}
built=$(cat "$LOT/built-from-$N-generic.txt")
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT
sed -e "s/@@N@@/$N/g" -e "s/@@BUILT@@/$built/" "$D/staging-504.ps1" > "$tmp"
ID="w7-504-$(date +%s)"
[ ! -e "$R/out/$ID" ] 2>/dev/null || { echo "job $ID was used before" >&2; exit 1; }
sudo -n cp "$tmp" "$R/jobs/$ID.ps1"
echo "JOB $ID submitted"
for i in $(seq 1 1200); do sudo -n test -f "$R/out/$ID" && break; sleep 3; done
sudo -n test -f "$R/out/$ID" || { echo "TIMEOUT: no output for $ID" >&2; exit 1; }
sudo -n cat "$R/out/$ID" | tr -d '\r' | tee "$LOT/log/staging-504-$N.log"
sudo -n rm -f -- "$R/out/$ID"
grep -c "BUILT-FROM commit=" "$LOT/log/staging-504-$N.log" | sed 's/^/BUILT_FROM_LINES=/'
