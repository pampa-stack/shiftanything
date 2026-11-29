// Run: node --test tools/tests/test_sezioni_ai.mjs
// The App and AI sections of the real pages (frontend/it.html, en.html + catalog.js + native.js), in a real browser: filters,
// search, sorting, Favorites and the disabled Install button give what a direct calculation on the data gives (#115).
// Needs Chrome or Chromium (CHROME_BIN, else google-chrome / chromium); without one the test is skipped, not passed.
import {readFileSync, mkdirSync, mkdtempSync, rmSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const read = path => JSON.parse(readFileSync(join(root, path), 'utf8'));
const apps = read('crates/core/curated.json');
const ai = read('crates/core/ai.json');
const programs = read('crates/core/ai-programmi.json').programs;
const categories = read('crates/core/ai-categorie.json').categories;
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};

const favorites = new Set();
let aiError = null;  // when set, the AI snapshot fails like a broken ai.json would
const snapshot = () => ({lifecycle_enabled: false, platform: {os: 'Linux'}, inventory: {apps: [], results: {}, updated_at: 0},
  release_assets: {}, pending: null, offer_open_after_install: false, progress: {}, favorites: [...favorites], verified_installs: [],
  install_checks_pending: [], open_for_update: false, quitting_for_update: false});
function invoke(cmd, args) {
  if (cmd === 'catalog_snapshot') return apps;
  if (cmd === 'ai_snapshot') return aiError ? {__error: aiError} : {checked_on: ai.checked_on, entries: ai.entries, programs, categories};
  if (cmd === 'native_snapshot') return snapshot();
  if (cmd === 'set_favorite') { args.favorite ? favorites.add(args.appId) : favorites.delete(args.appId); return [...favorites]; }
  if (cmd === 'discovery_data') return {intents: [], work: {kits: [], rankings: [], confirmed: {checked_on: ai.checked_on, rows: []}}};
  return null;
}
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd, args} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      const out = invoke(cmd, args || {});
      response.end(JSON.stringify(out?.__error ? {error: out.__error} : {ok: out}));
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});

let browser, profile, debugPort;
async function openPage(language) {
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
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  for (let i = 0; i < 160 && !(await run("!!document.querySelector('[data-catalog-info]')")); i++) await sleep(250);
  await sleep(800);
  return {run, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}

const visible = "[...document.querySelectorAll('.catalog-grid .cell')].filter(c=>!c.hidden).map(c=>c.dataset.app)";
const options = name => `[...document.querySelector('[data-filter=${name}]').options].map(o=>o.value).filter(Boolean).sort()`;
const choose = (name, value) => `(()=>{const s=document.querySelector('[data-filter=${name}]');s.value=${JSON.stringify(value)};s.dispatchEvent(new Event('change',{bubbles:true}))})()`;
const same = (actual, expected, message) => assert.deepEqual([...actual].sort(), [...expected].sort(), message);

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'sezioni-ai-'));  // dentro la copia di lavoro, ignorata da git
  debugPort = 9400 + Math.floor(Math.random() * 400);
  browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', `--remote-debugging-port=${debugPort}`, `--user-data-dir=${profile}`, 'about:blank'], {stdio: 'ignore'});
  for (let i = 0; i < 80; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); break; } catch { await sleep(250); } }
});
test.after(async () => {
  if (browser) { const exited = new Promise(resolve => browser.once('exit', resolve)); browser.kill(); await Promise.race([exited, sleep(5000)]); }
  server.close();
  if (profile) rmSync(profile, {recursive: true, force: true, maxRetries: 10, retryDelay: 300});
});

for (const language of ['it', 'en']) {
  test(`${language}: la sezione App resta quella di prima e la sezione AI dà gli stessi risultati del calcolo sui dati`, {skip: !chrome && 'nessun Chrome o Chromium: prova non eseguita', timeout: 120000}, async () => {
    favorites.clear();
    const page = await openPage(language);
    try {
      // App: le stesse schede di curated.json nello stesso ordine, gli stessi autori e le stesse categorie di prima
      assert.deepEqual(await page.run(visible), apps.map(app => app.id));
      same(await page.run(options('provider')), new Set(apps.map(app => app.author)), 'autori della sezione App');
      same(await page.run(options('category')), new Set(apps.map(app => app.category)), 'categorie della sezione App');
      assert.equal(await page.run("document.querySelectorAll('[data-section-tab]').length"), 2, 'App e AI, Creator non c\'è');
      assert.equal(await page.run("document.documentElement.outerHTML.includes('data-section-tab=\"creator\"')"), false);

      await page.run("document.querySelector('[data-section-tab=\"ai\"]').click()");
      await sleep(900);
      const ids = ai.entries.map(entry => entry.id);
      same(await page.run(visible), ids, 'tutte le voci AI');
      same(await page.run(options('provider')), new Set(ai.entries.map(entry => entry.author)), 'autori della sezione AI');
      same(await page.run(options('category')), new Set(ai.entries.map(entry => entry.category)), 'categorie della sezione AI');
      assert.ok((await page.run("document.querySelector('[data-section-status]').textContent")).length > 0, 'cambio di sezione annunciato');

      // filtri: programma, stelle, livello, autore, categoria
      for (const program of programs) {
        await page.run(choose('program', program.id));
        await sleep(300);
        same(await page.run(visible), ai.entries.filter(entry => entry.compatible.some(c => c.program === program.id)).map(entry => entry.id), `programma ${program.id}`);
      }
      await page.run(choose('program', ''));
      for (const minimum of [5000, 10000, 50000, 100000]) {
        await page.run(choose('stars_min', String(minimum)));
        await sleep(300);
        same(await page.run(visible), ai.entries.filter(entry => entry.stars.count >= minimum).map(entry => entry.id), `stelle da ${minimum}`);
      }
      await page.run(choose('stars_min', ''));
      for (const level of ['base', 'avanz']) {
        await page.run(`document.querySelector('[data-catalog-level="${level}"]').click()`);
        await sleep(300);
        same(await page.run(visible), ai.entries.filter(entry => entry.level === level).map(entry => entry.id), `livello ${level}`);
      }
      await page.run("document.querySelector('[data-catalog-level=\"all_apps\"]').click()");
      const author = ai.entries[7].author;
      await page.run(choose('provider', author));
      await sleep(300);
      same(await page.run(visible), ai.entries.filter(entry => entry.author === author).map(entry => entry.id), `autore ${author}`);
      await page.run(choose('provider', ''));
      const category = ai.entries[3].category;
      await page.run(choose('category', category));
      await sleep(300);
      same(await page.run(visible), ai.entries.filter(entry => entry.category === category).map(entry => entry.id), `categoria ${category}`);
      await page.run(choose('category', ''));

      // ricerca per nome e ordinamento per stelle
      const wanted = ai.entries[11];
      await page.run(`(()=>{const s=document.querySelector('[data-catalog-search]');s.value=${JSON.stringify(wanted.name)};s.dispatchEvent(new Event('input',{bubbles:true}))})()`);
      await sleep(500);
      assert.ok((await page.run(visible)).includes(wanted.id), 'la ricerca per nome trova la voce');
      await page.run("document.querySelector('[data-reset-filters]').click()");
      await page.run(choose('sort', 'stars'));
      await sleep(500);
      const byStars = await page.run(visible);
      const counts = byStars.map(id => ai.entries.find(entry => entry.id === id).stars.count);
      assert.deepEqual(counts, [...counts].sort((a, b) => b - a), 'ordinate per stelle');
      await page.run(choose('sort', 'featured'));

      // Installa: presente, disattivato, «in arrivo», e il ciclo di native.js non lo tocca
      await sleep(3000);
      const install = await page.run("[...document.querySelectorAll('.cell[data-section=\"ai\"] .c-acts > :first-child')].map(b=>({tag:b.tagName,disabled:b.disabled,text:b.textContent,native:b.hasAttribute('data-native-app')}))");
      assert.equal(install.length, ai.entries.length);
      assert.ok(install.every(b => b.tag === 'BUTTON' && b.disabled && !b.native && /in arrivo|coming soon/i.test(b.text)), 'Installa disattivato con «in arrivo»');

      // Preferiti: un id AI si salva e compare nei Preferiti della sezione AI soltanto
      await page.run("document.querySelector('.cell[data-section=\"ai\"] .favorite-btn').click()");
      await sleep(600);
      await page.run("document.querySelector('[data-favorites-only]').click()");
      await sleep(600);
      same(await page.run(visible), [ai.entries[0].id], 'Preferiti AI');
      await page.run("document.querySelector('[data-section-tab=\"app\"]').click()");
      await sleep(900);
      assert.deepEqual(await page.run(visible), apps.map(app => app.id), 'di nuovo tutte le app, nello stesso ordine');
      await page.run("document.querySelector('[data-favorites-only]').click()");
      await sleep(600);
      same(await page.run(visible), [], 'nessun Preferito AI nella sezione App');
    } finally {
      await page.close();
    }
  });
}

test('un ai.json rotto non lascia una sezione vuota: la scheda AI si disattiva e lo dice', {skip: !chrome && 'nessun Chrome o Chromium: prova non eseguita', timeout: 120000}, async () => {
  aiError = 'E_STELLE: ai-x--y: 1000 stelle, ne servono oltre 1000';
  try {
    const page = await openPage('en');
    try {
      assert.equal(await page.run("document.querySelector('[data-section-tab=\"ai\"]').disabled"), true);
      assert.match(await page.run("document.querySelector('[data-section-tab=\"ai\"]').title"), /unavailable/i);
      assert.match(await page.run("document.querySelector('.status').textContent"), /AI section unavailable: E_STELLE/);
      assert.deepEqual(await page.run(visible), apps.map(app => app.id), 'la sezione App funziona lo stesso');
    } finally {
      await page.close();
    }
  } finally {
    aiError = null;
  }
});
