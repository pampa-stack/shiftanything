"""Verifica il canale Windows per il catalogo e per candidati JSONL di #575."""
import argparse
import hashlib
import json
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import quote, urlsplit

import yaml

import canali_catalogo as channels
import canali_terzi as third
import controllo_automatico as auto
import controllo_github as github
import schede_importate as editorial
import schede_installabili as sheets
import standard_installabile as standard
import studio_installa_su_tutte as studio
from agente_schema import validate_agent, write_atomic
from ai_catalogo import AI
from app_nuove_trending import id_libero
from catalogo_remoto import Refused, no_duplicate_keys

SYSTEM = channels.WINDOWS


class ReleaseCache(standard.BatchReleaseCache):
    def path(self, repo):
        owner, name = repo.lower().split("/")
        return studio.percorso_cache(self.directory, f"repo-{owner}/{name}.json")


def manifests(matches, reader):
    for package_id, _, version, folder in matches:
        base = f"{studio.RAW_WINGET}{quote(folder)}/{quote(package_id)}"
        source = base + ".installer.yaml"
        raw = reader(source)
        if raw is None:
            source = base + ".yaml"
            raw = reader(source)
        if raw is None or raw is studio.NON_LETTO:
            yield source, None
            continue
        try:
            rows = list(channels.winget_rows(raw, package_id, version))
        except (ValueError, yaml.YAMLError):
            rows = []
        for row in rows or [None]:
            yield source, row


def manifest_refusal(card, row):
    if row is None:
        return "manifest assente o illeggibile"
    if row["arch"] != "x64":
        return "architettura diversa da x64"
    if not third.clean_sha(row["sha256"]):
        return "SHA-256 del manifest assente o non valido"
    if not channels.same_repo(row["url"], card) or "/releases/download/" not in urlsplit(row["url"]).path:
        return "URL fuori dalle release GitHub della scheda"
    if row["elevation"] not in (None, "elevationProhibited"):
        return "elevazione dichiarata o sconosciuta"
    kind = row["kind"]
    if row["scope"] != "user" and not (
        row["scope"] is None and kind == "zip" and row["nested_kind"] == "portable"
    ):
        return "ambito utente non dimostrato"
    suffix = standard.suffix_of(urlsplit(row["url"]).path, SYSTEM)
    if kind not in {".exe": {"inno", "nullsoft"}, ".msi": {"msi", "wix"}, ".zip": {"zip"}}.get(suffix, ()):
        return "formato non supportato"
    if kind == "zip" and row["nested_kind"] != "portable":
        return "ZIP con installer o contenuto non dichiarato"
    if third.PRE_RELEASE.search(row["version"]):
        return "versione di prova"
    return ""


def package(card, row, release, today, resolve, read_msi, read_hash):
    if release.get("excluded"):
        return release["excluded"], None
    if not standard.stable_release(release):
        return "release GitHub stabile assente", None
    tag = release.get("tag_name")
    if not third.matches_release_version(row["version"], tag):
        return "versione diversa dalla release stabile", None
    asset = next((asset for asset in release.get("assets", [])
                  if asset.get("browser_download_url") == row["url"]
                  and channels.github_release_asset(card, tag, asset)), None)
    if not asset:
        return "URL assente dalla release stabile", None
    if (digest := standard.digest_of(asset)) and digest != third.clean_sha(row["sha256"]):
        return "SHA-256 GitHub diverso dal manifest", None
    # Verifica esclusivamente l'asset indicato dal manifest, anche se la release ha altri file identici.
    _, reason, entry = channels.checked_file(
        card, SYSTEM, row, {**release, "assets": [asset]}, today, resolve, {}, read_msi, read_hash,
    )
    if entry and row["scope"] == "user":
        entry["scope"] = "user"
    return reason, entry


def measure(cards, index, aliases, reader, release_reader, check):
    names, packages = defaultdict(set), {}
    for entry in index:
        package_id, name, _, _ = entry
        packages[package_id] = entry
        for key in {studio.squash(name), studio.squash(package_id.rsplit(".", 1)[-1]),
                    *aliases.get(package_id, ())} - {""}:
            names[key].add(entry)
    evidence, pending = {}, defaultdict(list)
    for card in cards:
        app_id = card["id"]
        evidence[app_id] = []
        if not auto.repository(card):
            evidence[app_id].append({"motivo": "repository GitHub assente"})
            continue
        winget_id = card.get("winget_id")
        if winget_id:
            matches = [packages[winget_id]] if winget_id in packages else []
        else:
            keys = standard.aliases(card) | studio.nomi_di(card)
            matches = sorted({entry for key in keys for entry in names[key]})
        if not matches:
            evidence[app_id].append({"motivo": "nessun abbinamento con l'indice"})
        for source, row in manifests(matches, reader):
            reason = manifest_refusal(card, row)
            if reason:
                evidence[app_id].append({"manifest": source, "motivo": reason})
            else:
                pending[app_id].append((source, row))
    releases, errors = release_reader([card for card in cards if card["id"] in pending])
    accepted = {}
    for card in cards:
        app_id = card["id"]
        for source, row in pending.get(app_id, ()):
            release = releases.get(app_id, {})
            if app_id in errors:
                reason, entry = "release GitHub non letta", None
            elif sheets.license_family(release.get("license") or "") not in sheets.LICENSES:
                reason, entry = release.get("excluded") or "licenza pubblica non riconosciuta", None
            else:
                reason, entry = check(card, row, release)
            evidence[app_id].append({"manifest": source, "url": row["url"], "sha256": row["sha256"],
                                     "versione": row["version"], "motivo": reason})
            if entry:
                accepted[app_id] = {"entry": entry, "manifest": source, "release": release["html_url"],
                                    "arch": row["arch"], "kind": row["kind"], "license": release["license"],
                                    "published_at": release["published_at"], "stars": release["stars"]}
                break
    return accepted, evidence


def candidate_cards(results, sources, cards, ai, controls, today, read_license):
    taxonomy = list(editorial.rules())
    reserved = {card["id"] for card in cards + ai} | sheets.DEFERRED_IDS
    repos = {card["repo"].casefold().rstrip("/") for card in cards + ai if card.get("repo")}
    websites = {card["website"].casefold().rstrip("/") for card in cards if card.get("website")}
    added, refused = {}, {}
    for identity, result in results.items():
        if identity not in sources:
            continue
        source, token = identity.split(":", 1)
        candidate = sources[identity]
        repo = candidate["repo"]
        app_id = id_libero(token.rsplit(".", 1)[-1], reserved)
        if repo.casefold() in repos or id_libero(token.rsplit(".", 1)[-1], set()) in sheets.DEFERRED_IDS:
            refused[identity] = "repository già a catalogo o differito"
            continue
        entry = result["entry"]
        try:
            draft = editorial.card(candidate, source, token, {}, {}, {}, taxonomy)
        except (ValueError, KeyError) as error:
            refused[identity] = str(error)
            continue
        website = draft["homepage"] or repo
        if website.casefold().rstrip("/") in websites:
            refused[identity] = "sito già a catalogo"
            continue
        try:
            license_evidence = read_license(repo, entry["tag"], result["license"])
        except (OSError, ValueError):
            license_evidence = {}
        if not license_evidence:
            refused[identity] = "licenza della versione senza fonte"
            continue
        agent = controls.get(identity)
        if not agent:
            refused[identity] = "controllo agente senza evidenza"
            continue
        if problems := validate_agent(agent, today=today):
            raise ValueError(f"{identity}: {', '.join(problems)}")
        cards.append({
            "id": app_id, "name": draft["nome"], "repo": repo, "author": repo.split("/")[-2],
            "level": "base" if draft["category_group"] == "lavoro-documenti" else "avanz",
            "category": draft["category"], "description": draft["description"], "alternatives": [],
            "license": license_evidence["license"], "license_url": license_evidence["source"],
            "website": website, "releases": f"{repo}/releases", "delivery": "desktop",
            "logo": "", "screenshots": [], "media_source": None, "agent": agent,
            "functions": {"compare": [], "kit": [], "find": []},
            "stars": {"count": result["stars"], "date": today.isoformat(), "source": f"{repo}/stargazers"},
            "release": {"version": entry["tag"].removeprefix("v"), "date": result["published_at"][:10],
                        "source": result["release"], "packages": [
                            {"platform": "windows", "size_min": entry["size"], "size_max": entry["size"]}
                        ]},
        })
        result["card"] = app_id
        result["attribution"] = draft["attribution"]
        added[app_id] = {**entry, "sample": auto.in_sample(app_id)}
        reserved.add(app_id)
        repos.add(repo.casefold())
        websites.add(website.casefold().rstrip("/"))
    return added, refused


def candidate_sources(paths, candidates):
    """Riprende il sommario accreditato solo dalla riga che identifica lo stesso repository."""
    sources = {}
    for path in paths:
        with path.open(encoding="utf-8") as handle:
            for line in handle:
                try:
                    row = json.loads(line, object_pairs_hook=no_duplicate_keys)
                    identity = f"{row['fonte']}:{row['id_fonte']}"
                except (KeyError, TypeError, ValueError, Refused):
                    continue
                if identity in candidates and row.get("repo") == candidates[identity]["repo"]:
                    sources.setdefault(identity, row)
    return sources


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", required=True, type=Path)
    parser.add_argument("--report", required=True, type=Path)
    parser.add_argument("--candidates", type=Path, nargs="*", default=[])
    parser.add_argument("--controls", type=Path, help="evidenze di controllo agente per le nuove schede")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    today = datetime.now(timezone.utc).date()
    cards, verified, entries = map(auto.read_json, (auto.CARDS, auto.VERIFIED, auto.AUTO))
    windows = entries.setdefault("windows", {}).setdefault("x64", {})
    candidates, refused = auto.read_candidates(args.candidates)
    existing = {auto.repository(card).lower() for card in cards if auto.repository(card)}
    new = [
        dict(card, winget_id=app_id.split(":", 1)[1])
        for card in candidates if (app_id := card["id"]).startswith("winget:")
        and not card.get("excluded") and auto.repository(card)
        and auto.repository(card).lower() not in existing
    ]
    network = studio.Rete(args.cache, 2000)
    msix = "winget-source.msix"
    studio.scarica(studio.URL_WINGET, args.cache / msix)
    db = studio.estrai_indice_winget(args.cache, msix, "Public/index.db")
    index, aliases = studio.indice_winget(db), channels.winget_aliases(db)
    cache = ReleaseCache(studio.percorso_cache(args.cache, "release"), today)
    results, evidence = measure(
        [card for card in cards if card.get("delivery") == "desktop"
         and not channels.already_offered(card, SYSTEM, verified, windows, set(), today)] + new,
        index, aliases, lambda url: channels.read_cached(network, url),
        lambda rows: auto.grouped_releases(rows, cache, github.Releases()),
        lambda card, row, release: package(
            card, row, release, today, lambda url, card: channels.resolve_cached(network, url, card),
            auto.fetch_msi_reading, lambda url, card, size: channels.sha_of_asset(args.cache, url, card, size, today),
        ),
    )
    additions = {app_id: row["entry"] for app_id, row in results.items() if ":" not in app_id}
    for app_id, entry in list(additions.items()):
        try:
            auto.validate({"windows": {"x64": {app_id: entry}}}, {app_id}, verified)
        except auto.Refused as error:
            del additions[app_id]
            del results[app_id]
            evidence[app_id].append({"motivo": str(error)})
    sources = candidate_sources(args.candidates, {card["id"]: card for card in new})
    controls = auto.read_json(args.controls) if args.controls else {}
    promoted, skipped = candidate_cards(results, sources, cards, auto.read_json(AI)["entries"],
                                         controls, today, sheets.read_tagged_license)
    for identity in results.keys() - additions.keys():
        if "card" not in results[identity]:
            evidence[identity].append({"motivo": skipped.get(identity, "redazione del candidato assente")})
    counts = Counter(reason for app_id, rows in evidence.items()
                     if app_id not in additions and not results.get(app_id, {}).get("card")
                     for reason in {row["motivo"] for row in rows if row["motivo"]})
    sample = sorted(results, key=lambda key: hashlib.sha256(key.encode()).digest())[:20]
    auto.write({"date": today.isoformat(), "accepted": results, "evidence": evidence,
                "exclusions": counts.most_common(), "candidate_errors": refused, "sample": sample}, args.report)
    windows.update(additions | promoted)
    auto.validate(entries, {card["id"] for card in cards}, verified)
    if args.apply:
        if promoted:
            write_atomic(auto.CARDS, json.dumps(cards, ensure_ascii=False, indent=2) + "\n")
        write_atomic(auto.AUTO, json.dumps(entries, indent=2, sort_keys=True) + "\n")
    print(f"{len(additions)} schede esistenti, {len(promoted)} candidati promossi")


if __name__ == "__main__":
    main()
