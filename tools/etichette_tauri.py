"""Put the agent-control badge in the Tauri pages, from `crates/core/curated.json`.

The pages come from Regia's Doop generator, which knows one `{kind, source}` per app and writes the badge in three places:
the card (`<div class="badges">`), the row of the list view and the "Agent control" section of the detail page. This step
runs after it (`export_tauri_proof.py` calls it) and can run alone on the committed pages:

    PYTHONDONTWRITEBYTECODE=1 python3 tools/etichette_tauri.py            # rewrite it.html, en.html, index.html
    PYTHONDONTWRITEBYTECODE=1 python3 tools/etichette_tauri.py --check    # fail if a page is out of date

The rule is `etichette_agente.py` (official MCP, community MCP from 5 stars with its licence, CLI, API, none found). On a
card and in a row a community MCP uses the short wording, so the licence still fits next to the platform icons; its full
wording is the tooltip, and the detail page shows it in full. An app whose only MCP is a community one below 5 stars has no
label: its card and row show none, and its detail page has no "Agent control" section.
"""

import json
import re
import sys
from html import escape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import dettagli_a_parte
from etichette_agente import agent_label

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "crates" / "core" / "curated.json"
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"

# What Doop wrote for the control: a link with the best kind, or "not verified yet". The new badge has the same shape.
BADGE = r'(?:<a class="bdg(?: acc)?"[^>]*data-doop-action="url:[^"]*">[^<]*</a>|<span class="bdg ">(?:Controllo da verificare|Control unverified)</span>)'
FAVORITE = 'data-favorite-app="'  # a card names its app here, just before its badges
CARD = re.compile(r'(?P<lead><div class="badges">)(?P<body>(?:(?!</div>).)*)(?P<end></div>)', re.S)
ROW = re.compile(
    r'(?P<lead><div class="[^"]*catalog-row[^"]*" data-app="(?P<id>[^"]+)"(?:(?!data-app=").)*?<div class="dim">[^<]*</div><div>)'
    rf"(?P<badge>{BADGE})?(?P<end></div>)",
    re.S,
)
HEADING = {"it": "Controllo con un agente", "en": "Agent control"}
DETAIL = re.compile(
    r'(?P<lead><template id="app-detail-(?P<id>[^"]+)">(?:(?!</template>).)*?<div class="deets">\n    )'
    rf'(?:<div class="card"><div class="h">(?:Controllo con un agente|Agent control)</div><div>(?P<badge>{BADGE})</div></div>(?P<gap>\s*))?',
    re.S,
)


def badge(label, language, *, full=False):
    """The anchor for one label, `full` for the detail page."""
    url = escape(label["source"])
    accent = "bdg" if label["kind"] == "none" else "bdg acc"
    text, title = label["text"][language], ""
    if "card_text" in label and not full:
        text, title = label["card_text"][language], f' title="{escape(label["text"][language])}"'
    return (
        f'<a class="{accent}" href="{url}" target="_blank" rel="noopener noreferrer" data-agent-label="{label["kind"]}"{title} '
        f'data-doop-on="click" data-doop-action="url:{url}">{escape(text)}</a>'
    )


def card_app_id(page, position):
    start = page.rindex(FAVORITE, 0, position) + len(FAVORITE)
    return page[start : page.index('"', start)]


def apply(page, agents, language):
    """The page with the agent badge of every card, row and detail page rebuilt from `agents` ({app id: entries})."""

    def card(match):
        app_id = card_app_id(page, match.start())
        if app_id not in agents:  # an entry of the AI section (#115): its badge is the type of entry, drawn by Doop
            return match[0]
        body, label = match["body"], agent_label(agents[app_id])
        old = re.findall(BADGE, body)
        assert len(old) <= 1, f"{app_id}: {len(old)} agent badges on the card"
        new = badge(label, language) if label else ""
        if old:
            body = body.replace(old[0], new, 1)
        elif new:
            first = body.index("</span>") + len("</span>")
            body = body[:first] + new + body[first:]
        return match["lead"] + body + match["end"]

    def row(match):
        if match["id"] not in agents:
            return match[0]
        label = agent_label(agents[match["id"]])
        return match["lead"] + (badge(label, language) if label else "") + match["end"]

    def detail(match):
        if match["id"] not in agents:
            return match[0]
        label = agent_label(agents[match["id"]])
        if label is None:
            return match["lead"]
        section = f'<div class="card"><div class="h">{HEADING[language]}</div><div>{badge(label, language, full=True)}</div></div>'
        return match["lead"] + section + (match["gap"] if match["gap"] is not None else "\n    ")

    return DETAIL.sub(detail, ROW.sub(row, CARD.sub(card, page)))


def agents_from_catalog():
    return {app["id"]: app["agent"] for app in json.loads(CATALOG.read_text(encoding="utf-8"))}


def main(argv):
    agents = agents_from_catalog()
    stale = []
    for language in ("it", "en"):
        path = FRONTEND / f"{language}.html"
        page = dettagli_a_parte.leggi(path)
        updated = apply(page, agents, language)
        if updated != page:
            stale.append(path.name)
            if "--check" not in argv:
                dettagli_a_parte.scrivi(path, updated)
    if "--check" not in argv:
        (FRONTEND / "index.html").write_text((FRONTEND / "it.html").read_text(encoding="utf-8"), encoding="utf-8")
    print(json.dumps({"stale" if "--check" in argv else "rewritten": stale, "cards": len(agents)}))
    return 1 if stale and "--check" in argv else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
