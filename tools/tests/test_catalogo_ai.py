"""Il catalogo AI come feed firmato (PR 7): costruzione, controlli, firma, peso. Offline."""

import base64
import copy
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401
import ai_catalogo as ai_tool
import catalogo_ai as feed
import catalogo_remoto as remoto


class Costruzione(unittest.TestCase):
    def test_le_voci_vere_passano_e_compatible_non_viaggia(self):
        documento = json.loads(feed.build())
        self.assertEqual(documento["format"], "shift-ai-v1")
        self.assertEqual(len(documento["entries"]), len(ai_tool.leggi_json(ai_tool.AI)["entries"]))
        self.assertTrue(all("compatible" not in voce for voce in documento["entries"]))

    def test_il_documento_del_feed_passa_i_controlli_di_firma(self):
        remoto.check_document(feed.build())

    def test_stesso_repo_due_volte_e_rifiutato(self):
        documento = json.loads(feed.build())
        documento["entries"].append(copy.deepcopy(documento["entries"][0]))
        with self.assertRaises(ValueError):
            feed.validate_document(documento)

    def test_compatible_nel_feed_e_rifiutato(self):
        documento = json.loads(feed.build())
        documento["entries"][0]["compatible"] = []
        with self.assertRaises(ValueError):
            feed.validate_document(documento)

    def test_oltre_il_tetto_di_voci_e_rifiutato(self):
        documento = json.loads(feed.build())
        documento["entries"] = documento["entries"] * (feed.MAX_ENTRIES // len(documento["entries"]) + 2)
        with self.assertRaises(ValueError):
            feed.validate_document(documento)

    def test_una_voce_con_poche_stelle_e_rifiutata_come_nel_file_incorporato(self):
        documento = json.loads(feed.build())
        documento["entries"][0]["stars"]["count"] = 10
        with self.assertRaises(ValueError):
            feed.validate_document(documento)


class Peso(unittest.TestCase):
    def test_diecimila_voci_stanno_sotto_il_tetto_e_oltre_si_rifiuta(self):
        catalogo = ai_tool.leggi_json(ai_tool.AI)
        blob = feed.serializza(feed.feed_da_catalogo({**catalogo, "entries": feed.voci_sintetiche(catalogo, feed.MAX_ENTRIES)}))
        self.assertLess(len(blob), remoto.MAX_REPO_BYTES)
        grande = copy.deepcopy(catalogo)
        grande["entries"] = feed.voci_sintetiche(catalogo, 10)
        for voce in grande["entries"]:
            voce["text"]["expert"]["it"] = "x" * (remoto.MAX_REPO_BYTES // 5)
        with self.assertRaises(ValueError):
            feed.serializza(feed.feed_da_catalogo(grande))


class Firma(unittest.TestCase):
    def test_firma_valida_e_un_byte_cambiato_la_rompe(self):
        from cryptography.exceptions import InvalidSignature
        from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
        from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

        chiave = Ed25519PrivateKey.generate()
        blob = feed.build()
        riga = base64.b64encode(chiave.sign(blob))
        chiave.public_key().verify(base64.b64decode(riga), blob)
        manomesso = blob.replace(b'"ai-', b'"aj-', 1)
        with self.assertRaises(InvalidSignature):
            chiave.public_key().verify(base64.b64decode(riga), manomesso)
        self.assertEqual(len(chiave.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)), 32)


if __name__ == "__main__":
    unittest.main()
