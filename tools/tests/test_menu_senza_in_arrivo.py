"""Nel launcher (pagine Tauri) nessuna voce del menu, scheda o pannello dice «In arrivo»: i nostri prodotti non ancora fatti
(Prompticraft, il riquadro ExplainCraft, Preferiti e Cronologia di Explain, Installati · Starter kit · Classifica di AI) sono fuori,
dietro l'interruttore `PRODOTTI_IN_ARRIVO` di `sezioni_tauri.py` (richiesta di Pampa, 13 dic 2026).

Fuori dalla prova restano solo i tasti «Installa · in arrivo» delle schede AI di terzi (`data-ai-install`, disattivati): la voce è
di un altro autore e il tasto dice la verità sull'installazione, non è una sezione nostra."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sezioni_tauri

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
PAROLE = re.compile(r"in arrivo|coming soon|prossima versione|later version|not available yet|non è ancora disponibile", re.I)
SEGNI = ("soon-tag", "soon-tab", "data-section-soon", "data-ai-soon", "data-explain-soon", "pc-off", "soon-note", "data-prompticraft", "data-pc-")
# i pezzi che le sezioni aggiungono alla pagina di Doop (menu, schede, pannelli, annunci)
PEZZI = ("nav", "schede", "annuncio", "explainpanel", "creatorpanel", "repopanel", "spiegazioni")


def pagina(lingua):
    return (FRONT / f"{lingua}.html").read_text(encoding="utf-8")


class MenuSenzaInArrivo(unittest.TestCase):
    def test_nessun_pezzo_delle_sezioni_dice_in_arrivo_e_nessun_segno_di_voce_spenta(self):
        for lingua in ("it", "en"):
            testo = pagina(lingua)
            for nome in PEZZI:
                pezzi = re.findall(rf"<!--s:{nome}-->(.*?)<!--/s:{nome}-->", testo, re.S)
                self.assertTrue(pezzi, f"{lingua}: manca il pezzo {nome}")
                for pezzo in pezzi:
                    # i dati JSON dei pannelli (schede di terzi, testi delle spiegazioni) non sono voci di menu
                    pezzo = re.sub(r"<script[^>]*>.*?</script>", "", pezzo, flags=re.S)
                    self.assertNotRegex(pezzo, PAROLE, f"{lingua}: {nome}")
            fuori_dai_tasti_di_terzi = re.sub(r'<button[^>]*data-ai-install="[^"]*"[^>]*>[^<]*</button>', "", testo)
            for segno in SEGNI:
                self.assertNotIn(segno, fuori_dai_tasti_di_terzi, f"{lingua}: {segno}")

    def test_il_codice_che_resta_spento_non_e_in_nessun_caricamento_della_pagina(self):
        for lingua in ("it", "en"):
            testo = pagina(lingua)
            self.assertNotIn("prompticraft.js", testo, lingua)
            self.assertEqual(re.findall(r'data-section-tab="(\w+)"', testo), ["app", "repo", "ai", "explain", "creator"], lingua)

    def test_con_l_interruttore_acceso_le_voci_tornano_e_con_lo_spento_la_pagina_e_quella_del_repo(self):
        # La pagina vera è quella che `sezioni_tauri.py` scrive con l'interruttore spento: nessuna a mano.
        self.assertFalse(sezioni_tauri.PRODOTTI_IN_ARRIVO)
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)
        app, ai, programmi = sezioni_tauri.carica()
        with sezioni_tauri.prodotti_in_arrivo():
            acceso = sezioni_tauri.apply(pagina("it"), "it", app, ai, programmi)
        self.assertIn('data-section-tab="prompticraft"', acceso)
        self.assertIn("data-ai-soon", acceso)
        self.assertIn("data-explain-soon", acceso)


if __name__ == "__main__":
    unittest.main()
