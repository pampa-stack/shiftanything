// Run: CHROME_BIN=<chromium> REQUIRE_CHROME=1 node --test tools/tests/test_menu_senza_in_arrivo.mjs
// Le pagine vere del launcher (Tauri) in un browser: nel menu ci sono solo le cinque sezioni che funzionano, nessuna dice
// «In arrivo», le frecce le percorrono e ogni sezione si apre senza mostrare una voce «In arrivo» (13 dic 2026, richiesta di Pampa).
// Il codice dei prodotti spenti resta in sezioni_tauri.py dietro PRODOTTI_IN_ARRIVO e lo provano gli altri test_sezioni_*.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {extname, join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {waitFor} from './wait_for.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
if (process.env.REQUIRE_CHROME === '1' && !chrome) throw new Error('REQUIRE_CHROME=1 ma Chromium non trovato (imposta CHROME_BIN)');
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
const SECTIONS = ['app', 'repo', 'ai', 'explain', 'creator'];

async function withPage(language, width, fn) {
  await new Promise(resolve => server.listen(0, resolve));
  const profile = join('/tmp', `menu-senza-in-arrivo-${language}-${process.pid}-${Date.now()}`);
  const browser = spawn(chrome, ['--headless', '--disable-gpu', '--no-sandbox', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'], {stdio: ['ignore', 'ignore', 'pipe'], detached: true});
  let ws;
  try {
    const debugPort = await new Promise((resolve, reject) => {
      const limite = setTimeout(() => reject(new Error('DevTools non parte')), 15000);
      browser.stderr.on('data', chunk => {
        const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/);
        if (m) { clearTimeout(limite); resolve(m[1]); }
      });
    });
    const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
    ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise(resolve => ws.addEventListener('open', resolve));
    let id = 0;
    const waiting = new Map();
    ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
    const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
    const run = async expression => {
      const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
      if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
      return result.result?.result?.value;
    };
    await send('Page.enable');
    await send('Emulation.setDeviceMetricsOverride', {width, height: 800, deviceScaleFactor: 1, mobile: false});
    await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
    await waitFor(async () => assert.equal(await run("document.querySelector('.app')?.dataset.section"), 'app'), {timeout: 30000});
    await fn({run, send});
  } finally {
    ws?.close();
    await closeChromeProfile(browser, profile);
    await new Promise(resolve => server.close(resolve));
  }
}

// Gli elementi che si vedono (hanno una casella disegnata) e dicono «In arrivo»; i tasti Installa disattivati delle schede AI di terzi non contano.
const VISIBLE_SOON = `(() => [...document.querySelectorAll('body *')]
  .filter(e => e.getClientRects().length && !e.closest('[data-ai-install], script, style, template') && !e.classList.contains('sr-only')
    && [...e.childNodes].some(n => n.nodeType === 3 && /in arrivo|coming soon/i.test(n.textContent)))
  .map(e => e.tagName + '.' + e.className + ': ' + e.textContent.trim().slice(0, 60)))()`;

for (const language of ['it', 'en']) {
  test(`${language}: il menu ha cinque sezioni, nessuna «In arrivo», e ognuna si apre senza voci «In arrivo»`, {skip: !chrome && 'no Chromium'}, async () => {
    await withPage(language, 1280, async ({run}) => {
      assert.deepEqual(await run("[...document.querySelectorAll('.sections .section-tab')].map(b => b.dataset.sectionTab)"), SECTIONS);
      assert.equal(await run("document.querySelectorAll('.sections .soon-tag, .sections [aria-disabled=true], .sections [role=separator]').length"), 0);
      assert.equal(await run("document.querySelector('[data-prompticraft-panel], [data-section-tab=prompticraft], script[src*=prompticraft]')"), null);
      assert.deepEqual(await run(VISIBLE_SOON), [], 'prima di aprire altro');
      for (const section of SECTIONS) {
        await run(`document.querySelector('[data-section-tab="${section}"]').click()`);
        await waitFor(async () => assert.equal(await run("document.querySelector('.app').dataset.section"), section));
        await sleep(200);
        assert.deepEqual(await run(VISIBLE_SOON), [], `sezione ${section}`);
      }
      // le frecce percorrono le cinque voci e tornano all'inizio (nessuna voce spenta nel mezzo)
      await run("document.querySelector('[data-section-tab=app]').click(); document.querySelector('[data-section-tab=app]').focus()");
      const order = [];
      for (let i = 0; i < 5; i++) {
        await run("document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key: 'ArrowRight', bubbles: true, cancelable: true}))");
        order.push(await run("document.activeElement.dataset.sectionTab"));
      }
      assert.deepEqual(order, ['repo', 'ai', 'explain', 'creator', 'app']);
    });
  });
}
