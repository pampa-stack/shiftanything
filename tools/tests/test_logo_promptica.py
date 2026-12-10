"""Offline: gli SHA-256 delle prove del marchio Promptica 028 sono quelli dei file nel ramo.

`docs/verification/logo-promptica-028/media-provenance.json` elenca catture e serviti con il
loro SHA-256; il test ricalcola ogni hash sui byte nel ramo e lo confronta. Le sorgenti
esterne (repo prototipo) non sono nella repo: se ne controlla solo il formato. Si legge solo
la repo: niente rete, nessuna libreria oltre la libreria standard.
"""

import hashlib
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROVA = ROOT / "docs/verification/logo-promptica-028"
MANIFESTO = PROVA / "media-provenance.json"
SHA64 = re.compile(r"[0-9a-f]{64}")


def sha(dati: bytes) -> str:
    return hashlib.sha256(dati).hexdigest()


class LogoPrompticaTests(unittest.TestCase):
    def test_proof_hashes_match_the_files_in_the_branch(self):
        manifesto = json.loads(MANIFESTO.read_text(encoding="utf-8"))
        voci = [("catture", PROVA), ("serviti", ROOT)]
        self.assertTrue(voci, "il manifesto elenca catture e serviti")
        for sezione, base in voci:
            self.assertIn(sezione, manifesto, f"sezione {sezione} nel manifesto")
            self.assertTrue(manifesto[sezione], f"sezione {sezione} non vuota")
            for voce in manifesto[sezione]:
                percorso = base / voce["file"]
                self.assertTrue(percorso.is_file(), f"{voce['file']} esiste nel ramo")
                self.assertEqual(sha(percorso.read_bytes()), voce["sha256"], f"SHA-256 di {voce['file']}")

    def test_external_source_hashes_are_full_sha256(self):
        manifesto = json.loads(MANIFESTO.read_text(encoding="utf-8"))
        self.assertIn("sorgenti_marchio", manifesto)
        self.assertTrue(manifesto["sorgenti_marchio"])
        for voce in manifesto["sorgenti_marchio"]:
            self.assertTrue(SHA64.fullmatch(voce["sha256"]), f"SHA-256 pieno per {voce['file']}")
            self.assertIn("origine", voce, f"origine di {voce['file']}")

    def test_served_copies_are_byte_identical(self):
        coppie = [
            ("assets/shiftanything/promptica.png", "apps/shiftanything-tauri-proof/frontend/brand/promptica.png"),
            ("assets/shiftanything/promptica-scuro.png", "apps/shiftanything-tauri-proof/frontend/brand/promptica-scuro.png"),
        ]
        for prima, seconda in coppie:
            self.assertEqual((ROOT / prima).read_bytes(), (ROOT / seconda).read_bytes(), f"{prima} == {seconda}")


if __name__ == "__main__":
    unittest.main()
