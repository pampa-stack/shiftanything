#!/bin/bash
# On the host: for one app, save GitHub's answer for the two releases, download the two packages with
# curl, `sha256sum` them (independent of the launcher), and copy everything into the guest's proof folder.
# Usage: prepara.sh <id> <owner/repo> <old tag> <old asset> <new tag> <new asset>
set -euo pipefail
id=$1 repo=$2 old=$3 oldname=$4 new=$5 newname=$6
here=$(cd "$(dirname "$0")" && pwd)
work=${SHIFT_LOT_WORK:?folder for downloads}/$id
mkdir -p "$work"
cd "$work"
gh api "repos/$repo/releases/tags/$old" > "$id-old.json"
gh api "repos/$repo/releases/tags/$new" > "$id-new.json"
for which in old new; do
    tag=${!which}; name=${which}name; name=${!name}
    curl -sSL --fail -o "$name" "https://github.com/$repo/releases/download/$tag/$name"
    sha256sum "$name" > "$id-$which.sha256"
    printf '%s %s %s bytes sha256 %s\n' "$which" "$tag" "$name" "$(stat -c %s "$name")"
    cut -c1-64 "$id-$which.sha256"
done
cp "$id-old.json" "$id-new.json" "$id-old.sha256" "$id-new.sha256" "$SHIFT_LOT_PROOF/"
