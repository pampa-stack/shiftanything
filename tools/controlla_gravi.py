#!/usr/bin/env python3
"""Esce 1 se un commento o una revisione GitHub sulla testa della PR ha gravi aperti; 2 se lo strumento non può decidere.
uso: controlla_gravi.py SHA_TESTA DATA_COMMIT_ISO < pr.json   (gh pr view N --json comments,reviews)
Un testo conta se nomina la testa (primi 7 caratteri) oppure è stato scritto o modificato dopo il commit della testa.
Gravi aperti = il numero dopo l'ULTIMO «gravi» del testo, cioè il verdetto finale («Gravi aperti: 1», «GRAVI: 2», «**Gravi: 0.**»):
un «GRAVI: 1» citato come esempio prima del verdetto non conta."""
import json, re, sys
from datetime import datetime

GRAVI = re.compile(r"gravi(?:\s+aperti)?\W{0,6}(\d+)", re.I)


def quando(testo):
    """Data ISO di GitHub o di git (Z, +00:00, millisecondi) in un datetime confrontabile; None se manca."""
    if not testo:
        return None
    return datetime.fromisoformat(testo.replace("Z", "+00:00"))


def testi(pr):
    for c in pr.get("comments") or []:
        yield c.get("body") or "", [c.get("createdAt"), c.get("lastEditedAt"), c.get("updatedAt")], c.get("url", "")
    for r in pr.get("reviews") or []:
        yield r.get("body") or "", [r.get("submittedAt"), r.get("lastEditedAt"), r.get("updatedAt")], r.get("url", "") or "revisione"


def gravi_aperti(pr, testa, data_commit):
    soglia = quando(data_commit)
    bloccanti = []
    for corpo, date, url in testi(pr):
        nomina = testa[:7].lower() in corpo.lower()
        dopo = any(d and quando(d) >= soglia for d in date)
        if not (nomina or dopo):
            continue
        numeri = [int(n) for n in GRAVI.findall(corpo)]
        if numeri and numeri[-1] > 0:
            bloccanti.append((max((d for d in date if d), key=quando), numeri[-1], url))
    return bloccanti


if __name__ == "__main__":
    try:
        testa, data = sys.argv[1], sys.argv[2]
        pr = json.load(sys.stdin)
        b = gravi_aperti(pr, testa, data)
    except (IndexError, ValueError, TypeError) as errore:
        print(f"ERRORE DELLO STRUMENTO, non decido: {errore}")
        sys.exit(2)
    for data_testo, n, url in b:
        print(f"FERMO: testo del {data_testo} con {n} gravi aperti sulla testa: {url}")
    sys.exit(1 if b else 0)
