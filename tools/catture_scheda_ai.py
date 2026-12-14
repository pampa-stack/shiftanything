#!/usr/bin/env python3
"""Catture e misure della scheda AI nel frontend Tauri, con il lato nativo finto (come `tools/tests/test_sezioni_ai.mjs`).

Uso: python3 tools/catture_scheda_ai.py CARTELLA [--lingua it|en] [--larghezza 1440]
Scrive `scheda-ai-<lingua>.png`, `menu-<lingua>.png` e `misure-<lingua>.json` (colori dei tasti Installa di App e AI,
tasti AI attivi e spenti, voci del menu, testi «In arrivo» visibili). Serve Playwright con Chromium."""
import argparse
import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRONT = ROOT / "apps/shiftanything-tauri-proof/frontend"
LEGGI = lambda p: json.loads((ROOT / p).read_text(encoding="utf-8"))
APPS, AI = LEGGI("crates/core/curated.json"), LEGGI("crates/core/ai.json")
PROGRAMMI, CATEGORIE = LEGGI("crates/core/ai-programmi.json")["programs"], LEGGI("crates/core/ai-categorie.json")["categories"]
TIPI = {".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".png": "image/png", ".svg": "image/svg+xml", ".jpg": "image/jpeg", ".ttf": "font/ttf", ".json": "application/json"}


def invoke(cmd):
    if cmd == "catalog_snapshot":
        return APPS
    if cmd == "ai_snapshot":
        return {"checked_on": AI["checked_on"], "entries": AI["entries"], "programs": PROGRAMMI, "categories": CATEGORIE}
    if cmd == "native_snapshot":
        return {"lifecycle_enabled": True, "platform": {"os": "Linux"}, "inventory": {"apps": [], "results": {}, "updated_at": 0}, "release_assets": {}, "pending": None,
                "offer_open_after_install": False, "progress": {}, "favorites": [], "verified_installs": [], "install_checks_pending": [], "open_for_update": False, "quitting_for_update": False}
    if cmd == "discovery_data":
        return {"intents": [], "work": {"kits": [], "rankings": [], "confirmed": {"checked_on": AI["checked_on"], "rows": []}}}
    return {} if cmd == "ai_install_states" else None


class Gestore(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_POST(self):
        corpo = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        dati = json.dumps({"ok": invoke(corpo.get("cmd"))}).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers(); self.wfile.write(dati)

    def do_GET(self):
        percorso = FRONT / (self.path.split("?")[0].lstrip("/") or "index.html")
        try:
            dati = percorso.read_bytes()
        except OSError:
            self.send_response(404); self.end_headers(); return
        self.send_response(200); self.send_header("Content-Type", TIPI.get(percorso.suffix, "application/octet-stream")); self.end_headers(); self.wfile.write(dati)


SHIM = "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>j.ok)},event:{listen:async()=>()=>{}}};"
MISURE = """() => {
  const col = e => e ? getComputedStyle(e).backgroundColor : null;
  const aiBtn = [...document.querySelectorAll('[data-section="ai"] .btn[data-ai-install]')];
  const appBtn = document.querySelector('.catalog-grid .cell .btn[data-native-app].solid:enabled');
  const visibile = e => e.getClientRects().length > 0;
  const arrivo = [...document.querySelectorAll('button, .soon-tag, [aria-disabled="true"]')].filter(visibile).filter(e => /in arrivo|coming soon/i.test(e.textContent + (e.getAttribute('aria-label') || '')));
  return {
    ai_tasti_attivi: aiBtn.filter(b => !b.disabled).length, ai_tasti_spenti: aiBtn.filter(b => b.disabled).length,
    colore_installa_ai_attivo: col(aiBtn.find(b => !b.disabled)), colore_installa_app: col(appBtn),
    menu: [...document.querySelectorAll('[data-section-tab]')].filter(visibile).map(b => b.textContent.trim()),
    in_arrivo_visibili: arrivo.length,
  };
}"""


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("cartella"); ap.add_argument("--lingua", default="it"); ap.add_argument("--larghezza", type=int, default=1440)
    a = ap.parse_args()
    out = Path(a.cartella); out.mkdir(parents=True, exist_ok=True)
    server = ThreadingHTTPServer(("127.0.0.1", 0), Gestore); threading.Thread(target=server.serve_forever, daemon=True).start()
    from playwright.sync_api import sync_playwright
    with sync_playwright() as p:
        b = p.chromium.launch(); pg = b.new_page(viewport={"width": a.larghezza, "height": 1000})
        pg.add_init_script(SHIM); pg.goto(f"http://127.0.0.1:{server.server_port}/{a.lingua}.html", wait_until="domcontentloaded", timeout=120000)
        pg.wait_for_selector("[data-catalog-info]", state="attached", timeout=120000)
        pg.screenshot(path=str(out / f"menu-{a.lingua}.png"))
        pg.click('[data-section-tab="ai"]'); pg.wait_for_selector('.cell[data-section="ai"] .btn[data-ai-install]', state="visible", timeout=60000)
        pg.wait_for_timeout(1500)
        pg.screenshot(path=str(out / f"scheda-ai-{a.lingua}.png"))
        m = pg.evaluate(MISURE); m["lingua"] = a.lingua; m["larghezza"] = a.larghezza
        (out / f"misure-{a.lingua}.json").write_text(json.dumps(m, indent=2, ensure_ascii=False)); print(json.dumps(m, indent=2, ensure_ascii=False))
        b.close()


if __name__ == "__main__":
    main()
