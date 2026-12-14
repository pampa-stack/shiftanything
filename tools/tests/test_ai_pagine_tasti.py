"""`tools/ai_pagine_tasti.py`: toglie il tasto Installa alle voci non più installabili e lo rimette a quelle tornate installabili."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import ai_pagine
import ai_pagine_tasti as tasti

VOCI = {
    "ai-a--uno": {"id": "ai-a--uno", "name": "uno", "kind": "repo"},
    "ai-b--due": {"id": "ai-b--due", "name": "due", "kind": "skill"},
}
CUORE = "<svg><path/></svg></button>"


def pagina(lingua, id_, tasto):
    """Una voce nelle tre forme del generatore (scheda, riga, dettaglio), col tasto o senza."""
    t = tasto or ""
    return (
        f'<html lang="{lingua}">'
        f'<div class="cell" data-app="{id_}"><div class="c-acts">{t}<button type="button" class="btn" data-app-detail="{id_}">Vedi</button></div></div>'
        f'<div class="table-row" data-app="{id_}"><div>{CUORE}{t}'
        f'<button class="btn" type="button" data-app-detail="{id_}">Vedi</button></div></div>'
        f'<template id="app-detail-{id_}"><div class="detail-wrap"><div class="detail-actions"><button class="favorite-btn">{CUORE}{t}</div></div> '
        f'<div class="detail-facts">x</div></div></template>'
    )


def con_tasto(lingua, id_):
    voce = VOCI[id_]
    return ai_pagine.pulsante_installa(lingua, {"id": id_, "name": voce["name"]}, voce["kind"])


class Tasti(unittest.TestCase):
    def test_la_funzione_in_arrivo_non_serve_e_non_si_chiama(self):
        self.assertFalse(hasattr(ai_pagine, "pulsante_in_arrivo"))
        self.assertNotIn("pulsante_in_arrivo", Path(tasti.__file__).read_text(encoding="utf-8"))

    def test_una_voce_non_piu_installabile_perde_il_tasto_senza_errori(self):
        for lingua in ("it", "en"):
            testo = pagina(lingua, "ai-a--uno", con_tasto(lingua, "ai-a--uno"))
            nuovo = tasti.riallinea(testo, VOCI, set())
            self.assertNotIn("data-ai-install", nuovo)
            self.assertIn('data-app-detail="ai-a--uno"', nuovo)

    def test_una_voce_tornata_installabile_riprende_il_tasto_in_scheda_riga_e_dettaglio(self):
        for lingua, parola in (("it", "Installa"), ("en", "Install")):
            testo = pagina(lingua, "ai-b--due", None)
            nuovo = tasti.riallinea(testo, VOCI, {"ai-b--due"})
            self.assertEqual(nuovo.count('data-ai-install="ai-b--due"'), 3, nuovo)
            self.assertEqual(nuovo.count(f">{parola}</button>"), 3)
            # identico a quello del generatore, e un secondo passaggio non cambia nulla
            self.assertIn(con_tasto(lingua, "ai-b--due"), nuovo)
            self.assertEqual(tasti.riallinea(nuovo, VOCI, {"ai-b--due"}), nuovo)

    def test_un_tasto_di_un_altra_voce_non_si_confonde_col_dettaglio_della_prossima(self):
        con = pagina("it", "ai-a--uno", con_tasto("it", "ai-a--uno"))
        senza = pagina("it", "ai-b--due", None).replace('<html lang="it">', "")
        nuovo = tasti.riallinea(con + senza, VOCI, {"ai-a--uno", "ai-b--due"})
        self.assertEqual(nuovo.count('data-ai-install="ai-a--uno"'), 3)
        self.assertEqual(nuovo.count('data-ai-install="ai-b--due"'), 3)

    def test_il_tasto_torna_nelle_pagine_vere_in_scheda_riga_e_dettaglio(self):
        """Parte dalle pagine committate (a capo vero prima di `detail-facts`), non da una pagina costruita a mano."""
        voci, installabili = tasti.carica()
        for pagina_ in tasti.PAGINE:
            testo = pagina_.read_text(encoding="utf-8")
            id_ = sorted(installabili)[0]
            senza = tasti.riallinea(testo, voci, installabili - {id_})
            self.assertLess(senza.count(f'data-ai-install="{id_}"'), testo.count(f'data-ai-install="{id_}"'), pagina_.name)
            self.assertEqual(tasti.riallinea(senza, voci, installabili), testo, pagina_.name)

    def test_le_pagine_committate_sono_allineate(self):
        voci, installabili = tasti.carica()
        for pagina_ in tasti.PAGINE:
            testo = pagina_.read_text(encoding="utf-8")
            self.assertEqual(tasti.riallinea(testo, voci, installabili), testo, pagina_.name)


if __name__ == "__main__":
    unittest.main()
