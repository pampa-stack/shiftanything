"""Spiegazioni EE (#120): prende il testo dell'ultimo messaggio dell'assistente da un transcript JSONL.

Serve quando la risposta di un sotto-agente arriva come file di transcript (una riga JSON per messaggio):
il transcript non si legge a mano (è lungo), si estrae solo l'ultimo testo e si passa a `ee_ripara.py`.

    python3 tools/ee_estrai.py TRANSCRIPT.jsonl RISPOSTA.txt
"""

import argparse
import json
import sys


def ultimo_testo(percorso):
    """L'ultimo testo non vuoto di un messaggio dell'assistente, o None."""
    ultimo = None
    with open(percorso, encoding="utf-8") as fonte:
        for riga in fonte:
            try:
                oggetto = json.loads(riga)
            except ValueError:
                continue
            if not isinstance(oggetto, dict):
                continue
            messaggio = oggetto.get("message") or {}
            if oggetto.get("type") == "assistant" or messaggio.get("role") == "assistant":
                contenuto = messaggio.get("content")
                if isinstance(contenuto, str):
                    testo = contenuto
                else:
                    testo = "".join(b.get("text", "") for b in contenuto or [] if isinstance(b, dict) and b.get("type") == "text")
                if testo.strip():
                    ultimo = testo
    return ultimo


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("transcript")
    parser.add_argument("uscita")
    args = parser.parse_args(argv)
    testo = ultimo_testo(args.transcript)
    if testo is None:
        sys.exit("nessuna risposta dell'assistente nel transcript")
    with open(args.uscita, "w", encoding="utf-8") as fuori:
        fuori.write(testo)
    print(len(testo), "caratteri")


if __name__ == "__main__":
    main()
