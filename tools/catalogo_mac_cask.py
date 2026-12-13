"""Elenca i cask Homebrew con file Mac nelle release GitHub e prepara la coda di lettura (#577).

    python3 tools/catalogo_mac_cask.py --casks homebrew.json --out target/cask --date 2026-12-13

Parte dall'elenco pubblico dei cask (`formulae.brew.sh/api/cask.json`) e tiene solo i cask con SHA-256 il cui file
Mac arm64 sta nella release GitHub corrente del progetto. Legge le release in blocchi (GraphQL), scarta le
repository già nel catalogo con un'offerta Mac, quelle riservate da altri lotti aperti, i contenuti per adulti e le
release fuori finestra. Scrive `coda.json`, nel formato di `catalogo_mac_linux.py --measured`, e la cache delle release.
Non scarica nessun pacchetto: la lettura è `lettura_statica_mac_linux.py`.
"""

import argparse
import hashlib
import json
import re
import sys
from collections import Counter
from datetime import date
from pathlib import Path
from urllib.parse import unquote, urlsplit

import canali_terzi as third
import controllo_automatico as auto
import controllo_github as github
import standard_installabile as standard
from agente_schema import write_atomic
from catalogo_mac_linux import COPY_FORMATS, SYSTEM, release_asset

# Rapporti dei motivi di scarto, in ordine di arrivo.
REASONS = ("senza_file_github", "senza_formato", "release_assente", "release_diversa", "release_vecchia",
           "adulti", "senza_licenza", "gia_offerta", "riservata")


def cask_files(cask):
    """I file del cask con SHA-256, dal file principale e dalle varianti per versione di macOS."""
    return [row for row in third.homebrew_files(cask) if third.clean_sha(row.get("sha256"))]


def github_choice(cask):
    """`(repo, file)` se un file Mac arm64 del cask sta nelle release GitHub, altrimenti il motivo dello scarto."""
    if cask.get("disabled") or cask.get("deprecated"):
        return None, "senza_file_github"
    kinds = {next(iter(item)) for item in cask.get("artifacts", []) if isinstance(item, dict)}
    if "app" not in kinds:
        return None, "senza_formato"
    pick = third.pick(cask_files(cask), "homebrew", SYSTEM)
    if not pick:
        return None, "senza_formato"
    name = unquote(urlsplit(pick["url"]).path.rsplit("/", 1)[-1])
    suffix = standard.suffix_of(name, SYSTEM)
    if suffix not in COPY_FORMATS or not name.endswith(suffix):
        return None, "senza_formato"
    try:
        repo, tag = release_asset({"url": pick["url"], "asset": name})
    except ValueError:
        return None, "senza_file_github"
    return (repo, tag, pick, name), ""


def reserved(paths):
    """Le repository e i nomi già presi: il catalogo e i dati di altri lotti, passati come JSON delle schede."""
    repos, names = set(), set()
    for path in paths:
        for card in json.loads(Path(path).read_text(encoding="utf-8")):
            if card.get("repo"):
                repos.add(card["repo"].lower().rstrip("/"))
            names.add(card.get("id"))
    return repos, names


def select(casks, cards, entries, verified, extra, today, consent):
    """Le coppie cask/file da misurare e la tabella dei motivi di scarto."""
    by_repo = {repo.casefold(): card for card in cards if (repo := auto.repository(card))}
    mac = entries.get("macos", {}).get("arm64", {})
    taken, _ = reserved(extra)
    chosen, seen, counts = [], set(), Counter()
    for cask in sorted(casks, key=lambda row: row["token"]):
        found, why = github_choice(cask)
        if not found:
            counts[why] += 1
            continue
        repo, tag, pick, name = found
        slug = repo.removeprefix("https://github.com/").casefold()
        card = by_repo.get(slug)
        if card and (card["id"] in consent or auto.proven(verified, SYSTEM, card["id"])
                     or (card["id"] in mac and auto.offers(mac[card["id"]]) and auto.is_fresh(mac[card["id"]], today))):
            counts["gia_offerta"] += 1
            continue
        if repo.lower() in taken and not card:
            counts["riservata"] += 1
            continue
        if slug in seen:
            counts["senza_formato"] += 1  # un solo file per repository: l'altro cask è lo stesso progetto
            continue
        seen.add(slug)
        chosen.append((cask, repo, tag, pick, name, card))
    return chosen, counts


def candidate_id(token, repo):
    """L'identità delle schede nuove da Homebrew: nome del cask e impronta della repository (minuscola)."""
    slug = repo.removeprefix("https://github.com/").lower()
    return f"cask-{token}-{hashlib.sha256(slug.encode()).hexdigest()[:16]}"


def measure(chosen, releases, today, counts):
    rows = []
    for cask, repo, tag, pick, name, card in chosen:
        release = releases.get(repo.removeprefix("https://github.com/").casefold()) or {}
        if release.get("excluded"):
            counts["adulti"] += 1
            continue
        if not release or release.get("unavailable") or release.get("missing") or not standard.stable_release(release):
            counts["release_assente"] += 1
            continue
        if release.get("tag_name") != tag:
            counts["release_diversa"] += 1
            continue
        age = standard.age_days(release, today)
        if age is None or not 0 <= age <= standard.RELEASE_MAX_DAYS:
            counts["release_vecchia"] += 1
            continue
        if not release.get("license") or release["license"] in ("NOASSERTION", "OTHER"):
            counts["senza_licenza"] += 1
            continue
        asset = next((a for a in release.get("assets", [])
                      if a.get("browser_download_url") == pick["url"] and a.get("name") == name), None)
        digest = standard.digest_of(asset) if asset else None
        if not asset or (digest and digest != third.clean_sha(pick["sha256"])):
            counts["release_diversa"] += 1
            continue
        rows.append({
            "id": card["id"] if card else candidate_id(cask["token"], repo), "group": "schede" if card else "candidati",
            "asset": name, "sha256": third.clean_sha(pick["sha256"]), "url": pick["url"], "bytes": asset["size"],
        })
    return rows


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--casks", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--date", required=True)
    parser.add_argument("--also-reserved", type=Path, nargs="*", default=[],
                        help="curated.json di altri lotti aperti: le loro repository non si toccano")
    parser.add_argument("--limit", type=int, default=0, help="legge al massimo questo numero di repository")
    parser.add_argument("--no-network", action="store_true", help="usa solo la cache delle release")
    args = parser.parse_args(argv)
    today = date.fromisoformat(args.date)
    cards, entries, verified = (auto.read_json(path) for path in (auto.CARDS, auto.AUTO, auto.VERIFIED))
    casks = auto.read_json(args.casks)
    chosen, counts = select(casks, cards, entries, verified, args.also_reserved, today, auto.consent_ids())
    if args.limit:
        chosen = chosen[:args.limit]
    cache = standard.BatchReleaseCache(args.out / "releases", today)
    slugs = [repo.removeprefix("https://github.com/") for _, repo, *_ in chosen]
    if args.no_network:
        releases = {slug.lower(): cache.get(slug) for slug in slugs}
        failed = {}
    else:
        releases, failed = {}, {}
        reader = github.Releases()
        # GitHub rifiuta i blocchi da 100 con molte release: 20 per richiesta passano.
        for start in range(0, len(slugs), 20):
            found, errors = cache.batch(slugs[start:start + 20], lambda repos, save: reader.read(repos, save))
            releases.update(found)
            failed.update(errors)
    rows = measure(chosen, releases, today, counts)
    args.out.mkdir(parents=True, exist_ok=True)
    write_atomic(args.out / "coda.json", json.dumps({"date": today.isoformat(), "packages": rows}, indent=1) + "\n")
    summary = {"cask": len(casks), "da_misurare": len(chosen), "in_coda": len(rows), "release_non_lette": len(failed),
               "schede": sum(row["group"] == "schede" for row in rows),
               "candidati": sum(row["group"] == "candidati" for row in rows), "scarti": dict(counts)}
    print(json.dumps(summary, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
