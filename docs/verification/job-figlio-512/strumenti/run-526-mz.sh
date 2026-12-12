#!/bin/bash
# MSI and ZIP paths of #526 in VM A, with reviewed present packages (DeskFlow 1.27.0 MSI,
# LocalSend 1.19.0 ZIP: file hash and size match their receipts). No catalog changes.
# Usage: run-526-mz.sh [build-number, default 8]. Inside flock ~/lavori/vm-a.lock, one session at a time.
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
N=${1:-8}
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
SRC="crates/native/examples/verify_windows_generic.rs"
X="target/x86_64-pc-windows-gnu/release/examples/verify_windows_generic.exe"
~/lavori/cargo-slot cargo build --release --example verify_windows_generic --target x86_64-pc-windows-gnu
sha=$(sha256sum "$X" | cut -d' ' -f1)
commit=$(git rev-parse HEAD)
line="commit=$commit launcher-binary-sha256=$sha"
rec="$LOT/built-from-$N-generic.txt"
[ ! -e "$rec" ] || { echo "build $N was used before ($rec exists)" >&2; exit 1; }
echo "$line" > "$rec"
sudo -n cp "$X" "$R/files/w7-526-generic$N.exe"
sudo -n cp docs/verification/staging-pulito-504/strumenti/w7common.ps1 "$R/files/w7-526-w7common.ps1"
sudo -n cp /var/tmp/shift-win-ax42.QUvioO8u/relay/files/ct026-localsend-1.19.0.zip "$R/files/w7-526-w7-526-localsend.zip"
sudo -n cp /var/tmp/shift-win-ax42.QUvioO8u/relay/files/deskflow-1.27.0.msi "$R/files/w7-526-w7-526-deskflow.msi"
run_one() {
  local tpl="$1" name="$2" wait="$3" psha="$4" psize="$5"
  local tmp; tmp=$(mktemp)
  sed -e "s/@@N@@/$N/g" -e "s#@@BUILT@@#$line#" -e "s/@@SHA@@/$sha/" -e "s/@@PKG_SHA@@/$psha/" -e "s/@@PKG_SIZE@@/$psize/" "$D/$tpl" > "$tmp"
  grep -q "@@" "$tmp" && { echo "unrendered placeholder in $tpl" >&2; exit 1; }
  local ID="w7-526-$(date +%s)"
  sudo -n cp "$tmp" "$R/jobs/$ID.ps1"
  rm -f "$tmp"
  echo "JOB $name $ID submitted"
  local i; for i in $(seq 1 "$wait"); do sudo -n test -f "$R/out/$ID" && break; sleep 3; done
  sudo -n test -f "$R/out/$ID" || { echo "TIMEOUT: no output for $ID" >&2; exit 1; }
  sudo -n cat "$R/out/$ID" | tr -d '\r' | tee "$LOT/log/caso-526-$name-$N.log"
  sudo -n rm -f -- "$R/out/$ID"
}
run_one job-526-zip.ps1 zip 400 1b131a225e30bb46c7b4ffee23577716b2d0605108aded27899375033ff69abc 26092132
run_one job-526-msi.ps1 msi 550 0ca5668c4731f5477d0b189bdb11196a2ca51281985d9d8c0757bf7f3b782d64 15953799
sudo -n rm -f -- "$R/files/w7-526-generic$N.exe" "$R/files/w7-526-w7common.ps1" "$R/files/w7-526-w7-526-localsend.zip" "$R/files/w7-526-w7-526-deskflow.msi"
grep -c "BUILT-FROM commit=" "$LOT/log"/caso-526-*-$N.log | sed 's/^/BUILT_FROM_LINES=/'
