"""Measure the 10,000-entry Repo browser flow with Playwright and a locally signed feed."""

import argparse
import base64
import functools
import gzip
import http.server
import json
from pathlib import Path
import tempfile
import threading
import time

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from playwright.sync_api import sync_playwright

from catalogo_remoto import FORMAT_REPO, sign
from repo_panel import repo_public_key

ROOT = Path(__file__).resolve().parents[1]
FRONT = ROOT / "apps/shiftanything-tauri-proof/frontend"
WEB = ROOT / "apps/artcraft-launcher-web"
ASSET = "shift-repo-v1.signed"

# Original synthetic data. No third-party project names, descriptions, or assets.
PAYLOAD = json.dumps({"format": FORMAT_REPO, "entries": [
    {"repo": f"https://github.com/prova-repo/progetto-{i:05}", "name": f"Progetto {i:05}",
     "category": ["design", "sistema"][i % 2], "language": ["Rust", "C"][i % 2],
     "license": "MIT", "stars": 1000 + i, "updated": "2026-12-01",
     "description": {"it": "Genera grafici di prova.", "en": "Generates test charts."},
     "audience": {"it": "Chi verifica il catalogo.", "en": "Catalog testers."}}
    for i in range(10_000)
]}, separators=(",", ":"), ensure_ascii=False).encode()


class Server(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_args):
        pass


def action(page, snippet):
    return round(page.evaluate(f"""async () => {{
      const before = performance.now();
      {snippet}
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      return performance.now() - before;
    }}"""), 2)


def measure(browser, origin, file, width, output):
    page = browser.new_page(viewport={"width": width, "height": 850})
    start = time.perf_counter()
    page.goto(f"{origin}/{file}", wait_until="domcontentloaded")
    tab = page.locator('[data-section-tab="repo"]')
    if tab.count():
        tab.click()
    status = page.locator("[data-repo-status]")
    page.locator("[data-repo-results] li").first.wait_for()
    startup = round((time.perf_counter() - start) * 1000, 2)
    result = page.locator("[data-repo-results] li")
    if not 1 < result.count() < 10_000 or not status.inner_text():
        raise RuntimeError(f"{file}: expected a paginated catalog")
    open_ms = None
    if tab.count():
        action(page, """document.querySelector('[data-section-tab="app"]').click();""")
        open_ms = action(page, """document.querySelector('[data-section-tab="repo"]').click();""")
    row = result.first
    row.locator("summary").focus()
    row.locator("summary").press("Enter")
    if row.locator("a").get_attribute("href") != "https://github.com/prova-repo/progetto-00000":
        raise RuntimeError(f"{file}: first card links to the wrong repository")
    name = f"{Path(file).stem}-{width}"
    if output:
        page.screenshot(path=output / f"{name}.png")
        (output / f"{name}.aria.yml").write_text(page.locator("[data-repo-panel]").aria_snapshot(), encoding="utf-8")
    page.locator("summary").first.press("Enter")
    search = """const field = document.querySelector('[name="query"]');
      field.value = '09999'; field.dispatchEvent(new Event('input', {bubbles: true}));"""
    scroll = """document.querySelector('[data-repo-panel]').scrollTop = 500;"""
    next_page = """document.querySelector('[data-repo-next]').click();"""
    samples = {"search_ms": [], "scroll_ms": [], "page_ms": []}
    for _ in range(5):
        page.locator("[data-repo-panel]").evaluate("(el) => { el.scrollTop = 0; }")
        samples["scroll_ms"].append(action(page, scroll))
        if not page.locator("[data-repo-panel]").evaluate("(el) => el.scrollTop") > 0:
            raise RuntimeError(f"{file}: the result panel did not scroll")
        samples["page_ms"].append(action(page, next_page))
        if "Progetto 00030" not in result.first.text_content():
            raise RuntimeError(f"{file}: the next page did not show the next entries")
        samples["search_ms"].append(action(page, search))
        if result.count() != 1 or "09999" not in result.first.text_content():
            raise RuntimeError(f"{file}: search did not return the expected entry")
        page.locator('[name="query"]').fill("")
    page.close()
    return {"startup_ms": startup, "open_section_ms": open_ms, **samples}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--captures", type=Path)
    parser.add_argument("--browser", choices=("chromium", "webkit"), default="chromium")
    args = parser.parse_args()
    if args.captures:
        args.captures.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="repo-web-") as work, sync_playwright() as playwright:
        path = Path(work)
        # Only the temporary pages trust this ephemeral key. Production builds keep the pinned key.
        key = Ed25519PrivateKey.generate()
        public = key.public_key()
        encoded = base64.b64encode(public.public_bytes(Encoding.DER, PublicFormat.SubjectPublicKeyInfo))
        signed = sign(PAYLOAD, key, public.public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo))
        (path / ASSET).write_bytes(signed)
        for page in (WEB / "repo-en.html", WEB / "repo-it.html", FRONT / "en.html", FRONT / "it.html"):
            markup = page.read_bytes().replace(repo_public_key().encode("ascii"), encoded)
            (path / page.name).write_bytes(markup)
        # Expose the other desktop assets in place, without copying the desktop catalog.
        for asset in FRONT.iterdir():
            if not (path / asset.name).exists():
                (path / asset.name).symlink_to(asset)
        with http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Server, directory=work)) as server:
            threading.Thread(target=server.serve_forever, daemon=True).start()
            origin = f"http://127.0.0.1:{server.server_port}"
            browser = getattr(playwright, args.browser).launch()
            print(json.dumps({"bytes": len(PAYLOAD), "signed_bytes": len(signed), "gzip_bytes": len(gzip.compress(signed, mtime=0)),
                              "browser": browser.version}, ensure_ascii=False), flush=True)
            for file in ("repo-en.html", "it.html"):
                for width in (1440, 900):
                    print(json.dumps({"page": file, "width": width,
                                      **measure(browser, origin, file, width, args.captures)}), flush=True)
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
