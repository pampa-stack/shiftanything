"""Flathub su Linux: solo gli id verificati usano la firma Flathub al posto dello hash.

Senza la modifica non esistono `flathub_gate`, `flathub_id_of`, `evaluate_flathub`
né `tools/flathub_verificati.json`: questi test falliscono con ImportError.
"""

import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import controllo_automatico as automatico
import standard_installabile as standard

COMMIT = "00253bfe0ac61122ce13e1d53f5937a4e130c3775cc26abaf5c6ed8d1d3426fb"
TODAY = date(2026, 12, 9)
REPO = "https://github.com/mkiol/dsnote"
ALLOWED = {"net.mkiol.SpeechNote": REPO}


def card_with_flatpak(flatpak_id, repo=REPO, source=None):
    return {
        "id": "prova",
        "repo": repo,
        "stars": {"count": 5000},
        "distribution": [{
            "platform": "linux",
            "manager": "flatpak",
            "id": flatpak_id,
            "source": source or f"https://flathub.org/apps/{flatpak_id}",
            "download_size": 123456,
        }],
    }


def release(tag="v1.2.3", days_ago=10):
    return {"tag_name": tag, "draft": False, "prerelease": False,
            "published_at": (TODAY - timedelta(days=days_ago)).isoformat(), "assets": []}


class Cancello(unittest.TestCase):
    def test_id_non_verificato_rifiutato(self):
        card = card_with_flatpak("org.example.Prova")
        self.assertEqual(standard.flathub_id_of(card), "org.example.Prova")
        self.assertFalse(standard.flathub_gate(card, "linux/x64", ALLOWED))

    def test_remote_diverso_da_flathub_rifiutato(self):
        card = card_with_flatpak("net.mkiol.SpeechNote",
                                 source="https://example.com/repo/net.mkiol.SpeechNote.flatpakrepo")
        self.assertIsNone(standard.flathub_id_of(card))
        self.assertFalse(standard.flathub_gate(card, "linux/x64", ALLOWED))

    def test_solo_linux_x64_e_solo_verificati(self):
        card = card_with_flatpak("net.mkiol.SpeechNote")
        self.assertTrue(standard.flathub_gate(card, "linux/x64", ALLOWED))
        self.assertFalse(standard.flathub_gate(card, "macos/arm64", ALLOWED))
        self.assertFalse(standard.flathub_gate({"id": "prova"}, "linux/x64", ALLOWED))

    def test_id_verificato_ma_repo_diverso_rifiutato(self):
        # Stesso id, altra scheda: il cancello lega l'id al repo della scheda.
        card = card_with_flatpak("net.mkiol.SpeechNote", repo="https://github.com/altra/prova")
        self.assertFalse(standard.flathub_gate(card, "linux/x64", ALLOWED))
        row = standard.evaluate_flathub(card, 5000, release(), "linux/x64", TODAY, ALLOWED, COMMIT)
        self.assertFalse(row["passes"])


class FirmaAlPostoDelloHash(unittest.TestCase):
    def test_solo_verificati_con_commit_stelle_e_release(self):
        row = standard.evaluate_flathub(card_with_flatpak("net.mkiol.SpeechNote"), 5000, release(),
                                        "linux/x64", TODAY, ALLOWED, COMMIT)
        self.assertTrue(row["passes"])
        self.assertEqual((row["source"], row["sha256"], row["suffix"], row["asset"]),
                         ("flathub", COMMIT, ".flatpak", "net.mkiol.SpeechNote"))

    def test_senza_commit_stelle_release_o_allowlist_niente_passa(self):
        card = card_with_flatpak("net.mkiol.SpeechNote")
        self.assertFalse(standard.evaluate_flathub(card, 5000, release(), "linux/x64", TODAY, ALLOWED, None)["passes"])
        self.assertFalse(standard.evaluate_flathub(card, 10, release(), "linux/x64", TODAY, ALLOWED, COMMIT)["passes"])
        stale = release(days_ago=standard.RELEASE_MAX_DAYS + 1)
        self.assertFalse(standard.evaluate_flathub(card, 5000, stale, "linux/x64", TODAY, ALLOWED, COMMIT)["passes"])
        self.assertFalse(standard.evaluate_flathub(card_with_flatpak("org.altra.Prova"), 5000, release(),
                                                   "linux/x64", TODAY, ALLOWED, COMMIT)["passes"])


class VoceConTasto(unittest.TestCase):
    def test_voce_flathub_offre_il_tasto_solo_verificati(self):
        allowed = standard.flathub_verificati()
        self.assertEqual(allowed, {"net.mkiol.SpeechNote": REPO})
        row = standard.evaluate_flathub(card_with_flatpak("net.mkiol.SpeechNote"), 5000, release(),
                                        "linux/x64", TODAY, allowed, COMMIT)
        self.assertTrue(row["passes"])
        entry, note = automatico.entry_of("prova", "linux/x64", row, {}, TODAY)
        self.assertEqual(note, "")
        self.assertEqual((entry["kind"], entry["source"]), ("Flatpak", "flathub"))
        self.assertTrue(automatico.offers(entry))

    def test_id_fuori_allowlist_non_offre_niente(self):
        allowed = standard.flathub_verificati()
        row = standard.evaluate_flathub(card_with_flatpak("net.mkiol.SpeechNote"), 5000, release(),
                                        "linux/x64", TODAY, allowed, COMMIT)
        entry, note = automatico.entry_of("prova", "linux/x64", dict(row, asset="org.altra.Prova"), {}, TODAY)
        self.assertIsNone(entry)
        self.assertIn("non verificato", note)


class TipiFonti(unittest.TestCase):
    def entry(self, **changes):
        entry = {"date": "2026-12-09", "tag": "v1.2.3", "asset": "net.mkiol.SpeechNote",
                 "kind": "Flatpak", "sha256": COMMIT, "size": 123, "source": "flathub",
                 "sample": automatico.in_sample("prova")}
        entry.update(changes)
        return entry

    def test_flatpak_solo_fonte_flathub_e_viceversa(self):
        automatico.validate({"linux": {"x64": {"prova": self.entry()}}}, {"prova"}, {})
        with self.assertRaisesRegex(automatico.Refused, "viceversa"):
            automatico.validate({"linux": {"x64": {"prova": self.entry(source="digest")}}}, {"prova"}, {})
        with self.assertRaisesRegex(automatico.Refused, "viceversa"):
            automatico.validate({"linux": {"x64": {"prova": self.entry(kind="AppImage")}}}, {"prova"}, {})


class Conteggi(unittest.TestCase):
    def test_solo_speech_note_nella_allowlist(self):
        self.assertEqual(standard.flathub_verified_ids(), frozenset({"net.mkiol.SpeechNote"}))

    def test_server_esclusi_con_motivo_scritto(self):
        import json
        allowlist = json.loads((standard.ROOT / standard.FLATHUB_ALLOWLIST).read_text(encoding="utf-8"))
        esclusi = {voce["flathub"]: voce for voce in allowlist.get("escluse", [])}
        self.assertEqual(esclusi["org.jellyfin.JellyfinServer"]["motivo"],
                         "decisione di Pampa su #519: le app web o server restano senza Installa. "
                         "Jellyfin Server e un server multimediale (id Flathub verificato e stesso "
                         "progetto, ma programma server senza finestra).")
        self.assertNotIn("org.jellyfin.JellyfinServer", standard.flathub_verified_ids())

    def test_server_con_canale_giusto_non_passa(self):
        # Anche con canale ufficiale, repo giusto e dimensione, il server non passa.
        jellyfin = card_with_flatpak("org.jellyfin.JellyfinServer", repo="https://github.com/jellyfin/jellyfin")
        jellyfin["distribution"][0]["source"] = "https://flathub.org/apps/org.jellyfin.JellyfinServer"
        jellyfin["distribution"][0]["download_size"] = 168874217
        self.assertFalse(standard.evaluate_flathub(jellyfin, 59790, release(), "linux/x64",
                                                   TODAY, standard.flathub_verificati(), COMMIT)["passes"])


if __name__ == "__main__":
    unittest.main()
