#!/usr/bin/env python3
"""Generate GitHub release notes from the source used to build both packages."""

import argparse
import json
from datetime import datetime, timezone
from pathlib import Path
import re
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]
TAURI = "apps/shiftanything-tauri-proof"
TARGETS = (
    ("Mac con chip Apple", "macos", "arm64"),
    ("Linux x64", "linux", "x64"),
    ("Windows x64", "windows", "x64"),
)
# The notes say how many apps the launcher installs on each system, the "Installa" key: the same number the App section shows,
# read from `frontend/installabili.json` of the release commit (#674). Not `controllo_automatico.counts`: that counts recipes,
# the file counts the cards that have a package in the release feed (#662).
INSTALLABLE_FILE = f"{TAURI}/frontend/installabili.json"
INSTALLABLE_KEYS = {"Mac": "macos", "Linux": "linux", "Windows": "windows"}
SYSTEM_NAMES = {"Mac": "Mac Apple Silicon", "Linux": "Linux x64", "Windows": "Windows x64"}


def read_json(commit, filename):
    return json.loads(
        subprocess.check_output(
            ["git", "show", f"{commit}:{filename}"], cwd=ROOT, text=True
        )
    )


def resolve_commit(ref):
    return subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", f"{ref}^{{commit}}"],
        cwd=ROOT,
        text=True,
    ).strip()


def check_catalog_edition(commit):
    """A release carries the catalog edition built into the app, and the edition is made only at release (#344): a data PR leaves it
    older than the lists. Stop here, before any package is built, when the edition of `commit` is older than its lists; the same check as
    `python3 tools/catalogo_remoto.py check --release --commit COMMIT`."""
    sys.path.insert(0, str(ROOT / "tools"))
    import catalogo_remoto

    try:
        catalogo_remoto.check_edition_at(commit, ROOT)
    except catalogo_remoto.Refused as why:
        raise ValueError(f"catalog edition is not ready for a release: {why} (docs/catalogo-remoto.md, \"Pubblicare un nuovo elenco\")") from why
    finally:
        sys.path.remove(str(ROOT / "tools"))


def catalog_counts(commit, with_versions=True):
    """(schede, {sistema: app nell'elenco delle verificate}, {sistema: {current, earlier, unknown}}) al commit.

    Un'app verificata una volta resta verificata (decisione di Pampa, 8 dic 2026, #387): il conteggio è l'elenco. La versione su cui
    fu provata (`verified-versions.json`, #385) è solo un'informazione: `current` = uguale a quella della scheda, `earlier` = un'altra,
    `unknown` = non nota. `with_versions=False` per un commit di confronto che l'elenco delle versioni non ha ancora."""
    catalog = read_json(commit, "crates/core/curated.json")
    ids = {app["id"] for app in catalog}
    if not ids or len(ids) != len(catalog):
        raise ValueError("expected a nonempty catalog with unique app IDs")

    verified = read_json(commit, f"{TAURI}/verified-platforms.json")
    listed, proof = {}, {}
    for label, platform, arch in TARGETS:
        entries = verified[platform][arch]
        unique_ids = set(entries)
        if len(unique_ids) != len(entries) or not unique_ids <= ids:
            raise ValueError(f"{label}: duplicate or unknown app IDs in verification evidence")
        listed[label] = unique_ids
    if with_versions:
        sys.path.insert(0, str(ROOT / "tools"))
        import versioni_provate

        try:
            versions = read_json(commit, f"{TAURI}/verified-versions.json")
            versioni_provate.check(verified, versions)
        except (versioni_provate.Refused, subprocess.CalledProcessError) as why:
            raise ValueError(f"verified-versions.json does not match verified-platforms.json: {why} (tools/versioni_provate.py check)") from why
        finally:
            sys.path.remove(str(ROOT / "tools"))
            sys.modules.pop("versioni_provate", None)
        sets = versioni_provate.summarize(verified, versions, catalog)
        for label, platform, arch in TARGETS:
            proof[label] = sets[(platform, arch)]
    return len(ids), listed, proof


def install_snapshot(commit, today=None):
    """{sistema: app con Installa} al commit: le verificate più gli esiti freschi del controllo automatico che accendono il
    tasto, contati da `controllo_automatico.counts`, la stessa funzione di `controllo_automatico.py counts`."""
    verified = read_json(commit, f"{TAURI}/verified-platforms.json")
    auto_file = f"{TAURI}/auto-checked-platforms.json"
    present = subprocess.run(["git", "cat-file", "-e", f"{commit}:{auto_file}"], cwd=ROOT, stderr=subprocess.DEVNULL).returncode == 0
    auto = read_json(commit, auto_file) if present else {}
    consent_file = "crates/core/src/mac_consent.rs"
    has_consent = subprocess.run(["git", "cat-file", "-e", f"{commit}:{consent_file}"], cwd=ROOT, stderr=subprocess.DEVNULL).returncode == 0
    sys.path.insert(0, str(ROOT / "tools"))
    try:
        import controllo_automatico

        consent = ()
        if has_consent:
            # Le ricette di consenso del launcher accendono Installa sul Mac anche senza verifica né controllo (#474).
            with tempfile.TemporaryDirectory() as tmp:
                recipes = Path(tmp) / "mac_consent.rs"
                recipes.write_bytes(subprocess.check_output(["git", "show", f"{commit}:{consent_file}"], cwd=ROOT))
                consent = controllo_automatico.consent_ids(recipes)
        report = "docs/verification/standard-installabile"
        cards = read_json(commit, "crates/core/curated.json")
        def optional(path):
            present = subprocess.run(["git", "cat-file", "-e", f"{commit}:{path}"], cwd=ROOT,
                                     stderr=subprocess.DEVNULL).returncode == 0
            return read_json(commit, path) if present else {}

        repo_feed = {}
        repo_source = "data/repo/repo-verificati.jsonl"
        if subprocess.run(["git", "cat-file", "-e", f"{commit}:{repo_source}"], cwd=ROOT, stderr=subprocess.DEVNULL).returncode == 0:
            # The Repo cards are the feed `tools/catalogo_repo.py` publishes (shift-repo-v1), not a file of their own.
            import catalogo_repo

            with tempfile.TemporaryDirectory() as tmp:
                source = Path(tmp) / "repo-verificati.jsonl"
                source.write_bytes(subprocess.check_output(["git", "show", f"{commit}:{repo_source}"], cwd=ROOT))
                repo_feed = catalogo_repo.feed([source], cards)
        eligible = controllo_automatico.passing_ids(optional(f"{report}/esiti.json"))
        return controllo_automatico.count_document(
            cards, verified, auto, optional(f"{report}/senza-app.json"),
            today or datetime.now(timezone.utc).date(), consent, optional(f"{report}/counts.json"),
            repo_feed, eligible, snap=optional("tools/snap_verificati.json"),
        )
    finally:
        sys.path.remove(str(ROOT / "tools"))


def install_key_counts(commit, today=None):
    """{Mac, Linux, Windows: app che la sezione App mostra} al commit, dalle liste di `installabili.json` (#674).

    Il file deve essere quello di `tools/installabili_sistema.py` (`problem`, #677): formato e data giusti, non più vecchio di 30
    giorni, e solo id che esistono nel catalogo dello stesso commit, così le note non dicono N+1 mentre App mostra N."""
    try:
        doc = read_json(commit, INSTALLABLE_FILE)
        catalog_ids = {app["id"] for app in read_json(commit, "crates/core/curated.json")}
    except (KeyError, TypeError, ValueError, subprocess.CalledProcessError) as why:
        raise ValueError(f"{INSTALLABLE_FILE} is missing or malformed at {commit[:12]}: {why} (tools/installabili_sistema.py)") from why
    sys.path.insert(0, str(ROOT / "tools"))
    try:
        import installabili_sistema

        why = installabili_sistema.problem(doc, today or datetime.now(timezone.utc).date(), catalog_ids)
    finally:
        sys.path.remove(str(ROOT / "tools"))
    if why:
        raise ValueError(f"{INSTALLABLE_FILE} at {commit[:12]}: {why} (tools/installabili_sistema.py)")
    return {label: len(doc["systems"][key]) for label, key in INSTALLABLE_KEYS.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ref", help="Commit or tag used to build the release")
    parser.add_argument("--previous", help="Previous public release commit or tag")
    parser.add_argument("--changes", type=Path, help="Markdown highlights for this release")
    parser.add_argument("--counts-out", type=Path, help="write the counts.json release asset")
    args = parser.parse_args()

    try:
        commit = resolve_commit(args.ref)
        check_catalog_edition(commit)
        catalog_size, _, _ = catalog_counts(commit)
        if args.previous:
            resolve_commit(args.previous)
        snapshot = install_snapshot(commit)
        with_key = install_key_counts(commit)
        version = read_json(commit, f"{TAURI}/tauri.conf.json")["version"]
    except (ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))

    if not isinstance(version, str) or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        parser.error("expected a three-part version from tauri.conf.json")

    if args.counts_out:
        snapshot.update(version=version, commit=commit, catalog=catalog_size,
                        nota_sistemi="sistemi/*/dopo conta le ricette del controllo automatico, non le app: il numero di App di ogni sistema è install",
                        install={label.lower(): count for label, count in with_key.items()})
        args.counts_out.write_text(json.dumps(snapshot, indent=2) + "\n", encoding="utf-8")
    print(f"## Sh*ftAnything {version} beta\n")
    if args.changes:
        print(args.changes.read_text(encoding="utf-8").strip(), end="\n\n")
    print(f"### Catalogo · {catalog_size} schede\n")
    print("Si installano con un clic: " + ", ".join(f"{SYSTEM_NAMES[label]} {count}" for label, count in with_key.items()) + ".")
    print("\nUsa **Si installano qui** per vedere quali app puoi scaricare sul tuo computer.")
    print(f"\nCodice usato per la build: `{commit}`.")


if __name__ == "__main__":
    main()
