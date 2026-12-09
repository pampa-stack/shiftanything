#!/bin/bash
# Legge dalle pagine pubbliche i file di aggiornamento: quello servito da releases/latest (il ponte) e l'originale 0.27.1.
# Per ognuno: versione, SHA-256, piattaforme e ID della chiave di ogni firma (byte 2-9 della firma minisign, in ordine inverso).
set -u
for u in releases/latest/download/latest.json releases/download/v0.27.1/latest.json releases/download/v0.27.1/latest-0.27.1-originale.json releases/download/v0.26.0/latest.json; do
  f=$(mktemp); code=$(curl -sL -o "$f" -w '%{http_code}' "https://github.com/pampa-stack/shiftanything/$u")
  echo "== $u  http=$code ora=$(date -u +%FT%TZ)"
  echo "sha256: $(shasum -a 256 "$f" | cut -d' ' -f1)"
  python3 -I - "$f" <<'PY'
import json, sys, base64
d = json.load(open(sys.argv[1]))
print("version:", d.get("version"))
for k, v in d["platforms"].items():
    raw = base64.b64decode(v["signature"]).decode().splitlines()
    kid = base64.b64decode(raw[1])[2:10][::-1].hex().upper()
    print(f"  {k}: chiave={kid} url={v['url'].rsplit('/',1)[-1]}")
PY
  rm -f "$f"
done
