#!/bin/bash
# Fills in a job template and runs it in VM A through the relay: run-job.sh <template.ps1> <job id> <out log> [gap seconds]
# @@N@@ is the build number (3), @@BUILT@@ the BUILT-FROM line the host recorded for the generic/measure binary, @@GAP@@ the pause of the idle look.
# The log must hold the BUILT-FROM line the host expects; the job id is a fresh name (a used one is refused).
set -euo pipefail
T=$1; ID=$2; OUT=$3; GAP=${4:-600}; N=3
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D"); R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
[[ "$ID" =~ ^[A-Za-z0-9-]{1,60}$ ]] || { echo "bad job id" >&2; exit 2; }
if grep -q '\$Exe=.C:.sq.w7.measure' "$T"; then kind=measure; else kind=generic; fi
built=$(cat "$LOT/built-from-$N-$kind.txt")
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT
sed -e "s/@@N@@/$N/g" -e "s/@@BUILT@@/$built/" -e "s/@@GAP@@/$GAP/g" "$T" > "$tmp"
[ ! -e "$R/out/$ID" ] 2>/dev/null || { echo "job $ID was used before" >&2; exit 1; }
sudo -n cp "$tmp" "$R/jobs/$ID.ps1"
for i in $(seq 1 ${SHIFT_WAIT:-1200}); do sudo -n test -f "$R/out/$ID" && break; sleep 3; done
sudo -n test -f "$R/out/$ID" || { echo "TIMEOUT: no output for $ID" >&2; exit 1; }
sudo -n cat "$R/out/$ID" | tr -d '\r' > "$OUT"
grep -c "BUILT-FROM commit=" "$OUT" | sed 's/^/BUILT_FROM_LINES=/'
