#!/usr/bin/env python3
"""Quali archivi di `ai-install.json` il launcher sa aprire (#578).

Il codice (`crates/native/src/ai_install_pinned.rs`) rifiuta un archivio `.tar.gz` che contiene un link simbolico o fisico, un
file speciale, più di una cartella in cima, più di 20.000 voci o più di 512 MiB spacchettati. Una voce con Installa il cui archivio
è rifiutato sarebbe un Installa che non funziona: questo strumento legge ogni archivio in streaming (senza scrivere niente su
disco), controlla anche che l'hash sia quello del catalogo, e sposta in `unavailable` le voci che il codice rifiuterebbe, con il
motivo scritto in IT e EN. Idempotente. Mai un agente, mai `extractall`.

Uso: python3 tools/ai_install_archivi.py scansiona --cache archivi.json   # scarica tutti gli archivi (~4 GB), ~20 minuti
     python3 tools/ai_install_archivi.py applica --cache archivi.json     # riscrive ai-install.json
     python3 tools/ai_install_archivi.py check --cache archivi.json       # esce con 1 se una voce con Installa è da spostare
"""
import argparse
import concurrent.futures
import hashlib
import json
import sys
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATI = ROOT / "crates/core/ai-install.json"
MAX_VOCI = 20_000
MAX_SPACCHETTATO = 512 * 1024 * 1024

MOTIVI = {
    "archivio_con_link": (
        "L'archivio della versione contiene link o file speciali: per sicurezza il launcher non lo apre, quindi non si installa con un clic.",
        "The version's archive holds links or special files: for safety the launcher does not open it, so it is not installed in one click.",
    ),
    "archivio_troppo_vasto": (
        "L'archivio della versione ha troppi file (oltre 20.000) o pesa oltre 512 MiB spacchettato: non si installa con un clic.",
        "The version's archive has too many files (over 20,000) or is over 512 MiB unpacked: it is not installed in one click.",
    ),
}


def classifica(voci):
    """`voci`: nome, tipo ('file', 'dir', 'link', 'altro') e dimensione di ogni voce dell'archivio, in ordine. Ritorna il codice
    del motivo per cui il launcher lo rifiuterebbe, oppure None. Le stesse regole di `unpack` in ai_install_pinned.rs."""
    numero, totale, cime = 0, 0, set()
    link = False
    for nome, tipo, dimensione in voci:
        if nome == "pax_global_header":
            continue
        numero += 1
        cime.add(nome.split("/")[0])
        if tipo in ("link", "altro"):
            link = True
        if tipo == "file":
            totale += dimensione
    if link:
        return "archivio_con_link"
    if numero > MAX_VOCI or totale > MAX_SPACCHETTATO or len(cime) != 1:
        return "archivio_troppo_vasto"
    return None


def tipo_di(m):
    if m.isfile():
        return "file"
    if m.isdir():
        return "dir"
    return "link" if (m.issym() or m.islnk()) else "altro"


class Conta:
    """Passa i byte a tarfile e ne calcola l'hash, per confrontarlo con quello del catalogo."""

    def __init__(self, r):
        self.r, self.h = r, hashlib.sha256()

    def read(self, n=-1):
        b = self.r.read(n)
        self.h.update(b)
        return b


def leggi(voce):
    id_, src = voce
    req = urllib.request.Request(src["archive"], headers={"User-Agent": "ArtCraft-Launcher/archivi"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            conta = Conta(r)
            with tarfile.open(fileobj=conta, mode="r|gz") as t:
                voci = [(m.name, tipo_di(m), m.size) for m in t]
            while conta.read(1 << 20):
                pass
        if conta.h.hexdigest() != src["sha256"]:
            return id_, {"errore": "hash diverso dal catalogo"}
        return id_, {"motivo": classifica(voci), "voci": len(voci)}
    except Exception as e:  # rete o archivio illeggibile: si ripete, non si decide
        return id_, {"errore": str(e)[:120]}


def scansiona(cache):
    dati = json.loads(DATI.read_text(encoding="utf-8"))
    voci = [(e["id"], e["source"]) for e in dati["entries"] if e.get("source")]
    out = json.loads(Path(cache).read_text()) if Path(cache).exists() else {}
    da_fare = [v for v in voci if "errore" in out.get(v[0], {"errore": 1})]
    with concurrent.futures.ThreadPoolExecutor(3) as ex:
        for id_, esito in ex.map(leggi, da_fare):
            out[id_] = esito
            Path(cache).write_text(json.dumps(out, indent=1))
            if esito.get("motivo") or "errore" in esito:
                print(id_, esito, flush=True)
    sbagliate = sum(1 for v in out.values() if "errore" in v)
    print(f"{len(out)} archivi letti, {sum(1 for v in out.values() if v.get('motivo'))} da togliere, {sbagliate} con errore")
    return sbagliate == 0


def da_spostare(dati, esiti):
    return {e["id"]: esiti[e["id"]]["motivo"] for e in dati["entries"] if e.get("source") and esiti.get(e["id"], {}).get("motivo")}


def applica(cache, solo_controllo=False):
    esiti = json.loads(Path(cache).read_text())
    dati = json.loads(DATI.read_text(encoding="utf-8"))
    mancanti = [e["id"] for e in dati["entries"] if e.get("source") and "motivo" not in esiti.get(e["id"], {"errore": 1}) and "voci" not in esiti.get(e["id"], {})]
    if mancanti:
        sys.exit(f"{len(mancanti)} archivi non ancora letti (es. {mancanti[0]}): eseguire prima `scansiona`")
    spostare = da_spostare(dati, esiti)
    if solo_controllo:
        if spostare:
            sys.exit(f"{len(spostare)} voci con Installa hanno un archivio che il codice rifiuta: python3 tools/ai_install_archivi.py applica")
        print("ok")
        return
    dati["entries"] = [e for e in dati["entries"] if e["id"] not in spostare]
    dati["unavailable"] += [{"id": id_, "reason": motivo} for id_, motivo in sorted(spostare.items())]
    for motivo in set(spostare.values()):
        dati["reasons"][motivo] = {"it": MOTIVI[motivo][0], "en": MOTIVI[motivo][1]}
    dati["reasons"] = dict(sorted(dati["reasons"].items()))
    DATI.write_text(json.dumps(dati, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"spostate {len(spostare)} voci in `unavailable`; con Installa restano {len(dati['entries'])}")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("comando", choices=["scansiona", "applica", "check"])
    p.add_argument("--cache", required=True)
    a = p.parse_args()
    if a.comando == "scansiona":
        sys.exit(0 if scansiona(a.cache) else 1)
    applica(a.cache, solo_controllo=a.comando == "check")
