"""Rigenera le schede e le offerte Mac dalla coda Homebrew misurata e dalle letture CMS."""

import argparse
import hashlib
import json
from datetime import date
from pathlib import Path
from urllib.parse import quote, unquote, urlsplit

import controllo_automatico as auto
import standard_installabile as standard
from agente_schema import validate_agent, write_atomic
from canali_terzi import clean_sha, homebrew_files, matches_release_version
from schede_importate import CATEGORY_GROUP, REPO, clean_text, https, normalized, prevent_copy, rules, source_copy
from schede_installabili import DEFERRED_IDS, read_tagged_license, release_license

SYSTEM = "macos/arm64"
COPY_FORMATS = {".dmg", ".zip", ".tar.gz", ".tgz"}
# GitHub's repository badge is Apache-2.0 today. The LICENSE at this tag is AGPL-3.0.
TAGGED_SPDX = {("https://github.com/spacedriveapp/spacedrive", "0.4.3"): "AGPL-3.0"}


def release_spdx(repo, tag, release):
    return TAGGED_SPDX.get((repo.lower(), tag), release.get("license"))


def asset_key(row):
    return tuple(row.get(field) for field in ("url", "asset", "sha256", "bytes"))


def release_asset(item):
    url = urlsplit(item["url"])
    parts = unquote(url.path).split("/")
    if (url.scheme != "https" or url.netloc != "github.com" or url.query or url.fragment
            or len(parts) != 7 or parts[3:5] != ["releases", "download"] or parts[6] != item["asset"]):
        raise ValueError("asset estraneo alla release GitHub")
    repo = f"https://github.com/{parts[1]}/{parts[2]}"
    if not REPO.fullmatch(repo):
        raise ValueError("repository GitHub non valido")
    return repo, parts[5]


def cask_for(matches, item, tag):
    compatible = [(cask, package) for cask, package in matches if matches_release_version(package["version"], tag)]
    direct = [cask for cask, package in compatible if package["url"] == item["url"]]
    choices = {cask["token"]: cask for cask in direct or [cask for cask, _ in compatible]}
    # The stable cask and a versioned cask sometimes point to identical bytes.
    stable = {token: cask for token, cask in choices.items() if "@" not in token}
    choices = stable or choices
    if len(choices) != 1:
        raise ValueError("cask Homebrew assente o ambiguo per gli stessi byte")
    return next(iter(choices.values()))


def casks_by_digest(casks):
    indexed = {}
    for cask in casks:
        if cask.get("disabled") or cask.get("deprecated"):
            continue
        for package in homebrew_files(cask):
            if sha := clean_sha(package.get("sha256")):
                indexed.setdefault(sha, []).append((cask, package))
    return indexed


def editorial_copy():
    """Original copy tied to the measured Homebrew summaries that need a category decision."""
    editorial = {}
    for line in Path(__file__).with_suffix(".tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            token, digest, category, it, en = line.split("\t")
            editorial[token, digest] = {"category": category, "description": {"it": it, "en": en}}
    return editorial


def candidate_card(cask, app_id, repo, item, tag, release, today, taxonomy, editorial, tagged_license, agent):
    source_id = cask["token"]
    summary = cask.get("desc") or ""
    digest = hashlib.sha256(summary.encode()).hexdigest()
    copy = editorial.get((source_id, digest))
    if copy is None:
        copy, _ = source_copy({"testo_fonte": summary, "licenza_metadati": "BSD-2-Clause"},
                              "homebrew", source_id, taxonomy)
    description = {lang: clean_text(value, 400) for lang, value in copy["description"].items()}
    prevent_copy(description.values(), (summary,))
    name = clean_text((cask.get("name") or [source_id])[0], 100)
    stars = release.get("stars")
    spdx = release_spdx(repo, tag, release)
    license_evidence = release_license(repo, tag, spdx, tagged_license(repo, tag, spdx), [])
    if not license_evidence:
        raise ValueError("licenza libera della release senza fonte")
    if not agent:
        raise ValueError("controllo agente senza evidenza")
    if problems := validate_agent(agent, today=today):
        raise ValueError(f"controllo agente non valido ({', '.join(problems)})")
    source = f"https://formulae.brew.sh/cask/{quote(source_id, safe='')}"
    return {
        "id": app_id, "name": name, "repo": repo, "author": repo.split("/")[-2],
        "level": "base" if CATEGORY_GROUP[copy["category"]] == "lavoro-documenti" else "avanz",
        "category": copy["category"], "description": description, "alternatives": [],
        "license": license_evidence["license"], "license_url": license_evidence["source"], "website": https(cask.get("homepage")) or repo,
        "releases": f"{repo}/releases", "delivery": "desktop", "logo": "", "screenshots": [],
        "media_source": None, "agent": agent, "functions": {"compare": [], "kit": [], "find": []},
        "review": {"method": "fonti_ufficiali", "date": today.isoformat(), "source": source},
        "release": {
            "version": tag.removeprefix("v"), "date": release["published_at"][:10],
            "source": release["html_url"],
            "packages": [{"platform": "macos", "size_min": item["bytes"], "size_max": item["bytes"]}],
        },
        "distribution": [{
            "platform": "macos", "manager": "homebrew", "id": source_id, "source": source,
            "download_size": item["bytes"], "download_size_source": item["url"],
            "download_size_checked": today.isoformat(),
        }],
        **({"stars": {"count": stars, "date": today.isoformat(), "source": f"{repo}/stargazers"}}
           if type(stars) is int and 0 <= stars <= 10**10 else {}),
    }


def regenerate(measured, receipts, casks, releases, cards, entries, verified, bundles, ai, today, tagged_license, controls):
    mac = entries.setdefault("macos", {}).setdefault("arm64", {})
    by_repo = {repo.casefold(): row for row in cards if (repo := auto.repository(row))}
    ids = {card["id"] for card in cards}
    reserved = ids | DEFERRED_IDS | {app["id"] for app in ai["entries"]}
    ai_repos = {row["repo"].casefold() for row in ai["entries"] if row.get("repo")}
    sites = {row["website"].casefold().rstrip("/") for row in cards if row.get("website")}
    catalog_names = {normalized(row["name"]) for row in cards}
    consent = auto.consent_ids()
    owners = {key.casefold(): value for key, value in bundles.items()}
    for app_id, entry in sorted(mac.items()):
        if bundle := entry.get("mac", {}).get("bundle_id"):
            owners.setdefault(bundle.casefold(), app_id)
    readings = {asset_key(row): row for row in receipts.values() if row.get("reader") == auto.MAC_CMS_READER}
    taxonomy = list(rules())
    editorial = editorial_copy()
    casks = casks_by_digest(casks)
    report = []
    for item in sorted(measured, key=lambda row: (row["group"] != "schede", row["id"], row["url"])):
        group = item["group"]
        result = {key: item[key] for key in ("id", "group", "asset", "sha256", "url", "bytes")}
        report.append(result)
        reading = readings.get(asset_key(item))
        if reading:
            result["hash_verified"] = reading["hash_verified"]
            result["structural_pass"] = reading["structural_pass"]
            result["team"] = (reading.get("app") or {}).get("team")
        try:
            repo, tag = release_asset(item)
            current = by_repo.get(repo.removeprefix("https://github.com/").casefold())
            app_id = current["id"] if current else item["id"]
            already_offered = app_id in mac and auto.offers(mac[app_id]) and auto.is_fresh(mac[app_id], today)
            if app_id in consent or auto.proven(verified, SYSTEM, app_id) or already_offered:
                raise ValueError("offerta Mac già presente")
            if reading is None:
                raise ValueError("lettura CMS assente")
            if not reading.get("structural_pass"):
                raise ValueError(reading["why"])
            if not result["team"]:
                raise ValueError("Team ID Developer ID Application non confermato dalla catena Apple")
            suffix = standard.suffix_of(item["asset"], SYSTEM)
            if suffix not in COPY_FORMATS or not item["asset"].endswith(suffix):
                raise ValueError("formato di copia non supportato dal launcher")
            row = {**item, "tag": tag, "source": "homebrew", "suffix": suffix}
            entry, why = auto.entry_of(app_id, SYSTEM, row, {app_id: reading}, today)
            if not entry or not auto.offers(entry):
                raise ValueError(why)
            bundle = entry["mac"]["bundle_id"].casefold()
            if owners.get(bundle, app_id) != app_id:
                raise ValueError("identità Mac già attribuita a un'altra scheda")
            if current and current.get("delivery") == "repo":
                raise ValueError("scheda solo repository")
            if not current:
                if group != "candidati" or app_id in reserved or repo.casefold() in ai_repos:
                    raise ValueError("identità di catalogo assente o già riservata")
                matched = cask_for(casks.get(item["sha256"], []), item, tag)
                release = releases(repo.removeprefix("https://github.com/"))
                if (not standard.stable_release(release) or release.get("tag_name") != tag
                        or not any(asset.get("browser_download_url") == item["url"]
                                   and asset.get("name") == item["asset"] and asset.get("size") == item["bytes"]
                                   and standard.digest_of(asset) in (None, item["sha256"])
                                   for asset in release.get("assets", []))):
                    raise ValueError("release corrente assente dallo snapshot")
                age = standard.age_days(release, today)
                if age is None or not 0 <= age <= standard.RELEASE_MAX_DAYS:
                    raise ValueError("release fuori dalla finestra del catalogo")
                candidate = candidate_card(matched, app_id, repo, item, tag, release, today, taxonomy, editorial, tagged_license,
                                           controls.get(app_id))
                site = candidate["website"].casefold().rstrip("/")
                if site in sites or normalized(candidate["name"]) in catalog_names:
                    raise ValueError("nome o sito già attribuiti a un'altra scheda")
            auto.validate({"macos": {"arm64": {app_id: entry}}}, ids | {app_id}, verified)
        except (ValueError, OSError, auto.Refused) as error:
            result["reason"] = str(error)
            continue
        if not current:
            cards.append(candidate)
            result["license_source"] = candidate["license_url"]
            result["cask_source"] = candidate["distribution"][0]["source"]
            ids.add(app_id)
            reserved.add(app_id)
            sites.add(site)
            catalog_names.add(normalized(candidate["name"]))
            by_repo[repo.removeprefix("https://github.com/").casefold()] = candidate
        mac[app_id] = entry
        owners[bundle] = app_id
        result.update(offered=app_id, new_card=current is None)
    auto.validate(entries, ids, verified)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measured", type=Path, required=True)
    parser.add_argument("--receipts", type=Path, required=True)
    parser.add_argument("--casks", type=Path, required=True)
    parser.add_argument("--release-snapshot", type=Path, required=True)
    parser.add_argument("--licenses", type=Path, required=True, help="cache dei file di licenza ai tag")
    parser.add_argument("--bundles", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, default=auto.ROOT, help="checkout con il dato prima della promozione")
    parser.add_argument("--controls", type=Path, default=auto.ROOT / "docs/verification/lettura-mac-linux/controlli-agente.json")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    measured = auto.read_json(args.measured)
    casks = auto.read_json(args.casks)
    cards, entries, verified, ai = (
        auto.read_json(args.baseline / path.relative_to(auto.ROOT))
        for path in (auto.CARDS, auto.AUTO, auto.VERIFIED, auto.CARDS.with_name("ai.json"))
    )
    today = date.fromisoformat(measured["date"])
    snapshot = standard.BatchReleaseCache(args.release_snapshot, today)
    licenses = auto.read_json(args.licenses) if args.licenses.is_file() else {}

    def tagged_license(repo, tag, spdx):
        key = f"{repo}/releases/tag/{tag}"
        if key not in licenses:
            licenses[key] = read_tagged_license(repo, tag, spdx)
            write_atomic(args.licenses, json.dumps(licenses, indent=2, sort_keys=True) + "\n")
        return licenses[key]

    def release(repo):
        path = snapshot.path(repo)
        return (auto.read_json(path)["release"] or {}) if path.is_file() else {}

    report = regenerate(measured["packages"], auto.read_json(args.receipts), casks, release, cards, entries, verified,
                        auto.read_json(args.bundles), ai, today, tagged_license, auto.read_json(args.controls))
    missing = sum("hash_verified" not in row for row in report)
    if missing:
        parser.error(f"coda incompleta: mancano {missing} referti CMS")
    args.out.mkdir(parents=True, exist_ok=True)
    for name, value in ((auto.CARDS.name, cards), (auto.AUTO.name, entries),
                        ("catalogo.json", {"date": today.isoformat(), "packages": report})):
        write_atomic(args.out / name, json.dumps(value, ensure_ascii=name != auto.CARDS.name, indent=2,
                                                sort_keys=name == auto.AUTO.name) + "\n")
    print(json.dumps({group: sum(row["group"] == group and "offered" in row for row in report)
                      for group in ("schede", "candidati")}))


if __name__ == "__main__":
    main()
