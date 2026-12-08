#!/bin/bash
# On the host: send the probe and the release files of one app to the guest, run the cycle there, bring the proof back.
# Usage: ciclo-servizio.sh <id> <port> <path> <entry> "<user dirs>" "<kept files>"   Env: SHIFT_GUEST (the guest folder)
set -euo pipefail
id=$1; port=$2; path=$3; entry=$4; dirs=${5:-}; keep=${6:-}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../.." && pwd)
G=${SHIFT_GUEST:?}
o="-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR -i $G/guest_ed25519"
w=$root/target/archivi/ciclo/$id
# What the cycle runs: the commit the probe was built from (and whether the tree had changes) and the SHA-256 of the
# compiled binary; the guest writes both into the log, so a report says which code it proves.
commit=$(git -C "$root" rev-parse HEAD)
git -C "$root" diff --quiet HEAD -- crates Cargo.toml Cargo.lock || commit="$commit+uncommitted-changes"
binary=$(sha256sum "$root/target/debug/archivi-ciclo" | cut -d' ' -f1)
ssh $o -p 46231 ubuntu@127.0.0.1 "rm -rf ~/c/$id && mkdir -p ~/c/$id"
scp $o -P 46231 -q "$root/target/debug/archivi-ciclo" "$w"/*.json "$w"/*.sha256 "$here/ciclo-servizio-guest.sh" ubuntu@127.0.0.1:c/$id/
ssh $o -p 46231 ubuntu@127.0.0.1 "SHIFT_COMMIT='$commit' SHIFT_BINARY_SHA256='$binary' bash ~/c/$id/ciclo-servizio-guest.sh '$id' '$port' '$path' '$entry' '$dirs' '$keep'" | tee "$w/run.out"
out=$here/../$id; mkdir -p "$out"
scp $o -P 46231 -q -r ubuntu@127.0.0.1:c/$id/proof/. "$out/"
cp "$w/proof/hashes.tsv" "$out/hashes.tsv"
