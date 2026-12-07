"""Funzioni da documentazione (#210): estrazione, proposte unverified, mai cancellazioni. Niente rete."""

import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import aggiorna_funzioni_doc as af

FIX = Path(__file__).parent / "fixtures" / "funzioni_doc"
AS_OF = "2026-11-30"


def app(app_id="demo", repo="https://github.com/example/demo", evidence=None):
    return {"id": app_id, "name": "DemoApp", "repo": repo, "website": "https://example.org/docs",
            "agent": [{"kind": "api", "source": "https://example.org/api/agent"}],
            "functions": {"compare": [{"profile": "paid", "evidence": evidence or {}}]}}


class FakeFetch:
    def __init__(self, pages):
        self.pages = pages

    def text(self, url, maximum=0):
        if url not in self.pages:
            raise OSError("offline fixture")
        return self.pages[url]

    def json(self, url):
        return {"results": [{"id": "/example/demo"}]}


def no_aiuti(app, *a):
    return [], "not_found"


class TestAggiornaFunzioniDoc(unittest.TestCase):
    def run_one(self, scheda, pages):
        fake = FakeFetch(pages)
        return af.run([scheda], set(), AS_OF, fetch_text_fn=fake.text,
                      fetch_json_fn=fake.json, deepwiki_fn=no_aiuti, context7_fn=no_aiuti)

    def test_nuova_funzione_proposta_unverified_con_link_e_data(self):
        pages = {"https://example.org/docs": (FIX / "pagina.md").read_text(),
                 "https://raw.githubusercontent.com/example/demo/HEAD/README.md": "# DemoApp\n"}
        result = self.run_one(app(), pages)
        nuove = result["receipts"][0]["nuove_proposte_unverified"]
        ids = {n["id"] for n in nuove}
        self.assertIn("export-photos-pdf", ids)
        for n in nuove:
            self.assertEqual(n["state"], "unverified")
            self.assertEqual(n["source"], "https://example.org/docs")
            self.assertEqual(n["found_on"], AS_OF)

    def test_titoli_da_sviluppo_non_sono_funzioni(self):
        found = af.extract_functions((FIX / "pagina.md").read_text())
        self.assertNotIn("install-dependencies-npm", found)
        self.assertNotIn("install-build-tools", found)

    def test_html_solo_testo_visibile(self):
        found = af.extract_functions((FIX / "pagina.html").read_text())
        self.assertIn("sync-notes-across-devices", found)
        self.assertIn("encrypt-notes-end-end", found)

    def test_scomparsa_segnalata_mai_cancellata(self):
        scheda = app(evidence={"export-photos-pdf": {"state": "supported", "source": "https://example.org/docs"},
                               "old-feature": {"state": "supported", "source": "https://example.org/docs"}})
        pages = {"https://example.org/docs": (FIX / "pagina.md").read_text(),
                 "https://raw.githubusercontent.com/example/demo/HEAD/README.md": "# DemoApp\n"}
        receipt = self.run_one(scheda, pages)["receipts"][0]
        self.assertEqual([s["id"] for s in receipt["scomparse_segnalate"]], ["old-feature"])
        self.assertEqual(receipt["prima"]["funzioni"], 2)  # resta in scheda: nessuna cancellazione

    def test_repo_non_github_aiuti_saltati_ufficiale_resta(self):
        scheda = app(repo="https://invent.kde.org/multimedia/kdenlive")
        self.assertEqual(af.context7_pages(scheda)[1], "non_github")
        self.assertEqual(af.deepwiki_pages(scheda)[1], "non_github")
        self.assertTrue(af.official_urls(scheda))

    def test_aggancio_sentinella_doc_changes(self):
        report = {"doc_changes": [{"id": "ollama"}], "doc_checked": ["x"]}
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "report.json"
            path.write_text(json.dumps(report))
            self.assertEqual(af.selected_from_report(path), {"ollama"})

    def test_nessuna_fonte_ufficiale_saltata(self):
        scheda = {"id": "vuota", "name": "Vuota", "repo": "", "agent": [], "functions": {}}
        fake = FakeFetch({})
        result = af.run([scheda], set(), AS_OF, fetch_text_fn=fake.text, fetch_json_fn=fake.json,
                        deepwiki_fn=no_aiuti, context7_fn=no_aiuti)
        self.assertEqual(result["skipped"], [{"id": "vuota", "reason": "no_official_source"}])


    def test_context7_risposta_lista_non_interrompe(self):
        self.assertEqual(af.context7_pages(app(), lambda url: [])[1], "context7_bad_reply")

    def test_righe_download_pacchetti_e_menu_scarta(self):
        testo = ("## Download\n- AppImage (ARM64)Any distro on 64-bit ARM.photocraft-0.23.1-linux-aarch64.AppImage\n"
                 "- Debian package (x8664) photcraft.deb\n- Every Crafting App\n"
                 "- This is a very long glued title without spaces aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa token\n"
                 "- " + "word " * 25 + "\n")
        self.assertEqual(af.extract_functions(testo), {})

    def test_preferisce_elenco_sotto_features(self):
        testo = ("## Menu\n- Export photos to PDF\n## Features\n- Organize photos in albums\n- Share albums with a link\n")
        found = af.extract_functions(testo)
        self.assertIn("organize-photos-albums", found)
        self.assertNotIn("export-photos-pdf", found)

    def test_link_markdown_non_corrompe_il_nome(self):
        found = af.extract_functions("## Features\n- [Export photos to PDF](https://example.org/x)\n")
        self.assertIn("export-photos-pdf", found)

if __name__ == "__main__":
    unittest.main()
