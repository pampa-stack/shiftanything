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


_DEFS = {"none": "none", "api": "access", "cli": "access", "mcp": "mcp"}


def _entry_validators():
    """One validator per kind of entry, so a refusal names the field that is wrong or missing."""
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    from jsonschema import Draft202012Validator

    return {kind: Draft202012Validator({"$ref": f"#/$defs/{name}", "$defs": schema["$defs"]}) for kind, name in _DEFS.items()}


def entry_problems(index, entry, validators):
    if not isinstance(entry, dict) or not isinstance(entry.get("kind"), str) or entry["kind"] not in validators:
        return [f"entry {index}: kind must be one of {', '.join(_DEFS)}"]
    if "stars" in entry and type(entry["stars"]) is not int:
        return [f"entry {index} ({entry['kind']}): stars must be a whole number"]
    return [
        f"entry {index} ({entry['kind']}): {'/'.join(str(p) for p in error.absolute_path) or 'entry'}: {error.message[:140]}"
        for error in sorted(validators[entry["kind"]].iter_errors(entry), key=lambda e: list(e.absolute_path))
    ]


def validate_agent(entries, today=None, validator=None):
    """Every problem with one app's `agent` value, as short strings; empty when valid."""
    validator = validator or load_validator()
    today = today or datetime.datetime.now(datetime.timezone.utc).date()
    if not isinstance(entries, list):
        return ["agent must be a list"]
    validators = _entry_validators()
    problems = [line for index, entry in enumerate(entries) for line in entry_problems(index, entry, validators)]
    if not problems and any(True for _ in validator.iter_errors(entries)):
        # The whole-list rules: one entry of `none` alone, at most eight entries.
        problems = [f"{_paths(error)}: {error.message[:120]}" for error in validator.iter_errors(entries)]
        if len(entries) > 1 and any(entry["kind"] == "none" for entry in entries):
            problems = ["a `none` entry must be the only entry"]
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
