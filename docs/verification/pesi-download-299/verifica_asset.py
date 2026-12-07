"""Controlla che il peso mostrato da una scheda sia quello dei file che l'utente scarica.

Per ogni app legge la release indicata dalla scheda (una chiamata API per app, poi la
risposta resta nella cartella di cache), classifica ogni asset con le funzioni di
`tools/aggiorna_release.py` e stampa, per piattaforma, l'asset che dà il minimo e quello
che dà il massimo dell'intervallo, insieme ai file compagnia esclusi. Esce 1 se un
intervallo del catalogo non coincide con quello calcolato sugli asset.
Uso: verifica_asset.py --cache CARTELLA [--app ID ...]
"""

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import aggiorna_release as updater  # noqa: E402

CATALOG = ROOT / "crates/core/curated.json"
APPS = ("solomd", "codenomad", "photocraft", "pdfcraft", "texturecraft", "openpencil", "orca", "zed")


def release_of(repo, tag, cache):
    path = cache / f"{repo.replace('/', '_')}-{tag}.json"
    if not path.exists():
        path.write_text(json.dumps(updater.github(repo, tag=tag)), encoding="utf-8")
    return json.loads(path.read_text(encoding="utf-8"))


def megabytes(value):
    return f"{value / 1_000_000:.1f}"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, required=True, help="cartella fuori dalla repo per le risposte lette")
    parser.add_argument("--app", action="append", default=[], help="ID ripetibile; senza, le otto app del ticket")
    args = parser.parse_args(argv)
    args.cache.mkdir(parents=True, exist_ok=True)
    catalog = {app["id"]: app for app in json.loads(CATALOG.read_text(encoding="utf-8"))}
    errori = 0
    for app_id in args.app or APPS:
        app = catalog[app_id]
        repo = updater.REPO.fullmatch(app["repo"])[1]
        release = app["release"]
        source = updater.SOURCE_TAG.fullmatch(release.get("source") or "")
        tag = source[2] if source else release["version"]
        data = release_of(repo, tag, args.cache)
        atteso, _ = updater.github_release(repo, data)
        pacchetti, compagnia = {}, {}
        for asset in data["assets"]:
            name, size = asset["name"], asset["size"]
            platform = updater.package_platform(name, repo)
            if not platform or type(size) is not int or size <= 0:
                continue
            (compagnia if updater.companion_tool(name, repo) else pacchetti).setdefault(platform, []).append((size, name, asset["browser_download_url"]))
        print(f"== {app_id} {tag} ({repo})")
        for platform, entries in sorted(pacchetti.items()):
            low, high = min(entries), max(entries)
            shown = megabytes(low[0]) if low[0] == high[0] else f"{megabytes(low[0])}–{megabytes(high[0])}"
            print(f"   {platform:8s} {shown:>16s} MB  min {low[1]}  max {high[1]}")
            print(f"            {low[2]}")
            if high is not low:
                print(f"            {high[2]}")
        for platform, entries in sorted(compagnia.items()):
            if platform not in pacchetti:
                continue
            for size, name, url in sorted(entries):
                print(f"   escluso  {platform:8s} {megabytes(size):>16s} MB  {name}")
        catalogo = {entry["platform"]: (entry["size_min"], entry["size_max"]) for entry in release["packages"]}
        calcolato = {entry["platform"]: (entry["size_min"], entry["size_max"]) for entry in atteso["packages"]}
        if catalogo != calcolato:
            errori += 1
            print(f"   NON COINCIDE: catalogo {catalogo} calcolato {calcolato}")
        else:
            print("   coincide col catalogo")
    return 1 if errori else 0


if __name__ == "__main__":
    sys.exit(main())
