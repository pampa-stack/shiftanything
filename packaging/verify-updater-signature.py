#!/usr/bin/env python3
"""Check a Tauri updater signature against a public key, with OpenSSL 3.

Usage: verify-updater-signature.py PUBLIC_KEY FILE VERSION

PUBLIC_KEY is the base64 Tauri public key; FILE.sig must sit next to FILE. The signature and its global
signature (over the trusted comment) must both verify with that key, the key ID must match and the
trusted comment must bind VERSION. SHIFT_OPENSSL names the OpenSSL 3 binary (default: openssl).
Nothing secret passes here: only public keys and signatures.
"""
import base64
import binascii
import hashlib
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ED25519_SPKI_PREFIX = bytes.fromhex("302a300506032b6570032100")


def openssl() -> str:
    binary = os.environ.get("SHIFT_OPENSSL", "openssl")
    try:
        version = subprocess.run([binary, "version"], capture_output=True, text=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError):
        sys.exit(f"error: OpenSSL is unavailable ({binary}); set SHIFT_OPENSSL to an OpenSSL 3 binary.")
    major = version.split()[1].split(".")[0] if version.startswith("OpenSSL ") else ""
    if not major.isdigit() or int(major) < 3:
        sys.exit(f"error: {binary} is not OpenSSL 3 or newer; set SHIFT_OPENSSL.")
    return binary


def verify(binary: str, der: Path, message: bytes, signature: bytes, work: Path) -> bool:
    message_path, signature_path = work / "message", work / "signature"
    message_path.write_bytes(message)
    signature_path.write_bytes(signature)
    result = subprocess.run(
        [binary, "pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-inkey", str(der), "-rawin",
         "-in", str(message_path), "-sigfile", str(signature_path)],
        capture_output=True,
    )
    return result.returncode == 0


def main(argv: list[str]) -> int:
    if len(argv) != 4:
        print(__doc__.strip().splitlines()[2], file=sys.stderr)
        return 2
    public_key, file, version = argv[1], Path(argv[2]), argv[3]
    binary = openssl()
    try:
        record = base64.b64decode(base64.b64decode(public_key.strip(), validate=True).decode().splitlines()[1], validate=True)
        lines = base64.b64decode(Path(f"{file}.sig").read_text().strip(), validate=True).decode().splitlines()
        signature = base64.b64decode(lines[1], validate=True)
        global_signature = base64.b64decode(lines[3], validate=True)
    except (OSError, IndexError, ValueError, binascii.Error, UnicodeDecodeError):
        print(f"error: unreadable public key or signature for {file.name}.", file=sys.stderr)
        return 1
    if len(record) != 42 or record[:2] != b"Ed" or len(signature) != 74 or len(global_signature) != 64:
        print(f"error: unexpected key or signature format for {file.name}.", file=sys.stderr)
        return 1
    if signature[2:10] != record[2:10]:
        print(f"error: {file.name} is signed by another key ID.", file=sys.stderr)
        return 1
    if not lines[2].startswith("trusted comment: ") or f"version:{version}" not in lines[2].split("\t"):
        print(f"error: the signature of {file.name} does not bind version {version}.", file=sys.stderr)
        return 1
    data = file.read_bytes()
    if signature[:2] == b"ED":
        message = hashlib.blake2b(data, digest_size=64).digest()
    elif signature[:2] == b"Ed":
        message = data
    else:
        print(f"error: unknown signature algorithm for {file.name}.", file=sys.stderr)
        return 1
    trusted = lines[2][len("trusted comment: "):].encode()
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        der = work / "key.der"
        der.write_bytes(ED25519_SPKI_PREFIX + record[10:42])
        if not verify(binary, der, message, signature[10:74], work):
            print(f"error: the signature of {file.name} does not verify with the key.", file=sys.stderr)
            return 1
        if not verify(binary, der, signature[10:74] + trusted, global_signature, work):
            print(f"error: the trusted comment of {file.name} does not verify with the key.", file=sys.stderr)
            return 1
    print(f"PASS {file.name} key={record[2:10][::-1].hex().upper()} version={version}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
