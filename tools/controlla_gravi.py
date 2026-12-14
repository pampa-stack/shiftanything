#!/usr/bin/env python3
"""Esce 1 se un commento di revisione sulla testa della PR ha gravi aperti.
uso: controlla_gravi.py SHA_TESTA DATA_COMMIT_ISO < commenti.json  (gh pr view --json comments)
Un commento conta se nomina la testa (primi 7 caratteri o più) oppure è stato scritto dopo il commit della testa.
Gravi aperti = il numero più grande dopo «gravi» (es. «Gravi aperti: 1», «GRAVI: 2», «**Gravi: 0.**»)."""
import json, re, sys

GRAVI = re.compile(r"gravi(?:\s+aperti)?\W{0,6}(\d+)", re.I)

def gravi_aperti(commenti, testa, data_commit):
    bloccanti = []
    for c in commenti:
        corpo = c.get("body") or ""
        nomina = testa[:7].lower() in corpo.lower()
        dopo = (c.get("createdAt") or "") >= data_commit
        if not (nomina or dopo):
            continue
        numeri = [int(n) for n in GRAVI.findall(corpo)]
        if numeri and max(numeri) > 0:
            bloccanti.append((c.get("createdAt"), max(numeri), c.get("url", "")))
    return bloccanti

if __name__ == "__main__":
    testa, data = sys.argv[1], sys.argv[2]
    commenti = json.load(sys.stdin)["comments"]
    b = gravi_aperti(commenti, testa, data)
    for quando, n, url in b:
        print(f"FERMO: commento del {quando} con {n} gravi aperti sulla testa: {url}")
    sys.exit(1 if b else 0)
