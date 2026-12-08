// Run: node --test tools/tests/test_sezioni_app_campi.mjs
// #220: in the App section the search field and the filter selects have a border
// of at least 3:1 against the background behind them. #221: at 900, 1280 and
// 1440 px the App section does not scroll sideways
// (document.documentElement.scrollWidth <= innerWidth), in it and en.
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
  for (let i = 0; i < 200 && !(await run("document.querySelector('.app')?.dataset.section === 'app' && document.querySelectorAll('.catalog-filters select').length > 2")); i++) await sleep(250);
  await sleep(400);
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}

// Same contrast as test_sezioni_ai.mjs: a border against the first opaque background behind the field.
const fieldsOf = `(() => {
  const parse = value => { const m = String(value).match(/rgba?\\(([^)]+)\\)/); if (!m) return null; const [r, g, b, a = 1] = m[1].split(/[ ,\\/]+/).filter(Boolean).map(Number); return {r, g, b, a}; };
  const light = ({r, g, b}) => { const f = v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const ratio = (a, b) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const background = element => { for (let node = element; node; node = node.parentElement) { const c = parse(getComputedStyle(node).backgroundColor); if (c && c.a > 0.99) return c; } return {r: 8, g: 9, b: 10, a: 1}; };
  const fields = [...document.querySelectorAll('.bar input, .bar select, .catalog-filters select')].filter(el => el.getClientRects().length > 0);
  return fields.map(el => ({
    name: el.hasAttribute('data-catalog-search') ? 'search' : (el.getAttribute('data-filter') || el.tagName),
    ratio: ratio(parse(getComputedStyle(el).borderTopColor), background(el.parentElement)),
  }));
})()`;
const scrollOf = `document.documentElement.scrollWidth <= innerWidth && document.body.scrollWidth <= innerWidth`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `app-campi-${process.pid}`);
  test.profile = profile;
  const browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'], {detached: true, stdio: ['ignore', 'ignore', 'pipe']});
  test.browser = browser;
  try {
    await new Promise((resolve, reject) => {
      browser.stderr.on('data', chunk => { const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/); if (m) { test.debugPort = m[1]; clearTimeout(limite); resolve(); } });
      const limite = setTimeout(() => reject(new Error('DevTools non parte')), 15000);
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
  test(`${language}: campi della App almeno 3:1 e niente scorrimento`, {skip, timeout: 300000}, async () => {
    const page = await openPage(server.address().port, test.debugPort, language);
    try {
      const fields = await page.run(fieldsOf);
      assert.ok(fields.length >= 4, `campi visibili della App (ricerca e select): ${JSON.stringify(fields)}`);
      for (const field of fields) {
        assert.ok(field.ratio >= 3, `bordo di ${field.name} sotto 3:1: ${field.ratio}`);
      }
      for (const width of [900, 1280, 1440]) {
        await page.send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
        await sleep(300);
        const scrolled = await page.run(scrollOf);
        assert.equal(scrolled, true, `App a ${width} px: niente scorrimento laterale`);
        const again = await page.run(fieldsOf);
        for (const field of again) {
          assert.ok(field.ratio >= 3, `bordo di ${field.name} a ${width} px sotto 3:1: ${field.ratio}`);
        }
      }
    } finally {
      await page.close();
    }
  });
}
