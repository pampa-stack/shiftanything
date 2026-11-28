"""Validate the `agent` field of the catalog: schema in docs/agent-control/schema.json.

Shared by the migration, the batch merge script and the tests. Text from third-party pages is
data: the schema has no free-text field, so only closed values, https URLs, dates and a short
licence can be stored.
"""

import datetime
import json
import os
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "docs" / "agent-control" / "schema.json"
KINDS = ("mcp", "cli", "api")  # label priority, best first


def load_validator():
    from jsonschema import Draft202012Validator  # not needed by the page generator, which only calls legacy_view

    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema)


def state(entries):
    """`unchecked`, `none` (checked, nothing found) or `found`."""
    if not entries:
        return "unchecked"
    return "none" if entries[0]["kind"] == "none" else "found"


def kinds(entries):
    return {entry["kind"] for entry in entries}


def best_entry(entries):
    """The entry the label and link use: mcp, then cli, then api."""
    for kind in KINDS:
        for entry in entries:
            if entry["kind"] == kind:
                return entry
    return None


def legacy_view(entries):
    """The old `{kind, source}` shape, for code that still reads it (the page generator)."""
    entry = best_entry(entries)
    return {"kind": entry["kind"], "source": entry["source"]} if entry else {"kind": "unknown", "source": None}


def _paths(error):
    return "/".join(str(part) for part in error.absolute_path) or "agent"


def validate_agent(entries, today=None, validator=None):
    """Every problem with one app's `agent` value, as short strings; empty when valid."""
    validator = validator or load_validator()
    today = today or datetime.datetime.now(datetime.timezone.utc).date()
    if not isinstance(entries, list):
        return ["agent must be a list"]
    problems = []
    for error in sorted(validator.iter_errors(entries), key=lambda e: list(e.absolute_path)):
        # `oneOf` hides the cause; the first failing sub-schema branch names it.
        causes = [_leaf(sub) for sub in error.context] if error.context else []
        problems.append(f"{_paths(error)}: {error.message[:160]}" + (f" ({'; '.join(causes[:2])})" if causes else ""))
    if problems:
        return problems
    seen = set()
    for index, entry in enumerate(entries):
        key = (entry["kind"], entry["source"])
        if key in seen:
            problems.append(f"{index}: two entries with the same kind and source")
        seen.add(key)
        try:
            when = datetime.date.fromisoformat(entry["verified_at"])
        except ValueError:
            problems.append(f"{index}: verified_at is not a real date")
            continue
        if when > today:
            problems.append(f"{index}: verified_at {entry['verified_at']} is after today ({today})")
    return problems


def _leaf(error):
    while error.context:
        error = error.context[0]
    return f"{_paths(error)}: {error.message[:100]}"


def validate_catalog(apps, today=None):
    """{app id: problems} for every app whose `agent` is invalid, plus catalog-level problems."""
    validator = load_validator()
    found = {}
    for app in apps:
        if "agent" not in app:
            found[app["id"]] = ["agent is missing"]
            continue
        problems = validate_agent(app["agent"], today, validator)
        if problems:
            found[app["id"]] = problems
    return found


def counts(apps):
    """How many apps are in each state, and how many entries of each kind."""
    result = {"unchecked": 0, "none": 0, "found": 0, "migrated_entries": 0}
    by_kind = {kind: 0 for kind in KINDS}
    for app in apps:
        result[state(app["agent"])] += 1
        for entry in app["agent"]:
            if entry["kind"] in by_kind:
                by_kind[entry["kind"]] += 1
            result["migrated_entries"] += bool(entry.get("migrated"))
    return {**result, "by_kind": by_kind}


def dump(apps):
    """The catalog exactly as the file is kept: two-space indent, real UTF-8, final newline."""
    return json.dumps(apps, indent=2, ensure_ascii=False) + "\n"


def write_atomic(path, text):
    """Write to a temporary file in the same folder, then rename it over `path`."""
    handle, name = tempfile.mkstemp(dir=path.parent, prefix=path.name, suffix=".tmp")
    try:
        with os.fdopen(handle, "w", encoding="utf-8") as out:
            out.write(text)
            out.flush()
            os.fsync(out.fileno())
        os.chmod(name, path.stat().st_mode & 0o7777 if path.exists() else 0o644)
        os.replace(name, path)
    except BaseException:
        os.unlink(name)
        raise
    directory = os.open(path.parent, os.O_RDONLY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)
