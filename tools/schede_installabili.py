"""Promuove un lotto Linux/Windows usando il referto e le evidenze pubbliche del pacchetto."""
import argparse
import hashlib
import json
import re
from collections import Counter
from datetime import date
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote, unquote

import controllo_automatico as controllo
from agente_schema import validate_agent, write_atomic
from ai_catalogo import AI, TETTO
from app_nuove_trending import FILE_LICENZA, LICENZE_TOPIC, chiave_repo, id_libero, scarica_licenza
from controllo_github import adult_reason
from schede_importate import REPO, card, rules

# Keep the desktop exclusions in sync with the curated catalog contract.
DEFERRED_IDS = frozenset({"prompticraft", "eyecraft", "oneshotanything", "airi"})

SYSTEMS = ("linux/x64", "windows/x64")
LICENSE_MARKERS = {
    **LICENZE_TOPIC, "CC0-1.0": "cc0 1.0 universal", "OSL-3.0": "open software license 3.0",
}
LICENSES = frozenset(LICENSE_MARKERS)
FORMATS = {".appimage": "AppImage", ".exe": "SetupExe", ".zip": "PortableZip", ".msi": "Msi"}
LINUX_ARCHIVES = {suffix: "TarGzFolder" for suffix in controllo.ARCHIVE_SUFFIXES}


def license_family(value):
    return value.removesuffix("+").removesuffix("-only").removesuffix("-or-later")


def read_tagged_license(repo, tag, repository_spdx, fetch=scarica_licenza):
    """Look for the GitHub SPDX license in the release tree, without reading source code."""
    if not REPO.fullmatch(repo):
        return {}
    marker = LICENSE_MARKERS.get(license_family(repository_spdx or ""))
    if not marker:
        return {}
    relative = f"{repo.removeprefix('https://github.com/')}/{quote(tag, safe='')}"
    for filename in (*FILE_LICENZA, "COPYING.txt", "LICENSE-MIT", "LICENSE.rst"):
        try:
            text, _ = fetch(f"https://raw.githubusercontent.com/{relative}/{filename}")
        except HTTPError as error:
            if error.code == 404:
                continue
            raise
        normalized = re.sub(r"\s+", " ", text.lower().replace("*", ""))
        normalized = normalized.replace("version 2,", "version 2.0,").replace("version 3,", "version 3.0,")
        if marker in normalized:
            return {"tag": tag, "license": repository_spdx,
                    "source": f"{repo}/blob/{quote(tag, safe='')}/{filename}"}
    return {}


def release_license(repo, tag, repository_spdx, tagged, appstream):
    """Use a file at the release tag or same-release AppStream evidence tied to the upstream repo."""
    family = license_family(repository_spdx or "")
    if family in {"NOASSERTION", "NONE"}:
        family = ""
    prefix = f"{repo}/blob/{quote(tag, safe='')}/"
    if family in LICENSES and tagged.get("source", "").startswith(prefix) and (
        tagged.get("tag") == tag and license_family(tagged.get("license", "")) == family
    ):
        return tagged

    for stream in appstream:
        urls = stream.get("urls") or {}
        release_url = f"{repo}/releases/tag/{quote(tag, safe='')}"
        spdx = stream.get("project_license") or ""
        if spdx.endswith("+"):
            spdx = spdx.removesuffix("+") + "-or-later"
        if (stream.get("is_free_license") is True
                and license_family(spdx) in LICENSES
                and (not family or family == license_family(spdx))
                and repo.casefold() in {url.rstrip("/").casefold() for key in ("homepage", "vcs_browser")
                                        if (url := urls.get(key))}
                and any((row.get("url") or "").casefold() == release_url.casefold()
                        for row in stream.get("releases", []))):
            return {"tag": tag, "license": spdx, "source": stream["source"]}
    return None


def package_entry(app_id, system, repo, row, scan, today):
    tag, asset = row["tag"], row["asset"]
    url = f"{repo}/releases/download/{quote(tag, safe='')}/{quote(asset, safe='')}"
    upstream, _, download = unquote(row["url"]).partition("/releases/download/")
    expected_download = unquote(url).split("/releases/download/", 1)[1]
    archive_format = LINUX_ARCHIVES.get(row["suffix"]) if system == "linux/x64" else None
    expected_kind = archive_format or FORMATS.get(row["suffix"])
    if (row.get("passes") is not True or row.get("source", "digest") != "digest"
            or upstream.casefold() != repo.casefold() or download != expected_download
            or not scan.get("kind") or scan["kind"] != expected_kind
            or any(scan.get(key) != row[key] for key in ("url", "sha256", "bytes"))
            or not controllo.SHA256_RULE.fullmatch(row["sha256"])):
        return None
    if row["suffix"] == ".exe" and scan.get("installer") not in {"Inno", "Nsis"}:
        return None
    if scan["kind"] == "PortableZip":
        programs = scan.get("programs", [])
        if len(programs) != 1 and not any(program.casefold() == app_id.casefold() + ".exe"
                                           for program in programs):
            return None
    linux, windows = None, None
    if archive_format:
        if not isinstance(scan.get("archive"), dict):
            return None
        linux = {app_id: {"sha256": row["sha256"], "archive": scan["archive"]}}
    if scan["kind"] == "Msi":
        windows = {app_id: {"sha256": row["sha256"], "per_user": scan.get("per_user") is True,
                            "why": scan.get("why", "")}}
    entry, _ = controllo.entry_of(app_id, system, row, {}, today, linux, windows)
    return entry if entry and controllo.offers(entry) else None


def promote(rows, catalog, auto, verified, ai, controls, today, *, editorial=None, comparisons=None, limit=None):
    if len(ai["entries"]) > TETTO:
        raise ValueError(f"Catalogo AI oltre il tetto di {TETTO} schede")
    taxonomy = list(rules())
    editorial = editorial or {}
    comparisons = comparisons or {}
    ids = {app["id"] for app in catalog}
    reserved_ids = ids | {app["id"] for app in ai["entries"]} | DEFERRED_IDS
    repos = {chiave_repo(app["repo"]) for app in catalog if app.get("repo")}
    ai_repos = {chiave_repo(app["repo"]) for app in ai["entries"]}
    sites = {app["website"].casefold().rstrip("/") for app in catalog if app.get("website")}
    evidence, refused = [], Counter()
    coverage = Counter()
    for row in rows:
        if limit is not None and len(evidence) == limit:
            refused["oltre il limite del lotto"] += 1
            continue
        identity, repo, site = row["identity"], row["repo"], row["website"]
        source, token = identity.split(":", 1)
        repo_key = chiave_repo(repo)
        if not REPO.fullmatch(repo) or repo_key in repos or site.casefold().rstrip("/") in sites:
            refused["già presente o identità non valida"] += 1
            continue
        if repo_key in ai_repos:
            refused["repository già nel catalogo AI"] += 1
            continue
        if id_libero(token, set()) in DEFERRED_IDS:
            refused["app differita"] += 1
            continue
        if row.get("exclusion"):
            refused[row["exclusion"]] += 1
            continue
        references = comparisons.get(repo.lower(), {})
        if adult_reason(row) or adult_reason({"description": references.get("github_description")}):
            refused["contenuti per adulti"] += 1
            continue
        candidate = {"nome": row["name"], "repo": repo, "homepage": site,
                     "testo_fonte": row.get("summary"), "licenza_metadati": row.get("summary_license"),
                     "stelle": row["stars"], "ultima_release": {"tag": row["tag"]}}
        license_evidence = release_license(repo, row["tag"], row["repository_spdx"],
                                           row["tagged_license"], row.get("appstream", []))
        if license_evidence:
            coverage["license"] += 1
        try:
            draft = card(candidate, source, token, editorial, {}, comparisons, taxonomy)
        except (KeyError, ValueError):
            refused["testo bilingue da rivedere"] += 1
            continue
        coverage["taxonomy"] += 1
        if not license_evidence:
            refused["licenza della versione senza fonte"] += 1
            continue
        coverage["taxonomy_and_license"] += 1
        app_id = id_libero(token, reserved_ids)
        entries = {}
        for system in SYSTEMS:
            package = row["packages"].get(system)
            if package and package["release"]["tag"] == row["tag"]:
                entry = package_entry(app_id, system, repo, package["release"], package["scan"], today)
                if entry:
                    entries[system] = entry
        if not entries:
            refused["nessun pacchetto nel formato supportato verificato"] += 1
            continue

        agent = controls.get(identity)
        if not agent:
            refused["controllo agente senza evidenza"] += 1
            continue
        if problems := validate_agent(agent, today=today):
            raise ValueError(f"{identity}: {'; '.join(problems)}")

        release_url = f"{repo}/releases/tag/{quote(row['tag'], safe='')}"
        catalog.append({
            "id": app_id, "name": draft["nome"], "repo": repo, "author": repo.split("/")[-2],
            "level": "base" if draft["category_group"] == "lavoro-documenti" else "avanz",
            "category": draft["category"], "description": draft["description"], "alternatives": [],
            "license": license_evidence["license"], "license_url": license_evidence["source"],
            "website": draft["homepage"] or repo, "releases": f"{repo}/releases", "delivery": "desktop",
            "logo": "", "screenshots": [], "media_source": None, "agent": agent,
            "functions": {"compare": [], "kit": [], "find": []},
            "stars": {"count": row["stars"], "date": today.isoformat(), "source": f"{repo}/stargazers"},
            "release": {"version": row["tag"].removeprefix("v"), "date": row["published_at"],
                        "source": release_url, "packages": [
                            {"platform": system.split("/")[0], "size_min": entry["size"], "size_max": entry["size"]}
                            for system, entry in entries.items()
                        ]},
        })
        ids.add(app_id)
        reserved_ids.add(app_id)
        repos.add(repo_key)
        if site:
            sites.add(site.casefold().rstrip("/"))
        for system, entry in entries.items():
            os_name, arch = system.split("/")
            auto.setdefault(os_name, {}).setdefault(arch, {})[app_id] = entry
        evidence.append({
            "id": app_id, "name": draft["nome"], "website": draft["homepage"] or repo,
            "attribution": draft["attribution"], "license": license_evidence,
            "price": {"status": "free", "scope": "public download of this release", "source": release_url},
            "category": draft["category"], "description": draft["description"],
            "systems": {system: row["packages"][system]["scan"] for system in entries},
        })
    controllo.validate(auto, ids, verified)
    sample = sorted(evidence, key=lambda row: hashlib.sha256(row["id"].encode()).digest())[:20]
    return {"added": len(evidence), "coverage": dict(coverage), "refused": dict(refused),
            "systems": {system: sum(system in row["systems"] for row in evidence) for system in SYSTEMS},
            "sample": [row["id"] for row in sample], "cards": evidence}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("--controls", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, default=controllo.ROOT)
    parser.add_argument("--read-licenses", action="store_true", help="ricontrolla i file ai tag su GitHub")
    parser.add_argument("--redazione", type=Path, help="testi originali per fonte:id_fonte")
    parser.add_argument("--confronti", type=Path, help="README e descrizioni GitHub per il controllo anticopia")
    parser.add_argument("--limit", type=int, help="numero massimo di schede da promuovere")
    args = parser.parse_args()
    if args.limit is not None and args.limit < 1:
        parser.error("--limit deve essere positivo")
    inputs = controllo.read_json(args.input)
    if args.read_licenses:
        for row in inputs["candidates"]:
            row["tagged_license"] = read_tagged_license(row["repo"], row["tag"], row["repository_spdx"])
    root = args.baseline
    catalog, auto, verified = (controllo.read_json(root / path.relative_to(controllo.ROOT))
                               for path in (controllo.CARDS, controllo.AUTO, controllo.VERIFIED))
    ai = controllo.read_json(root / AI.relative_to(controllo.ROOT))
    controls = controllo.read_json(args.controls)
    result = promote(inputs["candidates"], catalog, auto, verified, ai, controls, date.fromisoformat(inputs["date"]),
                     editorial=controllo.read_json(args.redazione) if args.redazione else None,
                     comparisons=controllo.read_json(args.confronti) if args.confronti else None,
                     limit=args.limit)
    args.out.mkdir(parents=True, exist_ok=True)
    for name, value in (("curated.json", catalog), ("auto-checked-platforms.json", auto), ("evidence.json", result)):
        write_atomic(args.out / name, json.dumps(value, ensure_ascii=name != "curated.json",
                                                indent=2, sort_keys=name == "auto-checked-platforms.json") + "\n")
    print(json.dumps({key: value for key, value in result.items() if key != "cards"}, ensure_ascii=False))
    return 0 if result["added"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
