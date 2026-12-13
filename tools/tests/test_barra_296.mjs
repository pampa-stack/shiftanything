// Run: CHROME_BIN=<chromium> node --test tools/tests/test_barra_296.mjs
// #296: la prima barra (marchio, sezioni, azioni) non si sovrappone mai ai nomi delle
// sezioni né al tag «In arrivo», da 600 a 1400 px, in italiano e in inglese. Nell'app vera
// native.js mette in testa alle azioni i due tasti delle statistiche GitHub (stelle e
// download): qui si inietta lo stesso markup con conteggi rappresentativi dello stato a
// regime, perché i trattini iniziali sono più stretti e nasconderebbero il difetto.
// Su main a 900 px il tasto GitHub copre il tag «In arrivo» di Prompticraft.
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
// Conteggi rappresentativi dello stato a regime (dopo il giro di project_stats di native.js):
// su main aprono 30 px di sovrapposizione a 900 px. I trattini iniziali non bastano.
const stars = '48,2k';
const downloads = '301,7k';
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

async function openPage(serverPort, debugPort, language, width) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${serverPort}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  // Come nel test della barra: la pagina pesa 11 MB, si aspetta la barra, il pannello,
  // la sezione accesa e i caratteri web prima di misurare, così il risultato non dipende
  // dall'istante del fotogramma.
  for (let i = 0; i < 200 && !(await run("document.querySelectorAll('.sections .section-tab').length === 5 && !!document.querySelector('[data-explain-panel]') && !!document.querySelector('.app').dataset.section && document.fonts.status === 'loaded'")); i++) await sleep(250);
  await run("document.fonts.ready.then(() => 'ok')");
  await sleep(1500);
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}

// Lo stesso markup che native.js mette in testa alle azioni (i tasti GitHub dell'app vera),
// con conteggi a regime e, a richiesta, la nota «Cache» visibile.
const injectOf = cached => {
  const note = cached ? '' : ' hidden';
  return `(() => {
  const region = document.createElement('div');
  region.className = 'project-stats';
  region.setAttribute('role', 'group');
  region.innerHTML = '<button class="btn project-stat" type="button" data-project-page="github"><img src="brand/github.png" alt="" width="12" height="12"><span>${stars}</span></button>'
    + '<button class="btn project-stat" type="button" data-project-page="releases"><i class="project-download" aria-hidden="true"></i><span>${downloads}</span></button>'
    + '<span class="project-stats-note"${note}>Cache</span>';
  document.querySelector('.header-actions').prepend(region);
})()`;
};

const layoutOf = `(() => {
  const hit = (a, b) => a.l < b.r && b.l < a.r && a.t < b.b && b.t < a.b;
  const rect = el => { const b = el.getBoundingClientRect(); return {l: b.left, r: b.right, t: b.top, b: b.bottom}; };
  const names = [];
  for (const tab of document.querySelectorAll('.sections .section-tab')) {
    const range = document.createRange(); range.selectNodeContents(tab.firstChild);
    names.push(['nome ' + tab.dataset.sectionTab, rect(range)]);
    const tag = tab.querySelector('.soon-tag');
    if (tag) names.push(['tag ' + tab.dataset.sectionTab, rect(tag)]);
  }
  const controls = [...document.querySelectorAll('.header-actions button')].map(el => [(el.textContent || '').trim().slice(0, 12), rect(el)]);
  const top = rect(document.querySelector('.top'));
  const hits = [];
  for (const [n, b] of names) for (const [m, a] of controls) if (hit(b, a)) hits.push(n + ' x ' + m);
  // Una barra andata a capo resta dentro la sua riga: niente azioni dipinte sul pannello.
  const outside = controls.filter(([, a]) => a.t < top.t - 1 || a.b > top.b + 1).map(([m]) => m);
  return {hits, outside, top: Math.round(top.b - top.t),
    scrollX: document.documentElement.scrollWidth > innerWidth + 1};
})()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `barra-296-test-${process.pid}`);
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
    await closeChromeProfile(browser, profile).catch(() => {});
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
  for (const width of [600, 900, 1200, 1400]) {
    test(`${language}: nessun controllo copre nomi o tag a ${width} px`, {skip, timeout: 300000}, async () => {
      const page = await openPage(server.address().port, test.debugPort, language, width);
      try {
        await page.run(injectOf(false));
        await sleep(300);
        for (const section of ['app', 'ai', 'explain', 'creator', 'prompticraft']) {
          await page.run(`document.querySelector('[data-section-tab="${section}"]').click()`);
          await sleep(500);
          const layout = await page.run(layoutOf);
          assert.deepEqual(layout.hits, [], `${section}: controlli separati da nomi e tag a ${width} px: ${layout.hits}`);
          assert.deepEqual(layout.outside, [], `${section}: la barra contiene le sue azioni a ${width} px: ${layout.outside}`);
          assert.equal(layout.scrollX, false, `${section}: niente scorrimento orizzontale a ${width} px`);
          if (width >= 900) assert.equal(layout.top, 46, `${section}: la barra resta da 46 px a ${width} px`);
        }
      } finally {
        await page.close();
      }
    });
  }

  test(`${language}: con la nota «Cache» niente si sovrappone a 900 px`, {skip, timeout: 300000}, async () => {
    const page = await openPage(server.address().port, test.debugPort, language, 900);
    try {
      await page.run(injectOf(true));
      await sleep(300);
      const layout = await page.run(layoutOf);
      assert.deepEqual(layout.hits, [], `controlli separati da nomi e tag con la nota visibile: ${layout.hits}`);
      assert.deepEqual(layout.outside, [], `la barra contiene le sue azioni con la nota visibile: ${layout.outside}`);
    } finally {
      await page.close();
    }
  });

  test(`${language}: la barra resta usabile da tastiera a 600 e 900 px`, {skip, timeout: 300000}, async () => {
    for (const width of [600, 900]) {
      const page = await openPage(server.address().port, test.debugPort, language, width);
      try {
        await page.run(injectOf(false));
        await sleep(300);
        const keyboard = await page.run(`(() => {
          const controls = [...document.querySelectorAll('.top button')];
          const focused = [];
          for (const el of controls) {
            el.focus();
            const box = el.getBoundingClientRect();
            focused.push([el.dataset.sectionTab || el.dataset.projectPage || el.getAttribute('data-view') || el.className,
              document.activeElement === el, box.width > 0 && box.height > 0]);
          }
          document.querySelector('[data-section-tab="app"]').focus();
          const order = [document.activeElement.dataset.sectionTab];
          for (let i = 0; i < 6; i++) {
            document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key: 'ArrowRight', bubbles: true}));
            order.push(document.activeElement.dataset?.sectionTab || '?');
          }
          return {focused, order};
        })()`);
        for (const [name, active, sized] of keyboard.focused) {
          assert.equal(active, true, `a ${width} px «${name}» prende il fuoco`);
          assert.equal(sized, true, `a ${width} px «${name}» ha un rettangolo visibile`);
        }
        assert.deepEqual(keyboard.order, ['app', 'repo', 'ai', 'explain', 'creator', 'prompticraft', 'app'], `a ${width} px le frecce girano fra le sei voci (la sezione Repo, #578, mancava nell'attesa)`);
      } finally {
        await page.close();
      }
    }
  });
}
