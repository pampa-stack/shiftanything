"""Le pagine Tauri con le sezioni App e AI (#115): id, tasti Installa, Creator assente, pagine e catalog.js aggiornati."""

import json
import re
import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ai_scheda
import etichette_tauri
import sezioni_tauri

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
APPS = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
AI = json.loads((ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))
PROGRAMMI = json.loads((ROOT / "crates/core/ai-programmi.json").read_text(encoding="utf-8"))
PAGES = {name: (FRONT / f"{name}.html").read_text(encoding="utf-8") for name in ("index", "it", "en")}
AI_IDS = [voce["id"] for voce in AI["entries"]]
APP_IDS = [app["id"] for app in APPS]


def ids(page, prefix):
    return re.findall(re.escape(prefix) + r'([^"]+)"', page)


class Pagine(unittest.TestCase):
    def test_ogni_voce_ha_la_sua_scheda_riga_e_modello_e_nient_altro(self):
        atteso = sorted(APP_IDS + AI_IDS)
        for nome, pagina in PAGES.items():
            self.assertEqual(sorted(ids(pagina, ' data-app="')), sorted(atteso * 2), f"{nome}: card e righe di tabella")
            self.assertEqual(sorted(ids(pagina, '<template id="app-detail-')), atteso, f"{nome}: modelli di dettaglio")

    def test_le_card_della_sezione_app_sono_quelle_di_curated_nello_stesso_ordine(self):
        for nome, pagina in PAGES.items():
            griglia = pagina[pagina.index("data-catalog-grid"):pagina.index("data-catalog-table")]
            card = re.findall(r'<div class="cell" data-app="([^"]+)"', griglia)
            self.assertEqual([i for i in card if i not in set(AI_IDS)], APP_IDS, nome)
            self.assertEqual(sorted(i for i in card if i in set(AI_IDS)), sorted(AI_IDS), nome)

    def test_nessun_tasto_installa_ai_e_attivo_e_nessuno_porta_un_comando_nativo(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            parola = "in arrivo" if nome == "it" else "coming soon"
            for identificativo in AI_IDS:
                bottoni = re.findall(r'<button[^>]*data-ai-install="' + re.escape(identificativo) + r'"[^>]*>[^<]*</button>', pagina)
                self.assertTrue(bottoni, identificativo)
                for bottone in bottoni:
                    self.assertIn(" disabled", bottone)
                    self.assertIn(parola, bottone.lower())
                self.assertNotIn(f'data-native-app="{identificativo}"', pagina)

    def test_creator_non_c_e_e_le_sezioni_sono_due(self):
        for nome, pagina in PAGES.items():
            self.assertEqual(len(re.findall(r"data-section-tab=", pagina)), 2, nome)
            self.assertNotIn('data-section-tab="creator"', pagina)
        self.assertEqual([s[0] for s in sezioni_tauri.SEZIONI if s[2]], ["app", "ai"])
        self.assertIn("creator", [s[0] for s in sezioni_tauri.SEZIONI])

    def test_index_e_la_pagina_italiana(self):
        self.assertEqual(PAGES["index"], PAGES["it"])

    def test_i_filtri_nuovi_ci_sono_con_le_stesse_soglie_e_gli_stessi_programmi(self):
        for pagina in (PAGES["it"], PAGES["en"]):
            stelle = re.search(r'data-filter="stars_min">(.*?)</select>', pagina, re.S)[1]
            self.assertEqual(re.findall(r'<option value="(\d*)"', stelle), [""] + [str(s) for s in sezioni_tauri.SOGLIE])
            programmi = re.search(r'data-filter="program">(.*?)</select>', pagina, re.S)[1]
            self.assertEqual(re.findall(r'<option value="([^"]*)"', programmi), [""] + [p["id"] for p in PROGRAMMI["programs"]])

    def test_le_pagine_e_catalog_js_sono_aggiornati(self):
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)
        self.assertEqual(etichette_tauri.main(["--check"]), 0)

    def test_catalog_js_e_valido_e_ha_la_logica_di_sezione(self):
        script = (FRONT / "catalog.js").read_text(encoding="utf-8")
        self.assertIn(sezioni_tauri.MARCA_JS, script)
        self.assertIn("(data.section || 'app') === section", script)
        self.assertEqual(subprocess.run(["node", "--check", str(FRONT / "catalog.js")], capture_output=True).returncode, 0)

    def test_la_patch_di_catalog_js_si_ferma_se_doop_cambia_le_righe(self):
        with self.assertRaises(AssertionError):
            sezioni_tauri.patch_catalog_js("(() => { const x = 1; })();")


class Adattatore(unittest.TestCase):
    def test_una_voce_diventa_la_app_che_doop_disegna(self):
        voce = AI["entries"][0]
        app = ai_scheda.come_app(voce, "en", PROGRAMMI)
        self.assertEqual(app["id"], voce["id"])
        self.assertEqual(app["description"]["it"], voce["text"]["beginner"]["it"])
        self.assertEqual(app["alternatives"], [p["name"] for p in PROGRAMMI["programs"] if p.get(voce["kind"])] if voce["kind"] != "repo" else [])
        self.assertEqual(app["release"]["date"], voce["last_commit"])
        self.assertEqual(app["screenshots"], [])
        self.assertNotIn("description", app["agent"])

    def test_licenza_non_dichiarata_ha_il_testo_della_lingua(self):
        senza = next(v for v in AI["entries"] if not v["license"]["declared"])
        self.assertEqual(ai_scheda.licenza(senza, "it"), "Nessuna licenza dichiarata")
        self.assertEqual(ai_scheda.licenza(senza, "en"), "No license declared")

    def test_il_testo_di_terzi_non_arriva_nelle_pagine(self):
        # solo i nostri testi e i fatti: nessun URL tranne repo, stelle e pagine dei programmi
        for voce in AI["entries"]:
            for livello in voce["text"].values():
                for valore in livello.values():
                    self.assertNotRegex(valore, r"https?://|<|>")


if __name__ == "__main__":
    unittest.main()
