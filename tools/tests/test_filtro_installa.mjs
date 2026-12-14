// Run: node --test tools/tests/test_filtro_installa.mjs
// #473: the filter «Si installano qui» shows the apps offered «Installa» on this system, the list the backend also counts in the
// status bar (#468), even when no release has been read from GitHub yet (the inventory is empty, like in a new profile).
// Needs Chrome or Chromium (CHROME_BIN); without one the test is skipped, not passed.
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

async function filtered(language, {toggle = true} = {}) {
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
  const filter = '.install-filter';
  await waitFor(async () => assert.equal(await run(`!!document.querySelector('${filter}') && !document.querySelector('${filter}').disabled`), true), {timeout: 120000});
  if (toggle) await run(`document.querySelector('${filter}').click()`);
  const visible = "[...document.querySelectorAll('.catalog-grid .cell')].filter(c=>!c.hidden).map(c=>c.dataset.app).sort()";
  const button = id => run(`(() => { const b = document.querySelector('.catalog-grid .cell[data-app="${id}"] [data-native-app]'); return b ? {text: b.textContent.trim(), disabled: b.disabled, reason: b.parentElement.querySelector('.install-reason')?.textContent.trim() ?? ''} : null; })()`);
  return {visible: () => run(visible), button, close: async () => { ws.close(); await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); }};
}

for (const language of ['it', 'en']) {
  test(`${language}: il filtro mostra le app con Installa anche se nessuna release è stata letta`, {skip, timeout: 300000}, async () => {
    Object.assign(state, {offered: first, installed: [], blocked: {}, reasons: {}});
    const page = await filtered(language);
    await waitFor(async () => assert.deepEqual(await page.visible(), [...first].sort()), {timeout: 60000});
    await page.close();
  });

  // #477: «Si installano qui» = Installa oppure già installate (Apri); non quelle che mostrano un motivo, il download manuale o «Non supportata».
  test(`${language}: il filtro tiene le app installate e toglie quelle con un motivo o non supportate`, {skip, timeout: 300000}, async () => {
    const [blocked, reasoned, ok1, ok2] = first;
    const installed = apps.find(app => !first.includes(app.id) && app.id !== 'powertoys').id;
    Object.assign(state, {offered: [...first, 'powertoys'], installed: [installed], blocked: {[blocked]: 'no_package'}, reasons: {[reasoned]: 'unchecked'}});
    const page = await filtered(language);
    const expected = [...first.filter(id => id !== blocked && id !== reasoned), installed].sort();
    await waitFor(async () => assert.deepEqual(await page.visible(), expected, 'Apri sì; motivo, blocco e «non supportata» no'), {timeout: 60000});
    assert.ok(expected.includes(ok1) && expected.includes(ok2) && !expected.includes('powertoys'));
    await page.close();
  });

  // #642: the App section itself (no click on «Si installano qui») lists the apps the list offers «Installa» on this system, plus the installed ones.
  // No package, no card: an app whose «Installa» is off for a reason that does not pass by itself leaves the section; only GitHub's request limit
  // keeps it, turned off with its reason, never «GitHub releases». Rule changed with the live proof on Windows (11 cards with «Installa» off).
  test(`${language}: la sezione App tiene le offerte, toglie quelle con un motivo che non passa da solo, e col limite di GitHub resta spenta col motivo`, {skip, timeout: 300000}, async () => {
    const [blocked, reasoned, limited] = first;
    const installed = apps.find(app => !first.includes(app.id) && app.id !== 'powertoys').id;
    Object.assign(state, {offered: [...first, 'powertoys'], installed: [installed], blocked: {[blocked]: 'no_package', [limited]: 'github_limit'}, reasons: {[reasoned]: 'unchecked'}});
    const page = await filtered(language, {toggle: false});
    const expected = [...first.filter(id => id !== blocked && id !== reasoned), installed].sort();
    await waitFor(async () => assert.deepEqual(await page.visible(), expected, 'in App: le offerte con Installa o col limite di GitHub e le installate; «non supportata» e i motivi duraturi no'), {timeout: 60000});
    const install = language === 'it' ? 'Installa' : 'Install';
    await waitFor(async () => {
      const button = await page.button(limited);
      assert.equal(button.text, install, 'resta «Installa»');
      assert.equal(button.disabled, true, 'spento');
      assert.ok(!/GitHub|Rilasci|releases|Fonte ufficiale|Official source/.test(button.text), 'niente download altrove');
      assert.notEqual(button.reason, '', 'dice il motivo');
    }, {timeout: 60000});
    await page.close();
  });
}
