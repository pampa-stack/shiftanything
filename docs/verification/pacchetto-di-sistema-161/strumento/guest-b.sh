#!/bin/bash
# Inside the guest, after guest-a.sh: the launcher installs the publisher's 2.2.1 itself (a record is written), then
# loses the record (as an install made before this change) and a check for updates takes the copy back because 2.2.1
# is a published release with a .deb the launcher installs.
set -u
cd ~
export XDG_RUNTIME_DIR=/run/user/$(id -u)
say() { printf '\n== %s\n' "$*"; }
keep() { grep -E '^(DETECTED|DPKG|STATUS|JOB|RECORD|VERSIONS|MANIFEST|Error)'; }
say "7. Ubuntu's package is removed with apt; the launcher installs the publisher's 2.2.1 itself"
sudo apt-get remove -y input-remapper >/dev/null 2>&1
./proof-161 input-remapper install 2>&1 | keep
M=$(find ~/.local/share -name 'installed.json' | head -1); echo "MANIFEST system_packages: $(python3 -c "import json;print(json.load(open('$M')).get('system_packages'))")"
say "8. detect: the copy is the launcher's, although apt lists another version of the name"
apt-cache madison input-remapper | head -2
./proof-161 input-remapper detect 2>&1 | keep
say "9. the record is lost (an install from before this change): left alone, origin unknown"
python3 - "$M" <<'PY'
import json,sys
p=sys.argv[1]; d=json.load(open(p)); d.pop('system_packages',None); json.dump(d,open(p,'w'))
PY
./proof-161 input-remapper detect 2>&1 | keep
say "10. the published list is saved (what the versions panel does), then a check for updates takes the copy back"
rm -f ~/.cache/shiftanything/github-budget.json
./proof-161 input-remapper versions 2>&1 | keep
./proof-161 input-remapper check 2>&1 | keep
