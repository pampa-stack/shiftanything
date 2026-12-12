#!/bin/bash
# Puts the files the guest needs in the relay and runs prep-job.ps1 (utente standard, installatore di prova compilato nel guest, child-job.ps1): prep.sh
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D"); R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
sudo -n cp "$D/w7common.ps1" "$R/files/w7-common.ps1"; sudo -n cp "$D/hostile_setup.rs" "$R/files/w7-hostile_setup.rs"; sudo -n cp "$D/child-job.ps1" "$R/files/w7-child-job.ps1"
id=w7-prep-$(date +%s); sudo -n cp "$D/prep-job.ps1" "$R/jobs/$id.ps1"
for i in $(seq 1 200); do sudo -n test -f "$R/out/$id" && break; sleep 3; done
sudo -n cat "$R/out/$id" | tr -d '\r' | tee "$LOT/log/prep.log"; sudo -n rm -f -- "$R/out/$id"
