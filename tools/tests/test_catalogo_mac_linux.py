"""Verifica il passaggio dalla coda Homebrew al dato incorporato del launcher."""

import sys
import unittest
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import catalogo_mac_linux as catalog
import controllo_automatico as auto


class Regeneration(unittest.TestCase):
    def test_candidate_requires_the_same_bytes_and_a_free_release_license(self):
        day = date(2026, 12, 13)
        repo = "https://github.com/x/own"
        url = repo + "/releases/download/v1.2.3/Own.dmg"
        sha = "a" * 64
        item = {"id": "cask-own-fixture", "asset": "Own.dmg", "url": url, "bytes": 200, "sha256": sha}
        reading = {**item, "reader": auto.MAC_CMS_READER, "rule": "fuori", "why": "",
                   "hash_verified": True, "structural_pass": True, "checks": {"scope": "user"}, "apps": 1,
                   "app": {"depth": 1, "archs": ["arm64"], "bundle_id": "org.example.own",
                           "bundle_name": "Own", "team": "OWNTEAM123", "version": "1.2.3", "signature": None}}
        report = [{**item, "group": "candidati"}]
        cask = {"token": "own", "name": ["Own"], "desc": "Video editor", "url": url, "sha256": sha, "version": "1.2.3"}
        release_url = repo + "/releases/tag/v1.2.3"
        release = {"draft": False, "prerelease": False, "tag_name": "v1.2.3", "license": "MIT",
                   "html_url": release_url, "published_at": "2026-12-12T00:00:00Z",
                   "assets": [{"browser_download_url": url, "name": "Own.dmg", "size": 200}]}

        control = {"kind": "none", "source": repo + "/blob/v1.2.3/README.md", "verified_at": day.isoformat()}

        def generate(license_evidence, agent=(control,), **changes):
            cards, entries = [], {}
            result = catalog.regenerate(
                report, {"0": {**reading, **changes}}, [cask, {**cask, "token": "own@beta"}], lambda _: release, cards, entries,
                {}, {}, {"entries": []}, day, lambda *_: license_evidence, {item["id"]: list(agent)},
            )
            return cards, entries["macos"]["arm64"], result

        license_evidence = {"tag": "v1.2.3", "license": "MIT", "source": repo + "/blob/v1.2.3/LICENSE"}
        cards, mac, report_rows = generate(license_evidence)
        self.assertEqual(cards[0]["id"], report_rows[0]["offered"])
        self.assertEqual(cards[0]["agent"], [control])
        self.assertEqual(cards[0]["distribution"][0]["id"], cask["token"])
        self.assertEqual(mac[cards[0]["id"]]["mac"]["team"], reading["app"]["team"])
        self.assertEqual(generate({})[0:2], ([], {}))
        self.assertEqual(generate(license_evidence, agent=())[0:2], ([], {}))
        self.assertEqual(generate(license_evidence, agent=({"kind": "none"},))[0:2], ([], {}))
        self.assertEqual(generate(license_evidence, bytes=201)[0:2], ([], {}))
