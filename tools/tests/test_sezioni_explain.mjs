// Run: node --test tools/tests/test_sezioni_explain.mjs
// The Explain panel (#213) in a real browser: catalog from ee/spiegazioni, search, the two real levels,
// FAQ only at base level, back-focus. The section is still "Coming soon" in the bar, so the test shows
// the hidden panel directly. Needs Chrome or Chromium (CHROME_BIN); without one the tests are skipped.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const read = path => JSON.parse(readFileSync(join(root, path), 'utf8'));
const explained = read('crates/core/curated.json').length;
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};
const server = createServer((request, response) => {
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

test('explain: catalogo, ricerca, livelli e ritorno del fuoco', {skip: !chrome && 'no Chromium'}, async () => {
  await new Promise(resolve => server.listen(0, resolve));
  const profile = join('/tmp', `explain-test-${process.pid}`);
  const browser = spawn(chrome, ['--headless', '--disable-gpu', '--no-sandbox', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'], {detached: true, stdio: ['ignore', 'ignore', 'pipe']});
  let debugPort;
  await new Promise((resolve, reject) => {
    browser.stderr.on('data', chunk => { const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/); if (m) { debugPort = m[1]; resolve(); } });
    setTimeout(() => reject(new Error('DevTools non parte')), 15000);
  });
  try {
    const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
    const ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise(resolve => ws.addEventListener('open', resolve));
    let id = 0;
    const waiting = new Map();
    ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
    const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
    await send('Page.enable');
    await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/it.html`});
    const run = async expression => {
      const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
      if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
      return result.result?.result?.value;
    };
    for (let i = 0; i < 120 && !(await run("document.querySelectorAll('[data-explain-app]').length > 0")); i++) await sleep(250);
    await run(`document.querySelector('[data-section-tab="explain"]').click()`);
    await sleep(600);
    const shown = await run(`(() => { const p = document.querySelector('[data-explain-panel]');
      const current = [...document.querySelectorAll('.sections .section-tab')].filter(tab => tab.hasAttribute('aria-current'));
      return {cards: p.querySelectorAll('[data-explain-app]').length, pending: p.querySelectorAll('[data-explain-pending] li').length,
        panelHidden: p.hidden, bodyHidden: document.querySelector('.body').hidden, barHidden: document.querySelector('.app > .bar').hidden,
        levels: [...p.querySelectorAll('[data-explain-level]')].map(b => b.dataset.explainLevel),
        tab: document.querySelector('[data-section-tab="explain"]')?.firstChild.textContent,
        tabSoon: !!document.querySelector('[data-section-tab="explain"] .soon-tag'),
        current: current.map(tab => tab.firstChild.textContent)}; })()`);
    assert.ok(shown.cards > 200, `schede spiegate: ${shown.cards}`);
    assert.equal(shown.cards + shown.pending, explained);
    assert.deepEqual(shown.levels, ['base', 'advanced']);
    assert.equal(shown.panelHidden, false, 'il clic apre il pannello comune');
    assert.deepEqual([shown.bodyHidden, shown.barHidden], [true, true], 'il catalogo si nasconde');
    assert.equal(shown.tab, 'Explain', 'la voce Explain è nella barra comune');
    assert.equal(shown.tabSoon, false, 'la voce Explain non dice «In arrivo»');
    assert.deepEqual(shown.current, ['Explain'], 'il clic accende solo Explain con aria-current="page"');
    const detail = await run(`(() => { document.querySelector('[data-explain-app="handy"]').click(); const d = document.querySelector('[data-explain-detail]');
      return {blocks: [...d.querySelectorAll('.explain-block h3')].map(h => h.textContent), focus: document.activeElement?.textContent}; })()`);
    assert.deepEqual(detail.blocks.slice(0, 3), ['Logica', 'Codice', 'Design system']);
    const advanced = await run(`(() => { const b = document.querySelector('[data-explain-level="advanced"]'); b.focus(); b.click(); const d = document.querySelector('[data-explain-detail]');
      return {focusOnLevel: document.activeElement?.dataset?.explainLevel, first: d.querySelector('.explain-block li p').textContent}; })()`);
    assert.equal(advanced.focusOnLevel, 'advanced');
    assert.ok(advanced.first.length > 10);
    const back = await run(`(() => { document.querySelector('[data-explain-detail] .btn').click();
      return {detailHidden: document.querySelector('[data-explain-detail]').hidden, focus: document.activeElement?.dataset?.explainApp}; })()`);
    assert.equal(back.detailHidden, true);
    assert.equal(back.focus, 'handy');
    const search = await run(`(() => { const s = document.querySelector('[data-explain-search]'); s.value = 'handy'; s.dispatchEvent(new Event('input', {bubbles: true}));
      return {cards: document.querySelectorAll('[data-explain-app]').length, pendingEmpty: !document.querySelector('[data-explain-pending-empty]').hidden}; })()`);
    assert.equal(search.cards, 1);
    assert.equal(search.pendingEmpty, true);
    ws.close();
  } finally {
    server.close();
    await closeChromeProfile(browser, profile);
  }
});
