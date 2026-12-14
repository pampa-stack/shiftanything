// Run: node --test tools/tests/test_sezioni_ai.mjs
// The sections of the real pages (frontend/it.html, en.html + catalog.js + native.js), in a real browser (#115): the section bar, the AI filters,
// search, sorting, the Explanations selector, Favorites, the Install buttons, keyboard, contrast and a narrow window give what a direct
// calculation on the data gives. Needs Chrome or Chromium (CHROME_BIN, else google-chrome / chromium); without one the tests are skipped, not passed.
// The AI section is «coming soon» in the shipped bar until Pampa turns it on (#211): the bar tests read the real page, the AI catalog tests read
// a fixture the Python generator produces with AI active — exactly the page a one-line SEZIONI flip regenerates.
import {readFileSync, mkdirSync, mkdtempSync, writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {gzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
import {existsSync} from 'node:fs';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {chromePipe} from './chrome_pipe.mjs';
import {observeFor, waitFor} from './wait_for.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const read = path => JSON.parse(readFileSync(join(root, path), 'utf8'));
const curated = read('crates/core/curated.json');
// Dalla 0.29 la sezione App mostra solo le app con «Installa» sul sistema di chi guarda (#642): sulla pagina web la lista di installabili.json per
// quel sistema; le altre schede di curated.json stanno nel feed Repo. L'attesa segue la regola, non l'intero curated.json (#686).
const installabili = read('apps/shiftanything-tauri-proof/frontend/installabili.json').systems;
const systemKey = {linux: 'linux', darwin: 'macos', win32: 'windows'}[process.platform];  // il Chrome del banco gira qui: la pagina ne ricava lo stesso sistema
const here = new Set(installabili[systemKey]);
const apps = curated.filter(app => here.has(app.id));
assert.ok(apps.length > 0 && apps.length < curated.length, `la regola della 0.29 toglie schede alla sezione App su ${systemKey}`);
const ai = read('crates/core/ai.json');
// Own test fixture: one entry changes level, without editing the shipped catalog.
const aiWithIntermediate = structuredClone(ai);
aiWithIntermediate.entries[0].level = 'intermedio';
const programs = read('crates/core/ai-programmi.json').programs;
const categories = read('crates/core/ai-categorie.json').categories;
const installable = new Set(read('crates/core/ai-install.json').entries.map(entry => entry.id));
// Il feed Repo firmato dentro la sezione AI (0.30.1): di base solo doppioni di voci AI
// (dedup senza rete e senza cambiare le vecchie attese); 'full' aggiunge due voci fresche,
// 'error' rompe il caricamento per la strada di Riprova.
let feedMode = 'dedup';
const feedEntry = (repo, name, category, language, license, stars, updated, it, en, audIt, audEn) =>
  ({repo, name, category, language, license, stars, updated,
    description: {it, en}, audience: {it: audIt, en: audEn}});
const feedDedup = {format: 'shift-repo-v1', entries: [
  feedEntry(ai.entries[0].repo, 'Duplicata AI', ai.entries[0].category, 'Python', 'MIT', 10, '2026-12-01',
    'Voce duplicata di una voce AI.', 'Duplicate of an AI entry.', 'Chi prova.', 'Testers.'),
  feedEntry(ai.entries[1].repo.toUpperCase(), 'Duplicata Maiuscola', ai.entries[1].category, 'Python', 'MIT', 11, '2026-12-01',
    'Voce duplicata maiuscola di una voce AI.', 'Uppercase duplicate of an AI entry.', 'Chi prova.', 'Testers.'),
]};
const feedFull = {format: 'shift-repo-v1', entries: [...feedDedup.entries,
  feedEntry('https://github.com/prova-esempio/fresco-uno', 'Fresco Uno', 'ufficio', 'Rust', 'MIT', 99999, '2026-12-01',
    'Genera grafici di prova per il catalogo.', 'Generates test charts for the catalog.', 'Chi verifica il catalogo.', 'Catalog testers.'),
  feedEntry('https://github.com/prova-esempio/sic-prova', 'Sic Prova', 'sic', 'Go', 'GPL-3.0', 100, '2026-11-01',
    'Offre strumenti per provare la sicurezza delle reti: da usare solo su sistemi e reti tuoi o con autorizzazione. Il codice è disponibile gratis.',
    'Offers tools to test network security: to be used only on systems and networks you own or are authorized to test. The code is available free of charge.',
    'Chi prova la sicurezza: da usare solo su sistemi e reti tuoi o con autorizzazione.',
    'People testing security: to be used only on systems and networks you own or are authorized to test.'),
]};
const feedSlug = url => 'repo-' + url.toLowerCase().replace(/^https:\/\/github\.com\//, '').replace(/\/+$/, '')
  .replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
const feedFreshIds = ['https://github.com/prova-esempio/fresco-uno', 'https://github.com/prova-esempio/sic-prova'].map(feedSlug);
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};

const favorites = new Set();
let aiError = null;  // when set, the AI snapshot fails like a broken ai.json would
const snapshot = () => ({lifecycle_enabled: false, platform: {os: 'Linux'}, inventory: {apps: [], results: {}, updated_at: 0},
  release_assets: {}, pending: null, offer_open_after_install: false, progress: {}, favorites: [...favorites], verified_installs: [],
  install_checks_pending: [], open_for_update: false, quitting_for_update: false});
function invoke(cmd, args, intermediateFixture = false) {
  const catalog = intermediateFixture ? aiWithIntermediate : ai;
  if (cmd === 'catalog_snapshot') return curated;  // il launcher legge tutto curated.json; la pagina web ne mostra solo le app con Installa
  if (cmd === 'ai_snapshot') return aiError ? {__error: aiError} : {checked_on: catalog.checked_on, entries: catalog.entries, programs, categories};
  if (cmd === 'native_snapshot') return snapshot();
  if (cmd === 'set_favorite') { args.favorite ? favorites.add(args.appId) : favorites.delete(args.appId); return [...favorites]; }
  if (cmd === 'discovery_data') return {intents: [], work: {kits: [], rankings: [], confirmed: {checked_on: ai.checked_on, rows: []}}};
  if (cmd === 'ai_install_states') return {};
  if (cmd === 'repo_catalog') {
    if (feedMode === 'error') return null;
    const document = feedMode === 'full' ? feedFull : feedDedup;
    return Array.from(new TextEncoder().encode(JSON.stringify(document)));
  }
  return null;
}
let fixture = null;  // the AI-active pages the generator produces for the catalog tests
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd, args, intermediateFixture} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      const out = invoke(cmd, args || {}, intermediateFixture);
      response.end(JSON.stringify(out?.__error ? {error: out.__error} : {ok: out}));
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(fixture && ['it-ai.html', 'en-ai.html', 'it-ai-intermedio.html', 'en-ai-intermedio.html'].includes(path) ? join(fixture, path) : join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});

let browser, profile, debugPort, pipe;
async function openPage(language, width = 1440, aiActive = false, intermediateFixture = false) {
  let send, close;
  if (pipe) {
    const page = await pipe.page(`http://127.0.0.1:${server.address().port}`);
    send = page.send;
    close = page.close;
  } else {
    const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
    const ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise(resolve => ws.addEventListener('open', resolve));
    let id = 0;
    const waiting = new Map();
    ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
    send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
    close = async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); };
  }
  const shim = "performance.setResourceTimingBufferSize(20000);window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{},intermediateFixture:" + JSON.stringify(intermediateFixture) + "})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};";
  await send('Page.enable');
  await send('Network.enable');
  await send('Network.setCacheDisabled', {cacheDisabled: true});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
  await send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}${aiActive ? (intermediateFixture ? '-ai-intermedio' : '-ai') : ''}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  // Allow the full catalog to load while Cargo competes for resources.
  await waitFor(async () => {
    assert.equal(await run("document.readyState === 'complete' && !!document.querySelector('[data-catalog-info]') && document.querySelector('.app')?.dataset.section === 'app'"), true);
    assert.deepEqual(await run(visible), apps.map(app => app.id));
  }, {timeout: 180000});
  return {run, send, close};
}

const visible = "[...document.querySelectorAll('.catalog-grid .cell')].filter(c=>!c.hidden).map(c=>c.dataset.app)";
const options = name => `[...document.querySelector('[data-filter=${name}]').options].map(o=>o.value).filter(Boolean).sort()`;
const choose = (name, value) => `(()=>{const s=document.querySelector('[data-filter=${name}]');s.value=${JSON.stringify(value)};s.dispatchEvent(new Event('change',{bubbles:true}))})()`;
const same = (actual, expected, message) => assert.deepEqual([...actual].sort(), [...expected].sort(), message);
const click = selector => `document.querySelector(${JSON.stringify(selector)}).click()`;
const words = {
  it: {empty: 'Nessuna voce corrisponde ai filtri.', emptyFavorites: 'Salva una voce con il cuore per ritrovarla qui.', emptyApps: 'Salva un’app con il cuore per ritrovarla qui.', soon: 'In arrivo', level: {base: 'Principiante', intermedio: 'Intermedio', avanz: 'Esperto'}, install: /in arrivo/i, unit: 'voci'},
  en: {empty: 'No entries match your filters.', emptyFavorites: 'Save an entry with the heart to find it here.', emptyApps: null, soon: 'Coming soon', level: {base: 'Beginner', intermedio: 'Intermediate', avanz: 'Expert'}, install: /coming soon/i, unit: 'entries'},
};
// contrast of the text of an element against the first opaque background behind it, and of a border against the background around it
const contrastScript = `(() => {
  const parse = value => { const m = value.match(/rgba?\\(([^)]+)\\)/); const [r, g, b, a = 1] = m[1].split(/[ ,\\/]+/).filter(Boolean).map(Number); return {r, g, b, a}; };
  const light = ({r, g, b}) => { const f = v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const ratio = (a, b) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const background = element => { for (let node = element; node; node = node.parentElement) { const c = parse(getComputedStyle(node).backgroundColor); if (c.a > 0.99) return c; } return {r: 8, g: 9, b: 10, a: 1}; };
  window.__contrast = (selector, property) => {
    const element = document.querySelector(selector);
    if (!element) return null;
    const foreground = parse(getComputedStyle(element)[property]);
    return ratio(foreground, property === 'color' ? background(element) : background(element.parentElement));
  };
  return true;
})()`;
const keyPress = (page, key) => async () => {
  await page.send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key});
  await page.send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key});
};

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'sezioni-ai-'));  // dentro la copia di lavoro, ignorata da git
  // The AI-active fixture: the same generator, the same pages, only the AI flag of SEZIONI flipped —
  // the one line Pampa changes when he turns the section on. Nothing else is patched by hand.
  fixture = mkdtempSync(join(root, 'target', 'sezioni-ai-fixture-'));
  const generate = spawnSync('python3', ['-c', `
import copy, pathlib, re, sys
sys.path.insert(0, 'tools')
import sezioni_tauri
sezioni_tauri.SEZIONI = tuple((i, n, True) if i == 'ai' else (i, n, a) for i, n, a in sezioni_tauri.SEZIONI)
app, ai, programmi = sezioni_tauri.carica()
out = pathlib.Path(sys.argv[1])
for lingua in ('it', 'en'):
    pagina = (sezioni_tauri.FRONTEND / f'{lingua}.html').read_text(encoding='utf-8')
    (out / f'{lingua}-ai.html').write_text(sezioni_tauri.apply(pagina, lingua, app, ai, programmi), encoding='utf-8')
    # Fixture metadata only: the generated card/row and snapshot use the same changed entry.
    positivo = copy.deepcopy(ai)
    voce = positivo['entries'][0]
    voce['level'] = 'intermedio'
    identificativo = re.escape(voce['id'])
    pagina, count = re.subn(r'(<div class="(?:cell|table-row catalog-row)" data-app="' + identificativo + r'"[^>]*data-level=")[^"]*', lambda m: m[1] + 'intermedio', pagina)
    assert count == 2, 'card and table row of the intermediate fixture'
    pagina, count = re.subn(r'(<div class="cell" data-app="' + identificativo + r'".*?<span class="bdg" data-ai-level=")[^"]*(">)[^<]*', lambda m: m[1] + 'intermedio' + m[2] + sezioni_tauri.t('livello_intermedio', lingua), pagina, count=1, flags=re.S)
    assert count == 1, 'badge of the intermediate fixture'
    (out / f'{lingua}-ai-intermedio.html').write_text(sezioni_tauri.apply(pagina, lingua, app, positivo, programmi), encoding='utf-8')
`, fixture], {cwd: root, encoding: 'utf8'});
  if (generate.status !== 0) throw new Error('fixture AI attiva: ' + generate.stderr);
  debugPort = 9400 + Math.floor(Math.random() * 400);
  const debugging = process.env.AI_ICONS_PIPE ? ['--remote-debugging-pipe'] : [`--remote-debugging-port=${debugPort}`];
  browser = spawn(chrome, [...(process.env.AI_ICONS_XVFB ? [] : ['--headless=new']), '--no-sandbox', '--disable-gpu', '--no-first-run', '--disable-background-networking',
    ...debugging, `--user-data-dir=${profile}`, 'about:blank'],
    {detached: true, stdio: process.env.AI_ICONS_PIPE ? ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] : 'ignore'});
  if (process.env.AI_ICONS_PIPE) {
    pipe = chromePipe(browser);
    await sleep(2000); // Headed Chrome initializes its first window before accepting pipe messages.
    const version = await pipe.send('Browser.getVersion');
    assert.ok(version.result.product.startsWith('Chrome/'));
  } else {
    let pronto = false;
    for (let i = 0; i < 240 && !pronto; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); pronto = true; } catch { await sleep(250); } }
    if (!pronto) throw new Error('DevTools non parte entro 60 s');
  }
});
test.after(async () => {
  server.close();
  await closeChromeProfile(browser, profile, fixture);
});

if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';
// 0.23: la sezione AI è «In arrivo» (non era nella 0.22, accensione in attesa di approvazione): le prove che la attraversano si riprendono da sole quando la voce torna attiva.
// Lo stato si legge dalla pagina servita, per lingua: it.html e en.html possono divergere.
const aiSoonIn = language => readFileSync(join(front, `${language}.html`), 'utf8').includes('data-section-soon="ai"');
const skipAi = language => !chrome ? skip : (aiSoonIn(language) && 'sezione AI in arrivo nella 0.23: prova ripresa quando la sezione si accende');
const collator = language => new Intl.Collator(language, {sensitivity: 'base', numeric: true});

for (const language of ['it', 'en']) {
  const w = words[language];
  test(`${language}: la barra delle sezioni, la sezione App e la tastiera`, {skip, timeout: 900000}, async () => {
    favorites.clear();
    const page = await openPage(language);
    try {
      // barra: App, AI, Explain e Creator, tutte accese: la scheda Repo è dentro AI (0.30.1), una sezione
      // che non funziona non si mostra (0.30).
      const bar = await page.run(`(() => { const nav = document.querySelector('nav.sections'); return {label: nav.getAttribute('aria-label'),
        items: [...nav.querySelectorAll('.section-tab')].map(b => ({text: b.firstChild.textContent, soon: b.querySelector('.soon-tag')?.textContent ?? null, current: b.getAttribute('aria-current'), disabled: b.getAttribute('aria-disabled'), described: b.getAttribute('aria-describedby') && document.getElementById(b.getAttribute('aria-describedby')).textContent.length > 0})),
        }; })()`);
      assert.equal(bar.label, language === 'it' ? 'Sezioni' : 'Sections');
      assert.deepEqual(bar.items.map(item => item.text), ['App', 'AI', 'Explain', 'Creator']);
      assert.deepEqual(bar.items.map(item => item.current), ['page', null, null, null]);
      // AI, Explain e Creator sono accese: nessuna voce è aria-disabled e nessuna porta «In arrivo».
      assert.deepEqual(bar.items.map(item => item.disabled), [null, null, null, null]);
      assert.deepEqual(bar.items.map(item => item.soon), [null, null, null, null]);
      assert.ok(bar.items.filter(item => item.disabled || item.soon).every(item => item.described), 'il motivo letto dallo screen reader c\'è');
      await page.run(click('[data-section-tab="creator"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.sections [aria-current=page]').firstChild.textContent"), 'Creator');
        assert.equal(await page.run("document.querySelector('[data-creator-panel]').hidden"), false);
      });
      await page.run(click('[data-section-tab="app"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.sections [aria-current=page]').textContent"), 'App');
      });
      assert.equal(await page.run("(() => { const b = document.querySelector('[data-section-tab=explain]'); b.focus(); return document.activeElement === b; })()"), true);

      // App: le stesse schede di curated.json nello stesso ordine, gli stessi autori e le stesse categorie di prima; niente di AI visibile
      assert.deepEqual(await page.run(visible), apps.map(app => app.id));
      // Le opzioni di Autore e Categoria nascono dal catalogo intero (la pagina generata non le restringe alle app con Installa, #686):
      // coprono gli autori e le categorie delle schede mostrate, e nessuno di AI soltanto.
      for (const [name, field] of [['provider', 'author'], ['category', 'category']]) {
        const offered = new Set(await page.run(options(name)));
        for (const app of apps) assert.ok(offered.has(app[field]), `${name} della sezione App: manca ${app[field]}`);
        const catalog = new Set(curated.map(app => app[field]));
        assert.deepEqual([...offered].filter(value => !catalog.has(value)), [], `${name} della sezione App: voci estranee al catalogo`);
      }
      assert.equal(await page.run("[...document.querySelectorAll('[data-only-section=ai]')].every(e => e.hidden && e.getClientRects().length === 0)"), true, 'niente di AI nella sezione App');
      assert.equal(await page.run("[...document.querySelectorAll('[data-only-section=app]')].every(e => !e.hidden)"), true);

      // tastiera: le frecce, Home e Fine spostano il fuoco lungo la barra, anche sulle voci spente
      const arrow = key => page.run(`(() => { document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key: '${key}', bubbles: true, cancelable: true})); return document.activeElement.firstChild.textContent; })()`);
      assert.equal(await page.run("(() => { const b = document.querySelector('[data-section-tab=app]'); b.focus(); return document.activeElement === b; })()"), true);
      assert.equal(await arrow('ArrowRight'), 'AI');
      assert.equal(await arrow('ArrowRight'), 'Explain');
      assert.equal(await arrow('End'), 'Creator');
      assert.equal(await arrow('ArrowRight'), 'App');
      assert.equal(await arrow('ArrowLeft'), 'Creator');
      assert.equal(await arrow('Home'), 'App');

    } finally {
      await page.close();
    }
  });

  test(`${language}: la sezione AI: schede, Installa, Spiegazioni`, {skip: skipAi(language), timeout: 900000}, async () => {
    favorites.clear();
    const page = await openPage(language, 1440, true);
    try {
      const ids = ai.entries.map(entry => entry.id);
      // da un pannello (Le mie app) un clic su AI porta al catalogo AI: il pannello è della sezione App
      await page.run(click('button[data-view="manage"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.body').hidden"), true, 'il pannello Le mie app è aperto');
      });
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.body').hidden"), false, 'il catalogo è tornato');
        assert.equal(await page.run("document.querySelector('.native-apps')?.hidden ?? true"), true);
        assert.equal(await page.run("document.activeElement === document.querySelector('[data-section-tab=ai]')"), true, 'il fuoco resta sulla voce premuta');
        assert.equal(await page.run("document.querySelector('[data-section-tab=ai]').getAttribute('aria-current')"), 'page');
        assert.equal(await page.run("document.querySelector('[data-section-tab=app]').hasAttribute('aria-current')"), false);
        same(await page.run(visible), ids, 'tutte le voci AI');
        same(await page.run(options('provider')), new Set(ai.entries.map(entry => entry.author)), 'autori della sezione AI');
        same(await page.run(options('category')), new Set(ai.entries.map(entry => entry.category)), 'categorie della sezione AI');
        assert.ok((await page.run("document.querySelector('[data-section-status]').textContent")).length > 0, 'cambio di sezione annunciato');
        assert.equal(await page.run("document.querySelector('[data-section-status]').getAttribute('aria-live')"), 'polite');
        assert.equal(await page.run("document.querySelector('[data-result-count]').closest('[aria-live]') !== null"), true);
        assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
        // schede della sezione AI: Catalogo e Preferiti attive, le altre tre spente con «in arrivo»; le schede della sezione App sono nascoste
        assert.deepEqual(await page.run("[...document.querySelectorAll('.bar .seg > *')].filter(e => !e.hidden && !e.classList.contains('sr-only')).map(e => [e.dataset.aiSoon ?? 'on', e.getAttribute('aria-disabled'), e.hasAttribute('aria-pressed') && e.getAttribute('aria-pressed')])").then(rows => rows.map(([a, b]) => [a, b])), [['on', null], ['on', null]]);
        assert.equal(await page.run("document.querySelectorAll('[data-ai-soon]').length"), 0);
        // i tre filtri nuovi e il segmento per tipo si vedono, quello Tutte · Base · Avanzate no
        assert.equal(await page.run("['stars_min','level_ai','program'].every(n => document.querySelector('[data-filter='+n+']').closest('label').getClientRects().length > 0)"), true);
        assert.equal(await page.run("document.querySelector('[data-catalog-level]').closest('.seg').getClientRects().length"), 0);

      });
      // il tasto Installa c'è solo sulle voci con installazione verificata (#211) ed è attivo; le altre non hanno nessun tasto,
      // né spento né «in arrivo», in card, riga e dettaglio; nessuno porta un comando nativo, anche dopo che il ciclo di native.js ha girato
      await sleep(3000);
      const install = await page.run("[...document.querySelectorAll('.cell[data-section=\"ai\"]')].map(c=>({id:c.dataset.app,buttons:[...c.querySelectorAll('[data-ai-install]')].map(b=>({tag:b.tagName,disabled:b.disabled,text:b.textContent,kind:b.dataset.aiKind||null,native:b.hasAttribute('data-native-app')}))}))");
      assert.equal(install.length, ai.entries.length);
      for (const c of install) {
        if (installable.has(c.id)) {
          assert.equal(c.buttons.length, 1, c.id);
          const b = c.buttons[0];
          assert.ok(b.tag === 'BUTTON' && !b.native, `${c.id}: nessun comando nativo sul tasto AI`);
          assert.equal(b.disabled, false, c.id);
          assert.equal(b.text, language === 'it' ? 'Installa' : 'Install', c.id);
          assert.equal(b.kind, ai.entries.find(entry => entry.id === c.id).kind, c.id);
        } else {
          assert.equal(c.buttons.length, 0, `${c.id}: nessun tasto Installa spento`);
        }
      }
      assert.equal(await page.run("document.querySelectorAll('[data-ai-install][disabled]').length"), 0, 'nessun Installa spento nella pagina');
      assert.equal(await page.run("/in arrivo|coming soon/i.test([...document.querySelectorAll('.cell[data-section=\"ai\"] button')].map(b=>b.textContent).join(' '))"), false, 'nessun tasto «in arrivo» nelle schede AI');
      // ogni scheda: l'etichetta del livello, il tipo e la funzione sotto il nome
      const cards = await page.run("Object.fromEntries([...document.querySelectorAll('.catalog-grid .cell[data-section=\"ai\"]')].map(c => [c.dataset.app, {level: c.querySelector('[data-ai-level]')?.textContent, tag: c.querySelector('.c-tag').textContent, box: c.querySelector('.ai-explain p')?.textContent}]))");
      for (const entry of ai.entries) {
        assert.equal(cards[entry.id].level, w.level[entry.level], entry.id);
        assert.equal(cards[entry.id].box, entry.text.beginner[language], entry.id);
        assert.ok(cards[entry.id].tag.includes(categories.find(c => c.id === entry.category).name[language]), entry.id);
      }

      // Spiegazioni: tutte le schede insieme cambiano testo, le schede visibili no; l'altezza dei riquadri e delle schede non cambia
      const heights = () => page.run("[...document.querySelectorAll('.catalog-grid .cell[data-section=\"ai\"]')].slice(0, 30).map(c => [Math.round(c.getBoundingClientRect().height), Math.round(c.querySelector('.ai-explain').getBoundingClientRect().height)])");
      const beginnerHeights = await heights();
      assert.ok(beginnerHeights.every(([, box]) => box === 134), 'il riquadro è alto 134 px come l\'anteprima');
      await page.run(click('[data-explain="expert"]'));
      await waitFor(async () => {
        assert.deepEqual(await heights(), beginnerHeights, 'passando a Esperto le altezze non cambiano');
        const expert = await page.run("Object.fromEntries([...document.querySelectorAll('.cell[data-section=\"ai\"] .ai-explain p')].map(p => [p.closest('.cell').dataset.app, p.textContent]))");
        for (const entry of ai.entries) assert.equal(expert[entry.id], entry.text.expert[language], entry.id);
        assert.deepEqual(await page.run("[...document.querySelectorAll('[data-explain]')].map(b => b.getAttribute('aria-pressed'))"), ['false', 'false', 'true']);
        assert.equal(await page.run("document.querySelector('[data-section-status]').textContent.length > 0"), true);
        same(await page.run(visible), ids, 'le spiegazioni non cambiano quali schede si vedono');
      });
      await page.run(click('[data-explain="beginner"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.cell[data-section=ai] .ai-explain p').textContent"), ai.entries[0].text.beginner[language]);
      });
      // un clic su una scheda spenta non fa niente: il dettaglio aperto resta aperto
      await page.run("document.querySelector('.cell[data-section=ai] [data-app-detail]').click()");
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.catalog-detail').hidden"), false);
      });
      // il cambio di sezione con il dettaglio aperto porta il fuoco sulla voce premuta, non sul corpo della pagina
      await page.run(click('[data-section-tab="app"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.catalog-detail').hidden"), true);
        assert.equal(await page.run("document.activeElement === document.querySelector('[data-section-tab=app]')"), true);
      });
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
        same(await page.run(visible), ids, 'sezione AI pronta');
      });

    } finally {
      await page.close();
    }
  });

  for (const width of [1440, 900]) {
    test(`${language}: Intermedio a ${width}px cambia i testi senza cambiare il livello delle voci`, {skip: skipAi(language), timeout: 900000}, async () => {
      const page = await openPage(language, width, true);
      try {
        await page.run(click('[data-section-tab="ai"]'));
        await waitFor(async () => {
          assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
          same(await page.run(visible), ai.entries.map(entry => entry.id), 'sezione AI pronta');
        });
        const before = await page.run(visible);
        await page.run("document.querySelector('[data-explain=beginner]').focus()");
        await keyPress(page, 'ArrowRight')();
        await waitFor(async () => {
          assert.equal(await page.run("document.activeElement.dataset.explain"), 'intermediate');
          assert.deepEqual(await page.run("[...document.querySelectorAll('[data-explain]')].map(b=>b.getAttribute('aria-pressed'))"), ['false', 'true', 'false']);
          const texts = await page.run("Object.fromEntries([...document.querySelectorAll('[data-ai-explain]')].map(box=>[box.closest('.cell').dataset.app,box.textContent]))");
          for (const entry of ai.entries) assert.equal(texts[entry.id], entry.text.intermediate[language], entry.id);
          assert.deepEqual(await page.run(visible), before, 'il testo non filtra le voci');
          assert.equal(await page.run("document.querySelector('[data-section-status]').textContent"), language === 'it' ? 'Spiegazioni intermedie' : 'Intermediate explanations');
        });
        const bounds = await page.run("[...document.querySelectorAll('[data-explain]')].map(b=>{const r=b.getBoundingClientRect();return [r.left,r.right,r.top,r.bottom]})");
        assert.ok(bounds.every(([left,right,top,bottom])=>left>=0 && right<=width && bottom>top), 'i tre pulsanti sono visibili');
        await page.send('Accessibility.enable');
        const tree = (await page.send('Accessibility.getFullAXTree')).result;
        if (process.env.AI_CAPTURE_DIR) {
          mkdirSync(process.env.AI_CAPTURE_DIR, {recursive:true});
          writeFileSync(join(process.env.AI_CAPTURE_DIR, `ai-intermediate-${language}-${width}-accessibility.json`), JSON.stringify(tree, null, 2));
        }
        const intermediate = tree.nodes.find(n=>n.name?.value===(language==='it'?'INTERMEDIO':'INTERMEDIATE') && n.role?.value==='button');
        assert.ok(intermediate, 'Intermedio è presente nell’albero accessibile');
        assert.equal(intermediate.properties.find(p=>p.name==='pressed')?.value.value, 'true');
        if (process.env.AI_CAPTURE_DIR && process.env.AI_ICON_CAPTURE_DIR) {
          mkdirSync(process.env.AI_CAPTURE_DIR, {recursive:true});
          const stem = join(process.env.AI_CAPTURE_DIR, `ai-intermediate-${language}-${width}`);
          const shot = await page.send('Page.captureScreenshot', {format:'png'});
          const png = Buffer.from(shot.result.data, 'base64');
          const manifestPath = join(process.env.AI_ICON_CAPTURE_DIR, 'media-provenance.json');
          const manifest = existsSync(manifestPath) ? JSON.parse(readFileSync(manifestPath, 'utf8')) : {catture: []};
          const file = `ai-icons-linux-${width}.png`;
          manifest.catture = manifest.catture.filter(record => record.file !== file);
          manifest.catture.push({file, sha256: createHash('sha256').update(png).digest('hex'), macchina: 'linux', cattura: 'finestra',
            come: 'Linux VPS2, Xvfb, headed Chrome, CDP Page.captureScreenshot of the app viewport only; no desktop or Mac pixels.',
            date: new Date().toISOString(), license: 'MIT OR Apache-2.0; project identification images per assets/ai-icons/SOURCES.json'});
          writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');
          writeFileSync(`${stem}.png`, png);
        }
        const levels = await page.run(options('level_ai'));
        assert.equal(levels.includes('intermedio'), ai.entries.some(entry => entry.level === 'intermedio'), 'opzione Intermedio assente senza voci, pur mantenendo tre spiegazioni');
        assert.equal(await page.run("document.querySelector('[data-explain=intermediate]').getAttribute('aria-pressed')"), 'true');
      } finally { await page.close(); }
    });
  }

  test(`${language}: tutte le icone AI sono locali e si caricano a 1440 e 900 px`, {skip, timeout: 900000}, async () => {
    for (const width of [1440, 900]) {
      const page = await openPage(language, width);
      try {
        const requested = await page.run("performance.getEntriesByType('resource').map(entry => entry.name)");
        assert.ok(requested.length > 0, 'il banco osserva le risorse caricate prima di misurare le immagini AI');
        const premature = requested.filter(name => name.includes('/media/ai-icons/'));
        assert.deepEqual(premature, [], 'la sezione App non carica in anticipo le immagini AI nascoste');
        await page.run(click('[data-section-tab="ai"]'));
        await waitFor(async () => {
          same(await page.run(visible), ai.entries.map(entry => entry.id), 'catalogo AI visibile');
        });
        // Include offscreen/lazy cards: a missing image must fail even below the fold.
        const images = await page.run(`(async () => {
          const imgs = [...document.querySelectorAll('.catalog-grid [data-section="ai"] img.product-icon')];
          return await Promise.all(imgs.map(async img => {
            img.loading = 'eager';
            try { await img.decode(); } catch {}
            return {id: img.closest('[data-app]').dataset.app, src: img.getAttribute('src'),
              loaded: img.complete && img.naturalWidth > 0 && img.naturalHeight === img.naturalWidth};
          }));
        })()`);
        same(images.map(img => img.id), ai.entries.map(entry => entry.id), 'ogni voce ha una immagine');
        assert.ok(images.every(img => img.loaded && img.src.startsWith('media/ai-icons/')), 'tutte le PNG locali si decodificano');
        const fallbackCount = await page.run(`document.querySelectorAll('.catalog-grid [data-section="ai"] .logo-fallback').length`);
        assert.equal(fallbackCount, 0, 'nessuna scheda rimane alle iniziali HTML');
        await page.send('Accessibility.enable');
        const tree = (await page.send('Accessibility.getFullAXTree')).result;
        assert.ok(tree.nodes.some(node => node.name?.value === ai.entries[0].name), 'il nome della prima repo rimane leggibile');
        if (process.env.AI_ICON_CAPTURE_DIR && language === 'it') {
          assert.ok(process.env.AI_ICONS_XVFB && process.env.DISPLAY, 'catture solo su Linux Xvfb senza headless');
          assert.equal(process.platform, 'linux');
          mkdirSync(process.env.AI_ICON_CAPTURE_DIR, {recursive: true});
          const stem = join(process.env.AI_ICON_CAPTURE_DIR, `ai-icons-linux-${width}`);
          writeFileSync(`${stem}-accessibility.json.gz`, gzipSync(JSON.stringify(tree)));
          const shot = await page.send('Page.captureScreenshot', {format: 'png'});
          const png = Buffer.from(shot.result.data, 'base64');
          const manifestPath = join(process.env.AI_ICON_CAPTURE_DIR, 'media-provenance.json');
          const manifest = existsSync(manifestPath) ? JSON.parse(readFileSync(manifestPath, 'utf8')) : {catture: []};
          const file = `ai-icons-linux-${width}.png`;
          manifest.catture = manifest.catture.filter(record => record.file !== file);
          manifest.catture.push({file, sha256: createHash('sha256').update(png).digest('hex'), macchina: 'linux', cattura: 'finestra',
            come: 'Linux VPS2, Xvfb, headed Chrome, CDP Page.captureScreenshot of the app viewport only; no desktop or Mac pixels.',
            date: new Date().toISOString(), license: 'MIT OR Apache-2.0; project identification images per assets/ai-icons/SOURCES.json'});
          writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');
          writeFileSync(`${stem}.png`, png);
        }
      } finally { await page.close(); }
    }
  });

  test(`${language}: il filtro Intermedio seleziona la voce della fixture e mantiene il testo scelto`, {skip: skipAi(language), timeout: 900000}, async () => {
    const page = await openPage(language, 1440, true, true);
    try {
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
        same(await page.run(visible), aiWithIntermediate.entries.map(entry => entry.id), 'sezione AI pronta');
      });
      const entry = aiWithIntermediate.entries[0];
      assert.equal(entry.level, 'intermedio');
      assert.ok((await page.run(options('level_ai'))).includes('intermedio'), 'l’opzione compare con una voce intermedia');
      await page.run(choose('level_ai', 'intermedio'));
      await waitFor(async () => {
        same(await page.run(visible), [entry.id], 'il filtro trova una voce reale della fixture, non un insieme vuoto');
        same(await page.run("[...document.querySelectorAll('.catalog-table .catalog-row')].filter(row=>!row.hidden).map(row=>row.dataset.app)"), [entry.id], 'anche la tabella è filtrata');
        assert.equal(await page.run(`document.querySelector('.cell[data-app="${entry.id}"] [data-ai-level]').textContent`), w.level.intermedio);
      });
      await page.run(click('[data-explain="intermediate"]'));
      await waitFor(async () => {
        assert.equal(await page.run(`document.querySelector('.cell[data-app="${entry.id}"] .ai-explain p').textContent`), entry.text.intermediate[language]);
        same(await page.run(visible), [entry.id], 'cambiare spiegazione mantiene il filtro');
      });
      await page.run(choose('level_ai', ''));
      await waitFor(async () => {
        same(await page.run(visible), ai.entries.map(entry=>entry.id), 'azzerare il livello mostra di nuovo tutte le voci');
        assert.equal(await page.run("document.querySelector('[data-explain=intermediate]').getAttribute('aria-pressed')"), 'true');
      });
    } finally { await page.close(); }
  });

  test(`${language}: la sezione AI: i filtri`, {skip: skipAi(language), timeout: 900000}, async () => {
    favorites.clear();
    const page = await openPage(language, 1440, true);
    try {
      const ids = ai.entries.map(entry => entry.id);
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
        same(await page.run(visible), ids, 'sezione AI pronta');
      });
      // filtri: programma, stelle (oltre la soglia), tipo, livello, autore, categoria
      for (const program of programs) {
        await page.run(choose('program', program.id));
        await waitFor(async () => {
          same(await page.run(visible), ai.entries.filter(entry => entry.compatible.some(c => c.program === program.id)).map(entry => entry.id), `programma ${program.id}`);
        });
      }
      await page.run(choose('program', ''));
      for (const minimum of [1000, 5000, 10000, 50000]) {
        await page.run(choose('stars_min', String(minimum)));
        await waitFor(async () => {
          same(await page.run(visible), ai.entries.filter(entry => entry.stars.count > minimum).map(entry => entry.id), `stelle oltre ${minimum}`);
        });
      }
      await page.run(choose('stars_min', ''));
      for (const kind of ['repo', 'mcp', 'skill']) {
        await page.run(click(`[data-catalog-kind="${kind}"]`));
        await waitFor(async () => {
          same(await page.run(visible), ai.entries.filter(entry => entry.kind === kind).map(entry => entry.id), `tipo ${kind}`);
          assert.equal(await page.run(`document.querySelector('[data-catalog-kind="${kind}"]').getAttribute('aria-pressed')`), 'true');
        });
      }
      await page.run(click('[data-catalog-kind="all"]'));
      for (const level of new Set(ai.entries.map(entry => entry.level))) {
        await page.run(choose('level_ai', level));
        await waitFor(async () => {
          same(await page.run(visible), ai.entries.filter(entry => entry.level === level).map(entry => entry.id), `livello ${level}`);
        });
      }
      await page.run(choose('level_ai', ''));
      const author = ai.entries[7].author;
      await page.run(choose('provider', author));
      await waitFor(async () => {
        same(await page.run(visible), ai.entries.filter(entry => entry.author === author).map(entry => entry.id), `autore ${author}`);
      });
      await page.run(choose('provider', ''));
      const category = ai.entries[3].category;
      await page.run(choose('category', category));
      await waitFor(async () => {
        same(await page.run(visible), ai.entries.filter(entry => entry.category === category).map(entry => entry.id), `categoria ${category}`);
      });
      await page.run(choose('category', ''));

      // due filtri insieme; un filtro impostato ha bordo e fondo d'accento; nessun risultato dice il testo vuoto; Azzera filtri toglie tutto
      await page.run(choose('program', 'cursor'));
      await page.run(choose('stars_min', '10000'));
      await page.run(click('[data-catalog-kind="mcp"]'));
      await page.run(choose('level_ai', 'avanz'));
      await waitFor(async () => {
        same(await page.run(visible), ai.entries.filter(entry => entry.compatible.some(c => c.program === 'cursor') && entry.stars.count > 10000 && entry.kind === 'mcp' && entry.level === 'avanz').map(entry => entry.id), 'quattro filtri insieme');
        assert.equal(await page.run("[...document.querySelectorAll('.catalog-filters label.is-set')].length"), 3);
        const set = await page.run("(() => { const s = getComputedStyle(document.querySelector('[data-filter=program]')); const n = getComputedStyle(document.querySelector('[data-filter=provider]')); return [s.borderColor, s.backgroundColor, n.borderColor, n.backgroundColor]; })()");
        assert.notEqual(set[0], set[2], 'il bordo di un filtro impostato cambia');
        assert.notEqual(set[1], set[3], 'il fondo di un filtro impostato cambia');
      });
      await page.run(choose('program', 'jetbrains'));
      await page.run(click('[data-catalog-kind="repo"]'));
      await waitFor(async () => {
        assert.deepEqual(await page.run(visible), [], 'i repo non hanno programmi');
        assert.equal(await page.run("document.querySelector('[data-empty]').hidden"), false);
        assert.equal(await page.run("document.querySelector('[data-empty]').textContent"), w.empty);
        assert.equal(await page.run("document.querySelector('[data-result-count]').textContent"), '0');
      });
      await page.run(click('[data-reset-filters]'));
      await waitFor(async () => {
        same(await page.run(visible), ids, 'Azzera filtri');
        assert.deepEqual(await page.run("['stars_min','level_ai','program','provider','category'].map(n => document.querySelector('[data-filter='+n+']').value)"), ['', '', '', '', '']);
        assert.equal(await page.run("document.querySelector('[data-catalog-kind=all]').getAttribute('aria-pressed')"), 'true');
        assert.equal(await page.run("document.querySelector('[data-filter=sort]').value"), 'stars');
      });

    } finally {
      await page.close();
    }
  });

  test(`${language}: la sezione AI: ricerca, ordinamenti, Preferiti`, {skip: skipAi(language), timeout: 900000}, async () => {
    favorites.clear();
    const page = await openPage(language, 1440, true);
    try {
      const ids = ai.entries.map(entry => entry.id);
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
        same(await page.run(visible), ids, 'sezione AI pronta');
      });
      // ricerca per nome; ordinamenti: più stelle, più recenti, nome
      const wanted = ai.entries[11];
      const beforeSearch = await page.run(visible);
      await page.run(`(()=>{const s=document.querySelector('[data-catalog-search]');s.value=${JSON.stringify(wanted.name)};s.dispatchEvent(new Event('input',{bubbles:true}))})()`);
      await waitFor(async () => {
        const matches = await page.run(visible);
        assert.ok(matches.length < beforeSearch.length, 'la ricerca ha filtrato l’elenco');
        assert.ok(matches.includes(wanted.id), 'la ricerca per nome trova la voce');
      });
      await page.run(click('[data-reset-filters]'));
      assert.deepEqual(await page.run("[...document.querySelector('[data-filter=sort]').options].map(o => o.value)"), ['stars', 'latest', 'name']);
      const order = async (value, check) => {
        await page.run(choose('sort', value));
        await waitFor(check);
      };
      const byId = id => ai.entries.find(entry => entry.id === id);
      await order('stars', async () => {
        const stars = (await page.run(visible)).map(id => byId(id).stars.count);
        assert.equal(stars.length, ids.length);
        assert.deepEqual(stars, [...stars].sort((a, b) => b - a), 'ordinate per stelle');
      });
      await order('latest', async () => {
        const dates = (await page.run(visible)).map(id => byId(id).last_commit);
        assert.equal(dates.length, ids.length);
        assert.deepEqual(dates, [...dates].sort().reverse(), 'ordinate per ultimo commit');
      });
      await order('name', async () => {
        const names = (await page.run(visible)).map(id => byId(id).name);
        assert.equal(names.length, ids.length);
        assert.deepEqual(names, [...names].sort(collator(language).compare), 'ordinate per nome');
      });
      await order('stars', async () => {
        const stars = (await page.run(visible)).map(id => byId(id).stars.count);
        assert.equal(stars.length, ids.length);
        assert.deepEqual(stars, [...stars].sort((a, b) => b - a));
      });

      // Preferiti: un id AI si salva e compare nei Preferiti della sezione AI soltanto; il testo del vuoto è quello della sezione
      await page.run("document.querySelector('.cell[data-section=\"ai\"] .favorite-btn').click()");
      await waitFor(async () => {
        assert.equal(favorites.has(ai.entries[0].id), true);
        assert.equal(await page.run("document.querySelector('.cell[data-section=ai] .favorite-btn').getAttribute('aria-pressed')"), 'true');
      });
      await page.run(click('[data-favorites-only]'));
      await waitFor(async () => {
        same(await page.run(visible), [ai.entries[0].id], 'Preferiti AI');
      });
      await page.run(click('[data-section-tab="app"]'));
      await waitFor(async () => {
        assert.deepEqual(await page.run(visible), apps.map(app => app.id), 'di nuovo tutte le app, nello stesso ordine');
      });
      await page.run(click('[data-favorites-only]'));
      await waitFor(async () => {
        same(await page.run(visible), [], 'nessun Preferito AI nella sezione App');
        if (w.emptyApps) assert.equal(await page.run("document.querySelector('[data-empty]').textContent"), w.emptyApps);
      });
      await page.run("document.querySelector('.cell[data-app=\"" + apps[0].id + "\"] .favorite-btn').click()");
      await waitFor(() => { assert.equal(favorites.has(apps[0].id), true); });
      await page.run(click('[data-section-tab="ai"]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
      });
      await page.run(click('[data-reset-filters]'));
      await page.run(click('[data-favorites-only]'));
      await waitFor(async () => {
        assert.equal(await page.run("document.querySelector('[data-empty]').hidden"), true);
        same(await page.run(visible), [ai.entries[0].id], 'Preferiti AI, con un preferito anche nelle app');
      });
      await page.run("document.querySelector('.cell[data-app=\"" + ai.entries[0].id + "\"] .favorite-btn').click()");
      await waitFor(async () => {
        assert.deepEqual(await page.run(visible), []);
        assert.equal(await page.run("document.querySelector('[data-empty]').textContent"), w.emptyFavorites, 'il vuoto dei Preferiti AI non dipende dai preferiti delle app');
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: contrasto, anello di fuoco, finestra stretta`, {skip, timeout: 900000}, async () => {
    const page = await openPage(language);
    const soon = aiSoonIn(language);
    try {
      await page.run(contrastScript);
      if (!soon) {
        await page.run(click('[data-section-tab="ai"]'));
        await page.run(choose('program', 'cursor'));
        await waitFor(async () => {
          assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai');
          assert.equal(await page.run("document.querySelector('[data-filter=program]').value"), 'cursor');
          same(await page.run(visible), ai.entries.filter(entry => entry.compatible.some(c => c.program === 'cursor')).map(entry => entry.id), 'programma Cursor pronto');
        });
      }
      // testo da 4,5:1 e bordi dei campi da 3:1 (regola 21). Con AI «In arrivo» restano i controlli generici
      // della sezione App, incluso il soon-tag nuovo sulla voce AI; le prove AI-specifiche si riprendono all'accensione.
      const ratioOf = (selector, property) => page.run(`window.__contrast(${JSON.stringify(selector)}, ${JSON.stringify(property)})`);
      const text = ['.sections .section-tab[aria-current=page]', '.sections [data-section-tab=creator]', '.catalog-filters label'];
      if (soon) text.push('.sections [data-section-soon=ai] .soon-tag');
      else text.push('.ai-explain p', '.explain-label', '.catalog-filters label.is-set', '[data-explain=beginner]');
      for (const selector of text) {
        assert.ok(await ratioOf(selector, 'color') >= 4.5, `contrasto del testo di ${selector}: ${await ratioOf(selector, 'color')}`);
      }
      // I bordi da 3:1 sono quelli della sezione AI (proof.css): nella App il bordo predefinito dei campi è un'altra questione, precedente a questa PR.
      if (!soon) {
        for (const selector of ['[data-filter=program]', '[data-filter=stars_min]', '[data-catalog-search]']) {
          assert.ok(await ratioOf(selector, 'borderTopColor') >= 3, `contrasto del bordo di ${selector}: ${await ratioOf(selector, 'borderTopColor')}`);
        }
      }
      // anello di fuoco da 2 px sui controlli nuovi, quando il fuoco arriva da tastiera
      await page.send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab'});
      await page.send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab'});
      const rings = ['.sections [data-section-tab=explain]'];
      if (soon) rings.push('.sections [data-section-soon=ai]');
      else rings.push('.sections [data-section-tab=ai]', '[data-explain=expert]', '[data-catalog-kind=mcp]');
      for (const selector of rings) {
        const ring = await page.run(`(() => { const e = document.querySelector(${JSON.stringify(selector)}); e.focus(); const s = getComputedStyle(e); return [s.outlineStyle, s.outlineWidth, s.outlineColor]; })()`);
        assert.deepEqual(ring, ['solid', '2px', 'rgb(233, 255, 116)'], `anello di fuoco di ${selector}`);
      }
      // finestra stretta: tutte le voci della barra entrano, niente scorre di lato, la colonna delle categorie sparisce nella sezione AI
      for (const width of [900, 830, 819]) {
        await page.send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
        await waitFor(async () => {
          assert.equal(await page.run('innerWidth'), width, 'la finestra ha la larghezza richiesta');
        });
        await waitFor(async () => {
          assert.equal(await page.run('innerWidth'), width);
          const layout = await page.run(`(() => { const items = [...document.querySelectorAll('.sections .section-tab')]; return {
            inside: items.every(e => { const r = e.getBoundingClientRect(); return r.left >= 0 && r.right <= innerWidth && r.height > 0; }),
            scroll: document.documentElement.scrollWidth <= innerWidth && document.body.scrollWidth <= innerWidth,
            header: document.querySelector('.top').getBoundingClientRect().height,
            rail: getComputedStyle(document.querySelector('.rail')).display,
            mcp: document.querySelector('.agent-link').getBoundingClientRect().width,
            mcpName: document.querySelector('.agent-link').innerText.trim(),
            settings: (r => [r.width, r.height])(document.querySelector('.settings-link').getBoundingClientRect()),
            category: document.querySelector('[data-filter=category]').getClientRects().length > 0,
            filtersInside: [...document.querySelectorAll('.catalog-filters > *:not([hidden])')].every(e => e.getBoundingClientRect().right <= innerWidth) }; })()`);
          assert.equal(layout.inside, true, `voci della barra dentro la finestra a ${width} px`);
          assert.equal(layout.header, 46, `la barra resta da 46 px a ${width} px`);
          // Nella App lo scorrimento laterale a 900 px c'è già prima di questa PR (misurato: 911 px sulla base):
          // con AI «In arrivo» si copre ciò che la PR cambia, la barra con il soon-tag nuovo; il resto si riprende all'accensione.
          if (!soon) {
            assert.equal(layout.scroll, true, `nessuno scorrimento laterale a ${width} px`);
            assert.equal(layout.rail, 'none', `colonna delle categorie nascosta a ${width} px`);
            assert.equal(layout.category, true);
            assert.equal(layout.filtersInside, true, `filtri dentro la finestra a ${width} px`);
          }
          assert.ok(layout.settings[0] >= 27 && layout.settings[1] >= 27, `l'icona delle impostazioni non si schiaccia a ${width} px: ${layout.settings}`);
          if (width < 820) assert.equal(layout.mcpName, 'MCP', 'sotto 820 px il tasto dice MCP');
          else assert.match(layout.mcpName, /MCP/);
        });
      }
    } finally {
      await page.close();
    }
  });

  test(`${language}: il feed Repo entra in AI con il filtro Repo`, {skip: skipAi(language), timeout: 900000}, async () => {
    feedMode = 'full';
    try {
      favorites.clear();
      const page = await openPage(language, 1440, true);
      try {
        const allIds = ai.entries.map(entry => entry.id);
        const aiRepoIds = ai.entries.filter(entry => entry.kind === 'repo').map(entry => entry.id);
        await page.run(click('[data-section-tab="ai"]'));
        await waitFor(async () => {
          same(await page.run(visible), [...allIds, ...feedFreshIds], 'AI + feed senza doppioni');
        });
        // nessun doppione: la voce AI resta una sola (scheda + riga), niente scheda feed per i suoi repo
        for (const id of [ai.entries[0].id, ai.entries[1].id]) {
          assert.equal(await page.run(`document.querySelectorAll('[data-app="${id}"]').length`), 2, `nessun doppione per ${id}`);
        }
        assert.equal(await page.run(`document.querySelectorAll('[data-app^="repo-"]').length`), 4, 'due voci del feed, scheda + riga');
        // filtro Repo: voci AI repo + feed, stesso avviso e stessa ricerca
        await page.run(click('[data-catalog-kind="repo"]'));
        await waitFor(async () => {
          same(await page.run(visible), [...aiRepoIds, ...feedFreshIds], 'filtro Repo');
        });
        await page.run(`(()=>{const s=document.querySelector('[data-catalog-search]');s.value='fresco';s.dispatchEvent(new Event('input',{bubbles:true}))})()`);
        await waitFor(async () => {
          const matches = await page.run(visible);
          assert.ok(matches.includes(feedFreshIds[0]), 'la ricerca trova la voce del feed');
          assert.ok(matches.length < aiRepoIds.length + feedFreshIds.length, 'la ricerca filtra');
        });
        await page.run(click('[data-reset-filters]'));
        await waitFor(async () => {
          same(await page.run(visible), [...allIds, ...feedFreshIds], 'Azzera filtri');
        });
        // categoria del feed (ufficio: categoria App estesa ad AI); lingua e licenza del feed
        await page.run(click('[data-catalog-kind="repo"]'));
        await page.run(choose('category', 'ufficio'));
        await waitFor(async () => {
          same(await page.run(visible), [feedFreshIds[0]], 'categoria ufficio');
        });
        await page.run(choose('category', ''));
        await page.run(choose('language_ai', 'Rust'));
        await waitFor(async () => {
          same(await page.run(visible), [...aiRepoIds, feedFreshIds[0]], 'lingua Rust: il feed si restringe, le voci AI restano');
        });
        await page.run(choose('language_ai', ''));
        await page.run(choose('license_ai', 'GPL-3.0'));
        await waitFor(async () => {
          same(await page.run(visible), [...aiRepoIds, feedFreshIds[1]], 'licenza GPL-3.0');
        });
        await page.run(click('[data-reset-filters]'));
        await waitFor(async () => {
          same(await page.run(visible), [...allIds, ...feedFreshIds], 'Azzera filtri');
        });
        // stelle: vale per AI e feed insieme
        await page.run(choose('stars_min', '50000'));
        await waitFor(async () => {
          same(await page.run(visible), [...allIds.filter(id => ai.entries.find(entry => entry.id === id).stars.count > 50000), feedFreshIds[0]], 'stelle oltre 50000');
        });
        await page.run(choose('stars_min', ''));
        // l'avviso sic del feed resta nel dettaglio della voce
        await page.run(click('[data-catalog-kind="repo"]'));
        await page.run(click(`[data-app-detail="${feedFreshIds[1]}"]`));
        await waitFor(async () => {
          assert.equal(await page.run("document.querySelector('.catalog-detail').hidden"), false, 'dettaglio aperto');
          const warning = language === 'it' ? 'autorizzazione' : 'authorized to test';
          assert.match(await page.run("document.querySelector('[data-app-content]').textContent"), new RegExp(warning), 'avviso sic nel dettaglio');
        });
      } finally {
        await page.close();
      }
    } finally {
      feedMode = 'dedup';
    }
  });

  test(`${language}: feed rotto, Riprova e vecchio link #repo`, {skip: skipAi(language), timeout: 900000}, async () => {
    feedMode = 'error';
    try {
      const page = await openPage(language, 1440, true);
      try {
        await page.run(click('[data-section-tab="ai"]'));
        await waitFor(async () => {
          assert.equal(await page.run("document.querySelector('[data-feed-error]').hidden"), false, 'avviso feed visibile in AI');
        });
        const message = language === 'it' ? 'Catalogo dei repository non disponibile' : 'Repository catalog unavailable';
        assert.match(await page.run("document.querySelector('[data-feed-error]').textContent"), new RegExp(message), 'motivo del feed rotto');
        await page.run(click('[data-section-tab="app"]'));
        await waitFor(async () => {
          assert.equal(await page.run("document.querySelector('[data-feed-error]').hidden"), true, 'niente avviso nella sezione App');
        });
        // Riprova con il feed a posto: le voci entrano e l'avviso sparisce
        feedMode = 'full';
        await page.run(click('[data-section-tab="ai"]'));
        await page.run(click('[data-feed-retry]'));
        await waitFor(async () => {
          same(await page.run(visible), [...ai.entries.map(entry => entry.id), ...feedFreshIds], 'Riprova carica il feed');
          assert.equal(await page.run("document.querySelector('[data-feed-error]').hidden"), true, 'avviso sparito');
        });
        // il vecchio link #repo apre AI con il filtro Repo, senza errori
        await page.run(click('[data-reset-filters]'));
        await page.run('location.hash = \'#repo\'');
        await waitFor(async () => {
          assert.equal(await page.run("document.querySelector('.app').dataset.section"), 'ai', 'vecchio link in AI');
          assert.equal(await page.run("document.querySelector('[data-catalog-kind=repo]').getAttribute('aria-pressed')"), 'true', 'filtro Repo attivo');
        });
      } finally {
        await page.close();
      }
    } finally {
      feedMode = 'dedup';
    }
  });
}

test('un ai.json rotto non lascia una sezione vuota: il motivo si vede solo dove la voce AI è accesa', {skip, timeout: 900000}, async () => {
  aiError = 'E_STELLE: ai-x--y: 1000 stelle, ne servono oltre 1000';
  try {
    const page = await openPage('en');
    try {
      if (aiSoonIn('en')) {
        // 0.23: la voce è già «In arrivo» con il suo motivo: il file rotto non aggiunge un avviso su una sezione che non si apre.
        assert.match(await page.run("document.querySelector('[data-section-soon=\"ai\"]').textContent"), /Coming soon/);
        assert.equal(await page.run("document.querySelector('[data-section-soon=\"ai\"]').getAttribute('aria-describedby')"), 'section-soon-note');
        await page.run(click('[data-section-soon="ai"]'));
        await observeFor(async () => {
          assert.equal(await page.run("document.querySelector('.sections [aria-current=page]').textContent"), 'App', 'la voce spenta non cambia sezione');
        });
        await sleep(2500);
        assert.doesNotMatch(await page.run("document.querySelector('.status').textContent"), /AI section unavailable/, 'niente avviso AI con la voce in arrivo');
      } else {
        assert.equal(await page.run("document.querySelector('[data-section-tab=\"ai\"]').getAttribute('aria-disabled')"), 'true');
        assert.match(await page.run("document.getElementById(document.querySelector('[data-section-tab=\"ai\"]').getAttribute('aria-describedby')).textContent"), /AI section unavailable: E_STELLE/);
        await page.run(click('[data-section-tab="ai"]'));
        await observeFor(async () => {
          assert.equal(await page.run("document.querySelector('.sections [aria-current=page]').textContent"), 'App', 'la voce spenta non cambia sezione');
        });
        // il motivo resta nella barra di stato dopo gli aggiornamenti di 1 secondo
        await sleep(2500);
        assert.match(await page.run("document.querySelector('.status').textContent"), /AI section unavailable: E_STELLE/);
      }
      assert.deepEqual(await page.run(visible), apps.map(app => app.id), 'la sezione App funziona lo stesso');
    } finally {
      await page.close();
    }
  } finally {
    aiError = null;
  }
});
