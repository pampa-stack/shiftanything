#!/bin/bash
# On the host: copy what a finished guest cycle left (`out/<id>` in the guest) into the proof folder of the
# repository, with the two window captures named previous.png / current.png, the lifecycle log without the
# package manager's progress noise, and the list of what stayed in the home folder cut to three levels.
# Usage: salva_prova.sh <id> <folder with the files copied from the guest> <hashes.tsv source>
set -euo pipefail
id=$1 src=$2 hashes=${3:-}
dest=$(cd "$(dirname "$0")/.." && pwd)/$id
mkdir -p "$dest"
cp "$src/open-old.png" "$dest/previous.png"
cp "$src/open-new.png" "$dest/current.png"
for f in open-old-window.txt open-new-window.txt desktop-entry.txt user-data-before.txt applications-old.txt applications-new.txt package-installed-old.txt package-installed-new.txt package-files-left.txt; do
    [[ -s $src/$f ]] && cp "$src/$f" "$dest/${f/open-old-window/previous-window}"
done
[[ -f $dest/open-new-window.txt ]] && mv "$dest/open-new-window.txt" "$dest/current-window.txt"
# Progress lines of apt/dpkg and the app's own console noise are not evidence.
grep -v -E -e '^(\(Reading database|Selecting previously|Preparing to unpack|Unpacking |Setting up |Get:[0-9]|Processing triggers|debconf|dpkg-preconfigure|Created symlink|Adding |aspell-autobuildhash|Fetched |Reading package|Building dependency|Reading state|Need to get|After this operation|The following|\[[WE]\]\[|dbus-daemon\[|No (containers|user sessions|VM guests)|Running kernel|Pending kernel|Restarting|Service restarts|Failed to connect|Ignoring invalid|SpiRegistry)' -e '^$' -e '^  [a-z0-9][a-z0-9.+: -]+$' -e '^\((/usr/libexec/)?xdg-desktop|^\(xfconfd' "$src/lifecycle.log" > "$dest/lifecycle.log" || true
if [[ -f $src/left-in-home-after-remove.txt ]]; then
    awk -F/ 'NF<=6' "$src/left-in-home-after-remove.txt" | grep -v -E '/(Cache|Code Cache|GPUCache|blob_storage|Dawn|Session Storage|Local Storage|Shared Dictionary)(/|$)' > "$dest/left-after-remove.txt" || true
fi
[[ -n $hashes && -f $hashes ]] && cp "$hashes" "$dest/hashes.tsv"
ls -la "$dest"
