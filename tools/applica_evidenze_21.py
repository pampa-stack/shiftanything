"""Uso unico (#21): porta nelle schede le evidenze delle alternative lette per Cursor, ChatGPT e LM Studio.

    python3 tools/applica_evidenze_21.py

Legge `docs/verification/funzioni-schede-brevi-21/evidenze.json` (profilo, app, funzione, stato `supported` o `partial`, pagina ufficiale
dell'app, frase alla lettera, note it/en, data) e le inserisce in `functions.compare` delle schede con `funzioni_catalogo.py assorbi`,
che rifiuta profili, app e funzioni sconosciuti. Nessuna riga `unsupported`: dove la prova manca resta «non verificato».
Poi si esegue `python3 tools/funzioni_catalogo.py genera`.
"""

import argparse
import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import funzioni_catalogo as fc  # noqa: E402

EVIDENZE = fc.ROOT / "docs/verification/funzioni-schede-brevi-21/evidenze.json"


def costruisci(righe):
    """Un `shifter.json` minimo: per profilo e app, le evidenze nel formato delle schede."""
    profili = {}
    for riga in righe:
        if riga["state"] not in ("supported", "partial"):
            raise ValueError(f"{riga['profile']}/{riga['app_id']}/{riga['feature']}: stato {riga['state']} non ammesso (solo supported o partial)")
        if not riga["quote"].strip() or not riga["source"].startswith("https://"):
            raise ValueError(f"{riga['profile']}/{riga['app_id']}/{riga['feature']}: fonte o frase mancante")
        profilo = profili.setdefault(riga["profile"], {"id": riga["profile"], "candidates": {}})
        prove = profilo["candidates"].setdefault(riga["app_id"], {})
        if riga["feature"] in prove:
            raise ValueError(f"{riga['profile']}/{riga['app_id']}/{riga['feature']}: riga doppia")
        prove[riga["feature"]] = {"state": riga["state"], "source": riga["source"], "note": {"it": riga["note_it"], "en": riga["note_en"]}}
    return {"profiles": [{"id": p["id"], "candidates": [{"app_id": app, "evidence": prove} for app, prove in p["candidates"].items()]} for p in profili.values()]}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--evidenze", type=Path, default=EVIDENZE)
    args = parser.parse_args(argv)
    minimo = costruisci(json.loads(args.evidenze.read_text(encoding="utf-8")))
    with tempfile.TemporaryDirectory() as cartella:
        percorso = Path(cartella) / "shifter.json"
        percorso.write_text(json.dumps(minimo), encoding="utf-8")
        fc_args = argparse.Namespace(catalog=fc.CATALOG, defs=fc.DEFS, shifter=percorso)
        return fc.cmd_assorbi(fc_args)


if __name__ == "__main__":
    sys.exit(main())
