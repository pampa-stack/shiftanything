"""#642: la sezione App ha solo app con «Installa» per il sistema di chi guarda; le altre sono nel feed Repo."""
import json
import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_repo
import installabili_sistema as installabili
import sposta_schede_repo as sposta

DAY = date(2026, 12, 13)


def card(app_id, repo=None):
    return {"id": app_id, "repo": repo or f"https://github.com/example/{app_id}"}


class ElencoPerSistemaTest(unittest.TestCase):
    def test_il_file_della_pagina_e_aggiornato_e_ha_i_tre_sistemi(self):
        self.assertEqual(installabili.main(["--check"]), 0, "il file non coincide con l'elenco di oggi: python3 tools/installabili_sistema.py")
        doc = json.loads(installabili.OUTPUT.read_text(encoding="utf-8"))
        self.assertEqual(set(doc["systems"]), {"macos", "linux", "windows"})
        self.assertTrue(all(doc["systems"][name] == sorted(doc["systems"][name]) for name in doc["systems"]))

    def test_ogni_scheda_senza_installa_e_nel_feed_repo_e_quelle_che_il_catalogo_non_cita_non_ci_sono_piu(self):
        cards = json.loads(installabili.CURATED.read_text(encoding="utf-8"))
        doc = json.loads(installabili.OUTPUT.read_text(encoding="utf-8"))
        offered = {name: set(ids) for name, ids in doc["systems"].items()}
        go, hidden, stay = sposta.moved(cards, offered)
        self.assertEqual([entry["id"] for entry in go], [], "da togliere dal catalogo: python3 tools/sposta_schede_repo.py")
        listed = {json.loads(line)["repo"].lower() for line in sposta.OUTPUT.read_text(encoding="utf-8").splitlines() if line.strip()}
        self.assertEqual([entry["id"] for entry in hidden if entry["repo"].lower() not in listed], [], "senza riga nel feed Repo")
        # Le schede senza «Installa» ovunque e senza repository GitHub non si vedono in App (il filtro le nasconde) e il feed non le può descrivere.
        self.assertEqual({entry["id"] for entry in stay}, {"yakuake"})

    def test_la_data_e_oggi_salvo_richiesta_esplicita_anche_per_il_controllo(self):
        now = date(2027, 1, 20)
        self.assertEqual(installabili.day(None, now), now, "rigenerare e controllare usano la data di oggi, non quella del file")
        self.assertEqual(installabili.day(date(2026, 12, 1), now), date(2026, 12, 1), "una data storica solo se esplicita")

    def test_un_file_scaduto_non_passa_il_controllo(self):
        # Gli esiti del controllo automatico scadono dopo 30 giorni: l'elenco di 38 giorni dopo si restringe, e il file del
        # 13 dicembre ha app che l'elenco di allora non ha più, quindi `--check` senza feed (il file è contenuto nell'elenco) fallisce.
        doc = json.loads(installabili.OUTPUT.read_text(encoding="utf-8"))
        today = date.fromisoformat(doc["date"])
        later = installabili.document(today + timedelta(days=38))
        self.assertLess(sum(len(ids) for ids in later["systems"].values()), sum(len(ids) for ids in installabili.document(today)["systems"].values()),
                        "con gli esiti scaduti l'elenco si restringe")
        self.assertEqual(installabili.main(["--check", "--today", (today + timedelta(days=38)).isoformat()]), 1)

    def test_il_file_e_contenuto_nell_elenco_del_launcher_e_ogni_sistema_ne_ha_di_piu_dei_provati(self):
        doc = json.loads(installabili.OUTPUT.read_text(encoding="utf-8"))
        today = date.fromisoformat(doc["date"])
        verified = json.loads((installabili.APP / "verified-platforms.json").read_text(encoding="utf-8"))
        for name, ids in installabili.sets(today).items():
            system, arch = installabili.SYSTEMS[name]
            self.assertLessEqual(set(doc["systems"][name]), ids, f"{name}: il file ha app che l'elenco del launcher non offre")
            self.assertGreater(len(doc["systems"][name]), len(verified[system][arch]), name)

    def test_il_comando_rust_offre_a_ogni_sistema_le_stesse_app_della_regola_in_python(self):
        # La regola in Python (`controllo_automatico.offered_sets`) resta per i suoi rapporti; il launcher è quello di Rust.
        # Sono insiemi, non solo conteggi: se una delle due regole cambia da sola, qui si vede quali app.
        import controllo_automatico as auto
        today = date.fromisoformat(json.loads(installabili.OUTPUT.read_text(encoding="utf-8"))["date"])
        verified = json.loads((installabili.APP / "verified-platforms.json").read_text(encoding="utf-8"))
        checked = json.loads((installabili.APP / "auto-checked-platforms.json").read_text(encoding="utf-8"))
        python = auto.offered_sets(verified, checked, today, auto.consent_ids())
        for name, ids in installabili.sets(today).items():
            system, arch = installabili.SYSTEMS[name]
            self.assertEqual(ids, set(python[f"{system}/{arch}"][1]), name)


class SpostamentoTest(unittest.TestCase):
    def test_si_toglie_solo_chi_non_ha_installa_da_nessuna_parte_non_e_citato_e_ha_un_repo_github(self):
        cards = [card("con-mac"), card("con-win"), card("nessuno"), card("gitlab", "https://gitlab.com/example/gitlab"),
                 {**card("citato"), "functions": {"compare": [{"x": 1}], "kit": [], "find": []}}]
        offered = {"macos": {"con-mac"}, "linux": set(), "windows": {"con-win"}}
        go, hidden, stay = sposta.moved(cards, offered)
        self.assertEqual([entry["id"] for entry in go], ["nessuno"])
        self.assertEqual([entry["id"] for entry in hidden], ["citato"])
        self.assertEqual([entry["id"] for entry in stay], ["gitlab"])

    def test_le_righe_spostate_sono_nel_formato_del_feed_repo_e_non_duplicano_il_primo_lotto(self):
        root = Path(sposta.OUTPUT).parents[0]
        files = [root / "repo-verificati.jsonl", sposta.OUTPUT]
        apps = json.loads(installabili.CURATED.read_text(encoding="utf-8"))
        feed = catalogo_repo.feed(files, apps)
        repos = [entry["repo"].lower() for entry in feed["entries"]]
        self.assertEqual(len(repos), len(set(repos)))
        moved = {json.loads(line)["repo"].lower() for line in sposta.OUTPUT.read_text(encoding="utf-8").splitlines() if line.strip()}
        # Una scheda spostata che una release più nuova ha riportato in App (con «Installa») il feed Repo la lascia a App, come vuole
        # `catalogo_repo.shown_repos`: la riga resta nel file, ma il feed non la elenca due volte.
        in_app = catalogo_repo.shown_repos(apps)
        self.assertEqual(moved - in_app - set(repos), set(), "ogni scheda spostata è nel feed o è tornata in App")
        shown = installabili.shown_ids()
        self.assertFalse(moved & {app["repo"].lower().rstrip("/") for app in apps if app["id"] in shown}, "e nessuna è ancora in App")

    def test_il_testo_della_scheda_si_riusa_e_il_pubblico_dice_la_categoria(self):
        source = {"id": "x", "name": "X", "repo": "https://github.com/a/x", "category": "sic", "license": "MIT",
                  "description": {"it": "Descrizione già scritta.", "en": "Text already written."}, "stars": {"count": 7}}
        entry = sposta.row(source, {"language": "Go", "pushed": "2026-12-01"})
        self.assertEqual(entry["description"], source["description"])
        self.assertIn("Sicurezza difensiva", entry["audience"]["it"])
        self.assertEqual((entry["language"], entry["updated"], entry["stelle"]), ("Go", "2026-12-01", 7))
        catalogo_repo.card(entry)  # non solleva

    def test_il_taglio_toglie_scheda_riga_e_dettaglio_e_nient_altro(self):
        page = ('<div class="cell" data-app="a">\n <i></i>\n</div>\n<div class="cell" data-app="b">\n</div>\n'
                '<div class="table-row catalog-row" data-app="a">\n</div><div class="table-row catalog-row" data-app="b">\n</div>'
                '<template id="app-detail-a"><p></p></template><template id="app-detail-b"><p></p></template>')
        out = sposta.strip_page(page, ["a"])
        self.assertNotIn('data-app="a"', out)
        self.assertNotIn("app-detail-a", out)
        self.assertEqual(out.count('data-app="b"'), 2)
        self.assertIn("app-detail-b", out)
        with self.assertRaises(AssertionError):
            sposta.strip_page(page, ["assente"])


if __name__ == "__main__":
    unittest.main()
