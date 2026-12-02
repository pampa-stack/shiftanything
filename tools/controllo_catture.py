#!/usr/bin/env python3
"""Ferma le immagini fatte sui Mac e le catture a schermo intero prima che arrivino su GitHub (#108).

Ingressi, lo stesso codice:
  albero [--radice DIR]            ogni immagine dell'albero di lavoro (lo lancia tools/tests/test_catture_albero.py)
  pre-push REMOTO URL              hook git: legge da stdin le righe `ref sha ref sha` e guarda gli oggetti che il push manderebbe
  intervallo BASE TESTA            gli oggetti di TESTA che BASE non ha (lo usa tools/controlli_catture_pr.py)
  file PERCORSO...                 classifica i file dati (per chi ha appena fatto una cattura)

Esiti: 0 niente da segnalare; 1 almeno un'immagine vietata o da classificare; 2 errore d'uso o del controllo.
Solo libreria standard (Python 3.8 o più nuovo): gira anche nel contenitore senza rete dei controlli PR e sui Mac.
Un'immagine si legge solo nelle intestazioni (nessuna decodifica dei pixel); la decompressione dei metadati ha un tetto per file.
Le regole sono in docs/catture-immagini.md.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import struct
import subprocess
import sys
import zlib
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ELENCO = Path(__file__).resolve().with_name("catture-eccezioni.json")

# Schermi interi comuni: l'elenco del ticket #108 più altri portatili e iMac. Contano anche i doppi (Retina).
SCHERMI_BASE = (
    (1280, 800), (1440, 900), (1470, 956), (1512, 982), (1728, 1117), (2560, 1600), (2880, 1800), (2940, 1912), (3024, 1964),
    (3456, 2234), (1920, 1080), (2560, 1440), (3840, 2160),
    (1710, 1107), (1680, 1050), (2560, 1664), (2240, 1260), (5120, 2880), (3420, 2214),
    (1920, 1200), (2048, 1280), (1792, 1120), (2304, 1440), (3072, 1920), (6016, 3384),
)
SCHERMI = frozenset({(w * k, h * k) for w, h in SCHERMI_BASE for k in (1, 2)})
LARGHEZZE = frozenset(w for w, _ in SCHERMI)
# Misure esatte che hanno solo i Mac (portatili e iMac, anche raddoppiate): una cattura così blocca sempre, anche con la provenienza.
SCHERMI_DI_MAC = frozenset({(w * k, h * k) for w, h in ((1470, 956), (1512, 982), (1728, 1117), (1710, 1107), (2560, 1664), (2240, 1260), (1792, 1120), (2304, 1440), (3072, 1920), (6016, 3384)) for k in (1, 2)}
                           | {(2880, 1800), (3024, 1964), (3456, 2234)})

# La provenienza che fa passare una misura da schermo: un file `media-provenance.json` nella cartella dell'immagine (o in una sopra) con
# una voce `catture` che nomina l'immagine per SHA-256, dice su che macchina è stata fatta e che è la sola finestra.
FILE_PROVENIENZA = "media-provenance.json"
MACCHINE_AMMESSE = frozenset({"linux", "vm-linux", "vm-windows"})

# Cartelle di media di terzi (loghi, icone e anteprime scaricati dalle fonti ufficiali, con fonte e SHA-256 in media-provenance.json e
# assets/catalog-media/manifest.json): non sono catture nostre. Non si controllano, tranne una cosa: una cattura a schermo intero
# con segni di macOS lì dentro è comunque una cattura di un Mac. Ogni altra cartella con immagini si controlla per intero.
# L'elenco sta qui, in codice, e non nel JSON delle eccezioni: cambiarlo passa dalla revisione di un file che si legge.
CARTELLE_DI_TERZI = (
    "assets/", "apps/shiftanything-tauri-proof/frontend/", "apps/shiftanything-tauri-proof/icons/", "crates/", "packaging/", "docs/brand/",
)
CARTELLE_SALTATE = frozenset({".git", "target", "node_modules", ".claude", "__pycache__"})
# Cartella di lavoro di `tools/ee_spiegazioni.py` (ignorata da git): vi stanno i cloni di terzi da cui si scrivono le spiegazioni, non file nostri.
# Si salta solo nella scansione dell'albero di lavoro; ciò che si committa passa comunque dai controlli sui file e sui commit.
CARTELLE_DI_LAVORO = frozenset({"ee/lavoro"})

ESTENSIONI = frozenset({".png", ".jpg", ".jpeg", ".jpe", ".webp", ".gif", ".bmp", ".tif", ".tiff", ".heic", ".heif", ".avif", ".jxl"})
VIDEO = frozenset({".mov", ".mp4", ".m4v", ".webm", ".mkv", ".avi", ".pdf", ".psd", ".jp2"})  # una cattura può essere un filmato o un PDF: non si sa leggere, si segnala
REGOLE_SCUSABILI = frozenset({"schermo", "sconosciuta"})  # `nome` non si scusa mai; `macos` solo per grafica di terzi con fonte

# Segni di macOS nei metadati. Si cerca nel testo (EXIF, XMP, chunk di testo, commenti; anche UTF-16) e nell'intestazione dell'ICC.
# Parole intere (`apple` non è `pineapple`). `screenshot` conta solo dentro EXIF e XMP, dove lo scrive `screencapture`: nei chunk di testo
# lo scrivono anche gli strumenti di Linux (`gnome-screenshot`).
SEGNI_TESTO = (b"com.apple", b"apple inc", b"apple computer", b"macos", b"mac os x", b"coregraphics", b"quartz pdfcontext",
               b"display p3", b"color lcd", b"apple")
SEGNI_SOLO_EXIF = (b"screenshot",)
SEGNI_ICC = (b"Display P3", b"Color LCD", b"Apple")
PEZZI_DI_NOME = frozenset({"mac", "macos", "macbook", "macbookair", "macbookpro", "osx", "darwin", "apple"})
NOME_CATTURA_MAC = re.compile(r"(screen ?shot|schermata|captura de pantalla|capture d.écran|bildschirmfoto)[^/]*\d[.:]\d\d[.:]\d\d", re.I)

# I tre pallini colorati in alto a sinistra di una finestra macOS (rosso, giallo, verde), come li dà `screencapture` anche quando i
# metadati sono stati tolti. Tolleranza larga: i valori cambiano col profilo colore. Si guarda solo l'angolo in alto a sinistra.
PALLINI = ((255, 95, 87), (254, 188, 46), (40, 200, 64))
PALLINI_TOLLERANZA = 30
ANGOLO = (200, 64)  # colonne e righe lette in alto a sinistra: bastano per i pallini, anche con l'ombra della finestra e a 2×

TETTO_DECOMPRESSIONE = 4 << 20  # in totale per file: oltre, l'immagine è «da classificare»
TETTO_FILE = 64 << 20  # un'immagine più grande non si legge
FIRME = (
    (b"\x89PNG\r\n\x1a\n", "png"), (b"\xff\xd8\xff", "jpeg"), (b"GIF87a", "gif"), (b"GIF89a", "gif"),
    (b"II*\x00", "tiff"), (b"MM\x00*", "tiff"),
)
NON_LETTI = frozenset({"bmp", "tiff", "heic", "avif", "jxl"})
ESTENSIONE_DEL_FORMATO = {"png": {".png"}, "jpeg": {".jpg", ".jpeg", ".jpe"}, "webp": {".webp"}, "gif": {".gif"}, "bmp": {".bmp"},
                          "tiff": {".tif", ".tiff"}, "heic": {".heic", ".heif"}, "avif": {".avif"}, "jxl": {".jxl"}}


@dataclass
class Immagine:
    formato: str = ""
    larghezza: int = 0
    altezza: int = 0
    segni: list = field(default_factory=list)  # segni di macOS trovati
    problemi: list = field(default_factory=list)  # cose che non si sono potute leggere


@dataclass(frozen=True)
class Segnalazione:
    percorso: str
    regola: str
    motivo: str
    sha256: str
    commit: str = ""

    def riga(self) -> str:
        dove = f" (commit {self.commit[:12]})" if self.commit else ""
        return f"{self.percorso}{dove}: [{self.regola}] {self.motivo}"

    @property
    def etichetta(self) -> str:
        """Percorso, regola e SHA-256 abbreviato: è ciò che distingue una segnalazione dall'altra nel confronto col ramo base dei controlli PR."""
        return f"{self.percorso} [{self.regola}] {self.sha256[:12]}"


class Budget:
    """Quanti byte di metadati compressi si possono ancora decomprimere per questo file (una bomba si ferma qui)."""

    def __init__(self, byte: int = TETTO_DECOMPRESSIONE):
        self.restante = byte
        self.superato = False

    def decomprimi(self, dati: bytes) -> bytes | None:
        """zlib con tetto: None se i dati non si decomprimono o se il tetto del file è finito."""
        lettore = zlib.decompressobj()
        try:
            fuori = lettore.decompress(dati, max(self.restante, 0) + 1)
        except zlib.error:
            return None
        if len(fuori) > self.restante or lettore.unconsumed_tail:
            self.restante, self.superato = 0, True
            return None
        self.restante -= len(fuori)
        return fuori


# --- lettura delle immagini ---------------------------------------------------------------------------------------------------------

def formato_da_firma(dati: bytes) -> str:
    """Il formato dai primi byte, o `` se non è un'immagine che il controllo conosce."""
    for firma, nome in FIRME:
        if dati.startswith(firma):
            return nome
    if dati[:4] == b"RIFF" and dati[8:12] == b"WEBP":
        return "webp"
    if dati[4:8] == b"ftyp" and dati[8:12] in (b"heic", b"heix", b"hevc", b"mif1", b"msf1", b"heim", b"heis"):
        return "heic"
    if dati[4:8] == b"ftyp" and dati[8:12] in (b"avif", b"avis"):
        return "avif"
    if dati[:2] == b"BM" and len(dati) >= 18 and dati[6:10] == b"\0\0\0\0" and struct.unpack("<I", dati[14:18])[0] in (12, 40, 52, 56, 64, 108, 124):
        return "bmp"
    if dati.startswith(b"\x00\x00\x00\x0cJXL "):
        return "jxl"
    return ""


def parola_intera(segno: bytes, testo: bytes) -> bool:
    return re.search(rb"(?<![a-z0-9])" + re.escape(segno) + rb"(?![a-z0-9])", testo) is not None


def segni_nel_testo(testo: bytes, exif: bool = False) -> list[str]:
    """I segni di macOS in un blocco di testo. Un commento EXIF in UTF-16 ha un byte nullo fra le lettere: si cerca anche senza i nulli."""
    cercato = {testo.lower(), testo.replace(b"\0", b"").lower()}
    segni = SEGNI_TESTO + (SEGNI_SOLO_EXIF if exif else ())
    return sorted({segno.decode() for segno in segni if any(parola_intera(segno, pezzo) for pezzo in cercato)})


def segni_icc(profilo: bytes, nome: str = "") -> list[str]:
    """Il profilo colore: costruttore nell'intestazione, testo delle descrizioni. La sola piattaforma `APPL` non basta:
    la scrive anche lcms, che è su Linux."""
    trovati = []
    if len(profilo) >= 128 and (profilo[4:8] == b"appl" or profilo[48:52] == b"appl"):
        trovati.append("profilo colore di Apple")
    trovati += [f"profilo colore «{segno.decode()}»" for segno in SEGNI_ICC if parola_intera(segno.lower(), profilo.lower())]
    if nome.strip().lower() == "icc profile" and not trovati:
        trovati.append("profilo «ICC Profile» (CoreGraphics)")
    return sorted(set(trovati))


def testo_dei_metadati(immagine: Immagine, corpo: bytes, exif: bool = False) -> None:
    immagine.segni += [f"testo «{segno}» nei metadati" for segno in segni_nel_testo(corpo, exif)]


def leggi_png(dati: bytes, immagine: Immagine, budget: Budget) -> None:
    if len(dati) < 33 or dati[12:16] != b"IHDR":
        immagine.problemi.append("PNG senza IHDR")
        return
    immagine.larghezza, immagine.altezza = struct.unpack(">II", dati[16:24])
    posizione, finito, idat, tavolozza = 8, False, [], b""
    while posizione + 8 <= len(dati):
        (lunghezza,) = struct.unpack(">I", dati[posizione:posizione + 4])
        tipo = dati[posizione + 4:posizione + 8]
        corpo = dati[posizione + 8:posizione + 8 + lunghezza]
        if len(corpo) < lunghezza:
            break
        if tipo == b"IDAT":
            idat.append(corpo)
        elif tipo == b"PLTE":
            tavolozza = corpo
        elif tipo == b"iCCP":
            fine_nome = corpo.find(b"\0")
            profilo = budget.decomprimi(corpo[fine_nome + 2:]) if fine_nome >= 0 else None
            if profilo is None:
                immagine.problemi.append("profilo colore (iCCP) che non si decomprime")
            else:
                immagine.segni += segni_icc(profilo, corpo[:fine_nome].decode("latin-1"))
            immagine.segni += [f"profilo di nome «{segno}»" for segno in segni_nel_testo(corpo[:max(fine_nome, 0)])]
        elif tipo == b"eXIf":
            testo_dei_metadati(immagine, corpo, exif=True)
        elif tipo == b"zTXt":
            fine = corpo.find(b"\0")
            pieno = budget.decomprimi(corpo[fine + 2:]) if fine >= 0 else None
            if pieno is None:
                immagine.problemi.append("chunk zTXt che non si decomprime")
            testo_dei_metadati(immagine, corpo[:max(fine, 0)] + b"\0" + (pieno or b""))
        elif tipo == b"iTXt":
            campi = corpo.split(b"\0", 1)
            resto = campi[1] if len(campi) == 2 else b""
            testo = corpo
            xmp = corpo.startswith(b"XML:com.adobe.xmp")
            if resto[:1] == b"\x01":  # testo compresso: dopo metodo, lingua e parola tradotta
                pezzi = resto[2:].split(b"\0", 2)
                pieno = budget.decomprimi(pezzi[2]) if len(pezzi) == 3 else None
                if pieno is None:
                    immagine.problemi.append("chunk iTXt che non si decomprime")
                testo = campi[0] + b"\0" + (pieno or b"")
            testo_dei_metadati(immagine, testo, exif=xmp)
        elif tipo == b"tEXt":
            testo_dei_metadati(immagine, corpo)
        if tipo == b"IEND":
            finito = True
            break
        posizione += 12 + lunghezza
    if not finito:
        immagine.problemi.append("PNG troncato (manca IEND)")
    angolo = angolo_png(dati[16:29], b"".join(idat), tavolozza) if idat else None
    if angolo and ci_sono_i_pallini(*angolo):
        immagine.segni.append("i tre pallini colorati di una finestra macOS in alto a sinistra")


def leggi_jpeg(dati: bytes, immagine: Immagine) -> None:
    posizione, icc_pezzi, trovato = 2, {}, False
    while posizione + 4 <= len(dati):
        if dati[posizione] != 0xFF:
            posizione += 1
            continue
        marcatore = dati[posizione + 1]
        if marcatore == 0xFF:
            posizione += 1
            continue
        if marcatore in (0xD8, 0x01) or 0xD0 <= marcatore <= 0xD7:
            posizione += 2
            continue
        if marcatore == 0xD9:
            break
        (lunghezza,) = struct.unpack(">H", dati[posizione + 2:posizione + 4])
        corpo = dati[posizione + 4:posizione + 2 + lunghezza]
        if len(corpo) < lunghezza - 2:
            break
        if marcatore in (0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE, 0xCF) and len(corpo) >= 5:
            immagine.altezza, immagine.larghezza = struct.unpack(">HH", corpo[1:5])
            trovato = True
        elif marcatore == 0xE2 and corpo.startswith(b"ICC_PROFILE\0") and len(corpo) > 14:
            icc_pezzi[corpo[12]] = corpo[14:]
        elif 0xE0 <= marcatore <= 0xEF or marcatore == 0xFE:
            testo_dei_metadati(immagine, corpo, exif=marcatore == 0xE1)
        if marcatore == 0xDA:  # inizio dei dati: i metadati stanno prima
            break
        posizione += 2 + lunghezza
    if icc_pezzi:
        immagine.segni += segni_icc(b"".join(icc_pezzi[numero] for numero in sorted(icc_pezzi)))
    if not trovato:
        immagine.problemi.append("JPEG senza intestazione SOF (dimensioni illeggibili)")


def leggi_webp(dati: bytes, immagine: Immagine) -> None:
    posizione = 12
    while posizione + 8 <= len(dati):
        tipo = dati[posizione:posizione + 4]
        (lunghezza,) = struct.unpack("<I", dati[posizione + 4:posizione + 8])
        corpo = dati[posizione + 8:posizione + 8 + lunghezza]
        if len(corpo) < lunghezza:
            immagine.problemi.append("WebP troncato")
            break
        if tipo == b"VP8X" and len(corpo) >= 10:
            immagine.larghezza = 1 + int.from_bytes(corpo[4:7], "little")
            immagine.altezza = 1 + int.from_bytes(corpo[7:10], "little")
        elif tipo == b"VP8 " and len(corpo) >= 10 and not immagine.larghezza:
            larghezza, altezza = struct.unpack("<HH", corpo[6:10])
            immagine.larghezza, immagine.altezza = larghezza & 0x3FFF, altezza & 0x3FFF
        elif tipo == b"VP8L" and len(corpo) >= 5 and corpo[0] == 0x2F and not immagine.larghezza:
            bit = int.from_bytes(corpo[1:5], "little")
            immagine.larghezza, immagine.altezza = 1 + (bit & 0x3FFF), 1 + ((bit >> 14) & 0x3FFF)
        elif tipo == b"ICCP":
            immagine.segni += segni_icc(corpo)
        elif tipo in (b"EXIF", b"XMP "):
            testo_dei_metadati(immagine, corpo, exif=True)
        posizione += 8 + lunghezza + (lunghezza & 1)
    if not immagine.larghezza:
        immagine.problemi.append("WebP senza dimensioni leggibili")


def leggi_gif(dati: bytes, immagine: Immagine) -> None:
    if len(dati) < 10:
        immagine.problemi.append("GIF troncata")
        return
    immagine.larghezza, immagine.altezza = struct.unpack("<HH", dati[6:10])
    testo_dei_metadati(immagine, dati)  # i commenti sono in chiaro; i pixel compressi non somigliano a testo


def riga_filtrata(filtro: int, riga: bytearray, prima: bytearray, bpp: int) -> bytearray | None:
    """Toglie il filtro PNG a una riga (le righe si leggono solo a sinistra: ogni byte dipende da quelli a sinistra e sopra)."""
    n = len(riga)
    if filtro == 0:
        return riga
    if filtro == 2:
        return bytearray((x + y) & 255 for x, y in zip(riga, prima))
    if filtro == 1:
        for i in range(bpp, n):
            riga[i] = (riga[i] + riga[i - bpp]) & 255
    elif filtro == 3:
        for i in range(n):
            riga[i] = (riga[i] + (((riga[i - bpp] if i >= bpp else 0) + prima[i]) >> 1)) & 255
    elif filtro == 4:
        for i in range(min(bpp, n)):  # a sinistra non c'è niente: Paeth si riduce a «sopra»
            riga[i] = (riga[i] + prima[i]) & 255
        for i in range(bpp, n):
            a, b, c = riga[i - bpp], prima[i], prima[i - bpp]
            pa, pb, pc = b - c, a - c, a + b - c - c
            if pa < 0:
                pa = -pa
            if pb < 0:
                pb = -pb
            if pc < 0:
                pc = -pc
            riga[i] = (riga[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
    else:
        return None
    return riga


TETTO_ANGOLO = 8 << 20  # byte decompressi per guardare l'angolo: una larghezza dichiarata enorme non fa crescere la memoria


def angolo_png(intestazione: bytes, idat: bytes, tavolozza: bytes = b"") -> tuple[list[bytearray], int] | None:
    """Le prime righe, limitate alle prime colonne, come righe RGB o RGBA, di un PNG a 8 bit (RGB, RGBA o a tavolozza) non interlacciato;
    None se è un altro tipo o se la misura dichiarata chiederebbe troppa memoria. Dà anche i byte per pixel."""
    larghezza, altezza, profondita, tipo, _, _, interlaccio = struct.unpack(">IIBBBBB", intestazione[:13])
    if profondita != 8 or tipo not in (2, 3, 6) or interlaccio or not larghezza or not altezza or (tipo == 3 and not tavolozza):
        return None
    bpp = {2: 3, 3: 1, 6: 4}[tipo]
    lunga = 1 + larghezza * bpp
    righe = min(ANGOLO[1], altezza)
    if lunga * righe > TETTO_ANGOLO:
        return None
    try:
        bruto = zlib.decompressobj().decompress(idat, lunga * righe)
    except zlib.error:
        return None
    colonne = min(ANGOLO[0], larghezza) * bpp
    prima = bytearray(colonne)
    fuori = []
    for numero in range(len(bruto) // lunga):
        pezzo = bruto[numero * lunga:(numero + 1) * lunga]
        fatta = riga_filtrata(pezzo[0], bytearray(pezzo[1:1 + colonne]), prima, bpp)
        if fatta is None:
            return None
        prima = fatta
        if tipo == 3:
            rgb = bytearray()
            for indice in fatta:
                rgb += tavolozza[indice * 3:indice * 3 + 3].ljust(3, b"\0")
            fatta = rgb
        fuori.append(fatta)
    return fuori, (3 if tipo == 3 else bpp)


INTERVALLI = tuple(tuple((c - PALLINI_TOLLERANZA, c + PALLINI_TOLLERANZA) for c in colore) for colore in PALLINI)


def macchie(punti: set) -> list[tuple[float, float, int, int, int]]:
    """Le componenti connesse di un insieme di pixel: (centro x, centro y, larghezza, altezza, pixel). Pixel estranei non rovinano le altre."""
    visti, trovate = set(), []
    for inizio in sorted(punti):
        if inizio in visti:
            continue
        pila, gruppo = [inizio], []
        visti.add(inizio)
        while pila:
            x, y = pila.pop()
            gruppo.append((x, y))
            for vicino in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1), (x + 1, y + 1), (x - 1, y - 1), (x + 1, y - 1), (x - 1, y + 1)):
                if vicino in punti and vicino not in visti:
                    visti.add(vicino)
                    pila.append(vicino)
        xs, ys = [p[0] for p in gruppo], [p[1] for p in gruppo]
        trovate.append(((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2, max(xs) - min(xs) + 1, max(ys) - min(ys) + 1, len(gruppo)))
    return trovate


def ci_sono_i_pallini(righe: list[bytearray], bpp: int) -> bool:
    """Tre macchie rosso, giallo e verde della misura di un pallino, con i centri sulla stessa riga e a distanza uguale."""
    gruppi: list[set] = [set(), set(), set()]
    for y, riga in enumerate(righe):
        for x in range(0, len(riga) - bpp + 1, bpp):
            r, g, b = riga[x], riga[x + 1], riga[x + 2]
            if max(r, g, b) - min(r, g, b) < 60:  # grigio, bianco, nero: sfondo, la grande maggioranza dei pixel
                continue
            for indice, ((r0, r1), (g0, g1), (b0, b1)) in enumerate(INTERVALLI):
                if r0 <= r <= r1 and g0 <= g <= g1 and b0 <= b <= b1:
                    gruppi[indice].add((x // bpp, y))
                    break
    candidati = [[m for m in macchie(punti) if 8 <= m[2] <= 32 and 8 <= m[3] <= 32 and m[4] >= 40] for punti in gruppi]
    for rosso in candidati[0]:
        for giallo in candidati[1]:
            for verde in candidati[2]:
                passo1, passo2 = giallo[0] - rosso[0], verde[0] - giallo[0]
                if (abs(rosso[1] - giallo[1]) <= 2 and abs(giallo[1] - verde[1]) <= 2 and 10 <= passo1 <= 64
                        and abs(passo1 - passo2) <= max(2.0, passo1 * 0.15)):
                    return True
    return False


def leggi_immagine(dati: bytes) -> Immagine:
    """Dimensioni e segni di macOS di un'immagine; `problemi` dice cosa non si è potuto leggere. Non solleva eccezioni sui dati sbagliati."""
    immagine = Immagine(formato=formato_da_firma(dati))
    if not immagine.formato:
        immagine.problemi.append("non è un'immagine che il controllo riconosce")
        return immagine
    budget = Budget()
    try:
        if immagine.formato in NON_LETTI:
            immagine.problemi.append(f"formato {immagine.formato.upper()}: il controllo non lo sa leggere")
        elif immagine.formato == "png":
            leggi_png(dati, immagine, budget)
        elif immagine.formato == "jpeg":
            leggi_jpeg(dati, immagine)
        elif immagine.formato == "webp":
            leggi_webp(dati, immagine)
        elif immagine.formato == "gif":
            leggi_gif(dati, immagine)
    except (struct.error, IndexError, ValueError) as errore:
        immagine.problemi.append(f"intestazione illeggibile ({type(errore).__name__})")
    if budget.superato:
        immagine.problemi.append(f"metadati compressi oltre {TETTO_DECOMPRESSIONE >> 20} MiB: non si leggono tutti")
    if immagine.formato not in NON_LETTI and not (immagine.larghezza and immagine.altezza):
        immagine.problemi.append("dimensioni nulle o illeggibili")
    immagine.segni = sorted(set(immagine.segni))
    immagine.problemi = sorted(set(immagine.problemi))
    return immagine


# --- elenco delle eccezioni ---------------------------------------------------------------------------------------------------------

class ElencoNonValido(ValueError):
    pass


@dataclass
class Elenco:
    scusate: dict = field(default_factory=dict)  # sha256 -> {regola, ...}
    motivi: dict = field(default_factory=dict)  # sha256 -> motivo del gruppo


def carica_elenco(percorso: Path | None = ELENCO) -> Elenco:
    """Legge `catture-eccezioni.json`; un gruppo senza motivo, con SHA-256 sbagliati o che scusa `nome` rende l'elenco non valido."""
    elenco = Elenco()
    if percorso is None or not percorso.exists():
        return elenco
    try:
        dati = json.loads(percorso.read_text(encoding="utf-8"))
        gruppi = dati["gruppi"]
    except (OSError, ValueError, KeyError, TypeError) as errore:
        raise ElencoNonValido(f"{percorso.name}: illeggibile ({errore})") from errore
    if not isinstance(gruppi, list):
        raise ElencoNonValido(f"{percorso.name}: «gruppi» deve essere una lista")
    for numero, gruppo in enumerate(gruppi, 1):
        dove = f"{percorso.name}, gruppo {numero}"
        if not isinstance(gruppo, dict):
            raise ElencoNonValido(f"{dove}: non è un oggetto")
        motivo = gruppo.get("motivo")
        if not isinstance(motivo, str) or len(motivo.strip()) < 10:
            raise ElencoNonValido(f"{dove}: il motivo manca o è troppo corto (almeno 10 caratteri)")
        regole = gruppo.get("regole", ["schermo"])
        if not isinstance(regole, list) or not regole or not all(isinstance(r, str) for r in regole):
            raise ElencoNonValido(f"{dove}: «regole» deve essere una lista di nomi")
        ammesse = REGOLE_SCUSABILI | ({"macos"} if gruppo.get("terze") is True else set())
        vietate = [r for r in regole if r not in ammesse]
        if vietate:
            raise ElencoNonValido(f"{dove}: la regola {vietate[0]!r} non si scusa (si scusano: {', '.join(sorted(REGOLE_SCUSABILI))}; "
                                  "`macos` solo con `terze: true` e `fonte`: grafica di terzi, non una cattura nostra)")
        if "macos" in regole and not (isinstance(gruppo.get("fonte"), str) and gruppo["fonte"].startswith("https://")):
            raise ElencoNonValido(f"{dove}: scusare `macos` richiede `fonte`, l'indirizzo https da cui viene la grafica di terzi")
        file = gruppo.get("file")
        if not isinstance(file, dict) or not file:
            raise ElencoNonValido(f"{dove}: «file» deve essere un oggetto percorso → SHA-256, non vuoto")
        for nome, sha in file.items():
            if not isinstance(sha, str) or not re.fullmatch(r"[0-9a-f]{64}", sha):
                raise ElencoNonValido(f"{dove}: {nome}: SHA-256 non valido")
            elenco.scusate.setdefault(sha, set()).update(regole)
            elenco.motivi.setdefault(sha, motivo)
    return elenco


# --- classificazione ----------------------------------------------------------------------------------------------------------------

def estensione(percorso: str) -> str:
    return os.path.splitext(percorso.lower())[1]


def di_terzi(percorso: str) -> bool:
    return percorso.startswith(CARTELLE_DI_TERZI)


def nome_sospetto(percorso: str) -> str:
    """Il motivo per cui il percorso sembra quello di una cattura di un Mac, o ``."""
    if NOME_CATTURA_MAC.search(percorso):
        return "il nome è quello che macOS dà a una cattura"
    pezzi = {pezzo for pezzo in re.split(r"[^a-z0-9]+", percorso.lower()) if pezzo}
    trovati = sorted(pezzi & PEZZI_DI_NOME)
    return f"il percorso contiene «{trovati[0]}»" if trovati else ""


def da_guardare(percorso: str, inizio: bytes) -> bool:
    """Se il file va classificato: per estensione o per firma dei primi byte (una cattura rinominata `.dat` si riconosce lo stesso)."""
    sotto = estensione(percorso)
    return sotto in ESTENSIONI or sotto in VIDEO or sotto == ".svg" or bool(formato_da_firma(inizio))


class Provenienza:
    """Dove si cerca la provenienza di un'immagine: `trova(percorso, sha256, commit)` dà il testo di `come` se l'immagine ha una voce valida, o ``."""

    def __init__(self):
        self.cache: dict = {}

    def leggi(self, cartella: str, commit: str) -> str | None:
        raise NotImplementedError

    def trova(self, percorso: str, sha: str, commit: str = "") -> str:
        cartella = os.path.dirname(percorso)
        while True:
            chiave = (cartella, commit)
            if chiave not in self.cache:
                self.cache[chiave] = voci_valide(self.leggi(cartella, commit))
            come = self.cache[chiave].get(sha)
            if come:
                return come
            if not cartella:
                return ""
            cartella = os.path.dirname(cartella)


def voci_valide(testo: str | None) -> dict:
    """sha256 → `come` delle voci `catture` ben fatte: macchina ammessa, `cattura: finestra`, `come` che dice qualcosa."""
    try:
        voci = json.loads(testo)["catture"] if testo else []
    except (ValueError, KeyError, TypeError):
        return {}
    trovate = {}
    for voce in voci if isinstance(voci, list) else []:
        if (isinstance(voce, dict) and voce.get("macchina") in MACCHINE_AMMESSE and voce.get("cattura") == "finestra"
                and isinstance(voce.get("sha256"), str) and re.fullmatch(r"[0-9a-f]{64}", voce["sha256"])
                and isinstance(voce.get("come"), str) and len(voce["come"].strip()) >= 10):
            trovate[voce["sha256"]] = voce["come"]
    return trovate


class ProvenienzaAlbero(Provenienza):
    def __init__(self, radice: Path):
        super().__init__()
        self.radice = radice

    def leggi(self, cartella: str, commit: str) -> str | None:
        try:
            return (self.radice / cartella / FILE_PROVENIENZA).read_text(encoding="utf-8")
        except (OSError, ValueError):
            return None


class ProvenienzaGit(Provenienza):
    """La provenienza come sta nell'albero del commit che porta l'immagine (lo stesso commit, o uno prima): non conta una aggiunta dopo."""

    def __init__(self, radice: Path):
        super().__init__()
        self.radice = radice

    def leggi(self, cartella: str, commit: str) -> str | None:
        if not commit:
            return None
        percorso = f"{cartella}/{FILE_PROVENIENZA}" if cartella else FILE_PROVENIENZA
        risultato = subprocess.run(["git", "-C", str(self.radice), "show", f"{commit}:{percorso}"], capture_output=True, check=False)
        if risultato.returncode != 0 or len(risultato.stdout) > 1 << 20:  # una provenienza da più di 1 MiB non è una provenienza
            return None
        return risultato.stdout.decode("utf-8", "replace")


def classifica(percorso: str, dati: bytes, elenco: Elenco | None = None, commit: str = "", provenienza: Provenienza | None = None) -> list[Segnalazione]:
    """Le segnalazioni di un file (lista vuota: passa). `percorso` è relativo alla radice, con `/`. La regola `schermo` si scusa con l'elenco
    (per SHA-256) o con una provenienza valida; `macos`, `nome` e `sconosciuta` non si scusano con la provenienza."""
    percorso = percorso.replace(os.sep, "/")
    elenco = elenco or Elenco()
    sha = hashlib.sha256(dati).hexdigest()
    sotto = estensione(percorso)
    formato = formato_da_firma(dati)
    if sotto == ".svg" and not formato:
        incorporata = b"<image" in dati or b"data:image/" in dati
        if incorporata and not di_terzi(percorso):
            return [Segnalazione(percorso, "sconosciuta", "SVG con un'immagine dentro: il controllo non la legge", sha, commit)]
        return []
    if sotto in VIDEO:
        if di_terzi(percorso):
            return []
        return [Segnalazione(percorso, "sconosciuta", "filmato, PDF o formato che il controllo non sa leggere (una cattura può essere anche questo)", sha, commit)]
    if sotto not in ESTENSIONI and not formato:
        return []
    immagine = leggi_immagine(dati)
    trovate: list[tuple[str, str]] = []
    if di_terzi(percorso):
        # media di terzi: non si controlla, tranne la cattura a schermo intero con segni di macOS
        if NOME_CATTURA_MAC.search(percorso):
            trovate.append(("nome", "il nome è quello che macOS dà a una cattura (anche in una cartella di media di terzi)"))
        if (immagine.larghezza, immagine.altezza) in SCHERMI_DI_MAC:
            trovate.append(("macos", f"{immagine.larghezza}×{immagine.altezza} è la misura di uno schermo di Mac, in una cartella di media di terzi"))
        elif (immagine.larghezza, immagine.altezza) in SCHERMI and immagine.segni:
            trovate.append(("macos", f"{immagine.larghezza}×{immagine.altezza} a schermo intero con segni di macOS ({immagine.segni[0]}), in una cartella di media di terzi"))
    else:
        nome = nome_sospetto(percorso)
        if nome:
            trovate.append(("nome", nome))
        if sotto in ESTENSIONI and formato and sotto not in ESTENSIONE_DEL_FORMATO.get(formato, {sotto}):
            trovate.append(("sconosciuta", f"l'estensione dice {sotto} ma i byte sono {formato.upper()}"))
        trovate += [("sconosciuta", problema) for problema in immagine.problemi]
        trovate += [("macos", segno) for segno in immagine.segni]
        dimensioni = (immagine.larghezza, immagine.altezza)
        if dimensioni in SCHERMI_DI_MAC:
            trovate.append(("macos", f"{dimensioni[0]}×{dimensioni[1]} è la misura di uno schermo di Mac: con questa misura non c'è provenienza che tenga"))
        elif dimensioni in SCHERMI:
            trovate.append(("schermo", f"{dimensioni[0]}×{dimensioni[1]} è la misura di uno schermo intero comune"))
        elif immagine.larghezza in LARGHEZZE and immagine.altezza * 2 > immagine.larghezza:  # un banner largo e basso (1280×640) non è uno schermo
            trovate.append(("schermo", f"larghezza {immagine.larghezza} uguale a quella di uno schermo intero ({dimensioni[0]}×{dimensioni[1]})"))
    scusate = set(elenco.scusate.get(sha, set()))
    if provenienza is not None and any(regola == "schermo" for regola, _ in trovate) and provenienza.trova(percorso, sha, commit):
        scusate.add("schermo")
    return [Segnalazione(percorso, regola, motivo, sha, commit) for regola, motivo in trovate if regola not in scusate]


def troppo_grande(percorso: str, dimensione: int, commit: str = "") -> list[Segnalazione]:
    if di_terzi(percorso):
        return []
    return [Segnalazione(percorso, "sconosciuta", f"file di {dimensione >> 20} MiB: oltre {TETTO_FILE >> 20} MiB il controllo non lo legge", "0" * 64, commit)]


# --- ingressi -----------------------------------------------------------------------------------------------------------------------

def scansiona_albero(radice: Path, elenco: Elenco) -> list[Segnalazione]:
    trovate: list[Segnalazione] = []
    provenienza = ProvenienzaAlbero(radice)
    for cartella, sottocartelle, nomi in os.walk(radice):
        base = Path(cartella).relative_to(radice).as_posix()
        sottocartelle[:] = sorted(
            d for d in sottocartelle
            if d not in CARTELLE_SALTATE and (d if base == "." else f"{base}/{d}") not in CARTELLE_DI_LAVORO
        )
        for nome in sorted(nomi):
            completo = Path(cartella) / nome
            relativo = completo.relative_to(radice).as_posix()
            if completo.is_symlink() or not completo.is_file():
                continue
            with completo.open("rb") as aperto:
                inizio = aperto.read(16)
            if not da_guardare(relativo, inizio):
                continue
            if completo.stat().st_size > TETTO_FILE:
                trovate += troppo_grande(relativo, completo.stat().st_size)
                continue
            trovate += classifica(relativo, completo.read_bytes(), elenco, provenienza=provenienza)
    return trovate


def git(*argomenti: str, radice: Path = ROOT) -> bytes:
    risultato = subprocess.run(["git", "-C", str(radice), *argomenti], capture_output=True, check=False)
    if risultato.returncode != 0:
        raise RuntimeError(f"git {' '.join(argomenti[:2])}: {risultato.stderr.decode(errors='replace').strip()[:200]}")
    return risultato.stdout


def da_escludere(remoto_sha: str, nome_remoto: str, radice: Path) -> list[str]:
    """Cosa il remoto ha già, come argomenti per `rev-list --not`: la punta del ramo se la conosciamo, e **sempre** anche tutti i rami remoti di
    quel remoto (o di tutti, se non ne conosciamo il nome): dopo un rebase la punta vecchia non basta, e i commit del ramo base sono già su
    GitHub. Si controlla di più solo quando la copia locale dei rami remoti è vecchia, mai di meno."""
    escludi = ["--remotes=" + nome_remoto] if nome_remoto and re.fullmatch(r"[A-Za-z0-9._-]+", nome_remoto) else ["--remotes"]
    if remoto_sha and set(remoto_sha) != {"0"} and re.fullmatch(r"[0-9a-f]{40}", remoto_sha):
        conosciuto = subprocess.run(["git", "-C", str(radice), "cat-file", "-e", f"{remoto_sha}^{{commit}}"], capture_output=True, check=False)
        if conosciuto.returncode == 0:
            escludi.append(remoto_sha)
    return escludi


def oggetti_da_mandare(locale: str, escludi: list[str], radice: Path = ROOT) -> list[tuple[str, str, str]]:
    """(commit, blob, percorso) dei file che il push porterebbe. Prima ogni file aggiunto o modificato in ogni commit nuovo (così un'immagine
    con due nomi li ha tutti e due, e si sa in che commit è entrata), poi i blob raggiungibili che nessun commit mostra (quelli di un merge)."""
    uscita = git("log", "-z", "--raw", "--no-abbrev", "--no-renames", "--diff-filter=AM", "--format=%x01%H", locale, "--not", *escludi, radice=radice)
    trovati: list[tuple[str, str, str]] = []
    commit, meta = "", None
    for pezzo in uscita.split(b"\0"):
        if meta is not None:  # dopo la riga dei metadati viene il percorso, qualunque cosa contenga
            trovati.append((commit, meta, pezzo.decode("utf-8", "replace")))
            meta = None
        elif re.fullmatch(rb"\x01[0-9a-f]{40}", pezzo):
            commit = pezzo[1:].decode()
        else:
            riga = re.fullmatch(rb"\n?:[0-7]{6} [0-7]{6} [0-9a-f]{40} ([0-9a-f]{40}) [AM]", pezzo)
            if riga:
                meta = riga.group(1).decode()
    visti = {sha for _, sha, _ in trovati}
    for riga in git("rev-list", "--objects", locale, "--not", *escludi, radice=radice).decode("utf-8", "replace").splitlines():
        sha, _, percorso = riga.partition(" ")
        if sha not in visti and percorso:
            trovati.append(("", sha, percorso))
            visti.add(sha)
    return trovati


def consuma(flusso, byte: int) -> None:
    while byte > 0:
        pezzo = flusso.read(min(byte, 1 << 20))
        if not pezzo:
            return
        byte -= len(pezzo)


def scansiona_blob(blobs: list[tuple[str, str, str]], elenco: Elenco, radice: Path = ROOT) -> list[Segnalazione]:
    """Classifica i blob (commit, sha, percorso) con un solo `git cat-file --batch`: i primi byte di tutti, il resto solo di ciò che è
    (o sembra) un'immagine e non supera il tetto. Un blob con più percorsi si legge una volta e si classifica per ognuno."""
    if not blobs:
        return []
    per_sha: dict[str, list[tuple[str, str]]] = {}
    for commit, sha, percorso in blobs:
        per_sha.setdefault(sha, []).append((commit, percorso))
    trovate: list[Segnalazione] = []
    provenienza = ProvenienzaGit(radice)
    processo = subprocess.Popen(["git", "-C", str(radice), "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    try:
        for sha, nomi in per_sha.items():
            processo.stdin.write(sha.encode() + b"\n")
            processo.stdin.flush()
            intestazione = processo.stdout.readline().split()
            if len(intestazione) != 3 or intestazione[1] != b"blob":
                if len(intestazione) == 3:  # un albero o un commit: niente da leggere, ma il corpo va consumato
                    consuma(processo.stdout, int(intestazione[2]) + 1)
                continue
            dimensione = int(intestazione[2])
            inizio = processo.stdout.read(min(dimensione, 4096))
            resto = dimensione - len(inizio)
            sembra = any(da_guardare(percorso or "", inizio) for _, percorso in nomi)
            if sembra and dimensione <= TETTO_FILE:
                dati = inizio + processo.stdout.read(resto)
                processo.stdout.read(1)
                for commit, percorso in nomi:
                    trovate += classifica(percorso or f"(blob {sha[:12]})", dati, elenco, commit, provenienza)
            else:
                consuma(processo.stdout, resto + 1)
                if sembra:
                    for commit, percorso in nomi:
                        trovate += troppo_grande(percorso or f"(blob {sha[:12]})", dimensione, commit)
    finally:
        processo.stdin.close()
        processo.stdout.close()
        processo.wait()
    return trovate


def messaggio(trovate: list[Segnalazione]) -> str:
    righe = ["Immagini da non mandare su GitHub:"]
    righe += [f"  {t.riga()}" for t in trovate]
    righe += [
        "",
        "Le prove macOS si scrivono a testo; le catture si fanno su Linux (Xvfb) o nelle VM, della sola finestra (docs/catture-immagini.md).",
        "Una cattura della sola finestra, fatta su Linux o in una VM, che ha la misura di uno schermo passa se nello stesso commit (o prima)",
        f"c'è, nella sua cartella o in una sopra, un file {FILE_PROVENIENZA} con questa voce (docs/catture-immagini.md):",
        "    {\"catture\": [{\"file\": \"nome.png\", \"sha256\": \"<SHA-256>\", \"macchina\": \"linux\" | \"vm-linux\" | \"vm-windows\",",
        "                   \"cattura\": \"finestra\", \"come\": \"Xvfb, profilo isolato, ritaglio della finestra\"}]}",
        "I segni di macOS, il nome da Mac e le misure dei Mac non si scusano mai: un'immagine fatta su un Mac si toglie dal commit.",
        "L'elenco per SHA-256 in tools/catture-eccezioni.json è chiuso: vale solo per le immagini che c'erano prima del controllo.",
    ]
    visti = {t.percorso: t.sha256 for t in trovate if t.regola == "schermo"}
    righe += [f"  SHA-256 di {percorso}: {sha}" for percorso, sha in sorted(visti.items())]
    return "\n".join(righe)


def comando_albero(argomenti: argparse.Namespace) -> int:
    trovate = scansiona_albero(Path(argomenti.radice), carica_elenco(Path(argomenti.elenco)))
    if trovate:
        print(messaggio(trovate), file=sys.stderr)
        return 1
    return 0


def comando_file(argomenti: argparse.Namespace) -> int:
    elenco = carica_elenco(Path(argomenti.elenco))
    radice = Path(argomenti.radice).resolve()
    trovate: list[Segnalazione] = []
    for nome in argomenti.percorsi:
        percorso = Path(nome).resolve()
        try:
            relativo = percorso.relative_to(radice).as_posix()
        except ValueError:
            relativo = percorso.name
        dei_file = classifica(relativo, percorso.read_bytes(), elenco, provenienza=ProvenienzaAlbero(radice))
        trovate += dei_file
        if not dei_file:
            print(f"{nome}: passa")
    if trovate:
        print(messaggio(trovate), file=sys.stderr)
        return 1
    return 0


def comando_intervallo(argomenti: argparse.Namespace) -> int:
    radice = Path(argomenti.radice)
    trovate = scansiona_blob(oggetti_da_mandare(argomenti.testa, [argomenti.base], radice), carica_elenco(Path(argomenti.elenco)), radice)
    if trovate:
        print(messaggio(trovate), file=sys.stderr)
        return 1
    return 0


def comando_pre_push(argomenti: argparse.Namespace) -> int:
    elenco = carica_elenco(Path(argomenti.elenco))
    radice = Path(argomenti.radice)
    blobs: list[tuple[str, str, str]] = []
    for riga in sys.stdin.read().splitlines():
        parti = riga.split()
        if len(parti) != 4:
            continue
        _, locale, rif_remoto, remoto = parti
        if set(locale) == {"0"}:  # si cancella un ramo: niente da mandare
            continue
        try:
            blobs += oggetti_da_mandare(locale, da_escludere(remoto, argomenti.remoto or "", radice), radice)
        except RuntimeError as errore:
            print(f"controllo delle immagini: non riesco a elencare cosa mandare per {rif_remoto}: {errore}", file=sys.stderr)
            return 2
    trovate = scansiona_blob(blobs, elenco, radice)
    if trovate:
        print(messaggio(trovate), file=sys.stderr)
        print("\nIl push è fermato. Si toglie l'immagine anche dai commit vecchi del ramo (`git rebase -i`) e si rilancia. "
              "`--no-verify` non è la strada: i controlli delle PR rifanno questo controllo.", file=sys.stderr)
        return 1
    return 0


def parse(argv: list[str] | None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--elenco", default=str(ELENCO), help="file delle eccezioni (predefinito: tools/catture-eccezioni.json)")
    parser.add_argument("--radice", default=str(ROOT), help="radice del repo (predefinita: quella di questo file)")
    sub = parser.add_subparsers(dest="comando", required=True)
    sub.add_parser("albero", help="controlla ogni immagine dell'albero di lavoro").set_defaults(esegui=comando_albero)
    push = sub.add_parser("pre-push", help="hook pre-push di git (legge le righe da stdin)")
    push.add_argument("remoto", nargs="?")
    push.add_argument("url", nargs="?")
    push.set_defaults(esegui=comando_pre_push)
    intervallo = sub.add_parser("intervallo", help="gli oggetti di TESTA che BASE non ha")
    intervallo.add_argument("base")
    intervallo.add_argument("testa")
    intervallo.set_defaults(esegui=comando_intervallo)
    file = sub.add_parser("file", help="classifica i file dati")
    file.add_argument("percorsi", nargs="+")
    file.set_defaults(esegui=comando_file)
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    argomenti = parse(argv)
    try:
        return argomenti.esegui(argomenti)
    except Exception as errore:  # noqa: BLE001 - un guasto del controllo è un'uscita 2, mai un «immagine vietata» (1) né un «passa» (0)
        print(f"controllo delle immagini: {type(errore).__name__}: {errore}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
