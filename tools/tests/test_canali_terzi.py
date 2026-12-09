"""Canali terzi con hash (winget/Homebrew): solo dentro l'autore e con SHA-256."""

import sys
import unittest
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import canali_terzi as third
import controllo_automatico as tool
import standard_installabile as standard

SHA = "a" * 64
OTHER = "b" * 64
DAY = date(2026, 11, 30)


def card(app_id="gimlet", repo="https://github.com/x/gimlet", website="https://gimlet.example", name=None):
    return {"id": app_id, "name": name or app_id, "repo": repo, "website": website, "stars": {"count": 5000}}


def release(repo="x/gimlet", tag="v1.2.3", name="gimlet-1.2.3-win-x64.exe"):
    asset = {"name": name, "size": 10, "digest": f"sha256:{SHA}",
             "browser_download_url": f"https://github.com/{repo}/releases/download/{tag}/{name}"}
    return {"tag_name": tag, "draft": False, "prerelease": False,
            "html_url": f"https://github.com/{repo}/releases/tag/{tag}",
            "published_at": "2026-11-01T10:00:00Z", "assets": [asset]}


def record(source, url, sha=SHA, size=10, kind=None, version=None):
    return {"source": source, "url": url, "sha256": sha, "size": size, "kind": kind, "version": version}


class ThirdChannel(unittest.TestCase):
    def test_fuori_dall_autore_rifiutato_anche_con_hash(self):
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY,
                             record("winget", "https://evil.example/gimlet-setup.exe"))
        self.assertFalse(row["passes"])
        self.assertIn("fuori", row["why"])

    def test_senza_hash_o_con_hash_diverso_rifiutato(self):
        good = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        self.assertIn("mancante", third.evaluate(card(), 5000, release(), "windows/x64", DAY,
                                                record("winget", good, sha="corto"))["why"])
        self.assertIn("mancante", third.evaluate(card(), 5000, release(), "windows/x64", DAY,
                                                {"source": "winget", "url": good, "size": 10})["why"])

    def test_msi_e_pkg_restano_fuori_msix_compreso(self):
        for url in ("https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-x64.msi",
                    "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3.msix"):
            row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", url))
            self.assertFalse(row["passes"], url)
        mac = "https://github.com/x/gimlet/releases/download/v1.2.3/Gimlet-1.2.3-arm64.pkg"
        self.assertFalse(third.evaluate({**card(), "repo": "https://github.com/x/gimlet"}, 5000,
                                       release(), "macos/arm64", DAY, record("homebrew", mac))["passes"])

    def test_dentro_il_repo_con_hash_passa_con_la_sua_fonte(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(repo="https://github.com/x/gimlet"), 5000, release(), "windows/x64", DAY,
                             record("winget", url))
        self.assertTrue(row["passes"], row)
        self.assertEqual((row["source"], row["url"], row["sha256"]), ("winget", url, SHA))

    def test_dentro_il_dominio_del_sito_con_hash_passa(self):
        url = "https://gimlet.example/files/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", url))
        self.assertTrue(row["passes"], row)
        sub = "https://cdn.gimlet.example/files/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", sub))
        self.assertTrue(row["passes"], row)

    def test_sottodominio_di_un_host_condiviso_e_un_altro_progetto(self):
        card = {"id": "gimlet", "name": "gimlet", "repo": "https://github.com/x/gimlet",
                "website": "https://x.github.io/gimlet", "stars": {"count": 5000}}
        url = "https://other.github.io/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card, 5000, release(), "windows/x64", DAY, record("winget", url))
        self.assertFalse(row["passes"])
        self.assertIn("fuori", row["why"])

    def test_nome_con_escape_si_legge_e_un_escape_strano_no(self):
        url = "https://gimlet.example/files/Gimlet%20Setup%201.2.3.exe"
        row = third.evaluate(card(name="Gimlet Setup"), 5000, release(name="Gimlet Setup 1.2.3.exe"), "windows/x64", DAY,
                             record("winget", url))
        self.assertTrue(row["passes"], row)
        self.assertEqual(row["asset"], "Gimlet Setup 1.2.3.exe")
        bad = "https://gimlet.example/files/gimlet-1.2.3-win-x64%2F..%2Fevil.exe"
        self.assertIn("escape", third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", bad))["why"])

    def test_tag_che_il_launcher_non_legge_non_prende_il_tasto(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        bad = release(tag="3.6.1rel")
        row = third.evaluate(card(), 5000, bad, "windows/x64", DAY, record("winget", url, version="3.6.1"))
        self.assertFalse(row["passes"])
        self.assertIn("tag", row["why"])

    def test_file_di_un_altra_versione_non_lega_questa_release(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        rec = record("winget", url)
        rec["version"] = "9.9.9"
        self.assertIn("versione", third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)["why"])
        rec["version"] = "1.2.3"
        self.assertTrue(third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)["passes"])

    def test_tipo_installer_non_installabile_rifiutato(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        for kind in ("burn", "wix", "msi"):
            rec = record("winget", url)
            rec["kind"] = kind
            row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)
            self.assertFalse(row["passes"], kind)
            self.assertIn("installer", row["why"])

    def test_le_per_nome_non_si_contano(self):
        self.assertIsNone(third.pick([{"url": "", "sha256": SHA}], "winget"))
        self.assertIsNone(third.pick([{"url": "https://gimlet.example/a.exe", "sha256": None}], "winget"))

    def test_winget_yaml_e_homebrew_json_si_leggono_senza_dipendenze(self):
        manifest = ("Installers:\n"
                    "- Architecture: x64\n  InstallerUrl: https://gimlet.example/a.exe\n"
                    f"  InstallerSha256: {SHA}\n  InstallerType: exe\n")
        self.assertEqual(third.pick(third.winget_installers(manifest), "winget")["url"], "https://gimlet.example/a.exe")
        cask = '{"url": ["https://gimlet.example/Gimlet.dmg"], "sha256": "%s"}' % SHA
        self.assertEqual(third.pick(third.homebrew_files(cask), "homebrew")["url"], "https://gimlet.example/Gimlet.dmg")


class ThirdFlow(unittest.TestCase):
    def test_terzo_canale_accende_il_tasto_dove_il_digest_manca(self):
        no_digest = release()
        no_digest["assets"][0].pop("digest")
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        results = tool.evaluate([card()], {}, {"gimlet": no_digest}, {}, DAY,
                                head=lambda url: True,
                                third_party={"gimlet": {"windows/x64": record("winget", url)}})
        row = results["windows/x64"]["gimlet"]
        self.assertTrue(row["passes"], row)
        self.assertEqual(row["source"], "winget")
        auto, results = tool.build([card()], {}, {"gimlet": no_digest}, {}, None, None, DAY,
                                   fetcher=lambda url: None, head=lambda url: True,
                                   third_party={"gimlet": {"windows/x64": record("winget", url)}})
        entry = auto["windows"]["x64"]["gimlet"]
        self.assertEqual((entry["source"], entry["url"], entry["kind"]), ("winget", url, "SetupExe"))
        self.assertTrue(results["windows/x64"]["gimlet"]["offered"])
        tool.validate(auto, {"gimlet"}, {})

    def test_esito_terzo_scade_dopo_30_giorni_come_gli_altri(self):
        old = {"date": "2026-10-01", "tag": "v1.2.3", "asset": "gimlet-1.2.3-win-x64.exe", "kind": "SetupExe",
               "sha256": SHA, "size": 10, "source": "winget", "url": "https://gimlet.example/a.exe",
               "sample": tool.in_sample("gimlet")}
        self.assertFalse(tool.is_fresh(old, DAY))
        tool.validate({"windows": {"x64": {"gimlet": {**old, "date": "2026-11-30"}}}}, {"gimlet"}, {})


if __name__ == "__main__":
    unittest.main()
