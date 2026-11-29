"""Uso unico (#21): porta in `funzioni.json` le funzioni con fonte lette dai lotti di ricerca.

    python3 tools/applica_funzioni_21.py RICERCHE_DIR [--report REPORT.json]

`RICERCHE_DIR` contiene i file `out-*.json` dei lotti (profili `esistente` e `nuovo`, con per ogni funzione pagina,
frase alla lettera, versione e data). `--report` è l'uscita di `verifica_fonti_funzioni.py controlla --out`: le funzioni
con frase assente non entrano. Scrive:
- le `features` dei profili (con `checked`), più i profili nuovi, in `crates/core/funzioni.json`;
- `phase` nei passi del Kit che usano un profilo che prima aveva una sola funzione (le stesse funzioni di oggi:
  il Kit non cambia);
- `docs/verification/funzioni-schede-brevi-21/fonti.json` (pagina, frase, versione, data, nota di ogni funzione).
Ogni funzione dei lotti dichiara `read_by` (`script` o `doppia-lettura-agenti`): lo strumento non lo indovina.
Poi si esegue `python3 tools/funzioni_catalogo.py genera`. Le funzioni di `curated.json` non si toccano.
"""

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from funzioni_catalogo import DEFS, dump, read  # noqa: E402
from shifter import normalize  # noqa: E402
from verifica_fonti_funzioni import FONTI, chiave_pagina  # noqa: E402

DATA = "2026-11-29"
ID = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")


def carica(directory):
    prodotti = []
    for path in sorted(Path(directory).glob("out-*.json")):
        prodotti += read(path)
    return prodotti


def funzione(riga):
    for campo in ("id", "name_it", "name_en", "source", "quote", "read_by"):
        if not str(riga.get(campo, "")).strip():
            raise ValueError(f"campo {campo} vuoto in {riga.get('id')}")
    if not ID.match(riga["id"]):
        raise ValueError(f"id di funzione non valido: {riga['id']}")
    if not riga["source"].startswith("https://"):
        raise ValueError(f"fonte non https: {riga['source']}")
    return {
        "id": riga["id"],
        "name": {"it": riga["name_it"].strip(), "en": riga["name_en"].strip()},
        "source": riga["source"],
        "checked": DATA,
    }


def applica(difese, prodotti, scartate=frozenset()):
    """Aggiorna `difese` sul posto. Ritorna le righe di fonti.json."""
    profili = {profilo["id"]: profilo for profilo in difese["shifter"]["profiles"]}
    prima = {profilo_id: [f["id"] for f in profilo["features"]] for profilo_id, profilo in profili.items()}
    nomi = {}
    for profilo in profili.values():
        for nome in [profilo["name"], *profilo["aliases"]]:
            nomi.setdefault(normalize(nome), set()).add(profilo["id"])
    fonti = []
    for prodotto in prodotti:
        profilo_id = prodotto["id"]
        righe = [riga for riga in prodotto["features"] if (profilo_id, riga["id"]) not in scartate]
        if prodotto["kind"] == "nuovo":
            if profilo_id in profili:
                raise ValueError(f"profilo nuovo già presente: {profilo_id}")
            for nome in [prodotto["name"], *prodotto.get("aliases", [])]:
                if normalize(nome) in nomi:
                    raise ValueError(f"il nome «{nome}» è già di un profilo")
            profilo = {"id": profilo_id, "name": prodotto["name"], "aliases": prodotto.get("aliases", []), "features": []}
            difese["shifter"]["profiles"].append(profilo)
            profili[profilo_id] = profilo
            prima[profilo_id] = []
        profilo = profili[profilo_id]
        esistenti = {f["id"]: f for f in profilo["features"]}
        ids = [riga["id"] for riga in righe]
        if len(set(ids)) != len(ids):
            raise ValueError(f"id di funzione doppi in {profilo_id}")
        for originale in prima[profilo_id]:
            if originale not in ids:
                raise ValueError(f"{profilo_id}: la funzione esistente {originale} non è nel lotto")
        for riga in righe:
            nuova = funzione(riga)
            if riga["id"] in esistenti:
                esistenti[riga["id"]].update({"source": nuova["source"], "checked": nuova["checked"]})
            else:
                profilo["features"].append(nuova)
            fonti.append({
                "profile": profilo_id, "feature": riga["id"], "source": riga["source"], "checked": DATA,
                "quote": riga["quote"], "version": riga.get("version", "non indicata"), "note": riga.get("note", ""),
                "read_by": riga["read_by"],
            })
        fonti_uniche = [chiave_pagina(f["source"]) for f in profilo["features"] if "checked" in f]
        if len(set(fonti_uniche)) != len(fonti_uniche):
            raise ValueError(f"{profilo_id}: due funzioni con la stessa pagina")
        if len(profilo["features"]) < 3:
            raise ValueError(f"{profilo_id}: solo {len(profilo['features'])} funzioni dopo lo scarto delle fonti non valide")
    for kit in difese["kits"]["kits"]:
        for passo in kit["steps"]:
            for nome in passo["paid"]:
                trovati = nomi.get(normalize(nome), set())
                if len(trovati) != 1:
                    raise ValueError(f"kit {kit['id']}/{passo['id']}: il prodotto «{nome}» deve avere un solo profilo, ne ha {len(trovati)}")
                profilo_id = next(iter(trovati))
                if len(prima[profilo_id]) == 1 and len(profili[profilo_id]["features"]) > 1:
                    passo.setdefault("phase", {}).setdefault(profilo_id, list(prima[profilo_id]))
    return fonti


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("ricerche", type=Path)
    parser.add_argument("--report", type=Path)
    args = parser.parse_args(argv)
    scartate = set()
    if args.report:
        scartate = {(r["profile"], r["feature"]) for r in read(args.report) if r["esito"] == "frase-assente"}
    difese = read(DEFS)
    fonti = applica(difese, carica(args.ricerche), scartate)
    DEFS.write_text(dump(difese), encoding="utf-8")
    FONTI.parent.mkdir(parents=True, exist_ok=True)
    FONTI.write_text(dump(fonti), encoding="utf-8")
    print(f"{len(fonti)} funzioni scritte, {len(scartate)} scartate")
    return 0


if __name__ == "__main__":
    sys.exit(main())
