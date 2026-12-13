// Run: CHROME_BIN=<chromium> REQUIRE_CHROME=1 node --test tools/tests/test_sezioni_creator.mjs
// Sezione Creator (#212) in a real browser: section bar, cards from creator.json, all 6 filters,
// search, sorting, Favorites isolated per section with Tauri IPC shim, official-only links
// (channel, follower source, country source, latest content), keyboard focus return from empty-state
// reset, dynamic status bar count, tabpanel/aria-controls/accessible article names, criteria visible
// at both 1440 and 900 px without internal jargon, WCAG contrast, focus ring, and update-banner resilience.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {extname, join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {waitFor} from './wait_for.mjs';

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
  try {
    await new Promise((resolve, reject) => {
      browser.stderr.on('data', chunk => {
        const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/);
        if (m) {
          debugPort = m[1];
          clearTimeout(limite); resolve();
        }
      });
      const limite = setTimeout(() => reject(new Error('DevTools non parte')), 15000);
    });
  } catch (error) {
    await closeChromeProfile(browser, profile).catch(() => {});  // Chrome che non parte non deve restare vivo (#350); non copre l'errore originale
    await new Promise(resolve => server.close(resolve));
    throw error;
  }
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
    const shim = `window.avatarRequests = {};
    window.__TAURI__ = {core: {invoke: async (cmd, args = {}) => {
      if (cmd === 'fetch_creator_image') {
        const id = args.creatorId;
        window.avatarRequests[id] = (window.avatarRequests[id] ?? 0) + 1;
        if (id !== ${JSON.stringify(retriedCreator.id)} || window.avatarRequests[id] === 1) {
          throw new Error('Image unavailable');
        }
        // Generate our own PNG in Chromium to exercise decoding without network access.
        const canvas = document.createElement('canvas');
        canvas.width = canvas.height = 2;
        return Uint8Array.from(atob(canvas.toDataURL().split(',')[1]), ch => ch.charCodeAt(0)).buffer;
      }
      return fetch('/invoke', {method: 'POST', body: JSON.stringify({cmd, args})})
        .then(r => r.json()).then(j => {if ('error' in j) throw j.error; return j.ok;});
    }}, event: {listen: async () => () => {}}};`;
    await send('Page.enable');
    await send('Network.enable');
    await send('Network.setCacheDisabled', {cacheDisabled: true});
    await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
    await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
    await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
    const totalExpected = creators.entries.length;
    await waitFor(async () => {
      const ready = await run(`document.readyState === 'complete'
        && !!document.querySelector('[data-catalog-info]')
        && !!document.querySelector('.sections [data-section-tab="app"]')
        && !!document.querySelector('.sections [data-section-tab="creator"]')
        && document.querySelector('.app')?.dataset.section === 'app'
        && document.querySelectorAll('[data-creator-id]').length === ${totalExpected}`);
      assert.equal(ready, true);
    }, {timeout: 180000});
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
const retriedCreator = [...creators.entries]
  .filter(entry => entry.image)
  .sort((a, b) => maxFollowers(b) - maxFollowers(a))[0];

for (const language of ['it', 'en']) {
  test(`${language}: Creator si apre, filtri, ricerca, Preferiti, link ufficiali, accessibilità e 1440/900`, {skip: !chrome && 'no Chromium', timeout: 300000}, async () => {
    favorites.clear();
    openedLinks.length = 0;
    const total = creators.entries.length;
    await withPage(language, 1440, 860, async ({run, send}) => {
      const expectedReady = language === 'it' ? 'Pronto' : 'Ready';
      await waitFor(async () => {
        assert.equal(await run("document.querySelector('footer.status > span:not([class])')?.textContent"), expectedReady);
      });
      const initialStatus = expectedReady;
      assert.equal(await run('Object.keys(window.avatarRequests).length'), 0, 'gli avatar della sezione chiusa non vengono richiesti');
      await run("document.querySelector('.sections [data-section-tab=\"creator\"]').click()");
      await waitFor(async () => {
        assert.equal(await run("document.querySelector('.app')?.dataset.section"), 'creator');
        assert.equal(await run("document.querySelector('[data-creator-panel]')?.hidden"), false);
      });

      const card = `[data-creator-id="${retriedCreator.id}"]`;
      const requests = `window.avatarRequests[${JSON.stringify(retriedCreator.id)}]`;
      await waitFor(async () => assert.equal(await run(requests), 1, 'l’avatar visibile viene richiesto'), {timeout: 5000});
      assert.ok(await run(`document.querySelector('${card} span.creator-avatar')?.textContent`), 'le iniziali restano visibili al primo errore');
      await run("document.querySelector('[data-section-tab=app]').click()");
      // Give IntersectionObserver a rendering pass with the avatar hidden.
      await run('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
      assert.equal(await run(requests), 1, 'la sezione nascosta non provoca nuovi tentativi');
      await run("document.querySelector('[data-section-tab=creator]').click()");
      await waitFor(async () => {
        const width = await run(`document.querySelector('${card} img.creator-avatar[alt=""]')?.naturalWidth`);
        assert.ok(width > 0, 'l’avatar decodificato appare tornando alla sezione');
      }, {timeout: 5000});
      assert.equal(await run(requests), 2);

      // 1. Apertura sezione, barra, stato, annuncio, tabpanel, schede nominate e link solo ufficiali
      const opened = await run(`(() => {
        const panel = document.querySelector('[data-creator-panel]');
        const tab = document.querySelector('[data-section-tab="creator"]');
        const main = panel.querySelector('[data-creator-main]');
        const tabpanel = panel.querySelector('[data-creator-tabpanel]');
        const tabButtons = [...panel.querySelectorAll('[data-creator-tab]')];
        const cards = [...panel.querySelectorAll('[data-creator-id]')];
        const links = cards.map(card => {
          const labelledBy = card.getAttribute('aria-labelledby');
          return {
            id: card.dataset.creatorId,
            accessibleName: labelledBy ? document.getElementById(labelledBy)?.textContent : '',
            hrefs: [...card.querySelectorAll('a')].map(a => ({
              href: a.getAttribute('href'),
              linkId: a.dataset.catalogLink,
              visibleText: a.textContent.replace(/\s*↗$/, '').trim(),
              ariaLabel: a.getAttribute('aria-label') || '',
            })),
            times: card.querySelectorAll('time').length,
            latestLinks: card.querySelectorAll('[data-creator-latest-link]').length,
            countryLinks: card.querySelectorAll('[data-creator-country-link]').length,
            text: card.textContent,
          };
        });
        const topBar = document.querySelector('.top').getBoundingClientRect();
        const navItems = [...document.querySelectorAll('.sections .section-tab')].map(el => el.getBoundingClientRect());
        const rail = panel.querySelector('.creator-rail').getBoundingClientRect();
        const gridRect = panel.querySelector('[data-creator-grid]').getBoundingClientRect();
        const criteriaText = panel.querySelector('[data-creator-criteria]')?.textContent || '';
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
          mainHasNoRoleOverride: !main.hasAttribute('role'),
          tabpanelRole: tabpanel.getAttribute('role'),
          tabpanelLabelledBy: tabpanel.getAttribute('aria-labelledby'),
          tabControls: tabButtons.map(b => b.getAttribute('aria-controls')),
          cardCount: cards.length,
          links,
          railLeftOfGrid: rail.width > 0 && gridRect.left >= rail.right - 1,
          criteriaText,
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
      assert.ok(opened.statusText.includes(String(total)), `stato iniziale include il totale: ${opened.statusText}`);
      assert.ok(opened.countText.includes(String(total)), `contatore include il totale: ${opened.countText}`);
      assert.equal(opened.mainHasNoRoleOverride, true, 'il landmark <main> resta tale');
      assert.equal(opened.tabpanelRole, 'tabpanel');
      assert.equal(opened.tabpanelLabelledBy, 'creator-tab-catalog');
      assert.deepEqual(opened.tabControls, ['creator-tabpanel', 'creator-tabpanel']);
      assert.equal(opened.cardCount, total);
      assert.equal(opened.railLeftOfGrid, true, 'colonna di sinistra visibile a sinistra della griglia a 1440 px');
      assert.equal(opened.noHorizontalScroll, true, 'nessuno scorrimento orizzontale a 1440 px');
      assert.equal(opened.topBarOneRow, true, 'barra delle sezioni su una riga a 1440 px');
      for (const jargon of ['checked_on', 'paese null', 'country null', 'vidIQ']) {
        assert.equal(opened.criteriaText.includes(jargon), false, `nessun nome interno nei criteri: ${jargon}`);
      }

      const byId = new Map(creators.entries.map(e => [e.id, e]));
      const rawKeys = ['programmazione-ai', 'immagini-video', 'strumenti-notizie', 'formazione-ml', '__none__'];
      for (const card of opened.links) {
        const entry = byId.get(card.id);
        assert.ok(entry, card.id);
        assert.equal(card.accessibleName, entry.name, `${card.id}: article ha il nome accessibile del creator`);
        const allowed = new Set([
          ...entry.channels.flatMap(ch => [ch.url, ch.followers_source]),
          ...(entry.country_source ? [entry.country_source] : []),
        ]);
        const expectedLinks = entry.channels.length * 3 + (entry.country_source ? 1 : 0);
        assert.equal(card.hrefs.length, expectedLinks, `${card.id}: link canale + fonte + ultimo contenuto (+ paese se dichiarato)`);
        assert.equal(card.latestLinks, entry.channels.length, `${card.id}: data ultimo contenuto collegata al canale`);
        assert.equal(card.countryLinks, entry.country_source ? 1 : 0, `${card.id}: link paese solo se dichiarato`);
        for (const item of card.hrefs) {
          assert.ok(allowed.has(item.href), `${card.id}: link non ufficiale ${item.href}`);
          assert.equal(item.linkId, card.id, `${card.id}: data-catalog-link corrisponde alla scheda`);
          assert.ok(item.ariaLabel.startsWith(item.visibleText), `${card.id}: aria-label (${item.ariaLabel}) comincia con l'etichetta visibile (${item.visibleText})`);
        }
        assert.ok(card.times >= entry.channels.length * 2, `${card.id}: date di lettura e ultimo contenuto presenti`);
        for (const raw of rawKeys) {
          assert.equal(card.text.includes(raw), false, `${card.id}: codice non tradotto ${raw}`);
        }
      }

      // Clic su un link ufficiale e sul link della fonte del paese: passano a open_catalog_link con appId e target esatti
      const withCountry = creators.entries.find(e => e.country_source);
      await run(`document.querySelector('[data-creator-id="${withCountry.id}"] [data-creator-official-link]').click()`);
      await run(`document.querySelector('[data-creator-id="${withCountry.id}"] [data-creator-country-link]').click()`);
      await sleep(150);
      assert.equal(openedLinks.length, 2);
      assert.deepEqual(openedLinks[0], {appId: withCountry.id, target: withCountry.channels[0].url});
      assert.deepEqual(openedLinks[1], {appId: withCountry.id, target: withCountry.country_source});

      // 2. Tutti e 6 i filtri + barra di stato aggiornata + combinazione + stato vuoto + ritorno del focus su Azzera filtri
      await run(choose('language', 'it'));
      await sleep(100);
      const itIds = await run(visibleIds);
      const expectedIt = creators.entries.filter(e => e.languages.includes('it')).map(e => e.id);
      assert.ok(expectedIt.length >= 11, 'almeno 11 creator italiani verificati sull’AI');
      same(itIds, expectedIt, 'filtro lingua=it');
      const filteredStatus = await run("document.querySelector('footer.status > span:not([class])').textContent");
      assert.notEqual(filteredStatus, opened.statusText, 'la barra di stato cambia quando il filtro riduce le schede');
      assert.ok(filteredStatus.includes(String(expectedIt.length)), `la barra di stato mostra le schede visibili: ${filteredStatus}`);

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

      // Combinazione multi-filtro + .is-set + stato vuoto + Azzera filtri dallo stato vuoto mantiene il focus (mai <body>)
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

      // Clic su «Azzera filtri» dello stato vuoto: torna tutto visibile e il focus va sul campo di ricerca
      const afterEmptyReset = await run(`(() => {
        const btn = document.querySelector('[data-creator-empty-reset]');
        btn.focus();
        btn.click();
        return {
          activeTag: document.activeElement?.tagName,
          focusedSearch: document.activeElement === document.querySelector('[data-creator-search]'),
          emptyHidden: document.querySelector('[data-creator-empty]').hidden,
          status: document.querySelector('footer.status > span:not([class])').textContent,
        };
      })()`);
      assert.equal(afterEmptyReset.focusedSearch, true, 'il focus dopo Azzera filtri dallo stato vuoto va al campo di ricerca');
      assert.equal(afterEmptyReset.emptyHidden, true);
      assert.equal(afterEmptyReset.status, opened.statusText);
      assert.equal((await run(visibleIds)).length, total);
      assert.equal(await run("document.querySelectorAll('.creator-filters label.is-set').length"), 0);

      // 3. Ricerca + Ordinamenti
      const sample = creators.entries.find(e => e.id === 'creator-antirez') || creators.entries[0];
      await run(`(() => { const i = document.querySelector('[data-creator-search]'); i.value = ${JSON.stringify(sample.name)}; i.dispatchEvent(new Event('input', {bubbles: true})); })()`);
      await sleep(200);
      assert.ok((await run(visibleIds)).includes(sample.id));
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

      // 4. Preferiti: isolati per sezione, colonna argomenti coerente anche in Preferiti, aria-labelledby su tabpanel
      await run(`document.querySelector('[data-creator-id="${sample.id}"] .favorite-btn').click()`);
      await sleep(250);
      assert.equal(favorites.has(sample.id), true);
      assert.equal(await run(`document.querySelector('[data-creator-id="${sample.id}"] .favorite-btn').getAttribute('aria-pressed')`), 'true');

      await run("document.querySelector('[data-creator-tab=\"favorites\"]').click()");
      await sleep(150);
      assert.deepEqual(await run(visibleIds), [sample.id]);
      const favRail = await run(`(() => {
        const allBtn = document.querySelector('[data-creator-topic=""]');
        return {
          tabpanelLabelledBy: document.querySelector('[data-creator-tabpanel]').getAttribute('aria-labelledby'),
          allPressed: allBtn.getAttribute('aria-pressed'),
          allCount: Number(allBtn.querySelector('[data-creator-topic-count]').textContent),
        };
      })()`);
      assert.equal(favRail.tabpanelLabelledBy, 'creator-tab-favorites');
      assert.equal(favRail.allPressed, 'true', 'in Preferiti Tutti gli argomenti resta premuto');
      assert.equal(favRail.allCount, 1, 'in Preferiti il contatore Tutti gli argomenti coincide con le schede visibili');

      // Filtro argomento dentro Preferiti mantiene la scheda Preferiti e lo stato premuto nella colonna
      const sampleTopic = sample.topics[0];
      await run(`document.querySelector('[data-creator-topic="${sampleTopic}"]').click()`);
      await sleep(100);
      const favTopicState = await run(`(() => ({
        favSelected: document.querySelector('[data-creator-tab="favorites"]').getAttribute('aria-selected'),
        topicPressed: document.querySelector('[data-creator-topic="${sampleTopic}"]').getAttribute('aria-pressed'),
      }))()`);
      assert.deepEqual(favTopicState, {favSelected: 'true', topicPressed: 'true'});
      assert.deepEqual(await run(visibleIds), [sample.id]);
      await run("document.querySelector('[data-creator-topic=\"\"]').click()");
      await sleep(100);

      // Passa ad App: nessun preferito Creator nei Preferiti delle App
      await run("document.querySelector('.sections [data-section-tab=\"app\"]').click()");
      await waitFor(async () => {
        assert.equal(await run("document.querySelector('.app')?.dataset.section"), 'app');
      });
      await run("document.querySelector('[data-favorites-only]').click()");
      await sleep(200);
      assert.deepEqual(await run("[...document.querySelectorAll('.catalog-grid .cell')].filter(c => !c.hidden).map(c => c.dataset.app)"), []);
      await run(`document.querySelector('.cell[data-app="${apps[0].id}"] .favorite-btn').click()`);
      await waitFor(async () => {
        assert.equal(favorites.has(apps[0].id), true);
      });

      // Torna a Creator -> Preferiti: solo il creator salvato, poi toglilo -> stato vuoto Preferiti
      await run("document.querySelector('.sections [data-section-tab=\"creator\"]').click()");
      await waitFor(async () => {
        assert.equal(await run("document.querySelector('.app')?.dataset.section"), 'creator');
        assert.deepEqual(await run(visibleIds), [sample.id]);
      });
      await run(`document.querySelector('[data-creator-id="${sample.id}"] .favorite-btn').click()`);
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
      for (const sel of ['.creator-name', '.creator-desc', '.creator-channel-link', '.creator-source-link', '.creator-country-link', '.creator-filters label', '.creator-filters label.is-set']) {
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

      // 6. Finestra stretta a 900 px: criteri visibili, rail nascosta, 2 colonne, banner di aggiornamento
      await send('Emulation.setDeviceMetricsOverride', {width: 900, height: 700, deviceScaleFactor: 1, mobile: false});
      await sleep(250);
      const narrow = await run(`(() => {
        const panel = document.querySelector('[data-creator-panel]');
        const topBar = document.querySelector('.top').getBoundingClientRect();
        const navItems = [...document.querySelectorAll('.sections .section-tab')].map(el => el.getBoundingClientRect());
        const cards = [...panel.querySelectorAll('[data-creator-id]:not([hidden])')].slice(0, 4).map(el => el.getBoundingClientRect());
        const narrowCriteria = panel.querySelector('[data-creator-criteria-narrow]');
        return {
          railDisplay: getComputedStyle(panel.querySelector('.creator-rail')).display,
          narrowCriteriaVisible: narrowCriteria.getBoundingClientRect().height > 0 && narrowCriteria.textContent.trim().length > 0,
          twoCols: cards.length >= 2 && Math.abs(cards[0].top - cards[1].top) < 2 && cards[1].left >= cards[0].right - 2,
          filtersInside: [...panel.querySelectorAll('.creator-filters > *')].every(el => el.getBoundingClientRect().right <= innerWidth + 1),
          noHorizontalScroll: document.documentElement.scrollWidth <= document.documentElement.clientWidth && panel.scrollWidth <= panel.clientWidth,
          topBarOneRow: navItems.every(r => r.top >= topBar.top - 1 && r.bottom <= topBar.bottom + 1),
        };
      })()`);
      assert.equal(narrow.railDisplay, 'none', 'a 900 px la colonna di sinistra si nasconde');
      assert.equal(narrow.narrowCriteriaVisible, true, 'a 900 px i criteri verificati restano visibili');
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
      await run("document.querySelector('.sections [data-section-tab=\"app\"]').click()");
      await waitFor(async () => {
        const restored = await run(`(() => ({
          section: document.querySelector('.app')?.dataset.section,
          creatorHidden: document.querySelector('[data-creator-panel]')?.hidden,
          status: document.querySelector('footer.status > span:not([class])')?.textContent,
        }))()`);
        assert.equal(restored.section, 'app');
        assert.equal(restored.creatorHidden, true);
        assert.equal(restored.status, initialStatus);
      });
    });
  });
}
