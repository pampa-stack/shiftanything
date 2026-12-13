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
const server = createServer((request, response) => {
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
