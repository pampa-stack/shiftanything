"""Offline: il controllo delle catture (#108) con immagini di prova costruite qui, mai catture vere di nessuno schermo.

Le immagini sono PNG a 1 bit di tutto zero (pesano poco a qualunque dimensione), JPEG e WebP con la sola intestazione.
I «segni di macOS» sono byte che imitano quelli che scrive `screencapture` (profilo colore Display P3 di Apple, commento EXIF
«Screenshot», XMP), scritti a mano in questo file.
"""

import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)

import controllo_catture as cc  # noqa: E402

GIT = ["git", "-c", "user.name=prova", "-c", "user.email=prova@example.invalid", "-c", "commit.gpgsign=false"]


def chunk(tipo: bytes, corpo: bytes) -> bytes:
    return struct.pack(">I", len(corpo)) + tipo + corpo + struct.pack(">I", zlib.crc32(tipo + corpo) & 0xFFFFFFFF)


def png(larghezza=1000, altezza=700, extra=(), iccp=None, finale=True) -> bytes:
    """Un PNG valido a 1 bit, tutto nero. `extra` sono chunk già fatti, messi prima dei dati; `iccp` = (nome, profilo)."""
    riga = 1 + (larghezza + 7) // 8
    corpo = [chunk(b"IHDR", struct.pack(">IIBBBBB", larghezza, altezza, 1, 0, 0, 0, 0))]
    if iccp:
        corpo.append(chunk(b"iCCP", iccp[0].encode() + b"\0\0" + zlib.compress(iccp[1])))
    corpo += list(extra)
    corpo.append(chunk(b"IDAT", zlib.compress(b"\0" * (riga * altezza), 9)))
    if finale:
        corpo.append(chunk(b"IEND", b""))
    return b"\x89PNG\r\n\x1a\n" + b"".join(corpo)


def png_con_pallini(larghezza=900, altezza=600, centri_y=(22, 22, 22), passo=40, raggio=12) -> bytes:
    """Un PNG RGB con tre cerchi rosso, giallo e verde in alto a sinistra, come i pulsanti di una finestra macOS."""
    colori = ((255, 95, 87), (254, 188, 46), (40, 200, 64))
    righe = []
    for y in range(altezza):
        riga = bytearray([245, 245, 245] * larghezza)
        for numero, colore in enumerate(colori):
            cx, cy = 30 + numero * passo, centri_y[numero]
            for x in range(max(cx - raggio, 0), cx + raggio + 1):
                if (x - cx) ** 2 + (y - cy) ** 2 <= raggio**2:
                    riga[x * 3:x * 3 + 3] = bytes(colore)
        righe.append(b"\0" + bytes(riga))
    testa = chunk(b"IHDR", struct.pack(">IIBBBBB", larghezza, altezza, 8, 2, 0, 0, 0))
    return b"\x89PNG\r\n\x1a\n" + testa + chunk(b"IDAT", zlib.compress(b"".join(righe), 6)) + chunk(b"IEND", b"")


def png_a_tavolozza(larghezza=900, altezza=600) -> bytes:
    """Come `png_con_pallini` ma a 8 bit con tavolozza (come lo salvano pngquant e TinyPNG)."""
    tavolozza = bytes((245, 245, 245) + (255, 95, 87) + (254, 188, 46) + (40, 200, 64))
    righe = []
    for y in range(altezza):
        riga = bytearray(larghezza)
        for numero in range(3):
            cx, cy = 30 + numero * 40, 22
            for x in range(cx - 12, cx + 13):
                if (x - cx) ** 2 + (y - cy) ** 2 <= 144:
                    riga[x] = 1 + numero
        righe.append(b"\0" + bytes(riga))
    testa = chunk(b"IHDR", struct.pack(">IIBBBBB", larghezza, altezza, 8, 3, 0, 0, 0))
    return b"\x89PNG\r\n\x1a\n" + testa + chunk(b"PLTE", tavolozza) + chunk(b"IDAT", zlib.compress(b"".join(righe), 6)) + chunk(b"IEND", b"")


def profilo(costruttore=b"appl", piattaforma=b"APPL", descrizione=b"Display P3") -> bytes:
    testa = bytearray(128)
    testa[4:8], testa[40:44], testa[48:52] = costruttore, piattaforma, costruttore
    testa[36:40] = b"acsp"
    return bytes(testa) + descrizione


def jpeg(larghezza=1000, altezza=700, segmenti=()) -> bytes:
    sof = b"\xff\xc0" + struct.pack(">HBHHB", 11, 8, altezza, larghezza, 1) + b"\x01\x11\x00"
    corpo = b"".join(b"\xff" + bytes([marcatore]) + struct.pack(">H", len(dati) + 2) + dati for marcatore, dati in segmenti)
    return b"\xff\xd8" + corpo + sof + b"\xff\xda\x00\x02" + b"\x00" * 8 + b"\xff\xd9"


def webp(larghezza=1000, altezza=700, chunks=()) -> bytes:
    vp8x = b"\x00\x00\x00\x00" + (larghezza - 1).to_bytes(3, "little") + (altezza - 1).to_bytes(3, "little")
    pezzi = [(b"VP8X", vp8x), *chunks]
    corpo = b"WEBP" + b"".join(t + struct.pack("<I", len(d)) + d + (b"\0" if len(d) & 1 else b"") for t, d in pezzi)
    return b"RIFF" + struct.pack("<I", len(corpo)) + corpo


def regole(trovate) -> set:
    return {t.regola for t in trovate}


class ClassificaTests(unittest.TestCase):
    def test_a_full_screen_png_is_refused(self):
        for misura in ((1440, 900), (1280, 800), (1920, 1080)):
            trovate = cc.classifica("docs/verification/x/uno.png", png(*misura))
            self.assertEqual(regole(trovate), {"schermo"}, misura)

    def test_the_size_of_a_mac_screen_is_refused_as_macos_not_as_something_provenance_can_excuse(self):
        for misura in ((2940, 1912), (3024, 1964), (1512, 982)):
            self.assertEqual(regole(cc.classifica("docs/verification/x/uno.png", png(*misura))), {"macos"}, misura)

    def test_a_cropped_window_passes(self):
        self.assertEqual(cc.classifica("docs/verification/x/finestra.png", png(1333, 777)), [])

    def test_the_width_of_a_screen_is_enough_to_refuse(self):
        trovate = cc.classifica("docs/screenshots/stretta.png", png(1440, 733))
        self.assertEqual(regole(trovate), {"schermo"})

    def test_an_image_in_the_list_passes_but_only_that_image(self):
        immagine = png(1440, 900)
        elenco = cc.Elenco(scusate={hashlib.sha256(immagine).hexdigest(): {"schermo"}})
        self.assertEqual(cc.classifica("docs/verification/x/vm.png", immagine, elenco), [])
        self.assertEqual(regole(cc.classifica("docs/verification/x/vm.png", png(1440, 900, extra=[chunk(b"tEXt", b"a\0b")]), elenco)), {"schermo"})

    def test_a_new_image_with_the_same_size_as_a_listed_one_but_other_bytes_is_still_refused(self):
        elencata = png(1440, 900)
        elenco = cc.Elenco(scusate={hashlib.sha256(elencata).hexdigest(): {"schermo"}})
        nuova = png(1440, 900, extra=[chunk(b"tEXt", b"Comment\0un'altra cattura")])
        self.assertNotEqual(hashlib.sha256(elencata).digest(), hashlib.sha256(nuova).digest())
        self.assertEqual(cc.classifica("docs/verification/x/a.png", elencata, elenco), [])
        self.assertEqual(regole(cc.classifica("docs/verification/x/nuova.png", nuova, elenco)), {"schermo"})

    def test_the_list_never_hides_the_signs_of_a_mac(self):
        immagine = png(1440, 900, iccp=("Display P3", profilo()))
        elenco = cc.Elenco(scusate={hashlib.sha256(immagine).hexdigest(): {"schermo"}})
        self.assertEqual(regole(cc.classifica("docs/verification/x/vm.png", immagine, elenco)), {"macos"})

    def test_a_macos_screenshot_name_or_a_mac_screen_size_is_refused_even_in_third_party_folders(self):
        self.assertEqual(regole(cc.classifica("crates/core/tests/fixtures/Screenshot 2026-11-29 at 10.21.33.png", png(1111, 650))), {"nome"})
        self.assertEqual(regole(cc.classifica("assets/x.png", png(2940, 1912))), {"macos"})
        self.assertEqual(cc.classifica("assets/loop-macos-logo.png", png(128, 128)), [])

    def test_third_party_media_folders_are_not_checked_except_for_a_full_screen_image_with_signs_of_macos(self):
        self.assertEqual(cc.classifica("assets/catalog-media/x.png", png(1111, 650, iccp=("Display P3", profilo()))), [])
        self.assertEqual(cc.classifica("assets/catalog-media/x.png", png(1440, 900)), [])
        self.assertEqual(regole(cc.classifica("assets/catalog-media/x.png", png(1440, 900, iccp=("Display P3", profilo())))), {"macos"})

    def test_a_png_with_the_display_p3_profile_of_apple_is_refused_even_when_cropped(self):
        trovate = cc.classifica("docs/verification/x/finestra.png", png(1111, 650, iccp=("Display P3", profilo())))
        self.assertEqual(regole(trovate), {"macos"})

    def test_a_profile_called_icc_profile_is_refused(self):
        trovate = cc.classifica("docs/verification/x/a.png", png(1111, 650, iccp=("ICC Profile", profilo(b"\0\0\0\0", b"\0\0\0\0", b"x"))))
        self.assertEqual(regole(trovate), {"macos"})

    def test_a_srgb_profile_that_is_not_from_apple_passes_even_with_the_apple_platform_code(self):
        # lcms, su Linux, scrive la piattaforma APPL: da sola non è un segno di macOS
        self.assertEqual(cc.classifica("docs/verification/x/a.png", png(1111, 650, iccp=("sRGB IEC61966-2.1", profilo(b"lcms", b"APPL", b"sRGB")))), [])

    def test_the_three_window_buttons_of_macos_are_found_even_without_metadata(self):
        trovate = cc.classifica("docs/verification/x/finestra.png", png_con_pallini())
        self.assertEqual(regole(trovate), {"macos"})
        self.assertIn("pallini", trovate[0].motivo)

    def test_a_few_stray_pixels_of_the_same_colours_do_not_hide_the_window_buttons(self):
        # nel Terminal di un Mac c'è testo verde e rosso accanto ai pallini: le macchie estranee non annullano il riconoscimento
        immagine = png_con_pallini()
        dati = zlib.decompress(immagine[immagine.index(b"IDAT") + 4:immagine.index(b"IEND") - 8])
        riga = 1 + 900 * 3
        modificati = bytearray(dati)
        for x in range(150, 160):
            for y in range(46, 52):
                modificati[y * riga + 1 + x * 3:y * riga + 4 + x * 3] = bytes((40, 200, 64))
        testa = immagine[:immagine.index(b"IDAT") - 4]
        trovate = cc.classifica("docs/x/a.png", testa + chunk(b"IDAT", zlib.compress(bytes(modificati))) + chunk(b"IEND", b""))
        self.assertEqual(regole(trovate), {"macos"})

    def test_the_window_buttons_are_found_in_a_palette_png_too(self):
        self.assertEqual(regole(cc.classifica("docs/x/a.png", png_a_tavolozza())), {"macos"})

    def test_a_declared_huge_width_does_not_make_the_check_allocate_gigabytes(self):
        larghezza = 1 << 21
        testa = chunk(b"IHDR", struct.pack(">IIBBBBB", larghezza, 64, 8, 2, 0, 0, 0))
        compressore = zlib.compressobj(9)
        riga = b"\0" * (1 + larghezza * 3)
        idat = b"".join(compressore.compress(riga) for _ in range(64)) + compressore.flush()
        bomba = b"\x89PNG\r\n\x1a\n" + testa + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
        inizio = time.monotonic()
        cc.classifica("docs/x/a.png", bomba)
        self.assertLess(time.monotonic() - inizio, 10)

    def test_three_coloured_dots_that_are_not_a_row_of_window_buttons_pass(self):
        self.assertEqual(cc.classifica("docs/verification/x/a.png", png_con_pallini(centri_y=(22, 60, 22))), [])
        self.assertEqual(cc.classifica("docs/verification/x/a.png", png_con_pallini(passo=3, raggio=1)), [])
        self.assertEqual(cc.classifica("docs/verification/x/a.png", png(900, 600)), [])

    def test_the_exif_screenshot_comment_and_apple_xmp_are_refused(self):
        exif = chunk(b"eXIf", b"MM\x00*" + b"\x00" * 20 + b"ASCII\0\0\0Screenshot")
        self.assertEqual(regole(cc.classifica("docs/a.png", png(1111, 650, extra=[exif]))), {"macos"})
        xmp = chunk(b"iTXt", b"XML:com.adobe.xmp\0\0\0\0\0" + b"<x:xmpmeta><exif:UserComment>macOS</exif:UserComment></x:xmpmeta>")
        self.assertEqual(regole(cc.classifica("docs/a.png", png(1111, 650, extra=[xmp]))), {"macos"})

    def test_compressed_text_chunks_are_read_too(self):
        ztxt = chunk(b"zTXt", b"Comment\0\0" + zlib.compress(b"made by com.apple.screencapture"))
        self.assertEqual(regole(cc.classifica("docs/a.png", png(1111, 650, extra=[ztxt]))), {"macos"})
        itxt = chunk(b"iTXt", b"Comment\0\x01\0\0\0" + zlib.compress(b"CoreGraphics"))
        self.assertEqual(regole(cc.classifica("docs/a.png", png(1111, 650, extra=[itxt]))), {"macos"})

    def test_plain_text_metadata_from_linux_tools_passes(self):
        texts = [chunk(b"tEXt", b"date:create\x002026-11-29T10:00:00+00:00"), chunk(b"tEXt", b"Software\0Xvfb capture")]
        self.assertEqual(cc.classifica("docs/a.png", png(1111, 650, extra=texts)), [])

    def test_names_that_macos_gives_or_that_say_mac_are_refused(self):
        for percorso in ("docs/verification/x/Screenshot 2026-11-29 at 10.21.33.png", "docs/verification/x/Schermata 2026-11-29 alle 10.21.33.png",
                         "docs/verification/mac-testo/a.png", "docs/verification/x/macos_catalogo.png", "docs/x/Darwin-vista.png"):
            self.assertEqual(regole(cc.classifica(percorso, png(1111, 650))), {"nome"}, percorso)
        for percorso in ("docs/verification/x/macchina-lenta.png", "docs/verification/x/imac-non-nostro.png", "docs/x/screenshot-finestra.png"):
            self.assertEqual(cc.classifica(percorso, png(1111, 650)), [], percorso)

    def test_what_cannot_be_read_is_reported_and_never_passed_in_silence(self):
        troncato = png(1111, 650, finale=False)[:-30]
        casi = {"troncato.png": troncato, "rotto.png": b"\x89PNG\r\n\x1a\nnon un png", "testo.png": b"ciao", "vuoto.png": b"",
                "mappa.bmp": b"BM" + b"\0" * 60, "foto.heic": b"\0\0\0\x18ftypheic" + b"\0" * 20, "foto.jpg": b"\xff\xd8\xff\xe0\x00\x02"}
        for nome, dati in casi.items():
            self.assertIn("sconosciuta", regole(cc.classifica(f"docs/x/{nome}", dati)), nome)

    def test_text_that_only_looks_like_a_signature_is_not_an_image(self):
        for dati in (b"BMI,eta\n1,2\n", b"BMW is a car", b"\xff\x0a text"):
            self.assertEqual(cc.classifica("docs/x/dati.csv", dati), [])

    def test_linux_tools_that_say_screenshot_or_words_that_contain_apple_are_not_macos(self):
        testi = [chunk(b"tEXt", b"Software\0gnome-screenshot"), chunk(b"tEXt", b"Title\0Screenshot from 2026-11-29 10-00-00"),
                 chunk(b"tEXt", b"Comment\0pineapple and quartz countertop")]
        self.assertEqual(cc.classifica("docs/x/a.png", png(1111, 650, extra=testi)), [])
        self.assertEqual(regole(cc.classifica("docs/x/a.png", png(1111, 650, extra=[chunk(b"tEXt", b"Make\0Apple")]))), {"macos"})

    def test_a_wide_and_low_banner_with_the_width_of_a_screen_is_not_a_screen(self):
        self.assertEqual(cc.classifica("docs/x/banner.png", png(1280, 640)), [])
        self.assertEqual(regole(cc.classifica("docs/x/quasi-schermo.png", png(1280, 700))), {"schermo"})

    def test_an_extension_that_lies_is_reported(self):
        self.assertIn("sconosciuta", regole(cc.classifica("docs/x/a.jpg", png(1111, 650))))

    def test_an_image_renamed_to_a_text_file_is_still_classified(self):
        self.assertEqual(regole(cc.classifica("docs/x/nota.txt", png(1440, 900))), {"schermo"})
        self.assertEqual(cc.classifica("docs/x/nota.txt", b"solo testo"), [])

    def test_many_small_compressed_chunks_share_one_budget_per_file(self):
        pezzi = [chunk(b"zTXt", b"k\0\0" + zlib.compress(b"a" * (1 << 20))) for _ in range(6)]
        self.assertIn("sconosciuta", regole(cc.classifica("docs/x/a.png", png(1111, 650, extra=pezzi))))
        self.assertEqual(cc.classifica("docs/x/a.png", png(1111, 650, extra=pezzi[:2])), [])

    def test_a_video_or_an_svg_with_a_picture_inside_is_reported(self):
        self.assertIn("sconosciuta", regole(cc.classifica("docs/x/prova.mov", b"\0\0\0\x14ftypqt  ")))
        self.assertIn("sconosciuta", regole(cc.classifica("docs/x/a.svg", b"<svg><image href='data:image/png;base64,AAAA'/></svg>")))
        self.assertEqual(cc.classifica("docs/x/a.svg", b"<svg><circle r='4'/></svg>"), [])

    def test_a_decompression_bomb_in_the_profile_is_reported_without_hanging(self):
        bomba = png(1111, 650, iccp=("sRGB", b"\0" * (200 << 20)))
        inizio = time.monotonic()
        trovate = cc.classifica("docs/x/a.png", bomba)
        self.assertIn("sconosciuta", regole(trovate))
        self.assertLess(time.monotonic() - inizio, 20)

    def test_jpeg_sizes_exif_and_icc_in_several_segments(self):
        self.assertEqual(regole(cc.classifica("docs/x/a.jpg", jpeg(1440, 900))), {"schermo"})
        self.assertEqual(cc.classifica("docs/x/a.jpg", jpeg(1111, 650)), [])
        exif = jpeg(1111, 650, [(0xE1, b"Exif\0\0MM\0*" + b"Apple\0")])
        self.assertEqual(regole(cc.classifica("docs/x/a.jpeg", exif)), {"macos"})
        p = profilo()
        due_pezzi = jpeg(1111, 650, [(0xE2, b"ICC_PROFILE\0\x01\x02" + p[:100]), (0xE2, b"ICC_PROFILE\0\x02\x02" + p[100:])])
        self.assertEqual(regole(cc.classifica("docs/x/a.jpg", due_pezzi)), {"macos"})

    def test_webp_sizes_and_apple_profile(self):
        self.assertEqual(regole(cc.classifica("docs/x/a.webp", webp(1440, 900))), {"schermo"})
        self.assertEqual(cc.classifica("docs/x/a.webp", webp(1111, 650)), [])
        con_icc = webp(1111, 650, [(b"ICCP", profilo())])
        self.assertEqual(regole(cc.classifica("docs/x/a.webp", con_icc)), {"macos"})
        self.assertIn("sconosciuta", regole(cc.classifica("docs/x/a.webp", webp(1111, 650)[:-3] + b"")))

    def test_garbage_never_raises(self):
        for dati in (b"\x89PNG\r\n\x1a\n" + os.urandom(300), b"\xff\xd8\xff" + os.urandom(300), b"RIFF\0\0\0\0WEBP" + os.urandom(300), b"GIF89a" + os.urandom(5)):
            cc.classifica("docs/x/a.png", dati)


def voce(immagine: bytes, macchina="linux", cattura="finestra", come="Xvfb, profilo isolato, ritaglio della sola finestra") -> dict:
    return {"file": "x.png", "sha256": hashlib.sha256(immagine).hexdigest(), "macchina": macchina, "cattura": cattura, "come": come}


class ProvenienzaTests(unittest.TestCase):
    """Una misura da schermo passa se la provenienza dice Linux o VM e finestra sola; i segni di macOS bloccano sempre."""

    def setUp(self):
        self.cartella = tempfile.TemporaryDirectory()
        self.addCleanup(self.cartella.cleanup)
        self.radice = Path(self.cartella.name)

    def con(self, immagine: bytes, *voci, dove="docs/verification/p", percorso="docs/verification/p/x.png"):
        (self.radice / dove).mkdir(parents=True, exist_ok=True)
        (self.radice / dove / cc.FILE_PROVENIENZA).write_text(json.dumps({"catture": list(voci)}), encoding="utf-8")
        return cc.classifica(percorso, immagine, provenienza=cc.ProvenienzaAlbero(self.radice))

    def test_a_screen_size_image_without_provenance_is_refused_and_with_it_passes(self):
        immagine = png(1440, 900)
        self.assertEqual(regole(cc.classifica("docs/verification/p/x.png", immagine, provenienza=cc.ProvenienzaAlbero(self.radice))), {"schermo"})
        self.assertEqual(self.con(immagine, voce(immagine)), [])
        self.assertEqual(self.con(immagine, voce(immagine, macchina="vm-windows")), [])

    def test_the_provenance_of_a_folder_above_counts(self):
        immagine = png(1440, 900)
        self.assertEqual(self.con(immagine, voce(immagine), dove="docs", percorso="docs/verification/p/x.png"), [])

    def test_provenance_that_does_not_say_linux_or_vm_and_only_the_window_does_not_count(self):
        immagine = png(1440, 900)
        for sbagliata in (voce(immagine, macchina="mac"), voce(immagine, macchina="macos"), voce(immagine, cattura="schermo"),
                          voce(immagine, come="boh"), voce(png(1440, 901)), {**voce(immagine), "sha256": "xyz"}):
            self.assertEqual(regole(self.con(immagine, sbagliata)), {"schermo"}, sbagliata)

    def test_the_signs_of_macos_are_refused_even_with_provenance(self):
        for immagine in (png(1111, 650, iccp=("Display P3", profilo())), png_con_pallini(), png(2940, 1912), png(1440, 900, iccp=("Display P3", profilo()))):
            trovate = self.con(immagine, voce(immagine))
            self.assertIn("macos", regole(trovate))

    def test_a_name_from_a_mac_is_refused_even_with_provenance(self):
        immagine = png(1440, 900)
        trovate = self.con(immagine, voce(immagine), percorso="docs/verification/p/macos-x.png")
        self.assertEqual(regole(trovate), {"nome"})


class ElencoTests(unittest.TestCase):
    def carica(self, gruppi):
        with tempfile.TemporaryDirectory() as cartella:
            percorso = Path(cartella) / "eccezioni.json"
            percorso.write_text(json.dumps({"gruppi": gruppi}), encoding="utf-8")
            return cc.carica_elenco(percorso)

    def test_a_valid_group_is_read(self):
        sha = "a" * 64
        elenco = self.carica([{"motivo": "VM Windows 1280x800 senza dati personali", "file": {"docs/x.png": sha}}])
        self.assertEqual(elenco.scusate[sha], {"schermo"})

    def test_a_group_without_a_reason_or_with_a_bad_hash_is_refused(self):
        for gruppo in ({"file": {"a.png": "a" * 64}}, {"motivo": "corto", "file": {"a.png": "a" * 64}},
                       {"motivo": "motivo abbastanza lungo", "file": {"a.png": "xyz"}}, {"motivo": "motivo abbastanza lungo", "file": {}}):
            with self.assertRaises(cc.ElencoNonValido):
                self.carica([gruppo])

    def test_the_name_rule_is_never_excused_and_macos_only_for_third_party_art_with_a_source(self):
        base = {"motivo": "motivo abbastanza lungo", "file": {"a.png": "a" * 64}}
        for regola in ("nome", "inventata"):
            with self.assertRaises(cc.ElencoNonValido):
                self.carica([{**base, "regole": [regola]}])
        with self.assertRaises(cc.ElencoNonValido):
            self.carica([{**base, "regole": ["macos"]}])
        with self.assertRaises(cc.ElencoNonValido):
            self.carica([{**base, "regole": ["macos"], "terze": True}])
        elenco = self.carica([{**base, "regole": ["macos"], "terze": True, "fonte": "https://example.invalid/icona.png"}])
        self.assertEqual(elenco.scusate["a" * 64], {"macos"})

    def test_the_list_of_the_repository_is_valid_and_does_not_grow(self):
        # L'elenco per SHA-256 vale solo per le immagini che c'erano prima del controllo (#108). Una cattura nuova con la misura di uno
        # schermo passa con la provenienza (media-provenance.json), non con una riga qui: chi allarga l'elenco deve cambiare questo numero in revisione.
        elenco = cc.carica_elenco(cc.ELENCO)
        self.assertLessEqual(len(elenco.scusate), 614)  # SHA-256 distinti (665 voci: alcune immagini compaiono con più nomi)


class TreeAndPushTests(unittest.TestCase):
    def setUp(self):
        self.cartella = tempfile.TemporaryDirectory()
        self.addCleanup(self.cartella.cleanup)
        self.radice = Path(self.cartella.name)

    def scrivi(self, base: Path, percorso: str, dati: bytes) -> None:
        (base / percorso).parent.mkdir(parents=True, exist_ok=True)
        (base / percorso).write_bytes(dati)

    def test_the_tree_scan_finds_the_bad_image_and_skips_the_rest(self):
        self.scrivi(self.radice, "docs/verification/a/intero.png", png(2940, 1912))
        self.scrivi(self.radice, "docs/verification/a/finestra.png", png(1111, 650))
        self.scrivi(self.radice, "docs/verification/a/travestito.dat", png(2940, 1912))
        self.scrivi(self.radice, "target/debug/x.png", png(2940, 1912))
        trovate = cc.scansiona_albero(self.radice, cc.Elenco())
        self.assertEqual(sorted(t.percorso for t in trovate), ["docs/verification/a/intero.png", "docs/verification/a/travestito.dat"])

    def test_the_tree_scan_skips_only_the_work_folder_of_the_explanations(self):
        self.scrivi(self.radice, "ee/lavoro/app/repo/anteprima.png", png(2940, 1912))
        self.scrivi(self.radice, "ee/spiegazioni/anteprima.png", png(2940, 1912))
        self.scrivi(self.radice, "altro/ee/lavoro/anteprima.png", png(2940, 1912))
        trovate = cc.scansiona_albero(self.radice, cc.Elenco())
        self.assertEqual(sorted(t.percorso for t in trovate), ["altro/ee/lavoro/anteprima.png", "ee/spiegazioni/anteprima.png"])

    def git(self, cartella: Path, *argomenti: str) -> str:
        return subprocess.run([*GIT, "-C", str(cartella), *argomenti], check=True, capture_output=True, text=True).stdout.strip()

    def repo_con_remoto(self):
        remoto, copia = self.radice / "remoto.git", self.radice / "copia"
        subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(remoto)], check=True)
        self.git(self.radice, "clone", "-q", str(remoto), str(copia))
        self.git(copia, "checkout", "-q", "-b", "main")
        (copia / "tools" / "hooks").mkdir(parents=True)
        for nome in ("controllo_catture.py", "installa-hook-catture.sh", "hooks/pre-push"):
            shutil.copy(ROOT / "tools" / nome, copia / "tools" / nome)
        self.scrivi(copia, "tools/catture-eccezioni.json", b'{"gruppi": []}')
        self.scrivi(copia, "README.md", b"prova\n")
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "inizio")
        self.git(copia, "push", "-q", "origin", "main")
        return copia

    def installa(self, copia: Path, *argomenti: str):
        return subprocess.run(["bash", str(copia / "tools" / "installa-hook-catture.sh"), *argomenti], cwd=copia, capture_output=True, text=True, check=False)

    def spingi(self, copia: Path, *argomenti: str):
        return subprocess.run([*GIT, "-C", str(copia), "push", "-q", *argomenti], capture_output=True, text=True, check=False)

    def test_the_installed_hook_stops_a_push_with_a_full_screen_image_and_lets_a_cropped_one_through(self):
        copia = self.repo_con_remoto()
        self.assertEqual(self.installa(copia).returncode, 0)
        self.git(copia, "checkout", "-q", "-b", "f/prova")
        self.scrivi(copia, "docs/verification/p/finestra.png", png(1111, 650))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "ritagliata")
        ok = self.spingi(copia, "origin", "f/prova")
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.scrivi(copia, "docs/verification/p/intera.png", png(2940, 1912))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "intera")
        fermo = self.spingi(copia, "origin", "f/prova")
        self.assertNotEqual(fermo.returncode, 0)
        self.assertIn("docs/verification/p/intera.png", fermo.stderr)
        self.assertIn("schermo", fermo.stderr)
        remoti = self.git(copia, "ls-remote", "origin", "f/prova").split()[0]
        self.assertNotEqual(remoti, self.git(copia, "rev-parse", "HEAD"))

    def test_an_image_added_and_removed_in_later_commits_still_stops_the_push(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        self.git(copia, "checkout", "-q", "-b", "f/storia")
        self.scrivi(copia, "docs/verification/p/intera.png", png(2940, 1912))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "intera")
        self.git(copia, "rm", "-q", "docs/verification/p/intera.png")
        self.git(copia, "commit", "-q", "-m", "tolta")
        fermo = self.spingi(copia, "origin", "f/storia")
        self.assertNotEqual(fermo.returncode, 0)
        self.assertIn("intera.png", fermo.stderr)

    def test_what_the_remote_already_has_is_not_checked_again(self):
        copia = self.repo_con_remoto()
        self.git(copia, "checkout", "-q", "-b", "f/vecchia")
        self.scrivi(copia, "docs/verification/p/intera.png", png(2940, 1912))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "intera, spinta senza hook")
        self.assertEqual(self.spingi(copia, "origin", "f/vecchia").returncode, 0)
        self.installa(copia)
        self.scrivi(copia, "docs/verification/p/finestra.png", png(1111, 650))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "ritagliata")
        self.assertEqual(self.spingi(copia, "origin", "f/vecchia").returncode, 0)

    def test_a_new_branch_is_checked_against_the_remote_branches_it_knows(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        self.git(copia, "checkout", "-q", "-b", "f/nuovo")
        self.scrivi(copia, "docs/verification/p/macos-catalogo.png", png(1111, 650))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "nome da Mac")
        fermo = self.spingi(copia, "origin", "f/nuovo")
        self.assertNotEqual(fermo.returncode, 0)
        self.assertIn("nome", fermo.stderr)

    def test_deleting_a_branch_and_pushing_a_tag_do_not_trip_the_hook(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        self.git(copia, "checkout", "-q", "-b", "f/da-cancellare")
        self.assertEqual(self.spingi(copia, "origin", "f/da-cancellare").returncode, 0)
        self.assertEqual(self.spingi(copia, "origin", "--delete", "f/da-cancellare").returncode, 0)

    def test_a_screen_size_image_passes_the_push_when_its_provenance_is_in_the_same_commit_or_before_but_not_after(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        self.git(copia, "checkout", "-q", "-b", "f/prove")
        immagine = png(1440, 900)
        dopo = {"catture": [voce(immagine)]}
        self.scrivi(copia, "docs/verification/p/x.png", immagine)
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "immagine senza provenienza")
        self.scrivi(copia, "docs/verification/p/media-provenance.json", json.dumps(dopo).encode())
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "provenienza dopo")
        self.assertNotEqual(self.spingi(copia, "origin", "f/prove").returncode, 0)
        # stessa immagine e provenienza nello stesso commit
        self.git(copia, "checkout", "-q", "-b", "f/prove2", "main")
        self.scrivi(copia, "docs/verification/p/x.png", immagine)
        self.scrivi(copia, "docs/verification/p/media-provenance.json", json.dumps(dopo).encode())
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "immagine e provenienza")
        ok = self.spingi(copia, "origin", "f/prove2")
        self.assertEqual(ok.returncode, 0, ok.stderr)

    def test_after_a_rebase_onto_a_newer_base_the_commits_of_the_base_are_not_checked_again(self):
        copia = self.repo_con_remoto()
        self.git(copia, "checkout", "-q", "-b", "f/x")
        self.scrivi(copia, "docs/verification/p/finestra.png", png(1111, 650))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "mia")
        self.assertEqual(self.spingi(copia, "origin", "f/x").returncode, 0)
        self.installa(copia)
        # un altro mette sul ramo principale un'immagine a schermo intero (senza hook), poi f/x si rifonda sopra
        self.git(copia, "checkout", "-q", "main")
        self.scrivi(copia, "docs/verification/q/altrui.png", png(1440, 900))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "di un altro, senza hook")
        self.git(copia, "push", "-q", "--no-verify", "origin", "main")
        self.git(copia, "checkout", "-q", "f/x")
        self.git(copia, "rebase", "-q", "main")
        forzato = self.spingi(copia, "--force", "origin", "f/x")
        self.assertEqual(forzato.returncode, 0, forzato.stderr)

    def test_a_path_that_looks_like_git_metadata_does_not_confuse_the_listing(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        self.git(copia, "checkout", "-q", "-b", "f/strano")
        self.scrivi(copia, "docs/verification/p/:100644 100644 deadbeef.png", png(1440, 900))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "nome strano")
        fermo = self.spingi(copia, "origin", "f/strano")
        self.assertNotEqual(fermo.returncode, 0)
        self.assertIn("schermo", fermo.stderr)

    def test_the_hook_works_in_a_linked_worktree_and_uses_the_installed_file_of_the_clone(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        altro = self.radice / "altro-worktree"
        self.git(copia, "worktree", "add", "-q", "-b", "f/wt", str(altro))
        self.scrivi(altro, "docs/verification/p/intera.png", png(1440, 900))
        self.git(altro, "add", "-A")
        self.git(altro, "commit", "-q", "-m", "intera")
        fermo = self.spingi(altro, "origin", "f/wt")
        self.assertNotEqual(fermo.returncode, 0)
        self.assertIn("intera.png", fermo.stderr)

    def test_the_installer_does_not_overwrite_someone_elses_hook(self):
        copia = self.repo_con_remoto()
        altrui = copia / ".git" / "hooks" / "pre-push"
        altrui.parent.mkdir(exist_ok=True)
        altrui.write_text("#!/bin/sh\necho di altri\n", encoding="utf-8")
        risultato = self.installa(copia)
        self.assertEqual(risultato.returncode, 1)
        self.assertEqual(altrui.read_text(encoding="utf-8"), "#!/bin/sh\necho di altri\n")
        self.assertEqual(self.installa(copia, "--forza").returncode, 0)
        self.assertTrue((copia / ".git" / "hooks" / "pre-push.prima").exists())
        self.assertEqual(self.installa(copia).returncode, 0)  # il nostro si aggiorna senza --forza
        self.assertEqual(self.installa(copia, "--togli").returncode, 0)
        self.assertFalse(altrui.exists())

    def test_without_the_tool_in_the_branch_the_hook_takes_it_from_the_base_branch_or_warns(self):
        copia = self.repo_con_remoto()
        self.installa(copia)
        self.git(copia, "checkout", "-q", "-b", "f/senza")
        self.git(copia, "rm", "-q", "-r", "tools")
        self.git(copia, "commit", "-q", "-m", "senza strumenti")
        self.scrivi(copia, "docs/verification/p/intera.png", png(1440, 900))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "intera")
        avviso = self.spingi(copia, "origin", "f/senza")
        self.assertEqual(avviso.returncode, 0)
        self.assertIn("push non controllato", avviso.stderr)
        # con il controllo nel ramo base (origin/f/pro-371-next-verification) l'hook lo usa
        self.git(copia, "branch", "-q", "f/pro-371-next-verification", "main")
        self.git(copia, "push", "-q", "origin", "f/pro-371-next-verification")
        self.git(copia, "fetch", "-q", "origin")
        self.scrivi(copia, "docs/verification/p/altra.png", png(2560, 1600))
        self.git(copia, "add", "-A")
        self.git(copia, "commit", "-q", "-m", "altra intera")
        fermo = self.spingi(copia, "origin", "f/senza")
        self.assertNotEqual(fermo.returncode, 0)
        self.assertIn("altra.png", fermo.stderr)


class LineaDiComandoTests(unittest.TestCase):
    def test_the_file_command_says_pass_or_refuses(self):
        with tempfile.TemporaryDirectory() as cartella:
            buona, cattiva = Path(cartella) / "buona.png", Path(cartella) / "cattiva.png"
            buona.write_bytes(png(1111, 650))
            cattiva.write_bytes(png(1440, 900))
            comando = [sys.executable, "-I", str(ROOT / "tools" / "controllo_catture.py"), "--radice", cartella, "file"]
            ok = subprocess.run([*comando, str(buona)], capture_output=True, text=True, check=False)
            self.assertEqual((ok.returncode, "passa" in ok.stdout), (0, True))
            no = subprocess.run([*comando, str(cattiva)], capture_output=True, text=True, check=False)
            self.assertEqual(no.returncode, 1)
            self.assertIn("cattiva.png", no.stderr)

    def test_a_broken_list_stops_with_exit_2_not_with_a_pass(self):
        with tempfile.TemporaryDirectory() as cartella:
            elenco = Path(cartella) / "rotto.json"
            elenco.write_text("{", encoding="utf-8")
            risultato = subprocess.run([sys.executable, "-I", str(ROOT / "tools" / "controllo_catture.py"), "--elenco", str(elenco), "--radice", cartella, "albero"],
                                       capture_output=True, text=True, check=False)
            self.assertEqual(risultato.returncode, 2)


if __name__ == "__main__":
    unittest.main()
