#!/usr/bin/env python3
"""Check that launcher binaries were built from a commit: they embed its catalog files byte for byte.

Usage: check-embedded-catalog.py COMMIT BINARY...

The launcher compiles in, with include_str!, the verified-apps list, the catalog edition and the
auto-checked list of apps/shiftanything-tauri-proof, and the version each verified app was proven on (#385).
Each BINARY must contain the four files exactly as
COMMIT has them. This ties a package to the catalog of COMMIT (#369): a build from a commit with another
list or edition fails. It is not a full proof of provenance: two commits with the same catalog files pass.
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FILES = (
    "apps/shiftanything-tauri-proof/verified-platforms.json",
    "apps/shiftanything-tauri-proof/catalog-edition.json",
    "apps/shiftanything-tauri-proof/auto-checked-platforms.json",
    "apps/shiftanything-tauri-proof/verified-versions.json",
)


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(__doc__.strip().splitlines()[2], file=sys.stderr)
        return 2
    commit, binaries = argv[1], argv[2:]
    wanted = {}
    for name in FILES:
        shown = subprocess.run(["git", "-C", str(ROOT), "show", f"{commit}:{name}"], capture_output=True)
        if shown.returncode != 0 or not shown.stdout:
            print(f"error: {name} is missing in {commit}.", file=sys.stderr)
            return 1
        wanted[name] = shown.stdout
    for binary in binaries:
        data = Path(binary).read_bytes()
        for name, content in wanted.items():
            if content not in data:
                print(f"error: {Path(binary).name} does not embed {Path(name).name} of {commit}.", file=sys.stderr)
                return 1
        print(f"PASS {Path(binary).name} embeds the catalog of {commit}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
