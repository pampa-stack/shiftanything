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
                     "website": "https://cerulean.org", "license": "MIT", "stars": {"count": 0}}
        self.release = {"tag_name": "v1.2.0", "published_at": "2026-11-01T00:00:00Z", "assets": [], "draft": False, "prerelease": False}

    def test_winget_accetta_solo_il_file_del_repo_e_l_architettura_giusta(self):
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
  InstallerUrl: https://github.com/upstream/Cerulean/releases/download/v1.2.0/Cerulean-1.2.0-win-arm64.exe
  InstallerSha256: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
"""
        self.assertFalse(list(tool.winget_matches([self.card], index, lambda _: installer)))
        github_installer = installer.replace(b"https://cerulean.org/", b"https://github.com/upstream/Cerulean/releases/download/v1.2.0/")
        [(_, _, row)] = tool.winget_matches([self.card], index, lambda _: github_installer)
        self.assertEqual(row["arch"], "x64")
        self.assertEqual(row["scope"], "user")

    def test_versione_indietro_o_scope_macchina_resta_fuori_dalle_aggiunte(self):
        for version, scope, expected in (("1.2.0", "user", "sbloccata"), ("1.1.0", "user", "senza_canale"),
                                         ("1.2.0", "machine", "solo_537"), ("1.2.0", None, "senza_canale")):
            with self.subTest(version=version, scope=scope):
                url = f'{self.card["repo"]}/releases/download/v{version}/Cerulean-{version}-win-x64.exe'
                file = third.file_record("winget", url, "a" * 64, kind="inno", version=version, arch="x64", scope=scope)
                asset = {"name": url.rsplit("/", 1)[-1], "browser_download_url": url, "digest": "sha256:" + "a" * 64}
                release = dict(self.release, assets=[asset])
                state, _, entry = tool.checked_file(self.card, tool.WINDOWS, file, release, self.today,
                                                     lambda url, card: (url, 50, None), {})
                self.assertEqual(state, expected)
                if state == "sbloccata":
                    self.assertEqual(set(entry) & {"scope", "file_version"}, set())

    def test_homebrew_anche_senza_stelle_rifiuta_hash_versione_o_architettura_errati(self):
        for version, arch, manifest_hash, expected in (
                ("1.2.0", "arm64", "a" * 64, "da_leggere_mac"),
                ("1.2.0", "arm64", "b" * 64, "senza_canale"),
                ("1.2.0", "intel", "a" * 64, "senza_canale"),
                ("1.1.0", "arm64", "a" * 64, "senza_canale")):
            with self.subTest(version=version, arch=arch, hash_matches=manifest_hash.startswith("a")):
                name = f"Cerulean-{version}-macos-{arch}.dmg"
                url = f'{self.card["repo"]}/releases/download/v{version}/{name}'
                [file] = third.homebrew_files({"url": url, "version": version, "sha256": manifest_hash})
                release = dict(self.release, assets=[{"name": name, "browser_download_url": url, "digest": "sha256:" + "a" * 64, "size": 50}])
                state, _, _ = tool.checked_file(self.card, tool.MAC, dict(file, source="homebrew"), release,
                                                self.today, None, {}, verify=lambda *args, **kwargs: (url, 50, None))
                self.assertEqual(state, expected)

    def test_homebrew_offre_solo_dopo_hash_e_lettura_sugli_stessi_byte(self):
        name = "Cerulean-1.2.0-macos-arm64.dmg"
        url = f'{self.card["repo"]}/releases/download/v1.2.0/{name}'
        sha = "a" * 64
        file = third.file_record("homebrew", url, sha, version="1.2.0")
        release = dict(self.release, assets=[{"name": name, "browser_download_url": url, "size": 50}])
        reading = {self.card["id"]: {"sha256": sha, "rule": "nessuna", "app": {
            "version": "1.2.0", "bundle_id": "org.example.cerulean", "bundle_name": "Cerulean.app",
            "team": "AB12345678",
        }}}

        def verify(download_url, card, *, expected):
            self.assertEqual(download_url, url)
            self.assertEqual(expected, (sha, 50))
            return download_url, 50, None

        def check(readings, verify_file=verify):
            return tool.checked_file(self.card, tool.MAC, file, release, self.today, None, readings,
                                     verify=verify_file)

        self.assertEqual(check(reading, lambda *args, **kwargs: (url, None, "hash errato"))[0], "non_misurato")
        self.assertEqual(check({})[0], "da_leggere_mac")
        self.assertEqual(check(reading)[0], "sbloccata")
        reading[self.card["id"]]["rule"] = "fuori"
        reading[self.card["id"]]["why"] = "programma solo Intel"
        self.assertEqual(check(reading)[0], "senza_canale")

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
                "releases": [{"type": "stable", "version": "1.2.0"}],
            }).encode(),
            f"https://flathub.org/api/v2/summary/{app_id}": b'{"branch":"stable","arches":["x86_64"],"download_size":2500}',
            ref_url: b"a" * 64,
        }
        row, updated, _ = tool.flathub_match(card, app_id, data.get, {}, self.today, self.release)
        self.assertTrue(row["passes"])
        self.assertEqual(updated["distribution"][0]["note"], "dato già presente")
        detail_url = f"{tool.studio.URL_FLATHUB}/{app_id}"
        summary_url = f"https://flathub.org/api/v2/summary/{app_id}"
        for url, bad in (
                (ref_url, b"wrong-hash"),
                (summary_url, data[summary_url].replace(b"x86_64", b"aarch64")),
                (detail_url, data[detail_url].replace(b"1.2.0", b"1.1.0"))):
            with self.subTest(url=url):
                row, updated, _ = tool.flathub_match(card, app_id, {**data, url: bad}.get, {}, self.today, self.release)
                self.assertIsNone(row)
                self.assertIsNone(updated)

    def test_snap_con_versione_e_hash_validi_resta_in_attesa_dello_scope_macchina(self):
        snap_id = "a" * 32
        payload = {
            "name": "cerulean", "snap-id": snap_id,
            "snap": {"license": "MIT", "links": {"source": [self.card["repo"]]}},
            "channel-map": [{
                "channel": {"track": "latest", "risk": "stable", "architecture": "amd64"},
                "version": "1.2.0", "revision": 2, "confinement": "strict",
                "download": {"sha3-384": "b" * 96, "size": 20,
                             "url": f"https://api.snapcraft.io/api/v1/snaps/download/{snap_id}_2.snap"},
            }],
        }
        def state(raw):
            return tool.snap_match(self.card, "cerulean", self.release, self.today, lambda *_: raw)[0]

        good = json.dumps(payload)
        self.assertEqual(state(good), "solo_537")
        for before, after in (("amd64", "arm64"), ("1.2.0", "1.1.0"), ("b" * 96, "bad")):
            with self.subTest(field=after):
                self.assertEqual(state(good.replace(before, after)), "senza_canale")


if __name__ == "__main__":
    unittest.main()
