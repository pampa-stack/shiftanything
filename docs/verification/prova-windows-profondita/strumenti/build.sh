#!/bin/bash
# Builds the verifier in VM A from the COMMITTED tree and records where it comes from (#430): build.sh <build number>
# Refuses a tree with changes in the code (crates/, apps/, xtask/, Cargo.toml, Cargo.lock), so the commit the log names is the code that was built;
# makes the source archive from HEAD, has the guest build it, and writes the line the build job reports (commit and SHA-256 of the binary) to
# built-from-<N>.txt beside this folder. make-jobs.py refuses a cycle whose build has no such file, and every cycle job checks the binary against it.
# The build number is digits only (it goes into file names and PowerShell) and a number already used is refused, so an old output is never taken for the new build.
# SHIFT_RELAY names the relay folder (tests use their own); nothing here removes a folder or a path built from an argument.
set -euo pipefail
N=${1:-}
[[ "$N" =~ ^[0-9]{1,6}$ ]] || { echo "the build number must be 1 to 6 digits, got: '${N}'" >&2; exit 2; }
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
root=$(git -C "$D" rev-parse --show-toplevel)
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
PFX=$(grep -o -m1 "w[0-9]-" "$D/cycle.sh" | tr -d '-')
[[ "$PFX" =~ ^w[0-9]$ ]] || { echo "cannot read the lot's job prefix from cycle.sh" >&2; exit 2; }
if [ -n "$(git -C "$root" status --porcelain -- crates apps xtask Cargo.toml Cargo.lock)" ]; then
  echo "the tree has changes in the code (crates/, apps/, xtask/, Cargo.toml, Cargo.lock): commit them first, so BUILT-FROM tells the truth" >&2; exit 1
fi
# A number that was used before is refused: its record, its archive, its job or its output may still be there.
for used in "$LOT/built-from-$N.txt" "$R/files/${PFX}-src$N.tgz" "$R/jobs/${PFX}-000-build$N.ps1" "$R/out/${PFX}-000-build$N"; do
  [ ! -e "$used" ] || { echo "build $N was used before ($used exists): take a new number" >&2; exit 1; }
done
commit=$(git -C "$root" rev-parse HEAD)
tmp=$(mktemp -d)
trap 'rm -f "$tmp/src.tgz"; rmdir "$tmp" 2>/dev/null || true' EXIT
git -C "$root" archive --format=tar.gz -o "$tmp/src.tgz" HEAD -- . ':!docs/verification' ':!ee' ':!specs' ':!docs/screenshots' ':!docs/prove-210-ricevute' ':!docs/prove-211-linux' ':!docs/prove-223-linux'
cp "$tmp/src.tgz" "$R/files/${PFX}-src$N.tgz"
sed -e "s/@@N@@/$N/" -e "s/@@COMMIT@@/$commit/" "$D/build-job.ps1" > "$R/jobs/${PFX}-000-build$N.tmp"
mv "$R/jobs/${PFX}-000-build$N.tmp" "$R/jobs/${PFX}-000-build$N.ps1"
for i in $(seq 1 ${SHIFT_BUILD_WAIT:-600}); do [ -f "$R/out/${PFX}-000-build$N" ] && break; sleep ${SHIFT_POLL:-3}; done
[ -f "$R/out/${PFX}-000-build$N" ] || { echo "TIMEOUT: the build job gave no output" >&2; exit 1; }
line=$(grep -m1 '^BUILT-FROM ' "$R/out/${PFX}-000-build$N" | sed 's/^BUILT-FROM //' | tr -d '\r' || true)
[[ "$line" =~ ^commit=${commit}\ launcher-binary-sha256=[0-9a-f]{64}$ ]] || { echo "the build did not report BUILT-FROM for $commit: $(tail -3 "$R/out/${PFX}-000-build$N")" >&2; exit 1; }
echo "$line" > "$LOT/built-from-$N.txt"
for t in generic measure; do
  extra=$(grep -m1 "^BUILT-FROM-$t " "$R/out/${PFX}-000-build$N" | sed "s/^BUILT-FROM-$t //" | tr -d '\r' || true)
  [[ "$extra" =~ ^commit=${commit}\ launcher-binary-sha256=[0-9a-f]{64}$ ]] || { echo "the build did not report BUILT-FROM-$t for $commit" >&2; exit 1; }
  echo "$extra" > "$LOT/built-from-$N-$t.txt"
done
echo "BUILT-FROM $line"
