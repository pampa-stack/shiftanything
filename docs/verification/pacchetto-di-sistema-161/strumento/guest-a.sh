#!/bin/bash
# Inside the disposable guest, as the unprivileged user, with Ubuntu's own input-remapper 2.0.1-1 installed
# (`sudo apt-get install input-remapper`) and `proof-161` and `proof/input-remapper-new.json` in $HOME.
set -u
cd ~
export XDG_RUNTIME_DIR=/run/user/$(id -u)
say() { printf '\n== %s\n' "$*"; }
keep() { grep -E '^(DETECTED|DPKG|STATUS|JOB|RECORD|VERSIONS|MANIFEST|Error)'; }
say "0. apt: what the sources offer, and the package installed"
apt-cache madison input-remapper dpkg | head -4
dpkg-query -W -f='${Package} ${Version} ${db:Status-Status}\n' input-remapper
say "1. detect"; ./proof-161 input-remapper detect 2>&1 | keep
say "2. status with the publisher's release 2.2.1 (what the window would offer)"; ./proof-161 input-remapper status 2>&1 | keep
say "3. update attempt through the backend"; ./proof-161 input-remapper install 2>&1 | keep
say "4. remove attempt through the backend"; ./proof-161 input-remapper remove 2>&1 | keep
say "5. apt lists gone (apt update never ran): origin unknown, still nothing replaced"
sudo mkdir -p /var/lib/apt/lists.keep && sudo sh -c 'mv /var/lib/apt/lists/* /var/lib/apt/lists.keep/ 2>/dev/null; true'
echo "madison lines with the lists gone: $(apt-cache madison input-remapper dpkg | wc -l)"
./proof-161 input-remapper detect 2>&1 | keep
./proof-161 input-remapper install 2>&1 | keep
sudo sh -c 'mv /var/lib/apt/lists.keep/* /var/lib/apt/lists/'; sudo rmdir /var/lib/apt/lists.keep
say "6. lists back"; ./proof-161 input-remapper detect 2>&1 | keep
