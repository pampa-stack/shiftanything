#!/bin/bash
# Step 1 of a service cycle, reading the release PAGE (no GitHub API): the digest GitHub shows for each file, the size and
# SHA-256 of an independent download, the SHA-256 of the identity file inside each archive.
# Usage: prepara-web.sh <id> <owner/repo> <identity file> <old-tag> <old-asset> <new-tag> <new-asset>
set -euo pipefail
umask 077
id=${1:?} repo=${2:?} entry=${3:?} old=${4:?} oldname=${5:?} new=${6:?} newname=${7:?}
W=${SHIFT_WORK:?}; w=$W/ciclo/$id; mkdir -p "$w/proof"; : > "$w/proof/hashes.tsv"
for which in old new; do
    tag=${!which}; name=$([[ $which == old ]] && echo "$oldname" || echo "$newname")
    page=$(curl -fsSL --retry 3 --max-time 40 "https://github.com/$repo/releases/expanded_assets/$tag")
    digest=$(grep -oE "digest for ${name//./\\.}\" [^>]*value=\"sha256:[0-9a-f]{64}" <<< "$page" | grep -oE '[0-9a-f]{64}$' | head -1 || true)
    file=$W/dl/$id/$tag/$name; mkdir -p "$(dirname "$file")"
    [[ -f $file ]] || curl -fsSL --retry 3 -o "$file" -- "https://github.com/$repo/releases/download/$tag/$name"
    size=$(stat -c %s "$file"); sum=$(sha256sum "$file" | cut -d' ' -f1)
    if [[ -n $digest && $digest != "$sum" ]]; then echo "DIGEST DIFFERS page=$digest measured=$sum" >&2; exit 4; fi
    python3 -I - "$w/$id-$which.json" "$tag" "$repo" "$name" "$size" "${digest:+sha256:$digest}" <<'P'
import json,sys
out,tag,repo,name,size,dig=sys.argv[1:7]
a={"name":name,"size":int(size),"browser_download_url":f"https://github.com/{repo}/releases/download/{tag}/{name}"}
if dig: a["digest"]=dig
json.dump({"tag_name":tag,"name":tag,"html_url":f"https://github.com/{repo}/releases/tag/{tag}","draft":False,"prerelease":False,"assets":[a]},open(out,"w"))
P
    printf '%s  %s\n' "$sum" "$name" > "$w/$which.sha256"
    names=$(tar tzf "$file"); member=$(grep -x -E "([^/]+/)?${entry//./\\.}" <<< "$names" | sed -n 1p)
    esum=$(tar xzOf "$file" "$member" | sha256sum | cut -d' ' -f1)
    printf '%s  %s\n' "$esum" "$member" > "$w/$which.entry.sha256"
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$which" "$tag" "$name" "$size" "$sum" "$esum" "${digest:-no-digest-on-page}" | tee -a "$w/proof/hashes.tsv"
done
[[ $(cut -d' ' -f1 "$w/old.entry.sha256") != $(cut -d' ' -f1 "$w/new.entry.sha256") ]] || { echo "identity file equal in both versions" >&2; exit 3; }
