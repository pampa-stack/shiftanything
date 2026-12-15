"""The agent-control label: no app without a control check, the 5-star rule, the licence on every community MCP, and the Tauri pages."""

import json
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import dettagli_a_parte
import etichette_agente as labels
import etichette_tauri as tauri

CATALOG = json.loads(tauri.CATALOG.read_text(encoding="utf-8"))
API = {"kind": "api", "official": True, "source": "https://example.org/api", "verified_at": "2026-11-28", "auth": "key"}
CLI = {"kind": "cli", "official": True, "source": "https://example.org/cli", "verified_at": "2026-11-28", "auth": "none"}
OFFICIAL = {"kind": "mcp", "official": True, "source": "https://example.org/official", "verified_at": "2026-11-28", "auth": "oauth"}
NONE = {"kind": "none", "source": "https://example.org/docs", "verified_at": "2026-11-28"}


def community(stars, license="MIT", source="https://example.org/community"):
    entry = {"kind": "mcp", "official": False, "source": source, "verified_at": "2026-11-28", "auth": "none", "repo": "https://github.com/a/b", "stars": stars}
    return {**entry, "license": license} if license is not None else entry


def kind_of(entries):
    label = labels.agent_label(entries)
    return label["kind"] if label else None


class CatalogTests(unittest.TestCase):
    def test_no_app_is_left_without_a_control_check(self):
        self.assertEqual([app["id"] for app in CATALOG if not app["agent"]], [])
        self.assertGreaterEqual(len(CATALOG), 591)

    def test_every_community_mcp_with_a_label_shows_its_licence_in_both_languages(self):
        shown = 0
        for app in CATALOG:
            label = labels.agent_label(app["agent"])
            if label and label["kind"] == "community_mcp":
                shown += 1
                for language in ("it", "en"):
                    for text in (label["text"][language], label["card_text"][language]):
                        self.assertRegex(text, r"★ \d+ · \S+", app["id"])
                        self.assertTrue(text.endswith(label["license"] or labels.TEXT["license_missing"][language]), (app["id"], text))
        self.assertGreater(shown, 0)

    def test_a_community_mcp_below_five_stars_is_kept_and_gives_no_label(self):
        hidden = [(app["id"], entry) for app in CATALOG for entry in app["agent"] if entry["kind"] == "mcp" and not entry["official"] and (entry.get("stars") or 0) < 5]
        self.assertGreater(len(hidden), 0)
        for app_id, entry in hidden:
            self.assertIsNone(labels.entry_label(entry), app_id)


class RuleTests(unittest.TestCase):
    def test_official_mcp_then_community_mcp_then_cli_then_api(self):
        self.assertEqual(kind_of([API, CLI, OFFICIAL]), "mcp")
        self.assertEqual(kind_of([API, CLI, community(50)]), "community_mcp")
        self.assertEqual(kind_of([community(50), OFFICIAL]), "mcp")
        self.assertEqual(kind_of([API, CLI]), "cli")
        self.assertEqual(kind_of([API]), "api")
        self.assertEqual(kind_of([NONE]), "none")
        self.assertIsNone(labels.agent_label([]))

    def test_five_stars_is_the_line(self):
        self.assertIsNone(kind_of([community(4)]))
        self.assertIsNone(kind_of([community(0)]))
        self.assertEqual(kind_of([community(5)]), "community_mcp")
        self.assertEqual(kind_of([community(4), CLI]), "cli", "a hidden MCP leaves the next label")
        self.assertEqual(kind_of([OFFICIAL]), "mcp", "an official MCP needs no stars")
        migrated = {**OFFICIAL, "official": False, "auth": "unknown", "migrated": True}
        self.assertIsNone(kind_of([migrated]), "an old entry that is not official has no star count")

    def test_the_best_community_mcp_wins(self):
        first, second = community(9, "MIT", "https://example.org/a"), community(40, "GPL-3.0", "https://example.org/b")
        label = labels.agent_label([first, second])
        self.assertEqual((label["stars"], label["license"], label["source"]), (40, "GPL-3.0", "https://example.org/b"))

    def test_with_equal_stars_the_first_community_mcp_listed_wins(self):
        first, second = community(5, "MIT", "https://example.org/a"), community(5, "GPL-3.0", "https://example.org/b")
        self.assertEqual(labels.agent_label([first, second])["license"], "MIT")
        self.assertEqual(labels.agent_label([second, first])["license"], "GPL-3.0")

    def test_the_licence_is_shown_and_a_missing_one_is_said(self):
        for license in ("GPL-2.0", "GPL-3.0", "AGPL-3.0", "MIT"):
            text = labels.agent_label([community(120, license)])["text"]
            self.assertEqual(text, {"it": f"MCP della community · ★ 120 · {license}", "en": f"Community MCP · ★ 120 · {license}"})
        for license in (None, "", "NOASSERTION"):
            text = labels.agent_label([community(120, license)])["text"]
            self.assertTrue(text["it"].endswith("licenza non indicata"), text)
            self.assertTrue(text["en"].endswith("License not stated"), text)


class TauriPageTests(unittest.TestCase):
    # Le pagine portano i template nei lotti (#704): si leggono rimesse insieme, come fanno gli strumenti.
    PAGES = {language: dettagli_a_parte.leggi(tauri.FRONTEND / f"{language}.html") for language in ("it", "en")}
    SHOWN = r'data-agent-label="([^"]+)"(?: title="([^"]*)")?[^>]*>([^<]*)<'

    def expected(self, app, language, *, full):
        """(kind, tooltip, text) as the page should show it, or None for no badge."""
        label = labels.agent_label(app["agent"])
        if label is None:
            return None
        if label["kind"] == "community_mcp" and not full:
            return ("community_mcp", label["text"][language], label["card_text"][language])
        return (label["kind"], "", label["text"][language])

    def shown(self, html):
        found = re.findall(self.SHOWN, html)
        self.assertLessEqual(len(found), 1, html)
        return found[0] if found else None

    def test_the_pages_match_the_catalog(self):
        agents = {app["id"]: app["agent"] for app in CATALOG}
        for language, page in self.PAGES.items():
            self.assertEqual(tauri.apply(page, agents, language), page, f"{language}.html is out of date: run tools/etichette_tauri.py")

    def test_every_card_row_and_detail_page_has_the_label_the_rule_gives(self):
        for language, page in self.PAGES.items():
            cards = {tauri.card_app_id(page, m.start()): self.shown(m["body"]) for m in tauri.CARD.finditer(page)}
            rows = {m["id"]: self.shown(m["badge"] or "") for m in tauri.ROW.finditer(page)}
            details = {m["id"]: self.shown(m["badge"] or "") for m in tauri.DETAIL.finditer(page)}
            ids = {app["id"] for app in CATALOG}
            # The entries of the AI section (#115) have no agent-control badge: their badge is the type of entry, drawn by Doop.
            ai = {voce["id"] for voce in json.loads((tauri.ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))["entries"]}
            self.assertEqual(set(cards) - ai, ids)
            self.assertEqual(set(rows) - ai, ids)
            self.assertEqual(set(details) - ai, ids)
            for app in CATALOG:
                where = f"{language}/{app['id']}"
                self.assertEqual(cards[app["id"]], self.expected(app, language, full=False), where)
                self.assertEqual(rows[app["id"]], self.expected(app, language, full=False), where)
                # No label, so no "Agent control" section either.
                self.assertEqual(details[app["id"]], self.expected(app, language, full=True), where)

    def test_no_page_still_says_control_unverified(self):
        for page in self.PAGES.values():
            self.assertEqual(page.count("Controllo da verificare") + page.count("Control unverified"), 0)

    def test_a_community_badge_never_says_plain_mcp_and_shows_its_licence(self):
        for language, page in self.PAGES.items():
            plain = labels.TEXT["mcp"][language]
            found = re.findall(r'data-agent-label="community_mcp"[^>]*>([^<]*)<', page)
            self.assertGreater(len(found), 0)
            for text in found:
                self.assertNotIn(plain, text)
                self.assertRegex(text, r"★ \d+ · \S+")

    def test_a_row_badge_wraps_inside_its_column(self):
        # The list view has a column of about 110 px for the badge; `.bdg` does not wrap by default, so a long badge ran
        # over the licence column (seen in the app at 1440 px, IT and EN). The stylesheets the pages load must let it wrap.
        css = "".join((tauri.FRONTEND / name).read_text(encoding="utf-8") for name in re.findall(r'<link rel="stylesheet" href="([^"]+)">', self.PAGES["it"]))
        rules = [body.replace(" ", "") for selector, body in re.findall(r"([^{}]+)\{([^}]*)\}", css) if "catalog-row" in selector and ".bdg" in selector]
        self.assertTrue(any("white-space:normal" in body and "max-width:100%" in body for body in rules), rules)


if __name__ == "__main__":
    unittest.main()
