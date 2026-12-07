#!/usr/bin/env python3
"""Measure the real IT DOM fixture with 0/50/200/460 AI images (#272).

No network acquisition. Icons remain separate local PNGs. The fixture and flags
match test_schede_dai_dati; --view ai adds only a click on the AI section.
Browser exit and stdout/stderr EOF are timed separately, with the same 120 s
budget as the test. All generated inputs, DOM output and diagnostics stay in
--out, which must be inside this worktree. Runs are serial.
"""
import argparse
import hashlib
from datetime import datetime, timezone
from html import escape
import importlib.util
import json
import os
from pathlib import Path
import re
import resource
import signal
import subprocess
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
FRONT = ROOT / 'apps/shiftanything-tauri-proof/frontend'
TIMEOUT = 120


def fixture(page, view, cards=None):
    start, end = page.index('<script src="numbers.js">'), page.index('</body>')
    scripts = ''.join(f'<script src="{name}.js"></script>' for name in ('numbers', 'find-match', 'activity', 'cards', 'catalog'))
    cards = cards if cards is not None else {"new": [], "patches": []}
    shim = '<script>window.__TAURI__={core:{invoke:()=>Promise.resolve(null)}};window.__shiftCards=' + json.dumps(cards).replace('</', r'<\/') + ';</script>'
    report = '<script>document.body.setAttribute("data-report",JSON.stringify({drawn:[...(window.__shiftCardsDrawn||{drawn:[]}).drawn],failed:(window.__shiftCardsDrawn||{failed:[]}).failed}))</script>'
    activate = '<script>document.querySelector(\'[data-section-tab="ai"]\').click()</script>' if view == 'ai' else ''
    text = page[:start] + shim + scripts + report + activate + page[end:]
    return text.replace('<head>', f'<head><base href="{FRONT.as_uri()}/">', 1)


def variant(text, entries, count):
    kept = {entry['id'] for entry in entries[:count]}
    names = {entry['id']: entry['name'] for entry in entries}
    def replace(match):
        tag, entry_id = match[0], match[1]
        if entry_id in kept:
            return tag
        cls = re.search(r'class="([^"]*)"', tag)
        return f'<span class="{escape(cls[1] if cls else "")} logo-fallback" aria-hidden="true">{escape(names[entry_id][:2].upper())}</span>'
    return re.sub(r'<img\b[^>]*src="media/ai-icons/([^"/]+)\.png"[^>]*>', replace, text)


def run(chrome, target, folder, mode):
    command = [str(chrome), '--no-sandbox', '--disable-gpu', '--allow-file-access-from-files', '--dump-dom', target.as_uri()]
    stdout_path, stderr_path = folder / 'dom.html', folder / 'stderr.log'
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    started = time.monotonic()
    readers = []
    if mode == 'pipe':
        process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
        def drain(stream, path):
            with path.open('wb') as output:
                while data := stream.read(65536):
                    output.write(data)
                    output.flush()
        for stream, path in ((process.stdout, stdout_path), (process.stderr, stderr_path)):
            reader = threading.Thread(target=drain, args=(stream, path), daemon=True)
            reader.start()
            readers.append(reader)
    else:
        out, err = stdout_path.open('wb'), stderr_path.open('wb')
        process = subprocess.Popen(command, stdout=out, stderr=err, start_new_session=True)
    timed_out = False
    browser_exit = None
    try:
        process.wait(timeout=TIMEOUT)
        browser_exit = time.monotonic() - started
        for reader in readers:
            reader.join(max(0, TIMEOUT - (time.monotonic() - started)))
        timed_out = any(reader.is_alive() for reader in readers)
    except subprocess.TimeoutExpired:
        timed_out = True
    elapsed = time.monotonic() - started
    main_returncode = process.poll()
    if timed_out:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        process.wait()
        for reader in readers:
            reader.join(2)
    if mode == 'file':
        out.close()
        err.close()
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    data = stdout_path.read_bytes()
    root = re.search(rb'<[^>]*\bclass="app"[^>]*>', data)
    section = re.search(rb'\bdata-section="([^"]+)"', root[0]) if root else None
    return {'wall_seconds': round(elapsed, 3), 'browser_exit_seconds': round(browser_exit, 3) if browser_exit is not None else None,
            'returncode_before_cleanup': main_returncode, 'timeout': timed_out, 'reader_open_after_cleanup': any(r.is_alive() for r in readers),
            'stdout_bytes': len(data), 'stderr_bytes': stderr_path.stat().st_size,
            'cpu_seconds': round(after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime, 3),
            'report_present': b'data-report=' in data, 'selected_section': section[1].decode() if section else None,
            'command': command}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--chrome', type=Path)
    parser.add_argument('--counts', type=int, nargs='+', default=[0, 50, 200, 460])
    parser.add_argument('--view', choices=['app', 'ai'], default='ai')
    parser.add_argument('--mode', choices=['pipe', 'file'], default='pipe')
    parser.add_argument('--cards', choices=['empty', 'sample'], default='empty', help='sample adds the exact two remote test cards and Handy patch')
    parser.add_argument('--source-ref', help='read the IT page from this git revision, for a main control')
    parser.add_argument('--loading-policy', choices=['current', 'eager'], default='current')
    args = parser.parse_args()
    out = args.out.resolve()
    if not out.is_relative_to(ROOT):
        parser.error('--out must be inside the worktree')
    spec = importlib.util.spec_from_file_location('cards_test', ROOT / 'tools/tests/test_schede_dai_dati.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    executable = args.chrome or module.chrome()
    if not executable:
        parser.error('headless-shell not found: provide --chrome')
    chrome = Path(executable).resolve()
    entries = json.loads((ROOT / 'crates/core/ai.json').read_text())['entries']
    page = subprocess.check_output(['git', 'show', f'{args.source_ref}:apps/shiftanything-tauri-proof/frontend/it.html'], text=True) if args.source_ref else (FRONT / 'it.html').read_text()
    cards = None
    if args.cards == 'sample':
        new, hostile = module.sample_cards()
        # Same app-specific patch as PageTests.setUpClass; sources are our own fixtures.
        handy = {"id": "handy", "search": "Handy CJ Pais Wispr Flow Testo nuovo italiano Fresh English text",
                 "description": {"it": "Testo nuovo italiano", "en": "Fresh English text"},
                 "stars": {"count": 123456, "date": "2026-11-29", "source": "x"},
                 "release": {"version": "v9.9.9", "date": "2026-11-28", "source": "x"}}
        cards = {"new": [new, hostile], "patches": [handy]}
    source = fixture(page, args.view, cards)
    if args.loading_policy == 'eager':
        source = re.sub(r'(<img\b[^>]*src="media/ai-icons/[^>]*loading=")lazy(")', r'\1eager\2', source)
    icons = {row['id']: row for row in json.loads((ROOT / 'assets/ai-icons/SOURCES.json').read_text())['icons']}
    out.mkdir(parents=True, exist_ok=True)
    results = {'date': datetime.now(timezone.utc).isoformat(), 'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(),
               'source_ref': args.source_ref,
               'page_commit': subprocess.check_output(['git', 'rev-parse', args.source_ref or 'HEAD'], text=True).strip(),
               'page_sha256': hashlib.sha256(page.encode()).hexdigest(),
               'catalog_entries': len(entries), 'browser': str(chrome), 'version': subprocess.check_output([str(chrome), '--version'], text=True).strip(),
               'view': args.view, 'mode': args.mode, 'remote_cards': args.cards, 'loading_policy': args.loading_policy, 'timeout_seconds': TIMEOUT, 'runs': []}
    for count in args.counts:
        if not 0 <= count <= len(entries):
            parser.error('count outside catalog')
        folder = out / f'{args.view}-{args.mode}-{count}'
        folder.mkdir(exist_ok=True)
        target = folder / 'page.html'
        text = variant(source, entries, count)
        target.write_text(text)
        actual = len(set(re.findall(r'src="media/ai-icons/([^"]+)"', text)))
        if actual != count:
            parser.error(f'fixture has {actual} images, requested {count}')
        print(f'START {args.view} {args.mode} {count} icons', flush=True)
        result = {'icons': count, 'png_bytes': sum(icons[e['id']]['bytes'] for e in entries[:count]),
                  'unique_rgba_bytes': count * 64 * 64 * 4, 'html_bytes': target.stat().st_size, 'load_before': list(os.getloadavg()), **run(chrome, target, folder, args.mode)}
        results['runs'].append(result)
        (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
        print(json.dumps({k: result[k] for k in ('icons', 'wall_seconds', 'browser_exit_seconds', 'returncode_before_cleanup', 'timeout', 'stdout_bytes', 'cpu_seconds')}), flush=True)
    if any(r['timeout'] or r['returncode_before_cleanup'] != 0 or not r['report_present'] for r in results['runs']):
        raise SystemExit(1)


if __name__ == '__main__':
    main()
