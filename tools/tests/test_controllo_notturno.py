"""Giri con release e letture statiche sintetiche, senza rete né cargo."""

from datetime import date, datetime, timezone
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import controllo_notturno as notte
import lettura_statica_mac


class NightlyTest(unittest.TestCase):
    def setUp(self):
        self.cache = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.cards = [
            {"id": name, "repo": f"https://github.com/example/{name}", "stars": {"count": 2000}}
            for name in ("amber", "bravo")
        ]
        self.hashes = {"amber": "a" * 64, "bravo": "b" * 64}
        self.tags = {}
        self.read = []

    def release(self, repo):
        name = repo.split("/")[-1]
        asset = f"{name}-linux-x86_64.AppImage"
        tag = self.tags.get(name, "v1.0.0")
        return {
            "tag_name": tag, "published_at": "2026-12-01", "draft": False, "prerelease": False,
            "assets": [{"name": asset, "size": 100, "digest": f"sha256:{self.hashes[name]}",
                        "browser_download_url": f"https://github.com/{repo}/releases/download/{tag}/{asset}"}],
        }

    def head(self, url):
        self.read.append(url.split("/")[-5])
        return True

    def snapshot(self, today, previous=None):
        doc = notte.snapshot(self.cards, {}, self.cache, today, self.release)
        selected, full = notte.scegli(doc, previous, today)
        doc["ultimo_completo"] = today.isoformat() if full else previous["ultimo_completo"]
        return doc, selected, full

    def giro(self, today, previous=None, auto=None, results=None):
        doc, selected, full = self.snapshot(today, previous)
        cards = [card for card in self.cards if card["id"] in selected]
        data, rows, _ = notte.leggi(cards, {}, doc, auto or {}, results or {}, {}, today, self.cache,
                                   picks=lambda found: {}, mac_read=lambda _: {}, linux_read=lambda _: {},
                                   head=self.head)
        return doc, data, rows, full

    def test_un_hash_cambiato_rilegge_solo_quella_app(self):
        first, old, rows, _ = self.giro(date(2026, 12, 13))
        self.hashes["amber"] = "c" * 64
        self.read.clear()
        _, new, _, full = self.giro(date(2026, 12, 14), first, old, rows)
        self.assertFalse(full)
        self.assertEqual(self.read, ["amber"])
        self.assertEqual(new["linux"]["x64"]["bravo"], old["linux"]["x64"]["bravo"])
        self.assertNotEqual(new["linux"]["x64"]["amber"]["sha256"], old["linux"]["x64"]["amber"]["sha256"])

    def test_la_domenica_rilegge_anche_le_app_immutate(self):
        first, old, rows, _ = self.giro(date(2026, 12, 13))
        self.read.clear()
        _, _, _, full = self.giro(date(2026, 12, 20), first, old, rows)
        self.assertTrue(full)
        self.assertCountEqual(self.read, ["amber", "bravo"])

    def test_una_release_e_una_scheda_nuova_entrano_nello_stesso_giro(self):
        first, old, rows, _ = self.giro(date(2026, 12, 13))
        self.read.clear()
        self.tags["amber"] = "v2.0.0"
        self.hashes["hazelnut"] = "d" * 64
        self.cards.append({"id": "hazelnut", "repo": "https://github.com/example/hazelnut", "stars": {"count": 2000}})
        _, new, _, full = self.giro(date(2026, 12, 14), first, old, rows)
        self.assertFalse(full)
        self.assertCountEqual(self.read, ["amber", "hazelnut"])
        self.assertEqual(new["linux"]["x64"]["amber"]["tag"], "v2.0.0")
        self.assertIn("hazelnut", new["linux"]["x64"])

    def test_due_notti_immutate_non_rileggono_pacchetti(self):
        first, old, rows, _ = self.giro(date(2026, 12, 13))
        self.read.clear()
        for day in (14, 15):
            doc, data, results, _ = self.giro(date(2026, 12, day), first, old, rows)
            self.assertEqual((doc["apps"], data, results), (first["apps"], old, rows))
        self.assertEqual(self.read, [])

    def test_due_notti_immutate_non_pubblicano(self):
        work = self.cache / "repo"
        work.mkdir()
        doc, _, _ = self.snapshot(date(2026, 12, 13))
        real_snapshot = notte.snapshot
        names = ("cards", "verified", "auto", "state", "counts", "notes")
        paths = {name: work / name for name in names}
        for name, content in zip(names, (self.cards, {}, {}, doc,
                                        {"catalog": len(self.cards), "install": notte.controllo.counts({})}, {})):
            notte.controllo.write(content, paths[name])
        with (
            patch.multiple(notte, ROOT=work, STATE=paths["state"], COUNTS=paths["counts"], NOTES=paths["notes"]),
            patch.multiple(notte.controllo, CARDS=paths["cards"], VERIFIED=paths["verified"], AUTO=paths["auto"]),
            patch.object(notte.controllo, "consent_ids", return_value=set()),
            patch.object(notte, "snapshot", side_effect=lambda cards, verified, cache, today:
                         real_snapshot(cards, verified, cache, today, self.release)),
            patch.object(notte, "datetime", wraps=datetime) as clock,
            patch.multiple(notte.pr_automatica, verifica_pulita=lambda: None, prepara_ramo=lambda branch: True,
                           git=lambda args: "base"),
            patch.object(notte.subprocess, "check_output", return_value=""),
            patch.object(notte.pr_automatica, "pubblica") as publish,
        ):
            for day in (14, 15):
                clock.now.return_value = datetime(2026, 12, day, tzinfo=timezone.utc)
                self.assertEqual(notte.main(["--cache", str(self.cache / "state"), "--apri-pr"]), 0)
            publish.assert_not_called()

    def test_lotto_mac_accetta_release_e_rifiuta_un_indirizzo_fuori_repo(self):
        asset = "Amber arm64.dmg"
        job = {"id": "amber", "asset": asset, "sha256": self.hashes["amber"], "bytes": 200,
               "url": "https://github.com/example/amber/releases/download/v1.0/Amber%20arm64.dmg"}
        lettura_statica_mac.valida_lotto([job])
        for url in (job["url"].replace("github.com", "github.com.example.org"),
                    job["url"].replace("/v1.0/", "/%2e%2e/"),
                    job["url"].replace("/releases/download/", "/blob/")):
            with self.subTest(url=url), self.assertRaises(ValueError):
                lettura_statica_mac.valida_lotto([{**job, "url": url}])
