"""Review cached Store and public repository evidence, then add the selected Snap routes."""
import argparse
import json
import re
from datetime import date
from pathlib import Path

import controllo_automatico as auto
from agente_schema import write_atomic
from ai_catalogo import AI
from app_nuove_trending import chiave_repo, id_libero
from controllo_github import adult_reason
from schede_importate import REPO, card, rules
from schede_installabili import DEFERRED_IDS, LICENSES, license_family

ROUTES = auto.ROOT / "tools/snap_verificati.json"
NAME = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
TRACK = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9._-]*")


def review(name, selected, listing, project):
    repo = project.get("repo") or ""
    if not NAME.fullmatch(name) or not REPO.fullmatch(repo) or project.get("private") is not False:
        raise ValueError("manca il repository pubblico del progetto")
    snap = listing["snap"]
    if listing["name"] != name or snap.get("name") != name:
        raise ValueError("nome Store diverso")
    if snap.get("prices") or snap.get("private") or snap.get("type", "app") != "app":
        raise ValueError("non è un'app pubblica installabile")
    if adult_reason(project) or adult_reason({"description": " ".join(
        snap.get(key) or "" for key in ("title", "summary", "description")
    )}):
        raise ValueError("contenuti per adulti")
    license_id = snap.get("license") or ""
    families = {license_family(part.strip("()")) for part in re.split(r" (?:AND|OR) ", license_id)}
    source = project.get("license_url") or ""
    if (families - LICENSES or license_family(project.get("license") or "") not in families
            or not project.get("license_text") or not source.casefold().startswith(repo.casefold() + "/blob/")):
        raise ValueError("licenza libera dello Store e file pubblico non concordanti")

    links = snap.get("links") or {}
    linked = {url.rstrip("/").casefold() for url in links.get("source", []) + links.get("website", [])}
    linked.add((snap.get("website") or "").rstrip("/").casefold())
    publisher = snap["publisher"]
    if repo.casefold() not in linked:
        website = (project.get("homepage") or "").casefold().rstrip("/")
        if publisher.get("validation") != "verified" or not website or website not in linked:
            raise ValueError("identità del progetto non dimostrata dallo Store")
    if not NAME.fullmatch(publisher["username"]):
        raise ValueError("publisher senza identificativo valido")
    track = listing.get("default-track") or "latest"
    if not TRACK.fullmatch(track):
        raise ValueError("nome del canale non valido")

    stable = [row for row in listing["channel-map"]
              if row["channel"]["architecture"] == "amd64" and row["channel"]["track"] == track
              and row["channel"]["risk"] == "stable"]
    if len(stable) != 1 or stable[0].get("confinement") != "strict":
        raise ValueError("nessuna release stable amd64 con confinamento strict")
    release = stable[0]
    download = release["download"]
    digest = download["sha3-384"]
    if not re.fullmatch(r"[0-9a-f]{96}", digest) or download["size"] <= 0:
        raise ValueError("dati dello store senza hash o dimensione")
    app = selected.get("app", name)
    if not NAME.fullmatch(app):
        raise ValueError("comando non valido")
    # Import the manifest reader only for a real catalog run.
    from yaml import safe_load
    manifest = safe_load(release["snap-yaml"])
    if app not in manifest["apps"] or manifest["apps"][app].get("daemon"):
        raise ValueError("comando di apertura assente o di servizio")
    return {
        "repo": repo, "name": name, "track": track, "publisher": publisher["username"],
        **({"app": app} if app != name else {}),
        "store_id": listing["snap-id"], "publisher_validation": publisher["validation"],
        "arch": "amd64", "confinement": "strict", "channel": f"{track}/stable",
        "revision": release["revision"], "version": release["version"], "sha3_384": digest,
        "download_size": download["size"], "license": license_id, "license_url": source,
    }


def promote(selected, store_dir, github_dir, cards, reserved_cards, offered, today):
    taxonomy = list(rules())
    known = {chiave_repo(item["repo"]): item for item in cards if item.get("repo")}
    reserved_repos = {chiave_repo(item["repo"]) for item in reserved_cards if item.get("repo")}
    ids = {item["id"] for item in cards + reserved_cards} | DEFERRED_IDS
    routes, refused = {}, {}
    for name, selection in sorted(selected.items()):
        try:
            if not NAME.fullmatch(name):
                raise ValueError("nome Snap non valido")
            listing = auto.read_json(store_dir / f"{name}.json")
            project = auto.read_json(github_dir / f"{name}.json")
            route = review(name, selection, listing, project)
            key = chiave_repo(route["repo"])
            existing = known.get(key)
            if selection.get("existing") != (existing or {}).get("id"):
                raise ValueError("la scheda del repository è cambiata")
            if key in reserved_repos:
                raise ValueError("repository già presente in un altro catalogo")
            if existing:
                app_id = existing["id"]
                if app_id in offered or app_id in routes or existing["delivery"] != "desktop":
                    raise ValueError("la scheda ha già un canale Linux o non è desktop")
                target = existing
            else:
                app_id = id_libero(name, ids)
                if name in DEFERRED_IDS:
                    raise ValueError("app differita")
                snap = listing["snap"]
                identity = f"snap:{name}"
                candidate = {
                    "nome": selection.get("name", snap["title"]), "repo": route["repo"], "homepage": route["repo"],
                    "testo_fonte": snap.get("description"), "licenza": route["license"], "linguaggio": project.get("language"),
                }
                references = {"readme": project.get("readme"), "github_description": project.get("description")}
                draft = card(candidate, "snap", name, {identity: selection}, {},
                             {route["repo"].lower(): references}, taxonomy)
                target = {
                    "id": app_id, "name": draft["nome"], "repo": route["repo"], "author": route["repo"].split("/")[-2],
                    "level": "base" if draft["category_group"] == "lavoro-documenti" else "avanz",
                    "category": draft["category"], "description": draft["description"], "alternatives": [],
                    "license": route["license"], "license_url": route["license_url"],
                    "website": draft["homepage"], "releases": route["repo"] + "/releases", "delivery": "desktop",
                    "logo": "", "screenshots": [], "media_source": None, "agent": [],
                    "functions": {"compare": [], "kit": [], "find": []},
                }
                ids.add(app_id)
                known[key] = target
                cards.append(target)
            url = f"https://snapcraft.io/{name}"
            target.setdefault("distribution", []).append({
                "platform": "linux", "manager": "snap", "id": name, "source": url,
                "download_size": route["download_size"], "download_size_checked": today.isoformat(),
                "download_size_source": url,
            })
            routes[app_id] = route
        except (KeyError, OSError, TypeError, ValueError) as error:
            refused[name] = str(error)
    return routes, refused


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--selected", type=Path, required=True)
    parser.add_argument("--store", type=Path, required=True)
    parser.add_argument("--github", type=Path, required=True)
    parser.add_argument("--date", type=date.fromisoformat, required=True)
    parser.add_argument("--other-catalog", type=Path, help="candidate cards from concurrent Flathub work")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    cards, verified, checks = map(auto.read_json, (auto.CARDS, auto.VERIFIED, auto.AUTO))
    old = auto.read_json(ROUTES)
    reserved = auto.read_json(AI)["entries"]
    current = {row["id"]: row for row in cards}
    if args.other_catalog:
        for card_row in auto.read_json(args.other_catalog):
            if card_row["id"] not in current:
                reserved.append(card_row)
            elif any(row["manager"] == "flatpak" for row in card_row.get("distribution", [])):
                current[card_row["id"]] = card_row
    offered = auto.offered_sets(verified, checks, args.date)["linux/x64"][1]
    flatpak = auto.ROOT / "crates/core/src/flathub.rs"
    offered.update(re.findall(r'(?m)^    \("([^"]+)", "[^"]+"\),$', flatpak.read_text()))
    offered.update(row["id"] for row in current.values()
                   if any(channel["platform"] == "linux" and channel["manager"] != "snap"
                          for channel in row.get("distribution", [])))
    offered.update(old)
    routes, refused = promote(auto.read_json(args.selected), args.store, args.github, cards, reserved, offered, args.date)
    print(json.dumps({"accepted": list(routes), "refused": refused}, ensure_ascii=False, indent=2))
    if args.apply:
        if refused:
            parser.exit(1, "Resolve the refused candidates before applying.\n")
        write_atomic(auto.CARDS, json.dumps(cards, ensure_ascii=False, indent=2) + "\n")
        write_atomic(ROUTES, json.dumps(old | routes, indent=2, sort_keys=True) + "\n")
    return 0 if routes else 1


if __name__ == "__main__":
    raise SystemExit(main())
