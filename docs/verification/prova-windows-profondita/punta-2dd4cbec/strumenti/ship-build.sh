#!/bin/bash
# Puts the verifier binaries built on AX42 (cargo build --release --target x86_64-pc-windows-gnu, in the build worktree) into VM A
# and records where they come from: ship-build.sh <build number> <build worktree>
# The commit is the HEAD of the build worktree (the #484 tip plus the measuring example); the worktree must have no change in crates/.
# For every binary the guest downloads it through the relay, checks the SHA-256 the host computed and writes "<binary>.built-from"
# (what Built-From in w7common.ps1 reads); the host writes built-from-<N>*.txt beside this folder (what make-jobs.py reads).
set -euo pipefail
N=${1:-}; B=${2:-}
[[ "$N" =~ ^[0-9]{1,6}$ ]] || { echo "the build number must be 1 to 6 digits" >&2; exit 2; }
[ -d "$B/.git" ] || [ -f "$B/.git" ] || { echo "no build worktree: $B" >&2; exit 2; }
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
[ -z "$(git -C "$B" status --porcelain -- crates apps xtask Cargo.toml Cargo.lock)" ] || { echo "the build worktree has uncommitted changes in the code" >&2; exit 1; }
commit=$(git -C "$B" rev-parse HEAD)
X="$B/target/x86_64-pc-windows-gnu/release/examples"
job=$(mktemp); trap 'rm -f "$job"' EXIT
{ echo "\$ErrorActionPreference='Stop'; \$ProgressPreference='SilentlyContinue'"
  echo "if (\$env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\\sq\\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\\sq\\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A' }"
  echo "New-Item -ItemType Directory -Force C:\\sq\\w7 | Out-Null"; } > "$job"
for pair in verify:verify_windows_standard generic:verify_windows_generic; do
  t=${pair%%:*}; ex=${pair##*:}
  [ -f "$X/$ex.exe" ] || { echo "missing $X/$ex.exe" >&2; exit 1; }
  sha=$(sha256sum "$X/$ex.exe" | cut -d' ' -f1)
  line="commit=$commit launcher-binary-sha256=$sha"
  case $t in verify) rec="$LOT/built-from-$N.txt";; *) rec="$LOT/built-from-$N-$t.txt";; esac
  [ ! -e "$rec" ] || { echo "build $N was used before ($rec exists)" >&2; exit 1; }
  echo "$line" > "$rec"
  sudo -n cp "$X/$ex.exe" "$R/files/w7-$t$N.exe"
  cat >> "$job" <<PS
Invoke-WebRequest 'http://10.0.2.2:8765/f/w7-$t$N.exe' -OutFile 'C:\\sq\\w7\\$t$N.exe' -UseBasicParsing
\$h = (Get-FileHash 'C:\\sq\\w7\\$t$N.exe' -Algorithm SHA256).Hash.ToLower()
if (\$h -ne '$sha') { throw "BUILD_MISMATCH $t: the guest got \$h, the host sent $sha" }
Set-Content -Path 'C:\\sq\\w7\\$t$N.exe.built-from' -Value '$line' -Encoding ASCII
"SHIPPED $t$N \$h bytes=\$((Get-Item 'C:\\sq\\w7\\$t$N.exe').Length)"
PS
done
sudo -n cp "$job" "$R/jobs/w7-ship$N.ps1"
for i in $(seq 1 120); do sudo -n test -f "$R/out/w7-ship$N" && break; sleep 3; done
sudo -n cat "$R/out/w7-ship$N"
for t in verify generic; do sudo -n rm -f -- "$R/files/w7-$t$N.exe"; done
echo "commit=$commit"
