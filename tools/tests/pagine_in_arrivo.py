"""Le pagine Tauri generate con l'interruttore dei prodotti «In arrivo» acceso (13 dic 2026: nelle pagine vere sono spenti).

I test del codice parcheggiato (sezione Prompticraft, schede «In arrivo» di Explain e AI) leggono queste, così il codice resta
provato per quando tornerà. Si generano in memoria, una volta per lingua."""

import sys
from functools import lru_cache
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sezioni_tauri  # noqa: E402


@lru_cache(maxsize=None)
def pagina(lingua):
    app, ai, programmi = sezioni_tauri.carica()
    vera = (sezioni_tauri.FRONTEND / f"{lingua}.html").read_text(encoding="utf-8")
    with sezioni_tauri.prodotti_in_arrivo():
        return sezioni_tauri.apply(vera, lingua, app, ai, programmi)
