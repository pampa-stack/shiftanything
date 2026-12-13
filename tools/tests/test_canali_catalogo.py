"""Dati sintetici scritti per questi test, con la licenza del repository."""

import hashlib
import json
from datetime import date
from io import BytesIO
from pathlib import Path
import sys
import unittest
from tempfile import TemporaryDirectory
from unittest.mock import patch
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import canali_catalogo as tool
import canali_terzi as third


class CanaliCatalogoTests(unittest.TestCase):
    def setUp(self):
        self.today = date(2026, 12, 12)
        self.card = {"id": "cerulean", "name": "Cerulean", "repo": "https://github.com/upstream/Cerulean",
                     "website": "https://cerulean.org", "delivery": "desktop", "license": "MIT", "stars": {"count": 3}}
        self.release = {"tag_name": "v1.2.0", "published_at": "2026-11-01T00:00:00Z", "assets": [], "draft": False, "prerelease": False}

    def check(self, package, release=None, read_hash=lambda *args: "a" * 64):
        return tool.checked_file(self.card, tool.WINDOWS, package, release or self.release, self.today,
                                 lambda url, card: (url, 50, None), {}, lambda *args: (True, ""), read_hash)

    def windows_asset(self, digest="a" * 64, version="1.2.0"):
        name = f"Cerulean-{version}-win-x64.exe"
        return {"name": name, "size": 50, "digest": f"sha256:{digest}" if digest else None,
                "browser_download_url": f'{self.card["repo"]}/releases/download/v{version}/{name}'}

    def test_manifest_comunita_accetta_solo_il_file_github_con_lo_stesso_hash(self):
        self.release["assets"] = [self.windows_asset()]
        mirror = "https://community.invalid/download/Cerulean-1.2.0-win-x64.exe"
        package = third.file_record("winget", mirror, "a" * 64, kind="inno", version="1.2.0", arch="x64", scope="user")
        state, _, entry = self.check(package)
        self.assertEqual(state, "sbloccata")
        self.assertEqual(entry["url"], self.windows_asset()["browser_download_url"])
        self.assertEqual(entry["url"].split("/")[2], "github.com")
        self.assertEqual(self.check(dict(package, sha256="b" * 64))[0], "senza_canale")
        wrong_repo = dict(self.windows_asset(), browser_download_url=mirror)
        self.assertEqual(self.check(package, dict(self.release, assets=[wrong_repo]))[0], "senza_canale")

    def test_versione_indietro_architettura_o_scope_macchina_restano_fuori(self):
        self.release["assets"] = [self.windows_asset()]
        url = self.windows_asset()["browser_download_url"]
        package = third.file_record("winget", url, "a" * 64, kind="inno", version="1.2.0", arch="x64", scope="user")
        for changed in ({"version": "1.1.0"}, {"arch": "arm64"}, {"scope": "machine"}, {"scope": None}):
            with self.subTest(changed=changed):
                self.assertNotEqual(self.check(dict(package, **changed))[0], "sbloccata")

    def test_senza_digest_github_si_misurano_i_byte_del_file_esatto(self):
        asset = self.windows_asset(digest=None)
        self.release["assets"] = [asset]
        package = third.file_record("winget", asset["browser_download_url"], "a" * 64,
                                    kind="inno", version="1.2.0", arch="x64", scope="user")
        self.assertEqual(self.check(package)[0], "sbloccata")
        mirror = dict(package, url=f'https://community.invalid/{asset["name"]}')
        self.assertEqual(self.check(mirror)[2]["url"], asset["browser_download_url"])
        self.assertEqual(self.check(mirror, read_hash=lambda *args: "b" * 64)[0], "senza_canale")

    def test_cache_rifiuta_dimensione_e_hash_da_link_simbolici(self):
        url = self.windows_asset()["browser_download_url"]
        size = 50
        package_key = hashlib.sha256(json.dumps([url, self.card["repo"], self.card["website"]]).encode()).hexdigest()
        hash_key = hashlib.sha256(json.dumps([url, size, self.today.isoformat()]).encode()).hexdigest()
        with TemporaryDirectory() as directory:
            root = Path(directory)
            cache = root / "cache"
            cache.mkdir()
            for name, value in ((f"pacchetto-{package_key}.json", size), (f"sha256-{hash_key}.json", "b" * 64)):
                outside = root / name
                outside.write_text(json.dumps(value), encoding="utf-8")
                (cache / name).symlink_to(outside)
            with patch.object(third, "resolve_chain") as resolve:
                with self.subTest(field="size"):
                    _, cached_size, error = tool.resolve_cached(tool.studio.Rete(cache, 10), url, self.card)
                    self.assertIsNone(cached_size)
                    self.assertTrue(error)
                with self.subTest(field="sha256"), self.assertRaises(ValueError):
                    tool.sha_of_asset(cache, url, self.card, size, self.today)
                resolve.assert_not_called()

    def test_indice_winget_rifiuta_una_directory_cache_collegata(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            cache = root / "cache"
            cache.mkdir()
            outside = root / "esterno"
            outside.mkdir()
            (cache / "Public").symlink_to(outside, target_is_directory=True)
            with ZipFile(cache / "source.msix", "w") as archive:
                archive.writestr("Public/index.db", b"indice sintetico")
            with self.assertRaises(ValueError):
                tool.studio.estrai_indice_winget(cache, "source.msix", "Public/index.db")
            self.assertFalse((outside / "index.db").exists())

    def test_un_asset_della_release_troppo_vecchia_non_sblocca_installa(self):
        release = dict(self.release, published_at="2020-01-01T00:00:00Z", assets=[self.windows_asset()])
        package = third.file_record("winget", self.windows_asset()["browser_download_url"], "a" * 64,
                                    kind="inno", version="1.2.0", arch="x64", scope="user")
        self.assertEqual(self.check(package, release)[0], "senza_canale")

    def test_winget_eredita_scope_utente_dal_manifest(self):
        installer = b"""
PackageIdentifier: Project.Cerulean
PackageVersion: 1.2.0
ManifestType: installer
InstallerType: inno
Scope: user
Installers:
- Architecture: x64
  InstallerUrl: https://github.com/upstream/Cerulean/releases/download/v1.2.0/Cerulean-1.2.0-win-x64.exe
  InstallerSha256: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
"""
        [entry] = tool.winget_rows(installer, "Project.Cerulean", "1.2.0")
        self.assertEqual(entry["scope"], "user")
        self.assertEqual(entry["arch"], "x64")

    def test_lettura_mac_su_stesso_hash_rifiuta_intel_e_riusa_una_notarizzazione(self):
        row = {"url": "https://github.com/upstream/Cerulean/releases/download/v1.2.0/Cerulean.dmg",
               "sha256": "a" * 64, "bytes": 50, "suffix": ".dmg"}
        attempt = {"url": row["url"], "sha256": row["sha256"], "bytes": row["bytes"], "checks": {
            "archs": "x86_64 arm64", "bundles": ["Cerulean.app"], "codesign": "PASS",
            "gatekeeper": ["source=Notarized Developer ID"], "signature_identity": ["TeamIdentifier=TEAMABCDE1"],
            "identity": {"CFBundleIdentifier": "org.upstream.Cerulean", "CFBundleShortVersionString": "1.2.0"},
        }}
        receipt = {"attempts": [attempt]}
        self.assertEqual(tool.mac_from_receipt(receipt, row)["rule"], "nessuna")
        self.assertIsNone(tool.mac_from_receipt(receipt, dict(row, sha256="b" * 64)))
        attempt["checks"]["archs"] = "x86_64"
        self.assertEqual(tool.mac_from_receipt(receipt, row)["rule"], "fuori")
        attempt["checks"] = {"bundles": [], "archive_entries": ["Cerulean Installer.pkg"]}
        self.assertEqual(tool.mac_from_receipt(receipt, row)["rule"], "fuori")

    def test_homebrew_senza_snapshot_legge_la_release(self):
        name = "Cerulean-1.2.0-macos-arm64.dmg"
        url = f'{self.card["repo"]}/releases/download/v1.2.0/{name}'
        sha = "a" * 64
        package = third.file_record("homebrew", url, sha, version="1.2.0")
        asset = {"name": name, "browser_download_url": url, "size": 50}
        release = dict(self.release, assets=[asset])
        with TemporaryDirectory() as directory:
            network = tool.studio.Rete(Path(directory), 0)
            with (patch.object(tool, "cask_matches", return_value=[(self.card, url, package)]),
                  patch.object(tool.releases, "github", return_value=release),
                  patch.object(tool, "sha_of_asset", return_value=sha)):
                report, _ = tool.measure([self.card], {}, {}, {"date": self.today.isoformat()}, {}, {},
                                         network, self.today, dict, homebrew_only=True, casks=[])
        self.assertEqual(report["schede"][tool.MAC][self.card["id"]]["esito"], "da_leggere_mac")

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

        def check(readings, read_hash=lambda *args: sha, package=file, card=None):
            return tool.checked_file(card or self.card, tool.MAC, package, release, self.today,
                                     None, readings, None, read_hash)

        self.assertEqual(check(reading, lambda *args: "b" * 64)[0], "senza_canale")
        self.assertEqual(check({})[0], "da_leggere_mac")
        self.assertEqual(check(reading)[0], "sbloccata")
        self.assertEqual(check(reading, package=dict(file, scope="machine"))[0], "senza_canale")
        self.assertEqual(check(reading, package=dict(file, url="https://mirror.invalid/" + name))[0], "senza_canale")
        self.assertEqual(check(reading, card=dict(self.card, license=None))[0], "senza_canale")
        reading[self.card["id"]]["rule"] = "fuori"
        reading[self.card["id"]]["why"] = "programma solo Intel"
        self.assertEqual(check(reading)[0], "senza_canale")

    def test_appstream_abbina_repo_esatto_anche_per_un_pacchetto_community(self):
        xml = b"""<components>
        <component type="desktop-application"><id>org.upstream.OtherName</id>
          <url type="vcs-browser">https://github.com/upstream/Cerulean</url>
          <custom><value key="flathub::verification::verified">true</value></custom>
        </component>
        <component type="desktop-application"><id>org.upstream.Cerulean</id>
          <url type="homepage">https://github.com/unrelated/Cerulean</url>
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
                "type": "desktop-application", "releases": [{"type": "stable", "version": "1.2.0"}],
                "urls": {"vcs_browser": self.card["repo"]},
            }).encode(),
            f"https://flathub.org/api/v2/summary/{app_id}": b'{"branch":"stable","arches":["x86_64"],"download_size":2500}',
            ref_url: b"a" * 64,
        }
        row, updated, _ = tool.flathub_match(card, app_id, data.get, {}, self.today, self.release)
        self.assertEqual(row["sha256"], "a" * 64)
        self.assertEqual(updated["distribution"][0]["note"], "dato già presente")
        for delivery in ("self-hosted", "web"):
            with self.subTest(delivery=delivery):
                row, updated, _ = tool.flathub_match(dict(card, delivery=delivery), app_id, data.get, {}, self.today, self.release)
                self.assertIsNone(row)
                self.assertIsNone(updated)
        detail_url = f"{tool.studio.URL_FLATHUB}/{app_id}"
        detail = json.loads(data[detail_url])
        detail["releases"][0]["version"] = "1.3.0"
        data[detail_url] = json.dumps(detail).encode()
        row, _, _ = tool.flathub_match(card, app_id, data.get, {}, self.today, self.release)
        self.assertEqual(row["tag"], "1.3.0")
        del data[ref_url]
        row, updated, _ = tool.flathub_match(card, app_id, data.get, {}, self.today, self.release)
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
