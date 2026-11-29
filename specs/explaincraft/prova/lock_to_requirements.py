#!/usr/bin/env python3
"""Turn deepwiki-open's api/poetry.lock into a requirements file with hashes.

Uso:  python3 -I lock_to_requirements.py <poetry.lock> > requirements.txt

Tiene solo i pacchetti del gruppo "main", con versione esatta e tutti gli hash
del lock (ruote e sorgenti), così `pip install --require-hashes` o
`uv pip install --require-hashes` installano esattamente ciò che il lock
descrive. Non legge niente dalla rete. Il file è dato di terzi: lo si legge
come TOML, non lo si esegue.
"""
import sys
import tomllib


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    with open(sys.argv[1], "rb") as f:
        lock = tomllib.load(f)
    lines = []
    for pkg in sorted(lock["package"], key=lambda p: p["name"].lower()):
        if "main" not in pkg.get("groups", ["main"]):
            continue
        hashes = sorted({f["hash"] for f in pkg.get("files", [])})
        line = f'{pkg["name"]}=={pkg["version"]}'
        marker = pkg.get("markers")
        if isinstance(marker, str) and marker:
            line += f" ; {marker}"
        for h in hashes:
            line += f" \\\n    --hash={h}"
        lines.append(line)
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
