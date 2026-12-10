// Run: node --test tools/tests/test_peso_download.mjs
// #203: on every visible catalog card the download-size box and the buttons
// do not intersect, in it and en, at 900, 1280 and 1440 px.
// Needs Chrome or Chromium (CHROME_BIN); without one the tests are skipped, not passed.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf', '.webp': 'image/webp'};
const server = createServer((request, response) => {
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

async function openPage(port, debugPort, language) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  for (let i = 0; i < 200 && !(await run("!!document.querySelector('.catalog-grid .cell[data-app=\"craft-anything\"]')")); i++) await sleep(250);
  await run('document.fonts.ready');
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}

// The size column (label + value) against each button. A touch of the edges is not an overlap.
const overlapsOf = `(() => {
  const labels = new Set(['Dimensione download', 'Download size', 'Peso download']);
  const box = el => { const r = el.getBoundingClientRect(); return {left: r.left, top: r.top, right: r.right, bottom: r.bottom}; };
  const shown = el => { const r = el.getBoundingClientRect(); return el.getClientRects().length > 0 && r.width > 0 && r.height > 0; };
  const overlaps = [];
  let checked = 0;
  let craft = false;
  for (const cell of document.querySelectorAll('.catalog-grid .cell')) {
    if (!shown(cell)) continue;
    const size = [...cell.querySelectorAll('.release-meta > div')].find(div => labels.has(div.firstElementChild?.textContent.trim()));
    const buttons = [...cell.querySelectorAll('.c-acts button, .c-acts .btn')].filter(shown);
    if (!size || !shown(size) || !buttons.length) continue;
    checked += 1;
    if (cell.dataset.app === 'craft-anything') craft = true;
    const sizeBox = box(size);
    for (const button of buttons) {
      const buttonBox = box(button);
      const w = Math.min(sizeBox.right, buttonBox.right) - Math.max(sizeBox.left, buttonBox.left);
      const h = Math.min(sizeBox.bottom, buttonBox.bottom) - Math.max(sizeBox.top, buttonBox.top);
      if (w > 0.5 && h > 0.5) overlaps.push({id: cell.dataset.app, button: button.textContent.trim(), w: Math.round(w * 10) / 10, h: Math.round(h * 10) / 10});
    }
  }
  return {checked, craft, overlaps};
})()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `peso-download-${process.pid}`);
  test.profile = profile;
  const browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'], {detached: true, stdio: ['ignore', 'ignore', 'pipe']});
  test.browser = browser;
  try {
    await new Promise((resolve, reject) => {
      browser.stderr.on('data', chunk => { const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/); if (m) { test.debugPort = m[1]; clearTimeout(limite); resolve(); } });
      const limite = setTimeout(() => reject(new Error('DevTools non parte')), 20000);
    });
  } catch (error) {
    await closeChromeProfile(browser, profile).catch(() => {});  // Chrome che non parte non deve restare vivo (#350); non copre l'errore originale
    throw error;
  }
});
test.after(async () => {
  server.close();
  await closeChromeProfile(test.browser, test.profile);
});

if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';

for (const language of ['it', 'en']) {
  test(`${language}: il peso del download non copre i pulsanti`, {skip, timeout: 300000}, async () => {
    const page = await openPage(server.address().port, test.debugPort, language);
    try {
      for (const width of [900, 1280, 1440]) {
        await page.send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
        await sleep(300);
        const found = await page.run(overlapsOf);
        assert.ok(found.checked > 0, `${language} a ${width} px: nessuna scheda con il peso del download`);
        assert.equal(found.craft, true, `${language} a ${width} px: Craft Anything non è tra le schede misurate`);
        assert.equal(found.overlaps.length, 0, `${language} a ${width} px: ${found.overlaps.length} schede sovrapposte, prime ${JSON.stringify(found.overlaps.slice(0, 5))}`);
      }
    } finally {
      await page.close();
    }
  });
}
