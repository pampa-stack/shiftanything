"""What a catalog card says about how an AI agent can control an app: the same rule in Rust (`crates/core/src/agent_control.rs`),
in the catalog MCP server and in the Tauri pages. No dependencies, because the launcher ships this file next to `mcp_catalogo.py`.

An official MCP shows `MCP available`. An MCP from someone else shows `Community MCP`, with its stars and its licence, only
from 5 stars; below that the entry stays in the catalog and gives no label. After it come CLI and API.
"""

MIN_COMMUNITY_STARS = 5
TEXT = {
    "mcp": {"it": "MCP disponibile", "en": "MCP available"},
    "community": {"it": "MCP della community", "en": "Community MCP"},
    "community_short": {"it": "MCP community", "en": "Community MCP"},  # on a card, where the licence must still fit
    "cli": {"it": "Controllo CLI", "en": "CLI control"},
    "api": {"it": "Controllo API", "en": "API control"},
    "none": {"it": "Nessuna API, CLI o MCP trovata", "en": "No API, CLI or MCP found"},
    "license_missing": {"it": "licenza non indicata", "en": "License not stated"},
}


def entry_label(entry):
    """`mcp`, `community`, `cli`, `api` or None: a `none` entry, a community MCP below 5 stars, and one with no star count give none."""
    kind = entry["kind"]
    if kind in ("cli", "api"):
        return kind
    if kind == "mcp":
        if entry.get("official"):
            return "mcp"
        stars = entry.get("stars")
        return "community" if type(stars) is int and stars >= MIN_COMMUNITY_STARS else None
    return None


def licence_of(entry):
    """The licence to show, or None: GitHub's `NOASSERTION` means it could not name one, so it reads as not stated."""
    license = entry.get("license") or None
    return None if license is None or (license.isascii() and license.upper() == "NOASSERTION") else license


def community_text(entry, language, short=False):
    """`Community MCP · ★ 120 · GPL-3.0`; with no licence: `License not stated`. `short` is the card wording."""
    license = licence_of(entry) or TEXT["license_missing"][language]
    lead = TEXT["community_short" if short else "community"][language]
    return f"{lead} \u00b7 \u2605 {entry['stars']} \u00b7 {license}"


def agent_label(entries):
    """What a card shows for an app, or None when there is nothing to show (not checked, or only community MCPs below 5 stars).

    An official MCP, else the community MCP with most stars, else CLI, else API; `none` when checked and nothing was found.
    """
    if not entries:
        return None
    if entries[0]["kind"] == "none":
        return {"kind": "none", "text": TEXT["none"], "source": entries[0]["source"]}
    labelled = [(entry_label(entry), entry) for entry in entries]
    for wanted in ("mcp", "community", "cli", "api"):
        choices = [entry for label, entry in labelled if label == wanted]
        if not choices:
            continue
        if wanted != "community":
            return {"kind": wanted, "text": TEXT[wanted], "source": choices[0]["source"]}
        entry = max(choices, key=lambda e: e["stars"])  # max() keeps the first of equal stars, as Rust's best_label does
        return {
            "kind": "community_mcp",
            "text": {language: community_text(entry, language) for language in ("it", "en")},
            "card_text": {language: community_text(entry, language, short=True) for language in ("it", "en")},
            "stars": entry["stars"],
            "license": licence_of(entry),
            "source": entry["source"],
        }
    return None
