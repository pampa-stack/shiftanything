"""Original synthetic candidate rows used to test the #575-to-Repo projection."""

import json
import sys
from pathlib import Path
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from catalogo_repo import build


def candidate(repo, stars):
    return {
        "fonte": "fixture",
        "id_fonte": repo.rsplit("/", 1)[-1],
        "repo": repo,
        "homepage": None,
        "nome": "Banco di prova",
        "licenza": "MIT",
        "stelle": stars,
        "ultima_release": None,
        "pacchetti": [],
        "testo_fonte": "",
        "licenza_metadati": None,
        "category": "utility",
        "language": "Rust",
        "updated": None,
        "description": {"it": "Genera numeri.", "en": "Generates numbers."},
        "audience": {"it": "Chi fa prove.", "en": "Testers."},
    }


class CatalogoRepoTest(unittest.TestCase):
    def write(self, folder, *rows):
        path = Path(folder) / "reviewed.jsonl"
        path.write_text("".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8")
        return path

    def test_published_catalog_excludes_installed_and_merges_duplicate_repositories(self):
        tiny = candidate("https://github.com/prova/tiny", 1000)
        large = candidate("https://github.com/prova/large", 2000)
        installed = candidate("https://github.com/prova/installed", 3000)
        with tempfile.TemporaryDirectory() as folder:
            source = self.write(folder, tiny, large, large, installed)
            actual = json.loads(build([source], {installed["repo"]}))["entries"]
        self.assertEqual([entry["repo"] for entry in actual], [large["repo"], tiny["repo"]])
        self.assertEqual(actual[0]["description"], large["description"])
        self.assertNotIn("pacchetti", actual[0])

    def test_direct_use_precedes_specialist_development(self):
        office = {**candidate("https://github.com/prova/office", 1000), "category": "ufficio"}
        development = {**candidate("https://github.com/prova/dev", 3000), "category": "sviluppo"}
        with tempfile.TemporaryDirectory() as folder:
            source = self.write(folder, development, office)
            entries = json.loads(build([source], set()))["entries"]
        self.assertEqual([entry["repo"] for entry in entries], [office["repo"], development["repo"]])

    def test_conflicting_input_is_rejected(self):
        row = candidate("https://github.com/prova/conflict", 1000)
        with tempfile.TemporaryDirectory() as folder:
            source = self.write(folder, row, {**row, "stelle": 2000})
            with self.assertRaisesRegex(ValueError, "conflicting entries"):
                build([source], set())
