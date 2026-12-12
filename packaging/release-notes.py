#!/usr/bin/env python3
"""Generate GitHub release notes from the source used to build both packages."""

import argparse
import json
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
MIN_NEW_VERIFICATIONS = 20
# The notes say how many apps the launcher installs on each system, the "Installa" key: the same number as
# `python3 tools/controllo_automatico.py counts` ("dopo"), read from the release commit.
INSTALL_TARGETS = (("Mac", "macos/arm64"), ("Linux", "linux/x64"), ("Windows", "windows/x64"))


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


def install_key_counts(commit, today=None):
    """{sistema: app con Installa} al commit: le verificate più gli esiti freschi del controllo automatico che accendono il
    tasto, contati da `controllo_automatico.counts`, la stessa funzione di `controllo_automatico.py counts`."""
    verified = read_json(commit, f"{TAURI}/verified-platforms.json")
    auto_file = f"{TAURI}/auto-checked-platforms.json"
    present = subprocess.run(["git", "cat-file", "-e", f"{commit}:{auto_file}"], cwd=ROOT, stderr=subprocess.DEVNULL).returncode == 0
    auto = read_json(commit, auto_file) if present else {}
    consent_file = "crates/core/src/mac_consent.rs"
    has_consent = subprocess.run(["git", "cat-file", "-e", f"{commit}:{consent_file}"], cwd=ROOT, stderr=subprocess.DEVNULL).returncode == 0
    # L'edizione del commit, non della cartella: l'app conta gli esiti fino al giorno dell'edizione che ha dentro.
    edition = None
    shown = subprocess.run(["git", "show", f"{commit}:{TAURI}/catalog-edition.json"], cwd=ROOT, capture_output=True, text=True)
    if shown.returncode == 0:
        try:
            import datetime

            edition = datetime.date.fromisoformat(json.loads(shown.stdout)["v2"]["date"])
        except (ValueError, KeyError, TypeError):
            edition = None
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
        rows = controllo_automatico.counts(verified, auto, today, consent=consent, edition=edition)
    finally:
        sys.path.remove(str(ROOT / "tools"))
    return {label: rows[key]["dopo"] for label, key in INSTALL_TARGETS}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ref", help="Commit or tag used to build the release")
    parser.add_argument("--previous", help="Previous public release commit or tag to enforce the catalog targets")
    parser.add_argument("--changes", type=Path, help="Markdown highlights for this release")
    args = parser.parse_args()

    try:
        commit = resolve_commit(args.ref)
        check_catalog_edition(commit)
        catalog_size, counts, proof = catalog_counts(commit)
        if args.previous:
            previous = resolve_commit(args.previous)
            _, baseline, _ = catalog_counts(previous, with_versions=False)
            deltas = {label: len(ids - baseline[label]) for label, ids in counts.items()}
            total = sum(deltas.values())
            if total < MIN_NEW_VERIFICATIONS:
                progress = ", ".join(f"{label} +{delta}" for label, delta in deltas.items())
                raise ValueError(f"catalog release target not reached ({total}/{MIN_NEW_VERIFICATIONS}; {progress})")
        with_key = install_key_counts(commit)
        version = read_json(commit, f"{TAURI}/tauri.conf.json")["version"]
    except (ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))

    if not isinstance(version, str) or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        parser.error("expected a three-part version from tauri.conf.json")

    print(f"## Sh*ftAnything {version} beta\n")
    if args.changes:
        print(args.changes.read_text(encoding="utf-8").strip(), end="\n\n")
    print(f"### Catalogo · {catalog_size} schede\n")
    print("Si installano con un clic: " + ", ".join(f"{label} {count}" for label, count in with_key.items()) + ".")
    print("\nUsa **Si installano qui** per vedere quali app puoi scaricare sul tuo computer.")
    print(f"\nCodice usato per la build: `{commit}`.")


if __name__ == "__main__":
    main()
