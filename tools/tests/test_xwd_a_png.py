"""Offline: la conversione da `xwd` a PNG con ritaglio (tools/xwd_a_png.py), con un'immagine xwd costruita qui."""

import struct
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import controllo_catture as cc  # noqa: E402
import xwd_a_png  # noqa: E402


def xwd(larghezza, altezza, pixel_rgb):
    """XWD 7, ZPixmap, 32 bit per pixel little endian (B, G, R, X); `pixel_rgb(x, y)` dà (r, g, b)."""
    campi = [0] * 25
    campi[0], campi[1], campi[2], campi[3], campi[4], campi[5] = 100, 7, 2, 24, larghezza, altezza
    campi[7], campi[11], campi[12] = 0, 32, larghezza * 4
    corpo = bytearray()
    for y in range(altezza):
        for x in range(larghezza):
            r, g, b = pixel_rgb(x, y)
            corpo += bytes((b, g, r, 0))
    return struct.pack(">25I", *campi) + bytes(corpo)


def decodifica(percorso):
    """Larghezza, altezza e righe RGB di un PNG 8 bit con filtro «Up» come lo scrive il convertitore."""
    dati = Path(percorso).read_bytes()
    larghezza, altezza = struct.unpack(">II", dati[16:24])
    raw = zlib.decompress(dati[dati.index(b"IDAT") + 4:dati.index(b"IEND") - 8])
    lunga = 1 + larghezza * 3
    righe, prima = [], bytes(larghezza * 3)
    for y in range(altezza):
        riga = raw[y * lunga + 1:(y + 1) * lunga]
        prima = bytes((a + b) & 255 for a, b in zip(riga, prima))
        righe.append(prima)
    return larghezza, altezza, righe


class ConversioneTests(unittest.TestCase):
    def test_the_crop_keeps_the_colours_and_the_png_has_no_metadata_and_passes_the_check(self):
        with tempfile.TemporaryDirectory() as cartella:
            entrata, uscita = Path(cartella) / "a.xwd", Path(cartella) / "docs" / "finestra.png"
            uscita.parent.mkdir()
            entrata.write_bytes(xwd(60, 40, lambda x, y: (x * 4 % 256, y * 6 % 256, 200)))
            self.assertEqual(xwd_a_png.main([str(entrata), str(uscita), "--ritaglio", "10", "5", "30", "20"]), 0)
            larghezza, altezza, righe = decodifica(uscita)
            self.assertEqual((larghezza, altezza), (30, 20))
            self.assertEqual(tuple(righe[0][:3]), (10 * 4 % 256, 5 * 6 % 256, 200))
            self.assertEqual(tuple(righe[19][-3:]), (39 * 4 % 256, 24 * 6 % 256, 200))
            leggi = cc.leggi_immagine(uscita.read_bytes())
            self.assertEqual((leggi.problemi, leggi.segni), ([], []))

    def test_a_crop_outside_the_image_or_a_bad_file_fails_with_a_message(self):
        with tempfile.TemporaryDirectory() as cartella:
            entrata = Path(cartella) / "a.xwd"
            entrata.write_bytes(xwd(10, 10, lambda x, y: (0, 0, 0)))
            self.assertEqual(xwd_a_png.main([str(entrata), str(Path(cartella) / "b.png"), "--ritaglio", "5", "5", "10", "10"]), 1)
            entrata.write_bytes(b"non xwd" * 30)
            self.assertEqual(xwd_a_png.main([str(entrata), str(Path(cartella) / "b.png")]), 1)


if __name__ == "__main__":
    unittest.main()
