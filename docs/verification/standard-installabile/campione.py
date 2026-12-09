"""Controllo a campione: 10 app per sistema contro la pagina web della release (niente API).

Per ognuna: `releases/latest` porta al tag scritto negli esiti, e l'elenco dei file di quel tag
mostra quel nome con quello SHA-256. La scelta è stabile (ordine di sha256 di sistema e id).

    python3 docs/verification/standard-installabile/campione.py > docs/verification/standard-installabile/campione.md
"""
import hashlib
import html
import json
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
AGENT = {"User-Agent": "ShiftAnything-Catalog/1.0"}


def page(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=40) as response:
        return response.geturl(), response.read(8 << 20).decode("utf-8", "replace")


def main():
    results = json.loads((HERE / "esiti.json").read_text())
    cards = {c["id"]: c for c in json.loads((ROOT / "crates/core/curated.json").read_text())}
    print(f"# Campione contro le pagine delle release ({results['date']})\n")
    for system, rows in results["systems"].items():
        passing = [i for i, r in rows.items() if r["passes"]]
        # Prima chi ha il tasto, poi gli altri.
        passing.sort(key=lambda i: (not rows[i].get("offered"), hashlib.sha256(f"{system}/{i}".encode()).hexdigest()))
        print(f"## {system}\n")
        good = 0
        for app_id in passing[:10]:
            row, repo = rows[app_id], cards[app_id]["repo"].rstrip("/")
            tag = urllib.parse.quote(row["tag"], safe="")
            try:
                latest = urllib.parse.unquote(page(f"{repo}/releases/latest")[0].rsplit("/tag/", 1)[-1])
                text = html.unescape(page(f"{repo}/releases/expanded_assets/{tag}")[1])
                listed = f"/{urllib.parse.quote(row['asset'], safe='+')}\"" in text or f"/{row['asset']}\"" in text
                hashed = f"sha256:{row['sha256']}" in text
                ok = latest == row["tag"] and listed and hashed
                detail = f"ultima={latest == row['tag']}, file={listed}, hash={hashed}"
            except OSError as why:
                ok, detail = False, f"pagina non letta: {why}"
            good += ok
            button = "tasto" if row.get("offered") else "senza tasto"
            print(f"- {'OK' if ok else 'NO'} `{app_id}` ({button}): [{row['tag']}]({repo}/releases/tag/{tag}) `{row['asset']}` — {detail}")
        print(f"\n{good} su {len(passing[:10])} coincidono.\n")


if __name__ == "__main__":
    main()
