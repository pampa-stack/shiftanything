"""Conta le schede il cui peso cambia tra origin/main e il catalogo di lavoro (#324).

Stampa il numero di schede con almeno una piattaforma cambiata e la tabella
(app, versione, piattaforma, prima, dopo) in MB come la mostra la scheda.
Le versioni cambiate nel frattempo si vedono nella colonna versione.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def before_catalog():
    raw = subprocess.run(
        ["git", "show", "origin/main:crates/core/curated.json"],
        check=True, capture_output=True, text=True, cwd=ROOT,
    ).stdout
    return json.loads(raw)


def weight(entry):
    if entry is None:
        return None
    return round(entry / 1_000_000, 1)


def main():
    after = {app["id"]: app for app in load(ROOT / "crates/core/curated.json")}
    before = {app["id"]: app for app in before_catalog()}
    rows = []
    for app_id in sorted(set(after) & set(before)):
        old = {p["platform"]: p for p in (before[app_id].get("release") or {}).get("packages") or []}
        new = {p["platform"]: p for p in (after[app_id].get("release") or {}).get("packages") or []}
        for platform in sorted(set(old) | set(new)):
            entry_old, entry_new = old.get(platform), new.get(platform)
            sizes_old = (entry_old or {}).get("size_min"), (entry_old or {}).get("size_max")
            sizes_new = (entry_new or {}).get("size_min"), (entry_new or {}).get("size_max")
            if sizes_old == sizes_new:
                continue
            text = lambda pair: "—" if pair[0] is None else (
                f"{weight(pair[0])}" if pair[0] == pair[1]
                else f"{weight(pair[0])}–{weight(pair[1])}")
            rows.append((app_id, (after[app_id].get("release") or {}).get("version") or "—",
                         platform, text(sizes_old), text(sizes_new)))
    print(f"schede cambiate: {len({row[0] for row in rows})} su {len(set(after) & set(before))}")
    print(f"righe cambiate (app/piattaforma): {len(rows)}")
    print()
    print("| App | Versione | Piattaforma | Prima (MB) | Dopo (MB) |")
    print("|---|---|---|---|---|")
    for app_id, version, platform, old, new in rows:
        print(f"| {app_id} {version} | {version} | {platform} | {old} | {new} |")
    return 0 if rows else 1


if __name__ == "__main__":
    sys.exit(main())
