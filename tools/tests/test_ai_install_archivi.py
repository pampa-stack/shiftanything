"""`tools/ai_install_archivi.py`: le stesse regole di `unpack` in crates/native/src/ai_install_pinned.rs (#578)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import ai_install_archivi as archivi

ROOT = Path(__file__).resolve().parent.parent.parent


def voci(*cose):
    primo = [("pax_global_header", "paxglobale", 0)]
    resto = []
    for nome, tipo, *altro in cose:
        dimensione = altro[0] if altro else 10
        resto.append(("top/" + nome, tipo, dimensione))
    return primo + resto


class Classifica(unittest.TestCase):
    def test_un_archivio_normale_si_apre(self):
        self.assertIsNone(archivi.classifica(voci(("", "dir"), ("a.txt", "file"), ("src", "dir"), ("src/b.rs", "file"))))

    def test_un_link_o_un_file_speciale_rifiuta_l_archivio_anche_lontano_dalle_skill(self):
        self.assertEqual(archivi.classifica(voci(("a.txt", "file"), ("docs/x", "link"))), "archivio_con_link")
        self.assertEqual(archivi.classifica(voci(("dev/null", "altro"))), "archivio_con_link")

    def test_troppi_file_troppo_spacchettato_o_due_cartelle_in_cima_rifiutano(self):
        self.assertEqual(archivi.classifica([("top/f%d" % n, "file", 0) for n in range(archivi.MAX_VOCI + 1)]), "archivio_troppo_vasto")
        self.assertEqual(archivi.classifica([("top/grande", "file", archivi.MAX_SPACCHETTATO + 1)]), "archivio_troppo_vasto")
        self.assertEqual(archivi.classifica([("uno/a", "file", 1), ("due/b", "file", 1)]), "archivio_troppo_vasto")

    def test_ogni_intestazione_conta_sparse_cartelle_con_dati_e_estese_oltre_1MiB_rifiutano(self):
        # Come `scan` in Rust: ogni intestazione conta, PAX comprese.
        tante = [("pax_global_header", "paxglobale", 0)] + [("top/f%d" % n, "estesa", 10) for n in range(archivi.MAX_VOCI + 1)]
        self.assertEqual(archivi.classifica(tante), "archivio_troppo_vasto")
        # Sparse, cartelle con dati, PAX che imposta `size`, percorsi che escono.
        self.assertEqual(archivi.classifica(voci(("s", "sparse"))), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica(voci(("cartella", "dir_dati", 100))), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica(voci(("pax", "paxsize"))), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica([("top/../evil", "insicuro", 3)]), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica(voci(("grossa", "estesa", archivi.MAX_ESTESA + 1))), "archivio_non_sicuro")
        # Un'estesa entro il tetto è normale e non rifiuta.
        self.assertIsNone(archivi.classifica(voci(("a.txt", "file"), ("pax", "estesa", 100))))


class Dati(unittest.TestCase):
    def test_ogni_motivo_scritto_ha_le_due_lingue(self):
        for it, en in archivi.MOTIVI.values():
            self.assertTrue(it and en)


if __name__ == "__main__":
    unittest.main()
