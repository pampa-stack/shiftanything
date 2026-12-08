#!/usr/bin/env python3
"""Refuse an updater signing key that may not sign this version.

Usage: updater-signing-key.py VERSION SIGNING_PUBLIC_KEY

Only registered keys sign: the current key in packaging/updater-public-key.txt, and the key retired on
2026-12-08 in packaging/updater-retired-public-key.txt (its private half was exposed), which signs only
the 0.26.0 bridge, the release that moves launchers 0.22-0.25 to the new key. Any other key, or the
retired key for another version, is refused.
"""
import base64
import binascii
import sys
from pathlib import Path

RETIRED_KEY_ID = "2507AFA05790C9FB"
RETIRED_KEY_FILE = Path(__file__).resolve().parent / "updater-retired-public-key.txt"
CURRENT_KEY_FILE = Path(__file__).resolve().parent / "updater-public-key.txt"
BRIDGE_VERSION = "0.26.0"


def key_id(public_key: str) -> str:
    lines = base64.b64decode(public_key.strip(), validate=True).decode("utf-8").splitlines()
    if len(lines) != 2:
        raise ValueError("unexpected Tauri public key format")
    record = base64.b64decode(lines[1], validate=True)
    if len(record) != 42:
        raise ValueError("unexpected Tauri public key record")
    return record[2:10][::-1].hex().upper()


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__.strip().splitlines()[2], file=sys.stderr)
        return 2
    version, public_key = argv[1], argv[2]
    try:
        signing = key_id(public_key)
    except (ValueError, binascii.Error, UnicodeDecodeError) as error:
        print(f"error: the updater signing key is not a Tauri public key ({error}).", file=sys.stderr)
        return 1
    registered = {CURRENT_KEY_FILE.read_text().strip(), RETIRED_KEY_FILE.read_text().strip()}
    if public_key.strip() not in registered:
        print(f"error: the updater signing key {signing} is not registered (packaging/updater-public-key.txt).", file=sys.stderr)
        return 1
    if signing == RETIRED_KEY_ID and version != BRIDGE_VERSION:
        print(f"error: the retired key {RETIRED_KEY_ID} signs only the {BRIDGE_VERSION} bridge, not {version}.", file=sys.stderr)
        return 1
    print(signing)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
