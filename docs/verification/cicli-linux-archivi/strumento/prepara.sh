#!/bin/bash
# Step 1 of a cycle: GitHub's release JSON for the two tags, the SHA-256 of each archive measured with
# sha256sum on a separate download, and the SHA-256 of the start file inside each archive.
# Usage: prepara.sh <id> <owner/repo> <identity file> <old-tag> <old-asset> <new-tag> <new-asset>
# <identity file> is a file of the archive that differs between the two versions (the program itself
# when it does; for a .NET app its main .dll): the cycle checks the installed copy of it, byte for byte.
# Downloads already in target/archivi/dl/<id>/<tag>/ are reused (the size is checked against GitHub's).
set -euo pipefail
umask 077
id=${1:?id} repo=${2:?repo} entry=${3:?identity file} old=${4:?old tag} oldname=${5:?old asset} new=${6:?new tag} newname=${7:?new asset}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)
w=$root/target/archivi/ciclo/$id
mkdir -p "$w/proof"
: > "$w/proof/hashes.tsv"
for which in old new; do
    tag=${!which}
    name=$([[ $which == old ]] && echo "$oldname" || echo "$newname")
    gh api "repos/$repo/releases/tags/$tag" > "$w/$id-$which.json"
    want=$(python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print([a["size"] for a in d["assets"] if a["name"]==sys.argv[2]][0])' "$w/$id-$which.json" "$name")
    file=$root/target/archivi/dl/$id/$tag/$name
    if [[ ! -f $file || $(stat -c %s "$file") != "$want" ]]; then
        mkdir -p "$(dirname "$file")"
        curl -fsSL --retry 3 -o "$file" -- "https://github.com/$repo/releases/download/$tag/$name"
    fi
    size=$(stat -c %s "$file")
    sum=$(sha256sum "$file" | cut -d' ' -f1)
    printf '%s  %s\n' "$sum" "$name" > "$w/$which.sha256"
    names=$(tar tzf "$file")
    top=${names%%/*}
    # The identity file, as the archive holds it (a wrapper folder, or none for a flat archive).
    member=$(grep -x -E "(${top//./\\.}/)?${entry//./\\.}" <<< "$names" | sed -n 1p)
    esum=$(tar xzOf "$file" "$member" | sha256sum | cut -d' ' -f1)
    printf '%s  %s\n' "$esum" "$member" > "$w/$which.entry.sha256"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$which" "$tag" "$name" "$size" "$sum" "$esum" | tee -a "$w/proof/hashes.tsv"
done
if [[ $(cut -d' ' -f1 "$w/old.entry.sha256") == $(cut -d' ' -f1 "$w/new.entry.sha256") ]]; then
    echo "WARNING: the identity file $entry is the same in both versions: it proves nothing about the version" >&2
    exit 3
fi
