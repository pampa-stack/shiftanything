#!/usr/bin/env python3
"""Ricerca e verifica i canali mancanti del catalogo.

python3 tools/canali_catalogo.py --cache DIR --report DIR/esiti.json [--apply]
Il rapporto contiene i candidati, le esclusioni e l'elenco per lettura_statica_mac.py.
L'opzione --mac aggiunge letture statiche (legate allo SHA-256). La misura parte
dagli esiti del controllo automatico e salva solo le nuove voci strette con --apply.
"""

import argparse
import gzip
import hashlib
import json
import re
import zipfile
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path
from time import time
from urllib.parse import quote, urlsplit
from xml.etree import ElementTree

import aggiorna_release as releases
import canali_terzi as third
import controllo_automatico as auto
import standard_installabile as standard
import studio_installa_su_tutte as studio

MAC, LINUX, WINDOWS = standard.SYSTEMS
APPSTREAM = "https://dl.flathub.org/repo/appstream/x86_64/appstream.xml.gz"
FLATHUB_ID = re.compile(r"[A-Za-z_][A-Za-z0-9_-]*(?:\.[A-Za-z_][A-Za-z0-9_-]*){2,}")
INSTALLER_TYPES = {".exe": {"inno", "nullsoft"}, ".zip": {"zip"}}
# Decisioni sulle versioni già misurate, da docs/verification/canali-terzi.
WINDOWS_REFUSALS = {
    ("cloudcompare", "2.13.2"): "setup rifiutato nella prova #515: chiede amministratore",
    ("shutter-encoder", "20.5"): "hash del manifest stantio nella prova #537",
}


def read_cached(network, url, **options):
    key = hashlib.sha256(url.encode()).hexdigest()
    return network.leggi(url, f"dati-{key}", **options)


def same_repo(url, card):
    try:
        parts = urlsplit(url or "")
        return parts.scheme == "https" and parts.netloc.lower() == "github.com" \
            and third.normalized_path(parts.path) is not None \
            and studio.url_nel_repo(url, studio.repo_di(card))
    except (TypeError, ValueError):
        return False


def winget_rows(raw, package_id, version):
    """I campi dei manifest installer (schema pubblico winget), con scope e tipo ereditati."""
    import yaml  # già usato dallo studio #508

    data = yaml.load(raw, Loader=yaml.BaseLoader)
    if not isinstance(data, dict) or data.get("PackageIdentifier") != package_id \
            or data.get("PackageVersion") != version or data.get("ManifestType") != "installer":
        raise ValueError("manifest installer diverso dall'indice")
    installers = data.get("Installers")
    if not isinstance(installers, list):
        raise ValueError("Installers non è una lista")
    for row in installers:
        if not isinstance(row, dict):
            raise ValueError("installer winget non valido")
        yield third.file_record(
            "winget", row.get("InstallerUrl"), row.get("InstallerSha256"),
            kind=row.get("InstallerType", data.get("InstallerType")), version=version,
            arch=row.get("Architecture"), scope=row.get("Scope", data.get("Scope")),
        )


def winget_matches(cards, index, reader):
    import yaml

    names = defaultdict(list)
    for entry in index:
        package_id, name, _, _ = entry
        for key in {studio.squash(name), studio.squash(package_id.rsplit(".", 1)[-1])}:
            names[key].append(entry)
    for card in cards:
        keys = standard.aliases(card) | studio.nomi_di(card)
        for package_id, _, version, folder in sorted({entry for key in keys for entry in names[key]}):
            base = f"{studio.RAW_WINGET}{quote(folder)}/{quote(package_id)}"
            manifest_url = base + ".installer.yaml"
            raw = reader(manifest_url)
            if raw is studio.NON_LETTO or raw is None:
                yield card, manifest_url, None
                continue
            try:
                rows = list(winget_rows(raw, package_id, version))
            except (ValueError, yaml.YAMLError):
                yield card, manifest_url, None
                continue
            for row in rows:
                url = row["url"]
                if not isinstance(url, str) or row["arch"] != "x64" or not third.clean_sha(row["sha256"]):
                    continue
                suffix = standard.suffix_of(url.split("?", 1)[0], WINDOWS)
                if row["kind"] not in INSTALLER_TYPES.get(suffix, ()):
                    continue
                if same_repo(url, card) and third.url_inside_author(url, card):
                    yield card, manifest_url, row


def cask_matches(cards, casks):
    indexed = [(cask, third.homebrew_files(cask)) for cask in casks
               if not cask.get("disabled") and not cask.get("deprecated")]
    for card in cards:
        for cask, files in indexed:
            seen_files = set()
            for row in files:
                url = row["url"]
                if not same_repo(url, card) or not third.url_inside_author(url, card) \
                        or studio.solo_intel(url) or not third.clean_sha(row["sha256"]):
                    continue
                key = url, row["sha256"], str(row["version"])
                if key in seen_files:
                    continue
                seen_files.add(key)
                source = f"https://formulae.brew.sh/api/cask/{quote(cask['token'], safe='')}.json"
                yield card, source, third.file_record("homebrew", url, row["sha256"], version=row["version"])


def flathub_index(stream):
    """Indicizza gli AppStream desktop per repository upstream, anche quando il nome è diverso."""
    index = defaultdict(set)
    root = None
    for event, element in ElementTree.iterparse(stream, events=("start", "end")):
        if root is None:
            root = element
        if event != "end" or element.tag != "component":
            continue
        app_id = element.findtext("id", "")
        verified = element.findtext("custom/value[@key='flathub::verification::verified']")
        if element.get("type") == "desktop-application" and FLATHUB_ID.fullmatch(app_id) and verified == "true":
            for node in element.findall("url"):
                if node.get("type") not in {"homepage", "bugtracker", "vcs-browser"}:
                    continue
                found = studio.GITHUB.match((node.text or "").removeprefix("https://"))
                if found:
                    key = f"{found[1].lower()}/{found[2].lower().removesuffix('.git')}"
                    if same_repo(node.text, {"repo": f"https://github.com/{key}"}):
                        index[key].add(app_id)
        root.remove(element)
    return index


def flathub_match(card, app_id, reader, allowed, today, release):
    source = standard.FLATHUB_APPS + app_id
    detail = reader(f"{studio.URL_FLATHUB}/{app_id}")
    size_url = f"https://flathub.org/api/v2/summary/{app_id}"
    summary = reader(size_url)
    if detail is studio.NON_LETTO or summary is studio.NON_LETTO:
        return None, None, "dati Flathub non letti"
    detail, summary = json.loads(detail or "{}"), json.loads(summary or "{}")
    verified = (detail.get("metadata") or {}).get("flathub::verification::verified")
    urls = detail.get("urls") or {}
    if str(verified).lower() != "true" or not any(
            same_repo(urls.get(key), card) for key in ("homepage", "bugtracker", "vcs-browser")):
        return None, None, "API Flathub senza conferma dello stesso repo verificato"
    current = third._numeric_core((release or {}).get("tag_name"))
    stable = next((item.get("version") for item in detail.get("releases", [])
                   if item.get("type") == "stable"), None)
    if not current or third._numeric_core(stable) != current or third.PRE_RELEASE.search(str(stable)):
        return None, None, "versione stabile Flathub diversa dalla release corrente"
    size = summary.get("download_size")
    if summary.get("branch") != "stable" or "x86_64" not in (summary.get("arches") or []) \
            or type(size) is not int or size <= 0:
        return None, None, "ref stabile x86_64 o dimensione assente"
    channel = {"platform": "linux", "manager": "flatpak", "id": app_id, "source": source,
               "download_size": size, "download_size_source": size_url, "download_size_checked": today.isoformat()}
    channels = list(card.get("distribution") or [])
    for i, existing in enumerate(channels):
        if (existing.get("platform"), existing.get("manager")) != ("linux", "flatpak"):
            continue
        if existing.get("id") != app_id or existing.get("source") != source:
            return None, None, "la scheda dichiara già un altro canale Flatpak"
        channels[i] = {**existing, **channel}
        break
    else:
        channels.append(channel)
    if app_id in allowed and allowed[app_id] != card["repo"]:
        return None, None, "id Flathub legato a un altro repo nel catalogo"
    ref_url = f"https://dl.flathub.org/repo/refs/heads/app/{app_id}/x86_64/stable"
    ref = reader(ref_url)
    if ref is studio.NON_LETTO:
        return None, None, "ref Flathub non letto"
    commit = standard.flathub_commit(app_id, reader=lambda _: (ref or b"").decode("ascii", "replace"))
    updated = dict(card, distribution=channels)
    row = standard.evaluate_flathub(updated, (card.get("stars") or {}).get("count"), release, LINUX, today,
                                    {**allowed, app_id: card["repo"]}, commit, store_policy=True)
    if not row["passes"]:
        return None, None, row["why"]
    return row, updated, ""


SNAP_NAME = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
SNAP_INFO = "https://api.snapcraft.io/v2/snaps/info/"


def snap_candidates(path):
    if not path.is_file():
        return {}
    by_repo = defaultdict(set)
    with path.open(encoding="utf-8") as stream:
        for number, line in enumerate(stream, 1):
            candidate = json.loads(line)
            if not isinstance(candidate, dict):
                raise ValueError(f"{path}:{number}: candidato Snap non valido")
            name = candidate.get("id_fonte")
            repo = standard.GITHUB_REPO.fullmatch(str(candidate.get("repo") or ""))
            if candidate.get("fonte") == "snap" and repo and isinstance(name, str) \
                    and len(name) <= 40 and SNAP_NAME.fullmatch(name):
                by_repo[repo[1].lower()].add(name)
    return by_repo


def snap_match(card, name, release, today, reader):
    """Controlla il candidato contro lo Store. Snapd gestisce installazioni macchina."""
    url = SNAP_INFO + name + "?fields=links,license,version,download,revision,confinement"
    raw = reader(url, {"Snap-Device-Series": "16", "Snap-Device-Architecture": "amd64"})
    if raw is studio.NON_LETTO:
        return "non_misurato", "dati Snap Store non letti"
    try:
        info = json.loads(raw or "{}")
        snap = info.get("snap") or {}
        links = (snap.get("links") or {}).get("source") or []
        if info.get("name") != name or not any(same_repo(link, card) for link in links):
            return "senza_canale", "Snap Store senza conferma del repository"
        if not snap.get("license") or not card.get("license"):
            return "senza_canale", "licenza mancante"
        age = standard.age_days(release or {}, today)
        current = third._numeric_core((release or {}).get("tag_name"))
        if not current or not standard.stable_release(release) or age is None or not 0 <= age <= standard.RELEASE_MAX_DAYS:
            return "senza_canale", "release GitHub stabile e recente assente"
        for row in info.get("channel-map") or []:
            channel, download = row["channel"], row.get("download") or {}
            version = row.get("version")
            if channel.get("architecture") != "amd64" or channel.get("risk") != "stable" \
                    or channel.get("track") != (info.get("default-track") or "latest") \
                    or row.get("confinement") != "strict":
                continue
            if third._numeric_core(version) != current or third.PRE_RELEASE.search(str(version)):
                continue
            revision, snap_id = row.get("revision"), info.get("snap-id")
            if not isinstance(snap_id, str) or not re.fullmatch(r"[a-zA-Z0-9]{32}", snap_id) \
                    or type(revision) is not int or revision <= 0:
                continue
            size = download.get("size")
            if download.get("url") != f"https://api.snapcraft.io/api/v1/snaps/download/{snap_id}_{revision}.snap" \
                    or type(size) is not int or size <= 0 \
                    or not re.fullmatch(r"[a-f0-9]{96}", download.get("sha3-384") or ""):
                continue
            return "solo_537", "snapd richiede un'installazione con scope macchina"
    except (AttributeError, KeyError, TypeError, ValueError):
        return "non_misurato", "dati Snap Store illeggibili"
    return "senza_canale", "nessuna revisione stabile amd64 con versione e hash richiesti"


def checked_file(card, system, row, release, today, resolve, mac):
    if not release:
        return "senza_canale", "nessuna release", None
    known_failure = WINDOWS_REFUSALS.get((card["id"], third._numeric_core(row.get("version")))) if system == WINDOWS else None
    if known_failure:
        return "senza_canale", known_failure, None
    # Verifica i metadati prima di contattare l'indirizzo.
    preliminary = third.evaluate(card, None, release, system, today, dict(row, size=1), store_policy=True)
    if not preliminary["passes"]:
        if preliminary.get("scope") == "machine":
            return "solo_537", "scope macchina", None
        return "senza_canale", preliminary["why"], None
    _, size, error = resolve(row["url"], card)
    if error or not size:
        return "non_misurato", error or "dimensione del file non ottenuta", None
    verdict = dict(preliminary, bytes=size)
    entry_row = {k: v for k, v in verdict.items() if k not in {"scope", "file_version"}}
    entry, why = auto.entry_of(card["id"], system, entry_row, mac, today)
    if not entry or not auto.offers(entry):
        state = "da_leggere_mac" if why == "pacchetto Mac non ancora letto" else "senza_canale"
        return state, why, verdict if state == "da_leggere_mac" else None
    return "sbloccata", "", entry


def resolve_cached(network, url, card):
    # Il risultato dipende anche dal sito e dal repository autorizzati, non solo dall'URL.
    key = hashlib.sha256(json.dumps([url, card["repo"], card.get("website")]).encode()).hexdigest()
    path = network.cache / f"pacchetto-{key}.json"
    if path.is_file() and time() - path.stat().st_mtime < 3 * 86400:
        return url, auto.read_json(path), None
    _, size, error = third.resolve_chain(url, card)
    if size and not error:
        auto.write(size, path)
    return url, size, error


def already_offered(card, system, verified, entries, consent, today):
    entry = entries.get(card["id"])
    return auto.proven(verified, system, card["id"]) or (system == MAC and card["id"] in consent) \
        or bool(entry and auto.is_fresh(entry, today) and auto.offers(entry))


def measure(cards, verified, entries, esiti, mac, allowed_data, network, today, compiled_bundles, snaps=None):
    consent = auto.consent_ids()
    card_ids = {card["id"] for card in cards}
    report = {system: {} for system in standard.SYSTEMS}
    candidates = {system: [] for system in standard.SYSTEMS}
    release_cache = standard.Cache(network.cache / "release", releases.github)
    found = {}

    def release_for(card):
        app_id = card["id"]
        if app_id not in found:
            rows, errors = auto.read_releases([card], release_cache)
            found[app_id] = (rows.get(app_id) or {}, errors.get(app_id))
        return found[app_id]

    for system in standard.SYSTEMS:
        os_name, arch = system.split("/")
        system_entries = entries.get(os_name, {}).get(arch, {})
        for card in cards:
            app_id = card["id"]
            if not auto.repository(card) or already_offered(card, system, verified, system_entries, consent, today):
                continue
            candidates[system].append(card)
            report[system][app_id] = []

    reader = lambda url: read_cached(network, url)
    resolve = lambda url, card: resolve_cached(network, url, card)
    casks = json.loads(studio.scarica(studio.URL_CASK, network.cache / "cask.json"))
    msix = network.cache / "winget-source.msix"
    studio.scarica(studio.URL_WINGET, msix)
    with zipfile.ZipFile(msix) as archive:
        archive.extract("Public/index.db", network.cache)
    index = studio.indice_winget(network.cache / "Public/index.db")
    flat_archive = network.cache / "flathub-appstream.xml.gz"
    studio.scarica(APPSTREAM, flat_archive)
    with gzip.open(flat_archive) as stream:
        flatpak_ids = flathub_index(stream)

    additions = {system: {} for system in standard.SYSTEMS}
    flatpak_updates = {}
    mac_list = {}

    def record(system, card, source, state, reason):
        report[system][card["id"]].append({"fonte": source, "esito": state, "motivo": reason})

    claimed_bundles = {entry["mac"]["bundle_id"]: app_id
                       for app_id, entry in entries.get("macos", {}).get("arm64", {}).items()
                       if (entry.get("mac") or {}).get("bundle_id")}
    compiled = None
    for system, matches in ((MAC, cask_matches(candidates[MAC], casks)),
                            (WINDOWS, winget_matches(candidates[WINDOWS], index, reader))):
        for card, source, row in matches:
            app_id = card["id"]
            if app_id in additions[system]:
                continue
            if row is None:
                record(system, card, source, "non_misurato", "manifest winget non letto")
                continue
            if third.PRE_RELEASE.search(str(row["version"])):
                record(system, card, source, "senza_canale", "il manifest offre una versione di prova")
                continue
            release, error = release_for(card)
            if error:
                record(system, card, source, "non_misurato", "release GitHub non letta")
                continue
            if standard.evaluate(card, (card.get("stars") or {}).get("count"), release, system, today)["passes"]:
                record(system, card, source, "pacchetto_autore", "la release corrente offre un pacchetto diretto")
                continue
            state, reason, entry = checked_file(card, system, row, release, today, resolve, mac)
            if state == "sbloccata":
                bundle_id = (entry.get("mac") or {}).get("bundle_id")
                if bundle_id and compiled is None:
                    compiled = compiled_bundles()
                if bundle_id and (claimed_bundles.get(bundle_id, app_id) != app_id
                                  or (compiled or {}).get(bundle_id, app_id) != app_id):
                    state, reason = "senza_canale", "identità Mac già attribuita a un'altra scheda"
                else:
                    auto.validate({system.split("/")[0]: {system.split("/")[1]: {app_id: entry}}}, card_ids, verified)
                    additions[system][app_id] = entry
                    if bundle_id:
                        claimed_bundles[bundle_id] = app_id
            elif system == MAC and entry:
                if (mac.get(app_id) or {}).get("sha256") != entry["sha256"]:
                    if app_id not in mac_list or (state == "da_leggere_mac" and mac_list[app_id][0] != state):
                        mac_list[app_id] = (state, {"id": app_id, **{key: entry[key] for key in ("url", "asset", "sha256", "bytes")}})
            record(system, card, source, state, reason)

    allowed = allowed_data["verificati"]
    excluded = {entry["flathub"] for entry in allowed_data.get("escluse", [])}
    for card in candidates[LINUX]:
        app_id = card["id"]
        for flatpak_id in sorted(flatpak_ids[auto.repository(card).lower()]):
            source = standard.FLATHUB_APPS + flatpak_id
            if flatpak_id in excluded or card.get("delivery") != "desktop":
                record(LINUX, card, source, "senza_canale", "canale escluso o scheda non desktop")
                continue
            release, error = release_for(card)
            if error:
                record(LINUX, card, source, "non_misurato", "release GitHub non letta")
                continue
            if standard.evaluate(card, (card.get("stars") or {}).get("count"), release, LINUX, today)["passes"]:
                record(LINUX, card, source, "pacchetto_autore", "la release corrente offre un pacchetto diretto")
                continue
            try:
                row, updated, why = flathub_match(card, flatpak_id, reader, allowed, today, release)
            except (ValueError, AttributeError, TypeError):
                record(LINUX, card, source, "non_misurato", "dati Flathub illeggibili")
                continue
            if row is None:
                record(LINUX, card, source, "non_misurato" if "non lett" in why else "senza_canale", why)
                continue
            entry, why = auto.entry_of(app_id, LINUX, row, {}, today, flathub_ids={flatpak_id})
            if entry and auto.offers(entry):
                additions[LINUX][app_id] = entry
                flatpak_updates[app_id] = updated
                allowed[flatpak_id] = card["repo"]
                record(LINUX, card, source, "sbloccata", "")
                break
            record(LINUX, card, source, "senza_canale", why)

    for card in candidates[LINUX]:
        for name in sorted((snaps or {}).get(auto.repository(card).lower(), ())):
            source = f"https://snapcraft.io/{name}"
            release, error = release_for(card)
            if error:
                record(LINUX, card, source, "non_misurato", "release GitHub non letta")
                continue
            state, reason = snap_match(card, name, release, today,
                                       lambda url, headers: read_cached(network, url, headers=headers))
            record(LINUX, card, source, state, reason)

    counts = {}
    # Una riga per scheda: quando un match riesce, altri candidati carenti non la fanno contare due volte.
    priority = ("sbloccata", "solo_537", "da_leggere_mac", "pacchetto_autore", "non_misurato", "senza_canale")
    for system, rows in report.items():
        counts[system] = dict.fromkeys(priority, 0)
        for app_id, evidence in rows.items():
            states = {row["esito"] for row in evidence}
            state = next((state for state in priority if state in states), "senza_canale")
            counts[system][state] += 1
            rows[app_id] = {"esito": state, "candidati": evidence}
    result = {"data": today.isoformat(), "esiti_base": esiti["date"], "totali": counts, "schede": report,
              "lettura_mac": [row for _, row in mac_list.values()], "aggiunte": additions}
    return result, flatpak_updates


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", required=True, type=Path)
    parser.add_argument("--report", required=True, type=Path)
    parser.add_argument("--mac", type=Path, default=auto.REPORT / "lettura-mac.json")
    parser.add_argument("--snap", type=Path, default=auto.ROOT / "data/importatore/candidati/snap.jsonl",
                        help="candidati Snap nel formato comune dell'importatore")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    cards, verified, entries = map(auto.read_json, (auto.CARDS, auto.VERIFIED, auto.AUTO))
    allowlist = auto.ROOT / standard.FLATHUB_ALLOWLIST
    allowed = auto.read_json(allowlist)
    today = datetime.now(timezone.utc).date()
    result, updates = measure(cards, verified, entries, auto.read_json(studio.ESITI), auto.read_json(args.mac),
                              allowed, studio.Rete(args.cache, 1500), today, lambda: auto.rust("bundles"), snap_candidates(args.snap))
    auto.write(result, args.report)
    print(json.dumps(result["totali"], ensure_ascii=False, indent=2))
    for system, additions in result["aggiunte"].items():
        if additions:
            os_name, arch = system.split("/")
            entries.setdefault(os_name, {}).setdefault(arch, {}).update(additions)
    auto.validate(entries, {card["id"] for card in cards}, verified)
    if args.apply and updates:
        updated = [updates.get(card["id"], card) for card in cards]
        auto.CARDS.write_text(json.dumps(updated, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        allowlist.write_text(json.dumps(allowed, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
    if args.apply and any(result["aggiunte"].values()):
        auto.write(entries, auto.AUTO)


if __name__ == "__main__":
    main()
