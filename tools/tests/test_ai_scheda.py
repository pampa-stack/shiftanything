"""Ogni voce AI genera la sua scheda (#115): i dati di `ai_scheda.come_app` e, se c'è la cartella di design di Regia, la scheda vera.

La cartella di design (doop_catalogo.py, doop_build.py, ...) non è nella repo: si legge da SHIFT_DOOP_DIR o da
/mnt/dati/lavori/doop-design. Senza, la prova sul generatore si salta (e il test lo dice), la prova sui dati resta.
"""

import importlib
import os
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ai_scheda

AI, PROGRAMMI, CATEGORIE = ai_scheda.carica()
DOOP = Path(os.environ.get("SHIFT_DOOP_DIR", "/mnt/dati/lavori/doop-design"))


def doop():
    """Il generatore di Regia, senza toccare i suoi file: le parole che solo la sezione AI usa si registrano in memoria."""
    if not (DOOP / "doop_catalogo.py").exists():
        return None
    api = types.ModuleType("doop_api")
    api.D = api.unpack = None
    sys.modules.setdefault("doop_api", api)
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(DOOP))
    try:
        design = importlib.import_module("doop_catalogo")
    finally:
        sys.path.remove(str(DOOP))
    design.LABELS["ai"] = ("Strumento AI", "AI tool")
    for tipo in ("mcp", "skill", "repo"):
        design.LABELS["ai_" + tipo] = (tipo, tipo)
    for categoria in CATEGORIE["categories"]:
        design.CATEGORIES[categoria["id"]] = (categoria["name"]["it"], categoria["name"]["en"])
    return design


class DatiDellaScheda(unittest.TestCase):
    def test_ogni_voce_ha_tutte_le_chiavi_che_il_generatore_legge(self):
        for voce in AI["entries"]:
            for lingua in ("it", "en"):
                app = ai_scheda.come_app(voce, lingua, PROGRAMMI)
                self.assertEqual(set(ai_scheda.CHIAVI) - set(app), set(), voce["id"])

    def test_i_valori_vengono_dalla_voce(self):
        nomi = {p["id"]: p["name"] for p in PROGRAMMI["programs"]}
        for voce in AI["entries"]:
            app = ai_scheda.come_app(voce, "it", PROGRAMMI)
            self.assertEqual(app["description"], voce["text"]["beginner"])
            self.assertEqual(app["alternatives"], [nomi[c["program"]] for c in voce["compatible"]])
            self.assertEqual(app["release"]["date"], voce["last_commit"])
            self.assertEqual(app["stars"]["count"], voce["stars"]["count"])
            self.assertEqual(app["agent"]["kind"], "ai_" + voce["kind"])
            self.assertEqual(app["logo"], f'media/ai-icons/{voce["id"]}.png')
            self.assertEqual(app["screenshots"], [])

    def test_licenza_non_dichiarata_ha_il_testo_della_lingua(self):
        senza = next(v for v in AI["entries"] if not v["license"]["declared"])
        self.assertEqual(ai_scheda.licenza(senza, "it"), "Nessuna licenza dichiarata")
        self.assertEqual(ai_scheda.licenza(senza, "en"), "No license declared")
        con = next(v for v in AI["entries"] if v["license"]["declared"])
        self.assertEqual(ai_scheda.licenza(con, "en"), con["license"]["spdx"])

    def test_il_testo_di_terzi_non_c_e(self):
        for voce in AI["entries"]:
            self.assertNotIn("description", voce)
            for livello in voce["text"].values():
                for valore in livello.values():
                    self.assertNotRegex(valore, r"https?://|<|>")


class ConIlGeneratoreDiRegia(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.design = doop()
        if cls.design is None:
            raise unittest.SkipTest(f"cartella di design non trovata ({DOOP}): scheda vera non provata")

    def test_ogni_voce_genera_la_sua_scheda_la_sua_riga_e_il_suo_dettaglio(self):
        for voce in AI["entries"]:
            for lingua in ("it", "en"):
                app = ai_scheda.come_app(voce, lingua, PROGRAMMI)
                scheda = self.design.card(lingua, app)
                self.assertIn(f'data-app="{voce["id"]}"', scheda, voce["id"])
                self.assertIn(voce["name"].replace("&", "&amp;"), scheda)
                self.assertIn(f'data-favorite-app="{voce["id"]}"', scheda)
                dettaglio = self.design.detail_content(lingua, app)
                self.assertIn(f"<h1>{voce['name'].replace('&', '&amp;')}</h1>", dettaglio, voce["id"])

    def test_il_logo_rimane_nella_testata_e_l_anteprima_diventa_spiegazione(self):
        import ai_pagine
        originals = {name: getattr(self.design, name) for name in ('action', 'app_attributes', 'card', 'detail_content')}
        ai_pagine.etichette(self.design)
        ai_pagine.applica(self.design, AI, 'it', PROGRAMMI)
        try:
            for kind in ('repo', 'mcp', 'skill'):
                entry = next(entry for entry in AI['entries'] if entry['kind'] == kind)
                app = ai_scheda.come_app(entry, 'it', PROGRAMMI)
                card = self.design.card('it', app)
                self.assertIn(app['logo'], card)
                self.assertIn('data-ai-explain', card)
                self.assertNotIn('<button class="preview-shot', card)
        finally:
            for name, function in originals.items():
                setattr(self.design, name, function)

    def test_la_lista_intera_si_disegna(self):
        for lingua in ("it", "en"):
            apps = [ai_scheda.come_app(voce, lingua, PROGRAMMI) for voce in AI["entries"]]
            self.design.APPS, self.design.BY_ID = apps, {a["id"]: a for a in apps}
            pagina = self.design.listing(lingua, "all_apps")
            self.assertEqual(pagina.count('<div class="cell" data-app="'), len(apps))
            self.assertEqual(pagina.count('<div class="table-row catalog-row" data-app="'), len(apps))
            self.assertEqual(pagina.count('<template id="app-detail-'), len(apps))


if __name__ == "__main__":
    unittest.main()
