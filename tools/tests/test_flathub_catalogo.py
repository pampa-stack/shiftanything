"""AppStream attestation and Flatpak offers for the bundled catalog."""
from datetime import date
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import flathub_catalogo as tool

APP = "io.example.Project"
REPO = "https://github.com/example/project"
REF = "1" * 64
DAY = date(2026, 12, 13)
DETAIL = {
    "id": APP, "type": "desktop-application", "name": "Example Project", "summary": "Example drawing application",
    "categories": ["Graphics"], "project_license": "MIT", "is_free_license": True,
    "urls": {"vcs_browser": REPO}, "launchable": {"type": "desktop-id"},
    "releases": [{"version": "2.0.0", "type": "stable", "timestamp": 1797120000}],
}
CARD = {"id": "example", "name": "Example Project", "repo": REPO, "license": "MIT", "delivery": "desktop"}


class Catalog(unittest.TestCase):
    def measure(self, cards=None, detail=None, metadata=None, repo_public=True, arches=("x86_64",), limit_new=300, reserved_cards=()):
        cards = [dict(CARD)] if cards is None else cards
        entries, allow = {}, {}

        def read(url):
            if url.endswith("/stable"):
                return REF.encode()
            if "/summary/" in url:
                return json.dumps({"branch": "stable", "arches": arches, "download_size": 2048}).encode()
            return json.dumps(DETAIL if detail is None else detail).encode()

        report = tool.scan([APP], cards, entries, {}, allow, read, lambda _: repo_public, DAY,
                           lambda *_: metadata or {}, limit_new=limit_new, reserved_cards=reserved_cards)
        return report, cards, entries, allow

    def test_links_the_existing_identity_without_requiring_stars(self):
        report, cards, auto, allow = self.measure()
        self.assertTrue(report["accepted"][0]["existing"])
        self.assertEqual(cards[0]["distribution"][0]["id"], APP)
        self.assertEqual(allow["catalogo"]["example"], {"flatpak": APP, "repo": REPO})
        self.assertEqual(auto["linux"]["x64"]["example"]["sha256"], REF)

    def test_only_a_public_repo_and_matching_cc0_metainfo_create_a_card(self):
        unrelated = {"id": "other", "name": "Something else", "repo": "https://github.com/example/other"}
        meta = {"license": "CC0-1.0", "commit": REF, "summary": DETAIL["summary"], "it": "Applicazione di disegno"}
        for proof, public in (({}, True), ({**meta, "commit": "2" * 64}, True), (meta, False)):
            with self.subTest(proof=proof, public=public):
                self.assertFalse(self.measure([unrelated], metadata=proof, repo_public=public)[0]["accepted"])
        report, cards, auto, _ = self.measure([unrelated], metadata=meta)
        self.assertFalse(report["accepted"][0]["existing"])
        card = cards[1]
        self.assertEqual(card["description"], {"it": meta["it"], "en": DETAIL["summary"]})
        self.assertEqual(card["attribution"]["license"], "CC0-1.0")
        self.assertIn(card["id"], auto["linux"]["x64"])
        deferred, _, entries, _ = self.measure([unrelated], metadata=meta, limit_new=0)
        self.assertFalse(deferred["accepted"])
        self.assertEqual(deferred["deferred"][0]["card"], card["id"])
        self.assertFalse(entries["linux"]["x64"])
        reserved, _, _, _ = self.measure([unrelated], metadata=meta, reserved_cards=[CARD])
        self.assertEqual(reserved["deferred"][0]["reason"], "scheda riservata in un altro lotto")

    def test_skips_runtimes_adult_content_and_an_unavailable_x64_ref(self):
        for detail, arches in (({**DETAIL, "type": "runtime"}, ("x86_64",)),
                              ({**DETAIL, "summary": "NSFW content"}, ("x86_64",)),
                              ({**DETAIL, "is_free_license": False}, ("x86_64",)),
                              (DETAIL, ("aarch64",))):
            with self.subTest(detail=detail, arches=arches):
                self.assertFalse(self.measure(detail=detail, arches=arches)[0]["accepted"])

    def test_version_floor_preserves_newer_release_and_accepts_trailing_zero(self):
        self.assertFalse(self.measure([{**CARD, "release": {"version": "2.0.1"}}])[0]["accepted"])
        self.assertTrue(self.measure([{**CARD, "release": {"version": "2.0.0.0"}}])[0]["accepted"])


if __name__ == "__main__":
    unittest.main()
