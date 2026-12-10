#!/bin/bash
# Step 1 of a cycle for a .zip archive (same as ../../cicli-linux-archivi/strumento/prepara.sh, which reads .tar.gz): GitHub's release JSON for the two tags, the SHA-256 of each archive measured with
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
    # A .zip: the member and its SHA-256 are read with Python's own zip reader (isolated mode).
    read -r member esum < <(python3 -I -c '
import hashlib, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
names = [i.filename for i in z.infolist() if not i.is_dir()]
top = names[0].split("/")[0] if "/" in names[0] else ""
want = sys.argv[2]
hit = [n for n in names if n == want or (top and n == top + "/" + want)][0]
print(hit, hashlib.sha256(z.read(hit)).hexdigest())' "$file" "$entry")
    printf '%s  %s\n' "$esum" "$member" > "$w/$which.entry.sha256"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$which" "$tag" "$name" "$size" "$sum" "$esum" | tee -a "$w/proof/hashes.tsv"
done
if [[ $(cut -d' ' -f1 "$w/old.entry.sha256") == $(cut -d' ' -f1 "$w/new.entry.sha256") ]]; then
    echo "WARNING: the identity file $entry is the same in both versions: it proves nothing about the version" >&2
    exit 3
fi
