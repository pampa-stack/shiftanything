// Run: node --test tools/tests/test_sezioni_highlight.mjs
// #225 + #226: the section bar of the real pages (frontend/it.html, en.html +
// catalog.js) in a real browser. The open section is the only one with
// aria-current="page" (App and Explain open their view, AI/Creator/Promptcraft
// stay "Coming soon" and never take the highlight), and at 900/1280/1440 px
// every section voice stays on one row inside the 46 px bar with nothing
// scrolling sideways. Needs Chrome or Chromium (CHROME_BIN); without one the
// tests are skipped, not passed.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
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

async function openPage(port, debugPort, language, width) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  // La pagina pesa 11 MB: la barra è in testa ma il pannello è in fondo, e catalog.js
  // accende la sezione solo dopo il parse. Si aspetta tutto prima di toccare la pagina.
  for (let i = 0; i < 200 && !(await run("document.querySelectorAll('.sections .section-tab').length === 5 && !!document.querySelector('[data-explain-panel]') && !!document.querySelector('.app').dataset.section")); i++) await sleep(250);
  await sleep(800);
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}

const stateOf = `(() => { const tabs = [...document.querySelectorAll('.sections .section-tab')];
  const current = tabs.filter(tab => tab.hasAttribute('aria-current'));
  return {count: current.length, text: current.map(tab => tab.firstChild.textContent),
    section: document.querySelector('.app').dataset.section,
    panel: !document.querySelector('[data-explain-panel]').hidden,
    body: !document.querySelector('.app > .body').hidden, bar: !document.querySelector('.app > .bar').hidden,
    status: document.querySelector('[data-section-status]').textContent}; })()`;
const layoutOf = `(() => { const items = [...document.querySelectorAll('.sections .section-tab')];
  const boxes = items.map(e => { const r = e.getBoundingClientRect(); return {left: r.left, right: r.right, height: r.height}; });
  const settings = document.querySelector('.settings-link').getBoundingClientRect();
  return {inside: boxes.every(box => box.left >= 0 && box.right <= innerWidth && box.height > 0),
    tops: boxes.map(box => Math.round(box.top)),
    scroll: document.documentElement.scrollWidth <= innerWidth && document.body.scrollWidth <= innerWidth,
    header: document.querySelector('.top').getBoundingClientRect().height,
    settings: [settings.width, settings.height]}; })()`;
const click = selector => `document.querySelector(${JSON.stringify(selector)}).click()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `highlight-test-${process.pid}`);
  const args = ['--headless=new', '--no-sandbox', '--disable-gpu', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'];
  const browser = spawn(chrome, args, {stdio: ['ignore', 'ignore', 'pipe']});
  test.browser = browser;
  await new Promise((resolve, reject) => {
    browser.stderr.on('data', chunk => { const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/); if (m) { test.debugPort = m[1]; resolve(); } });
    setTimeout(() => reject(new Error('DevTools non parte')), 15000);
  });
});
test.after(async () => {
  if (test.browser) { const exited = new Promise(resolve => test.browser.once('exit', resolve)); test.browser.kill(); await Promise.race([exited, sleep(5000)]); }
  server.close();
});

if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';

for (const language of ['it', 'en']) {
  test(`${language}: aria-current segue solo la sezione aperta`, {skip, timeout: 300000}, async () => {
    const page = await openPage(server.address().port, test.debugPort, language, 1440);
    try {
      const announced = language === 'it' ? 'Sezione Explain' : 'Explain section';
      let state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['App'], 'app'], 'all\u2019inizio una sola voce accesa: App');
      assert.deepEqual([state.panel, state.body, state.bar], [false, true, true]);
      await page.run(click('[data-section-tab="explain"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['Explain'], 'explain'], 'aperta Explain, la voce accesa è Explain');
      assert.deepEqual([state.panel, state.body, state.bar], [true, false, false], 'il pannello comune si vede, il catalogo no');
      assert.ok(state.status.includes(announced), `annuncio: ${state.status}`);
      await page.run(click('[data-section-tab="app"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['App'], 'app'], 'tornati alle App');
      assert.deepEqual([state.panel, state.body, state.bar], [false, true, true]);
      await page.run(click('[data-section-soon="ai"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text], [1, ['App']], 'una voce spenta non prende la voce accesa');
      await page.run(click('[data-section-soon="creator"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text], [1, ['App']]);
    } finally {
      await page.close();
    }
  });

  for (const width of [900, 1280, 1440]) {
    test(`${language}: barra su una riga e niente scorrimento a ${width} px`, {skip, timeout: 300000}, async () => {
      for (const section of ['app', 'explain']) {
        const page = await openPage(server.address().port, test.debugPort, language, width);
        try {
          await page.run(click(section === 'app' ? '[data-section-tab="app"]' : '[data-section-tab="explain"]'));
          await sleep(600);
          const layout = await page.run(layoutOf);
          assert.equal(layout.inside, true, `${section}: tutte le voci dentro la finestra a ${width} px`);
          assert.ok(new Set(layout.tops).size === 1, `${section}: una sola riga a ${width} px: ${layout.tops}`);
          assert.equal(layout.header, 46, `${section}: la barra resta da 46 px a ${width} px`);
          assert.equal(layout.scroll, true, `${section}: niente scorrimento laterale a ${width} px`);
          assert.ok(layout.settings[0] >= 27 && layout.settings[1] >= 27, `${section}: impostazioni non schiacciate: ${layout.settings}`);
        } finally {
          await page.close();
        }
      }
    });
  }
}
