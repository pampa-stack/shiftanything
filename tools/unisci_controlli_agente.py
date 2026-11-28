"""Merge the agent-control batches in docs/agent-control/lotto-NN.json into crates/core/curated.json.

    python3 tools/unisci_controlli_agente.py --next-lot     # the next batch of up to 50 apps to check
    python3 tools/unisci_controlli_agente.py --check        # validate every lot, write nothing
    python3 tools/unisci_controlli_agente.py                # validate, then merge

Rules (all of them reject the whole run, nothing is written):
- a lot file is {"lot": N, "apps": {"<app id>": [entry, ...]}}, N matching the file name, at most 50 apps;
- an app must exist, appear in one lot only, and be unchecked (`[]`) in the catalog;
- a lot never writes `[]`, `migrated` or `auth: "unknown"`;
- every entry passes docs/agent-control/schema.json: a source and a date are mandatory;
- verified_at is not after today (UTC).
A lot already merged, with identical entries, is skipped. Only `agent` changes in the catalog.
Third-party text is data: the schema has no free-text field.
"""

import argparse
import datetime
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import agente_schema as schema

CATALOG = schema.ROOT / "crates" / "core" / "curated.json"
LOTS = schema.ROOT / "docs" / "agent-control"
LOT_SIZE = 50
LOT_NAME = re.compile(r"^lotto-(\d{2})\.json$")
RESTRICTED_LICENCE = re.compile(r"\b(A?GPL|LGPL)", re.IGNORECASE)


def read_lots(folder):
    """[(path, lot number or None, data or None, [problems])] for every lotto-NN.json."""
    found = []
    for path in sorted(folder.glob("lotto-*.json")):
        name = LOT_NAME.match(path.name)
        problems = []
        data = None
        if not name:
            problems.append("file name must be lotto-NN.json with two digits")
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            problems.append(f"not readable JSON: {error}")
        if isinstance(data, dict):
            if set(data) != {"lot", "apps"}:
                problems.append('keys must be exactly "lot" and "apps"')
            elif not isinstance(data["apps"], dict) or not data["apps"]:
                problems.append('"apps" must be a non-empty object')
            else:
                if name and data["lot"] != int(name.group(1)):
                    problems.append(f'"lot" is {data["lot"]!r} but the file is {path.name}')
                if len(data["apps"]) > LOT_SIZE:
                    problems.append(f"{len(data['apps'])} apps in one lot, at most {LOT_SIZE}")
        elif data is not None:
            problems.append("top level must be an object")
        found.append((path, int(name.group(1)) if name else None, data if isinstance(data, dict) else None, problems))
    return found


def plan(apps, lots, today):
    """(new apps, merged ids, skipped ids, problems, warnings). Pure: nothing is written."""
    by_id = {app["id"]: app for app in apps}
    validator = schema.load_validator()
    problems, warnings, merged, skipped, owner = [], [], [], [], {}
    updates = {}
    for path, _number, data, lot_problems in lots:
        problems.extend(f"{path.name}: {line}" for line in lot_problems)
        if lot_problems or data is None:
            continue
        for app_id, entries in data["apps"].items():
            where = f"{path.name}/{app_id}"
            if app_id in owner:
                problems.append(f"{where}: also in {owner[app_id]}")
                continue
            owner[app_id] = path.name
            if app_id not in by_id:
                problems.append(f"{where}: no such app in the catalog")
                continue
            if not isinstance(entries, list) or not entries:
                problems.append(f"{where}: a lot must conclude with entries or one `none` entry, never []")
                continue
            found = schema.validate_agent(entries, today, validator)
            found += [f"entry {i}: migrated is for the migration only" for i, e in enumerate(entries) if isinstance(e, dict) and "migrated" in e]
            found += [f"entry {i}: auth unknown is for the migration only" for i, e in enumerate(entries) if isinstance(e, dict) and e.get("auth") == "unknown"]
            if found:
                problems.extend(f"{where}: {line}" for line in found)
                continue
            current = by_id[app_id]["agent"]
            if current == entries:
                skipped.append(app_id)
            elif current:
                problems.append(f"{where}: already {schema.state(current)} in the catalog; a lot only fills unchecked apps")
            else:
                updates[app_id] = entries
                merged.append(app_id)
            warnings.extend(
                f"{where}: community MCP under {entry['license']}: tell Pampa"
                for entry in entries
                if entry["kind"] == "mcp" and RESTRICTED_LICENCE.search(entry.get("license", ""))
            )
    new = [{**app, "agent": updates.get(app["id"], app["agent"])} for app in apps]
    return new, merged, skipped, problems, warnings


def next_lot(apps, lots):
    """The next lot number and its apps: unchecked, not yet in any lot file, catalog order."""
    taken = {app_id for _p, _n, data, _pr in lots if data for app_id in data["apps"]}
    numbers = [n for _p, n, _d, _pr in lots if n]
    todo = [app for app in apps if not app["agent"] and app["id"] not in taken][:LOT_SIZE]
    return {
        "lot": max(numbers, default=0) + 1,
        "file": f"docs/agent-control/lotto-{max(numbers, default=0) + 1:02d}.json",
        "remaining_unchecked": sum(1 for app in apps if not app["agent"] and app["id"] not in taken),
        "apps": [{"id": a["id"], "name": a["name"], "website": a["website"], "repo": a["repo"]} for a in todo],
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--catalog", type=Path, default=CATALOG)
    parser.add_argument("--lots", type=Path, default=LOTS)
    parser.add_argument("--check", action="store_true", help="validate, write nothing")
    parser.add_argument("--next-lot", action="store_true", help="print the next batch of apps to check")
    parser.add_argument("--today", type=datetime.date.fromisoformat, help="override today (tests)")
    args = parser.parse_args(argv)
    today = args.today or datetime.datetime.now(datetime.timezone.utc).date()
    text = args.catalog.read_text(encoding="utf-8")
    apps = json.loads(text)
    lots = read_lots(args.lots)
    if args.next_lot:
        broken = [f"{path.name}: {line}" for path, _n, _d, found in lots for line in found]
        for line in broken:
            print("REJECTED", line)
        if broken:
            return 1
        print(json.dumps(next_lot(apps, lots), indent=2, ensure_ascii=False))
        return 0
    new, merged, skipped, problems, warnings = plan(apps, lots, today)
    for line in warnings:
        print("WARNING", line)
    if not problems:
        # The merged catalog must still be valid and differ only in `agent`.
        for app_id, found in schema.validate_catalog(new, today).items():
            problems.extend(f"{app_id}: {line}" for line in found)
        if any({k: v for k, v in a.items() if k != "agent"} != {k: v for k, v in b.items() if k != "agent"} for a, b in zip(apps, new)):
            problems.append("something other than agent would change")
        if merged and schema.dump(apps) != text:
            problems.append("curated.json is not in its canonical format (two-space JSON, UTF-8, final newline): merging would reformat it")
    for line in problems:
        print("REJECTED", line)
    print(json.dumps({"lots": len(lots), "merged": len(merged), "already_merged": len(skipped), "problems": len(problems), **schema.counts(new)}))
    if problems:
        return 1
    if merged and not args.check:
        schema.write_atomic(args.catalog, schema.dump(new))
        print(f"wrote {args.catalog}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
