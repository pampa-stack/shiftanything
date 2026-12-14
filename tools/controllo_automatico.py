"""Controllo automatico per offrire «Installa» senza prova completa (#208).

Un'app riceve «Installa» su un sistema se è provata (ricevuta, `verified-platforms.json`) OPPURE se
passa lo standard di `standard_installabile.py` (release stabile recente, pacchetto del suo
componente per quel sistema e chip, hash pubblicato, file scaricabile) e il launcher sa installare quel
pacchetto senza niente scritto apposta: su Linux x64 un AppImage; su macOS arm64 un'immagine disco o
uno zip con una sola app Developer ID notarizzata, letta senza aprirla da `lettura_statica_mac.py`.
Windows entra nell'elenco dello standard e nei conteggi, senza tasto. L'utente vede solo «Installa»:
questo dato è interno, mai un'etichetta.

Il pacchetto. Per le app con una ricetta si chiede prima a `select_asset` di `crates/core` (esempio
`auto_check`, serve cargo; `--picks` rilegge un risultato salvato); per le altre lo sceglie lo
standard. L'hash è il digest che l'API di GitHub calcola sul file salvato; se la release ha anche
`SHA256SUMS`, i due devono coincidere.

L'esito lega tag, file e hash: il launcher offre solo quel pacchetto e dopo 30 giorni l'esito scade.
Un esito che non passa più resta nel dato già scaduto: non offre niente, ma l'app installata prima
resta gestita. Un pacchetto Mac che chiede una regola che il launcher non ha entra con `rule` e non
offre niente. Il campione delle prove complete è stabile: `sha256(id) % 10 == 0`.

    python3 tools/controllo_automatico.py build --cache CARTELLA [--mac esiti-mac.json] [--picks F]
    python3 tools/controllo_automatico.py picks --cache CARTELLA --out F    (dove c'è cargo)
    python3 tools/controllo_automatico.py mac-list --cache CARTELLA --out F
    python3 tools/controllo_automatico.py counts | campione | check

Le release si leggono via GraphQL in gruppi di massimo 100 repository e si salvano in `--cache`.
La soglia delle stelle si applica ai progetti solo Repo. `candidati` legge il JSONL dell'importatore #584.
"""

import argparse
import hashlib
import json
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import quote
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import controllo_github
from lettura_archivio_linux import download as download_for_reading
import canali_terzi as third  # riuso: fonte winget/Homebrew con hash, solo dentro l'autore
import standard_installabile as standard

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
VERIFIED = ROOT / "apps" / "shiftanything-tauri-proof" / "verified-platforms.json"
AUTO = ROOT / "apps" / "shiftanything-tauri-proof" / "auto-checked-platforms.json"
REPORT = ROOT / "docs" / "verification" / "standard-installabile"
COUNTS = REPORT / "counts.json"
REPO_CATALOG = ROOT / "data" / "repo.json"
MILESTONES = {"installa": (1000, 2000, 3000), "repo": (5000, 10000)}
STALE_DAYS = 30  # la stessa soglia di `STALE_AFTER_DAYS` in crates/core/src/auto_check.rs
SHA256_RULE = re.compile(r"[0-9a-f]{64}")
DATE_RULE = re.compile(r"\d{4}-\d{2}-\d{2}")
# Le stesse di `valid_tag` e `valid_file_name` in crates/core/src/release.rs.
NAME_RULE = re.compile(r"[A-Za-z0-9._+-]{1,200}")


def asset_name_ok(value):
    """Lo stesso `valid_file_name` del launcher: spazi dentro, mai ai bordi.

    Niente `..`, niente nomi da Windows (`CON`, `PRN`, `AUX`, `NUL`), al massimo
    200 lettere: un nome che il launcher non accetta non entra nel dato.
    """
    if not isinstance(value, str) or not 0 < len(value) <= 200:
        return False
    if value[0] in ".- " or value[-1] in ". ":
        return False
    if ".." in value:
        return False
    if not all(char.isascii() and (char.isalnum() or char in "._-+ ") for char in value):
        return False
    return value.split(".")[0].upper() not in ("CON", "PRN", "AUX", "NUL")
SYSTEMS = (("macos", "arm64"), ("macos", "x64"), ("linux", "x64"), ("linux", "arm64"), ("windows", "x64"), ("freebsd", "x64"))
# I formati che il launcher installa senza niente scritto per l'app: `proven_kinds` in crates/core/src/auto_check.rs.
PROVEN_KINDS = {"linux/x64": frozenset({"AppImage", "TarGzFolder", "Flatpak"}), "macos/arm64": frozenset({"Dmg", "MacZip", "MacTarGz", "MacPkg"}),
                "windows/x64": frozenset({"PortableZip", "SetupExe", "Msi"})}
# Il formato di un pacchetto Windows dal suffisso del file; un MSI riceve il tasto solo se la
# lettura statica delle sue proprietà (`msi_scope`, come windows_generic.rs) determina
# l’ambito: per utente, oppure ALLUSERS=1 con consenso amministratore.
WINDOWS_KINDS = {".exe": "SetupExe", ".zip": "PortableZip", ".msi": "Msi"}
# Le regole registrate nell'esito e i formati che possono portarle.
MAC_CMS_RULE = "copia_developer_id_verifica_mac"
MAC_CMS_KINDS = frozenset({"Dmg", "MacZip", "MacTarGz"})
RULES = frozenset({"apri_senza_firma_con_consenso", "licenza_dmg_con_consenso", "eseguibile_senza_app",
                   "archivio_nell_archivio", "installatore_pkg", "archivio_tar", MAC_CMS_RULE})
RULE_KINDS = {"macos/arm64": frozenset({"Dmg", "MacZip", "MacPkg", "MacTarGz", "MacTarXz"})}
FIRST_TIME_KINDS = frozenset()
# Le regole che il launcher ha (crates/core/src/standard.rs): con queste il tasto c'è, dietro il sì della persona.
CONSENT_RULES = frozenset({"apri_senza_firma_con_consenso", "licenza_dmg_con_consenso"})
SOURCES = frozenset({"digest", "winget", "homebrew", "flathub"})
ENTRY_KEYS = frozenset({"date", "tag", "asset", "kind", "sha256", "size", "source", "sample"})
# I canali terzi conservano l'URL e la versione verificata. L'ambito può essere
# per utente da Winget o per macchina da un MSI dell'autore.
EXTRA_KEYS = frozenset({"url", "scope", "file_version"})
ARCHIVE_KEYS = frozenset({"program", "flat", "deb_root"})
ARCHIVE_SUFFIXES = (".tar.gz", ".tgz", ".zip", ".deb")  # un archivio di un'app Linux: `TarGzFolder` (un .deb solo con `deb_root`)
# Gli archivi Linux che il tasto offre: app con una finestra, che parte dalla sua cartella da sola. Le altre 19 che
# passano lo standard chiedono root, un database, porte oltre il loopback o sono da terminale: restano senza tasto
# (docs/verification/standard-installabile/README.md). Un'app entra qui solo dopo che qualcuno ha letto cosa fa.
LINUX_ARCHIVE_WINDOWED = frozenset({"gui-for-singbox", "open-brush", "everywhere"})
PROGRAM_PART = re.compile(r"[A-Za-z0-9._+@ -]{1,150}")
MAC_KEYS = frozenset({"bundle_id", "bundle_name", "team", "minimum_macos", "inner", "program"})
USER_AGENT = "ShiftAnything-Catalog/1.0"
MAX_MANIFEST_BYTES = 1 << 20
DIGEST_MISMATCH = "il digest di GitHub e SHA256SUMS non coincidono"


class Refused(Exception):
    """Un dato non torna: non si scrive nulla."""


def read_json(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def in_sample(app_id):
    """Il campione stabile delle prove complete: circa 1 su 10, non scorre mai."""
    return int(hashlib.sha256(app_id.encode("utf-8")).hexdigest(), 16) % 10 == 0


def is_fresh(entry, today):
    try:
        checked = date.fromisoformat(entry["date"])
    except (KeyError, TypeError, ValueError):
        return False
    return 0 <= (today - checked).days <= STALE_DAYS


def rust(command, stdin=None):
    """L'esempio `auto_check` di crates/core: la scelta del pacchetto del launcher, non una sua copia."""
    result = subprocess.run(
        ["cargo", "run", "-q", "-p", "artcraft-launcher-core", "--example", "auto_check", "--", command],
        input=stdin, capture_output=True, text=True, cwd=ROOT, timeout=3600, check=False,
    )
    if result.returncode:
        raise RuntimeError(f"l'esempio auto_check ({command}) è fallito: {result.stderr.strip()[-400:]}")
    return json.loads(result.stdout)


def fetch_text(url):
    """Un file piccolo della release (il manifesto dei hash), al massimo 1 MiB."""
    with urlopen(Request(url, headers={"User-Agent": USER_AGENT}), timeout=30) as response:
        payload = response.read(MAX_MANIFEST_BYTES + 1)
    if len(payload) > MAX_MANIFEST_BYTES:
        raise ValueError("manifesto dei hash troppo grande")
    return payload.decode("utf-8", "replace")


def listed_hash(manifest, name):
    """L'hash che il manifesto dà a `name`, con le stesse righe che il launcher legge."""
    for line in manifest.splitlines():
        parts = line.split()
        if len(parts) >= 2 and SHA256_RULE.fullmatch(parts[0].lower()) and parts[-1].lstrip("*") == name:
            return parts[0].lower()
    return None


def repository(card):
    found = standard.GITHUB_REPO.fullmatch(card.get("repo", ""))
    return found[1] if found else None


def proven(verified, system, app_id):
    os_name, arch = system.split("/")
    return app_id in verified.get(os_name, {}).get(arch, [])


def to_ask(cards, verified):
    """Le schede su GitHub non provate su almeno un sistema."""
    return [card for card in cards
            if card.get("delivery") != "repo" and repository(card)
            and any(not proven(verified, system, card["id"]) for system in standard.SYSTEMS)]


def grouped_releases(cards, cache, github):
    cards = [(card["id"], repository(card).lower()) for card in cards if repository(card)]
    found, errors = cache.batch((repo for _, repo in cards), github.read)
    return ({app_id: found[repo] for app_id, repo in cards if repo in found},
            {app_id: errors[repo] for app_id, repo in cards if repo in errors})


def read_candidates(paths):
    """Restituisce le schede del JSONL dell'importatore #584 e le righe rifiutate, senza il loro testo."""
    cards, identities, errors = {}, {}, []
    for path in paths:
        with path.open("rb") as handle:
            for number, line in enumerate(handle, 1):
                if not line.strip():
                    continue
                try:
                    row = json.loads(line.decode("utf-8"))
                    if not all(isinstance(row[key], str) and row[key].strip() for key in ("fonte", "id_fonte", "nome")):
                        raise ValueError
                    if any(row.get(key) is not None and not isinstance(row[key], str)
                           for key in ("repo", "homepage", "licenza")):
                        raise ValueError
                    if row.get("stelle") is not None and type(row["stelle"]) is not int:
                        raise ValueError
                    packages, latest = row.get("pacchetti"), row.get("ultima_release")
                    if packages is not None and (not isinstance(packages, list) or not all(
                        isinstance(package, dict) and (package.get("canale") is None or isinstance(package["canale"], str))
                        for package in packages
                    )):
                        raise ValueError
                    if latest is not None and not isinstance(latest, dict):
                        raise ValueError
                    app_id = f"{row['fonte']}:{row['id_fonte']}"
                    card = {"id": app_id, "name": row["nome"], "repo": row.get("repo") or "",
                            "website": row.get("homepage"), "license": row.get("licenza"),
                            "stars": {"count": row.get("stelle")},
                            "packages": packages or [], "latest": latest or {}}
                    if repository(card) and (reason := controllo_github.adult_reason(row)):
                        card["excluded"] = reason
                except (KeyError, TypeError, ValueError):
                    errors.append({"file": path.name, "line": number, "why": "candidato JSONL non valido"})
                    continue
                repo = repository(card)
                homepage = (card["website"] or "").rstrip("/")
                keys = [key for key in (("repo", repo.lower()) if repo else None,
                                        ("homepage", homepage) if homepage else None,
                                        ("id", app_id)) if key]
                owners = list(dict.fromkeys(identities[key] for key in keys if key in identities))
                owner = owners[0] if owners else app_id
                current = cards.setdefault(owner, card)
                duplicates = [cards.pop(duplicate) for duplicate in owners[1:]]
                if current is not card:
                    duplicates.append(card)
                for other in duplicates:
                    current["packages"].extend(other["packages"])
                    for field in ("repo", "license"):
                        current[field] = current[field] or other[field]
                    if current["stars"]["count"] is None:
                        current["stars"] = other["stars"]
                    if other.get("excluded"):
                        current.setdefault("excluded", other["excluded"])
                    keys.extend(other.get("_keys", []))
                current.setdefault("_keys", []).extend(keys)
                identities.update(dict.fromkeys(keys, owner))
    return list(cards.values()), errors


def candidate_store_packages(card, release):
    """I cask e manifest passano dai controlli esistenti. I ref degli store
    richiedono l'evidenza del rispettivo canale e non sono URL di asset GitHub.
    """
    for package in card["packages"]:
        source = package.get("canale")
        system = third.SOURCES.get(source)
        if not system or package.get("sistema") not in (system, system.split("/")[0]):
            continue
        url = package.get("url")
        digest = third.clean_sha(package.get("sha256"))
        if not url or not digest:
            continue
        if not any(asset.get("browser_download_url") == url and standard.digest_of(asset) == digest
                   for asset in release.get("assets", [])):
            continue
        yield system, third.file_record(source, url, digest,
                                       version=package.get("versione") or card["latest"].get("tag"),
                                       arch=package.get("arch"), scope=package.get("scope"))


def audit_candidates(paths, cache, github, today):
    cards, invalid_lines = read_candidates(paths)
    found, errors = grouped_releases((card for card in cards if not card.get("excluded")), cache, github)
    checkpoint = cache.directory / "esiti-candidati"

    def check(card):
        app_id = card["id"]
        release = found.get(app_id)
        evidence = {}
        exclusion = card.get("excluded") or (release or {}).get("excluded")
        if exclusion:
            return app_id, {"systems": evidence, "reason": exclusion, "excluded": True}
        if release:
            if release.get("license") not in (None, "NOASSERTION"):
                card["license"] = card["license"] or release["license"]
            if card["stars"]["count"] is None:
                card["stars"]["count"] = release.get("stars")
        if card["license"] and release and not release.get("unavailable"):
            age = standard.age_days(release, today)
            fresh_release = age is not None and age <= standard.RELEASE_MAX_DAYS
            inputs = json.dumps([2, {key: value for key, value in card.items() if key != "_keys"}, release, fresh_release],
                                ensure_ascii=False, sort_keys=True).encode()
            path = checkpoint / (hashlib.sha256(inputs).hexdigest() + ".json")
            try:
                cached = read_json(path)
                age = (today - date.fromisoformat(cached["date"])).days
                if 0 <= age <= 1:
                    return app_id, cached["record"]
            except (FileNotFoundError, KeyError, TypeError, ValueError):
                pass
            third_party = {app_id: dict(candidate_store_packages(card, release))}
            rows = evaluate([card], {}, found, {}, today, third_party=third_party)
            evidence = {system: row[app_id] for system, row in rows.items() if app_id in row}
            record = {"systems": evidence, "reason": "" if standard.stable_release(release) else "release assente o non stabile"}
            if not any(row.get("retry") for row in evidence.values()):
                write({"date": today.isoformat(), "record": record}, path)
            return app_id, record
        return app_id, {"systems": evidence, "reason": errors.get(app_id) or
                        ("licenza non verificata" if not card["license"] else "release non verificata")}

    with ThreadPoolExecutor(max_workers=8) as pool:
        evaluated = dict(pool.map(check, cards))
    results = {system: {app_id: row["systems"][system] for app_id, row in evaluated.items()
                       if system in row["systems"]} for system in standard.SYSTEMS}
    excluded = {app_id: row["reason"] for app_id, row in evaluated.items() if row.get("excluded")}
    listed = repo_list([card for card in cards if card["id"] not in excluded and not any(
        p.get("canale") in {"homebrew", "winget", "flathub", "snap"} for p in card["packages"]
    )], {}, results)
    return {"date": today.isoformat(), "candidates": len(cards), "github_repos": len({repository(c).lower() for c in cards if repository(c)}),
            "requests": github.calls, "points": github.points, "errors": len(errors) + len(invalid_lines),
            "invalid_lines": invalid_lines, "excluded": excluded,
            "passes_by_system": {system: sum(row["passes"] for row in rows.values()) for system, rows in results.items()},
            "passes": sum(any(row["passes"] for row in item["systems"].values()) for item in evaluated.values()),
            "repo": len(listed), "repo_ids": listed, "results": evaluated}


def plain_version(text):
    """`X.Y` o `X.Y.Z` (con una `v` davanti) come tre numeri, o None: le forme che `version::parse` legge senza regole per app."""
    found = re.fullmatch(r"[vV]?(\d+)\.(\d+)(?:\.(\d+))?", str(text or "").strip())
    return tuple(int(part or 0) for part in found.groups()) if found else None


def launcher_picks(found, selector=None):
    """`{id: {sistema: file}}`: il pacchetto che la ricetta del launcher prende (`select_asset`). In
    `_bundles`, le identità Mac già di una ricetta compilata: `{bundle_id: id}`."""
    selector = selector or rust
    asks = {}
    for row in selector("candidates"):
        release = found.get(row["id"])
        if release and not release.get("missing") and standard.stable_release(release):
            asks[row["id"]] = {"targets": row["targets"], "release": release}
    chosen = selector("select", json.dumps(asks)) if asks else {}
    picks = {app_id: {target: pick["asset"] for target, pick in result["targets"].items()} for app_id, result in chosen.items()}
    return {**picks, "_bundles": selector("bundles")}


def sums_agree(release, name, digest, fetcher, *, require_listed=False):
    """Se la release pubblica anche un `SHA256SUMS`, deve dire lo stesso del digest."""
    manifest = next((a for a in release.get("assets") or [] if str(a.get("name", "")).upper() in ("SHA256SUMS.TXT", "SHA256SUMS")), None)
    if manifest is None:
        return True
    try:
        listed = listed_hash(fetcher(manifest["browser_download_url"]) or "", name)
    except (OSError, ValueError):
        return False
    return listed == digest or (listed is None and not require_listed)


def downloadable(url):
    """Il file risponde (richiesta HEAD, nessun byte del pacchetto)."""
    try:
        with urlopen(Request(url, method="HEAD", headers={"User-Agent": USER_AGENT}), timeout=30) as response:
            return response.status == 200
    except OSError:
        return False


def evaluate(cards, verified, found, picks, today, fetcher=None, head=None, third_party=None, resolve=None, *, require_listed=False):
    """Lo standard per ogni scheda non provata, per sistema: `{sistema: {id: esito}}`.

    `third_party` è `{id: {sistema: file_record}}` dai manifest winget o dai
    cask Homebrew: quando lo standard GitHub non passa, la fonte terza vale
    solo dentro il repository o il dominio esatto dell'autore e con lo
    SHA-256. `resolve` segue i redirect senza scaricare (per i test).
    """
    fetcher, head = fetcher or fetch_text, head or downloadable
    resolve = resolve or third.resolve_chain
    result = {system: {} for system in standard.SYSTEMS}
    for card in cards:
        if not repository(card):
            continue
        release = found.get(card["id"])
        for system in standard.SYSTEMS:
            if proven(verified, system, card["id"]):
                continue
            if card.get("delivery") == "repo":
                result[system][card["id"]] = {"passes": False, "why": "scheda del repository"}
                continue
            row = standard.evaluate(card, (card.get("stars") or {}).get("count"), release, system, today,
                                    preferred=picks.get(card["id"], {}).get(system))
            retry = False
            if row["passes"] and not sums_agree(release, row["asset"], row["sha256"], fetcher, require_listed=require_listed):
                row = {"passes": False, "why": DIGEST_MISMATCH}
                retry = True
            if not row["passes"] and not retry:
                candidate = (third_party or {}).get(card["id"], {}).get(system)
                if candidate is not None:
                    # I manifest e i cask non dicono la lunghezza: la misura il canale stesso,
                    # una sola volta, e solo per un indirizzo che ha passato i controlli.
                    if not third.url_inside_author(candidate["url"], card):
                        result[system][card["id"]] = {"passes": False, "why": "indirizzo fuori dall'autore"}
                        continue
                    _, total, error = resolve(candidate["url"], card)
                    if error is not None:
                        row = {"passes": False, "why": error}
                        retry = True
                    else:
                        if not total:
                            retry = True
                        if not candidate.get("size") and total:
                            candidate = dict(candidate, size=total)
                        row = third.evaluate(card, (card.get("stars") or {}).get("count"), release, system, today,
                                             candidate)
                        if row["passes"] and total is not None and total != row["bytes"]:
                            row = {"passes": False, "why": "il canale terzo annuncia un'altra lunghezza"}
            if row["passes"]:
                if row.get("source") not in ("winget", "homebrew") and not head(row["url"]):
                    row = {"passes": False, "why": "il file non si scarica"}
                    retry = True
            if retry:
                row["retry"] = True
            result[system][card["id"]] = row
    return result


# Le proprietà lette da un MSI, senza eseguirlo: il launcher offre il tasto solo alle
# installazioni per utente (niente ALLUSERS=1, niente azioni da amministratore), lette come in
# crates/core/src/windows_generic.rs. Numeri sempre a 2 byte, testi a 2 o 3 con pool largo.
MSI_MAX_BYTES = 512 * 1024 * 1024
MSI_MAX_STREAM = 64 * 1024 * 1024
# Le tabelle FAT in byte, non in settori: un MSI da 512 byte a settore ne usa molti di più a
# parità di contenuto (navidrome ne ha 2036), e il limite di prima li scartava tutti.
MSI_MAX_TABLE = 4 * 1024 * 1024
MSI_NOADMIN = 0x800
MSI_PROPERTY_SET = 51
FAT_END = 0xFFFFFFFA
FAT_FREE = 0xFFFFFFFF

# Pacchetti che nelle proprietà promettono per utente ma, girando da utente standard, scrivono
# per macchina: gli stessi byte della prova dal vivo (l'identità è tag e hash), niente tasto
# finché una nuova prova sugli stessi byte non dice altro. La prova resta nel referto citato.
MSI_ALLUSERS_MACHINE = "ALLUSERS=1: installazione per macchina"

MSI_LIVE_MACHINE_WRITES = {
    ("vikunja", "799544a17624f130eb8892405ad4dbd7c49fe60a01826367a867e3798c968ca6"):
        "l'installazione scrive per macchina (prova7, docs/verification/formati-mancanti/log/prova7-source-msi-2byte.log)",
}


def _ole_follow(table, total, start):
    """I settori di una catena FAT o MiniFAT: finisce ai valori speciali, un giro è illeggibile."""
    out, seen, at = [], set(), start
    while at < FAT_END:
        if at in seen or at >= total or len(out) >= total:
            raise ValueError("catena OLE illeggibile")
        if at >= len(table):
            raise ValueError("tabella FAT incompleta")
        seen.add(at)
        out.append(at)
        at = table[at]
    return out


def _ole_fat(header, sectors, total, fat_count, difat_start):
    """La tabella FAT: i primi 109 settori stanno nell'intestazione, gli altri nella catena DIFAT."""
    numbers = [number for number in struct.unpack("<109I", header[76:512]) if number != FAT_FREE]
    seen, at = set(), difat_start
    while at < FAT_END:
        if at in seen or at >= total or len(numbers) > fat_count + 109:
            raise ValueError("catena DIFAT illeggibile")
        seen.add(at)
        words = struct.unpack(f"<{len(sectors[at]) // 4}I", sectors[at])
        numbers.extend(number for number in words[:-1] if number != FAT_FREE)
        at = words[-1]
    valid = [number for number in numbers if number < total][:fat_count]
    if len(valid) < fat_count:
        raise ValueError("tabella FAT incompleta")
    table = []
    for number in valid:
        table.extend(struct.unpack(f"<{len(sectors[number]) // 4}I", sectors[number]))
    return table


def _msi_name(raw):
    """Il nome di uno stream come lo scrive il database: 6 bit per carattere, U+4840 segna le tabelle."""
    alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._"
    out = []
    for char in raw:
        code = ord(char)
        if 0x3800 <= code < 0x4800:
            value = code - 0x3800
            out.append(alphabet[value & 63])
            out.append(alphabet[value >> 6])
        elif 0x4800 <= code < 0x4840:
            out.append(alphabet[code - 0x4800])
        elif code == 0x4840:
            pass
        else:
            out.append(char)
    return "".join(out)


def _ole_streams(data):
    """I flussi nominati di un contenitore OLE, dal settore alla catena alla directory."""
    if len(data) < 512 or data[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        raise ValueError("non è un contenitore OLE")
    sector_shift, mini_shift = struct.unpack_from("<HH", data, 30)
    sector = 1 << sector_shift
    # Come il lettore Rust: il settore `id` sta a `(id + 1) * sector`, l'intestazione occupa i
    # primi 512 byte e l'ultimo settore può essere corto.
    if sector_shift < 9 or sector_shift > 12 or mini_shift != 6 or len(data) <= 512:
        raise ValueError("settori OLE illeggibili")
    total = (len(data) + sector - 1) // sector - 1
    if total <= 0:
        raise ValueError("settori OLE illeggibili")
    sectors = [data[(index + 1) * sector:(index + 2) * sector].ljust(sector, b"\0") for index in range(total)]
    fat_count, dir_start = struct.unpack_from("<II", data, 44)
    (cutoff,) = struct.unpack_from("<I", data, 56)
    minifat_start, minifat_count = struct.unpack_from("<II", data, 60)
    if fat_count * sector > MSI_MAX_TABLE or minifat_count * sector > MSI_MAX_TABLE:
        raise ValueError("tabelle OLE troppo grandi")
    table = _ole_fat(data[:512], sectors, total, fat_count, struct.unpack_from("<I", data, 68)[0])
    directory = b"".join(sectors[number] for number in _ole_follow(table, total, dir_start))
    entries = {}
    for at in range(0, len(directory) - 127, 128):
        chunk = directory[at:at + 128]
        name_len = struct.unpack_from("<H", chunk, 64)[0]
        kind = chunk[66]
        start, low, high = struct.unpack_from("<III", chunk, 116)
        units = chunk[:name_len - 2].decode("utf-16-le") if 2 <= name_len <= 64 else ""
        name = _msi_name(units)
        entries.setdefault(name, (kind, start, low | (high << 32)))
    if "Root Entry" not in entries:
        raise ValueError("directory OLE illeggibile")
    mini = _ole_read(sectors, table, total, b"", [], entries["Root Entry"], cutoff, True)
    minifat = []
    for at in _ole_follow(table, total, minifat_start):
        minifat.extend(struct.unpack(f"<{sector // 4}I", sectors[at]))
    # Solo i flussi delle tabelle lette: gli altri (CAB, icone) non servono e possono essere enormi.
    wanted = ("_StringPool", "_StringData", "Property", "CustomAction", "InstallExecuteSequence")
    streams = {}
    for name in wanted:
        entry = entries.get(name)
        if entry is not None and entry[0] == 2:
            streams[name] = _ole_read(sectors, table, total, mini, minifat, entry, cutoff)
    return streams


def _ole_read(sectors, table, total, mini, minifat, entry, cutoff, root=False):
    """Il contenuto di uno stream: dal ministream sotto soglia, dalla FAT sopra."""
    kind, start, size = entry
    if kind not in ((2, 5) if root else (2,)) or size > MSI_MAX_STREAM:
        raise ValueError("flusso OLE illeggibile")
    if size < cutoff and mini:
        chain = _ole_follow(minifat, len(mini) // 64, start)
        raw = b"".join(mini[number * 64:(number + 1) * 64] for number in chain)
    else:
        raw = b"".join(sectors[number] for number in _ole_follow(table, total, start))
    if len(raw) < size:
        raise ValueError("flusso OLE troncato")
    return raw[:size]


def _msi_strings(streams):
    """Il pool dei testi: intestazione con il bit di pool largo, poi (lunghezza, conteggio)."""
    pool, sdata = streams["_StringPool"], streams["_StringData"]
    (header,) = struct.unpack_from("<I", pool, 0)
    width = 3 if header & 0x80000000 else 2
    strings, offset, at = [b""], 0, 4
    while at + 4 <= len(pool):
        (length,) = struct.unpack_from("<H", pool, at)
        if offset + length > len(sdata):
            raise ValueError("testi MSI troncati")
        strings.append(sdata[offset:offset + length])
        offset += length
        at += 4
    return pool, strings, width


def _msi_rows(streams, strings, width, name, columns):
    """Le righe di una tabella, colonna per colonna: testo dal pool, numeri sempre a 2 byte."""
    raw = streams.get(name)
    if raw is None:
        return []
    widths = [width if text else 2 for text in columns]
    stride = sum(widths)
    count = len(raw) // stride if stride else 0
    if count > 1_000_000:
        raise ValueError("troppe righe MSI")
    starts, at = [], 0
    for size in widths:
        starts.append(at)
        at += count * size
    rows = []
    for row in range(count):
        cells = []
        for column, (text, size) in enumerate(zip(columns, widths)):
            ref = int.from_bytes(raw[starts[column] + row * size:starts[column] + row * size + size], "little")
            if not text:
                cells.append(ref)
            elif ref == 0:
                cells.append(None)
            elif ref < len(strings):
                cells.append(strings[ref])
            else:
                raise ValueError("riferimento MSI fuori tabella")
        rows.append(tuple(cells))
    return rows


def msi_scope(data):
    """`(per_utente, motivo)`: la portata detta dalle proprietà di un MSI. Mai per utente nel dubbio."""
    try:
        streams = _ole_streams(data)
        _, strings, width = _msi_strings(streams)
        properties = _msi_rows(streams, strings, width, "Property", (True, True))
    except (OSError, ValueError, KeyError, struct.error, IndexError, UnicodeDecodeError):
        return False, "proprietà MSI illeggibili"
    for key, value in properties:
        if key == b"ALLUSERS" and (value or b"") == b"1":
            return False, MSI_ALLUSERS_MACHINE
    try:
        customs = _msi_rows(streams, strings, width, "CustomAction", (True, False, True, True))
        sequence = _msi_rows(streams, strings, width, "InstallExecuteSequence", (True, True, False))
    except (OSError, ValueError, KeyError, struct.error, IndexError, UnicodeDecodeError):
        return False, "proprietà MSI illeggibili"
    scheduled = {action for action, _, _ in sequence if action is not None}
    for action, kind, source, target in customs:
        if action is None or action not in scheduled:
            continue
        if kind & MSI_NOADMIN:
            return False, f"azione da amministratore: {action.decode('utf-8', 'replace')}"
        if kind & 63 == MSI_PROPERTY_SET and source == b"ALLUSERS" and (target or b"").strip() == b"1":
            return False, MSI_ALLUSERS_MACHINE
    return True, ""


def fetch_msi_reading(app_id, repo, row):
    """La lettura delle proprietà di un MSI: `(per_utente, motivo)`, scaricando e verificando il file."""
    _ = app_id
    if not repo:
        raise ValueError("repository sconosciuto")
    url = f"https://github.com/{repo}/releases/download/{quote(row['tag'], safe='')}/{quote(row['asset'], safe='')}"
    digest, size = hashlib.sha256(), 0
    with tempfile.TemporaryDirectory() as work:
        if shutil.disk_usage(work).free < MSI_MAX_BYTES:
            raise OSError("spazio insufficiente per leggere il pacchetto MSI")
        target = Path(work) / "package.msi"
        download_for_reading(url, target, row["sha256"], row["bytes"], max_bytes=MSI_MAX_BYTES)
        return msi_scope(target.read_bytes())


def entry_of(app_id, system, row, mac, today, linux=None, windows=None, flathub_ids=None):
    """La voce del dato per un esito che passa lo standard, o `(None, motivo)` se il launcher non la prende."""
    base = {"date": today.isoformat(), "tag": row["tag"], "asset": row["asset"], "sha256": row["sha256"], "size": row["bytes"],
            "source": row.get("source", "digest")}
    if row.get("source") in ("winget", "homebrew") and row.get("url"):
        base["url"] = row["url"]
        if row.get("scope"):
            base["scope"] = row["scope"]
        if row.get("file_version"):
            base["file_version"] = row["file_version"]
    for field in ("tag", "asset"):
        value = base[field]
        if field == "asset":
            if not asset_name_ok(value):
                return None, f"nome di {field} che il launcher non accetta"
        elif not NAME_RULE.fullmatch(value) or value.startswith(".") or value.endswith("."):
            return None, f"nome di {field} che il launcher non accetta"
    kind = standard.KINDS.get(row["suffix"])
    if system == "linux/x64":
        if base["source"] == "flathub":
            allowed = standard.flathub_verified_ids() if flathub_ids is None else flathub_ids
            if kind != "Flatpak" or row["asset"] not in allowed:
                return None, "id Flathub non verificato: nessun tasto"
            return {**base, "kind": "Flatpak", "sample": in_sample(app_id)}, ""
        if row["asset"].endswith(ARCHIVE_SUFFIXES):
            if app_id not in LINUX_ARCHIVE_WINDOWED:
                return None, "archivio Linux di un'app senza finestra, o che chiede root, un database o una porta aperta: nessun tasto"
            reading = (linux or {}).get(app_id)
            if not reading or reading.get("sha256") != row["sha256"]:
                return None, "archivio Linux non ancora letto"
            if "archive" not in reading:
                return None, f"archivio letto, programma da avviare non chiaro: {reading.get('why', '')}"
            return {**base, "kind": "TarGzFolder", "sample": in_sample(app_id), "archive": reading["archive"]}, ""
        if row["suffix"] != ".appimage" or not row["asset"].endswith(".AppImage"):
            return None, f"il launcher installa senza ricetta solo AppImage e archivi .tar.gz o .zip, non {row['suffix']}"
        return {**base, "kind": kind, "sample": in_sample(app_id)}, ""
    if system == "windows/x64":
        windows_kind = WINDOWS_KINDS.get(row["suffix"])
        if windows_kind is None or not row["asset"].lower().endswith(row["suffix"]):
            return None, f"il launcher non installa un pacchetto {row['suffix']} su Windows"
        if windows_kind == "Msi":
            reading = (windows or {}).get(app_id)
            if not reading or reading.get("sha256") != row["sha256"]:
                return None, "pacchetto Windows non ancora letto"
            if not reading.get("per_user", False):
                if reading.get("why") != MSI_ALLUSERS_MACHINE or base["source"] != "digest":
                    return None, reading.get("why") or "ambito MSI sconosciuto"
                base["scope"] = "machine"
            return {**base, "kind": windows_kind, "sample": in_sample(app_id)}, ""
        return {**base, "kind": windows_kind, "sample": in_sample(app_id)}, ""
    if system != "macos/arm64":
        return None, "sistema senza installazione senza ricetta"
    if app_id == "clipy":
        # #352: la lettura statica non vede il dialogo all'apertura. Solo una nuova prova dal vivo può riaprire l'offerta.
        return None, "Clipy 1.4.1 chiede Accessibilità al primo avvio (prova Mac #352)"
    if kind not in RULE_KINDS[system]:
        return None, f"il launcher non installa un pacchetto {row['suffix']} su Mac"
    reading = mac.get(app_id)
    if not reading or reading.get("sha256") != row["sha256"]:
        return None, "pacchetto Mac non ancora letto"
    rule = reading["rule"]
    if str(reading.get("reader", "")).startswith("linux-cms-"):
        if not linux_mac_copy(reading, row):
            return None, "lettura Linux senza ricetta di copia Mac e Team ID per gli stessi byte"
        rule = MAC_CMS_RULE
    if rule == "fuori":
        return None, reading["why"]
    app = reading.get("app") or {}
    entry = {**base, "kind": kind, "sample": in_sample(app_id)}
    if rule == "nessuna" and kind not in PROVEN_KINDS[system]:
        rule = "archivio_tar"
    if rule == MAC_CMS_RULE and (kind not in MAC_CMS_KINDS or not row["asset"].endswith((".dmg", ".zip", ".tar.gz", ".tgz"))):
        return None, "formato di copia non supportato dal launcher"
    # The launcher reads the file name's suffix as it is written: `.dmg`, `.zip`, `.tar.gz`, `.tgz` and `.pkg` only.
    if rule == "nessuna" and not row["asset"].endswith((".dmg", ".zip", ".tar.gz", ".tgz", ".pkg")):
        return None, "estensione del file che il launcher non riconosce"
    # The launcher installs only a bundle whose version is the release's own, with or without a consent.
    if app and (plain_version(row["tag"]) is None or plain_version(row["tag"]) != plain_version(app.get("version"))):
        if rule in ("nessuna", MAC_CMS_RULE) or (rule in CONSENT_RULES and plain_version(row["tag"]) is not None):
            return None, f"la versione dentro l'app ({app.get('version')}) non è quella della release ({row['tag']})"
    # Found installing LibreCAD v2.2.1.6: a tag the launcher cannot read is never installed. Furnace has its own reader.
    if rule in CONSENT_RULES and plain_version(row["tag"]) is None and app_id != "furnace":
        return None, f"il launcher non legge il numero di versione della release ({row['tag']})"
    identity = mac_identity(reading, app_id)
    if identity:
        entry["mac"] = identity
    if rule == MAC_CMS_RULE:
        try:
            check_identity(identity, app_id, complete=True)
        except Refused as error:
            return None, str(error)
        return {**entry, "rule": rule}, ""
    if rule == "nessuna":
        return entry, ""
    return {**entry, "rule": rule}, reading["why"]


MAC_CMS_READER = "linux-cms-v2"


def linux_mac_copy(reading, row):
    """Match the exact measured asset and require a Team ID for the user-copy recipe."""
    app = reading.get("app") or {}
    return (reading.get("reader") == MAC_CMS_READER
            and reading.get("hash_verified") is True
            and all(reading.get(field) == row.get(field) and row.get(field) is not None
                    for field in ("sha256", "bytes", "url", "asset"))
            and reading.get("structural_pass") is True and reading.get("checks", {}).get("scope") == "user"
            and reading.get("apps") == 1 and not reading.get("license") and not reading.get("inner")
            and app.get("depth") == 1 and "arm64" in app.get("archs", [])
            and isinstance(app.get("team"), str) and re.fullmatch(r"[A-Z0-9]{10}", app["team"]) is not None)


def mac_identity(reading, app_id):
    """Ciò che la lettura ha trovato nel pacchetto, nelle sole forme che il launcher accetta. Il team
    viene dalla verifica Air o dal firmatario CMS di una ricetta di copia Linux."""
    app = reading.get("app") or {}
    found = {"bundle_id": app.get("bundle_id"), "bundle_name": app.get("bundle_name"),
             "team": app.get("team") if (app.get("signature", "developer_id_notarizzata") == "developer_id_notarizzata"
                                         or reading.get("reader") == MAC_CMS_READER) else None,
             "minimum_macos": str(app["minimum_macos"]) if app.get("minimum_macos") else None, "inner": reading.get("inner")}
    programs = reading.get("programs") or []
    own = [p for p in programs if standard.squash(app_id) in standard.squash(p.rsplit("/", 1)[-1])]
    if not app and (len(programs) == 1 or len(own) == 1):
        found["program"] = (own or programs)[0]
    kept = {}
    for key, value in found.items():
        if value:
            try:
                check_identity({key: value}, app_id, complete=False)
                kept[key] = value
            except Refused:
                pass
    return kept


def evaluate_flathub(cards, verified, found, today, commits=None):
    """Lo standard con la firma Flathub al posto dello hash, solo per gli id verificati.

    `{id: esito}` per linux/x64: passa solo una scheda non provata il cui id Flathub
    e verificato (tools/flathub_verificati.json), con stelle, release stabile e fresca
    come le altre. `commits` e `{flatpak_id: commit}` (nei test); senza, il commit
    viene letto dal ref ufficiale. Senza commit non passa niente.
    """
    rows = {}
    allowed = standard.flathub_verificati()
    fetch = commits.__getitem__ if isinstance(commits, dict) else None
    for card in cards:
        if card.get("delivery") == "repo" or not repository(card) or proven(verified, "linux/x64", card["id"]):
            continue
        flatpak_id = standard.flathub_id_of(card)
        if not flatpak_id or flatpak_id not in allowed:
            continue
        if fetch is not None:
            try:
                commit = fetch(flatpak_id)
            except KeyError:
                commit = None
        else:
            commit = standard.flathub_commit(flatpak_id)
            if not commit or not re.fullmatch(r"[0-9a-f]{64}", commit):
                commit = None
        release = found.get(card["id"])
        rows[card["id"]] = standard.evaluate_flathub(card, (card.get("stars") or {}).get("count"), release,
                                                     "linux/x64", today, allowed, commit)
    return rows


def build(cards, verified, found, picks=None, mac=None, previous=None, today=None, fetcher=None, head=None, linux=None,
          third_party=None, resolve=None, flathub=None, *, require_listed=False):
    """Il dato `{os: {arch: {id: voce}}}` e gli esiti dello standard con, per chi passa, perché il tasto non c'è."""
    today = today or datetime.now(timezone.utc).date()
    results = evaluate(cards, verified, found, picks or {}, today, fetcher, head, third_party, resolve,
                       require_listed=require_listed)
    for app_id, row in evaluate_flathub(cards, verified, found, today, flathub).items():
        if not results["linux/x64"].get(app_id, {}).get("passes"):
            results["linux/x64"][app_id] = row
    auto = entries_from_results(cards, verified, results, picks, mac, previous, today, linux)
    return auto, results


def entries_from_results(cards, verified, results, picks, mac, previous, today, linux=None):
    """Converte gli esiti già valutati in voci del launcher, dopo le letture statiche."""
    # Le identità delle ricette compilate sono già di qualcuno: il launcher non le dà a un'altra scheda.
    auto, taken = {}, dict((picks or {}).get("_bundles", {}))
    for system, rows in results.items():
        os_name, arch = system.split("/")
        for app_id, row in rows.items():
            if not row["passes"]:
                continue
            entry, note = entry_of(app_id, system, row, mac or {}, today, linux)
            row["offered"] = bool(entry) and offers(entry)
            if note:
                row["note"] = note
            if entry and "rule" not in entry and "mac" in entry:
                # Two cards of the same program: the identity goes to one only, or detection would mix them up.
                owner = taken.setdefault(entry["mac"]["bundle_id"], app_id)
                if owner != app_id:
                    row.update(offered=False, note=f"stessa app di {owner}")
                    continue
            if entry:
                auto.setdefault(os_name, {}).setdefault(arch, {})[app_id] = entry
    # What passed once and no longer does stays, expired: it offers nothing but keeps the installed copy managed.
    expired = (today - timedelta(days=STALE_DAYS + 1)).isoformat()
    ids = {card["id"] for card in cards}
    for os_name, archs in (previous or {}).items():
        for arch, entries in archs.items():
            for app_id, entry in entries.items():
                if app_id in ids and "rule" not in entry and not proven(verified, f"{os_name}/{arch}", app_id) \
                        and app_id not in auto.get(os_name, {}).get(arch, {}):
                    auto.setdefault(os_name, {}).setdefault(arch, {})[app_id] = {**entry, "date": min(entry["date"], expired)}
    return auto


def merge_linux(auto, esiti, readings, today):
    """Aggiunge al dato, senza rete, gli archivi Linux che lo standard ha già fatto passare (`esiti.json`) e che
    `lettura_archivio_linux.py` ha letto: stesso risultato di `build --linux`, ma senza rileggere le release.
    Aggiorna anche le righe degli esiti (`offered`, `note`)."""
    rows = esiti["systems"]["linux/x64"]
    for app_id, row in sorted(rows.items()):
        if not row.get("passes") or not row["asset"].endswith(ARCHIVE_SUFFIXES):
            continue
        entry, note = entry_of(app_id, "linux/x64", {**row, "bytes": row["bytes"], "suffix": "." + row["asset"].rsplit(".", 1)[-1].lower()},
                               {}, today, readings)
        row["offered"] = bool(entry)
        row["note"] = note or ""
        if not note:
            row.pop("note")
        if entry:
            auto.setdefault("linux", {}).setdefault("x64", {})[app_id] = entry
    return auto, esiti


def repo_list(cards, verified, results):
    """Progetti GitHub con evidenza di assenza di pacchetti su tutti i sistemi controllati."""
    listed = {}
    empty = {"nessun pacchetto per questo sistema e chip", "nessuna release", "solo pacchetti di un altro componente"}
    for card in cards:
        app_id = card["id"]
        if any(proven(verified, f"{system}/{arch}", app_id) for system, arch in SYSTEMS):
            continue
        rows = [results[system].get(app_id) for system in standard.SYSTEMS]
        if card.get("delivery") == "repo":
            listed[app_id] = "scheda del repository"
            continue
        if any(row and row["passes"] for row in rows):
            continue
        stars = (card.get("stars") or {}).get("count")
        if type(stars) is not int or stars < standard.MIN_STARS:
            continue
        if all(row and row["why"] in empty for row in rows):
            listed[app_id] = "nessun pacchetto per Mac, Linux o Windows nell'ultima release"
    return dict(sorted(listed.items()))


def write_report(directory, results, listed, mac, today):
    directory.mkdir(parents=True, exist_ok=True)
    summary = {}
    for system, rows in results.items():
        why = {}
        for row in rows.values():
            key = ("passa, con tasto" if row.get("offered") else "passa, senza tasto") if row["passes"] else row["why"]
            why[key] = why.get(key, 0) + 1
        summary[system] = {"non_provate": len(rows), **dict(sorted(why.items()))}
    keep = ("passes", "why", "offered", "note", "tag", "asset", "sha256", "bytes", "release_date", "others",
            "source", "url", "scope", "file_version")
    document = {"date": today.isoformat(), "min_stars": standard.MIN_STARS, "release_max_days": standard.RELEASE_MAX_DAYS,
                "summary": summary,
                "systems": {system: {app_id: {k: row[k] for k in keep if k in row} for app_id, row in sorted(rows.items())}
                            for system, rows in results.items()}}
    write(document, directory / "esiti.json")
    write(mac, directory / "lettura-mac.json")
    write(listed, directory / "senza-app.json")
    return summary


def validate(auto, card_ids, verified):
    """La stessa forma che l'app applica al dato ricevuto, ricalcolata qui."""
    if not isinstance(auto, dict) or len(auto) > 8:
        raise Refused("il dato del controllo automatico non è un oggetto con al massimo 8 sistemi")
    for system, archs in auto.items():
        if not isinstance(archs, dict) or len(archs) > 8:
            raise Refused(f"{system}: al massimo 8 architetture")
        for arch, entries in archs.items():
            kinds = PROVEN_KINDS.get(f"{system}/{arch}")
            if kinds is None:
                raise Refused(f"{system}/{arch}: sistema senza formati provati, il controllo è spento")
            if not isinstance(entries, dict) or len(entries) > 2000:
                raise Refused(f"{system}/{arch}: oltre 2000 esiti")
            for app_id, entry in entries.items():
                where = f"{system}/{arch}: {app_id}"
                if app_id not in card_ids:
                    raise Refused(f"{where}: id senza scheda")
                if app_id in verified.get(system, {}).get(arch, []):
                    raise Refused(f"{where}: già provata, il controllo non serve")
                if not isinstance(entry, dict) or not ENTRY_KEYS <= set(entry) <= ENTRY_KEYS | {"mac", "rule", "archive"} | EXTRA_KEYS:
                    raise Refused(f"{where}: chiavi dell'esito diverse da {', '.join(sorted(ENTRY_KEYS))} (più mac, rule, archive o url)")
                check_archive(entry, system, where)
                rule, identity = entry.get("rule"), entry.get("mac")
                if rule is not None and rule not in RULES:
                    raise Refused(f"{where}: regola sconosciuta")
                allowed = RULE_KINDS.get(f"{system}/{arch}", frozenset()) if rule else kinds
                if entry["kind"] not in allowed:
                    raise Refused(f"{where}: formato {entry['kind']} non provato su questo sistema")
                if rule == MAC_CMS_RULE:
                    if f"{system}/{arch}" != "macos/arm64" or entry["kind"] not in MAC_CMS_KINDS:
                        raise Refused(f"{where}: la copia Developer ID richiede un archivio Mac Apple Silicon")
                    if isinstance(identity, dict) and identity.keys() & {"inner", "program"}:
                        raise Refused(f"{where}: la copia Developer ID richiede un bundle alla radice")
                if system == "macos" and (rule in (None, MAC_CMS_RULE) or identity is not None):
                    check_identity(identity, where, complete=rule in (None, MAC_CMS_RULE))
                elif identity is not None:
                    raise Refused(f"{where}: l'identità Mac sta solo in un esito Mac")
                if not isinstance(entry["sha256"], str) or not SHA256_RULE.fullmatch(entry["sha256"]):
                    raise Refused(f"{where}: hash non valido")
                if type(entry["size"]) is not int or entry["size"] <= 0:
                    raise Refused(f"{where}: lunghezza del file non valida")
                if not isinstance(entry["date"], str) or not DATE_RULE.fullmatch(entry["date"]):
                    raise Refused(f"{where}: data non valida")
                for field in ("tag", "asset"):
                    value = entry[field]
                    if field == "asset":
                        if not asset_name_ok(value):
                            raise Refused(f"{where}: {field} non valido")
                    elif not isinstance(value, str) or not NAME_RULE.fullmatch(value) or value.startswith(".") or value.endswith("."):
                        raise Refused(f"{where}: {field} non valido")
                if entry["source"] not in SOURCES:
                    raise Refused(f"{where}: fonte dell'hash non valida")
                url = entry.get("url")
                if entry["source"] in ("winget", "homebrew"):
                    if not isinstance(url, str) or not url.startswith("https://") or "\\" in url or " " in url:
                        raise Refused(f"{where}: indirizzo del canale terzo non valido")
                elif url is not None:
                    raise Refused(f"{where}: l'indirizzo sta solo in un esito da canale terzo")
                if entry["source"] in ("winget", "homebrew"):
                    scope = entry.get("scope")
                    if scope is not None and scope not in ("machine", "user"):
                        raise Refused(f"{where}: ambito del canale terzo non valido")
                    if entry["source"] == "winget" and (why := third.winget_scope_refusal(app_id, scope)):
                        raise Refused(f"{where}: {why}")
                    file_version = entry.get("file_version")
                    if file_version is not None and (not isinstance(file_version, str) or not 0 < len(file_version) <= 100
                            or not any(c.isdigit() for c in file_version)
                            or any(c.isspace() or c in "/\\" or ord(c) < 32 for c in file_version)):
                        raise Refused(f"{where}: versione del file del canale terzo non valida")
                    if file_version is not None and not third.matches_release_version(file_version, entry["tag"]):
                        raise Refused(f"{where}: il file del canale terzo non è della versione della release")
                elif entry.get("file_version") is not None or (
                    entry.get("scope") is not None
                    and (entry["source"], entry["kind"], entry["scope"]) != ("digest", "Msi", "machine")
                ):
                    raise Refused(f"{where}: ambito o versione del file incompatibili con la fonte")
                if (entry["kind"] == "Flatpak") != (entry["source"] == "flathub"):
                    raise Refused(f"{where}: Flatpak va solo con fonte flathub e viceversa")
                if entry["sample"] != (in_sample(app_id) or entry["kind"] in FIRST_TIME_KINDS):
                    raise Refused(f"{where}: il campione non è quello della regola scritta")
    return True


def check_archive(entry, system, where):
    """La stessa forma di `ArchiveShape::well_formed` in crates/core/src/auto_check.rs: un archivio Linux porta
    il programma da avviare, e solo lui."""
    shape = entry.get("archive")
    if entry["kind"] == "TarGzFolder":
        if system != "linux" or not entry["asset"].endswith(ARCHIVE_SUFFIXES):
            raise Refused(f"{where}: TarGzFolder è solo un .tar.gz, .zip o .deb Linux")
        if not isinstance(shape, dict) or set(shape) - ARCHIVE_KEYS or "program" not in shape or type(shape.get("flat", False)) is not bool:
            raise Refused(f"{where}: forma dell'archivio mancante o con chiavi diverse")
        program = shape["program"]
        parts = program.split("/") if isinstance(program, str) else []
        if not parts or len(program) > 300 or program.startswith("/") \
                or not all(PROGRAM_PART.fullmatch(p) and not p.startswith(".") for p in parts):
            raise Refused(f"{where}: programma dell'archivio non valido")
        root = shape.get("deb_root")
        if (root is not None) != entry["asset"].endswith(".deb") or (root is not None and (
                not isinstance(root, str) or len(root) > 300 or root.startswith("/") or not shape.get("flat")
                or not all(PROGRAM_PART.fullmatch(p) and not p.startswith(".") for p in root.split("/")))):
            raise Refused(f"{where}: `deb_root` c'è solo per un .deb, piatto, con un percorso semplice")
    elif shape is not None:
        raise Refused(f"{where}: la forma dell'archivio sta solo in un esito TarGzFolder")


def check_identity(identity, where, complete):
    """Le stesse forme di `MacIdentity::well_formed` e `complete` in crates/core/src/auto_check.rs."""
    def part(name):
        return (0 < len(name.encode()) <= 150 and not name.startswith(".")
                and not any(c in "/\\:" or ord(c) < 32 for c in name))

    shapes = {"bundle_id": lambda v: re.fullmatch(r"[A-Za-z0-9._-]{1,200}", v), "bundle_name": part,
              "team": lambda v: re.fullmatch(r"[A-Z0-9]{10}", v), "minimum_macos": lambda v: len(v) <= 20,
              "inner": lambda v: len(v) <= 300 and all(part(p) for p in v.split("/")),
              "program": lambda v: len(v) <= 300 and all(part(p) for p in v.split("/"))}
    if not isinstance(identity, dict) or not set(identity) <= MAC_KEYS:
        raise Refused(f"{where}: identità Mac mancante o con chiavi diverse")
    if complete and not {"bundle_id", "bundle_name", "team"} <= set(identity):
        raise Refused(f"{where}: identità Mac incompleta per un esito senza regole")
    if not all(isinstance(value, str) and shapes[key](value) for key, value in identity.items()):
        raise Refused(f"{where}: identità Mac non valida")


def offers(entry):
    """Se l'esito accende il tasto: nessuna regola, o una che il launcher ha (come `standard::installable`)."""
    if "rule" not in entry:
        return True
    identity = entry.get("mac") or {}
    if entry["rule"] == MAC_CMS_RULE:
        return (entry["kind"] in MAC_CMS_KINDS and not identity.keys() & {"inner", "program"}
                and all(identity.get(field) for field in ("bundle_id", "bundle_name", "team")))
    return (entry["rule"] in CONSENT_RULES and entry["kind"] in ("Dmg", "MacZip", "MacTarGz") and "program" not in identity
            and identity.get("bundle_id") not in (None, "com.github.Electron") and bool(identity.get("bundle_name")))


MAC_CONSENT = ROOT / "crates" / "core" / "src" / "mac_consent.rs"


def consent_ids(path=MAC_CONSENT):
    """Gli id con una ricetta di consenso scritta nel launcher (`mac_consent::RECIPES`): il tasto Installa c'è anche se
    l'app non è tra le verificate né nei controlli automatici (es. czkawka, che sta in una cartella di un programma)."""
    return set(re.findall(r'\.\.(?:dmg|zip)\(\s*"([^"]+)"', Path(path).read_text(encoding="utf-8")))


def offered_sets(verified, auto=None, today=None, consent=()):
    """Le app offerte per sistema: prima (solo le provate) e dopo (più il controllo automatico fresco e, su Apple Silicon,
    le ricette di consenso del launcher). Lo stesso numero dell'app (`Active::offered_ids`, #474)."""
    rows = {}
    for system, arch in SYSTEMS:
        proven = verified.get(system, {}).get(arch, [])
        # Contano solo gli esiti che accendono il tasto: freschi e senza una regola che manca.
        offered = set(proven)
        if f"{system}/{arch}" in PROVEN_KINDS:
            offered |= {app_id for app_id, entry in (auto or {}).get(system, {}).get(arch, {}).items()
                        if offers(entry) and is_fresh(entry, today or datetime.now(timezone.utc).date())}
        if (system, arch) == ("macos", "arm64"):
            offered |= set(consent)
        rows[f"{system}/{arch}"] = (set(proven), offered)
    return rows


def counts(verified, auto=None, today=None, consent=()):
    return {system: {"prima": len(before), "dopo": len(after)}
            for system, (before, after) in offered_sets(verified, auto, today, consent).items()}


def passing_ids(report):
    """Schede che passano lo standard, anche quando manca il tasto Installa."""
    return {app_id for rows in report.get("systems", {}).values()
            for app_id, row in rows.items() if row.get("passes")}


def count_document(cards, verified, auto, repo_ids, today, consent=(), previous=None, repo_catalog=None,
                   eligible=()):
    """Conta il catalogo pubblicabile e riporta a parte le classificazioni in attesa di #578."""

    ids = {card["id"] for card in cards}
    systems = offered_sets(verified, auto, today, consent)
    installed = ids.intersection(set().union(*(after for _, after in systems.values())))
    blocked = installed | set(eligible)
    classified = ids.intersection(repo_ids) - blocked
    blocked_repos = {repo.lower() for card in cards if card["id"] in blocked and (repo := repository(card))}
    published = {repo.lower() for card in (repo_catalog or {}).get("entries", []) if (repo := repository(card))}
    totals = {"installa": len(installed), "repo": len(published - blocked_repos)}
    reached = {key: sorted(set((previous or {}).get("traguardi", {}).get(key, []))
                           | {target for target in targets if totals[key] >= target})
               for key, targets in MILESTONES.items()}
    return {"date": today.isoformat(), **totals, "repo_classificati": len(classified), "traguardi": reached,
            "sistemi": {system: {"prima": len(before), "dopo": len(after)}
                        for system, (before, after) in systems.items()}}


def windows_da_esiti(esiti, cards, verified, auto, today, fetch=None, strict=False):
    """Le voci Windows x64 per gli esiti dello standard che passano: tag, file, hash e byte sono quelli
    già misurati (`esiti.json`); le proprietà degli MSI si leggono scaricando il file, come il launcher
    le leggerebbe prima di girare. Tocca solo Windows x64 del dato e di `esiti`; i motivi per cui un esito
    che passa non offre il tasto vanno nel suo `note`."""
    ids = {card["id"] for card in cards}
    repos = {card["id"]: card.get("repo", "").removeprefix("https://github.com/").strip("/") for card in cards}
    rows = esiti["systems"]["windows/x64"]
    readings = {}
    for app_id, row in sorted(rows.items()):
        if not row.get("passes") or app_id not in ids or proven(verified, "windows/x64", app_id):
            continue
        if Path(row["asset"].lower()).suffix != ".msi":
            continue
        try:
            per_user, why = (fetch or fetch_msi_reading)(app_id, repos.get(app_id), row)
        except (OSError, ValueError) as error:
            if strict and isinstance(error, OSError):
                raise
            per_user, why = False, f"MSI non ancora letto: {str(error)[:120]}"
        live = MSI_LIVE_MACHINE_WRITES.get((app_id, row["sha256"]))
        if live is not None:
            per_user, why = False, live
        readings[app_id] = {"sha256": row["sha256"], "per_user": per_user, "why": why}
    entries = {}
    for app_id, row in sorted(rows.items()):
        if not row.get("passes") or app_id not in ids or proven(verified, "windows/x64", app_id):
            continue
        suffix = Path(row["asset"].lower()).suffix
        entry, note = entry_of(app_id, "windows/x64", {**row, "suffix": suffix}, {}, today, windows=readings)
        row["offered"] = bool(entry)
        if note:
            row["note"] = note
        else:
            row.pop("note", None)
        if entry:
            entries[app_id] = entry
    merged = {os_name: {arch: dict(found) for arch, found in archs.items()} for os_name, archs in auto.items()}
    merged.setdefault("windows", {})["x64"] = entries
    summary = {}
    for row in rows.values():
        key = ("passa, con tasto" if row.get("offered") else "passa, senza tasto") if row.get("passes") else row["why"]
        summary[key] = summary.get(key, 0) + 1
    esiti["summary"]["windows/x64"] = {"non_provate": len(rows), **dict(sorted(summary.items()))}
    return merged


def sample_list(auto):
    """Il campione da provare per formato: gli id con `sample: true`."""
    by_kind = {}
    for archs in auto.values():
        for entries in archs.values():
            for app_id, entry in entries.items():
                if entry.get("sample") and "rule" not in entry:
                    by_kind.setdefault(entry["kind"], []).append(app_id)
    return {kind: sorted(set(ids)) for kind, ids in sorted(by_kind.items())}


def write(auto, path):
    standard.write_json(path, auto)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    for name, help_text in (("build", "valuta tutte le schede e scrive il dato"), ("picks", "i pacchetti scelti dal launcher"),
                            ("mac-list", "i pacchetti Mac da leggere")):
        command = commands.add_parser(name, help=help_text)
        command.add_argument("--cache", required=True, type=Path)
        command.add_argument("--out", type=Path, default=AUTO if name == "build" else None, required=name != "build")
    commands.choices["build"].add_argument("--mac", type=Path, help="esiti di lettura_statica_mac.py")
    commands.choices["build"].add_argument("--linux", type=Path, help="esiti di lettura_archivio_linux.py")
    commands.choices["build"].add_argument("--picks", type=Path, help="il risultato di `picks`, se qui non c'è cargo")
    commands.choices["build"].add_argument("--report", type=Path, default=REPORT)
    audit = commands.add_parser("candidati", help="controlla i candidati JSONL senza pubblicarli nel catalogo")
    audit.add_argument("files", nargs="+", type=Path)
    audit.add_argument("--cache", required=True, type=Path)
    audit.add_argument("--out", required=True, type=Path)
    merge = commands.add_parser("linux-merge", help="aggiunge al dato gli archivi Linux già letti, senza rete")
    merge.add_argument("--letture", required=True, type=Path)
    merge.add_argument("--esiti", type=Path, default=REPORT / "esiti.json")
    merge.add_argument("--auto", type=Path, default=AUTO)
    for name in ("counts", "campione", "check"):
        commands.add_parser(name).add_argument("--auto", default=str(AUTO))
    commands.choices["counts"].add_argument("--repo", type=Path, default=REPORT / "senza-app.json")
    commands.choices["counts"].add_argument("--repo-catalog", type=Path, default=REPO_CATALOG)
    commands.choices["counts"].add_argument("--esiti", type=Path, default=REPORT / "esiti.json")
    commands.choices["counts"].add_argument("--out", type=Path, help="scrive i conteggi unici e conserva i traguardi")
    from_esiti = commands.add_parser("windows-da-esiti", help="le voci Windows x64 dagli esiti già misurati, senza richieste")
    from_esiti.add_argument("--auto", default=str(AUTO))
    from_esiti.add_argument("--esiti", type=Path, default=REPORT / "esiti.json")
    args = parser.parse_args(argv)
    try:
        if args.command in ("build", "picks", "mac-list"):
            cards, verified = read_json(CARDS), read_json(VERIFIED)
            today = datetime.now(timezone.utc).date()
            github = controllo_github.Releases()
            cache = standard.BatchReleaseCache(args.cache, today)
            found, errors = grouped_releases(to_ask(cards, verified), cache, github)
            if errors:
                raise Refused(f"{len(errors)} schede con risposta incompleta; riprendere dalla stessa cache")
            if args.command == "picks":
                write(launcher_picks(found), args.out)
            elif args.command == "mac-list":
                rows = evaluate(cards, verified, found, {}, today, head=lambda url: True)["macos/arm64"]
                write([{"id": i, **{k: r[k] for k in ("url", "asset", "sha256", "bytes")}} for i, r in rows.items() if r["passes"]],
                      args.out)
            else:
                picks = read_json(args.picks) if args.picks else launcher_picks(found)
                mac = read_json(args.mac) if args.mac else {}
                previous = read_json(args.out) if args.out.exists() else {}
                linux = read_json(args.linux) if args.linux else {}
                auto, results = build(cards, verified, found, picks, mac, previous, today, linux=linux)
                validate(auto, {card["id"] for card in cards}, verified)
                write(auto, args.out)
                summary = write_report(args.report, results, repo_list(cards, verified, results), mac, today)
                print(json.dumps(summary, indent=2, ensure_ascii=False))
            print(f"{github.calls} richieste GraphQL, {github.points} punti GitHub")
        elif args.command == "candidati":
            today = datetime.now(timezone.utc).date()
            report = audit_candidates(args.files, standard.BatchReleaseCache(args.cache, today),
                                      controllo_github.Releases(), today)
            write(report, args.out)
            summary = {key: value for key, value in report.items()
                       if key not in ("results", "repo_ids", "invalid_lines", "excluded")}
            summary["excluded"] = len(report["excluded"])
            print(json.dumps(summary))
            if report["errors"]:
                return 1
        elif args.command == "linux-merge":
            cards, verified = read_json(CARDS), read_json(VERIFIED)
            auto, esiti = merge_linux(read_json(args.auto), read_json(args.esiti), read_json(args.letture),
                                      datetime.now(timezone.utc).date())
            validate(auto, {card["id"] for card in cards}, verified)
            write(auto, args.auto)
            write(esiti, args.esiti)
            print(json.dumps(counts(verified, auto)["linux/x64"]))
        elif args.command == "windows-da-esiti":
            cards, verified = read_json(CARDS), read_json(VERIFIED)
            esiti = read_json(args.esiti)
            today = datetime.fromisoformat(esiti["date"]).date()
            auto = read_json(args.auto) if Path(args.auto).exists() else {}
            merged = windows_da_esiti(esiti, cards, verified, auto, today)
            validate(merged, {card["id"] for card in cards}, verified)
            write(merged, args.auto)
            write(esiti, args.esiti)
            print(json.dumps(esiti["summary"]["windows/x64"], indent=2, ensure_ascii=False))
        elif args.command == "counts":
            auto = read_json(args.auto) if Path(args.auto).exists() else {}
            previous_path = args.out or COUNTS
            previous = read_json(previous_path) if previous_path.exists() else None
            eligible = passing_ids(read_json(args.esiti))
            if args.repo_catalog.exists():
                repo_catalog = read_json(args.repo_catalog)
            else:
                import catalogo_repo

                feed_source = ROOT / "data" / "repo" / "repo-verificati.jsonl"
                repo_catalog = catalogo_repo.feed([feed_source], read_json(CARDS)) if feed_source.exists() else {}
            snapshot = count_document(read_json(CARDS), read_json(VERIFIED), auto, read_json(args.repo),
                                      datetime.now(timezone.utc).date(), consent_ids(), previous, repo_catalog, eligible)
            if args.out:
                write(snapshot, args.out)
            print(json.dumps(snapshot, indent=2))
        elif args.command == "campione":
            print(json.dumps(sample_list(read_json(args.auto)), indent=2, ensure_ascii=False))
        else:
            validate(read_json(args.auto), {card["id"] for card in read_json(CARDS)}, read_json(VERIFIED))
            print("dato del controllo automatico valido")
    except (Refused, RuntimeError, OSError, ValueError) as why:
        print(f"RIFIUTATO: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
