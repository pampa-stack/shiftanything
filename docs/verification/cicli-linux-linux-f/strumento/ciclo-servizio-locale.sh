#!/bin/bash
# On VPS1 (no VM): run the cycle of one service in a folder of its own and bring the proof into the repo.
# Usage: servizio-locale.sh <id> <port> <path> <entry> "<user dirs>" "<kept files>"   Env: SHIFT_WORK, PROBE_COMMIT
set -euo pipefail
id=$1 port=$2 path=$3 entry=$4 dirs=${5:-} keep=${6:-}
repo=$(cd "$(dirname "$0")/.." && pwd)
H=${SHIFT_WORK:?}/h; mkdir -p "$H/c/$id"
cp "$repo/target-f/debug/archivi-ciclo" "$repo/rapporti/servizio-guest.sh" "$H/c/$id/"
cp "$SHIFT_WORK/ciclo/$id/"*.json "$SHIFT_WORK/ciclo/$id/"*.sha256 "$H/c/$id/"
HOME=$H PROBE_COMMIT=${PROBE_COMMIT:?} bash "$H/c/$id/servizio-guest.sh" "$id" "$port" "$path" "$entry" "$dirs" "$keep"
out=$repo/docs/verification/cicli-linux-linux-f/$id; mkdir -p "$out"
cp -r "$H/c/$id/proof/." "$out/"
cp "$SHIFT_WORK/ciclo/$id/proof/hashes.tsv" "$out/hashes.tsv"
