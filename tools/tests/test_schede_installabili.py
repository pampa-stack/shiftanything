"""Verifica il legame tra prova, versione e pacchetto nelle schede promosse."""
import sys
import unittest
from datetime import date
from pathlib import Path
from urllib.error import HTTPError

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from ai_catalogo import TETTO
from schede_installabili import package_entry, promote, read_tagged_license, release_license

REPO = "https://github.com/example/app"
TAG = "v1.0"
RELEASE = f"{REPO}/releases/tag/{TAG}"


class SchedeInstallabili(unittest.TestCase):
    def test_un_repo_ai_non_si_promuove_anche_con_maiuscole_diverse(self):
        ai = {"entries": [{"id": "ai-example--app", "repo": REPO + "/"}]}
        catalog, auto = [], {}
        row = {"identity": "cask:app", "repo": "https://github.com/Example/APP.git", "website": ""}
        result = promote([row], catalog, auto, {}, ai, {}, date.today())
        self.assertIn("repository già nel catalogo AI", result["refused"])
        self.assertEqual((catalog, auto), ([], {}))

    def test_un_catalogo_ai_oltre_il_tetto_blocca_la_generazione(self):
        ai = {"entries": [{}] * (TETTO + 1)}
        with self.assertRaisesRegex(ValueError, "oltre il tetto"):
            promote([], [], {}, {}, ai, {}, date.today())

    def test_il_file_licenza_si_legge_al_tag(self):
        def read(url):
            self.assertIn(f"/{TAG}/", url)
            return "Permission is hereby granted, free of charge", url

        tagged = read_tagged_license(REPO, TAG, "MIT", read)
        self.assertEqual(release_license(REPO, TAG, "MIT", tagged, [])["license"], "MIT")
        self.assertIsNone(release_license(REPO, "v2.0", "MIT", tagged, []))

    def test_la_licenza_con_nome_spdx_e_intestazione_markdown_si_riconosce(self):
        def read(url):
            if not url.endswith("/LICENSE-GPL-3.0"):
                raise HTTPError(url, 404, "not found", {}, None)
            return "GNU General Public License\n==========================\n\n_Version 3, 29 June 2007_\n", url

        tagged = read_tagged_license(REPO, TAG, "GPL-3.0", read)
        self.assertEqual(release_license(REPO, TAG, "GPL-3.0", tagged, [])["source"], f"{REPO}/blob/{TAG}/LICENSE-GPL-3.0")
        heading = "The GNU General Public License, Version 2, June 1991"
        source = read_tagged_license(REPO, TAG, "GPL-2.0", lambda url: (heading, url))
        self.assertEqual(source["license"], "GPL-2.0")

    def test_appstream_deve_riferirsi_allo_stesso_progetto_e_release(self):
        stream = {"source": "https://flathub.org/api/v2/appstream/example.app",
                  "urls": {"vcs_browser": REPO}, "is_free_license": True,
                  "project_license": "GPL-2.0+", "releases": [{"url": RELEASE}]}
        evidence = release_license(REPO, TAG, "GPL-2.0", {}, [stream])
        self.assertEqual(evidence["license"], "GPL-2.0-or-later")
        self.assertIsNone(release_license(REPO, "v2.0", "GPL-2.0", {}, [stream]))
        self.assertIsNone(release_license(REPO, TAG, "MIT", {}, [stream]))
        stream["urls"]["vcs_browser"] += "-unrelated"
        self.assertIsNone(release_license(REPO, TAG, "GPL-2.0", {}, [stream]))

    def test_zip_non_promosso_se_hash_o_programma_non_corrispondono(self):
        row = {"passes": True, "tag": TAG, "asset": "App-x64.zip", "suffix": ".zip",
               "url": f"{REPO}/releases/download/{TAG}/App-x64.zip", "sha256": "a" * 64, "bytes": 104}
        scan = {**row, "kind": "PortableZip", "programs": ["App.exe", "Helper.exe"]}
        self.assertIsNotNone(package_entry("app", "windows/x64", REPO, row, scan, date.today()))
        for variant in ({"programs": ["Helper.exe", "Other.exe"]}, {"sha256": "b" * 64}):
            self.assertIsNone(package_entry("app", "windows/x64", REPO, row, {**scan, **variant}, date.today()))

    def test_testo_originale_richiede_fonti_e_controllo_agente(self):
        identity = "flathub:example.app"
        row = {"identity": identity, "name": "Example", "repo": REPO, "website": "",
               "tag": TAG, "stars": 12, "published_at": "2026-01-02", "repository_spdx": "MIT",
               "tagged_license": {"tag": TAG, "license": "MIT", "source": f"{REPO}/blob/{TAG}/LICENSE"}}
        release = {"passes": True, "tag": TAG, "asset": "App-x64.AppImage", "suffix": ".appimage",
                   "url": f"{REPO}/releases/download/{TAG}/App-x64.AppImage", "sha256": "a" * 64, "bytes": 104}
        row["packages"] = {"linux/x64": {"release": release, "scan": {**release, "kind": "AppImage"}}}
        editorial = {identity: {"category": "note", "description": {"it": "Ordina gli appunti per data.",
                     "en": "Sort notes by date."}, "audience": {"it": "Chi scrive appunti.",
                     "en": "People who keep notes."}}}
        references = {"readme": "A desktop notebook.", "github_description": "Personal productivity"}

        def generate(controls, refs):
            catalog = []
            result = promote([row], catalog, {}, {}, {"entries": []}, controls, date(2026, 12, 13),
                             editorial=editorial, comparisons={REPO: refs})
            return catalog, result

        agent = [{"kind": "none", "source": f"{REPO}/blob/{TAG}/README.md", "verified_at": "2026-01-02"}]
        catalog, result = generate({identity: agent}, references)
        self.assertEqual(result["added"], 1)
        self.assertEqual(catalog[0]["agent"], agent)
        self.assertIn("controllo agente senza evidenza", generate({identity: []}, references)[1]["refused"])
        self.assertIn("testo bilingue da rivedere", generate({identity: agent}, {})[1]["refused"])
        self.assertIn("contenuti per adulti", generate(
            {identity: agent}, {**references, "github_description": "NSFW content"})[1]["refused"])


if __name__ == "__main__":
    unittest.main()
