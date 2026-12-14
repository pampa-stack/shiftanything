"""Lettura statica degli archivi Linux x64 per l'installazione generica dal dato (9 dic 2026).

Per ogni app che passa lo standard con un `.tar.gz` o uno `.zip`, scarica il file in una cartella nuova,
controlla che l'hash sia quello del dato e ne LEGGE l'elenco senza estrarre niente su disco: dice se
l'archivio ha una cartella intorno ai file (`flat` falso) o no, e quale file è il programma da avviare
(`program`, percorso dentro la cartella dell'app). Dove non è uno solo, l'app resta senza tasto, col motivo.

    python3 -I tools/lettura_archivio_linux.py --esiti docs/verification/standard-installabile/esiti.json \
        --cartella CARTELLA_VUOTA --out letture-linux.json

Le forme che accetta sono le stesse che il launcher rilegge: nomi semplici, nessun `..`, nessun percorso
assoluto, nessun programma dentro un collegamento.
"""

import argparse
import hashlib
import io
import json
import re
import shutil
import sys
import tarfile
import tempfile
import time
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
from standard_installabile import write_json

ARCHIVE_SUFFIXES = (".tar.gz", ".tgz", ".zip", ".deb")
MAX_BYTES = 400 << 20  # nessun pacchetto sopra 400 MiB si scarica per essere letto
WORKERS = 2
BYTES_PER_SECOND = 8 << 20
MIN_FREE = 1 << 30
USER_AGENT = "ShiftAnything-Catalog/1.0"
PART = re.compile(r"[A-Za-z0-9._+@() -]{1,150}")
ELF = b"\x7fELF"


def squash(text):
    return re.sub(r"[^a-z0-9]", "", text.lower())


def choose(app_id, names):
    """Il programma tra `names`: quello col nome esatto dell'app, o l'unico che lo contiene, o l'unico in assoluto."""
    names = [n for n in names if ".so" not in n.rsplit("/", 1)[-1]]
    base = lambda n: squash(n.rsplit("/", 1)[-1])
    for pick in ([n for n in names if base(n) == squash(app_id)], [n for n in names if squash(app_id) in base(n)], names):
        if len(pick) == 1:
            return pick[0]
    return None


def download(url, to, digest, size, *, max_bytes=MAX_BYTES):
    """Scarica `url` in `to`; rifiuta se la lunghezza o l'hash non sono quelli del dato."""
    sha = hashlib.sha256()
    if not 0 < size <= max_bytes:
        raise ValueError("dimensione oltre il limite di lettura")
    total = 0
    start = time.monotonic()
    with urlopen(Request(url, headers={"User-Agent": USER_AGENT}), timeout=120) as response, open(to, "wb") as out:
        while chunk := response.read(1 << 20):
            total += len(chunk)
            if total > size:
                raise ValueError("il file è più lungo di quello del dato")
            sha.update(chunk)
            out.write(chunk)
            delay = start + total / BYTES_PER_SECOND - time.monotonic()
            if delay > 0:
                time.sleep(delay)
    if total != size or sha.hexdigest() != digest:
        raise ValueError("lunghezza o hash diversi da quelli del dato")


def plain(name):
    """Un percorso che il launcher accetta: relativo, senza `..` né parti strane."""
    parts = name.strip("/").split("/")
    return bool(name) and not name.startswith("/") and all(p not in ("", ".", "..") and PART.fullmatch(p) for p in parts)


def members_tar(path):
    """`[(nome, eseguibile, ELF, regolare)]` senza estrarre: legge solo i primi 4 byte dei programmi."""
    rows = []
    with tarfile.open(path, "r:gz") as tar:
        for member in tar:
            if member.isdir():
                continue
            runs = bool(member.mode & 0o111)
            elf = False
            if member.isreg() and runs:
                head = tar.extractfile(member).read(4)
                elf = head == ELF
            rows.append((member.name.removeprefix("./"), runs, elf, member.isreg()))
    return rows


def members_zip(path):
    rows = []
    with zipfile.ZipFile(path) as archive:
        any_exec = any((i.external_attr >> 16) & 0o111 for i in archive.infolist() if not i.is_dir())
        for info in archive.infolist():
            if info.is_dir():
                continue
            mode = info.external_attr >> 16
            regular = (mode & 0o170000) in (0, 0o100000)
            # Uno zip senza nessun bit di esecuzione (Unity): il programma si riconosce dal contenuto, e il launcher lo rende eseguibile.
            runs = bool(mode & 0o111) or (not any_exec and ".so" not in info.filename and info.filename.count("/") <= 2)
            elf = False
            if regular and runs:
                with archive.open(info) as handle:
                    elf = handle.read(4) == ELF
            rows.append((info.filename, runs, elf, regular))
    return rows


def members_deb(path):
    """Come `members_tar`, per il `data.tar` di un `.deb` (xz, gz o zstd, letto in streaming): senza estrarre."""
    import subprocess
    blob = Path(path).read_bytes()
    pos, data, label = 8, None, ""
    while pos + 60 <= len(blob):
        header = blob[pos:pos + 60]
        member, size = header[:16].decode("ascii", "replace").strip().rstrip("/"), int(header[48:58])
        if member.startswith("data.tar"):
            data, label = blob[pos + 60:pos + 60 + size], member
            break
        pos += 60 + size + size % 2
    if data is None:
        raise ValueError("nessun data.tar nel .deb")
    if label.endswith(".zst"):
        data = subprocess.run(["zstd", "-dcq", "--"], input=data, capture_output=True, check=True, timeout=300).stdout
    rows = []
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:*") as tar:
        for member in tar:
            if member.isdir():
                continue
            elf = member.isreg() and bool(member.mode & 0o111) and tar.extractfile(member).read(4) == ELF
            rows.append((member.name.removeprefix("./"), bool(member.mode & 0o111), elf, member.isreg()))
    return rows


def read_deb(app_id, path):
    """Il `.deb` si apre senza root solo se il programma sta in `opt/<cartella>`: quella è la cartella dell'app."""
    rows = [r for r in members_deb(path)]
    elfs = [n for n, _, elf, _ in rows if elf]
    roots = {"/".join(n.split("/")[:2]) for n in elfs if n.startswith("opt/") and n.count("/") >= 2}
    if len(roots) != 1 or any(not n.startswith("opt/") for n in elfs):
        return None, "il programma non sta tutto in una sola cartella opt/ (serve root o un altro percorso)"
    root = roots.pop()
    inside = [n.removeprefix(root + "/") for n in elfs if n.startswith(root + "/")]
    if not all(plain(n) for n, _, _, _ in rows if n.startswith(root + "/")):
        return None, "un nome dentro la cartella non è semplice"
    program = choose(app_id, [n for n in inside if "/" not in n])
    if program is None:
        return None, f"{len(inside)} programmi possibili, nessuno solo col nome dell'app"
    return {"program": program, "flat": True, "deb_root": root}, ""


def read_archive(app_id, path, name):
    """`(lettura, motivo)`: la forma dell'archivio e il programma, o `(None, perché no)`."""
    if name.endswith(".deb"):
        return read_deb(app_id, path)
    rows = members_zip(path) if name.endswith(".zip") else members_tar(path)
    if not rows:
        return None, "archivio vuoto"
    if not all(plain(n) for n, _, _, _ in rows):
        return None, "un nome dentro l'archivio non è semplice"
    tops = {n.split("/")[0] for n, _, _, _ in rows}
    flat = not (len(tops) == 1 and all("/" in n for n, _, _, _ in rows))
    programs = [(n, elf) for n, runs, elf, regular in rows if regular and runs and elf]
    if not flat:
        programs = [(n.split("/", 1)[1], elf) for n, elf in programs]
    if not programs:
        return None, "nessun programma eseguibile (ELF) nell'archivio"
    shallow = [p for p, _ in programs if p.count("/") <= 1]
    program = choose(app_id, shallow) or (programs[0][0] if len(programs) == 1 else None)
    if program is None:
        return None, f"{len(programs)} programmi possibili, nessuno solo col nome dell'app"
    return {"program": program, "flat": flat}, ""


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--esiti", required=True, type=Path)
    parser.add_argument("--cartella", required=True, type=Path, help="vuota: ci si scaricano i file")
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--solo", nargs="*", help="solo questi id")
    parser.add_argument("--strict", action="store_true", help="ferma il giro su errori di trasporto")
    args = parser.parse_args(argv)
    args.cartella.mkdir(parents=True, exist_ok=True)
    if any(args.cartella.iterdir()):
        print("la cartella non è vuota", file=sys.stderr)
        return 1
    esiti = json.loads(args.esiti.read_text(encoding="utf-8"))["systems"]["linux/x64"]
    cards = {c["id"]: c for c in json.loads((Path(__file__).resolve().parents[1] / "crates/core/curated.json").read_text())}
    existing = json.loads(args.out.read_text(encoding="utf-8")) if args.out.is_file() else {}
    readings, jobs = {}, []
    for app_id, row in sorted(esiti.items()):
        if not row.get("passes") or not row["asset"].endswith(ARCHIVE_SUFFIXES) or (args.solo and app_id not in args.solo):
            continue
        identity = {key: row[key] for key in ("tag", "asset", "sha256")}
        old = existing.get(app_id, {})
        if all(old.get(key) == value for key, value in identity.items()) and not old.get("retry"):
            readings[app_id] = old
        else:
            jobs.append((app_id, row, identity))

    def inspect(job):
        app_id, row, identity = job
        repo = cards[app_id]["repo"].removeprefix("https://github.com/").strip("/")
        url = f"https://github.com/{repo}/releases/download/{quote(row['tag'], safe='')}/{quote(row['asset'], safe='')}"
        if shutil.disk_usage(args.cartella).free < MIN_FREE + WORKERS * MAX_BYTES:
            return app_id, {**identity, "retry": True, "why": "spazio insufficiente"}
        try:
            with tempfile.TemporaryDirectory(dir=args.cartella) as folder:
                target = Path(folder) / "package"
                download(url, target, row["sha256"], row["bytes"])
                reading, why = read_archive(app_id, target, row["asset"])
        except (OSError, ValueError, tarfile.TarError, zipfile.BadZipFile) as error:
            if args.strict and isinstance(error, OSError):
                raise
            return app_id, {**identity, "retry": True, "why": f"non letto: {str(error)[:120]}"}
        return app_id, {**identity, **({"archive": reading} if reading else {"why": why})}

    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        for app_id, reading in pool.map(inspect, jobs):
            readings[app_id] = reading
            write_json(args.out, readings)
            print(app_id, reading.get("archive") or reading.get("why", ""))
    write_json(args.out, readings)
    return 0


if __name__ == "__main__":
    sys.exit(main())
