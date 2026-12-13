"""Verifica il legame tra prova, versione e pacchetto nelle schede promosse."""
import sys
import unittest
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from ai_catalogo import TETTO
from controllo_automatico import MSI_ALLUSERS_MACHINE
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

    def test_appstream_deve_riferirsi_allo_stesso_progetto_e_release(self):
        stream = {"source": "https://flathub.org/api/v2/appstream/example.app",
                  "urls": {"vcs_browser": REPO}, "is_free_license": True,
                  "project_license": "GPL-2.0+", "releases": [{"url": RELEASE}]}
        evidence = release_license(REPO, TAG, "GPL-2.0", {}, [stream])
        self.assertEqual(evidence["license"], "GPL-2.0-or-later")
        self.assertIsNone(release_license(REPO, "v2.0", "GPL-2.0", {}, [stream]))
        self.assertIsNone(release_license(REPO, TAG, "MIT", {}, [stream]))
        self.assertEqual(release_license(REPO, TAG, "NOASSERTION", {}, [stream]), evidence)
        stream["urls"]["vcs_browser"] += "-unrelated"
        self.assertIsNone(release_license(REPO, TAG, "GPL-2.0", {}, [stream]))

    def test_zip_non_promosso_se_hash_o_programma_non_corrispondono(self):
        row = {"passes": True, "tag": TAG, "asset": "App-x64.zip", "suffix": ".zip",
               "url": f"{REPO}/releases/download/{TAG}/App-x64.zip", "sha256": "a" * 64, "bytes": 104}
        scan = {**row, "kind": "PortableZip", "programs": ["App.exe", "Helper.exe"]}
        self.assertIsNotNone(package_entry("app", "windows/x64", REPO, row, scan, date.today()))
        for variant in ({"programs": ["Helper.exe", "Other.exe"]}, {"sha256": "b" * 64}):
            self.assertIsNone(package_entry("app", "windows/x64", REPO, row, {**scan, **variant}, date.today()))

    def test_msi_per_macchina_richiede_la_lettura_delle_proprieta(self):
        row = {"passes": True, "tag": TAG, "asset": "App-x64.msi", "suffix": ".msi",
               "url": f"{REPO}/releases/download/{TAG}/App-x64.msi", "sha256": "a" * 64, "bytes": 104}
        scan = {**row, "kind": "Msi", "per_user": False}
        self.assertIsNone(package_entry("app", "windows/x64", REPO, row, scan, date.today()))
        entry = package_entry("app", "windows/x64", REPO, row,
                              {**scan, "why": MSI_ALLUSERS_MACHINE}, date.today())
        self.assertIsNotNone(entry)
        self.assertEqual(entry["scope"], "machine")

    def test_archivio_linux_richiede_una_app_ammessa_e_la_lettura(self):
        row = {"passes": True, "tag": TAG, "asset": "App-x64.tar.gz", "suffix": ".tar.gz",
               "url": f"{REPO}/releases/download/{TAG}/App-x64.tar.gz", "sha256": "a" * 64, "bytes": 104}
        scan = {**row, "kind": "TarGzFolder", "archive": {"program": "app", "flat": False}}
        entry = package_entry("open-brush", "linux/x64", REPO, row, scan, date.today())
        self.assertIsNotNone(entry)
        self.assertEqual(entry["archive"], scan["archive"])
        self.assertIsNone(package_entry("server", "linux/x64", REPO, row, scan, date.today()))
        self.assertIsNone(package_entry("open-brush", "linux/x64", REPO, row,
                                        {**scan, "sha256": "b" * 64}, date.today()))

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
