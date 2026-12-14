"""Riallinea i tasti Installa delle pagine AI già generate a `crates/core/ai-install.json`.

Le pagine `it.html`, `en.html` e `index.html` sono committate e portano, per ogni voce AI, il tasto Installa solo se la voce
è installabile (come il generatore: una voce non installabile non ha nessun tasto, né spento né «in arrivo»). Quando cambia
`ai-install.json` i tasti vanno rifatti; questo script lo fa senza i file di design di Regia, con la stessa funzione di
`ai_pagine.py` (`pulsante_installa`), quindi l'HTML è identico a quello del generatore. Toglie il tasto alle voci diventate
non installabili e lo rimette (scheda, riga e dettaglio) a quelle tornate installabili. Idempotente.

Uso: python3 tools/ai_pagine_tasti.py [scrivi|check]
"""
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_pagine
import dettagli_a_parte

ROOT = Path(__file__).resolve().parent.parent
PAGINE = [ROOT / "apps/shiftanything-tauri-proof/frontend" / nome for nome in ("it.html", "en.html", "index.html")]
TASTO = re.compile(r'<button class="btn" type="button" data-ai-install="([^"]+)"[^>]*>[^<]*</button>')
LINGUA = re.compile(r'<html lang="(\w+)"')
# I tre posti del tasto: la scheda (`c-acts`, prima di «Vedi scheda»), la riga della tabella (dopo il cuore, prima di
# «Vedi scheda») e il dettaglio (in fondo a `detail-actions`, nel `<template>` della voce).
SCHEDA = '<div class="c-acts"><button type="button" class="btn" data-app-detail="{id}">'
RIGA = '</svg></button><button class="btn" type="button" data-app-detail="{id}">'
# Il dettaglio finisce le azioni e apre i fatti; nelle pagine vere in mezzo c'è un a capo, non uno spazio.
FINE_AZIONI = re.compile(r'</svg></button>(</div></div>\s*<div class="detail-facts">)')


def riallinea(testo, voci, installabili):
    """`voci`: id → voce di `ai.json`; `installabili`: gli id con Installa vero."""
    lingua = "en" if LINGUA.search(testo) and LINGUA.search(testo)[1] == "en" else "it"

    def tasto(id_):
        voce = voci[id_]
        return ai_pagine.pulsante_installa(lingua, {"id": id_, "name": voce["name"]}, voce["kind"])

    def esistente(m):
        return tasto(m[1]) if m[1] in installabili else ""

    testo = TASTO.sub(esistente, testo)
    for id_ in sorted(installabili & voci.keys()):
        # Ogni posto è idempotente da sé: col tasto già presente il testo cercato non c'è.
        testo = testo.replace(SCHEDA.format(id=id_), '<div class="c-acts">' + tasto(id_) + SCHEDA.format(id=id_)[len('<div class="c-acts">'):], 1)
        testo = testo.replace(RIGA.format(id=id_), "</svg></button>" + tasto(id_) + RIGA.format(id=id_)[len("</svg></button>"):], 1)
        inizio = testo.find(f'<template id="app-detail-{id_}">')
        if inizio >= 0:
            fine = FINE_AZIONI.search(testo, inizio)
            if fine and fine.start() < testo.find("</template>", inizio):
                testo = testo[: fine.start()] + "</svg></button>" + tasto(id_) + fine[1] + testo[fine.end() :]
    return testo


def carica():
    ai = json.loads((ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))
    # La stessa regola del generatore: Repo e skill solo con tag fisso e hash (`source`), un MCP dal suo comando.
    return {e["id"]: e for e in ai["entries"]}, ai_pagine.voci_installabili(ai)


def main():
    modo = sys.argv[1] if len(sys.argv) > 1 else "check"
    vecchi = 0
    voci, installabili = carica()
    for pagina in PAGINE:
        testo = dettagli_a_parte.leggi(pagina)
        aggiornato = riallinea(testo, voci, installabili)
        if aggiornato != testo:
            vecchi += 1
            if modo == "scrivi":
                dettagli_a_parte.scrivi(pagina, aggiornato)
    if modo == "check" and vecchi:
        sys.exit(f"{vecchi} pagine con tasti Installa non allineati a ai-install.json: python3 tools/ai_pagine_tasti.py scrivi")
    print("ok" if modo == "check" else f"riscritte {vecchi} pagine")


if __name__ == "__main__":
    main()
