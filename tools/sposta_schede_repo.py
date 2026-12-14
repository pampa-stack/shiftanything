"""Le schede della sezione App senza «Installa» su nessun sistema passano al feed Repo (#642).

Per ogni scheda di `curated.json` che non ha «Installa» su macOS arm64, Linux x64 né Windows x64
(`installabili_sistema.py`) e il cui repository è la radice di un progetto GitHub:

1. scrive la riga (anche per le schede che il catalogo dell'app deve tenere, vedi sotto) in `data/repo/spostate-da-app.jsonl`, nello stesso formato di `data/repo/repo-verificati.jsonl`
   (descrizione italiana e inglese della scheda riusate; pubblico generico dalla categoria; linguaggio e ultimo
   aggiornamento dalla lettura di GitHub, salvata in `data/repo/spostate-github.json`);
2. toglie la scheda da `curated.json`, salvo quelle che altre parti citano per id (confronti, kit e domande di SH*FTER,
   spiegazioni di Explain, `ee/sorgenti.json`, fonti note dello schema agenti): quelle restano nel catalogo dell'app, la sezione App non le mostra
   (filtro per sistema) e il feed Repo le elenca;
3. toglie dalle tre pagine (`it.html`, `en.html`, `index.html`) la scheda, la riga della tabella, la finestra del
   dettaglio e la voce dell'elenco, e il logo locale che nessun'altra scheda usa.

Lo script è idempotente: una scheda già spostata non c'è più in `curated.json` e non si rifà. Una scheda il cui
repository non è su GitHub (il feed Repo non la può descrivere) resta dov'è e lo script la riporta.

    python3 tools/sposta_schede_repo.py --dry-run     # numeri e schede che restano
    python3 tools/sposta_schede_repo.py               # sposta
    python3 tools/sposta_schede_repo.py --check       # fallisce se una scheda senza «Installa» è ancora in App
"""

import argparse
import json
import re
import subprocess
import sys
from datetime import date
from pathlib import Path

import catalogo_repo
import dettagli_a_parte
import installabili_sistema as installabili

ROOT = installabili.ROOT
FRONTEND = installabili.APP / "frontend"
PAGES = ("it.html", "en.html", "index.html")
OUTPUT = ROOT / "data" / "repo" / "spostate-da-app.jsonl"
AUTO = installabili.APP / "auto-checked-platforms.json"
KNOWN_SOURCES = ROOT / "tools" / "tests" / "fixtures" / "agent" / "sources-v1.json"
GITHUB = ROOT / "data" / "repo" / "spostate-github.json"
FONTE = "catalogo-app"
OTHER_LANGUAGE = "Other"
LABELS = {
    "ufficio": ("Ufficio e PDF", "Office and PDF"), "foto": ("Foto e immagini", "Photo and images"),
    "design": ("Design e 3D", "Design and 3D"), "video": ("Audio, video e animazione", "Audio, video and animation"),
    "voce": ("Voce e riunioni", "Voice and meetings"), "comm": ("Comunicazione", "Communication"),
    "sviluppo": ("Coding e agenti", "Coding and agents"), "re": ("Reverse engineering", "Reverse engineering"),
    "agenti": ("Assistenti AI", "AI assistants"), "sic": ("Sicurezza difensiva", "Defensive security"),
    "infra": ("Monitoraggio", "Monitoring"), "sistema": ("Sistema e file", "System and files"),
    "rete": ("Rete", "Networking"), "vpn": ("VPN e accesso remoto", "VPN and remote access"),
    "dati": ("Dati e analisi", "Data and analytics"), "backup": ("Backup e ripristino", "Backup and recovery"),
    "contabilita": ("Contabilità e fatture", "Accounting and invoicing"), "crm": ("CRM e gestionali", "CRM and ERP"),
    "marketing": ("Marketing e campagne", "Marketing and campaigns"), "ecommerce": ("E-commerce", "E-commerce"),
    "progetti": ("Progetti e attività", "Projects and tasks"), "note": ("Note e wiki", "Notes and wikis"),
    "architettura": ("Architettura, CAD e BIM", "Architecture, CAD and BIM"), "gis": ("Cartografia e GIS", "Mapping and GIS"),
    "accessibilita": ("Accessibilità e lettura", "Accessibility and reading"), "didattica": ("Didattica e scienza", "Education and science"),
}


def needed_ids(cards):
    """Le schede che altre parti del catalogo citano per id: i confronti, i kit e le domande di SH*FTER (`functions` della
    scheda), le spiegazioni di Explain e le sorgenti di `ee/sorgenti.json`. Una scheda così resta nel catalogo dell'app
    (SH*FTER e Explain continuano a funzionare), la sezione App non la mostra e il feed Repo la elenca."""
    ids = {path.stem for path in (ROOT / "ee" / "spiegazioni").glob("*.json")}
    ids |= set(json.loads((ROOT / "ee" / "sorgenti.json").read_text(encoding="utf-8")))
    # Le 170 fonti note dello schema agenti: il test `test_the_170_known_sources_are_still_there` le cerca nelle schede del catalogo.
    ids |= {row[0] for row in json.loads(KNOWN_SOURCES.read_text(encoding="utf-8"))["sources"]}
    ids |= {card["id"] for card in cards if any((card.get("functions") or {}).get(key) for key in ("compare", "kit", "find"))}
    # Un'app provata su un sistema resta provata anche se oggi il feed delle release non le dà un pacchetto lì: `verified-platforms.json`
    # e `catalogo_remoto.py check` pretendono la sua scheda.
    verified = json.loads((installabili.APP / "verified-platforms.json").read_text(encoding="utf-8"))
    ids |= {app for architectures in verified.values() for apps in architectures.values() for app in apps}
    return ids


def moved(cards, offered):
    """(da togliere dal catalogo, da tenere nascoste in App e mettere nel feed, senza repository GitHub): schede senza
    «Installa» su nessun sistema."""
    elsewhere = installabili.anywhere(offered)
    without = [card for card in cards if card["id"] not in elsewhere]
    github = [card for card in without if catalogo_repo.REPO.fullmatch(card["repo"])]
    needed = needed_ids(cards)
    return ([card for card in github if card["id"] not in needed], [card for card in github if card["id"] in needed],
            [card for card in without if not catalogo_repo.REPO.fullmatch(card["repo"])])


def in_the_feed_already():
    """I repository che `repo-verificati.jsonl` ha già: il feed Repo non accetta due righe diverse per lo stesso repository."""
    path = ROOT / "data" / "repo" / "repo-verificati.jsonl"
    return {json.loads(line)["repo"].lower().rstrip("/") for line in path.read_text(encoding="utf-8").splitlines() if line.strip()}


def repo_path(card):
    return card["repo"].removeprefix("https://github.com/")


def fetch_github(paths):
    """{owner/nome: {language, pushed}} dalla GraphQL di GitHub, 50 repository per richiesta."""
    found = {}
    for start in range(0, len(paths), 50):
        batch = paths[start:start + 50]
        body = " ".join(
            f'r{index}: repository(owner:{json.dumps(path.split("/")[0])}, name:{json.dumps(path.split("/")[1])})'
            "{primaryLanguage{name} pushedAt}" for index, path in enumerate(batch))
        done = subprocess.run(["gh", "api", "graphql", "-f", f"query=query{{{body}}}"], capture_output=True, text=True)
        data = json.loads(done.stdout or "{}").get("data") or {}
        if not data:
            raise SystemExit(f"lettura GitHub non riuscita: {(done.stderr or done.stdout)[:300]}")
        for index, path in enumerate(batch):
            node = data.get(f"r{index}") or {}
            found[path] = {"language": (node.get("primaryLanguage") or {}).get("name"), "pushed": (node.get("pushedAt") or "")[:10] or None}
    return found


def row(card, github):
    category = card["category"]
    it, en = LABELS[category]
    path = repo_path(card)
    stars = (card.get("stars") or {}).get("count")
    return {
        "audience": {"en": f"For people working on: {en}.", "it": f"Per chi si occupa di: {it}."},
        "category": category,
        "description": {"en": card["description"]["en"], "it": card["description"]["it"]},
        "fonte": FONTE,
        "id_fonte": path,
        "language": github.get("language") or OTHER_LANGUAGE,
        "licenza": card["license"] if len(card["license"]) <= 80 else card["license"][:77] + "...",
        "nome": card["name"],
        "repo": card["repo"],
        "stelle": stars if isinstance(stars, int) else 0,
        "updated": github.get("pushed"),
    }


def span(text, start_mark, end_mark, app, label):
    """(inizio, fine) del pezzo che comincia a `start_mark` e finisce con la prima `end_mark` dopo; dentro non c'è un'altra app."""
    start = text.find(start_mark)
    assert start >= 0 and text.find(start_mark, start + 1) == -1, f"{app}: {label} non trovata una sola volta nella pagina"
    end = text.find(end_mark, start)
    assert end >= 0, f"{app}: fine della {label} non trovata"
    end += len(end_mark)
    assert text.count('data-app="', start, end) == (0 if label == "dettaglio" else 1), f"{app}: la {label} contiene un'altra app"
    return start, end


def strip_page(text, ids):
    """La pagina senza le schede di `ids`: la scheda, la riga della tabella, la finestra del dettaglio.
    Il pannello Explain (con il suo elenco JSON) lo rifà `sezioni_tauri.py` dalle schede che restano."""
    spans = []
    for app in ids:
        spans += [span(text, f'<div class="cell" data-app="{app}"', "\n</div>\n", app, "scheda"),
                  span(text, f'<div class="table-row catalog-row" data-app="{app}"', "\n</div>", app, "riga"),
                  span(text, f'<template id="app-detail-{app}">', "</template>", app, "dettaglio")]
    spans.sort()
    assert all(before[1] <= after[0] for before, after in zip(spans, spans[1:])), "due pezzi da togliere si sovrappongono"
    pieces, cursor = [], 0
    for start, end in spans:
        pieces.append(text[cursor:start])
        cursor = end
    pieces.append(text[cursor:])
    return "".join(pieces)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    cards = json.loads(installabili.CURATED.read_text(encoding="utf-8"))
    go, hidden, stay = moved(cards, installabili.committed_sets())
    listed = {json.loads(line)["repo"].lower() for line in OUTPUT.read_text(encoding="utf-8").splitlines() if line.strip()} if OUTPUT.exists() else set()
    already = in_the_feed_already()
    unlisted = [card["id"] for card in go + hidden if card["repo"].lower() not in listed and card["repo"].lower().rstrip("/") not in already]
    back = catalogo_repo.shown_repos(cards)
    stale_rows = sorted(repo for repo in listed if repo.rstrip("/") in back)
    report = {"righe_di_schede_tornate_in_app": stale_rows, "da_togliere_dal_catalogo": len(go), "nascoste_in_app_e_nel_feed_repo": len(hidden), "senza_riga_nel_feed": unlisted,
              "senza_repository_github": [card["id"] for card in stay]}
    if args.check:
        print(json.dumps(report))
        return 1 if go or unlisted or stale_rows else 0
    if args.dry_run:
        print(json.dumps(report, ensure_ascii=False))
        return 0
    cache = json.loads(GITHUB.read_text(encoding="utf-8")) if GITHUB.exists() else {}
    missing = [repo_path(card) for card in go + hidden if repo_path(card) not in cache]
    if missing:
        cache.update(fetch_github(missing))
        GITHUB.write_text(json.dumps(cache, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    rows = [row(card, cache.get(repo_path(card), {})) for card in go + hidden if card["repo"].lower().rstrip("/") not in already]
    previous = [json.loads(line) for line in OUTPUT.read_text(encoding="utf-8").splitlines() if line.strip()] if OUTPUT.exists() else []
    # Una scheda spostata che una release più nuova ha riportato in App (di nuovo con «Installa») non ha più la riga: la mostra App.
    back = catalogo_repo.shown_repos(cards)
    previous = [entry for entry in previous if entry["repo"].lower().rstrip("/") not in back]
    known = {entry["repo"].lower() for entry in rows}
    rows = [entry for entry in previous if entry["repo"].lower() not in known] + rows
    rows.sort(key=lambda entry: (-entry["stelle"], entry["repo"].lower()))
    OUTPUT.write_text("".join(json.dumps(entry, ensure_ascii=False, sort_keys=True) + "\n" for entry in rows), encoding="utf-8")
    gone = {card["id"] for card in go}
    for name in PAGES[:2]:
        path = FRONTEND / name
        dettagli_a_parte.scrivi(path, strip_page(dettagli_a_parte.leggi(path), sorted(gone)))
    keep = [card for card in cards if card["id"] not in gone]
    installabili.CURATED.write_text(json.dumps(keep, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    # I controlli automatici di una scheda che non c'è più non servono a nessuno (e `catalogo_remoto.py check` li rifiuta).
    checks = json.loads(AUTO.read_text(encoding="utf-8"))
    for architectures in checks.values():
        for entries in architectures.values():
            for app in [app for app in entries if app in gone]:
                del entries[app]
    AUTO.write_text(json.dumps(checks, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    # I file di SH*FTER, dei kit e di Trova app e il pannello Explain si rifanno dalle schede che restano.
    import funzioni_catalogo
    import sezioni_tauri
    funzioni_catalogo.main(["genera"])
    sezioni_tauri.main([])
    for name in PAGES[:2]:
        left = [app for app in gone if re.search(rf'data-app="{re.escape(app)}"|data-app-detail="{re.escape(app)}"|app-detail-{re.escape(app)}"', dettagli_a_parte.leggi(FRONTEND / name))]
        assert not left, f"{name}: restano riferimenti a {left[:5]}"
    print(json.dumps({**report, "schede_nel_catalogo_ora": len(keep), "righe_nel_feed": len(rows)}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
