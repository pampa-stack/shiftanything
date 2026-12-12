#!/usr/bin/env python3
"""Controllo: nei file che finiscono nell'app o nella release non c'è un percorso locale né un nome di persona.

Uso (tutte le opzioni si sommano):
  SHIFT_NOMI_PERSONE="Nome Uno,Nome Due" python3 tools/controllo_percorsi_personali.py            # i file del repo che entrano nell'app
  ... --assets DIR                       # tutti i file della cartella di release, prima dell'upload
  ... --file FILE [--file FILE ...]      # un file qualunque: un binario, le note di release (release-notes.md), il catalogo firmato
  ... --solo-assets                      # senza i file del repo (la seconda passata, sui file messi a mano)

`SHIFT_NOMI_PERSONE` è OBBLIGATORIA: nomi separati da virgola o a capo, mai nel repo. Se manca o è fatta di soli spazi il controllo
si ferma con 2: senza l'elenco la metà dei nomi non si cercherebbe e un «OK» direbbe il falso.

Cosa cerca, dopo aver tolto le scritture protette (`\\/`, `\\uXXXX`, `%2F`, barre rovesciate raddoppiate):
- `/Users/<nome>` e `/home/<nome>`, anche con `file:///`, `//`, `/mnt/c/` e `/c/` davanti, `C:\\Users\\<nome>`, maiuscole o minuscole,
  nomi con lettere non ASCII (`Nicolò`), con apostrofo tra due lettere (`D'Angelo`) o trattino (`Anne-Marie`);
- ogni nome dell'elenco come parola intera, senza distinguere maiuscole;
- nei binari, i percorsi di build che il compilatore lascia: `.../cargo/registry/`, `.../cargo/git/`, `.../rustup/toolchains/` e i file `.rs` sotto una
  radice della macchina (`C:\\sq\\cargo\\registry\\...`, `/home/x/.cargo/registry/...`): anche senza un nome di persona mostrano che `--remap-path-prefix` non c'era.
Sono nomi finti, non persone: `testuser`, `a`, `A B`. NON è un nome finto `runner`: `/home/runner/work/...` è il percorso di una build.

Dove guarda:
- file di testo (riga per riga, in UTF-8 e UTF-16 LE/BE con o senza BOM: si cerca in tutte le decodifiche): `crates/core/*.json`, tutto ciò che entra nell'app da
  `apps/shiftanything-tauri-proof/` (i `*.json` e `frontend/` per intero: html, js, css, json, svg, txt, md, xml, map, webmanifest, csv),
  `assets/catalog-media/manifest.json` (entra nel binario con `include_str!`), `packaging/*.json`;
  nella cartella di release: `*.json`, `*.txt`, `*.md`, `*.signed` (note e catalogo anche in UTF-16);
- binari (byte grezzi, UTF-8 e UTF-16 LE/BE: il percorso di un setup NSIS o di un `.exe` è in UTF-16): ogni altro file, e ciò che sta DENTRO
  `.tar.gz/.tgz/.tar.xz/.tar.bz2/.zip/.deb` (anche l'archivio dell'aggiornamento Mac con l'app dentro);
- il setup NSIS (`*-setup.exe`) si apre con `7zz` (`brew install sevenzip`; senza, il controllo si ferma) e si leggono i file dentro;
- `.dmg` e AppImage sono compressi: di quelli si leggono solo i byte grezzi. I binari che contengono si controllano con
  `--file` PRIMA di impacchettarli (lo fa `packaging/package-tauri-updater.sh` per l'app Mac e per il launcher del `.deb`, e
  `packaging/windows/release-nsis.ps1` per l'`.exe`). Le build di release mettono `--remap-path-prefix` (`packaging/remap-paths.sh`)
  e questo controllo è la prova che l'abbiano fatto.
- un `.deb` con `data.tar.zst` si apre con `zstd` (da installare, `brew install zstd`): senza, il controllo si ferma e lo dice, non salta.

Il rapporto non scrive mai un percorso assoluto né il nome trovato: solo `etichetta:riga` (o `etichetta @offset UTF-16`) e il tipo di
ritrovamento. L'etichetta è un percorso relativo al repo, `assets/<file>` o il nome del file.
Esce con 0 se è pulito, 1 se trova qualcosa, 2 se manca l'elenco dei nomi, una cartella, un file o un contenitore non si apre.
"""
from __future__ import annotations

import argparse
import io
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
VARIABILE_NOMI = "SHIFT_NOMI_PERSONE"

# Nomi finti dei test: non sono persone. `runner` NON c'è: è la home delle build di GitHub Actions.
# I profili di sistema (`Public`, `Default`, `All Users`, `Shared`) non sono persone.
NOMI_FINTI = {"testuser", "a", "a b", "public", "default", "default user", "all users", "shared"}
ESTENSIONI_WEB = r"webp|png|jpe?g|svg|gif|ico|css|js|mjs|json|html?|woff2?|mp4|webm"

# L'apostrofo (dritto o tipografico) vale solo tra due lettere (`D'Angelo`): mai a inizio o fine nome
# e mai davanti a un operatore, così `'/home/logo.png'+'/api'` resta codice e non diventa un percorso.
NOME = r"(?:[^\s/\\\"<>|:*?%{}$()\[\]@;,'’]|(?<=[^\W\d_])['’](?=[^\W\d_]))+"
UNIX = re.compile(rf"(?<![A-Za-z0-9._~-])(?P<radice>(?:/cygdrive/[a-z]|/mnt/[a-z]|/[a-z])?/(?:users|home))/(?P<nome>{NOME})(?=[/\\]|$|[\s\"'<>,;)\]}}])", re.I)
WINDOWS = re.compile(rf"(?<![A-Za-z0-9])[A-Za-z]:[\\/]+users[\\/]+(?P<nome>{NOME}(?: [A-Z](?![\w]))?)", re.I)
# Nei binari i percorsi sono attaccati ad altre stringhe (nessun carattere prima da guardare) e finiscono sempre in un'altra cartella.
# Nei binari il nome può avere spazi e apostrofi tra due lettere (`C:\\Users\\Mario Rossi\\AppData`,
# `C:\\Users\\Mario D'Angelo\\AppData`): si legge fino alla barra che segue. Il trattino c'era già (`Anne-Marie`).
NOME_BIN = r"(?:[^\x00-\x1f/\\\"<>|:*?%{}$()\[\]@;,'’]|(?<=[^\W\d_])['’](?=[^\W\d_])){1,64}"
UNIX_BIN = re.compile(rf"(?:/cygdrive/[a-z]|/mnt/[a-z]|/[a-z])?/(?:users|home)/(?P<nome>{NOME_BIN})/", re.I)
WINDOWS_BIN = re.compile(rf"[A-Za-z]:[\\/]+users[\\/]+(?P<nome>{NOME_BIN})[\\/]", re.I)

# I percorsi che il compilatore lascia nel programma: la cartella di Cargo (registry, git), quella di rustup e i file `.rs` sotto una radice
# della macchina (un disco con la lettera, /Users, /home, /root, /opt, ...). Non contengono sempre un nome di persona (`C:\\sq\\cargo\\registry`)
# ma sono il segno che `--remap-path-prefix` non c'era. Rimappati diventano `/cargo/registry/...`, `/shiftanything/...rs`, `/rustc/<hash>/...`: radici
# che qui non compaiono.
RADICI_MACCHINA = r"(?:[A-Za-z]:[\\/]|/(?:Users|home|root|opt|var|mnt|tmp|private|Volumes|builds?|srv)/)"
PERCORSO_BUILD = re.compile(RADICI_MACCHINA + r"[^\x00\r\n\"<>|*?]{0,300}?(?:[\\/]\.?cargo[\\/](?:registry|git)[\\/]|[\\/]\.?rustup[\\/]toolchains[\\/]|\.rs\b)", re.I)

# Il nome sul certificato Apple con cui si firma l'app (`Developer ID Application: <nome> (<team>)`) sta per forza nella firma del
# programma e del .dmg, e Gatekeeper lo mostra a chi apre l'app: è pubblico per come funziona la firma, non un dato lasciato per errore.
CERTIFICATO_APPLE = re.compile(r"Developer ID (?:Application|Installer): (?P<nome>[^\x00-\x1f(),]{1,128}) \([A-Z0-9]{10}\)")

SUFFISSI_TESTO = {".json", ".html", ".htm", ".js", ".mjs", ".css", ".txt", ".md", ".svg", ".signed", ".toml", ".yml", ".yaml", ".xml",
                  ".map", ".webmanifest", ".csv"}
CONTENITORI_TAR = (".tar.gz", ".tgz", ".tar.xz", ".tar.bz2", ".tar")
MAX_BYTE = 2 << 30
BLOCCO = 8 << 20
SOVRAPPOSIZIONE = 4096


class NonSiApre(Exception):
    """Un file o un contenitore che non si può leggere: il controllo si ferma, non salta in silenzio."""


def nomi_da_ambiente(ambiente=None) -> list[str]:
    grezzo = (os.environ if ambiente is None else ambiente).get(VARIABILE_NOMI, "")
    return [n.strip() for n in re.split(r"[,\n]", grezzo) if n.strip()]


def normalizza(riga: str) -> str:
    """Toglie le scritture protette di JSON e URL: `\\/Users\\/x`, `\\u002FUsers`, `%2FUsers`, `C:\\\\Users`."""
    for _ in range(4):  # le scritture si annidano: `%5C%2F` è `\\/`, e `\\/` è `/`; si toglie uno strato alla volta finché non cambia più
        prima = riga
        riga = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: chr(int(m.group(1), 16)), riga)
        riga = re.sub(r"\\x([0-9a-fA-F]{2})", lambda m: chr(int(m.group(1), 16)), riga)
        riga = riga.replace("\\/", "/")
        riga = unquote(riga, errors="replace")
        riga = re.sub(r"\\{2,}", r"\\", riga)
        if riga == prima:
            break
    return riga


def e_finto(nome: str, radice: str = "", seguito_da_separatore: bool = True) -> bool:
    nome = nome.strip().strip("'’")
    if not re.search(r"[A-Za-zÀ-ÖØ-öø-ÿ0-9]", nome):
        return True
    if nome.casefold() in NOMI_FINTI:
        return True
    # `/home/logo.png`, `/home/index.html`: un indirizzo di una pagina, non una cartella personale. Con una cartella dopo, no.
    return (not seguito_da_separatore and radice.casefold() == "/home"
            and re.search(rf"\.(?:{ESTENSIONI_WEB})$", nome, re.I) is not None)


def _modelli_nomi(nomi):
    return [re.compile(r"(?<![\w])" + re.escape(n) + r"(?![\w])", re.IGNORECASE) for n in nomi]


def cerca_riga(riga: str, modelli_nomi) -> list[str]:
    """I tipi di ritrovamento in una riga di testo (mai i nomi trovati)."""
    visto = normalizza(riga)
    trovati = []
    for m in UNIX.finditer(visto):
        dopo = visto[m.end():m.end() + 1]
        if not e_finto(m.group("nome"), m.group("radice"), dopo in ("/", "\\")):
            trovati.append("percorso /Users o /home con un nome di persona")
    for m in WINDOWS.finditer(visto):
        if not e_finto(m.group("nome")):
            trovati.append("percorso C:\\Users\\<nome>")
    if any(m.search(visto) for m in modelli_nomi):
        trovati.append(f"nome di persona dall'elenco {VARIABILE_NOMI}")
    return trovati


def cerca(testo: str, nomi: list[str]) -> list[tuple[int, str]]:
    """(riga, tipo) di ogni ritrovamento in un testo."""
    modelli = _modelli_nomi(nomi)
    return [(n, tipo) for n, riga in enumerate(testo.splitlines(), 1) for tipo in cerca_riga(riga, modelli)]


def _letture_testo(percorso: Path) -> list[str]:
    """Tutte le letture di un file di testo: UTF-8 e UTF-16 (LE e BE), con o senza BOM.

    Un byte NUL non fa saltare la lettura UTF-8: si cerca in tutte le decodifiche e non
    se ne sceglie una sola, così un UTF-8 con un NUL dentro e un UTF-16 senza BOM si trovano comunque.
    """
    dati = percorso.read_bytes()
    if dati.startswith(b"\xff\xfe"):
        dati = dati[2:]
    elif dati.startswith(b"\xfe\xff"):
        dati = dati[2:]
    elif dati.startswith(b"\xef\xbb\xbf"):
        dati = dati[3:]
    return [dati.decode("utf-8", errors="replace"), dati.decode("utf-16-le", errors="replace"),
            dati.decode("utf-16-be", errors="replace")]


def _percorso_relativo_tra_virgolette(testo: str, inizio: int) -> bool:
    """Tutta la stringa tra due virgolette uguali è un percorso relativo, con al più `:riga` in fondo:
    `"netbox/users/models/tokens.py:28"` è una fonte citata, non la cartella di una persona.
    `zz/Users/...`, `"zz/home/<nome>/file` senza la virgoletta di chiusura e l'inizio del blocco restano trovati."""
    i = inizio
    while i > 0 and (testo[i - 1].isalnum() or testo[i - 1] in "._~-"):
        i -= 1
    if not (0 < i < inizio and testo[i - 1] in "\"'"):
        return False
    fine = testo.find(testo[i - 1], inizio, inizio + 300)
    return fine != -1 and re.fullmatch(r"[\w.~-]+(?:/[\w.~-]+)+(?::\d+)?", testo[i:fine]) is not None


SCHEMI_INDIRIZZO = {"http", "https", "ftp", "ftps", "sftp", "file", "ws", "wss", "git", "ssh", "svn", "s3", "gs", "data", "blob"}


def _schema_di_un_indirizzo(testo: str, inizio: int) -> bool:
    """`https://ruffle.rs/`: la «lettera di unità» `s:` è la fine di uno schema di indirizzo noto seguito da `//`, non un disco.
    `zzC://work/src/main.rs` (schema sconosciuto) e `C:\\x` restano trovati."""
    if testo[inizio + 1:inizio + 4] != "://":
        return False
    i = inizio
    while i > 0 and testo[i - 1].isascii() and testo[i - 1].isalpha():
        i -= 1
    # Nei binari lo schema è spesso attaccato alla stringa prima (`contributorshttps://vikunja.io/`): conta come finisce la parola.
    parola = testo[i:inizio + 1].casefold()
    return any(parola.endswith(schema) for schema in SCHEMI_INDIRIZZO)


def _percorso_gia_rimappato(testo: str, inizio: int) -> bool:
    """Il percorso intero (all'indietro fino al primo carattere che non sta in un percorso) comincia da una radice rimappata
    (`/cargo/registry/src/.../serde/src/private/de.rs`): la radice trovata è un tratto in mezzo, non la macchina di chi ha compilato."""
    i = inizio
    while i > 0 and (testo[i - 1].isalnum() or testo[i - 1] in "._~-/"):
        i -= 1
    return i < inizio and re.match(r"/(?:cargo/(?:registry|git)|rustc|shiftanything)/", testo[i:inizio + 1]) is not None


def cerca_binario_testo(testo: str, modelli_nomi) -> list[tuple[int, str]]:
    """(posizione, tipo) in un pezzo di un binario già decodificato."""
    trovati = []
    for m in UNIX_BIN.finditer(testo):
        if not e_finto(m.group("nome")) and not _percorso_relativo_tra_virgolette(testo, m.start()):
            trovati.append((m.start(), "percorso /Users o /home con un nome di persona"))
    for m in WINDOWS_BIN.finditer(testo):
        if not e_finto(m.group("nome")):
            trovati.append((m.start(), "percorso C:\\Users\\<nome>"))
    # Dopo un ritrovamento scartato si riparte dal carattere seguente, così un percorso vero dentro lo stesso tratto non si perde.
    pos = 0
    while (m := PERCORSO_BUILD.search(testo, pos)) is not None:
        pos = m.start() + 1
        if m.group(0)[0] == "/" and (_percorso_relativo_tra_virgolette(testo, m.start())
                                     or _percorso_gia_rimappato(testo, m.start())):
            continue
        if _schema_di_un_indirizzo(testo, m.start()):
            continue
        trovati.append((m.start(), "percorso di build (cargo, rustup o sorgente) sulla macchina di chi ha compilato"))
        pos = m.end()
    # Vale solo se il soggetto intero è uno dei nomi dell'elenco (chi firma): `Acme, autore Mario Rossi` resta trovato.
    certificati = [m.span("nome") for m in CERTIFICATO_APPLE.finditer(testo)
                   if any(modello.fullmatch(m.group("nome")) for modello in modelli_nomi)]
    for modello in modelli_nomi:
        for m in modello.finditer(testo):
            if not any(a <= m.start() and m.end() <= b for a, b in certificati):
                trovati.append((m.start(), f"nome di persona dall'elenco {VARIABILE_NOMI}"))
                break
    return trovati


def controlla_flusso(flusso, etichetta: str, modelli_nomi) -> list[str]:
    """Un binario a blocchi, in UTF-8 e in UTF-16 (LE e BE, le due allineature)."""
    problemi, inizio, coda = [], 0, b""
    while True:
        blocco = flusso.read(BLOCCO)
        if not blocco:
            break
        dati = coda + blocco
        base = inizio - len(coda)
        letture = (("UTF-8", dati.decode("utf-8", "replace"), 1, 0), ("UTF-16", dati.decode("utf-16-le", "ignore"), 2, 0),
                   ("UTF-16", dati[1:].decode("utf-16-le", "ignore"), 2, 1),
                   ("UTF-16", dati.decode("utf-16-be", "ignore"), 2, 0), ("UTF-16", dati[1:].decode("utf-16-be", "ignore"), 2, 1))
        for nome_codifica, testo, passo, scarto in letture:
            for posizione, tipo in cerca_binario_testo(testo, modelli_nomi):
                # La stessa posizione trovata due volte (sovrapposizione fra blocchi) è una riga sola: l'insieme finale la unisce.
                problemi.append(f"{etichetta} @{max(0, base + scarto + posizione * passo)} {nome_codifica}: {tipo}")
        inizio += len(blocco)
        coda = dati[-SOVRAPPOSIZIONE:]
    return sorted(set(problemi))


def _ar_membri(dati: bytes):
    if not dati.startswith(b"!<arch>\n"):
        raise NonSiApre("un .deb che non è un archivio ar")
    posizione = 8
    while posizione + 60 <= len(dati):
        nome = dati[posizione:posizione + 16].decode("ascii", "replace").strip().rstrip("/")
        try:
            grandezza = int(dati[posizione + 48:posizione + 58].decode("ascii").strip())
        except ValueError as errore:
            raise NonSiApre("un .deb con un'intestazione ar rovinata") from errore
        corpo = dati[posizione + 60:posizione + 60 + grandezza]
        yield nome, corpo
        posizione += 60 + grandezza + (grandezza & 1)


def _decomprimi_zst(corpo: bytes) -> bytes:
    programma = shutil.which("zstd") or shutil.which("unzstd")
    if not programma:
        raise NonSiApre("un .deb con data.tar.zst: serve il programma zstd (brew install zstd)")
    risultato = subprocess.run([programma, "-dc"], input=corpo, capture_output=True, check=False)
    if risultato.returncode:
        raise NonSiApre("un data.tar.zst che zstd non legge")
    return risultato.stdout


def _apri_setup_nsis(percorso: Path, etichetta: str, modelli) -> list[str]:
    """Un setup NSIS è compresso: lo si apre con 7z (7zz, 7z o 7za) in una cartella temporanea e si leggono i file che contiene."""
    programma = shutil.which("7zz") or shutil.which("7z") or shutil.which("7za")
    if not programma:
        raise NonSiApre(f"{etichetta}: serve 7zz per aprire il setup NSIS (brew install sevenzip)")
    problemi: list[str] = []
    with tempfile.TemporaryDirectory(prefix="controllo-setup-") as cartella:
        risultato = subprocess.run([programma, "x", "-y", f"-o{cartella}", str(percorso)], capture_output=True, check=False)
        if risultato.returncode:
            raise NonSiApre(f"{etichetta}: il setup NSIS non si apre con 7z")
        radice = Path(cartella)
        for file in sorted(p for p in radice.rglob("*") if p.is_file() and not p.is_symlink()):
            with file.open("rb") as flusso:
                problemi += controlla_flusso(flusso, f"{etichetta}!{file.relative_to(radice).as_posix()}", modelli)
    return problemi


def _tar_da_byte(corpo: bytes):
    return tarfile.open(fileobj=io.BytesIO(corpo), mode="r:*")


def controlla_contenitore(percorso: Path, etichetta: str, modelli, profondita=0) -> list[str] | None:
    """I problemi dentro un archivio, o None se non è un archivio che sappiamo aprire."""
    nome = percorso.name.lower()
    problemi: list[str] = []
    try:
        if nome.endswith(CONTENITORI_TAR):
            with tarfile.open(percorso, mode="r:*") as archivio:
                for membro in archivio:
                    if membro.isfile() and membro.size <= MAX_BYTE:
                        problemi += controlla_flusso(archivio.extractfile(membro), f"{etichetta}!{membro.name}", modelli)
            return problemi
        if re.search(r"-setup\.exe$", nome):
            return _apri_setup_nsis(percorso, etichetta, modelli) + controlla_flusso(percorso.open("rb"), etichetta, modelli)
        if nome.endswith(".zip"):
            with zipfile.ZipFile(percorso) as archivio:
                for info in archivio.infolist():
                    if not info.is_dir() and info.file_size <= MAX_BYTE:
                        with archivio.open(info) as dentro:
                            problemi += controlla_flusso(dentro, f"{etichetta}!{info.filename}", modelli)
            return problemi
        if nome.endswith(".deb"):
            for membro, corpo in _ar_membri(percorso.read_bytes()):
                if membro.startswith(("data.tar", "control.tar")):
                    if membro.endswith(".zst"):
                        corpo = _decomprimi_zst(corpo)
                        apri = _tar_da_byte(corpo)
                    else:
                        apri = _tar_da_byte(corpo)
                    with apri as archivio:
                        for voce in archivio:
                            if voce.isfile() and voce.size <= MAX_BYTE:
                                problemi += controlla_flusso(archivio.extractfile(voce), f"{etichetta}!{membro}!{voce.name}", modelli)
                else:
                    problemi += controlla_flusso(io.BytesIO(corpo), f"{etichetta}!{membro}", modelli)
            return problemi
    except (tarfile.TarError, zipfile.BadZipFile, EOFError, OSError) as errore:
        raise NonSiApre(f"{etichetta}: un archivio che non si legge ({errore.__class__.__name__})") from errore
    return None


def controlla_file(percorso: Path, etichetta: str, nomi: list[str]) -> list[str]:
    """Un file: di testo riga per riga, un archivio aperto, altrimenti byte grezzi."""
    modelli = _modelli_nomi(nomi)
    try:
        dentro = controlla_contenitore(percorso, etichetta, modelli)
        if dentro is not None:
            return dentro
        if percorso.suffix.lower() in SUFFISSI_TESTO:
            problemi = set()
            for testo in _letture_testo(percorso):
                problemi.update(f"{etichetta}:{riga}: {tipo}" for riga, tipo in cerca(testo, nomi))
            return sorted(problemi)
        with percorso.open("rb") as flusso:
            return controlla_flusso(flusso, etichetta, modelli)
    except OSError as errore:
        raise NonSiApre(f"{etichetta}: illeggibile ({errore.__class__.__name__})") from errore


def file_del_repo(radice: Path) -> list[Path]:
    """I file di testo del repo che finiscono nell'app (i binari d'immagine e i font non contengono percorsi di testo)."""
    app = radice / "apps" / "shiftanything-tauri-proof"
    trovati: list[Path] = []
    trovati += sorted(radice.glob("crates/core/*.json"))
    trovati += sorted(app.glob("*.json"))
    for suffisso in (".html", ".js", ".css", ".json", ".svg", ".mjs", ".txt", ".md", ".xml", ".map", ".webmanifest", ".csv"):
        trovati += sorted((app / "frontend").rglob(f"*{suffisso}"))
    trovati += sorted(radice.glob("assets/catalog-media/manifest.json"))
    trovati += sorted(radice.glob("packaging/*.json"))
    visti, unici = set(), []
    for p in trovati:
        if p.is_file() and p not in visti:
            visti.add(p)
            unici.append(p)
    return unici


def file_della_release(cartella: Path) -> list[Path]:
    """Tutti i file della cartella di release, a ogni profondità: tutto ciò che si carica."""
    return sorted(p for p in cartella.rglob("*") if p.is_file() and not p.is_symlink())


def controlla(file: list[Path], radice: Path, nomi: list[str]) -> list[str]:
    """Il rapporto per i file del repo (etichetta = percorso relativo alla radice)."""
    problemi: list[str] = []
    for percorso in file:
        try:
            etichetta = percorso.relative_to(radice).as_posix()
        except ValueError:
            etichetta = percorso.name
        problemi += controlla_file(percorso, etichetta, nomi)
    return problemi


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--assets", help="cartella di release da controllare prima dell'upload")
    parser.add_argument("--file", action="append", default=[], help="un file da controllare (binario, note, catalogo firmato); ripetibile")
    parser.add_argument("--solo-assets", action="store_true", help="non controllare i file del repo")
    parser.add_argument("--repo", default=str(ROOT), help="radice del repo (per i test)")
    argomenti = parser.parse_args(argv)
    nomi = nomi_da_ambiente()
    if not nomi:
        print(f"Imposta {VARIABILE_NOMI} (i nomi di persona da cercare, separati da virgola o a capo; non vuota): "
              "senza l'elenco il controllo non è valido.", file=sys.stderr)
        return 2
    radice = Path(argomenti.repo)
    problemi: list[str] = []
    contati = 0
    try:
        if not argomenti.solo_assets:
            elenco = file_del_repo(radice)
            contati += len(elenco)
            problemi += controlla(elenco, radice, nomi)
        if argomenti.assets:
            cartella = Path(argomenti.assets)
            if not cartella.is_dir():
                print("La cartella di release non esiste.", file=sys.stderr)
                return 2
            elenco = file_della_release(cartella)
            if not elenco:
                print("La cartella di release è vuota: niente da controllare.", file=sys.stderr)
                return 2
            contati += len(elenco)
            for percorso in elenco:
                problemi += controlla_file(percorso, "assets/" + percorso.relative_to(cartella).as_posix(), nomi)
        for indicato in argomenti.file:
            percorso = Path(indicato)
            if not percorso.is_file():
                print(f"Il file {percorso.name} non esiste.", file=sys.stderr)
                return 2
            contati += 1
            problemi += controlla_file(percorso, percorso.name, nomi)
    except NonSiApre as errore:
        print(f"CONTROLLO FERMO: {errore}", file=sys.stderr)
        return 2
    if problemi:
        print("CONTROLLO KO: percorso locale o nome di persona nei file che escono dal repo:", file=sys.stderr)
        print("\n".join(problemi[:50]), file=sys.stderr)
        return 1
    print(f"CONTROLLO OK: {contati} file senza percorsi locali né nomi di persona ({len(nomi)} nomi cercati)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
