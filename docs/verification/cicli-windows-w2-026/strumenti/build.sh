#!/bin/bash
# Builds the verifier in VM A from the COMMITTED tree and records where it comes from (#430): build.sh <build number>
# Refuses a tree with changes in the code (crates/, apps/, xtask/, Cargo.toml, Cargo.lock), so the commit the log names is the code that was built;
# makes the source archive from HEAD, has the guest build it, and writes the line the build job reports (commit and SHA-256 of the binary) to
# built-from-<N>.txt beside this folder. make-jobs.py refuses a cycle whose build has no such file, and every cycle job checks the binary against it.
set -euo pipefail
N=$1
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
root=$(git -C "$D" rev-parse --show-toplevel)
R=/var/tmp/shift-win-ax42.QUvioO8u/relay
if [ -n "$(git -C "$root" status --porcelain -- crates apps xtask Cargo.toml Cargo.lock)" ]; then
  echo "the tree has changes in the code (crates/, apps/, xtask/, Cargo.toml, Cargo.lock): commit them first, so BUILT-FROM tells the truth" >&2; exit 1
fi
commit=$(git -C "$root" rev-parse HEAD)
tmp=$(mktemp -d); trap 'rm -rf "${tmp:?}"' EXIT
git -C "$root" archive --format=tar.gz -o "$tmp/src.tgz" HEAD -- . ':!docs/verification' ':!ee' ':!specs' ':!docs/screenshots' ':!docs/prove-210-ricevute' ':!docs/prove-211-linux' ':!docs/prove-223-linux'
PFX=$(grep -o "w[0-9]-" "$D/cycle.sh" | head -1 | tr -d '-')
cp "$tmp/src.tgz" "$R/files/${PFX}-src$N.tgz"
job="$R/jobs/${PFX}-000-build$N"
sed -e "s/@@N@@/$N/" -e "s/@@COMMIT@@/$commit/" "$D/build-job.ps1" > "$job.ps1"
for i in $(seq 1 600); do [ -f "$R/out/${PFX}-000-build$N" ] && break; sleep 3; done
[ -f "$R/out/${PFX}-000-build$N" ] || { echo "TIMEOUT: the build job gave no output" >&2; exit 1; }
line=$(grep -m1 '^BUILT-FROM ' "$R/out/${PFX}-000-build$N" | sed 's/^BUILT-FROM //' | tr -d '\r')
[[ "$line" =~ ^commit=${commit}\ launcher-binary-sha256=[0-9a-f]{64}$ ]] || { echo "the build did not report BUILT-FROM for $commit: $(tail -3 "$R/out/${PFX}-000-build$N")" >&2; exit 1; }
echo "$line" > "$LOT/built-from-$N.txt"
echo "BUILT-FROM $line"
