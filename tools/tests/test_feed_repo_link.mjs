// Run: CHROME_BIN=<chromium> node --test tools/tests/test_feed_repo_link.mjs
// #717: i link esterni delle schede del feed Repo dentro AI (GitHub, stelle, Progetto,
// Licenza, «Apri repository») sotto Tauri aprono il repo con open_repo_link, mai con
// open_catalog_link (su main gli id repo-<owner>-<repo> non sono nel catalogo e il clic
// mostra solo «Link is outside this catalog entry»). Sul web restano ancore _blank.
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
const ai = JSON.parse(readFileSync(join(root, 'crates/core/ai.json'), 'utf8'));
const curated = JSON.parse(readFileSync(join(root, 'crates/core/curated.json'), 'utf8'));
const programs = JSON.parse(readFileSync(join(root, 'crates/core/ai-programmi.json'), 'utf8'));
const categories = JSON.parse(readFileSync(join(root, 'crates/core/ai-categorie.json'), 'utf8'));
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};

const repo = 'https://github.com/prova-esempio/fresco-uno';
const feed = {format: 'shift-repo-v1', entries: [{
  repo, name: 'Fresco Uno', category: 'ufficio', language: 'Rust', license: 'MIT', stars: 99999, updated: '2026-12-01',
  description: {it: 'Genera grafici di prova per il catalogo.', en: 'Generates test charts for the catalog.'},
  audience: {it: 'Chi verifica il catalogo.', en: 'Catalog testers.'},
}]};
const feedSlug = 'repo-prova-esempio-fresco-uno';
const favorites = new Set();
// Solo le aperture esterne interessano a questa prova; le altre chiamate passano come nel resto della suite.
const openings = [];
function invoke(cmd, args) {
  if (cmd === 'catalog_snapshot') return curated;
  if (cmd === 'ai_snapshot') return {checked_on: ai.checked_on, entries: ai.entries, programs, categories};
  if (cmd === 'native_snapshot') return {lifecycle_enabled: false, platform: {os: 'Linux'}, inventory: {apps: [], results: {}, updated_at: 0},
    release_assets: {}, pending: null, offer_open_after_install: false, progress: {}, favorites: [...favorites], verified_installs: [],
    install_checks_pending: [], open_for_update: false, quitting_for_update: false};
  if (cmd === 'set_favorite') { args.favorite ? favorites.add(args.appId) : favorites.delete(args.appId); return [...favorites]; }
  if (cmd === 'discovery_data') return {intents: [], work: {kits: [], rankings: [], confirmed: {checked_on: ai.checked_on, rows: []}}};
  if (cmd === 'ai_install_states') return {};
  if (cmd === 'repo_catalog') return Array.from(new TextEncoder().encode(JSON.stringify(feed)));
  if (cmd === 'open_repo_link') { openings.push({cmd, args}); return null; }
  if (cmd === 'open_catalog_link') {
    openings.push({cmd, args});
    // Come src/catalog_links.rs: gli id del feed non sono nel catalogo.
    if (String(args.appId).startsWith('repo-')) throw new Error('Link is outside this catalog entry');
    return null;
  }
  return null;
}
let fixture = null;
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd, args} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      try {
        response.end(JSON.stringify({ok: invoke(cmd, args || {})}));
      } catch (error) {
        response.end(JSON.stringify({error: String(error.message || error)}));
      }
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(['it-ai.html', 'en-ai.html'].includes(path) ? join(fixture, path) : join(front, path));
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
  const close = async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); };
  const shim = "performance.setResourceTimingBufferSize(20000);window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};";
  await send('Page.enable');
  await send('Network.enable');
  await send('Network.setCacheDisabled', {cacheDisabled: true});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}-ai.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  await waitFor(async () => {
    assert.equal(await run("document.readyState === 'complete' && !!document.querySelector('[data-catalog-info]')"), true);
  }, {timeout: 180000});
  return {run, close};
}

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'feed-repo-link-'));
  fixture = mkdtempSync(join(root, 'target', 'feed-repo-link-fixture-'));
  const generate = spawnSync('python3', ['-c', `
import sys
sys.path.insert(0, 'tools')
import sezioni_tauri
sezioni_tauri.SEZIONI = tuple((i, n, True) if i == 'ai' else (i, n, a) for i, n, a in sezioni_tauri.SEZIONI)
app, ai, programmi = sezioni_tauri.carica()
import pathlib
out = pathlib.Path(sys.argv[1])
for lingua in ('it', 'en'):
    pagina = (sezioni_tauri.FRONTEND / f'{lingua}.html').read_text(encoding='utf-8')
    (out / f'{lingua}-ai.html').write_text(sezioni_tauri.apply(pagina, lingua, app, ai, programmi), encoding='utf-8')
`, fixture], {cwd: root, encoding: 'utf8'});
  if (generate.status !== 0) throw new Error('fixture AI attiva: ' + generate.stderr);
  debugPort = 9400 + Math.floor(Math.random() * 400);
  browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', '--no-first-run', '--disable-background-networking',
    `--remote-debugging-port=${debugPort}`, `--user-data-dir=${profile}`, 'about:blank'], {detached: true, stdio: 'ignore'});
  let pronto = false;
  for (let i = 0; i < 240 && !pronto; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); pronto = true; } catch { await sleep(250); } }
  if (!pronto) throw new Error('DevTools non parte entro 60 s');
});
test.after(async () => {
  server.close();
  await closeChromeProfile(browser, profile, fixture);
});

if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';

for (const language of ['it', 'en']) {
  test(`${language}: i 5 link della scheda feed aprono il repo, mai il catalogo (#717)`, {skip, timeout: 900000}, async () => {
    favorites.clear();
    openings.length = 0;
    const page = await openPage(language);
    try {
      const click = selector => `document.querySelector(${JSON.stringify(selector)}).click()`;
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run(`!!document.querySelector('[data-app="${feedSlug}"]')`), true, 'scheda del feed in AI');
      });
      await page.run(click(`[data-app-detail="${feedSlug}"]`));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.catalog-detail').hidden"), false, 'dettaglio aperto');
      });
      // Il dettaglio del feed ha 5 ancore esterne: 2 nel byline, Progetto, Licenza, «Apri repository».
      const links = await page.run("[...document.querySelectorAll('[data-app-content] a[data-repo-link]')].map(a => ({href: a.getAttribute('href'), repo: a.dataset.repoLink, target: a.target}))");
      assert.equal(links.length, 5, 'cinque link esterni nel dettaglio del feed');
      for (const link of links) assert.equal(link.repo, repo, 'ogni link punta al repo');
      for (const link of links) assert.equal(link.target, '_blank', 'sul web restano ancore _blank');
      openings.length = 0;
      await page.run("[...document.querySelectorAll('[data-app-content] a[data-repo-link]')].forEach(a => a.click())");
      await waitFor(async () => {
        assert.equal(openings.filter(o => o.cmd === 'open_repo_link').length, 5, 'cinque aperture del repo');
      });
      assert.deepEqual(openings.filter(o => o.cmd === 'open_catalog_link'), [], 'mai open_catalog_link');
      assert.ok(openings.every(o => o.args.url === repo), 'ogni apertura usa l\u2019URL del repo');
    } finally {
      await page.close();
    }
  });
}
