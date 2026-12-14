"""Le voci AI «senza filtri» (0.30): il segno è controllato e la card mostra il badge, senza escludere la voce."""
import json
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

try:
    import playwright  # noqa: F401
    HA_PLAYWRIGHT = True
except ImportError:
    HA_PLAYWRIGHT = False

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_catalogo as tool
import ai_pagine
import test_ai_catalogo as base


class SenzaFiltri(unittest.TestCase):
    def ai(self, **campi):
        ai = base.valido()
        ai["entries"][0].update(campi)
        return ai

    def controlla(self, ai):
        return tool.controlla(ai, base.PROGRAMMI, base.CATEGORIE, base.APP)

    def test_una_voce_senza_filtri_entra_nel_catalogo(self):
        self.assertEqual(self.controlla(self.ai(senza_filtri=True)), 3)

    def test_il_segno_diverso_da_true_e_rifiutato(self):
        for valore in (False, "si", 1):
            with self.assertRaisesRegex(tool.Errore, "E_SENZA_FILTRI"):
                self.controlla(self.ai(senza_filtri=valore))

    def test_il_badge_c_solo_sulle_voci_segnate_in_entrambe_le_lingue(self):
        segnata = self.ai(senza_filtri=True)["entries"][0]
        normale = self.ai()["entries"][0]
        for lingua, parola in (("it", "Senza filtri"), ("en", "Unfiltered")):
            html = ai_pagine.badge_senza_filtri(lingua, segnata)
            self.assertIn('data-ai-unfiltered="true"', html)
            self.assertIn(parola, html)
            self.assertEqual(ai_pagine.badge_senza_filtri(lingua, normale), "")

    def test_il_segno_passa_da_costruisci_alla_voce_che_lo_ha(self):
        testi = {"entries": {"Esempio/Uno": {"kind": "repo", "category": "ai-dati", "level": "base", "senza_filtri": True,
                                              "text": base.testo()},
                             "Esempio/Due": {"kind": "repo", "category": "ai-dati", "level": "base", "text": base.testo(
                                 principiante_it="Altra voce di prova.", principiante_en="Another sample entry.",
                                 esperto_it="Fa altro ancora.", esperto_en="Does something else.",
                                 intermedio_it="Parti da qui per provare.", intermedio_en="Start here to try it.")}},
                 "esclusi": {}}
        candidati = {n: {**base.fatti(nome=n), "liste": ["x"]} for n in ("Esempio/Uno", "Esempio/Due")}
        ai, _ = tool.costruisci(candidati, testi, base.PROGRAMMI, base.CATEGORIE, base.APP, base.OGGI)
        per_nome = {v["name"]: v for v in ai["entries"]}
        self.assertIs(per_nome["Uno"].get("senza_filtri"), True)
        self.assertNotIn("senza_filtri", per_nome["Due"])


FRONT = Path(__file__).resolve().parents[2] / "apps/shiftanything-tauri-proof/frontend"
CORE = Path(__file__).resolve().parents[2] / "crates/core"
TIPI = {".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".png": "image/png", ".svg": "image/svg+xml", ".jpg": "image/jpeg", ".ttf": "font/ttf", ".json": "application/json"}


def leggi(nome):
    return json.loads((CORE / nome).read_text(encoding="utf-8"))


def lato_nativo(cmd):
    ai = leggi("ai.json")
    if cmd == "catalog_snapshot":
        return leggi("curated.json")
    if cmd == "ai_snapshot":
        return {"checked_on": ai["checked_on"], "entries": ai["entries"], "programs": leggi("ai-programmi.json")["programs"], "categories": leggi("ai-categorie.json")["categories"]}
    if cmd == "native_snapshot":
        return {"lifecycle_enabled": True, "platform": {"os": "Linux"}, "inventory": {"apps": [], "results": {}, "updated_at": 0}, "release_assets": {}, "pending": None,
                "offer_open_after_install": False, "progress": {}, "favorites": [], "verified_installs": [], "install_checks_pending": [], "open_for_update": False, "quitting_for_update": False}
    if cmd == "discovery_data":
        return {"intents": [], "work": {"kits": [], "rankings": [], "confirmed": {"checked_on": ai["checked_on"], "rows": []}}}
    return {} if cmd == "ai_install_states" else None


class Gestore(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_POST(self):
        corpo = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        dati = json.dumps({"ok": lato_nativo(corpo.get("cmd"))}).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers(); self.wfile.write(dati)

    def do_GET(self):
        percorso = FRONT / (self.path.split("?")[0].lstrip("/") or "index.html")
        try:
            dati = percorso.read_bytes()
        except OSError:
            self.send_response(404); self.end_headers(); return
        self.send_response(200); self.send_header("Content-Type", TIPI.get(percorso.suffix, "application/octet-stream")); self.end_headers(); self.wfile.write(dati)


SHIM = "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>j.ok)},event:{listen:async()=>()=>{}}};"
MISURA = """() => {
  const badge = document.querySelector('.cell[data-section="ai"] .badges [data-ai-unfiltered]');
  const riga = badge.closest('.badges');
  const b = badge.getBoundingClientRect(), r = riga.getBoundingClientRect();
  const centro = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2);
  return {dentro: b.left >= r.left - 0.5 && b.right <= r.right + 0.5 && b.top >= r.top - 0.5 && b.bottom <= r.bottom + 0.5,
          primo: riga.firstElementChild === badge, visibile: centro === badge || badge.contains(centro), larghezza: b.width,
          nota_letta: badge.querySelector('.sr-only').textContent.trim().length > 0}
}"""


@unittest.skipUnless(HA_PLAYWRIGHT, "serve Playwright con Chromium")
class BadgeVisibileNelBrowser(unittest.TestCase):
    def test_il_badge_della_card_con_piu_badge_e_visibile_a_1280_e_1440_px_in_it_ed_en(self):
        from playwright.sync_api import sync_playwright
        ai = leggi("ai.json")["entries"]
        copyleft = next(v for v in ai if v["copyleft"])  # la riga di badge più lunga: livello, licenza copyleft e il nuovo
        server = ThreadingHTTPServer(("127.0.0.1", 0), Gestore)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            with sync_playwright() as p:
                browser = p.chromium.launch()
                for lingua in ("it", "en"):
                    for larghezza in (1280, 1440):
                        pagina = browser.new_page(viewport={"width": larghezza, "height": 1000})
                        pagina.add_init_script(SHIM)
                        pagina.goto(f"http://127.0.0.1:{server.server_port}/{lingua}.html", wait_until="domcontentloaded", timeout=120000)
                        pagina.wait_for_selector("[data-catalog-info]", state="attached", timeout=120000)
                        pagina.click('[data-section-tab="ai"]')
                        pagina.wait_for_selector(f'.cell[data-section="ai"][data-app="{copyleft["id"]}"]', state="attached", timeout=60000)
                        voce = {**copyleft, "senza_filtri": True}
                        html_card = pagina.evaluate("id => document.querySelector(`.cell[data-app=\"${id}\"]`).outerHTML", copyleft["id"])
                        # la card senza i badge che il generatore aggiunge, poi la stessa funzione del generatore
                        pulito = html_card
                        nuovo = ai_pagine.aggiungi_badge(pulito, voce, lingua)
                        pagina.evaluate("([id, html]) => { const c = document.querySelector(`.cell[data-app=\"${id}\"]`); c.outerHTML = html; "
                                        "document.querySelector(`.cell[data-app=\"${id}\"]`).scrollIntoView(); }", [copyleft["id"], nuovo])
                        misura = pagina.evaluate(f"() => {{ const c = document.querySelector('.cell[data-app=\"{copyleft['id']}\"]'); c.querySelector('.badges').closest('.cell').dataset.section='ai'; return ({MISURA})(); }}")
                        self.assertTrue(misura["dentro"], f"{lingua} {larghezza}: badge tagliato {misura}")
                        self.assertTrue(misura["primo"], f"{lingua} {larghezza}: non è il primo {misura}")
                        self.assertTrue(misura["visibile"], f"{lingua} {larghezza}: coperto {misura}")
                        self.assertTrue(misura["nota_letta"], f"{lingua} {larghezza}")
                        pagina.close()
                browser.close()
        finally:
            server.shutdown()


if __name__ == "__main__":
    unittest.main()
