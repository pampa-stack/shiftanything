"""Le schede che arrivano dal file firmato (#81), disegnate dalle pagine in un motore vero (Chromium headless).

`frontend/cards.js` gira dentro `it.html` / `en.html` com'è, con un `window.__shiftCards` di prova; poi si legge il DOM finale.
Senza un Chromium headless (variabile SHIFT_CHROME o `~/.cache/ms-playwright`) i test di pagina si saltano; il controllo
statico sul sorgente gira sempre. In CI questi test non vedono il browser: li lancia chi cambia la pagina (vedi la PR).
"""

import glob
import gzip
import html.parser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
import re
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
sys.path.insert(0, str(ROOT / "tools"))
import catalogo_prova_locale as prova  # noqa: E402


def chrome():
    found = os.environ.get("SHIFT_CHROME") or next(iter(sorted(glob.glob(os.path.expanduser("~/.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell")))), None)
    return found if found and os.access(found, os.X_OK) else None


class Dom(html.parser.HTMLParser):
    """Un DOM minimo: gli elementi con i loro attributi, in ordine, e il testo di ciascuno."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.elements, self.stack = [], []

    def handle_starttag(self, tag, attrs):
        node = {"tag": tag, "attrs": dict(attrs), "text": "", "parent": self.stack[-1] if self.stack else None}
        self.elements.append(node)
        if tag not in ("img", "br", "input", "meta", "link", "path", "source"):
            self.stack.append(node)

    def handle_startendtag(self, tag, attrs):
        node = {"tag": tag, "attrs": dict(attrs), "text": "", "parent": self.stack[-1] if self.stack else None}
        self.elements.append(node)

    def handle_endtag(self, tag):
        while self.stack:
            if self.stack.pop()["tag"] == tag:
                break

    def handle_data(self, data):
        for node in self.stack:
            node["text"] += data

    def find(self, tag=None, **attrs):
        return [n for n in self.elements if (tag is None or n["tag"] == tag) and all(n["attrs"].get(k[:-1] if k.endswith("_") else k.replace("_", "-")) == v for k, v in attrs.items())]


def run_page(language, cards, probe="", fail_lots=False):
    """Il DOM finale di `{language}.html` con gli script della catena del catalogo e `cards` come file firmato."""
    page = (FRONTEND / f"{language}.html").read_text()
    start, end = page.index('<script src="numbers.js">'), page.index("</body>")
    scripts = "".join(f'<script src="{name}.js"></script>' for name in ("numbers", "details", "find-match", "activity", "cards", "catalog"))
    # Nell'app lo script gira come JavaScript (`initialization_script`), non dentro una pagina HTML: qui, per metterlo in una
    # pagina, `</` si scrive `<\/` (stesso valore), altrimenti `</script>` nel testo chiuderebbe il tag e sarebbe un guasto del banco di prova.
    shim = "<script>window.__TAURI__={core:{invoke:()=>Promise.resolve(null)}};window.__shiftCards=" + json.dumps(cards).replace("</", "<\\/") + ";</script>"
    report = "<script>document.body.setAttribute('data-report',JSON.stringify({drawn:[...(window.__shiftCardsDrawn||{drawn:[]}).drawn],failed:(window.__shiftCardsDrawn||{failed:[]}).failed}))</script>"
    text = page[:start] + shim + scripts + report + (f"<script>{probe}</script>" if probe else "") + page[end:]
    # Chromium riceve la pagina integrale solo in memoria. I file JS e CSS
    # si leggono dalla stessa directory di prima, tramite l'indirizzo locale.
    payload = gzip.compress(text.encode("utf-8"), compresslevel=1)

    class FixtureHandler(SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=FRONTEND, **kwargs)

        def do_GET(self):
            if fail_lots and self.path.startswith("/details/"):
                self.send_error(404)
                return
            if self.path != "/page.html":
                super().do_GET()
                return
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Encoding", "gzip")
            self.send_header("Content-Length", str(len(payload)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(payload)

        def log_message(self, format, *args):
            pass

    with tempfile.TemporaryDirectory() as folder, ThreadingHTTPServer(("127.0.0.1", 0), FixtureHandler) as server:
        thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.1})
        thread.start()
        try:
            out = subprocess.run(
                [chrome(), "--no-sandbox", "--disable-gpu",
                 f"--user-data-dir={Path(folder) / 'profile'}", "--blink-settings=imagesEnabled=false",
                 *(["--virtual-time-budget=20000"] if probe else []),
                 "--dump-dom", f"http://127.0.0.1:{server.server_port}/page.html"],
                capture_output=True, text=True, timeout=300, check=True,
            ).stdout
        finally:
            server.shutdown()
            thread.join()
    dom = Dom()
    dom.feed(out)
    return dom


def sample_cards(day="2026-11-29"):
    """Le schede di prova di `catalogo_prova_locale.py`, nella forma in cui l'app le passa alla pagina."""
    new = json.loads(json.dumps(prova.NEW_CARD))
    new["remote"] = True
    hostile = {k: v for k, v in json.loads(json.dumps(prova.HOSTILE_CARD)).items() if v is not None}
    hostile["remote"] = True
    return new, hostile


@unittest.skipIf(chrome() is None, "serve Chromium headless (SHIFT_CHROME)")
class PageTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        new, hostile = sample_cards()
        handy = {
            "id": "handy",
            "search": "Handy CJ Pais Wispr Flow Testo nuovo italiano Fresh English text",
            "description": {"it": "Testo nuovo italiano", "en": "Fresh English text"},
            "stars": {"count": 123456, "date": "2026-11-29", "source": "x"},
            "release": {"version": "v9.9.9", "date": "2026-11-28", "source": "x"},
        }
        cls.cards = {"new": [new, hostile], "patches": [handy]}
        cls.pages = {language: run_page(language, cls.cards) for language in ("it", "en")}
        cls.baseline = {language: run_page(language, {"new": [], "patches": []}) for language in ("it", "en")}

    def test_a_new_card_is_drawn_in_the_three_views_in_both_languages(self):
        for language, dom in self.pages.items():
            with self.subTest(language=language):
                cells = dom.find("div", data_app="prova-scheda-nuova")
                self.assertEqual(sorted(c["attrs"]["class"] for c in cells), ["cell", "table-row catalog-row"])
                self.assertEqual(len(dom.find("template", id="app-detail-prova-scheda-nuova")), 1)
                cell = next(c for c in cells if c["attrs"]["class"] == "cell")
                self.assertEqual(cell["attrs"]["data-name"], "Prova Scheda Nuova")
                self.assertEqual(cell["attrs"]["data-stars"], "321")
                self.assertIn("Prova Scheda Nuova Chi Scrive Qualcosa di a pagamento", cell["attrs"]["data-search"])
                names = [n["text"] for n in dom.elements if n["tag"] == "div" and n["attrs"].get("class") == "c-name" and n["attrs"].get("title") == "Prova Scheda Nuova"]
                self.assertEqual(names, ["Prova Scheda Nuova"])

    def test_a_new_card_can_be_seen_and_opened_but_not_installed(self):
        for language, dom in self.pages.items():
            buttons = [n for n in dom.find("button") if n["attrs"].get("data-native-app") == "prova-scheda-nuova"]
            self.assertTrue(buttons and all("disabled" in b["attrs"] for b in buttons), language)
            self.assertTrue(dom.find("button", data_app_detail="prova-scheda-nuova"), language)
            hearts = [n for n in dom.find("button") if n["attrs"].get("data-favorite-app") == "prova-scheda-nuova"]
            self.assertGreaterEqual(len(hearts), 2, language)

    def test_the_card_says_it_came_from_the_online_list(self):
        self.assertTrue(any("Aggiunta online" in n["text"] for n in self.pages["it"].find("span") if "remote-badge" in n["attrs"].get("class", "")))
        self.assertTrue(any("Added online" in n["text"] for n in self.pages["en"].find("span") if "remote-badge" in n["attrs"].get("class", "")))

    def test_hostile_text_stays_text_and_adds_nothing_to_the_page(self):
        for language, dom in self.pages.items():
            with self.subTest(language=language):
                base = self.baseline[language]
                # No element the file could have made: same scripts, same images, same event attributes, same style tags as the page without cards.
                for tag in ("script", "style", "iframe", "object", "embed", "svg", "link"):
                    self.assertEqual(len(dom.find(tag)), len(base.find(tag)) + (6 if tag == "svg" else 0), tag)
                handlers = lambda d: [(n["tag"], k) for n in d.elements for k in n["attrs"] if k.startswith("on")]
                self.assertEqual(handlers(dom), handlers(base))
                self.assertFalse(dom.find("img", src="x"))
                self.assertFalse([n for n in dom.elements if n["tag"] in ("b", "i") and "onmouseover" in n["attrs"]])
                hostile = [n for n in dom.find("div", data_app="prova-ostile")]
                self.assertEqual(len(hostile), 2)
                name = next(n for n in dom.elements if n["tag"] == "div" and n["attrs"].get("class") == "c-name" and n["text"].startswith("<img"))
                self.assertEqual(name["text"], "<img src=x onerror=document.title='PWNED'>")
                author = [n for n in dom.elements if n["tag"] == "span" and n["text"].startswith('"><script>')]
                self.assertTrue(author)
                self.assertFalse([n for n in dom.elements if n["tag"] == "title" and "PWNED" in n["text"]])

    def test_a_card_already_in_the_page_gets_only_the_fields_the_file_may_change(self):
        for language, dom in self.pages.items():
            with self.subTest(language=language):
                base = self.baseline[language]
                cell = dom.find("div", data_app="handy", class_="cell")[0]
                self.assertEqual(cell["attrs"]["data-stars"], "123456")
                self.assertEqual(cell["attrs"]["data-release"], "2026-11-28")
                self.assertIn("Fresh English text", cell["attrs"]["data-search"])
                tags = [n["text"] for n in dom.elements if n["tag"] == "div" and n["attrs"].get("class") == "c-tag" and n["parent"] and n["parent"]["tag"] == "div"]
                self.assertIn("Testo nuovo italiano" if language == "it" else "Fresh English text", tags)
                before = base.find("div", data_app="handy", class_="cell")[0]
                for kept in ("data-name", "data-provider", "data-category", "data-level"):
                    self.assertEqual(cell["attrs"][kept], before["attrs"][kept], kept)
                # The count and the date are written like the page writes them.
                stars = [n for n in dom.elements if n["tag"] == "a" and "star-count" in n["attrs"].get("class", "") and "/Handy/stargazers" in n["attrs"].get("href", "")]
                self.assertTrue(stars and all("123,456" in n["attrs"]["title"] or "123.456" in n["attrs"]["title"] for n in stars))
                self.assertTrue(all("2026-11-29" in n["attrs"]["title"] for n in stars))

    def test_every_card_is_drawn_and_none_failed(self):
        for language, dom in self.pages.items():
            report = json.loads(dom.find("body")[0]["attrs"]["data-report"])
            self.assertEqual(sorted(report["drawn"]), ["prova-ostile", "prova-scheda-nuova"], language)
            self.assertEqual(report["failed"], [], language)

    def test_a_remote_repo_links_to_source_in_each_view(self):
        new, _ = sample_cards()
        new["delivery"] = "repo"
        app_id = new["id"]
        for language, label in (("it", "Codice sorgente"), ("en", "Source code")):
            dom = run_page(language, {"new": [new], "patches": []})
            self.assertFalse(dom.find("button", data_native_app=app_id), language)
            links = dom.find("a", data_catalog_link=app_id)
            self.assertGreaterEqual(len(links), 3, language)
            for link in links:
                self.assertEqual((link["attrs"]["href"], link["text"]), (new["repo"], label), language)

    def test_a_card_that_cannot_be_drawn_leaves_the_others_and_is_named(self):
        new, hostile = sample_cards()
        broken = {"id": "rotta", "name": None}
        for language in ("it", "en"):
            dom = run_page(language, {"new": [broken, new], "patches": [{"id": "non-esiste", "stars": {"count": 1, "date": "2026-11-29"}}, None]})
            report = json.loads(dom.find("body")[0]["attrs"]["data-report"])
            self.assertEqual((report["drawn"], report["failed"]), (["prova-scheda-nuova"], ["rotta"]), language)
            self.assertEqual(len(dom.find("div", data_app="rotta")), 0, "a card is never half in the page")
            self.assertEqual(len(dom.find("div", data_app="prova-scheda-nuova")), 2)

    def test_without_cards_the_page_is_what_it_was(self):
        catalog = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
        ids = [card["id"] for card in catalog]
        for language, dom in self.baseline.items():
            apps = [cell["attrs"]["data-app"] for cell in dom.find("div", class_="cell") if cell["attrs"].get("data-section") != "ai"]
            self.assertCountEqual(apps, ids, language)
            # The detail templates are not in the page: they load when a detail opens (#704).
            self.assertEqual(dom.find("template"), [], language)


class SourceTests(unittest.TestCase):
    def test_cards_js_never_writes_markup(self):
        source = (FRONTEND / "cards.js").read_text()
        code = re.sub(r"/\*.*?\*/|//[^\n]*", "", source, flags=re.S)
        for forbidden in ("innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function", "createContextualFragment", "DOMParser", "srcdoc", "setAttribute('on", "setAttribute('style"):
            self.assertNotIn(forbidden, code, forbidden)
        self.assertNotIn("style:", code)  # nothing from the file reaches a style

    def test_the_main_button_of_a_card_from_the_file_never_goes_to_its_website(self):
        code = (FRONTEND / "native.js").read_text()
        for guide in ("projectGuide = entry =>", "function manualDownload", "entry?.delivery === 'web'"):
            self.assertIn(guide, code)
        self.assertIn("entry?.remote ? undefined : entry?.website", code)
        self.assertEqual(code.count("entry?.remote ? undefined : entry?.website"), 2)
        self.assertIn("entry?.delivery === 'web' && !entry.remote", code)

    def test_the_pages_load_cards_before_the_catalog_script(self):
        for name in ("it", "en", "index"):
            page = (FRONTEND / f"{name}.html").read_text()
            self.assertLess(page.index('<script src="cards.js">'), page.index('<script src="catalog.js">'), name)
            self.assertLess(page.index('<script src="numbers.js">'), page.index('<script src="cards.js">'), name)
            self.assertLess(page.index('<script src="details.js">'), page.index('<script src="cards.js">'), name)
        exporter = (ROOT / "tools" / "export_tauri_proof.py").read_text()
        self.assertIn('<script src="cards.js"></script><script src="catalog.js"></script>', exporter)


if __name__ == "__main__":
    unittest.main()
