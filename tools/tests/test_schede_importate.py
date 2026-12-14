"""Fixtures originali e sintetiche nel formato comune #575 e nel referto #576."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "schede_importate.py"


class SchedeImportate(unittest.TestCase):
    def giro(self, candidato, *, esiti=None, redazione=None, confronti=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "candidati.jsonl"
            source.write_text(json.dumps(candidato) + "\n", encoding="utf-8")
            command = [sys.executable, str(SCRIPT), str(source), "--out", str(root / "out")]
            for label, value in (("esiti", esiti), ("redazione", redazione), ("confronti", confronti)):
                if value is not None:
                    path = root / f"{label}.json"
                    path.write_text(json.dumps(value), encoding="utf-8")
                    command.extend([f"--{label}", str(path)])
            result = subprocess.run(command, capture_output=True, text=True)
            self.assertIn(result.returncode, (0, 1), result.stderr)
            return json.loads((root / "out/rapporto.json").read_text()), [
                json.loads(line) for line in (root / "out/schede.jsonl").read_text().splitlines()
            ]

    def test_un_cask_grezzo_da_fatti_attribuiti_e_nessuna_promessa_di_installazione(self):
        candidate = {
            "fonte": "homebrew", "id_fonte": "atlante-pdf", "nome": "Atlante PDF",
            "homepage": "https://atlante.example.org", "licenza": None,
            "testo_fonte": "PDF reader for offline use", "licenza_metadati": "BSD-2-Clause",
            "pacchetti": [{"sistema": "macos", "canale": "homebrew", "sha256": "a" * 64}],
        }
        report, (card,) = self.giro(candidate)
        self.assertEqual(card["category"], "ufficio")
        self.assertEqual(card["attribution"]["license"], candidate["licenza_metadati"])
        self.assertNotEqual(card["description"]["it"], card["description"]["en"])
        self.assertNotIn(candidate["testo_fonte"], card["description"]["en"])
        self.assertEqual(card["availability"]["status"], "pending")
        self.assertIsNone(card["licenza"])
        self.assertEqual(report["cards"], 1)

    def test_il_confronto_blocca_una_frase_copiata_anche_dentro_un_testo_piu_lungo(self):
        repo = "https://github.com/esempio/filigrana"
        candidate = {"fonte": "github-search", "id_fonte": "42", "repo": repo, "nome": "Filigrana"}
        editorial = {"category": "foto",
                     "description": {"it": "Riduce la dimensione delle immagini.", "en": "Shrink large images. Save disk space."},
                     "audience": {"it": "Chi spedisce foto.", "en": "People sending photos."}}
        for references in ({"readme": "# Filigrana\n\n## Start\n\nShrink **large** images!"},
                           {"github_description": "SHRINK LARGE IMAGES"}):
            with self.subTest(references=references):
                report, cards = self.giro(candidate, redazione={"github-search:42": editorial},
                                           confronti={repo: {"readme": None, "github_description": None, **references}})
                self.assertEqual(cards, [])
                self.assertEqual(report["skipped"][0]["reason"], "testo coincidente con una fonte")

    def test_esito_positivo_senza_tasto_prevale_sulla_lista_repo(self):
        repo = "https://github.com/esempio/cartella"
        candidate = {"fonte": "homebrew", "id_fonte": "cartella", "repo": repo,
                     "nome": "Cartella", "testo_fonte": "File manager", "licenza_metadati": "BSD-2-Clause"}
        identity = "homebrew:cartella"
        esiti = {"repo_ids": {identity: "nessun pacchetto"}, "results": {identity: {"systems": {
            "macos/arm64": {"passes": True}, "linux/x64": {"passes": False},
        }}}}
        _, (card,) = self.giro(candidate, esiti=esiti)
        self.assertEqual(card["availability"]["status"], "catalog")
        self.assertEqual(card["availability"]["checked_systems"], ["macos/arm64"])
        self.assertEqual(card["availability"]["install_systems"], [])
        esiti["results"][identity]["systems"]["macos/arm64"]["offered"] = True
        _, (card,) = self.giro(candidate, esiti=esiti)
        self.assertEqual(card["availability"]["install_systems"], ["macos/arm64"])

    def test_repo_richiede_una_classificazione_esplicita_e_un_link_al_repository(self):
        candidate = {"fonte": "github-search", "id_fonte": "32", "nome": "Tessere",
                     "repo": "https://github.com/esempio/tessere", "licenza": "MIT", "stelle": 1524}
        editorial = {"github-search:32": {"category": "sviluppo",
                     "description": {"it": "Compone tessere per schermate.", "en": "Assembles tiles for screens."},
                     "audience": {"it": "Chi scrive interfacce.", "en": "People building interfaces."}}}
        esiti = {"repo_ids": {"github-search:32": "nessun pacchetto verificato"}, "results": {}}
        refs = {candidate["repo"]: {"github_description": "Screen tiles", "readme": "A tile demo"}}
        _, (card,) = self.giro(candidate, esiti=esiti, redazione=editorial, confronti=refs)
        self.assertEqual(card["availability"]["status"], "repo")
        self.assertTrue(card["repo_blockers"])
        candidate["licenza"] = "freeware"
        price = {"price": "free", "price_source": "https://tessere.example.org"}
        editorial["github-search:32"].update(price)
        _, (eligible,) = self.giro(candidate, esiti=esiti, redazione=editorial, confronti=refs)
        self.assertFalse(eligible["repo_blockers"])
        _, (missing_stars,) = self.giro({**candidate, "stelle": None}, esiti=esiti,
                                       redazione=editorial, confronti=refs)
        self.assertTrue(missing_stars["repo_blockers"])
        editorial["github-search:32"].pop("price")
        candidate["licenza"] = "MIT"
        self.assertEqual(card["price"]["status"], "unknown")
        _, (unchecked,) = self.giro(candidate, redazione=editorial, confronti=refs)
        self.assertEqual(unchecked["availability"]["status"], "pending")

    def test_licenza_del_progetto_non_autorizza_il_riuso_dei_metadati(self):
        candidate = {"fonte": "github-search", "id_fonte": "51", "nome": "Curva",
                     "repo": "https://github.com/esempio/curva", "licenza": "MIT", "testo_fonte": "PDF reader",
                     "licenza_metadati": "MIT"}
        report, cards = self.giro(candidate)
        self.assertFalse(cards)
        self.assertIn("testo originale", report["skipped"][0]["reason"])

    def test_testo_originale_github_richiede_riferimenti_e_rifiuta_una_frase_breve(self):
        repo = "https://github.com/esempio/scheda"
        candidate = {"fonte": "github-search", "id_fonte": "9", "nome": "Scheda", "repo": repo}
        editorial = {"github-search:9": {"category": "ufficio",
                     "description": {"it": "Legge documenti sul computer.", "en": "View documents. Runs offline."},
                     "audience": {"it": "Chi consulta documenti.", "en": "People browsing documents."}}}
        report, cards = self.giro(candidate, redazione=editorial)
        self.assertFalse(cards)
        self.assertIn("riferimenti GitHub", report["skipped"][0]["reason"])
        refs = {repo: {"readme": "An application for computers. Runs offline.", "github_description": None}}
        report, cards = self.giro(candidate, redazione=editorial, confronti=refs)
        self.assertFalse(cards)
        self.assertEqual(report["skipped"][0]["reason"], "testo coincidente con una fonte")

    def test_licenza_proprietaria_del_pacchetto_prevale_sul_referto_e_sulla_licenza_storica(self):
        applicant = {"fonte": "homebrew", "id_fonte": "monta", "nome": "Monta",
                     "repo": "https://github.com/esempio/monta", "licenza": "GPL-3.0",
                     "ultima_release": {"tag": "2.0"}, "licenza_metadati": "BSD-2-Clause",
                     "testo_fonte": "Video editor"}
        identity = "homebrew:monta"
        redazione = {identity: {"release_license": {
            "tag": "2.0", "license": "LicenseRef-Proprietary", "source": "https://monta.example.org/terms",
        }}}
        esiti = {"repo_ids": {identity: "esito storico"}, "results": {identity: {
            "systems": {"macos/arm64": {"passes": True, "offered": True}}
        }}}
        _, (card,) = self.giro(applicant, esiti=esiti, redazione=redazione)
        self.assertEqual(card["licenza"], "LicenseRef-Proprietary")
        self.assertEqual(card["availability"]["status"], "excluded")
        self.assertFalse(card["availability"]["install_systems"])
        self.assertFalse(card["availability"]["checked_systems"])
        self.assertEqual(card["license_evidence"]["tag"], applicant["ultima_release"]["tag"])
        report, cards = self.giro({**applicant, "ultima_release": {"tag": "3.0"}}, esiti=esiti, redazione=redazione)
        self.assertFalse(cards)
        self.assertIn("versione del pacchetto", report["skipped"][0]["reason"])

    def test_twitch_chat_descrive_i_canali_in_entrambe_le_lingue(self):
        applicant = {"fonte": "homebrew", "id_fonte": "chat-da-diretta", "nome": "Chat da diretta",
                     "homepage": "https://chat.example.org", "licenza_metadati": "BSD-2-Clause",
                     "testo_fonte": "Twitch chat client"}
        _, (card,) = self.giro(applicant)
        self.assertIn("canali Twitch", card["description"]["it"])
        self.assertIn("Twitch channels", card["description"]["en"])
