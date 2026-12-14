"""Casi originali per il confine fra Installa e il feed Repo."""
from collections import Counter
from datetime import date
from pathlib import Path
import sys
import tempfile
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


def project(description, topics=(), name="esempio"):
    day = date.today()
    return {
        "name": name, "nameWithOwner": f"prova/{name}", "description": description,
        "licenseInfo": {"spdxId": "MIT"}, "pushedAt": day.isoformat(), "isArchived": False, "isFork": False,
        "stargazerCount": 1500, "repositoryTopics": {"nodes": [{"topic": {"name": topic}} for topic in topics]},
    }


class ClassificazioneTest(unittest.TestCase):
    def choose(self, node):
        return schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa()), None, {})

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


FRASI = Path(__file__).with_name("frasi_dannose.tsv")


def decisions(**by_repo):
    return {f"prova/{name}": (decision, "motivo di prova", "chi", "2026-12-14") for name, decision in by_repo.items()}


class StrumentiDannosiTest(unittest.TestCase):
    """Le parole segnalano; decide il file delle decisioni per repo (#679)."""

    def pick(self, node, table=None, pending=None):
        return schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa()), None, table or {}, pending)

    def test_every_phrase_of_the_table_is_flagged_and_never_published_undecided(self):
        rows = [line.split("\t") for line in FRASI.read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")]
        self.assertGreaterEqual(sum(row[1] == "si" for row in rows), 40)
        for phrase, flagged in rows:
            with self.subTest(phrase):
                node = project(phrase, ["mcp-server"])  # un topic neutro dà una categoria: l'esclusione non è della taxonomy
                pending = {}
                self.assertEqual(bool(schede_repo.controllo_github.harmful_reason(node)), flagged == "si")
                self.assertEqual(self.pick(node, pending=pending) is None, flagged == "si")
                self.assertEqual(bool(pending), flagged == "si")

    def test_github_topics_flag_a_project_whose_words_look_harmless(self):
        for topic in ("malware", "phishing", "wifi-hacking", "rat", "stealer", "keylogger", "ransomware", "botnet", "ddos",
                      "credential-stealer", "exploit"):
            with self.subTest(topic):
                node = project("A friendly utility for your computer", [topic])
                pending = {}
                self.assertIsNone(self.pick(node, pending=pending))
                self.assertIn("prova/esempio", pending)

    def test_a_flagged_card_without_a_decision_is_not_published(self):
        node = project("Phishing that avoids detection", ["mcp-server"])
        self.assertIsNone(self.pick(node))
        self.assertIsNotNone(self.pick(node, decisions(esempio="dentro")))

    def test_the_decision_file_beats_every_other_rule(self):
        node = project("Calendar and notes app", ["mcp-server"])
        self.assertIsNotNone(self.pick(node))
        self.assertIsNone(self.pick(node, decisions(esempio="fuori")))

    def test_a_security_testing_tool_stays_only_in_sic_with_the_warning(self):
        for description in ("Phishing awareness lab with a keylogger", "A calendar for teams"):
            node = project(description, ["mcp-server"])
            chosen = self.pick(node, decisions(esempio="sic"))
            with self.subTest(description):
                self.assertEqual(chosen[2], "sic")
                for text in (*chosen[3], *chosen[4]):
                    self.assertTrue("da usare solo su sistemi e reti tuoi o con autorizzazione" in text
                                    or "only on systems and networks you own or are authorized to test" in text)
                self.assertIn("da usare solo su sistemi e reti tuoi o con autorizzazione", chosen[3][0] + chosen[4][0])
                self.assertIn("only on systems and networks you own or are authorized to test", chosen[3][1] + chosen[4][1])

    def test_an_undecided_flag_blocks_the_importer(self):
        self.assertEqual(schede_repo.decisioni_repo.senza_decisione({}, FRASI.with_name("non-esiste.tsv")), [])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "da-decidere.tsv"
            schede_repo.decisioni_repo.scrivi_da_decidere({"prova/uno": ("parole", "d", ["t"]), "prova/due": ("topic", "d", [])}, path)
            self.assertEqual(sorted(schede_repo.decisioni_repo.senza_decisione({}, path)), ["prova/due", "prova/uno"])
            self.assertEqual(schede_repo.decisioni_repo.senza_decisione(decisions(uno="dentro", due="fuori"), path), [])
            with self.assertRaises(ValueError):
                schede_repo.catalogo_repo.build([], set(), {}, path)

    def test_a_second_round_keeps_open_cases_and_drops_only_decided_ones(self):
        scrivi = schede_repo.decisioni_repo.scrivi_da_decidere
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "da-decidere.tsv"
            scrivi({"prova/b": ("parole", "uno", ["t"]), "prova/A": ("topic", "due", [])}, path)
            scrivi({"prova/c": ("parole", "tre", [])}, path, decisions(b="dentro"))
            righe = [r.split("\t")[0] for r in path.read_text(encoding="utf-8").splitlines() if r and not r.startswith("#")]
            self.assertEqual(righe, ["prova/A", "prova/c"])
            scrivi({"prova/a": ("parole", "due di nuovo", [])}, path)
            righe = [r.split("\t")[0] for r in path.read_text(encoding="utf-8").splitlines() if r and not r.startswith("#")]
            self.assertEqual(righe, ["prova/a", "prova/c"])

    def test_the_feed_drops_a_fuori_card_and_rewrites_a_sic_card(self):
        card = {"repo": "https://github.com/prova/esempio", "category": "dati",
                "description": {"it": "Fa altro. Il codice è disponibile gratis. Nessuna release.",
                                "en": "Does other. The code is available free of charge. No release."},
                "audience": {"it": "Chi vuole.", "en": "People."}}
        self.assertIsNone(schede_repo.decisioni_repo.applica(card, decisions(esempio="fuori")))
        self.assertEqual(schede_repo.decisioni_repo.applica(card, decisions(esempio="dentro")), card)
        sic = schede_repo.decisioni_repo.applica(card, decisions(esempio="sic"))
        self.assertEqual(sic["category"], "sic")
        self.assertIn("autorizzazione", sic["description"]["it"] + sic["audience"]["it"])
        self.assertIn("authorized", sic["description"]["en"] + sic["audience"]["en"])
        self.assertTrue(sic["description"]["it"].endswith("Il codice è disponibile gratis. Nessuna release."))

    def test_an_avviso_card_keeps_its_category_and_gets_the_warning_once(self):
        card = {"repo": "https://github.com/prova/esempio", "category": "agenti",
                "description": {"it": "Fa altro.", "en": "Does other."}, "audience": {"it": "Chi vuole.", "en": "People."}}
        decide = decisions(esempio="avviso")
        first = schede_repo.decisioni_repo.applica(card, decide)
        self.assertEqual(first["category"], "agenti")
        for key in ("description", "audience"):
            self.assertIn("termini d'uso", first[key]["it"])
            self.assertIn("terms of use", first[key]["en"])
            self.assertTrue(first[key]["it"].startswith(card[key]["it"]))
        self.assertEqual(schede_repo.decisioni_repo.applica(first, decide), first)

    def test_the_feed_refuses_an_avviso_card_that_no_longer_fits_its_limits(self):
        long = "x" * 380
        line = {"audience": {"it": "a", "en": "a"}, "category": "agenti", "description": {"it": long, "en": long},
                "fonte": "f", "id_fonte": "prova/esempio", "language": "—", "licenza": "MIT", "nome": "esempio",
                "repo": "https://github.com/prova/esempio", "stelle": 1, "updated": "2026-12-01"}
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "c.jsonl"
            path.write_text(__import__("json").dumps(line) + "\n", encoding="utf-8")
            with self.assertRaises(ValueError):
                schede_repo.catalogo_repo.build([path], set(), decisions(esempio="avviso"), FRASI.with_name("non-esiste.tsv"))

    def test_the_decision_file_of_the_repository_is_well_formed_and_every_flag_is_decided(self):
        table = schede_repo.decisioni_repo.carica()
        self.assertEqual(schede_repo.decisioni_repo.senza_decisione(table), [])
        for repo in ("justcallmekoko/esp32marauder", "fr4nkfletcher/esp32-marauder-cheap-yellow-display", "skeletonman03/fzeasymarauderflash"):
            self.assertEqual(table.get(repo, ("",))[0], "sic", repo)

    def test_a_platform_name_alone_does_not_make_a_messaging_tool(self):
        taxonomy = list(schede_repo.taxa())
        node = project("Scrapes public posts and exports them as spreadsheets for twitter research")
        chosen = schede_repo.selected(node, date.today(), set(), taxonomy)
        self.assertNotEqual(chosen and chosen[2], "comm")
        self.assertEqual(schede_repo.selected(project("A Telegram bot for ticket support"),
                                              date.today(), set(), taxonomy)[2], "comm")
