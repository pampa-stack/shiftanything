#!/bin/bash
# Da lanciare dalla radice del repository. Legge dalle pagine pubbliche i file di aggiornamento e, per ognuno, scarica i file
# che nomina e verifica DAVVERO ogni firma con OpenSSL (packaging/verify-updater-signature.py) contro la chiave pubblica registrata:
# (e confronta byte per byte il file servito con il latest.json della v0.26.0); il ponte e la 0.26.0 con la chiave vecchia, l'originale 0.27.1 con la nuova. Stampa anche versione, SHA-256 e ID chiave.
set -u
ROOT=$(git rev-parse --show-toplevel) || exit 1
G=https://github.com/pampa-stack/shiftanything
echo "chiave vecchia (packaging/updater-retired-public-key.txt) sha256: $(shasum -a 256 "$ROOT/packaging/updater-retired-public-key.txt" | cut -d' ' -f1)"
echo "chiave nuova   (packaging/updater-public-key.txt)         sha256: $(shasum -a 256 "$ROOT/packaging/updater-public-key.txt" | cut -d' ' -f1)"
one() { # percorso  file-chiave  versione-attesa
  d=$(mktemp -d); code=$(curl -sL -o "$d/m.json" -w '%{http_code}' "$G/$1")
  echo "== $1  http=$code ora=$(date -u +%FT%TZ)"; echo "sha256: $(shasum -a 256 "$d/m.json" | cut -d' ' -f1)"
  python3 -I - "$d" "$2" "$3" "$ROOT" <<'PY'
import json, sys, base64, subprocess, urllib.request, pathlib, os
d, keyfile, want, root = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
m = json.load(open(d / "m.json"))
print("version:", m.get("version"), "(attesa", want + ")")
key = open(os.path.join(root, keyfile)).read().strip()
for k, v in m["platforms"].items():
    raw = base64.b64decode(v["signature"]).decode().splitlines()
    kid = base64.b64decode(raw[1])[2:10][::-1].hex().upper()
    name = v["url"].rsplit("/", 1)[-1]
    sub = d / k; sub.mkdir()
    urllib.request.urlretrieve(v["url"], sub / name)
    (sub / (name + ".sig")).write_text(v["signature"])
    r = subprocess.run([sys.executable, "-I", os.path.join(root, "packaging/verify-updater-signature.py"), key, str(sub / name), m["version"]], capture_output=True, text=True)
    print(f"  {k}: chiave={kid} file={name} verifica_openssl={'OK' if r.returncode == 0 else 'FALLITA'} {(r.stdout + r.stderr).strip()[:160]}")
PY
  rm -rf "$d"
}
cmpf() { # percorso-A percorso-B: scarica i due file e li confronta byte per byte
  a=$(mktemp); b=$(mktemp); curl -sL -o "$a" "$G/$1"; curl -sL -o "$b" "$G/$2"
  echo "== confronto byte per byte  $1  <->  $2  ora=$(date -u +%FT%TZ)"
  echo "sha256 A: $(shasum -a 256 "$a" | cut -d' ' -f1)"; echo "sha256 B: $(shasum -a 256 "$b" | cut -d' ' -f1)"
  if cmp -s "$a" "$b"; then echo "cmp: IDENTICI byte per byte ($(wc -c < "$a" | tr -d ' ') byte)"; else echo "cmp: DIVERSI"; fi
  rm -f "$a" "$b"
}
one releases/latest/download/latest.json packaging/updater-retired-public-key.txt 0.26.0
one releases/download/v0.27.1/latest.json packaging/updater-retired-public-key.txt 0.26.0
one releases/download/v0.27.1/latest-0.27.1-originale.json packaging/updater-public-key.txt 0.27.1
cmpf releases/latest/download/latest.json releases/download/v0.26.0/latest.json
