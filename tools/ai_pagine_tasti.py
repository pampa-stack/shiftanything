#!/usr/bin/env python3
"""Riallinea i tasti Installa delle pagine AI già generate a `crates/core/ai-install.json`.

Le pagine `it.html`, `en.html` e `index.html` sono committate e portano, per ogni voce AI, il tasto Installa
attivo (voce in `entries`) o spento «in arrivo» (voce non installabile). Quando cambia `ai-install.json` i tasti
vanno rifatti; questo script lo fa senza i file di design di Regia, con le stesse funzioni di `ai_pagine.py`
(`pulsante_installa`, `pulsante_in_arrivo`), quindi l'HTML è identico a quello del generatore. Idempotente.

Uso: python3 tools/ai_pagine_tasti.py [scrivi|check]
"""
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_pagine

ROOT = Path(__file__).resolve().parent.parent
PAGINE = [ROOT / "apps/shiftanything-tauri-proof/frontend" / nome for nome in ("it.html", "en.html", "index.html")]
TASTO = re.compile(r'<button class="btn" type="button" data-ai-install="([^"]+)"[^>]*>[^<]*</button>')


def riallinea(testo):
    ai = json.loads((ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))
    voci = {e["id"]: e for e in ai["entries"]}
    # La stessa regola del generatore: Repo e skill solo con tag fisso e hash (`source`), un MCP dal suo comando.
    installabili = ai_pagine.voci_installabili(ai)

    def nuovo(m):
        voce = voci[m[1]]
        lingua = "en" if re.search(r">Install\b", m[0]) else "it"
        app = {"id": voce["id"], "name": voce["name"]}
        if voce["id"] in installabili:
            return ai_pagine.pulsante_installa(lingua, app, voce["kind"])
        return ai_pagine.pulsante_in_arrivo(lingua, app)

    return TASTO.sub(nuovo, testo)


def main():
    modo = sys.argv[1] if len(sys.argv) > 1 else "check"
    vecchi = 0
    for pagina in PAGINE:
        testo = pagina.read_text(encoding="utf-8")
        aggiornato = riallinea(testo)
        if aggiornato != testo:
            vecchi += 1
            if modo == "scrivi":
                pagina.write_text(aggiornato, encoding="utf-8")
    if modo == "check" and vecchi:
        sys.exit(f"{vecchi} pagine con tasti Installa non allineati a ai-install.json: python3 tools/ai_pagine_tasti.py scrivi")
    print("ok" if modo == "check" else f"riscritte {vecchi} pagine")


if __name__ == "__main__":
    main()
