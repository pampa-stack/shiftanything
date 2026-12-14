"""Publish the Repo view of reviewed, Repo-only candidates as a separate JSON file."""

import argparse
import datetime
import json
import re
import sys
from pathlib import Path

import categorie_decise
import decisioni_repo
from catalogo_remoto import FORMAT_REPO, MAX_REPO_BYTES, Refused, no_duplicate_keys

ROOT = Path(__file__).resolve().parents[1]
REPO = re.compile(r"https://github\.com/[a-zA-Z0-9-]{1,39}/[a-zA-Z0-9._-]{1,100}")
MAX_ENTRIES = 10_000

# Earlier groups are more directly useful for individual or small-business work.
UTILITY_GROUPS = (
    {"accessibilita", "backup", "comm", "contabilita", "crm", "ecommerce", "note", "ufficio"},
    {"design", "foto", "gis", "sistema", "video", "voce"},
    {"agenti", "dati", "infra", "rete", "sic"},
)
UTILITY_RANK = {category: rank for rank, group in enumerate(UTILITY_GROUPS) for category in group}


def utility_order(category, stars, repo):
    return UTILITY_RANK.get(category, len(UTILITY_GROUPS)), -stars, repo.lower()


def checked_text(value, limit):
    if not isinstance(value, str) or not value.strip() or len(value.encode("utf-16-le")) // 2 > limit:
        raise ValueError(f"expected nonempty text of at most {limit} characters")
    return value


def card(candidate):
    for field in ("fonte", "id_fonte"):
        checked_text(candidate[field], 200)
    entry = {
        "repo": candidate["repo"],
        "name": candidate["nome"],
        "category": candidate["category"],
        "language": candidate["language"],
        "license": candidate["licenza"],
        "stars": candidate["stelle"],
        "updated": candidate["updated"],
        **{key: {lang: candidate[key][lang] for lang in ("it", "en")} for key in ("description", "audience")},
    }
    validate_entry(entry)
    return entry


def validate_entry(entry):
    repo = checked_text(entry["repo"], 160)
    if not REPO.fullmatch(repo) or repo.rsplit("/", 1)[-1] in (".", ".."):
        raise ValueError("expected a GitHub repository root")
    if type(entry["stars"]) is not int or not 0 <= entry["stars"] <= 2**53 - 1:
        raise ValueError("invalid star count")
    updated = entry["updated"]
    if updated is not None and datetime.date.fromisoformat(updated).isoformat() != updated:
        raise ValueError("expected updated date in YYYY-MM-DD format")
    for key, limit in (("name", 100), ("category", 80), ("language", 80), ("license", 80)):
        checked_text(entry[key], limit)
    for key, limit in (("description", 400), ("audience", 240)):
        for lang in ("it", "en"):
            checked_text(entry[key][lang], limit)


def validate_entries(entries):
    if not isinstance(entries, list) or len(entries) > MAX_ENTRIES:
        raise ValueError("expected at most 10,000 repository entries")
    seen = set()
    for entry in entries:
        validate_entry(entry)
        key = entry["repo"].lower()
        if key in seen:
            raise ValueError("duplicate repository")
        seen.add(key)


def build(files, installed_repos, decisions=None, to_decide=None, decided=None):
    """Il feed dai JSONL. Le decisioni per repo si applicano qui, ultima barriera: `fuori` esce, `sic` cambia categoria e frase,
    e un repo segnalato in `da-decidere.tsv` e non deciso rifiuta la pubblicazione. Poi categoria e pubblico decisi per repo
    (`categorie-decise.tsv`) valgono sopra quelli che la scheda aveva (#680)."""
    decisions = decisioni_repo.carica() if decisions is None else decisions
    decided = categorie_decise.carica() if decided is None else decided
    if undecided := decisioni_repo.senza_decisione(decisions, to_decide):
        raise ValueError(f"{len(undecided)} repo segnalati senza decisione in strumenti-esclusi.tsv, il primo è {undecided[0]}")
    entries = {}
    for path in files:
        with path.open(encoding="utf-8") as source:
            for number, line in enumerate(source, 1):
                if not line.strip():
                    continue
                try:
                    candidate = json.loads(line, object_pairs_hook=no_duplicate_keys)
                    entry = card(candidate)
                    if (entry := decisioni_repo.applica(entry, decisions)) is None:
                        continue
                    entry = categorie_decise.applica(entry, decided, decisions)
                    key = entry["repo"].lower().rstrip("/")
                    if key in installed_repos:
                        continue
                    if key in entries and entries[key] != entry:
                        raise ValueError("conflicting entries for the same repository")
                    entries[key] = entry
                except (KeyError, Refused, TypeError, ValueError) as error:
                    raise ValueError(f"{path.name}:{number}: {error}") from error
    if len(entries) > MAX_ENTRIES:
        raise ValueError("more than 10,000 repository entries")
    ordered = sorted(entries.values(), key=lambda entry: utility_order(entry["category"], entry["stars"], entry["repo"]))
    blob = (json.dumps({"format": FORMAT_REPO, "entries": ordered}, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    if len(blob) > MAX_REPO_BYTES:
        raise ValueError("repository catalog exceeds the download limit")
    return blob


def shown_repos(apps):
    """The repositories of the apps the App section shows (those with «Installa» on a system): the Repo feed leaves them out.
    A card the catalog keeps only for SH*FTER or Explain, with no «Installa» anywhere, is not in the App section, so the feed lists it (#642)."""
    import installabili_sistema

    shown = installabili_sistema.shown_ids()
    return {app.get("repo", "").lower().rstrip("/") for app in apps if app.get("id") in shown}


def feed(files, apps):
    """The published Repo feed as a dict: the same bytes `main` writes, so a count of it is a count of what the launcher downloads."""
    return json.loads(build(files, shown_repos(apps)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reviewed", nargs="+", type=Path, help="JSONL selected as Repo-only by catalog review")
    args = parser.parse_args()
    apps = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
    try:
        # Emit only complete, validated catalogs. The caller can redirect to a staging file.
        sys.stdout.buffer.write(build(args.reviewed, shown_repos(apps)))
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
