"""Publish the Repo view of reviewed, Repo-only candidates as a separate JSON file."""

import argparse
import datetime
import json
import re
import sys
from pathlib import Path

from catalogo_remoto import Refused, no_duplicate_keys

ROOT = Path(__file__).resolve().parents[1]
REPO = re.compile(r"https://github\.com/[a-zA-Z0-9-]{1,39}/[a-zA-Z0-9._-]{1,100}")
MAX_BYTES = 16 * 1024 * 1024


def checked_text(value, limit):
    if not isinstance(value, str) or not value.strip() or len(value.encode("utf-16-le")) // 2 > limit:
        raise ValueError(f"expected nonempty text of at most {limit} characters")
    return value


def card(candidate):
    for field in ("fonte", "id_fonte"):
        checked_text(candidate[field], 200)
    repo = checked_text(candidate["repo"], 160)
    if not REPO.fullmatch(repo) or repo.rsplit("/", 1)[-1] in (".", ".."):
        raise ValueError("expected a GitHub repository root")
    if type(candidate["stelle"]) is not int or not 0 <= candidate["stelle"] <= 2**53 - 1:
        raise ValueError("invalid star count")
    updated = candidate["updated"]
    if updated is not None and datetime.date.fromisoformat(updated).isoformat() != updated:
        raise ValueError("expected updated date in YYYY-MM-DD format")
    return {
        "repo": repo,
        "name": checked_text(candidate["nome"], 100),
        "category": checked_text(candidate["category"], 80),
        "language": checked_text(candidate["language"], 80),
        "license": checked_text(candidate["licenza"], 80),
        "stars": candidate["stelle"],
        "updated": updated,
        **{key: {lang: checked_text(candidate[key][lang], limit) for lang in ("it", "en")}
           for key, limit in (("description", 400), ("audience", 240))},
    }


def build(files, installed_repos):
    entries = {}
    for path in files:
        with path.open(encoding="utf-8") as source:
            for number, line in enumerate(source, 1):
                if not line.strip():
                    continue
                try:
                    candidate = json.loads(line, object_pairs_hook=no_duplicate_keys)
                    entry = card(candidate)
                    key = entry["repo"].lower()
                    if key in installed_repos:
                        continue
                    if key in entries and entries[key] != entry:
                        raise ValueError("conflicting entries for the same repository")
                    entries[key] = entry
                except (KeyError, Refused, TypeError, ValueError) as error:
                    raise ValueError(f"{path.name}:{number}: {error}") from error
    if len(entries) > 10_000:
        raise ValueError("more than 10,000 repository entries")
    ordered = sorted(entries.values(), key=lambda entry: (-entry["stars"], entry["repo"].lower()))
    blob = (json.dumps({"format": 1, "entries": ordered}, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    if len(blob) > MAX_BYTES:
        raise ValueError("repository catalog exceeds the download limit")
    return blob


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reviewed", nargs="+", type=Path, help="JSONL selected as Repo-only by catalog review")
    args = parser.parse_args()
    apps = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
    installed_repos = {app["repo"].lower().rstrip("/") for app in apps}
    try:
        # Emit only complete, validated catalogs. The caller can redirect to a staging file.
        sys.stdout.buffer.write(build(args.reviewed, installed_repos))
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
