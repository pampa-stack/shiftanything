// Run: CHROME_BIN=<chromium> REQUIRE_CHROME=1 node --test tools/tests/test_sezioni_creator.mjs
// Sezione Creator (#212) in a real browser: section bar, 100 cards (11 verified Italian AI creators),
// all 6 filters (country, language, content_type, topic + left rail, level, followers_min), search,
// sorting, Favorites isolated per section with Tauri IPC shim, official-only links, translations IT/EN,
// WCAG contrast, focus ring, desktop 1440 / narrow 900 layouts, and update-banner resilience.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {extname, join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const read = path => JSON.parse(readFileSync(join(root, path), 'utf8'));
const apps = read('crates/core/curated.json');
const ai = read('crates/core/ai.json');
const programs = read('crates/core/ai-programmi.json').programs;
const categories = read('crates/core/ai-categorie.json').categories;
const creators = read('crates/core/creator.json');
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const requireChrome = process.env.REQUIRE_CHROME === '1';
if (requireChrome && !chrome) throw new Error('REQUIRE_CHROME=1 ma Chromium non trovato (imposta CHROME_BIN)');

const types = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.jpg': 'image/jpeg',
  '.ttf': 'font/ttf',
};
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

const favorites = new Set();
const openedLinks = [];
const snapshot = () => ({
  lifecycle_enabled: false,
  platform: {os: 'Linux'},
  inventory: {apps: [], results: {}, updated_at: 0},
  release_assets: {},
  pending: null,
  offer_open_after_install: false,
  progress: {},
  favorites: [...favorites],
  verified_installs: [],
  install_checks_pending: [],
  open_for_update: false,
  quitting_for_update: false,
});

function invoke(cmd, args) {
  if (cmd === 'catalog_snapshot') return apps;
  if (cmd === 'ai_snapshot') return {checked_on: ai.checked_on, entries: ai.entries, programs, categories};
  if (cmd === 'native_snapshot') return snapshot();
  if (cmd === 'set_favorite') {
    if (args.favorite) favorites.add(args.appId);
    else favorites.delete(args.appId);
    return [...favorites];
  }
  if (cmd === 'open_catalog_link') {
    openedLinks.push({appId: args.appId, target: args.target});
    return null;
  }
  if (cmd === 'discovery_data') return {intents: [], work: {kits: [], rankings: [], confirmed: {checked_on: ai.checked_on, rows: []}}};
  if (cmd === 'ai_install_states') return {};
  return null;
}

const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd, args} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      response.end(JSON.stringify({ok: invoke(cmd, args || {})}));
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch {
    response.statusCode = 404;
    response.end();
  }
});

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

async function withPage(language, width, height, fn) {
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `creator-test-${language}-${process.pid}-${Date.now()}`);
  const browser = spawn(
    chrome,
    ['--headless=new', '--disable-gpu', '--no-sandbox', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'],
    {stdio: ['ignore', 'ignore', 'pipe'], detached: true},
  );
  let debugPort;
  await new Promise((resolve, reject) => {
    browser.stderr.on('data', chunk => {
      const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/);
      if (m) {
        debugPort = m[1];
        resolve();
      }
    });
    setTimeout(() => reject(new Error('DevTools non parte')), 15000);
  });
  let ws;
  try {
    const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
    ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise(resolve => ws.addEventListener('open', resolve));
    let id = 0;
    const waiting = new Map();
    ws.addEventListener('message', event => {
      const m = JSON.parse(event.data);
      if (m.id && waiting.has(m.id)) {
        waiting.get(m.id)(m);
        waiting.delete(m.id);
      }
    });
    const send = (method, params = {}) => new Promise(resolve => {
      const n = ++id;
      waiting.set(n, resolve);
      ws.send(JSON.stringify({id: n, method, params}));
    });
    const run = async expression => {
      const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
      if (result.result?.exceptionDetails) {
        throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
      }
      return result.result?.result?.value;
    };
    const shim = "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};";
    await send('Page.enable');
    await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
    await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
    await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
    for (let i = 0; i < 160 && !(await run("!!document.querySelector('[data-catalog-info]') && document.querySelectorAll('[data-creator-id]').length === 100")); i++) await sleep(200);
    await sleep(400);
    await fn({run, send});
  } finally {
    ws?.close();
    await closeChromeProfile(browser, profile);
    await new Promise(resolve => server.close(resolve));
  }
}

const visibleIds = "[...document.querySelectorAll('[data-creator-id]')].filter(el => !el.hidden).map(el => el.dataset.creatorId)";
const choose = (name, value) => `(() => { const s = document.querySelector('[data-creator-filter=${name}]'); s.value = ${JSON.stringify(value)}; s.dispatchEvent(new Event('change', {bubbles: true})); })()`;
const same = (actual, expected, msg) => assert.deepEqual([...actual].sort(), [...expected].sort(), msg);
const maxFollowers = entry => Math.max(...entry.channels.map(c => c.followers));
const latestContent = entry => entry.channels.reduce((best, c) => (c.last_content_on > best ? c.last_content_on : best), '');
const collator = lang => new Intl.Collator(lang, {sensitivity: 'base', numeric: true});

for (const language of ['it', 'en']) {
  test(`${language}: Creator si apre, filtri, ricerca, Preferiti, link ufficiali, accessibilità e 1440/900`, {skip: !chrome && 'no Chromium', timeout: 300000}, async () => {
    favorites.clear();
    openedLinks.length = 0;
    await withPage(language, 1440, 860, async ({run, send}) => {
      const initialStatus = await run("document.querySelector('footer.status > span:not([class])').textContent");
      await run("document.querySelector('[data-section-tab=\"creator\"]').click()");
      await sleep(300);

      // 1. Apertura sezione, barra, stato, annuncio, schede e link solo ufficiali
      const opened = await run(`(() => {
        const panel = document.querySelector('[data-creator-panel]');
        const tab = document.querySelector('[data-section-tab="creator"]');
        const cards = [...panel.querySelectorAll('[data-creator-id]')];
        const links = cards.map(card => ({
          id: card.dataset.creatorId,
          hrefs: [...card.querySelectorAll('a')].map(a => ({href: a.getAttribute('href'), linkId: a.dataset.catalogLink})),
          times: card.querySelectorAll('time').length,
          text: card.textContent,
        }));
        const topBar = document.querySelector('.top').getBoundingClientRect();
        const navItems = [...document.querySelectorAll('.sections .section-tab')].map(el => el.getBoundingClientRect());
        const rail = panel.querySelector('.creator-rail').getBoundingClientRect();
        return {
          section: document.querySelector('.app').dataset.section,
          panelHidden: panel.hidden,
          bodyHidden: document.querySelector('.app > .body').hidden,
          barHidden: document.querySelector('.app > .bar').hidden,
          ariaCurrent: tab.getAttribute('aria-current'),
          hasSoonTag: !!tab.querySelector('.soon-tag'),
          announcement: document.querySelector('[data-section-status]').textContent,
          statusText: document.querySelector('footer.status > span:not([class])').textContent,
          countText: panel.querySelector('[data-creator-count]').textContent,
          cardCount: cards.length,
          links,
          railWidth: Math.round(rail.width),
          noHorizontalScroll: document.documentElement.scrollWidth <= document.documentElement.clientWidth && panel.scrollWidth <= panel.clientWidth,
          topBarOneRow: navItems.every(r => r.top >= topBar.top - 1 && r.bottom <= topBar.bottom + 1),
        };
      })()`);

      assert.equal(opened.section, 'creator');
      assert.equal(opened.panelHidden, false);
      assert.deepEqual([opened.bodyHidden, opened.barHidden], [true, true]);
      assert.equal(opened.ariaCurrent, 'page');
      assert.equal(opened.hasSoonTag, false);
      assert.equal(opened.announcement, language === 'it' ? 'Sezione Creator' : 'Creator section');
      assert.equal(opened.statusText, language === 'it' ? 'Creator · 100 creator' : 'Creator · 100 creators');
      assert.equal(opened.countText, language === 'it' ? '100 creator' : '100 creators');
      assert.equal(opened.cardCount, creators.entries.length);
      assert.equal(opened.railWidth, 214, 'colonna di sinistra da 214 px a 1440 px');
      assert.equal(opened.noHorizontalScroll, true, 'nessuno scorrimento orizzontale a 1440 px');
      assert.equal(opened.topBarOneRow, true, 'barra delle sezioni su una riga a 1440 px');

      const byId = new Map(creators.entries.map(e => [e.id, e]));
      const rawKeys = ['programmazione-ai', 'immagini-video', 'strumenti-notizie', 'formazione-ml', '__none__'];
      for (const card of opened.links) {
        const entry = byId.get(card.id);
        assert.ok(entry, card.id);
        const allowed = new Set(entry.channels.flatMap(ch => [ch.url, ch.followers_source]));
        assert.equal(card.hrefs.length, entry.channels.length * 2, `${card.id}: link canale + fonte per ogni canale`);
        for (const item of card.hrefs) {
          assert.ok(allowed.has(item.href), `${card.id}: link non ufficiale ${item.href}`);
          assert.equal(item.linkId, card.id, `${card.id}: data-catalog-link corrisponde alla scheda`);
        }
        assert.ok(card.times >= entry.channels.length * 2, `${card.id}: date di lettura e ultimo contenuto presenti`);
        for (const raw of rawKeys) {
          assert.equal(card.text.includes(raw), false, `${card.id}: codice non tradotto ${raw}`);
        }
      }

      // Clic su un link ufficiale: passa a open_catalog_link con appId e target esatti
      const firstShownId = (await run(visibleIds))[0];
      await run(`document.querySelector('[data-creator-id="${firstShownId}"] [data-creator-official-link]').click()`);
      await sleep(150);
      assert.equal(openedLinks.length, 1);
      assert.equal(openedLinks[0].appId, firstShownId);
      assert.equal(openedLinks[0].target, byId.get(firstShownId).channels[0].url);

      // 2. Tutti e 6 i filtri + combinazione + evidenziazione .is-set + stato vuoto + Azzera filtri
      await run(choose('language', 'it'));
      await sleep(100);
      const itIds = await run(visibleIds);
      const expectedIt = creators.entries.filter(e => e.languages.includes('it')).map(e => e.id);
      assert.equal(expectedIt.length, 11, '11 creator italiani verificati sull’AI');
      same(itIds, expectedIt, 'filtro lingua=it');

      await run(choose('language', ''));
      await run(choose('country', 'IT'));
      await sleep(100);
      same(await run(visibleIds), creators.entries.filter(e => e.country === 'IT').map(e => e.id), 'filtro paese=IT');

      await run(choose('country', '__none__'));
      await sleep(100);
      same(await run(visibleIds), creators.entries.filter(e => e.country === null).map(e => e.id), 'filtro paese=non dichiarato');
      await run(choose('country', ''));

      await run(choose('content_type', 'newsletter'));
      await sleep(100);
      same(await run(visibleIds), creators.entries.filter(e => e.content_types.includes('newsletter')).map(e => e.id), 'filtro tipo=newsletter');
      await run(choose('content_type', ''));

      // Argomento via colonna di sinistra sincronizza il select
      await run("document.querySelector('[data-creator-topic=\"agenti\"]').click()");
      await sleep(100);
      assert.equal(await run("document.querySelector('[data-creator-filter=\"topic\"]').value"), 'agenti');
      same(await run(visibleIds), creators.entries.filter(e => e.topics.includes('agenti')).map(e => e.id), 'filtro argomento=agenti');
      await run("document.querySelector('[data-creator-topic=\"\"]').click()");
      await sleep(100);

      for (const level of ['principiante', 'intermedio', 'esperto']) {
        await run(choose('level', level));
        await sleep(80);
        same(await run(visibleIds), creators.entries.filter(e => e.level === level).map(e => e.id), `filtro livello=${level}`);
      }
      await run(choose('level', ''));

      for (const min of [10000, 100000, 500000, 1000000]) {
        await run(choose('followers_min', String(min)));
        await sleep(80);
        same(await run(visibleIds), creators.entries.filter(e => maxFollowers(e) > min).map(e => e.id), `filtro seguaci>${min}`);
      }

      // Combinazione multi-filtro + .is-set + stato vuoto + Azzera filtri
      await run(choose('language', 'it'));
      await run(choose('level', 'esperto'));
      await run(choose('followers_min', '50000'));
      await sleep(100);
      same(
        await run(visibleIds),
        creators.entries.filter(e => e.languages.includes('it') && e.level === 'esperto' && maxFollowers(e) > 50000).map(e => e.id),
        'tre filtri insieme',
      );
      assert.equal(await run("document.querySelectorAll('.creator-filters label.is-set').length"), 3);

      await run(choose('content_type', 'newsletter'));
      await sleep(100);
      assert.deepEqual(await run(visibleIds), []);
      assert.equal(await run("document.querySelector('[data-creator-empty]').hidden"), false);
      assert.equal(
        await run("document.querySelector('[data-creator-empty-text]').textContent"),
        language === 'it' ? 'Nessun creator corrisponde ai filtri.' : 'No creators match your filters.',
      );

      await run("document.querySelector('[data-creator-reset]').click()");
      await sleep(100);
      assert.equal((await run(visibleIds)).length, creators.entries.length);
      assert.equal(await run("document.querySelectorAll('.creator-filters label.is-set').length"), 0);

      // 3. Ricerca + Ordinamenti
      await run(`(() => { const i = document.querySelector('[data-creator-search]'); i.value = 'Salvatore Sanfilippo'; i.dispatchEvent(new Event('input', {bubbles: true})); })()`);
      await sleep(200);
      assert.deepEqual(await run(visibleIds), ['creator-antirez']);
      await run("document.querySelector('[data-creator-reset]').click()");
      await sleep(100);

      const byFollowers = (await run(visibleIds)).map(id => maxFollowers(byId.get(id)));
      assert.deepEqual(byFollowers, [...byFollowers].sort((a, b) => b - a), 'ordine predefinito: più seguaci');

      await run(choose('sort', 'recent'));
      await sleep(100);
      const byRecent = (await run(visibleIds)).map(id => latestContent(byId.get(id)));
      assert.deepEqual(byRecent, [...byRecent].sort().reverse(), 'ordine più recenti');

      await run(choose('sort', 'name'));
      await sleep(100);
      const byName = (await run(visibleIds)).map(id => byId.get(id).name);
      assert.deepEqual(byName, [...byName].sort(collator(language).compare), 'ordine per nome');
      await run(choose('sort', 'followers'));
      await sleep(100);

      // 4. Preferiti: isolati per sezione, sincronizzati con native-favorites, tastiera sulle schede
      await run("document.querySelector('[data-creator-id=\"creator-antirez\"] .favorite-btn').click()");
      await sleep(250);
      assert.equal(favorites.has('creator-antirez'), true);
      assert.equal(await run("document.querySelector('[data-creator-id=\"creator-antirez\"] .favorite-btn').getAttribute('aria-pressed')"), 'true');

      await run("document.querySelector('[data-creator-tab=\"favorites\"]').click()");
      await sleep(150);
      assert.deepEqual(await run(visibleIds), ['creator-antirez']);

      // Passa ad App: nessun preferito Creator nei Preferiti delle App
      await run("document.querySelector('[data-section-tab=\"app\"]').click()");
      await sleep(300);
      await run("document.querySelector('[data-favorites-only]').click()");
      await sleep(200);
      assert.deepEqual(await run("[...document.querySelectorAll('.catalog-grid .cell')].filter(c => !c.hidden).map(c => c.dataset.app)"), []);
      await run(`document.querySelector('.cell[data-app="${apps[0].id}"] .favorite-btn').click()`);
      await sleep(250);

      // Torna a Creator -> Preferiti: solo il creator salvato, poi toglilo -> stato vuoto Preferiti
      await run("document.querySelector('[data-section-tab=\"creator\"]').click()");
      await sleep(300);
      assert.deepEqual(await run(visibleIds), ['creator-antirez']);
      await run("document.querySelector('[data-creator-id=\"creator-antirez\"] .favorite-btn').click()");
      await sleep(250);
      assert.deepEqual(await run(visibleIds), []);
      assert.equal(
        await run("document.querySelector('[data-creator-empty-text]').textContent"),
        language === 'it' ? 'Salva un creator con il cuore per ritrovarlo qui.' : 'Save a creator with the heart to find them here.',
      );
      await run("document.querySelector('[data-creator-tab=\"catalog\"]').click()");
      await sleep(150);

      // Tastiera sulle schede Catalogo / Preferiti
      const tabKeys = await run(`(() => {
        const cat = document.querySelector('[data-creator-tab="catalog"]');
        cat.focus();
        cat.dispatchEvent(new KeyboardEvent('keydown', {key: 'ArrowRight', bubbles: true}));
        const afterRight = document.activeElement?.dataset?.creatorTab;
        document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key: 'Home', bubbles: true}));
        return {afterRight, afterHome: document.activeElement?.dataset?.creatorTab};
      })()`);
      assert.deepEqual(tabKeys, {afterRight: 'favorites', afterHome: 'catalog'});

      // 5. Contrasto WCAG e anello di fuoco
      await run(contrastScript);
      await run(choose('language', 'it'));
      await sleep(100);
      const ratio = (sel, prop) => run(`window.__contrast(${JSON.stringify(sel)}, ${JSON.stringify(prop)})`);
      for (const sel of ['.creator-name', '.creator-desc', '.creator-channel-link', '.creator-source-link', '.creator-filters label', '.creator-filters label.is-set']) {
        const value = await ratio(sel, 'color');
        assert.ok(value >= 4.5, `${language} contrasto testo ${sel}: ${value}`);
      }
      for (const sel of ['[data-creator-filter="country"]', '[data-creator-search]']) {
        const value = await ratio(sel, 'borderTopColor');
        assert.ok(value >= 3, `${language} contrasto bordo ${sel}: ${value}`);
      }
      await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab'});
      await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab'});
      const ring = await run("(() => { const el = document.querySelector('[data-creator-reset]'); el.focus(); const s = getComputedStyle(el); return [s.outlineStyle, s.outlineWidth, s.outlineColor]; })()");
      assert.deepEqual(ring, ['solid', '2px', 'rgb(233, 255, 116)']);
      await run("document.querySelector('[data-creator-reset]').click()");
      await sleep(100);

      // 6. Finestra stretta a 900 px + banner di aggiornamento
      await send('Emulation.setDeviceMetricsOverride', {width: 900, height: 700, deviceScaleFactor: 1, mobile: false});
      await sleep(250);
      const narrow = await run(`(() => {
        const panel = document.querySelector('[data-creator-panel]');
        const topBar = document.querySelector('.top').getBoundingClientRect();
        const navItems = [...document.querySelectorAll('.sections .section-tab')].map(el => el.getBoundingClientRect());
        const cards = [...panel.querySelectorAll('[data-creator-id]:not([hidden])')].slice(0, 4).map(el => el.getBoundingClientRect());
        return {
          railDisplay: getComputedStyle(panel.querySelector('.creator-rail')).display,
          twoCols: cards.length >= 2 && Math.abs(cards[0].top - cards[1].top) < 2 && cards[1].left >= cards[0].right - 2,
          filtersInside: [...panel.querySelectorAll('.creator-filters > *')].every(el => el.getBoundingClientRect().right <= innerWidth + 1),
          noHorizontalScroll: document.documentElement.scrollWidth <= document.documentElement.clientWidth && panel.scrollWidth <= panel.clientWidth,
          topBarOneRow: navItems.every(r => r.top >= topBar.top - 1 && r.bottom <= topBar.bottom + 1),
        };
      })()`);
      assert.equal(narrow.railDisplay, 'none', 'a 900 px la colonna di sinistra si nasconde');
      assert.equal(narrow.twoCols, true, 'a 900 px griglia a 2 colonne');
      assert.equal(narrow.filtersInside, true, 'a 900 px filtri dentro la finestra');
      assert.equal(narrow.noHorizontalScroll, true, 'a 900 px nessuno scorrimento laterale');
      assert.equal(narrow.topBarOneRow, true, 'a 900 px barra delle sezioni su una riga');

      const withBanner = await run(`(() => {
        const banner = document.createElement('aside');
        banner.className = 'launcher-update';
        banner.textContent = 'Update available';
        document.querySelector('.app > .top').after(banner);
        const b = banner.getBoundingClientRect();
        const p = document.querySelector('[data-creator-panel]').getBoundingClientRect();
        const s = document.querySelector('footer.status').getBoundingClientRect();
        banner.remove();
        return {panelBelowBanner: p.top >= b.bottom - 1, panelAboveStatus: p.bottom <= s.top + 1, statusHeight: s.height};
      })()`);
      assert.equal(withBanner.panelBelowBanner, true);
      assert.equal(withBanner.panelAboveStatus, true);
      assert.ok(withBanner.statusHeight >= 20);

      // Tornando ad App si ripristina la barra di stato originale
      await run("document.querySelector('[data-section-tab=\"app\"]').click()");
      await sleep(250);
      assert.equal(await run("document.querySelector('footer.status > span:not([class])').textContent"), initialStatus);
    });
  });
}
