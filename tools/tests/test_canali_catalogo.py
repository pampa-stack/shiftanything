"""Dati sintetici scritti per questi test, con la licenza del repository."""

import json
from datetime import date
from io import BytesIO
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import canali_catalogo as tool
import canali_terzi as third


class CanaliCatalogoTests(unittest.TestCase):
    def setUp(self):
        self.today = date(2026, 12, 12)
        self.card = {"id": "cerulean", "name": "Cerulean", "repo": "https://github.com/upstream/Cerulean",
                     "website": "https://cerulean.org", "stars": {"count": 2500}}
        self.release = {"tag_name": "v1.2.0", "published_at": "2026-11-01T00:00:00Z", "assets": [], "draft": False, "prerelease": False}

    def test_stesso_nome_winget_non_basta_per_un_file_sul_sito(self):
        index = [("Project.Cerulean", "Cerulean", "1.2.0", "manifests/p/Project/Cerulean/1.2.0")]
        installer = b"""
PackageIdentifier: Project.Cerulean
PackageVersion: 1.2.0
ManifestType: installer
InstallerType: inno
Scope: user
Installers:
- Architecture: x64
  InstallerUrl: https://cerulean.org/Cerulean-1.2.0-win-x64.exe
  InstallerSha256: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
- Architecture: arm64
  InstallerUrl: https://cerulean.org/Cerulean-1.2.0-win-arm64.exe
  InstallerSha256: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
"""
        def discover(package_url):
            locale = f"PackageIdentifier: Project.Cerulean\nPackageVersion: 1.2.0\nPackageUrl: {package_url}\n".encode()
            return list(tool.winget_matches([self.card], index, lambda url: installer if url.endswith(".installer.yaml") else locale))

        self.assertFalse(discover("https://github.com/upstream/Cerulean-fork"))
        [(_, _, row)] = discover(self.card["repo"])
        self.assertEqual(row["arch"], "x64")
        self.assertEqual(row["scope"], "user")

    def test_versione_indietro_o_scope_macchina_resta_fuori_dalle_aggiunte(self):
        for version, scope, expected in (("1.2.0", "user", "sbloccata"), ("1.1.0", "user", "solo_537"),
                                         ("1.2.0", "machine", "solo_537")):
            with self.subTest(version=version, scope=scope):
                url = f'{self.card["repo"]}/releases/download/v{version}/Cerulean-{version}-win-x64.exe'
                file = third.file_record("winget", url, "a" * 64, kind="inno", version=version, arch="x64", scope=scope)
                state, _, entry = tool.checked_file(self.card, tool.WINDOWS, file, self.release, self.today,
                                                     lambda url, card: (url, 50, None), {})
                self.assertEqual(state, expected)
                if state == "sbloccata":
                    self.assertEqual(set(entry) & {"scope", "file_version"}, set())

    def test_appstream_abbina_repo_esatto_con_verifica_senza_usare_il_nome(self):
        xml = b"""<components>
        <component type="desktop-application"><id>org.upstream.OtherName</id>
          <url type="vcs-browser">https://github.com/upstream/Cerulean</url>
          <custom><value key="flathub::verification::verified">true</value></custom>
        </component>
        <component type="desktop-application"><id>org.upstream.Cerulean</id>
          <url type="homepage">https://github.com/upstream/Cerulean</url>
        </component>
        <component type="desktop-application"><id>org.upstream.Fork</id>
          <url type="homepage">https://github.com/upstream/Cerulean-fork</url>
          <custom><value key="flathub::verification::verified">true</value></custom>
        </component></components>"""
        index = tool.flathub_index(BytesIO(xml))
        self.assertEqual(index["upstream/cerulean"], {"org.upstream.OtherName"})


    def test_flathub_conserva_il_canale_esistente_e_richiede_un_ref_stabile(self):
        app_id = "org.upstream.Cerulean"
        source = tool.standard.FLATHUB_APPS + app_id
        card = dict(self.card, distribution=[
            {"platform": "linux", "manager": "flatpak", "id": app_id, "source": source, "note": "dato già presente"}
        ])
        ref_url = f"https://dl.flathub.org/repo/refs/heads/app/{app_id}/x86_64/stable"
        data = {
            f"{tool.studio.URL_FLATHUB}/{app_id}": json.dumps({
                "metadata": {"flathub::verification::verified": "true"},
                "urls": {"vcs-browser": self.card["repo"]},
            }).encode(),
            f"https://flathub.org/api/v2/summary/{app_id}": b'{"branch":"stable","arches":["x86_64"],"download_size":2500}',
            ref_url: b"a" * 64,
        }
        row, updated, _ = tool.flathub_match(card, app_id, data.get, {}, self.today, self.release)
        self.assertTrue(row["passes"])
        self.assertEqual(updated["distribution"][0]["note"], "dato già presente")
        del data[ref_url]
        row, updated, _ = tool.flathub_match(card, app_id, data.get, {}, self.today, self.release)
        self.assertIsNone(row)
        self.assertIsNone(updated)


if __name__ == "__main__":
    unittest.main()
