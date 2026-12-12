#!/bin/bash
# Live proof of #512 in VM A: builds the proof driver, ships it, runs both cases, saves the log.
# Usage: run-512.sh [build-number, default 1]. Inside flock ~/lavori/vm-a.lock, one session at a time.
# The driver source lives in strumenti/ (tracked); a copy is placed in crates/native/examples only
# for the build and removed afterwards, so the fix itself stays clean.
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
N=${1:-1}
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
SRC="$D/verify_windows_hung512.rs"
DST="crates/native/examples/verify_windows_hung512.rs"
[ ! -e "$DST" ] || { echo "refusing: $DST already exists" >&2; exit 1; }
cp "$SRC" "$DST"
trap 'rm -f "$DST"' EXIT
X="target/x86_64-pc-windows-gnu/release/examples/verify_windows_hung512.exe"
flock ~/lavori/cargo.lock systemd-run --user --scope -q nice -n 10 cargo build --release --example verify_windows_hung512 --target x86_64-pc-windows-gnu
sha=$(sha256sum "$X" | cut -d' ' -f1)
commit=$(git rev-parse HEAD)
driver_sha=$(sha256sum "$SRC" | cut -d' ' -f1)
line="commit=$commit launcher-binary-sha256=$sha"
rec="$LOT/built-from-$N-hung512.txt"
[ ! -e "$rec" ] || { echo "build $N was used before ($rec exists)" >&2; exit 1; }
echo "$line" > "$rec"
echo "driver-sha256=$driver_sha" > "$LOT/built-from-$N-driver.txt"
sudo -n cp "$X" "$R/files/w7-512-hung$N.exe"
sudo -n cp docs/verification/staging-pulito-504/strumenti/w7common.ps1 "$R/files/w7-512-w7common.ps1"
sudo -n cp "$D/w7hung.cmd" "$R/files/w7-512-w7hung.cmd"
sudo -n cp "$D/w7hang.cmd" "$R/files/w7-512-w7hang.cmd"
tmp=$(mktemp); trap 'rm -f "$tmp" "$DST"' EXIT
sed -e "s/@@N@@/$N/g" -e "s/@@BUILT@@/$line/" -e "s/@@SHA@@/$sha/" -e "s/@@LONGEST@@/90/" "$D/caso-512.ps1" > "$tmp"
ID="w7-512-$(date +%s)"
sudo -n cp "$tmp" "$R/jobs/$ID.ps1"
echo "JOB $ID submitted"
for i in $(seq 1 1500); do sudo -n test -f "$R/out/$ID" && break; sleep 3; done
sudo -n test -f "$R/out/$ID" || { echo "TIMEOUT: no output for $ID" >&2; exit 1; }
sudo -n cat "$R/out/$ID" | tr -d '\r' | tee "$LOT/log/caso-512-$N.log"
sudo -n rm -f -- "$R/out/$ID" "$R/files/w7-512-hung$N.exe" "$R/files/w7-512-w7common.ps1" "$R/files/w7-512-w7hung.cmd" "$R/files/w7-512-w7hang.cmd"
grep -c "BUILT-FROM commit=" "$LOT/log/caso-512-$N.log" | sed 's/^/BUILT_FROM_LINES=/'
