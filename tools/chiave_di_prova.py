#!/usr/bin/env python3
"""Chiavi di aggiornamento DI PROVA, solo per i test e per le prove su Linux (#497). Mai una chiave vera.

Fa una chiave minisign nuova con l'ID che si vuole e firma un file nel formato di `tauri signer sign` (firma «ED» con hash
BLAKE2b, commento fidato con la versione). La chiave privata resta in un file della cartella di prova, mai su argv.

    chiave_di_prova.py key CARTELLA ID_HEX16      scrive CARTELLA/privata.bin e CARTELLA/pubblica.txt (base64, come updater-public-key.txt)
    chiave_di_prova.py sign CARTELLA FILE VERSIONE scrive FILE.sig, firmato con la chiave di CARTELLA
"""

import base64
import hashlib
import sys
from pathlib import Path

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey


def make_key(directory, key_id):
    """Writes a new test key; returns the public key in the Tauri form (base64 of the two-line text)."""
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    if len(key_id) != 16 or key_id.upper() != key_id or any(c not in "0123456789ABCDEF" for c in key_id):
        raise ValueError("the key ID is 16 uppercase hex digits")
    private = Ed25519PrivateKey.generate()
    seed = private.private_bytes(serialization.Encoding.Raw, serialization.PrivateFormat.Raw, serialization.NoEncryption())
    public = private.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw)
    identifier = bytes.fromhex(key_id)[::-1]
    record = b"Ed" + identifier + public
    text = f"untrusted comment: minisign public key: {key_id}\n{base64.b64encode(record).decode()}\n"
    (directory / "privata.bin").write_bytes(identifier + seed)
    (directory / "privata.bin").chmod(0o600)
    pub = base64.b64encode(text.encode()).decode()
    (directory / "pubblica.txt").write_text(pub + "\n")
    return pub


def sign(directory, data, version, file_name):
    """The contents of a .sig file for `data`, bound to `version`."""
    blob = (Path(directory) / "privata.bin").read_bytes()
    identifier, private = blob[:8], Ed25519PrivateKey.from_private_bytes(blob[8:])
    signature = private.sign(hashlib.blake2b(data).digest())
    comment = f"timestamp:1\tfile:{file_name}\tversion:{version}"
    global_signature = private.sign(signature + comment.encode())
    record = b"ED" + identifier + signature
    text = (
        "untrusted comment: signature from a test key\n"
        f"{base64.b64encode(record).decode()}\n"
        f"trusted comment: {comment}\n"
        f"{base64.b64encode(global_signature).decode()}\n"
    )
    return base64.b64encode(text.encode()).decode()


def main(argv):
    if len(argv) == 4 and argv[1] == "key":
        make_key(argv[2], argv[3])
    elif len(argv) == 5 and argv[1] == "sign":
        file = Path(argv[3])
        Path(f"{file}.sig").write_text(sign(argv[2], file.read_bytes(), argv[4], file.name))
    else:
        print(__doc__, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
