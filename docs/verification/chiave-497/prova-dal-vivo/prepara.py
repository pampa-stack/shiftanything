#!/usr/bin/env python3
"""Prepara le cartelle servite dalla prova #497, con chiavi di prova fatte qui (mai chiavi vere).
Uso: prepara.py CARTELLA_DI_LAVORO
Scrive: chiavi/A, chiavi/B (ID di prova), www-bene, www-sbagliata, www-mancante."""
import importlib.util
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
tool = Path(__file__).resolve().parents[4] / "tools" / "chiave_di_prova.py"
spec = importlib.util.spec_from_file_location("chiave_di_prova", tool)
keys = importlib.util.module_from_spec(spec)
spec.loader.exec_module(keys)
IDS = {"A": "1111111111111111", "B": "2222222222222222"}
for name, key_id in IDS.items():
    keys.make_key(root / "chiavi" / name, key_id)
VERSION = "99.0.0"
PACKAGE = "ShiftAnything-99.0.0-linux-amd64.deb"


def www(folder, files):
    """files: {key ID: signer}. Each latest-<ID>.json offers 99.0.0 signed by `signer`."""
    folder = root / folder
    folder.mkdir(parents=True, exist_ok=True)
    data = b"pacchetto di prova"
    (folder / PACKAGE).write_bytes(data)
    for key_id, signer in files.items():
        signature = keys.sign(root / "chiavi" / signer, data, VERSION, PACKAGE)
        manifest = {"version": VERSION, "notes": "prova", "platforms": {"linux-x86_64-deb": {"signature": signature, "url": f"https://127.0.0.1:18497/{PACKAGE}"}}}
        (folder / f"latest-{key_id}.json").write_text(json.dumps(manifest))


# Le copie con la chiave A leggono latest-<A>.json, quelle con la chiave B latest-<B>.json.
www("www-bene", {IDS["A"]: "A", IDS["B"]: "B"})  # ognuno trova il suo file, firmato dalla sua chiave
www("www-sbagliata", {IDS["A"]: "B"})  # il file della chiave A e' firmato dalla chiave B
www("www-mancante", {IDS["B"]: "B"})  # c'e' solo il file della chiave B: chi ha la A non trova il suo
(root / "www-mancante" / "latest.json").write_text((root / "www-mancante" / f"latest-{IDS['B']}.json").read_text())  # il vecchio nome: non lo legge nessuna copia nuova
print("ok")
