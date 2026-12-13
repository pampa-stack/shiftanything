"""Prepare and compare a reproducible Linux sample from committed Air receipts.

    python3 tools/lettura_statica_mac_confronta.py --elenco elenco.json
    python3 tools/lettura_statica_mac_confronta.py --esiti esiti.json > confronto.json
"""

import argparse
import json
import re
from collections import Counter
from pathlib import Path
from urllib.parse import unquote, urlsplit

from lettura_statica_mac import ARCHIVES
from lettura_statica_mac_linux import MAX_DOWNLOAD

REPO = Path(__file__).resolve().parents[1]
MISSING = object()


def air_sample(limit):
    assets = {}
    evidence = REPO / "docs/verification"
    for path in sorted(evidence.rglob("*.json")):
        relative = path.relative_to(REPO)
        if "receipts" not in str(relative) and "static" not in path.name:
            continue
        document = json.loads(path.read_text())
        if not isinstance(document, dict):
            continue
        for air in document.get("attempts", [document]):
            if not isinstance(air, dict) or not air.get("checks"):
                continue
            if not all(air.get(key) for key in ("id", "url", "sha256", "bytes")):
                continue
            if not re.fullmatch(r"[a-f0-9]{64}", air["sha256"]) or not 0 < air["bytes"] <= MAX_DOWNLOAD:
                continue
            url = urlsplit(air["url"])
            asset_path = Path(unquote(url.path))
            asset = air.get("filename") or (asset_path.parent.name if asset_path.name == "download" else asset_path.name)
            if url.scheme != "https" or not asset.lower().endswith(ARCHIVES):
                continue
            row = {key: air[key] for key in ("id", "url", "sha256", "bytes")}
            assets.setdefault((air["url"], air["sha256"]), (str(relative), air, {**row, "asset": asset}))
    ordered = sorted(assets.values(), key=lambda entry: entry[2]["bytes"])
    return [(path, air, {**row, "key": str(index)}) for index, (path, air, row) in enumerate(ordered[:limit])]


def comparable_archs(value):
    # lipo's diagnostic embeds host-specific paths. Both readers have the
    # same structural outcome for a main that lipo cannot identify.
    return "script" if value.startswith(("fatal error:", "lipo:")) else value


def field_diff(air, linux, path, differences):
    if isinstance(air, dict) and isinstance(linux, dict):
        for name, value in air.items():
            field_diff(value, linux.get(name, MISSING), f"{path}.{name}", differences)
    elif isinstance(air, list) and isinstance(linux, list) and path == "checks.bundle_checks":
        expected = {entry.get("bundle"): entry for entry in air}
        actual = {entry.get("bundle"): entry for entry in linux}
        for bundle, entry in expected.items():
            field_diff(entry, actual.get(bundle, MISSING), f"{path}[{bundle}]", differences)
    elif linux is MISSING:
        differences[path] = "campo assente su Linux"
    elif path.endswith(".archs") and isinstance(air, str) and isinstance(linux, str):
        if comparable_archs(air) != comparable_archs(linux):
            differences[path] = "valori diversi"
    elif air != linux:
        differences[path] = "valori diversi"


def recipe_fields(checks, bundle, team, scope):
    identity = bundle.get("identity") or {}
    return {
        "bundle_id": identity.get("CFBundleIdentifier"),
        "executable": identity.get("CFBundleExecutable"),
        "architectures": sorted(comparable_archs(bundle.get("archs") or "").split()),
        "nested_archives": checks.get("nested_archives", []),
        "app_count": len(checks["bundles"]),
        "scope": scope,
        "team": team,
    }


def air_recipe(air):
    """Project complete Air evidence for a single top-level app copy."""
    checks = air["checks"]
    bundles = checks.get("bundles") or []
    if len(bundles) != 1 or "/" in bundles[0] or not bundles[0].endswith(".app"):
        return None
    bundle = next((entry for entry in checks.get("bundle_checks", []) if entry.get("bundle") == bundles[0]), checks)
    team = next((entry.removeprefix("TeamIdentifier=") for entry in bundle.get("signature_identity", [])
                 if re.fullmatch(r"TeamIdentifier=[A-Z0-9]{10}", entry)), None)
    if not team:
        return None
    fields = recipe_fields(checks, bundle, team, "user")
    # Air does not record a scope flag for copies. The top-level .app and
    # absence of an inner archive describe the same user-copy recipe.
    if (not fields["bundle_id"] or not fields["executable"]
            or "arm64" not in fields["architectures"] or fields["nested_archives"]):
        return None
    return fields


def same_asset(linux, item):
    return linux.get("hash_verified") is True and all(
        linux.get(key) == item[key] for key in ("sha256", "bytes", "url", "asset")
    )


def package_record(source, item):
    return {"id": item["id"], "asset": item["asset"], "source": source, "sha256": item["sha256"]}


def compare_recipes(sample, receipts):
    counts = Counter(expected=len(sample), verified=0, complete=0)
    rows = []
    for source, air, item in sample:
        linux = receipts.get(item["key"], {})
        verified = same_asset(linux, item)
        counts["verified"] += verified
        expected = air_recipe(air)
        checks = linux.get("checks", {})
        bundles = checks.get("bundle_checks", [])
        actual = None
        if verified and len(bundles) == 1 and checks.get("bundles"):
            actual = recipe_fields(checks, bundles[0], bundles[0].get("team"), checks.get("scope"))
        match = expected is not None and actual == expected
        counts["complete"] += match
        status = "hash verificato" if verified else linux.get("why", "ricevuta assente")
        if verified and actual is None:
            status = linux.get("why", "struttura non leggibile")
        rows.append({**package_record(source, item), "status": status, "air": expected, "linux": actual, "match": match})
    return {"summary": dict(counts), "packages": rows}


def compare(sample, receipts):
    counts = Counter(expected=len(sample), verified=0, exact=0, structural=0)
    rows = []
    for source, air, item in sample:
        linux = receipts.get(item["key"], {})
        row = package_record(source, item)
        if not same_asset(linux, item):
            rows.append({**row, "status": linux.get("why", "ricevuta assente")})
            continue
        counts["verified"] += 1
        differences = {}
        # Some Air runs recorded the only bundle at checks.*, along with
        # bundle_checks. Project the first bundle's fields for that format.
        checks = linux["checks"]
        bundle_checks = checks.get("bundle_checks", [])
        projected = {**(bundle_checks[0] if len(bundle_checks) == 1 else {}), **checks}
        fields = {key: air[key] for key in ("id", "url", "sha256", "bytes", "checks", "static_pass", "stop")
                  if key in air}
        observed = {**linux, "checks": projected}
        for key, value in fields.items():
            field_diff(value, observed.get(key, MISSING), key, differences)
        counts["exact"] += not differences
        structural_fields = {"bundles", "bundle_checks", "identity", "archs", "nested_archives", "archive_entries"}
        structural_air = {key: value for key, value in air["checks"].items() if key in structural_fields}
        if "bundle_checks" in structural_air:
            structural_air["bundle_checks"] = [
                {key: value for key, value in entry.items() if key in {"bundle", "identity", "archs"}}
                for entry in structural_air["bundle_checks"]
            ]
        structural_diff = {}
        field_diff(structural_air, projected, "checks", structural_diff)
        counts["structural"] += bool(structural_air) and not structural_diff
        rows.append({**row, "status": "hash verificato", "differences": differences, "structural_differences": structural_diff})
    return {"summary": dict(counts), "packages": rows}


def compare_standard(receipts):
    """Compare the second receipt format wherever the release bytes match."""
    source = REPO / "docs/verification/standard-installabile/lettura-mac.json"
    standard = json.loads(source.read_text())
    by_asset = {(row["asset"], row["sha256"]): row for row in standard.values()}
    rows = []
    for linux in receipts.values():
        if not linux.get("hash_verified"):
            continue
        air = by_asset.get((linux["asset"], linux["sha256"]))
        if air is None:
            continue
        # The input may identify the same asset with a different collection ID.
        fields = {key: value for key, value in air.items() if key not in {"id", "at"}}
        differences = {}
        field_diff(fields, linux, "referto", differences)
        rows.append({"id": air["id"], "asset": air["asset"], "sha256": air["sha256"],
                     "differences": differences})
    return {"summary": {"verified": len(rows), "exact": sum(not row["differences"] for row in rows)},
            "packages": sorted(rows, key=lambda row: row["id"])}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--limit", type=int, default=75)
    parser.add_argument("--recipe-only", action="store_true", help="usa solo le ricevute Air complete per la ricetta di copia")
    parser.add_argument("--standard", action="store_true", help="confronta il referto dello standard a parità di asset e hash")
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--elenco", type=Path)
    modes.add_argument("--esiti", type=Path)
    args = parser.parse_args()
    sample = air_sample(None if args.recipe_only else args.limit)
    if args.recipe_only:
        sample = [entry for entry in sample if air_recipe(entry[1])][:args.limit]
    if args.elenco:
        args.elenco.write_text(json.dumps([row for _, _, row in sample], ensure_ascii=False, indent=1) + "\n")
    else:
        receipts = json.loads(args.esiti.read_text())
        if args.standard:
            results = compare_standard(receipts)
        else:
            results = (compare_recipes if args.recipe_only else compare)(sample, receipts)
        print(json.dumps(results, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
