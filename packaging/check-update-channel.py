#!/usr/bin/env python3
"""Check that launcher binaries can update themselves: each embeds the update address and the update key.

Usage: check-update-channel.py BINARY...

The launcher compiles in SHIFT_LAUNCHER_UPDATE_ENDPOINT and SHIFT_LAUNCHER_UPDATE_PUBKEY with option_env!. A build
without them still runs, but it never looks for an update again: the Mac builds 0.30.0 to 0.30.2 and the Debian
package 0.30.2 were published like that. Each BINARY (macOS, Linux or Windows) must contain the release address
and the key of packaging/updater-public-key.txt, so a package built without them stops before it is signed.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ENDPOINT = b"https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json"
KEY_FILE = ROOT / "packaging" / "updater-public-key.txt"


def missing(binary: bytes, key: bytes) -> list[str]:
    """What the binary lacks, in words; empty when it can update itself."""
    lacks = []
    if ENDPOINT not in binary:
        lacks.append("the update address (SHIFT_LAUNCHER_UPDATE_ENDPOINT)")
    if not key or key not in binary:
        lacks.append("the update key of packaging/updater-public-key.txt (SHIFT_LAUNCHER_UPDATE_PUBKEY)")
    return lacks


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print(__doc__.strip().splitlines()[2], file=sys.stderr)
        return 2
    try:
        key = KEY_FILE.read_bytes().strip()
    except OSError as error:
        print(f"FAIL cannot read {KEY_FILE}: {error}", file=sys.stderr)
        return 2
    failed = False
    for path in argv[1:]:
        try:
            binary = Path(path).read_bytes()
        except OSError as error:
            print(f"FAIL {path}: cannot read it: {error}", file=sys.stderr)
            failed = True
            continue
        lacks = missing(binary, key)
        if lacks:
            print(f"FAIL {path} lacks {' and '.join(lacks)}: it would never update itself", file=sys.stderr)
            failed = True
        else:
            print(f"PASS {path} has the update address and key")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
