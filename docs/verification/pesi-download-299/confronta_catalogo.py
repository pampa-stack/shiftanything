"""Confronta il catalogo di lavoro con quello di un altro ramo, app per app.

Nessuna app deve perdere pacchetti, piattaforme o versioni; il confronto stampa anche
gli intervalli di peso cambiati. Uso: confronta_catalogo.py [base] [lavoro].
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import aggiorna_release as updater  # noqa: E402

CATALOG = "crates/core/curated.json"


def load(ref):
    if ref == "lavoro":
        return json.loads((ROOT / CATALOG).read_text(encoding="utf-8"))
    out = subprocess.run(["git", "show", f"{ref}:{CATALOG}"], cwd=ROOT, check=True, capture_output=True, text=True)
    return json.loads(out.stdout)


def packages(app):
    return {entry["platform"]: (entry.get("size_min"), entry.get("size_max"))
            for entry in (app.get("release") or {}).get("packages") or []}


def megabytes(value):
    return "?" if value is None else f"{value / 1_000_000:.1f}"


def interval(pair):
    """Intervallo in MB; size_min o size_max assenti (null) restano un «?» invece di fermare il confronto."""
    low, high = pair
    if high is None:
        high = low
    if low is None:
        low = high
    return megabytes(low) if low == high else f"{megabytes(low)}–{megabytes(high)}"


def main(argv):
    base, head = (argv or ["origin/main", "lavoro"])[:2]
    before = {app["id"]: app for app in load(base)}
    after = {app["id"]: app for app in load(head)}
    persi, cambiate = [], []
    for app_id, old in before.items():
        new = after.get(app_id)
        if new is None:
            persi.append(f"{app_id}: scheda assente")
            continue
        old_release, new_release = old.get("release") or {}, new.get("release") or {}
        old_packages, new_packages = packages(old), packages(new)
        if len(new_packages) < len(old_packages):
            persi.append(f"{app_id}: pacchetti {len(old_packages)} -> {len(new_packages)}")
        if set(new_packages) < set(old_packages):
            persi.append(f"{app_id}: piattaforme {sorted(set(old_packages) - set(new_packages))}")
        old_version, new_version = old_release.get("version"), new_release.get("version")
        if old_version and not new_version:
            persi.append(f"{app_id}: versione {old_version} -> nessuna")
        elif old_version and new_version and (updater.version_key(new_version) or ()) < (updater.version_key(old_version) or ()):
            persi.append(f"{app_id}: versione {old_version} -> {new_version}")
        if old_release != new_release:
            cambiate.append((app_id, old_release, new_release, old_packages, new_packages))
    print(f"base {base}: {len(before)} app; lavoro {head}: {len(after)} app; "
          f"schede nuove: {sorted(set(after) - set(before))}")
    print(f"app con metadati di release cambiati: {len(cambiate)}")
    for app_id, old_release, new_release, old_packages, new_packages in cambiate:
        print(f"- {app_id}: {old_release.get('version')} -> {new_release.get('version')}")
        for platform in sorted(set(old_packages) | set(new_packages)):
            was, now = old_packages.get(platform), new_packages.get(platform)
            print(f"    {platform:8s} {interval(was) if was else '-':>16s} -> {interval(now) if now else '-'}")
    print(f"perdite: {len(persi)}")
    for riga in persi:
        print(f"  {riga}")
    return 1 if persi else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
