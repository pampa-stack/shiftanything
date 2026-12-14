// Run: node --test tools/tests/test_solo_installa.mjs
// #642: the App section lists only the apps that have «Installa» on the system of the person looking, for the web page
// (no launcher behind it) on macOS, Linux and Windows. The list is `installabili.json`, made by `tools/installabili_sistema.py`.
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
const file = JSON.parse(readFileSync(join(front, 'installabili.json'), 'utf8'));
const cards = JSON.parse(readFileSync(join(root, 'crates/core/curated.json'), 'utf8'));
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.json': 'application/json', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};
let listStatus = 200;
// The launcher side, mocked for the last test: what `native_snapshot` answers (the Rust codes are proved by the crate tests).
let nativeSnapshot = null;
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      const out = cmd === 'native_snapshot' ? nativeSnapshot : cmd === 'catalog_snapshot' ? cards : cmd === 'set_favorite' ? [] : null;
      response.end(JSON.stringify({ok: out}));
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  if (path === 'installabili.json' && listStatus !== 200) { response.statusCode = listStatus; response.end(); return; }
  try {
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(readFileSync(join(front, path)));
  } catch { response.statusCode = 404; response.end(); }
});
const systems = {
  macos: {ua: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36', platform: 'macOS', legacy: 'MacIntel'},
  linux: {ua: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36', platform: 'Linux', legacy: 'Linux x86_64'},
  windows: {ua: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36', platform: 'Windows', legacy: 'Win32'},
};

let browser, profile, debugPort;
test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'solo-installa-'));
  debugPort = 9800 + Math.floor(Math.random() * 400);
  browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', '--no-first-run', `--remote-debugging-port=${debugPort}`, `--user-data-dir=${profile}`, 'about:blank'], {detached: true, stdio: 'ignore'});
  let ready = false;
  for (let i = 0; i < 240 && !ready; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); ready = true; } catch { await sleep(250); } }
  if (!ready) throw new Error('DevTools non parte entro 60 s');
});
test.after(async () => { server.close(); await closeChromeProfile(browser, profile); });

if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';

async function visibleApps(language, system, expected, {failFirst = false} = {}) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  const {ua, platform, legacy} = systems[system];
  await send('Page.enable');
  await send('Emulation.setUserAgentOverride', {userAgent: ua, platform: legacy, userAgentMetadata: {platform, platformVersion: '14.0.0', architecture: 'x86', model: '', mobile: false}});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false});
  if (failFirst) listStatus = 500;
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  const visible = "[...document.querySelectorAll('.catalog-grid .cell')].filter(c=>!c.hidden).map(c=>c.dataset.app).sort()";

  // The page paints all cards before its script runs: wait until the list has been applied, then judge.
  const counter = "Number(document.querySelector('[data-result-count]')?.textContent ?? -1)";
  let error;
  if (failFirst) {
    const state = "(() => { const box = document.querySelector('.install-list-error'); return box && !box.hidden ? box.textContent : ''; })()";
    await waitFor(async () => assert.notEqual(await run(state), '', 'la pagina non dice che l\'elenco non si legge'), {timeout: 180000});
    error = {text: await run(state), shown: await run(visible), count: await run(counter)};
    listStatus = 200;
    await run("document.querySelector('.install-list-error button').click()");
  }
  await waitFor(async () => assert.equal(await run(counter), expected.length, 'la pagina non ha ancora applicato la lista'), {timeout: 180000});
  await sleep(1000);
  const apps = await run(visible);
  const count = await run(counter);
  ws.close();
  await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`);
  return {apps, count, error};
}

test('le schede senza Installa su nessun sistema sono nel feed Repo (e nel catalogo solo se SH*FTER o Explain le citano)', () => {
  const anywhere = new Set(Object.values(file.systems).flat());
  const feed = new Set(readFileSync(join(root, 'data/repo/spostate-da-app.jsonl'), 'utf8').split('\n').filter(Boolean).map(line => JSON.parse(line).repo.toLowerCase()));
  const github = card => /^https:\/\/github\.com\/[^/]+\/[^/]+$/.test(card.repo);
  const unlisted = cards.filter(card => !anywhere.has(card.id) && github(card) && !feed.has(card.repo.toLowerCase()));
  assert.deepEqual(unlisted.map(card => card.id), [], 'schede senza Installa che non sono nel feed Repo (tools/sposta_schede_repo.py)');
});

for (const language of ['it', 'en']) {
  for (const system of Object.keys(systems)) {
    test(`${language} · ${system}: in App 0 app senza Installa per questo sistema, e tutte quelle con Installa`, {skip, timeout: 300000}, async () => {
      const offered = new Set(file.systems[system]);
      const onPage = cards.filter(card => offered.has(card.id)).map(card => card.id).sort();
      const {apps, count} = await visibleApps(language, system, onPage);
      assert.deepEqual(apps.filter(app => !offered.has(app)), [], 'app visibili senza Installa su questo sistema');
      assert.deepEqual(apps, onPage, 'ogni app con Installa su questo sistema è in App');
      assert.equal(count, onPage.length, 'il contatore dice quante sono');
    });
  }
}

test('se installabili.json non si legge la sezione App lo dice con un tasto Riprova, non resta vuota in silenzio', {skip, timeout: 300000}, async () => {
  const offered = new Set(file.systems.linux);
  const onPage = cards.filter(card => offered.has(card.id)).map(card => card.id).sort();
  try {
    const {apps, error} = await visibleApps('it', 'linux', onPage, {failFirst: true});
    assert.match(error.text, /elenco/i);
    assert.match(error.text, /Riprova/);
    assert.deepEqual(error.shown, [], 'con l\'elenco illeggibile non si mostra nessuna scheda senza Installa');
    assert.deepEqual(apps, onPage, 'dopo Riprova arriva l\'elenco');
  } finally { listStatus = 200; }
});

// Runtime rule of the App section in the launcher: no package, no card. A card of the list whose «Installa» turns off for a reason that does
// not pass by itself leaves the section on this system; it stays with the reason only for GitHub's request limit, which ends by itself.
// An app outside the list never shows; an installed one stays with its state.
test('nel launcher una scheda dell\'elenco senza pacchetto esce da App, quella col limite di GitHub resta col motivo, una fuori elenco non compare', {skip, timeout: 600000}, async () => {
  const pool = cards.filter(card => card.delivery === 'desktop' && !card.remote && !card.platform_scope_complete).map(card => card.id);
  const [ok, noPackage, notChecked, fileGone, limited, outside, installedBlocked] = pool.slice(0, 7);
  const snapshot = {
    lifecycle_enabled: true, platform: {os: 'Windows', arch: 'X64'}, release_assets: {}, pending: null, offer_open_after_install: false,
    progress: {}, favorites: [], open_for_update: [], quitting_for_update: false,
    verified_installs: [ok], offered_installs: [ok, noPackage, notChecked, fileGone, limited, installedBlocked],
    install_checks_pending: [],
    // The list the catalog carries says 558, as on the proof machine: the line at the bottom must say what the section shows, not this.
    catalog: {source: 'bundled', sequence: 1, date: '2026-12-13', platform_count: 558, needs_update: 0, age_days: 0, stale: false, reason: 'older'},
    install_reasons: {},
    install_blocked: {[noPackage]: 'no_package', [notChecked]: 'release_not_checked', [fileGone]: 'checked_file_gone', [limited]: 'github_limit', [installedBlocked]: 'no_package'},
    inventory: {updated_at: 0, results: {}, apps: [
      {id: ok, detected: true, installed: false, compatible: true, installable: true, update_available: false},
      {id: installedBlocked, detected: true, installed: true, compatible: true, installable: false, update_available: false, can_open: true},
    ]},
  };
  nativeSnapshot = snapshot;
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  const shim = "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};";
  await send('Page.enable');
  await send('Network.enable');
  await send('Network.setCacheDisabled', {cacheDisabled: true});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/en.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  const visible = "[...document.querySelectorAll('.catalog-grid .cell')].filter(c=>!c.hidden).map(c=>c.dataset.app).sort()";
  try {
    // The list of the launcher: ok and limited stay, installedBlocked stays as an installed app; the three with a lasting reason and the one
    // outside the list are not in the section.
    await waitFor(async () => assert.deepEqual(await run(visible), [ok, limited, installedBlocked].sort()), {timeout: 180000});
    const card = appId => `.catalog-grid .cell[data-app="${appId}"]`;
    assert.equal(await run(`document.querySelector(${JSON.stringify(card(limited) + ' [data-native-app]')}).disabled`), true, 'github_limit: «Installa» spento');
    assert.match(await run(`document.querySelector(${JSON.stringify(card(limited) + ' .install-reason')})?.textContent ?? ''`), /GitHub.s request limit/, 'github_limit: dice il motivo');
    // The line at the bottom and the counter at the top say the number of cards the section shows (3), and fall together when one leaves (2).
    const numbers = "(() => ({line: document.querySelector('[data-catalog-info]')?.textContent ?? '', counter: Number(document.querySelector('[data-result-count]')?.textContent ?? -1)}))()";
    await waitFor(async () => {
      const {line, counter} = await run(numbers);
      assert.equal(counter, 3);
      assert.match(line, /· 3 apps for Windows ·/, line);
    }, {timeout: 60000});
    nativeSnapshot = {...snapshot, install_blocked: {...snapshot.install_blocked, [ok]: 'no_package'}, verified_installs: [], inventory: {...snapshot.inventory, apps: snapshot.inventory.apps.filter(app => app.id !== ok)}};
    await waitFor(async () => {
      const {line, counter} = await run(numbers);
      assert.equal(counter, 2, 'il contatore in alto cala');
      assert.match(line, /· 2 apps for Windows ·/, `la riga di stato cala con il contatore: ${line}`);
    }, {timeout: 60000});
    nativeSnapshot = snapshot;
    // Once the limit ends the card has «Installa» on again, still in the section.
    nativeSnapshot = {...snapshot, install_blocked: {...snapshot.install_blocked, [limited]: undefined}, verified_installs: [ok, limited],
      inventory: {...snapshot.inventory, apps: [...snapshot.inventory.apps, {id: limited, detected: true, installed: false, compatible: true, installable: true, update_available: false}]}};
    await waitFor(async () => assert.equal(await run(`document.querySelector(${JSON.stringify(card(limited) + ' [data-native-app]')}).disabled`), false), {timeout: 60000});
    assert.ok((await run(visible)).includes(limited));
    assert.ok(!(await run(visible)).includes(outside), 'una scheda fuori dall\'elenco non compare');
  } finally { ws.close(); await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); nativeSnapshot = null; }
});
