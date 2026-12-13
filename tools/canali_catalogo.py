#!/usr/bin/env python3
"""Ricerca e verifica i canali mancanti del catalogo.

python3 tools/canali_catalogo.py --cache DIR --report DIR/esiti.json [--apply]
Il rapporto contiene i candidati, le esclusioni e l'elenco per lettura_statica_mac.py.
L'opzione --mac aggiunge letture statiche (legate allo SHA-256). La misura parte
dagli esiti del controllo automatico e salva solo le nuove voci strette con --apply.
--homebrew-only interroga soltanto Homebrew e GitHub. --candidates aggiunge la
misura dei repository del JSONL dell'importatore che non hanno ancora una
scheda. --release-snapshot riusa la cache a lotti con le licenze dei repository.
"""

import argparse
import gzip
import hashlib
import json
import re
import sqlite3
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from http.client import HTTPException
from io import BytesIO
from pathlib import Path
from subprocess import TimeoutExpired
from time import time
from urllib.parse import quote, unquote, urlsplit
from urllib.request import Request, build_opener
from xml.etree import ElementTree

import aggiorna_release as releases
import canali_terzi as third
import controllo_automatico as auto
from agente_schema import write_atomic
from importatore_fonti import licenza, repo_github
import standard_installabile as standard
import studio_installa_su_tutte as studio

MAC, LINUX, WINDOWS = standard.SYSTEMS
APPSTREAM = "https://dl.flathub.org/repo/appstream/x86_64/appstream.xml.gz"
MAC_RECEIPTS = auto.ROOT / "docs/verification/cicli-mac-026/parte-4/receipts"
FLATHUB_ID = re.compile(r"[A-Za-z_][A-Za-z0-9_-]*(?:\.[A-Za-z_][A-Za-z0-9_-]*){2,}")
INSTALLER_TYPES = {".exe": {"inno", "nullsoft", "exe", "portable"}, ".zip": {"zip"}, ".msi": {"msi", "wix"}}
# Decisioni sulle versioni già misurate, da docs/verification/canali-terzi.
WINDOWS_REFUSALS = {
    ("cloudcompare", "2.13.2"): "setup rifiutato nella prova #515: chiede amministratore",
    ("shutter-encoder", "20.5"): "hash del manifest stantio nella prova #537",
}

SNAP_INFO = "https://api.snapcraft.io/v2/snaps/info/"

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


def winget_aliases(path):
    """Moniker e nomi registrati nell'indice, anche quando il nome visibile è cambiato."""
    aliases = defaultdict(set)
    with sqlite3.connect(f"{path.resolve().as_uri()}?mode=ro", uri=True) as db:
        for package, alias in db.execute(
                "SELECT ids.id, monikers.moniker FROM manifest JOIN ids ON ids.rowid=manifest.id "
                "JOIN monikers ON monikers.rowid=manifest.moniker "
                "UNION SELECT ids.id, norm_names.norm_name FROM manifest JOIN ids ON ids.rowid=manifest.id "
                "JOIN norm_names_map ON norm_names_map.manifest=manifest.rowid "
                "JOIN norm_names ON norm_names.rowid=norm_names_map.norm_name"):
            if len(key := studio.squash(alias)) >= 3:
                aliases[package].add(key)
    return aliases


def winget_matches(cards, index, reader, aliases=None):
    import yaml

    names = defaultdict(list)
    for entry in index:
        package_id, name, _, _ = entry
        for key in {studio.squash(name), studio.squash(package_id.rsplit(".", 1)[-1]),
                    *((aliases or {}).get(package_id, ()))}:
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
                yield card, manifest_url, row


def cask_matches(cards, casks):
    indexed = defaultdict(list)
    for cask in casks:
        if cask.get("disabled") or cask.get("deprecated"):
            continue
        seen_files = set()
        for row in third.homebrew_files(cask):
            url = row["url"]
            repo = studio.repo_di({"repo": url})
            if not repo or studio.solo_intel(url) or not third.clean_sha(row["sha256"]):
                continue
            key = url, row["sha256"], str(row["version"])
            if key in seen_files:
                continue
            seen_files.add(key)
            source = f"https://formulae.brew.sh/api/cask/{quote(cask['token'], safe='')}.json"
            indexed[repo].append((source, third.file_record("homebrew", url, row["sha256"], version=row["version"])))
    for card in cards:
        for source, row in indexed[studio.repo_di(card)]:
            if same_repo(row["url"], card) and third.url_inside_author(row["url"], card):
                yield card, source, row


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
        if element.get("type") == "desktop-application" and FLATHUB_ID.fullmatch(app_id):
            for node in element.findall("url"):
                if node.get("type") not in {"homepage", "bugtracker", "vcs-browser"}:
                    continue
                found = studio.GITHUB.match((node.text or "").removeprefix("https://"))
                if found:
                    key = f"{found[1].lower()}/{found[2].lower().removesuffix('.git')}"
                    if same_repo(node.text, {"repo": f"https://github.com/{key}"}):
                        index[key].add(app_id)
                elif (node.text or "").startswith("https://"):
                    key = node.text.rstrip("/").lower().removesuffix("/-/issues").removesuffix("/issues").removesuffix(".git")
                    index[key].add(app_id)
        root.remove(element)
    return index


def flathub_match(card, app_id, reader, allowed, today, release):
    if card.get("delivery") != "desktop":
        return None, None, "la scheda non è un'app desktop"
    source = standard.FLATHUB_APPS + app_id
    detail = reader(f"{studio.URL_FLATHUB}/{app_id}")
    size_url = f"https://flathub.org/api/v2/summary/{app_id}"
    summary = reader(size_url)
    if detail is studio.NON_LETTO or summary is studio.NON_LETTO:
        return None, None, "dati Flathub non letti"
    detail, summary = json.loads(detail or "{}"), json.loads(summary or "{}")
    urls = detail.get("urls") or {}
    repo = auto.repository(card)
    if repo:
        identity = any(same_repo(urls.get(key), card) for key in ("homepage", "bugtracker", "vcs-browser", "vcs_browser"))
    else:
        upstream = card["repo"].lower().rstrip("/").removesuffix(".git")
        links = [str(urls.get(key) or "").lower().rstrip("/").removesuffix(".git")
                 for key in ("homepage", "bugtracker", "vcs-browser", "vcs_browser")]
        identity = any(
            url.removesuffix("/-/issues").removesuffix("/issues") == upstream for url in links)
    if not identity or detail.get("type") != "desktop-application" or detail.get("is_eol"):
        return None, None, "API Flathub senza una scheda attiva dello stesso repository"
    upstream_version = (release.get("tag_name") or (card.get("release") or {}).get("version") or "")
    newest = next((r.get("version") for r in detail.get("releases") or [] if r.get("type") == "stable"), None)
    selected = third._numeric_core(newest)
    required = third._numeric_core(upstream_version)
    selected_parts = studio.versione_chiave(selected or "")[0]
    required_parts = studio.versione_chiave(required or "")[0]
    width = max(len(selected_parts), len(required_parts))
    selected_version = selected_parts + (0,) * (width - len(selected_parts))
    required_version = required_parts + (0,) * (width - len(required_parts))
    if not selected_parts or not required_parts or selected_version < required_version:
        return None, None, "versione stabile Flathub indietro o non confrontabile"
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
    if not commit:
        return None, None, "ref stabile Flathub senza commit valido"
    tag = release.get("tag_name") if selected_version == required_version else selected
    tag = tag or selected
    if not auto.NAME_RULE.fullmatch(tag):
        tag = selected
    return {"tag": tag, "asset": app_id, "suffix": ".flatpak", "sha256": commit, "bytes": size,
            "url": source, "source": "flathub"}, updated, ""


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


def github_release_asset(card, tag, asset):
    """Il file esatto della release del repository della scheda, senza URL di terzi."""
    url = asset.get("browser_download_url") or ""
    name = asset.get("name") or ""
    if not auto.asset_name_ok(name) or not same_repo(url, card):
        return False
    parts = urlsplit(url)
    if parts.query or parts.fragment:
        return False
    path = unquote(parts.path)
    repo = auto.repository(card)
    prefix = f"/{repo}/releases/download/"
    return path[:len(prefix)].lower() == prefix.lower() and path[len(prefix):] == f"{tag}/{name}"


def published_asset(card, system, package, release):
    """La voce del manifest può puntare a un mirror: nel catalogo entra solo il file GitHub con gli stessi byte."""
    tag = release.get("tag_name")
    sha = third.clean_sha(package.get("sha256"))
    if not sha or not standard.stable_release(release) or not tag \
            or not re.fullmatch(r"[vV]?\d+(?:\.\d+){1,3}", tag):
        return None
    if third.PRE_RELEASE.search(str(package["version"])) \
            or not third.matches_release_version(package["version"], tag):
        return None
    manifest_path = package["url"].split("?", 1)[0].split("#", 1)[0]
    manifest_name = unquote(manifest_path.rsplit("/", 1)[-1])
    for asset in release.get("assets") or []:
        if not github_release_asset(card, tag, asset):
            continue
        if system == MAC and (asset["browser_download_url"] != package["url"]
                              or not standard.same_component(asset["name"], standard.aliases(card))):
            continue
        digest = standard.digest_of(asset)
        name = asset["name"]
        if digest != sha and (digest or manifest_name != name):
            continue
        if standard.platform_fit(name, system) is None or not third._file_version_matches(name, package["version"]):
            continue
        if system == WINDOWS and package.get("kind") not in INSTALLER_TYPES.get(standard.suffix_of(name, system), ()):
            continue
        return asset
    return None


def mac_from_receipt(receipt, row):
    """Riusa i fatti verificati da static-air per gli stessi byte, senza eseguire l'app."""
    for attempt in receipt.get("attempts", []):
        if any(attempt.get(key) != row[field] for key, field in (
                ("sha256", "sha256"), ("url", "url"), ("bytes", "bytes"))):
            continue
        checks = attempt.get("checks") or {}
        archs = (checks.get("archs") or "").split()
        if archs and set(archs) <= {"x86_64", "i386"}:
            return {"sha256": row["sha256"], "rule": "fuori", "why": "lettura Air: eseguibile principale solo Intel"}
        bundles = checks.get("bundles") or []
        if row["suffix"] in {".dmg", ".zip"} and not bundles and any(
                name.lower().endswith(".pkg") for name in checks.get("archive_entries", [])):
            return {"sha256": row["sha256"], "rule": "fuori", "why": "lettura Air: installer .pkg dentro un contenitore senza app"}
        if "arm64" not in archs or len(bundles) != 1 or "/" in bundles[0] or not bundles[0].endswith(".app") \
                or checks.get("nested_archives") or row["suffix"] not in {".dmg", ".zip"}:
            continue
        if checks.get("codesign") != "PASS" or "source=Notarized Developer ID" not in checks.get("gatekeeper", ()):
            continue
        team = next((item.removeprefix("TeamIdentifier=") for item in checks.get("signature_identity", [])
                     if re.fullmatch(r"TeamIdentifier=[A-Z0-9]{10}", item)), None)
        identity = checks.get("identity") or {}
        if not team or not identity.get("CFBundleIdentifier") or not identity.get("CFBundleShortVersionString"):
            continue
        return {"sha256": row["sha256"], "rule": "nessuna", "app": {
            "bundle_id": identity["CFBundleIdentifier"], "bundle_name": bundles[0].removesuffix(".app"),
            "version": identity["CFBundleShortVersionString"], "team": team, "signature": "developer_id_notarizzata",
        }}
    return None


def checked_file(card, system, row, release, today, resolve, mac, read_msi, read_hash):
    if system == MAC:
        if not str(card.get("license") or "").strip():
            return "senza_canale", "licenza della scheda mancante", None
        if row.get("scope") not in (None, "user"):
            return "senza_canale", "installazione Mac fuori dallo scope utente", None
    age = standard.age_days(release, today)
    if age is None or age > standard.RELEASE_MAX_DAYS:
        return "senza_canale", "data della release assente o troppo vecchia", None
    if system == WINDOWS:
        scope = (row.get("scope") or "").lower()
        if scope != "user" and not (scope == "" and row.get("kind") in {"zip", "portable"}):
            state = "solo_537" if scope == "machine" and published_asset(card, system, row, release) else "senza_canale"
            return state, "scope winget diverso da utente", None
        if row.get("arch") != "x64":
            return "senza_canale", "installer di un'altra architettura", None
    asset = published_asset(card, system, row, release)
    if asset is None:
        return "senza_canale", "nessun asset della release corrente con lo stesso hash e architettura", None
    version = third._numeric_core(row["version"])
    known_failure = WINDOWS_REFUSALS.get((card["id"], version)) if system == WINDOWS else None
    if known_failure:
        return "senza_canale", known_failure, None
    size = asset.get("size")
    if type(size) is not int or size <= 0:
        return "senza_canale", "dimensione GitHub non valida", None
    url = asset["browser_download_url"]
    download_card = dict(card, website=None)
    if system == MAC:
        if size > 2_200_000_000 or standard.suffix_of(asset["name"], MAC) not in third.THIRD_SUFFIXES[MAC]:
            return "senza_canale", "formato o dimensione oltre i limiti della lettura Mac", None
    else:
        _, total, error = resolve(url, download_card)
        if error or total != size:
            return "non_misurato", "il file pubblicato non è raggiungibile con la dimensione dichiarata", None
    digest = standard.digest_of(asset)
    if system == MAC or not digest:
        try:
            digest = read_hash(url, download_card, size)
        except (OSError, HTTPException, ValueError):
            return "non_misurato", "hash del file GitHub non misurato", None
        if digest != third.clean_sha(row["sha256"]):
            return "senza_canale", "hash del manifest diverso dai byte dell'asset GitHub", None
    verdict = {"tag": release["tag_name"], "asset": asset["name"], "bytes": size, "sha256": digest,
               "url": url, "source": row["source"], "suffix": standard.suffix_of(asset["name"], system)}
    windows = {}
    if verdict["suffix"] == ".msi":
        try:
            per_user, why = read_msi(card["id"], auto.repository(card), verdict)
        except (OSError, ValueError) as error:
            return "non_misurato", f"MSI non letto ({type(error).__name__})", None
        windows[card["id"]] = {"sha256": verdict["sha256"], "per_user": per_user, "why": why}
    app_id = card["id"]
    if system == MAC and (mac.get(app_id) or {}).get("sha256") != digest:
        receipt_path = MAC_RECEIPTS / f"{app_id}.json"
        if receipt_path.is_file() and (reading := mac_from_receipt(auto.read_json(receipt_path), verdict)):
            mac = {**mac, app_id: reading}
    entry, why = auto.entry_of(app_id, system, verdict, mac, today, windows=windows)
    if not entry or (system == MAC and "rule" in entry) or not auto.offers(entry):
        state = "da_leggere_mac" if why == "pacchetto Mac non ancora letto" else "senza_canale"
        return state, why, verdict if state == "da_leggere_mac" else None
    return "sbloccata", "", entry


def resolve_cached(network, url, card):
    # Il risultato dipende anche dal sito e dal repository autorizzati, non solo dall'URL.
    key = hashlib.sha256(json.dumps([url, card["repo"], card.get("website")]).encode()).hexdigest()
    name = f"pacchetto-{key}.json"
    try:
        path = studio.percorso_cache(network.cache, name)
        if path.is_file() and time() - path.stat().st_mtime < 3 * 86400:
            return url, auto.read_json(path), None
        _, size, error = third.resolve_chain(url, card)
        if size and not error:
            studio.salva_cache(network.cache, name, BytesIO(json.dumps(size).encode()))
    except (OSError, ValueError):
        return url, None, "cache della dimensione non valida"
    return url, size, error


def sha_of_asset(cache, url, card, size, today):
    key = hashlib.sha256(json.dumps([url, size, today.isoformat()]).encode()).hexdigest()
    name = f"sha256-{key}.json"
    path = studio.percorso_cache(cache, name)
    if path.is_file():
        return auto.read_json(path)
    final, total, error = third.resolve_chain(url, card)
    if error or total != size:
        raise ValueError("dimensione sconosciuta")
    sha = hashlib.sha256()
    remaining = size
    opener = build_opener(third._NoRedirect)
    with opener.open(Request(final, headers={"User-Agent": auto.USER_AGENT}), timeout=60) as response:
        while chunk := response.read(min(1 << 20, remaining + 1)):
            remaining -= len(chunk)
            if remaining < 0:
                raise ValueError("dimensione diversa")
            sha.update(chunk)
    if remaining:
        raise ValueError("file incompleto")
    value = sha.hexdigest()
    studio.salva_cache(cache, name, BytesIO(json.dumps(value).encode()))
    return value


def already_offered(card, system, verified, entries, consent, today):
    entry = entries.get(card["id"])
    return auto.proven(verified, system, card["id"]) or (system == MAC and card["id"] in consent) \
        or bool(entry and auto.is_fresh(entry, today) and auto.offers(entry))


def measure(cards, verified, entries, esiti, mac, allowed_data, network, today, compiled_bundles, snaps=None,
            *, homebrew_only=False, casks=None, release_snapshot=None, candidate_run=False):
    systems = (MAC,) if homebrew_only else standard.SYSTEMS
    recipe_file = auto.ROOT / "crates/core/src/flathub.rs"
    compiled_flathub = set(re.findall(r'(?m)^    \("([^"]+)", "[^"]+"\),$', recipe_file.read_text())) if not homebrew_only else set()
    consent = auto.consent_ids()
    card_ids = {card["id"] for card in cards}
    report = {system: {} for system in systems}
    candidates = {system: [] for system in systems}
    release_cache = standard.Cache(network.cache / "release", releases.github)
    found = {}

    def release_for(card):
        app_id = card["id"]
        if app_id not in found:
            repo = auto.repository(card).lower()
            if release_snapshot:
                owner, name = repo.split("/")
                path = release_snapshot / f"repo-{owner}" / f"{name}.json"
                if path.is_file():
                    found[app_id] = (auto.read_json(path)["release"] or {}, None)
                else:
                    found[app_id] = ({}, "release assente dalla cache")
            else:
                try:
                    found[app_id] = (release_cache.release(repo), None)
                except (ValueError, OSError, TimeoutExpired) as error:
                    found[app_id] = ({}, str(error)[:200])
        return found[app_id]

    for system in systems:
        os_name, arch = system.split("/")
        system_entries = entries.get(os_name, {}).get(arch, {})
        for card in cards:
            app_id = card["id"]
            if already_offered(card, system, verified, system_entries, consent, today):
                continue
            if system == MAC and card.get("delivery") == "repo":
                continue
            if system == LINUX and app_id in compiled_flathub:
                continue
            if system != LINUX and not auto.repository(card):
                if system == WINDOWS:
                    report[system][app_id] = []
                continue
            candidates[system].append(card)
            report[system][app_id] = []

    reader = lambda url: read_cached(network, url)
    resolve = lambda url, card: resolve_cached(network, url, card)
    read_hash = lambda url, card, size: sha_of_asset(network.cache, url, card, size, today)
    if casks is None:
        casks = json.loads(studio.scarica(studio.URL_CASK, network.cache / "cask.json"))
    matches_by_system = [(MAC, cask_matches(candidates[MAC], casks))]
    if not homebrew_only:
        msix = "winget-source.msix"
        studio.scarica(studio.URL_WINGET, network.cache / msix)
        winget_db = studio.estrai_indice_winget(network.cache, msix, "Public/index.db")
        index = studio.indice_winget(winget_db)
        aliases = winget_aliases(winget_db)
        flat_archive = "flathub-appstream.xml.gz"
        studio.scarica(APPSTREAM, network.cache / flat_archive)
        with gzip.open(studio.percorso_cache(network.cache, flat_archive)) as stream:
            flatpak_ids = flathub_index(stream)
        matches_by_system.append((WINDOWS, winget_matches(candidates[WINDOWS], index, reader, aliases)))

    additions = {system: {} for system in standard.SYSTEMS}
    flatpak_updates = {}
    mac_list = {}

    def record(system, card, source, state, reason):
        report[system][card["id"]].append({"fonte": source, "esito": state, "motivo": reason})

    claimed_bundles = {entry["mac"]["bundle_id"]: app_id
                       for app_id, entry in entries.get("macos", {}).get("arm64", {}).items()
                       if (entry.get("mac") or {}).get("bundle_id")}
    compiled = None
    for system, matches in matches_by_system:
        def jobs():
            for card, source, row in matches:
                if row is None:
                    record(system, card, source, "non_misurato", "manifest winget non letto")
                    continue
                release, error = release_for(card)
                if error:
                    record(system, card, source, "non_misurato", error)
                    continue
                if candidate_run and not card.get("license"):
                    card = dict(card, license=licenza(release.get("license")))
                yield card, source, row, release

        def check(job):
            card, source, row, release = job
            return card, source, *checked_file(card, system, row, release, today, resolve, mac, auto.fetch_msi_reading, read_hash)

        if system == MAC:
            with ThreadPoolExecutor(max_workers=8) as pool:
                checked = list(pool.map(check, jobs()))
        else:
            checked = map(check, jobs())
        for card, source, state, reason, entry in checked:
            app_id = card["id"]
            if app_id in additions[system]:
                continue
            if state == "sbloccata":
                bundle_id = (entry.get("mac") or {}).get("bundle_id")
                if bundle_id and compiled is None:
                    compiled = compiled_bundles()
                if bundle_id and (claimed_bundles.get(bundle_id, app_id) != app_id
                                  or (compiled or {}).get(bundle_id, app_id) != app_id):
                    state, reason = "senza_canale", "identità Mac già attribuita a un'altra scheda"
                else:
                    os_name, arch = system.split("/")
                    try:
                        auto.validate({os_name: {arch: {app_id: entry}}}, card_ids, verified)
                    except auto.Refused as error:
                        state, reason = "senza_canale", str(error)
                    else:
                        additions[system][app_id] = entry
                        if bundle_id:
                            claimed_bundles[bundle_id] = app_id
            elif system == MAC and entry:
                if (mac.get(app_id) or {}).get("sha256") != entry["sha256"]:
                    if app_id not in mac_list or (state == "da_leggere_mac" and mac_list[app_id][0] != state):
                        mac_list[app_id] = (state, {"id": app_id, **{key: entry[key] for key in ("url", "asset", "sha256", "bytes")}})
            record(system, card, source, state, reason)

    if homebrew_only:
        return report_of(report, additions, mac_list, esiti, today), flatpak_updates

    catalog_routes = allowed_data.setdefault("catalogo", {})
    owners = {route["flatpak"]: app_id for app_id, route in catalog_routes.items()}
    allowed = {**allowed_data["verificati"], **{route["flatpak"]: route["repo"] for route in catalog_routes.values()}}
    for card in candidates[LINUX]:
        app_id = card["id"]
        repo = auto.repository(card)
        key = (repo or card.get("repo") or "").lower().rstrip("/").removesuffix(".git")
        ids = set(flatpak_ids.get(key, []))
        declared = standard.flathub_id_of(card)
        if declared and FLATHUB_ID.fullmatch(declared):
            ids.add(declared)
        for flatpak_id in sorted(ids):
            source = standard.FLATHUB_APPS + flatpak_id
            if owners.get(flatpak_id, app_id) != app_id:
                record(LINUX, card, source, "senza_canale", "id Flatpak già attribuito a un'altra scheda")
                continue
            if repo:
                release, error = release_for(card)
            else:
                release, error = {}, None
            if error:
                record(LINUX, card, source, "non_misurato", "release GitHub non letta")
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
                owners[flatpak_id] = app_id
                catalog_routes[app_id] = {"flatpak": flatpak_id, "repo": card["repo"]}
                record(LINUX, card, source, "sbloccata", "")
                break
            record(LINUX, card, source, "senza_canale", why)

    for card in candidates[LINUX]:
        repo = (auto.repository(card) or "").lower()
        for name in sorted((snaps or {}).get(repo, ())):
            source = f"https://snapcraft.io/{name}"
            release, error = release_for(card)
            if error:
                record(LINUX, card, source, "non_misurato", "release GitHub non letta")
                continue
            state, reason = snap_match(card, name, release, today,
                                       lambda url, headers: read_cached(network, url, headers=headers))
            record(LINUX, card, source, state, reason)

    return report_of(report, additions, mac_list, esiti, today), flatpak_updates


def report_of(report, additions, mac_list, esiti, today):
    counts = {}
    # Una riga per scheda: quando un match riesce, altri candidati carenti non la fanno contare due volte.
    priority = ("sbloccata", "solo_537", "da_leggere_mac", "non_misurato", "senza_canale")
    for system, rows in report.items():
        counts[system] = dict.fromkeys(priority, 0)
        for app_id, evidence in rows.items():
            states = {row["esito"] for row in evidence}
            state = next((state for state in priority if state in states), "senza_canale")
            counts[system][state] += 1
            rows[app_id] = {"esito": state, "candidati": evidence}
    result = {"data": today.isoformat(), "esiti_base": esiti["date"], "totali": counts, "schede": report,
              "lettura_mac": [row for _, row in mac_list.values()], "aggiunte": additions}
    return result


def candidate_id(repo):
    name = "/".join(repo)
    slug = re.sub(r"[^a-z0-9-]", "-", repo[1])[:40].strip("-")
    return f"cask-{slug}-{hashlib.sha256(name.encode()).hexdigest()[:16]}"


def homebrew_candidates(paths, cards):
    current = {studio.repo_di(card) for card in cards}
    by_repo = {}
    for path in paths:
        with path.open(encoding="utf-8") as stream:
            for line in stream:
                if not line.strip():
                    continue
                row = json.loads(line)
                repo = repo_github(row.get("repo"))
                key = studio.repo_di({"repo": repo or ""})
                if not key or key in current:
                    continue
                badge = licenza(row.get("licenza"))
                card = by_repo.setdefault(key, {
                    "id": candidate_id(key), "repo": repo, "name": row["nome"],
                    "license": badge, "website": row.get("homepage"), "stars": {"count": row.get("stelle")},
                })
                if not card["license"] and badge:
                    card["license"] = badge
    return list(by_repo.values())


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", required=True, type=Path)
    parser.add_argument("--report", required=True, type=Path)
    parser.add_argument("--snap", type=Path, default=auto.ROOT / "data/importatore/candidati/snap.jsonl",
                        help="candidati Snap nel formato comune dell'importatore")
    parser.add_argument("--mac", type=Path, default=auto.REPORT / "lettura-mac.json")
    parser.add_argument("--bundles", type=Path, help="identità Mac dell'esempio auto_check bundles per lo stesso checkout")
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--homebrew-only", action="store_true")
    parser.add_argument("--casks", type=Path, help="snapshot dell’indice cask")
    parser.add_argument("--candidates", type=Path, nargs="+", help="JSONL dell’importatore per la misura dei candidati")
    parser.add_argument("--release-snapshot", type=Path, help="cache release del controllo a lotti (#583)")
    args = parser.parse_args()
    if (args.candidates or args.release_snapshot) and not args.homebrew_only:
        parser.error("--candidates e --release-snapshot richiedono --homebrew-only")

    args.cache.mkdir(parents=True, exist_ok=True)
    cards, verified, entries = map(auto.read_json, (auto.CARDS, auto.VERIFIED, auto.AUTO))
    allowlist = auto.ROOT / standard.FLATHUB_ALLOWLIST
    allowed = auto.read_json(allowlist)
    today = datetime.now(timezone.utc).date()
    bundles = lambda: auto.read_json(args.bundles) if args.bundles else auto.rust("bundles")
    network = studio.Rete(args.cache, 1500)
    casks = auto.read_json(args.casks) if args.casks else None
    if args.candidates and casks is None:
        casks = json.loads(studio.scarica(studio.URL_CASK, args.cache / "cask.json"))
    mac = auto.read_json(args.mac)
    esiti = auto.read_json(studio.ESITI)
    result, updates = measure(cards, verified, entries, esiti, mac, allowed, network, today,
                              bundles, None if args.homebrew_only else snap_candidates(args.snap),
                              homebrew_only=args.homebrew_only, casks=casks, release_snapshot=args.release_snapshot)
    if args.candidates:
        extra = homebrew_candidates(args.candidates, cards)
        claimed = dict(entries.get("macos", {}).get("arm64", {}), **result["aggiunte"][MAC])
        candidate_result, _ = measure(extra, {}, {"macos": {"arm64": claimed}}, esiti, mac, allowed, network, today,
                                      bundles, homebrew_only=True, casks=casks,
                                      release_snapshot=args.release_snapshot, candidate_run=True)
        result["candidati"] = candidate_result
        print(json.dumps(candidate_result["totali"], ensure_ascii=False, indent=2))
    auto.write(result, args.report)
    print(json.dumps(result["totali"], ensure_ascii=False, indent=2))
    for system, additions in result["aggiunte"].items():
        if additions:
            os_name, arch = system.split("/")
            entries.setdefault(os_name, {}).setdefault(arch, {}).update(additions)
    auto.validate(entries, {card["id"] for card in cards}, verified)
    if args.apply and updates:
        updated = [updates.get(card["id"], card) for card in cards]
        write_atomic(auto.CARDS, json.dumps(updated, ensure_ascii=False, indent=2) + "\n")
        allowed["nota_catalogo"] = "Canali prodotti dalla regola del 13 dicembre: AppStream e ref stabile x86_64 dello stesso progetto, senza soglia di stelle. Le altre sezioni conservano il referto storico della #519."
        write_atomic(allowlist, json.dumps(allowed, ensure_ascii=False, sort_keys=True) + "\n")
    if args.apply and any(result["aggiunte"].values()):
        write_atomic(auto.AUTO, json.dumps(entries, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
