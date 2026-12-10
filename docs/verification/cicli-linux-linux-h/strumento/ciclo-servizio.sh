#!/bin/bash
# On the host: send the probe and the release files of one app to the guest, run the cycle there, bring the proof back.
# Usage: ciclo-servizio.sh <id> <port> <path> <entry> "<user dirs>" "<kept files>"   Env: SHIFT_GUEST (the guest folder)
set -euo pipefail
id=$1; port=$2; path=$3; entry=$4; dirs=${5:-}; keep=${6:-}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../.." && pwd)
G=${SHIFT_GUEST:?}
o="-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR -i $G/guest_ed25519"
w=$root/target/archivi/ciclo/$id
# What the cycle runs, and what the report says it ran: the script builds the probe itself from the committed tree (a
# tree with changes is refused), so the commit it writes is the one the binary comes from, and then hashes that binary.
if [ -n "$(git -C "$root" status --porcelain -- crates Cargo.toml Cargo.lock)" ]; then
    echo "the tree has changes in crates/, Cargo.toml or Cargo.lock: commit them first, so BUILT-FROM tells the truth" >&2; exit 1
fi
commit=$(git -C "$root" rev-parse HEAD)
bin_dir=$root/crates/native/src/bin
[ ! -e "$bin_dir" ] || { echo "$bin_dir exists already; remove it first" >&2; exit 1; }
mkdir -p "$bin_dir"; trap 'rm -rf "$bin_dir"' EXIT
git -C "$root" show "HEAD:docs/verification/cicli-linux-linux-h/strumento/archivi-ciclo.rs" > "$bin_dir/archivi-ciclo.rs"
(cd "$root" && CARGO_TARGET_DIR="$root/target" cargo build -p artcraft-launcher-native --bin archivi-ciclo)
rm -rf "$bin_dir"; trap - EXIT
binary=$(sha256sum "$root/target/debug/archivi-ciclo" | cut -d' ' -f1)
ssh $o -p ${SHIFT_PORT:-46240} ubuntu@127.0.0.1 "rm -rf ~/c/$id && mkdir -p ~/c/$id"
scp $o -P ${SHIFT_PORT:-46240} -q "$root/target/debug/archivi-ciclo" "$w"/*.json "$w"/*.sha256 "$here/ciclo-servizio-guest.sh" ubuntu@127.0.0.1:c/$id/
ssh $o -p ${SHIFT_PORT:-46240} ubuntu@127.0.0.1 "SHIFT_KEYFILE='${SHIFT_KEYFILE:-}' SHIFT_ABSENT='${SHIFT_ABSENT:-}' SHIFT_COMMIT='$commit' SHIFT_BINARY_SHA256='$binary' bash ~/c/$id/ciclo-servizio-guest.sh '$id' '$port' '$path' '$entry' '$dirs' '$keep'" | tee "$w/run.out"
out=$here/../$id; mkdir -p "$out"
scp $o -P ${SHIFT_PORT:-46240} -q -r ubuntu@127.0.0.1:c/$id/proof/. "$out/"
cp "$w/proof/hashes.tsv" "$out/hashes.tsv"
