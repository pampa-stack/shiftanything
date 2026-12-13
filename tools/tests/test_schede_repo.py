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


def project(description, topics=(), name="esempio"):
    day = date.today()
    return {
        "name": name, "nameWithOwner": f"prova/{name}", "description": description,
        "licenseInfo": {"spdxId": "MIT"}, "pushedAt": day.isoformat(), "isArchived": False, "isFork": False,
        "stargazerCount": 1500, "repositoryTopics": {"nodes": [{"topic": {"name": topic}} for topic in topics]},
    }


class ClassificazioneTest(unittest.TestCase):
    def choose(self, node):
        return schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa()))

    def test_uncensored_language_models_are_not_filtered_out(self):
        chosen = self.choose(project("Fully automatic censorship removal for language models", ["uncensored"]))
        self.assertEqual(chosen[2], "agenti")

    def test_explicit_adult_projects_stay_out_even_when_a_rule_matches(self):
        self.assertIsNone(self.choose(project("A hentai image generator built on stable diffusion")))
        self.assertIsNone(self.choose(project("Local chat client", ["nsfw"])))

    def test_a_specific_rule_beats_a_generic_word_that_comes_first(self):
        chosen = self.choose(project("Fast and lightweight tools for PostgreSQL"))
        self.assertEqual(chosen[2], "dati")

    def test_topics_classify_a_project_whose_description_matches_nothing(self):
        self.assertIsNone(self.choose(project("Our team's notes")))
        self.assertEqual(self.choose(project("Our team's notes", ["mcp-server"]))[2], "agenti")
