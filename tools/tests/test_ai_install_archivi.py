"""`tools/ai_install_archivi.py`: le stesse regole di `unpack` in crates/native/src/ai_install_pinned.rs (#578)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import ai_install_archivi as archivi

ROOT = Path(__file__).resolve().parent.parent.parent


def voci(*cose):
    return [("pax_global_header", "altro", 0)] + [("top/" + nome, tipo, 10) for nome, tipo in cose]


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


class Dati(unittest.TestCase):
    def test_ogni_motivo_scritto_ha_le_due_lingue(self):
        for it, en in archivi.MOTIVI.values():
            self.assertTrue(it and en)


if __name__ == "__main__":
    unittest.main()
