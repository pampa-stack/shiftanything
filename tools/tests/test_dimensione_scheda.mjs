// Run: node --test tools/tests/test_dimensione_scheda.mjs
// #480: the card of an app only for macOS, opened on Linux, never says «Size unavailable · Linux»: it shows the size for the system it supports
// (or nothing). Needs Chrome or Chromium (CHROME_BIN); without one the test is skipped, not passed.
import {readFileSync, mkdirSync, mkdtempSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {waitFor} from './wait_for.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const apps = JSON.parse(readFileSync(join(root, 'crates/core/curated.json'), 'utf8'));
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};
const first = apps.slice(0, 40).filter((_, index) => index % 4 === 0).map(app => app.id);
// What the fake backend says now; a test sets it before it opens the page.
const state = {offered: first, installed: [], blocked: {}, reasons: {}};
const snapshot = () => ({lifecycle_enabled: true, platform: {os: 'Linux'}, release_assets: {}, pending: null, offer_open_after_install: false, progress: {},
  favorites: [], verified_installs: state.offered, offered_installs: state.offered, install_blocked: state.blocked, install_reasons: state.reasons,
  inventory: {apps: state.installed.map(id => ({id, detected: true, installed: true, compatible: true, installable: true, update_available: false})), results: {}, updated_at: 0},
  install_checks_pending: [], open_for_update: false, quitting_for_update: false});
function invoke(cmd) {
  if (cmd === 'catalog_snapshot') return apps;
  if (cmd === 'native_snapshot') return snapshot();
  if (cmd === 'discovery_data') return {intents: [], work: {kits: [], rankings: [], confirmed: {checked_on: '2026-01-01', rows: []}}};
  if (cmd === 'ai_install_states') return {};
  return null;
}
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      response.setHeader('Content-Type', 'application/json');
      response.end(JSON.stringify({ok: invoke(JSON.parse(body).cmd)}));
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(readFileSync(join(front, path)));
  } catch { response.statusCode = 404; response.end(); }
});

let browser, profile, debugPort;
test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'filtro-installa-'));
  debugPort = 9400 + Math.floor(Math.random() * 400);
  browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', '--no-first-run', `--remote-debugging-port=${debugPort}`, `--user-data-dir=${profile}`, 'about:blank'], {detached: true, stdio: 'ignore'});
  let ready = false;
  for (let i = 0; i < 240 && !ready; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); ready = true; } catch { await sleep(250); } }
  if (!ready) throw new Error('DevTools non parte entro 60 s');
});
test.after(async () => { server.close(); await closeChromeProfile(browser, profile); });

if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';

async function cardSize(language, app) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  const shim = "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>j.ok)},event:{listen:async()=>()=>{}}};";
  await send('Page.enable');
  await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  // The page has run the native loop once when the filter button is on.
  await waitFor(async () => assert.equal(await run("!!document.querySelector('.install-filter') && !document.querySelector('.install-filter').disabled"), true), {timeout: 120000});
  const text = await run(`document.querySelector('.catalog-grid .cell[data-app="${app}"] .release-meta > div:last-child > div:last-child')?.textContent`);
  ws.close();
  await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`);
  return text;
}

for (const language of ['it', 'en']) {
  test(`${language}: la scheda di un'app solo Mac su Linux non dice «non disponibile» per Linux`, {skip, timeout: 300000}, async () => {
    Object.assign(state, {offered: first, installed: [], blocked: {}, reasons: {}});
    const text = await cardSize(language, 'rectangle');
    assert.ok(text && /macOS/.test(text), `la dimensione per il sistema supportato: ${text}`);
    assert.ok(!/Linux|non rilevata|unavailable|non disponibile/i.test(text), `niente «non disponibile» del sistema sbagliato: ${text}`);
  });
}
