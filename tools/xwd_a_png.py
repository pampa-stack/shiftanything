#!/usr/bin/env python3
"""Da un'immagine `xwd` (`xwd -root` o `xwd -id`) a un PNG, con un ritaglio opzionale (#112). Solo libreria standard.

    xwd_a_png.py ENTRATA.xwd USCITA.png [--ritaglio X Y LARGHEZZA ALTEZZA]

Il PNG esce senza metadati (niente testo, niente profilo colore): le catture si fanno su Linux o nelle VM e si ritagliano sulla sola finestra
(docs/catture-immagini.md). Legge XWD versione 7, ZPixmap, 24 bit di profondità (24 o 32 bit per pixel).
"""

import argparse
import struct
import sys
import zlib


def leggi_xwd(dati: bytes):
    campi = struct.unpack(">25I", dati[:100])
    dimensione_testa, versione, formato, profondita, larghezza, altezza = campi[:6]
    ordine, bit_per_pixel, byte_per_riga, colori = campi[7], campi[11], campi[12], campi[19]
    if versione != 7 or formato != 2 or profondita != 24 or bit_per_pixel not in (24, 32):
        raise ValueError(f"XWD non supportato: versione={versione} formato={formato} profondità={profondita} bpp={bit_per_pixel}")
    pixel = dati[dimensione_testa + colori * 12:]
    if len(pixel) < byte_per_riga * altezza:
        raise ValueError("XWD troncato")
    return larghezza, altezza, bit_per_pixel // 8, ordine == 0, byte_per_riga, pixel


def a_rgb(larghezza, altezza, passo, little, byte_per_riga, pixel, ritaglio):
    x0, y0, w, h = ritaglio or (0, 0, larghezza, altezza)
    if x0 < 0 or y0 < 0 or w <= 0 or h <= 0 or x0 + w > larghezza or y0 + h > altezza:
        raise ValueError(f"ritaglio fuori dall'immagine ({larghezza}×{altezza})")
    righe = []
    for y in range(y0, y0 + h):
        inizio = y * byte_per_riga + x0 * passo
        riga = pixel[inizio:inizio + w * passo]
        rgb = bytearray(w * 3)
        # little endian: B G R (X); big endian: (X) R G B
        ordine = (2, 1, 0) if little else ((1, 2, 3) if passo == 4 else (0, 1, 2))
        for canale in range(3):
            rgb[canale::3] = riga[ordine[canale]::passo]
        righe.append(bytes(rgb))
    return w, h, righe


def scrivi_png(percorso, w, h, righe):
    def pezzo(tipo, corpo):
        return struct.pack(">I", len(corpo)) + tipo + corpo + struct.pack(">I", zlib.crc32(tipo + corpo) & 0xFFFFFFFF)

    grezzo = bytearray()
    prima = bytes(w * 3)
    for riga in righe:
        grezzo += b"\x02" + bytes((a - b) & 255 for a, b in zip(riga, prima))  # filtro «Up»
        prima = riga
    with open(percorso, "wb") as fuori:
        fuori.write(b"\x89PNG\r\n\x1a\n" + pezzo(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                    + pezzo(b"IDAT", zlib.compress(bytes(grezzo), 9)) + pezzo(b"IEND", b""))


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("entrata")
    parser.add_argument("uscita")
    parser.add_argument("--ritaglio", nargs=4, type=int, metavar=("X", "Y", "LARGHEZZA", "ALTEZZA"))
    args = parser.parse_args(argv)
    try:
        with open(args.entrata, "rb") as dentro:
            scrivi_png(args.uscita, *a_rgb(*leggi_xwd(dentro.read()), args.ritaglio))
    except (OSError, ValueError, struct.error) as errore:
        print(f"xwd_a_png: {errore}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
