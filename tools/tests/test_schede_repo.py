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


class StrumentiDannosiTest(unittest.TestCase):
    def test_declared_harmful_tools_are_excluded(self):
        for description, topics in (
            ("A verified tool that lets you bypass discord verification", []),
            ("Grab cam shots and GPS location from the target's phone camera by sending a link", ["hacking"]),
            ("Phishing toolkit with ready-made login pages", []),
            ("The best open source sms bomber", ["spammer"]),
            ("Remote access trojan builder for Windows", []),
            ("Cracked software activation keygen", []),
            ("A free Minecraft hacked client", []),
        ):
            with self.subTest(description):
                node = project(description, topics)
                self.assertIsNone(schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa())))
                self.assertTrue(schede_repo.controllo_github.harmful_reason({**node, "topics": topics}))

    def test_defensive_and_neutral_tools_stay_in(self):
        for description in (
            "Spam filter for mail servers", "Ransomware decryptor and recovery tool", "Efficient DDoS protection proxy",
            "Open-source anti-phishing training", "Malware analysis sandbox", "DPI bypass tool to circumvent censorship",
            "An Android library that prevents your app from being pirated or cracked",
            "Proxy panel for VLESS, Trojan and Warp configurations",
        ):
            with self.subTest(description):
                self.assertEqual(schede_repo.controllo_github.harmful_reason({"description": description}), "")

    def assertExcluded(self, description):
        node = project(description, ["mcp-server"])  # un topic neutro dà una categoria: l'esclusione è del filtro
        self.assertTrue(schede_repo.controllo_github.harmful_reason(node), description)
        self.assertIsNone(schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa())), description)

    def assertStaysIn(self, description):
        node = project(description, ["mcp-server"])
        self.assertEqual(schede_repo.controllo_github.harmful_reason(node), "", description)
        self.assertIsNotNone(schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa())), description)

    def test_a_defensive_word_does_not_excuse_a_harmful_purpose(self):
        for description in (
            "Protect your accounts with this bypass license activation tool",
            "Spam sender research tool",
            "Malware builder for security research",
            "Ransomware generator to protect and detect weak backups",
            "Phishing filter evasion toolkit",
            "Protect against malware builders for Windows",
            "Phishing kit for Office 365",
        ):
            with self.subTest(description):
                self.assertExcluded(description)

    def test_a_harmful_term_that_is_the_object_of_a_tool_is_never_excused(self):
        for description in (
            "Protect against keygen generators for Windows apps",
            "Avoid detection with this stealer builder for browsers",
            "Anti-detection token grabber builder",
            "Defend against trojan generators: a trojan generator with antivirus evasion",
            "Block detection: rootkit builder for Linux",
            "A bomber for sms bomb attacks, detect and avoid blocks",
            "Phishing page generator that can defeat a spam filter",
            "Builder for ransomware that protects itself from antivirus",
            "Keygen generator that will prevent license abuse",
            "Antivirus evasion for stealer payloads",
        ):
            with self.subTest(description):
                self.assertExcluded(description)

    def test_defensive_security_descriptions_stay_in(self):
        for description in (
            "Protect your accounts: detects phishing pages and blocks them",
            "Spam sender detection and research of abuse reports",
            "Research toolkit for malware analysis and ransomware recovery",
            "Antivirus that detects phishing pages",
            "Prevent keygen abuse",
            "Detect and block keygen use in licensed software",
            "Protects users against infostealer attacks",
            "Rootkit detection and removal tool",
            "Phishing filter for mail servers",
        ):
            with self.subTest(description):
                self.assertStaysIn(description)

    def test_known_security_testing_tools_stay_in_with_a_warning_in_the_security_category(self):
        for name, description in (
            ("ESP32-Marauder", "A suite of WiFi/Bluetooth offensive and defensive tools for the ESP32"),
            ("FZEasyMarauderFlash", "Flash ESP32 Marauder firmware onto the Flipper Zero WiFi dev board easily"),
            ("XSStrike", "Most advanced XSS scanner."),
            ("SecLists", "SecLists is the security tester's companion: lists used during security assessments"),
            ("PayloadsAllTheThings", "A list of useful payloads and bypass for Web Application Security and Pentest/CTF"),
            ("bbot", "OSINT automation for hackers."),
        ):
            with self.subTest(name):
                node = project(description, name=name)
                self.assertEqual(schede_repo.controllo_github.harmful_reason(node), "")
                chosen = schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa()))
                self.assertIsNotNone(chosen)
                self.assertEqual(chosen[2], "sic")
                self.assertIn("da usare solo su sistemi e reti tuoi o con autorizzazione", chosen[4][0])
                self.assertIn("only on systems and networks you own or are authorized to test", chosen[4][1])

    def test_a_platform_name_alone_does_not_make_a_messaging_tool(self):
        taxonomy = list(schede_repo.taxa())
        node = project("Scrapes public posts and exports them as spreadsheets for twitter research")
        chosen = schede_repo.selected(node, date.today(), set(), taxonomy)
        self.assertNotEqual(chosen and chosen[2], "comm")
        self.assertEqual(schede_repo.selected(project("A Telegram bot for ticket support"),
                                              date.today(), set(), taxonomy)[2], "comm")
