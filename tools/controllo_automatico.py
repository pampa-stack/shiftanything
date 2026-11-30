"""Controllo automatico per offrire «Installa» senza prova completa (#208).

Un'app riceve «Installa» su un sistema se è provata (ricevuta, `verified-platforms.json`) OPPURE se
passa questo controllo: la sua release stabile ha il pacchetto che il launcher sceglierebbe su quel
sistema (lo sceglie `crates/core` con le sue regole, dall'esempio `auto_check`), in un formato già
provato lì, e qualcuno ha pubblicato l'hash di quel file. Senza nessuno dei due non si offre
(regola 15). L'utente vede solo «Installa»: questo dato è interno, mai un'etichetta.

L'hash. Il digest dell'API di GitHub basta: è l'hash del file salvato, calcolato da GitHub. Con il
solo `SHA256SUMS.txt` dell'editore (il file che il launcher legge) si scarica il pacchetto a pezzi
in memoria, lo si confronta e non resta nulla su disco. Senza un hash pubblicato non c'è esito.

L'esito lega tag, file e hash: il launcher offre solo quel pacchetto, una release nuova vuole un
controllo nuovo e dopo 30 giorni l'esito scade. Il campione delle prove complete è stabile:
`sha256(id) % 10 == 0` (circa 1 su 10 per formato), scritto nel dato con `sample: true`.

    python3 tools/controllo_automatico.py build [--limit N] [--only id,id] [--out PERCORSO]
    python3 tools/controllo_automatico.py counts [--auto PERCORSO]
    python3 tools/controllo_automatico.py campione [--auto PERCORSO]
    python3 tools/controllo_automatico.py check [--auto PERCORSO]

`build` fa una sola richiesta a GitHub per app candidata (mai un ciclo) e due passaggi
dell'esempio Rust: il primo coi digest, il secondo col `SHA256SUMS` di chi non ne aveva.
"""

import argparse
import hashlib
import json
import re
import subprocess
import sys
import time
from datetime import date, datetime, timezone
from pathlib import Path
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import aggiorna_release as releases  # riuso: lettura delle release di GitHub (#208)

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
VERIFIED = ROOT / "apps" / "shiftanything-tauri-proof" / "verified-platforms.json"
AUTO = ROOT / "apps" / "shiftanything-tauri-proof" / "auto-checked-platforms.json"
STALE_DAYS = 30  # la stessa soglia di `STALE_AFTER_DAYS` in crates/core/src/auto_check.rs
SHA256_RULE = re.compile(r"[0-9a-f]{64}")
DATE_RULE = re.compile(r"\d{4}-\d{2}-\d{2}")
# Le stesse di `valid_tag` e `valid_file_name` in crates/core/src/release.rs.
NAME_RULE = re.compile(r"[A-Za-z0-9._+-]{1,200}")
SYSTEMS = (("macos", "arm64"), ("macos", "x64"), ("linux", "x64"), ("linux", "arm64"), ("windows", "x64"), ("freebsd", "x64"))
# I formati con ricetta generica già provata, per sistema: `proven_kinds` in crates/core/src/auto_check.rs.
PROVEN_KINDS = {"linux/x64": frozenset({"AppImage"})}
# Un formato che entra per la prima volta tra quelli provati va tutto nel campione, finché la sua
# prima prova completa non c'è. Oggi nessuno: i due formati sopra hanno entrambi cicli provati.
FIRST_TIME_KINDS = frozenset()
SOURCES = frozenset({"digest", "sums"})
ENTRY_KEYS = frozenset({"date", "tag", "asset", "kind", "sha256", "source", "sample"})
USER_AGENT = "ShiftAnything-Catalog/1.0"
MAX_MANIFEST_BYTES = 1 << 20
MAX_PACKAGE_BYTES = 1 << 30
PACKAGE_SECONDS = 600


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


def stable(repo, data):
    """La release è una release stabile e pubblicata nel repo richiesto (le regole di `aggiorna_release`)."""
    try:
        return bool(data) and releases.github_release(repo, data) is not None
    except (ValueError, KeyError):
        return False


def api_digest(release, name):
    """Il digest che GitHub pubblica per il file `name`, in minuscolo, o None."""
    for asset in release.get("assets") or []:
        if asset.get("name") == name:
            digest = str(asset.get("digest") or "")
            return digest.removeprefix("sha256:").lower() if digest.startswith("sha256:") else None
    return None


def asset_url(release, name):
    for asset in release.get("assets") or []:
        if asset.get("name") == name:
            return asset.get("browser_download_url")
    return None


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


def package_hash(url):
    """Lo SHA-256 del pacchetto, letto a pezzi senza scriverlo su disco; None oltre il tetto o senza risposta."""
    if not url:
        return None
    digest, size, started = hashlib.sha256(), 0, time.monotonic()
    try:
        with urlopen(Request(url, headers={"User-Agent": USER_AGENT}), timeout=60) as response:
            while True:
                chunk = response.read(1 << 20)
                if not chunk:
                    return digest.hexdigest()
                size += len(chunk)
                if size > MAX_PACKAGE_BYTES or time.monotonic() - started > PACKAGE_SECONDS:
                    return None
                digest.update(chunk)
    except OSError:
        return None


def build(limit=None, only=None, today=None, reader=None, selector=None, fetcher=None, hasher=None):
    """Gli esiti del controllo: `{os: {arch: {id: voce}}}` e l'elenco di ciò che non ha passato, col motivo."""
    today = today or datetime.now(timezone.utc).date()
    reader = reader or releases.github
    selector = selector or rust
    fetcher = fetcher or fetch_text
    hasher = hasher or package_hash
    rows = [row for row in selector("candidates") if not only or row["id"] in only]
    if limit is not None:
        rows = rows[:limit]
    asks, skipped = {}, []
    for row in rows:
        data = reader(row["repo"])
        if not stable(row["repo"], data):
            skipped.append((row["id"], ",".join(row["targets"]), "nessuna release stabile leggibile"))
            continue
        asks[row["id"]] = {"targets": row["targets"], "release": data, "sums": None}
    first = selector("select", json.dumps(asks)) if asks else {}
    # Chi non ha il digest: l'editore pubblica un manifesto che il launcher legge?
    manifests, second = {}, {}
    for app_id, found in first.items():
        manifest = found.get("sums")
        if manifest and any(pick["sha256"] is None for pick in found["targets"].values()):
            try:
                text = fetcher(asset_url(asks[app_id]["release"], manifest))
            except (OSError, ValueError):
                text = None
            if text is not None:
                manifests[app_id] = text
                second[app_id] = {**asks[app_id], "sums": text}
    found = {**first, **(selector("select", json.dumps(second)) if second else {})}
    auto = {}
    for app_id, result in found.items():
        for target, pick in result["targets"].items():
            release = asks[app_id]["release"]
            digest = api_digest(release, pick["asset"])
            listed = listed_hash(manifests[app_id], pick["asset"]) if app_id in manifests else None
            if digest is None and listed is None:
                skipped.append((app_id, target, "nessun hash pubblicato per il pacchetto"))
                continue
            if digest is not None and listed is not None and digest != listed:
                skipped.append((app_id, target, "il digest di GitHub e il manifesto dell'editore non coincidono"))
                continue
            if digest is None:
                # Solo il manifesto dell'editore: il pacchetto deve davvero coincidere.
                if hasher(asset_url(release, pick["asset"])) != listed:
                    skipped.append((app_id, target, "il pacchetto non coincide col suo SHA256SUMS (o troppo grande)"))
                    continue
            system, arch = target.split("/")
            auto.setdefault(system, {}).setdefault(arch, {})[app_id] = {
                "date": today.isoformat(), "tag": pick["tag"], "asset": pick["asset"], "kind": pick["kind"],
                "sha256": digest or listed, "source": "digest" if digest else "sums", "sample": in_sample(app_id),
            }
    return auto, skipped, len(rows)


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
                if not isinstance(entry, dict) or set(entry) != ENTRY_KEYS:
                    raise Refused(f"{where}: chiavi dell'esito diverse da {', '.join(sorted(ENTRY_KEYS))}")
                if entry["kind"] not in kinds:
                    raise Refused(f"{where}: formato {entry['kind']} non provato su questo sistema")
                if not isinstance(entry["sha256"], str) or not SHA256_RULE.fullmatch(entry["sha256"]):
                    raise Refused(f"{where}: hash non valido")
                if not isinstance(entry["date"], str) or not DATE_RULE.fullmatch(entry["date"]):
                    raise Refused(f"{where}: data non valida")
                for field in ("tag", "asset"):
                    value = entry[field]
                    if not isinstance(value, str) or not NAME_RULE.fullmatch(value) or value.startswith(".") or value.endswith("."):
                        raise Refused(f"{where}: {field} non valido")
                if entry["source"] not in SOURCES:
                    raise Refused(f"{where}: fonte dell'hash non valida")
                if entry["sample"] != (in_sample(app_id) or entry["kind"] in FIRST_TIME_KINDS):
                    raise Refused(f"{where}: il campione non è quello della regola scritta")
    return True


def counts(verified, auto=None, today=None):
    """Le app offerte per sistema: prima (solo le provate) e dopo (più il controllo automatico fresco)."""
    rows = {}
    for system, arch in SYSTEMS:
        proven = verified.get(system, {}).get(arch, [])
        # Solo i sistemi dove il controllo è acceso contano (Mac fuori: firma/Gatekeeper).
        extra = sum(1 for app_id, entry in (auto or {}).get(system, {}).get(arch, {}).items()
                    if f"{system}/{arch}" in PROVEN_KINDS and app_id not in proven and is_fresh(entry, today or datetime.now(timezone.utc).date()))
        rows[f"{system}/{arch}"] = {"prima": len(proven), "dopo": len(proven) + extra}
    return rows


def sample_list(auto):
    """Il campione da provare per formato: gli id con `sample: true`."""
    by_kind = {}
    for archs in auto.values():
        for entries in archs.values():
            for app_id, entry in entries.items():
                if entry.get("sample"):
                    by_kind.setdefault(entry["kind"], []).append(app_id)
    return {kind: sorted(set(ids)) for kind, ids in sorted(by_kind.items())}


def write(auto, path):
    Path(path).write_text(json.dumps(auto, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    build_cmd = commands.add_parser("build", help="rilegge le release e scrive il dato")
    build_cmd.add_argument("--limit", type=int, help="solo le prime N app candidate (una prova)")
    build_cmd.add_argument("--only", help="solo queste app, separate da virgole")
    build_cmd.add_argument("--out", default=str(AUTO))
    for name in ("counts", "campione", "check"):
        commands.add_parser(name).add_argument("--auto", default=str(AUTO))
    args = parser.parse_args(argv)
    try:
        if args.command == "build":
            only = set(args.only.split(",")) if args.only else None
            auto, skipped, candidates = build(args.limit, only)
            cards, verified = read_json(CARDS), read_json(VERIFIED)
            validate(auto, {card["id"] for card in cards}, verified)
            write(auto, args.out)
            entries = sum(len(e) for archs in auto.values() for e in archs.values())
            print(f"controllo automatico: {candidates} app candidate, {entries} esiti in {args.out}")
            for app_id, where, why in skipped:
                print(f"  saltato {app_id} ({where}): {why}")
        elif args.command == "counts":
            auto = read_json(args.auto) if Path(args.auto).exists() else {}
            print(json.dumps(counts(read_json(VERIFIED), auto), indent=2))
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
