#!/usr/bin/env python3
"""Misura e genera le offerte Flathub desktop per Linux x64."""
import argparse
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timezone
import hashlib
import json
from pathlib import Path
import re
from urllib.parse import urlsplit

from agente_schema import write_atomic
import canali_catalogo as channels
import canali_terzi as third
from catalogo_remoto import CARD_ID_RULE, MAX_CARDS, check_cards
import controllo_automatico as auto
from controllo_github import adult_reason
import flathub_metainfo
import schede_importate as editorial
import standard_installabile as standard
import studio_installa_su_tutte as studio

ALLOWLIST = auto.ROOT / standard.FLATHUB_ALLOWLIST
UPSTREAM = {
    "github.com": 2, "codeberg.org": 2, "gitlab.com": None,
    "gitlab.gnome.org": None, "invent.kde.org": None, "gitlab.freedesktop.org": None,
    "salsa.debian.org": None,
}
APP_PATH = re.compile(r"/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)+")


def repository(url):
    try:
        parts = urlsplit(url or "")
    except (TypeError, ValueError):
        return None
    depth = UPSTREAM.get(parts.netloc)
    path = parts.path.rstrip("/").removesuffix(".git")
    if (parts.scheme != "https" or parts.netloc not in UPSTREAM or parts.query or parts.fragment
            or not APP_PATH.fullmatch(path)):
        return None
    components = path.strip("/").split("/")
    if depth and len(components) != depth or any(p in {".", "..", "-"} for p in components):
        return None
    if (parts.netloc, components[0].lower()) == ("github.com", "flathub"):
        return None
    return f"https://{parts.netloc}{path}"


def repo_key(repo):
    return repo.lower() if repo.startswith("https://github.com/") else repo


def version(value):
    numeric = third._numeric_core(value)
    parts = studio.versione_chiave(numeric or "")[0]
    while len(parts) > 1 and parts[-1] == 0:
        parts = parts[:-1]
    return parts


def check_app(detail, app_id):
    if not isinstance(detail, dict) or detail.get("id") != app_id:
        return "AppStream non letto"
    if detail.get("type") != "desktop-application" or (detail.get("launchable") or {}).get("type") != "desktop-id":
        return "runtime, estensione o applicazione non desktop"
    if detail.get("is_eol"):
        return "app fuori supporto"
    licence = detail.get("project_license")
    if detail.get("is_free_license") is not True or not isinstance(licence, str) or not editorial.SPDX.fullmatch(licence):
        return "licenza libera non attestata"
    rating = (detail.get("content_rating_details") or {}).get("en_US") or {}
    text = " ".join(str(detail.get(key) or "") for key in ("name", "summary", "description"))
    if (type(rating.get("minimumAge")) is int and rating["minimumAge"] >= 18
            or any(row.get("id") == "sex" and row.get("level") == "intense" for row in rating.get("categories", []))
            or adult_reason({"description": text})):
        return "contenuti per adulti"
    return None


def route(app_id, detail, card, read, today):
    releases = detail.get("releases") or []
    stable = next((row for row in releases if row.get("type") == "stable"), {})
    tag = stable.get("version") or ""
    if not version(tag) or not auto.NAME_RULE.fullmatch(tag) or third.PRE_RELEASE.search(tag):
        return None, "versione stabile Flathub assente o illeggibile"
    current = (card.get("release") or {}).get("version") if card else None
    if current and (not version(current) or version(tag) < version(current)):
        return None, "versione Flathub indietro o non confrontabile"
    summary_url = f"https://flathub.org/api/v2/summary/{app_id}"
    body = read(summary_url)
    summary = studio.Rete.json(body) if isinstance(body, bytes) else {}
    if not isinstance(summary, dict):
        return None, "riepilogo Flathub illeggibile"
    size = summary.get("download_size")
    if summary.get("branch") != "stable" or "x86_64" not in (summary.get("arches") or []) or type(size) is not int or size <= 0:
        return None, "ref stabile x86_64 o dimensione assente"
    ref = read(f"https://dl.flathub.org/repo/refs/heads/app/{app_id}/x86_64/stable")
    commit = standard.flathub_commit(app_id, reader=lambda _: ref.decode("ascii", "replace") if isinstance(ref, bytes) else "")
    if not commit:
        return None, "commit OSTree stabile non letto"
    source = standard.FLATHUB_APPS + app_id
    channel = {"platform": "linux", "manager": "flatpak", "id": app_id, "source": source, "download_size": size,
               "download_size_source": summary_url, "download_size_checked": today.isoformat()}
    row = {"tag": tag, "asset": app_id, "suffix": ".flatpak", "sha256": commit, "bytes": size, "source": "flathub"}
    return (channel, row, stable), None


def new_card(app_id, detail, repo, evidence, stable, taxonomy):
    candidate = {
        "nome": detail.get("name"), "repo": repo, "homepage": (detail.get("urls") or {}).get("homepage"),
        "testo_fonte": detail.get("summary"), "licenza_metadati": evidence.get("license"),
        "categorie_appstream": detail.get("categories") or [], "sommario_it": evidence.get("it"),
    }
    category, description, credit = editorial.flathub_copy(candidate, app_id, taxonomy)
    if not editorial.REPO.fullmatch(repo):
        raise ValueError("repository non supportato dall'importatore delle schede")
    website = editorial.https(candidate["homepage"]) or repo
    date_ = datetime.fromtimestamp(int(stable["timestamp"]), timezone.utc).date().isoformat()
    source = credit["url"]
    credit.update({key: evidence[key] for key in ("metainfo", "sha256", "commit") if key in evidence})
    card_id = "flathub-" + app_id.replace(".", "-").replace("_", "-").lower()
    if not CARD_ID_RULE.fullmatch(card_id):
        raise ValueError("ID scheda troppo lungo")
    return {
        "id": card_id,
        "name": editorial.clean_text(candidate["nome"], 100), "repo": repo, "website": website,
        "author": urlsplit(repo).path.split("/")[1], "level": "base", "delivery": "desktop", "category": category,
        "description": description, "alternatives": [], "license": detail["project_license"],
        "license_url": source, "logo": "", "screenshots": [], "media_source": None, "agent": [],
        "release": {"version": stable["version"], "date": date_, "source": source},
        "attribution": credit, "platform_support": {"linux": source},
    }


def scan(ids, cards, entries, verified, allow, read, public, today, metainfo, limit_new=300, reserved_cards=()):
    linux = entries.setdefault("linux", {}).setdefault("x64", {})
    routes = allow.setdefault("catalogo", {})
    recipes = dict(re.findall(r'(?m)^    \("([^"]+)", "([^"]+)"\),$', (auto.ROOT / "crates/core/src/flathub.rs").read_text()))
    reserved = {**{flatpak: app for app, flatpak in recipes.items()},
                **{row["flatpak"]: app for app, row in routes.items()}}
    for card in cards:
        if declared := standard.flathub_id_of(card):
            reserved.setdefault(declared, card["id"])
    by_repo = defaultdict(list)
    by_id = {card["id"]: card for card in cards}
    by_name = {studio.squash(card["name"]) for card in cards}
    reserved_repos = {repo_key(repo) for card in reserved_cards if (repo := repository(card.get("repo")))}
    reserved_names = {studio.squash(card["name"]) for card in reserved_cards}
    excluded = {item["flathub"] for item in allow.get("escluse", [])}
    pending = (auto.ROOT / "crates/core/src/pending.rs").read_text()
    excluded.update(re.findall(r'flatpak: "([^"]+)"', pending))
    capacity = min(limit_new, MAX_CARDS - len(cards))
    taxonomy = list(editorial.rules())
    for card in cards:
        if repo := repository(card.get("repo")):
            by_repo[repo_key(repo)].append(card)

    def evaluate(app_id):
        def reject(reason):
            return app_id, None, reason

        if not channels.FLATHUB_ID.fullmatch(app_id) or app_id in excluded:
            return reject("ID non utilizzabile o esclusione editoriale")
        raw = read(f"{studio.URL_FLATHUB}/{app_id}")
        detail = studio.Rete.json(raw) if isinstance(raw, bytes) else None
        if reason := check_app(detail, app_id):
            return reject(reason)
        urls = detail.get("urls") or {}
        repo = repository(urls.get("vcs_browser") or urls.get("vcs-browser")) or repository(urls.get("homepage"))
        if not repo:
            return reject("repository sorgente assente o forge non supportata")
        matches = by_repo.get(repo_key(repo), [])
        owner = reserved.get(app_id)
        if owner:
            matches = [card for card in matches if card["id"] == owner]
            if not matches:
                return reject("ID Flatpak già associato a un'altra scheda")
        if len(matches) > 1:
            return reject("repository condiviso da più schede")
        card = matches[0] if matches else None
        if card:
            app = card["id"]
            if app in recipes or channels.already_offered(card, channels.LINUX, verified, linux, (), today):
                return reject("Installa Linux già presente")
            if card["delivery"] != "desktop":
                return reject("scheda esistente non desktop")
            if any(ch.get("manager") == "flatpak" and ch.get("platform") == "linux"
                   and (ch.get("id") != app_id or ch.get("source") != standard.FLATHUB_APPS + app_id)
                   for ch in card.get("distribution", [])):
                return reject("scheda con un altro canale Flatpak")
        if not card and studio.squash(detail.get("name", "")) in by_name:
            return reject("nome già presente con un altro repository")
        if not card and not editorial.REPO.fullmatch(repo):
            return reject("repository non supportato dall’importatore delle schede")
        metadata = {"license": detail.get("metadata_license")}
        if not card and metadata["license"] != "CC0-1.0":
            # Use the same ref in the route and in the MetaInfo traversal.
            ref = read(f"{flathub_metainfo.REPO}/refs/heads/app/{app_id}/x86_64/stable")
            commit = ref.decode("ascii", "replace").strip() if isinstance(ref, bytes) else ""
            metadata = metainfo(commit, app_id, detail.get("summary")) if flathub_metainfo.HASH.fullmatch(commit) else {}
            if metadata.get("license") != "CC0-1.0" or metadata.get("summary") != detail.get("summary"):
                return reject("licenza CC0 del sommario non attestata")
        if not public(repo):
            return reject("repository sorgente pubblico non confermato")
        offer, why = route(app_id, detail, card, read, today)
        if not offer:
            return reject(why)
        channel, row, stable = offer
        if not card:
            try:
                if metadata.get("commit", row["sha256"]) != row["sha256"]:
                    return reject("MetaInfo di un altro commit")
                card = new_card(app_id, detail, repo, metadata, stable, taxonomy)
            except (KeyError, TypeError, ValueError, OverflowError, OSError) as error:
                return reject(f"scheda non generabile: {error}")
        verified_publisher = (detail.get("metadata") or {}).get("flathub::verification::verified") is True
        return app_id, (card, channel, row, detail["project_license"], verified_publisher), None

    rejected, accepted, deferred = Counter(), [], []
    new_ids, new_repos, new_names = set(), set(), set()
    new_published = 0
    with ThreadPoolExecutor(5) as pool:
        results = list(pool.map(evaluate, sorted(set(ids))))
    # Prefer verified publishers for the first batch. Use a stable hash within
    # each group so a namespace does not fill the whole batch by sort order.
    results.sort(key=lambda result: (not (result[1] and result[1][-1]), hashlib.sha256(result[0].encode()).digest()))
    for app_id, result, why in results:
        if why:
            rejected[why] += 1
            continue
        card, channel, row, licence, _ = result
        key = card["id"]
        existing = key in by_id
        if key in routes or key in new_ids or (existing and by_id[key] is not card):
            rejected["scheda o identificativo già associato"] += 1
            continue
        repo = repo_key(card["repo"])
        name = studio.squash(card["name"])
        if not existing and (repo in new_repos or by_repo.get(repo)):
            rejected["repository già associato a una nuova scheda"] += 1
            continue
        if not existing and name in new_names:
            rejected["nome già associato a una nuova scheda"] += 1
            continue
        entry, why = auto.entry_of(key, channels.LINUX, row, {}, today, flathub_ids={app_id})
        if not entry:
            rejected[why] += 1
            continue
        record = {"card": key, "flatpak": app_id, "existing": existing, "version": row["tag"],
                  "repo": card["repo"], "license": licence, "commit": row["sha256"]}
        if not existing:
            new_ids.add(key)
            new_repos.add(repo)
            new_names.add(name)
            if repo in reserved_repos or name in reserved_names:
                deferred.append({**record, "reason": "scheda riservata in un altro lotto"})
                continue
            if new_published >= capacity:
                deferred.append({**record, "reason": "capienza del lotto"})
                continue
            new_published += 1
        distribution = list(card.get("distribution", []))
        for index, previous in enumerate(distribution):
            if (previous.get("platform"), previous.get("manager"), previous.get("id")) == ("linux", "flatpak", app_id):
                distribution[index] = {**previous, **channel}
                break
        else:
            distribution.append(channel)
        updated = dict(card, distribution=distribution)
        if not existing:
            cards.append(updated)
            by_id[key] = updated
            by_repo[repo_key(card["repo"])].append(updated)
        else:
            cards[cards.index(card)] = updated
        linux[key] = entry
        routes[key] = {"flatpak": app_id, "repo": card["repo"]}
        accepted.append(record)
    check_cards(cards)
    auto.validate(entries, {card["id"] for card in cards}, verified)
    return {"date": today.isoformat(), "total": len(set(ids)), "accepted": accepted,
            "deferred": deferred, "excluded": dict(rejected.most_common())}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--date", type=date.fromisoformat, default=datetime.now(timezone.utc).date())
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--limit-new", type=int, default=300, help="massimo di nuove schede nel lotto")
    parser.add_argument("--reserve-catalog", type=Path, help="catalogo di un lotto concorrente, per evitare duplicati")
    args = parser.parse_args()
    if args.limit_new < 0:
        parser.error("--limit-new deve essere maggiore o uguale a zero")
    args.cache.mkdir(parents=True, exist_ok=True)

    def read(url):
        return channels.read_cached(studio.Rete(args.cache, 1, pausa=0.15), url)

    def public(repo):
        response = read(f"{repo}.git/info/refs?service=git-upload-pack")
        return isinstance(response, bytes) and response[4:].startswith(b"# service=git-upload-pack\n")

    raw_index = read(studio.URL_FLATHUB)
    ids = studio.Rete.json(raw_index) if isinstance(raw_index, bytes) else None
    if not isinstance(ids, list) or not ids or not all(isinstance(app_id, str) for app_id in ids):
        parser.error("indice AppStream non letto")
    cards, entries, verified, allow = map(auto.read_json, (auto.CARDS, auto.AUTO, auto.VERIFIED, ALLOWLIST))
    def metainfo(commit, app_id, summary):
        return flathub_metainfo.evidence(read, commit, app_id, summary)

    reserved_cards = auto.read_json(args.reserve_catalog) if args.reserve_catalog else []
    report = scan(ids, cards, entries, verified, allow, read, public, args.date, metainfo, args.limit_new, reserved_cards)
    report["index_sha256"] = hashlib.sha256(raw_index).hexdigest()
    write_atomic(args.report, json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    if args.apply and report["accepted"]:
        for path, data, sort in ((auto.CARDS, cards, False), (ALLOWLIST, allow, True), (auto.AUTO, entries, True)):
            indent = None if path == ALLOWLIST else 2
            write_atomic(path, json.dumps(data, ensure_ascii=False, sort_keys=sort, indent=indent) + "\n")
    print(f'{len(report["accepted"])} offerte su {report["total"]} ID, {len(report["deferred"])} idonee in attesa')
    print(list(report["excluded"].items())[:5])


if __name__ == "__main__":
    main()
