"""Measure the Repo browser flow with Playwright and a locally signed feed."""

import argparse
import base64
import functools
import gzip
import http.server
import json
from pathlib import Path
from statistics import median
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
WIDTHS = (1440, 390)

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


def action(page, snippet=""):
    return round(page.evaluate(f"""async () => {{
      const before = performance.now();
      {snippet}
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      return performance.now() - before;
    }}"""), 2)


def measure(browser, origin, file, width, output, entries):
    page = browser.new_page(viewport={"width": width, "height": 850})
    start = time.perf_counter()
    page.goto(f"{origin}/{file}", wait_until="domcontentloaded")
    tab = page.locator('[data-section-tab="repo"]')
    has_tab = tab.count() > 0
    if has_tab:
        tab.evaluate("""element => element.addEventListener('click',
          () => performance.mark('repo-bench-open'), {once: true})""")
        tab.click()
    status = page.locator("[data-repo-status]")
    page.locator("[data-repo-results] li").first.wait_for()
    startup = round((time.perf_counter() - start) * 1000, 2)
    first_open_ms = None
    if has_tab:
        first_open_ms = round(page.evaluate("""() => performance
          .measure('repo-bench-ready', 'repo-bench-open').duration"""), 2)
    result = page.locator("[data-repo-results] li")
    if result.count() != 30 or not status.inner_text():
        raise RuntimeError(f"{file}: expected a paginated catalog")
    open_ms = None
    if has_tab:
        openings = []
        for _ in range(5):
            action(page, """document.querySelector('[data-section-tab="app"]').click();""")
            openings.append(action(page, """document.querySelector('[data-section-tab="repo"]').click();"""))
        open_ms = median(openings)
    row = result.first
    row.locator("summary").focus()
    row.locator("summary").press("Enter")
    if row.locator("a").get_attribute("href") != entries[0]["repo"]:
        raise RuntimeError(f"{file}: first card links to the wrong repository")
    name = f"{Path(file).stem}-{width}"
    if output:
        page.screenshot(path=output / f"{name}.png")
        (output / f"{name}.aria.yml").write_text(page.locator("[data-repo-panel]").aria_snapshot(), encoding="utf-8")
    page.locator("summary").first.press("Enter")
    # A longest repository URL cannot be a prefix of another repository URL.
    target = max(reversed(entries), key=lambda entry: len(entry["repo"]))
    search = f"""const field = document.querySelector('[name="query"]');
      field.value = {json.dumps(target["repo"])};
      field.dispatchEvent(new Event('input', {{bubbles: true}}));"""
    scroll = """document.querySelector('[data-repo-panel]').scrollTop = 500;"""
    next_page = """document.querySelector('[data-repo-next]').click();"""
    samples = {"search_ms": [], "scroll_ms": [], "page_ms": []}
    for _ in range(5):
        page.locator("[data-repo-panel]").evaluate("(el) => { el.scrollTop = 0; }")
        samples["scroll_ms"].append(action(page, scroll))
        if not page.locator("[data-repo-panel]").evaluate("(el) => el.scrollTop") > 0:
            raise RuntimeError(f"{file}: the result panel did not scroll")
        samples["page_ms"].append(action(page, next_page))
        if result.first.locator("summary").text_content() != entries[30]["name"]:
            raise RuntimeError(f"{file}: the next page did not show the next entries")
        samples["search_ms"].append(action(page, search))
        if result.count() != 1 or result.first.locator("summary").text_content() != target["name"]:
            raise RuntimeError(f"{file}: search did not return the expected entry")
        page.locator('[name="query"]').fill("")
    page.close()
    return {"startup_ms": startup, "first_open_section_ms": first_open_ms,
            "open_section_ms": open_ms, **samples}


def compare_pagination(browser, origin, path, total):
    source = (FRONT / "repo.js").read_text(encoding="utf-8")
    paginated = "const PAGE_SIZE = 30;"
    if source.count(paginated) != 1:
        raise RuntimeError("update the benchmark to match the production page size")
    script = path / "repo.js"
    script.unlink()
    for width in WIDTHS:
        for size in (total, 30):
            script.write_text(source.replace(paginated, f"const PAGE_SIZE = {size};"), encoding="utf-8")
            timings = []
            heaps = []
            for _ in range(3):
                with browser.new_context(viewport={"width": width, "height": 850}) as context:
                    page = context.new_page()
                    start = time.perf_counter()
                    page.goto(f"{origin}/repo-en.html", wait_until="domcontentloaded")
                    results = page.locator("[data-repo-results] li")
                    results.first.wait_for()
                    action(page)
                    timings.append((time.perf_counter() - start) * 1000)
                    if results.count() != size:
                        raise RuntimeError(f"expected {size} rendered cards")
                    session = context.new_cdp_session(page)
                    session.send("HeapProfiler.collectGarbage")
                    heaps.append(session.send("Runtime.getHeapUsage")["usedSize"])
            print(json.dumps({"page": "repo-en.html", "width": width, "page_size": size,
                              "samples": len(timings), "median_startup_ms": round(median(timings), 2),
                              "median_js_heap_bytes": median(heaps)}), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--captures", type=Path)
    parser.add_argument("--payload", type=Path, help="unsigned shift-repo-v1 JSON to sign for the benchmark")
    parser.add_argument("--browser", choices=("chromium", "webkit"), default="chromium")
    parser.add_argument("--compare-pagination", action="store_true",
                        help="compare cold load and live JavaScript heap with all cards rendered (Chromium)")
    args = parser.parse_args()
    if args.compare_pagination and args.browser != "chromium":
        parser.error("--compare-pagination requires Chromium")
    payload = args.payload.read_bytes() if args.payload else PAYLOAD
    entries = json.loads(payload)["entries"]
    if len(entries) < 31:
        parser.error("the benchmark requires at least 31 entries")
    if args.captures:
        args.captures.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="repo-web-") as work, sync_playwright() as playwright:
        path = Path(work)
        # Only the temporary pages trust this ephemeral key. Production builds keep the pinned key.
        key = Ed25519PrivateKey.generate()
        public = key.public_key()
        encoded = base64.b64encode(public.public_bytes(Encoding.DER, PublicFormat.SubjectPublicKeyInfo))
        signed = sign(payload, key, public.public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo))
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
            print(json.dumps({"entries": len(entries), "bytes": len(payload), "signed_bytes": len(signed),
                              "gzip_bytes": len(gzip.compress(signed, mtime=0)),
                              "browser": browser.version}, ensure_ascii=False), flush=True)
            for file in ("repo-en.html", "repo-it.html", "en.html", "it.html"):
                for width in WIDTHS:
                    print(json.dumps({"page": file, "width": width,
                                      **measure(browser, origin, file, width, args.captures, entries)}), flush=True)
            if args.compare_pagination:
                compare_pagination(browser, origin, path, len(entries))
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
