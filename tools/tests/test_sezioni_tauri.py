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
import dettagli_a_parte
import etichette_tauri
import sezioni_tauri

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
APPS = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
AI = json.loads((ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))
PROGRAMMI = json.loads((ROOT / "crates/core/ai-programmi.json").read_text(encoding="utf-8"))
INSTALLABILI = ai_pagine.voci_installabili(AI)
PAGES = {name: dettagli_a_parte.leggi(FRONT / f"{name}.html") for name in ("index", "it", "en")}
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

    def test_il_tasto_installa_ai_c_e_solo_con_installazione_verificata_ed_e_attivo_e_mai_nativo(self):
        _kind = {voce["id"]: voce["kind"] for voce in AI["entries"]}
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            attivo = "Installa" if nome == "it" else "Install"
            for identificativo in AI_IDS:
                bottoni = re.findall(r'<button[^>]*data-ai-install="' + re.escape(identificativo) + r'"[^>]*>[^<]*</button>', pagina)
                if identificativo not in INSTALLABILI:
                    self.assertEqual(bottoni, [], f"{identificativo}: nessun tasto Installa, né spento né «in arrivo»")
                    continue
                self.assertTrue(bottoni, identificativo)
                for bottone in bottoni:
                    self.assertNotIn("data-native-app", bottone)
                    self.assertNotIn(" disabled", bottone, identificativo)
                    self.assertIn(f'data-ai-kind="{_kind[identificativo]}"', bottone)
                    self.assertIn(f">{attivo}</button>", bottone)
            self.assertNotIn("data-ai-install", "".join(re.findall(r"<button[^>]*\bdisabled\b[^>]*>", pagina)), nome)
            self.assertNotIn("data-native-app=\"ai-", pagina)
            self.assertEqual(len(re.findall(r'data-ai-kind="', pagina)), 3 * len(INSTALLABILI), nome)

    def test_la_barra_ha_solo_le_quattro_sezioni_che_funzionano(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            barra = re.search(r'<nav class="sections" aria-label="([^"]+)">(.*?)</nav>', pagina, re.S)
            self.assertIsNotNone(barra, nome)
            self.assertEqual(barra[1], "Sezioni" if nome == "it" else "Sections")
            voci = re.findall(r'<button type="button" class="section-tab"([^>]*)>(.*?)</button>', barra[2])
            nomi = [re.sub(r"<[^>]+>", "", testo) for _, testo in voci]
            atteso = [s[1][nome] for s in sezioni_tauri.SEZIONI]
            self.assertEqual([n.replace("In arrivo", "").replace("Coming soon", "") for n in nomi], atteso, nome)
            self.assertNotIn("Prompticraft", barra[2])
            for attributi, testo in voci:
                self.assertIn("data-section-tab=", attributi, testo)
                self.assertNotIn("aria-disabled", attributi, testo)
                self.assertEqual("aria-current" in attributi, 'data-section-tab="app"' in attributi, testo)
                self.assertNotRegex(testo, "In arrivo|Coming soon")
            # Una sezione che non funziona non si mostra spenta: Prompticraft è fuori dalla barra (0.30);
            # la scheda Repo è entrata nella sezione AI (0.30.1): niente voce Repo, niente pannello Repo.
            self.assertEqual(len(re.findall(r"data-section-tab=", pagina)), 4, nome)
            self.assertEqual(len(re.findall(r"data-section-soon=", pagina)), 0, nome)
            self.assertIn('data-section-tab="ai"', pagina)
            self.assertNotIn('data-section-soon="ai"', pagina)
            self.assertIn('data-section-tab="explain"', pagina)
            self.assertNotIn('data-section-soon="explain"', pagina)
            self.assertIn('data-section-tab="creator"', pagina)
            self.assertNotIn('data-section-soon="creator"', pagina)
            self.assertNotIn('data-section-tab="prompticraft"', pagina)
            self.assertNotIn("data-prompticraft-panel", pagina)
            self.assertNotIn('data-section-tab="repo"', pagina)
            self.assertNotIn("data-repo-panel", pagina)
        self.assertEqual([s[0] for s in sezioni_tauri.SEZIONI], ["app", "ai", "explain", "creator"])
        self.assertTrue(all(s[2] for s in sezioni_tauri.SEZIONI))

    def test_il_modulo_della_finestra_dove_installare_carica_dopo_native(self):
        for nome, pagina in PAGES.items():
            self.assertIn('<script defer src="native.js"></script><!--s:aiinstall--><script defer src="ai-install.js"></script><!--/s:aiinstall-->', pagina, nome)

    @richiede_node
    def test_ai_install_js_ha_una_sintassi_valida(self):
        self.assertEqual(subprocess.run(["node", "--check", str(FRONT / "ai-install.js")], capture_output=True).returncode, 0)

    @richiede_node
    def test_ai_repo_js_ha_una_sintassi_valida(self):
        self.assertEqual(subprocess.run(["node", "--check", str(FRONT / "ai-repo.js")], capture_output=True).returncode, 0)

    def test_le_schede_della_sezione_ai_che_non_funzionano_non_si_mostrano(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            self.assertNotIn("data-ai-soon", pagina, nome)
            self.assertNotIn("data-explain-soon", pagina, nome)
            self.assertNotIn('class="soon-tab"', pagina, nome)

    def test_ogni_filtro_di_design_c_e_in_tutte_e_due_le_lingue(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            for chiave in ("provider", "category", "stars_min", "level_ai", "program", "language_ai", "license_ai", "sort"):
                self.assertEqual(len(re.findall(rf'<select data-filter="{chiave}"', pagina)), 1, f"{nome} {chiave}")
            # Il filtro Repo della sezione AI mostra anche le voci del feed firmato (0.30.1).
            self.assertEqual(re.findall(r'data-catalog-kind="(\w+)"', pagina), ["all", "repo", "mcp", "skill"])
            self.assertEqual(re.findall(r'data-explain="(\w+)"', pagina), ["beginner", "intermediate", "expert"])

    def test_il_feed_repo_entra_in_ai_a_runtime(self):
        for nome in ("it", "en"):
            pagina = PAGES[nome]
            self.assertIn("<!--s:feedscript-->", pagina, nome)
            self.assertIn('<script type="module" src="ai-repo.js"></script>', pagina, nome)
            self.assertNotIn("reposcript", pagina, nome)
            self.assertNotIn('<script type="module" src="repo.js"></script>', pagina, nome)
            blocco = re.search(r'<!--s:feeddata--><script type="application/json" data-feed-data>(.*?)</script><!--/s:feeddata-->', pagina, re.S)
            self.assertIsNotNone(blocco, nome)
            dati = json.loads(blocco[1])
            self.assertTrue(dati["key"], nome)
            # I nomi delle categorie sono quelli del pannello Repo: riserva + nomi App (vince l'App).
            self.assertEqual(dati["categories"]["giochi"], "Giochi" if nome == "it" else "Games")
            self.assertIn("labels", dati)
            for chiave in ("open", "audience", "free", "reason", "error", "retry", "updated", "language",
                            "license", "type", "project", "stars", "details"):
                self.assertTrue(dati["labels"][chiave], f"{nome} {chiave}")
            # Niente annuncio per la sezione Repo: la voce non c'è più.
            self.assertNotIn("data-text-repo=", pagina, nome)
            self.assertNotIn("Sezione Repo", pagina, nome)
            self.assertNotIn("Repo section", pagina, nome)

    def test_le_pagine_repo_del_web_reindirizzano_al_launcher(self):
        for lingua in ("it", "en"):
            percorso = ROOT / "apps" / "artcraft-launcher-web" / f"repo-{lingua}.html"
            pagina = percorso.read_text(encoding="utf-8")
            self.assertIn('http-equiv="refresh" content="0; url=index.html"', pagina, lingua)
            self.assertIn('href="index.html"', pagina, lingua)
            self.assertNotIn("data-repo-panel", pagina, lingua)
        indice = (ROOT / "apps" / "artcraft-launcher-web" / "index.html").read_text(encoding="utf-8")
        self.assertNotIn("launcher_repo", indice)
        self.assertNotIn("repo-it.html", indice)
        self.assertNotIn("repo-en.html", indice)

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
        # Il feed Repo entra in AI a runtime con lingua e licenza (0.30.1).
        self.assertIn("window.__aiFeedAdd", script)
        self.assertIn("data.language", script)
        self.assertIn("data.license", script)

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
        for lingua, attivo in (("it", "Installa"), ("en", "Install")):
            app = ai_scheda.come_app(verificata, lingua, PROGRAMMI)
            bottone = ai_pagine.pulsante_installa(lingua, app, verificata["kind"])
            self.assertNotIn(" disabled", bottone)
            self.assertIn(f'data-ai-kind="{verificata["kind"]}"', bottone)
            self.assertIn(f'data-ai-name="{escape(app["name"])}"', bottone)
            self.assertIn(f">{attivo}</button>", bottone)
            self.assertNotIn("data-native-app", bottone)
        # senza verifica nessun tasto: la prova sulle pagine è `test_il_tasto_installa_ai_c_e_solo_con_installazione_verificata_ed_e_attivo_e_mai_nativo`
        self.assertFalse(hasattr(ai_pagine, "pulsante_in_arrivo"))
        self.assertNotIn(senza["id"], INSTALLABILI)


if __name__ == "__main__":
    unittest.main()
