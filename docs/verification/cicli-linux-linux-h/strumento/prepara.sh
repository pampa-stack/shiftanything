#!/bin/bash
# Step 1 of a cycle for the formats of lot G and H (a Debian package: DEB_ROOT names its app folder) (a bare program, a `.gz` of one program, a `.zip`, a `.tar.xz`, a `.tar.gz`): GitHub's
# release JSON for the two tags (two API calls), the SHA-256 of each file measured with sha256sum on a separate download, and the
# SHA-256 of the identity file inside each (the program, as it will be on disk).
# Usage: prepara.sh <id> <owner/repo> <identity file> <old-tag> <old-asset> <new-tag> <new-asset>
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
    esum=$(python3 -I - "$file" "$entry" <<'PY'
import gzip, hashlib, sys, tarfile, zipfile
path, want = sys.argv[1], sys.argv[2]
with open(path, "rb") as f:
    magic = f.read(6)
import fnmatch
def pick(names, want):
    if "*" in want:  # the program has the version in its name: a pattern, exactly one match
        hits = [n for n in names if "/" not in n and fnmatch.fnmatch(n, want)]
        assert len(hits) == 1, hits
        return hits[0]
    # the exact name first: `sftpgo` is also the end of `init/sftpgo`
    exact = [n for n in names if n == want]
    return (exact or [n for n in names if n.endswith("/" + want)])[0]
def digest(stream):
    h = hashlib.sha256()
    while chunk := stream.read(1 << 20):
        h.update(chunk)
    return h.hexdigest()
if magic[:6] == b"!<arch":
    # a Debian package: the file at DEB_ROOT/<entry> of its data.tar, as it will be on disk (lot H)
    import io, os, subprocess
    root = os.environ["DEB_ROOT"].strip("/")
    data = open(path, "rb").read()
    pos, members = 8, {}
    while pos < len(data):
        header = data[pos:pos + 60]
        name, size = header[:16].decode().strip().rstrip("/"), int(header[48:58])
        members[name] = data[pos + 60:pos + 60 + size]
        pos += 60 + size + (size & 1)
    (name,) = [n for n in members if n.startswith("data.tar")]
    blob = members[name]
    if name.endswith(".zst"):
        blob = subprocess.run(["zstd", "-dc"], input=blob, capture_output=True, check=True).stdout
    t = tarfile.open(fileobj=io.BytesIO(blob), mode="r:*")
    full = root + "/" + want
    hits = [m for m in t.getmembers() if m.isfile() and m.name.removeprefix("./") == full]
    assert len(hits) == 1, hits
    print(digest(t.extractfile(hits[0])))
elif magic[:4] == b"\x7fELF":
    print(digest(open(path, "rb")))
elif magic[:4] == b"PK\x03\x04":
    z = zipfile.ZipFile(path)
    names = [i.filename for i in z.infolist() if not i.is_dir()]
    print(digest(z.open(pick(names, want))))
elif magic[:2] == b"\x1f\x8b":
    with gzip.open(path, "rb") as g:
        head = g.read(4)
    if head == b"\x7fELF":
        with gzip.open(path, "rb") as g:
            print(digest(g))
    else:
        t = tarfile.open(path)
        print(digest(t.extractfile(pick([m.name for m in t.getmembers() if m.isfile()], want))))
else:
    t = tarfile.open(path)
    print(digest(t.extractfile(pick([m.name for m in t.getmembers() if m.isfile()], want))))
PY
)
    printf '%s  %s\n' "$esum" "$entry" > "$w/$which.entry.sha256"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$which" "$tag" "$name" "$size" "$sum" "$esum" | tee -a "$w/proof/hashes.tsv"
done
if [[ $(cut -d' ' -f1 "$w/old.entry.sha256") == $(cut -d' ' -f1 "$w/new.entry.sha256") ]]; then
    echo "WARNING: the identity file $entry is the same in both versions: it proves nothing about the version" >&2
    exit 3
fi
