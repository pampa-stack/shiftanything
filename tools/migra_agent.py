"""Move `agent` in crates/core/curated.json from {kind, source} to the list form.

Old shape: {"kind": "api|cli|mcp|unknown", "source": URL or null}.
New shape: see docs/agent-control/schema.json. `unknown` becomes [] (not checked yet);
a known kind becomes one entry carrying the old source. The old format had no date, no
access type and no official flag, so a migrated entry gets the app's `review.date`,
`auth: "unknown"`, `migrated: true`, and `official` from a rule on URLs (not a check).

    python3 tools/migra_agent.py                       # dry run on crates/core/curated.json
    python3 tools/migra_agent.py --write
    python3 tools/migra_agent.py --verify OLD.json NEW.json
"""

import argparse
import json
import os
import sys
import tempfile
from pathlib import Path
from urllib.parse import urlparse

sys.path.insert(0, str(Path(__file__).resolve().parent))
import agente_schema as schema

CATALOG = schema.ROOT / "crates" / "core" / "curated.json"
GENERIC_HOSTS = {"github.com", "gitlab.com", "github.io", "codeberg.org", "sourceforge.net"}


def host(url):
    return (urlparse(url or "").hostname or "").lower().removeprefix("www.")


def org(url):
    parts = urlparse(url or "").path.strip("/").split("/")
    return parts[0].lower() if parts and parts[0] else ""


def official_guess(source, repo, website):
    """True when the source is in the app's repository or organisation, or on its own site."""
    source_host, repo_host, site_host = host(source), host(repo), host(website)
    if repo and source.lower().startswith(repo.lower().rstrip("/") + "/"):
        return True
    if source_host in GENERIC_HOSTS and source_host == repo_host and org(source) == org(repo):
        return True
    if site_host and site_host not in GENERIC_HOSTS and source_host:
        return source_host == site_host or source_host.endswith("." + site_host) or site_host.endswith("." + source_host)
    return False


def migrate_app(app):
    agent = app["agent"]
    if isinstance(agent, list):
        return agent
    if agent["kind"] == "unknown":
        if agent.get("source"):
            raise ValueError(f"{app['id']}: unknown kind with a source; refusing to drop it")
        return []
    if not agent.get("source"):
        raise ValueError(f"{app['id']}: kind {agent['kind']} without a source")
    return [
        {
            "kind": agent["kind"],
            "official": official_guess(agent["source"], app.get("repo", ""), app.get("website", "")),
            "source": agent["source"],
            "verified_at": app["review"]["date"],
            "auth": "unknown",
            "migrated": True,
        }
    ]


def migrate(apps):
    return [{**app, "agent": migrate_app(app)} for app in apps]


def verify(old, new):
    """Problems found comparing the old catalog with the migrated one; empty when sound."""
    problems = []
    if [a["id"] for a in old] != [a["id"] for a in new]:
        return ["the app ids or their order changed"]
    for before, after in zip(old, new):
        if {k: v for k, v in before.items() if k != "agent"} != {k: v for k, v in after.items() if k != "agent"}:
            problems.append(f"{before['id']}: something other than agent changed")
        agent = before["agent"]
        if isinstance(agent, list):
            if agent != after["agent"]:
                problems.append(f"{before['id']}: an already migrated agent changed")
        elif agent["kind"] == "unknown":
            if after["agent"] != []:
                problems.append(f"{before['id']}: unknown must become []")
        else:
            hit = [e for e in after["agent"] if e["kind"] == agent["kind"] and e["source"] == agent["source"] and e.get("migrated")]
            if len(hit) != 1 or len(after["agent"]) != 1:
                problems.append(f"{before['id']}: the old {agent['kind']} source {agent['source']} is not carried over")
    for app_id, found in schema.validate_catalog(new).items():
        problems.extend(f"{app_id}: {line}" for line in found)
    return problems


def dump(apps):
    return json.dumps(apps, indent=2, ensure_ascii=False) + "\n"


def write_atomic(path, text):
    handle, name = tempfile.mkstemp(dir=path.parent, prefix=path.name, suffix=".tmp")
    try:
        with os.fdopen(handle, "w", encoding="utf-8") as out:
            out.write(text)
        os.replace(name, path)
    except BaseException:
        os.unlink(name)
        raise


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--catalog", type=Path, default=CATALOG)
    parser.add_argument("--write", action="store_true", help="rewrite the catalog (only `agent` changes)")
    parser.add_argument("--verify", nargs=2, metavar=("OLD", "NEW"), type=Path)
    args = parser.parse_args(argv)
    if args.verify:
        old, new = (json.loads(p.read_text(encoding="utf-8")) for p in args.verify)
        problems = verify(old, new)
        for line in problems:
            print("PROBLEM", line)
        print(json.dumps(schema.counts(new)))
        return 1 if problems else 0
    old = json.loads(args.catalog.read_text(encoding="utf-8"))
    new = migrate(old)
    problems = verify(old, new)
    for line in problems:
        print("PROBLEM", line)
    print(json.dumps(schema.counts(new)))
    if problems:
        return 1
    if args.write:
        write_atomic(args.catalog, dump(new))
        print(f"wrote {args.catalog}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
