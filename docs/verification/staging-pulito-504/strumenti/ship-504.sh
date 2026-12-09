#!/bin/bash
# Ships the #504 verifier binary into VM A and records where it comes from: ship-504.sh <build worktree>.
# The commit is the HEAD of the build worktree (the #504 tip plus the sweep example); the worktree must have
# no change in crates/. The guest downloads the binary through the relay, checks the SHA-256 the host computed
# and writes "<binary>.built-from" (what Built-From in w7common.ps1 reads); the host writes built-from-4-generic.txt.
set -euo pipefail
B=${1:-}
N=${2:-4}
[ -n "$B" ] || { echo "usage: ship-504.sh <build worktree> [build number]" >&2; exit 2; }
[ -d "$B/.git" ] || [ -f "$B/.git" ] || { echo "no build worktree: $B" >&2; exit 2; }
D=$(cd "$(dirname "$0")" && pwd); LOT=$(dirname "$D")
R=${SHIFT_RELAY:-/var/tmp/shift-win-ax42.QUvioO8u/relay}
[ -z "$(git -C "$B" status --porcelain -- crates apps xtask Cargo.toml Cargo.lock)" ] || { echo "the build worktree has uncommitted changes in the code" >&2; exit 1; }
commit=$(git -C "$B" rev-parse HEAD)
X="$B/target/x86_64-pc-windows-gnu/release/examples"
[ -f "$X/verify_windows_generic.exe" ] || { echo "missing $X/verify_windows_generic.exe" >&2; exit 1; }
sha=$(sha256sum "$X/verify_windows_generic.exe" | cut -d' ' -f1)
line="commit=$commit launcher-binary-sha256=$sha"
rec="$LOT/built-from-$N-generic.txt"
[ ! -e "$rec" ] || { echo "build $N was used before ($rec exists)" >&2; exit 1; }
echo "$line" > "$rec"
sudo -n cp "$X/verify_windows_generic.exe" "$R/files/w7-generic$N.exe"
sudo -n cp "$D/w7common.ps1" "$R/files/w7-common.ps1"
sudo -n cp "$D/hostile_setup.rs" "$R/files/w7-hostile_setup.rs"
job=$(mktemp); trap 'rm -f "$job"' EXIT
{ echo "\$ErrorActionPreference='Stop'; \$ProgressPreference='SilentlyContinue'"
  echo "if (\$env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\\\\sq\\\\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\\\\sq\\\\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A' }"
  echo "New-Item -ItemType Directory -Force C:\\\\sq\\\\w7 | Out-Null"; } > "$job"
cat >> "$job" <<PS
Invoke-WebRequest 'http://10.0.2.2:8765/f/w7-common.ps1' -OutFile 'C:\\\\sq\\\\w7\\\\w7common.ps1' -UseBasicParsing
Invoke-WebRequest 'http://10.0.2.2:8765/f/w7-hostile_setup.rs' -OutFile 'C:\\\\sq\\\\w7\\\\hostile_setup.rs' -UseBasicParsing
Invoke-WebRequest 'http://10.0.2.2:8765/f/w7-generic$N.exe' -OutFile 'C:\\\\sq\\\\w7\\\\generic$N.exe' -UseBasicParsing
\$h = (Get-FileHash 'C:\\\\sq\\\\w7\\\\generic$N.exe' -Algorithm SHA256).Hash.ToLower()
if (\$h -ne '$sha') { throw "BUILD_MISMATCH generic$N: the guest got \$h, the host sent $sha" }
Set-Content -Path 'C:\\\\sq\\\\w7\\\\generic$N.exe.built-from' -Value '$line' -Encoding ASCII
"SHIPPED generic$N \$h bytes=\$((Get-Item 'C:\\\\sq\\\\w7\\\\generic$N.exe').Length)"
PS
sudo -n cp "$job" "$R/jobs/w7-504-ship$N.ps1"
for i in $(seq 1 120); do sudo -n test -f "$R/out/w7-504-ship$N" && break; sleep 3; done
sudo -n cat "$R/out/w7-504-ship$N" | tr -d '\r'
sudo -n rm -f -- "$R/out/w7-504-ship$N" "$R/files/w7-generic$N.exe"
echo "commit=$commit"
