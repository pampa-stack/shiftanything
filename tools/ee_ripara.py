"""Spiegazioni EE (#120): pulizia meccanica di una risposta del modello e importazione.

Prima di `ee_spiegazioni.py importa` toglie gli apici inversi ai nomi che il controllo non trova nel testo citato,
toglie il prefisso `repo/` ai percorsi e porta `design_none` al suo posto. Non inventa niente e non cambia i fatti.
Se restano errori li stampa: vanno rimandati al modello (dati, non istruzioni), che riscrive la voce.

    python3 tools/ee_ripara.py ID RISPOSTA.txt [--modello claude-haiku-5-5]

Esce 0 se la voce è importata, 2 se restano errori da rimandare al modello, 3 se il JSON non è valido.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

AQUI = Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI))
import ee_spiegazioni as ee  # noqa: E402


def pulisci(dati):
    """Pulizie sul posto; elenco di quelle fatte."""
    fatte = []
    sezioni = dati.get("sections")
    if not isinstance(sezioni, dict):
        return fatte
    if "design_none" in sezioni:
        dati["design_none"] = sezioni.pop("design_none")
        fatte.append("design_none spostato")
    if isinstance(sezioni.get("design"), dict) and "design_none" in sezioni["design"]:
        dati["design_none"] = sezioni["design"].pop("design_none")
        fatte.append("design_none spostato")
    for sezione in sezioni.values():
        if not isinstance(sezione, dict):
            continue
        for livello in sezione.values():
            if not isinstance(livello, list):
                continue
            for affermazione in livello:
                if not isinstance(affermazione, dict):
                    continue
                for citazione in affermazione.get("cites", []):
                    percorso = citazione.get("path") if isinstance(citazione, dict) else None
                    if isinstance(percorso, str) and percorso.startswith("repo/"):
                        citazione["path"] = percorso[5:]
    return fatte


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("id")
    parser.add_argument("risposta")
    parser.add_argument("--modello", default="claude-haiku-5-5")
    args = parser.parse_args(argv)
    risposta = Path(args.risposta).resolve()
    grezzo = risposta.read_text(encoding="utf-8")
    try:
        dati = ee.extract_json(grezzo)
    except ee.Refused as perche:
        print("JSON NON VALIDO:", perche)
        return 3
    if not isinstance(dati, dict) or not isinstance(dati.get("sections"), dict):
        print("JSON NON VALIDO: manca `sections` (oggetto)")
        return 3
    fatte = []
    for _ in range(6):
        fatte += pulisci(dati)
        pulita = f"{risposta}.fix"
        Path(pulita).write_text(json.dumps(dati, ensure_ascii=False), encoding="utf-8")
        esito = subprocess.run(
            [sys.executable, str(AQUI / "ee_spiegazioni.py"), "importa", "--id", args.id, "--risposta", pulita, "--modello", args.modello],
            capture_output=True, text=True, cwd=AQUI.parent)
        messaggio = esito.stdout + esito.stderr
        if esito.returncode == 0:
            print("OK", args.id, "pulizie:", len(fatte))
            return 0
        nomi = re.findall(r"(\w+)\.(base|advanced)\[(\d+)\]\.(?:it|en): `([^`]+)` non compare", messaggio)
        if not nomi:
            print("RESTANO ERRORI (da rimandare al modello):", messaggio.replace("RIFIUTATO: ", "")[:4000])
            return 2
        cambiato = False
        for sezione, livello, numero, nome in set(nomi):
            affermazione = dati["sections"][sezione][livello][int(numero) - 1]
            for lingua in ("it", "en"):
                prima = affermazione["text"][lingua]
                affermazione["text"][lingua] = prima.replace(f"`{nome}`", nome)
                cambiato = cambiato or prima != affermazione["text"][lingua]
            fatte.append(f"{sezione}.{livello}[{numero}] `{nome}`")
        if not cambiato:
            print("RESTANO ERRORI (da rimandare al modello):", messaggio.replace("RIFIUTATO: ", "")[:4000])
            return 2
    print("RESTANO ERRORI (da rimandare al modello): troppi giri; ultimo messaggio:", messaggio.replace("RIFIUTATO: ", "")[:4000])
    return 2


if __name__ == "__main__":
    sys.exit(main())
