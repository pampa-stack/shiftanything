#!/bin/bash
# Step 1 of a cycle: GitHub's release JSON for the two tags, and the SHA-256 of each AppImage
# measured with sha256sum on a separate download (the launcher downloads its own copy later).
# Usage: prepara.sh <id> <owner/repo> <old-tag> <old-asset> <new-tag> <new-asset>
set -euo pipefail
umask 077
id=${1:?id} repo=${2:?repo} old=${3:?old tag} oldname=${4:?old asset} new=${5:?new tag} newname=${6:?new asset}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)
w=$root/target/lotto/$id
mkdir -p "$w/dl" "$w/proof"
for which in old new; do
    tag=${!which}
    name=$([[ $which == old ]] && echo "$oldname" || echo "$newname")
    gh api "repos/$repo/releases/tags/$tag" > "$w/$id-$which.json"
    url=https://github.com/$repo/releases/download/$tag/$name
    curl -fsSL --retry 3 -o "$w/dl/$which.bin" -- "$url"
    size=$(stat -c %s "$w/dl/$which.bin")
    sum=$(sha256sum "$w/dl/$which.bin" | cut -d' ' -f1)
    printf '%s  %s\n' "$sum" "$name" > "$w/$which.sha256"
    printf '%s\t%s\t%s\t%s\t%s\n' "$which" "$tag" "$name" "$size" "$sum" | tee -a "$w/proof/hashes.tsv"
    rm -f "$w/dl/$which.bin"
done
