"""Measure the 10,000-entry Repo browser flow with Python Playwright and Chromium."""

import argparse
import functools
import gzip
import http.server
import json
from pathlib import Path
import tempfile
import threading
import time

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
FRONT = ROOT / "apps/shiftanything-tauri-proof/frontend"
WEB = ROOT / "apps/artcraft-launcher-web"
SOURCE = "https://raw.githubusercontent.com/pampa-stack/shiftanything/main/data/repo.json"

# Original synthetic data. No third-party project names, descriptions, or assets.
PAYLOAD = json.dumps({"format": 1, "entries": [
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
    page.route(SOURCE, lambda route: route.fulfill(content_type="application/json", body=PAYLOAD))
    start = time.perf_counter()
    page.goto(f"{origin}/{file}", wait_until="domcontentloaded")
    tab = page.locator('[data-section-tab="repo"]')
    if tab.count():
        tab.click()
    status = page.locator("[data-repo-status]")
    page.locator("[data-repo-results] li").first.wait_for()
    startup = round((time.perf_counter() - start) * 1000, 2)
    result = page.locator("[data-repo-results] li")
    assert 1 < result.count() < 10_000 and status.inner_text()
    open_ms = None
    if tab.count():
        action(page, """document.querySelector('[data-section-tab="app"]').click();""")
        open_ms = action(page, """document.querySelector('[data-section-tab="repo"]').click();""")
    row = result.first
    row.locator("summary").focus()
    row.locator("summary").press("Enter")
    assert row.locator("a").get_attribute("href") == "https://github.com/prova-repo/progetto-00000"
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
        assert page.locator("[data-repo-panel]").evaluate("(el) => el.scrollTop") > 0
        samples["page_ms"].append(action(page, next_page))
        assert "Progetto 00030" in result.first.text_content()
        samples["search_ms"].append(action(page, search))
        assert result.count() == 1 and "09999" in result.first.text_content()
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
        for name in ("repo-en.html", "repo-it.html"):
            (path / name).symlink_to(WEB / name)
        for name in ("repo.js", "design.css", "proof.css", "fonts", "en.html", "it.html"):
            (path / name).symlink_to(FRONT / name)
        # Expose the other desktop assets in place, without copying the desktop catalog.
        for asset in FRONT.iterdir():
            if not (path / asset.name).exists():
                (path / asset.name).symlink_to(asset)
        with http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Server, directory=work)) as server:
            threading.Thread(target=server.serve_forever, daemon=True).start()
            origin = f"http://127.0.0.1:{server.server_port}"
            browser = getattr(playwright, args.browser).launch()
            print(json.dumps({"bytes": len(PAYLOAD), "gzip_bytes": len(gzip.compress(PAYLOAD, mtime=0)),
                              "browser": browser.version}, ensure_ascii=False), flush=True)
            for file in ("repo-en.html", "it.html"):
                for width in (1440, 900):
                    print(json.dumps({"page": file, "width": width,
                                      **measure(browser, origin, file, width, args.captures)}), flush=True)
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
