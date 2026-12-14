"""`tools/ai_install_archivi.py`: le stesse regole di `unpack` in crates/native/src/ai_install_pinned.rs (#578)."""
import gzip
import io
import sys
import tarfile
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
        # Come `scan` in Rust: ogni intestazione conta, PAX comprese. L'archivio ha una
        # sola cartella in cima e un solo file: se le intestazioni non contassero, sarebbe
        # un archivio normale e il test fallirebbe.
        tante = (
            [("top", "dir", 0)]
            + [("top/f%d" % n, "estesa", 10) for n in range(archivi.MAX_VOCI + 1)]
            + [("top/z.txt", "file", 10)]
        )
        self.assertEqual(archivi.classifica(tante), "archivio_troppo_vasto")
        # Sparse, cartelle con dati, PAX che imposta `size`, percorsi che escono.
        self.assertEqual(archivi.classifica(voci(("s", "sparse"))), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica(voci(("cartella", "dir_dati", 100))), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica(voci(("pax", "paxsize"))), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica([("top/../evil", "insicuro", 3)]), "archivio_non_sicuro")
        self.assertEqual(archivi.classifica(voci(("grossa", "estesa", archivi.MAX_ESTESA + 1))), "archivio_non_sicuro")
        # Un'estesa entro il tetto è normale e non rifiuta.
        self.assertIsNone(archivi.classifica(voci(("a.txt", "file"), ("pax", "estesa", 100))))


def _intestazione(nome, tipo, dimensione):
    info = tarfile.TarInfo(nome)
    info.size = dimensione
    info.type = tipo
    info.mtime = 0
    return info.tobuf(tarfile.GNU_FORMAT, "utf-8", "strict")


def _pieno(dati):
    """Contenuto di una voce con il riempimento a 512 byte, come in un tar vero."""
    return dati + bytes(-len(dati) % 512)


def _gzip(*pezzi):
    buf = io.BytesIO()
    with gzip.GzipFile(fileobj=buf, mode="wb") as gz:
        for p in pezzi:
            gz.write(p)
    return buf.getvalue()


def _scansiona(blob):
    with gzip.GzipFile(fileobj=io.BytesIO(blob)) as gz:
        return archivi.scansiona_tar(gz)


def _record_pax(chiave, valore):
    corpo = ("%s=%s\n" % (chiave, valore)).encode()
    n = len(corpo) + len(str(len(corpo) + 1)) + 1
    while True:
        record = ("%d %s=%s\n" % (n, chiave, valore)).encode()
        if len(record) == n:
            return record
        n = len(record)


class Scansiona(unittest.TestCase):
    def test_un_archivio_normale_si_legge_dai_byte_veri(self):
        buf = io.BytesIO()
        with tarfile.open(fileobj=buf, mode="w:gz", format=tarfile.PAX_FORMAT) as tar:
            for nome, dirs, corpo in [("top", True, b""), ("top/a.txt", False, b"x" * 100), ("top/src", True, b""), ("top/src/b.rs", False, b"fn main(){}")]:
                info = tarfile.TarInfo(nome)
                info.mtime = 0
                if dirs:
                    info.type = tarfile.DIRTYPE
                else:
                    info.type = tarfile.REGTYPE
                    info.size = len(corpo)
                tar.addfile(info, None if dirs else io.BytesIO(corpo))
        voci = _scansiona(buf.getvalue())
        self.assertIsNone(archivi.classifica(voci))
        per_tipo = {}
        for nome, tipo, dimensione in voci:
            per_tipo.setdefault(tipo, []).append((nome, dimensione))
        self.assertEqual(sorted(n for n, _ in per_tipo["file"]), ["top/a.txt", "top/src/b.rs"])
        self.assertEqual(per_tipo["file"][0][1], 100)

    def test_un_nome_lungo_gnu_si_risolve_dai_byte_veri(self):
        lungo = "top/" + "n" * 150
        blob = _gzip(_intestazione("././@LongLink", tarfile.GNUTYPE_LONGNAME, len(lungo) + 1), _pieno(lungo.encode() + b"\0"), _intestazione(lungo, tarfile.REGTYPE, 3), _pieno(b"abc"), bytes(1024))
        voci = _scansiona(blob)
        self.assertIn((lungo, "file", 3), voci)
        self.assertIsNone(archivi.classifica(voci))

    def test_un_intestazione_estesa_oltre_1MiB_si_rifiuta_senza_leggere(self):
        # 4 GiB annunciati: con `gz.read(resto)` sarebbe un MemoryError, qui si decide.
        blob = _gzip(_intestazione("top/pax", tarfile.XHDTYPE, 4 * 1024**3), bytes(1024))
        voci = _scansiona(blob)
        self.assertEqual(archivi.classifica(voci), "archivio_non_sicuro")

    def test_un_file_enorme_si_rifiuta_senza_leggere(self):
        blob = _gzip(_intestazione("top/grande.bin", tarfile.REGTYPE, 8 * 1024**3), bytes(1024))
        voci = _scansiona(blob)
        self.assertEqual(archivi.classifica(voci), "archivio_troppo_vasto")

    def test_una_chiave_pax_size_si_rifiuta(self):
        pax = _record_pax("path", "top/vero.txt") + _record_pax("size", "999")
        blob = _gzip(_intestazione("top/pax", tarfile.XHDTYPE, len(pax)), _pieno(pax), _intestazione("top/finto.txt", tarfile.REGTYPE, 1), _pieno(b"x"), bytes(1024))
        voci = _scansiona(blob)
        self.assertTrue(any(t == "paxsize" for _, t, _ in voci))
        self.assertEqual(archivi.classifica(voci), "archivio_non_sicuro")

    def test_un_override_pax_path_si_risolve_dai_byte_veri(self):
        pax = _record_pax("path", "top/vero.txt")
        blob = _gzip(_intestazione("top/pax", tarfile.XHDTYPE, len(pax)), _pieno(pax), _intestazione("top/finto.txt", tarfile.REGTYPE, 1), _pieno(b"x"), bytes(1024))
        voci = _scansiona(blob)
        self.assertIn(("top/vero.txt", "file", 1), voci)
        self.assertIsNone(archivi.classifica(voci))

    def test_una_voce_sparse_si_rifiuta_dai_byte_veri(self):
        blob = _gzip(_intestazione("top/sparso", tarfile.GNUTYPE_SPARSE, 10), _pieno(b"x" * 10), bytes(1024))
        voci = _scansiona(blob)
        self.assertIn(("top/sparso", "sparse", 10), voci)
        self.assertEqual(archivi.classifica(voci), "archivio_non_sicuro")


class Dati(unittest.TestCase):
    def test_ogni_motivo_scritto_ha_le_due_lingue(self):
        for it, en in archivi.MOTIVI.values():
            self.assertTrue(it and en)


if __name__ == "__main__":
    unittest.main()
