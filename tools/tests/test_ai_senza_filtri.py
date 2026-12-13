"""Le voci AI «senza filtri» (0.30): il segno è controllato e la card mostra il badge, senza escludere la voce."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_catalogo as tool
import ai_pagine
import test_ai_catalogo as base


class SenzaFiltri(unittest.TestCase):
    def ai(self, **campi):
        ai = base.valido()
        ai["entries"][0].update(campi)
        return ai

    def controlla(self, ai):
        return tool.controlla(ai, base.PROGRAMMI, base.CATEGORIE, base.APP)

    def test_una_voce_senza_filtri_entra_nel_catalogo(self):
        self.assertEqual(self.controlla(self.ai(senza_filtri=True)), 3)

    def test_il_segno_diverso_da_true_e_rifiutato(self):
        for valore in (False, "si", 1):
            with self.assertRaisesRegex(tool.Errore, "E_SENZA_FILTRI"):
                self.controlla(self.ai(senza_filtri=valore))

    def test_il_badge_c_solo_sulle_voci_segnate_in_entrambe_le_lingue(self):
        segnata = self.ai(senza_filtri=True)["entries"][0]
        normale = self.ai()["entries"][0]
        for lingua, parola in (("it", "Senza filtri"), ("en", "Unfiltered")):
            html = ai_pagine.badge_senza_filtri(lingua, segnata)
            self.assertIn('data-ai-unfiltered="true"', html)
            self.assertIn(parola, html)
            self.assertEqual(ai_pagine.badge_senza_filtri(lingua, normale), "")

    def test_il_segno_passa_da_costruisci_alla_voce_che_lo_ha(self):
        testi = {"entries": {"Esempio/Uno": {"kind": "repo", "category": "ai-dati", "level": "base", "senza_filtri": True,
                                              "text": base.testo()},
                             "Esempio/Due": {"kind": "repo", "category": "ai-dati", "level": "base", "text": base.testo(
                                 principiante_it="Altra voce di prova.", principiante_en="Another sample entry.",
                                 esperto_it="Fa altro ancora.", esperto_en="Does something else.",
                                 intermedio_it="Parti da qui per provare.", intermedio_en="Start here to try it.")}},
                 "esclusi": {}}
        candidati = {n: {**base.fatti(nome=n), "liste": ["x"]} for n in ("Esempio/Uno", "Esempio/Due")}
        ai, _ = tool.costruisci(candidati, testi, base.PROGRAMMI, base.CATEGORIE, base.APP, base.OGGI)
        per_nome = {v["name"]: v for v in ai["entries"]}
        self.assertIs(per_nome["Uno"].get("senza_filtri"), True)
        self.assertNotIn("senza_filtri", per_nome["Due"])


if __name__ == "__main__":
    unittest.main()
