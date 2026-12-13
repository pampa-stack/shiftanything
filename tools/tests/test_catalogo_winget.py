"""Verifica il canale Windows con manifest e release sintetici."""
from datetime import date
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_winget as winget


class CatalogoWingetTests(unittest.TestCase):
    card = {"id": "test-editor", "name": "Test Editor", "repo": "https://github.com/prova/editor"}
    day = date(2026, 12, 13)
    asset = "Editor-1.2.0-win-x64.exe"
    url = f"{card['repo']}/releases/download/v1.2.0/{asset}"
    digest = "a" * 64
    manifest = f"""
PackageIdentifier: Prova.Editor
PackageVersion: 1.2.0
ManifestType: singleton
InstallerType: inno
Scope: user
Installers:
- Architecture: x64
  InstallerUrl: {url}
  InstallerSha256: {digest}
"""

    def setUp(self):
        self.row, = winget.channels.winget_rows(self.manifest, "Prova.Editor", "1.2.0")
        self.release = {"tag_name": "v1.2.0", "published_at": "2026-12-01T00:00:00Z",
                        "draft": False, "prerelease": False, "assets": [
                            {"name": self.asset, "size": 20, "browser_download_url": self.url,
                             "digest": f"sha256:{self.digest}"}
                        ]}

    def check(self, row, release=None, digest=None):
        def read_msi(*args):
            self.fail("un setup Inno non va letto come MSI")
        return winget.package(self.card, row, self.release if release is None else release, self.day,
                              lambda url, card: (url, 20, None), read_msi, lambda *args: digest)

    def test_solo_asset_esatto_e_hash_del_manifest(self):
        reason, entry = self.check(self.row)
        self.assertFalse(reason)
        self.assertEqual((entry["url"], entry["sha256"], entry["scope"]), (self.url, self.digest, "user"))
        self.assertIsNone(self.check(dict(self.row, url=self.url + "?other=1"))[1])
        self.assertIsNone(self.check(dict(self.row, sha256="b" * 64))[1])
        self.assertIsNone(self.check(dict(self.row, version="1.1.0"))[1])
        self.assertIsNone(self.check(self.row, dict(self.release, excluded="contenuti per adulti"))[1])

    def test_senza_digest_api_conta_hash_dei_byte(self):
        self.release["assets"][0].pop("digest")
        self.assertIsNotNone(self.check(self.row, digest=self.digest)[1])
        self.assertIsNone(self.check(self.row, digest="b" * 64)[1])

    def test_architettura_scope_elevazione_e_identita(self):
        for changed in ({"arch": "x86"}, {"scope": "machine"}, {"scope": None},
                        {"elevation": "elevatesSelf"}, {"url": self.url.replace("/prova/", "/fork/")}):
            with self.subTest(changed=changed):
                self.assertTrue(winget.manifest_refusal(self.card, dict(self.row, **changed)))

    def test_singleton_e_chiavi_duplicate(self):
        matches = [("Prova.Editor", "Test Editor", "1.2.0", "manifests/p/Prova/Editor/1.2.0")]
        for raw, expected in ((self.manifest, self.row), (self.manifest + "\nScope: machine\n", None)):
            [(url, row)] = winget.channels.winget_manifests(matches, lambda url: None if url.endswith(".installer.yaml") else raw)
            self.assertTrue(url.endswith("Prova.Editor.yaml"))
            self.assertEqual(row, expected)


    def test_indice_non_puo_uscire_dalla_directory_dei_manifest(self):
        matches = [("Prova.Editor", "Test Editor", "1.2.0", "manifests/../../altra-fonte")]
        reader = Mock()
        self.assertEqual(list(winget.channels.winget_manifests(matches, reader)), [])
        reader.assert_not_called()

    def test_promozione_ricalcola_il_campione_sull_id_finale(self):
        _, entry = self.check(self.row)
        identity = "winget:Prova.Editor"
        sources = {identity: {"nome": "Editor", "repo": self.card["repo"],
                              "testo_fonte": "Clipboard manager for Windows", "licenza_metadati": "MIT"}}
        release_url = self.card["repo"] + "/releases/tag/v1.2.0"
        results = {identity: {"entry": entry, "license": "MIT", "stars": 0,
                              "published_at": "2026-12-01T00:00:00Z", "release": release_url}}
        controls = {identity: [{"kind": "none", "verified_at": str(self.day),
                                 "source": self.card["repo"] + "#readme"}]}
        cards = []
        entry["sample"] = not winget.auto.in_sample("editor")
        with patch.object(winget, "validate_agent", return_value=[]):
            added, refused = winget.candidate_cards(
                results, sources, cards, [], controls, self.day,
                lambda repo, tag, license: {"license": license, "source": repo + "/blob/v1.2.0/LICENSE"},
            )
        self.assertFalse(refused)
        self.assertEqual(len(cards), 1)
        app_id = cards[0]["id"]
        winget.auto.validate({"windows": {"x64": added}}, {app_id}, {})
        self.assertEqual(added[app_id]["sha256"], self.digest)


if __name__ == "__main__":
    unittest.main()
