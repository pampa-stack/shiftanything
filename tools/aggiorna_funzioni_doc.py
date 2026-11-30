"""Funzioni dalle pagine ufficiali, proposte per la scheda (#210).

La documentazione ufficiale e' la fonte delle funzioni. Context7 e DeepWiki
servono solo a trovare pagine: i loro testi non diventano mai funzioni.

    python3 tools/aggiorna_funzioni_doc.py --app ollama --output ricevute/
    python3 tools/aggiorna_funzioni_doc.py --report snapshot/release-report.json

Senza `--app` rilegge le app con pagina cambiata nel report della sentinella
(`doc_changes` di `tools/aggiorna_release.py`); senza report, tutte le app
con una fonte ufficiale in scheda. Non scrive mai nel catalogo: le funzioni
nuove escono come proposte `unverified` con link e data, quelle non piu'
trovate escono come segnalazioni. La scheda cambia solo con una PR.
"""

import argparse
import hashlib
import json
import re
import sys
from datetime import UTC, datetime
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import quote, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener

ROOT = Path(__file__).resolve().parents[1]
MAX_BYTES = 3 * 1024 * 1024
GITHUB_REPO = re.compile(r"https://github\.com/([\w.-]+/[\w.-]+)/?")
# Parole da sviluppo/build: un titolo con queste parole non e' una funzione utente.
DEV_WORDS = re.compile(
    r"\b(install\w*|build\w*|compil\w*|test\w*|debug\w*|docker|npm|pip|cargo|"
    r"developer\w*|contribut\w*|architecture|internals?|api|sdk|examples?|"
    r"nightly|runtime|error handling|timestamps?)\b", re.I)
BAD_SECTION = re.compile(
    r"\b(download|install|api|build|table of contents|links?|development|contribut|"
    r"license|licensing|nightly|quick ?start|get(ting)? started|requirements|deploy|"
    r"integrations?|community|libraries|showcase|models?|coding|assistant|chat with)\b", re.I)
PRESS = re.compile(r"(^\W*[“\"]|\s-\s?(ZDNET|TechRadar|PCMag|The Verge)\b)", re.I)
HTTP_METHOD = re.compile(r"^(GET|POST|PUT|DELETE|PATCH)\s+/", re.I)
STOP = {"the", "a", "an", "and", "or", "of", "to", "in", "on", "for", "with", "your", "you"}


class SameOriginRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        dst = urlsplit(newurl)
        if dst.scheme != "https" or dst.netloc != urlsplit(req.full_url).netloc:
            raise ValueError("Redirect verso una fonte diversa")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def fetch_text(url, maximum=MAX_BYTES):
    request = Request(url, headers={"User-Agent": "ShiftAnything-Catalog/1.0"})
    with build_opener(SameOriginRedirect()).open(request, timeout=20) as res:
        payload = res.read(maximum + 1)
        if len(payload) > maximum:
            raise ValueError(f"Risposta troppo grande: {url}")
        return payload.decode("utf-8", errors="replace")


def fetch_json(url):
    return json.loads(fetch_text(url))


FEATURE_HEADING = re.compile(
    r"\b(features?|functionalit|capabilit|what .+ does|cosa fa|funzionalit|key .+|highlights?)\b", re.I)
GENERIC = re.compile(
    r"^(every .+|home|about|download|install|documentation|docs|guide|overview|"
    r"getting started|introduction|contents?|menu|navigation|community|support|blog|news)$", re.I)
DOWNLOADY = re.compile(
    r"(\.(appimage|dmg|pkg|deb|rpm|zip|tar|gz|xz|exe|msi|flatpak|snap)\b|"
    r"\b(x86[-_ ]?64|aarch64|arm64|amd64|64-bit|32-bit)\b|"
    r"\b(download|package|distro|installer|portable|checksum|sha256|mirror)\b|"
    r"\d+\.\d+\.\d+)", re.I)


class TextOnly(HTMLParser):
    """Testo visibile con sezione corrente: [(titolo_sezione, voce_elenco)]."""

    SKIP = {"script", "style", "nav", "footer", "header", "table"}

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.depth, self.section, self.items, self.buf = 0, "", [], []

    def handle_starttag(self, tag, attrs):
        if tag in self.SKIP:
            self.depth += 1
        if tag in ("h2", "h3", "li") and not self.depth:
            self.buf = []

    def handle_endtag(self, tag):
        if tag in self.SKIP and self.depth:
            self.depth -= 1
        if self.depth:
            return
        text = " ".join("".join(self.buf).split())
        if tag in ("h2", "h3") and text:
            self.section = text
        elif tag == "li" and text:
            self.items.append((self.section, text))

    def handle_data(self, data):
        if not self.depth:
            self.buf.append(data)


def page_candidates(text):
    """[(sezione, voce)] da Markdown o HTML: la sezione decide se la voce e' una funzione."""
    if "<html" in text[:500].lower() or "<body" in text[:500].lower():
        parser = TextOnly()
        parser.feed(text)
        return parser.items
    items, section = [], ""
    for line in text.splitlines():
        if m := re.match(r"^#{2,3}\s+(.+)$", line):
            section = m.group(1).strip()
        elif m := re.match(r"^\s*[-*]\s+(.+)$", line):
            items.append((section, m.group(1).strip()))
    return items


def slug(name):
    words = [w for w in re.split(r"[^a-z0-9]+", name.lower()) if w and w not in STOP]
    return "-".join(words[:6])


def is_user_function(name):
    if not (3 <= len(name) <= 80) or DEV_WORDS.search(name) or DOWNLOADY.search(name):
        return False
    if GENERIC.match(name) or PRESS.search(name) or HTTP_METHOD.match(name):
        return False
    # Testo incollato senza spazi (tabelle HTML schiacciate): una parola lunghissima lo tradisce.
    if any(len(w) > 28 for w in name.split()):
        return False
    # Notizie, promo e frasi spezzate non sono funzioni: date, anni, minuscola iniziale, pronomi.
    if re.search(r"\b(19|20)\d\d\b", name) or name[:1].islower():
        return False
    if re.match(r"(You|We|This|It|There)\b", name) or re.search(r"\bfree (nodes?|for)\b", name, re.I):
        return False
    # Integrazioni e descrizioni con trattino, esempi di markup, tutorial e supporto.
    if " - " in name or "==" in name or "@" in name or re.search(
            r"\b(tutorials?|support request|configuration options|code of conduct|known issues|"
            r"highlights?|channel|reference|many others)\b", name, re.I):
        return False
    # Nomi di persona nei crediti: due parole, entrambe maiuscole, nessun verbo.
    words = name.split()
    if len(words) == 2 and all(w[:1].isupper() for w in words):
        return False
    return bool(re.search(r"[a-z]", name, re.I))


def extract_functions(text, solo_features=False):
    """Funzioni utente candidate da UNA pagina ufficiale: {slug: nome}.

    Preferisce gli elenchi sotto titoli tipo Features: se la pagina ne ha,
    il resto (menu, download, navigazione) non entra. Altrimenti valgono
    solo le voci che passano i filtri anti-rumore.
    """
    pairs = page_candidates(text)
    # Sezioni Features se ci sono; altrimenti tutto tranne le sezioni che
    # non parlano all'utente (download, API, build, indici, licenze).
    featured = [(s, v) for s, v in pairs if FEATURE_HEADING.search(s or "")]
    if solo_features:
        pool = featured
    else:
        pool = featured if featured else [(s, v) for s, v in pairs if not BAD_SECTION.search(s or "")]
    found = {}
    for _section, raw in pool:
        name = re.sub(r"\[([^]]+)\]\([^)]*\)", r"\1", raw)
        name = re.sub(r"[*_`]", "", name).strip(" .:;-")
        name = re.sub(r"^\d+\.\s*", "", name)
        if len(name.split()) >= 2 and is_user_function(name) and (key := slug(name)):
            found.setdefault(key, name)
    return found


def _tokens(fid):
    return set(fid.split("-"))


def matches(fid, candidates):
    """Vero se la funzione di scheda e' tra le candidate (stesse parole, ordine libero)."""
    mine = _tokens(fid)
    def ok(other):
        theirs = _tokens(other)
        if mine == theirs:
            return True
        small, big = (mine, theirs) if len(mine) < len(theirs) else (theirs, mine)
        return len(small) >= 2 and small <= big and len(big) - len(small) <= 1
    return any(ok(other) for other in candidates)


def official_urls(app):
    """Pagine ufficiali per le funzioni: sito, README e fonti gia' in scheda.

    Le fonti `agent` sono documentazione per agenti/API e repo di terzi:
    non sono la voce dell'utente e restano fuori.
    """
    urls = []
    if app.get("website"):
        urls.append(app["website"])
    repo = GITHUB_REPO.fullmatch((app.get("repo") or "").rstrip("/"))
    if repo:
        urls.append(f"https://raw.githubusercontent.com/{repo.group(1)}/HEAD/README.md")
    for profile in (app.get("functions") or {}).get("compare") or []:
        for ev in (profile.get("evidence") or {}).values():
            if ev.get("source"):
                urls.append(ev["source"])
    clean = [u for u in dict.fromkeys(urls) if "/api/" not in u and "?" not in u]
    return clean


def context7_pages(app, fetch_json_fn=fetch_json):
    """Solo ricerca pagine: URL di documentazione suggeriti da Context7 (mai testo-funzione)."""
    repo = GITHUB_REPO.fullmatch((app.get("repo") or "").rstrip("/"))
    if not repo:
        return [], "non_github"
    try:
        data = fetch_json_fn(f"https://context7.com/api/v1/search?query={quote(app['name'])}")
    except (OSError, ValueError) as error:
        return [], f"context7_error:{type(error).__name__}"
    wanted = repo.group(1).lower()
    if not isinstance(data, dict):
        return [], "context7_bad_reply"
    for result in data.get("results") or []:
        if str(result.get("id", "")).lower().strip("/") == wanted:
            return [f"https://context7.com{result['id']}"], "found"
    return [], "not_found"


def deepwiki_pages(app, fetch_json_fn=None):
    """Solo ricerca pagine: titoli della wiki come indice. Il testo non diventa funzione."""
    repo = GITHUB_REPO.fullmatch((app.get("repo") or "").rstrip("/"))
    if not repo:
        return [], "non_github"
    payload = {"jsonrpc": "2.0", "id": 1, "method": "tools/call",
               "params": {"name": "read_wiki_structure", "arguments": {"repoName": repo.group(1)}}}
    try:
        req = Request("https://mcp.deepwiki.com/mcp", data=json.dumps(payload).encode(),
                      headers={"Content-Type": "application/json",
                               "Accept": "application/json, text/event-stream",
                               "User-Agent": "ShiftAnything-Catalog/1.0"})
        with build_opener(SameOriginRedirect()).open(req, timeout=30) as res:
            body = res.read(MAX_BYTES).decode("utf-8", errors="replace")
    except (OSError, ValueError) as error:
        return [], f"deepwiki_error:{type(error).__name__}"
    for line in body.splitlines():
        if line.startswith("data: "):
            try:
                text = json.loads(line[6:])["result"]["content"][0]["text"]
            except (KeyError, IndexError, ValueError):
                return [], "deepwiki_bad_reply"
            if "not found" in text.lower():
                return [], "not_indexed"
            pages = [ln.strip("- ").strip() for ln in text.splitlines() if ln.strip().startswith("-")]
            return pages, "found"
    return [], "deepwiki_bad_reply"


def scheda_functions(app):
    """Funzioni gia' in scheda: {slug: {state, source}} da tutte le evidenze compare."""
    out = {}
    for profile in (app.get("functions") or {}).get("compare") or []:
        for fid, ev in (profile.get("evidence") or {}).items():
            out.setdefault(fid, {"state": ev.get("state"), "source": ev.get("source")})
    return out


def confronta(app, found, as_of, aiuti):
    """Prima/dopo per una app. `found`: {slug: (nome, url_fonte)} dalle sole pagine ufficiali."""
    prima = scheda_functions(app)
    nuove = [{"id": fid, "name": name, "state": "unverified", "source": url,
              "found_on": as_of, "via": "official_docs"}
             for fid, (name, url) in sorted(found.items()) if not matches(fid, prima)]
    scomparse = [{"id": fid, "state": prima[fid]["state"], "source": prima[fid]["source"],
                  "note": "non trovata nelle pagine ufficiali rilette: segnalata, mai cancellata"}
                 for fid in sorted(prima) if not matches(fid, found) and prima[fid]["state"] == "supported"]
    return {"app": app["id"], "name": app["name"], "as_of": as_of,
            "aiuti_ricerca": aiuti,
            "prima": {"funzioni": len(prima),
                      "supported": sum(1 for v in prima.values() if v["state"] == "supported")},
            "dopo": {"candidate_trovate": len(found),
                     "invariate": sum(1 for fid in prima if matches(fid, found))},
            "nuove_proposte_unverified": nuove, "scomparse_segnalate": scomparse}


def run(catalog, selected, as_of, fetch_text_fn=fetch_text, fetch_json_fn=fetch_json,
        deepwiki_fn=deepwiki_pages, context7_fn=context7_pages):
    receipts, skipped = [], []
    for app in catalog:
        if selected and app["id"] not in selected:
            continue
        urls = official_urls(app)
        if not urls:
            skipped.append({"id": app["id"], "reason": "no_official_source"})
            continue
        found, fallite = {}, []
        texts = {}
        for url in urls:
            try:
                texts[url] = fetch_text_fn(url)
            except (OSError, ValueError):
                fallite.append(url)
        # Prima le sezioni Features di ogni pagina; se un'app non ne ha, solo
        # gli elenchi della sua pagina ufficiale principale (sito o README).
        for url, text in texts.items():
            for fid, name in extract_functions(text, solo_features=True).items():
                found.setdefault(fid, (name, url))
        if not found:
            # Ripiego rigoroso su tutte le pagine: solo voci corte da elenco
            # funzioni (<=7 parole, niente istruzioni passo-passo).
            for url, text in texts.items():
                for fid, name in extract_functions(text).items():
                    if len(name.split()) <= 7 and not re.search(r"\b(click|press|select|type|enter)\w*\b", name, re.I):
                        found.setdefault(fid, (name, url))
        if not found:
            skipped.append({"id": app["id"],
                            "reason": "page_fetch_failed" if fallite else "no_functions_extracted"})
            continue
        try:
            c7, c7_state = context7_fn(app, fetch_json_fn)
        except Exception as error:  # un aiuto guasto non ferma le ricevute
            c7, c7_state = [], f"context7_error:{type(error).__name__}"
        try:
            dw, dw_state = deepwiki_fn(app)
        except Exception as error:
            dw, dw_state = [], f"deepwiki_error:{type(error).__name__}"
        aiuti = {"context7": {"state": c7_state, "pages": c7},
                 "deepwiki": {"state": dw_state, "pages_count": len(dw)}}
        receipt = confronta(app, found, as_of, aiuti)
        # Tetto solo sulle proposte in ricevuta: il confronto usa tutte le candidate.
        troncate = max(0, len(receipt["nuove_proposte_unverified"]) - 40)
        receipt["nuove_proposte_unverified"] = receipt["nuove_proposte_unverified"][:40]
        receipt["candidate_troncate"] = troncate
        receipt["pagine_fallite"] = fallite
        if fallite:  # con pagine mancanti le scomparse non sono prove: solo avviso
            receipt["scomparse_segnalate"] = []
            receipt["scomparse_non_verificabili"] = len(confronta(app, found, as_of, aiuti)["scomparse_segnalate"])
        receipts.append(receipt)
    return {"schema": 1, "as_of": as_of, "receipts": receipts, "skipped": skipped}


def selected_from_report(path):
    """Aggancio sentinella: app da rileggere dal suo report (pagine cambiate)."""
    report = json.loads(Path(path).read_text(encoding="utf-8"))
    return {entry["id"] for entry in report.get("doc_changes") or []}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", type=Path, default=ROOT / "crates/core/curated.json")
    parser.add_argument("--report", type=Path, help="release-report.json della sentinella (aggancio)")
    parser.add_argument("--app", action="append", default=[], help="ID app, ripetibile")
    parser.add_argument("--as-of", default=datetime.now(UTC).date().isoformat())
    parser.add_argument("--output", type=Path, help="Cartella nuova per ricevute e proposte")
    args = parser.parse_args(argv)
    catalog = json.loads(args.catalog.read_text(encoding="utf-8"))
    known = {app["id"] for app in catalog}
    selected = set(args.app) or (selected_from_report(args.report) if args.report else set())
    if unknown := selected - known:
        parser.error(f"ID app inesistenti: {', '.join(sorted(unknown))}")
    result = run(catalog, selected, args.as_of)
    proposals = {r["app"]: r["nuove_proposte_unverified"] for r in result["receipts"]
                 if r["nuove_proposte_unverified"]}
    if args.output:
        if args.output.exists():
            parser.error(f"Destinazione gia' presente: {args.output}")
        args.output.mkdir(parents=True)
        (args.output / "ricevute-funzioni-doc.json").write_text(
            json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        (args.output / "proposte-funzioni-doc.json").write_text(
            json.dumps({"schema": 1, "as_of": args.as_of, "apps": proposals},
                       ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        lines = [f"# Ricevute funzioni da documentazione — {args.as_of}", ""]
        for r in result["receipts"]:
            lines += [f"## {r['name']} (`{r['app']}`)",
                      f"Prima: {r['prima']['funzioni']} funzioni in scheda "
                      f"({r['prima']['supported']} supported). "
                      f"Trovate nelle pagine ufficiali: {r['dopo']['candidate_trovate']}.",
                      f"Nuove proposte unverified: {len(r['nuove_proposte_unverified'])}; "
                      f"scomparse segnalate (mai cancellate): {len(r['scomparse_segnalate'])}.", ""]
        (args.output / "ricevute-funzioni-doc.md").write_text("\n".join(lines), encoding="utf-8")
    print(json.dumps({"apps": len(result["receipts"]), "skipped": result["skipped"],
                      "nuove": sum(len(v) for v in proposals.values())}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
