"""Le pagine Tauri con le sezioni App · AI · Explain · Creator | Prompticraft (#115): id, tasti Installa, voci spente, pagine e catalog.js aggiornati.
Il tasto Installa di una voce AI è attivo solo con un'installazione verificata (#211, `ai-install.json`); la sezione AI nella barra è accesa (0.24)."""

import copy
import json
import re
import subprocess
import sys
import unittest
from html import escape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from dipendenze_prove import richiede_node  # noqa: E402
import ai_pagine
import ai_scheda
import etichette_tauri
import sezioni_tauri
from pagine_in_arrivo import pagina as pagina_in_arrivo

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
APPS = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
AI = json.loads((ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))
PROGRAMMI = json.loads((ROOT / "crates/core/ai-programmi.json").read_text(encoding="utf-8"))
INSTALLABILI = {voce["id"] for voce in json.loads((ROOT / "crates/core/ai-install.json").read_text(encoding="utf-8"))["entries"]}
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

    def test_il_tasto_installa_ai_e_attivo_solo_con_installazione_verificata_e_mai_nativo(self):
        _kind = {voce["id"]: voce["kind"] for voce in AI["entries"]}
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            parola = "in arrivo" if nome == "it" else "coming soon"
            attivo = "Installa" if nome == "it" else "Install"
            for identificativo in AI_IDS:
                bottoni = re.findall(r'<button[^>]*data-ai-install="' + re.escape(identificativo) + r'"[^>]*>[^<]*</button>', pagina)
                self.assertTrue(bottoni, identificativo)
                for bottone in bottoni:
                    self.assertNotIn("data-native-app", bottone)
                    if identificativo in INSTALLABILI:
                        self.assertNotIn(" disabled", bottone, identificativo)
                        self.assertIn(f'data-ai-kind="{_kind[identificativo]}"', bottone)
                        self.assertIn(f">{attivo}</button>", bottone)
                    else:
                        self.assertIn(" disabled", bottone)
                        self.assertIn(parola, bottone.lower())
                self.assertNotIn(f'data-native-app="{identificativo}"', pagina)
            self.assertEqual(len(re.findall(r'data-ai-kind="', pagina)), 3 * len(INSTALLABILI), nome)

    def test_la_barra_ha_le_cinque_sezioni_vere_e_nessuna_voce_in_arrivo(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            barra = re.search(r'<nav class="sections" aria-label="([^"]+)">(.*?)</nav>', pagina, re.S)
            self.assertIsNotNone(barra, nome)
            voci = re.findall(r'<button type="button" class="section-tab"([^>]*)>(.*?)</button>', barra[2])
            self.assertEqual([re.sub(r"<[^>]+>", "", testo) for _, testo in voci], ["App", "Repo", "AI", "Explain", "Creator"], nome)
            self.assertEqual(len(re.findall(r"data-section-tab=", pagina)), 5, nome)
            self.assertEqual(len(re.findall(r"data-section-soon=", pagina)), 0, nome)
            self.assertNotIn('role="separator"', barra[2], nome)
            self.assertNotRegex(barra[0], "In arrivo|Coming soon", nome)
            self.assertNotIn("prompticraft", barra[0].lower(), nome)
        self.assertEqual([s[0] for s in sezioni_tauri.sezioni_del_menu()], ["app", "repo", "ai", "explain", "creator"])

    def test_con_l_interruttore_acceso_la_barra_ha_anche_prompticraft_con_il_suo_in_arrivo(self):
        for nome in ("it", "en"):
            pagina = pagina_in_arrivo(nome)
            barra = re.search(r'<nav class="sections" aria-label="([^"]+)">(.*?)</nav>', pagina, re.S)
            self.assertIsNotNone(barra, nome)
            self.assertEqual(barra[1], "Sezioni" if nome == "it" else "Sections")
            voci = re.findall(r'<button type="button" class="section-tab"([^>]*)>(.*?)</button>', barra[2])
            nomi = [re.sub(r"<[^>]+>", "", testo) for _, testo in voci]
            atteso = [s[1][nome] for s in sezioni_tauri.SEZIONI]
            self.assertEqual([n.replace("In arrivo", "").replace("Coming soon", "") for n in nomi], atteso, nome)
            self.assertLess(barra[2].index('role="separator"'), barra[2].index("Prompticraft"))
            self.assertGreater(barra[2].index('role="separator"'), barra[2].index("Creator"))
            for attributi, testo in voci:
                acceso = "data-section-tab=" in attributi
                anteprima = 'data-section-tab="prompticraft"' in attributi
                self.assertEqual("aria-disabled" in attributi, not acceso, testo)
                self.assertEqual("aria-current" in attributi, 'data-section-tab="app"' in attributi, testo)
                if not acceso:
                    self.assertIn("aria-describedby=\"section-soon-note\"", attributi)
                    self.assertRegex(testo, "In arrivo|Coming soon")
                elif anteprima:
                    # Si apre (#214) e tiene «In arrivo»: l'installazione non c'è ancora (#215).
                    self.assertIn('aria-describedby="prompticraft-bar-note"', attributi)
                    self.assertRegex(testo, "In arrivo|Coming soon")
                else:
                    self.assertNotRegex(testo, "In arrivo|Coming soon")
            # AI è accesa (0.24, #229 #230 #237). Explain è accesa (#226).
            # Creator è accesa (#212). Prompticraft si apre e tiene «In arrivo» (#214).
            self.assertEqual(len(re.findall(r"data-section-tab=", pagina)), 6, nome)
            self.assertEqual(len(re.findall(r"data-section-soon=", pagina)), 0, nome)
            self.assertIn('data-section-tab="ai"', pagina)
            self.assertNotIn('data-section-soon="ai"', pagina)
            self.assertIn('data-section-tab="explain"', pagina)
            self.assertNotIn('data-section-soon="explain"', pagina)
            self.assertIn('data-section-tab="creator"', pagina)
            self.assertNotIn('data-section-soon="creator"', pagina)
            self.assertIn('data-section-tab="prompticraft"', pagina)
            self.assertNotIn('data-section-soon="prompticraft"', pagina)
        self.assertEqual([s[0] for s in sezioni_tauri.SEZIONI], ["app", "repo", "ai", "explain", "creator", "prompticraft"])
        self.assertEqual([s[0] for s in sezioni_tauri.SEZIONI if s[2]], ["app", "repo", "ai", "explain", "creator", "prompticraft"])

    def test_il_modulo_della_finestra_dove_installare_carica_dopo_native(self):
        for nome, pagina in PAGES.items():
            self.assertIn('<script defer src="native.js"></script><!--s:aiinstall--><script defer src="ai-install.js"></script><!--/s:aiinstall-->', pagina, nome)

    @richiede_node
    def test_ai_install_js_ha_una_sintassi_valida(self):
        self.assertEqual(subprocess.run(["node", "--check", str(FRONT / "ai-install.js")], capture_output=True).returncode, 0)

    def test_la_sezione_ai_non_ha_schede_spente_nelle_pagine_vere(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            self.assertNotIn("data-ai-soon", pagina, nome)
            self.assertNotIn('class="soon-tab"', pagina, nome)

    def test_con_l_interruttore_acceso_le_schede_ai_che_non_ci_sono_ancora_sono_spente_e_lo_dicono(self):
        for nome in ("it", "en"):
            pagina = pagina_in_arrivo(nome)
            spente = re.findall(r'<button type="button" class="soon-tab"[^>]*data-ai-soon="(\w+)"[^>]*aria-disabled="true"[^>]*>(.*?)</button>', pagina)
            self.assertEqual([i for i, _ in spente], ["installed", "starter", "ranking"], nome)
            for _, testo in spente:
                self.assertRegex(testo, "In arrivo|Coming soon")

    def test_ogni_filtro_di_design_c_e_in_tutte_e_due_le_lingue(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            for chiave in ("provider", "category", "stars_min", "level_ai", "program", "sort"):
                self.assertEqual(len(re.findall(rf'<select data-filter="{chiave}"', pagina)), 1, f"{nome} {chiave}")
            self.assertEqual(re.findall(r'data-catalog-kind="(\w+)"', pagina), ["all", "repo", "mcp", "skill"])
            self.assertEqual(re.findall(r'data-explain="(\w+)"', pagina), ["beginner", "intermediate", "expert"])

    def test_il_riquadro_di_ogni_scheda_ha_i_tre_testi_della_voce(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            riquadri = re.findall(r'<div class="preview-shot ai-explain" data-ai-explain data-beginner="([^"]*)" data-intermediate="([^"]*)" data-expert="([^"]*)"><p>([^<]*)</p></div>', pagina)
            self.assertEqual(len(riquadri), len(AI_IDS), nome)
            attesi = [tuple(escape(v["text"][livello][nome]) for livello in ("beginner", "intermediate", "expert")) for v in AI["entries"]]
            self.assertEqual(sorted((a, b, c) for a, b, c, _ in riquadri), sorted(attesi))
            self.assertTrue(all(a == d for a, _, _, d in riquadri), "all'inizio si vede il testo da principiante")

    def test_il_tasto_della_scheda_di_una_voce_ai_non_dice_app(self):
        self.assertEqual(re.findall(r'<button[^>]*data-app-detail="ai-[^"]*"[^>]*>View app</button>', PAGES["en"]), [])
        self.assertEqual(len(re.findall(r'<button[^>]*data-app-detail="ai-[^"]*"[^>]*>View details</button>', PAGES["en"])), 2 * len(AI_IDS))

    def test_index_e_la_pagina_italiana(self):
        self.assertEqual(PAGES["index"], PAGES["it"])

    def test_i_filtri_nuovi_ci_sono_con_le_stesse_soglie_e_gli_stessi_programmi(self):
        for pagina in (PAGES["it"], PAGES["en"]):
            stelle = re.search(r'data-filter="stars_min">(.*?)</select>', pagina, re.S)[1]
            self.assertEqual(re.findall(r'<option value="(\d*)"', stelle), [""] + [str(s) for s in sezioni_tauri.SOGLIE])
            programmi = re.search(r'data-filter="program">(.*?)</select>', pagina, re.S)[1]
            self.assertEqual(re.findall(r'<option value="([^"]*)"', programmi), [""] + [p["id"] for p in PROGRAMMI["programs"]])

    def test_il_filtro_intermedio_compare_solo_con_voci_di_quel_livello(self):
        ai = {"entries": [{"level": "base"}, {"level": "avanz"}]}
        for lingua in ("it", "en"):
            with self.subTest(lingua=lingua):
                self.assertNotIn('value="intermedio"', sezioni_tauri.filtri_nuovi(lingua, PROGRAMMI, ai))
                positivo = copy.deepcopy(ai)
                positivo["entries"][0]["level"] = "intermedio"
                self.assertIn('value="intermedio"', sezioni_tauri.filtri_nuovi(lingua, PROGRAMMI, positivo))

    def test_le_pagine_e_catalog_js_sono_aggiornati(self):
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)
        self.assertEqual(etichette_tauri.main(["--check"]), 0)

    def test_catalog_js_ha_la_logica_di_sezione(self):
        script = (FRONT / "catalog.js").read_text(encoding="utf-8")
        self.assertIn(sezioni_tauri.MARCA_JS, script)
        self.assertIn("(data.section || 'app') === section", script)
        self.assertIn(sezioni_tauri.marca_js(), script)

    @richiede_node
    def test_catalog_js_ha_una_sintassi_valida(self):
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

    def test_il_generatore_sceglie_il_tasto_in_base_alla_verifica(self):
        verificata = next(v for v in AI["entries"] if v["id"] in INSTALLABILI)
        senza = next(v for v in AI["entries"] if v["id"] not in INSTALLABILI)
        for lingua, attivo, parola in (("it", "Installa", "in arrivo"), ("en", "Install", "coming soon")):
            app = ai_scheda.come_app(verificata, lingua, PROGRAMMI)
            bottone = ai_pagine.pulsante_installa(lingua, app, verificata["kind"])
            self.assertNotIn(" disabled", bottone)
            self.assertIn(f'data-ai-kind="{verificata["kind"]}"', bottone)
            self.assertIn(f'data-ai-name="{escape(app["name"])}"', bottone)
            self.assertIn(f">{attivo}</button>", bottone)
            self.assertNotIn("data-native-app", bottone)
            app = ai_scheda.come_app(senza, lingua, PROGRAMMI)
            bottone = ai_pagine.pulsante_in_arrivo(lingua, app)
            self.assertIn(" disabled", bottone)
            self.assertIn(parola, bottone.lower())
            self.assertNotIn("data-native-app", bottone)


if __name__ == "__main__":
    unittest.main()
