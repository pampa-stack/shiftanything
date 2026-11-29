#!/bin/bash
# Puts the release JSON files (dir $1) and common-ax42.ps1 where the guest's runner can fetch them, and runs
# a job that downloads them into C:\sq\wax. Needs root (the relay folder is root's).
set -eu
R=/var/tmp/shift-win-ax42.QUvioO8u/relay; D=$(cd "$(dirname "$0")" && pwd)
cp "$D/common-ax42.ps1" "$R/files/common-ax42.ps1"; chmod 644 "$R/files/common-ax42.ps1"
names=""
for f in "$1"/*.json; do cp "$f" "$R/files/$(basename "$f")"; chmod 644 "$R/files/$(basename "$f")"; names="${names:+$names, }'$(basename "$f")'"; done
jid=sax42-sync-$(date +%s)
cat > "$R/jobs/$jid.ps1" <<EOF
New-Item -ItemType Directory -Force C:\sq\wax\releases | Out-Null
Invoke-WebRequest http://10.0.2.2:8765/f/common-ax42.ps1 -OutFile C:\sq\wax\common-ax42.ps1
foreach (\$n in @($names)) { Invoke-WebRequest "http://10.0.2.2:8765/f/\$n" -OutFile "C:\sq\wax\releases\\\$n" }
Get-ChildItem C:\sq\wax\releases | Select-Object Name, Length | Out-String
EOF
for i in $(seq 1 200); do [ -f "$R/out/$jid" ] && break; sleep 3; done
cat "$R/out/$jid"
