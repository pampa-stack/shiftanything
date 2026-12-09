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

COMMIT = "5f5fa356c54cfedacc1f70bb82fd227466a176cfcae8f38559631644a54e11ae"
TODAY = date(2026, 12, 9)


def card_with_flatpak(flatpak_id, source=None):
    return {
        "id": "prova",
        "repo": "https://github.com/esempio/prova",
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
        self.assertFalse(standard.flathub_gate(card, "linux/x64", verified_ids=frozenset()))

    def test_remote_diverso_da_flathub_rifiutato(self):
        card = card_with_flatpak("org.example.Prova",
                                 source="https://example.com/repo/org.example.Prova.flatpakrepo")
        self.assertIsNone(standard.flathub_id_of(card))
        self.assertFalse(standard.flathub_gate(card, "linux/x64", verified_ids=frozenset({"org.example.Prova"})))

    def test_solo_linux_x64_e_solo_verificati(self):
        card = card_with_flatpak("org.example.Prova")
        allowed = frozenset({"org.example.Prova"})
        self.assertTrue(standard.flathub_gate(card, "linux/x64", verified_ids=allowed))
        self.assertFalse(standard.flathub_gate(card, "macos/arm64", verified_ids=allowed))
        self.assertFalse(standard.flathub_gate({"id": "prova"}, "linux/x64", verified_ids=allowed))


class FirmaAlPostoDelloHash(unittest.TestCase):
    def test_solo_verificati_con_commit_stelle_e_release(self):
        allowed = frozenset({"org.example.Prova"})
        row = standard.evaluate_flathub(card_with_flatpak("org.example.Prova"), 5000, release(), "linux/x64",
                                        TODAY, allowed, COMMIT)
        self.assertTrue(row["passes"])
        self.assertEqual((row["source"], row["sha256"], row["suffix"], row["asset"]),
                         ("flathub", COMMIT, ".flatpak", "org.example.Prova"))

    def test_senza_commit_stelle_release_o_allowlist_niente_passa(self):
        allowed = frozenset({"org.example.Prova"})
        card = card_with_flatpak("org.example.Prova")
        self.assertFalse(standard.evaluate_flathub(card, 5000, release(), "linux/x64", TODAY, allowed, None)["passes"])
        self.assertFalse(standard.evaluate_flathub(card, 10, release(), "linux/x64", TODAY, allowed, COMMIT)["passes"])
        stale = release(days_ago=standard.RELEASE_MAX_DAYS + 1)
        self.assertFalse(standard.evaluate_flathub(card, 5000, stale, "linux/x64", TODAY, allowed, COMMIT)["passes"])
        self.assertFalse(standard.evaluate_flathub(card_with_flatpak("org.altra.Prova"), 5000, release(),
                                                   "linux/x64", TODAY, allowed, COMMIT)["passes"])


class VoceConTasto(unittest.TestCase):
    def test_voce_flathub_offre_il_tasto_solo_verificati(self):
        allowed = standard.flathub_verified_ids()
        self.assertIn("net.mkiol.SpeechNote", allowed)
        row = standard.evaluate_flathub(card_with_flatpak("net.mkiol.SpeechNote"), 5000, release(),
                                        "linux/x64", TODAY, allowed, COMMIT)
        self.assertTrue(row["passes"])
        entry, note = automatico.entry_of("prova", "linux/x64", row, {}, TODAY)
        self.assertEqual(note, "")
        self.assertEqual((entry["kind"], entry["source"]), ("Flatpak", "flathub"))
        self.assertTrue(automatico.offers(entry))

    def test_id_fuori_allowlist_non_offre_niente(self):
        allowed = standard.flathub_verified_ids()
        row = standard.evaluate_flathub(card_with_flatpak("net.mkiol.SpeechNote"), 5000, release(),
                                        "linux/x64", TODAY, allowed, COMMIT)
        entry, note = automatico.entry_of("prova", "linux/x64", dict(row, asset="org.altra.Prova"), {}, TODAY)
        self.assertIsNone(entry)
        self.assertIn("non verificato", note)


class Conteggi(unittest.TestCase):
    def test_solo_speech_note_nella_allowlist(self):
        verificati = standard.flathub_verified_ids()
        self.assertEqual(verificati, frozenset({"net.mkiol.SpeechNote"}))

    def test_server_restano_senza_installa(self):
        import json
        allowlist = json.loads((standard.ROOT / standard.FLATHUB_ALLOWLIST).read_text(encoding="utf-8"))
        esclusi = {voce["flathub"]: voce for voce in allowlist.get("escluse", [])}
        self.assertIn("org.jellyfin.JellyfinServer", esclusi)
        self.assertIn("server", esclusi["org.jellyfin.JellyfinServer"]["motivo"])
        self.assertNotIn("org.jellyfin.JellyfinServer", standard.flathub_verified_ids())


if __name__ == "__main__":
    unittest.main()
