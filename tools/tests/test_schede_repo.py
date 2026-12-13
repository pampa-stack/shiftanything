"""Casi originali per il confine fra Installa e il feed Repo."""
from collections import Counter
from datetime import date
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import schede_repo


class SchedeRepoTest(unittest.TestCase):
    def test_le_regole_dei_lotti_ecosystems_si_aggiungono_a_quelle_generali(self):
        day = date.today()
        taxonomy = list(schede_repo.taxa())
        def node(description):
            return {"name": "x", "nameWithOwner": "example/x", "description": description,
                    "licenseInfo": {"spdxId": "MIT"}, "pushedAt": day.isoformat(), "isArchived": False,
                    "isFork": False, "stargazerCount": 1500, "repositoryTopics": {"nodes": []}}
        self.assertEqual(schede_repo.selected(node("A macOS menu bar app"), day, set(), taxonomy)[2], "sistema")
        self.assertEqual(schede_repo.selected(node("A unit test framework"), day, set(), taxonomy)[2], "sviluppo")
        self.assertIsNone(schede_repo.selected(node("Nothing recognisable"), day, set(), taxonomy))

    def test_mobile_release_can_enter_but_desktop_package_blocks_the_card(self):
        day = date.today()
        taxonomy = list(schede_repo.taxa())
        batch, releases = [], {}
        for name, suffix in (("app-mobile", ".apk"), ("app-desktop", "-linux-x64.deb")):
            repo = f"example/{name}"
            node = {
                "name": name, "nameWithOwner": repo, "description": "A data visualization tool",
                "licenseInfo": {"spdxId": "MIT"}, "pushedAt": day.isoformat(),
                "isArchived": False, "isFork": False, "stargazerCount": 1500,
                "repositoryTopics": {"nodes": []},
            }
            batch.append((node, schede_repo.selected(node, day, set(), taxonomy)))
            filename = name + suffix
            releases[repo] = {
                "tag_name": "v1.0", "draft": False, "prerelease": False,
                "published_at": day.isoformat() + "T00:00:00Z",
                "html_url": f"https://github.com/{repo}/releases/tag/v1.0",
                "assets": [{
                    "name": filename, "digest": "sha256:" + "a" * 64, "size": 20,
                    "browser_download_url": f"https://github.com/{repo}/releases/download/v1.0/{filename}",
                }],
            }
        cards, evidence = [], []
        cache = Mock()
        cache.batch.return_value = releases, {}
        with patch.object(schede_repo, "readmes", side_effect=lambda _, __, repos: ((key, {}) for key in repos)):
            schede_repo.assess(batch, Mock(), cache, Path("."), day, cards, evidence, Counter())
        self.assertEqual([card["nome"] for card in cards], ["app-mobile"])
        self.assertEqual(set(evidence[0]["systems"]), set(schede_repo.standard.SYSTEMS))

    def test_rejects_source_sentences_in_an_otherwise_valid_card(self):
        day = date.today()
        node = {"description": "A data visualization tool"}
        chosen = ("https://github.com/example/example", "MIT", "dati",
                  ("Rappresenta dati con grafici.", "Helps present data visually in charts."),
                  ("Chi lavora con i dati.", "People working with data."))
        readme = {"README.md": {"text": "Helps present data visually in charts."}}
        with self.assertRaisesRegex(ValueError, "testo coincidente"):
            schede_repo.make_card(node, chosen, {"missing": True}, day, readme)
