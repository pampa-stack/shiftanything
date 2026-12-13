// Run: node --test tools/tests/test_sezioni_highlight.mjs
// #225 + #226: the section bar of the real pages (frontend/it.html, en.html +
// catalog.js) in a real browser. The open section is the only one with
// aria-current="page" (App, AI, Explain and Prompticraft open their view;
// Prompticraft keeps «In arrivo» on the bar, Creator stays off and never
// takes the highlight), and at 900/1280/1440 px
// every section voice stays on one row inside the 46 px bar with nothing
// scrolling sideways. Needs Chrome or Chromium (CHROME_BIN); without one the
// tests are skipped, not passed.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {frontendInArrivo} from './aiuti/frontend_in_arrivo.mjs';

const root = new URL('../../', import.meta.url).pathname;
// Usa le pagine con i prodotti «In arrivo» accesi: nelle pagine vere sono spenti (13 dic 2026), il codice resta provato.
const front = frontendInArrivo(root);
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};
const server = createServer((request, response) => {
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

async function openPage(port, debugPort, language, width) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  // La pagina pesa 11 MB: la barra è in testa ma il pannello è in fondo, e catalog.js
  // accende la sezione solo dopo il parse. Si aspetta tutto prima di toccare la pagina.
  for (let i = 0; i < 200 && !(await run("document.querySelectorAll('.sections .section-tab').length === 6 && !!document.querySelector('[data-explain-panel]') && !!document.querySelector('.app').dataset.section")); i++) await sleep(250);
  await sleep(800);
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}

const stateOf = `(() => { const tabs = [...document.querySelectorAll('.sections .section-tab')];
  const current = tabs.filter(tab => tab.hasAttribute('aria-current'));
  return {count: current.length, text: current.map(tab => tab.firstChild.textContent),
    section: document.querySelector('.app').dataset.section,
    panel: !document.querySelector('[data-explain-panel]').hidden,
    creator: !document.querySelector('[data-creator-panel]').hidden,
    pc: !document.querySelector('[data-prompticraft-panel]').hidden,
    body: !document.querySelector('.app > .body').hidden, bar: !document.querySelector('.app > .bar').hidden,
    status: document.querySelector('[data-section-status]').textContent}; })()`;
const layoutOf = `(() => { const items = [...document.querySelectorAll('.sections .section-tab')];
  const boxes = items.map(tab => { const r = tab.getBoundingClientRect();
    const range = document.createRange(); range.selectNodeContents(tab.firstChild);
    const name = range.getBoundingClientRect();
    const tag = tab.querySelector('.soon-tag');
    const tagBox = tag ? tag.getBoundingClientRect() : null;
    return {left: r.left, right: r.right, top: r.top, height: r.height,
      nameTop: name.top, nameBottom: name.bottom,
      tagTop: tagBox ? tagBox.top : null, tagBottom: tagBox ? tagBox.bottom : null}; });
  const settings = document.querySelector('.settings-link').getBoundingClientRect();
  return {inside: boxes.every(box => box.left >= 0 && box.right <= innerWidth && box.height > 0),
    tops: boxes.map(box => Math.round(box.top)),
    aligned: boxes.filter(box => box.tagTop !== null).map(box => Math.round(box.tagTop - box.nameTop)),
    overlap: boxes.every(box => box.tagTop === null || (box.tagTop < box.nameBottom && box.tagBottom > box.nameTop)),
    scroll: document.documentElement.scrollWidth <= innerWidth && document.body.scrollWidth <= innerWidth,
    header: document.querySelector('.top').getBoundingClientRect().height,
    settings: [settings.width, settings.height]}; })()`;
const click = selector => `document.querySelector(${JSON.stringify(selector)}).click()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `highlight-test-${process.pid}`);
  test.profile = profile;
  const args = ['--headless=new', '--no-sandbox', '--disable-gpu', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'];
  const browser = spawn(chrome, args, {detached: true, stdio: ['ignore', 'ignore', 'pipe']});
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
  test(`${language}: aria-current segue solo la sezione aperta`, {skip, timeout: 300000}, async () => {
    const page = await openPage(server.address().port, test.debugPort, language, 1440);
    try {
      const announced = language === 'it' ? 'Sezione Explain' : 'Explain section';
      let state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['App'], 'app'], 'all\u2019inizio una sola voce accesa: App');
      assert.deepEqual([state.panel, state.pc, state.body, state.bar], [false, false, true, true]);
      await page.run(click('[data-section-tab="explain"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['Explain'], 'explain'], 'aperta Explain, la voce accesa è Explain');
      assert.deepEqual([state.panel, state.pc, state.body, state.bar], [true, false, false, false], 'il pannello comune si vede, il catalogo no');
      assert.ok(state.status.includes(announced), `annuncio: ${state.status}`);
      await page.run(click('[data-section-tab="app"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['App'], 'app'], 'tornati alle App');
      assert.deepEqual([state.panel, state.pc, state.body, state.bar], [false, false, true, true]);
      const pcAnnounced = language === 'it' ? 'Sezione Prompticraft' : 'Prompticraft section';
      await page.run(click('[data-section-tab="prompticraft"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['Prompticraft'], 'prompticraft'], 'aperta Prompticraft');
      assert.deepEqual([state.panel, state.pc, state.body, state.bar], [false, true, false, false], 'il pannello Prompticraft si vede, il catalogo no');
      assert.ok(state.status.includes(pcAnnounced), `annuncio: ${state.status}`);
      await page.run(click('[data-section-tab="app"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text], [1, ['App']], 'tornati alle App');
      const creatorAnnounced = language === 'it' ? 'Sezione Creator' : 'Creator section';
      await page.run(click('[data-section-tab="creator"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text, state.section], [1, ['Creator'], 'creator'], 'aperta Creator');
      assert.deepEqual([state.panel, state.creator, state.pc, state.body, state.bar], [false, true, false, false, false], 'il pannello Creator si vede, il catalogo no');
      assert.ok(state.status.includes(creatorAnnounced), `annuncio: ${state.status}`);
      await page.run(click('[data-section-tab="app"]'));
      await sleep(400);
      state = await page.run(stateOf);
      assert.deepEqual([state.count, state.text], [1, ['App']]);
    } finally {
      await page.close();
    }
  });

  for (const width of [900, 1280, 1440]) {
    test(`${language}: barra su una riga e niente scorrimento a ${width} px`, {skip, timeout: 300000}, async () => {
      for (const section of ['app', 'explain']) {
        const page = await openPage(server.address().port, test.debugPort, language, width);
        try {
          await page.run(click(section === 'app' ? '[data-section-tab="app"]' : '[data-section-tab="explain"]'));
          await sleep(600);
          const layout = await page.run(layoutOf);
          assert.equal(layout.inside, true, `${section}: tutte le voci dentro la finestra a ${width} px`);
          assert.ok(new Set(layout.tops).size === 1, `${section}: una sola riga a ${width} px: ${layout.tops}`);
          assert.equal(layout.header, 46, `${section}: la barra resta da 46 px a ${width} px`);
          assert.equal(layout.overlap, true, `${section}: «In arrivo» sulla stessa riga del nome a ${width} px: ${layout.aligned}`);
          assert.equal(layout.scroll, true, `${section}: niente scorrimento laterale a ${width} px`);
          assert.ok(layout.settings[0] >= 27 && layout.settings[1] >= 27, `${section}: impostazioni non schiacciate: ${layout.settings}`);
        } finally {
          await page.close();
        }
      }
    });
  }

  test(`${language}: con l'avviso di aggiornamento Explain resta al suo posto`, {skip, timeout: 300000}, async () => {
    for (const width of [900, 1440]) {
      const page = await openPage(server.address().port, test.debugPort, language, width);
      try {
        // Stesso avviso che native.js mette dopo .top nell'app vera.
        await page.run(`(() => { const banner = document.createElement('aside'); banner.className = 'launcher-update';
          banner.textContent = 'Aggiornamento'; document.querySelector('.app > .top').after(banner); })()`);
        await page.run(click('[data-section-tab="explain"]'));
        await sleep(600);
        const grid = await page.run(`(() => { const app = document.querySelector('.app');
          const panel = document.querySelector('[data-explain-panel]');
          const banner = document.querySelector('.launcher-update');
          const status = document.querySelector('.status');
          const r = el => { const b = el.getBoundingClientRect(); return {top: Math.round(b.top), bottom: Math.round(b.bottom), height: Math.round(b.height)}; };
          return {tracks: getComputedStyle(app).gridTemplateRows.split(' ').length,
            panelRow: getComputedStyle(panel).gridRowStart,
            panel: r(panel), banner: r(banner), status: r(status)}; })()`);
        assert.equal(grid.tracks, 4, `Explain a ${width} px con avviso: 4 righe, non 5: ${grid.tracks}`);
        assert.equal(grid.panelRow, '3', `Explain a ${width} px con avviso: pannello in riga 3`);
        assert.ok(grid.panel.top >= grid.banner.bottom, `Explain a ${width} px con avviso: pannello sotto l'avviso`);
        assert.ok(grid.status.height >= 20, `Explain a ${width} px con avviso: stato visibile, non a 1 px: ${grid.status.height}`);
        const scrolled = await page.run(`document.documentElement.scrollWidth <= innerWidth && document.body.scrollWidth <= innerWidth`);
        assert.equal(scrolled, true, `Explain a ${width} px con avviso: niente scorrimento laterale`);
        if (width === 900) {
          await page.run(click('[data-section-tab="app"]'));
          await sleep(600);
          // Il riquadro della barra resta sotto il corpo anche quando i pulsanti sbordano (#240):
          // si confronta il fondo dei pulsanti visibili con il fondo della barra.
          const app = await page.run(`(() => { const bar = document.querySelector('.app > .bar');
            const body = document.querySelector('.app > .body');
            const b = bar.getBoundingClientRect(); const d = body.getBoundingClientRect();
            const buttons = [...bar.querySelectorAll('button')].filter(el => el.getClientRects().length > 0);
            const buttonBottom = buttons.reduce((low, el) => Math.max(low, el.getBoundingClientRect().bottom), b.top);
            return {tracks: getComputedStyle(document.querySelector('.app')).gridTemplateRows.split(' ').length,
              barBottom: Math.round(b.bottom), bodyTop: Math.round(d.top),
              buttonBottom: Math.round(buttonBottom), buttons: buttons.length,
              buttonsInside: buttons.length > 0 && buttonBottom <= b.bottom}; })()`);
          assert.equal(app.tracks, 5, `App a 900 px con avviso: 5 righe: ${app.tracks}`);
          assert.ok(app.bodyTop >= app.barBottom, `App a 900 px con avviso: corpo sotto la barra su due righe`);
          assert.equal(app.buttonsInside, true, `App a 900 px con avviso: i pulsanti restano nella barra (fondo pulsanti ${app.buttonBottom}, fondo barra ${app.barBottom}, n ${app.buttons})`);
        }
      } finally {
        await page.close();
      }
    }
  });
}
